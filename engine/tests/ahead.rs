//! Ticks of `main` and of islands in a slow clock that are computed ahead of the walk as a list of small steps
//! (`Blocks::ahead`): a program gives what it gives without that. What that is, is not stated here (AGENTS.md rule 30).

use std::time::Duration;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};

/// Without what the ticks compute ahead, all else as ever.
const WALKED: Blocks = Blocks {
    from: 256,
    threads: 1,
    for_a_part: 1,
    rounds: 16,
    stands: true,
    samples: true,
    ahead: false,
    beside: Duration::ZERO,
    apart: Duration::MAX,
};

const AHEAD: Blocks = Blocks {
    ahead: true,
    ..WALKED
};

/// The same where the walk computes all the rest without any kernel.
const ALONE: Blocks = Blocks {
    ahead: true,
    ..Blocks::NONE
};

const DEFOPS: &str = "\
(defrecord Ball (at Vec2) (hits Int))
(defop count-up [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop count-by [(by Int)] -> Int (let [n (mod (+ (prev n 0) by) 1000)] n))
(defop low [(x Float) (a Float)] -> Float
  (let [y (+ (prev y 0.0) (* a (- x (prev y 0.0))))] y))
(defop pair [(x Float)] -> Vec2 (let [v (+ (* 0.9 (prev v (vec2 0.0 1.0))) (vec2 x (* x x)))] v))
(defop ball [(x Float)] -> Ball
  (let [b (let [was (prev b (Ball :at (vec2 0.0 0.0) :hits 0))]
            (Ball :at (+ was.at (vec2 x 1.0)) :hits (+ 1 was.hits)))] b))
";

/// `main` with `n`, which counts its ticks, `x`, which goes from -0.5 to 0.5, and `t`, which has state.
fn top(body: &str) -> String {
    format!(
        "(let [n (+ (prev n 0) 1) x (- (fract (* (float n) 0.317)) 0.5) t (low x 0.3)]\n  {body})"
    )
}

fn main_of(body: &str) -> String {
    format!("{DEFOPS}{}", top(body))
}

fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

fn all_ways(text: &str, ticks: usize) -> Outcome {
    let program = Program::new(text);
    let recording = Recording::of_block(text, ticks);
    let walked = run_in_blocks(&program, &recording, WALKED);
    for blocks in [AHEAD, ALONE] {
        let ahead = run_in_blocks(&program, &recording, blocks);
        assert_eq!(shown(&ahead), shown(&walked), "{text}");
    }
    walked
}

const BODIES: &[&str] = &[
    "x",
    "[x t]",
    "[(float (count-up)) (float (count-by 3)) (low t 0.1)]",
    "(sum [(count-by 1) (count-by n) (count-by 3)])",
    "(pair x)",
    "(let [b (ball x)] [b.at.x b.at.y (float b.hits)])",
    "(ball t)",
    // State that a condition takes away.
    "(reset-when (> x 0.3) (count-up))",
    "(reset-when (> x 0.3) (if (> x 0.4) (if (entered?) 1 2) 0))",
    // A branch computes only where it is taken, and what stands in it holds on.
    "(if (> x 0.0) (count-up) (count-by 7))",
    "(cond ((> x 0.3) (count-up)) ((> x 0.0) n) :else (if (entered?) 1 0))",
    "(if (> x 0.0) \"up\" (if (> (count-up) 5) \"down\" \"on\"))",
    // What runs only now and then.
    "(every-when (> x 0.2) (count-up))",
    "(every-when (> x 0.2) (if (entered?) 1 0))",
    "(every-when (< t 0.0) (every-when (> x 0.0) (count-up)))",
    "(if (pulse-every 7) (count-up) 0)",
    // Chance hangs on where a node stands and on the tick.
    "[(random) (random) (random 3) (random 1 n)]",
    "(if (> x 0.0) (random) 0.5)",
    "(for-each [k [1 2 3]] (random k))",
    // The value before belongs to a name that the walk computes, or that is computed ahead.
    "(let [s [n (prev n 7)] a (prev t 0.25)] [(float (count s)) a])",
    "(let [xs (if (= (mod n 3) 0) [1 2] [n]) k (count (prev xs [7 8 9]))] [k (sum (prev xs [5]))])",
    "(let [a (+ x 1.0) b (str a) c (prev a 0.0)] [b (str c)])",
    // Lists that become longer, which only the walk computes.
    "(let [xs (append (prev xs (list Int)) [n])] (sum xs))",
    "(let [xs (append (if (< (mod n 5) 3) (prev xs [2.0]) (list Float)) [x])] xs)",
    "(let [xs (if (> n 5) [1 2 n] [n])] (sum (for-each [k xs] (count-by k))))",
    "(sum (for-each [k [1 2 n]] (count-by k)))",
    "(sum (for-each [k (if (= (mod n 6) 0) [3 1 2] [1 2 3]) :key k] (count-by k)))",
    "(for-each [k (range 5)] (vec2 (float k) (low x (* 0.1 (float k)))))",
    // The time.
    "[(float (count-up)) (seconds now) (seconds tick-dt)]",
    "(sin (* 2.0 (seconds now)))",
    // What stands as long as nothing in it changes.
    "(let [k (/ n 5) w (* 2.0 (float k))] [w (sin w)])",
    "(let [k (/ n 5)] (sum (for-each [i (range 40)] (* i k))))",
    // What is not finite does not come into a cell.
    "(low (/ 1.0 (max 0.0 x)) 0.1)",
    "(let [q (+ (prev q 1.0) (/ x (max 0.0 t)))] q)",
    "(if (> x 0.45) (/ 1.0 0.0) x)",
    "(sqrt x)",
    "(let [q (sqrt x)] (if (> x 0.0) q 0.0))",
    // `changed?` and the like.
    "[(changed? (/ n 3)) (changed? (> x 0.0))]",
    "(smooth x 0.2)",
    "(smoothstep -0.5 x t)",
    // Loops.
    "(fold 0 (range 20) (fn [a k] (+ a (* k n))))",
    "(iterate x 12 (fn [a i] (* 0.5 (+ a t))))",
    "(iterate (vec2 x t) 100 (fn [a i] (vec2 a.y (* 0.99 a.x))))",
    "(iterate (count-up) 100 (fn [a i] (mod (+ (* a 5) (* n i)) 1001)))",
    "(iterate n 10 (fn [a i] (+ (mod a 100) (iterate i 20 (fn [b j] (+ b (* a j)))))))",
    "(iterate-until (abs t) (fn [a i] (+ 0.1 (* a 1.5))) (fn [a] (> a 1000.0)) :max 400)",
    "(iterate-until x (fn [a i] a) (fn [a] (> a 0.0)) :max 100)",
    "(fold n (range 200) (fn [a i] (mod (+ (* a 5) i) 1001)))",
    "(sum (range (+ 90 (mod n 7)) :max 200))",
    "(sum (for-each [k (range 100)] (* (float k) (sin (float (+ k n))))))",
    "(max-of (filter (range 100) (fn [k] (= 0 (mod (+ k n) 7)))) :else 3)",
    // Of a list whose length changes and that is too long to be written out a part is read.
    "(first (for-each [k (range (+ n 64))] n))",
    "(or-else (last (for-each [k (range (+ n 60))] (+ n k))) 0)",
    "(let [xs (for-each [k (range (+ n 80))] (* k n))] (+ (sum xs) (or-else (first xs) 0) (count-up)))",
    "(at (for-each [k (range (+ n 62))] (count-by k)) n)",
    "(sum (take (for-each [k (range (+ n 62))] (+ n k)) 3))",
    // Elements in elements: too many to be written out, and few.
    "(sum (for-each [k (range 60)] (sum (for-each [j (range 60)] (count-by (+ j k))))))",
    "(sum (for-each [k (range 5)] (sum (for-each [j (range 5)] (count-by (+ j k))))))",
    "(fold (sum (for-each [k (range 60)] (count-by k))) (range 60) (fn [a i] (+ a (sum (for-each [j (range 60)] (mod (+ i j n) 7))))))",
    // COLL-77: a number that is not one among the others, first, last and between them.
    "(max-of (for-each [k (range 100)] (/ (float (mod (+ k n) 50)) 0.0)) :else 3.0)",
    "(min-of (for-each [k (range 100)] (if (= (mod k 9) (mod n 9)) (/ 0.0 0.0) (sin (float k)))) :else 3.0)",
    "(max-of (for-each [k (range 100)] (/ 0.0 (float (mod (+ k n) 2)))) :else 3.0)",
    // Of what only some rounds need, or only some ticks.
    "(if (> x 0.0) (iterate n 100 (fn [a i] (if (= i 50) (+ a (/ n 2)) (mod (* a 3) 101)))) 5)",
    "(let [m (count-by 3)] (iterate n 100 (fn [a i] (if (= i (* 3 n)) (+ a m) (mod (* a 3) 101)))))",
    "(let [m (count-by 3)] (if (> x 0.0) (iterate n 100 (fn [a i] (mod (+ (* a 3) m) 101))) 5))",
    "(let [m (iterate n 100 (fn [a i] (mod (+ (* a 3) i) 101)))] (+ m (prev m 0)))",
    "(reset-when (> x 0.2) (let [m (+ (prev m 0) (iterate n 50 (fn [a i] (mod (* a 3) 11))))] m))",
];

#[test]
fn a_tick_that_is_computed_ahead_gives_what_the_walk_gives() {
    for body in BODIES {
        let outcome = all_ways(&main_of(body), 40);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{body}: {outcome:?}"
        );
    }
}

