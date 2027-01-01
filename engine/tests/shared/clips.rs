//! Programs whose picture reads a track of a `Timeline` in its delegate (`95-timeline`), for the tests of the ways in which the
//! CPU and a device compute a raster (`tests/kernel.rs`, `tests/blocks.rs` and `gpu/tests/rasters.rs`). What they give is not
//! stated here (AGENTS.md rule 30).

/// In how many ticks of `main` each clip begins and ends.
pub const TICKS: usize = 20;

/// Bodies that read a value from outside: it is the same in every texel.
pub const OUTSIDE: &[&str] = &[
    "(* p.uvw.x (track t.v k :else 0.25))",
    "(let [m (track t.v (+ k k) :else (* 2.0 h))] (+ m p.uvw.y))",
    "(* p.uvw.x (track t.y k))",
    "(let [z 0.5] (* p.uvw.x (track t.v k :else z)))",
    "(let [a (+ k k) b (* 2.0 (seconds a)) c p.uvw.y] (+ c (track t.v a :else (let [d (+ b 1.0)] (+ d b)))))",
];

/// Bodies in which a clip computes with a place, or lies over a value, that is one of a texel or comes through an operator.
const BODIES: &[&str] = &[
    "(track t.v k :else p.uvw.x)",
    "(let [z (* 2.0 p.uvw.y)] (track t.v (+ k (seconds 0.01)) :else (track t.v k :else z)))",
    "(let [z (seconds h)] (+ p.uvw.x (track t.v z :else 0.5)))",
    "(let [w (track t.w k :else (vec2 h p.uvw.x))] (- w.x w.y))",
    "(match (track t.n k :else (None)) ((Some n) (* p.uvw.x (float n))) ((None) h))",
    "(light k p.uvw.x)",
    "(+ (light (seconds h) 0.5) (light (+ k k) p.uvw.x))",
    "(* (still k) p.uvw.y)",
    "(let [c (texel (texture t.b k) (ivec2 1 0))] (+ c.g (* c.a p.uvw.x)))",
    // Tracks of Keys, whose values are there before.
    "(let [v (track t.z (seconds h))] (+ v.x (* v.y p.uvw.x)))",
    "(if (< p.uvw.x 0.5) (track t.y k) (* 2.0 (track t.y (+ k k))))",
];

/// Each of these bodies in one `generate`. One of two clips lies over the other one, and some come and go in a blend.
pub fn program(body: &str) -> String {
    format!(
        "(Control bright :default 0.75) (Image still-one :file \"a.png\")
         (Timeline t
           (Track v (Clip (fn [x] (* (control bright) (seconds x))) 0:00.02 :from 0.5 :until 0.1)
                    (Clip (fn [x] (sin (* 40.0 (seconds x)))) 0:00.05 :until 0:00.14 :fade-in 0.03 :fade-out 0.04))
           (Track w (Clip (fn [x] (vec2 (seconds x) 1.0)) 0:00.03 :until 0.09 :fade-in 0.03))
           (Track n (Clip (fn [x] (if (< x (seconds 0.03)) (Some 2) (None))) 0:00.03))
           (Track b (Clip (fn [x] (texture still-one)) 0:00.03 :until 0.12 :fade-in 0.03))
           (Track y (Key 0:00.02 (sqrt 0.3)) (Key 0:00.1 2.0 :ease :in-out) (Key 0:00.12 0.5))
           (Track z (Key 0:00.02 (vec2 0.0 1.0)) (Key 0:00.1 (vec2 (sin 2.0) 3.0))))
         (defop light [(k Duration) (below Float)] -> Float (track t.v k :else below))
         (defop still [(k Duration)] -> Float (+ 1.0 (track t.v k :else 0.0)))
         (let [k (playhead t) h (seconds k)] (generate (vox 3 2 1) (fn [p] {body})))
         ;; @ 0 still-one (Image :size 2 1)
         ;; @ 9 bright 0.5"
    )
}

pub fn programs() -> impl Iterator<Item = String> {
    OUTSIDE.iter().chain(BODIES).map(|body| program(body))
}
