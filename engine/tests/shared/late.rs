//! Programs with a raster that reads names from outside its delegate which only some of its texels need, or
//! none (IF-02), for the tests of the two ways in which the CPU computes one (`tests/blocks.rs` and
//! `src/compute/blocks/tests.rs`). A device is not among those: it needs all such names before. What they give
//! is not stated here (AGENTS.md rule 30).

/// The names. Some of them say which others a texel needs.
const OUTSIDE: &str = "zero 0.0 on (< zero 1.0) off (< 1.0 zero) three (+ (int zero) 3) half (+ zero 0.5) \
     bad (/ 1.0 zero) rows (generate (vox 3 2 1) (fn [q] (+ half q.uvw.x)))";

/// Bodies of a delegate that read them.
const BODIES: &[&str] = &[
    "(if (< p.px.y 1) 0.25 (if on 0.5 bad))",
    "(if (< p.px.y 1) 0.25 (if off 0.5 bad))",
    "(if (< p.px.y 1) half (if (< p.uvw.x 2.0) p.uvw.x bad))",
    "(if (< p.px.x 1) half (if (< p.px.x 2) (float three) (texel rows p.px)))",
    "(if (and on (< p.px.x three)) (* half p.uvw.x) (+ bad p.uvw.y))",
    "(if (= p.px.x 1) (/ p.uvw.x zero) (if off 1.0 half))",
    // A loop goes on, or its value is one, as long as such a name says so.
    "(if (< p.px.y 1) 0.25 (if (< 3 (fold 0 (range 3) (fn [a i] (+ a three)))) 0.5 bad))",
    "(if (< p.px.y 1) 0.25 (iterate p.uvw.x (- three 1) (fn [a i] (if on (* a half) bad)) :max 4))",
    "(if (< p.px.y 1) 0.25 (iterate-until 0.0 (fn [a i] (+ a half)) (fn [a] (if on (< 1.0 a) (< a bad))) :max 4))",
    "(if (< p.px.y 1) 0.25 (fold 1.0 (range 3) (fn [a i] (if (= three i) bad (* a p.uvw.x)))))",
    "(fold 0.0 (range 3) (fn [a i] (if (< 9.0 (* a half)) (+ a bad) (+ a (if (= i p.px.x) half 0.1)))))",
];

/// The programs of these bodies.
pub fn programs() -> impl Iterator<Item = String> {
    let bodies = BODIES.iter();
    bodies.map(|body| format!("(let [{OUTSIDE}] (generate (vox 3 2 1) (fn [p] {body})))"))
}