/// Many of them in one program that is longer than a kernel on a device may be, and beside so much that one kernel of a tick
/// has no room for all.
#[test]
fn so_does_a_program_of_many_expressions() {
    // One that has no text is no part of it, nor one with a branch that calls what other places call as well (box
    // `instances` of `52-defop`).
    let is_one = |body: &str| {
        let beside = format!("(let [v {body} w (count-up)] [(str v) (str w)])");
        let outcome = all_ways(&main_of(&beside), 1);
        matches!(outcome, Outcome::Values { .. })
    };
    let bodies: Vec<&str> = BODIES.iter().copied().filter(|of| is_one(of)).collect();
    assert!(bodies.len() > BODIES.len() / 2);
    // Functions do not go beside a reset and a slower clock (box `fn-flow` of `63-transitions`).
    let [(without_resets, shown), (without_functions, others)] = ["reset-when", "(fn "].map(|of| {
        let bodies = bodies.iter().filter(|body| !body.contains(of));
        let names = bodies.enumerate();
        let names: Vec<_> = names.map(|(k, body)| format!(" v{k} {body}")).collect();
        let shown: String = (0..names.len()).map(|k| format!(" (str v{k})")).collect();
        (names.concat(), shown)
    });
    let many: String = (0..700).map(|k| format!(" (count-by {k})")).collect();
    let long = format!("(let [many (+ 0{many}){without_resets}] [(str many){shown}])");
    let parts: String = (0..40).map(|k| format!(" (* 0.{k}1 y)")).collect();
    let calls = |of: &str| -> String { (0..8).map(|k| format!(" ({of} (+ y {k}.5))")).collect() };
    let large = format!(
        "(defop part [(y Float)] -> Float (+{parts}))
         (defop some [(y Float)] -> Float (+{}))
         (defop more [(y Float)] -> Float (+ (low y 0.5){}))\n",
        calls("part"),
        calls("some")
    );
    // Each of them holds the next one, so that what has no room stands deep in the last expression.
    let nested = |deep: String, k: usize| format!("(+ w{k} (* 0.5 {deep}))");
    let nested = (0..50).fold("0.0".to_string(), nested);
    let wide: String = (0..50)
        .map(|k| format!(" w{k} (more (+ x {k}.0))"))
        .collect();
    let too_long = format!(
        "(let [early (+ x (prev deep 0.0) (float (prev late 0))){wide} deep {nested}{without_functions}
               late (count-up)]
           [(str early) (str deep) (str late){others}])"
    );
    for (text, ticks) in [(main_of(&long), 40), (large + &main_of(&too_long), 5)] {
        let outcome = all_ways(&text, ticks);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    }
}

