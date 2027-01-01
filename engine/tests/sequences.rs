//! Relations between programs with a `sequence` (AGENTS.md rule 30). What a program gives is not stated
//! here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, run};

const TICKS: usize = 11;

fn answer(text: &str, ticks: usize) -> Outcome {
    run(&Program::new(text), &Recording::ticks(ticks))
}

/// What a body gives where `n` counts the ticks.
fn ticks(body: &str) -> Vec<Tick> {
    versions(&[body], &[])
}

/// What several versions of the body give with a swap between each and the next before these ticks.
fn versions(bodies: &[&str], swaps: &[&str]) -> Vec<Tick> {
    let begin = "(defenum Weg (Halt) (Geh Int))\n\
                 (defop zaehle [(s Int)] -> Int (let [z (+ (prev z 0) s)] z))\n\
                 (defop kante [(c Bool)] -> Bool (rising c))\n\
                 (defop pause [(t Float)] -> Unit (sequence (wait t)))\n\
                 (defop blinken [(k Int)] -> Unit\n\
                 \x20 (sequence (wait 0.03) (repeat :times k (wait 0.02) (stay (nothing) :for 0.03 :until (entered?)))))\n";
    let mut text = String::new();
    for (k, body) in bodies.iter().enumerate() {
        if k > 0 {
            text += &format!("\n;; === swap {}\n", swaps[k - 1]);
        }
        text += &format!("{begin}(let [n (+ (prev n -1) 1)]\n  {body})");
    }
    match answer(&text, TICKS) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Steps that wait, each for some of the ticks: by time, for a condition, with a body, in a form, in an
/// operator, and in several parts.
const WAITS: &[&str] = &[
    "(wait 0.05)",
    "(wait 0.0)",
    "(wait (if (< n 3) 1.0 0.0))",
    "(wait-for (= (mod n 4) 3))",
    "(stay (send (+ (* 100 n) (zaehle 1)) -> q) :for 0.05)",
    "(stay (when (entered?) (send n -> q)) :for 0.05 :until (= (mod n 3) 2))",
    "(let [x (+ 10 n)] (wait 0.02) (send x -> q))",
    "(let [x (+ 10 n) _ (wait 0.03) y (* n x)] (send y -> q))",
    "(if (< n 2) (wait 0.05) (do (send n -> q) (stay (nothing) :for 0.03 :until (entered?))))",
    "(if (wait-for (= n 2) :timeout 0.05) (send n -> q) (wait 0.02))",
    "(match (if (< n 2) (Geh n) (Halt)) ((Geh x) (do (wait 0.05) (send x -> q))) ((Halt) (wait 0.0)))",
    "(repeat :times 2 (send n -> q) (wait 0.02))",
    "(repeat :times (+ n 1) (stay (send (zaehle 1) -> q) :for 0.02))",
    "(together (wait 0.05) (do (wait 0.02) (send n -> q)))",
    "(sequence (send n -> q) (wait 0.03) (wait 0.02))",
    "(pause 0.05)",
    "(blinken 2)",
    "(reset-when (= n 2) (sequence (wait 0.04) (send n -> q)))",
    "(|> (pause 0.05) (do (send n -> q)))",
    "(let [x (wait-for (if (= (mod n 4) 2) (Some (* 3 n)) (None)))] (send x -> q))",
    "(stay (when (kante (= (mod n 3) 1)) (send n -> q)) :for 0.05)",
];

const ACTIONS: &[&str] = &[
    "(send n -> p)",
    "(send (zaehle 5) -> p)",
    "(when (= (mod n 2) 0) (send (* n n) -> p))",
    "(do (send 1 -> p) (send n -> q))",
    "(let [y (+ n 7)] (send y -> p))",
    "(nothing)",
    "(together (send 1 -> p) (send n -> p))",
    "(|> n (+ (* 2 n)) (send -> p))",
];

/// Sequences of some waiting steps with an action between them.
fn sequences() -> Vec<Vec<&'static str>> {
    let mut all = Vec::new();
    for (k, wait) in WAITS.iter().enumerate() {
        let of = |by: usize| ACTIONS[(k + by) % ACTIONS.len()];
        let next = WAITS[(k * 5 + 3) % WAITS.len()];
        all.push(vec![of(0), wait, of(1)]);
        all.push(vec![wait, of(2), of(3), next, of(4)]);
    }
    all
}

