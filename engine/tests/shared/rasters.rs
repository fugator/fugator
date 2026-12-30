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
    "(+ (ease-in p.uvw.x) (ease-out (* 2.0 p.uvw.y)))",
    "(ease-in-out (- (* 1.5 p.uvw.x) h))",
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
    // The functions of `78-math`, also where some texels have a value and others leave the finite numbers.
    "(- (* (sin (* (- p.uvw.x h) 40.0)) (cos p.uvw.y)) (tan (* (- p.uvw.y h) 700000.0)))",
    "(+ (asin (- p.uvw.x h)) (acos (- h p.uvw.y)) (atan (* 9.0 (- p.uvw.x h))))",
    "(atan2 (- p.uvw.y 0.5) (- p.uvw.x h))",
    "(- (exp (* n p.uvw.x)) (log (* p.uvw.y h)))",
    "(+ (pow p.uvw.x n) (pow (- p.uvw.x h) (float (- p.px.y 1))))",
    "(asin (+ p.uvw.x h))",
    "(if (< p.uvw.x h) 1.0 (log (- p.uvw.x h)))",
    "(exp (* p.uvw.x 100.0))",
    "(pow (- p.uvw.x 0.5) p.uvw.y)",
    "(angle-of (rotate (unit-circle p.uvw.x) (* pi p.uvw.y)))",
    "(let [q (limit-length (- (* p.uvw 2.0) h) p.uvw.x)] (- q.x (* q.y q.z)))",
    "(+ (smoothstep h 0.1 p.uvw.x) (smoothstep h h p.uvw.y) (step p.uvw.x p.uvw.y))",
    "(not= p.uvw.x h)",
    "(noise2 (* 7.0 (vec2 (- p.uvw.x h) p.uvw.y)) :seed count)",
    "(noise3 (* 3.7 (- p.uvw h)) :seed p.px.x)",
    "(fbm (* 3.7 p.uvw) :octaves 3)",
    "(fbm (vec2 p.uvw.x h) :octaves (* 7 p.px.x) :seed (+ count p.px.y))",
    "(let [q (shift-hue (fade (rgb p.uvw.x h 0.2) p.uvw.y) (- p.uvw.x 0.4))] (- q.r (* q.g q.b)))",
    "(luma (gradient-map p.uvw.x (rgb 1.0 h 0.1) (rgba 0.1 p.uvw.y 0.3 h) (rgb p.uvw.y 0.2 0.7)))",
    // Vectors and colours: component by component, a number beside them, and what takes them as one.
    "(let [q (- (* p.uvw 2.0) (vec3 h 0.5 (float count)))] (dot q (max (abs q) (vec3 0.3))))",
    "(let [q (+ (* p.px 65537) p.size count)] (dot q (- p.px 1)))",
    "(length (- p.uvw 0.5))",
    "(let [q (max (vec3 0.25 0.6 -1.0) p.uvw.x)] (- q.y (* q.z h)))",
    "(let [q (clamp (* 2.0 p.uvw) (vec3 h) (vec3 1.0))] (- q.x (* q.y 0.5)))",
    "(distance (vec2 p.uvw.x h) (vec2 p.uvw.y 0.1))",
    "(let [q (normalize (- p.uvw (vec3 -1.0 h 2.0)))] (- q.x (* q.y q.z)))",
    "(let [q (normalize (- p.uvw p.uvw))] p.uvw.x)",
    "(if (< p.uvw.x 2.0) p.uvw.x (length (/ p.uvw 0.0)))",
    "(let [q (cross p.uvw (vec3 h 1.0 -0.5))] (+ q.x (* q.y q.z)))",
    "(let [q (cross (vec3 1.0 h 0.0) (vec3 0.25 0.5 h))] (dot q p.uvw))",
    "(let [q (rgba p.uvw.x h 2.0 p.uvw.y)] (- (+ q.r q.g q.b) q.a))",
    "(let [q (lerp (rgb p.uvw.x h 0.1) (rgba 1.0 p.uvw.y 0.5 h) p.uvw.x)] (+ q.r (* q.g q.a)))",
    "(let [q (if (< p.uvw.x 0.5) (rgb 1.0 h 0.2) (* (rgb h 0.5 1.0) 0.5))] (+ q.g q.a))",
    // What stands before a vector and gives no part of it is computed with it.
    "(length (reset-when (< (/ 1.0 (- p.uvw.x p.uvw.x)) 1.0) p.uvw))",
    "(let [q (* (reset-when (< (/ 1.0 (- p.uvw.x p.uvw.x)) 1.0) p.uvw) 2.0)] q.x)",
    "(let [f (fn [x] (fn [v] v)) g (f (/ 1.0 (- p.uvw.x 0.5))) q (- (g p.uvw))] q.y)",
    "(= (rgb p.uvw.x 1.0 h) (rgba p.uvw.x 1.0 h (if (< p.uvw.y 0.5) 1.0 0.5)))",
    "(let [f (fn [c i] (+ c (* 0.25 (rgb p.uvw.x (float i) h)))) q (fold (rgb h 0.0 0.0) (range 3) f)] \
     (- q.r (* q.g q.a)))",
    // Poses, which are records of vectors, and what a miss computed on its way.
    "(let [q (place (pose :pos p.uvw :rot (turn (- p.uvw h) n) :scale h) (- p.uvw 0.5))] (- q.x (* q.y q.z)))",
    "(let [q (place (pose :rot (turn (- p.uvw p.uvw) n) :scale p.uvw.x) (vec2 h p.uvw.y))] (+ q.x q.y))",
    "(let [q (compose (pose :pos (vec3 h) :rot (turn (vec3 1.0 h p.uvw.y) p.uvw.x)) (pose :pos p.uvw :scale n))] \
     (- (+ q.pos.x q.rot.w) (* q.scale q.pos.z q.rot.y)))",
    "(let [q (invert (pose :pos p.uvw :rot (turn (vec3 0.0 h 1.0) p.uvw.x) :scale (- p.uvw.y 0.5)))] \
     (- q.pos.x (* q.scale q.rot.z)))",
    "(match (project (vec2 p.uvw.x h) (pose :pos (vec3 0.0 0.0 (* 9.0 p.uvw.y)) :rot (turn (vec3 h 1.0 0.0) n))) \
     ((Some q) (+ q.scale (* q.pos.x q.pos.y))) (_ h))",
    "(match (project (vec2 h p.uvw.y) (pose :scale (- p.uvw.x (if even 0.5 p.uvw.x)))) ((Some q) q.pos.y) (_ 2.0))",
    // They as salts, and vectors of random numbers.
    "(hash p.px p.uvw.y)",
    "(hash-float (rgb p.uvw.x h 0.2) (* p.uvw 2.0))",
    "(let [q (random2 p.px.x) w (random3 p.px count)] (- (+ q.x w.z) (* q.y w.x)))",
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

/// Lists that the bodies of [`LOOPS`] go over: their lengths change from tick to tick, one is empty in
/// every second.
const LISTS: &str = "xs (if even [0.5 -2.0 3.25] [1.5]) none (if even [3 1] (list Int))";

