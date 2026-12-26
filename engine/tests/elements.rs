//! Relations between the answers to programs with the functions over lists of `85-data` (DATA-20 to DATA-36; AGENTS.md
//! rule 30). What such a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Tick, run};

const TICKS: usize = 7;

const DEFINED: &str = "(defenum K (A Int) (B)) (defrecord R (n Int) (x Float) (s String))
(derive Eq R) (derive Ord R) (derive Ord K)
";

fn answer(text: &str) -> Outcome {
    let text = &format!("{DEFINED}{text}");
    let size = Size::Of(5, 2);
    run(&Program { text, size }, &Recording::ticks(TICKS))
}

fn ticks(text: &str) -> Vec<Tick> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Whether two programs give the same in each tick. Their findings may differ: one goes over more collections
/// than the other (INCR-17).
fn alike(one: &str, other: &str) {
    assert_eq!(ticks(one), ticks(other), "{one}\n{other}");
}

/// Lists whose elements have an order, with equal ones and empty ones among them; some change from tick to tick.
const ORDERED: &[&str] = &[
    "[3 1 2 1 -5]",
    "(range 0)",
    "[0.5 -0.0 -1.5 0.0 2.0 -1000000.0 -0.000001]",
    "[\"b\" \"a\" \"\" \"ab\" \"b\" \"\u{e4}\" \"Z\"]",
    "(let [k (+ (prev k 0) 1)] (for-each [z (range (mod k 4))] (mod (* 7 (+ z k)) 5)))",
    "(let [k (+ (prev k 0) 1)] (if (= (mod k 3) 0) (range 0) [k 2 (- 5 k) k]))",
    "[(A 2) (B) (A 1) (B) (A -1)]",
    "[(R :n 1 :x 2.0 :s \"b\") (R :n 1 :x 2.0 :s \"a\") (R :n 0 :x 9.0 :s \"\") (R :n 1 :x -2.0 :s \"z\")]",
    "[(pair 2 \"a\") (pair 1 \"b\") (pair 1 \"a\") (pair 2 \"\")]",
];

/// Lists whose elements have an equality only.
const EQUAL: &[&str] = &[
    "[true false true]",
    "[(None) (Some 1) (None) (Some 1) (Some 2)]",
    "[[1 2] [2 1] (range 0) [1 2] (range 0) [1]]",
    "[(vec2 1.0 0.0) (vec2 1.0 -0.0) (vec2 0.0 1.0)]",
    "[{1 \"a\"} {1 \"b\"} {1 \"a\"} {1 \"a\" 2 \"b\"}]",
];

fn all() -> impl Iterator<Item = &'static str> {
    ORDERED.iter().chain(EQUAL).copied()
}

/// DATA-20, DATA-23: no element stands before the one ahead of it, those of the same key keep their order, and each
/// stands there as often as before.
#[test]
fn a_sorted_list_goes_up() {
    for xs in ORDERED {
        alike(
            &format!("(sort {xs})"),
            &format!("(sort-by {xs} (fn [x] x))"),
        );
        alike(
            &format!("(let [ys (sort {xs})] (any (for-each [a ys b (drop ys 1)] (< b a))))"),
            "false",
        );
        let times = |of: &str| {
            format!(
                "(let [xs {xs} ys {of}]
                   (for-each [x xs] (count (filter ys (fn [y] (= x y))))))"
            )
        };
        alike(&times("(sort xs)"), &times("xs"));
        // One element after the other comes in behind those before which it does not stand.
        for key in ["x", "(pair (if (< x (or-else (first xs) x)) 1 0) 7)", "0"] {
            alike(
                &format!("(let [xs {xs}] (sort-by xs (fn [x] {key})))"),
                &format!(
                    "(let [xs {xs} f (fn [x] {key})]
                       (fold (take xs 0) xs
                             (fn [ys x] (flatten [(filter ys (fn [y] (not (< (f x) (f y)))))
                                                  [x]
                                                  (filter ys (fn [y] (< (f x) (f y))))]))))"
                ),
            );
        }
    }
}

/// DATA-20: a key can hang on the tick, and an element that is no key goes with its own.
#[test]
fn a_list_is_sorted_by_any_key() {
    let list = "k (+ (prev k 0) 1) xs (for-each [i (range 9)] (mod (* i k) 7))";
    alike(
        &format!("(let [{list}] (sort-by xs (fn [x] (- x))))"),
        &format!("(let [{list}] (for-each [x (sort (for-each [x xs] (- x)))] (- x)))"),
    );
    alike(
        &format!(
            "(let [{list} ps (for-each [x xs :index i] (pair x i))]
               (sort-by ps (fn [p] p.first)))"
        ),
        &format!("(let [{list}] (sort (for-each [x xs :index i] (pair x i))))"),
    );
}

