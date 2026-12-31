//! Programs in which NaN and the infinities come to bodies on the GPU, and to cells that such a body reads, writes or gives
//! texels to (`98-finite`), for the tests that compute them in more than one way. What they give is not stated here
//! (AGENTS.md rule 30).

use fugator::{Program, Recording, Size};

/// One of each kind.
const NOT_FINITE: [&str; 3] = ["(/ 0.0 0.0)", "(/ 1.0 0.0)", "(/ -1.0 0.0)"];

const DEFINED: &str = "(defrecord P (a Float) (v Vec2) (n Int))
(defenum Light (Lamp Float) (Pair Float Vec2) (Dark))
(defop trails [(x (GpuValue Float))] -> (GpuValue Float) (+ x (prev x x)))
";

/// Numbers that are not finite now and then, or in the first ticks.
const NUMBERS: [&str; 2] = ["(if (= (mod t 3) 0) BAD h)", "(if (< t 4) BAD h)"];

/// The same for each texel `p`, and one that divides by zero.
const TEXELS: [&str; 3] = [
    "(if (= (mod (+ t p.px.x) 3) 0) BAD (float (+ t p.px.x)))",
    "(if (< t (+ 2 p.px.x)) BAD h)",
    "(/ (float (- p.px.y 1)) (float (- p.px.x (- t 2))))",
];

/// Start values of a raster `r` of numbers.
const STARTS: [&str; 9] = [
    "(generate (rel 1.0) (fn [q] 7.0))",
    "(generate (rel 1.0) (fn [q] (if (= q.px.x 1) BAD q.uv.x)))",
    "(generate (rel 0.5) (fn [q] q.uv.x))",
    "(generate (rel 0.5) (fn [q] (if (= q.px.x 0) BAD 20.0)))",
    "(generate (rel 2.0) (fn [q] (if (= q.px.x 3) BAD q.uv.x)))",
    "r",
    "(if (< t 3) r (generate (rel 1.0) (fn [q] (/ 1.0 (float q.px.x)))))",
    "(fill (size-of r) 2.0)",
    "(fill (size-of r) BAD)",
];

/// What reads such a raster, and `s`, its start value.
const READ: [&str; 10] = [
    "(+ r (prev r s))",
    "(generate (rel 1.0) (fn [p] (+ (texel r p.px) (* 0.5 (texel (prev r s) p.px)))))",
    "(sample (prev r s) (vec2 0.3 0.6))",
    "(smooth r 0.05)",
    "(every-when (= (mod t 2) 0) r)",
    "(hold-when (< (mod t 3) 1) r :init s)",
    "(readback (mean r :else 0.0) (float t) :delay 2)",
    // The name of a name, at which a `prev` looks back.
    "(let [a (mean r :else 0.0) x a] (+ x (prev x a)))",
    // A parameter, which has a cell of its own.
    "(trails (mean r :else 0.0))",
    "(+ r (delay r 0.02))",
];