/// Bodies of a delegate with loops and lists (GPU-41 to GPU-46, COLL-33, COLL-34).
const LOOPS: &[&str] = &[
    // Loops over a `range`, with a number of steps from the text, from outside and from a texel.
    "(fold 0.0 (range 3) (fn [s i] (+ (* s p.uvw.x) (float i))))",
    "(fold p.px.x (range 4) (fn [s i] (- (* s 65537) i)))",
    "(iterate p.uvw.x 4 (fn [x i] (/ (+ x 1.0) (+ x h))))",
    "(iterate p.px.x count (fn [x i] (+ (* x 3) i)) :max 3)",
    "(iterate p.uvw.y p.px.x (fn [x i] (- 1.0 (* x h))) :max 2)",
    "(iterate-until 1.0 (fn [x i] (* x 1.7)) (fn [x] (> x (* 9.0 p.uvw.x))) :max 6)",
    // One loop in another, and one that takes what another gives.
    "(fold 0 (range 3) (fn [s i] (+ s (fold i (range 2) (fn [t j] (+ (* t p.px.y) j))))))",
    "(fold (fold 0 (range p.px.x :max 4) (fn [s i] (+ s i))) (range 2) (fn [s i] (* s 3)))",
    // Lists of the body: what is computed for each element, what a filter leaves, how many there are.
    "(sum (for-each [i (range 5)] (* p.uvw.x (float i))))",
    "(sum (for-each [i (range 3)] (sum (for-each [j (range 4)] (* i j p.px.x)))))",
    "(sum (filter (range 9) (fn [i] (= (mod i 2) (mod p.px.x 2)))))",
    "(max-of (for-each [i (range 4)] (mod (* i p.px.x) 3)) :else 7)",
    "(min-of (filter (range 4) (fn [i] (< p.px.x i))) :else p.px.y)",
    "(mean (for-each [i (range 7)] (+ p.uvw.x (float i))) :else 0.0)",
    "(any (for-each [i (range 3)] (= i p.px.x)))",
    "(all (for-each [i (range 3)] (< i p.px.x)))",
    // Lists from outside, which are longer in one tick than in another, or empty.
    "(sum (for-each [x (bounded xs 3)] (* x p.uvw.x)))",
    "(fold p.px.x (bounded none 2) (fn [s x] (- (* s 2) x)))",
    "(+ (sum (bounded none 1)) p.px.x)",
    "(max-of (bounded xs 2) :else p.uvw.x)",
    // A value so far with more than one number, and one that a texel does not read.
    "(let [q (fold p.uvw (range 3) (fn [v i] (vec3 v.y v.z (+ v.x h))))] (- q.x q.y))",
    "(let [q (iterate p 3 (fn [v i] (if (= i p.px.x) v p)))] q.uvw.z)",
    "(let [s (fold 1.0 (range 3) (fn [s i] (/ s 0.0)))] p.uvw.x)",
    // Loops that leave the finite numbers, in a branch that no texel takes, in some rounds of some
    // texels, and in an element.
    "(if (< p.uvw.x 2.0) p.uvw.x (fold 1.0 (range 3) (fn [s i] (/ s 0.0))))",
    "(fold 1.0 (range 3) (fn [s i] (/ s (float (- 2 (* i p.px.x))))))",
    "(sum (for-each [i (range 3)] (* p.uvw.x 200000000000000000000000000000000000000.0)))",
    // The functions in the rounds of a loop, and one whose number leaves the finite ones in a later round.
    "(fold p.uvw.x (range 3) (fn [s i] (sin (+ (* s 3.0) (noise2 (vec2 s (float i)) :seed i)))))",
    "(fold 0.5 (range p.px.x :max 3) (fn [s i] (log (+ s p.uvw.y))))",
    // The texels around one, as where a picture is blurred.
    "(fold 0.0 (range 3) (fn [s i] (+ s (* 0.25 (texel a (ivec3 (+ p.px.x (- i 1)) p.px.y 0))))))",
    "(sum (for-each [i (range 5)] (sample a (vec3 (* h (float i)) p.uvw.y 0.5))))",
    // A loop that counts the elements it comes to, beside its value.
    "(fold p.px.x (bounded (filter (range 6) (fn [i] (< p.px.x i))) 2) (fn [s i] (+ (* s 3) i)))",
    // One element of a list, also behind its ends, and whether a list has one.
    "(+ (or-else (at (bounded xs 3) p.px.x) 9.0) (or-else (at (bounded xs 3) (- p.px.y 4) :edge :wrap) 7.0))",
    "(or-else (at (bounded none 2) (- (* p.px.x 2) 1) :edge :clamp) p.px.y)",
    "(or-else (at (range count :max 3) p.px.x) -1)",
    "(is-none (at (bounded none 1) (- p.px.x 1)))",
    "(if (contains? (bounded xs 2) (- (* p.uvw.x 3.5) 1.0)) h p.uvw.y)",
    "(contains? (for-each [i (range 3)] (* i p.px.x)) p.px.y)",
    "(+ (or-else (at (range 4) (- p.px.x 2) :edge :wrap) 7) p.px.y)",
    // The text of a keyword, with which no kernel computes.
    "(hash :a p.px.x)",
    "(hash (if (< p.px.x 2) :a :b) count)",
];

/// Functions that stand outside a delegate, each with what it is bound to. Nothing fixes the types of
/// one that is not called, so a program holds those that its body names.
const FUNCTIONS: &[(&str, &str)] = &[
    ("half", "(fn [x] (* x h))"),
    ("over", "(fn [x] (fn [y] (- (* x n) y)))"),
];

