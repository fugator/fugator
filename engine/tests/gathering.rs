//! A `fold` whose steps only put something behind the list or the text so far makes them all at once: it gives what the
//! same steps give one after the other. What that is, is not stated here (AGENTS.md rule 30).

use fugator::{Outcome, Program, Recording, run};

const DEFINITIONS: &str = "\
(defop behind [(xs (List Int)) (n Int)] -> (List Int) :pure (append xs (for-each [k (range (mod n 4))] (* n k))))
(defop into [(n Int) (xs (List Int))] -> (List Int) :pure (let [ys (append xs [n])] (behind ys (+ n 1))))
(defop half [(xs (List Int)) (n Int)] -> (List Int) :pure (if (< n 1) xs (half (append xs [n]) (- n 2))))
(defop said [(s String) (n Int)] -> String :pure (str s \"<\" n \">\"))
";

/// Steps of a `fold` over an `Int` `x` that only put something behind the list `a` so far, in a tick `t`.
const BEHIND_A_LIST: &[&str] = &[
    "(append a [x])",
    "(append a [x (* x t)])",
    "(append (append a [x]) (range x))",
    "(if (= (mod x 2) 0) (append a [x]) a)",
    "(let [b (append a [x])] (if (> x 1) (append b [t]) b))",
    "(let [y (* x 3) b a] (append b [y y]))",
    "(match (at [4 5] x) ((Some y) (append a [y y])) ((None) (append a [x])))",
    "(behind (append a [x]) (+ x t))",
    "(into x a)",
    "(into x (behind a t))",
    "(half (append a [x]) x)",
    "(append (fold a (range (mod x 3)) (fn [b y] (append b [(+ x y)]))) [x])",
    "(append (fold a (range x) half) [x])",
    "(append a [(try (first! (range x)) :else -1)])",
    "(append a [(hash x t) x])",
];

/// Others that do not make it longer each time, or that lack a value.
const OTHERS_BEHIND_A_LIST: &[&str] = &[
    "a",
    "(append a (list Int))",
    "(behind a (+ x t))",
    "(append a [(first! (range x))])",
    "(append a [(first! (range (- 3 x)))])",
];

/// Steps that read the list so far in another way: one after the other makes them.
const ONE_BY_ONE: &[&str] = &[
    "(append [x] a)",
    "(append a [(count a)])",
    "(append a a)",
    "(let [f (fn [y] (append a [y]))] (f x))",
    "(if (> x 2) (list Int) (append a [x]))",
    "(match (at [4 5] x) ((Some y) (append a [y])) ((None) (list Int)))",
    "(if (any (for-each [y a] (= y x))) a (append a [x]))",
    "(let [b a] (append b [(count b)]))",
    "(fold (append a [x]) a (fn [b y] (append b [y])))",
    "(fold a (range 2) (fn [b y] (append b [(count a)])))",
    "(behind (behind a 1) (count a))",
];

/// The same with a text so far.
const BEHIND_A_TEXT: &[&str] = &[
    "(str a x)",
    "(str a \", \" (* x t))",
    "(str (if (= x 2) a (str a \"-\")) x)",
    "(said (said a x) t)",
    "(said (fold a (range x) said) x)",
];
const OTHERS_OF_A_TEXT: &[&str] = &[
    "(str a)",
    "(str a (str x a))",
    "(str x a)",
    "(if (= a \"\") (str x) (str a \",\" x))",
];

fn values(text: &str) -> String {
    match run(&Program::new(text), &Recording::ticks(4)) {
        Outcome::Values { ticks, .. } => format!("{ticks:?}"),
        other => panic!("{text}\n{other:?}"),
    }
}

const LISTS: &[&str] = &["(range 5)", "[3 1 2]", "(range (mod t 4))", "(range 0)"];
/// Where the `fold` stands: in one lane or in several, and where it lacks a value.
const PLACES: &[&str] = &[
    "(catch FOLD)",
    "(for-each [t (range 4)] (catch FOLD))",
    "(for-each [t (range 4)] (if (= t 1) -1 (try (LENGTH FOLD) :else -2)))",
];

/// Both ways of these steps, each with the list or the text it begins with; `looks` never holds, but it looks at what
/// there is so far.
fn both_ways(steps: &[&str], starts: &[&str], (looks, length): (&str, &str)) {
    for (k, step) in steps.iter().enumerate() {
        for (m, start) in starts.iter().enumerate() {
            for (n, list) in LISTS.iter().enumerate() {
                let place = PLACES[(k + m + n) % PLACES.len()].replace("LENGTH", length);
                let program = |step: &str| {
                    let fold = format!("(fold {start} {list} (fn [a x] {step}))");
                    let place = place.replace("FOLD", &fold);
                    format!("{DEFINITIONS}(let [t (+ (prev t -1) 1)] {place})")
                };
                assert_eq!(
                    values(&program(step)),
                    values(&program(&format!("(if {looks} a {step})"))),
                    "{step} {start} {list} {place}"
                );
            }
        }
    }
}

/// COLL-34 with COLL-24 and COLL-35.
#[test]
fn a_list_is_what_its_steps_put_behind_each_other() {
    let starts = ["(list Int)", "[7 8]", "(if (> t 1) [t] (list Int))"];
    for steps in [BEHIND_A_LIST, OTHERS_BEHIND_A_LIST, ONE_BY_ONE] {
        both_ways(steps, &starts, ("(< (count a) 0)", "count"));
    }
}

/// COLL-34 with TEXT-06.
#[test]
fn a_text_is_what_its_steps_put_behind_each_other() {
    for steps in [BEHIND_A_TEXT, OTHERS_OF_A_TEXT] {
        let starts = ["\"\"", "\"ab\"", "(str t)"];
        both_ways(steps, &starts, ("(= a \"never\")", "graphemes"));
    }
}

/// A pool has places: what is put into it goes where one is free (COLL-24).
#[test]
fn a_pool_is_filled_one_by_one() {
    let program = |step: &str| {
        format!(
            "(let [t (+ (prev t 0) 1) \
                   ps (fold (filter (prev ps (pool Int :capacity 4 :domain :cpu)) (fn [p] (> (mod (+ p t) 3) 0))) \
                            (range 3) (fn [a x] {step}))] \
               (for-each [p ps] (+ (* 100 t) p)))"
        )
    };
    let one_by_one = "(if (< (count a) 0) a (append a [(+ x t)]))";
    assert_eq!(
        values(&program("(append a [(+ x t)])")),
        values(&program(one_by_one))
    );
}

/// Each step copies the list so far where one follows the other, so a long one would have more elements than the engine
/// counts.
#[test]
fn a_long_list_does_not_stop_the_program() {
    for (start, length, steps) in [
        ("(list Int)", "count", BEHIND_A_LIST),
        ("\"\"", "graphemes", BEHIND_A_TEXT),
    ] {
        for step in steps {
            values(&format!(
                "{DEFINITIONS}(let [t (+ (prev t 0) 1) xs (for-each [k (range 12000)] (mod k 5))] \
                   ({length} (fold {start} xs (fn [a x] {step}))))"
            ));
        }
    }
}

/// Steps that take far more at once than one after the other does (FAIL-02): of those behind one that fails none is made
/// then, and none waits in the rounds of a loop that only one of them makes.
#[test]
fn steps_that_take_too_much_at_once_are_made_one_by_one() {
    for (list, step) in [
        (
            "(range 3000)",
            "(append a (if (= x 0) (raise \"x\") (range 10000)))",
        ),
        (
            "(for-each [k (range 4000)] (if (= k 0) 3000 1))",
            "(append a [(fold 0 (range x) (fn [b y] (+ b y)))])",
        ),
        (
            "(for-each [k (range 4000)] (if (= k 0) 800 1))",
            "(half a x)",
        ),
        // One of these in another: what the inner one takes for all steps of the outer one.
        (
            "(range 2000)",
            "(append a (fold (list Int) (range 9) (fn [b y] (append b (if (= (+ x y) 0) (raise \"x\") (range 1000))))))",
        ),
    ] {
        let program = |step: &str| {
            let fold = format!("(fold (list Int) {list} (fn [a x] {step}))");
            format!("{DEFINITIONS}(let [t (+ (prev t 0) 1)] (+ t (count (try {fold} :else [7]))))")
        };
        let one_by_one = format!("(if (< (count a) 0) a {step})");
        assert_eq!(
            values(&program(step)),
            values(&program(&one_by_one)),
            "{step}"
        );
    }
}

/// Where one lane lacks a value, the others go on with what they have (FAIL-02): an operator that calls itself in a step
/// would compute all below it anew each time.
#[test]
fn what_other_lanes_have_stays() {
    let program = |so_far: &str| {
        format!(
            "(defop f [(n Int) (z Int)] -> (List Int) :pure \
               (if (< n 1) [z] \
                 (try (fold (list Int) (range (mod (+ n z) 3)) \
                        (fn [a x] (append {so_far} (if (= z n) (raise \"b\") (f (- n 1) (+ z (* 24 x)))))))\
                      :else [n])))\n\
             (let [t (+ (prev t 0) 1)] (for-each [z (range 24)] (+ t (sum (f 24 (+ z t))))))"
        )
    };
    let looks = "(if (< (count a) 0) (list Int) a)";
    assert_eq!(values(&program("a")), values(&program(looks)));
}

/// What such a `fold` has held on the way is gone at its end, whichever way it goes, and what it needs from outside
/// stays.
#[test]
fn only_what_a_fold_gives_counts_after_it() {
    let programs = [
        // The steps behind the first one, made for nothing.
        "(let [t (+ (prev t 0) 1) \
               u (count (try (fold (list Int) (range 1000) \
                              (fn [a x] (append a (if (= x 0) (raise \"x\") (append (append (list Int) (range t)) (range 7000)))))) :else [7]))] \
           (+ u (count (append (append (list Int) (range (+ t u))) (range 7000000)))))",
        // One tick makes the steps one after the other, and the next has far more of them.
        "(let [t (+ (prev t 0) 1) n (if (= t 2) 3000 12000)] \
           (count (try (fold (list Int) (range n) \
                         (fn [a x] (append a (if (> t 2) [x] (if (= x 0) (raise \"x\") (range 9000)))))) :else [7])))",
        // The first step to read a name computes it, and the walk goes back after that.
        "(let [t (+ (prev t 0) 1) \
               xs (range (* t 1000000)) \
               w (sum xs) \
               as (for-each [k (range 3000)] (if (= k 0) 9000 1))] \
           (sum (fold (list Int) as (fn [a x] (append a [(+ w (fold 0 (range x) (fn [b y] (+ b (+ y w)))))])))))",
    ];
    for program in programs {
        values(program);
    }
}

/// Names that lead to what there is so far on ever more ways: one looks at each once.
#[test]
fn a_long_chain_of_names_is_read_at_once() {
    let turns = "(defop turn [(a (List Int)) (b (List Int))] -> (List Int) :pure \
                   (if (= (count a) (count b)) (append b [1]) a))";
    for (first, last) in [("a", "b40"), ("(append a [x])", "(append b40 [x])")] {
        let names = (1..=40).map(|k| format!("b{k} (turn b{} b{0})", k - 1));
        let names = names.collect::<Vec<_>>().join(" ");
        let step = format!("(let [b0 {first} {names}] (if (> x 0) {last} b40))");
        let fold = format!("(fold (list Int) (range 3) (fn [a x] {step}))");
        values(&format!("{turns}\n(count {fold})"));
        // Each of these puts something behind the one before, which nothing else reads.
        let names = (1..=40).map(|k| format!("b{k} (append b{} [{k}])", k - 1));
        let names = names.collect::<Vec<_>>().join(" ");
        let step = format!("(let [b0 {first} {names}] {last})");
        let length = format!("(count (fold (list Int) (range 9000) (fn [a x] {step})))");
        values(&length);
    }
}
