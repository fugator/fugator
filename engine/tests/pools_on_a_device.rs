//! The body of a `for-each` over a pool on the GPU as a kernel (GPU-05): computed step by step it gives
//! what the engine gives without a device. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;
#[path = "shared/pools.rs"]
mod pools;

use device::StepByStep;
use fugator::kernel::Kernel;
use fugator::{Outcome, Program, Recording, run, run_on};

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

/// What the program gives with a device, and the kernels that this got.
fn on_a_device(text: &str, ticks: usize) -> (String, Vec<Kernel>) {
    let mut device = StepByStep::default();
    let outcome = run_on(
        &Program::new(text),
        &Recording::of_block(text, ticks),
        &mut device,
    );
    (shown(&outcome), device.kernels)
}

/// The same without a device.
fn without(text: &str, ticks: usize) -> String {
    let outcome = run(&Program::new(text), &Recording::of_block(text, ticks));
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{text}: {outcome:?}"
    );
    shown(&outcome)
}

/// The same without a device for a program with a swap, which can also stop at what a cell holds on the GPU (SWAP-58,
/// #703).
fn swapped_without(text: &str, ticks: usize) -> String {
    let outcome = run(&Program::new(text), &Recording::of_block(text, ticks));
    assert!(
        matches!(outcome, Outcome::Values { .. }) || is_a_stop_at_the_gpu(&outcome),
        "{text}: {outcome:?}"
    );
    shown(&outcome)
}

fn is_a_stop_at_the_gpu(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Stop { reason, .. } if *reason == "gpu-state")
}

fn all_programs() -> impl Iterator<Item = String> {
    let side = ":domain :gpu";
    pools::programs(side)
        .chain(pools::heard(side))
        .chain(pools::in_a_raster())
}

/// EACH-12 to EACH-14, PREV-06, RESET-01, EVERY-02, ENTER-01, COLL-17: every element has the same value
/// and the same state in every tick, whether the body is computed for it or its kernel, while others
/// come and go.
#[test]
fn a_kernel_gives_what_the_body_gives() {
    for text in all_programs() {
        let (outcome, kernels) = on_a_device(&text, 9);
        assert_eq!(outcome, without(&text, 9), "{text}");
        assert!(!kernels.is_empty(), "{text}");
    }
}

/// GPU-05: a pool on the CPU has no GPU body, so a device gets nothing to compute.
#[test]
fn a_pool_on_the_cpu_has_no_kernel() {
    for text in pools::programs(":domain :cpu") {
        let (outcome, kernels) = on_a_device(&text, 5);
        assert_eq!(outcome, without(&text, 5), "{text}");
        assert!(kernels.is_empty(), "{text}");
    }
}

/// GPU-13: neither how many elements there are nor what state they have is a part of the kernel, so that
/// a device has all kernels once each expression was computed.
#[test]
fn later_ticks_have_no_new_kernel() {
    for text in all_programs() {
        let (_, first) = on_a_device(&text, 4);
        let (_, later) = on_a_device(&text, 12);
        assert!(later.len() > first.len(), "{text}");
        assert!(later.iter().all(|kernel| first.contains(kernel)), "{text}");
    }
}

/// SWAP-02, SWAP-03, EVERY-16: the state that came from a kernel stays when a changed program goes on
/// with it, as it does without a device.
#[test]
fn a_swap_finds_the_state_of_a_kernel() {
    let mut other = 0;
    for text in pools::programs(":domain :gpu") {
        let (before, last) = text.rsplit_once('\n').expect("it has some lines");
        let changed = last.replace("0.5", "0.75").replace(" 2)", " 3)");
        let swapped = format!("{text}\n;; === swap 4\n{before}\n{changed}");
        let outcome = run(&Program::new(&swapped), &Recording::ticks(9));
        assert_eq!(on_a_device(&swapped, 9).0, shown(&outcome), "{swapped}");
        other += usize::from(shown(&outcome) != without(&text, 9));
    }
    assert!(other > 0, "some of the changes show");
}

/// IF-02, ENTER-01, SWAP-08 to SWAP-10: what an element computed on the way is known after a kernel too,
/// and nothing else, so that a changed body goes on, or the engine stops, as without a device.
#[test]
fn a_swap_finds_what_the_elements_computed() {
    for text in pools::swapped(":domain :gpu") {
        let (outcome, kernels) = on_a_device(&text, 6);
        assert_eq!(outcome, swapped_without(&text, 6), "{text}");
        assert!(!kernels.is_empty(), "{text}");
    }
}

