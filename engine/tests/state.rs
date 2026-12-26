//! Relations between the answers to programs with `if` and `prev` (AGENTS.md rule 30). What such a
//! program gives is not stated here; the comparison with the model judges that.

use fugator::{Finding, Outcome, Program, Recording, Value, run};

fn answer(text: &str, ticks: usize) -> Outcome {
    run(&Program::new(text), &Recording::ticks(ticks))
}

/// The values of the ticks with the bits of each `Float`; none where there are no values.
fn bits(text: &str, ticks: usize) -> Option<Vec<String>> {
    match answer(text, ticks) {
        Outcome::Values { ticks, .. } => Some(
            ticks
                .iter()
                .map(|t| match t.value {
                    Some(Value::Float(x)) => format!("Float {:08x}", x.to_bits()),
                    ref other => format!("{other:?}"),
                })
                .collect(),
        ),
        _ => None,
    }
}

/// Expressions of one type, `Int`, with and without state; some have no value.
const NUMBERS: &[&str] = &[
    "7",
    "-2147483648",
    "(+ 1 2)",
    "(prev 1 0)",
    "(let [n (+ (prev n 0) 1)] n)",
    "(let [n (+ (prev n 100) 3)] (* n n))",
    "(let [a 5 b (prev a 0)] (+ a b))",
    "(let [g (not (prev g false))] (if g (let [n (+ (prev n 0) 1)] n) 9))",
    "(+ true 1)",
];

/// Conditions, with and without state.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(let [g (not (prev g false))] g)",
    "(let [g (not (prev g true))] g)",
    "(let [n (+ (prev n 0) 1)] (= (mod n 3) 0))",
    "(let [n (+ (prev n 0) 1)] (< n 4))",
];

/// IF-02, PREV-02: an `if` whose condition is a literal gives what its branch gives alone, and
/// what the other holds changes nothing.
#[test]
fn an_if_gives_what_the_branch_that_runs_gives() {
    for a in NUMBERS {
        for b in NUMBERS {
            let (Some(first), Some(second)) = (bits(a, 6), bits(b, 6)) else {
                continue;
            };
            assert_eq!(
                bits(&format!("(if true {a} {b})"), 6),
                Some(first),
                "{a} {b}"
            );
            assert_eq!(
                bits(&format!("(if false {a} {b})"), 6),
                Some(second),
                "{a} {b}"
            );
        }
    }
}

/// PREV-03, IF-02: state in a branch runs only in the ticks of its branch, so what the branch
/// gives in those ticks is what its expression gives alone, tick after tick.
#[test]
fn a_cell_keeps_its_value_while_its_branch_does_not_run() {
    const OTHER: &str = "12345";
    for condition in CONDITIONS {
        let runs = bits(condition, 12).expect("values");
        let holds = bits("true", 1).expect("values").remove(0);
        for branch in NUMBERS {
            let Some(alone) = bits(branch, 12) else {
                continue;
            };
            for (program, taken) in [
                (format!("(if {condition} {branch} {OTHER})"), true),
                (format!("(if {condition} {OTHER} {branch})"), false),
            ] {
                let values = bits(&program, 12).expect("values");
                let in_the_branch: Vec<&String> = values
                    .iter()
                    .zip(&runs)
                    .filter(|&(_, c)| (*c == holds) == taken)
                    .map(|(v, _)| v)
                    .collect();
                assert!(
                    in_the_branch
                        .iter()
                        .copied()
                        .eq(alone.iter().take(in_the_branch.len())),
                    "{program}"
                );
            }
        }
    }
}

/// PREV-01, TICK-02: `prev` gives its start value in the first tick, and after it what its
/// expression gave in the tick before.
#[test]
fn prev_gives_the_value_of_the_tick_before() {
    for expression in NUMBERS {
        for start in ["0", "41"] {
            let (Some(of_expression), Some(of_start)) = (bits(expression, 6), bits(start, 1))
            else {
                continue;
            };
            let program = format!("(prev {expression} {start})");
            let Some(values) = bits(&program, 6) else {
                continue;
            };
            assert_eq!(values[..1], of_start[..], "{program}");
            assert_eq!(values[1..], of_expression[..5], "{program}");
        }
    }
}

/// INCR-01: what stands in a branch that does not run, or in a binding that no one needs, changes
/// no value, even where its own value would not be finite.
#[test]
fn what_does_not_run_changes_no_value() {
    let beyond = "(* 340282346638528859811704183484516925440.0 2.0)";
    for program in [
        format!("(if true 1.0 {beyond})"),
        format!("(if false {beyond} 1.0)"),
        format!("(let [a {beyond}] 1.0)"),
        format!("(let [a {beyond}] (if false a 1.0))"),
    ] {
        assert_eq!(bits(&program, 3), bits("1.0", 3), "{program}");
    }
}

/// PREV-06: the start value is computed only where no value is held, so what it would give later
/// does not count.
#[test]
fn a_start_value_counts_only_where_no_value_is_held() {
    let start = "(/ 1.0 0.0)";
    let held =
        |start: &str| format!("(let [g (not (prev g true)) a 5.0] (if g (prev a {start}) 2.0))");
    let values = bits(&held("7.0"), 6);
    assert!(values.is_some());
    assert_eq!(bits(&held(start), 6), values);
}

/// Pieces a program can put anywhere, well or not.
const PIECES: &[&str] = &[
    "a", "b", "c", "a.x", "_", "if", "prev", "1", "0.5", "true", "\"s\"", "08", ".5",
];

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

