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
    let outcome = run_on(&Program::new(text), &Recording::ticks(ticks), &mut device);
    (shown(&outcome), device.kernels)
}

/// The same without a device.
fn without(text: &str, ticks: usize) -> String {
    let outcome = run(&Program::new(text), &Recording::ticks(ticks));
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{text}: {outcome:?}"
    );
    shown(&outcome)
}

fn all_programs() -> impl Iterator<Item = String> {
    pools::programs(":domain :gpu").chain(pools::in_a_raster())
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
/// and nothing else, so that a changed body goes on as without a device.
#[test]
fn a_swap_finds_what_the_elements_computed() {
    for text in pools::swapped(":domain :gpu") {
        let (outcome, kernels) = on_a_device(&text, 6);
        assert_eq!(outcome, without(&text, 6), "{text}");
        assert!(!kernels.is_empty(), "{text}");
    }
}

/// ENTER-01: that some body read whether it was entered, or made a function that might, is known after a
/// kernel too.
#[test]
fn what_a_kernel_enters_is_entered() {
    for body in [
        "(fold 0 (range 2) (fn [a i] (+ a (+ i q))))",
        "(if (entered?) t q)",
    ] {
        let text = format!(
            "(let [t (+ (prev t 0) 1) qs (pool Int :capacity 2 :init (fn [i] i))
                   a (for-each [q qs] (let [n (+ (prev n 0) {body})] n))]
               (for-each [x (if (< t 2) [] [5]) :key (if (entered?) x 1)] (prev x 0)))"
        );
        let (outcome, kernels) = on_a_device(&text, 4);
        assert_eq!(outcome, without(&text, 4), "{text}");
        assert!(!kernels.is_empty(), "{text}");
    }
}

/// IF-02: a number that is not finite stops the engine where an element needs it, and only there.
#[test]
fn what_is_not_finite_stops_where_an_element_needs_it() {
    let with = |body: &str| {
        format!(
            "(let [t (+ (prev t 0) 1) xs (pool Float :capacity 3 :init (fn [i] (float i)))]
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

/// ADR-0054 sentence 2: what has no kernel yet stops, though the CPU computes it.
#[test]
fn what_has_no_kernel_stops() {
    for body in [
        "(xfade (if (< x 1.0) (N) (U x)) :time 0.1 ((N) 0.5) ((U y) y))",
        "(count (iterate (range 2) 2 (fn [y i] (range 3))))",
    ] {
        let text = format!(
            "(defenum M (N) (U Float))
             (let [xs (pool Float :capacity 3 :init (fn [i] (float i)))] (for-each [x xs] {body}))"
        );
        let alone = without(&text, 2);
        let (outcome, kernels) = on_a_device(&text, 2);
        assert_ne!(outcome, alone, "{text}");
        assert!(outcome.contains("GPU body without a kernel"), "{outcome}");
        assert!(kernels.is_empty(), "{text}");
    }
}

/// ADR-0054 sentence 2: so does the `hash` of a keyword while a cell still holds one that a swap took out
/// of the text.
#[test]
fn the_hash_of_a_keyword_stops_after_another_went() {
    let version = |name: &str| {
        format!(
            "(let [t (+ (prev t 0) 1) xs (pool Int :capacity 2 :init (fn [i] i))]
               (for-each [x xs] (let [k (if (= (mod (+ t x) 3) 0) {name} :high)] (hash (prev k :mid) 1))))"
        )
    };
    let text = version(":low");
    assert_eq!(on_a_device(&text, 6).0, without(&text, 6), "{text}");
    let text = format!("{text}\n;; === swap 2\n{}", version(":deep"));
    without(&text, 6);
    let (outcome, _) = on_a_device(&text, 6);
    assert!(outcome.contains("GPU body without a kernel"), "{outcome}");
}
