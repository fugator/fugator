//! Programs with a raster in which only some of its texels need a name from outside its delegate, or a number that is not
//! finite, or none does (IF-02), for the tests of the two ways in which the CPU computes one (`tests/blocks.rs` and
//! `src/compute/blocks/tests.rs`). A device is not among those: it needs all such names before. What they give
//! is not stated here (AGENTS.md rule 30).

/// Types of some of those names.
const TYPES: &str = "(defenum E (A Float) (B)) (defenum M (U) (V)) (defrecord S (x Float) (on Bool) (r (Volume Float)))";

/// The names. Some of them say which others a texel needs.
const OUTSIDE: &str = "zero 0.0 on (< zero 1.0) off (< 1.0 zero) three (+ (int zero) 3) half (+ zero 0.5) \
     rows (generate (vox 3 2 1) (fn [q] (+ half q.uvw.x))) \
     e (if on (B) (A 1.0)) f (if on (A 0.7) (B)) word (if on :one :two) xs (if on [0.5 2.0] (list Float)) \
     cases (generate (vox 3 2 1) (fn [q] (if (< q.uvw.x (+ 2.0 zero)) (V) (U)))) \
     s (S :x half :on on :r rows) other (pool Float :capacity 2 :init (fn [i] half) :domain :gpu) \
     gaps (filter (pool Float :capacity 4 :init (fn [i] (float i)) :domain :gpu) (fn [x] (< half x)))";

/// Bodies of a delegate that read them.
const BODIES: &[&str] = &[
    "(if (< p.px.y 1) 0.25 (if on 0.5 (/ 1.0 zero)))",
    "(if (< p.px.y 1) 0.25 (if off 0.5 (/ 1.0 zero)))",
    "(if (< p.px.y 1) half (if (< p.uvw.x 2.0) p.uvw.x (/ 1.0 zero)))",
    "(if (< p.px.x 1) half (if (< p.px.x 2) (float three) (texel rows p.px)))",
    "(if (and on (< p.px.x three)) (* half p.uvw.x) (+ (/ 1.0 zero) p.uvw.y))",
    "(if (= p.px.x 1) (/ p.uvw.x zero) (if off 1.0 half))",
    // A loop goes on, or its value is one, as long as such a name says so.
    "(if (< p.px.y 1) 0.25 (if (< 3 (fold 0 (range 3) (fn [a i] (+ a three)))) 0.5 (/ 1.0 zero)))",
    "(if (< p.px.y 1) 0.25 (iterate p.uvw.x (- three 1) (fn [a i] (if on (* a half) (/ 1.0 zero))) :max 4))",
    "(if (< p.px.y 1) 0.25 (iterate-until 0.0 (fn [a i] (+ a half)) (fn [a] (if on (< 1.0 a) (< a (/ 1.0 zero)))) :max 4))",
    "(if (< p.px.y 1) 0.25 (fold 1.0 (range 3) (fn [a i] (if (= three i) (/ 1.0 zero) (* a p.uvw.x)))))",
    "(fold 0.0 (range 3) (fn [a i] (if (< 9.0 (* a half)) (+ a (/ 1.0 zero)) (+ a (if (= i p.px.x) half 0.1)))))",
    // Which case one of them has, and what is in it; so does a keyword, a part of a record or a list.
    "(if (< p.px.y 1) 0.25 (match e ((A x) (/ 1.0 zero)) ((B) 0.5)))",
    "(if (< p.px.y 1) 0.25 (match e ((A x) (* x (/ 1.0 zero))) ((B) half)))",
    "(if (< p.px.y 1) 0.25 (match f ((A x) (if (< half x) x (/ 1.0 zero))) ((B) (/ 1.0 zero))))",
    "(if (< p.px.y 1) 0.25 (xfade e ((A x) (/ 1.0 zero)) ((B) 0.5)))",
    "(match (if (= p.px.y 1) e (B)) ((A x) (/ 1.0 zero)) ((B) 0.5))",
    "(match (iterate e 2 (fn [a i] a)) ((A x) (/ 1.0 zero)) ((B) 0.5))",
    "(match (fold f (range 2) (fn [a i] (match a ((A x) (if (< x half) (B) a)) ((B) (A (/ 1.0 zero)))))) ((A x) x) ((B) (/ 1.0 zero)))",
    "(match (texel cases p.px) ((U) (/ 1.0 zero)) ((V) 0.5))",
    "(if (= word :one) half (/ 1.0 zero))",
    "(if s.on s.x (/ 1.0 zero))",
    "(let [q (iterate s 2 (fn [a i] a))] (if q.on (texel q.r p.px) (/ 1.0 zero)))",
    "(let [q (if (= p.px.x 1) s (S :x 2.0 :on true :r rows))] (if q.on q.x (/ 1.0 zero)))",
    "(fold 0.0 (bounded xs 2) (fn [a x] (if (< x 0.4) (/ 1.0 zero) (+ a x))))",
    "(if (< (count (bounded xs 2)) 2) (/ 1.0 zero) (max-of (bounded xs 2) :else (/ 1.0 zero)))",
    "(fold 0.0 (for-each [y (range 2) x (bounded xs 2)] (if (< x 0.4) (/ 1.0 zero) (* x (float y)))) (fn [a b] (+ a b)))",
    "(fold 0.0 (for-each [y (range 3) x (bounded xs 2) :wrap true] (if (< x 0.4) (/ 1.0 zero) half)) (fn [a b] (+ a b)))",
    // The place that an element has in a pool, beside a pool of which no texel reads one.
    "(float (min-of (for-each [x (if (< 1 1) other gaps) :index i] i) :else 7))",
    "(float (max-of (for-each [x (if (< p.px.x 9) gaps other) :index i] i) :else 7))",
];

/// The programs of these bodies.
pub fn programs() -> impl Iterator<Item = String> {
    let bodies = BODIES.iter();
    bodies.map(|body| format!("{TYPES}(let [{OUTSIDE}] (generate (vox 3 2 1) (fn [p] {body})))"))
}
