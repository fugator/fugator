//! The comparison must fail where it has to: this runs the finished program on answers of the model
//! made up here. No expectation about Fuga stands in them (AGENTS.md rule 30): they are the engine's
//! own answer to a text, taken as it is, where the comparison must pass, or changed in one place,
//! where it must not; and where the engine stops, a finding that no program has.

use std::path::PathBuf;
use std::process::Command;

use fugator::{Outcome, Program, Recording, run};

/// Texts to take answers from. Which of them the engine reports an error at and which it stops at does
/// not matter here, as long as it does each at one; if it does no longer, another text belongs here.
const TEXTS: &[&str] = &[
    "(",
    "\n)",
    "1",
    "π",
    ";; === swap 1",
    "(camera)",
    "{}",
    "(\n(",
];

/// The first text the engine reports an error at, with the findings as `model.py` writes them.
fn an_error() -> (&'static str, Vec<(String, u32)>) {
    TEXTS
        .iter()
        .find_map(
            |text| match run(&Program::new(text), &Recording::ticks(4)) {
                Outcome::Error { findings } => Some((
                    *text,
                    findings.into_iter().map(|f| (f.code, f.line)).collect(),
                )),
                _ => None,
            },
        )
        .expect("the engine reports an error at one of the texts")
}

/// The first text the engine stops at without a finding, with its reason.
fn a_stop() -> (&'static str, String) {
    TEXTS
        .iter()
        .find_map(
            |text| match run(&Program::new(text), &Recording::ticks(4)) {
                Outcome::Stop { reason, findings } if findings.is_empty() => Some((*text, reason)),
                _ => None,
            },
        )
        .expect("the engine stops at one of the texts")
}

/// A line of `model.py` for a small program.
fn line(text: &str, verdict: &str) -> String {
    format!("[\"small\", {text:?}, null, 4, null, {verdict}]\n")
}

/// The verdict of a model that reports an error with these findings.
fn error(findings: &[(String, u32)]) -> String {
    let findings: Vec<String> = findings
        .iter()
        .map(|(code, line)| format!("[{code:?}, {line}]"))
        .collect();
    format!("[\"error\", [{}]]", findings.join(", "))
}

/// What a run of the comparison gives: its exit code and what it printed.
struct Ran {
    code: Option<i32>,
    said: String,
}

impl Ran {
    fn last(&self) -> &str {
        self.said.lines().last().unwrap_or("")
    }

    fn passed(&self) {
        assert_eq!(
            (self.code, self.last()),
            (Some(0), "Result: ok"),
            "{}",
            self.said
        );
    }

    fn failed(&self) {
        assert_eq!(
            (self.code, self.last()),
            (Some(1), "Result: FAIL"),
            "{}",
            self.said
        );
    }

    fn says(&self, what: &str) {
        assert!(
            self.said.lines().any(|l| l.trim() == what),
            "{what:?} is missing in:\n{}",
            self.said
        );
    }
}

