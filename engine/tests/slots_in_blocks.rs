//! What the slots of drawings give where the CPU computes it in blocks, on one thread or on several (`Blocks`): a program gives
//! what it gives without them. What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/scenes.rs"]
mod scenes;

use std::time::Duration;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, Size, run_in_blocks};
use scenes::Dice;

/// A random program with the size of its target.
type Scene = fn(&mut Dice) -> (String, [u32; 2]);

/// All in blocks that can be, or, with the last, what is worth it.
const WAYS: [Blocks; 3] = [
    Blocks {
        from: 1,
        threads: 1,
        for_a_part: 0,
        rounds: 0,
        stands: false,
        samples: false,
        ahead: false,
        beside: Duration::ZERO,
        apart: Duration::MAX,
    },
    Blocks {
        from: 1,
        threads: 3,
        for_a_part: 0,
        rounds: 0,
        stands: true,
        samples: true,
        ahead: true,
        beside: Duration::ZERO,
        apart: Duration::MAX,
    },
    Blocks {
        from: 256,
        threads: 2,
        for_a_part: 1,
        rounds: 16,
        stands: true,
        samples: true,
        ahead: true,
        beside: Duration::ZERO,
        apart: Duration::MAX,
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
    let ways: [(Scene, u64); 12] = [
        (Dice::scene, 36),
        (Dice::colors, 8),
        (Dice::crowd, 24),
        (Dice::texts, 16),
        (|dice| dice.moving(true), 8),
        (Dice::closed_net, 2),
        (Dice::level, 2),
        (Dice::groups, 2),
        (Dice::floor, 2),
        (Dice::rims, 2),
        (Dice::tiny, 2),
        (Dice::deep, 2),
    ];
    for (of, seeds) in ways {
        for seed in 1..=seeds {
            let (text, [width, height]) = of(&mut Dice::new(seed));
            let outcome = every_way(&text, Size::Of(width, height), 2);
            assert!(matches!(outcome, Outcome::Values { .. }), "{text}");
        }
    }
}

/// DRAW-22, DRAW-29, DRAW-43, DRAW-44, DRAW-48, DRAW-91: a target is painted in bands, some of them at once where there are several
/// threads. This one has three.
#[test]
fn bands_at_once_give_what_one_after_the_other_gives() {
    let ways: [Scene; 5] = [
        Dice::scene,
        Dice::colors,
        Dice::crowd,
        Dice::texts,
        Dice::level,
    ];
    for of in ways {
        for seed in 101..=102 {
            let (text, _) = of(&mut Dice::new(seed));
            let outcome = every_way(&text, Size::Of(220, 160), 1);
            assert!(matches!(outcome, Outcome::Values { .. }), "{text}");
        }
    }
}

/// So many layers of a triangle, each with this in its texels, that cover all of a target or a part of it.
fn layers(layers: usize, wide: f32, options: &str) -> String {
    format!(
        "(defrecord V (pos Vec3) (n Int)) (defrecord W (nr Int) (on Bool) (hue Color))
         (let [n (+ (prev n 0) 1) t (* 0.1 (float n))
               ground (generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y (* p.uv.x p.uv.y) 1.0)))
               net (mesh (for-each [p [(vec3 -9.0 -9.0 0.0) (vec3 9.0 -9.0 0.0) (vec3 0.0 9.0 0.0)]]
                     (V :pos (* {wide:?} p) :n 3)))]
           (draw net :instances (range {layers})
             :vertex (fn [v i] (with v :pos (+ v.pos (vec3 0.0 (* (float i) t) (* 0.1 (float i))))))
             {options}))"
    )
}

