//! Rasters whose texels the CPU computes in blocks, on one thread or on several (`Blocks`): a program gives
//! what it gives without them. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/clips.rs"]
mod clips;
#[path = "shared/cues.rs"]
mod cues;
#[path = "shared/late.rs"]
mod late;
#[path = "shared/rasters.rs"]
mod rasters;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};
use std::time::Duration;

/// Every raster in blocks, also one of a single texel.
fn on(threads: usize) -> Blocks {
    Blocks {
        from: 1,
        threads,
        for_a_part: 0,
        rounds: 0,
        stands: true,
        samples: true,
        ahead: true,
        beside: Duration::ZERO,
        apart: Duration::ZERO,
    }
}

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

/// What the program gives without blocks, if it gives the same with them.
fn both_ways(program: &Program<'_>, ticks: usize) -> Outcome {
    let recording = Recording::of_block(program.text, ticks);
    let without = run_in_blocks(program, &recording, Blocks::NONE);
    for threads in [1, 3] {
        let with = run_in_blocks(program, &recording, on(threads));
        assert_eq!(shown(&with), shown(&without), "{}", program.text);
    }
    without
}

/// RASTER-09: the texels are the same, and the engine stops at the same programs for the same reason, such as a number
/// for which it has no room where a texel needs it (IF-02).
#[test]
fn blocks_give_what_the_delegate_gives() {
    for text in rasters::all_programs().chain(late::programs()) {
        both_ways(&rasters::program(&text), 4);
    }
}

/// COLL-77: a number that is not one among the others, first, last and between them, in a list that a loop goes over.
#[test]
fn the_largest_beside_what_is_no_number_is_the_same() {
    for number in [
        "(/ (float k) zero)",
        "(/ zero (float (mod k 2)))",
        "(/ zero (float (- 2 k)))",
    ] {
        for of in ["min-of", "max-of"] {
            let text = format!(
                "(let [n (+ (prev n 0) 1) zero (* 0.0 (float n)) l (for-each [k (range 3)] {number})]
                   (generate (vox 20 10 1) (fn [p] ({of} (bounded (filter (bounded l 4) (fn [x] (< p.px.x 15))) 3) :else 7.0))))"
            );
            let outcome = both_ways(&Program::new(&text), 2);
            assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        }
    }
}

/// The same in every tick of a `Timeline`, whose clips come and go (LINE-40 to LINE-48).
#[test]
fn a_clip_is_the_same_in_blocks() {
    for text in clips::programs() {
        let outcome = both_ways(&rasters::program(&text), clips::TICKS);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
    }
}

/// What each element of a list has of its own where it reads a track: a place that runs, state, ids, random numbers and
/// whether it has just begun (LINE-47, LINE-54), in the place, behind `:else`, in a clip or in an operator.
const OF_EACH: &[&str] = &[
    "(track t.v (playhead t) :else 0.0)",
    "(track t.v k :else (let [z (+ (prev z 0.0) 1.0)] z))",
    "(track t.v k :else (smooth h 0.1))",
    "(track t.v k :else (counted))",
    "(track t.v k :else (if (entered?) 1.0 2.0))",
    "(track t.v k :else (random))",
    "(track t.b k :else 0.5)",
    "(track t.r k :else 0.5)",
    "(let [z (+ (prev z 0.0) 1.0)] (track t.v k :else z))",
];

