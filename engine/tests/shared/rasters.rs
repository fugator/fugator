//! Programs with rasters, for the tests that compute their texels in more than one way
//! (`tests/kernel.rs` and `gpu/tests/rasters.rs`). What they give is not stated here (AGENTS.md
//! rule 30).

/// Definitions that every program begins with.
const DEFOPS: &str = "(defop twice [(x Float)] -> Float (if (< x 1.0) (+ x x) (* x 2.0)))
(defop first [(x Float) (y Float)] -> Float x)
(defop scaled [(x Float) :k (k Float :default 0.5)] -> Float (* x k))
";

/// Names that every program binds outside its rasters.
const OUTSIDE: &str =
    "count (+ (prev count 0) 1) even (= (mod count 2) 0) h (if even 0.25 0.7) n (- 3.5 h)";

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
    // Rasters that are lifted for each element, of sizes of their own.
    "(for-each [w [1 5 2]] (+ w (generate (vox w 1 1) (fn [p] p.px.x))))",
    "(defop near [(x Float) (y Float)] -> Float (if (< x y) x (- y x))) (for-each [w [1 5 2]] \
     (near 0.3 (generate (vox w 1 1) (fn [p] p.uvw.x))))",
    "(let [t (+ (prev t 0) 1) r (generate (vox 3 1 1) (fn [p] p.px.x))] (for-each [w [1 5 2]] \
     (select (< r w) (* r t) w)))",
];

/// Rasters of one size, each with the body of its delegate: two of `Float`, one of `Int` and one of
/// `Bool`.
const RASTERS: &[(&str, &str)] = &[
    ("a", "(- (* p.uvw.x 3.0) h)"),
    ("b", "(+ p.uvw.y 0.5)"),
    ("i", "(- (+ p.px.x (* 3 p.px.y)) count)"),
    ("m", "(< p.uvw.x h)"),
];

/// Expressions over those rasters, which compute texel by texel.
const LIFTED: &[&str] = &[
    // Every operator, over rasters and values of the CPU.
    "(+ a b)",
    "(+ h a 1.0 b)",
    "(- a)",
    "(- i)",
    "(- i 1 i count)",
    "(* i 65536 65537)",
    "(/ 1.0 b)",
    "(/ i 0)",
    "(/ -7 i)",
    "(mod -7 i)",
    "(mod i count)",
    "(< a b)",
    "(< count i)",
    "(= a h)",
    "(= m even)",
    "(not m)",
    // A compiler could take these for less work, in one kernel or in two.
    "(+ (- a 0.3) 0.3)",
    "(- (* a b) (* b a))",
    "(/ (- a h) (- a h) 3.0)",
    // Texels that leave the finite numbers.
    "(/ a 0.0)",
    "(/ a (- a a))",
    // A `select` over two rasters, over one and over values of the CPU.
    "(select m a b)",
    "(select (< a b) a 0.0)",
    "(select (= i 2) h b)",
    "(select even i 1)",
    "(select m count 0)",
    "(select m m even)",
    "(select m a (/ a 0.0))",
    // Calls of a `defop`, with rasters on some places and on all.
    "(twice a)",
    "(twice (twice (- a b)))",
    "(first a (/ 1.0 (- a a)))",
    "(first h a)",
    "(scaled a)",
    "(scaled h :k a)",
    "(scaled (twice a) :k (scaled b :k h))",
    "(guarded a 0.0)",
    "(guarded (- a h) (- b 0.5))",
    "(near a i m)",
    "(near n i even)",
    "(near a count (not m))",
    // Rasters behind a name, a branch and a `generate`.
    "(let [c (+ a b) d (* c c)] (- d c))",
    "(if even (+ a b) (- a))",
    "(+ a (generate (size-of a) (fn [p] p.uvw.z)))",
    "(first (+ a b) (if even a b))",
];

/// Two more definitions, which only rasters are passed to.
const LIFTED_DEFOPS: &str =
    "(defop guarded [(x Float) (y Float)] -> Float (if (= y 0.0) x (/ x y)))
(defop near [(x Float) (n Int) (up Bool)] -> Float
  (let [y (scaled (twice x) :k 0.7)] (if up (if (< n 2) y (- x)) (first x y))))
";

/// Sizes that begin, fill and leave a row of 4096 texels.
const SIZES: &[&str] = &["1 1 1", "3 2 2", "count 2 1", "70 61 1"];

/// The programs of [`programs`], those whole ones and those of [`lifted`].
pub fn all_programs() -> impl Iterator<Item = String> {
    let whole = WHOLE.iter().map(|text| text.to_string());
    programs().chain(whole).chain(lifted())
}

/// The expressions over rasters in those sizes, each with the rasters that it names.
pub fn lifted() -> impl Iterator<Item = String> {
    SIZES.iter().flat_map(|size| {
        LIFTED.iter().map(move |expression| {
            let words = expression.split(['(', ')', '[', ']', ' ']);
            let named = RASTERS
                .iter()
                .filter(|(name, _)| words.clone().any(|word| word == *name));
            let rasters: String = named
                .map(|(name, body)| format!(" {name} (generate (vox {size}) (fn [p] {body}))"))
                .collect();
            format!("{DEFOPS}{LIFTED_DEFOPS}(let [{OUTSIDE}{rasters}] {expression})")
        })
    })
}

/// The bodies in those sizes, each in one `generate`.
pub fn programs() -> impl Iterator<Item = String> {
    SIZES.iter().flat_map(|size| {
        BODIES.iter().map(move |body| {
            let named = FUNCTIONS.iter().filter(|(name, _)| body.contains(name));
            let functions: String = named.map(|(name, of)| format!(" {name} {of}")).collect();
            format!("{DEFOPS}(let [{OUTSIDE}{functions}] (generate (vox {size}) (fn [p] {body})))")
        })
    })
}