fn alike(one: &str, other: &str) {
    assert_eq!(ticks(one), ticks(other), "{one}\n{other}");
}

/// STEP-04, STEP-06, STEP-19: actions alone happen once, in the tick in which the state begins, as in a
/// `when` that looks at a cell for that.
#[test]
fn actions_happen_once() {
    // The engine has no value for an operator with state at two places, one of them in a branch (DEFOP-04).
    // And parts of a `together` stand only in a sequence (STEP-03).
    let actions = ACTIONS
        .iter()
        .filter(|of| !of.contains("(zaehle ") && !of.contains("(together "));
    for one in actions.clone() {
        for other in actions.clone() {
            let sequence = format!("(sequence {one} {other})");
            let once = format!("(when (prev false true) (do {one} {other}))");
            alike(&sequence, &once);
            let anew = |of: &str| format!("(reset-when (= (mod n 5) 4) {of})");
            alike(&anew(&sequence), &anew(&once));
        }
    }
}

/// STEP-05, STEP-26, STEP-27, STEP-28, STEP-38: steps in a `do`, as the one part of a `together`, in a
/// `sequence` of their own or in an operator go on as if they stood in its place.
#[test]
fn steps_in_a_form_stand_as_if_in_its_place() {
    for steps in sequences() {
        let whole = steps.join(" ");
        let plain = format!("(sequence {whole} (send -1 -> p) (wait 0.02) (send -2 -> p))");
        for [open, close] in [
            ["(do ", ")"],
            ["(do (nothing) ", ")"],
            ["(together (do ", "))"],
            ["(sequence ", ")"],
            ["(sequence (sequence ", "))"],
            ["(let [_ 1] ", ")"],
            ["(if true (do ", ") (wait 9.0))"],
        ] {
            alike(
                &plain,
                &plain.replace(&whole, &format!("{open}{whole}{close}")),
            );
        }
        for cut in 1..steps.len() {
            let [begin, end] = [&steps[..cut], &steps[cut..]].map(|of| of.join(" "));
            alike(
                &plain.replace(&whole, &format!("{begin} (do {end})")),
                &plain,
            );
        }
    }
    for time in ["0.05", "0.0", "(if (< n 3) 1.0 0.0)", "-1.0"] {
        alike(
            &format!("(sequence (send n -> p) (pause {time}) (send n -> p))"),
            &format!("(sequence (send n -> p) (wait {time}) (send n -> p))"),
        );
    }
}

/// STEP-15: a `wait` and a `wait-for` are a `stay` of nothing.
#[test]
fn a_wait_is_a_stay_of_nothing() {
    for of in [
        "(sequence # (send n -> p) # (send n -> p))",
        "(sequence (repeat # (send n -> p)))",
    ] {
        for (wait, stay) in [
            ("(wait 0.05)", "(stay (nothing) :for 0.05)"),
            (
                "(wait (if (< n 3) 1.0 0.0))",
                "(stay (nothing) :for (if (< n 3) 1.0 0.0))",
            ),
            (
                "(wait-for (= (mod n 4) 3))",
                "(stay (nothing) :until (= (mod n 4) 3))",
            ),
            ("(wait 0.05)", "(stay (nothing) :for 0.05 :until false)"),
            ("(wait 0.0)", "(wait-for true)"),
        ] {
            alike(&of.replace('#', wait), &of.replace('#', stay));
        }
    }
}