/// DRAW-29, DRAW-43, DRAW-47, DRAW-50: so many shapes lie one above the other that the values of a band do not wait for all of them,
/// and others end before it or wait longer.
#[test]
fn a_band_with_many_layers_goes_on_later() {
    let hue = ":fragment (fn [f i] (* 0.3 (rgba f.pos.x (* 0.1 (float i)) f.pos.y 1.0)))";
    for (many, wide, height, options) in [
        (9, 1.0, 520, hue.to_string()),
        (9, 1.0, 260, format!("{hue} :blend :max")),
        (9, 1.0, 260, format!("{hue} :into ground")),
        (7, 0.05, 260, format!("{hue} :into ground")),
        (9, 1.0, 260, ":fragment (fn [f i] (+ f.n i)) :blend :replace".to_string()),
        (
            9,
            1.0,
            260,
            ":fragment (fn [f i] (W :nr (+ f.n i) :on (> f.pos.x 0.0) :hue (rgb f.pos.y 0.0 1.0))) :blend :replace"
                .to_string(),
        ),
        (9, 0.1, 260, ":fragment (fn [f i] (* (float i) f.pos.x))".to_string()),
        (9, 1.0, 260, format!("{hue} :depth true")),
    ] {
        let text = layers(many, wide, &options);
        let outcome = every_way(&text, Size::Of(130, height), 1);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{outcome:?} {text}"
        );
    }
}

