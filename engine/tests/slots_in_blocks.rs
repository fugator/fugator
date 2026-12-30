//! What the slots of drawings give where the CPU computes it in blocks, on one thread or on several (`Blocks`): a program gives
//! what it gives without them. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/scenes.rs"]
mod scenes;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, Size, run_in_blocks};
use scenes::Dice;

/// All in blocks that can be, or, with the last, what is worth it.
const WAYS: [Blocks; 3] = [
    Blocks {
        from: 1,
        threads: 1,
        for_a_part: 0,
        rounds: 0,
        stands: false,
    },
    Blocks {
        from: 1,
        threads: 3,
        for_a_part: 0,
        rounds: 0,
        stands: true,
    },
    Blocks {
        from: 256,
        threads: 2,
        for_a_part: 1,
        rounds: 16,
        stands: true,
    },
];

/// What the program gives without blocks, if it gives the same with them, to the bit: 0.0 is not -0.0.
fn every_way(text: &str, size: Size, ticks: usize) -> Outcome {
    let program = Program { text, size };
    let recording = Recording::ticks(ticks);
    let without = run_in_blocks(&program, &recording, Blocks::NONE);
    for blocks in WAYS {
        let with = run_in_blocks(&program, &recording, blocks);
        let [with, without] = [&with, &without].map(|of| format!("{of:?}"));
        assert!(with == without, "{blocks:?} {text}");
    }
    without
}

/// DRAW-22, DRAW-26, DRAW-34, DRAW-43, DRAW-57, LETTER-31, LETTER-43: meshes with their instances, strokes and texts, each with
/// some of its slots.
#[test]
fn blocks_give_what_the_slots_give() {
    type Scene = fn(&mut Dice) -> (String, [u32; 2]);
    let ways: [(Scene, u64); 12] = [
        (Dice::scene, 80),
        (Dice::colors, 20),
        (Dice::crowd, 60),
        (Dice::texts, 40),
        (|dice| dice.moving(true), 20),
        (Dice::closed_net, 4),
        (Dice::level, 4),
        (Dice::groups, 4),
        (Dice::floor, 4),
        (Dice::rims, 4),
        (Dice::tiny, 4),
        (Dice::deep, 4),
    ];
    for (of, seeds) in ways {
        for seed in 1..=seeds {
            let (text, [width, height]) = of(&mut Dice::new(seed));
            let outcome = every_way(&text, Size::Of(width, height), 2);
            assert!(matches!(outcome, Outcome::Values { .. }), "{text}");
        }
    }
}

/// A mesh of so many triangles, small ones beside each other, which a slot moves.
fn many(triangles: usize, outside: &str, options: &str) -> String {
    format!(
        "(defrecord V (pos Vec3) (tone Float) (n Int))
         (let [n (+ (prev n 0) 1) t (* 0.1 (float n)) {outside}
               net (mesh (for-each [k (range {})]
                     (let [of (/ k 3) c (mod k 3)]
                       (V :pos (vec3 (+ -1.0 (* 0.02 (float (+ (mod of 100) (mod c 2))))) (+ -1.0 (* 0.1 (float (+ (/ of 100) (/ c 2))))) 0.0)
                          :tone (float c) :n of))))]
           (draw net {options}))",
        3 * triangles
    )
}

/// DRAW-20, DRAW-26, DRAW-27, DRAW-29: a mesh for each of several instances, in their order or in another one.
#[test]
fn many_corners_are_the_same_for_each_instance() {
    let moves = ":vertex (fn [v i] (with v :pos (+ (* 0.5 v.pos) (vec3 (* 0.2 (sin (+ t i))) (* 0.1 i) (* 0.3 (cos i))))))";
    let shows = ":fragment (fn [f i] (rgba f.tone (* 0.3 i) (/ (float f.n) 700.0) 0.5))";
    for options in [
        "",
        ":instances [0.0 1.0 2.0]",
        ":instances [2.0 0.0 1.0] :order (fn [i] i)",
        ":instances [0.0 1.0 2.0] :depth true",
        ":instances (for-each [k (range 5)] (float k)) :blend :add",
        ":instances (take [0.0 1.0] (- 2 n))",
    ] {
        let options = match options {
            "" => ":vertex (fn [v _] (with v :pos (* 0.5 v.pos) :tone (+ v.tone t)))
                   :fragment (fn [f _] (rgb f.tone f.pos.x (* t f.pos.y)))"
                .to_string(),
            of => format!("{of} {moves} {shows}"),
        };
        let outcome = every_way(&many(700, "", &options), Size::Of(48, 27), 3);
        assert!(matches!(outcome, Outcome::Values { .. }), "{options}");
    }
}

