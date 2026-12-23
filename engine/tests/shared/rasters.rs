//! Programs with a `generate`, for the tests that compute its texels in more than one way
//! (`tests/kernel.rs` and `gpu/tests/rasters.rs`). What they give is not stated here (AGENTS.md
//! rule 30).

/// Definitions that every program begins with.
const DEFOPS: &str = "(defop twice [(x Float)] -> Float (if (< x 1.0) (+ x x) (* x 2.0)))
(defop first [(x Float) (y Float)] -> Float x)
(defop scaled [(x Float) :k (k Float :default 0.5)] -> Float (* x k))
";

/// Bodies of a delegate over the place of a texel in a volume.
const BODIES: &[&str] = &[
    // The fields of the place, and values that do not hang on it.
    "p.px.x",
    "p.size.z",
    "p.uvw.y",
    "1",
    "0.1",
    "true",
    "(+ (* 100 p.px.z) (+ (* 10 p.px.y) p.px.x))",
    // Every operator, with one, two and more arguments.
    "(- p.px.x)",
    "(- p.uvw.x)",
    "(+ p.uvw.x p.uvw.y p.uvw.z 0.1)",
    "(- p.px.x p.px.y 7 p.px.z)",
    "(* p.px.x 65536 65537)",
    "(/ p.uvw.x 3.0 7.0)",
    "(/ -7 (- p.px.x 1))",
    "(mod (- p.px.x 2) (- p.px.y 1))",
    "(< p.uvw.x p.uvw.y)",
    "(= p.px.x p.px.y)",
    "(not (= (< p.px.x 1) (< p.px.y 1)))",
    // A compiler could take these for less work.
    "(+ (- p.uvw.x 0.3) 0.3)",
    "(* (/ p.uvw.x 0.3) 0.3)",
    "(* (- p.uvw.x 2.0) 0.0)",
    "(+ (* p.uvw.x 0.1) 0.7)",
    "(- (* p.uvw.x p.uvw.y) (* p.uvw.y p.uvw.x))",
    "(let [a (- p.uvw.x 0.5)] (if (= p.uvw.x 0.5) 0.0 (/ a a)))",
    "(let [a (- p.uvw.x 0.5)] (/ a a))",
    "(let [a (- p.uvw.x 0.5)] (- (- a) (- 0.5 p.uvw.x)))",
    "(+ (* p.uvw.x 0.0) (* p.uvw.x -0.0))",
    // A division that leaves the finite numbers in a branch that no texel takes, in one that some
    // take, in an argument that nobody reads, and in a binding that nobody reads.
    "(if (< p.uvw.x 2.0) p.uvw.x (/ p.uvw.x 0.0))",
    "(if (< p.uvw.x 0.5) p.uvw.x (/ p.uvw.x 0.0))",
    "(first p.uvw.x (/ 1.0 (- p.uvw.x p.uvw.x)))",
    "(let [a (/ 1.0 (- p.uvw.x p.uvw.x))] p.uvw.x)",
    "(if (< p.px.x 1) 1.0 (let [a (/ 1.0 (- p.uvw.x p.uvw.x))] (if (< p.px.x 1) a 2.0)))",
    "(let [a (* p.uvw.x 1000000000000000000000.0)] (< (* a a) 1.0))",
    // Names that both branches of an `if` read, functions that take a texel with them, and calls.
    "(let [a (* p.px.x p.px.x) b (+ a p.px.y)] (if (< a b) (if (= a 4) b a) (- b a)))",
    "(let [a (/ 1.0 (+ p.uvw.x p.uvw.y))] (if (< p.uvw.x 0.5) (if (< p.uvw.y 0.5) a 1.0) (* a a)))",
    "(let [f (fn [x] (+ x p.px.y)) g (fn [x] (f (* x p.px.x)))] (if (= p.px.x 1) (f 2) (g 3)))",
    "(let [add (fn [k] (fn [x] (+ x k))) f (add p.px.x) g (add p.px.y)] (- (f 1) (g 5)))",
    "(twice (if (= (mod p.px.x 2) 0) p.uvw.x 3.0))",
    "(let [f (fn [x] (twice (twice x)))] (if (< p.uvw.x 0.3) (f p.uvw.y) (twice (f p.uvw.x))))",
    "(+ (scaled p.uvw.x) (scaled p.uvw.x :k p.uvw.y))",
    "(reset-when (< p.uvw.x 0.5) p.px.x)",
    // The same in an argument or a condition beside the place, a function or a keyword.
    "(let [q (reset-when (< (/ 1.0 (- p.uvw.x p.uvw.x)) 1.0) p)] q.uvw.x)",
    "(let [f (fn [x] (fn [y] y)) g (f (/ 1.0 (- p.uvw.x 0.5)))] (g p.uvw.x))",
    "(let [f (fn [x] :a) g (fn [k y] y)] (g (f (/ 1.0 (- p.uvw.x 0.5))) p.uvw.x))",
    "(let [f (fn [x] (fn [y] y)) g (f (/ 1.0 (- p.uvw.x 0.5)))] (if (< p.uvw.x 2.0) 1.0 (g 2.0)))",
    // Values from outside: numbers, a name in another one, functions with what they took, state.
    "h",
    "(* h (+ (* n p.uvw.x) (half p.uvw.y)))",
    "(let [f (over p.uvw.x)] (f h))",
    "(if even p.uvw.x (- 1.0 p.uvw.x))",
    "(if (entered?) 1 0)",
    "(if (< p.uvw.x h) count (prev count 0))",
];