/// DATA-24, DATA-25: a list from behind, and what `take` leaves over.
#[test]
fn a_list_backwards_and_without_its_first() {
    for xs in all() {
        alike(&format!("(reverse (reverse {xs}))"), xs);
        alike(
            &format!("(let [xs {xs}] [(first (reverse xs)) (last (reverse xs))])"),
            &format!("(let [xs {xs}] [(last xs) (first xs)])"),
        );
        for n in ["-1", "0", "1", "3", "9", "2147483647", "-2147483648"] {
            alike(
                &format!("(let [xs {xs}] (append (take xs {n}) (drop xs {n})))"),
                xs,
            );
            alike(
                &format!("(drop {xs} {n})"),
                &format!(
                    "(let [xs {xs}] (reverse (take (reverse xs) (- (count xs) (clamp {n} 0 99)))))"
                ),
            );
        }
    }
}

/// DATA-26 to DATA-30: the element at a place, and beyond the ends the next one, or the one that a count in a circle
/// comes to. Where there is none, `at!` fails (FAIL-18).
#[test]
fn an_element_stands_at_its_place() {
    for xs in all() {
        for i in ["-7", "-1", "0", "1", "2", "4", "5", "20"] {
            let at = |rule: &str| format!("(at {xs} {i}{rule})");
            alike(
                &at(""),
                &format!(
                    "(let [xs {xs}] (if (< {i} 0) (first (take xs 0)) (first (drop xs {i}))))"
                ),
            );
            alike(
                &at(" :edge :clamp"),
                &format!("(let [xs {xs}] (at xs (min (max {i} 0) (- (count xs) 1))))"),
            );
            alike(
                &at(" :edge :wrap"),
                &format!("(let [xs {xs} n (count xs)] (at xs (mod (+ (mod {i} n) n) n)))"),
            );
            alike(
                &format!("(is-none {})", at("")),
                &format!("(is {} None)", at("")),
            );
        }
        alike(
            &format!("(let [xs {xs}] (for-each [i (range (count xs))] (at! xs i)))"),
            xs,
        );
        for i in ["-1", "(count xs)"] {
            let text = format!("(let [xs {xs}] (at! xs {i}))");
            let is_missing = |tick: &Tick| tick.lack.as_ref().is_some_and(|of| &*of.text == "at!");
            assert!(ticks(&text).iter().all(is_missing), "{text}");
        }
    }
}

/// DATA-30, IF-02: only where the element is needed does `at!` fail.
#[test]
fn a_place_that_nobody_needs_does_not_stop() {
    alike(
        "(let [xs [1 2] k (+ (prev k 0) 1)] (for-each [i (range 5)] (if (< i 2) (at! xs i) k)))",
        "(let [xs [1 2] k (+ (prev k 0) 1)] (for-each [i (range 5)] (or-else (at xs i) k)))",
    );
}

/// DATA-31, DATA-32: one element is another one, and where the list does not have the place nothing changes.
#[test]
fn one_element_is_set() {
    for xs in all() {
        for i in ["-1", "0", "2", "4", "20"] {
            alike(
                &format!("(let [xs {xs}] (fold xs (take xs 2) (fn [ys x] (set-at ys {i} x))))"),
                &format!(
                    "(let [xs {xs}]
                       (fold xs (take xs 2)
                             (fn [ys x] (for-each [y ys :index i] (if (= i {i}) x y)))))"
                ),
            );
        }
    }
}

/// DATA-34, DATA-35: what a walk over the elements finds with `=`.
#[test]
fn equal_elements_are_found() {
    for xs in all() {
        alike(
            &format!("(let [xs {xs}] (for-each [x xs] (contains? (drop xs 2) x)))"),
            &format!("(let [xs {xs}] (for-each [x xs] (any (for-each [y (drop xs 2)] (= y x)))))"),
        );
        alike(
            &format!("(distinct {xs})"),
            &format!(
                "(let [xs {xs}]
                   (fold (take xs 0) xs (fn [ys x] (if (contains? ys x) ys (append ys [x])))))"
            ),
        );
    }
}

