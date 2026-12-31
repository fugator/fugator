//! Islands in the clock of samples whose ticks are computed as a kernel, many one after the other (`Blocks::samples`): a
//! program gives what it gives without that. What that is, is not stated here (AGENTS.md rule 30).

use std::time::Duration;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};

/// Without the kernels of samples, all else as ever.
const WALKED: Blocks = Blocks {
    from: 256,
    threads: 1,
    for_a_part: 1,
    rounds: 16,
    stands: true,
    samples: false,
    ahead: true,
    beside: Duration::ZERO,
    apart: Duration::MAX,
};

const AT_ONCE: Blocks = Blocks {
    samples: true,
    ..WALKED
};

/// The operators that the bodies call.
const DEFOPS: &str = "\
(defrecord Grain (id Int) (left Float))
(defrecord Point (at Duration) (size Float))
(Sound gong :file \"gong.wav\")
(defop saw [(freq Float)] -> Float
  (let [ph (fract (+ (prev ph 0.0) (/ freq tick-rate)))] (- (* 2.0 ph) 1.0)))
(defop low [(x Float) (a Float)] -> Float
  (let [y (+ (prev y 0.0) (* a (- x (prev y 0.0))))] y))
(defop voice [(f Float) (gate Bool)] -> Float
  (let [env (if gate (min 1.0 (+ (prev env 0.0) 0.01)) (* 0.99 (prev env 0.0)))]
    (* env (low (saw f) 0.2))))
(defop count-up [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop pair [(x Float)] -> Vec2 (let [v (+ (* 0.9 (prev v (vec2 0.0 1.0))) (vec2 x (* x x)))] v))
";

/// Clips that compute (LINE-40). They stand only where a body reads them: with a `reset-when` and an `every-when` beside
/// them the model leaves open what a program gives (box `fn-flow`).
const LINE: &str = "\
(Control wert :default 0.75)
(Timeline line
  (Track a (Clip (fn [z] (* (control wert) (seconds z))) 0:00.01 :from 0.5 :until 0.06)
           (Clip (fn [z] (sin (* 900.0 (seconds z)))) 0:00.03 :until 0:00.09 :fade-in 0.02 :fade-out 0.03))
  (Track b (Clip (fn [z] (+ z z)) 0:00.02 :until 0.05)))
";

/// What stands above a program with this body.
fn above(body: &str) -> String {
    match body.contains(" line.") {
        true => format!("{DEFOPS}{LINE}"),
        false => DEFOPS.to_string(),
    }
}

/// An island with this body, whose value it sends as an event of each tick, and `main`, which shows them all. The island
/// reads an event that `main` sends every so many ticks, if it does, and a value of an island with a slow clock.
fn island(clock: &str, body: &str, taps: usize) -> String {
    let (counts, taps) = match taps {
        0 => ("0", String::new()),
        _ => (
            "(count (port main tap :read :all))",
            format!("(when (= (mod q {taps}) 0) (send 1 -> tap))"),
        ),
    };
    let shows = match body.contains("-> time") {
        true => "(vec2 (seconds (port klang time)) (seconds (- now (port klang point :init now))))",
        false => "(vec2 e (port klang last))",
    };
    format!(
        "{}(AudioOut boxen)
(defisland slow :tick 30 :out [(w Float :init 0.5) (span Duration :init (seconds 0.25))]
  (let [c (+ (prev c 0.0) 0.37)] (send (fract c) -> w) (send (seconds c) -> span)))
(defisland klang {clock} :in [(w Float :from slow)]
  :out [(all (Events Float)) (last Float :init 0.0) (time Duration :init (seconds 0.0)) (point ShowTime)]
  (let [n (+ (prev n 0) (+ 1 {counts})) x (- (fract (* (float n) 0.0317)) 0.5) t (saw 310.0)
        out {body}]
    (do (send out -> all) (when (> x -0.2) (send (* 0.5 out) -> last)) (output boxen out))))
(let [q (+ (prev q 0) 1)] (do {taps}
  (for-each [e (port klang all)] {shows})))",
        above(body)
    )
}

/// In a block that fits the ticks of `main` and in some that do not.
const CLOCKS: [&str; 3] = [
    ":tick 6000 :block 100",
    ":tick 44100 :block 441",
    ":tick 4800 :block 20",
];

/// The same with fewer ticks.
const SLOW: [&str; 3] = [
    ":tick 3000 :block 50",
    ":tick 2400 :block 20",
    ":tick 3000 :block 64",
];

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

fn both_ways(text: &str, ticks: usize) -> Outcome {
    let program = Program::new(text);
    let recording = Recording::of_block(text, ticks);
    let walked = run_in_blocks(&program, &recording, WALKED);
    let at_once = run_in_blocks(&program, &recording, AT_ONCE);
    assert_eq!(shown(&at_once), shown(&walked), "{text}");
    walked
}

const BODIES: &[&str] = &[
    "x",
    "(voice 220.0 (< x 0.2))",
    "(+ (voice 220.0 (< x 0.2)) (voice 330.0 (> x 0.1)))",
    // State that a condition takes away.
    "(reset-when (> x 0.48) (low t 0.1))",
    "(reset-when (> x 0.48) (float (count-up)))",
    // A branch computes only where it is taken, and what stands in it holds on.
    "(if (> x 0.0) (let [c (+ (prev c 0.0) 1.0)] c) (let [d (+ (prev d 0.0) t)] d))",
    "(cond ((> x 0.3) (let [c (+ (prev c 0.0) 1.0)] c)) ((> x 0.0) t) :else (if (entered?) 1.0 0.0))",
    "(if (entered?) 1.0 0.0)",
    "(reset-when (> x 0.4) (if (entered?) 1.0 0.0))",
    "(reset-when (> x 0.4) (if (> x 0.45) (if (entered?) 1.0 0.5) 0.0))",
    // What runs only now and then.
    "(every-when (> x 0.4) t)",
    "(every-when (> x 0.4) (float (count-up)))",
    "(every-when (> x 0.4) (if (entered?) 1.0 0.0))",
    "(every-when (> x 0.4) tick-rate)",
    "(every-when (< t 0.0) (every-when (> x 0.0) (float (count-up))))",
    "(if (> x 0.2) (every-when (> t 0.0) x) 0.0)",
    "(reset-when (> x 0.45) (every-when (> t 0.0) (float (count-up))))",
    "(if (pulse-every 7) 1.0 0.0)",
    "(reset-when (> x 0.45) (if (pulse-every 5) x 0.0))",
    "(if (> x 0.0) (if (pulse-every 5) x 0.0) 1.0)",
    "(every-when (pulse-every 16) x)",
    // Chance and the like.
    "(random)",
    "(random 3)",
    "(- (random 1 n) (random 2 n))",
    "(float (hash n 4))",
    "(noise2 (vec2 x t))",
    "(noise2 (vec2 x t) :seed 5)",
    "(noise3 (vec3 x t 0.5) :seed 5)",
    // Vectors and records.
    "(let [v (pair x)] (+ v.x v.y))",
    "(length (pair x))",
    // Whole numbers.
    "(float (mod n 17))",
    "(float (let [m (mod (+ (* 5 (prev m 1)) 3) 64)] m))",
    "(float (clamp (- n 900) -5 5))",
    "(float (round-int (* 10.0 x)))",
    // The functions.
    "(+ (sin x) (cos t) (tan x) (exp x) (abs t) (sqrt (abs x)) (floor t) (ceil x) (round t))",
    "(+ (atan2 x t) (pow (abs x) 0.3) (asin x) (acos t) (atan x) (log (+ 1.0 (abs x))))",
    "(clamp (* 3.0 t) -0.5 x)",
    "(mix t x 0.25)",
    "(smoothstep -0.3 0.3 x)",
    "(select (> x 0.0) x t)",
    // What is not finite does not come into a cell nor out of an island.
    "(low (/ 1.0 (- x x)) 0.1)",
    "(low (/ x (max 0.0 t)) 0.1)",
    "(/ x (max 0.0 t))",
    "(sqrt x)",
    "(let [q (+ (prev q 1.0) (/ x (max 0.0 t)))] q)",
    "(if (> x 0.0) (/ 1.0 0.0) x)",
    "(let [g (* 1.5 (prev g 1.0))] g)",
    // Operators with state.
    "(smooth t 0.01)",
    "(let [p (prev x 0.0) q (prev p 0.0)] (- p q))",
    // What comes from another island.
    "(low t w)",
    "(every-when (> x 0.4) (smooth t 0.01))",
    "(every-when (= (mod n 3) 0) (smooth (float n) 0.1))",
    "(every-when (pulse-every 5) (smooth t x))",
    "(reset-when (> x 0.45) (every-when (= (mod n 3) 0) (smooth x 0.01)))",
    "(if (> w 0.5) (let [c (+ (prev c 0.0) w)] c) 1.0)",
    "(if (changed? (> x 0.0)) 1.0 0.0)",
];

/// Lists and what goes over them, with state for each element or without.
const LISTS: &[&str] = &[
    "(sum (for-each [f [110.0 220.0 330.0]] (saw f)))",
    "(sum (for-each [f [110.0 220.0 330.0] :key (int f)] (saw f)))",
    "(sum (for-each [k (range 6)] (voice (* 55.0 (+ 1.0 (float k))) (< x 0.2))))",
    "(sum (for-each [k (range 6)] (sin (* (float k) t))))",
    "(sum (for-each [f [110.0 220.0] g [0.3 0.5 0.7]] (* g (saw f))))",
    "(sum (for-each [f [110.0 220.0 330.0] g [0.3 0.5] :wrap true] (* g (saw f))))",
    "(sum (for-each [k (range 2) :index i] (saw (* 100.0 (float (+ i k 1))))))",
    "(sum (for-each [k [1 1 2] :key k] (saw (* 100.0 (float k)))))",
    "(sum (for-each [k [\"a\" \"b\"] :key k] (saw 100.0)))",
    "(sum (for-each [k (range 3)] (sum (for-each [j (range 2)] (saw (float (+ 50 (* 40 k) (* 90 j))))))))",
    "(sum (for-each [f [110.0 0.0 330.0]] (low (/ x f) 0.1)))",
    "(let [v (sum (for-each [k (range 3)] (pair (* 0.2 (float k)))))] (+ v.x v.y))",
    // Elements that come, go and change places.
    "(let [xs (if (> x 0.3) [110.0 220.0] [110.0])] (sum (for-each [f xs] (saw f))))",
    "(let [xs (if (> x 0.0) [110.0 220.0] [330.0 110.0])] (sum (for-each [f xs :key (int f)] (saw f))))",
    "(let [xs (if (= (mod n 200) 0) [220.0 110.0] [110.0 220.0])] (sum (for-each [f xs :key (int f)] (saw f))))",
    "(sum (for-each [j (range (mod (/ n 90) 5) :max 5)] (saw (* 100.0 (float (+ j 1))))))",
    "(sum (for-each [j (range (int (* 4.0 (abs x))) :max 4)] (saw (* 100.0 (float (+ j 1))))))",
    "(let [xs (if (< n 40) (list Float) [1.0 2.0])] (sum (for-each [y xs] (* y (saw 200.0)))))",
    // Elements beside what takes state away or stands still.
    "(reset-when (> x 0.49) (sum (for-each [f [110.0 220.0]] (saw f))))",
    "(sum (for-each [f [110.0 220.0]] (reset-when (> (* x f) 50.0) (saw f))))",
    "(sum (for-each [f [110.0 220.0]] (if (> (* x f) 50.0) (let [c (+ (prev c 0.0) f)] c) (if (entered?) 1.0 0.0))))",
    "(if (> x 0.3) (sum (for-each [f [1.0 2.0]] (let [c (+ (prev c 0.0) f)] c))) 0.0)",
    "(sum (for-each [f [110.0 220.0]] (if (entered?) 1.0 0.0)))",
    "(sum (for-each [f [110.0 220.0]] (if (pulse-every 5) f 0.0)))",
    "(sum (for-each [f [110.0 220.0]] (* f (random))))",
    "(sum (for-each [f [110.0 220.0]] (smooth (* f x) 0.02)))",
    "(sum (for-each [f [110.0 220.0]] (let [y (saw f)] (do (when (> y 0.95) (send y -> last)) y))))",
    "(sum (for-each [f [2.0 3.0]] (do (send f -> all) (send (* f x) -> all) f)))",
    // What makes one value of a list.
    "(fold 0.0 (for-each [f [110.0 220.0 330.0]] (saw f)) (fn [a b] (+ (* 0.5 a) b)))",
    "(+ (min-of (for-each [f [110.0 220.0 330.0]] (saw f)) :else 0.0) (max-of (list Float) :else x))",
    "(max-of (for-each [f [1.0 -1.0 1.0]] (/ (* f x) (max 0.0 t))) :else 0.0)",
    "(mean (for-each [f [110.0 220.0 330.0]] (saw f)) :else 0.0)",
    "(sum (for-each [f (range 11)] (/ x (float (+ f 1)))))",
    "(if (any (for-each [k (range 4)] (> x (* 0.1 (float k))))) 1.0 (sum (list Float)))",
    "(if (all (for-each [k (range 4)] (> t (* -0.1 (float k))))) 1.0 0.0)",
    "(let [ys (for-each [k (range 3)] (> (saw (* 40.0 (float (+ k 1)))) 0.0))] (if (changed? ys) 1.0 0.0))",
    "(let [v (sum (for-each [k (filter (range 3) (fn [k] (> x 0.45)))] (vec2 x t)))] (+ v.x v.y))",
    // What makes another list of one.
    "(sum (filter (for-each [f [110.0 220.0 330.0]] (saw f)) (fn [y] (> y x))))",
    "(float (count (filter (range 9) (fn [k] (> (* 0.1 (float k)) x)))))",
    "(sum (bounded (for-each [f [1.0 2.0]] (float (count-up))) (mod (/ n 50) 3)))",
    "(or-else (at [1.0 2.0 3.0] (mod n 5)) 0.5)",
    "(or-else (at [1.0 2.0 3.0] (- (mod n 9) 4) :edge :wrap) 0.5)",
    "(or-else (at [1.0 2.0 3.0] (- (mod n 9) 4) :edge :clamp) 0.5)",
    "(+ (or-else (first (for-each [f [110.0 220.0]] (saw f))) 0.5) (or-else (last (list Float)) x))",
    // An element counts on, whoever looks at it.
    "(or-else (at (for-each [f [1.0 2.0]] (float (count-up))) (mod n 3)) 0.5)",
    "(float (count (for-each [f [1.0 2.0]] (count-up))))",
    "(fold 0.0 (for-each [f [1.0 2.0]] (float (count-up))) (fn [a b] (if (> b 90.0) b x)))",
    "(sum (filter (for-each [f [1.0 2.0]] (float (count-up))) (fn [y] (> x 0.0))))",
    "(max-of (filter (for-each [f [1.0 2.0]] (float (count-up))) (fn [y] (> x 0.3))) :else (float (count-up)))",
    "(if (contains? (for-each [f [1 2]] (count-up)) (+ (count-up) 0)) 1.0 0.0)",
    "(sum (if (contains? (range (mod (/ n 70) 4) :max 4) (mod n 7)) [x x] [3.0 x x]))",
    "(sum (for-each [f [1.0 2.0] g (for-each [h [3.0 4.0 5.0]] (float (count-up)))] f))",
    "(float (count (for-each [f [2.0 3.0]] (do (send (* f x) -> all) 1))))",
    "(fold 0.0 (for-each [f [2.0 3.0]] (do (send (* f x) -> all) f)) (fn [a b] x))",
    "(sum (filter (for-each [f [2.0 3.0]] (do (send (* f x) -> all) f)) (fn [y] (> y 9.0))))",
    // Lists in cells.
    "(reset-when (= (mod n 90) 0)
       (let [xs (append (append (list Float) (bounded (prev xs (list Float)) 8)) [x])] (sum xs)))",
    "(sum (let [vs (fold (prev vs [0.5]) (port main tap :read :all) (fn [a e] (if (> (count a) 5) [0.25] (append a [0.75]))))] vs))",
    "(sum (let [xs (for-each [y (prev xs [1.0 2.0])] (+ y 0.01))] xs))",
    "(let [xs (append (append (list Float) (for-each [y (filter (prev xs [0.0]) (fn [y] (< y 3.0)))] (+ y 0.01)))
                (if (= (mod n 100) 0) [0.5] (list Float)))] (+ (float (count xs)) (sum xs)))",
    "(let [gs (append (append (list Grain) (filter (for-each [g (prev gs (list Grain))] (with g :left (- g.left 0.01)))
                                                   (fn [g] (> g.left 0.0))))
                (if (= (mod n 70) 0) [(Grain :id n :left 1.5)] (list Grain)))]
       (sum (for-each [g gs :key g.id] (* g.left (saw 300.0)))))",
    "(let [vs (fold (prev vs [0.5]) (port main tap :read :all) (fn [a e] (if (> (count a) 3) [0.25] (append a [0.75]))))]
       (sum (for-each [v vs] (* v (saw 200.0)))))",
    // In an every-when the list grows, whatever the other samples do.
    "(+ (every-when (= (mod n 110) 0) (sum (let [xs (append (append (list Float) (prev xs (list Float))) [x])] xs))) (sum (for-each [f [1.0 2.0]] (low (* f x) 0.1))))",
    // One of its own for each element.
    "(sum (for-each [k (range 3)]
       (sum (let [xs (append (append (list Float) (filter (prev xs [0.5]) (fn [y] (> y (* 0.2 (float k)))))) (if (= (mod n (+ 50 k)) 0) [x] (list Float)))] xs))))",
    // Lists of lists.
    "(let [zs (for-each [k (range 3)] (for-each [j (range (- 3 k) :max 3)] (+ (float (count-up)) (float (* k j)))))] (sum (for-each [z zs] (sum z))))",
    "(let [zs (for-each [k (range 3)] (filter [1.0 2.0 x] (fn [y] (> y (* 0.5 (float k))))))] (sum (for-each [z zs] (+ (float (count z)) (sum z)))))",
    "(sum (for-each [z (let [zs (for-each [k (range (+ 1 (mod (/ n 130) 2)) :max 3)] [x (float k)])] (prev zs [[1.0] [2.0 3.0]]))] (sum z)))",
    // More than a sample has at once.
    "(sum (for-each [f (range 70)] (let [c (+ (prev c 0) f)] (float c))))",
];

