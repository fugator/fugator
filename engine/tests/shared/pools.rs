//! Programs with pools, each for a side on which they lie (GPU-03, GPU-04), for the tests that
//! compute them in more than one way. What they give is not stated here (AGENTS.md rule 30).

/// Definitions that every program begins with.
const DEFINED: &str = "(defrecord Dot (x Float) (n Int) (up Bool))
(defop squared [(x Float)] -> Float (* x x))
(defop risen [(d Dot)] -> Dot (with d :x (+ d.x 0.25) :up (not d.up)))
(defop summed [(x Float)] -> Float (let [s (+ (prev s 0.0) x)] s))
(defop signed [(up Bool) (n Int)] -> Int (if up n (- n)))
(defenum Mood (Calm) (Up Float) (Turn Int Dot))
(defenum Way (Bare) (With Mood))
(defenum Step (Rest) (Go Float))
(defop one [(xs (List Int))] -> Int 1)
(defop ticks [(k Int)] -> Int (let [n (+ (prev n 0) 1)] (if (= (mod n k) 0) 0 n)))
";

/// Names that every program binds beside its pools: the tick, a `Float` that changes, a list whose
/// length the text shows, and one that grows.
const OUTSIDE: &str =
    "t (+ (prev t 0) 1) h (* 0.25 (float t)) three [0.5 h 2.0] some (range (mod t 3))";