/// What asks how long a tick was, and what counts time itself.
const LENGTHS: &[&str] = &[
    "[tick-rate (seconds tick-dt)]",
    "[tick-dt (+ tick-dt tick-dt)]",
    "[(* 0.5 tick-rate) (float (count-up))]",
    "(let [s (+ (prev s 0.0) (* x (seconds tick-dt)))] s)",
    "(let [d tick-dt] [(* 2.0 (seconds d)) (seconds (+ d d))])",
    "(let [d (+ (prev d (seconds 0.0)) tick-dt)] (seconds d))",
    "(let [d (if (> x 0.0) tick-dt (seconds 0.25))] (+ (seconds d) (cycle now (seconds 2.0))))",
    "(let [f (fn [k] (* k (seconds tick-dt)))] (+ (f x) (f t)))",
    "(sum (for-each [k (range 5)] (* (float k) (seconds tick-dt))))",
    "[(seconds tick-dt) (seconds tick-dt) (+ (seconds tick-dt) (seconds now)) (+ (seconds tick-dt) (seconds now))]",
    "(smooth x 0.2)",
    "(smooth x (abs x))",
    "(smooth x t)",
    "(smooth x (if (> t 0.0) 0.1 0.5))",
    "(smooth x (* 3.0 (seconds tick-dt)))",
    "[(smooth x 0.2) (smooth t 0.2) (length (smooth (vec2 x t) 0.3))]",
    "(sum (for-each [k (range 4)] (smooth x (* 0.1 (float k)))))",
    "(xfade look :time 0.2 ((Bright) x) ((Dark) t))",
    "(let [f (xfade look :time 0.2 ((Bright) x) ((Dark) t))] (+ f (low x 0.2) (smooth t 0.1)))",
    "(+ (seconds (time-true (> x 0.0))) (low x 0.2))",
    "(every-when (> x 0.2) (seconds tick-dt))",
    "(every-when (> x 0.2) (smooth x 0.2))",
    "[(float (every-when (> x 0.2) (count-up))) (smooth x 0.2)]",
    "(if (> t 0.0) (every-when (> x 0.0) (count-up)) 0)",
    "[(float (if (> t 0.0) (every-when (> x 0.0) (count-up)) 0)) (seconds tick-dt)]",
    "(every-when (> x -0.2) (+ (count-up) (int (* 1000.0 (every-when (> x 0.0) (smooth x 0.1))))))",
    "(every-when (pulse-every 3) (xfade look :time 0.2 ((Bright) x) ((Dark) t)))",
    "(+ (now-and-then x) (now-and-then t))",
];

