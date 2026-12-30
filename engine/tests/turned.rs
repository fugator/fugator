//! Which control of MIDI moves a Control, written into the text (`fugator::edit::turned_by`, CUE-39), over the programs of
//! the specification.

use fugator::edit::{Refusal, turned_by};
use fugator::movable::Movable;
use fugator::typeface::Faces;
use fugator::{Finding, Outcome, Program, Recording, run};
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// The text after `;` stands there where the control 7 moves `w` from now on.
fn learns(text: &str) -> String {
    turned_by(text, "w", Some(7)).unwrap().text
}

/// The programs of the specification with a Control.
fn with_controls() -> Vec<String> {
    let mut programs = programs();
    programs.retain(|text| text.contains("(Control "));
    programs
}

const W: &str = "(Control w :default 0.0 :range [0 1])";
const H: &str = "(Control h :default 0.0 :range [0 1])";

/// The first line of a program with this stands behind its Controls, in a declaration of its own, and the next one beside it
/// as that stands beside those before.
#[test]
fn a_new_line_stands_beside_the_others() {
    let after = learns(&format!(
        "{W} ; how wild\n{H}\n\n(+ (control w) (control h))"
    ));
    let desk = "(Bindings desk\n  (Bind (midi-cc 7) w))";
    let expected = format!("{W} ; how wild\n{H}\n{desk}\n\n(+ (control w) (control h))");
    assert_eq!(after, expected);
    // The name is one that nothing has.
    let after = learns(&format!("{W}\n(let [desk 1.0] (* desk (control w)))"));
    assert!(
        after.contains("(Bindings desk-2\n  (Bind (midi-cc 7) w))"),
        "{after}"
    );
    for (before, after) in [
        ("(Bindings pult)", "(Bindings pult\n  (Bind (midi-cc 7) w))"),
        (
            "(Bindings pult\n  (Bind (key :a) (Panic)))",
            "(Bindings pult\n  (Bind (key :a) (Panic))\n  (Bind (midi-cc 7) w))",
        ),
        (
            "(Bindings pult (Bind (key :a) (Panic)) ; dark\n  )",
            "(Bindings pult (Bind (key :a) (Panic)) ; dark\n               (Bind (midi-cc 7) w)\n  )",
        ),
        (
            "(Bindings pult (Bind (key :a) (Panic)))\n(Bindings zweites)",
            "(Bindings pult (Bind (key :a) (Panic)) (Bind (midi-cc 7) w))\n(Bindings zweites)",
        ),
    ] {
        let [before, after] = [before, after].map(|desk| format!("{W}\n{desk}\n(control w)"));
        assert_eq!(learns(&before), after);
    }
}

/// The two belong only to each other then: no control moves two, and none of the others moves this one.
#[test]
fn a_control_and_a_fader_belong_to_each_other() {
    for (before, after) in [
        // Another control has moved it.
        ("(Bind (midi-cc 1) w)", "(Bind (midi-cc 7) w)"),
        ("(Bind (midi-cc 007) w)", "(Bind (midi-cc 007) w)"),
        (
            "(Bind (midi-cc 1) w) (Bind (midi-cc 2) w)",
            "(Bind (midi-cc 7) w)",
        ),
        (
            "(Bind (midi-cc 1) w) (Bind (midi-cc 7) w)",
            "(Bind (midi-cc 7) w)",
        ),
        // This one has moved another one.
        ("(Bind (midi-cc 7) h)", "(Bind (midi-cc 7) w)"),
        (
            "(Bind (midi-cc 7) h) (Bind (midi-cc 1) w)",
            "(Bind (midi-cc 7) w)",
        ),
        (
            "(Bind (midi-cc 1) w) (Bind (midi-cc 7) h)",
            "(Bind (midi-cc 7) w)",
        ),
        // One that names nothing.
        (
            "(Bind (midi-cc 7) weg) (Bind (key :a) (Panic))",
            "(Bind (midi-cc 7) w) (Bind (key :a) (Panic))",
        ),
        // The others stay.
        (
            "(Bind (midi-cc 1) h) (Bind (midi-cc 2) w)",
            "(Bind (midi-cc 1) h) (Bind (midi-cc 7) w)",
        ),
    ] {
        let [before, after] =
            [before, after].map(|binds| format!("{W}\n{H}\n(Bindings pult {binds})\n1.0"));
        assert_eq!(learns(&before), after);
    }
    let bound = format!("{W}\n(Bindings pult\n  (Bind (midi-cc 7) w))\n(control w)");
    let change = turned_by(&bound, "w", Some(7)).unwrap();
    assert!(change.splices.is_empty() && change.text == bound);
    assert_eq!(
        turned_by(&bound, "w", None).unwrap().text,
        format!("{W}\n(Bindings pult)\n(control w)")
    );
}

