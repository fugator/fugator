//! What is unfinished in a program: how `fugator::unfinished` lists it (HOLE-02), and that outside of `develop` nothing
//! that goes out hangs on it (MATCH-08). What a place expects is not stated here (AGENTS.md rule 30): what the list says
//! is held against what the checker says of the same program without the hole.

use std::ops::ControlFlow;

use fugator::mode::Mode;
use fugator::play::{Change, Host, Incoming, New, UNFINISHED, play};
use fugator::unfinished::{Expected, Lacking, Unfinished, unfinished};
use fugator::{Finding, Outcome, Program, Recording, Size, Tick, run};

const SIZE: Size = Size::Of(3, 2);

fn program(text: &str) -> Program<'_> {
    Program { text, size: SIZE }
}

fn listed(text: &str) -> Vec<Unfinished> {
    unfinished(&program(text)).unwrap_or_else(|reason| panic!("{reason}: {text}"))
}

/// Whether the program computes without an error.
fn is_right(text: &str) -> bool {
    match run(&program(text), &Recording::ticks(1)) {
        Outcome::Error { .. } => false,
        Outcome::Values { .. } => true,
        Outcome::Stop { reason, .. } => panic!("{reason}: {text}"),
    }
}

/// An expression of each type that the programs here expect somewhere.
const OF_A_TYPE: [(&str, &str); 5] = [
    ("Int", "(count [1])"),
    ("Float", "0.5"),
    ("Bool", "true"),
    ("String", "\"a\""),
    ("(List Int)", "[1 2]"),
];

#[test]
fn what_a_hole_expects_is_what_fits_there() {
    // HOLE-02, TYPE-06, TYPE-35: also over a name, at a port and at a call.
    let all = [
        "(+ (count [1]) _)",
        "(= 0.5 _)",
        "(if _ 1 2)",
        "(if true \"b\" _)",
        "(let [x _] (+ x 0.5))",
        "(let [x _\n      y x]\n  (+ y (count [1])))",
        "(defop f [(s String) (n Int)] -> Int n)\n(f _ 1)",
        "(defop f [(s String) (n Int)] -> Int n)\n(f \"b\" _)",
        "(defop f [(n Int)] -> Bool _)\n(f 1)",
        "(defisland a :tick 60 :out [(n Int :init 0)] (send _ -> n))\n(port a n)",
        "(defisland a :tick 60 :out [(n Int :init _)] (send 1 -> n))\n(port a n)",
        "(send _ -> p)\n(send 1.5 -> p)\n(port main p :init 0.0)",
        "(take [3] _)",
        "(prev (count [1]) _)",
        "(defenum Light (On) (Off))\n(match (On) ((On) (count [1])) ((Off) _))",
        "(defrecord Named (a Int) (b String))\n(let [of (Named :a 1 :b _)] of.a)",
    ];
    for text in all {
        let [Unfinished { what, .. }] = &listed(text)[..] else {
            panic!("not one hole: {text}");
        };
        let Lacking::Expression(Expected::Type(expected)) = what else {
            panic!("{what}: {text}");
        };
        let mut fits = 0;
        for (of, expression) in OF_A_TYPE {
            let filled = text.replacen('_', expression, 1);
            assert_eq!(listed(&filled), [], "{filled}");
            assert_eq!(is_right(&filled), of == expected, "{expected}: {filled}");
            fits += usize::from(of == expected);
        }
        assert_eq!(fits, 1, "{expected}: {text}");
    }
}

#[test]
fn a_hole_of_any_type_takes_each() {
    // HOLE-02, TYPE-35: where nothing expects a type.
    for text in [
        "_",
        "(let [x _] 1)",
        "(let [f (fn [x] x)] (f _))",
        "(= _ _)",
    ] {
        for of in listed(text) {
            assert_eq!(of.what, Lacking::Expression(Expected::Anything), "{text}");
        }
        for (_, expression) in OF_A_TYPE {
            assert!(
                is_right(&text.replace('_', expression)),
                "{text}: {expression}"
            );
        }
    }
}