/// Rasters whose texels are more than a number, `x`.
const OF_PARTS: [&str; 7] = [
    "(let [r (generate (rel 1.0) (fn [p] (vec2 x p.uv.x)))]
       (+ r (prev r (generate (rel 1.0) (fn [q] (vec2 3.0 4.0))))))",
    "(let [r (generate (rel 1.0) (fn [p] (rgb x 0.5 p.uv.x)))
           s (generate (rel 1.0) (fn [q] (rgb 0.1 0.2 0.3)))]
       (generate (rel 1.0) (fn [p] (+ (texel r p.px) (texel (prev r s) p.px)))))",
    "(let [r (generate (rel 1.0) (fn [p] (P :a x :v (vec2 p.uv.x (* 2.0 x)) :n p.px.x)))
           s (prev r (generate (rel 1.0) (fn [q] (P :a q.uv.x :v (vec2 BAD 4.0) :n 1))))]
       (generate (rel 1.0) (fn [p] (let [o (texel s p.px)] (+ (+ o.a o.v.x) (+ o.v.y (float o.n)))))))",
    "(let [s (generate (rel 1.0) (fn [q] 1.0))
           r (generate (rel 1.0) (fn [p] (+ (* 0.5 (texel (prev r s) p.px)) x)))] r)",
    // It stands for some ticks after the cell has kept a texel, and also where that begins anew.
    "(let [k (/ t 4)]
       (reset-when (= (mod t 4) 3)
         (let [r (generate (rel 1.0) (fn [p] (if (= (+ p.px.x 1) k) BAD p.uv.x)))
               s (prev r (generate (rel 1.0) (fn [q] 3.0)))]
           (generate (rel 1.0) (fn [p] (+ (texel r p.px) (texel s p.px)))))))",
    // The rasters that the cell holds are of another size than the new one.
    "(let [n (if (< t 4) 4 3) b (generate (pixels n 2) (fn [p] p.uv.x))
           s (generate (pixels n 2) (fn [p] (+ (* 0.5 (texel (prev s b) (ivec2 1 1))) (if (= (mod (+ t p.px.x) 3) 0) BAD (+ h p.uv.x)))))]
       (generate (rel 1.0) (fn [p] (texel s (ivec2 p.px.y p.px.y)))))",
    // In the first lane it stands so, too, while the one beside it stands or moves, whose cell was never finite.
    "(let [e (generate (rel 1.0) (fn [p] 1.0))
           all (for-each [i (range 2)]
             (let [first (= i 0) k (if first (/ (+ t 1) 3) 9) d (if (or first (< t 6)) 0.0 h)]
               (reset-when (and first (= (mod t 4) 3))
                 (let [r (generate (rel 1.0) (fn [p] (if (or (= (+ p.px.x 1) k) (and (not first) (= p.px.x 0))) BAD (+ d p.uv.x))))
                       s (prev r (generate (rel 1.0) (fn [q] (if first 3.0 BAD))))]
                   (generate (rel 1.0) (fn [p] (+ (texel r p.px) (texel s p.px))))))))]
       (+ (or-else (at all 0) e) (or-else (at all 1) e)))",
];

/// What the texel `p` reads of cells outside, where `x` is a number.
const FROM_OUTSIDE: [&str; 31] = [
    "(match (prev ol (if (< p.px.x 2) om (Some l))) ((Some q) (or-else (at (bounded q 3) p.px.x :edge :clamp) 7.0)) ((None) 1.0))",
    "(match (prev ol om) ((Some q) (or-else (at (bounded q 3) p.px.x) 7.0)) ((None) 1.0))",
    "(match (prev ol (prev om ol)) ((Some q) (+ (sum (bounded q 2)) (or-else (at (bounded q 3) p.px.x :edge :wrap) 7.0))) ((None) 1.0))",
    "(sum (for-each [e (bounded (prev ll mm) 2)] (or-else (at (bounded e 3) (- 2 p.px.x)) 0.25)))",
    "(+ (sample r (vec2 x p.uv.y) :filter :nearest) (* 10.0 (sample r (vec2 x p.uv.y) :edge :zero :filter :nearest)))",
    "(+ (sample r (vec2 p.uv.x x) :edge :wrap :filter :nearest) (sample r (vec2 x x) :edge :mirror :filter :nearest))",
    "(+ p.uv.x (prev x 5.0))",
    "(prev x p.uv.x)",
    "(prev x (/ 1.0 (float p.px.x)))",
    "(+ x p.uv.x)",
    "(let [o (prev q (P :a p.uv.x :v (vec2 BAD p.uv.y) :n 3))] (+ (+ o.a o.v.x) (+ o.v.y (float o.n))))",
    "(+ (prev q.a 3.0) (length (prev q.v (vec2 p.uv.x 2.0))))",
    "(match (prev c (Pair p.uv.x (vec2 3.0 4.0))) ((Lamp a) a) ((Pair a v) (+ a v.x)) ((Dark) 9.0))",
    "(match (prev c (if (< p.px.x 1) (Lamp 2.0) (Pair 1.0 (vec2 BAD 4.0)))) ((Lamp a) a) ((Pair a v) (+ a v.x)) ((Dark) 9.0))",
    "(+ p.uv.x (sum (bounded (prev l m) 3)))",
    "(+ p.uv.x (sum (bounded (prev l e) 4)))",
    "(or-else (at (bounded (prev l m) 4) p.px.x) 0.25)",
    "(match (prev o (Some p.uv.x)) ((Some a) a) ((None) 4.0))",
    "(let [y (prev w (Some (P :a 1.0 :v (vec2 BAD 2.0) :n 1)))] (match y ((Some b) (+ b.a b.v.x)) ((None) 4.0)))",
    "(max x (min p.uv.x (prev x 5.0)))",
    "(sum (bounded (prev l (bounded m 1)) 3))",
    "(+ p.uv.x (sum (for-each [e (bounded (prev ll mm) 4)] (sum (bounded e 4)))))",
    "(sum (for-each [e (bounded (prev ll (bounded mm 1)) 4)] (sum (bounded e 2))))",
    "(sum (for-each [e (bounded (prev rs ss) 4)] (texel e p.px)))",
    "(sum (for-each [e (bounded (prev rs (bounded ss 1)) 4)] (texel e p.px)))",
    "(sum (for-each [e (bounded (prev rs rs) 1)] (texel e p.px)))",
    "(sum (bounded (prev f (for-each [q (bounded m 4)] (* 2.0 q))) 3))",
    "(sum (for-each [u (prev g us)] u))",
    "(texel (prev r (fold r (range 2) (fn [c i] (or-else (at ss (- (+ i p.px.x) 1)) c)))) p.px)",
    "(texel (fold r (range 2) (fn [c i] (or-else (at (bounded (prev rs ss) 4) (- (+ i p.px.x) 1)) c))) p.px)",
    "(let [o (prev q (P :a p.uv.x :v (vec2 BAD 3.0) :n 3))] (+ (float o.n) (prev q.a p.uv.x)))",
];

