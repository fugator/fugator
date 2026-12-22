//! `conformance VERDICTS [--stops FILE] [--report]`: the comparison of the engine with the model.
//!
//! VERDICTS is what `model.py` wrote for the model of the commit `engine/spec-commit` names. The
//! comparison runs the engine on every program in it and judges each answer by ADR-0054. It fails
//! at every deviation, at every stop where the model gives values or reports an error whose reason
//! does not stand in the list of reasons to stop, and at every line of that list at which the
//! engine stops nowhere (sentence 7). With `--report` it says the same and fails at nothing, for the
//! run on `main` against the newest model.

mod compare;
mod json;

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;

use compare::{Judgement, Said, case_of, judge};
use fugator::{Program, Recording, run};

/// The deviations shown in full; the others are counted.
const SHOWN: usize = 20;

fn main() -> ExitCode {
    let (mut verdicts, mut stops, mut report) = (None, None, false);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--report" => report = true,
            "--stops" if stops.is_none() => stops = args.next(),
            _ if verdicts.is_none() && !arg.starts_with("--") => verdicts = Some(arg),
            _ => verdicts = None,
        }
    }
    let Some(verdicts) = verdicts else {
        eprintln!("usage: conformance VERDICTS [--stops FILE] [--report]");
        return ExitCode::from(2);
    };
    let stops =
        stops.unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/stops.txt").to_string());
    match compare_all(&verdicts, &stops) {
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

/// The list of reasons to stop: reason -> issue, read from lines `<reason> #<issue>`.
fn read_stops(text: &str) -> Result<BTreeMap<String, u32>, String> {
    let mut stops = BTreeMap::new();
    for (k, line) in text.lines().enumerate() {
        let (reason, issue) = line
            .rsplit_once(" #")
            .and_then(|(reason, issue)| Some((reason, issue.parse::<u32>().ok()?)))
            .filter(|(reason, _)| !reason.trim().is_empty() && reason.trim() == *reason)
            .ok_or(format!(
                "stops.txt line {}: not a reason and #issue: {line:?}",
                k + 1
            ))?;
        if stops.insert(reason.to_string(), issue).is_some() {
            return Err(format!(
                "stops.txt line {}: the reason {reason:?} stands twice",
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
    deviations: Vec<String>,
}

fn compare_all(verdicts: &str, stops: &str) -> Result<Vec<String>, String> {
    let list = read_stops(&std::fs::read_to_string(stops).map_err(|e| format!("{stops}: {e}"))?)?;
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
        };
        *tally
            .programs
            .entry((case.source.clone(), kind))
            .or_default() += 1;
        let program = Program {
            text: &case.program,
            size: case.size,
        };
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            run(&program, &Recording::of_block(program.text, case.ticks))
        }));
        let judgement = match outcome {
            Ok(outcome) => judge(&case.said, &outcome),
            Err(_) => Judgement::Deviation("the engine panicked".to_string()),
        };
        match judgement {
            Judgement::Same => tally.same += 1,
            Judgement::Allowed(None) => tally.nothing += 1,
            Judgement::Allowed(Some(reason)) => tally.stopped.entry(reason).or_default().1 += 1,
            Judgement::Stopped(reason) => {
                if !list.contains_key(&reason) {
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
    Ok(summary(&tally, &list))
}

fn summary(tally: &Tally, list: &BTreeMap<String, u32>) -> Vec<String> {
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
        let counts: Vec<String> = ["values", "error", "open", "crash"]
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

    #[test]
    fn reads_the_list_of_reasons() {
        let list = read_stops("reading #12\nform with spaces #7\n").unwrap();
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
            assert!(
                read_stops(bad).is_err() || bad.is_empty(),
                "{bad:?} was read"
            );
        }
        assert!(read_stops("").unwrap().is_empty());
    }

    #[test]
    fn a_line_at_which_the_engine_stops_nowhere_fails() {
        let list = read_stops("reading #1\nnever #2\n").unwrap();
        let mut tally = Tally::default();
        tally.programs.insert(("small".into(), "values"), 1);
        tally.stopped.insert("reading".into(), (1, 0));
        assert_eq!(summary(&tally, &list).last().unwrap(), "Result: FAIL");
        let list = read_stops("reading #1\n").unwrap();
        assert_eq!(summary(&tally, &list).last().unwrap(), "Result: ok");
    }

    #[test]
    fn no_program_is_no_pass() {
        assert_eq!(
            summary(&Tally::default(), &BTreeMap::new()).last().unwrap(),
            "Result: FAIL"
        );
    }
}