#[test]
fn a_hole_at_the_head_of_a_call_expects_what_the_call_gives() {
    // HOLE-02, HOLE-03: as a hole in the place of the call.
    for (call, place) in [("(+ 1 (_ 2 3))", "(+ 1 _)"), ("(_ 2)", "_")] {
        let (head, whole) = (listed(call), listed(place));
        let expected = |of: &Lacking| match of {
            Lacking::Expression(of) | Lacking::Operator(of) => of.clone(),
            other => panic!("{other}: {call}"),
        };
        assert!(matches!(
            head[..],
            [Unfinished {
                what: Lacking::Operator(_),
                ..
            }]
        ));
        assert_eq!(expected(&head[0].what), expected(&whole[0].what), "{call}");
    }
}

#[test]
fn what_must_stand_in_the_text_is_no_expression() {
    // HOLE-05: a name of the type does not do there, and where a binding hides the form it is a call like any other.
    let text = "(every _ 1)";
    let what = listed(text).remove(0).what;
    assert!(matches!(what, Lacking::Expression(Expected::Written(_))));
    assert!(!is_right(&format!(
        "(let [n 2] {})",
        text.replace('_', "n")
    )));
    assert!(is_right(&text.replace('_', "2")));
    let what = listed(&format!("(let [every (fn [n x] x)] {text})"))
        .remove(0)
        .what;
    assert_eq!(what, Lacking::Expression(Expected::Anything));
}

#[test]
fn a_branch_for_each_missing_case_finishes_a_form() {
    // MATCH-06, FADE-12: also for cases inside of others.
    let types = "(defenum Light (On) (Off) (Dim (by Int)))\n\
                 (defenum Lamp (Left (of Light)) (Right (of Light)))\n";
    let all = [
        ("(match (On) ((Off) 1.0)", ")"),
        ("(match (Dim 2) ((Dim n) 1.0)", ")"),
        ("(match (Left (On)) ((Left (On)) 1.0) ((Right _) 1.0)", ")"),
        ("(xfade (On) :time 1.0 ((On) 1.0)", ")"),
    ];
    for (form, end) in all {
        let text = format!("{types}{form}{end}");
        let found = listed(&text);
        let [
            Unfinished {
                line: 3,
                what: Lacking::Branches { cases, .. },
            },
        ] = &found[..]
        else {
            panic!("{found:?}: {text}");
        };
        // What stands for a part of a case is a pattern too.
        let branches: String = cases.iter().map(|case| format!(" ({case} 0.0)")).collect();
        let whole = format!("{types}{form}{branches}{end}");
        assert_eq!(listed(&whole), [], "{whole}");
        assert!(is_right(&whole), "{whole}");
    }
}

#[test]
fn the_list_is_in_the_order_of_the_lines() {
    // HOLE-02: a line with two holes stands there twice, and an error beside them changes nothing.
    let text = "(let [a _]\n  (+ _ (if 1 _\n    _)))";
    let lines: Vec<u32> = listed(text).iter().map(|of| of.line).collect();
    assert_eq!(lines, [1, 2, 2, 3]);
    assert!(!is_right(text));
    assert_eq!(listed(&text.replacen("if 1", "if true", 1)), listed(text));
}

/// A host in this mode, without a clock, and what becomes of the version that it gives after the first ticks.
struct Performs<'n> {
    mode: Mode,
    new: Option<&'n str>,
    changed: Option<Result<(), String>>,
}

impl Host for Performs<'_> {
    fn mode(&self) -> Mode {
        self.mode
    }

    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        (k < 6).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, line: &str, _: Result<(), &'static str>) {
        panic!("nothing came in: {line}");
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    fn changes(&mut self) -> Option<New> {
        let text = self.new.take()?.to_string();
        Some(New {
            text,
            confirm: true,
        })
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        self.changed = Some(match change {
            Change::Swapped { .. } => Ok(()),
            Change::Loses | Change::Wrong => panic!("{change:?}"),
            Change::Kept { reason, .. } => Err(reason.to_string()),
        });
    }
}

