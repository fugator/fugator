//! `conformance VERDICTS [--stops FILE] [--crashes FILE] [--device FILE] [--report]`: the comparison of
//! the engine with the model.
//!
//! VERDICTS is what `model.py` wrote for the model of the commit `engine/spec-commit` names. The
//! comparison runs the engine on every program in it and judges each answer by ADR-0054. It fails
//! at every deviation, at every stop where the model gives values or reports an error whose reason
//! does not stand in the list of reasons to stop, and at every line of that list at which the
//! engine stops nowhere (sentence 7). A model that fails itself cannot judge a program, and the
//! comparison fails, except at a damaged copy of a program and at a program kept from one: such a
//! failure is a fault of the model, and it holds if it stands in the list of its crashes, which is
//! kept like the list of reasons. With `--report` it says the same and fails at nothing, for the
//! run on `main` against the newest model.
//!
//! It also runs the engine a second time on every program that can have a kernel, with a device that
//! takes the steps of each on the CPU, and fails where the engine then says something else: what
//! computes on the GPU means what it means on the CPU (GPU-16). It may stop there for a reason of a
//! third list.

mod compare;
mod device;
mod json;

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;

use compare::{Judgement, Said, case_of, judge};
use fugator::kernel::Blocks;
use fugator::{Finding, Outcome, Program, Recording, run_in_blocks, run_on};

/// The CPU computes the texels of a raster in one of two ways, by its size. Here it computes each program
/// in both of them: without blocks, and every raster in blocks, however small it is.
const IN_BLOCKS: Blocks = Blocks {
    from: 1,
    threads: 2,
    for_a_part: 0,
    rounds: 0,
};

/// The deviations shown in full; the others are counted.
const SHOWN: usize = 20;

