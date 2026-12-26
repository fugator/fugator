//! Relations between the answers to programs with `reset-when`, `every-when` and `(entered?)`
//! (AGENTS.md rule 30). What such a program gives is not stated here; the comparison with the
//! model judges that. Where a relation is asked, both sides must give values.

use fugator::{Finding, Outcome, Program, Recording, Value, run};

fn answer(text: &str, ticks: usize) -> Outcome {
    run(&Program::new(text), &Recording::ticks(ticks))
}

/// The values of the ticks with the bits of each `Float`; a panic where there are none.
fn bits(text: &str) -> Vec<String> {
    let Outcome::Values { ticks, .. } = answer(text, 12) else {
        panic!("{text}: no values: {:?}", answer(text, 12));
    };
    ticks
        .iter()
        .map(|t| match t.value {
            Some(Value::Float(x)) => format!("Float {:08x}", x.to_bits()),
            ref other => format!("{other:?}"),
        })
        .collect()
}

fn same(a: &str, b: &str) {
    assert_eq!(bits(a), bits(b), "{a}\n{b}");
}

/// A counter of its own, a number.
const COUNTER: &str = "(let [n (+ (prev n 0) 1)] n)";

/// Expressions of one type, `Int`, whose state lies in them.
const OWN_STATE: &[&str] = &[
    "7",
    COUNTER,
    "(prev (let [n (+ (prev n 0) 1)] n) 100)",
    "(let [g (not (prev g false))] (if g (let [n (+ (prev n 0) 1)] n) 9))",
    "(every-when false (let [n (+ (prev n 0) 1)] n))",
    "(every 3 (let [n (+ (prev n 0) 1)] n))",
    "(reset-when (let [k (+ (prev k 0) 1)] (= (mod k 3) 0)) (let [n (+ (prev n 0) 1)] n))",
    "(if (entered?) 1 2)",
    "(let [g (not (prev g false))] (if g (if (entered?) 1 2) 3))",
];

/// Conditions, with state.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(let [g (not (prev g false))] g)",
    "(let [k (+ (prev k 0) 1)] (= (mod k 3) 0))",
    "(entered?)",
    "(pulse-every 4)",
];

/// The program with a counter of the ticks, `t`, on the top level.
fn ticking(body: &str) -> String {
    format!("(let [t (+ (prev t 0) 1)] {body})")
}

/// RESET-03: a `reset-when` whose condition never holds gives what its body gives alone.
#[test]
fn a_reset_that_never_fires_changes_nothing() {
    for e in OWN_STATE {
        // The `(entered?)` in it reads the same context: a `reset-when` is none (ENTER-07).
        same(&format!("(reset-when false {e})"), e);
    }
}

/// RESET-02, PREV-01: under a `reset-when` that fires in every tick, state that lies in the body
/// begins anew in every tick, also in a branch that does not run.
#[test]
fn state_under_a_reset_in_every_tick_stays_at_its_first_value() {
    // `(entered?)` on the top level has no state in the body (ENTER-07); it is asked below.
    for e in OWN_STATE.iter().filter(|e| **e != "(if (entered?) 1 2)") {
        let first = bits(e)[0].clone();
        let program = format!("(reset-when true {e})");
        assert!(bits(&program).iter().all(|v| *v == first), "{program}");
    }
}

/// RESET-04: a `prev` on a name bound outside the body is no state in the body.
#[test]
fn a_reset_leaves_the_cells_of_names_outside() {
    same(
        "(let [n (reset-when true (+ (prev n 0) 1))] n)",
        "(let [n (+ (prev n 0) 1)] n)",
    );
    for condition in CONDITIONS {
        same(
            &ticking(&format!("(reset-when {condition} (prev t 0))")),
            &ticking("(prev t 0)"),
        );
    }
}

/// EVERY-02: a body that runs in every tick gives what it gives alone (ZS-20), and one whose
/// condition never holds keeps the value of its first run.
#[test]
fn an_every_when_runs_its_body_where_its_condition_holds() {
    for e in OWN_STATE {
        if !e.contains("entered?") {
            same(&format!("(every-when true {e})"), e);
        }
        let first = bits(e)[0].clone();
        let program = format!("(every-when false {e})");
        assert!(bits(&program).iter().all(|v| *v == first), "{program}");
    }
}

