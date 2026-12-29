//! Relations between the answers to programs of values and the eight operators (AGENTS.md rule 30).
//! What such a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

/// Leaves of every kind the engine has, with the ends of the ranges among them.
const LEAVES: &[&str] = &[
    "0",
    "1",
    "7",
    "-1",
    "-7",
    "2147483647",
    "-2147483648",
    "2147483648",
    "0.0",
    "-0.0",
    "0.5",
    "0.1",
    "3.5",
    "16777217.0",
    "340282346638528859811704183484516925440.0",
    "0.000000000000000000000000000000000000000000001",
    "true",
    "false",
    "\"a\\n\\\"\"",
    "\"\"",
    ":a",
    "08",
];

const HEADS: &[&str] = &["+", "-", "*", "/", "mod", "<", "=", "not"];

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % n
    }
}

/// An expression of leaves and operators, put together by chance.
fn expression(chance: &mut Chance, depth: usize) -> String {
    if depth == 0 || chance.below(3) == 0 {
        return LEAVES[chance.below(LEAVES.len())].to_string();
    }
    let head = HEADS[chance.below(HEADS.len())];
    let count = match head {
        "not" => 1,
        "mod" | "<" | "=" => 2,
        "-" => 1 + chance.below(3),
        _ => 2 + chance.below(2),
    };
    let args: Vec<String> = (0..count).map(|_| expression(chance, depth - 1)).collect();
    format!("({head} {})", args.join(" "))
}

fn expressions() -> Vec<String> {
    let mut chance = Chance(1);
    (0..20_000).map(|_| expression(&mut chance, 3)).collect()
}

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

/// ZS-10, TICK-02: without a cell, every tick and every run give the same value to the bit, and an
/// error comes with a finding that is one (ADR-0054 sentences 2 and 3).
#[test]
fn a_program_without_state_gives_the_same_again() {
    for text in expressions() {
        let first = answer(&text);
        let second = answer(&text);
        assert_eq!(bits(&first), bits(&second), "{text}");
        match first {
            Outcome::Values {
                ref findings,
                ref ticks,
            } => {
                assert!(!findings.iter().any(|f| f.is_error()), "{text}");
                assert_eq!(ticks.len(), 2, "{text}");
                let values = bits(&first).expect("values");
                assert_eq!(values[0], values[1], "{text}");
            }
            Outcome::Error { ref findings } => {
                assert!(findings.iter().any(|f| f.is_error()), "{text}")
            }
            Outcome::Stop { ref reason, .. } => assert!(!reason.is_empty(), "{text}"),
        }
    }
}

/// NUM-03, NUM-11, NUM-17, NUM-18: two expressions that compute the same give the same value or
/// none, and a difference is the sum with the negation (NUM-03, NUM-11); LIB-04: more arguments
/// are computed from the left.
#[test]
fn expressions_that_compute_the_same_agree() {
    let mut chance = Chance(2);
    for _ in 0..4_000 {
        let [a, b, c] = [1, 2, 3].map(|_| expression(&mut chance, 2));
        for (one, other) in [
            (format!("(+ {a} {b})"), format!("(+ {b} {a})")),
            (format!("(* {a} {b})"), format!("(* {b} {a})")),
            (format!("(= {a} {b})"), format!("(= {b} {a})")),
            (format!("(- {a} {b})"), format!("(+ {a} (- {b}))")),
            (format!("(+ {a} {b} {c})"), format!("(+ (+ {a} {b}) {c})")),
            (format!("(- {a} {b} {c})"), format!("(- (- {a} {b}) {c})")),
            (format!("(* {a} {b} {c})"), format!("(* (* {a} {b}) {c})")),
            (format!("(/ {a} {b} {c})"), format!("(/ (/ {a} {b}) {c})")),
        ] {
            let (x, y) = (bits(&answer(&one)), bits(&answer(&other)));
            if x.is_some() && y.is_some() {
                assert_eq!(x, y, "{one} and {other}");
            }
        }
        // NUM-18: no two values are each less than the other.
        let less = |x: &str, y: &str| {
            bits(&answer(&format!("(< {x} {y})"))).is_some_and(|v| v[0] == "Bool(true)")
        };
        assert!(!(less(&a, &b) && less(&b, &a)), "{a} {b}");
    }
}

/// 54-types: a comparison and `not` give a `Bool`, `mod` an `Int`, and a number with a point makes
/// the number beside it a `Float` (NUM-07, NUM-09).
#[test]
fn a_value_is_of_the_kind_of_its_operator() {
    let mut chance = Chance(3);
    for _ in 0..4_000 {
        let [a, b] = [1, 2].map(|_| expression(&mut chance, 2));
        for (text, wanted) in [
            (format!("(< {a} {b})"), "Bool"),
            (format!("(= {a} {b})"), "Bool"),
            (format!("(not {a})"), "Bool"),
            (format!("(mod {a} {b})"), "Int"),
            (format!("(+ {a} 0.5)"), "Float"),
        ] {
            if let Outcome::Values { ticks, .. } = answer(&text) {
                let kind = match ticks[0].value.as_ref().expect("main has an expression") {
                    Value::Int(_) => "Int",
                    Value::Float(_) => "Float",
                    Value::Bool(_) => "Bool",
                    Value::String(_) => "String",
                    Value::Keyword(_) => "Keyword",
                    Value::Size(_) => "Size",
                    Value::Raster { .. } => "Raster",
                    Value::Layers(_) => "rasters",
                    Value::Curve(_) => "Curve",
                    Value::Mesh(_) => "Mesh",
                    Value::Anim(_) => "Anim",
                    Value::List(_) | Value::Pool { .. } => "a collection",
                    Value::Pair(_) => "Pair",
                    Value::Map(_) => "Map",
                    Value::Record { .. } => "Record",
                    Value::Vector(_) => "a vector",
                    Value::Stereo(_) => "a sample",
                    Value::Case { .. } => "Case",
                    Value::Unit => "Unit",
                    Value::ShowTime(_) => "ShowTime",
                    Value::Duration(_) => "Duration",
                    Value::Civil(..) => "civil time",
                    Value::Id(_) => "Id",
                    Value::Events(_) => "Events",
                    Value::Audio(_) => "Audio",
                    Value::Layout(_) => "a text that is set",
                    Value::ToWrite { .. } => "a file",
                    Value::OscMessage { .. } => "a message",
                    Value::Medium(_) => "a picture or a film",
                    Value::Picture(_) => "a picture on a device",
                };
                assert_eq!(kind, wanted, "{text}");
            }
        }
    }
}

/// ADR-0053 sentence 5, limits as counters: the depth of a program is counted, and the engine
/// neither recurses with it nor fails at it; it answers, the same way twice.
#[test]
fn a_deeply_nested_program_is_answered() {
    let depth = 100_000;
    for (open, leaf) in [("(not ", "true"), ("(- ", "1"), ("(+ 0.5 ", "1")] {
        let text = format!("{}{leaf}{}", open.repeat(depth), ")".repeat(depth));
        assert_eq!(answer(&text), answer(&text), "{open}");
    }
}
