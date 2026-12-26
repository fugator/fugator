//! Relations between the effects of programs (AGENTS.md rule 30). What a program sends is not
//! stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 7;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Values with and without state.
const VALUES: &[&str] = &[
    "7",
    "2.5",
    "true",
    ":k",
    "\"s\"",
    "(nothing)",
    "(let [n (+ (prev n 0) 1)] n)",
    "(+ 0.5 (prev 1.5 0.0))",
    "(if (entered?) 1 2)",
    "(vec2 0.5 1.0)",
    "(generate (vox 2 1 1) (fn [p] (< p.px.x 1)))",
    "(readback (sum (generate (vox 2 1 1) (fn [p] p.uvw.x))) 0.0)",
];

/// Values that lie on the GPU and have no sides, by themselves and in others.
const ON_THE_GPU: &[&str] = &[
    "(sum (generate (vox 2 1 1) (fn [p] p.uvw.x)))",
    "(texel (generate (vox 2 1 1) (fn [p] (< p.px.x 1))) (ivec3 0 0 0))",
    "[(count (generate (vox 2 1 1) (fn [p] 1)))]",
    "(pool Int :capacity 2)",
    "(pair (sum (generate (vox 2 1 1) (fn [p] p.uvw.x))) 1)",
    "{1 (texel (generate (vox 2 1 1) (fn [p] (< p.px.x 1))) (ivec3 0 0 0))}",
    "[(pair 1 {2 (pool Int :capacity 2)})]",
];

/// Conditions that hold in every, no or some ticks.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(entered?)",
    "(let [g (not (prev g false))] g)",
    "(let [n (+ (prev n 0) 1)] (= (mod n 3) 0))",
];

/// EFFECT-09, EFFECT-19, PORT-13: a `send` sends in each tick what its value gives there, to its target,
/// and its own value is that of `(nothing)`.
#[test]
fn a_send_sends_what_its_value_gives() {
    let nothing = ticks("(nothing)");
    for (value, target) in VALUES.iter().zip(["p", "q", "a-b"].iter().cycle()) {
        let sent = ticks(&format!("(send {value} -> {target})"));
        for ((sent, alone), nothing) in sent.iter().zip(ticks(value)).zip(&nothing) {
            let [effect] = sent.effects.as_slice() else {
                panic!("{value}: {sent:?}")
            };
            assert_eq!(effect.target, *target);
            assert_eq!(Some(&effect.value), alone.value.as_ref(), "{value}");
            assert_eq!(sent.value, nothing.value, "{value}");
        }
    }
}

/// RASTER-93: `main` sends a value that lies on the GPU as it is, and one that rests sends nothing.
#[test]
fn a_value_on_the_gpu_is_sent_as_it_is() {
    for value in ON_THE_GPU {
        let send = format!("(send {value} -> p)");
        for (sent, alone) in ticks(&send).iter().zip(ticks(value)) {
            let [effect] = sent.effects.as_slice() else {
                panic!("{send}: {sent:?}")
            };
            assert_eq!(Some(&effect.value), alone.value.as_ref(), "{send}");
        }
        let resting = ticks(&format!("(when false {send})"));
        assert_eq!(resting, ticks("(when false (send 1 -> p))"), "{send}");
    }
}

/// EFFECT-18: `(when c k)` is `(if c k (nothing))`.
#[test]
fn a_when_is_an_if_with_nothing() {
    for condition in CONDITIONS {
        for value in VALUES {
            let send = format!("(send {value} -> p)");
            assert_eq!(
                ticks(&format!("(when {condition} {send})")),
                ticks(&format!("(if {condition} {send} (nothing))")),
                "{condition} {send}"
            );
        }
    }
}

/// EFFECT-08, EFFECT-14: the effects of a tick come in the order of the text, wherever they stand, and
/// a binding with an effect is computed although nothing needs its value.
#[test]
fn effects_come_in_the_order_of_the_text() {
    let targets = |text: &str| -> Vec<Vec<String>> {
        ticks(text)
            .into_iter()
            .map(|t| t.effects.into_iter().map(|e| e.target).collect())
            .collect()
    };
    for (a, b) in [("p", "q"), ("q", "p")] {
        let (a, b) = (format!("(send 1 -> {a})"), format!("(send 2 -> {b})"));
        let written = targets(&format!("{a} {b} 0"));
        for other in [
            format!("(let [x {a}] {b} 0)"),
            format!("(let [x {a} y {b}] 0)"),
            format!("(let [x (do {a} 1) y (do {b} 2)] (+ y x))"),
            format!("(do {a} {b} 0)"),
            format!("(if true (do {a} {b} 0) 0)"),
            format!("(reset-when true {a} {b} 0)"),
        ] {
            assert_eq!(targets(&other), written, "{other}");
        }
    }
}

/// EFFECT-15: what an argument sends comes before what the call around it sends.
#[test]
fn effects_of_an_argument_come_first() {
    for (first, second) in [("p", "q"), ("q", "p")] {
        let (sent, then) = (format!("(send 1 -> {first})"), format!("-> {second})"));
        assert_eq!(
            ticks(&format!("(send (do {sent} 2) {then}")),
            ticks(&format!("{sent} (send 2 {then}")),
        );
    }
}

/// EFFECT-08, EFFECT-19: an effect before the last expression changes no value of a program.
#[test]
fn an_effect_changes_no_value() {
    for condition in CONDITIONS {
        for value in VALUES {
            let with = ticks(&format!("(when {condition} (send {value} -> p)) {value}"));
            let without = ticks(value);
            let of = |ticks: &[Tick]| -> Vec<Option<Value>> {
                ticks.iter().map(|t| t.value.clone()).collect()
            };
            assert_eq!(of(&with), of(&without), "{condition} {value}");
        }
    }
}

/// EFFECT-05, EFFECT-16: a `for-each` whose body has the type `Unit` has it too, and does for each
/// element in their order what its body does.
#[test]
fn a_for_each_of_effects_does_them_in_order() {
    let around = |text: &str| {
        format!(
            "(defop all [(l (List a))] -> (List a) (for-each [y l] y))\n\
             (let [n (+ (prev n 0) 1)] {text})"
        )
    };
    for body in [
        "(send x -> p)",
        "(when (< x n) (send (+ x n) -> p))",
        "(do (send x -> p) (send n -> q))",
        "(send (let [s (+ (prev s 0) x)] s) -> p)",
        "(fold (send x -> p) (all [2 1]) (fn [a b] a))",
        "(for-each [z [x n]] (send z -> p))",
    ] {
        let one = |x: &str| format!("(let [x {x}] {body})");
        assert_eq!(
            ticks(&around(&format!("(for-each [x [3 n 1]] {body})"))),
            ticks(&around(&format!("{} {} {}", one("3"), one("n"), one("1")))),
            "{body}"
        );
        assert_eq!(
            ticks(&around(&format!("(for-each [x (list Int)] {body})"))),
            ticks(&around("(nothing)")),
            "{body}"
        );
    }
}