/// Each of these bodies in a `for-each` that has one element more in each tick.
fn lists() -> impl Iterator<Item = String> {
    let program = |body: &&str| {
        format!(
            "(Timeline t
               (Track v (Clip (fn [x] (seconds x)) 0:00.04 :until 0:00.12 :fade-in 0.03))
               (Track b (Clip (fn [x] (if (entered?) 1.0 0.0)) 0:00.04))
               (Track r (Clip (fn [x] (random)) 0:00.04 :fade-in 0.03)))
             (defop counted [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
             (let [n (+ (prev n 0) 1) k (playhead t) h (seconds k)] (for-each [p (range n)] {body}))"
        )
    };
    OF_EACH.iter().map(program)
}

/// The same in lists whose elements each read a track with something of their own (LINE-47, LINE-54).
#[test]
fn what_each_element_has_of_its_own_stays_its_own_beside_a_clip() {
    for text in lists() {
        let outcome = both_ways(&Program::new(&text), clips::TICKS);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
    }
}

/// The same in every tick of a way that a cue goes from one case of an enum to another (CUE-28, CUE-29).
#[test]
fn a_blend_of_a_cue_gives_the_same_in_blocks() {
    for text in cues::PROGRAMS {
        let outcome = both_ways(&Program::new(text), cues::TICKS);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    }
}

/// The same where the texels are too few for a kernel that is larger than what one of them needs, in many
/// rasters of one `generate`, of which each has another number of texels.
#[test]
fn small_rasters_give_the_same() {
    let calls = (1..10).map(|k| {
        let before = k - 1;
        format!("(defop g{k} [(x Float)] -> Float (+ (g{before} x) (g{before} (* x 2.0))))")
    });
    let calls: String = calls.collect();
    for branch in ["(g9 p.uvw.x)", "(g2 p.uvw.x)", "(/ (g1 p.uvw.x) zero)"] {
        let text = format!(
            "(defop g0 [(x Float)] -> Float (+ x 1.0)) {calls}
             (let [zero 0.0 t (+ (prev t 0.0) 1.0)]
               (for-each [k (range 6)] (generate (vox 16 (+ 14 (* k k k)) 1) (fn [p]
                 (if (< p.uvw.x 2.0) (+ (* t p.uvw.x) (float k)) {branch})))))"
        );
        let program = Program::new(&text);
        let as_ever = Blocks {
            threads: 2,
            ..Blocks::default()
        };
        let recording = Recording::ticks(2);
        let with = run_in_blocks(&program, &recording, as_ever);
        assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
        assert_eq!(shown(&with), shown(&both_ways(&program, 2)), "{text}");
    }
}

/// The same in a loop whose condition has many ways through the same steps, as each of them is looked at once,
/// and where each raster reads a part of a large one.
#[test]
fn a_kernel_is_made_in_time() {
    let holds = (1..100).map(|k| format!("b{k} (if b{0} b{0} false)", k - 1));
    let holds: Vec<String> = holds.collect();
    let text = format!(
        "(let [zero 0.0 t (+ zero 0.5)] (generate (vox 16 16 1) (fn [p]
           (iterate-until p.uvw.x (fn [a i] (+ a t)) (fn [a] (let [b0 (< 0 1) {}] b99)) :max 4))))",
        holds.join(" ")
    );
    let tiles = "(defenum E (A) (B) (C)) (let [map (generate (vox 480 32 1)
           (fn [p] (if (< (mod p.px.x 5) 2) (A) (if (< p.uvw.y 0.3) (B) (C)))))]
         (for-each [k (range 30)] (generate (vox 16 16 1) (fn [p]
           (match (texel map (ivec3 (+ (* 16 k) p.px.x) p.px.y 0)) ((A) 0.5) ((B) p.uvw.x) ((C) (float k)))))))";
    for text in [&text, tiles] {
        let program = Program::new(text);
        let outcome = both_ways(&program, 2);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        let as_ever = run_in_blocks(&program, &Recording::ticks(2), Blocks::default());
        assert_eq!(shown(&as_ever), shown(&outcome), "{text}");
    }
}

/// RASTER-50: the channels of a colour are rounded the same way.
#[test]
fn a_colour_is_rounded_as_ever() {
    let program = rasters::program(rasters::ROUNDED);
    let outcome = both_ways(&program, rasters::TICKS_OF_ROUNDED);
    assert!(matches!(outcome, Outcome::Values { .. }));
}

/// The same for rasters with more texels than a thread takes at once.
#[test]
fn large_rasters_give_the_same() {
    let large = |text: String| text.replace("(vox 5 3 2)", "(vox 130 90 1)");
    let bodies = [
        "(let [v (- p.uvw.x h)] (if (< p.px.y 45) (* v v) (/ v 3.0)))",
        "(if (< p.uvw.y 0.999) p.uvw.x (/ p.uvw.x 0.0))",
        "(hash-float p.px.x p.px.y count)",
        "(vec3 p.uvw.x h (float (+ (* 130 p.px.y) p.px.x)))",
    ];
    let bodies = bodies.iter().map(|body| {
        format!(
            "(let [count (+ (prev count 0) 1) h (float count)]
               (generate (vox 130 90 2) (fn [p] {body})))"
        )
    });
    let loops = rasters::loops().step_by(3);
    let late = late::programs().map(|text| text.replace("(vox 3 2 1)", "(vox 3 5000 1)"));
    for text in loops.map(large).chain(bodies).chain(late) {
        both_ways(&rasters::program(&text), 2);
    }
}

/// Numbers around the whole ones, at the ends of what they can be, both zeros, and what is not finite.
const FLOATS: &[&str] = &[
    "-300000000000000000000000000000000000000.0",
    "-2147483648.0",
    "-8388607.5",
    "-1.5",
    "-1.0",
    "-0.5",
    "-0.000000000000000000000000000000000000000000001",
    "-0.0",
    "0.0",
    "0.1",
    "0.5",
    "1.0",
    "2.5",
    "8388608.0",
    "2147483648.0",
    "300000000000000000000000000000000000000.0",
    "(/ 1.0 0.0)",
    "(/ -1.0 0.0)",
    "(/ 0.0 0.0)",
];

