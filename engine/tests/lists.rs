//! Relations between the answers to programs with the functions over lists of the library (LIB-46 to LIB-55;
//! AGENTS.md rule 30). What such a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Tick, run};

const TICKS: usize = 9;

fn answer(text: &str) -> Outcome {
    let size = Size::Of(3, 2);
    run(&Program { text, size }, &Recording::ticks(TICKS))
}

/// The definitions that the functions below may name.
const DEFINED: &str = "(defenum K (A Int) (B)) (defrecord R (n Int) (o (Option Int)))
(defop big [(x Int)] -> Bool (> x 1)) (defop twice [(x Int)] -> Int (* x 2))
";

fn ticks(text: &str) -> Vec<Tick> {
    match answer(&format!("{DEFINED}{text}")) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Whether two programs give the same in each tick. Their findings may differ: one goes over more collections
/// than the other (INCR-17).
fn alike(one: &str, other: &str) {
    assert_eq!(ticks(one), ticks(other), "{one}\n{other}");
}

/// A list, a function that asks about its elements and one that changes them.
struct Case {
    list: &'static str,
    test: &'static str,
    change: &'static str,
}

const fn case(list: &'static str, test: &'static str, change: &'static str) -> Case {
    Case { list, test, change }
}

/// Lists of several types, some of which have another length from tick to tick or are empty in some.
const CASES: &[Case] = &[
    case("[3 1 2 1]", "(fn [x] (= x 1))", "(fn [x] (+ x 10))"),
    case("[3 1 2 1]", "big", "twice"),
    case("(range 0)", "(fn [x] true)", "(fn [x] x)"),
    case(
        "(let [k (+ (prev k 0) 1)] (for-each [z (range (mod k 4))] (+ z k)))",
        "(fn [x] (= (mod x 2) 0))",
        "(fn [x] (- 0 x))",
    ),
    case(
        "(let [k (+ (prev k 0) 1)] (if (= (mod k 3) 0) (range 0) [k 2 k]))",
        "(let [k (+ (prev k 1) 1)] (fn [x] (> x k)))",
        "(let [k (+ (prev k 1) 1)] (fn [x] (* x k)))",
    ),
    case("[0.5 -1.5 2.0]", "(fn [x] (< x 1.0))", "(fn [x] (* x x))"),
    case("[true false true]", "(fn [x] x)", "(fn [x] (not x))"),
    case(
        "[\"b\" \"a\" \"b\"]",
        "(fn [x] (= x \"b\"))",
        "(fn [x] \"c\")",
    ),
    case(
        "[(A 1) (B) (A 2)]",
        "(fn [x] (not (= x (B))))",
        "(fn [x] (match x ((A n) (B)) ((B) (A 3))))",
    ),
    case(
        "[(Some 1) (None) (Some 2)]",
        "(fn [x] (= x (None)))",
        "(fn [x] (Some (or-else x 7)))",
    ),
    case(
        "[(R :n 1 :o (None)) (R :n 2 :o (Some 5))]",
        "(fn [x] (> x.n 1))",
        "(fn [x] (with x :n (+ x.n (or-else x.o 0))))",
    ),
    case(
        "[[1 2] (range 0) [3]]",
        "(fn [x] (= (count x) 0))",
        "(fn [x] [(+ (count x) 7)])",
    ),
    case(
        "[(vec2 1.0 2.0) (vec2 3.0 4.0)]",
        "(fn [x] (< x.x 2.0))",
        "(fn [x] (* x 2.0))",
    ),
];

/// LIB-46, LIB-50, LIB-54, LIB-55: the first and the last element are the ones that a function finds which holds
/// for each, and those that a walk over the list meets first and last.
#[test]
fn first_and_last_are_found() {
    for Case { list, .. } in CASES {
        alike(
            &format!("(let [xs {list}] [(first xs) (last xs)])"),
            &format!("(let [xs {list}] [(find xs (fn [x] true)) (find-last xs (fn [x] true))])"),
        );
        alike(
            &format!("(let [xs {list}] [(first xs) (last xs)])"),
            &format!(
                "(let [xs {list}]
                   [(fold (first (take xs 0)) xs (fn [a x] (match a ((None) (Some x)) ((Some y) a))))
                    (fold (first (take xs 0)) xs (fn [a x] (Some x)))])"
            ),
        );
        alike(
            &format!("(let [xs {list}] [(first xs) (last xs)])"),
            &format!("(let [xs {list}] [(last (take xs 1)) (first (take-last xs 1))])"),
        );
    }
}

/// LIB-47, LIB-54, LIB-55, COLL-10: what a `filter` leaves over, and its first and last element.
#[test]
fn a_filter_says_what_is_found_and_removed() {
    for Case { list, test, .. } in CASES {
        alike(
            &format!("(remove-where {list} {test})"),
            &format!("(let [p {test}] (filter {list} (fn [x] (not (p x)))))"),
        );
        alike(
            &format!("(let [xs {list} p {test}] [(find xs p) (find-last xs p)])"),
            &format!("(let [xs {list} p {test}] [(first (filter xs p)) (last (filter xs p))])"),
        );
    }
}

