//! Programs with loops outside a GPU body, for the tests of the two ways in which the CPU computes one
//! (`tests/long.rs` and `src/compute/blocks/tests.rs`). What they give is not stated here (AGENTS.md rule 30).

/// Types and functions of some of them.
const TYPES: &str = "(defenum E (A Float) (B)) (defrecord S (x Float) (n Int) (e E)) \
     (defrecord L (r (Volume Float)) (d Duration) (s String) (x Float)) \
     (defenum T (Leaf Float) (Node (List T))) \
     (defop bend [(x Float) (k Float)] -> Float (if (< x k) (* 1.5 x) (- 1.0 x))) \
     (defop dim [(c Color)] -> Color (* c 0.3))";

/// The names around them. Some of them say which others a loop needs.
const OUTSIDE: &str = "count (+ (prev count 0) 1) zero 0.0 h (* 0.25 (float count)) on (< zero 1.0) \
     none (list Float) xs (if (< count 3) [0.5 h 2.0] [h]) is (range (+ 2 count)) \
     rows (generate (vox 3 2 1) (fn [q] (+ h q.uvw.x))) far (generate (vox 2 2 1) (fn [q] (* 2.0 q.uvw.y))) \
     e (if on (A h) (B)) s (S :x h :n count :e e) word (if on :one :two) half (fn [x] (* x 0.5)) \
     t (if (< count 3) (Leaf h) (Node [(Leaf h) (Node (list T))])) \
     l (L :r rows :d (seconds h) :s \"a\" :x h) tint (rgb h 0.3 0.1) \
     image (generate (vox 3 2 1) (fn [q] (rgb q.uvw.x h 0.1)))";

/// Loops that a kernel computes, whatever they need of those names.
const LOOPS: &[&str] = &[
    // What they keep: a number, a vector, a record, a case, a keyword.
    "(fold h (range 5) (fn [a i] (+ (* a 0.75) (float i))))",
    "(fold 1 is (fn [a i] (- (* a 65537) i)))",
    "(iterate on 5 (fn [a i] (if a (< i 3) (= i 4))))",
    "(iterate (vec2 h 1.0) 4 (fn [v i] (vec2 v.y (- v.x (* 0.5 v.y)))))",
    "(iterate s 4 (fn [a i] (with a :x (* a.x 0.5) :n (+ a.n i))))",
    "(iterate e count (fn [a i] (match a ((A x) (if (< x 0.7) (A (* 1.5 x)) (B))) ((B) (A 0.25)))) :max 3)",
    "(= :two (iterate word 3 (fn [a i] (if (= a :one) :two :one))))",
    // Their rounds: no more than a limit, until something holds, over a list, one in another.
    "(iterate h (* 2 count) (fn [a i] (+ a 1.0)) :max 5)",
    "(iterate-until h (fn [a i] (* a 1.7)) (fn [a] (< 3.0 a)) :max 9)",
    "(iterate-until h (fn [a i] (/ 1.0 zero)) (fn [a] true) :max 9)",
    "(iterate-until h (fn [a i] (- a 1.0)) (fn [a] (< 3.0 a)) :max count)",
    "(fold 0.0 xs (fn [a x] (max (- a x) x)))",
    "(fold 0.0 (bounded xs 2) (fn [a x] (- x (* 0.5 a))))",
    "(fold 0.0 [(vec2 h 1.0) (vec2 2.0 h)] (fn [a v] (+ a (* v.x v.y))))",
    "(fold 0.0 (for-each [i (range 6)] (* h (float i))) (fn [a x] (max a (- x a))))",
    "(fold 0.0 (range 3) (fn [a i] (+ a (iterate a i (fn [b k] (* 0.5 (+ b h))) :max 4))))",
    "(fold (iterate h 2 (fn [a i] (* a a))) (range 2) (fn [a i] (+ a 1.0)))",
    // What they call and read around them.
    "(iterate h 6 (fn [a i] (bend (half a) (bend a h))))",
    "(let [k (* h 2.0)] (iterate k 4 (fn [a i] (let [b (+ a k)] (if (< b 2.0) b (/ b 3.0))))))",
    "(fold 0.0 (range 3) (fn [a i] (+ a (match s.e ((A x) (* x s.x)) ((B) 1.0)))))",
    "(fold 0.0 (range 4) (fn [a i] (+ a (hash-float i count))))",
    "(fold 0.0 (match t ((Leaf x) (list T)) ((Node m) m)) (fn [a q] (match q ((Leaf x) (+ a x)) ((Node m) 9.0))))",
    // What only some rounds need, or none (IF-02).
    "(fold h (range 5) (fn [a i] (if on (+ a 1.0) (/ 1.0 zero))))",
    "(fold h (range 5) (fn [a i] (if (< i 9) (+ a 1.0) (/ 1.0 zero))))",
    "(fold h (range 5) (fn [a i] (if (< i 3) (+ a 1.0) (/ a zero))))",
    "(fold h (range 5) (fn [a i] (if (< a 1.5) (+ a (float s.n)) (- a (float count)))))",
    "(let [q (iterate (vec2 h 1.0) 3 (fn [v i] (vec2 (/ v.x zero) v.y)))] q.y)",
    // A colour keeps all its digits on the CPU, and as a value on the GPU those of its format (RASTER-50).
    "(iterate tint 3 (fn [a i] (* (+ a tint) 0.3)))",
    "(iterate (sample image (vec3 0.4 h 0.5)) 3 (fn [a i] (dim (* (+ a tint) 0.9))))",
    // In several lanes, each of which makes its own rounds.
    "(for-each [k (range 4)] (iterate (+ h (float k)) (- k 1) (fn [a i] (* a 0.5)) :max 3))",
    "(for-each [x xs] (iterate-until x (fn [a i] (+ a x)) (fn [a] (< 4.0 a)) :max 20))",
    "(for-each [k (range 3)] (if (= k 1) h (fold h xs (fn [a x] (- (* a (float k)) x)))))",
    "(generate (vox 3 2 1) (fn [p] (iterate p.uvw.x (+ p.px.x p.px.y) (fn [a i] (+ (* a h) p.uvw.y)) :max 3)))",
    "(generate (vox 3 2 1) (fn [p] (let [q (fold p.uvw (range 3) (fn [v i] (vec3 v.y v.z p.uvw.x)))] q.y)))",
    // A number is not finite.
    "(iterate h 4 (fn [a i] (/ a zero)))",
    "(iterate h 4 (fn [a i] (if (< i 2) a (/ 1.0 zero))))",
    "(for-each [k (range 3)] (fold h (range k) (fn [a i] (/ a (float (- 1 i))))))",
];