fn file(name: &str, text: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn program(args: &[&str]) -> Ran {
    let out = Command::new(env!("CARGO_BIN_EXE_conformance"))
        .args(args)
        .output()
        .unwrap();
    Ran {
        code: out.status.code(),
        said: String::from_utf8(out.stdout).unwrap(),
    }
}

/// Runs the comparison on these lines with this list of reasons; `name` keeps the files of a test apart.
fn compared(name: &str, lines: &str, stops: &str, more: &[&str]) -> Ran {
    let verdicts = file(&format!("{name}.jsonl"), lines);
    let stops = file(&format!("{name}.stops"), stops);
    let crashes = file(&format!("{name}.crashes"), "");
    let mut args = vec![
        verdicts.to_str().unwrap(),
        "--stops",
        stops.to_str().unwrap(),
        "--crashes",
        crashes.to_str().unwrap(),
    ];
    args.extend(more);
    program(&args)
}

#[test]
fn the_same_answer_passes_and_every_other_fails() {
    let (text, found) = an_error();
    let same = line(text, &error(&found));
    let ran = compared("same", &same.repeat(3), "", &[]);
    ran.passed();
    ran.says("programs: 3");
    ran.says("small: the model gives error 3");
    ran.says("the engine: says what the model says 3, stops 0, gives nothing else where the model is not determined 0");

    // Where the model is not determined, an error it reports too is allowed (ADR-0054 sentence 4).
    let undetermined = error(&found).replacen("\"error\"", "\"open\", \"box\"", 1);
    let ran = compared("allowed", &line(text, &undetermined).repeat(2), "", &[]);
    ran.passed();
    ran.says("the engine: says what the model says 0, stops 0, gives nothing else where the model is not determined 2");

    let mut later = found.clone();
    later[0].1 += 1;
    let mut twice = found.clone();
    twice.push(found[0].clone());
    let mut coded = found.clone();
    coded[0].0.push('X');
    for (name, verdict) in [
        ("line", error(&later)),
        ("twice", error(&twice)),
        ("code", error(&coded)),
        ("none", error(&[])),
        ("values", "[\"values\", [], [\"1\"]]".to_string()),
        ("open", "[\"open\", \"box\", []]".to_string()),
        ("crash", "[\"crash\", \"boom\"]".to_string()),
    ] {
        let ran = compared(name, &(same.clone() + &line(text, &verdict)), "", &[]);
        ran.failed();
        ran.says("programs: 2");
        ran.says("deviations: 1");
        if name == "none" {
            // It says what differs, so that one can look for it.
            let found: Vec<String> = found
                .iter()
                .map(|(code, line)| format!("{code} in line {line}"))
                .collect();
            ran.says(&format!(
                "small {text:?}: the model finds nothing, the engine {}",
                found.join(", ")
            ));
        }
    }
}

#[test]
fn a_stop_needs_its_line_in_the_list_only_where_the_model_is_determined() {
    let (text, reason) = a_stop();
    let determined = line(text, "[\"error\", [[\"E-X\", 1]]]");
    let open = line(text, "[\"open\", \"box\", []]");

    let ran = compared("listed", &determined, &format!("{reason} #7\n"), &[]);
    ran.passed();
    ran.says(&format!("{reason} #7: 1 / 0"));

    let ran = compared("unlisted", &determined.repeat(2), "", &[]);
    ran.failed();
    ran.says("deviations: 1");
    ran.says(&format!("{reason} (not in the list): 2 / 0"));
    assert!(
        ran.said.contains(&format!(
            "the engine stops for {reason:?}, which the list does not name, at 2 programs"
        )),
        "{}",
        ran.said
    );

    let ran = compared("undetermined", &open.repeat(2), "", &[]);
    ran.passed();
    ran.says(&format!("{reason} (not in the list): 0 / 2"));
    ran.says("the engine: says what the model says 0, stops 2, gives nothing else where the model is not determined 0");

    let both = determined + &open;
    compared("both", &both, &format!("{reason} #7\n"), &[]).passed();
    let ran = compared("unused", &both, &format!("{reason} #7\nnever #8\n"), &[]);
    ran.failed();
    ran.says("never #8: 0 / 0  the engine stops here nowhere: strike the line");
}

#[test]
fn it_counts_every_deviation_and_shows_the_first_twenty() {
    let (text, _) = an_error();
    let wrong = line(text, &error(&[]));
    for (count, more) in [
        (20, None),
        (21, Some("and 1 more")),
        (23, Some("and 3 more")),
    ] {
        let ran = compared(&format!("many{count}"), &wrong.repeat(count), "", &[]);
        ran.failed();
        ran.says(&format!("deviations: {count}"));
        let shown = ran
            .said
            .lines()
            .filter(|l| l.starts_with("  small \""))
            .count();
        assert_eq!(shown, 20, "{}", ran.said);
        match more {
            Some(more) => ran.says(more),
            None => assert!(!ran.said.contains(" more"), "{}", ran.said),
        }
    }
}

#[test]
fn a_report_says_the_same_and_fails_at_nothing() {
    let (text, found) = an_error();
    let wrong = line(text, &error(&[]));
    let failed = compared("strict", &wrong, "", &[]);
    failed.failed();
    let report = compared("report", &wrong, "", &["--report"]);
    assert_eq!((report.code, &report.said), (Some(0), &failed.said));
    compared("fine", &line(text, &error(&found)), "", &["--report"]).passed();
}

#[test]
fn what_it_cannot_read_is_no_pass() {
    let (text, found) = an_error();
    let same = line(text, &error(&found));
    for (name, lines, stops) in [
        ("empty", "", ""),
        ("broken", "[1", ""),
        ("later", &*(same.clone() + "[]\n"), ""),
        ("stops", &same, "no issue\n"),
    ] {
        let ran = compared(name, lines, stops, &[]);
        assert_ne!(ran.code, Some(0), "{name}: {}", ran.said);
        assert_ne!(ran.last(), "Result: ok", "{name}: {}", ran.said);
    }

    let ran = compared("nothing", "", "", &[]);
    ran.failed();
    ran.says("no program was compared");
    let ran = compared("something", &same, "", &[]);
    assert!(!ran.said.contains("no program"), "{}", ran.said);
    // A verdict is read by its kind, not by its shape alone.
    for verdict in [
        "[\"maybe\", []]",
        "[\"maybe\", [], [\"1\"]]",
        "[\"maybe\", [], [\"1\"], [[]]]",
        "[\"maybe\", \"box\", []]",
        "[\"maybe\", \"boom\"]",
    ] {
        let ran = compared("kind", &line(text, verdict), "", &[]);
        assert_eq!((ran.code, ran.said.as_str()), (Some(2), ""), "{verdict}");
    }

    let verdicts = file("usage.jsonl", &same);
    let verdicts = verdicts.to_str().unwrap();
    let stops = file("usage.stops", "");
    let stops = stops.to_str().unwrap();
    for args in [
        &[][..],
        &["--stops", stops],
        &[verdicts, verdicts],
        &[verdicts, "--other"],
        &["--other"],
        &["no such file", "--stops", stops],
        &[verdicts, "--stops", "no such file"],
        &[verdicts, "--stops", stops, "--stops"],
    ] {
        let ran = program(args);
        assert_eq!(
            (ran.code, ran.said.as_str()),
            (Some(2), ""),
            "{args:?}: {}",
            ran.said
        );
    }
}

/// Without `--stops` it takes the list that stands beside it, `stops.txt`.
#[test]
fn it_takes_its_own_list_of_reasons() {
    let (text, found) = an_error();
    let verdicts = file("own.jsonl", &line(text, &error(&found)));
    let own = concat!(env!("CARGO_MANIFEST_DIR"), "/stops.txt");
    let verdicts = verdicts.to_str().unwrap();
    let (alone, named) = (program(&[verdicts]), program(&[verdicts, "--stops", own]));
    alone.says("programs: 1");
    assert_eq!((alone.code, &alone.said), (named.code, &named.said));
}