/// Programs in which more than the body of the delegate matters.
const WHOLE: &[&str] = &[
    // What the rounds compute counts, though nobody reads a part of what they give (IF-02).
    "(defenum E (A Float) (B)) (generate (vox 3 1 1) (fn [p] \
     (match (iterate (A 1.0) 2 (fn [e i] (A (/ p.uvw.x 0.0)))) (_ 0.5))))",
    "(defenum E (A Float) (B)) (generate (vox 3 1 1) (fn [p] \
     (match (iterate-until (A 1.0) (fn [e i] (A (/ 1.0 (float (- p.px.x i))))) (fn [e] true) :max 4) (_ 0.5))))",
    "(defop le [(e Vec2)] -> Float 1.0) (generate (vox 3 1 1) (fn [p] \
     (le (iterate (vec2 1.0) 2 (fn [e i] (vec2 (/ p.uvw.x 0.0) 1.0))))))",
    "(defrecord S (a Float) (b Int)) (defop le [(s S)] -> Float 1.0) (generate (vox 3 1 1) (fn [p] \
     (le (fold (S :a p.uvw.x :b 0) (range 3) (fn [s i] (with s :a (/ s.a (float (- 1 (* i p.px.x))))))))))",
    "(defrecord S (a Float) (b Int)) (defop le [(s S)] -> Float 1.0) (generate (vox 3 1 1) (fn [p] \
     (if (< p.uvw.x 2.0) 1.0 (le (iterate (S :a p.uvw.x :b 0) 2 (fn [s i] (with s :a (/ s.a 0.0))))))))",
    // The branch and the `every-when` around it, whose context `(entered?)` reads.
    "(let [t (+ (prev t 0) 1)] (if (= t 2) (generate (vox 1 1 1) (fn [p] 7)) \
     (generate (vox 1 1 1) (fn [p] (if (entered?) 1 0)))))",
    "(let [t (+ (prev t 0) 1)] (every-when (= (mod t 2) 0) \
     (generate (vox 1 1 1) (fn [p] (if (entered?) t 0)))))",
    // A cell that holds no number: its start value is computed in the first tick only.
    "(let [k :a t (+ (prev t 0) 1) z (if (< t 2) 1.0 0.0) f (fn [x y] y)] (generate (vox 1 1 1) \
     (fn [p] (f (prev k (reset-when (< (/ p.uvw.x z) 1.0) :c)) 1.0))))",
    "(defrecord P (a Float) (at Vec2)) (let [t (+ (prev t 0) 1) q (P :a 0.3 :at (vec2 (float t) 1.0))] \
     (generate (vox 3 1 1) (fn [p] (+ (* (prev q.a 2.0) p.uvw.x) (prev q.at.x 0.5)))))",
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
    // A loop over an enum: only a texel that takes the case needs what stands in its payload.
    "(defenum E (A Float) (B)) (generate (vox 5 1 1) (fn [p] (match (iterate (B) 3 (fn [e i] \
     (if (< p.px.x 1) (B) (A (/ 1.0 (float p.px.x)))))) ((A x) x) ((B) 0.5))))",
    "(defenum E (A Float) (B)) (generate (vox 5 1 1) (fn [p] (match (fold \
     (if (< p.px.x 1) (B) (A (/ 1.0 (float p.px.x)))) (range 2) (fn [e i] \
     (match e ((A x) (if (= p.px.x 1) (B) (A (/ 1.0 (- x 1.0))))) ((B) (B))))) ((A x) x) ((B) 0.5))))",
    "(defenum E (A Float) (B)) (let [t (+ (prev t 0) 1)] (generate (vox 5 1 1) (fn [p] \
     (+ (xfade (if (< p.px.x t) (A p.uvw.x) (B)) ((B) 0.25) ((A x) (- 0.5 x))) (lerp p.uvw.x 1.0 0.3)))))",
    "(defenum E (A Float) (B)) (generate (vox 5 1 1) (fn [p] (match (if (< p.px.x 2) (A p.uvw.x) (B)) \
     ((A x) x) (_ (/ 1.0 (- p.uvw.x 0.1))))))",
    "(defenum E (A) (B)) (defenum F (O E Float) (N)) (generate (vox 5 1 1) (fn [p] \
     (match (O (if (< p.px.x 2) (A) (B)) p.uvw.x) ((O (A) y) y) ((O e y) (- y)) ((N) 0.0))))",
    // An `is` over a value of any case, of one alone, from outside with another case from tick to tick, of another
    // raster, and as the value so far.
    "(defenum E (A Float) (B) (C)) (generate (vox 5 1 1) (fn [p] (let [e (if (< p.px.x 2) (A p.uvw.x) (B))] \
     (+ (if (is e A) 1 0) (if (is e B) 10 0) (if (is e C) 100 0)))))",
    "(defenum E (A Float) (B)) (generate (vox 5 1 1) (fn [p] (let [e (A p.uvw.x)] \
     (+ (if (is e A) 1 0) (if (is e B) 10 0) (if (is (Some e) Some) 100 0)))))",
    "(defenum E (A Float) (B)) (let [t (+ (prev t 0) 1) e (if (= (mod t 2) 0) (A 2.0) (B))] \
     (generate (vox 5 1 1) (fn [p] (if (is e A) p.uvw.x 9.0))))",
    "(defenum E (A) (B)) (let [r (generate (vox 5 1 1) (fn [p] (if (< p.px.x 2) (A) (B))))] \
     (generate (vox 5 1 1) (fn [p] (is (texel r p.px) B))))",
    "(defenum E (A Float) (B)) (generate (vox 5 1 1) (fn [p] (match (fold (B) (range 4) (fn [e i] \
     (if (and (is e B) (= i p.px.x)) (A 0.5) (B)))) ((A x) x) ((B) p.uvw.x))))",
    // Records and enums as the value so far, whose cases come up in different rounds.
    "(defrecord S (a Float) (b Int)) (generate (vox 5 2 1) (fn [p] (let [s (fold (S :a p.uvw.x :b 0) \
     (range 3) (fn [s i] (with s :b (+ s.b p.px.x) :a (* s.a 0.7))))] (+ s.a (float s.b)))))",
    "(defenum E (N) (A Float) (B Int Float)) (generate (vox 5 2 1) (fn [p] \
     (match (iterate (A p.uvw.x) 4 (fn [e i] (if (= (+ i p.px.y) p.px.x) (B i 3.3) e))) \
     ((N) 0.1) ((A x) x) ((B n y) (+ (float n) y)))))",
    "(defenum E (N) (A Float) (B Int Float)) (generate (vox 5 2 1) (fn [p] \
     (match (fold (N) (range 5) (fn [e i] (match e ((N) (if (< i p.px.x) (N) (A p.uvw.x))) \
     ((A x) (B i x)) ((B n y) (A (+ y (float n))))))) ((N) 0.1) ((A x) x) ((B n y) (- y)))))",
    // An enum and a list from outside, whose case and whose elements change from tick to tick.
    "(defenum E (N) (A Float) (B Int (List Int))) (let [t (+ (prev t 0) 1) m (mod t 3) \
     e (if (= m 0) (N) (if (= m 1) (A 0.3) (B t [t 5])))] (generate (vox 3 1 1) (fn [p] \
     (match e ((N) p.uvw.x) ((A x) (* x p.uvw.x)) ((B n xs) (float (+ n (sum (bounded xs 3)))))))))",
    // An `Option`: from outside with another case from tick to tick, made of each texel, in another one and in a
    // record, compared, and as the value so far.
    "(let [t (+ (prev t 0) 1) o (if (= (mod t 2) 0) (Some (float t)) (None))] (generate (vox 5 1 1) (fn [p] \
     (+ (or-else o p.uvw.x) (or-else (if (< p.px.x 2) (Some p.uvw.x) o) 0.3)))))",
    "(let [t (+ (prev t 0) 1) m (mod t 3) o (if (= m 0) (None) (if (= m 1) (Some (None)) (Some (Some 0.7))))] \
     (generate (vox 5 1 1) (fn [p] (let [q (or-else o (Some p.uvw.x))] \
     (match (if (< p.px.x 3) o (Some q)) ((Some (Some x)) (- x p.uvw.x)) ((Some (None)) 2.0) ((None) 3.0))))))",
    "(generate (vox 5 1 1) (fn [p] (let [a (if (< p.px.x 2) (None) (Some p.px.x)) \
     b (if (< p.px.x 3) (None) (Some 4))] (if (= a b) 1.0 (/ 1.0 (float (+ 1 (or-else a (or-else b 0)))))))))",
    "(defrecord S (o (Option Float)) (n Int)) (generate (vox 5 2 1) (fn [p] (let [s (fold (S :o (None) :n 0) \
     (range 3) (fn [s i] (if (< i p.px.x) (with s :o (Some (+ (or-else s.o p.uvw.y) p.uvw.x))) (with s :n i))))] \
     (+ (or-else s.o -1.0) (float s.n)))))",
    "(generate (vox 5 1 1) (fn [p] (match (iterate (None) 3 (fn [o i] (if (< p.px.x 1) (None) \
     (Some (/ 1.0 (float p.px.x)))))) ((Some x) x) ((None) 0.5))))",
    "(let [t (+ (prev t 0) 1) os (if (= (mod t 2) 0) [(Some 0.5) (None) (Some 0.25)] [(None)])] \
     (generate (vox 5 1 1) (fn [p] (fold p.uvw.x (bounded os 3) \
     (fn [a o] (* 0.7 (+ a (or-else o (float p.px.x)))))))))",
    "(defrecord S (a Float) (b Int)) (let [t (+ (prev t 0) 1) \
     xs (if (= (mod t 2) 0) [(S :a 0.3 :b t) (S :a 0.5 :b 2)] (list S))] (generate (vox 3 1 1) \
     (fn [p] (fold p.uvw.x (bounded xs 2) (fn [s x] (+ (* x.a s) (float x.b)))))))",
    // How many elements a list has, also one that nobody reads and that leaves the finite numbers.
    "(generate (vox 5 1 1) (fn [p] (count (filter (range 6) (fn [i] (< i p.px.x))))))",
    "(generate (vox 5 1 1) (fn [p] (count (for-each [i (range 3)] (/ 1.0 (- p.uvw.x 0.5))))))",
    "(let [t (+ (prev t 0) 1) xs (if (= (mod t 2) 0) [3 1] (list Int))] (generate (vox 3 1 1) \
     (fn [p] (+ (count (bounded xs 4)) p.px.x))))",
    // Times, with which no kernel computes, as all texels share them (GPU-11).
    "(generate (vox 3 1 1) (fn [p] (if (= now now) p.px.x 2)))",
    "(generate (vox 3 1 1) (fn [p] (+ (* p.uvw.x (seconds now)) (seconds (+ now tick-dt)))))",
    "(defop f [(x Int)] -> Int (if (= now now) x 1)) (f (generate (vox 2 1 1) (fn [p] p.px.x)))",
    // A loop whose value so far begins as an operator over a vector that a texel reads, and goes on as another.
    "(let [r (generate (vox 3 1 1) (fn [p] (vec2 p.uvw.x 2.0)))] (generate (vox 3 1 1) (fn [p] \
     (let [v (iterate (- (texel r p.px)) 2 (fn [a i] (vec2 0.5 p.uvw.x)))] (- v.x v.y)))))",
    "(let [r (generate (vox 3 1 1) (fn [p] (vec2 p.uvw.x 2.0)))] (generate (vox 3 1 1) (fn [p] \
     (let [v (fold (* (texel r p.px) 0.3) (range 2) (fn [a i] (vec2 0.5 p.uvw.x)))] (- v.x v.y)))))",
    // A raster or a time as the value so far: one of those that a texel can have by then. The value that
    // a round computes takes part in the next one, also where it was not there at the start.
    "(let [r (generate (vox 3 1 1) (fn [p] p.uvw.x)) s (generate (vox 2 2 1) (fn [p] 2.0)) \
     u (generate (vox 1 1 1) (fn [p] 5.0))] (generate (vox 3 1 1) (fn [p] (texel (iterate r p.px.x \
     (fn [a i] (if (= i 0) s (if (= i 1) u r))) :max 3) p.px))))",
    "(defrecord E (r (Volume Float)) (x Float)) (let [r (generate (vox 3 1 1) (fn [p] p.uvw.x)) \
     s (generate (vox 3 1 1) (fn [p] 2.0)) e (E :r r :x 1.0)] (generate (vox 3 1 1) (fn [p] \
     (let [q (iterate e 3 (fn [a i] (if (= i p.px.x) (E :r s :x (+ a.x (texel a.r p.px))) a)))] \
     (+ q.x (texel q.r p.px))))))",
    "(generate (vox 3 1 1) (fn [p] (* p.uvw.x (seconds (iterate (seconds 0.05) p.px.x \
     (fn [a i] (+ a (seconds 0.1))) :max 3)))))",
    "(defrecord E (d Duration) (x Float)) (let [a (E :d (seconds 0.05) :x 1.0)] (generate (vox 3 1 1) \
     (fn [p] (let [e (iterate a 2 (fn [e i] (if (= i p.px.x) (with e :d (seconds 0.1)) e)))] \
     (if (= e.d a.d) e.x p.uvw.x)))))",
    // Twice the same one of eight gives one of eight.
    "(let [d (seconds 0.1)] (generate (vox 3 1 1) (fn [p] (seconds (iterate \
     (if (= p.px.x 1) (seconds 0.25) d) p.px.x (fn [a i] (+ a a)) :max 3)))))",
    // The raster of the tick before, and a field of one, that a round reads: the loop is written more than
    // once, and each time it is the same one.
    "(let [t (+ (prev t 0) 1) r (generate (vox 3 1 1) (fn [p] 100.0)) \
     s (generate (vox 3 1 1) (fn [p] (float t)))] (generate (vox 3 1 1) (fn [p] \
     (texel (iterate r 40 (fn [a i] (if (< i p.px.x) (prev s r) a))) p.px))))",
    "(defrecord E (v (Volume Vec2)) (x Float)) (let [t (+ (prev t 0) 1) \
     r (generate (vox 3 1 1) (fn [p] 100.0)) \
     e (E :v (generate (vox 3 1 1) (fn [p] (vec2 (float t) p.uvw.x))) :x 1.0)] \
     (generate (vox 3 1 1) (fn [p] (texel (iterate r 1 (fn [a i] (prev e.v.y r))) p.px))))",
    "(let [r (generate (vox 3 1 1) (fn [p] (vec2 1.0 p.uvw.x))) s (generate (vox 3 1 1) (fn [p] \
     (vec2 3.0 7.0)))] (generate (vox 3 1 1) (fn [p] \
     (texel (iterate r.x 1 (fn [a i] (let [q s] q.y))) p.px))))",
    // What the rounds compute is not finite, and only one raster or one time is there to choose.
    "(let [r (generate (vox 3 1 1) (fn [p] p.uvw.x))] (generate (vox 3 1 1) (fn [p] (texel (iterate r 2 \
     (fn [a i] (if (< (/ 1.0 (- p.uvw.x p.uvw.x)) 1.0) r a))) p.px))))",
    "(generate (vox 3 1 1) (fn [p] (seconds (iterate (seconds 0.1) 2 \
     (fn [a i] (if (< (/ 1.0 (- p.uvw.x p.uvw.x)) 1.0) a a))))))",
    "(defrecord E (r (Volume Float)) (x Float)) (let [r (generate (vox 3 1 1) (fn [p] p.uvw.x)) \
     e (E :r r :x 1.0)] (generate (vox 3 1 1) (fn [p] (let [q (iterate e 2 \
     (fn [a i] (with a :x (/ 1.0 (- p.uvw.x p.uvw.x)))))] (texel q.r p.px)))))",
    // An operator that takes a whole raster, and a component of one behind a field of a record.
    "(defop first-of [(r (Volume Float)) (q IVec3)] -> Float (texel r q)) \
     (let [r (generate (vox 3 1 1) (fn [p] p.uvw.x))] (generate (vox 3 1 1) (fn [p] \
     (* 2.0 (first-of r p.px)))))",
    "(defrecord E (v (Volume Vec2)) (x Float)) (let [r (generate (vox 3 1 1) (fn [p] \
     (vec2 1.0 p.uvw.x))) s (generate (vox 3 1 1) (fn [p] (vec2 1.0 7.0))) e (E :v r :x 1.0) \
     f (E :v s :x 2.0)] (generate (vox 3 1 1) (fn [p] (let [q (if (= p.px.x 1) e f)] \
     (+ q.x (texel q.v.y p.px))))))",
    // Lists from outside whose elements hold what no kernel computes with, or lists and rasters.
    "(defrecord E (s String) (d Duration) (x Float)) (let [t (+ (prev t 0) 1) \
     xs (if (= (mod t 2) 0) [(E :s \"a\" :d (seconds 0.1) :x (float t))] (list E))] (generate (vox 3 1 1) \
     (fn [p] (sum (for-each [e (bounded xs 2)] (* e.x p.uvw.x))))))",
    "(let [t (+ (prev t 0) 1) xs (if (= (mod t 2) 0) [[1 2] [3] [t 5 6]] [[7]])] \
     (generate (vox 3 1 1) (fn [p] (sum (for-each [x (bounded xs 3)] \
     (* (count (bounded x 3)) (+ p.px.x (sum (bounded x 3)))))))))",
    "(let [t (+ (prev t 0) 1) r (generate (vox 3 1 1) (fn [p] p.uvw.x)) \
     s (generate (vox 2 1 1) (fn [p] (float t))) xs (if (= (mod t 2) 0) [r s r] [s])] \
     (generate (vox 3 1 1) (fn [p] (fold 0.0 (bounded xs 3) (fn [a x] (+ (* 0.5 a) (texel x p.px)))))))",
    // What is added up is a vector.
    "(let [xs [(vec2 0.5 2.0) (vec2 -1.0 0.25) (vec2 3.0 0.1)]] (generate (vox 3 1 1) (fn [p] \
     (let [v (sum (for-each [x xs] (* x p.uvw.x))) w (mean (bounded xs 2) :else (vec2 1.0 1.0))] \
     (- (* v.x w.y) (* v.y w.x))))))",
    "(let [xs [(ivec2 5 2) (ivec2 -1 3)]] (generate (vox 3 1 1) (fn [p] \
     (let [v (sum (for-each [x xs] (* x (ivec2 p.px.x 2))))] (- (* 3 v.x) v.y)))))",
    // A list goes beside one with gaps from its own beginning, each round at the next one of it.
    "(let [xs [1 2 3 4]] (generate (vox 5 1 1) (fn [p] (sum (for-each \
     [x (bounded (filter xs (fn [x] (< p.px.x x))) 4) y xs :index i] (+ (* 10 x) (* i y)))))))",
    "(let [xs [1 2 3 4] ys [0.5 0.25]] (generate (vox 5 1 1) (fn [p] (sum (bounded (for-each \
     [y ys x (bounded (filter xs (fn [x] (< p.px.x (* x x)))) 4)] (- (* y (float x)) p.uvw.x)) 4)))))",
    "(let [xs [1 2 3 4] ys [5 7]] (generate (vox 5 1 1) (fn [p] (sum (for-each \
     [x (bounded (filter xs (fn [x] (< p.px.x x))) 4) y ys :wrap true] (- (* x y) p.px.x))))))",
    // Whoever goes beside it computes all its elements, and one of them is not finite.
    "(let [xs [1.0 2.0 3.0]] (generate (vox 3 1 1) (fn [p] (sum (for-each \
     [x (bounded (filter xs (fn [x] (< x 1.5))) 3) y (for-each [x xs] (/ 1.0 (- x p.uvw.x)))] (* x y))))))",
    "(let [xs [1.0 2.0 3.0]] (generate (vox 3 1 1) (fn [p] (sum (for-each \
     [x (bounded (filter xs (fn [x] (< x 1.5))) 3) y (for-each [x xs] (/ 1.0 (- x 3.0)))] (* x y))))))",
    // Two of them, of which each begins again at its own end.
    "(let [xs [1 2 3 4] ys [5 7] zs [100 200 300]] (generate (vox 3 1 1) (fn [p] (sum (for-each \
     [x (bounded (filter xs (fn [x] (< p.px.x x))) 4) y ys z zs :wrap true] (+ (* x y) z))))))",
    // Rasters in cells, in lists and as the value so far outside a delegate; a `readback` (GPU-51).
    "(let [start (generate (vox 3 2 1) (fn [p] p.px.y)) img (generate (vox 3 2 1) (fn [p] \
     (+ (* 3 (texel (prev img start) p.px)) p.px.x)))] img)",
    "(let [t (+ (prev t 0) 1) r (generate (vox 3 1 1) (fn [p] (* t p.px.x)))] (- r (prev r (* r 2))))",
    "(let [r (generate (vox 3 1 1) (fn [p] p.uvw.x)) s (generate (vox 3 1 1) (fn [p] 0.3))] \
     (fold r [s r s] (fn [a b] (- (* a 2.0) b))))",
    "(let [r (generate (vox 9 1 1) (fn [p] (if (= p.px.x 4) 1.0 0.0)))] (iterate r 3 (fn [r i] \
     (generate (vox 9 1 1) (fn [p] (* 0.5 (+ (texel r p.px) (texel r (ivec3 (- p.px.x 1) 0 0)))))))))",
    "(let [t (+ (prev t 0) 1) r (generate (vox 3 1 1) (fn [p] (+ p.px.x t))) s (readback (sum r) 0)] \
     (generate (vox 2 1 1) (fn [p] (+ p.px.x s))))",
    // The elements of a `for-each`, with sizes and state of their own.
    "(for-each [w [1 5 2]] (generate (vox w 1 1) (fn [p] (+ (* 10 w) p.px.x))))",
    "(let [t (+ (prev t 0) 1)] (for-each [w (if (< t 3) [1 2] [5 2 1]) :key w] (let [c (+ (prev c 0) 1)] \
     (generate (vox 2 1 1) (fn [p] (+ (prev c (* w 100)) p.px.x))))))",
    // Rasters that are lifted for each element, of sizes of their own.
    "(for-each [w [1 5 2]] (+ w (generate (vox w 1 1) (fn [p] p.px.x))))",
    // The functions of `78-math` over whole rasters, and grain over a picture.
    "(let [r (generate (vox 5 2 1) (fn [p] p.uvw.x))] (- (sin (* r 9.0)) (pow r (atan2 r 0.3))))",
    "(let [c (generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.4))) t (+ (prev t 0) 1)] \
     (paper-grain (shift-hue c 0.3) (/ (float t) 4.0) :scale (* 5.0 (float t))))",
    "(paper-grain (gradient-map (generate (rel 2.0) (fn [p] p.uv.x)) (rgb 1.0 0.3 0.1) (rgb 0.0 0.2 0.7)) 0.6)",
    "(defop near [(x Float) (y Float)] -> Float (if (< x y) x (- y x))) (for-each [w [1 5 2]] \
     (near 0.3 (generate (vox w 1 1) (fn [p] p.uvw.x))))",
    "(let [t (+ (prev t 0) 1) r (generate (vox 3 1 1) (fn [p] p.px.x))] (for-each [w [1 5 2]] \
     (select (< r w) (* r t) w)))",
    // A picture that a folder writes and nobody else reads (FILE-88).
    "(Folder out :folder \"out/\") (let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (* p.uv.x (float t))))] \
     (send (WriteImage \"a.png\" r) -> out))",
];