/// DATA-20 to DATA-36, EACH-01, IF-01: in the body of a `for-each` and in a branch each has its own list, and one that
/// does not compute takes nothing from the others.
#[test]
fn each_element_has_its_own() {
    let uses = [
        ("(sort l)", "(sort-by l (fn [y] (+ y x)))"),
        ("(reverse l)", "(sort-by l (fn [y] (- y)))"),
        ("(drop l x)", "(take-last l (- (count l) x))"),
        (
            "(set-at l x x)",
            "(flatten [(take l x) (take [x] (- (count l) x)) (drop l (+ x 1))])",
        ),
        ("(distinct (flatten [l l]))", "l"),
        (
            "[(or-else (at l x) -1)]",
            "[(or-else (first (drop l x)) -1)]",
        ),
        (
            "[(if (contains? l x) 1 0)]",
            "[(count (filter l (fn [y] (= y x))))]",
        ),
        ("[(at! l x)]", "[(or-else (at l x) -7)]"),
    ];
    for list in [
        "(range 5)",
        "(range (+ x 1))",
        "(if (< x k) (range 4) (drop (range 9) x))",
    ] {
        for (one, other) in uses {
            let text = |body: &str| {
                format!(
                    "(let [k (+ (prev k 0) 1)]
                       (for-each [x [0 1 2 3] :key x] (let [l {list}] (if (= x 1) [k] {body}))))"
                )
            };
            alike(&text(one), &text(other));
        }
    }
}

/// TEXT-05, COLL-66: a texel finds the same in a list from outside as a walk over that list does.
#[test]
fn a_texel_finds_the_same() {
    let alike_by_texel = |one: &str, other: &str| {
        let text = |body: &str| {
            format!(
                "(let [k (+ (prev k 0) 1) xs (for-each [x [3 1 2]] (* x k)) none (list Int)]
                   (generate (rel 1.0) (fn [q] (let [i (- q.px.x q.px.y)] {body}))))"
            )
        };
        alike(&text(one), &text(other));
    };
    alike_by_texel(
        "(or-else (at xs i) -1)",
        "(let [found (fold (pair 0 -1) xs (fn [a x] (pair (+ a.first 1) (if (= a.first i) x a.second))))]
           found.second)",
    );
    alike_by_texel(
        "(or-else (at xs i :edge :clamp) -1)",
        "(or-else (at xs (clamp i 0 2)) -1)",
    );
    alike_by_texel(
        "(or-else (at xs i :edge :wrap) -1)",
        "(or-else (at xs (mod (+ i 9) 3)) -1)",
    );
    alike_by_texel("(is-none (at xs i))", "(or (< i 0) (> i 2))");
    alike_by_texel("(contains? xs i)", "(any (for-each [x xs] (= x i)))");
    alike_by_texel("(contains? none i)", "false");
}

/// DATA-20 to DATA-35: a list that many lanes share is not copied for each of them where nothing asks for that; where
/// more is asked for than the engine holds, it says so.
#[test]
fn many_lanes_share_a_list() {
    let text = |body: &str| {
        format!("(let [xs (range 30001)] (count (for-each [i (range 30000)] {body})))")
    };
    for body in [
        "(contains? xs i)",
        "(or-else (at xs i) 0)",
        "(at! xs i)",
        "(count (drop xs i))",
    ] {
        alike(&text(body), "30000");
    }
    for body in [
        "(sort xs)",
        "(reverse xs)",
        "(distinct xs)",
        "(set-at xs 0 i)",
    ] {
        let text = text(&format!("(count {body})"));
        match answer(&text) {
            Outcome::Stop { reason, .. } => {
                assert_eq!(reason, "more elements than the engine counts", "{text}");
            }
            other => panic!("{text}: {other:?}"),
        }
    }
}

/// SWAP-01: a swap to the same text changes nothing of the state that elements of such a list have.
#[test]
fn elements_stay_over_a_swap() {
    for of in [
        "(sort xs)",
        "(sort-by xs (fn [x] (- x)))",
        "(reverse xs)",
        "(drop xs 1)",
        "(set-at xs 1 7)",
        "(distinct (append xs xs))",
    ] {
        let text = format!(
            "(let [k (+ (prev k 0) 1) xs (if (= (mod k 4) 3) [5 2] [3 1 2])]
               (for-each [x {of} :key x] (let [n (+ (prev n 0) x)] n)))"
        );
        let swapped = ticks(&format!("{text}\n;; === swap 4\n{DEFINED}{text}"));
        assert_eq!(swapped, ticks(&text), "{text}");
    }
}
