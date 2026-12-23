//! Programs with rasters, for the tests that compute their texels in more than one way
//! (`tests/kernel.rs` and `gpu/tests/rasters.rs`). What they give is not stated here (AGENTS.md
//! rule 30).

use fugator::{Program, Size};

/// A program with the size that `rel` counts from (RASTER-18).
pub fn program(text: &str) -> Program<'_> {
    Program {
        text,
        size: Size::Of(7, 5),
    }
}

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
    // Keywords, places and records that a texel chooses.
    "(= (if (< p.px.x 1) :a :b) :a)",
    "(let [q (if (< p.uvw.x h) p p)] (- q.uvw.x q.uvw.y))",
    "(let [q (if (< p.uvw.x 0.5) p.uvw (vec3 h p.uvw.y (/ 1.0 (- p.uvw.x h))))] (+ q.x q.z))",
    "(let [q (vec3 p.uvw.x (/ 1.0 (- p.uvw.x 0.5)) 1.0)] q.x)",
    "(= p.px (ivec3 1 0 (mod count 2)))",
    "(if (= p.uvw (vec3 0.5)) p.uvw.x (max h p.uvw.y))",
    // Names of the library, also where a zero keeps its sign and where a number has no `Int`.
    "(and (< p.uvw.x 0.5) (> p.uvw.y 0.3) even)",
    "(or (<= p.px.x 1) (>= p.uvw.y h))",
    "(min p.px.x (max 1 count))",
    "(+ (min p.uvw.x h) (max p.uvw.x h))",
    "(clamp (- p.px.x 1) 0 count)",
    "(clamp (* p.uvw.x 3.0) h 2.0)",
    "(abs (- p.px.x 1))",
    "(abs (- p.uvw.x h))",
    "(sqrt p.uvw.x)",
    "(sqrt (- p.uvw.x h))",
    "(floor (* (- p.uvw.x h) 9.0))",
    "(ceil (- p.uvw.x h))",
    "(round (* (- p.uvw.x 0.5) 5.0))",
    "(fract (* (- p.uvw.x h) 3.0))",
    "(floor-int (* (- p.uvw.x h) 9000000000.0))",
    "(ceil-int (* (- p.uvw.x h) 9.0))",
    "(round-int (* p.uvw.x 5.0))",
    "(int (* (- p.uvw.x h) 7.0))",
    "(float (* p.px.x 65537 257))",
    "(mix p.uvw.x h p.uvw.y)",
    "(hash p.px.x p.uvw.y (< p.px.x 1) count)",
    "(hash (* p.uvw.x (- p.uvw.y 0.5)))",
    "(hash-float p.px.x p.px.y count)",
];

/// Rasters that the bodies of [`READING`] read, of sizes of their own.
const READ: &str = "a (generate (vox 5 3 2) (fn [p] (- (* p.uvw.x p.uvw.y 7.0) (* p.uvw.z h)))) \
     b (generate (vox 3 3 3) (fn [p] (+ p.uvw.x h))) \
     i (generate (vox 4 1 3) (fn [p] (+ (* 10 p.px.x) (* count p.px.z)))) \
     m (generate (vox 2 2 1) (fn [p] (= p.px.x p.px.y))) \
     q (generate (rel 1.0) (fn [p] (- p.uv.x p.uv.y)))";