/// What the bodies of [`HEARD`] read: ports of an island that sends in every tick, from its fifth one on
/// and in every third; a Control and a trigger.
const PORTS: &str =
    "(defisland i :tick 60 :out [(o Float :init 0.5) (late Int :init 2) (e (Events Int))]
  (let [u (+ (prev u 0) 1) a (if (< 4 u) (do (send u -> late) 1) 0)
        b (if (= (mod u 3) 0) (do (send u -> e) 1) 0)]
    (send (/ 1.0 (float u)) -> o)))
(Control c :default 0.5)
(Trigger go)
";

/// The script of such a program ([`fugator::Recording::of_block`]).
const SCRIPT: &str = "
;; @ 2 go
;; @ 3 c 0.25
;; @ 5 go
;; @ 9 go
;; @ 9 c 0.75";

/// Bodies of a delegate that read random numbers and what comes from outside the island (RAND-04,
/// PORT-04, PORT-05, SRC-20), each with its definitions; and calls that are lifted and read it.
const HEARD: &[(&str, &str)] = &[
    ("", "(random p.px.x)"),
    ("", "(random p.px.x p.uvw.y (< p.px.y 1) :word)"),
    (
        "",
        "(let [a (random p.px.x) b (random p.px.x 1)] (if (< a b) a (- b)))",
    ),
    ("", "(let [k (hash p.px.x p.px.y)] (* p.uvw.x (random k)))"),
    (
        "(defenum E (A) (B))",
        "(random p.px.x (if (< p.px.y 1) (A) (B)))",
    ),
    (
        "(defop wide [(k Int)] -> Float (- (random k) (* 2.0 (random k 1))))",
        "(+ (wide p.px.x) (* 2.0 (wide p.px.y)))",
    ),
    (
        "(defop one [(k Int)] -> Float (random k)) (defop two [(k Int)] -> Float (+ (one k) (one 1)))",
        "(if (< (two p.px.x) 1.0) (two p.px.y) (one p.px.x))",
    ),
    ("", "(random p.px.x (port i late) (control c) (fired? go))"),
    ("", "(port i o)"),
    ("", "(+ (port i late) p.px.x)"),
    ("", "(let [x (port i late :init (+ 1 2))] (* x p.px.x))"),
    ("", "(* (- p.uvw.x (control c)) (port i o :init 0.125))"),
    ("", "(if (fired? go) p.px.x 0)"),
    ("", "(+ (count (port i e)) p.px.x)"),
    ("", "(count (if (< p.px.x 1) (port i e) (port i e)))"),
    ("", "(let [s (fn [k] (+ k (port i late)))] (s (s p.px.x)))"),
    // Start values that no texel reads, or none once a message has come.
    (
        "",
        "(if (< p.px.x 9) p.px.x (port i late :init (- p.px.x)))",
    ),
    (
        "",
        "(if (= (port i late) 2) p.px.x (port i late :init p.px.x))",
    ),
    (
        "(defop low [(k Int)] -> Int (if (< k 3) (port i late) 4))",
        "(+ p.px.x (port i late :init (low (port i late))))",
    ),
    (
        "",
        "(* p.uvw.x (if (< p.px.x 1) (port i o) (port i o :init (/ 1.0 (control c)))))",
    ),
];