/// `if`, `prev`, `let`, calls and names, put together by chance, over several lines.
fn expression(chance: &mut Chance, depth: usize) -> String {
    if depth == 0 || chance.below(3) == 0 {
        return chance.of(PIECES).to_string();
    }
    let space = chance.of(&[" ", " ", " ", "\n "]);
    if chance.below(3) == 0 {
        let pairs: Vec<String> = (0..chance.below(4))
            .map(|_| {
                let name = chance.of(&["a", "b", "c", "_"]);
                format!("{name} {}", expression(chance, depth - 1))
            })
            .collect();
        let body = expression(chance, depth - 1);
        return format!("(let [{}]{space}{body})", pairs.join(space));
    }
    let head = chance.of(&["if", "prev", "if", "prev", "+", "<", "=", "not", "do"]);
    let count = match head {
        "if" => 3,
        "prev" | "+" | "<" | "=" => 2,
        _ => 1,
    };
    let count = if chance.below(20) == 0 {
        chance.below(4)
    } else {
        count
    };
    let args: Vec<String> = (0..count).map(|_| expression(chance, depth - 1)).collect();
    format!("({head}{space}{})", args.join(space))
}

/// ZS-10: the same run gives the same answer; TICK-02: a longer run begins as the shorter one;
/// ADR-0054: values come without an error and an error without values.
#[test]
fn programs_of_state_keep_the_relations() {
    let mut chance = Chance(7);
    let mut with_values = 0;
    for _ in 0..40_000 {
        let text = expression(&mut chance, 4);
        let outcome = answer(&text, 5);
        assert_eq!(outcome, answer(&text, 5), "{text}");
        match &outcome {
            Outcome::Values { findings, ticks } => {
                with_values += 1;
                assert!(findings.iter().all(|f| !f.is_error()), "{text}");
                let Outcome::Values { ticks: shorter, .. } = answer(&text, 3) else {
                    panic!("{text}: no values for fewer ticks");
                };
                assert_eq!(shorter[..], ticks[..3], "{text}");
            }
            Outcome::Error { findings } => {
                assert!(findings.iter().any(Finding::is_error), "{text}");
            }
            Outcome::Stop { reason, .. } => assert!(!reason.is_empty(), "{text}"),
        }
    }
    assert!(with_values > 0);
}

/// PREV-04, REC-04: a `prev` may look back at a field of a vector as at one of a record, so none of the
/// two is an error where the other is not.
#[test]
fn a_vector_has_fields_to_look_back_at() {
    let text = |value: &str| format!("(let [v {value}] (prev v.x 1.0))");
    let record = format!(
        "(defrecord P (x Float) (y Float)) {}",
        text("(P :x 1.0 :y 0.0)")
    );
    for text in [text("(vec2 1.0 0.0)"), text("(vec3 1.0 0.0 0.5)"), record] {
        let outcome = answer(&text, 3);
        assert!(
            !matches!(outcome, Outcome::Error { .. }),
            "{text}: {outcome:?}"
        );
    }
}

/// PREV-16: whatever stands behind the start value of a `prev` and is neither `:reset` with an expression nor
/// `:resize` with a value is as wrong as any other thing there, and what is wrong in it is found all the same.
#[test]
fn nothing_else_stands_behind_a_start_value() {
    let findings = |behind: &str| match answer(&format!("(let [n (prev n 0 {behind})]\n n)"), 3) {
        Outcome::Error { findings } => findings,
        other => panic!("{behind}: {other:?}"),
    };
    let first = findings("1");
    for behind in [
        "true",
        ":reset",
        ":resize",
        ":init 1",
        "1 2",
        ":reset true 1",
        ":reset true :resize :keep",
        "(nobody)",
    ] {
        assert_eq!(findings(behind), first, "{behind}");
        let inside = findings(&format!("{behind} 1\n(+ 1 true)"));
        assert!(first.iter().all(|of| inside.contains(of)), "{behind}");
        assert!(inside.iter().any(|of| !first.contains(of)), "{behind}");
    }
}

/// PREV-04: a `prev` over the same name in the start value of another one gets the hint where the inner one
/// stands, whatever has the name: a binding or a definition.
#[test]
fn every_name_has_the_hint_on_a_second_prev() {
    let hints = |before: &str, last: &str, after: &str| {
        let text = format!("{before}\n(+ 1\n(prev Rot (prev Rot {last}))){after}");
        let (Outcome::Error { findings } | Outcome::Values { findings, .. }) = answer(&text, 3)
        else {
            panic!("{text}");
        };
        let hints = findings.into_iter().filter(|of| of.code == "W-HINWEIS-02");
        hints.map(|of| of.line).collect::<Vec<_>>()
    };
    let of_a_binding = hints("(let [Rot 1]", "1", ")");
    assert!(!of_a_binding.is_empty());
    for definition in [
        "(defop Rot [] -> Int 1)",
        "(defrecord Rot (a Int))",
        "(defenum Farbe (Rot) (Gelb))",
    ] {
        assert_eq!(hints(definition, "1", ""), of_a_binding, "{definition}");
    }
}

/// ADR-0053 sentence 5: no depth of `if` or `prev` makes the engine abort.
#[test]
fn no_depth_of_if_or_prev_aborts() {
    let deep = 20_000;
    let around = |open: &str, leaf: &str, close: &str| {
        format!("{}{leaf}{}", open.repeat(deep), close.repeat(deep))
    };
    for text in [
        around("(if true ", "1", " 2)"),
        around("(if false 2 ", "1", ")"),
        around("(prev ", "1", " 0)"),
        around("(prev 1 ", "0", ")"),
        format!("(let [n 1] {})", around("(prev n ", "0", ")")),
        // What stands in the start value of each may still become that of another (PREV-14).
        format!("(let [n 1] {})", around("(prev n ", "_", ")")),
    ] {
        assert_eq!(answer(&text, 3), answer(&text, 3));
    }
}
