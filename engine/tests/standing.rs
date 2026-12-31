//! What stands from tick to tick (`71-incremental`, `Blocks::stands`): a program gives what it gives where
//! everything is computed in every tick. What that is, is not stated here (AGENTS.md rule 30).

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, Size, run_in_blocks};
use std::time::Duration;

/// So many that something is watched no more and then again.
const TICKS: usize = 14;

/// Operators without state, with it and with a call of itself, and what asks whether its context was entered.
const DEFINED: &str =
    "(defenum E (A Int) (B)) (defrecord R (x Int) (xs (List Int))) (Control c :default 2)
    (defop sum-to [(k Int)] -> Int (fold 0 (range k) (fn [a i] (+ a i))))
    (defop adds [(x Int)] -> Int (let [h (+ (prev h 0) (count (range x)))] h))
    (defop deep [(k Int)] -> Int (if (< k 1) 0 (+ (count (range k)) (deep (- k 1)))))
    (defop calls [(f (Fn [Int] Int)) (x Int)] -> Int (+ (f x) (sum (for-each [y [x 1]] (f y)))))
    (defop new [(x Int)] -> Int (if (entered?) (+ x 100) x))";

/// Names of which some are another value in every tick, some now and then and some never, although each is computed.
const NAMES: &str = "n (+ (prev n 0) 1) late (if (< n 4) 2 4) same (min n 1) odd (= (mod n 2) 1)
    xs (if odd [1 2 3] [3 1]) ys (range late) f (fn [x] (+ x late)) g (fn [x] (if odd (f x) (* x same)))
    e (if (< n 4) (A late) (B)) r (R :x same :xs ys)
    image (generate (vox 3 2 1) (fn [p] (* p.uvw.x (float late))))";

/// What reads them.
const BODIES: &[&str] = &[
    "(+ (sum ys) (fold same xs (fn [a x] (+ (* a 2) x))))",
    "(for-each [x xs] (sum (for-each [y ys] (* x y))))",
    "(for-each [x xs :key x] (sum (for-each [y ys] (* x y))))",
    "(for-each [x xs :key x] (let [h (+ (prev h x) (sum-to late))] (+ h (sum-to x))))",
    "(for-each [x xs :key (- late x) :index i] (+ (* 10 i) (adds x)))",
    "(for-each [x xs :key x] (for-each [y (append xs [(+ x 5)]) :key y] (+ (adds y) (sum-to late))))",
    "(if odd (sum ys) (if (= n 6) 0 (sum-to late)))",
    "(if (= n 5) 0 (let [h (+ (prev h 0) (sum ys))] (+ h (sum (range (+ late 1))))))",
    "(+ (calls f same) (calls (fn [x] (sum-to (+ x late))) 2))",
    "(for-each [x (append xs ys)] (g x))",
    "(+ (deep late) (deep 3))",
    "(reset-when (= n 5) (+ (adds late) (sum-to 3)))",
    "(reset-when odd (sum (for-each [x xs :key x] (new (sum-to x)))))",
    "(every-when odd (+ (sum ys) (sum (for-each [x xs] (int (* 1000.0 (seconds tick-dt)))))))",
    "(match e ((A x) (+ (sum-to x) (sum xs))) ((B) (sum ys)))",
    "(int (xfade e :time 0.03 ((A x) (float (sum-to x))) ((B) (float (sum xs)))))",
    "(let [q (with r :x (sum xs))] (+ q.x (sum q.xs)))",
    "(let [m {1 (sum ys) 2 same}] (or-else (get m (count xs)) 0))",
    "(let [kept (append (take (prev kept [0]) 3) [(sum ys)])] (sum (for-each [x kept] (* x x))))",
    "(sum (for-each [x xs] (* x (control c))))",
    "(+ (count (filter xs (fn [x] (< x (control c))))) (count (for-each [x ys] (= now now))))",
    "(let [q (first (for-each [x xs] (let [a (sum-to x)] (if (< x late) a (deep x)))))] (or-else q 9))",
    "(fold 0 xs (fn [a x] (+ a (calls f x))))",
    "(for-each [x xs] (= (id-of (sum-to x)) (new-id late)))",
    "(format \"{} {}\" (sum ys) (format \"{}\" (count xs)))",
    "(for-each [x (append xs ys)] (osc \"/x\" x same))",
    "(let [o [(osc \"/a\" late) (osc \"/b\" same)]] (+ (count o) (sum (for-each [x xs] (count (append o o))))))",
    "[(WriteText \"a\" (format \"{}\" same)) (WriteText (format \"{}\" (sum ys)) \"b\")]",
    "[(silence) (* (float same) (silence))]",
    "(generate (vox 3 2 1) (fn [p] (+ (texel image p.px) (float (* same p.px.y)))))",
    "(for-each [x xs :key x] (generate (vox 3 2 1) (fn [p] (+ (texel image p.px) (float (* x same))))))",
    "(generate (vox 3 2 1) (fn [p] (* p.uvw.x (float (control c)))))",
    "(readback (sum (generate (vox 3 2 1) (fn [p] (float (+ late p.px.x))))) 0.0)",
    "(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 (- (float late)))]) :fragment (fn [s i] (rgba 1.0 0.5 0.0 0.5)))",
];