/// The same for what was computed on the way to a start value that an element read (PORT-05), so that
/// the changed body goes on, or the engine stops, as without a device; and nothing of it where a branch
/// that no element takes reads the port.
#[test]
fn a_swap_finds_what_a_start_value_computed() {
    for start in [
        "(if (< 1 2) 3 4)",
        "(low 3)",
        "(match (if (< t 9) (A) (B)) ((A) 3) ((B) 4))",
        "(control w :init (if (< 1 2) 3 4))",
    ] {
        for body in [
            "(same (control v :init START))",
            "(if (< x 9) x (same (control v :init START)))",
            "(if (< x 1) x (same (control v :init START)))",
            // A message is there before the first element, so no one reads the start value.
            "(same (port i n :init START))",
        ] {
            let version = |body: &str| {
                format!(
                    "(defenum E (A) (B)) (Control v) (Control w)
                     (defisland i :tick 60 :out [(n Int)] (send 1 -> n))
                     (defop low [(k Int)] -> Int (if (< k 1) 5 k)) (defop same [(k Int)] -> Int k)
                     (let [t (+ (prev t 0) 1)]
                       (for-each [x (append (pool Int :capacity 2) (if (< t 3) [] [0 1]))] {body}))"
                )
            };
            let before = version(&body.replace("START", start));
            let text = format!("{before}\n;; === swap 4\n{}", version("(+ x 7)"));
            let (with, kernels) = on_a_device(&text, 6);
            assert_eq!(with, swapped_without(&text, 6), "{text}");
            assert!(!kernels.is_empty(), "{text}");
        }
    }
}

/// ENTER-01: that some body read whether it was entered, or made a function that might, is known after a
/// kernel too.
#[test]
fn what_a_kernel_enters_is_entered() {
    for body in [
        "(fold 0 (range 2) (fn [a i] (+ a (+ i q))))",
        "(one (for-each [k (range 2)] (fold 0 (range 2) (fn [a i] (+ a (+ i q))))))",
        "(if (entered?) t q)",
    ] {
        let text = format!(
            "(defop one [(l (List Int))] -> Int 1)
             (let [t (+ (prev t 0) 1) qs (append (pool Int :capacity 2) [1 2])
                   a (for-each [q qs] (let [n (+ (prev n 0) {body})] n))]
               (for-each [x (if (< t 2) [] [5]) :key (if (entered?) x 1)] (prev x 0)))"
        );
        let (outcome, kernels) = on_a_device(&text, 4);
        assert_eq!(outcome, without(&text, 4), "{text}");
        assert!(!kernels.is_empty(), "{text}");
    }
}

