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
    let texts = programs().into_iter().map(|(_, text)| text);
    texts.filter(|text| text.contains("(Control ")).collect()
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
    let uses = "\n(use pult)";
    assert_eq!(
        learns(&modules(uses, desk, "")),
        modules(uses, &format!("(Bindings pult{entry})"), "")
    );
    // The module `pult` does not use that of the Control.
    let taken = "(Bindings nebenan (Bind (midi-cc 7) weg))";
    let after = learns(&modules(uses, "", taken));
    assert!(after.contains(&format!("{W}\n{own}")), "{after}");
    assert!(after.ends_with("(Bindings nebenan)"), "{after}");
    // That of the Control comes first, also where another one stands before it.
    let both = |line: &str| {
        let used = format!("(module regler)\n{W}\n(Bindings q{line})");
        format!("(module haupt)\n(use regler)\n(Bindings p)\n(control w)\n;; ---\n{used}")
    };
    assert_eq!(learns(&both("")), both(entry));
    // It sees it now.
    let sees = |other: &str| modules(uses, "", &format!("(use regler)\n{other}"));
    let after = "(Bindings nebenan (Bind (midi-cc 7) w))";
    assert_eq!(learns(&sees(taken)), sees(after));
    assert_eq!(
        turned_by(W, "v", Some(7)),
        Err(Refusal::Definition("v".to_string()))
    );
    let versions = format!("{W}\n;; ===\n{W}");
    assert_eq!(turned_by(&versions, "w", Some(7)), Err(Refusal::Several));
}

/// MOD-33: what stands in a module that no `use` reaches is no part of the program. Nothing there changes, and nothing there
/// gets a line.
#[test]
fn a_module_that_nothing_reaches_stays_as_it_is() {
    for other in [
        "",
        "(Bindings nebenan)",
        "(Bindings nebenan (Bind (midi-cc 7) h))",
        "(Bindings nebenan (Bind (midi-cc 1) w))",
    ] {
        let modules = |own: &str| {
            let main = "(module haupt)\n(use regler)\n(control w)\n;; ---";
            let used = format!("(module regler)\n{W}{own}\n;; ---");
            format!("{main}\n{used}\n(module pult)\n(use regler)\n{H}\n{other}")
        };
        let after = modules("\n(Bindings desk\n  (Bind (midi-cc 7) w))");
        assert_eq!(learns(&modules("")), after);
        let off = turned_by(&after, "w", None).unwrap().text;
        assert_eq!(off, modules("\n(Bindings desk)"));
        let unreached = turned_by(&after, "h", Some(9));
        assert_eq!(unreached, Err(Refusal::Definition("h".to_string())));
    }
}

/// A module that sees the Control behind a prefix alone (MOD-20) names it so. The change then stays in one module, and so in
/// one file.
#[test]
fn it_is_named_as_its_module_sees_it() {
    let modules = |line: &str| {
        let main = format!("(module haupt)\n(use regler :as r)\n(Bindings pult{line})");
        format!("{main}\n[(control r/w) (control r/h)]\n;; ---\n(module regler)\n{W}\n{H}")
    };
    for (before, after) in [
        ("", "\n  (Bind (midi-cc 7) r/w)"),
        (" (Bind (midi-cc 7) r/h)", " (Bind (midi-cc 7) r/w)"),
        (" (Bind (midi-cc 1) r/w)", " (Bind (midi-cc 7) r/w)"),
    ] {
        assert_eq!(learns(&modules(before)), modules(after));
        assert_eq!(
            turned_by(&modules(after), "w", None).unwrap().text,
            modules("")
        );
    }
}

/// A declaration can also be written as a chain (DEFOP-31): its lines are lines like any other, and its Control is one.
#[test]
fn a_chain_declares_as_well() {
    let program = |controls: &str, a: &str, b: &str| {
        let desks = format!("(Bindings a{a})\n(|> b (Bindings{b}))");
        format!("{controls}\n{desks}\n[(control w) (control h)]")
    };
    let key = " (Bind (key :a) (Panic))";
    let both = format!("{W}\n{H}");
    let of = |a: &str, b: &str| program(&both, a, b);
    let says = |number: u8, name: &str| format!(" (Bind (midi-cc {number}) {name})");
    // The control has moved another one there, and now another one moves that.
    let taken = of(&says(1, "w"), &says(7, "h"));
    assert_eq!(learns(&taken), of(&says(7, "w"), ""));
    let own = of(key, &says(7, "h"));
    let change = |number| turned_by(&own, "h", number).unwrap().text;
    assert_eq!(change(Some(9)), of(key, &says(9, "h")));
    assert_eq!(change(None), of(key, ""));
    assert_eq!(learns(&own), of(key, &says(7, "w")));
    // The Control is a chain.
    let chain = format!("(|> w (Control :default 0.0 :range [0 1]))\n{H}");
    let of = |a: &str| program(&chain, a, key);
    assert_eq!(learns(&of(&says(1, "w"))), of(&says(7, "w")));
    assert_eq!(
        turned_by(&of(&says(1, "w")), "w", None).unwrap().text,
        of("")
    );
    let alone = "(|> w (Control :default 0.0 :range [0 1])) ; how wild\n(control w)";
    let desk = "(Bindings desk\n  (Bind (midi-cc 7) w))";
    assert_eq!(
        learns(alone),
        alone.replace("wild\n", &format!("wild\n{desk}\n"))
    );
}