fn main() -> ExitCode {
    let Some(Asked {
        verdicts,
        stops,
        crashes,
        device,
        report,
    }) = asked(std::env::args().skip(1))
    else {
        eprintln!(
            "usage: conformance VERDICTS [--stops FILE] [--crashes FILE] [--device FILE] [--report]"
        );
        return ExitCode::from(2);
    };
    let lists = Lists::read(stops, crashes, device);
    match lists.and_then(|lists| compare_all(&verdicts, &lists)) {
        Ok(lines) => {
            let passed = lines.last().is_some_and(|l| l == "Result: ok");
            for line in lines {
                println!("{line}");
            }
            if passed || report {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(problem) => {
            eprintln!("{problem}");
            if report {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
    }
}

/// What the comparison was asked for on the command line.
struct Asked {
    verdicts: String,
    stops: Option<String>,
    crashes: Option<String>,
    device: Option<String>,
    report: bool,
}

/// Reads the arguments; `None` at any it does not know, at one given twice and at a list without a file.
fn asked(mut args: impl Iterator<Item = String>) -> Option<Asked> {
    let (mut verdicts, mut report) = (None, false);
    let (mut stops, mut crashes, mut device) = (None, None, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--report" if !report => report = true,
            "--stops" if stops.is_none() => stops = Some(args.next()?),
            "--crashes" if crashes.is_none() => crashes = Some(args.next()?),
            "--device" if device.is_none() => device = Some(args.next()?),
            _ if verdicts.is_none() && !arg.starts_with("--") => verdicts = Some(arg),
            _ => return None,
        }
    }
    Some(Asked {
        verdicts: verdicts?,
        stops,
        crashes,
        device,
        report,
    })
}

/// The three lists the comparison goes by, each reason or crash -> issue.
#[derive(Default)]
struct Lists {
    /// `stops.txt`: the reasons to stop where the model gives values or reports an error.
    stops: BTreeMap<String, u32>,
    /// `crashes.txt`: how the model fails itself at broken programs.
    crashes: BTreeMap<String, u32>,
    /// `device.txt`: the reasons to stop with a device where the engine says something without one.
    device: BTreeMap<String, u32>,
}

impl Lists {
    /// Each from its file; where none is named, from the one beside this program.
    fn read(
        stops: Option<String>,
        crashes: Option<String>,
        device: Option<String>,
    ) -> Result<Lists, String> {
        let of = |file: Option<String>, name: &str| {
            read_list(&file.unwrap_or_else(|| format!("{}/{name}", env!("CARGO_MANIFEST_DIR"))))
        };
        Ok(Lists {
            stops: of(stops, "stops.txt")?,
            crashes: of(crashes, "crashes.txt")?,
            device: of(device, "device.txt")?,
        })
    }
}

/// A list, read from lines `<reason> #<issue>`.
fn read_list(file: &str) -> Result<BTreeMap<String, u32>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    list_of(&text).map_err(|e| format!("{file} {e}"))
}

fn list_of(text: &str) -> Result<BTreeMap<String, u32>, String> {
    let mut stops = BTreeMap::new();
    for (k, line) in text.lines().enumerate() {
        let (reason, issue) = line
            .rsplit_once(" #")
            .and_then(|(reason, issue)| Some((reason, issue.parse::<u32>().ok()?)))
            .filter(|(reason, _)| !reason.trim().is_empty() && reason.trim() == *reason)
            .ok_or(format!("line {}: not a reason and #issue: {line:?}", k + 1))?;
        if stops.insert(reason.to_string(), issue).is_some() {
            return Err(format!(
                "line {}: the reason {reason:?} stands twice",
                k + 1
            ));
        }
    }
    Ok(stops)
}

/// What the comparison counted.
#[derive(Default)]
struct Tally {
    /// (source, what the model says) -> programs
    programs: BTreeMap<(String, &'static str), usize>,
    /// programs to which the engine says what the model says
    same: usize,
    /// programs at which the model is not determined and the engine gives nothing, without stopping
    nothing: usize,
    /// reason -> (stops where the model gives values or an error, stops where it is not determined)
    stopped: BTreeMap<String, (usize, usize)>,
    /// reason not in the list -> the first program at which the engine stopped for it where the model
    /// gives values or reports an error
    unlisted: BTreeMap<String, String>,
    /// crash of the model at a broken program -> programs
    crashed: BTreeMap<String, usize>,
    /// crash not in the list -> the first program at which the model failed with it
    unknown: BTreeMap<String, String>,
    /// programs of which a device computed a kernel, and the engine says the same as without it
    on_a_device: usize,
    /// reason of the list -> programs at which the engine stops for it only with a device
    stopped_there: BTreeMap<String, usize>,
    deviations: Vec<String>,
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
        Outcome::Stop { reason, findings }
            if list.contains_key(&reason) && findings == *found(without) =>
        {
            Ok(Some(reason))
        }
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

fn compare_all(verdicts: &str, lists: &Lists) -> Result<Vec<String>, String> {
    let file = std::fs::File::open(verdicts).map_err(|e| format!("{verdicts}: {e}"))?;
    let mut tally = Tally::default();
    for (k, line) in BufReader::new(file).lines().enumerate() {
        let line = line.map_err(|e| format!("{verdicts} line {}: {e}", k + 1))?;
        let case = case_of(&line).map_err(|e| format!("{verdicts} line {}: {e}", k + 1))?;
        let kind = match case.said {
            Said::Values { .. } => "values",
            Said::Error { .. } => "error",
            Said::Open { .. } => "open",
            Said::Crash { .. } => "crash",
            Said::LeftOut { .. } => "left out",
        };
        *tally
            .programs
            .entry((case.source.clone(), kind))
            .or_default() += 1;
        if matches!(case.said, Said::LeftOut { .. }) && case.source == "damaged" {
            continue;
        }
        let program = Program {
            text: &case.program,
            size: case.size,
        };
        let recording = Recording::of_block(program.text, case.ticks);
        let answers = [Blocks::NONE, IN_BLOCKS].map(|blocks| {
            catch_unwind(AssertUnwindSafe(|| {
                run_in_blocks(&program, &recording, blocks)
            }))
        });
        let may_have_a_kernel = WITH_A_KERNEL.iter().any(|word| program.text.contains(word));
        if let (Ok(outcome), true) = (&answers[0], may_have_a_kernel) {
            match on_a_device(&program, &recording, outcome, &lists.device) {
                Ok(OnADevice::Same { kernel }) => tally.on_a_device += usize::from(kernel),
                Ok(OnADevice::Stopped(reason)) => {
                    *tally.stopped_there.entry(reason).or_default() += 1;
                }
                Err(problem) => tally
                    .deviations
                    .push(format!("{} {:?}: {problem}", case.source, case.case)),
            }
        }
        let no_panic = answers.iter().all(Result::is_ok);
        if let (Said::Crash { text }, true, true) = (&case.said, broken(&case.source), no_panic) {
            let crash = text.split(": ").next().unwrap_or_default();
            if !lists.crashes.contains_key(crash) {
                tally
                    .unknown
                    .entry(crash.to_string())
                    .or_insert_with(|| format!("{} {:?}: {text}", case.source, case.case));
            }
            *tally.crashed.entry(crash.to_string()).or_default() += 1;
            continue;
        }
        let [judgement, in_blocks] = answers.map(|outcome| match outcome {
            Ok(outcome) => judge(&case.said, &outcome),
            Err(_) => Judgement::Deviation("the engine panicked".to_string()),
        });
        if in_blocks != judgement {
            tally.deviations.push(format!(
                "{} {:?}: with its rasters in blocks another answer: {in_blocks:?}",
                case.source, case.case
            ));
        }
        match judgement {
            Judgement::Same => tally.same += 1,
            Judgement::Allowed(None) => tally.nothing += 1,
            Judgement::Allowed(Some(reason)) => tally.stopped.entry(reason).or_default().1 += 1,
            Judgement::Stopped(reason) => {
                if !lists.stops.contains_key(&reason) {
                    tally
                        .unlisted
                        .entry(reason.clone())
                        .or_insert_with(|| format!("{} {:?}", case.source, case.case));
                }
                tally.stopped.entry(reason).or_default().0 += 1;
            }
            Judgement::Deviation(problem) => tally
                .deviations
                .push(format!("{} {:?}: {problem}", case.source, case.case)),
        }
    }
    for (reason, first) in &tally.unlisted {
        let count = tally.stopped[reason].0;
        tally.deviations.push(format!("the engine stops for {reason:?}, which the list does not name, at {count} programs where the model gives values or an error, first at {first}"));
    }
    for (crash, first) in &tally.unknown {
        let count = tally.crashed[crash];
        tally.deviations.push(format!("the model fails with {crash:?}, which the list of its crashes does not name, at {count} programs, first at {first}"));
    }
    Ok(summary(&tally, lists))
}

/// Whether a source holds broken programs, at which the model may fail with a crash of its list.
fn broken(source: &str) -> bool {
    matches!(source, "damaged" | "kept")
}

fn summary(tally: &Tally, lists: &Lists) -> Vec<String> {
    let (list, known) = (&lists.stops, &lists.crashes);
    let mut out = Vec::new();
    let total: usize = tally.programs.values().sum();
    out.push(format!("programs: {total}"));
    let sources: Vec<&String> = tally
        .programs
        .keys()
        .map(|(s, _)| s)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    for source in sources {
        let counts: Vec<String> = ["values", "error", "open", "crash", "left out"]
            .iter()
            .filter_map(|kind| {
                tally
                    .programs
                    .get(&(source.clone(), *kind))
                    .map(|n| format!("{kind} {n}"))
            })
            .collect();
        out.push(format!("  {source}: the model gives {}", counts.join(", ")));
    }
    let stopped: usize = tally.stopped.values().map(|(d, a)| d + a).sum();
    out.push(format!(
        "the engine: says what the model says {}, stops {stopped}, gives nothing else where the model is not determined {}",
        tally.same, tally.nothing
    ));
    out.push(
        "reasons to stop (where the model gives values or an error / where it is not determined):"
            .to_string(),
    );
    let mut failed = !tally.deviations.is_empty() || total == 0;
    for (reason, issue) in list {
        let (determined, open) = tally.stopped.get(reason).copied().unwrap_or_default();
        let unused = determined + open == 0;
        failed |= unused;
        out.push(format!(
            "  {reason} #{issue}: {determined} / {open}{}",
            if unused {
                "  the engine stops here nowhere: strike the line"
            } else {
                ""
            }
        ));
    }
    for (reason, (determined, open)) in &tally.stopped {
        if !list.contains_key(reason) {
            out.push(format!(
                "  {reason} (not in the list): {determined} / {open}"
            ));
        }
    }
    out.push(format!(
        "with a device: {} programs with a kernel say the same",
        tally.on_a_device
    ));
    for (reason, issue) in &lists.device {
        let count = tally.stopped_there.get(reason).copied().unwrap_or_default();
        failed |= count == 0;
        out.push(format!(
            "  stops for {reason} #{issue}: {count}{}",
            if count == 0 {
                "  the engine stops there nowhere: strike the line"
            } else {
                ""
            }
        ));
    }
    if !tally.crashed.is_empty() || !known.is_empty() {
        out.push("crashes of the model at broken programs, where nothing is compared:".to_string());
    }
    for (crash, issue) in known {
        let count = tally.crashed.get(crash).copied().unwrap_or_default();
        failed |= count == 0;
        out.push(format!(
            "  {crash} #{issue}: {count}{}",
            if count == 0 {
                "  the model fails so nowhere: strike the line"
            } else {
                ""
            }
        ));
    }
    for (crash, count) in &tally.crashed {
        if !known.contains_key(crash) {
            out.push(format!("  {crash} (not in the list): {count}"));
        }
    }
    if total == 0 {
        out.push("no program was compared".to_string());
    }
    if !tally.deviations.is_empty() {
        out.push(format!("deviations: {}", tally.deviations.len()));
        out.extend(
            tally
                .deviations
                .iter()
                .take(SHOWN)
                .map(|d| format!("  {d}")),
        );
        if tally.deviations.len() > SHOWN {
            out.push(format!("  and {} more", tally.deviations.len() - SHOWN));
        }
    }
    out.push(if failed {
        "Result: FAIL".to_string()
    } else {
        "Result: ok".to_string()
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use fugator::run;

    #[test]
    fn reads_the_list_of_reasons() {
        let list = list_of("reading #12\nform with spaces #7\n").unwrap();
        assert_eq!(list.get("reading"), Some(&12));
        assert_eq!(list.get("form with spaces"), Some(&7));
        for bad in [
            "reading",
            "reading #",
            "reading #x",
            " reading #1",
            "#1",
            "",
            "a #1\na #2",
        ] {
            assert!(list_of(bad).is_err() || bad.is_empty(), "{bad:?} was read");
        }
        assert!(list_of("").unwrap().is_empty());
    }

    /// The last line of the report about this tally with one of the lists.
    fn result(tally: &Tally, lists: Lists) -> String {
        summary(tally, &lists).pop().unwrap()
    }

    #[test]
    fn a_line_at_which_the_engine_stops_nowhere_fails() {
        let lists = |text| Lists {
            stops: list_of(text).unwrap(),
            ..Lists::default()
        };
        let mut tally = Tally::default();
        tally.programs.insert(("small".into(), "values"), 1);
        tally.stopped.insert("reading".into(), (1, 0));
        let unused = lists("reading #1\nnever #2\n");
        assert_eq!(result(&tally, unused), "Result: FAIL");
        assert_eq!(result(&tally, lists("reading #1\n")), "Result: ok");
    }

    #[test]
    fn a_crash_of_the_list_that_comes_nowhere_fails() {
        let lists = || Lists {
            crashes: list_of("KeyError in f #3\n").unwrap(),
            ..Lists::default()
        };
        let mut tally = Tally::default();
        tally.programs.insert(("damaged".into(), "crash"), 1);
        assert_eq!(result(&tally, lists()), "Result: FAIL");
        tally.crashed.insert("KeyError in f".into(), 1);
        assert_eq!(result(&tally, lists()), "Result: ok");
    }

    #[test]
    fn a_line_at_which_the_engine_stops_nowhere_with_a_device_fails() {
        let lists = || Lists {
            device: list_of("no kernel #5\n").unwrap(),
            ..Lists::default()
        };
        let mut tally = Tally::default();
        tally.programs.insert(("examples".into(), "values"), 1);
        assert_eq!(result(&tally, lists()), "Result: FAIL");
        tally.stopped_there.insert("no kernel".into(), 1);
        assert_eq!(result(&tally, lists()), "Result: ok");
    }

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

    #[test]
    fn no_program_is_no_pass() {
        assert_eq!(result(&Tally::default(), Lists::default()), "Result: FAIL");
    }
}