/// A Control is set twice to the same value, and then to another.
const SCRIPT: &str = "\n;; @ 2 c 3\n;; @ 4 c 3\n;; @ 6 c 1";

fn both_ways(text: &str) -> Outcome {
    both_ways_in(text, Size::Of(4, 3))
}

fn both_ways_in(text: &str, size: Size) -> Outcome {
    let program = Program { text, size };
    let recording = Recording::of_block(text, TICKS);
    let anew = run_in_blocks(&program, &recording, Blocks::NONE);
    // Also where the CPU computes rasters and long loops as kernels: what a kernel reads is an input, too.
    let as_kernels = Blocks {
        from: 1,
        threads: 1,
        for_a_part: 0,
        rounds: 0,
        stands: true,
        samples: true,
        ahead: true,
        beside: Duration::ZERO,
        apart: Duration::ZERO,
    };
    let as_ever = Blocks {
        stands: true,
        samples: true,
        ahead: true,
        ..Blocks::NONE
    };
    for stands in [as_ever, as_kernels] {
        let stands = run_in_blocks(&program, &recording, stands);
        assert_eq!(format!("{stands:?}"), format!("{anew:?}"), "{text}");
    }
    anew
}

/// INCR-06: what stands is the value that the expression would give again.
#[test]
fn what_stands_is_what_would_be_computed() {
    let mut without = Vec::new();
    for body in BODIES {
        let outcome = both_ways(&format!("{DEFINED}\n(let [{NAMES}] {body}){SCRIPT}"));
        if !matches!(outcome, Outcome::Values { .. }) {
            without.push((body, outcome));
        }
    }
    assert!(without.is_empty(), "{without:#?}");
}

/// SWAP-01: another version of the program computes with what it says itself, also where most of it is the same.
#[test]
fn another_version_gives_what_it_says() {
    let changes = [
        ("late (if (< n 4) 2 4)", "late (if (< n 7) 3 1)"),
        ("(+ a i)", "(+ a (* 2 i))"),
        ("same (min n 1)", "same (min n 2)"),
        ("(fn [x] (+ x late))", "(fn [x] (+ late x x))"),
    ];
    for (k, body) in BODIES.iter().enumerate() {
        let before = format!("{DEFINED}\n(let [{NAMES}] {body})");
        let (old, new) = changes[k % changes.len()];
        assert!(before.contains(old), "{before}");
        let after = before.replace(old, new);
        for text in [
            format!("{before}\n;; === swap 3\n{after}"),
            format!("{before}\n;; === swap 3\n{after}\n;; === swap 5\n{before}"),
            format!("{before}\n;; === restart 4\n{before}"),
        ] {
            both_ways(&text);
        }
    }
}

