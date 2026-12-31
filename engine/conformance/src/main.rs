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
mod files;
mod json;
mod lists;
mod tally;
mod unfinished;
mod voices;

use std::io::{BufRead, BufReader};
use std::process::ExitCode;

use compare::case_of;
use lists::Lists;
use tally::Tally;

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

fn compare_all(verdicts: &str, lists: &Lists) -> Result<Vec<String>, String> {
    let file = std::fs::File::open(verdicts).map_err(|e| format!("{verdicts}: {e}"))?;
    let mut tally = Tally::default();
    for (k, line) in BufReader::new(file).lines().enumerate() {
        let line = line.map_err(|e| format!("{verdicts} line {}: {e}", k + 1))?;
        let case = case_of(&line).map_err(|e| format!("{verdicts} line {}: {e}", k + 1))?;
        tally.count(&case, lists);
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
        let counts: Vec<String> = ["values", "error", "open", "refused", "crash", "left out"]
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
    use lists::list_of;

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
    fn no_program_is_no_pass() {
        assert_eq!(result(&Tally::default(), Lists::default()), "Result: FAIL");
    }
}