/// The pools: of numbers that stay, that come and go, that a full ring replaces, of records and of colours.
/// `SIDE` is what says where a pool lies; one of colours always lies on the CPU.
const POOLS: &str = "xs (pool Float :capacity 5 :init (fn [i] (- 1.5 (float i))) SIDE)
  ns (pool Int :capacity 4 :init (fn [i] (* i i)) SIDE)
  born (append (filter (for-each [x (prev born (pool Float :capacity 4 SIDE))] (* 0.5 x))
                       (fn [x] (not (< x 0.2))))
               (for-each [i some] (+ h (float i))))
  ring (append (prev ring (pool Int :capacity 3 :overflow :ring SIDE)) (for-each [i some] (+ i t)))
  dots (append (for-each [d (prev dots (pool Dot :capacity 4 SIDE))] (risen d))
               (for-each [i some] (Dot :x h :n i :up (= i 1))))
  lights (append (filter (for-each [c (prev lights (pool Color :capacity 4 SIDE))] (* 0.7 c)) (fn [c] (< 0.2 c.g)))
                 (for-each [i some] (rgb h 0.7 (* 0.1 (float i)))))
  lamps (pool Color :capacity 3 :domain :cpu :init (fn [i] (rgb (float i) 0.1 0.7)))";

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
    "(+ (sin (* x 9.0)) (* (exp (- h)) (prev x 0.0)))",
    "(let [v (+ (* 0.5 (prev v 1.0)) (noise2 (vec2 x h) :seed i))] (pow (abs v) (atan2 x h)))",
    "(fold x (bounded three 3) (fn [a y] (if (< a y) y (- a y))))",
    "(reset-when (= (mod t 3) i) (let [v (+ (prev v 0.0) x)] v))",
    "(< x h)",
    "(+ i (if (< x h) 1 0))",
    "(Dot :x x :n i :up (< x h))",
    "(prev (* x h) 0.5)",
    "(reset-when (= (mod t 3) i) (iterate (Dot :x x :n i :up true) 3 (fn [d k] (if (< d.x h) (risen d) d))))",
    "(every-when (= (mod t 2) 0) (+ x h))",
    "(every 3 (let [n (+ (prev n 0) 1)] n))",
    "(every-when (= (mod t 3) i) (if (entered?) 1 (ticks 2)))",
    "(if (entered?) h (* 0.5 x))",
    "(if (< (mod t 4) 2) (if (entered?) 7 (ticks 5)) (let [n (- (prev n 0) 2)] n))",
    "(if (< x h) (every 2 (if (entered?) t (ticks 4))) 0)",
    "(reset-when (= (mod t 4) i) (summed x))",
    "(reset-when (< x h) (if (entered?) x (summed x)))",
    "(let [low (if (< x h) :low :high)] (if (= low (prev low :low)) (ticks 9) 0))",
    "(let [m (match (prev m (Calm))
               ((Calm) (Up x))
               ((Up y) (if (< y h) (Calm) (Turn i (Dot :x h :n t :up true))))
               ((Turn k d) (if (< k t) (Up d.x) (Calm))))]
       (match m ((Calm) 0.0) ((Up y) y) ((Turn k d) (+ d.x (float k)))))",
    "(match (iterate (Calm) 3 (fn [m k] (if (< i 1) (Calm) (Up (/ x (float i))))))
       ((Calm) h) ((Up y) y) ((Turn k d) d.x))",
    "(= (Go 1.0) (if (< t 3) (Rest) (Go (summed 0.5))))",
    "(match (if (< t 3) (Bare) (With (if (< (ticks 99) 2) (Calm) (Up (summed x)))))
       ((With (Up y)) y) ((With m) 1.0) ((Bare) 0.0))",
    // An `Option` in a cell, and the second argument of `or-else`, which counts in every tick.
    "(let [o (if (< x h) (if (= (mod t 3) i) (None) (Some x)) (prev o (Some 0.5)))] (or-else o (float (ticks 9))))",
    "(let [o (if (< (mod t 4) i) (None) (Some (if (< x h) (Go x) (Rest))))]
       (match (prev o (Some (Go 0.5)))
         ((Some (Go y)) (if (= o (Some (Go y))) y (- y))) ((Some (Rest)) 3.0) ((None) h)))",
    "(let [n (+ (prev n 0) i)] (one (for-each [k (range 2)] (+ n k))))",
    "(sum (if (< (mod t 3) i) (range 2) (range (ticks 9) :max 4)))",
    "(xfade (if (< x h) (Calm) (Up x))
       ((Calm) (float (ticks 9))) ((Up y) (if (entered?) 1.0 y)) ((Turn k d) d.x))",
    "(xfade (if (< x h) (Calm) (Up x)) :inactive :reset
       ((Calm) (float (ticks 9))) ((Up y) (summed y)) ((Turn k d) d.x))",
    "(match (if (< x h) (Calm) (Up x))
       ((Calm) (every 2 (if (entered?) 0.25 h))) ((Up y) (if (entered?) h y)) ((Turn k d) d.x))",
    "(rising (< x h))",
    "(became? (if (< x h) (Calm) (Up x)) Up)",
    "(if (became? (if (= (mod t 3) i) (Turn i (Dot :x x :n t :up true)) (Up x)) Turn) (ticks 9) i)",
    "(reset-when (= (mod t 4) 3) (became? (if (< x h) (With (Calm)) (Bare)) With))",
    "(if (< (mod t 4) 3) (if (falling (< h (+ x 1.0))) (ticks 9) 0) 7)",
    "(changed? (Dot :x (if (< x h) x h) :n i :up (= (mod t 3) i)))",
    "(if (changed? (if (< x h) (Up x) (Turn i (Dot :x x :n t :up true)))) t i)",
    "(reset-when (= (mod t 3) i) (if (first?) x h))",
    "(smooth (* x h) 0.05)",
    "(let [d (smooth (vec2 (* -0.0 x) (if (< t 3) x h)) (seconds (+ tick-dt tick-dt)))] (+ d.x d.y))",
    "(if (< x h) (smooth x (- h 0.5)) 0.5)",
    "(smooth (* x (float t)) (- h 0.5))",
    "(every-when (= (mod t 3) i) (smooth (* x (float t)) 0.05))",
    "(every-when (< x (float (mod t 3))) (every-when (= (mod (+ t i) 2) 0) (smooth (+ x (float t)) h)))",
    "(let [d (smooth (vec2 (* -0.0 x) (float t)) (if (< x h) (* 0.1 h) 0.0))] (+ d.x d.y))",
    // What an operator over a whole vector gives still says that the state behind the vector was computed.
    "(let [d (- (smooth (vec2 x (float t)) 0.1))] (+ d.x d.y))",
    "(let [d (* (let [q (+ (prev q (vec2 0.0)) (vec2 x 1.0))] q) 0.5)] (+ d.x d.y))",
    "(let [d (min (every-when (= (mod t 3) i) (vec3 x h (float t))) (vec3 h))] (+ d.x d.z))",
    "(ease-in (- 1.5 x))",
    "(+ (ease-out x) (ease-in-out (* 0.5 x)))",
    // A time that a loop replaces.
    "(if (= (iterate (seconds 1.0) 2 (fn [y i] (seconds 2.0))) (seconds 2.0)) x h)",
    // The weights of an `xfade` with a `:time`: of each element its own, also in an `every-when`, whose
    // runs are the ticks there, and gone after a `reset-when`.
    "(xfade (if (< x h) (Calm) (Up x)) :time 0.06
       ((Calm) (float (ticks 9))) ((Up y) (if (entered?) 1.0 (+ y (prev y 0.0)))) ((Turn k d) d.x))",
    "(xfade (if (= (mod (+ t i) 3) 0) (Calm) (if (< x h) (Up x) (Turn i (Dot :x h :n t :up true))))
       :time (* 0.05 x) :inactive :reset
       ((Turn k d) (if (entered?) d.x (float k))) ((Calm) (summed 0.5)) ((Up y) y))",
    "(xfade (if (= (mod (+ t i) 3) 0) (Calm) (if (< x h) (Up x) (Turn i (Dot :x h :n t :up true))))
       :time 0.05 ((Up y) y) (_ h))",
    "(xfade (if (< x h) (Bare) (With (if (< (mod t 5) i) (Calm) (Up x)))) :time 0.1
       ((With (Up y)) y) ((With (Calm)) h) (_ 2.0))",
    "(let [v (xfade (if (< (mod t 5) i) (Rest) (Go x)) :time 0.1
              ((Rest) (vec2 x h)) ((Go y) (vec2 y 1.0)))]
       (- v.x v.y))",
    "(if (< (mod t 4) 2) (xfade (if (< x h) (Rest) (Go h)) :time 0.1 ((Rest) 1.0) ((Go y) y)) x)",
    "(reset-when (= (mod t 4) i) (xfade (if (< (mod t 5) i) (Rest) (Go x)) :time 0.1 ((Rest) h) ((Go y) y)))",
    "(every-when (= (mod (+ t i) 2) 0)
       (xfade (if (< (mod t 5) i) (Rest) (Go x)) :time 0.1 ((Rest) h) ((Go y) y)))",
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
    // The cell of a name holds all of it, and a `prev` can look back at one field (LET-07, PREV-02).
    "(if (prev d.up true) (prev d.x h) (float (prev d.n t)))",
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
    "(if (< (mod t 4) 2) (for-each [x born] (+ x (prev x 0.0))) born)",
    "(reset-when (= (mod t 3) 2) (for-each [x born] (summed x)))",
    "(every-when (= (mod t 2) 0) (for-each [n ring] (+ n (ticks 5))))",
    "lights",
];