/// ENTER-04, SWAP-01: what stood over a reset has forgotten nothing that another version asks for: which branch was
/// active and which elements there were.
#[test]
fn another_version_that_asks_for_state_finds_it() {
    let names = "n (+ (prev n 0) 1) same (min n 1) e (if (= n 2) (B) (A 1))";
    let asks = |x: &str| format!("(if (entered?) (+ {x} 100) (+ {x} 1))");
    let counts = |x: &str| format!("(let [h (+ (prev h 0) 1)] (+ {x} h))");
    for around in [
        "(reset-when (= n 2) BODY)",
        "(reset-when (= n 3) (+ same BODY))",
        "(int (xfade e :inactive :reset ((A x) (float BODY)) ((B) 1.0)))",
        "(for-each [z [1 2] :key z] (reset-when (= n (+ z 1)) BODY))",
    ] {
        for body in [
            "(sum (for-each [x [1 2]] ASKS))",
            "(sum (for-each [x [2 same] :key x] (count (range ASKS))))",
            "(sum (range (if (< same 9) (let [x 1] ASKS) 2)))",
            "(sum (range (match e ((A x) ASKS) ((B) 2))))",
        ] {
            let of = |asks: &str| {
                let main = around.replace("BODY", &body.replace("ASKS", asks));
                format!("{DEFINED}\n(let [{names}] {main})")
            };
            for (asks, k) in [(asks("x"), 3), (counts("x"), 3), (asks("x"), 5)] {
                let text = format!("{}\n;; === swap {k}\n{}", of("(+ x 1)"), of(&asks));
                let outcome = both_ways(&text);
                assert!(
                    matches!(outcome, Outcome::Values { .. }),
                    "{text}: {outcome:?}"
                );
            }
        }
    }
}

/// IF-02: more elements than the engine counts stop it where they are needed, and only there, also where the expression
/// with them stood before; and a number that is not finite is the same there.
#[test]
fn it_stops_where_it_would_have_stopped() {
    for (body, needed) in [
        ("(sum (for-each [x [1 2]] BAD n))", true),
        ("(if (< n 4) 1.0 (sum (for-each [x [1 2]] BAD late)))", true),
        (
            "(let [bad (for-each [x [1 2]] BAD late)] (if (< n 6) (float n) (sum bad)))",
            true,
        ),
        (
            "(let [bad (for-each [x [1 2]] BAD late)] (if (< n 4) (sum bad) 1.0))",
            false,
        ),
    ] {
        let of = |bad: &str| {
            let (before, name) = body.split_once("BAD ").unwrap();
            let end = name.find(')').unwrap();
            let bad = bad.replace("AT", &name[..end]);
            format!("{DEFINED}\n(let [{NAMES}] {before}{bad}{})", &name[end..])
        };
        let stops = both_ways(&of(
            "(float (count (flatten [(range (if (< AT 4) x 2000000000))])))",
        ));
        assert_eq!(matches!(stops, Outcome::Stop { .. }), needed, "{stops:?}");
        let values = both_ways(&of("(/ (float x) (float (- 4 AT)))"));
        assert!(matches!(values, Outcome::Values { .. }), "{values:?}");
    }
}

