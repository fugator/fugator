//! Programs with a `for-each` whose body the blocks can compute, for the tests of the two ways in which the CPU
//! computes one (`tests/elements_in_blocks.rs` and `src/compute/blocks/tests.rs`). What they give is not stated here
//! (AGENTS.md rule 30).

const DEFINED: &str =
    "(defenum E (A Int) (B)) (defrecord P (x Float) (v Float)) (Control c :default 2)
(defop count-up [(by Int)] -> Int (let [h (+ (prev h 0) by)] h))
(defop anew [(x Int)] -> Int (if (entered?) (+ x 100) x))
(defop many [(k Int)] -> Int (sum (for-each [x (range k)] (let [h (+ (prev h x) k)] h))))";

/// The names around it. What some of them say, only some of the elements need, or in some of the ticks.
const NAMES: &str = "n (+ (prev n 0) 1) t (float n) turn (mod n 3) zero (float (- n n)) late (sqrt t) bad (/ 1.0 zero) \
     e (if (< n 4) (A turn) (B)) on (= turn 0)";

/// What it goes over: always the same, more in one tick than in another, in turns, with equal ones, and none.
const OVER: &[&str] = &[
    "x (range 5)",
    "x (range (mod (* 3 n) 7))",
    "x (if on [4 1 3] [1 2 3 4]) :key x",
    "x [(mod n 5) 5 (mod (+ n 2) 5) (mod (* 2 n) 3)] :key x",
    "x (if on [2 2 1 2] [1 2 2]) :key x",
    "x (if on (range 3) (list Int))",
    "x (range (control c)) :index i",
];

/// Bodies with and without state.
const BODIES: &[&str] = &[
    "(smooth (sin (* t (float x))) 0.2)",
    "(let [p (let [a (prev p (P :x (float x) :v 0.0)) v (* 0.9 (+ a.v (- t a.x)))] (P :x (+ a.x v) :v v))] p.x)",
    "(* (sin (* t (float x))) (cos late))",
    "(let [h (mod (+ (prev h x) n) 7)] h)",
    // State in one branch, which not all elements take, and not in every tick.
    "(if (= (mod (+ x n) 3) 0) (let [h (+ (prev h 0) 1)] h) (- 0 x))",
    "(match e ((A k) (let [h (+ (prev h k) x)] h)) ((B) (anew x)))",
    "(+ (count-up x) (anew n))",
    "(reset-when (= turn 1) (let [h (+ (prev h 0) x)] h))",
    "(every-when (= (mod x 2) turn) (+ x n))",
    "(if (entered?) (float x) (smooth t 0.1))",
    // Only some elements need what stands outside.
    "(if (< x n) (* late (float x)) 0.5)",
    "(if (< x 100) (+ (prev t 0.0) (float x)) bad)",
    "(if (< (+ x n) 100) (float x) bad)",
    // Which of these names an element needs, another one of them says, or a state that comes of one.
    "(if (= x 1) 0.5 (if on late bad))",
    "(if (= x 1) 0.5 (match e ((A k) (* late (float k))) ((B) bad)))",
    "(if (= x 1) 0.5 (fold 0.0 (range 3) (fn [a k] (if (< k turn) (+ a late) (+ a bad)))))",
    "(if (= x 1) 0.5 (fold 0.0 (range 4) (fn [a k] (if (< a late) (+ a 1.0) (* a bad)))))",
    "(if (= x 1) 0.5 (iterate-until 0.0 (fn [a k] (+ a late)) (fn [a] (< (float n) (* a bad))) :max 5))",
    // Some need a number that is not finite, and only in some ticks.
    "(/ 1.0 (float (- (+ x n) 9)))",
    "(let [h (+ (prev h 0.0) (/ 1.0 (float (- (* x n) 6))))] h)",
    // A loop in it, without state beside it and with some.
    "(fold x (range 3) (fn [a k] (+ a (* k n))))",
    "(let [h (+ (prev h 0) (fold x (range turn) (fn [a k] (+ a k))))] h)",
    // What has a kernel only sometimes, or never.
    "(sum (for-each [y (range 3)] (let [h (+ (prev h x) y)] h)))",
    "(many (mod x 3))",
    "(str x (count-up 1))",
    "(rgba (fract (* 0.1 (float x))) (fract t) 0.3 1.0)",
];

fn program(inside: &str) -> String {
    format!("{DEFINED}\n(let [{NAMES}] {inside})\n;; @ 2 c 4\n;; @ 4 c 1\n;; @ 5 c 3")
}

/// Each body over each of these, alone and in several lanes around it.
pub fn programs() -> impl Iterator<Item = String> {
    let each = OVER.iter().flat_map(|over| {
        BODIES
            .iter()
            .map(move |body| format!("(for-each [{over}] {body})"))
    });
    let around = BODIES.iter().map(|body| {
        format!("(for-each [k (range (+ turn 1))] (first (for-each [x (range (* 2 k))] {body})))")
    });
    let called = ["(for-each [k (range 4)] (many (mod (+ k n) 4)))"];
    each.chain(around)
        .chain(called.map(String::from))
        .map(|inside| program(&inside))
}