/// FN-02: a `fn` holds no state, so a kernel for elements in one writes nothing down, also while some of
/// them go and before a swap that asks.
#[test]
fn a_kernel_in_a_function_leaves_nothing() {
    for all in [
        "f (fn [k] (for-each [p qs] BODY))] (f 5))",
        "f (fn [k] (count (for-each [p qs] BODY)))] (fold 0 (range 2) (fn [a k] (+ a (f k)))))",
    ] {
        for body in [
            "(if (< p 1) p k)",
            "(low p)",
            "(count (for-each [i (range 2)] (+ i p)))",
        ] {
            let version = |least: &str| {
                let body = body.replace(" 1)", least);
                let all = all.replace("BODY", &body);
                format!(
                    "(defop low [(k Int)] -> Int (if (< k 1) 1 2))
                     (let [t (+ (prev t 0) 1) ps (pool Int :capacity 3 :init (fn [i] i))
                           qs (filter ps (fn [x] (< x (- 4 t)))) {all}"
                )
            };
            let text = format!("{}\n;; === swap 3\n{}", version(" 1)"), version(" 2)"));
            let outcome = run(&Program::new(&text), &Recording::ticks(5));
            assert_eq!(on_a_device(&text, 5).0, shown(&outcome), "{text}");
        }
    }
}

/// IF-02: a number that is not finite stops the engine where an element needs it, and only there.
#[test]
fn what_is_not_finite_stops_where_an_element_needs_it() {
    let with = |body: &str| {
        format!(
            "(defenum M (N) (U Float))
             (defenum H (E) (L (List Float)))
             (defrecord R (l (List Float)) (y Float))
             (defop one [(l (List Int))] -> Int 1)
             (let [t (+ (prev t 0) 1) xs (pool Float :capacity 3 :init (fn [i] (float i)))]
               (for-each [x xs :index i] {body}))"
        )
    };
    for body in [
        "(if (< x 1.0) 1.0 (/ 1.0 x))",
        "(if (< x 1.0) 1.0 (+ (prev (/ 1.0 x) 0.0) 1.0))",
        "(reset-when (< 0.0 x) (if (< x 1.0) 0.0 (prev (/ 1.0 x) 2.0)))",
        "(every-when (< x 1.0) (if (= t 1) 1.0 (/ 1.0 (- x 1.0))))",
        "(let [y (reset-when (< (/ 1.0 x) 1.0) 5)] (if (= x 0.0) 0 y))",
        "(if (< 0.0 x) (if (< (/ 1.0 x) 1.0) (let [n (+ (prev n 0) 1)] n) 1) 0)",
        "(if (< x 1.0) t (every-when (< (/ 1.0 x) 1.0) t))",
        "(let [y (if (< (/ 1.0 x) 1.0) 1 2)] t)",
        "(if (< x 1.0) 0 (let [n t] (prev n (if (< (/ 1.0 x) 1.0) 1 2))))",
        "(= (U 1.0) (if (< x 1.0) (N) (U (/ 1.0 x))))",
        "(match (if (< x 1.0) (N) (U (/ 1.0 x))) ((U y) y) (_ x))",
        "(sum (if (< x 1.0) (range 2) (range (if (< (/ 1.0 x) 1.0) 1 2) :max 2)))",
        "(sum (if (< x 1.0) (range 2) (if (< (/ 1.0 x) 1.0) (range 1) (range 0))))",
        "(count (filter (filter (range 4) (fn [k] (< 0 k))) (fn [k] (< (/ 1.0 (float k)) 1.0))))",
        "(if (< x 1.0) 0 (let [y (/ 1.0 x)] (one (for-each [k (range 2)] (if (< y 1.0) k 5)))))",
        "(if (< x 1.0) x (let [r (R :l (for-each [k (range 2)] (/ (float k) x)) :y x)] r.y))",
        "(match (if (< x 1.0) (E) (L (for-each [k (range 2)] (/ (float k) x)))) ((L l) x) (_ 0.5))",
    ] {
        let text = with(body);
        assert_eq!(on_a_device(&text, 3).0, without(&text, 3), "{text}");
    }
    for body in [
        "(/ 1.0 x)",
        "(let [y (/ 1.0 x)] (+ (prev y 0.0) 1.0))",
        "(+ x (prev (/ 1.0 x) 0.0))",
        "(if (every-when (< x 1.0) (< (/ 1.0 x) 1.0)) x x)",
        "(let [y (if (< (/ 1.0 x) 1.0) (if (entered?) 1 2) 3)] t)",
        "(let [y (/ 1.0 x)] (one (for-each [k (range 2)] (if (< y 1.0) k 5))))",
        // A list that no one reads, by itself or in a value of which another part is read.
        "(match (for-each [k (range 1)] (/ 1.0 x)) (l x))",
        "(match (if (< x 5.0) (for-each [k (range 1)] (/ 1.0 x)) (for-each [k (range 1)] 2.0)) (_ 0.5))",
        "(let [r (R :l (for-each [k (range 2)] (/ (float k) x)) :y x)] r.y)",
        "(let [r (with (R :l (for-each [k (range 2)] (/ (float k) x)) :y x) :y 2.0)] r.y)",
        "(match (L (for-each [k (range 2)] (/ (float k) x))) ((L l) x) (_ 0.5))",
        "(match (Some (for-each [k (range 2)] (/ (float k) x))) ((Some l) x) ((None) 0.5))",
    ] {
        let text = with(body);
        let outcome = run(&Program::new(&text), &Recording::ticks(3));
        let stops = |reason: &str| reason == "non-finite";
        assert!(
            matches!(&outcome, Outcome::Stop { reason, .. } if stops(reason)),
            "{text}: {outcome:?}"
        );
        assert_eq!(on_a_device(&text, 3).0, shown(&outcome), "{text}");
    }
}

/// GPU-79, STATE-06: a body on the GPU reads a single value of the GPU as its number, and so compares what it makes of
/// that like what it makes of a number from the CPU. An operator that has to compare such a value itself, also in an
/// `Option`, is an error (STATE-41).
#[test]
fn what_a_body_makes_of_a_value_on_the_gpu_is_compared() {
    let with = |body: &str, side: &str| {
        format!(
            "(defrecord R (g Float))
             (defop moved [(x a)] -> Bool (changed? x))
             (let [t (+ (prev t 0) 1) xs (pool Float :capacity 3 :init (fn [i] (float i)))
                   ps (append (prev ps (pool Float :capacity 2 :overflow :ring {side}))
                              (for-each [i (range (mod t 2))] (float t)))
                   s (sum ps) some (Some s)]
               (for-each [x xs :index i] {body}))"
        )
    };
    let cpu = ":domain :cpu";
    for body in ["(changed? (R :g s))", "(moved s)", "(moved (* x s))"] {
        let outcome = without(&with(body, cpu), 5);
        assert_eq!(without(&with(body, ""), 5), outcome, "{body}");
        assert_eq!(on_a_device(&with(body, ""), 5).0, outcome, "{body}");
    }
    for body in [
        "(changed? (Some s))",
        "(changed? (if (< x 1.0) (Some s) (None)))",
        "(let [o (Some s)] (if (changed? o) x 2.0))",
        "(changed? some)",
    ] {
        let text = with(body, "");
        let outcome = run(&Program::new(&text), &Recording::ticks(5));
        assert!(matches!(outcome, Outcome::Error { .. }), "{outcome:?}");
        assert_eq!(on_a_device(&text, 5).0, shown(&outcome), "{text}");
        assert_eq!(
            on_a_device(&with(body, cpu), 5).0,
            without(&with(body, cpu), 5)
        );
    }
    // What a type variable stands for there, the checker does not look at.
    let text = with("(moved some)", "");
    let outcome = run(&Program::new(&text), &Recording::ticks(5));
    for outcome in [shown(&outcome), on_a_device(&text, 5).0] {
        assert!(outcome.starts_with("Stop"), "{outcome}");
    }
}

/// ADR-0054 sentence 2: what has no kernel yet stops, though the CPU computes it.
#[test]
fn what_has_no_kernel_stops() {
    for body in [
        "(count (iterate (range 2) 2 (fn [y i] (range 3))))",
        "(every-when (< x 1.0) (seconds tick-dt))",
        "(seconds (iterate (seconds 1.0) 2 (fn [d i] (seconds x))))",
        "(texel (let [r (if (< x 1.0) img (prev r img))] r) (ivec2 0 0))",
        "(let [near (fn [by] (bounded (filter (range 3) (fn [i] (< (float i) (+ x by)))) 3))]
           (sum (for-each [a (near 1.0) b (near 2.0)] (* a b))))",
    ] {
        let text = format!(
            "(let [xs (pool Float :capacity 3 :init (fn [i] (float i)))
                   img (fill (pixels 2 1) 0.5)]
               (for-each [x xs] {body}))"
        );
        let alone = without(&text, 2);
        let (outcome, kernels) = on_a_device(&text, 2);
        assert_ne!(outcome, alone, "{text}");
        assert!(outcome.contains("GPU body without a kernel"), "{outcome}");
        assert!(kernels.is_empty(), "{text}");
    }
}