/// What reads a pool for each texel of a raster.
const IN_A_RASTER: &[&str] = &[
    "(sum xs)",
    "(max-of xs :else p.uvw.x)",
    "(max-of ring :else p.px.x)",
    "(+ (count born) p.px.x)",
    "(count (filter dots (fn [d] (if d.up true (< p.uvw.x 0.5)))))",
    "(min-of (for-each [x (if (< p.px.x 1) xs born) :index i] (+ x (float i))) :else 0.5)",
    // What an aggregate over a pool of colours on the GPU gives has the digits of a colour there (RASTER-50),
    // over one on the CPU it has all.
    "(* 0.3 (sum lights))",
    "(* 0.3 (sum lamps))",
    "(let [q (mean lights :else (rgb 0.1 0.2 0.3))] (* q.g q.b))",
    "(let [q (mean lamps :else (rgb 0.1 0.2 0.3))] (* q.g q.b))",
    "(let [q (sum (for-each [x xs] (rgb x 0.1 0.7)))] (* q.g q.b))",
    "(let [q (sum (filter lights (fn [c] (< c.b 0.05))))] q.g)",
    "(let [q (sum (if (< p.px.x 1) lights (for-each [c lights] (* 0.3 c))))] q.g)",
    // Beyond that where no texel needs it, and over a pool on the CPU.
    "(if (< p.px.x 9) h (let [q (sum (for-each [c lights] (+ 65000.0 c)))] q.r))",
    "(let [q (sum (for-each [c lamps] (+ 65000.0 c)))] (/ q.r 7.0))",
];

/// What goes over a pool of colours. Its sum on the GPU has other digits than on the CPU (RASTER-50).
const OF_COLOURS: &[&str] = &[
    "(for-each [c lights] (* 0.3 (+ c (sum lights))))",
    "(for-each [c lights] (shift-hue (gradient-map c.g c (rgb h 0.2 0.1)) h))",
    "(for-each [x xs] (let [q (mean lights :else (rgb 0.1 0.2 0.3)) s (sum lamps)] (* x q.g s.b)))",
];