/// Times, which a program computes with, keeps in cells and lists, compares and sends. Some are beyond their bounds.
const TIMES: &[&str] = &[
    "(seconds (seconds x))",
    "(seconds (seconds n))",
    "(cycle now (seconds 0.01))",
    "(cycle (- now (seconds 5.0)) (seconds (+ 0.01 (* 0.001 x))))",
    "(cycle (seconds x) (seconds 0.013))",
    "(cycle now (seconds x))",
    "(sin (* 2000.0 (cycle now (seconds 1))))",
    "(cycle (+ now (seconds 30000000) (seconds 30000000)) (seconds 0.01))",
    "(seconds (- (+ now (seconds 30000000) (seconds 30000000)) now))",
    "(seconds (- (seconds x)))",
    "(seconds (- (seconds 0.05) (seconds x) tick-dt))",
    "(seconds (+ tick-dt (seconds x) (seconds t)))",
    "(seconds (seconds (* 1000000000.0 (float n))))",
    "(seconds (+ (seconds (* 1000000.0 (float n))) (seconds (* 1000000.0 (float n)))))",
    "(seconds (- (seconds (* -1000000.0 (float n))) (seconds (* 1000000.0 (float n)))))",
    "(seconds (seconds (/ x (max 0.0 t))))",
    "(let [c (+ (prev c (seconds 0.0)) tick-dt)] (seconds c))",
    "(let [c (+ (prev c (seconds x)) (seconds (* t (seconds tick-dt))))] (seconds c))",
    "(let [c (+ (prev c now) (seconds x))] (seconds (- c now)))",
    "(let [m now] (seconds (- m (prev m (- m (seconds 1.0))))))",
    "(let [c (if (> x 0.4) (seconds 0.0) (+ (prev c (seconds 0.0)) tick-dt))] (seconds c))",
    "(let [c (reset-when (> x 0.49) (let [d (+ (prev d (seconds 0.0)) tick-dt)] d))] (seconds c))",
    "(let [s (every-when (= (mod n 70) 1) now)] (seconds (- now s)))",
    "(seconds (every-when (= (mod n 9) 1) (seconds x)))",
    "(seconds (if (> x 0.4) (seconds 0.0) (seconds 0.02)))",
    "(seconds (+ (if (> x 0.4) (seconds 0.0) (seconds 0.02)) (seconds t)))",
    "(if (< (seconds x) (seconds 0.1)) 1.0 0.0)",
    "(if (= (seconds x) (- (seconds (- x)))) 1.0 0.0)",
    "(if (>= now (+ now (seconds x))) 1.0 0.0)",
    "(if (<= (seconds x) (seconds t)) (if (> (seconds x) (seconds -0.3)) 1.0 0.5) 0.0)",
    "(seconds (clamp (seconds x) (seconds -0.1) (seconds 0.1)))",
    "(seconds (min (seconds x) (max (seconds t) (seconds 0.1))))",
    "(float (mod (hash (seconds x)) 1000))",
    "(float (mod (hash now 3) 1000))",
    "(if (changed? (seconds (float (/ n 50)))) 1.0 0.0)",
    "(if (changed? (if (> x 0.0) (seconds 1.0) (seconds 2.0))) 1.0 0.0)",
    "(seconds (or-else (at [(seconds 0.0) (seconds x)] (mod n 3)) tick-dt))",
    "(seconds (fold (seconds 0.0) [0.1 0.2 x] (fn [a e] (+ a (seconds e)))))",
    "(let [ps (for-each [p (prev ps [(Point :at (seconds 0.0) :size x)])] (with p :at (+ p.at tick-dt)))]
       (sum (for-each [p ps] (* p.size (seconds p.at)))))",
    "(sum (for-each [k [3 1 2] :key k] (let [c (+ (prev c (seconds (float k))) tick-dt)] (cycle c (seconds 0.01)))))",
    "(do (when (> x 0.3) (send (seconds x) -> time)) (when (= (mod n 30) 1) (send now -> point)) x)",
    "(seconds (+ (port slow span) (seconds x)))",
    "(if (ended? gong (seconds x)) 1.0 0.0)",
    // What a clip computes, at a time of its own for each sample (LINE-40).
    "(track line.a (playhead line) :else x)",
    "(track line.a (seconds (* 0.2 (abs x))) :else t)",
    "(track line.a (seconds 0.04) :else 0.0)",
    "(* x (track line.a (+ (playhead line) (seconds x)) :else (track line.a (seconds t) :else 0.5)))",
    "(let [c (+ (prev c 0.0) (track line.a (playhead line) :else 1.0))] c)",
    "(seconds (track line.b (playhead line) :else (seconds x)))",
    "(let [k (playhead line)] (if (> x 0.0) (track line.a k :else 1.0) (cycle (track line.b k :else tick-dt) (seconds 0.01))))",
    // In loops, also as what goes from round to round.
    "(iterate x 20 (fn [a i] (+ (* 0.5 a) (seconds (seconds (* t (float i)))))))",
    "(iterate x 20 (fn [a i] (+ (* 0.5 a) (cycle now (seconds (+ 0.01 (* 0.001 (float i))))))))",
    "(seconds (iterate (seconds x) 20 (fn [a i] (+ a (seconds (* 0.001 (float i)))))))",
    "(seconds (- (iterate now 20 (fn [a i] (+ a (seconds (* x (float i)))))) now))",
    "(seconds (iterate (seconds 0.0) 20 (fn [a i] (if (> (float i) (* 40.0 x)) a (+ a tick-dt)))))",
    "(float (iterate n 20 (fn [a i] (if (< (seconds x) (seconds (* 0.02 (float i)))) (mod (* a 3) 101) (+ a 1)))))",
];