/// Programs that lift an operator which reads the same.
const HEARD_LIFTED: &[&str] = &[
    "(defop heard [(x Float)] -> Float (+ (* x (port i o)) (control c)))
     (heard (generate (vox 3 2 1) (fn [p] p.uvw.x)))",
    "(defop heard [(n Int)] -> Int (if (fired? go) (- n) (+ n (port i late :init 3))))
     (heard (generate (vox 3 2 1) (fn [p] p.px.x)))",
    "(defop wide [(k Int)] -> Float (random k (port i late)))
     (let [r (generate (vox 3 2 1) (fn [p] p.px.x)) a (wide r) b (wide r)] (- a b))",
];

/// Programs whose Controls give no numbers, also one that has no value before its script sets it.
const OF_CONTROLS: &[&str] = &[
    "(Control w :default :red) (Control v)
     (generate (vox 3 2 1) (fn [p] (if (= (control w) (control v :init :green)) p.uvw.x (hash-float (control w) :blue))))
;; @ 4 w :blue
;; @ 5 v :blue",
    "(defenum E (A) (B Float Int)) (Control w :default (A)) (Control v)
     (generate (vox 3 2 1) (fn [p] (+ (match (control w) ((A) p.uvw.x) ((B x n) x))
       (match (control v :init (B 0.5 2)) ((A) p.uvw.x) ((B x n) (* x (float n)))))))
;; @ 4 w (B 0.75 1)
;; @ 5 v (A)",
    "(defrecord R (x Float) (n Int)) (Control w)
     (generate (vox 3 2 1) (fn [p] (let [r (control w :init (R :x 0.5 :n 2))] (+ r.x (* p.uvw.x (float r.n))))))
;; @ 4 w (R :x 0.75 :n 1)",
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
    // The curves over 0 to 1.
    "(ease-in a)",
    "(ease-out (- a))",
    "(ease-in-out b)",
];