/// Bodies of a `for-each` over floats that go up from 0.0, each before and after a swap that changes
/// what an element computes: what no one read before is read now, a branch has another one in it, a
/// condition stands in another that keeps it from numbers that are not finite, a keyword has another
/// name, a `for-each` in it is gone, which had elements or none.
const SWAPPED: &[[&str; 2]] = &[
    [
        "(let [y (if (< x 1.0) 1 2)] (if (< x 5.0) 0 y))",
        "(let [y (if (< x 1.0) (if (entered?) 10 11) 2)] (if (< x 5.0) y 0))",
    ],
    [
        "(let [y (if (< x h) (summed x) (if (entered?) h x))] (if (< i 1) y h))",
        "(let [y (if (< x h) (summed x) (if (entered?) 7.0 x))] (if (< i 1) h y))",
    ],
    [
        "(if (< 0.0 x) (if (< (/ 1.0 x) 1.0) (let [n (+ (prev n 0) 1)] n) 1) 0)",
        "(if (< 0.0 x) (if (< (/ 1.0 x) 0.75) (let [n (+ (prev n 0) 2)] n) 1) 0)",
    ],
    [
        "(let [n (every-when (< (mod (+ t i) 3) 1) t)] (if (< x 1.0) 0 n))",
        "(let [n (every-when (< (mod (+ t i) 3) 1) t)] (if (< x 1.0) n 0))",
    ],
    // In one element.
    [
        "(if (< x 1.0) (every-when (< (mod (+ t i) 3) 1) t) i)",
        "(if (< x 1.0) (every-when (< (mod (+ t i) 3) 1) (+ t 1)) i)",
    ],
    [
        "(let [k (if (< (mod (+ t i) 3) 1) :low :high)] (if (= k (prev k :mid)) 1 2))",
        "(let [k (if (< (mod (+ t i) 3) 1) :deep :high)] (if (= k (prev k :mid)) 1 2))",
    ],
    [
        "(let [n (+ (prev n 0) (fold 0 (range 2) (fn [a k] (+ a (+ k i)))))] n)",
        "(let [n (+ (prev n 0) (fold 0 (range 2) (fn [a k] (- a (+ k i)))))] (- n))",
    ],
    ["(count (for-each [k (range 2)] k))", "i"],
    ["(one (for-each [k (range 2)] k))", "i"],
    ["(sum (for-each [k (range 0)] k))", "i"],
    ["(sum (for-each [k (range (- 2 t) :max 4)] k))", "i"],
    [
        "(sum (for-each [k (filter (range 3) (fn [k] (< k i)))] k))",
        "(+ i (sum (for-each [k (filter (range 3) (fn [k] (< k i)))] (* 2 k))))",
    ],
    [
        "(if (< t i) (sum (for-each [k (range 3)] k)) 0)",
        "(if (< t i) 1 0)",
    ],
    [
        "(let [n (+ (prev n 0) i)] (one (for-each [k (range 2)] (+ n k))))",
        "(let [n (+ (prev n 7) i)] n)",
    ],
    // The weights go on, also where no one reads what they give, or are gone with their `:time`.
    [
        "(xfade (if (< (mod t 3) i) (Rest) (Go x)) :time 0.1 ((Rest) h) ((Go y) y))",
        "(xfade (if (< (mod t 3) i) (Rest) (Go x)) :time 0.2 ((Go y) (* 2.0 y)) ((Rest) 1.0))",
    ],
    [
        "(let [m (xfade (if (< (mod t 3) i) (Rest) (Go x)) :time 0.1 ((Rest) h) ((Go y) y))] h)",
        "(let [m (xfade (if (< (mod t 3) i) (Rest) (Go x)) :time 0.1 ((Rest) h) ((Go y) y))] m)",
    ],
    [
        "(xfade (if (< (mod t 3) i) (Rest) (Go x)) :time 0.1 ((Rest) h) ((Go y) y))",
        "(xfade (if (< (mod t 3) i) (Rest) (Go x)) ((Rest) h) ((Go y) y))",
    ],
];

/// Programs in whose third tick such a changed body takes over, and two ticks later the one before it
/// again, with their pool on this side.
pub fn swapped(side: &str) -> impl Iterator<Item = String> {
    let version = move |body: &str| {
        format!(
            "{DEFINED}(let [{OUTSIDE} up (pool Float :capacity 3 {side} :init (fn [i] (float i)))]
  (for-each [x up :index i] {body}))"
        )
    };
    SWAPPED.iter().map(move |bodies| {
        let [before, after] = bodies.map(version);
        format!("{before}\n;; === swap 2\n{after}\n;; === swap 4\n{before}")
    })
}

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
    with_the_pools(side, all)
}