/// Bodies with the same state, each of which can take the place of another one. In them `R`, `A` and `B` stand for the
/// conditions of [`CONDITIONS`].
const VERSIONS: &[&[&str]] = &[
    &[
        "(reset-when R (if A (let [c (+ (prev c 0.0) 1.0)] c) -1.0))",
        "(reset-when R (if A (let [c (+ (prev c 0.0) 2.0)] c) -1.0))",
    ],
    &[
        "(reset-when R (if A (if B (if (entered?) 1.0 0.5) 0.2) 0.0))",
        "(reset-when R (if A (if B (if (entered?) 1.0 0.5) (if (entered?) 0.3 0.2)) (if (entered?) 0.1 0.0)))",
    ],
    &[
        "(if A (if B (if (entered?) 1.0 0.5) 0.2) 0.0)",
        "(if A (if B 0.5 (if (entered?) 0.3 0.2)) (if (entered?) 0.1 0.0))",
        "(if A (if B 0.5 0.2) 0.0)",
    ],
    &[
        "(every-when B x)",
        "(every-when B (if (entered?) 1.0 x))",
        "(every-when B (/ tick-rate 100.0))",
        "(every-when B (let [c (+ (prev c 0.0) (/ 1.0 tick-rate))] c))",
        "(every-when B (let [c (+ (prev c 0.0) 0.1)] c))",
    ],
    &[
        "(if A (every-when B x) 0.0)",
        "(if A (every-when B (if (entered?) 1.0 x)) 0.0)",
        "(if A (every-when B (/ tick-rate 100.0)) 0.0)",
        "(if A (every-when B (let [c (+ (prev c 0.0) (/ 1.0 tick-rate))] c)) 0.0)",
    ],
    &[
        "(reset-when R (if A (every-when B x) 0.0))",
        "(reset-when R (if A (every-when B (if (entered?) 1.0 x)) 0.0))",
        "(reset-when R (if A (every-when B (/ tick-rate 100.0)) 0.0))",
    ],
    &[
        "(reset-when R (every-when B (let [c (+ (prev c 0.0) 0.1)] c)))",
        "(reset-when R (every-when B (if (entered?) (/ tick-rate 100.0) 0.1)))",
    ],
    // One in the body of another, which takes over how long that has rested.
    &[
        "(every-when A (every-when B x))",
        "(every-when A (every-when B (/ tick-rate 100.0)))",
        "(every-when A (every-when B (let [c (+ (prev c 0.0) (/ 1.0 tick-rate))] c)))",
    ],
    &[
        "(reset-when R (every-when A (if B (every-when B x) 0.0)))",
        "(reset-when R (every-when A (if B (every-when B (/ tick-rate 100.0)) 0.0)))",
    ],
    &[
        "(reset-when R (if A (if (pulse-every 5) x 0.3) 0.0))",
        "(reset-when R (if A (if (pulse-every 5) 1.0 0.3) 0.0))",
        "(reset-when R (if A (if (pulse-every 5) (if (entered?) 2.0 x) 0.3) 0.0))",
    ],
    &[
        "(if A (if (pulse-every 7) x 0.3) 0.0)",
        "(if A (if (pulse-every 7) t 0.3) 0.0)",
    ],
    &[
        "(low t 0.1)",
        "(low t 0.2)",
        "(low (low t 0.1) 0.1)",
        "(low (/ 1.0 (max 0.0 (- (float n) 40.0))) 0.1)",
    ],
    &[
        "(low (/ 1.0 (max 0.0 (- (float n) 100.0))) 0.1)",
        "(low (/ 1.0 (max 0.0 (- (float n) 400.0))) 0.1)",
    ],
    &[
        "(let [v (+ (prev v (vec2 0.0 1.0)) (vec2 x (/ 1.0 (max 0.0 (- (float n) 90.0)))))] (+ v.x (* 0.01 v.y)))",
        "(let [v (* 0.5 (+ (prev v (vec2 0.0 1.0)) (vec2 x t)))] (+ v.x v.y))",
    ],
    &["(smooth x 0.01)", "(smooth t 0.01)", "(smooth x 0.02)"],
    // Elements with state, with their places and with keys.
    &[
        "(sum (for-each [f [1.0 2.0]] (let [c (+ (prev c 0.0) f)] c)))",
        "(sum (for-each [f (if A [1.0 2.0 3.0] [4.0 1.0])] (let [c (+ (prev c 0.0) f)] c)))",
        "(sum (for-each [f [3.0]] (let [c (+ (prev c 0.0) f)] c)))",
    ],
    &[
        "(sum (for-each [k [1 2 3] :key k] (let [c (+ (prev c 0.0) (float k))] c)))",
        "(sum (for-each [k (if R [3 1] [1 2 3]) :key k] (let [c (+ (prev c 0.0) (float k))] c)))",
        "(sum (for-each [k [3 2 7] :key k] (reset-when R (let [c (+ (prev c 0.0) x)] c))))",
        "(reset-when R (sum (for-each [k [3 2 7] :key k] (let [c (+ (prev c 0.0) x)] c))))",
    ],
    &[
        "(sum (for-each [k [1 2 3] :key k] (if B (if (pulse-every 5) (float k) 0.3) (if (entered?) 0.1 0.0))))",
        "(sum (for-each [k [2 1] :key k] (if B (if (pulse-every 5) x 0.3) (if (entered?) 0.2 0.0))))",
    ],
    &[
        "(let [xs (append (append (list Float) (filter (prev xs [1.0]) (fn [y] (> y x)))) (if R [0.4] (list Float)))] (sum (bounded xs 5)))",
        "(let [xs (append (append (list Float) (filter (prev xs [2.0 1.0]) (fn [y] (or A (> y 9.0))))) (if R [0.3 0.2] (list Float)))] (sum xs))",
    ],
    // A cell with a time in it.
    &[
        "(let [c (reset-when R (+ (prev c (seconds 0.0)) tick-dt))] (seconds c))",
        "(let [c (if A (prev c (seconds x)) (+ (prev c (seconds x)) (seconds 0.1)))] (seconds c))",
        "(let [c (if B (seconds x) (prev c tick-dt))] (cycle c (seconds 0.1)))",
    ],
    &[
        "(let [c (+ (prev c now) tick-dt)] (cycle c (seconds 0.1)))",
        "(let [c (reset-when R (if A (prev c now) now))] (seconds (- now c)))",
    ],
];