/// Whether each tick has a picture of a program that ends with this drawing, if it gives the same in every way: the picture, or
/// why it has none.
fn shows_or_says(text: &str, drawing: &str) -> bool {
    every_way(text, Size::Of(32, 18), 4);
    let (before, drawn) = text.split_once(drawing).expect("it draws");
    let drawn = drawn.strip_suffix("))").expect("it ends so");
    let text = format!(
        "{before}(match (catch {drawing}{drawn})) ((Ok bild) \"ein Bild\") ((Err f) f.text)))"
    );
    let outcome = every_way(&text, Size::Of(32, 18), 4);
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{outcome:?} {text}"
    );
    format!("{outcome:?}").matches("ein Bild").count() == 4
}

/// FAIL-02, FAIL-12, FAIL-19: where a value from outside lacks, only a slot that needs it for an element that is drawn lacks its
/// own, and the first of these elements says why.
#[test]
fn a_slot_lacks_what_an_element_needs_from_outside() {
    let mut values = 0;
    let mut fail = 0;
    for outside in [
        "a (if (= (mod n 3) 1) (raise \"x\") 0.1)",
        "a (if (> n 2) (raise \"y\") t)",
        "a (if (> n 0) (raise \"z\") t)",
    ] {
        for vertex in [
            "(* a v.pos)",
            "(if (= v.n 170) (* a v.pos) v.pos)",
            "(if (> i 1.5) (* a v.pos) v.pos)",
            "(if (> i 9.5) (* a v.pos) v.pos)",
            "(if (= v.n 60) (* b v.pos) (if (= v.n 170) (* a v.pos) v.pos))",
            "(* (or-else (at two v.n) 0.75) v.pos)",
        ] {
            for more in ["", ":order (fn [i] (- 0.0 i))"] {
                let options = format!(
                    ":instances [0.0 1.0 2.0] {more} :vertex (fn [v i] (with v :pos {vertex}))
                     :fragment (fn [f i] (rgb f.tone i 0.5))"
                );
                let outside = format!(
                    "{outside} b (if (= (mod n 4) 2) (raise \"b\") 0.3) two (bounded [0.5 1.0] 2)"
                );
                let drawn = many(200, &outside, &options);
                let is_a_picture = shows_or_says(&drawn, "(draw net");
                values += usize::from(is_a_picture);
                fail += usize::from(!is_a_picture);
            }
        }
    }
    assert!(values > 10 && fail > 5, "{values} {fail}");
}

/// FAIL-19, DRAW-57, DRAW-60: the same for the slots of strokes, which are no code of a graphics card and may say themselves why
/// they have no value.
#[test]
fn a_slot_of_strokes_says_why_it_has_no_value() {
    let mut values = 0;
    let mut fail = 0;
    let curve = ":curve (fn [k] (curve [(vec2 -1.0 (* 0.02 k)) (vec2 a 0.5) (vec2 0.5 (* 0.01 k)) (vec2 1.0 0.0)]))";
    let widths = [
        "0.1",
        "(* a k)",
        "(if (> k 40.0) a 0.1)",
        "(if (> k 40.0) (raise (str \"at \" k)) 0.1)",
        "(if (> k 20.0) (if (> k 40.0) a (raise \"small\")) 0.1)",
    ];
    let colors = [
        "(rgba 1.0 a 0.5 0.5)",
        "(if (= k 30.0) (raise \"color\") (rgb 1.0 0.5 0.2))",
    ];
    for outside in ["0.1", "(* 0.1 t)", "(if (> n 2) (raise \"y\") t)"] {
        for (width, color) in widths.iter().flat_map(|w| colors.map(|c| (w, c))) {
            for more in [
                "",
                ":order (fn [k] (- 0.0 k))",
                ":id (fn [k] (int (/ k 10.0)))",
            ] {
                let text = format!(
                    "(let [n (+ (prev n 0) 1) t (* 0.1 (float n)) a {outside} ks (for-each [k (range 60)] (float k))]
                       (draw-strokes ks {curve} :width (fn [k] {width}) :color (fn [k] {color}) {more}
                         :fragment (fn [f k] (* f.color (rgba 1.0 1.0 1.0 0.5)))))"
                );
                let is_a_picture = shows_or_says(&text, "(draw-strokes ks");
                values += usize::from(is_a_picture);
                fail += usize::from(!is_a_picture);
            }
        }
    }
    assert!(values > 10 && fail > 30, "{values} {fail}");
}