/// CUE-44: what stands in a `Bindings` has to see the Control, so where no module with one does, that of the Control gets
/// its own.
#[test]
fn the_line_stands_where_the_name_is_seen() {
    let modules = |used: &str, desk: &str, other: &str| {
        let main = format!("(module haupt)\n(use regler){used}\n{desk}\n(control w)");
        format!("{main}\n;; ---\n(module regler)\n{W}\n;; ---\n(module pult)\n{other}")
    };
    let entry = "\n  (Bind (midi-cc 7) w)";
    let (desk, own) = ("(Bindings pult)", "(Bindings desk\n  (Bind (midi-cc 7) w))");
    assert_eq!(
        learns(&modules("", desk, "")),
        modules("", &format!("(Bindings pult{entry})"), "")
    );
    // The module `pult` does not use that of the Control.
    let after = modules("", "", "(Bindings nebenan (Bind (midi-cc 7) weg))");
    let after = learns(&after);
    assert!(after.contains(&format!("{W}\n{own}")), "{after}");
    assert!(after.ends_with("(Bindings nebenan)"), "{after}");
    assert_eq!(
        turned_by(W, "v", Some(7)),
        Err(Refusal::Definition("v".to_string()))
    );
    let versions = format!("{W}\n;; ===\n{W}");
    assert_eq!(turned_by(&versions, "w", Some(7)), Err(Refusal::Several));
}

fn codes(findings: Vec<Finding>) -> Vec<String> {
    let mut codes: Vec<String> = findings.iter().map(|of| of.code.to_string()).collect();
    codes.sort();
    codes
}

/// In each program of the specification each Control that a control of MIDI can move is moved by it then, by that one alone,
/// and by none once that is taken off; the others are moved as before, and nothing new is wrong.
#[test]
fn a_program_stays_right() {
    let movable = |text: &str| Movable::of(&Program::new(text), &Faces::default());
    // A line that waits for a control changes nothing of what the program gives.
    let gives = |text: &str| match run(&Program::new(text), &Recording::ticks(2)) {
        Outcome::Error { findings } | Outcome::Stop { findings, .. } => (codes(findings), None),
        Outcome::Values { findings, ticks } => (codes(findings), Some(format!("{ticks:?}"))),
    };
    let mut count = [0; 3];
    for text in with_controls() {
        let Some(before) = movable(&text) else {
            continue;
        };
        for (k, control) in before.controls.iter().enumerate() {
            let Some(own) = &control.turned_by else {
                continue;
            };
            for number in own
                .iter()
                .copied()
                .take(1)
                .chain([[1, 7, 127][count[0] % 3]])
            {
                let of = |change: &str| format!("{number} at {}: {change}\n{text}", control.name);
                let change = turned_by(&text, &control.name, Some(number));
                let change = change.unwrap_or_else(|why| panic!("{}", of(&why.to_string())));
                let after = &change.text;
                let now = movable(after).unwrap_or_else(|| panic!("{}", of(after)));
                assert_eq!(now.controls.len(), before.controls.len());
                for (j, (was, is)) in before.controls.iter().zip(&now.controls).enumerate() {
                    let mut expected = was.clone();
                    if let Some(by) = &mut expected.turned_by {
                        by.retain(|of| j != k && *of != number);
                        by.extend((j == k).then_some(number));
                    }
                    assert_eq!(*is, expected, "{}", of(after));
                }
                assert_eq!(now.keys, before.keys);
                assert_eq!(gives(after), gives(&text), "{}", of(after));
                // Once more, and nothing changes.
                let again = turned_by(after, &control.name, Some(number)).unwrap();
                assert!(again.splices.is_empty(), "{}", of(after));
                let off = turned_by(after, &control.name, None).unwrap();
                let free = movable(&off.text).unwrap();
                assert_eq!(
                    free.controls[k].turned_by,
                    Some(Vec::new()),
                    "{}",
                    of(&off.text)
                );
                assert_eq!(gives(&off.text), gives(&text), "{}", of(&off.text));
                count[0] += 1;
                count[1] += usize::from(!own.is_empty());
                count[2] += usize::from(text.contains("(module "));
            }
        }
    }
    assert!(count.iter().all(|of| *of > 0), "{count:?}");
}

/// Also in a program that is not whole or has an error it is one line that is written, or there is a reason why not, and it
/// brings no other error.
#[test]
fn a_broken_program_gets_no_worse() {
    let known = |text: &str| match run(&Program::new(text), &Recording::ticks(0)) {
        Outcome::Error { findings } | Outcome::Stop { findings, .. } => codes(findings),
        Outcome::Values { findings, .. } => codes(findings),
    };
    let (mut written, mut refused) = (0, 0);
    for text in with_controls() {
        if Movable::of(&Program::new(&text), &Faces::default()).is_some() {
            continue;
        }
        let declared = text.split("(Control ").skip(1);
        let names = declared.filter_map(|of| of.split([' ', ')', '\n']).next());
        for name in names.filter(|name| !name.is_empty()) {
            let Ok(change) = turned_by(&text, name, Some(7)) else {
                refused += 1;
                continue;
            };
            let (mut before, mut left) = (known(&text), Vec::new());
            for code in known(&change.text) {
                match before.iter().position(|of| *of == code) {
                    Some(at) => _ = before.swap_remove(at),
                    None => left.push(code),
                }
            }
            assert!(left.is_empty(), "{left:?} in\n{}", change.text);
            written += 1;
        }
    }
    assert!(written > 0 && refused > 0, "{written} {refused}");
}