/// ADR-0054 sentence 2: so does a swap that asks what a kernel has not told of a `for-each` in the body:
/// to which branches its elements came, and which of them the CPU goes on with. As long as the engine stops at a swap
/// of what a cell holds on the GPU (#703), it says that instead.
#[test]
fn what_a_kernel_has_not_told_stops_a_swap() {
    let version = |side: &str, element: &str| {
        format!(
            "(let [t (+ (prev t 0) 1) xs (pool Int :capacity 3 {side} :init (fn [i] i))]
               (for-each [x xs] (sum (for-each [y (range 2)] {element}))))"
        )
    };
    for [before, after] in [
        [version("", "(if (< x y) 1 0)"), version("", "1")],
        [
            version("", "y"),
            version(":domain :cpu", "(let [n (+ (prev n 0) y)] n)"),
        ],
    ] {
        let text = format!("{before}\n;; === swap 2\n{after}");
        swapped_without(&text, 4);
        let (outcome, _) = on_a_device(&text, 4);
        let why = ["GPU body without a kernel", "gpu-state"];
        assert!(why.iter().any(|why| outcome.contains(why)), "{outcome}");
    }
}

/// RAND-05: the `hash` of a keyword is the same as without a device, also while a cell still holds one that
/// a swap took out of the text, though an option there has its name, and where a loop meets that one only
/// after it has mixed others.
#[test]
fn the_hash_of_a_keyword_goes_on_after_another_went() {
    let version = |name: &str, hash: &str| {
        format!(
            "(let [t (+ (prev t 0) 1) xs (pool Int :capacity 2 :init (fn [i] i))]
               (for-each [x xs] (let [k (if (= (mod (+ t x) 3) 0) {name} :high) old (prev k :mid)] {hash})))"
        )
    };
    let in_a_loop = "(let [from :mid]
        (hash (fold from (range 9) (fn [q i] (if (< (hash-float q x i) 0.7) old from)))))";
    for hash in ["(hash old 1)", in_a_loop] {
        for name in [":low", ":init"] {
            let text = version(name, hash);
            assert_eq!(on_a_device(&text, 6).0, without(&text, 6), "{text}");
            let text = format!("{text}\n;; === swap 2\n{}", version(":deep", hash));
            assert_eq!(on_a_device(&text, 6).0, swapped_without(&text, 6), "{text}");
        }
    }
}