/// Loops that none computes, or not all of them: they make no round, or what they keep, or what is in their
/// rounds, only the walk knows.
const OTHERS: &[&str] = &[
    "(iterate h 0 (fn [a i] (/ 1.0 zero)))",
    "(iterate h (- 0 count) (fn [a i] (/ 1.0 zero)))",
    "(fold h none (fn [a x] (/ 1.0 zero)))",
    "(texel (iterate rows 3 (fn [r i] (if (= i 1) far r))) (ivec3 1 0 0))",
    "(texel (iterate far 3 (fn [r i] rows)) (ivec3 1 0 0))",
    "(iterate rows 3 (fn [r i] (generate (vox 2 1 1) (fn [q] (+ q.uvw.x (texel r q.px))))))",
    "(fold (texel rows (ivec3 1 0 0)) (range 3) (fn [a i] (+ (* a 0.5) h)))",
    "(iterate xs 3 (fn [a i] (for-each [x a] (* x h))))",
    "((iterate half 3 (fn [f i] (fn [x] (+ x h)))) 1.0)",
    "(iterate \"a\" 3 (fn [a i] (if (= i 1) \"b\" a)))",
    "(< (iterate (seconds h) 3 (fn [a i] (+ a a))) (seconds 1.0))",
    "(let [q (iterate l 3 (fn [a i] (with a :x (* a.x 0.5))))] (+ q.x (texel q.r (ivec3 0 0 0))))",
    "(iterate h 4 (fn [a i] (if (< (seconds a) (seconds 1.0)) (+ a 0.5) (* a 0.25))))",
    "(iterate h 4 (fn [a i] (sum (for-each [x xs] (* x a)))))",
    "(match (iterate t 3 (fn [a i] (Node [a t]))) ((Leaf x) x) ((Node m) (sum (for-each [q m] h))))",
    "(iterate-all h 4 (fn [a i] (* a 0.5)))",
];

fn of(loops: &'static [&'static str]) -> impl Iterator<Item = String> {
    let texts = loops.iter();
    texts.map(|text| format!("{TYPES}(let [{OUTSIDE}] {text})"))
}

/// The programs of the loops that a kernel computes.
pub fn programs() -> impl Iterator<Item = String> {
    of(LOOPS)
}

/// Those of the others, and one in which only a late round needs what a port gives before its first message.
pub fn others() -> impl Iterator<Item = String> {
    let near = "(defisland near :tick 1 :out [(o Float :init (* 0.5 0.5))] (send 1.0 -> o))";
    let late = "(fold h (range 5) (fn [a i] (if (< i 3) (+ a 0.5) (* a (port near o)))))";
    let late = format!("{TYPES}{near} (let [{OUTSIDE}] {late})");
    of(OTHERS).chain([late])
}
