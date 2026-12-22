//! Relations every answer of the engine keeps, whatever the program (AGENTS.md rule 30). What a
//! program gives is not stated here; the comparison with the model judges that.

use fugator::{Input, Outcome, Program, Recording, run};

/// Texts of every sort, well formed or not, so that no answer depends on the text being a program.
const TEXTS: &[&str] = &[
    "",
    "1",
    "(+ 1 2.5)",
    "(not 1)",
    "(< (/ 1 0) 0)",
    "(+ 1\n true)",
    "(",
    ")",
    "(let [n (+ (prev n 0) 1)] n)",
    "\u{0}\u{d}\"",
    ";; ---\n(module m)",
    "((((((((((",
];

/// ZS-10: the same tick, given the same program and the same inputs, gives the same answer again.
#[test]
fn the_same_run_gives_the_same_answer_again() {
    for text in TEXTS {
        for ticks in [0, 1, 4] {
            let program = Program::new(text);
            assert_eq!(
                run(&program, &Recording::ticks(ticks)),
                run(&program, &Recording::ticks(ticks)),
                "{text:?}, {ticks} ticks"
            );
        }
    }
}

/// TICK-01: one value for each tick of main, so values come as many as the recording has ticks.
#[test]
fn values_come_one_for_each_tick() {
    for text in TEXTS {
        for ticks in [0, 1, 4] {
            if let Outcome::Values { ticks: given, .. } =
                run(&Program::new(text), &Recording::ticks(ticks))
            {
                assert_eq!(given.len(), ticks, "{text:?}");
            }
        }
    }
}

/// ADR-0054 sentences 2 and 3: an error comes without values, and values come without an error.
#[test]
fn errors_and_values_exclude_each_other() {
    for text in TEXTS {
        match run(&Program::new(text), &Recording::ticks(4)) {
            Outcome::Error { findings } => {
                assert!(findings.iter().any(|f| f.is_error()), "{text:?}")
            }
            Outcome::Values { findings, .. } => {
                assert!(!findings.iter().any(|f| f.is_error()), "{text:?}")
            }
            Outcome::Stop { reason, .. } => {
                assert!(!reason.is_empty() && !reason.contains(" #"), "{text:?}")
            }
        }
    }
}

#[test]
fn a_recording_keeps_its_inputs_in_order() {
    let mut recording = Recording::ticks(2);
    recording.push(Input::Tick);
    assert_eq!(recording.inputs(), &[Input::Tick, Input::Tick, Input::Tick]);
    assert_eq!(Recording::default().inputs(), &[]);
}