/// When state is taken away, and which branches are taken.
const CONDITIONS: [[&str; 3]; 3] = [
    ["(= (mod n 37) 0)", "(> x 0.1)", "(> t 0.0)"],
    ["(= (mod n 23) 5)", "(= (mod n 6) 1)", "(= (mod n 4) 1)"],
    ["(= (mod n 90) 1)", "(< (mod n 60) 25)", "(= (mod n 11) 3)"],
];

#[test]
fn bodies_give_the_same() {
    all_give_the_same(BODIES, CLOCKS, 8);
}

/// One with more steps than a kernel on a device may have.
#[test]
fn a_long_body_gives_the_same() {
    let voices = (1..=120).map(|k| format!(" (voice {k}0.0 (< (mod n {}) 9))", k + 9));
    let body = format!("(* 0.01 (+{}))", voices.collect::<String>());
    let outcome = both_ways(&island(SLOW[1], &body, 0), 4);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
}

#[test]
fn bodies_with_times_give_the_same() {
    all_give_the_same(TIMES, SLOW, 12);
}

/// Where a sample is longer than `tick-dt` can be, `now` goes on by the sample (ISLAND-28, ISLAND-40).
#[test]
fn times_of_long_samples_give_the_same() {
    let clocks = [
        ":tick 9 :block 100",
        ":tick 5 :block 60",
        ":tick 2400 :block 20 :max-dt 0.0001",
    ];
    all_give_the_same(&TIMES[..24], clocks, 12);
}