/// Bodies of a `for-each` over a pool on the GPU, whose element is `x` and whose index is `i`; `y` is a number of the element
/// that is not finite now and then, `z` one from outside.
const OF_ELEMENTS: [&str; 30] = [
    "y",
    "(let [a (+ (* 0.5 (prev a 1.0)) y)] a)",
    "(let [a (+ (prev a BAD) y)] a)",
    "(let [a (+ (* 0.5 (prev a x)) y) b (- a (prev a 2.0))] (* a b))",
    "(prev y x)",
    "(let [v (vec2 x y)] (+ v (prev v (vec2 1.0 2.0))))",
    "(let [v (vec2 x y)] (+ v (prev v (vec2 1.0 BAD))))",
    "(let [a (P :a y :v (vec2 x h) :n t)] (let [b (prev a a) v (prev a.v (vec2 y 1.0))] (+ (+ a.a b.a) (+ (prev a.a 3.0) v.x))))",
    "(let [a (P :a x :v (vec2 y h) :n t) b (prev a (P :a y :v (vec2 x x) :n 1))] (P :a (+ b.a a.v.x) :v (+ a.v b.v) :n b.n))",
    "(let [c (if (< (mod t 3) 1) (Lamp y) (Pair y (vec2 y x)))]
       (match (prev c (Pair x (vec2 3.0 4.0))) ((Lamp a) a) ((Pair a v) (+ a v.x)) ((Dark) 9.0)))",
    "(let [c (if (< (mod t 4) 2) (Lamp y) (Dark))]
       (match c ((Lamp a) (+ a (prev a 6.0))) (_ 9.0)))",
    "(let [o (if (= i 1) (None) (Some y))] (or-else (prev o (Some x)) 9.0))",
    "(smooth y 0.05)",
    "(smooth (vec2 y x) 0.05)",
    "(smooth (rgb y x 0.5) 0.05)",
    "(smooth h (if (= (mod t 3) i) (/ 0.0 0.0) 0.05))",
    "(every-when (= (mod t 2) 0) y)",
    "(every-when (= (mod t 2) 0) (P :a y :v (vec2 x y) :n t))",
    "(reset-when (= (mod t 4) i) (let [a (+ (prev a 1.0) y)] a))",
    "(if (< (mod t 4) 2) (prev y 3.0) (let [a (+ (prev a y) x)] a))",
    "(changed? y)",
    "(changed? (vec2 y 1.0))",
    "(let [a (+ (prev a 0.0) (if (< y 2.0) 1.0 0.5))] a)",
    "(xfade (if (< (mod t 4) 2) (Lamp y) (Pair x (vec2 y 1.0))) :time 0.05
       ((Lamp a) a) ((Pair a v) (+ a v.x)) ((Dark) 0.0))",
    "(xfade (if (< t 3) (Lamp y) (if (< t 5) (Dark) (Lamp x))) :time 0.05 ((Lamp a) (+ a (prev a 2.0))) (_ 0.5))",
    "(let [n (+ (prev n 0) (if (finite? y) 1 0))] n)",
    "(let [a (+ (* 0.5 (prev a 1.0)) y)]
       (+ (fold 0.0 (range (- t 5) :max 3) (fn [s k] (+ s a))) (fold 0.0 (range 2) (fn [s k] (+ s (* a 2.0))))))",
    "(+ x (every-when (= (mod t 2) 0) z))",
    "(+ x (smooth z 0.05))",
    "(let [c (if (< (mod t 3) 1) (Lamp y) (Pair x (vec2 y 1.0))) d (prev c (Lamp 1.0))
           of (fn [c] (match c ((Lamp a) a) ((Pair a v) (+ a v.x)) ((Dark) 9.0)))]
       (+ (of c) (* 100.0 (of d))))",
];

