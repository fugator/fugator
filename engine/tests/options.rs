//! Relations between the answers to programs with an `Option`, `or-else` and `flatten` (AGENTS.md
//! rule 30). What such a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, run};

const TICKS: usize = 9;

fn answer(text: &str) -> Outcome {
    let size = Size::Of(3, 2);
    run(&Program { text, size }, &Recording::ticks(TICKS))
}

/// Whether two programs have the same answer, and whether that is one with values.
fn alike(one: &str, other: &str) {
    let first = answer(one);
    assert!(matches!(first, Outcome::Values { .. }), "{one}: {first:?}");
    assert_eq!(first, answer(other), "{one}\n{other}");
}

/// Expressions of the type `Int`, with and without state.
const INTS: &[&str] = &[
    "7",
    "(let [n (+ (prev n 0) 1)] n)",
    "(let [g (not (prev g false))] (if g (let [n (+ (prev n 0) 1)] n) 9))",
];

/// Expressions of the type `(Option Int)`, some of which are another case from tick to tick.
const OPTIONS: &[&str] = &[
    "(Some 4)",
    "(if (= 1 1) (None) (Some 1))",
    "(let [k (+ (prev k 0) 1)] (if (= (mod k 3) 0) (None) (Some k)))",
    "(let [q (if (= (mod (let [k (+ (prev k 0) 1)] k) 4) 1) (Some 2) (prev q (Some 5)))] q)",
    "(let [k (+ (prev k 0) 1) q (if (< k 5) (Some k) (None))] (prev q (Some 1)))",
    "(fold (None) [(Some 1) (None) (Some 1)] (fn [a b] (if (= a b) (Some 8) b)))",
];

/// Uses of a value `<o>` of the type `<T>`, whose cases are `(<S> Int)` and `(<N>)`, beside an `Int` `<i>`.
/// What they give is of another type.
const USES: &[&str] = &[
    "(match <o> ((<S> x) (+ x <i>)) ((<N>) <i>))",
    "(match <o> ((<N>) <i>) (x (match x ((<S> y) y) ((<N>) 0))))",
    "(match <o> ((<S> x) (let [n (+ (prev n 0) x)] n)) (_ <i>))",
    "(let [o <o>] (= o (<S> <i>)))",
    "[(= <o> (<N>)) (= <o> <o>)]",
    "(let [c (if (= (mod <i> 2) 0) <o> (prev c (<S> 3)))] (match c ((<S> x) x) (_ -1)))",
    "(reset-when (= <o> (<N>)) (let [n (+ (prev n 0) 1)] n))",
    "(for-each [x [3 1 2] :key (if (= x 2) (<N>) (<S> x))] (let [m (+ (prev m 0) x)] (+ m <i>)))",
    "(for-each [x [<o> (<S> 1)]] (match x ((<S> y) y) ((<N>) <i>)))",
    "(let [o <o>] (count (filter [o (<N>) (<S> <i>)] (fn [x] (= x o)))))",
    "(defop f [(o <T>) (i Int)] -> <T> (match o ((<S> x) (<S> (+ x i))) ((<N>) (<S> i))))
     (match (f <o> <i>) ((<S> x) x) ((<N>) 0))",
    "(defrecord R (o <T>) (n Int)) (derive Eq R)
     (let [r (R :o <o> :n <i>) s (with r :o (<S> r.n))] [(if (= r s) 1 0) (match s.o ((<S> x) x) ((<N>) 0))])",
    "(defenum D (A <T>) (B))
     (match (A <o>) ((A (<S> x)) x) ((A (<N>)) <i>) ((B) 0))",
    "(defisland i :tick 60 :out [(o <T> :init (<N>))] (send <o> -> o))
     (match (port i o) ((<S> x) x) ((<N>) <i>))",
    "(let [o <o> numbers (pool Int :capacity 3 :domain :cpu :init (fn [j] j))]
       (fold <i> (for-each [p numbers] (if (= p 1) o (<S> p))) (fn [a b] (+ a (match b ((<S> x) x) ((<N>) 0))))))",
    "(let [i <i> o <o>]
       (sum (for-each [p (pool <T> :capacity 2 :domain :cpu :init (fn [j] (if (= j 0) o (<N>))))] (match p ((<S> x) x) ((<N>) i)))))",
    "(let [o <o> i <i>] (generate (rel 1.0) (fn [p] (match o ((<S> x) (+ x p.px.x)) ((<N>) i)))))",
    "(let [i <i>]
       (generate (rel 1.0) (fn [p]
         (match (if (< p.px.x i) (<S> p.px.y) (<N>)) ((<S> x) x) ((<N>) 9)))))",
];