/// INCR-06: strokes that come out as in the last tick have its picture, be it that a function of them reads the time, and
/// others have their own.
#[test]
fn strokes_that_come_out_as_before() {
    let defined = "(defrecord S (id Int) (curve (Curve Vec2)) (width Float) (color Color))
        (defop line [(k Int) (y Float)] -> S
          (S :id k :curve (curve [(vec2 -1.5 y) (vec2 -0.5 (- y)) (vec2 0.5 y) (vec2 1.5 (* 0.5 y))]) :width 0.6
             :color (rgba 0.9 (/ 1.0 (float k)) 0.2 0.5)))";
    let names = "n (+ (prev n 0) 1) t (float n) odd (= (mod n 2) 1) late (if (< n 5) 0.3 0.6)
        two [(line 1 0.4) (line 2 -0.7)] ground (fill (rel 1.0) (rgb 0.1 0.2 0.3))";
    for body in [
        "(draw-strokes two :grow (fn [s] (min (* t 0.25) 1.0)))",
        "(draw-strokes two :grow (fn [s] (if (= n 9) 0.5 1.0)))",
        "(draw-strokes two :width (fn [s] (+ late (* 0.0 t))) :into ground)",
        "(draw-strokes two :color (fn [s] (if odd s.color (rgb 0.1 (* 0.0 t) 1.0))))",
        "(draw-strokes two :order (fn [s] (if (< n 6) s.id (- 0 s.id))) :blend :over)",
        "(draw-strokes two :depth true :width (fn [s] (min late t)))",
        "(draw-strokes [(line 1 late) (line 2 0.2)] :id (fn [s] (+ s.id (int (* 0.0 t)))) :into ground :blend :max)",
        // Onto a picture that changes, and onto one that is itself the last one.
        "(draw-strokes two :grow (fn [s] (min t 1.0)) :into (fill (rel 1.0) (rgb 0.0 late 0.0)))",
        "(draw-strokes two :grow (fn [s] (min t 1.0))
            :into (draw-strokes [(line 3 late)] :grow (fn [s] (min t 1.0)) :into ground))",
        "(let [trace (draw-strokes two :grow (fn [s] (min t 1.0)) :into (* (prev trace ground) 0.5))] trace)",
        // The elements change their places, come and go, and compute in turns.
        "(for-each [k (if odd [1 2 3] [3 1]) :key k]
            (draw-strokes [(line k (/ late (float k)))] :grow (fn [s] (min t 1.0))))",
        "(for-each [k (if odd [1 2 3] [3 1])] (draw-strokes [(line k 0.5)] :grow (fn [s] (min t 1.0))))",
        "(for-each [k [0 1]] (if (= (mod n 2) k) ground (draw-strokes two :grow (fn [s] (min t 1.0)))))",
        "(if (= (mod n 4) 0) ground (draw-strokes two :grow (fn [s] (min t 1.0))))",
        "(reset-when (= n 5) (draw-strokes two :grow (fn [s] (min t 1.0))))",
    ] {
        let text = format!("{defined}\n(let [{names}] {body})");
        let outcome = both_ways(&text);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
    }
}

/// INCR-06: where only some strokes come out as others, the picture around them is drawn, and all else stays: that is the
/// picture that would be drawn, over others and under them, with those that come and go, and in another order.
#[test]
fn some_strokes_among_others_that_stand() {
    let defined = "(defrecord S (id Int) (curve (Curve Vec2)) (width Float) (color Color))
        (defop at [(k Int) (t Float)] -> S
          (let [a (* 0.7 (float k)) x (* 1.3 (sin (* a 1.7))) y (* 0.7 (cos (* a 2.3))) h (* 0.05 t)]
            (S :id k :curve (curve [(vec2 x y) (vec2 (+ x 0.2 h) (- y 0.3)) (vec2 (+ x 0.4) (+ y h)) (vec2 (- x h) (+ y 0.1))])
               :width (+ 0.03 (* 0.01 (float (mod k 5)))) :color (rgba 0.9 (/ 1.0 (float (+ k 1))) (* 0.1 (float (mod k 7))) 0.6))))";
    let names = "n (+ (prev n 0) 1) t (float n) odd (= (mod n 2) 1) ground (fill (rel 1.0) (rgb 0.1 0.2 0.3))
        all (for-each [k (range 24)] (at k 0.0))
        one (for-each [k (range 24)] (at k (if (= k 5) t 0.0)))
        two (for-each [k (range 24)] (at k (if (or (= k 3) (= k 20)) t 0.0)))";
    for body in [
        "(draw-strokes one)",
        "(draw-strokes two)",
        "(draw-strokes all :grow (fn [s] (if (= s.id 23) (/ (float (mod n 6)) 5.0) 1.0)))",
        "(draw-strokes all :color (fn [s] (if (= s.id (mod n 24)) (rgb 1.0 1.0 1.0) s.color)))",
        "(draw-strokes one :into ground)",
        "(draw-strokes one :into (generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y 0.5))))",
        "(draw-strokes two :blend :add)",
        "(draw-strokes two :blend :max :into ground)",
        "(draw-strokes two :depth true)",
        "(draw-strokes one :camera (camera :eye (vec3 0.5 0.3 4.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 50.0))",
        // They come and go, at the end and at the beginning.
        "(draw-strokes (take all (+ 12 n)))",
        "(draw-strokes (take all (- 24 n)))",
        "(draw-strokes (if odd all (take all 20)))",
        "(draw-strokes (append (take all 18) [(at (+ 30 n) 1.0)]))",
        "(draw-strokes (reverse (take all (+ 12 n))))",
        // One that nobody sees, and one that comes to where no point can lie.
        "(draw-strokes all :offset (fn [s p u] (if (= s.id 7) (* t 100.0) 0.0)))",
        "(draw-strokes all :offset (fn [s p u] (if (= s.id 7) (/ 1.0 (float (- (mod n 3) 1))) 0.0)))",
        "(draw-strokes all :width (fn [s] (if (= s.id 7) (* s.width (float (mod n 3))) s.width)))",
        // Two others change their places.
        "(draw-strokes all :order (fn [s] (if (and odd (= s.id 4)) 9.5 (float s.id))))",
        // Some are one stroke, and which they are changes.
        "(draw-strokes one :id (fn [s] (int (* 0.34 (float s.id)))))",
        "(draw-strokes all :id (fn [s] (if (< s.id (mod n 4)) 0 s.id)))",
        // What stands for a while and then moves again.
        "(draw-strokes all :grow (fn [s] (if (and (= s.id 11) (> n 4) (< n 9)) (* 0.1 t) 1.0)))",
        // Each element has its own.
        "(for-each [k [1 2]] (draw-strokes (append (take all 10) [(at (+ 30 (* k n)) 1.0)])))",
        // Onto the picture before.
        "(let [trace (draw-strokes one :into (prev trace ground))] trace)",
    ] {
        let text = format!("{defined}\n(let [{names}] {body})");
        // The last tiles are no whole ones, and a band has other rows than a tile.
        for size in [Size::Of(52, 31), Size::Of(131, 9)] {
            let outcome = both_ways_in(&text, size);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{text}: {outcome:?}"
            );
        }
    }
}

