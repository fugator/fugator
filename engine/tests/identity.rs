//! Relations between ids, hashes and random numbers (AGENTS.md rule 30). Which bits they have is
//! not stated here; the comparison with the model judges that.

use std::collections::HashSet;

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

fn values(text: &str) -> Vec<Value> {
    ticks(text).into_iter().filter_map(|t| t.value).collect()
}

/// Arguments that are no two alike.
const PARTS: &[&str] = &[
    "0", "1", "-1", "0.5", "true", "false", ":a", ":b", "\"a\"", "\"b\"", "\"\"", "0 0", "0 1",
    "1 0",
];

fn all_apart(values: &[Value]) {
    for (k, a) in values.iter().enumerate() {
        for b in &values[k + 1..] {
            assert_ne!(a, b, "{values:?}");
        }
    }
}

/// ID-04, RAND-05: `id-of`, `hash` and `hash-float` give by their arguments alone: the same in each
/// tick, at each place and in each island.
#[test]
fn what_hangs_on_arguments_is_the_same_everywhere() {
    for of in ["id-of", "hash", "hash-float"] {
        for part in PARTS {
            let call = format!("({of} {part})");
            let alone = values(&call);
            assert_eq!(alone.iter().filter(|v| **v == alone[0]).count(), TICKS);
            for other in [
                format!("(let [x {call} y {call}] (if (= x y) x {call}))"),
                format!("(let [f (fn [] {call})] (f))"),
                format!("(let [f (fn [x] x)] (f {call}))"),
                format!("(if (entered?) {call} {call})"),
            ] {
                assert_eq!(values(&other), alone, "{other}");
            }
        }
    }
}

/// ID-04, ID-05: other arguments give another id, and `new-id` gives none that `id-of` gives.
#[test]
fn other_arguments_give_other_ids() {
    let mut ids: Vec<Value> = PARTS
        .iter()
        .map(|part| values(&format!("(id-of {part})")).remove(0))
        .collect();
    ids.extend(values("(new-id)"));
    ids.extend(values("(new-id 1)"));
    all_apart(&ids);
}

/// ID-03: two ids of `new-id` are alike only where place, tick and salt are.
#[test]
fn new_ids_are_new() {
    for same in ["(let [a (new-id)] (= a a))", "(let [a (new-id 1)] (= a a))"] {
        assert_eq!(values(same), values("true"));
    }
    for other in [
        "(= (new-id) (new-id))",
        "(= (new-id 1) (new-id 1))",
        "(let [a (new-id) b (new-id)] (= a b))",
        "(let [a (new-id 1)] (= a (new-id 2)))",
        "(let [a (new-id)] (= a (prev a (id-of 0))))",
        "(defop f [] -> Id (new-id)) (= (f) (f))",
    ] {
        assert_eq!(values(other), values("false"), "{other}");
    }
}

/// RAND-01, RAND-05: a random number and that of a hash lie from 0 to below 1.
#[test]
fn random_numbers_stay_in_their_bounds() {
    let mut seen = HashSet::new();
    for part in PARTS {
        for call in [
            format!("(random {part})"),
            format!("(hash-float {part})"),
            format!("(let [a (random) b (random {part})] (if (< a b) a b))"),
        ] {
            for value in values(&call) {
                let Value::Float(x) = value else {
                    panic!("{call}: {value:?}")
                };
                assert!((0.0..1.0).contains(&x), "{call}: {x}");
                seen.insert(x.to_bits());
            }
        }
    }
    assert!(seen.len() > 100, "{}", seen.len());
}

/// RAND-01, RAND-02, RAND-03: a random number hangs on its place, its tick and its salt, not on
/// what stands beside it, and a run gives it again.
#[test]
fn a_random_number_hangs_on_its_place() {
    let alone = values("(let [a (random)] a)");
    all_apart(&alone);
    for other in [
        "(let [a (random)] a)",
        "(let [b 1 a (random)] a)",
        "(let [b (random) a (random)] a)",
        "(let [a (random) b (random 3)] a)",
        "(send 1 -> p) (let [a (random)] a)",
        "(defisland i :tick 120 :out [(n Float :init 0.0)] (send (random) -> n)) (let [a (random)] a)",
    ] {
        assert_eq!(values(other), alone, "{other}");
    }
    for other in ["(let [b (random)] b)", "(let [a (random 1)] a)"] {
        assert_ne!(values(other), alone, "{other}");
    }
}