/// The ticks that such a program is computed in, with its swaps.
pub fn recording(text: &str) -> Recording {
    Recording::of_block(text, 7)
}

pub fn program(text: &str) -> Program<'_> {
    Program {
        text,
        size: Size::Of(4, 2),
    }
}

/// Two of each of these, of which the second one takes the place of the first for two ticks: rasters over `r`, what the texel
/// `p` reads, and bodies of a `for-each`.
const SWAPPED: [[[&str; 2]; 4]; 3] = [
    [
        [
            "(+ r (prev r (generate (rel 1.0) (fn [q] 7.0))))",
            "(+ r (prev r (generate (rel 1.0) (fn [q] q.uv.x))))",
        ],
        [
            "(let [o (+ r (* 0.5 (prev o r)))] o)",
            "(let [o (+ r (* 0.5 (prev o r)))] (* 2.0 o))",
        ],
        ["(smooth r 0.05)", "(+ 1.0 (smooth r 0.05))"],
        [
            "(+ r (prev r (generate (rel 0.5) (fn [q] q.uv.x))))",
            "(+ (delay r 0.02) (prev r (generate (rel 1.0) (fn [q] (if (= q.px.x 1) BAD 3.0)))))",
        ],
    ],
    [
        ["(+ p.uv.x (prev x 5.0))", "(* 2.0 (prev x p.uv.x))"],
        [
            "(let [o (prev q (P :a 1.0 :v (vec2 2.0 3.0) :n 4))] (+ o.a o.v.x))",
            "(let [o (prev q (P :a p.uv.x :v (vec2 BAD 3.0) :n 4))] (+ o.a o.v.x))",
        ],
        [
            "(+ (sum (bounded (prev l m) 3)) (sum (for-each [e (bounded (prev qs ss) 4)] (texel e p.px))))",
            "(+ (+ (sum (bounded (prev l e) 3)) (sum (for-each [e (bounded (prev qs ss) 4)] (texel e p.px))))
                (sum (for-each [e (bounded (prev rs ss) 4)] (texel e p.px))))",
        ],
        [
            "(match (prev om om) ((Some q) (sum (bounded q 3))) ((None) 1.0))",
            "(match (prev om (prev ol (if (< p.px.x 2) om (Some l)))) ((Some q) (sum (bounded q 3))) ((None) 1.0))",
        ],
    ],
    [
        [
            "(let [a (+ (* 0.5 (prev a 1.0)) y)] a)",
            "(let [a (+ (* 0.5 (prev a 3.0)) y)] (* 2.0 a))",
        ],
        ["(smooth y 0.05)", "(+ x (smooth y 0.05))"],
        [
            "(every-when (= (mod t 3) 0) y)",
            "(+ x (every-when (= (mod t 3) 0) y))",
        ],
        [
            "(let [v (vec2 x y)] (+ v (prev v (vec2 1.0 BAD))))",
            "(let [v (vec2 x y)] (+ (prev v v) (smooth v 0.05)))",
        ],
    ],
];

