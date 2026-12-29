//! Operators in one another that are computed in one go (`src/compute/formula.rs`): a program gives what it gives
//! where the walk comes to each of them by itself, as it does over many elements. What that is, is not stated here
//! (AGENTS.md rule 30).

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, Size, run_in_blocks};

const TICKS: usize = 6;

/// An operator whose body is over numbers at one call and over other values at another, one that calls itself and finds out
/// in the innermost call that its values are no numbers, and two with cells.
const DEFINED: &str = "
    (defop same? [(a s) (b s)] -> Bool :where [(Eq s)] (and (= a b) (not (not= b a))))
    (defop adds [(x Int)] -> Int (let [h (mod (+ (prev h x) (* 2 x) 1) 1000)] h))
    (defop lasts [(x Int)] -> Duration (if (< x 1) (seconds 0.0) (let [h (lasts (- x 1))] (+ h tick-dt))))
    (defop falls [(x Float)] -> Float (let [h (+ (* 0.5 (prev h x)) (- x 0.25))] h))";

/// The value of one element, from its number `x` and the tick `n`.
const BODIES: &[&str] = &[
    "(mod (+ (* x n) (- x) 7) 5)",
    "(+ (min x n) (max x 3) (clamp (* x n) -2 9) (abs (- n x)))",
    "(if (and (< x n) (or (= n 3) (>= x 1)) (not (= x n))) (- x n) (+ x n))",
    "(+ (* 0.1 (float x)) (/ (float n) 3.0) (sin (* 0.7 (float (- x n)))))",
    "(int (* 100.0 (ease-in-out (fract (* 0.3 (float (+ x n)))))))",
    "(= (+ x n) (* x 2))",
    // Other values than numbers.
    "(- (+ (vec3 (float x) 1.0 (float n)) (vec3 0.5 (float x) 2.0)) (* 2.0 (vec3 1.0 (float n) 0.0)))",
    "[(same? x n) (same? [x] [n]) (same? (< x n) true) (same? (Some x) (Some n)) (same? \"a\" \"a\")]",
    "(+ (seconds (- now now)) (* (float x) (seconds (+ tick-dt tick-dt))))",
    // In an inner call it turns out that these are none, when the outer ones have begun already.
    "(seconds (lasts x))",
    "(+ (rgba 0.5 0.25 (float x) 1.0) (* 2.0 (rgba 0.1 0.2 0.3 0.4)))",
    // Cells: held from the tick before, begun now, taken away, read twice, and read in some of the lanes.
    "(adds (+ x n))",
    "(+ (falls (float x)) (falls (* 0.5 (float n))))",
    "(reset-when (= n (+ x 2)) (+ (adds x) (let [k (+ (prev k 0) 1)] (* k (prev k 5)))))",
    "(if (= (mod (+ n x) 2) 0) (adds x) (let [k (+ (prev k n) (prev k 1))] k))",
    "(let [k (+ 1 (prev k 0)) late (- (prev k 7) (* 2 (prev k 7)))] (+ late (* k (prev late 3))))",
    "(let [k (+ (prev k (vec2 1.0 0.0)) (vec2 0.5 (float x)))] (+ k (prev k (vec2 0.0 1.0))))",
    "(every-when (= (mod n 2) (mod x 2)) (+ (adds x) (* 2 n)))",
    // Functions and the elements around: what is read lies in another instance.
    "(sum (for-each [y [1 2 3] :key y] (+ (* x y) (adds (+ y n)) (prev n 4))))",
    "(fold 1 [x n 2] (fn [a y] (mod (+ (* a y) (- x n) (prev n 1)) 97)))",
    "(let [f (fn [y] (+ (* y x) (* n (prev n 2)) 1))] (+ (f 2) (f x)))",
    // A number that is not finite.
    "(if (< n 9) (float x) (/ (float x) (float (- n 9))))",
];

/// The first three elements of these are all that is looked at.
const FEW: &str = "[1 2 4]";

/// More than a formula is computed for in one go.
const MANY: &str = "(append [1 2 4] (for-each [k (range 100)] (+ k 100)))";

fn run(body: &str, xs: &str, of: Blocks) -> Outcome {
    let text =
        format!("{DEFINED}\n(let [n (+ (prev n 0) 1)] (take (for-each [x {xs} :key x] {body}) 3))");
    let program = Program {
        text: &text,
        size: Size::Of(4, 3),
    };
    run_in_blocks(&program, &Recording::of_block(&text, TICKS), of)
}

/// EACH-13, EACH-21: what an element gives does not hang on how many others there are.
#[test]
fn it_gives_what_its_nodes_give() {
    let without_standing = Blocks::NONE;
    let with = Blocks {
        stands: true,
        ..Blocks::NONE
    };
    for body in BODIES {
        for of in [without_standing, with] {
            let few = run(body, FEW, of);
            let many = run(body, MANY, of);
            assert!(matches!(few, Outcome::Values { .. }), "{body}: {few:?}");
            assert_eq!(format!("{few:?}"), format!("{many:?}"), "{body}");
        }
    }
}

/// NUM-22, FINITE-02: a number that is not finite is in one go what it is node by node, also where a cell does not take
/// it.
#[test]
fn it_goes_on_with_a_number_that_is_not_finite() {
    for body in [
        "(* 0.0 (/ (float x) (float (- n 3))))",
        "(< 1.0 (+ 2.0 (sqrt (float (- 3 n)))))",
        "(let [h (+ (prev h 1.0) (/ 1.0 (float (- 2 n))))] (* h 0.0))",
    ] {
        let few = run(body, FEW, Blocks::NONE);
        let many = run(body, MANY, Blocks::NONE);
        assert!(matches!(few, Outcome::Values { .. }), "{body}: {few:?}");
        assert_eq!(format!("{few:?}"), format!("{many:?}"), "{body}");
    }
}