/// How the ticks come: on a screen whose rate divides no second into equal parts, late once, late again and again, behind a
/// standstill, and all of that.
const COMES: &[&str] = &[
    ";; @ 0 wall :shows 59",
    ";; @ 0 wall :shows 143.981",
    ";; @ 9 main :takes 0.05",
    ";; @ 5 main :takes 0.02\n;; @ 6 main :takes 0.03\n;; @ 7 main :takes 0.02\n;; @ 20 main :takes 0.04",
    ";; @ 4 :stands 0.7\n;; @ 70 :stands 0.3",
    ";; @ 0 wall :shows 59\n;; @ 3 main :takes 0.02\n;; @ 9 main :takes 0.05\n;; @ 12 :stands 0.3",
];

/// `main` with this body, which comes with a screen, beside these operators.
fn in_a_venue(operators: &str, body: &str) -> String {
    let look = format!("(let [look (if (< (mod n 8) 4) (Bright) (Dark))] {body})");
    format!(
        "(defenum Look (Bright) (Dark))\n(Venue Foyer (Output wall :display 1))
         (output wall (fill (pixels 1 1) (rgb 0.0 0.0 0.0)))\n{operators}\n{}",
        main_of(&look)
    )
}

/// ISLAND-28, LAG-14, LAG-15: no two ticks need to have the same length.
#[test]
fn so_it_does_where_ticks_are_of_any_length() {
    let operators =
        "(defop now-and-then [(k Float)] -> Float (every-when (> k 0.0) (smooth k 0.1)))";
    for body in LENGTHS {
        for comes in COMES {
            let text = format!("{}\n{comes}\n", in_a_venue(operators, body));
            let outcome = all_ways(&text, 40);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{body}, {comes}: {outcome:?}"
            );
        }
    }
}