const INTS: &[&str] = &[
    "-2147483648",
    "-2147483647",
    "-7",
    "-1",
    "0",
    "1",
    "16777217",
    "2147483647",
];

/// Each operator over the texels of rasters, at every pair of these numbers (NUM-03 to NUM-21, LIB-05 to
/// LIB-28, RAND-05).
#[test]
fn each_operator_gives_the_same_at_the_edges() {
    let over = |numbers: &[&str], operators: &[&str]| {
        let count = numbers.len();
        // The number with this step of the place.
        let one_of = |step: &str| {
            let others = numbers[1..].iter().zip(1..);
            others.fold(numbers[0].to_string(), |rest, (x, k)| {
                format!("(if (= {step} {k}) {x} {rest})")
            })
        };
        for operator in operators {
            let text = |size: &str, [x, y]: [&str; 2]| {
                format!(
                    "(let [a (generate (vox {size} 1) (fn [p] {x})) b (generate (vox {size} 1) (fn [p] {y}))]
                       (generate (vox {size} 1) (fn [p] (let [x (texel a p.px) y (texel b p.px)] {operator}))))"
                )
            };
            let all = text(
                &format!("{count} {count}"),
                [&one_of("p.px.x"), &one_of("p.px.y")],
            );
            let outcome = both_ways(&Program::new(&all), 1);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{all}: {outcome:?}"
            );
        }
    };
    let common = [
        "(+ x y)",
        "(- x y)",
        "(* x y)",
        "(/ x y)",
        "(min x y)",
        "(max x y)",
        "(clamp x y x)",
        "(clamp x -1.0 y)",
        "(< x y)",
        "(> x y)",
        "(<= x y)",
        "(>= x y)",
        "(= x y)",
        "(hash x y)",
        "(- (abs x))",
    ];
    let of_float = [
        "(floor x)",
        "(ceil x)",
        "(round x)",
        "(fract x)",
        "(sqrt x)",
        "(floor-int x)",
        "(ceil-int x)",
        "(round-int x)",
        "(int x)",
    ];
    over(FLOATS, &[&common[..], &of_float].concat());
    let common = common.map(|operator| operator.replace("-1.0", "-1"));
    let of_int = common.iter().map(String::as_str);
    let of_int: Vec<&str> = of_int.chain(["(mod x y)", "(float x)"]).collect();
    over(INTS, &of_int);
    over(
        &["true", "false"],
        &["(and x y)", "(or x y)", "(not x)", "(= x y)", "(hash x y)"],
    );
}

/// Bodies of a delegate with something that a texel may need.
const NEEDING: [&str; 4] = [
    "(if NEEDED READER p.uvw.x)",
    "(let [unused READER] (if NEEDED unused 1.0))",
    "(match (if NEEDED (A) (B)) ((A) READER) ((B) 2.0))",
    "(fold 0.0 (range 2) (fn [a k] (+ a (if NEEDED READER 1.0))))",
];

/// What no texel needs, and what one of them needs.
const BY_NONE: [&str; 2] = ["(< 40 p.px.x)", "(and (= p.px.x 1) (= p.px.y 99))"];
const BY_ONE: [&str; 2] = ["true", "(and (= p.px.x 39) (= p.px.y 19))"];

/// Whether such a raster is there, with these names outside of the delegate.
fn is_there(outside: &str, body: &str, (needed, reader): (&str, &str)) -> bool {
    let port = "(defisland i :tick 60 :out [(n Float)] (let [u (prev u 0.0)] u))";
    let body = body.replace("NEEDED", needed).replace("READER", reader);
    let text = format!(
        "(defenum E (A) (B)) {port}\n(let [t (+ (prev t 0.0) 1.0) {outside}] (generate (vox 40 20 1) (fn [p] {body})))"
    );
    let outcome = both_ways(&Program::new(&text), 2);
    matches!(outcome, Outcome::Values { .. })
}

/// IF-02: what no texel needs is not computed. Where a texel needs it, be it a single one, it stops the engine.
#[test]
fn what_no_texel_needs_is_not_computed() {
    const MANY: &str = "(float (sum (range 2000000000)))";
    for reader in [
        "MANY",
        "(port i n :init MANY)",
        "(let [v (vec2 MANY t)] v.x)",
        "(let [f (fn [x] (+ x MANY))] (f 1.0))",
        "(if (< p.uvw.y 2.0) MANY t)",
        "(fold 0.0 (range 3) (fn [a k] (if (< a 1.0) (+ a 0.5) MANY)))",
    ] {
        let reader = &reader.replace("MANY", MANY);
        for body in NEEDING {
            for needed in BY_NONE {
                assert!(is_there("", body, (needed, reader)), "{body} {reader}");
            }
            for needed in BY_ONE {
                assert!(!is_there("", body, (needed, reader)), "{body} {reader}");
            }
        }
    }
}