const ELSEWHERE: [Mode; 3] = [Mode::Rehearsal, Mode::Show, Mode::Installation];

/// Plays a program in this mode; where it may not perform there, the line of what is unfinished.
fn performs(text: &str, mode: Mode) -> Result<(), u32> {
    let mut host = Performs {
        mode,
        new: None,
        changed: None,
    };
    match play(&program(text), None, &mut host) {
        Outcome::Values { .. } => Ok(()),
        Outcome::Stop { reason, at, .. } if reason == UNFINISHED => Err(at.unwrap().line),
        other => panic!("{other:?}: {text}"),
    }
}

/// Holds it against each mode: whether it performs elsewhere than in `develop`, and if not, the line that is why.
fn elsewhere(text: &str, expected: Result<(), u32>) {
    assert!(!listed(text).is_empty(), "nothing is unfinished: {text}");
    assert_eq!(performs(text, Mode::Develop), Ok(()), "{text}");
    for mode in ELSEWHERE {
        assert_eq!(performs(text, mode), expected, "{mode:?}: {text}");
    }
}

/// Definitions for the programs below, in one line.
const TYPES: &str = "(defenum Mood (Calm) (Wild) (Off))";

#[test]
fn elsewhere_than_in_develop_no_output_hangs_on_something_unfinished() {
    // MATCH-08, with what it says of a hole.
    let all = [
        // The value itself, also where no tick needs the hole, over names, and in what is called.
        ("(send _ -> p)", 2),
        ("(send (+ 1 _) -> p)", 2),
        ("(send (if true 1 _) -> p)", 2),
        ("(let [x _\n y (+ x 1)]\n (send y -> p))", 2),
        ("(let [f (fn [x]\n (+ x _))]\n (send (f 1) -> p))", 3),
        ("(defop f [(n Int)] -> Int\n (+ n _))\n(send (f 1) -> p)", 3),
        ("(defop f [(n Int)] -> Int 1)\n(send (f\n _) -> p)", 4),
        ("(send (prev _ 7) -> p)", 2),
        (
            "(send (match (catch _) ((Ok v) (+ v 1)) ((Err f) 2)) -> p)",
            2,
        ),
        // A form that lacks a case, whichever it is in a tick.
        (
            "(let [m (Calm)\n h (match m ((Calm) 0.0) ((Wild) 1.0))]\n (send h -> p))",
            3,
        ),
        (
            "(send (xfade (Calm) :time 1.0 ((Calm) 0.0) ((Wild) 1.0)) -> p)",
            2,
        ),
        // What decides whether anything goes out.
        ("(when _ (send 1 -> p))", 2),
        ("(every-when\n _ (send 1 -> p))", 3),
        ("(for-each [x _] (send 1 -> p))", 2),
        (
            "(match (Calm) ((Calm) (send 1 -> p)) ((Wild) (send 2 -> p)))",
            2,
        ),
        ("(sequence (send 1 -> p)\n (wait _)\n (send 2 -> p))", 3),
        ("(delay (do (send 1 -> p) 2)\n _)", 3),
        (
            "(iterate (do (send 1 -> p) (generate (rel 1.0) (fn [q] 1.0)))\n _ (fn [t i] t))",
            3,
        ),
        // The same around the call of an operator that sends, and in its arguments.
        (
            "(defop s [(x Float)] -> Unit (output main (fill (rel 1.0) x)))\n(when\n _ (s 0.5))",
            4,
        ),
        (
            "(defop s [(x Float)] -> Unit (output main (fill (rel 1.0) x)))\n(s\n _)",
            4,
        ),
        // A picture, and what is saved.
        ("(output main (generate (rel 1.0) (fn [p]\n _)))", 3),
        ("(output main (fill (rel\n _) 0.5))", 3),
        (
            "(Stored x :type Int :else 0)\n(when (< (stored x) 3) (Save x\n _))",
            4,
        ),
        // Another island, and what stands in a declaration.
        (
            "(defisland a :tick 60 :out [(n Int :init 0)]\n (send _ -> n))\n(port a n)",
            3,
        ),
        (
            "(defisland a :tick 60 :out [(n Int :init _)]\n (send 1 -> n))\n(port a n)",
            2,
        ),
        (
            "(Stored x :type Int :else (match (Calm) ((Calm) 1)))\n(send 1 -> p)",
            2,
        ),
    ];
    for (text, line) in all {
        elsewhere(&format!("{TYPES}\n{text}"), Err(line));
    }
}