/// LAG-15, EVERY-17: what an `every-when` has added up by a swap another body asks for, where the ticks were of any length,
/// where a branch around it was entered behind a gap and where that rested in some of them.
#[test]
fn a_swap_finds_what_an_every_when_has_added_up() {
    for asks in [
        "EVERY",
        "(if (> x 0.0) EVERY 0.0)",
        "(if (> (mod n 5) 1) (if (> (mod n 3) 0) EVERY 0.0) 1.0)",
        "(match look ((Bright) EVERY) ((Dark) 0.0))",
        "(asks (- (mod n 5) 2) n)",
        "(if (= 0 (mod n 4)) EVERY 0.0)",
        "(sum (for-each [k [1 2 3]] (if (= 0 (mod n (+ k 1))) EVERY 0.0)))",
        "(reset-when (= 0 (mod n 4)) (if (> (mod n 4) 1) EVERY 0.0))",
    ] {
        a_swap_finds_the_sums(asks, &[9, 10, 11, 14, 15]);
    }
}

/// The same in the body of others, which add up beside it.
#[test]
fn a_swap_finds_what_one_in_another_has_added_up() {
    for asks in [
        "(every-when (= 0 (mod n 2)) EVERY)",
        "(every-when (= 0 (mod n 2)) (every-when (< (mod n 5) 3) EVERY))",
        "(every-when (< (mod n 5) 3) (if (< (mod n 4) 3) EVERY 0.0))",
        "(if (< (mod n 5) 3) (every-when (= 0 (mod n 2)) EVERY) 0.0)",
        "(if (< (mod n 5) 3) (every-when (= 0 (mod n 2)) (if (> (mod n 3) 0) EVERY 0.0)) 0.0)",
        "(reset-when (= 0 (mod n 8)) (every-when (< (mod n 4) 3) EVERY))",
        "(every-when (< (mod n 5) 3) (reset-when (= 0 (mod n 12)) EVERY))",
        "(every-when (= 0 (mod n 2)) (asks (- 3 (mod n 5)) n))",
        "(sum (for-each [k [1 2]] (every-when (= 0 (mod n k)) EVERY)))",
    ] {
        a_swap_finds_the_sums(asks, &[9, 14]);
    }
}

/// `asks` with an `every-when` for EVERY that asks for a time only from a swap on, in one of these ticks.
fn a_swap_finds_the_sums(asks: &str, swaps: &[u32]) {
    let version = |body: &str| {
        let every = format!("(every-when (> (mod n 7) 5) {body})");
        match asks.contains("(asks ") {
            true => {
                let asks_for = "(defop asks [(k Int) (n Int)] -> Float (if (> k 0) EVERY 0.0))";
                in_a_venue(&asks_for.replace("EVERY", &every), asks)
            }
            false => in_a_venue("", &asks.replace("EVERY", &every)),
        }
    };
    for comes in COMES {
        // Without a state, for which the second version would have no place: the swap would wait for a word.
        let first = format!("{}\n{comes}\n", version("(float n)"));
        let stays = all_ways(&first, 30);
        for then in [
            "(seconds tick-dt)",
            "(seconds (time-true true))",
            "(cycle tick-dt (seconds 0.001))",
        ] {
            let mut is_seen = false;
            for swap in swaps {
                let text = format!("{first};; === swap {swap}\n{}\n", version(then));
                let outcome = all_ways(&text, 30);
                assert!(
                    matches!(outcome, Outcome::Values { .. }),
                    "{text}: {outcome:?}"
                );
                is_seen |= outcome != stays;
            }
            assert!(is_seen, "{asks}, {then}, {comes}: no swap shows");
        }
    }
}