/// EVERY-14, REWRITE-02: `(every n k)` is `(every-when (pulse-every n) k)`, with the state of
/// the body at the same places.
#[test]
fn every_is_the_every_when_it_stands_for() {
    for e in OWN_STATE {
        for n in [1, 2, 5] {
            same(
                &ticking(&format!("(every {n} {e})")),
                &ticking(&format!("(every-when (pulse-every {n}) {e})")),
            );
        }
    }
}

/// EVERY-14, EVERY-23: with `:phase k` the beat of a `pulse-every` comes k activations later than without,
/// whole rounds do not count, and after a reset it begins anew.
#[test]
fn a_phase_moves_the_beat() {
    for around in ["?", "(reset-when (= t 6) ?)", "(if (< t 9) ? false)"] {
        let beats = |pulse: String| bits(&ticking(&around.replace('?', &pulse)));
        for n in [1, 2, 5] {
            let plain = beats(format!("(pulse-every {n})"));
            assert_eq!(beats(format!("(pulse-every {n} :phase 0)")), plain);
            for k in 1..n {
                let moved = beats(format!("(pulse-every {n} :phase {k})"));
                let whole = beats(format!("(pulse-every {n} :phase {})", k + 3 * n));
                assert_eq!(moved, whole, "{around} {n} {k}");
                // What lies in front of the first beat, and behind it until something else begins.
                assert!(!moved[..k].contains(&plain[0]), "{around} {n} {k}");
                assert_eq!(moved[k..5], plain[..5 - k], "{around} {n} {k}");
            }
        }
    }
}

/// EVERY-21, EVERY-24: each of the two numbers of a `pulse-every` has its own finding.
#[test]
fn each_number_of_a_pulse_has_its_finding() {
    let findings = |n: &str, k: &str| {
        let text = format!("(pulse-every {n}\n :phase {k})");
        match answer(&text, 1) {
            Outcome::Error { findings } => findings,
            of => panic!("no error for {text}: {of:?}"),
        }
    };
    for n in ["0", "2.0", "x"] {
        for k in ["-1", "1.0", "true"] {
            let each = [findings(n, "1"), findings("2", k)].concat();
            assert_eq!(findings(n, k), each, "{n} {k}");
        }
    }
}

/// EVERY-06: in the tick in which a `reset-when` around it fires, an `every-when` runs its body.
#[test]
fn a_reset_in_every_tick_runs_the_body_in_every_tick() {
    same(
        &ticking("(reset-when true (every-when false t))"),
        &ticking("t"),
    );
}

/// INCR-01: a binding nobody reads, in which no state runs, changes nothing, whatever the condition
/// of a `reset-when` in it reads; its value would be no finite number.
#[test]
fn a_binding_nobody_needs_is_not_computed() {
    for body in ["7", COUNTER] {
        for condition in ["(entered?)", "(not (entered?))", "true"] {
            for unread in ["(/ 1.0 0.0)", "(let [y (/ 1.0 0.0)] y)"] {
                let bound = format!("(let [a (reset-when {condition} {unread})] {body})");
                same(&bound, body);
            }
        }
    }
}

/// ENTER-03, ENTER-07, ENTER-08: on the top level `(entered?)` holds in the first tick only, also
/// in a `reset-when` and for the first run of an `every-when` there.
#[test]
fn entered_on_the_top_level_holds_in_the_first_tick() {
    let first = ticking("(= t 1)");
    same("(entered?)", &first);
    for condition in CONDITIONS {
        same(&format!("(reset-when {condition} (entered?))"), &first);
    }
    same("(every-when true (entered?))", &first);
}

/// ENTER-03: the `:key` of a `for-each` lies in no body, so an `(entered?)` there is that of the top level,
/// also where no tick before had an element to ask it for.
#[test]
fn entered_in_a_key_is_that_of_the_top_level() {
    for from in 1..5 {
        let keyed = |first: &str| {
            ticking(&format!(
                "(for-each [x (if (< t {from}) [] [1 2]) :key (if {first} 7 x)]
                   (let [n (+ (prev n (* t 10)) x)] n))"
            ))
        };
        same(&keyed("(entered?)"), &keyed("(= t 1)"));
    }
}