/// DRAW-50: a drawing that some elements of a loop read before others do is drawn for each of them.
#[test]
fn a_drawing_that_others_need_later() {
    let corner = "(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])";
    let ground = "(generate (rel 1.0) (fn [p] (rgba 0.5 (* 0.25 (float e)) 0.0 1.0)))";
    let first =
        format!("(draw {corner} :into {ground} :fragment (fn [f i] (rgba 1.0 0.5 0.25 0.5)))");
    let second = format!("(draw {corner} :into d :fragment (fn [f i] (rgba 0.0 0.0 1.0 0.5)))");
    let text = format!("(for-each [e [0 1 2]] (let [d {first}] (if (= e 1) {second} d)))");
    let outcome = both_ways(&text);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
}

/// INCR-09: also what stands inside an expression says what it hangs on, and a lane that a tick has not come to has not
/// seen what is new. A value that only another element asked for is not computed.
#[test]
fn what_is_read_further_inside_counts() {
    let defined = "(Control c :default 2)
        (defop same [(x Int)] -> Int x)
        (defop calls [(f (Fn [Int] Int)) (x Int)] -> Int (+ (f x) (sum (for-each [y [x 1]] (f y)))))";
    let names = "n (+ (prev n 0) 1) odd (= (mod n 2) 1) few (min n 2)
        much (if (< n 3) 1 2000000000) bad (float (count (range much))) early (if (= n 2) bad 0.0)";
    for body in [
        // Around it a list changes, and then a Control.
        "(sum (for-each [x [few 1]] (+ x (sum (for-each [y [1 2]] (* y (control c)))))))",
        "(sum (for-each [x [few 1]] (+ x (calls (fn [y] (sum (for-each [z [y 2]] (* z (control c))))) 3))))",
        "(sum (for-each [x [few 1]] (+ x (sum (for-each [y [1 2]] (int (* 1000.0 (seconds tick-dt))))))))",
        // The elements compute in turns.
        "(for-each [x [0 1]] (if (= (mod n 2) x) (same (sum (for-each [y [1 2]] (* y (control c))))) 0))",
        "(for-each [x [0 1 2]] (if (= (mod n 3) x) (sum (for-each [y [1 x]] (+ y (count (range (control c)))))) 0))",
        "(if odd (sum (for-each [y [1 2]] (* y (control c)))) (sum (for-each [y [3 2]] (* y (control c)))))",
        // Some elements see one of the values around them, and the others another one.
        "(for-each [w (if (< n 4) [3] (if (= n 6) [1 1] [1 3]))]
            (sum (for-each [x (append [0] (range (if (= n 6) 1 3)))] (count (filter [1] (fn [q] (< q w)))))))",
        // What an element looks at is what others need.
        "(for-each [w [(if (< n 5) 0 2) (if (< n 9) 2 3)]]
            (for-each [x [1 2]] (for-each [y (if (= x 2) [x] [(if (< n 5) 0 2)])] (for-each [z [2]] w))))",
        // Only an element that is gone has asked for more elements than the engine counts. A function needs its names from
        // outside in any case (FAIL-02), so there it stands in the function.
        "(+ early (sum (for-each [x [1 (if (< n 2) 2 1)]] (sum (for-each [y [1.0 2.0]] (if (= x 2) (* y bad) y))))))",
        "(+ early (sum (for-each [x (if (< n 2) [2 1] [1])] (sum (for-each [y [1.0 2.0]] (if (= x 2) (* y bad) y))))))",
        "(+ early (sum (for-each [x [1 (if (< n 2) 2 1)]] (sum (for-each [y [1.0]] (fold y [1.0 (float x)] (fn [a z] (if (= z 2.0) (float (count (range much))) a))))))))",
    ] {
        for script in [
            "",
            ";; @ 2 c 3",
            ";; @ 4 c 3\n;; @ 5 c 2",
            ";; @ 7 c 1\n;; @ 13 c 5",
        ] {
            let text = format!("{defined}\n(let [{names}] {body})\n{script}");
            let outcome = both_ways(&text);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{text}: {outcome:?}"
            );
        }
    }
}