#[test]
fn a_sequence_comes_to_what_goes_out_only_past_what_stands_before() {
    // MATCH-08 with STEP-05, STEP-30, STEP-31 and STEP-57: also through the forms that it goes through step by step.
    let all = [
        ("(sequence (do\n (wait _)\n (send 1 -> p)))", 3),
        ("(sequence (let [x 1]\n (wait _)\n (send x -> p)))", 3),
        ("(sequence (let [y\n _]\n (wait 0.0)\n (send 1 -> p)))", 3),
        ("(sequence (let [a\n (wait-for _)]\n (send 1 -> p)))", 3),
        (
            "(sequence\n (if true (do (wait\n _) (send 1 -> p)) (nothing)))",
            4,
        ),
        ("(sequence (when\n _ (do (wait 0.0) (send 1 -> p))))", 3),
        ("(sequence (|>\n (wait _) (do (send 1 -> p))))", 3),
        (
            "(sequence (repeat (send 1 -> p) (wait 0.0) (when\n _ (wait 0.0))))",
            3,
        ),
        (
            "(sequence (together (wait\n _) (wait 0.0)) (send 1 -> p))",
            3,
        ),
        (
            "(sequence (do\n (match (Wild) ((Calm) (wait 0.0))) (send 1 -> p)))",
            3,
        ),
        (
            "(sequence\n (match (Calm) ((Calm) (do (wait 0.0) (send 1 -> p)))))",
            3,
        ),
        // What it computes as a whole, it computes only once nothing in it lacks.
        ("(sequence (do (send 1 -> p)\n _))", 3),
        ("(sequence (do (when\n _ (nothing)) (send 1 -> p)))", 3),
        (
            "(sequence (let [y (do (when\n _ (nothing)) 2)] (wait 0.0) (send y -> p)))",
            3,
        ),
        (
            "(sequence (if (do (send 1 -> p)\n _) (wait 0.0) (nothing)))",
            3,
        ),
        // What lasts, it stands in until the end.
        ("(sequence (sequence (wait\n _)) (send 1 -> p))", 3),
        (
            "(sequence (reset-when\n _ (sequence (wait 0.0))) (send 1 -> p))",
            3,
        ),
        (
            "(defop s [] -> Unit (sequence (wait\n _)))\n(sequence (s) (send 1 -> p))",
            3,
        ),
        (
            "(defop s [(t Float)] -> Unit (sequence (wait t)))\n(sequence (s\n _) (send 1 -> p))",
            4,
        ),
        // What stands in a waiting step goes out until this ends.
        ("(sequence (stay (send 1 -> p) :for\n _))", 3),
        ("(sequence (stay (send 1 -> p) :until\n _))", 3),
        ("(sequence (wait (do (send 1 -> p)\n _)))", 3),
        ("(sequence (wait-for (do (send 1 -> p)\n _)))", 3),
        // What stands beside the sequence with which a step ends goes out until that ends (STEP-27, STEP-28), and what
        // stands in it again with each new begin.
        (
            "(sequence (reset-when false (send 1 -> p) (sequence (wait\n _))))",
            3,
        ),
        (
            "(sequence (reset-when (do (send 1 -> p) false) (sequence (wait\n _))))",
            3,
        ),
        (
            "(sequence (reset-when (pulse-every 2) (sequence (send 1 -> p) (wait\n _))))",
            3,
        ),
        (
            "(defop s [] -> Unit (output main (fill (rel 1.0) 0.5)) (sequence (wait\n _)))\n(sequence (s))",
            3,
        ),
        (
            "(defop s [(x Int)] -> Unit (sequence (wait\n _)))\n(sequence (s (do (send 1 -> p) 1)))",
            3,
        ),
        // Where no branch fits, it comes to the value again in the next tick (STEP-30).
        (
            "(sequence\n (match (do (send 1 -> p) (Wild)) ((Calm) (wait 0.0))))",
            3,
        ),
        (
            "(sequence\n (match (wait-for (do (send 1 -> p) (Some 1)) :timeout 0.02) ((None) (wait 0.0))))",
            3,
        ),
        // The value of one is that of the step in which it stands.
        ("(send (sequence (do (stay 1 :for\n _) (stay 5))) -> p)", 3),
        ("(send (sequence (stay 1 :for 0.0) (stay\n _)) -> p)", 3),
    ];
    for (text, line) in all {
        elsewhere(&format!("{TYPES}\n{text}"), Err(line));
    }
}

