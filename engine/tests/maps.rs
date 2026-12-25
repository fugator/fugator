//! Relations between the answers to programs with pairs and maps (AGENTS.md rule 30). What such a program gives is
//! not stated here; the comparison with the model judges that. Where a relation is asked, both sides must give
//! values.

use fugator::{Outcome, Program, Recording, Value, run};

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(8))
}

/// The values of the ticks; a panic where there are none.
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

/// A program that counts its ticks in `t`.
fn ticking(body: &str) -> String {
    format!("(let [t (+ (prev t 0) 1)] {body})")
}

/// Pairs of two `Int`: some change.
const PAIRS: &[&str] = &[
    "(pair 1 2)",
    "(pair t (* t t))",
    "(if (< t 4) (pair t 0) (pair 0 t))",
    "(prev (pair t 1) (pair -1 -2))",
];

/// Maps from an `Int` to an `Int`: some change, and some are empty. A key can stand more than once.
const MAPS: &[&str] = &[
    "{1 10 2 20 3 30}",
    "{t 1 2 t}",
    "{t 1 t 2 (- 5 t) 3}",
    "(remove {1 1} 1)",
    "(put {3 1 1 2} t t)",
    "(remove {1 10 2 20 3 30 4 40} t)",
    "(if (< t 4) {t t} {1 1 2 2 t 3})",
    "(prev {t t 1 7} {9 9})",
    "(from-entries (for-each [x (range t)] (pair (mod x 3) x)))",
];

/// DATA-04, DATA-06: the names in a vector are the fields of the pair, wherever such a vector stands.
#[test]
fn names_in_a_vector_are_the_fields() {
    for pair in PAIRS {
        let apart = ticking(&format!("(let [[a b] {pair}] (- a (* 3 b)))"));
        let fields = ticking(&format!("(let [p {pair}] (- p.first (* 3 p.second)))"));
        same(&apart, &fields);
        let list = format!("[{pair} (pair 7 t) {pair}]");
        for [apart, fields] in [
            [
                "(for-each [[a b] LIST] (- a b))",
                "(for-each [p LIST] (- p.first p.second))",
            ],
            [
                "(for-each [[a _] LIST [_ b] LIST] (- a b))",
                "(for-each [p LIST q LIST] (- p.first q.second))",
            ],
            [
                "(for-each [[a b] LIST :key b] (let [n (+ (prev n 0) a)] n))",
                "(for-each [p LIST :key p.second] (let [n (+ (prev n 0) p.first)] n))",
            ],
            [
                "(fold 0 LIST (fn [sum [a b]] (+ sum (* a b))))",
                "(fold 0 LIST (fn [sum p] (+ sum (* p.first p.second))))",
            ],
            [
                "(fold (pair 0 1) LIST (fn [[x y] [a b]] (pair (+ x b) (- y a))))",
                "(fold (pair 0 1) LIST (fn [p q] (pair (+ p.first q.second) (- p.second q.first))))",
            ],
            ["(filter LIST (fn [[_ _]] true))", "LIST"],
            [
                "(|> LIST (for-each [[a b]] (- a b)))",
                "(for-each [[a b] LIST] (- a b))",
            ],
        ] {
            let [apart, fields] = [apart, fields].map(|of| ticking(&of.replace("LIST", &list)));
            same(&apart, &fields);
        }
    }
}

/// PREV-02: a name in a vector has a cell as any other name has one.
#[test]
fn a_name_in_a_vector_looks_back() {
    same(
        "(let [[a b] (pair (+ (prev a 0) 1) (* (prev b 1) 3))] (pair b a))",
        "(let [a (+ (prev a 0) 1) b (* (prev b 1) 3)] (pair b a))",
    );
}

/// DATA-45: a binding that takes a pair apart has the name of both, and a cell under it goes there at a swap.
#[test]
fn what_is_named_after_a_vector_has_the_name_of_both() {
    let counts =
        |of: &str| format!("(let [[a b] (pair (let [n (+ (prev n 0) 1)] n) {of})] (+ a (* 10 b)))");
    // The count goes on, so after the swap it is as if the new version had run from the beginning.
    let swapped = format!("{}\n;; === swap 3\n{}", counts("1"), counts("2"));
    let [now, before, after] = [swapped, counts("1"), counts("2")].map(|text| values(&text));
    assert_eq!(now[..3], before[..3]);
    assert_eq!(now[3..], after[3..]);
    // Another name for one of both is another call site (RAND-02).
    let random = |name: &str| values(&format!("(let [[a {name}] (pair (random) 1)] a)"));
    assert_eq!(random("b"), random("b"));
    assert_ne!(random("b"), random("c"));
    assert_ne!(random("b"), values("(let [a (random)] a)"));
}