/// The same bodies in `main` and in an island beside it, whose ticks are computed ahead: there a time is no number.
#[test]
fn times_in_a_tick_give_the_same() {
    for body in TIMES.iter().filter(|body| !body.contains("(send ")) {
        for is_in_main in [true, false] {
            let program = "\
(defisland slow :tick 30 :out [(w Float :init 0.5) (span Duration :init (seconds 0.25))]
  (let [c (+ (prev c 0.0) 0.37)] (send (fract c) -> w) (send (seconds c) -> span)))";
            let of = format!(
                "(let [n (+ (prev n 0) 1) x (- (fract (* (float n) 0.0317)) 0.5) t (saw 7.0)] {body})"
            );
            let of = match is_in_main {
                true => of,
                false => format!(
                    "(defisland beside :tick 60 :out [(is Float :init 0.0)] (send {of} -> is))\n(port beside is)"
                ),
            };
            let text = format!("{}{program}\n{of}", above(body));
            let (program, recording) = (Program::new(&text), Recording::of_block(&text, 40));
            let [walked, ahead] = [false, true]
                .map(|ahead| run_in_blocks(&program, &recording, Blocks { ahead, ..WALKED }));
            assert!(
                matches!(walked, Outcome::Values { .. }),
                "{text}: {walked:?}"
            );
            assert_eq!(shown(&ahead), shown(&walked), "{text}");
        }
    }
}