/// A limit of the engine comes no earlier because something stands: 2050 calls whose elements each hold what can.
#[test]
fn what_stands_takes_no_room_in_the_tick() {
    let calls: Vec<String> = (0..2050).map(|k| format!("(f {k})")).collect();
    let text = format!(
        "(defop f [(x Int)] -> Int (sum (for-each [y [1 2]] (count (range (mod (+ x y) 3))))))
         (sum [{}])",
        calls.join(" ")
    );
    let outcome = both_ways(&text);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
}

/// FAIL-01, FAIL-02: what lacks a value in some ticks, or has something inside that does, gives the same whether things
/// stand or not, also in the ticks after it, and what stood before does not come in its place.
#[test]
fn what_lacks_does_not_stand() {
    let lacking = [
        (
            "late (if (< n 4) 2 4)",
            "late (if (= n 3) (raise \"late\") (if (< n 5) 2 (if (= n 9) (raise \"later\") 4)))",
        ),
        (
            "xs (if odd [1 2 3] [3 1])",
            "xs (if (= (mod n 4) 2) (raise \"xs\") [3 1])",
        ),
        ("same (min n 1)", "same (at! [1 1 1 0 1 1] (min n 7))"),
        ("e (if (< n 4) (A late) (B))", "e (if (= n 5) _ (A late))"),
        (
            "f (fn [x] (+ x late))",
            "f (fn [x] (if (= x n) (raise \"f\") (+ x late)))",
        ),
    ];
    let around = [
        "BODY",
        "(catch (if (= n 7) (raise \"now\") BODY))",
        "(let [b (if (= n 6) (raise \"now\") BODY)] [(came (catch b)) (came (catch (count xs)))])",
        "(for-each [z [1 2 n] :key z] (catch (if (= z 2) (raise \"z\") BODY)))",
        "(let [b BODY] (if (= n 6) (raise \"now\") b))",
    ];
    let came = "(defop came [(r (Result a))] -> Bool (match r ((Ok _) true) ((Err _) false)))";
    let mut without = Vec::new();
    for (k, body) in BODIES.iter().enumerate() {
        for (m, (old, new)) in lacking.into_iter().enumerate() {
            let names = NAMES.replace(old, new);
            assert!(names != NAMES, "{old}");
            let body = around[(k + m) % around.len()].replace("BODY", body);
            let text = format!("{DEFINED}\n{came}\n(let [{names}] {body}){SCRIPT}");
            let outcome = both_ways(&text);
            match outcome {
                Outcome::Values { .. } => {}
                // Which function stands for an element, the model leaves open (INCR-18).
                Outcome::Stop { reason, .. } if reason == "small-instances" => {}
                _ => without.push((text, outcome)),
            }
        }
    }
    assert!(without.is_empty(), "{without:#?}");
}