/// EVERY-07: an `every-when` in the body of another one adds up how long it was, also as long as nobody asks for that: behind a
/// swap that does, a program gives what it would have given from the start.
#[test]
fn one_in_another_adds_up_before_anyone_asks() {
    for every in [
        "(every-when (= 0 (mod n 2)) (every-when (= 0 (mod n 6)) BODY))",
        "(every-when (= 0 (mod n 2)) (+ 1.0 (now-and-then n)))",
        "(every-when (= 0 (mod n 2)) (every-when (= 0 (mod n 4)) (every-when (= 0 (mod n 8)) BODY)))",
        "(sum (for-each [k [2 3]] (every-when (= 0 (mod n k)) (every-when (= 0 (mod n 6)) BODY))))",
        "(+ (every-when (= 0 (mod n 6)) BODY) (every-when (= 0 (mod n 2)) (every-when (= 0 (mod n 6)) BODY)))",
    ] {
        for comes in COMES {
            let version = |body: &str| {
                let operator =
                    "(defop now-and-then [(n Int)] -> Float (every-when (= 0 (mod n 6)) BODY))";
                in_a_venue(operator, every).replace("BODY", body)
            };
            let asks = version("(seconds tick-dt)");
            let swapped = format!("{}\n{comes}\n;; === swap 9\n{asks}\n", version("(float n)"));
            let [from_the_start, swapped] =
                [format!("{asks}\n{comes}\n"), swapped].map(|text| match all_ways(&text, 30) {
                    Outcome::Values { ticks, .. } => ticks,
                    other => panic!("{text}: {other:?}"),
                });
            // What ran last before the swap still shows until the next run.
            assert_eq!(swapped[16..], from_the_start[16..], "{every}, {comes}");
            assert_ne!(swapped, from_the_start, "{every}, {comes}: no swap shows");
        }
    }
}

/// MATCH-06, FADE-12: a case without a branch gives no value in the ticks in which it comes, and all else goes on.
#[test]
fn a_case_without_a_branch_has_no_value() {
    let bodies = [
        "(match (if (> n 3) (Some n) (None)) ((None) 0))",
        "[(match look ((Bright) 1) ((Dark) 0)) (count-up)]",
        "(+ (count-up) (match look ((Bright) 1) ((Dark) 0)))",
        "(let [m (+ (prev m 0) (match look ((Bright) 1) ((Dark) 0)))] m)",
        "(xfade look ((Bright) 1.0) ((Dark) 0.0))",
        "(fold 0 (range 100) (fn [a i] (match (if (= (+ i n) 105) look (Dark)) ((Bright) a) ((Dark) (+ a 1)))))",
        "(for-each [i (range 2000)] (match (if (> i n) (Dark) look) ((Bright) 1) ((Dark) 0)))",
    ];
    for body in bodies {
        let text = format!(
            "(defenum Look (Bright) (Dark) (Dim))\n{DEFOPS}{}",
            top(&format!(
                "(let [look (if (= n 7) (Dim) (if (> n 3) (Bright) (Dark)))] {body})"
            ))
        );
        let outcome = all_ways(&text, 12);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{body}: {outcome:?}"
        );
    }
}

/// HOLE-01, FAIL-02, FAIL-14: a key counts though no state hangs on it, and so does what a function reads from outside though no
/// call comes there. Where one of them has no value, the ticks after the first have none either.
#[test]
fn what_nothing_computes_with_counts_where_it_lacks_a_value() {
    for lack in [
        "_",
        "(if (> n 2) (raise \"none\") 1)",
        "(if (> n 5) _ 1)",
        "(at! [1 2 3] (- n 4))",
        "(let [z _] z)",
    ] {
        for body in [
            "(for-each [k [1 2] :key LACK] k)",
            "(for-each [k [1 2] :key (+ k LACK)] (+ k n))",
            "(let [m LACK] (for-each [k [1 2] :key (+ k m)] k))",
            "(+ (count-up) (sum (for-each [k [1 2] :key (+ k LACK)] (count-by k))))",
            "[(sum (for-each [j (range 100)] (sum (for-each [k [1 2] :key (+ k LACK)] (+ j k))))) (count-up)]",
            "(let [m LACK f (fn [k] (+ k (prev m 0)))] (f 0))",
            "(let [m LACK f (fn [k] (if (= 1 2) m k))] (+ (f n) (count-up)))",
            "(let [m LACK] (reset-when true (let [f (fn [k] (+ k (prev m 0)))] (f 0))))",
            "(let [m LACK] (fold 0 [1 2] (fn [a k] (+ a (prev m 0)))))",
            "(let [m LACK f (fn [k] m)] (count-up))",
        ] {
            let body = body.replace("LACK", lack);
            let outcome = all_ways(&main_of(&body), 12);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{body}: {outcome:?}"
            );
        }
    }
}