/// STEP-12 to STEP-14, STEP-47: a step that waits for an `Option` ends with a `Some` as one that waits until there is one,
/// and its answer is what is in it.
#[test]
fn a_wait_for_an_option_gives_what_is_in_it() {
    for comes in ["(= (mod n 4) 3)", "(< 1 n)", "true", "false"] {
        let option = format!("(if {comes} (Some (* 7 n)) (None))");
        for step in ["(wait-for # @)", "(stay (send n -> q) :until # @)"] {
            let steps = |step: &str, takes: &str, limit: &str, of: &str| {
                let step = step.replace('#', of).replace('@', limit);
                format!(
                    "(sequence (send n -> r) {} (send n -> s))",
                    takes.replace('%', &step)
                )
            };
            let plain = |of: &str| steps(step, "(let [x %] (send (* 7 n) -> p))", "", of);
            let taken = steps(step, "(let [x %] (send x -> p))", "", &option);
            alike(&taken, &plain(&option));
            alike(&taken, &plain(comes));
            for time in ["0.0", "0.05", "9.0"] {
                let limit = format!(":timeout {time}");
                let of = |takes: &str, of: &str| steps(step, takes, &limit, of);
                let asked = of(
                    "(match % ((Some x) (send x -> p)) ((None) (send -1 -> p)))",
                    &option,
                );
                alike(
                    &asked,
                    &of("(if % (send (* 7 n) -> p) (send -1 -> p))", comes),
                );
                let held = "(let [x %] (send (or-else x -1) -> p))";
                alike(&asked, &of(held, &option));
            }
        }
        let both =
            format!("(sequence (stay (send n -> q) :until {option} :for 0.05) (send n -> s))");
        alike(&both, &both.replace(&option, comes));
    }
}

/// STEP-30: before a branch that is missing a sequence comes to the value again in each tick, and what the value does goes
/// out each time.
#[test]
fn a_value_without_a_branch_does_what_it_does_in_each_tick() {
    let of = |body: &str| {
        let ticks = ticks(body).into_iter();
        ticks.map(|tick| tick.effects).collect::<Vec<_>>()
    };
    let lacks =
        "(sequence (match (do (send n -> p) (if (< n 3) (Geh n) (Halt))) ((Halt) (wait 0.0))))";
    let without = "(when (< n 4) (send n -> p))";
    assert_eq!(of(lacks), of(without));
}

/// STEP-18, STEP-24: a `repeat :times` with a number goes through its steps as if they stood there that
/// often, with new state in each round; without a number it does so for longer than the run.
#[test]
fn rounds_are_steps_written_often() {
    for steps in sequences() {
        // A step has to wait on every way through, and one in a `repeat` only counts for a number in the text.
        let steps = steps.join(" ").replace(":times (+ n 1)", ":times 3");
        for times in 0..4 {
            let often = format!("{steps} ").repeat(times);
            alike(
                &format!("(sequence (repeat :times {times} {steps}) (send -1 -> p))"),
                &format!("(sequence {often}(send -1 -> p))"),
            );
        }
        let often = format!("{steps} ").repeat(TICKS);
        alike(
            &format!("(sequence (repeat {steps}))"),
            &format!("(sequence {often})"),
        );
    }
}

/// STEP-04, STEP-18: a sequence that begins anew with its state goes as it did from the start, and stands
/// in each element for itself, in the order of the elements.
#[test]
fn a_sequence_begins_anew_with_its_state() {
    for steps in sequences() {
        let whole = format!("(sequence {})", steps.join(" "));
        let plain = ticks(&whole);
        // `m` counts the ticks from there on.
        let of_m = whole.replace(" n ", " m ").replace(" n)", " m)");
        for k in [1, 4, 9] {
            let anew = format!("(reset-when (= n {k}) (let [m (+ (prev m -1) 1)] {of_m}))");
            let anew = ticks(&anew);
            assert_eq!(anew[..k], plain[..k], "{whole} {k}");
            assert_eq!(anew[k..], plain[..TICKS - k], "{whole} {k}");
        }
        let sent = |tick: &Tick| tick.effects.clone();
        let plain: Vec<_> = ticks(&whole).iter().map(sent).collect();
        let twice: Vec<_> = plain
            .iter()
            .map(|sent| [&sent[..], &sent[..]].concat())
            .collect();
        let each = ticks(&format!("(for-each [e [1 2]] {whole})"));
        assert_eq!(each.iter().map(sent).collect::<Vec<_>>(), twice, "{whole}");
    }
}

/// SWAP-02, STEP-34, STEP-41, STEP-42: a swap to a version with the same text, or with other white space
/// alone, takes over where the sequence stands and all that its steps hold.
#[test]
fn a_swap_to_the_same_sequence_changes_nothing() {
    for steps in sequences() {
        let whole = format!("(sequence {})", steps.join(" "));
        let plain = ticks(&whole);
        for k in ["1", "2", "3", "5", "9"] {
            assert_eq!(versions(&[&whole, &whole], &[k]), plain, "{whole} {k}");
            let spaced = whole.replace(' ', "  ");
            let twice = versions(&[&whole, &spaced, &whole], &[k, "10"]);
            assert_eq!(twice, plain, "{whole} {k}");
        }
    }
}

