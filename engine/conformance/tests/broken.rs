//! What the comparison does where the model gives no verdict on a program: it failed itself, or a
//! damaged copy was left out. This runs the finished program on answers of the model made up here;
//! what the engine says to the text does not matter, only that it does not panic (AGENTS.md rule 30).

use std::path::PathBuf;
use std::process::Command;

const CRASH: &str = r#"["crash", "KeyError in some_function: 'x: y'"]"#;
const LEFT_OUT: &str = r#"["left out", "more than 10 seconds"]"#;

/// Whether the comparison passes on one program of this source with this answer of the model, with
/// no reason to stop listed and these crashes, and what it printed.
fn compared(name: &str, source: &str, verdict: &str, crashes: &str) -> (bool, String) {
    let file = |kind: &str, text: &str| -> PathBuf {
        let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("broken-{name}-{kind}"));
        std::fs::write(&path, text).expect("the folder for tests can be written");
        path
    };
    let line = format!("[\"{source}\", \"(\", null, 4, null, {verdict}]\n");
    let ran = Command::new(env!("CARGO_BIN_EXE_conformance"))
        .arg(file("verdicts", &line))
        .arg("--stops")
        .arg(file("stops", ""))
        .arg("--crashes")
        .arg(file("crashes", crashes))
        .arg("--device")
        .arg(file("device", ""))
        .output()
        .expect("the comparison starts");
    let said = String::from_utf8_lossy(&ran.stdout).into_owned();
    let passed = ran.status.code() == Some(0);
    let last = if passed { "Result: ok" } else { "Result: FAIL" };
    assert_eq!(said.lines().last(), Some(last), "{said}");
    (passed, said)
}

#[test]
fn a_crash_of_the_list_holds_at_a_broken_program() {
    for source in ["damaged", "kept"] {
        let name = format!("listed-{source}");
        let (passed, said) = compared(&name, source, CRASH, "KeyError in some_function #1\n");
        assert!(passed, "{said}");
        assert!(
            said.contains("  KeyError in some_function #1: 1\n"),
            "{said}"
        );
    }
}

#[test]
fn a_crash_that_is_not_in_the_list_fails() {
    let (passed, said) = compared("unlisted", "damaged", CRASH, "");
    assert!(!passed, "{said}");
    assert!(
        said.contains("KeyError in some_function (not in the list): 1"),
        "{said}"
    );
}

#[test]
fn a_crash_at_a_whole_program_fails_whatever_the_list_says() {
    for source in ["examples", "small", "korpus"] {
        let name = format!("whole-{source}");
        let (passed, said) = compared(&name, source, CRASH, "KeyError in some_function #1\n");
        assert!(!passed, "{said}");
        assert!(said.contains("the model fails on the program"), "{said}");
    }
}

/// PORT-22, SRC-33: where the model refuses a line of a script, it has not failed, and the program is compared.
#[test]
fn a_line_that_is_refused_is_compared_at_every_program() {
    for source in ["damaged", "kept", "examples"] {
        let name = format!("refused-{source}");
        // What the engine finds in the text is no word on the script, unless the model finds it, too.
        let refused = |found| format!(r#"["refused", 1, "none", [{found}], null]"#);
        let (passed, said) = compared(&name, source, &refused(""), "");
        assert!(!passed, "{said}");
        assert!(said.contains("the model gives refused 1"), "{said}");
        assert!(said.contains("does not refuse line 1"), "{said}");
        let (passed, said) = compared(&name, source, &refused(r#"["E-READ-01", 1]"#), "");
        assert!(passed, "{said}");
    }
}

#[test]
fn only_a_damaged_copy_may_be_left_out_and_it_is_counted() {
    let (passed, said) = compared("left-out", "damaged", LEFT_OUT, "");
    assert!(passed, "{said}");
    assert!(
        said.contains("damaged: the model gives left out 1"),
        "{said}"
    );
    for source in ["kept", "examples", "small", "korpus"] {
        let (passed, said) = compared(&format!("left-out-{source}"), source, LEFT_OUT, "");
        assert!(!passed, "{said}");
    }
}

#[test]
fn a_wrong_argument_is_no_pass() {
    let good = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("broken-arguments");
    std::fs::write(
        &good,
        format!("[\"damaged\", \"(\", null, 4, null, {LEFT_OUT}]\n"),
    )
    .expect("the folder for tests can be written");
    let good = good
        .to_str()
        .expect("the folder for tests has a name in Unicode");
    for args in [
        &[][..],
        &["--report"],
        &[good, "--report", "--stops"],
        &[good, "--report", "--crashes"],
        &[good, "--report", "--device"],
        &["missing", "--report", "--other", good],
        &["missing", "--report", good],
        &[good, "--report", "--report"],
        &["missing", "--stops", good, "--stops", good, "--report"],
        &["missing", "--crashes", good, "--crashes", good, "--report"],
        &["missing", "--device", good, "--device", good, "--report"],
    ] {
        let ran = Command::new(env!("CARGO_BIN_EXE_conformance"))
            .args(args)
            .output()
            .expect("the comparison starts");
        assert_eq!(ran.status.code(), Some(2), "{args:?}");
        assert!(ran.stdout.is_empty(), "{args:?}");
    }
}