/// SWAP-02, SWAP-04 to SWAP-06: what the ticks have left goes over to another version, wherever it lies.
#[test]
fn it_goes_over_a_swap() {
    let swap = |first: &str, then: &str| {
        format!(
            "{}\n;; === swap 9\n{}\n;; === swap 10\n{}\n;; === swap 23\n{}",
            main_of(first),
            main_of(then),
            main_of(first),
            main_of(then),
        )
    };
    for (first, then) in [
        ("[n (count-up)]", "[n (* 2 (count-up))]"),
        ("(count-up)", "(if (> x 0.0) (count-up) 0)"),
        ("(reset-when (> x 0.3) (count-up))", "(count-up)"),
        (
            "(if (> x 0.0) (count-up) (count-by 7))",
            "(if (> x 0.1) (count-up) (count-by 7))",
        ),
        ("(every-when (> x 0.2) (count-up))", "(count-up)"),
        ("(ball x)", "(ball (* 2.0 x))"),
        (
            "(sum (for-each [k (range 5)] (count-by k)))",
            "(sum (for-each [k (range 7)] (count-by k)))",
        ),
        (
            "(let [m (* n 2)] (prev m 0))",
            "(let [m (* n 3)] (prev m 0))",
        ),
        ("(random)", "(+ 1.0 (random))"),
        ("n", "\"none\""),
    ] {
        let outcome = all_ways(&swap(first, then), 40);
        assert!(!matches!(outcome, Outcome::Stop { .. }), "{outcome:?}");
    }
}

/// PORT-04, PORT-05: `main` and the islands read what the others have sent, wherever one of them computes it ahead.
#[test]
fn it_reads_and_feeds_the_ports() {
    for (clock, main) in [
        (":tick 60", "(port slow w)"),
        (":tick 30", "(+ (port slow w) (float (count-up)))"),
        (":tick 20", "(low (port slow w) 0.5)"),
        (":tick 30", "(sum (for-each [e (port slow all)] e))"),
        (
            ":tick 120",
            "[(port slow w) (float (count (port slow all)))]",
        ),
        (":tick 30", "(if (> (port slow w) 0.5) (count-up) 0)"),
    ] {
        for sends in [
            "0",
            "(when (= (mod n 4) 0) (send n -> tap))",
            "(when (> x 0.0) (send (* 2 n) -> tap))",
        ] {
            let main = match sends {
                "0" => main.to_string(),
                _ => format!("(do {sends} {main})"),
            };
            let taps = match sends {
                "0" => "0",
                _ => "(count (port main tap :read :all))",
            };
            let island = format!(
                "(defisland slow {clock} :out [(w Float :init 0.5) (all (Events Float))]
                   (let [c (+ (prev c 0.0) 0.37) k {taps}]
                     (do (send (fract c) -> w) (when (> (fract c) 0.4) (send (+ c (float k)) -> all)))))"
            );
            let outcome = all_ways(&format!("{DEFOPS}{island}\n{}", top(&main)), 40);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{main}: {outcome:?}"
            );
        }
    }
}

/// PORT-04, PORT-05: lists of any length and events that lie at a port, whole and in parts.
#[test]
fn it_reads_lists_of_any_length_at_a_port() {
    let island = "(defisland slow :tick 30 :out [
        (few (List Float) :init [1.0 2.0]) (many (List Float) :init []) (grows (List Int) :init [])
        (all (Events Float))]
      (let [c (+ (prev c 0.0) 0.37)]
        (do (send [c 1.0 (* 2.0 c)] -> few)
            (send (for-each [k (range 500)] (* c (float k))) -> many)
            (send (range (int (* 20.0 c)) :max 1000) -> grows)
            (when (> (fract c) 0.4) (send c -> all)))))";
    for body in [
        "(+ (sum (port slow few)) (float (count-up)))",
        "(+ (sum (port slow many)) (float (count-up)))",
        "(+ (* 2 (count (port slow grows))) (count-up))",
        "(+ (sum (for-each [e (port slow all)] e)) (float (count-up)))",
        "[(port slow few) (port slow many)]",
        "(let [f (port slow few)] (+ (count f) (count (prev f f)) (count-up)))",
    ] {
        let outcome = all_ways(&format!("{DEFOPS}{island}\n{}", top(body)), 20);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{body}: {outcome:?}"
        );
    }
}