/// STEP-34, STEP-50: steps that a swap brings behind all others come as if they had always stood there,
/// or in the first tick after the swap where the sequence was done before.
#[test]
fn a_swap_brings_steps_behind_the_others() {
    let to_p = |tick: &Tick, value: &str| {
        let sent = tick.effects.iter();
        sent.filter(|effect| effect.target == "p" && format!("{:?}", effect.value) == value)
            .count()
    };
    // The same text once more in the parts of a `together` that is over before the swap (STEP-55).
    let again = vec!["(send 1 -> p)", "(together (send 1 -> p) (send 5 -> p))"];
    for steps in sequences().into_iter().chain([again]) {
        let steps = steps.join(" ");
        let old = format!("(sequence {steps})");
        let new = format!("(sequence {steps} (send -1 -> p))");
        let [before, whole] = [&old, &new].map(|body| ticks(body));
        let last = format!("{:?}", ticks("(send -1 -> p)")[0].effects[0].value);
        let end = whole.iter().position(|tick| to_p(tick, &last) > 0);
        for k in 1..TICKS {
            let given = versions(&[&old, &new], &[&k.to_string()]);
            if end.is_none_or(|end| k <= end) {
                assert_eq!(given, whole, "{new} {k}");
                continue;
            }
            assert_eq!(given[..k], before[..k], "{new} {k}");
            assert_eq!(to_p(&given[k], &last), 1, "{new} {k}");
            assert_eq!(given[k + 1..], before[k + 1..], "{new} {k}");
        }
    }
}

/// STEP-30, STEP-31, STEP-56: where a swap brings steps to the hole before which a part of a `together` stands, that part
/// goes on as the same steps do that stood there from the beginning, and so does the part beside it. So it is where the
/// hole goes to the first place in the text, too; where it leaves that, the other part stands at its place and fills it.
#[test]
fn a_hole_in_a_together_takes_steps_over_a_swap() {
    let of = |hole: &str, is_first: bool| {
        let waits = "(do (wait 0.05) (send 1 -> p))";
        let [a, b] = if is_first {
            [hole, waits]
        } else {
            [waits, hole]
        };
        format!("(sequence (together {a} {b}) (send 5 -> p))")
    };
    let steps = [
        "(do _ (send 2 -> p))",
        "(do (send 3 -> p) (if (< n 3) _ (send 4 -> p)) (send 2 -> p))",
        "(let [k (+ (prev k 0) 1)] (send k -> p) (if (< n 5) _ (send 4 -> p)))",
    ];
    for steps in steps {
        for (was_first, is_first) in [(true, true), (false, true), (false, false)] {
            let (old, new) = (of("_", was_first), of(steps, is_first));
            assert_eq!(versions(&[&old, &new], &["1"]), ticks(&new), "{old} {new}");
        }
    }
}

/// STEP-33, STEP-34: a step keeps its place over a swap by its name, whatever comes before it or changes
/// in it.
#[test]
fn a_name_holds_the_place() {
    let old = "(sequence (stay (send n -> q) :for 0.1 :step a) (send n -> p))";
    let plain = ticks(old);
    for new in [
        "(sequence (wait 0.05) (send 3 -> p) (stay (send n -> q) :for 0.1 :step a) (send n -> p))",
        "(sequence (repeat :times 1 (stay (send n -> q) :for 0.1 :step a)) (send n -> p))",
        "(sequence (do (stay (send (* 1 n) -> q) :for 0.1 :step a) (send n -> p)))",
        "(sequence (if (= n 0) (stay (send n -> q) :for 0.1 :step a) (wait 0.0)) (send n -> p))",
    ] {
        for k in ["1", "3", "5"] {
            assert_eq!(versions(&[old, new], &[k]), plain, "{new} {k}");
        }
    }
}