/// ENTER-06, ENTER-04: a `reset-when` around a branch takes its bit, so the branch is entered
/// in the tick of the reset.
#[test]
fn a_reset_around_a_branch_makes_it_enter_again() {
    same(
        &ticking("(reset-when (= (mod t 3) 1) (if true (entered?) false))"),
        &ticking("(= (mod t 3) 1)"),
    );
}

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % n
    }

    fn of(&mut self, list: &[&'static str]) -> &'static str {
        list[self.below(list.len())]
    }
}

/// Pieces a program can put anywhere, well or not.
const PIECES: &[&str] = &[
    "a",
    "b",
    "_",
    "1",
    "2",
    "0.5",
    "true",
    "false",
    "(entered?)",
    "(pulse-every 2)",
    "(entered? 1)",
    "every",
];

/// The forms of this file and those around them, put together by chance, over several lines.
fn expression(chance: &mut Chance, depth: usize) -> String {
    if depth == 0 || chance.below(3) == 0 {
        return chance.of(PIECES).to_string();
    }
    let space = chance.of(&[" ", " ", " ", " ", "\n "]);
    if chance.below(5) == 0 {
        let name = chance.of(&["a", "b", "_"]);
        let bound = expression(chance, depth - 1);
        let body = expression(chance, depth - 1);
        return format!("(let [{name} {bound}]{space}{body})");
    }
    let head = chance.of(&[
        "reset-when",
        "every-when",
        "every 2",
        "if",
        "prev",
        "+",
        "not",
    ]);
    let count = match head {
        "if" => 3,
        "every 2" | "not" => 1,
        _ => 2,
    };
    let count = if chance.below(20) == 0 {
        chance.below(4)
    } else {
        count
    };
    let args: Vec<String> = (0..count).map(|_| expression(chance, depth - 1)).collect();
    format!("({head}{space}{})", args.join(space))
}

/// ZS-10: the same run gives the same answer, also where one hint stands in two lines (RESET-05).
#[test]
fn hints_in_two_lines_come_in_every_run() {
    let text = "(reset-when
        (reset-when a (prev (entered? 1) (prev 1 a)))
        (every 2
        (reset-when (+ 0.5 a) (every-when (pulse-every 2) 1))))";
    let first = answer(text, 3);
    for _ in 0..20 {
        assert_eq!(answer(text, 3), first);
    }
}

/// ZS-10: the same run gives the same answer; TICK-02: a longer run begins as the shorter one;
/// ADR-0054: values come without an error and an error without values.
#[test]
fn programs_of_these_forms_keep_the_relations() {
    let mut chance = Chance(11);
    let mut with_values = 0;
    for _ in 0..40_000 {
        let text = expression(&mut chance, 4);
        let outcome = answer(&text, 9);
        assert_eq!(outcome, answer(&text, 9), "{text}");
        match &outcome {
            Outcome::Values { findings, ticks } => {
                with_values += 1;
                assert!(findings.iter().all(|f| !f.is_error()), "{text}");
                let Outcome::Values { ticks: shorter, .. } = answer(&text, 5) else {
                    panic!("{text}: no values for fewer ticks");
                };
                assert_eq!(shorter[..], ticks[..5], "{text}");
            }
            Outcome::Error { findings } => {
                assert!(findings.iter().any(Finding::is_error), "{text}");
            }
            Outcome::Stop { reason, .. } => assert!(!reason.is_empty(), "{text}"),
        }
    }
    assert!(with_values > 0);
}

/// ADR-0053 sentence 5: no depth of these forms makes the engine abort.
#[test]
fn no_depth_of_these_forms_aborts() {
    let deep = 20_000;
    // `open` opens as many forms as it holds `(reset-when` and `(every`.
    let around = |open: &str, leaf: &str| {
        let forms = open.matches("(reset-when").count() + open.matches("(every").count();
        format!("{}{leaf}{}", open.repeat(deep), ")".repeat(deep * forms))
    };
    for text in [
        around("(reset-when true ", COUNTER),
        around("(every-when true ", "(entered?)"),
        around("(reset-when false (every-when (entered?) ", "1"),
        around("(every-when true ", "(reset-when false 1)"),
        around("(every 2 ", "1"),
    ] {
        let head = &text[..80.min(text.len())];
        match answer(&text, 3) {
            Outcome::Values { ticks, .. } => assert_eq!(ticks.len(), 3, "{head}"),
            Outcome::Error { findings } => panic!("{head}: {findings:?}"),
            Outcome::Stop { reason, .. } => panic!("{head}: {reason}"),
        }
    }
}