/// DATA-12 to DATA-18, DATA-41 to DATA-43: what reads a map says the same as what changed it.
#[test]
fn a_map_holds_what_was_put_into_it() {
    for map in MAPS {
        for [a, b] in [
            ["(from-entries (entries m))", "m"],
            ["(keys m)", "(for-each [[k _] (entries m)] k)"],
            ["(values m)", "(for-each [[_ v] (entries m)] v)"],
            [
                "(for-each [k (keys m)] (get m k))",
                "(for-each [v (values m)] (Some v))",
            ],
            ["(get (put m t 77) t)", "(Some 77)"],
            ["(get (remove m t) t)", "(get (remove {1 1} 1) 1)"],
            ["(put (put m t 1) t 2)", "(put m t 2)"],
            ["(remove (remove m t) t)", "(remove m t)"],
            ["(remove (put m 99 t) 99)", "m"],
            ["(= m (from-entries (entries m)))", "true"],
            [
                "(count (keys (put m t 0)))",
                "(+ 1 (count (keys (remove m t))))",
            ],
        ] {
            let [a, b] = [a, b].map(|of| ticking(&format!("(let [m {map}] {of})")));
            same(&a, &b);
        }
    }
}

/// DATA-15: each element lies in one group, in that of its key.
#[test]
fn a_group_holds_the_elements_of_its_key() {
    for list in ["[1 2 3 4 5 6 7]", "(range t)", "[t 3 t 1 t]"] {
        let groups = format!("(group-by {list} (fn [x] (mod x 3)))");
        same(
            &ticking(&format!(
                "(fold 0 (values {groups}) (fn [n group] (+ n (count group))))"
            )),
            &ticking(&format!("(count {list})")),
        );
        same(
            &ticking(&format!(
                "(for-each [[k group] (entries {groups})] (filter {list} (fn [x] (= (mod x 3) k))))"
            )),
            &ticking(&format!("(values {groups})")),
        );
    }
}

/// Each lane has a map of its own: one in a `for-each` says what the same one says alone.
#[test]
fn a_map_of_a_lane_is_that_of_no_other() {
    for body in [
        "(get {n 1 (* n n) 2} 4)",
        "(entries (put {1 n 2 t} n 0))",
        "(keys (remove {1 n 2 t} n))",
        "(from-entries [(pair n 1) (pair t 2) (pair n 3)])",
        "(group-by (range n) (fn [x] (mod x 2)))",
    ] {
        let alone: Vec<String> = (1..5).map(|n| format!("(let [n {n}] {body})")).collect();
        let together = format!("(for-each [n [1 2 3 4]] {body})");
        same(
            &ticking(&together),
            &ticking(&format!("[{}]", alone.join(" "))),
        );
    }
}

/// No depth and no number of vectors makes the engine recurse or take more than its time.
#[test]
fn many_vectors_end() {
    let deep = 2_000;
    let nested = format!(
        "{}(pair 1 2){}",
        "(let [[a b] ".repeat(deep),
        "] (pair b a))".repeat(deep)
    );
    let names: String = (0..deep).map(|k| format!("[a{k} b{k}] ")).collect();
    let wide = format!("(let [f (fn [{names}] a0)] 1)");
    let pairs: String = (0..deep)
        .map(|k| format!("[a{k} b{k}] (pair {k} 1) "))
        .collect();
    let long = format!("(let [{pairs}] (+ a7 b9))");
    let each: String = (0..500).map(|k| format!("[a{k} b{k}] x ")).collect();
    let each = |keys: &str| format!("(let [x [(pair 1 2)]] (for-each [{each}{keys}] a7))");
    let keys = each(&":key a7 ".repeat(deep));
    // The same vector again and again, and types whose two parts stay open for long.
    let alike = format!("(let [f (fn [{}] 1)] 1)", "[_ _] ".repeat(20_000));
    let names: String = (0..10_000).map(|k| format!("a{k} p ")).collect();
    let one = format!("(let [p (pair 1 2) {names}] 1)");
    let pairs: String = (0..10_000).map(|k| format!("(pair {k} {k}) ")).collect();
    let listed = format!("(count [{pairs}])");
    let keyed = [each(""), each(":key a7"), keys];
    for text in [nested, wide, long, alike, one, listed]
        .iter()
        .chain(&keyed)
    {
        let _ = answer(text);
    }
}