/// Functions that stand outside a delegate, each with what it is bound to. Nothing fixes the types of
/// one that is not called, so a program holds those that its body names.
const FUNCTIONS: &[(&str, &str)] = &[
    ("half", "(fn [x] (* x h))"),
    ("over", "(fn [x] (fn [y] (- (* x n) y)))"),
];

/// Programs in which more than the body of the delegate matters.
const WHOLE: &[&str] = &[
    // The branch and the `every-when` around it, whose context `(entered?)` reads.
    "(let [t (+ (prev t 0) 1)] (if (= t 2) (generate (vox 1 1 1) (fn [p] 7)) \
     (generate (vox 1 1 1) (fn [p] (if (entered?) 1 0)))))",
    "(let [t (+ (prev t 0) 1)] (every-when (= (mod t 2) 0) \
     (generate (vox 1 1 1) (fn [p] (if (entered?) t 0)))))",
    // A cell that holds no number: its start value is computed in the first tick only.
    "(let [k :a t (+ (prev t 0) 1) z (if (< t 2) 1.0 0.0) f (fn [x y] y)] (generate (vox 1 1 1) \
     (fn [p] (f (prev k (reset-when (< (/ p.uvw.x z) 1.0) :c)) 1.0))))",
    // Fields of a record, a name that a pattern binds, and an operator for any type.
    "(defrecord P (a Float) (b Int)) (let [q (P :a 0.3 :b 3)] (generate (vox 3 1 1) \
     (fn [p] (if (< p.px.x q.b) (* q.a p.uvw.x) q.a))))",
    "(defenum E (A Float) (B)) (match (A 0.3) ((A x) (generate (vox 3 1 1) (fn [p] (* x p.uvw.x)))) \
     ((B) (generate (vox 3 1 1) (fn [p] 1.0))))",
    "(defop same [(x t) (y t)] -> t x) (generate (vox 3 1 1) (fn [p] (same p.px.x 3)))",
    // The elements of a `for-each`, with sizes and state of their own.
    "(for-each [w [1 5 2]] (generate (vox w 1 1) (fn [p] (+ (* 10 w) p.px.x))))",
    "(let [t (+ (prev t 0) 1)] (for-each [w (if (< t 3) [1 2] [5 2 1]) :key w] (let [c (+ (prev c 0) 1)] \
     (generate (vox 2 1 1) (fn [p] (+ (prev c (* w 100)) p.px.x))))))",
];

/// The programs of [`programs`] and those whole ones.
pub fn all_programs() -> impl Iterator<Item = String> {
    programs().chain(WHOLE.iter().map(|text| text.to_string()))
}

/// The programs, in sizes that begin, fill and leave a row of 4096 texels.
pub fn programs() -> impl Iterator<Item = String> {
    let sizes = ["1 1 1", "3 2 2", "count 2 1", "70 61 1"];
    sizes.into_iter().flat_map(|size| {
        BODIES.iter().map(move |body| {
            let named = FUNCTIONS.iter().filter(|(name, _)| body.contains(name));
            let functions: String = named.map(|(name, of)| format!(" {name} {of}")).collect();
            format!(
                "{DEFOPS}(let [count (+ (prev count 0) 1) even (= (mod count 2) 0) h (if even 0.25 0.7) \
                 n (- 3.5 h){functions}] (generate (vox {size}) (fn [p] {body})))"
            )
        })
    })
}