/// Two more definitions, which only rasters are passed to.
const LIFTED_DEFOPS: &str =
    "(defop guarded [(x Float) (y Float)] -> Float (if (= y 0.0) x (/ x y)))
(defop near [(x Float) (n Int) (up Bool)] -> Float
  (let [y (scaled (twice x) :k 0.7)] (if up (if (< n 2) y (- x)) (first x y))))
";

/// Types for texels that are no numbers (RASTER-08), and operators over them.
const OTHER_DEFOPS: &str = "(defenum K (Ka) (Kb) (Kc)) (defrecord P (pos Vec2) (n Int))
(defrecord Q (p P) (on Bool) (k K)) (defrecord S (c Color) (n Int) (v Vec2))
(defop shift [(v Vec2) (x Float)] -> Vec2 (vec2 (+ v.x x) (* v.y x)))
(defop len [(v Vec2)] -> Float (+ (* v.x v.x) (* v.y v.y)))
(defop kind [(e K)] -> Float (match e ((Ka) 0.5) ((Kb) 1.5) ((Kc) -2.0)))
(defop moved [(p P) (d Float)] -> P (with p :pos (vec2 (+ p.pos.x d) p.pos.y)))
(defop only [(c Color) (x Float)] -> Color c)
";

/// Rasters of numbers and of those types, as in [`RASTERS`].
const OTHERS: &[(&str, &str)] = &[
    ("f", "(- (* p.uvw.x h) p.uvw.y)"),
    ("i", "(- (+ p.px.x (* 3 p.px.y)) count)"),
    ("m", "(< p.uvw.x (/ h 4.0))"),
    ("v", "(vec2 (* p.uvw.x h) p.uvw.y)"),
    ("w", "(vec2 p.uvw.y (- h p.uvw.x))"),
    ("r", "(P :pos (vec2 p.uvw.x h) :n p.px.x)"),
    (
        "q",
        "(Q :p (P :pos (vec2 p.uvw.x h) :n p.px.x) :on (< p.px.x 1) :k (if (< p.px.x count) (Ka) (Kb)))",
    ),
    (
        "e",
        "(if (< p.px.x 1) (Ka) (if (< p.px.x count) (Kb) (Kc)))",
    ),
    ("c", "(rgba p.uvw.x h 0.7 p.uvw.y)"),
    ("g", "(rgb 40000.0 p.uvw.x h)"),
    (
        "s",
        "(S :c (rgba p.uvw.x 0.3 h 0.9) :n p.px.y :v (vec2 0.1 p.uvw.x))",
    ),
    (
        "o",
        "(pose :pos p.uvw :rot (turn (vec3 h 1.0 p.uvw.x) p.uvw.y) :scale (- p.uvw.x h))",
    ),
];

/// Expressions over those rasters: they compute texel by texel, or over all texels of one.
const LIFTED_OTHERS: &[&str] = &[
    "(+ v w)",
    "(* 2.0 v w)",
    "(- v)",
    "(= e (Ka))",
    "(= q.k e)",
    // From the last texel to the new one, where that is another one, such as a zero with another sign; a vector
    // stays as it was only where all of it does (STATE-27).
    "(smooth f 0.05)",
    "(smooth (* f (if even 0.0 -0.0)) 0.1)",
    "(smooth (if even f (select m f 0.5)) (seconds (+ tick-dt tick-dt)))",
    "(reset-when (= (mod count 4) 0) (smooth f h))",
    "(smooth v 0.05)",
    "(smooth (* -0.0 v) 0.05)",
    "(smooth (select m v (* v (if even 0.0 -0.0))) 0.05)",
    // Poses in every texel, and one from outside (LIB-59).
    "(place o v)",
    "(place (pose :scale h) (vec3 v.x v.y f))",
    "(compose o (pose :pos (vec3 h n 1.0) :rot (turn (vec3 0.0 1.0 h) n)))",
    "(invert o)",
    "(turn (vec3 v.x v.y 1.0) f)",
    "(pose :rot o.rot :scale f)",
    // What a field path reads of each texel (RASTER-81).
    "v.y",
    "q.p.pos.x",
    "(+ r.pos.x (float r.n))",
    "(select q.on v.x w.y)",
    "(select m v w)",
    "(select m r (P :pos (vec2 0.0 h) :n 7))",
    "(select m e (Kb))",
    // Values that are put together.
    "(vec2 f 1.0)",
    "(vec3 v f)",
    "(ivec2 i 2)",
    "(shift v f)",
    "(shift v 0.5)",
    "(len (vec2 f f))",
    "(kind e)",
    "(moved r f)",
    "(moved r 0.5)",
    "(moved (P :pos (vec2 1.0 2.0) :n 1) f)",
    // Random numbers for each texel (RAND-02).
    "(random i)",
    "(random i count :seed 3)",
    "(random q.k i)",
    "(hash e i)",
    // Over all texels.
    "(sum v)",
    "(sum r.pos)",
    "(sum r.n)",
    // Colours, which a raster holds with fewer digits than a body (RASTER-50).
    "(* c 0.3)",
    "c.g",
    "(rgb f h f)",
    "(lerp c (fill (size-of f) (rgb h 0.1 1.0)) f)",
    "(select m c (rgb 0.1 h 0.3))",
    "(sum c)",
    "(* (sum c) 0.3)",
    "(random2 i)",
    "(random3 v c)",
    "(hash c v)",
    "(dot v w)",
    "(+ c (* 0.1 s.c) (* 0.3 s.c))",
    "(* 0.1 (* 0.1 (* 0.1 c)))",
    "s.c.b",
    "(* 3.0 s.c.r)",
    "(select m s (S :c (rgb 0.1 h 0.2) :n count :v (vec2 0.1 h)))",
    "(lerp c s.c f)",
    "(let [z (prev z c)] (+ (* z 0.3) c))",
    // Beyond what it holds of one.
    "(+ g g)",
    "(sum g)",
    "(size-of (+ g g))",
    "(* (- 1.7 h) g)",
    // One value for all texels (RASTER-89).
    "(fill (size-of f) h)",
    "(+ f (fill (size-of f) 0.5))",
    "(shift v (fill (size-of f) h))",
    "(moved (fill (size-of f) (P :pos (vec2 h 1.0) :n count)) f)",
    // Transitions (FADE-52), and the raster of the tick before.
    "(lerp v w 0.25)",
    "(let [z (prev z v)] (+ (* z 0.5) w))",
];