#[test]
fn bodies_with_lists_give_the_same() {
    all_give_the_same(LISTS, SLOW, 10);
}

/// Lists come out of an island, too, also one that has no element.
#[test]
fn lists_that_are_sent_are_the_same() {
    for (list, grains) in [
        ("[x (* 2.0 x)]", "[(Grain :id n :left x)]"),
        ("(list Float)", "(list Grain)"),
        (
            "(append (list Float) (filter [x 1.0 (* 2.0 x)] (fn [y] (> y 0.2))))",
            "(for-each [k (range (mod (/ n 90) 4) :max 4)] (Grain :id (count-up) :left x))",
        ),
        (
            "(for-each [f [1.0 0.0]] (/ x f))",
            "(let [gs (append (append (list Grain) (bounded (prev gs (list Grain)) 3)) [(Grain :id n :left t)])] gs)",
        ),
    ] {
        for clock in SLOW {
            let text = format!(
                "{DEFOPS}(defisland klang {clock}
                   :out [(numbers (Events (List Float))) (all (Events (List Grain))) (last (List Grain) :init (list Grain))]
                   (let [n (+ (prev n 0) 1) x (- (fract (* (float n) 0.0317)) 0.5) t (saw 310.0) grains {grains}]
                     (do (send {list} -> numbers) (send grains -> all) (send grains -> last)
                         (for-each [k (range 3)] (when (> (* x (float k)) 0.3) (send [(float k)] -> numbers))))))
                 [(sum (for-each [e (port klang numbers)] (sum (for-each [y e :index i] (* y (float (+ i 1)))))))
                  (sum (for-each [e (port klang all)] (sum (for-each [g e] (* g.left (float (mod g.id 7)))))))
                  (sum (for-each [g (port klang last)] g.left))]"
            );
            let outcome = both_ways(&text, 10);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{text}: {outcome:?}"
            );
        }
    }
}