/// Bands go at once only where there is room for all that their texels get and give: a drawing beside a long list has values,
/// however many threads there are.
#[test]
fn bands_at_once_leave_room_for_a_long_list() {
    let sixteen = |of: &dyn Fn(usize) -> String| (0..16).map(of).collect::<String>();
    let record = sixteen(&|k| format!(" (f{k} IVec3)"));
    let numbers = sixteen(&|k| format!(" :f{k} (ivec3 i f.n i)"));
    let text = layers(
        4,
        1.0,
        &format!(":fragment (fn [f i] (Many{numbers})) :blend :replace"),
    );
    let lists = [1, 2, 3, 4]
        .map(|k| format!("list{k} (for-each [k (range 500000)] (vec3 (float k) 0.0 0.0))"));
    let long = format!(
        "(defrecord Many{record}) (let [{} many (+ (count list1) (count list2) (count list3) (count list4)) n (+ (prev n 0) 1)",
        lists.join(" ")
    );
    let text = text
        .replace("(let [n (+ (prev n 0) 1)", &long)
        .replace("(range 4)", "(range (min 4 many))");
    // Without the blocks the lists take more room.
    for blocks in WAYS {
        let size = Size::Of(130, 520);
        let outcome = run_in_blocks(&Program { text: &text, size }, &Recording::ticks(1), blocks);
        assert!(matches!(outcome, Outcome::Values { .. }), "{blocks:?}");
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

/// A port without a value until its island sends in the fourth tick.
const LATE: &str = "(defisland a :tick 60 :out [(w Float :init (at! [0.5] 3))]
    (let [m (+ (prev m 0) 1)] (if (> m 3) (send 0.2 -> w) (nothing))))";

/// In how many of five ticks a program that ends with this drawing has a picture, if it gives the same in every way: the picture,
/// or why it has none; none where the engine stops, for the same reason in every way.
fn pictures(text: &str, drawing: &str) -> Option<usize> {
    let size = Size::Of(32, 18);
    every_way(text, size, 5);
    let (before, drawn) = text.split_once(drawing).expect("it draws");
    let drawn = drawn.strip_suffix("))").expect("it ends so");
    let text = format!(
        "{before}(match (catch {drawing}{drawn})) ((Ok bild) \"ein Bild\") ((Err f) f.text)))"
    );
    match every_way(&text, size, 5) {
        outcome @ Outcome::Values { .. } => {
            Some(format!("{outcome:?}").matches("ein Bild").count())
        }
        Outcome::Stop { .. } => None,
        other => panic!("{other:?} {text}"),
    }
}

/// FAIL-02, FN-03, IF-02: a function has no value where a name that it reads from outside has none. Where a port has none yet, this
/// counts only once an element needs it, also where the blocks would have it computed before.
#[test]
fn a_slot_lacks_what_it_needs_from_outside() {
    let raised = "(if (= (mod n 3) 1) (raise \"x\") 0.1)";
    for (outside, factor, drawn) in [
        ("0.1", "a", Some(5)),
        (raised, "a", Some(3)),
        (raised, "(if (= v.n 999) a 1.0)", Some(3)),
        ("0.1", "(or-else (at two v.n) 0.75)", Some(5)),
        // No corner ever, one of the last instance, one that comes while the port has none, and one that comes later.
        ("0.1", "(if (= v.n 999) (port a w) 1.0)", Some(5)),
        (
            "0.1",
            "(if (and (= v.n 170) (> i 1.5)) (port a w) 1.0)",
            None,
        ),
        ("0.1", "(if (> v.n (- 260 (* 40 n))) (port a w) 1.0)", None),
        (
            "0.1",
            "(if (> v.n (- 360 (* 40 n))) (port a w) 1.0)",
            Some(5),
        ),
    ] {
        for more in ["", ":order (fn [i] (- 0.0 i))"] {
            let options = format!(
                ":instances [0.0 1.0 2.0] {more} :vertex (fn [v i] (with v :pos (* {factor} v.pos)))
                 :fragment (fn [f i] (rgb f.tone i 0.5))"
            );
            let outside = format!("a {outside} two (bounded [0.5 1.0] 2)");
            let text = format!("{LATE} {}", many(200, &outside, &options));
            assert_eq!(pictures(&text, "(draw net"), drawn, "{text}");
        }
    }
}

/// FAIL-19, DRAW-57, DRAW-60: the same for the slots of strokes, which are no code of a graphics card and may say themselves why
/// they have no value. The first element that is drawn says why.
#[test]
fn a_slot_of_strokes_says_why_it_has_no_value() {
    let mut seen = [0; 6];
    let curve = ":curve (fn [k] (curve [(vec2 -1.0 (* 0.02 k)) (vec2 a 0.5) (vec2 0.5 (* 0.01 k)) (vec2 1.0 0.0)]))";
    let widths = [
        "(* a k)",
        "(if (> k 40.0) (raise (str \"at \" k)) 0.1)",
        "(if (> k 20.0) (if (> k 40.0) (port a w) (raise \"small\")) 0.1)",
        "(if (> k 99.0) (port a w) 0.1)",
        "(if (> k (- 90.0 (* 10.0 (float n)))) (port a w) 0.1)",
        "(if (> k 40.0) (or-else (Some 0.1) (port a w)) 0.2)",
    ];
    let colors = [
        "(rgba 1.0 a 0.5 0.5)",
        "(if (= k (* 30.0 (float (mod n 2)))) (raise \"color\") (rgb 1.0 0.5 0.2))",
    ];
    let options = [
        "",
        ":order (fn [k] (- 0.0 k))",
        ":id (fn [k] (int (/ k 10.0)))",
    ];
    let slots = widths.iter().flat_map(|w| colors.map(|c| (w, c)));
    for (number, (width, color)) in slots.enumerate() {
        for outside in ["(* 0.1 t)", "(if (> n 2) (raise \"y\") t)"] {
            let more = options[number % options.len()];
            let text = format!(
                "{LATE} (let [n (+ (prev n 0) 1) t (* 0.1 (float n)) a {outside} ks (for-each [k (range 60)] (float k))]
                   (draw-strokes ks {curve} :width (fn [k] {width}) :color (fn [k] {color}) {more}
                     :fragment (fn [f k] (* f.color (rgba 1.0 1.0 1.0 0.5)))))"
            );
            if let Some(count) = pictures(&text, "(draw-strokes ks") {
                seen[count] += 1;
            }
        }
    }
    assert!(
        seen[0] > 0 && seen[5] > 0 && seen[1..5].iter().any(|&n| n > 0),
        "{seen:?}"
    );
}
