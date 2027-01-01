//! Relations between the answers to programs with lists, pools and the operations over them
//! (AGENTS.md rule 30). What such a program gives is not stated here; the comparison with the
//! model judges that. Where a relation is asked, both sides must give values.

use fugator::{Outcome, Program, Recording, Value, run};

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(8))
}

/// The reason to stop; a panic where there is none.
fn stop(text: &str) -> String {
    let Outcome::Stop { reason, .. } = answer(text) else {
        panic!("{text}: it does not stop");
    };
    reason
}

/// The values of the ticks, a `Float` in the shortest text that gives its bits; a panic where
/// there are none.
fn values(text: &str) -> Vec<Value> {
    let Outcome::Values { ticks, .. } = answer(text) else {
        panic!("{text}: no values: {:?}", answer(text));
    };
    let value = |t: fugator::Tick| t.value.expect("main has an expression");
    ticks.into_iter().map(value).collect()
}

fn same(a: &str, b: &str) {
    let [x, y] = [a, b].map(|text| format!("{:?}", values(text)));
    assert_eq!(x, y, "{a}\n{b}");
}

/// Lists of `Int` in a program that counts its ticks in `t`: some change, and some are empty.
const LISTS: &[&str] = &[
    "[1 2 3]",
    "[t]",
    "[3 1 2 3 -7]",
    "(range t)",
    "(if (< t 4) [1 t] [t t 5])",
    "(if (= (mod t 2) 0) (range 0) [t])",
    "(prev (range t) [9])",
    "(filter (range 9) (fn [x] (= (mod x 3) (mod t 3))))",
];

/// Conditions on an element `x`.
const CONDITIONS: &[&str] = &[
    "(< x 3)",
    "(= (mod x 2) 0)",
    "(not (= x t))",
    "true",
    "false",
];

fn ticking(body: &str) -> String {
    format!("(let [t (+ (prev t 0) 1)] {body})")
}

/// COLL-30: what gives an operation its function has the finding of the function where it has an effect.
#[test]
fn no_effect_stands_in_a_delegate() {
    for operation in [
        "(filter [1 2] ?)",
        "(fold 0 [1 2] ?)",
        "(iterate 0 2 ?)",
        "(iterate-all 0 2 ?)",
    ] {
        let binder = match operation.starts_with("(filter") {
            true => "x",
            false => "a x",
        };
        let value = match operation.starts_with("(filter") {
            true => "true",
            false => "a",
        };
        let program = |delegate: String| operation.replace('?', &delegate);
        let effect = "(when true (nothing))";
        let beside = program(format!("(let [u {effect}] (fn [{binder}] {value}))"));
        let inside = program(format!("(fn [{binder}] (let [u {effect}] {value}))"));
        let given = answer(&beside);
        assert!(
            matches!(given, Outcome::Error { .. }),
            "{beside}: {given:?}"
        );
        assert_eq!(given, answer(&inside), "{operation}");
    }
}

/// COLL-46, COLL-50: `sum` is the `fold` with `+` from 0, and `count` the one that adds 1.
#[test]
fn an_aggregate_is_a_fold() {
    for xs in LISTS {
        for (of, step) in [("sum", "(+ a x)"), ("count", "(+ a 1)")] {
            same(
                &ticking(&format!("({of} {xs})")),
                &ticking(&format!("(fold 0 {xs} (fn [a x] {step}))")),
            );
        }
        for c in CONDITIONS {
            same(
                &ticking(&format!("(all (for-each [x {xs}] {c}))")),
                &ticking(&format!("(not (any (for-each [x {xs}] (not {c}))))")),
            );
        }
    }
}

/// COLL-22: in which order lists are joined changes nothing, an empty one adds nothing, and the
/// elements of both are counted.
#[test]
fn appending_joins_lists() {
    for a in LISTS {
        // What `append` appends to is no `Seq` (COLL-65).
        let a = &format!("(append [] {a})");
        same(&ticking(a), &ticking(&format!("(append {a} [])")));
        for b in LISTS {
            let b = &format!("(append [] {b})");
            same(
                &ticking(&format!("(append (append {a} {b}) {a})")),
                &ticking(&format!("(append {a} (append {b} {a}))")),
            );
            same(
                &ticking(&format!("(count (append {a} {b}))")),
                &ticking(&format!("(+ (count {a}) (count {b}))")),
            );
        }
    }
}