/// Uses in which a value may fit no branch: that is unfinished, and no mistake.
const UNFINISHED: &[&str] = &["(match <o> ((<S> x) x))", "(match <o> ((<N>) <i>))"];

/// Uses with a mistake in them.
const WRONG: &[&str] = &[
    "(match <o> ((<S> 1) 2) ((<N>) <i>))",
    "(match <o> ((<S> x y) x) ((<N>) <i>))",
    "(match <o> (<N> <i>) ((<S> x) x))",
    "(match <i> ((<S> x) x) ((<N>) 0))",
    "(match <o> ((<S> x) x) ((<N>) true))",
    "(+ <o> <i>)",
    "(< <o> (<S> <i>))",
    "(generate (rel 1.0) (fn [p] (match p.uv.x ((<S> x) x) ((<N>) 0))))",
];

/// The use written with an `Option`, and with an enum of the program that has the same two cases.
fn both_ways(used: &str, option: &str, int: &str) -> [String; 2] {
    let text = used.replace("<o>", option).replace("<i>", int);
    let text = text.replace("(Some ", "(<S> ").replace("(None)", "(<N>)");
    let with = |of: &str, some: &str, none: &str| {
        (text.replace("<T>", of).replace("<S>", some)).replace("<N>", none)
    };
    let own = with("Mine", "Own", "Nothing");
    [
        with("(Option Int)", "Some", "None"),
        format!("(defenum Mine (Own Int) (Nothing)) {own}"),
    ]
}

/// LIB-44, ENUM-05, MATCH-04, IFACE-02, EACH-24: an `Option` does what an enum with the same two cases does
/// that the program defines itself.
#[test]
fn an_option_is_an_enum() {
    for used in USES {
        for option in OPTIONS {
            for int in INTS {
                let [one, other] = both_ways(used, option, int);
                alike(&one, &other);
            }
        }
    }
}

/// The same where a branch lacks, and with it the value in some ticks (HOLE-02).
#[test]
fn an_option_without_a_branch_is_an_enum_without_it() {
    for used in UNFINISHED {
        for option in OPTIONS {
            for int in INTS {
                let [one, other] = both_ways(used, option, int);
                let first = answer(&one);
                assert!(matches!(first, Outcome::Values { .. }), "{one}: {first:?}");
                assert_eq!(first, answer(&other), "{one}\n{other}");
            }
        }
    }
}

/// LIB-44, MATCH-01, MATCH-04, MATCH-05, IFACE-01: also where the program has a mistake.
#[test]
fn a_mistake_with_an_option_is_one_with_an_enum() {
    for used in WRONG {
        for option in OPTIONS {
            for int in INTS {
                let [one, other] = both_ways(used, option, int);
                let first = answer(&one);
                assert!(!matches!(first, Outcome::Values { .. }), "{one}");
                assert_eq!(first, answer(&other), "{one}\n{other}");
            }
        }
    }
}

/// LIB-45: `or-else` is the `match` that gives what is in the `Some` and else its second argument, which it
/// computes in every tick.
#[test]
fn or_else_is_a_match() {
    for option in OPTIONS {
        for int in INTS {
            let same = format!("(let [i {int}] (match {option} ((Some x) x) ((None) i)))");
            alike(&format!("(or-else {option} {int})"), &same);
            let bodies = [
                (
                    "(or-else o p.px.x)",
                    "(match o ((Some x) x) ((None) p.px.x))",
                ),
                (
                    "(or-else (if (< p.px.x i) (Some p.px.y) o) i)",
                    "(if (< p.px.x i) p.px.y (match o ((Some x) x) ((None) i)))",
                ),
                (
                    "(or-else (or-else (if (= p.px.y 1) (Some o) (None)) (Some 6)) i)",
                    "(if (= p.px.y 1) (match o ((Some x) x) (_ i)) 6)",
                ),
            ];
            for (one, other) in bodies {
                let raster = |body: &str| {
                    format!("(let [o {option} i {int}] (generate (rel 1.0) (fn [p] {body})))")
                };
                alike(&raster(one), &raster(other));
            }
        }
    }
}

/// Expressions of the type `(List (List Int))`, some of which have other lengths from tick to tick.
const LISTS: &[&str] = &[
    "[[1 2] [] [3]]",
    "[[4] [4]]",
    "(for-each [z (range 4)] (range z))",
    "(let [k (+ (prev k 0) 1)] (for-each [z (range (mod k 4))] [k z]))",
    "(let [k (+ (prev k 0) 1)] (if (= (mod k 2) 0) [[k] (range k)] [(range 0)]))",
    "(prev [(range 2) [7]] [[5] [6]])",
];