/// LIB-48: each element that the first function holds for is replaced by what the second gives, the others stay.
#[test]
fn an_update_replaces_elements() {
    for Case { list, test, change } in CASES {
        alike(
            &format!("(update-where {list} {test} {change})"),
            &format!("(let [p {test} f {change}] (for-each [x {list}] (if (p x) (f x) x)))"),
        );
        alike(&format!("(update-where {list} {test} (fn [x] x))"), list);
        alike(
            &format!("(update-where {list} (fn [x] false) {change})"),
            list,
        );
    }
}

/// LIB-50 to LIB-53: so many elements from the front or the end in their order, all where there are fewer and none
/// where the number is below 1; and all but the last.
#[test]
fn a_part_of_a_list_is_its_elements_by_their_places() {
    let by_place = |list: &str, stays: &str| {
        format!(
            "(let [xs {list} m (count xs)]
               (flatten (for-each [x xs :index i] (filter [x] (fn [y] {stays})))))"
        )
    };
    for Case { list, .. } in CASES {
        for n in ["-1", "0", "1", "2", "3", "7"] {
            alike(
                &format!("(take {list} {n})"),
                &by_place(list, &format!("(< i {n})")),
            );
            alike(
                &format!("(take-last {list} {n})"),
                &by_place(list, &format!("(>= i (- m {n}))")),
            );
            alike(
                &format!(
                    "(let [xs {list}] (append (take xs {n}) (take-last xs (- (count xs) (max {n} 0)))))"
                ),
                list,
            );
        }
        alike(
            &format!("(drop-last {list})"),
            &by_place(list, "(< i (- m 1))"),
        );
        alike(
            &format!("(let [xs {list}] (append (drop-last xs) (take-last xs 1)))"),
            list,
        );
    }
}

/// LIB-46 to LIB-55, EACH-01, IF-01: in the body of a `for-each` and in a branch each has its own list, and one that
/// does not compute takes nothing from the others.
#[test]
fn each_element_has_its_own() {
    let uses = [
        ("(first l)", "(or-else (Some (first l)) (None))"),
        ("(find-last l p)", "(last (filter l p))"),
        ("(take l x)", "(for-each [y (take l x)] y)"),
        ("(remove-where l p)", "(filter l (fn [y] (not (p y))))"),
        (
            "(update-where l p (fn [y] (+ y x)))",
            "(for-each [y l] (if (p y) (+ y x) y))",
        ),
        ("(drop-last l)", "(take l (- (count l) 1))"),
    ];
    let lists = CASES.iter().map(|case| case.list);
    for list in lists.filter(|list| list.contains('k') || list.starts_with("[3 1")) {
        for (one, other) in uses {
            let text = |body: &str| {
                format!(
                    "(for-each [x [0 1 2 3] :key x]
                       (let [l (if (= x 2) (range 3) (for-each [y {list}] (+ x y))) p (fn [y] (> y x))]
                         (if (= x 1) {} {body})))",
                    if one.contains("first") || one.contains("find") { "(None)" } else { "[x]" }
                )
            };
            alike(&text(one), &text(other));
        }
    }
}

/// GPU-41, COLL-66: a texel finds the same in a list from outside as the CPU does before it.
#[test]
fn a_texel_finds_the_same() {
    let list = "k (+ (prev k 0) 1) xs (for-each [x [3 1 2]] (* x k))";
    for of in ["(first xs)", "(last xs)", "(find xs p)", "(find-last xs p)"] {
        let program = |before: &str, inside: &str| {
            format!(
                "(let [{list} p (fn [x] (= (mod x 2) 0)) o {before}]
                   (generate (rel 1.0) (fn [q] (or-else {inside} q.px.x))))"
            )
        };
        alike(&program("(Some 0)", of), &program(of, "o"));
        // One that asks by the texel finds what a walk over the list finds.
        let by_texel = |body: &str| format!("(let [{list}] (generate (rel 1.0) (fn [q] {body})))");
        alike(
            &by_texel("(or-else (find xs (fn [x] (> x q.px.x))) -1)"),
            &by_texel("(fold -1 xs (fn [a x] (if (and (= a -1) (> x q.px.x)) x a)))"),
        );
    }
}

/// SWAP-01, LIB-50: a swap to the same text changes nothing of the state that elements of such a list have.
#[test]
fn elements_stay_over_a_swap() {
    for of in [
        "(take xs 2)",
        "(take-last xs 2)",
        "(drop-last xs)",
        "(remove-where xs big)",
        "(update-where xs big twice)",
    ] {
        let text = format!(
            "{DEFINED}(let [k (+ (prev k 0) 1) xs (if (= (mod k 4) 3) [2 5] [1 2 3])]
               (for-each [x {of} :key x] (let [n (+ (prev n 0) x)] n)))"
        );
        let Outcome::Values { ticks: swapped, .. } =
            answer(&format!("{text}\n;; === swap 4\n{text}"))
        else {
            panic!("{text}");
        };
        let Outcome::Values { ticks, .. } = answer(&text) else {
            panic!("{text}");
        };
        assert_eq!(swapped, ticks, "{text}");
    }
}