#[test]
fn what_keeps_a_value_runs_until_it_has_one() {
    // MATCH-08 with FAIL-13: without a value to hold an `every-when` runs its body in each tick.
    for text in [
        "(every-when false (send 1 -> p)\n _)",
        "(every 2 (send 1 -> p)\n _)",
        "(every-when false (send 1 -> p)\n (match (Wild) ((Calm) 1)))",
        "(Stored a :type Int :else 0) (every-when false (Save a (+ (stored a) 1))\n _)",
    ] {
        elsewhere(&format!("{TYPES}\n{text}"), Err(3));
    }
}

#[test]
fn the_state_of_a_machine_decides_which_of_its_lines_asks() {
    // MATCH-08 with STATES-06, STATES-17 and STATES-31.
    let machine = |when: &str, after: &str| {
        format!(
            "{TYPES}\n(states (Calm)\n ((Calm) (to (Wild) :when (do (send 1 -> p) {when})))\n \
             ((Wild) (to (Calm) :after {after})))"
        )
    };
    elsewhere(&machine("_", "0.1"), Err(3));
    elsewhere(&machine("true", "_"), Err(4));
    let whole = machine("true", "0.1");
    assert_eq!(listed(&whole), []);
    assert_eq!(performs(&whole, Mode::Show), Ok(()));
}

#[test]
fn the_first_line_is_named_also_beside_a_form_that_lacks_a_case() {
    // MATCH-08: the hole in line 2 gives what the form in line 3 lets go out.
    let text =
        "(let [h\n _]\n (let [y (match (Calm) ((Calm) (do (send 1 -> p) h)))] (send y -> q)))";
    elsewhere(&format!("{TYPES} {text}"), Err(2));
}

#[test]
fn what_nothing_hangs_on_may_be_unfinished_everywhere() {
    // MATCH-08: it says it of outputs alone. The value of `main` goes nowhere.
    let all = [
        "(+ 1 _)",
        "(let [x _] (send 1 -> p))",
        "(send 1 -> p)\n(+ 1 _)",
        "(defop f [] -> Int _)\n(send 1 -> p)",
        "(defop s [] -> Unit (output main (fill (rel 1.0) _)))\n(send 1 -> p)",
        "(do (send 1 -> p) _)",
        "(let [m (match (Calm) ((Calm) 1))] (send 2 -> p))",
        "(sequence (send 1 -> p) (wait _))",
        "(sequence (send 1 -> p) (stay (nothing) :for _))",
        "(sequence (sequence (send 1 -> p) (wait _)))",
        "(sequence (let [x 1] (sequence (send x -> p) (wait _))))",
        "(sequence (let [x (do (send 1 -> p) 1)] (sequence (stay (when (= x 2) (nothing)) :for _))))",
        "(defop s [] -> Unit (nothing) (sequence (output main (fill (rel 1.0) 0.5)) (wait _)))\n(sequence (s))",
        "(sequence (send 1 -> p) (match (Calm) ((Calm) (wait 0.0))))",
        "(sequence (stay _ :for 0.0) (send 1 -> p))",
        "(sequence (together (wait _) (do (wait 0.0) (send 1 -> p))))",
        "(sequence (if (< 1 2) (do (wait 0.0) (send 1 -> p)) (wait _)))",
        "(sequence (let [y _] (send 1 -> p)))",
        "(sequence (repeat :times 1 (sequence (stay (when _ (nothing)) :for 0.0))) (send 1 -> p))",
        "(if (do (send 1 -> p) _) 1 2)",
        "(defisland a :tick 60 :out [(n Int :init 0)] (let [x _] (send 1 -> n)))\n(port a n)",
    ];
    for text in all {
        elsewhere(&format!("{TYPES}\n{text}"), Ok(()));
    }
}