/// Where a line of a script below the program plays a control of the desk (ADR-0091), that has to stay: the program would
/// stop at the line otherwise.
#[test]
fn what_a_script_plays_stays() {
    let program = |lines: &str| {
        let desk = format!("(Bindings pult {lines})");
        format!("{W}\n{H}\n{desk}\n(control w)\n;; @ 1 pult (midi-cc 1) 0.5 ; halb")
    };
    let read = Err(Refusal::Read("pult (midi-cc 1)".to_string()));
    let own = program("(Bind (midi-cc 1) w)");
    assert_eq!(turned_by(&own, "w", Some(7)), read);
    assert_eq!(turned_by(&own, "w", None), read);
    // It plays another Control then.
    assert_eq!(
        turned_by(&own, "h", Some(1)).unwrap().text,
        program("(Bind (midi-cc 1) h)")
    );
    let other = program("(Bind (midi-cc 1) h)\n  (Bind (midi-cc 2) w)");
    assert_eq!(
        learns(&other),
        program("(Bind (midi-cc 1) h)\n  (Bind (midi-cc 7) w)")
    );
}

/// A comment behind a line that goes stays where it is, unless it would divide the text into two modules there or be a line
/// of a script.
#[test]
fn a_comment_divides_nothing() {
    let program = |comment: &str| {
        let lines = format!("(Bind (midi-cc 7) h) {comment}\n  (Bind (midi-cc 1) w)");
        format!("{W}\n{H}\n(Bindings pult\n  {lines})\n(control w)")
    };
    let after = learns(&program("; oben links"));
    assert!(
        after.contains("; oben links\n  (Bind (midi-cc 7) w))"),
        "{after}"
    );
    for comment in [";; ---", ";; ===", ";; @ 1 w 0.5"] {
        let program = program(comment).replace("pult", "pult ; Pult");
        assert_eq!(turned_by(&program, "h", None), Err(Refusal::Divides));
        // Where the other line goes, it stays behind one.
        let beside = format!("(Bind (midi-cc 7) w) {comment}");
        assert!(learns(&program).contains(&beside));
    }
}

fn codes(findings: Vec<Finding>) -> Vec<String> {
    let mut codes: Vec<String> = findings.iter().map(|of| of.code.to_string()).collect();
    codes.sort();
    codes
}

/// In each program of the specification each Control that a control of MIDI can move is moved by it then, by that one alone,
/// and by none once that is taken off; the others are moved as before, and nothing new is wrong. Only what a script plays
/// stays.
#[test]
fn a_program_stays_right() {
    let movable = |text: &str| Movable::of(&Program::new(text), &Faces::default());
    // A line that waits for a control changes nothing of what the program gives.
    let gives = |text: &str| match run(&Program::new(text), &Recording::ticks(2)) {
        Outcome::Error { findings } | Outcome::Stop { findings, .. } => (codes(findings), None),
        Outcome::Values { findings, ticks } => (codes(findings), Some(format!("{ticks:?}"))),
    };
    let mut count = [0; 4];
    let is_played = |text: &str, why: Refusal| {
        let lines = text.lines().filter(|line| line.starts_with(";; @"));
        let mut lines = lines.map(|line| line.contains(" (midi-cc "));
        assert!(lines.any(|of| of), "{why}\n{text}");
        assert!(matches!(why, Refusal::Read(_)), "{why}\n{text}");
        1
    };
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
                let change = match change {
                    Ok(change) => change,
                    Err(why) => {
                        count[3] += is_played(&text, why);
                        continue;
                    }
                };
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
                let off = match turned_by(after, &control.name, None) {
                    Ok(off) => off,
                    Err(why) => {
                        count[3] += is_played(after, why);
                        continue;
                    }
                };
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