fn over(texel: &str, start: &str, read: &str) -> String {
    format!("(let [r (generate (rel 1.0) (fn [p] {texel})) s {start}] {read})")
}

fn from_outside(x: &str, read: &str) -> String {
    format!(
        "(let [x {x} q (P :a h :v (vec2 x 1.0) :n t) l [h x 3.0] m [7.0 BAD] e (list Float)
               o (if (= (mod t 4) 2) (None) (Some x)) w (Some (P :a x :v (vec2 h x) :n t))
               c (if (< (mod t 5) 2) (Lamp x) (Pair h (vec2 x 1.0))) ll [[h x] [x 2.0 x]] mm [[5.0 6.0] [7.0 BAD]]
               r (generate (rel 1.0) (fn [q] (if (= q.px.x 1) x h))) rs [(generate (rel 1.0) (fn [q] x)) r] qs [r r]
               ol (if (= (mod t 4) 2) (None) (Some l)) om (Some m)
               f [h 2.0] us (pool Float :capacity 3) g (for-each [u (pool Float :capacity 3 :init (fn [i] (+ 0.5 (float i))))] (* u x))
               ss [(generate (rel 0.5) (fn [q] (if (= q.px.x 1) BAD q.uv.x))) (generate (rel 1.0) (fn [q] q.uv.x))]]
           (generate (rel 1.0) (fn [p] {read})))"
    )
}

fn of_elements(y: &str, body: &str) -> String {
    format!(
        "(let [xs (pool Float :capacity 3 :init (fn [i] (+ 0.5 (float i))))
               z (mean (generate (rel 1.0) (fn [q] (if (< t 4) BAD (+ h q.uv.x)))) :else 0.0)]
           (for-each [x xs :index i] (let [y {y}] {body})))"
    )
}

/// All of them, each with one of the numbers in turn.
pub fn programs() -> impl Iterator<Item = String> {
    let mut bodies = Vec::new();
    for (k, read) in READ.iter().enumerate() {
        for (j, start) in STARTS.iter().enumerate() {
            bodies.push(over(TEXELS[(k + j) % TEXELS.len()], start, read));
        }
    }
    for texel in TEXELS {
        bodies.extend(OF_PARTS.map(|of| of.replace(" x", &format!(" {texel}"))));
    }
    for x in NUMBERS {
        bodies.extend(FROM_OUTSIDE.map(|read| from_outside(x, read)));
    }
    let of_an_element = [
        "(if (= (mod t 3) i) BAD (+ x h))",
        "(if (< t (+ 2 i)) BAD (+ x h))",
    ];
    for y in of_an_element {
        bodies.extend(OF_ELEMENTS.map(|body| of_elements(y, body)));
    }
    let whole = |body: &str| format!("{DEFINED}(let [t (+ (prev t 0) 1) h (float t)] {body})");
    let mut texts: Vec<String> = bodies.iter().map(|body| whole(body)).collect();
    let [rasters, reads, elements] = SWAPPED;
    let in_turn = |two: [&str; 2], of: &dyn Fn(&str) -> String| {
        let [before, after] = two.map(|body| whole(&of(body)));
        format!("{before}\n;; === swap 3\n{after}\n;; === swap 5\n{before}")
    };
    for texel in TEXELS {
        texts.extend(rasters.map(|two| in_turn(two, &|read| over(texel, "r", read))));
    }
    for x in NUMBERS {
        texts.extend(reads.map(|two| in_turn(two, &|read| from_outside(x, read))));
    }
    for y in of_an_element {
        texts.extend(elements.map(|two| in_turn(two, &|body| of_elements(y, body))));
    }
    let texts = texts.into_iter().enumerate();
    texts.map(|(k, text)| text.replace("BAD", NOT_FINITE[k % NOT_FINITE.len()]))
}
