//! Programs with pools, each for a side on which they lie (GPU-03, GPU-04), for the tests that
//! compute them in more than one way. What they give is not stated here (AGENTS.md rule 30).

/// Definitions that every program begins with.
const DEFINED: &str = "(defrecord Dot (x Float) (n Int) (up Bool))
(defop squared [(x Float)] -> Float (* x x))
(defop risen [(d Dot)] -> Dot (with d :x (+ d.x 0.25) :up (not d.up)))
(defop summed [(x Float)] -> Float (let [s (+ (prev s 0.0) x)] s))
(defop signed [(up Bool) (n Int)] -> Int (if up n (- n)))
";

/// Names that every program binds beside its pools: the tick, a `Float` that changes, a list whose
/// length the text shows, and one that grows.
const OUTSIDE: &str =
    "t (+ (prev t 0) 1) h (* 0.25 (float t)) three [0.5 h 2.0] some (range (mod t 3))";

/// The pools: of numbers that stay, that come and go, that a full ring replaces, and of records.
/// `SIDE` is what says where a pool lies.
const POOLS: &str = "xs (pool Float :capacity 5 :init (fn [i] (- 1.5 (float i))) SIDE)
  ns (pool Int :capacity 4 :init (fn [i] (* i i)) SIDE)
  born (append (filter (for-each [x (prev born (pool Float :capacity 4 SIDE))] (* 0.5 x))
                       (fn [x] (not (< x 0.2))))
               (for-each [i some] (+ h (float i))))
  ring (append (prev ring (pool Int :capacity 3 :overflow :ring SIDE)) (for-each [i some] (+ i t)))
  dots (append (for-each [d (prev dots (pool Dot :capacity 4 SIDE))] (risen d))
               (for-each [i some] (Dot :x h :n i :up (= i 1))))";

/// Bodies of a `for-each` over `xs` or `born`, whose element is `x` and whose index is `i`.
const OF_FLOATS: &[&str] = &[
    "x",
    "(* x h)",
    "(+ x (float i))",
    "(squared (- x 0.5))",
    "(if (< x 0.5) h x)",
    "(+ (* 0.5 (prev x 0.0)) x)",
    "(let [v (+ (prev v 1.0) (* 0.5 x)) w (- v (prev v 0.0))] (* v w))",
    "(summed x)",
    "(fold x (range 3) (fn [a k] (+ (* 0.5 a) (float k))))",
    "(iterate x 4 (fn [a k] (if (< a 1.0) (+ a 0.75) (* a 0.5))))",
    "(+ x (sum (bounded three 3)))",
    "(fold x (bounded three 3) (fn [a y] (if (< a y) y (- a y))))",
    "(reset-when (= (mod t 3) i) (let [v (+ (prev v 0.0) x)] v))",
    "(< x h)",
    "(+ i (if (< x h) 1 0))",
    "(Dot :x x :n i :up (< x h))",
];

/// Bodies of a `for-each` over `dots`, whose element is `d`.
const OF_DOTS: &[&str] = &[
    "d",
    "d.x",
    "(* d.n t)",
    "(signed d.up d.n)",
    "(if d.up d (risen d))",
    "(with d :n (+ d.n t))",
    "(let [y (+ (prev y 0.0) d.x)] (Dot :x y :n t :up (< y 2.0)))",
    "(let [v d.x] (+ (prev v 0.0) v))",
];

/// What goes over a pool as a whole: `sum`, `count` and their like, and the operations that give a pool.
const WHOLE: &[&str] = &[
    "xs",
    "ns",
    "born",
    "ring",
    "dots",
    "(sum xs)",
    "(sum born)",
    "(sum ring)",
    "(count dots)",
    "(mean born :else h)",
    "(max-of xs :else 0.0)",
    "(min-of ring :else 7)",
    "(any (for-each [d dots] d.up))",
    "(all (for-each [x born] (< x h)))",
    "(append ns [t 7])",
    "(append born three)",
    "(filter xs (fn [x] (< x h)))",
    "(filter dots (fn [d] d.up))",
    "(append (filter ns (fn [n] (= (mod n 2) 0))) some)",
    "(sum (for-each [d (filter dots (fn [d] (not d.up)))] (* d.x 0.5)))",
];

/// Every program with its pools on this side: `""` or `":domain :gpu"` for the GPU, `":domain :cpu"`
/// for the CPU.
pub fn programs(side: &str) -> impl Iterator<Item = String> {
    let over = |of: &'static str, bodies: &'static [&'static str]| {
        bodies
            .iter()
            .map(move |body| format!("(for-each [{of}] {body})"))
    };
    let floats = over("x xs :index i", OF_FLOATS).chain(over("x born :index i", OF_FLOATS));
    let all = floats.chain(over("d dots", OF_DOTS));
    let all = all.chain(WHOLE.iter().map(|text| text.to_string()));
    let pools = POOLS.replace("SIDE", side);
    all.map(move |last| format!("{DEFINED}(let [{OUTSIDE}\n  {pools}]\n  {last})"))
}