/// STEP-34, STEP-43: where the step in which a sequence stands has no partner, a swap needs a word that
/// confirms it; without that nothing changes, and with it the sequence begins anew.
#[test]
fn a_place_that_is_lost_needs_a_word_that_confirms_it() {
    let new =
        "(sequence (repeat (stay (send (+ n 100) -> r) :until (= (mod n 3) 0)) (send n -> s)))";
    for steps in sequences() {
        let old = format!("(sequence (wait 0.0) {} (stay (nothing)))", steps.join(" "));
        let plain = ticks(&old);
        for k in [2, 5, 9] {
            let refused = versions(&[&old, new], &[&k.to_string()]);
            assert_eq!(refused, plain, "{old} {k}");
            let confirmed = versions(&[&old, new], &[&format!("{k} confirm")]);
            assert_eq!(confirmed[..k], plain[..k], "{old} {k}");
            let anew = ticks(&format!("(if (< n {k}) (nothing) {new})"));
            assert_eq!(confirmed[k..], anew[k..], "{old} {k}");
        }
    }
}

/// STEP-22, STEP-35, STEP-53: a name that the sequence holds keeps its value over a swap, and one that
/// the swap brings gets its value in the first tick after it.
#[test]
fn a_held_name_keeps_its_value_over_a_swap() {
    let old = "(sequence (let [x (+ 10 n)] (wait 0.1) (send x -> q)))";
    for k in 1..6 {
        for binding in ["y n x (+ 10 n)", "x (+ 10 n) y n", "x (+ 10 n) y (+ n 0)"] {
            let new =
                format!("(sequence (let [{binding}] (wait 0.1) (send x -> q) (send y -> p)))");
            let given = versions(&[old, &new], &[&k.to_string()]);
            let of =
                format!("(sequence (let [x (+ 10 n)] (wait 0.1) (send x -> q) (send {k} -> p)))");
            assert_eq!(given, ticks(&of), "{new} {k}");
        }
    }
}

/// STEP-59: where a swap brings a sequence that gives values to a step from which it can end, its place is lost: the
/// swap is refused, and with the word that confirms it the sequence begins anew.
#[test]
fn a_sequence_with_values_never_ends_after_a_swap() {
    let given = |text: &str| match answer(text, TICKS) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    };
    for [around, one, other] in [
        ["#", "1", "2"],
        ["(+ 1 #)", "1", "2"],
        ["(if # 1 2)", "true", "false"],
        ["(count #)", "[1 2]", "[3]"],
        ["(for-each [e [1 2]] (+ e #))", "1", "2"],
    ] {
        let whole = |steps: &str| around.replace('#', &format!("(sequence {steps})"));
        let short = format!("(stay {one} :for 0.05)");
        let old = whole(&format!("{short} (stay {other})"));
        let new = whole(&format!("(stay {other}) {short}"));
        let refused = given(&format!("{old}\n;; === swap 1\n{new}"));
        assert_eq!(refused, given(&old), "{old} {new}");
        let confirmed = given(&format!("{old}\n;; === swap 1 confirm\n{new}"));
        assert_eq!(confirmed[..1], given(&old)[..1], "{old} {new}");
        assert_eq!(confirmed[1..], given(&new)[..TICKS - 1], "{old} {new}");
    }
    // One that has ended before the swap stands behind its last step.
    let done = "(do (sequence (send 1 -> p)) 7)";
    let behind = "(sequence (stay 2) (send 1 -> p))";
    let refused = given(&format!("{done}\n;; === swap 1\n{behind}"));
    assert_eq!(refused, given(done));
}