/// COLL-33: a `filter` keeps the order, so two of them can change places, and one that keeps every
/// element is its list.
#[test]
fn filters_change_places() {
    for xs in LISTS {
        same(
            &ticking(xs),
            &ticking(&format!("(filter {xs} (fn [x] true))")),
        );
        for a in CONDITIONS {
            for b in CONDITIONS {
                same(
                    &ticking(&format!("(filter (filter {xs} (fn [x] {a})) (fn [x] {b}))")),
                    &ticking(&format!("(filter (filter {xs} (fn [x] {b})) (fn [x] {a}))")),
                );
            }
        }
    }
}

/// COLL-33: `iterate` is a `fold` over the numbers of its steps, and its value is the last stage
/// of an `iterate-all`.
#[test]
fn an_iteration_is_a_fold_over_its_steps() {
    for step in ["(+ a i)", "(* a 2)", "i", "(if (< a 9) (+ a 3) a)"] {
        same(
            &ticking(&format!("(iterate t (mod t 5) (fn [a i] {step}))")),
            &ticking(&format!("(fold t (range (mod t 5)) (fn [a i] {step}))")),
        );
        same(
            &ticking(&format!("(iterate t 4 (fn [a i] {step}))")),
            &ticking(&format!(
                "(fold 0 (iterate-all t 4 (fn [a i] {step})) (fn [a x] x))"
            )),
        );
    }
}

/// COLL-14, COLL-17, COLL-24: a pool with places enough holds what is appended to it, in this
/// order; an operation goes over its filled places like over the list of them.
#[test]
fn a_pool_with_places_enough_holds_what_is_appended() {
    for ring in ["", " :overflow :ring"] {
        let empty = format!("(pool Int :capacity 40 :domain :cpu{ring})");
        for xs in LISTS {
            let pool = format!("(append {empty} {xs})");
            same(&ticking(xs), &ticking(&format!("(append [] {pool})")));
            same(
                &ticking(&format!("(count {xs})")),
                &ticking(&format!("(count {pool})")),
            );
            same(
                &ticking(&format!("(fold 1 {xs} (fn [a x] (+ (* a 2) x)))")),
                &ticking(&format!("(fold 1 {pool} (fn [a x] (+ (* a 2) x)))")),
            );
            for c in CONDITIONS {
                same(
                    &ticking(&format!("(filter {xs} (fn [x] {c}))")),
                    &ticking(&format!("(append [] (filter {pool} (fn [x] {c})))")),
                );
            }
        }
    }
}

/// COLL-25, COLL-26: a pool that is full drops what comes, and one with `:overflow :ring` keeps
/// the last ones; either never holds more than it has places.
#[test]
fn a_full_pool_drops_or_replaces() {
    let pool = |n: usize, rest: &str| format!("(pool Int :capacity {n} :domain :cpu{rest})");
    for n in 0..5 {
        let numbers = format!("(range {n})");
        same(
            &format!("(append {} {numbers})", pool(n, "")),
            &format!("(append {} (range 20))", pool(n, "")),
        );
        // The last `n` of 20, whichever place each of them has.
        same(
            &format!("(sum (append {} (range 20)))", pool(n, " :overflow :ring")),
            &format!("(sum (filter (range 20) (fn [x] (not (< x (- 20 {n}))))))"),
        );
        same(
            &format!("(append {} {numbers})", pool(n, "")),
            &pool(n, " :init (fn [i] i)"),
        );
    }
}

/// COLL-24, COLL-36: a place that a `filter` empties is the next to be filled, and no other
/// element moves.
#[test]
fn a_filter_empties_places_and_moves_nothing() {
    let pool = "(pool Int :capacity 6 :domain :cpu :init (fn [i] i))";
    for gone in 0..6 {
        same(
            pool,
            &format!("(append (filter {pool} (fn [x] (not (= x {gone})))) [{gone}])"),
        );
    }
}

/// COLL-21: events or a pool beside another collection of a `for-each` are an error, whichever of the two comes
/// first.
#[test]
fn events_and_pools_stand_alone_in_a_for_each() {
    const ISLAND: &str = "(defisland a :tick 60 :out [(e (Events Int))] (send 1 -> e))";
    let found = |heads: [&str; 2]| {
        let text = format!("{ISLAND}\n(for-each [x {} y {}] 1)", heads[0], heads[1]);
        match answer(&text) {
            Outcome::Error { findings } => findings,
            other => panic!("{text}: {other:?}"),
        }
    };
    let first = found(["(port a e)", "[1 2]"]);
    for alone in [
        "(port a e)",
        "(pool Int :capacity 2 :domain :cpu)",
        "(pool Int :capacity 2)",
    ] {
        for beside in ["[1 2]", "(iterate-all 0 3 (fn [s i] i))"] {
            assert_eq!(found([alone, beside]), first, "{alone} {beside}");
            assert_eq!(found([beside, alone]), first, "{alone} {beside}");
        }
    }
}