/// Bodies of a delegate that read those rasters.
const READING_OTHERS: &[&str] = &[
    "(texel v p.px)",
    "(texel r.pos p.px)",
    "(texel q p.px)",
    "(texel e (ivec3 5 0 0) :edge :zero)",
    "(texel q (ivec3 -1 0 0) :edge :zero)",
    "(texel q (ivec3 p.px.x -1 0) :edge :wrap)",
    "(sample v (* p.uvw 1.5))",
    "(sample v (vec3 -0.2 p.uvw.y 0.5) :edge :zero)",
    "(kind (texel e p.px))",
    "(let [x (texel r p.px)] (+ x.pos.x (float x.n)))",
    "(random (texel e p.px) p.px.y)",
    "(with (texel r p.px) :n p.px.y)",
    "(fold (vec2 0.0 h) (range 3) (fn [a k] (+ a (texel v (ivec3 k 0 0) :edge :clamp))))",
    "(fold (texel q p.px) (range 3) (fn [a k] (with a :on (not a.on) :p (texel r p.px))))",
    "(if (< p.px.x 1) (texel e p.px) (Ka))",
    "(+ (texel v p.px) (sum w))",
    "(* (texel c p.px) 0.3)",
    "(let [x (texel c p.px) y (sum c)] (- (+ x.r y.g) x.a))",
    "(+ (sample c p.uvw :filter :nearest) (sum c))",
    // What a `sample` mixes of colours has the digits of a raster, and what the body makes of it more.
    "(sample c (* p.uvw 1.5))",
    "(* 0.1 (sample c (vec3 -0.2 p.uvw.y 0.4) :edge :zero))",
    "(let [x (sample c (* p.uvw 0.7) :edge :wrap)] (- (* x.r x.g) (/ x.b 3.0)))",
    "(let [x (sample s.c (* p.uvw 0.7)) y (texel s p.px)] (* x.r y.c.g y.v.x))",
    "(with (texel s p.px) :c (sample c (* p.uvw 0.7) :edge :mirror))",
    "(sample (if (< p.px.x 1) c s.c) (vec3 p.uvw.x 0.4 p.uvw.y))",
    "(fold (texel c p.px) (range 3) (fn [a k] (+ (* 0.6 a) (sample s.c (* p.uvw (+ 0.3 (float k)))))))",
    "(if (< p.uvw.x h) (sample c (vec3 0.4)) (* 0.3 (texel s.c p.px)))",
    // Poses of one raster, one after the other.
    "(fold (texel o p.px) (range 3) (fn [a k] (compose a (texel o (ivec3 k 0 0) :edge :clamp))))",
    "(match (project (texel v p.px) (with (texel o p.px) :pos (vec3 0.0 h 0.0) :scale 2.0)) ((Some x) x.pos) \
     (_ (vec2 9.0 h)))",
    // An argument that nobody reads and that is no finite number.
    "(only (texel c p.px) (/ h (- p.uvw.x p.uvw.x)))",
    "(only (texel c p.px) (/ h (+ p.uvw.x 0.1)))",
    // Beyond that in the body alone, and in a raster only where a texel has it.
    "(let [x (* 3.0 (texel g p.px))] (/ x.r 7.0))",
    "(* (- 1.7 h) (sample g p.uvw))",
    "(if (< p.uvw.x 2.0) (texel c p.px) (* 3.0 (texel g p.px)))",
    "(let [x (sum g)] (if (< p.px.x 9) h x.r))",
    "(let [x (sum g)] x.g)",
];

/// Sizes that begin, fill and leave a row of 4096 texels.
const SIZES: &[&str] = &["1 1 1", "3 2 2", "count 2 1", "70 61 1"];

/// The programs of [`programs`], those of [`reading`], of [`loops`] and of [`heard`], those whole ones,
/// those of [`lifted`] and those of [`others`].
pub fn all_programs() -> impl Iterator<Item = String> {
    let whole = WHOLE.iter().map(|text| text.to_string());
    let delegates = programs().chain(reading()).chain(loops());
    let whole = delegates.chain(heard()).chain(whole);
    whole.chain(lifted()).chain(others()).chain(picked())
}

/// The bodies that read random numbers and what comes from outside the island, each in one `generate`,
/// the calls that are lifted and read it, and those of [`OF_CONTROLS`]. Each has a script.
pub fn heard() -> impl Iterator<Item = String> {
    let bodies = HEARD.iter().map(|(definitions, body)| {
        format!("{definitions}(let [t (+ (prev t 0) 1) h (float t)] (generate (vox 3 2 1) (fn [p] {body})))")
    });
    let bodies = bodies.chain(HEARD_LIFTED.iter().map(|text| text.to_string()));
    let bodies = bodies.map(|text| format!("{PORTS}{text}{SCRIPT}"));
    bodies.chain(OF_CONTROLS.iter().map(|text| text.to_string()))
}

/// The bodies that read rasters, each in one `generate`.
pub fn reading() -> impl Iterator<Item = String> {
    READING
        .iter()
        .map(|body| format!("(let [{OUTSIDE} {READ}] (generate (vox 5 4 2) (fn [p] {body})))"))
}

/// The bodies with loops, each in one `generate`.
pub fn loops() -> impl Iterator<Item = String> {
    LOOPS.iter().map(|body| {
        let outside = format!("{OUTSIDE} {READ} {LISTS}");
        format!("{DEFOPS}(let [{outside}] (generate (vox 5 3 2) (fn [p] {body})))")
    })
}

/// What the bodies of [`PICKED`] choose from: rasters of several sizes, in lists of several lengths, one of them empty in
/// every second tick, and rasters of whole numbers, of a colour and of records.
const PICKS: &str = "c (generate (vox 1 1 1) (fn [p] h)) d (generate (vox 2 5 3) (fn [p] (- p.uvw.y p.uvw.z)))
     rs [a b c d] some (if even [d a c] (list (Volume Float))) js [i (* 2 i) (generate (vox 3 3 1) (fn [p] p.px.y))]
     ms [m (not m)] warm (generate (pixels 3 2) (fn [p] (rgb p.uv.x h 0.5))) cold (generate (pixels 2 4) (fn [p] (rgba 0.0 p.uv.y 2.0 h)))
     hues [warm cold] w (generate (vox 3 2 1) (fn [p] (W :x p.uvw.x :n p.px.y))) ws [w (generate (vox 2 2 2) (fn [p] (W :x h :n p.px.z)))]
     k (- (+ p.px.x (* 2 p.px.y)) 1)";