/// FAIL-02: a delegate needs its names from outside like arguments, whatever its texels do with them.
#[test]
fn a_delegate_needs_its_names_from_outside() {
    let outside = "whole (count (range 2000000000))
        number (float whole)
        record (vec2 number t)
        raster (generate (vox 2 2 1) (fn [q] number))
        lifted (* (generate (vox 40 20 1) (fn [q] t)) number)
        list (for-each [k (range 3)] (+ (float k) number))";
    for reader in [
        "number",
        "(float whole)",
        "record.x",
        "(texel raster (ivec3 0 0 0))",
        "(texel lifted p.px)",
        "(fold 0.0 list (fn [a x] (+ a x)))",
        "(let [f (fn [x] (+ x number))] (f 1.0))",
        "(if (< p.uvw.y 2.0) number (texel raster (ivec3 0 0 0)))",
        "(fold 0.0 (range 3) (fn [a k] (if (< a 1.0) (+ a 0.5) number)))",
    ] {
        for body in NEEDING {
            for needed in BY_NONE.into_iter().chain(BY_ONE) {
                assert!(
                    !is_there(outside, body, (needed, reader)),
                    "{body} {reader}"
                );
            }
        }
    }
}

/// The same where each region of a raster needs something else from outside.
#[test]
fn each_region_has_what_it_needs() {
    let names = (0..12).map(|k| format!("n{k} (+ t {k}.0)"));
    let names: Vec<String> = names.collect();
    let regions = |of: &str| {
        (0..12).fold("t".to_string(), |rest, k| {
            format!("(if (and (< {k} {of}) (< {of} {})) n{k} {rest})", k + 3)
        })
    };
    for of in ["(/ p.px.x 8)", "(/ p.px.y 10)", "(mod p.px.x 14)"] {
        let text = format!(
            "(let [t (+ (prev t 0.0) 1.0) {}] (generate (vox 120 150 1) (fn [p] {})))",
            names.join(" "),
            regions(of)
        );
        let outcome = both_ways(&Program::new(&text), 3);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    }
}

/// TYPE-11: a value from outside whose type holds itself in a list, with and without elements there: the making
/// of a kernel ends, whether it is one or not.
#[test]
fn a_type_can_hold_itself() {
    let types = "(defenum T (Leaf) (Node (List T))) (defrecord P (a Int) (l (List P)))
         (defenum U (X P) (Y)) (defenum W (V (List U)) (K))";
    let trees = [
        "(Leaf)",
        "(Node [])",
        "(iterate (Leaf) 200 (fn [t i] (Node [t])))",
    ];
    let read =
        "(match v ((Leaf) 1) ((Node x) (fold 0 (bounded x 2) (fn [s q] (+ s (match q ((Leaf) 2)
         ((Node y) (fold 0 (bounded y 2) (fn [s r] (match r ((Leaf) 3) ((Node z) 4)))))))))))";
    let trees = trees.map(|v| (v, read));
    let records = [
        "(P :a 1 :l [])",
        "(iterate (P :a 1 :l []) 200 (fn [p i] (P :a i :l [p])))",
    ];
    let records = records.map(|v| (v, "(fold v.a (bounded v.l 2) (fn [s q] (+ s q.a)))"));
    let bodies = trees.into_iter().chain(records);
    let mut texts: Vec<String> = bodies
        .map(|(value, body)| {
            format!("(let [v {value}] (generate (vox 3 2 1) (fn [p] (float (+ p.px.x {body})))))")
        })
        .collect();
    // Nobody knows a value of the first case.
    texts.push(
        "(match (V (list U)) ((K) (fill (vox 3 2 1) 0.0)) ((V v) (generate (vox 3 2 1) (fn [p]
           (fold p.uvw.x (bounded v 2) (fn [s q] (match q ((X p) (float p.a)) ((Y) s))))))))"
            .to_string(),
    );
    // Nor what type the parameter of an operator has.
    for body in [
        "(match q ((X p) (float p.a)) ((Y) s))",
        "(let [w (with q :a 2)] (float w.a))",
        "(xfade q ((X p) (float p.a)) ((Y) s))",
    ] {
        let element = if body.starts_with("(let") { "P" } else { "U" };
        texts.push(format!(
            "(defop f [(v (List {element}))] -> (Volume Float) (generate (vox 3 2 1) (fn [p]
               (fold p.uvw.x (bounded v 2) (fn [s q] {body}))))) (f (list {element}))"
        ));
    }
    for text in texts {
        let text = format!("{types} {text}");
        let outcome = both_ways(&Program::new(&text), 1);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
    }
}