/// Bodies of a delegate that read those rasters (RASTER-42 to RASTER-49, RASTER-54, RASTER-61).
const READING: &[&str] = &[
    // At a texel, inside and outside, by every rule at the edge.
    "(texel a p.px)",
    "(texel i p.px)",
    "(texel m p.px :edge :zero)",
    "(texel a (ivec3 (- (* 3 p.px.x) 7) (- p.px.y 1) (- 1 p.px.z)) :edge :clamp)",
    "(texel a (ivec3 (- (* 3 p.px.x) 7) (- p.px.y 1) (- 1 p.px.z)) :edge :zero)",
    "(texel a (ivec3 (- (* 3 p.px.x) 7) (- p.px.y 1) (- 1 p.px.z)) :edge :wrap)",
    "(texel a (ivec3 (- (* 3 p.px.x) 7) (- p.px.y 1) (- 1 p.px.z)) :edge :mirror)",
    "(texel i (ivec3 (* p.px.x 1000000007) -2147483648 2147483647) :edge :wrap)",
    "(texel i (ivec3 (* p.px.x 1000000007) -2147483648 2147483647) :edge :mirror)",
    // Between the texels, mixed or not, also where no `Int` holds the index.
    "(sample a p.uvw)",
    "(sample a (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h))",
    "(sample a (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h) :edge :zero)",
    "(sample a (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h) :edge :wrap)",
    "(sample a (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h) :edge :mirror)",
    "(sample a (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h) :filter :nearest :edge :mirror)",
    "(sample i (vec3 (* (- p.uvw.x 0.5) 3.0) p.uvw.y -0.1) :filter :nearest :edge :wrap)",
    "(sample m p.uvw :filter :nearest)",
    "(sample a (vec3 (* (- p.uvw.x 0.4) 30000000000000000000.0) p.uvw.y 0.5) :edge :wrap)",
    "(sample a (vec3 (* (- p.uvw.x 0.4) 30000000000000000000.0) 0.5 p.uvw.y) :edge :mirror)",
    "(sample a (vec3 (* (- p.uvw.x 0.4) 30000000000000000000.0) 0.5 p.uvw.y) :edge :clamp)",
    "(sample a (vec3 (* (- p.uvw.x 0.4) 300000000000000000000000000000000000000.0) 0.5 0.5))",
    "(sample q (vec2 (- 1.0 p.uvw.y) p.uvw.x))",
    "(sample q (vec2 p.uvw.x (* 2.0 p.uvw.y)) :edge :wrap)",
    "(texel q (ivec2 p.px.y p.px.x))",
    // Rasters behind names, functions and branches, and what a texel does not read.
    "(let [s a at p.uvw] (+ (sample s at) (texel a p.px)))",
    "(texel (if (< p.px.x 1) a (if even a b)) p.px)",
    // What `:zero` reads is a zero like every other: below 0 times it is -0.0.
    "(* (- p.uvw.x 2.0) (texel a (ivec3 -1 0 0) :edge :zero))",
    "(* (- p.uvw.x 2.0) (sample b (vec3 -7.0) :filter :nearest :edge :zero))",
    "(if (< p.uvw.x 2.0) p.uvw.x (sample a (vec3 (/ p.uvw.x 0.0))))",
    "(let [t (sample a (vec3 (/ p.uvw.x 0.0)))] p.uvw.x)",
    // Values over a whole raster.
    "(- (texel a p.px) (mean a :else 0.0))",
    "(- (texel i p.px) (sum i))",
    "(select (any m) (max-of a :else p.uvw.x) (min-of a :else h))",
    "(- p.uvw.x (sum (if (< p.px.x 1) a b)))",
    "(all m)",
    "(sum (if (< p.px.x 1) i i))",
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
    "(let [r (generate (vox 4 1 1) (fn [p] p.px.x))] (generate (vox 3 1 1) (fn [p] (count r))))",
    // A sum that leaves the finite numbers, which some texels need, and which none does.
    "(let [r (generate (vox 2 1 1) (fn [p] 300000000000000000000000000000000000000.0))] \
     (generate (vox 3 1 1) (fn [p] (if (< p.px.x 1) 1.0 (- p.uvw.x (sum r))))))",
    "(let [r (generate (vox 2 1 1) (fn [p] 300000000000000000000000000000000000000.0))] \
     (generate (vox 3 1 1) (fn [p] (if (< p.uvw.x 2.0) 1.0 (- p.uvw.x (sum r))))))",
    // Records, enums and a `match` in a delegate, and methods whose instance only the call says.
    "(defrecord I (x Int) (y Float)) (defrecord P (a Float) (at I)) \
     (derive Eq I) (derive Eq P) (let [k (P :a 0.3 :at (I :x 2 :y 0.1))] (generate (vox 5 2 1) (fn [p] \
     (let [q (P :a p.uvw.y :at (I :x p.px.x :y p.uvw.x)) r (if (< p.px.x 2) q (with k :a p.uvw.x)) \
     s (if (= r q) k r)] (if (< s.at.x 2) (+ r.a (* s.at.y r.at.y)) r.at.y)))))",
    "(defrecord P (a Float) (b Float)) (generate (vox 5 1 1) (fn [p] \
     (let [q (P :a p.uvw.x :b (/ 1.0 (- p.uvw.x 0.5)))] q.a)))",
    "(defenum E (A Float Int) (B Float) (C)) (let [t (+ (prev t 0) 1) e (if (= (mod t 2) 0) (A 2.0 t) (C))] \
     (generate (vox 5 1 1) (fn [p] (let [f (if (< p.px.x 1) (A p.uvw.x 3) (if (< p.px.x 3) (B 0.7) e))] \
     (match f ((A x n) (* x (float n))) ((B y) (- y p.uvw.x)) ((C) 9.0))))))",
    "(defenum E (A Float) (B)) (generate (vox 5 1 1) (fn [p] (let [f (if (< p.px.x 2) (A p.uvw.x) (B)) \
     g (if (< p.px.x 3) f (A 0.5))] (if (= g f) 1 (if (= g (A 0.5)) 2 3)))))",
    "(defenum E (A Float) (B)) (generate (vox 5 1 1) (fn [p] (match (if (< p.px.x 2) (A p.uvw.x) (B)) \
     ((A x) x) (_ (/ 1.0 (- p.uvw.x 0.1))))))",
    "(defenum E (A) (B)) (defenum F (O E Float) (N)) (generate (vox 5 1 1) (fn [p] \
     (match (O (if (< p.px.x 2) (A) (B)) p.uvw.x) ((O (A) y) y) ((O e y) (- y)) ((N) 0.0))))",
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

/// The programs of [`programs`], those of [`reading`], those whole ones and those of [`lifted`].
pub fn all_programs() -> impl Iterator<Item = String> {
    let whole = WHOLE.iter().map(|text| text.to_string());
    programs().chain(reading()).chain(whole).chain(lifted())
}

/// The bodies that read rasters, each in one `generate`.
pub fn reading() -> impl Iterator<Item = String> {
    READING
        .iter()
        .map(|body| format!("(let [{OUTSIDE} {READ}] (generate (vox 5 4 2) (fn [p] {body})))"))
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