/// Bodies of a delegate in which each texel chooses the raster that it reads, by the number `k` of its place in a list,
/// or one of its fields, and the same in each round of a loop (GPU-41, RASTER-42 to RASTER-49).
const PICKED: &[&str] = &[
    "(match (at rs k) ((Some r) (texel r p.px)) ((None) -1.0))",
    "(texel (or-else (at rs k) b) (ivec3 (- (* 3 p.px.x) 7) (- p.px.y 1) (- 1 p.px.z)) :edge :zero)",
    "(texel (or-else (at rs k) b) (ivec3 (- (* 3 p.px.x) 7) (- p.px.y 1) (- 1 p.px.z)) :edge :wrap)",
    "(texel (or-else (at rs k) b) (ivec3 (- (* 3 p.px.x) 7) (- p.px.y 1) (- 1 p.px.z)) :edge :mirror)",
    "(sample (or-else (at rs (mod k 4)) b) (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h))",
    "(sample (or-else (at rs k) b) (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h) :edge :mirror)",
    "(sample (or-else (at rs k) b) (vec3 (- (* p.uvw.x 3.0) 1.0) p.uvw.y h) :filter :nearest :edge :wrap)",
    "(sample (or-else (at (bounded some 3) k) c) p.uvw :edge :zero)",
    "(texel (or-else (at js k) i) p.px :edge :wrap)",
    "(texel (or-else (at ms p.px.z) m) p.px :edge :zero)",
    "(let [hue (sample (or-else (at hues (mod k 2)) warm) (vec2 p.uvw.x p.uvw.z))] (- hue.r (* hue.b hue.a)))",
    "(let [q (texel (or-else (at ws k) w) p.px :edge :wrap)] (+ q.x (float q.n)))",
    "(let [r (or-else (at rs k) b)] (- (sample r p.uvw) (mean r :else 0.0)))",
    "(sample (if (< p.px.x 2) (or-else (at rs k) b) (or-else (at (bounded some 3) p.px.y) d)) p.uvw)",
    "(fold 0.0 (range 5) (fn [s i] (+ (* 0.5 s) (sample (or-else (at rs (mod (+ i k) 4)) c) p.uvw))))",
    "(fold 0.0 (bounded some 3) (fn [s r] (+ (* 0.5 s) (sample r p.uvw))))",
    "(sample (iterate a 3 (fn [r i] (if (< i p.px.x) (or-else (at rs (+ i p.px.y)) r) r))) p.uvw)",
];

/// The same with the pictures of a folder, which come and change while the program runs (FILE-24, FILE-27, FILE-34,
/// FILE-36): in a circle, large or small, and with what stands behind `:else`.
const PICTURES: &[&str] = &[
    "(let [c (sample (texture bilder k) p.uv :edge :zero)] (+ c.r (* 0.1 c.a)))",
    "(let [c (sample (texture bilder k :else warm) p.uv)] (+ c.r (* 0.1 c.g)))",
    "(let [c (sample (texture bilder k :else (if (< p.px.x 2) warm cold)) p.uv :edge :wrap)] (- c.r (* 0.1 c.b)))",
    "(fold 0.0 (range 3) (fn [s i] (let [c (texel (texture bilder (+ i k) :else cold) p.px)] (+ (* 0.5 s) c.r))))",
    "(if (< p.px.y 1) 0.5 (let [c (sample (texture bilder (floor-int (* 5.0 p.uv.x)) :else cold) p.uv)] c.g))",
    "(let [r (iterate warm 3 (fn [r i] (if (< i p.px.x) (texture bilder (+ i k) :else cold) r))) c (sample r p.uv)] (+ c.r c.b))",
];

/// The same beside a picture and a film, which are the same in all texels.
const BESIDE: &[&str] = &[
    "(let [c (sample (texture logo) p.uv) e (sample (texture film) p.uv)] (+ c.r (* 0.1 e.g)))",
    "(let [c (sample (texture bilder k :else (texture logo)) p.uv) e (sample (texture film (seconds 1)) p.uv)] (+ c.r (* 0.1 e.g)))",
    "(let [c (sample (if (< p.px.x 2) (texture film) (texture bilder k)) p.uv) e (sample (texture logo) p.uv)] (+ c.r (* 0.1 e.g)))",
];

/// What comes into the folder: nothing at first, then pictures, more of them, and none.
const FOLDERS: &[&str] = &[
    "",
    "\n;; @ 0 bilder (Images :size 4 2 :names \"a.png\" \"b.png\" \"c.png\")",
    "\n;; @ 1 bilder (Images :size 2 3 :names \"a.png\")\n;; @ 3 bilder (Images :size 3 5 :names \"b.png\" \"a.png\")",
    "\n;; @ 0 bilder (Images :size 1 1 :names)\n;; @ 2 bilder (Images :size 4 2 :names \"d.png\" \"e.png\")",
];

/// The bodies that choose a raster, each in one `generate`, and those that choose a picture with what comes in.
pub fn picked() -> impl Iterator<Item = String> {
    let chosen = PICKED.iter().map(|body| {
        let (picks, place) = PICKS.rsplit_once("k (").expect("it ends with the place");
        format!(
            "(defrecord W (x Float) (n Int))(let [{OUTSIDE} {READ} {picks}] (generate (vox 5 4 2) (fn [p] (let [k ({place}] {body}))))"
        )
    });
    let sizes = [" :size :original", ""].into_iter();
    let pictures = sizes.flat_map(|size| {
        PICTURES.iter().flat_map(move |body| {
            FOLDERS.iter().map(move |folders| {
                format!(
                    "(Images bilder :folder \"bilder/\"{size})
                     (let [warm (generate (pixels 3 2) (fn [p] (rgb p.uv.x 0.25 0.5))) cold (generate (pixels 2 4) (fn [p] (rgba 0.0 p.uv.y 2.0 1.0)))]
                       (generate (pixels 5 4) (fn [p] (let [k (- (+ p.px.x (* 3 p.px.y)) 4)] {body})))){folders}"
                )
            })
        })
    });
    let beside = BESIDE.iter().flat_map(|body| {
        FOLDERS.iter().map(move |folders| {
            format!(
                "(Images bilder :folder \"bilder/\") (Image logo :file \"logo.png\" :size :original) (Video film :file \"film.mp4\" :size :original)
                 (generate (pixels 5 4) (fn [p] (let [k (- (+ p.px.x (* 3 p.px.y)) 4)] {body})))
;; @ 0 logo (Image :size 3 2)\n;; @ 0 film (Video :fps 25 :duration 4.0 :size 4 3){folders}"
            )
        })
    });
    chosen.chain(pictures).chain(beside)
}

/// The expressions over rasters in those sizes, each with the rasters that it names.
pub fn lifted() -> impl Iterator<Item = String> {
    SIZES.iter().flat_map(|size| {
        LIFTED.iter().map(move |expression| {
            let rasters = named(RASTERS, size, expression);
            format!("{DEFOPS}{LIFTED_DEFOPS}(let [{OUTSIDE}{rasters}] {expression})")
        })
    })
}

/// The expressions over rasters whose texels are no numbers alone, and the bodies that read those rasters.
pub fn others() -> impl Iterator<Item = String> {
    let size = "3 2 1";
    let lifted = LIFTED_OTHERS.iter().map(|text| text.to_string());
    let reading = READING_OTHERS
        .iter()
        .map(move |body| format!("(generate (vox {size}) (fn [p] {body}))"));
    lifted.chain(reading).map(move |expression| {
        let rasters = named(OTHERS, size, &expression);
        format!("{DEFOPS}{OTHER_DEFOPS}(let [{OUTSIDE}{rasters}] {expression})")
    })
}

/// Colours whose channels go from tick to tick over numbers half as large, from beyond binary16 down to those
/// that it takes for 0: in the middle of two numbers of it and next to that, on either side.
pub const ROUNDED: &str = "(let [t (+ (prev t 0) 1) h (/ (prev h 262144.0) 2.0)]
  (generate (vox 1024 6 1) (fn [p]
    (let [x (* h (+ 1.0 (/ (float (+ (* 8192 p.px.x) (* 4096 (mod p.px.y 2)) (- (/ p.px.y 2) 1))) 8388608.0)))
          y (min x 65519.99609375)]
      (rgba y (- y) (if (< p.uvw.x 0.5) y 1.0) 1.0)))))";

/// In how many ticks it goes there.
pub const TICKS_OF_ROUNDED: usize = 46;

/// Bindings of those of these rasters that the expression names, each in this size.
fn named(rasters: &[(&str, &str)], size: &str, expression: &str) -> String {
    let words = expression.split(['(', ')', '[', ']', ' ', '.']);
    let named = rasters
        .iter()
        .filter(|(name, _)| words.clone().any(|word| word == *name));
    let bindings =
        named.map(|(name, body)| format!(" {name} (generate (vox {size}) (fn [p] {body}))"));
    bindings.collect()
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