/// STEP-61: a step before which a sequence stands for its hole goes into an action with something that has happened. Then it
/// would happen again, so a swap needs a word that confirms it, and with that the sequence begins anew. Where the
/// action has only what is new, the sequence goes on as if it had always stood before it.
#[test]
fn what_has_happened_does_not_happen_again() {
    let actions = [
        "(do # _)",
        "(do (send 8 -> r) # (when (< 1 0) _))",
        "(let [x 1] # (when (< x 0) _))",
        "(if (< 1 2) (do # _) (send 2 -> r))",
        "(do # (send _ -> r))",
    ];
    for hole in ["_", "(send _ -> r)", "(do (send 3 -> r) _)"] {
        let old = format!("(sequence (wait 0.03) (send 1 -> q) {hole} (send 5 -> s))");
        let plain = ticks(&old);
        for action in actions {
            let again = action.replace('#', "(send 1 -> q)");
            let new = format!("(sequence (wait 0.03) {again} (send 5 -> s))");
            for k in [4, 7] {
                let refused = versions(&[&old, &new], &[&k.to_string()]);
                assert_eq!(refused, plain, "{old} {new} {k}");
                let confirmed = versions(&[&old, &new], &[&format!("{k} confirm")]);
                assert_eq!(confirmed[..k], plain[..k], "{old} {new} {k}");
                let anew = ticks(&format!("(if (< n {k}) (nothing) {new})"));
                assert_eq!(confirmed[k..], anew[k..], "{old} {new} {k}");
            }
            if action.contains("when") {
                // It comes to no hole.
                continue;
            }
            // What stands before the action, too, has happened there, and the one in it is another one.
            for other in ["(send 1 -> q)", "(send 7 -> q)"] {
                let of = |action: &str| {
                    let action = action.replace('#', other);
                    format!("(sequence (wait 0.03) (send 1 -> q) {action} (send 5 -> s))")
                };
                let filled = action
                    .replace('_', "(nothing)")
                    .replace("(send (nothing)", "(send 9");
                let (waits, goes_on) = (of(action), of(&filled));
                let given = versions(&[&old, &waits, &goes_on], &["4", "7"]);
                assert_eq!(given[..7], ticks(&waits)[..7], "{old} {waits}");
                let never = versions(&[&waits, &goes_on], &["7"]);
                assert_eq!(given, never, "{old} {waits} {goes_on}");
            }
        }
    }
}

/// ADR-0053 sentence 5: no depth and no number of steps makes the engine abort, also at a swap.
#[test]
fn no_depth_of_steps_aborts() {
    let deep = 2_000;
    let nested = |deep: usize, open: &str, leaf: &str, close: &str| {
        format!("{}{leaf}{}", open.repeat(deep), close.repeat(deep))
    };
    let around = |open: &str, leaf: &str, close: &str| nested(deep, open, leaf, close);
    let wait = "(wait 0.05)";
    for steps in [
        // Each of these is a body of its own, and the engine counts what they hold.
        nested(300, "(sequence ", wait, ")"),
        around("(do ", wait, ")"),
        around("(do (nothing) ", wait, " (send 1 -> p))"),
        around("(together ", wait, ")"),
        around("(together (wait 0.0) ", wait, ")"),
        around("(repeat :times 1 ", wait, ")"),
        around("(repeat ", wait, ")"),
        around("(if true ", wait, " (nothing))"),
        around("(let [a 1] ", wait, ")"),
        around("(let [_ (wait 0.0)] ", wait, ")"),
        nested(300, "(reset-when false (sequence ", wait, "))"),
        around("(match 1 (x ", wait, "))"),
        nested(300, "(stay (sequence ", wait, ") :for 0.05)"),
        around("(if (wait-for true :timeout 0.0) ", wait, " (nothing))"),
        "(wait 0.0) (send 1 -> p) ".repeat(deep),
    ] {
        let text = format!("(sequence {steps})");
        let swapped = format!("{text}\n;; === swap 2 confirm\n(sequence {steps} (send 2 -> p))");
        for of in [text, swapped] {
            let answer = answer(&of, 4);
            assert!(matches!(answer, Outcome::Values { .. }), "{answer:?}");
        }
    }
}

/// STEP-24, STEP-25: whether a round has waited each `repeat` knows for itself. A part of a `together` that comes to a hole
/// says nothing about the other one, which goes on as it does alone.
#[test]
fn a_part_before_a_hole_holds_no_other_one_up() {
    let stands = "(repeat (when (> n 1) _) (wait 0.0))";
    for goes in [
        "(repeat (wait 0.0) (send (if (< n 2) _ n) -> p))",
        "(repeat (wait 0.0) (send n -> p))",
        "(repeat (repeat :times 2 (wait 0.0)) (send n -> p))",
    ] {
        let sends = |steps: &str| {
            let ticks = ticks(&format!("(sequence {steps})")).into_iter();
            ticks.map(|tick| tick.effects).collect::<Vec<_>>()
        };
        let alone = sends(&format!("(together {goes} (repeat (wait 0.0)))"));
        assert_eq!(
            sends(&format!("(together {stands} {goes})")),
            alone,
            "{goes}"
        );
        assert_eq!(
            sends(&format!("(together {goes} {stands})")),
            alone,
            "{goes}"
        );
    }
}