/// TYPE-29: an empty list whose type nothing says has its finding also where it stands for the type of a
/// pool, beside what else is wrong there.
#[test]
fn an_empty_list_has_its_finding_as_the_type_of_a_pool() {
    let found = |text: &str| match answer(text) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    };
    let of_a_list = found("(count [])");
    for pool in [
        "(pool [] :capacity 2 :domain :cpu)",
        "(pool [] :capacity 2)",
    ] {
        let of_a_pool = found(&format!("(count {pool})"));
        assert!(of_a_list.iter().all(|of| of_a_pool.contains(of)), "{pool}");
    }
}

/// ADR-0053 sentence 5: many lanes that share lists, of which some take one and some another, give
/// what those lanes give apart from one another.
#[test]
fn lanes_that_share_lists_take_their_own() {
    let lists = "a (append [] (range 50)) b (append [t] (range 7)) c (pool Int :capacity 9 :domain :cpu) \
                 d (append c [t 1])";
    for (a, b) in [
        ("a", "b"),
        ("b", "a"),
        ("[a b]", "[b]"),
        ("c", "d"),
        ("[c]", "[d c]"),
    ] {
        let part = |from: usize, to: usize, x: &str| {
            format!("(for-each [x (filter (range {to}) (fn [x] (not (< x {from}))))] {x})")
        };
        let whole = part(0, 30, &format!("(if (< x 11) {a} {b})"));
        let apart = format!(
            "(append (append [] {}) {})",
            part(0, 11, a),
            part(11, 30, b)
        );
        same(
            &format!("(let [t (+ (prev t 0) 1) {lists}] {whole})"),
            &format!("(let [t (+ (prev t 0) 1) {lists}] {apart})"),
        );
    }
}

/// ADR-0053 sentence 5: a program stops at a limit of the engine before it takes the memory.
#[test]
fn a_tick_has_a_limit_of_elements() {
    for text in [
        "(count (range 2000000000))",
        "(count (pool Int :capacity 2000000000 :domain :cpu))",
        "(let [xs (append [] (range 1000000))] (count (for-each [x xs] (append xs [x]))))",
        "(let [xs (range 1000000)] (count (for-each [x xs] (filter xs (fn [y] true)))))",
        "(let [p (pool Int :capacity 1000000 :domain :cpu)] \
         (count (for-each [x (range 1000)] (filter p (fn [y] true)))))",
        "(let [a (range 1000000) b (range 999999)] (count (for-each [x (range 1000)] \
         (iterate a 100 (fn [s i] (if (< x 500) s b))))))",
        // Lists that share their elements are written out apart in the value of `main`.
        "(let [xs (range 100000)] (for-each [x (range 100000)] xs))",
        "(let [xs (range 5000) ys (for-each [x (range 5000)] xs)] (for-each [x (range 5000)] ys))",
    ] {
        assert_eq!(stop(text), "more elements than the engine counts", "{text}");
    }
    // So does a record that holds one twice, in every lane that names it.
    let mut records = "(defrecord R0 (a Float) (b Float))\n".to_string();
    let mut bound = "r0 (R0 :a 1.0 :b 1.0)".to_string();
    for k in 1..12 {
        let before = k - 1;
        records += &format!("(defrecord R{k} (a R{before}) (b R{before}))\n");
        bound += &format!(" r{k} (R{k} :a r{before} :b r{before})");
    }
    for body in ["r11", "(prev r11 r11)"] {
        let text = format!("{records}(let [{bound}] (count (for-each [x (range 100000)] {body})))");
        assert_eq!(
            stop(&text),
            "more elements than the engine counts",
            "{body}"
        );
    }
    let text = "a".repeat(20_000);
    let text = format!("(for-each [x (range 1000000)] \"{text}\")");
    assert_eq!(stop(&text), "more elements than the engine counts");
}