/// What the bodies of [`HEARD`] read: ports of an island that sends in every tick, from its fifth one on
/// and in every third; a Control and a trigger.
const PORTS: &str =
    "(defisland i :tick 60 :out [(o Float :init 0.5) (late Int :init 2) (e (Events Int))]
  (let [u (+ (prev u 0) 1) a (if (< 4 u) (do (send u -> late) 1) 0)
        b (if (= (mod u 3) 0) (do (send u -> e) 1) 0)]
    (send (/ 1.0 (float u)) -> o)))
(Control c :default 0.5)
(Trigger go)
(defenum Step (Rest) (Go Float))
(defop heard [(x Float)] -> Float (+ (* x (port i o)) (control c)))
(defop float-of [(x Float)] -> Float x)
(defop int-of [(n Int)] -> Int n)
(defop kept [(k Int)] -> Int (let [n (+ (prev n (port i late)) k)] n))
";

/// The script of such a program ([`fugator::Recording::of_block`]).
const SCRIPT: &str = "
;; @ 2 go
;; @ 3 c 0.25
;; @ 5 go
;; @ 9 c 0.75";

/// Bodies of a `for-each` that read what comes from outside the island (PORT-04, PORT-05, SRC-20). The
/// element is `x`, and the elements move up. An operator says which type a body has: without the types of
/// ports the model does not see it.
const HEARD: &[&str] = &[
    "(float-of (* x (port i o)))",
    "(int-of (+ i (port i late)))",
    "(heard x)",
    "(if (fired? go) (- x) (heard (control c)))",
    "(let [n (+ (prev n 0) (count (port i e)))] n)",
    "(reset-when (fired? go) (let [v (float-of (+ (prev v x) (port i o)))] v))",
    "(every-when (< x (control c)) (int-of (+ (port i late :init 3) i)))",
    "(if (< x (control c)) (kept i) (int-of (port i late)))",
    "(prev (int-of (port i late)) i)",
    "(fold x (range 3) (fn [a k] (float-of (+ a (* (control c) (float k))))))",
    "(int-of (port i late :init (if (< 1 2) (port i late) 5)))",
    // The ticks of an `every-when`, where a `reset-when` takes away what has passed, and with it the weights and what
    // a `smooth` holds.
    "(reset-when (= (mod t 5) i) (every-when (= (mod (+ t i) 2) 0) (every-when (= (mod t 3) 0)
       (xfade (if (< (mod t 4) i) (Rest) (Go x)) :time 0.2 ((Rest) (float-of (port i o))) ((Go y) y)))))",
    "(every-when (= (mod (+ t i) 2) 0) (reset-when (= (mod t 5) i) (every-when (= (mod t 3) 0)
       (xfade (if (< (mod t 4) i) (Rest) (Go x)) :time 0.2 ((Rest) (float-of (port i o))) ((Go y) y)))))",
    "(reset-when (= (mod t 5) i) (every-when (= (mod (+ t i) 2) 0) (smooth (+ x (float t)) 0.05)))",
    "(every-when (= (mod (+ t i) 2) 0) (reset-when (= (mod t 5) i) (smooth (+ x (float t)) (* 0.05 (float i)))))",
];

/// Every program whose elements read that. Each has a script.
pub fn heard(side: &str) -> impl Iterator<Item = String> {
    HEARD.iter().map(move |body| {
        format!(
            "{PORTS}(let [t (+ (prev t 0) 1)
  up (append (for-each [x (prev up (pool Float :capacity 3 {side}))] (+ x 0.25)) (if (< t 5) [0.0] []))]
  (for-each [x up :index i] {body})){SCRIPT}"
        )
    })
}

/// Every program that reads a pool on the GPU for each texel of a raster of 3 by 1, and those of
/// [`OF_COLOURS`].
pub fn in_a_raster() -> impl Iterator<Item = String> {
    let all = IN_A_RASTER.iter();
    let all = all.map(|body| format!("(generate (vox 3 1 1) (fn [p] {body}))"));
    let all = all.chain(OF_COLOURS.iter().map(|text| text.to_string()));
    with_the_pools(":domain :gpu", all)
}

fn with_the_pools(side: &str, all: impl Iterator<Item = String>) -> impl Iterator<Item = String> {
    let pools = POOLS.replace("SIDE", side);
    all.map(move |last| format!("{DEFINED}(let [{OUTSIDE}\n  {pools}]\n  {last})"))
}