fn all_give_the_same(bodies: &[&str], clocks: [&str; 3], ticks: usize) {
    for (k, body) in bodies.iter().enumerate() {
        for (of, clock) in clocks.iter().enumerate() {
            let taps = match body.contains("main tap") {
                true => 3,
                false => (k + of) % 3,
            };
            let outcome = both_ways(&island(clock, body, taps), ticks);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{body}: {outcome:?}"
            );
        }
    }
}

/// Another version of the program takes over what the samples have left (SWAP-01), also what only that one reads.
#[test]
fn another_version_goes_on_with_the_same() {
    let mut number = 0;
    for bodies in VERSIONS {
        for (first, then) in bodies
            .iter()
            .flat_map(|a| bodies.iter().map(move |b| (a, b)))
        {
            for [resets, one, other] in CONDITIONS {
                number += 1;
                let version = |body: &str| {
                    let body = body.replace(" R ", &format!(" {resets} "));
                    let body = body
                        .replace(" A ", &format!(" {one} "))
                        .replace(" B ", &format!(" {other} "));
                    island(SLOW[number % 3], &body, number / 3 % 3)
                };
                let swap = 2 + number % 4;
                let text = format!("{}\n;; === swap {swap}\n{}", version(first), version(then));
                let outcome = both_ways(&text, 8);
                assert!(
                    matches!(outcome, Outcome::Values { .. }),
                    "{text}: {outcome:?}"
                );
            }
        }
    }
}