/// LIB-49, COLL-15: `flatten` appends the lists in their order, as `append` does it for two.
#[test]
fn flatten_appends_the_lists() {
    for one in LISTS {
        alike(
            &format!("(count (flatten {one}))"),
            &format!("(fold 0 {one} (fn [a b] (+ a (count b))))"),
        );
        alike(
            &format!("(flatten [(flatten {one}) (range 0)])"),
            &format!("(flatten {one})"),
        );
        // A list is what comes of its elements, each in a list of its own.
        alike(
            &format!("(let [x (flatten {one})] (flatten (for-each [k x] [k])))"),
            &format!("(flatten {one})"),
        );
        for other in LISTS {
            alike(
                &format!("(flatten [(flatten {one}) (flatten {other})])"),
                &format!("(append (flatten {one}) (flatten {other}))"),
            );
            alike(
                &format!("(flatten (append (flatten [{one}]) {other}))"),
                &format!("(append (flatten {one}) (flatten {other}))"),
            );
        }
    }
}

/// LIB-45, LIB-49, EACH-01: in the body of a `for-each` each element has its own lists and its own `Option`.
#[test]
fn each_element_has_its_own() {
    for lists in LISTS {
        for option in OPTIONS {
            let body = |own: &str| {
                format!(
                    "(for-each [x [0 1 2] :key x]
                       (let [o (if (= x 1) {option} (Some x)) l (if (= x 2) [] {lists})] {own}))"
                )
            };
            alike(
                &body("[(or-else o -1) (count (flatten l))]"),
                &body("[(match o ((Some y) y) ((None) -1)) (fold 0 l (fn [a b] (+ a (count b))))]"),
            );
        }
    }
}

/// EACH-21, EACH-24: an element keeps its state under the key `(Some x)` as it does under `x`, also where
/// the elements change their places, go and come back.
#[test]
fn a_payload_is_as_good_a_key() {
    let items =
        "(let [n (+ (prev n 0) 1)] (if (= (mod n 4) 0) [2] (if (= (mod n 2) 0) [1 2 3] [3 2])))";
    let with =
        |key: &str| format!("(for-each [x {items} :key {key}] (let [n (+ (prev n 0) x)] n))");
    alike(&with("(Some x)"), &with("x"));
}

/// SWAP-01, LIB-44: a swap to the same text changes nothing of a cell that holds an `Option`.
#[test]
fn an_option_stays_over_a_swap() {
    for option in OPTIONS {
        let text = format!(
            "(let [n (+ (prev n 0) 1) c (if (= (mod n 4) 1) (Some n) {option})] [(or-else (prev c (Some 3)) 0) n])"
        );
        alike(&format!("{text}\n;; === swap 3\n{text}"), &text);
    }
}

/// IFACE-01, IFACE-12, LIB-44, DATA-38: `=` at an `Option` asks what that holds for its `=`, also where this is
/// known only after the `=`. A value without one never gives a value here, one that has it the same as without the
/// detour.
#[test]
fn what_an_option_holds_has_to_have_equality() {
    let late = |of: &str| format!("(let [f (fn [a] (= (Some a) (Some a)))] (f {of}))");
    let lists = ["[1 2]", "(Some [1 2])"];
    for of in INTS.iter().chain(OPTIONS).chain(&lists) {
        alike(&late(of), &format!("(let [a {of}] (= (Some a) (Some a)))"));
    }
    let without = [
        "[(D :id 1)]",
        "(Some [(D :id 1)])",
        "(fn [x] 1)",
        "(generate (rel 1.0) (fn [p] 1.0))",
        "(D :id 1)",
        "(Some (D :id 1))",
    ];
    for of in without {
        let text = format!("(defrecord D (id Int)) {}", late(of));
        let outcome = answer(&text);
        assert!(!matches!(outcome, Outcome::Values { .. }), "{text}");
    }
}

/// STORE-07: a `Stored` holds no events and no raster, in an `Option` as little as in a list.
#[test]
fn a_stored_does_not_hold_everything_in_an_option() {
    let stored = |of: &str, start: &str| {
        let text = format!("(Stored n :type {of} :else {start}) (stored n)");
        let outcome = answer(&text);
        assert!(!matches!(outcome, Outcome::Values { .. }), "{text}");
        outcome
    };
    for held in ["(Events Int)", "(Texture Float)"] {
        let in_a_list = stored(&format!("(List {held})"), "[]");
        for of in [
            "(Option <T>)",
            "(Option (List <T>))",
            "(Option (Option <T>))",
        ] {
            assert_eq!(stored(&of.replace("<T>", held), "(None)"), in_a_list);
        }
        assert_eq!(stored(&format!("(List (Option {held}))"), "[]"), in_a_list);
    }
}