#[test]
fn a_finished_program_performs_everywhere() {
    // MATCH-08: with a branch for each case it is no hole any more, and a `_` in a pattern is none.
    let all = [
        "(send (match (Calm) ((Calm) 1) ((Wild) 2) ((Off) 3)) -> p)",
        "(send (match (Calm) ((Calm) 1) (_ 2)) -> p)",
        "(let [_ 1] (send 1 -> p))",
    ];
    for text in all {
        let text = format!("{TYPES}\n{text}");
        assert_eq!(listed(&text), [], "{text}");
        for mode in ELSEWHERE.into_iter().chain([Mode::Develop]) {
            assert_eq!(performs(&text, mode), Ok(()), "{mode:?}: {text}");
        }
    }
}

#[test]
fn a_version_with_a_hole_at_an_output_takes_no_place_elsewhere() {
    // MATCH-08, SWAP-01: the old one plays on.
    let becomes = |mode, new| {
        let mut host = Performs {
            mode,
            new: Some(new),
            changed: None,
        };
        let outcome = play(&program("(send 1 -> p)"), None, &mut host);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        host.changed.unwrap()
    };
    let (open, beside) = ("(send _ -> p)", "(let [x _] (send 1 -> p))");
    assert_eq!(becomes(Mode::Develop, open), Ok(()));
    for mode in ELSEWHERE {
        assert_eq!(becomes(mode, open), Err(UNFINISHED.to_string()));
        assert_eq!(becomes(mode, beside), Ok(()));
    }
}

/// TYPE-35, DEVICE-20: with a hole for the channels a sound may have one or two, so its use is wrong where it is wrong
/// with each of them, and only there. The same holds of how loud it is, which is one number either way (DEVICE-18).
#[test]
fn a_sound_with_a_hole_for_its_channels_may_have_one_or_two() {
    for output in ["audio", "level"] {
        let mut met = [0; 2];
        for used in [
            "a",
            "a.left",
            "(+ a 1.0)",
            "(abs a.right)",
            "(if a 0.0 1.0)",
            "a.x",
        ] {
            let is_wrong = |channels: &str| {
                let text = format!(
                    "(AudioIn mic :channels {channels})
(defisland i :tick 48000 :block 256 :out [(p Float :init 0.0)]
  (let [a (port mic {output})] (send {used} -> p)))
(port i p)"
                );
                match run(&program(&text), &Recording::ticks(1)) {
                    Outcome::Error { .. } => true,
                    Outcome::Values { .. } => false,
                    // With the hole the engine finds nothing wrong, and stops before it computes.
                    Outcome::Stop { .. } if channels == "_" => false,
                    Outcome::Stop { reason, .. } => panic!("{reason}: {text}"),
                }
            };
            let [one, two, open] = ["1", "2", "_"].map(is_wrong);
            assert_eq!(open, one && two, "{used} of {output}");
            met[usize::from(open)] += 1;
        }
        assert!(met.iter().all(|&count| count > 0), "{output}: {met:?}");
    }
}
