//! What the comparison counts, one program after another.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use fugator::kernel::Blocks;
use fugator::{Finding, Outcome, Program, Recording, run_in_blocks, run_on};

use crate::compare::{Case, Judgement, Said, TOO_DEEP, judge};
use crate::device;
use crate::lists::Lists;
use crate::{files, unfinished, voices};

/// The CPU computes the texels of a raster in one of two ways, by its size. Here it computes each program
/// in both of them: without blocks, and every raster in blocks, however small it is, and every loop as a
/// kernel that can be one, however short it is.
const IN_BLOCKS: Blocks = Blocks {
    from: 1,
    threads: 2,
    for_a_part: 0,
    rounds: 0,
    stands: true,
    samples: true,
    ahead: true,
    beside: Duration::ZERO,
    apart: Duration::ZERO,
};

/// What the comparison counted.
#[derive(Default, Debug, PartialEq)]
pub struct Tally {
    /// (source, what the model says) -> programs
    pub programs: BTreeMap<(String, &'static str), usize>,
    /// programs to which the engine says what the model says
    pub same: usize,
    /// programs at which the model is not determined and the engine gives nothing, without stopping
    pub nothing: usize,
    /// reason -> (stops where the model gives values or an error, stops where it is not determined)
    pub stopped: BTreeMap<String, (usize, usize)>,
    /// reason not in the list -> the first program at which the engine stopped for it where the model
    /// gives values or reports an error
    pub unlisted: BTreeMap<String, String>,
    /// crash of the model at a broken program -> programs
    pub crashed: BTreeMap<String, usize>,
    /// crash not in the list -> the first program at which the model failed with it
    pub unknown: BTreeMap<String, String>,
    /// programs of which a device computed a kernel, and the engine says the same as without it
    pub on_a_device: usize,
    /// reason of the list -> programs at which the engine stops for it only with a device
    pub stopped_there: BTreeMap<String, usize>,
    pub deviations: Vec<String>,
}

impl Tally {
    /// Runs the engine on the program and counts what comes of it beside what the model says.
    pub fn count(&mut self, case: &Case, lists: &Lists) {
        let kind = match case.said {
            Said::Values { .. } => "values",
            Said::Error { .. } => "error",
            Said::Open { .. } => "open",
            Said::Refused { .. } => "refused",
            Said::Crash { .. } => "crash",
            Said::LeftOut { .. } => "left out",
        };
        *self
            .programs
            .entry((case.source.clone(), kind))
            .or_default() += 1;
        if let Said::LeftOut { why } = &case.said
            && (case.source == "damaged" || why == TOO_DEEP)
        {
            return;
        }
        let program = Program {
            text: &case.program,
            size: case.size,
        };
        let recording = Recording::of_block(program.text, case.ticks);
        let answers = [Blocks::NONE, IN_BLOCKS].map(|blocks| {
            catch_unwind(AssertUnwindSafe(|| match case.source.as_str() {
                "files" => files::answer(&program, &case.case),
                "voices" => voices::answer(&program, case.ticks),
                "unfinished" => unfinished::answer(&program),
                _ => run_in_blocks(&program, &recording, blocks),
            }))
        });
        let is_run = case.source != "unfinished";
        let may_have_a_kernel =
            is_run && WITH_A_KERNEL.iter().any(|word| program.text.contains(word));
        if let (Ok(outcome), true) = (&answers[0], may_have_a_kernel) {
            match on_a_device(&program, &recording, outcome, &lists.device) {
                Ok(OnADevice::Same { kernel }) => self.on_a_device += usize::from(kernel),
                Ok(OnADevice::Stopped(reason)) => {
                    *self.stopped_there.entry(reason).or_default() += 1;
                }
                Err(problem) => self
                    .deviations
                    .push(format!("{} {:?}: {problem}", case.source, case.case)),
            }
        }
        let no_panic = answers.iter().all(Result::is_ok);
        if let (Said::Crash { text }, true, true) = (&case.said, broken(&case.source), no_panic) {
            let crash = text.split(": ").next().unwrap_or_default();
            if !lists.crashes.contains_key(crash) {
                self.unknown
                    .entry(crash.to_string())
                    .or_insert_with(|| format!("{} {:?}: {text}", case.source, case.case));
            }
            *self.crashed.entry(crash.to_string()).or_default() += 1;
            return;
        }
        let [judgement, in_blocks] = answers.map(|outcome| match outcome {
            Ok(outcome) => judge(&case.said, &outcome),
            Err(_) => Judgement::Deviation("the engine panicked".to_string()),
        });
        if in_blocks != judgement {
            self.deviations.push(format!(
                "{} {:?}: with its rasters in blocks another answer: {in_blocks:?}",
                case.source, case.case
            ));
        }
        match judgement {
            Judgement::Same => self.same += 1,
            Judgement::Allowed(None) => self.nothing += 1,
            Judgement::Allowed(Some(reason)) => self.stopped.entry(reason).or_default().1 += 1,
            Judgement::Stopped(reason) => {
                if !lists.stops.contains_key(&reason) {
                    self.unlisted
                        .entry(reason.clone())
                        .or_insert_with(|| format!("{} {:?}", case.source, case.case));
                }
                self.stopped.entry(reason).or_default().0 += 1;
            }
            Judgement::Deviation(problem) => self
                .deviations
                .push(format!("{} {:?}: {problem}", case.source, case.case)),
        }
    }
}

/// Without one of these words in its text a program has no raster and no pool, so no kernel either, and
/// a run with a device would only take the same way again.
const WITH_A_KERNEL: [&str; 2] = ["generate", "pool"];

/// What the engine says to a program with a device, where that is allowed.
#[derive(Debug, PartialEq)]
enum OnADevice {
    /// The same as without it, and whether the device computed a kernel.
    Same { kernel: bool },
    /// It stops, for a reason of the list.
    Stopped(String),
}

/// Runs the engine on the program with a device that takes the steps of each kernel on the CPU. The
/// error says how that differs from what it says without one.
fn on_a_device(
    program: &Program<'_>,
    recording: &Recording,
    without: &Outcome,
    list: &BTreeMap<String, u32>,
) -> Result<OnADevice, String> {
    let mut device = device::StepByStep::default();
    let with = catch_unwind(AssertUnwindSafe(|| run_on(program, recording, &mut device)));
    let stopped = beside(with.ok(), without, list)?;
    let kernel = !device.kernels.is_empty();
    Ok(stopped.map_or(OnADevice::Same { kernel }, OnADevice::Stopped))
}

/// What the engine says with a device, nothing where it panicked, beside what it says without one: the
/// reason where it stops for one of the list, nothing where it says the same, and else the difference.
fn beside(
    with: Option<Outcome>,
    without: &Outcome,
    list: &BTreeMap<String, u32>,
) -> Result<Option<String>, String> {
    let with = with.ok_or("the engine panicked with a device")?;
    if format!("{with:?}") == format!("{without:?}") {
        return Ok(None);
    }
    match with {
        Outcome::Stop {
            reason, findings, ..
        } if list.contains_key(&reason) && findings == *found(without) => Ok(Some(reason)),
        with => Err(format!(
            "with a device the engine says {with:?}, without one {without:?}"
        )),
    }
}

/// The findings of an answer.
fn found(outcome: &Outcome) -> &Vec<Finding> {
    match outcome {
        Outcome::Values { findings, .. }
        | Outcome::Error { findings }
        | Outcome::Stop { findings, .. } => findings,
    }
}

/// Whether a source holds broken programs, at which the model may fail with a crash of its list; `unfinished` asks of those
/// of the others.
fn broken(source: &str) -> bool {
    matches!(source, "damaged" | "kept" | "unfinished")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::list_of;
    use fugator::{Tick, Value, run};

    #[test]
    fn a_device_may_only_say_the_same_or_stop_for_a_reason_of_its_list() {
        let list = list_of("no kernel #5\n").unwrap();
        let findings = |line| {
            vec![Finding {
                code: "W-X".to_string(),
                line,
            }]
        };
        let values = |line| Outcome::Values {
            findings: findings(line),
            ticks: Vec::new(),
        };
        let stop = |reason: &str, line| Outcome::Stop {
            reason: reason.to_string(),
            findings: findings(line),
            at: None,
        };
        let without = values(1);
        assert_eq!(beside(Some(values(1)), &without, &list), Ok(None));
        let listed = beside(Some(stop("no kernel", 1)), &without, &list);
        assert_eq!(listed, Ok(Some("no kernel".to_string())));
        for with in [
            None,
            Some(values(2)),
            Some(stop("another", 1)),
            Some(stop("no kernel", 2)),
            Some(Outcome::Error {
                findings: findings(1),
            }),
        ] {
            let shown = format!("{with:?}");
            assert!(beside(with, &without, &list).is_err(), "{shown}");
        }
    }

    #[test]
    fn a_device_gives_nan_and_each_infinity_as_the_cpu_does() {
        let gives = |x: f32| Outcome::Values {
            findings: Vec::new(),
            ticks: vec![Tick {
                value: Some(Value::Float(x)),
                lack: None,
                effects: Vec::new(),
                is_dark: false,
            }],
        };
        let all = [f32::NAN, f32::INFINITY, -f32::INFINITY, f32::MAX];
        for (k, &with) in all.iter().enumerate() {
            for (l, &without) in all.iter().enumerate() {
                let same = beside(Some(gives(with)), &gives(without), &BTreeMap::new());
                assert_eq!(same.is_ok(), k == l, "{with} against {without}");
            }
        }
    }

    #[test]
    fn a_kernel_is_computed_where_a_raster_arises() {
        let recording = Recording::ticks(4);
        for (text, kernel) in [
            ("(generate (vox 2 1 1) (fn [p] p.uvw.x))", true),
            ("1", false),
        ] {
            let program = Program::new(text);
            let without = run(&program, &recording);
            let with = on_a_device(&program, &recording, &without, &BTreeMap::new());
            assert_eq!(with, Ok(OnADevice::Same { kernel }), "{text}");
        }
    }
}