/// ADR-0053 sentence 5: each name of a value counts like a value of its own, although they share it until
/// lanes come to them.
#[test]
fn names_of_a_large_value_count() {
    let program = |names: usize| {
        let fields = |of: &str| -> String { (0..64).map(|k| format!("{of}{k} ")).collect() };
        let record = fields("(a").replace(' ', " Float) ");
        let value = fields(":a").replace(' ', " x ");
        let bound: String = (0..names).map(|k| format!("n{k} v ")).collect();
        let read: String = (0..names).map(|k| format!("n{k}.a1 ")).collect();
        format!(
            "(defrecord R {record})\n(sum (for-each [y (range 2000)] \
             (let [x (float y) v (R {value}) {bound}] (+ {read} x))))"
        )
    };
    values(&program(9));
    let text = program(300);
    assert_eq!(stop(&text), "more elements than the engine counts");
}

/// ADR-0053 sentence 5: a program stops at a limit of the engine where a tick would have no end.
#[test]
fn a_tick_has_a_limit_of_steps() {
    for text in [
        "(let [xs (range 1000000)] (count (for-each [x xs] (sum xs))))",
        "(let [xs (range 1000000)] (count (for-each [x xs] (max-of xs :else 0))))",
        "(let [xs (range 100000)] (count (for-each [x xs] \
         (append (pool Int :capacity 1 :domain :cpu :overflow :ring) xs))))",
        "(let [xs (range 1000000) ys (range 1000000)] \
         (fold 0 (range 1000000) (fn [a x] (+ a (count [xs ys])))))",
    ] {
        assert_eq!(stop(text), "more steps than the engine counts", "{text}");
    }
    // A body that gives a text is no kernel, which would compare these once for all elements.
    let text = "a".repeat(20_000);
    let text = format!(
        "(let [s \"{text}\"] (count (for-each [x (range 1000000)] (if (= s \"{text}\") s \"\"))))"
    );
    assert_eq!(stop(&text), "more steps than the engine counts");
}

/// COLL-33, COLL-34: a loop goes on as far as its tick has steps, however many rounds it makes. So a long one gives what
/// two give of which the second begins with the value of the first.
#[test]
fn a_long_loop_is_two_short_ones() {
    // The value it begins with, a step with `I` for the place in the whole loop, and half of its rounds.
    let loops = [
        (
            "0",
            "(mod (+ (* (mod (+ (* a 5) I) 1001) 7) (* (mod I 13) (mod a 11))) 997)",
            600_000,
        ),
        (
            "0.5",
            "(+ (* a 0.5) (* (sin (float I)) (cos (* a (float (mod I 13))))))",
            150_000,
        ),
        (
            "(vec2 0.0 1.0)",
            "(vec2 (sin (+ a.y (float (mod I 7)))) (cos (- a.x (* a.y (float (mod I 5))))))",
            150_000,
        ),
    ];
    for (start, step, half) in loops {
        let first = format!("(fn [a i] {})", step.replace('I', "i"));
        let second = format!("(fn [a i] {})", step.replace('I', &format!("(+ i {half})")));
        let whole = 2 * half;
        same(
            &format!("(fold {start} (range {whole}) {first})"),
            &format!("(fold (fold {start} (range {half}) {first}) (range {half}) {second})"),
        );
        same(
            &format!("(iterate {start} {whole} {first})"),
            &format!("(iterate (iterate {start} {half} {first}) {half} {second})"),
        );
    }
}

/// COLL-33, COLL-34: a function that a step makes and no later one needs takes no place for good, so
/// a thousand steps with one each end like those without.
#[test]
fn functions_of_past_steps_take_no_place() {
    let made = "(iterate (fn [x] x) 5 (fn [g k] (fn [y] (+ y 1))))";
    same(
        &format!("(iterate 0 1000 (fn [s i] (let [f {made}] (f s))))"),
        "(iterate 0 1000 (fn [s i] (+ s 1)))",
    );
}

/// ADR-0053 sentence 5: lanes share a text, so many of them take no more memory than few. How many
/// there are, EACH-02 and COLL-45 say.
#[test]
fn lanes_share_a_text() {
    let text = "a".repeat(1_000_000);
    for (of, many) in [
        (
            format!("(for-each [x (range 1000000)] \"{text}\")"),
            1_000_000,
        ),
        (
            format!("(let [s \"{text}\"] (for-each [x (range 1000000)] s))"),
            1_000_000,
        ),
        (format!("(iterate-all \"{text}\" 999 (fn [s i] s))"), 1000),
    ] {
        same(&format!("(count {of})"), &format!("(count (range {many}))"));
    }
}
