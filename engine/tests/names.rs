//! Relations between the answers to programs with `let`, `do` and names (AGENTS.md rule 30).
//! What such a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

/// Expressions without a name, of several types; some have no value.
const EXPRESSIONS: &[&str] = &[
    "0",
    "7",
    "-2147483648",
    "0.5",
    "-0.0",
    "true",
    "\"s\"",
    ":k",
    "(+ 1 2)",
    "(/ 1.0 4.0)",
    "(mod 7 0)",
    "(< 1 2)",
    "(not false)",
    "(+ true 1)",
    "(* 340282346638528859811704183484516925440.0 2.0)",
];

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(2))
}

/// The values of the ticks with the bits of each `Float`; none where there are no values.
fn bits(outcome: &Outcome) -> Option<Vec<String>> {
    match outcome {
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

/// LET-05, LET-06: a name that stands for an expression gives what the expression gives.
#[test]
fn a_name_gives_the_value_of_its_expression() {
    for expression in EXPRESSIONS {
        let direct = bits(&answer(expression));
        for named in [
            format!("(let [a {expression}] a)"),
            format!("(let [a {expression} b a] b)"),
            format!("(let [a {expression}] (let [a a] a))"),
        ] {
            assert_eq!(bits(&answer(&named)), direct, "{named}");
        }
    }
}

/// LET-13, LET-14: `do` stands for a `let` without a binding, whose value is that of its body.
#[test]
fn do_is_a_let_without_a_binding() {
    for expression in EXPRESSIONS {
        let direct = answer(expression);
        assert_eq!(
            answer(&format!("(do {expression})")),
            answer(&format!("(let [] {expression})")),
            "{expression}"
        );
        assert_eq!(
            bits(&answer(&format!("(do {expression})"))),
            bits(&direct),
            "{expression}"
        );
    }
}

/// INCR-01, LET-09, LET-16: a binding no one needs and the expression at `_` change no value.
#[test]
fn what_no_one_needs_changes_no_value() {
    for unneeded in EXPRESSIONS {
        for needed in EXPRESSIONS {
            let Some(direct) = bits(&answer(needed)) else {
                continue;
            };
            for program in [
                format!("(let [a {unneeded}] {needed})"),
                format!("(let [_ {unneeded}] {needed})"),
            ] {
                if let Some(values) = bits(&answer(&program)) {
                    assert_eq!(values, direct, "{program}");
                }
            }
        }
    }
}

/// LET-02, LET-04, LET-06: which names a program chooses does not count, as long as it chooses
/// them apart alike and each name means without a binding what the others do, nothing (LET-08,
/// LET-10).
#[test]
fn renaming_changes_nothing() {
    for first in EXPRESSIONS {
        for second in EXPRESSIONS {
            let program = |a: &str, b: &str| {
                format!("(let [{a} {first} {b} {second}] (= {a} (let [{a} {b}] {a})))")
            };
            // READ-09: a name may begin with a letter of any script.
            for (a, b) in [("north", "south"), ("über", "ähnlich"), ("λ", "日本")] {
                assert_eq!(
                    answer(&program("a", "b")),
                    answer(&program(a, b)),
                    "{first} {second} {a} {b}"
                );
            }
        }
    }
}

/// Leaves and names a program can put anywhere, well or not.
const PIECES: &[&str] = &[
    "a", "b", "c", "a.x", "_", "if", "not", "1", "0.5", "true", "\"s\"", "08", ".5", "l/a",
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

/// `let`, `do`, calls and names, put together by chance, over several lines.
fn expression(chance: &mut Chance, depth: usize) -> String {
    if depth == 0 || chance.below(3) == 0 {
        return chance.of(PIECES).to_string();
    }
    let space = chance.of(&[" ", " ", " ", "\n "]);
    if chance.below(2) == 0 {
        let pairs: Vec<String> = (0..chance.below(4))
            .map(|_| {
                let name = chance.of(&["a", "b", "c", "_", "if", "not"]);
                format!("{name} {}", expression(chance, depth - 1))
            })
            .collect();
        let body = expression(chance, depth - 1);
        return format!("(let [{}]{space}{body})", pairs.join(space));
    }
    let head = chance.of(&["+", "-", "mod", "<", "=", "not", "do", "a", "let"]);
    let args: Vec<String> = (0..1 + chance.below(2))
        .map(|_| expression(chance, depth - 1))
        .collect();
    format!("({head} {})", args.join(space))
}

/// TICK-02, ADR-0054 sentence 2: the engine gives the same answer to the same program; TICK-01:
/// without state every tick has the same value; LET-03, CYCLE-01: where it gives values, no
/// finding is an error, and an error has no values.
#[test]
fn programs_of_names_keep_the_relations() {
    let mut chance = Chance(2);
    let mut with_values = 0;
    for _ in 0..40_000 {
        let text = expression(&mut chance, 4);
        let outcome = answer(&text);
        assert_eq!(outcome, answer(&text), "{text}");
        match &outcome {
            Outcome::Values { findings, ticks } => {
                with_values += 1;
                assert!(findings.iter().all(|f| !f.is_error()), "{text}");
                assert_eq!(ticks.len(), 2, "{text}");
                assert_eq!(ticks[0], ticks[1], "{text}");
            }
            Outcome::Error { findings } => {
                assert!(findings.iter().any(fugator::Finding::is_error), "{text}");
            }
            Outcome::Stop { reason, .. } => assert!(!reason.is_empty(), "{text}"),
        }
    }
    assert!(with_values > 0);
}

/// ADR-0053 sentence 5: no depth of `let` or of names makes the engine abort.
#[test]
fn no_depth_of_let_aborts() {
    let deep = 20_000;
    let nested = format!("{}1{}", "(let [a ".repeat(deep), "] a)".repeat(deep));
    let bodies = format!("{}a{}", "(let [a 1] ".repeat(deep), ")".repeat(deep));
    let chain: String = (1..deep).map(|k| format!(" a{k} a{}", k - 1)).collect();
    let chain = format!("(let [a0 1{chain}] a{})", deep - 1);
    let circle: String = (1..deep).map(|k| format!(" a{k} a{}", k - 1)).collect();
    let circle = format!("(let [a0 a{}{circle}] 1)", deep - 1);
    for text in [nested, bodies, chain, circle] {
        let outcome = answer(&text);
        assert_eq!(outcome, answer(&text));
    }
}

/// TYPE-33, TYPE-36: which of two definitions with one name stands first makes no difference to what is found, wherever the
/// name is used. Where the model says otherwise, the engine stops, or follows it in a pattern and at a
/// case of such an enum (#1066).
#[test]
fn two_definitions_of_a_name_have_no_order() {
    let definitions = [
        "(defop N [(x Int)] -> Int x)",
        "(defop N [] -> Bool true)",
        "(defnative N [(x Int)] -> Int :crate \"a\" :symbol \"n\")",
        "(defrecord N (x Int))",
        "(defrecord N (x (List Int)))",
        "(defenum N (Qa) (Qb))",
        "(defenum N (Qa (List Int)))",
        "(defenum E (N) (Qc))",
        "(defenum E (N Int))",
        "(definterface N [t] (qd [(x t)] -> Int))",
        "(definterface I [t] (N [(x t)] -> Int))",
        "(defisland N :tick 60 :out [(n Int :init 0)] (send 1 -> n))",
    ];
    let uses = [
        "N",
        "(N 1)",
        "(N :x 1)",
        "(+ 1 (N))",
        "(is (N 1) N)",
        "(let [f N] (f 1))",
        "(map [1 2] N)",
        "(port N n)",
        "(list N)",
        "(count (pool N :capacity 2 :domain :cpu))",
        "(pool Int :capacity 2 :init N)",
        "(generate (rel 1.0) (fn [p] (N 1)))",
        "(let [n (prev n (N 1))] n)",
        "(send (N 1) -> p)",
        "(for-each [i [1 2]] (N i))",
        "(defop g [(x N)] -> N x)",
    ];
    // An island may have the name of an operator.
    let found = |text: &str| match answer(text) {
        Outcome::Stop { .. } => None,
        other => Some(other),
    };
    for (k, one) in definitions.iter().enumerate() {
        for other in &definitions[k + 1..] {
            for used in uses {
                let first = found(&format!("{one} {other}\n{used}"));
                let second = found(&format!("{other} {one}\n{used}"));
                if let (Some(first), Some(second)) = (first, second) {
                    assert_eq!(first, second, "{one} {other} {used}");
                }
            }
        }
    }
}