/// EVERY-07, LAG-15: blocks are left out while the outer of two `every-when` has yet to run, and behind a swap the inner one says
/// how long that was: with the gaps, or without them where its branch was entered only as the outer one ran.
#[test]
fn a_gap_counts_for_the_same() {
    for (inner, outer) in [
        ("(every-when (= (mod n 7) 1) E)", 230),
        (
            "(if (> (mod n 40) 20) (every-when (= (mod n 3) 1) E) 0.0)",
            230,
        ),
        (
            "(if (> (mod n 40) 3) (every-when (= (mod n 200) 9) E) 0.0)",
            41,
        ),
        ("(if (> n 150) (every-when (> n 420) E) 0.0)", 110),
        (
            "(every-when (> (mod n 5) 2) (if (> (mod n 9) 4) (every-when (= (mod n 4) 1) E) 0.0))",
            170,
        ),
    ] {
        for (swap, clock) in [(6, SLOW[0]), (9, SLOW[1]), (11, SLOW[2])] {
            let version = |gives: &str| {
                let body = inner.replace('E', gives);
                island(
                    clock,
                    &format!("(every-when (= (mod n {outer}) 5) {body})"),
                    0,
                )
            };
            let gaps = "\n;; @ 3 klang :stands 0.03\n;; @ 5 klang :stands 0.05\n";
            let (first, then) = (version("x"), version("(seconds tick-dt)"));
            let text = format!("{first}{gaps};; === swap {swap}\n{then}");
            both_ways(&text, 16);
        }
    }
}

/// A read of events that no sample has run is none for the version after it, which reads them at another offset; one that
/// has run is one (ISLAND-33, SWAP-01).
#[test]
fn a_swap_knows_which_reads_of_events_have_run() {
    let first = [
        "(if (< n 0) (count (port s e :offset 3)) 0)",
        "(if (< n 0) (count (port s e :offset 3)) (count (port s e :offset 40)))",
        "(if (> n 50) (count (port s e :offset 3)) 0)",
        "(if (> n 50) (count (port s e :offset 3)) (count (port s e :offset 40)))",
        "(if (= n 90) (if (fired? (port s e :offset 3)) 1 0) 0)",
        "(if (= (mod n 7) 9) (count (port s e :offset 3)) (count (port s e)))",
    ];
    let then = ["(count (port s e :offset 60))", "(count (port s e))"];
    for (first, then) in first.iter().flat_map(|a| then.iter().map(move |b| (a, b))) {
        let version = |reads: &str| {
            format!(
                "(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))\n\
                 (defisland k :tick 6000 :block 50 :out [(m Int :init 0)]\n\
                 (let [n (+ (prev n 0) 1) c (+ (prev c 0) {reads})] (send c -> m)))\n\
                 (port k m)"
            )
        };
        for swap in 1..5 {
            let text = format!("{}\n;; === swap {swap}\n{}", version(first), version(then));
            both_ways(&text, 9);
        }
    }
}