/// STEP-25: where one way through a `repeat` never waits, a hole on another one must not keep the run in one tick for ever,
/// whatever the engine says about the program; and a sequence that stands before a hole on every way does stand there.
#[test]
fn a_repeat_with_a_hole_does_not_run_for_ever() {
    let ways = [
        "(when (< n 1) #)",
        "(if (< n 1) # (nothing))",
        "(if false (nothing) (do (send n -> p) (when (> n 2) #)))",
        "(match (if (< n 1) (Halt) (Geh 1)) ((Halt) #) ((Geh k) (send k -> p)))",
        "(repeat :times n #)",
        "(let [x #] (nothing))",
        "(let [x 1] (when (< n x) #))",
        "(sequence (when (< n 1) #))",
        "(together (when (< n 1) #) (nothing))",
        "(repeat :times 2 (let [x #] (send n -> p)))",
        // Whether it fails only the run shows.
        "(if (raise \"a\") # #)",
        "(if (if (< n 2) true (raise \"a\")) # #)",
        "(match (if (< n 1) (Halt) (raise \"a\")) ((Halt) #) ((Geh k) #))",
    ];
    for way in ways {
        for hole in ["_", "(wait _)", "(when _ (wait 0.02))", "(do # _)"] {
            let steps = way.replace('#', &hole.replace('#', "(send 7 -> p)"));
            // It comes back; the comparison with the model says with what.
            answer(
                &format!(
                    "(defenum Weg (Halt) (Geh Int))\n\
                     (let [n (+ (prev n -1) 1)]\n  (sequence (repeat {steps})))"
                ),
                TICKS,
            );
        }
    }
    for steps in [
        "(if (< n 1) _ (wait 0.02))",
        "(if (< n 1) _ _)",
        "(do (when (> n 9) (nothing)) _)",
    ] {
        let around = ticks(&format!("(sequence (repeat {steps}))"));
        let alone = ticks(&format!("(sequence {steps} (repeat _))"));
        assert_eq!(around[0], alone[0], "{steps}");
    }
}

/// STEP-05, STEP-31: a hole on a way that a sequence does not take changes nothing of the steps beside it.
#[test]
fn a_hole_beside_the_way_changes_nothing() {
    for steps in sequences() {
        let whole = steps.join(" ");
        let plain = format!("(sequence {whole} (send -1 -> p) (wait 0.02) (send -2 -> p))");
        for [open, close] in [
            ["(if true (do ", ") _)"],
            ["(if (< n 0) (do (wait 0.0) _) (do ", "))"],
            ["(match (Geh 1) ((Geh k) (do ", ")) ((Halt) (wait _)))"],
            ["(let [x 1] (when (= x 2) _) ", ")"],
            ["(do (if true (nothing) (send _ -> p)) ", ")"],
        ] {
            alike(
                &plain,
                &plain.replace(&whole, &format!("{open}{whole}{close}")),
            );
        }
    }
}

/// STEP-05, STEP-31: an action that lacks a value waits as a whole, so what stands in it before the hole happens only once
/// the value is there. Where a step in the form can wait, the sequence goes through it step by step, and what stands before
/// the hole is an action of its own.
#[test]
fn an_action_waits_for_its_value_as_a_whole() {
    let sends = "(send (if (< n 3) _ 5) -> q)";
    for action in ACTIONS {
        for behind in [
            "(nothing)",
            "(send -3 -> p)",
            "(do (wait 0.02) (send -3 -> p))",
        ] {
            let steps = ["(wait ", "(together "];
            let can_wait = steps
                .iter()
                .any(|of| action.contains(of) || behind.contains(of));
            let [before, then] = match can_wait {
                true => [action, "(nothing)"],
                false => ["(nothing)", action],
            };
            for lacks in [sends, "(let [x (if (< n 3) _ 5)] (send x -> q))"] {
                let one = format!("(sequence (do {action} {lacks} {behind}) (send 6 -> p))");
                let other = format!(
                    "(sequence {before} (wait-for (> n 2)) {then} (send 5 -> q) {behind} (send 6 -> p))"
                );
                alike(&one, &other);
            }
        }
    }
}
