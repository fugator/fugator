//! Relations between the answers to programs that draw (AGENTS.md rule 30). What such a program gives is not
//! stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Texels, Value, run};

const SIZE: Size = Size::Of(16, 9);

/// What the programs below draw with: triangles and strokes that lie over each other, some of them seen through.
const SCENE: &str = "
(defrecord V (pos Vec2) (color Color))
(defrecord P (pos Vec3) (color Color))
(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color) (id Int))
(defrecord Kachel (ort Vec2) (rang Int))
(defop ecke [(x Float) (y Float) (a Float)] -> V (V :pos (vec2 x y) :color (rgba 0.9 0.3 y a)))
(defop raum [(x Float) (y Float) (z Float) (r Float)] -> P (P :pos (vec3 x y z) :color (rgb r 0.5 z)))
(defop strich [(x Float) (y Float) (b Float) (a Float) (id Int)] -> Strich
  (Strich :curve (curve [(vec2 -1.5 y) (vec2 x 1.0) (vec2 (- 0.0 x) -1.0) (vec2 1.5 y)])
          :width b :color (rgba 0.2 0.7 0.4 a) :id id))
(let [zeit (+ (prev zeit 0.0) 0.125)
      drei (mesh [(ecke -1.5 -0.8 0.5) (ecke 1.2 zeit 0.75) (ecke 0.1 0.9 1.0)
                  (ecke -0.5 -0.9 0.25) (ecke 1.7 -0.7 1.0) (ecke 0.4 0.6 0.5)])
      tief (mesh [(raum -1.0 -0.9 0.0 0.9) (raum 1.0 -0.9 0.0 0.1) (raum 0.0 0.9 zeit 0.4)
                  (raum -1.0 0.8 -1.0 0.2) (raum 1.0 0.8 -1.0 0.3) (raum 0.0 -0.9 -1.0 0.8)])
      striche [(strich zeit 0.5 0.4 0.5 1) (strich 0.3 -0.25 0.1 1.0 2) (strich -2.0 zeit 0.7 0.75 1)]
      orte [(Kachel :ort (vec2 -0.5 0.0) :rang 2) (Kachel :ort (vec2 zeit 0.25) :rang 1)
            (Kachel :ort (vec2 0.0 0.0) :rang 3)]
      grund (generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y zeit 0.5)))]
";

fn outcome(expression: &str) -> Outcome {
    let text = format!("{SCENE}  {expression})");
    let program = Program {
        text: &text,
        size: SIZE,
    };
    run(&program, &Recording::ticks(3))
}

/// The value of each tick, its numbers as their bits.
fn drawn(expression: &str) -> Vec<String> {
    values(expression).iter().map(bits).collect()
}

fn values(expression: &str) -> Vec<Value> {
    match outcome(expression) {
        Outcome::Values { ticks, .. } => ticks.into_iter().filter_map(|tick| tick.value).collect(),
        other => panic!("no values for {expression}: {other:?}"),
    }
}

/// A `Float` shown takes both zeros for different numbers, and no two others for the same.
fn bits(value: &Value) -> String {
    format!("{value:?}")
}

/// The four channels of each texel of the raster of each tick.
fn colours(expression: &str) -> Vec<Vec<[f32; 4]>> {
    let channels = |texel: &Value| match texel {
        Value::Vector(of) => match of.as_slice() {
            &[
                Value::Float(r),
                Value::Float(g),
                Value::Float(b),
                Value::Float(a),
            ] => [r, g, b, a],
            other => panic!("no colour: {other:?}"),
        },
        other => panic!("no colour: {other:?}"),
    };
    let ticks = values(expression).into_iter().map(|value| match value {
        Value::Raster {
            texels: texels @ Texels::Vector(_),
            ..
        } => texels.values().map(|value| channels(&value)).collect(),
        other => panic!("no raster of colours for {expression}: {other:?}"),
    });
    ticks.collect()
}

/// Each two draw the same, by the rules that are named, down to the bits.
#[test]
fn what_is_left_out_is_what_the_rules_say() {
    let pairs = [
        // DRAW-22, DRAW-24.
        ("(draw drei)", "(draw drei :size (rel 1.0))"),
        (
            "(draw drei)",
            "(draw drei :into (generate (rel 1.0) (fn [p] (rgba 0.0 0.0 0.0 0.0))))",
        ),
        // CAM-09: a camera that sees nothing draws nothing.
        (
            "grund",
            "(draw tief :into grund :camera (camera :eye (vec3 1.0) :target (vec3 1.0) :up (vec3 0.0 1.0 0.0) :fov 40.0))",
        ),
        // DRAW-32, DRAW-39.
        ("(draw drei)", "(draw drei :vertex (fn [v i] v))"),
        ("(draw drei)", "(draw drei :fragment (fn [f i] f.color))"),
        // DRAW-43.
        ("(draw drei)", "(draw drei :blend :over)"),
        // DRAW-26.
        ("(draw drei)", "(draw drei :instances [0])"),
        // DRAW-20, DRAW-11: vertices that are left draw nothing.
        (
            "(draw (mesh [(ecke -1.5 -0.8 0.5) (ecke 1.2 zeit 0.75) (ecke 0.1 0.9 1.0)]))",
            "(draw (mesh [(ecke -1.5 -0.8 0.5) (ecke 1.2 zeit 0.75) (ecke 0.1 0.9 1.0) (ecke 1.0 1.0 1.0)]))",
        ),
        // DRAW-10: nothing is drawn, so the target stays as it is.
        ("grund", "(draw (mesh (list V)) :into grund)"),
        ("grund", "(draw-strokes (list Strich) :into grund)"),
        // DRAW-60: a share above 1 counts as 1, and one below 0 as 0.
        (
            "(draw-strokes striche)",
            "(draw-strokes striche :grow (fn [s] 1.0))",
        ),
        (
            "(draw-strokes striche)",
            "(draw-strokes striche :grow (fn [s] 1.5))",
        ),
        (
            "(draw-strokes striche :grow (fn [s] 0.0))",
            "(draw-strokes striche :grow (fn [s] -0.5))",
        ),
        // DRAW-61.
        (
            "(draw-strokes striche)",
            "(draw-strokes striche :offset (fn [s p u] 0.0))",
        ),
        // DRAW-55: a slot stands for the field of its name.
        (
            "(draw-strokes striche)",
            "(draw-strokes striche :width (fn [s] s.width) :color (fn [s] s.color))",
        ),
    ];
    for (one, other) in pairs {
        assert_eq!(drawn(one), drawn(other), "{one} and {other}");
    }
}

/// DRAW-27: the order of the instances is that of their collection, or the one that `:order` gives.
#[test]
fn instances_mix_in_their_order() {
    let draw = |rest: &str| {
        let vertex = "(fn [v i] (with v :pos (+ v.pos i.ort) :color (* v.color 0.5)))";
        drawn(&format!("(draw drei :vertex {vertex} {rest})"))
    };
    let sorted = "[(Kachel :ort (vec2 zeit 0.25) :rang 1) (Kachel :ort (vec2 -0.5 0.0) :rang 2)
                   (Kachel :ort (vec2 0.0 0.0) :rang 3)]";
    let by_rank = draw(
        "(fn [i] i.rang)"
            .replace("(fn", ":instances orte :order (fn")
            .as_str(),
    );
    assert_eq!(by_rank, draw(&format!(":instances {sorted}")));
    assert_eq!(
        draw(":instances orte :order (fn [i] 0)"),
        draw(":instances orte")
    );
    assert_ne!(by_rank, draw(":instances orte"));
}

/// DRAW-47: with a depth, opaque shapes that do not cross give the same in any order, and what lies behind a
/// target with a depth changes nothing.
#[test]
fn what_lies_nearer_is_seen() {
    let corners = |z: &str, r: &str| {
        format!("(raum -1.0 -0.9 {z} {r}) (raum 1.0 -0.9 {z} 0.1) (raum 0.0 0.9 {z} 0.4)")
    };
    let (near, far) = (corners("0.5", "0.9"), corners("-0.5", "0.2"));
    let one = drawn(&format!("(draw (mesh [{near} {far}]) :depth true)"));
    let other = drawn(&format!("(draw (mesh [{far} {near}]) :depth true)"));
    assert_eq!(one, other);
    let first = format!("(draw (mesh [{near}]) :depth true)");
    // Seen from the eye, the same triangle farther away lies wholly behind the nearer one only where it is moved
    // straight away and is smaller.
    let behind = "(raum -0.2 -0.3 -0.5 0.2) (raum 0.2 -0.3 -0.5 0.2) (raum 0.0 0.1 -0.5 0.2)";
    let into = format!("(draw (mesh [{behind}]) :depth true :into {first})");
    assert_eq!(drawn(&into), drawn(&first));
}

/// DRAW-58: strokes with the same id cover a probe once, so nothing gets denser than with an id for each, and
/// where only one of them lies it is the same.
#[test]
fn strokes_with_the_same_id_are_one() {
    let same = colours("(draw-strokes striche)");
    let apart = colours(
        "(draw-strokes [(strich zeit 0.5 0.4 0.5 1) (strich 0.3 -0.25 0.1 1.0 2) (strich -2.0 zeit 0.7 0.75 3)])",
    );
    let alone = colours("(draw-strokes [(strich zeit 0.5 0.4 0.5 1)])");
    let without =
        colours("(draw-strokes [(strich 0.3 -0.25 0.1 1.0 2) (strich -2.0 zeit 0.7 0.75 1)])");
    let mut denser = 0;
    for tick in 0..same.len() {
        for texel in 0..same[tick].len() {
            let [same, apart, alone, without] =
                [&same, &apart, &alone, &without].map(|of| of[tick][texel]);
            assert!(same[3] <= apart[3], "{same:?} {apart:?}");
            denser += usize::from(same[3] < apart[3]);
            if without == [0.0; 4] {
                assert_eq!(same, alone);
            }
        }
    }
    assert!(denser > 0);
}

/// FAIL-02, FAIL-19: where a slot has no value for an element, a drawing has none, and the first element that is drawn says
/// why: what is drawn behind it changes nothing.
#[test]
fn the_first_element_without_a_value_says_why_a_drawing_has_none() {
    let why = |orte: &str, slots: &str| {
        drawn(&format!(
            "(match (catch (draw-strokes {orte} :id (fn [k] (= k.rang 2)) :color (fn [k] (rgb 1.0 1.0 1.0)) {slots}
                      :curve (fn [k] (curve [(vec2 -1.0 -1.0) k.ort (vec2 1.0 0.0) (vec2 1.0 1.0)]))))
               ((Ok bild) \"es gibt ein Bild\") ((Err f) f.text))"
        ))
    };
    let width = ":width (fn [k] (if (= k.rang 2) (raise \"breit\") 0.5))";
    let pose = ":pose (fn [k] (if (= k.rang 1) (raise \"gelegt\") (pose :pos (vec3 0.0 0.0 0.0))))";
    let both = format!("{width} {pose}");
    let all = why("orte", &both);
    // The one with the rang 2 is the first of its group, and in the other order it comes behind both others.
    assert_eq!(all, why("[(at! orte 0)]", &both));
    let last = format!("{both} :order (fn [k] k.rang)");
    assert_eq!(why("orte", &last), why("[(at! orte 1)]", &both));
    assert_ne!(all, why("orte", &last));
    // Where the one that has a value comes first, the other one of its group is drawn with it (DRAW-58).
    let first = format!("{both} :order (fn [k] (- 0 k.rang))");
    assert_eq!(why("orte", &first), why("orte", &last));
    assert_ne!(why("orte", &first), why("[(at! orte 2)]", &both));
}

/// DRAW-91: a field of the target that the value of `:fragment` does not have stays as it is, whatever comes
/// into the other ones.
#[test]
fn fields_that_nothing_is_drawn_into_stay() {
    let with = |rest: &str| format!("(let [ziel (draw tief :depth true) neu {rest}] neu)");
    let before = with("(draw tief :into ziel :fragment (fn [f i] f.color))");
    assert_eq!(
        drawn(&format!("(let [neu {before}] neu.depth)")),
        drawn("(let [ziel (draw tief :depth true)] ziel.depth)")
    );
    assert_ne!(
        drawn(&format!("(let [neu {before}] neu.color)")),
        drawn("(let [ziel (draw tief :depth true)] ziel.color)")
    );
}

/// RASTER-50, RASTER-51: a raster holds each channel of a `Color` in binary16, however it came about.
#[test]
fn a_raster_holds_colours_in_sixteen_bits() {
    for expression in [
        "(draw drei)",
        "(draw-strokes striche)",
        "grund",
        "(* grund 0.3)",
        "(over (draw drei) grund)",
        "(fill (rel 1.0) (rgba 0.1 0.2 0.3 0.7))",
    ] {
        for channel in colours(expression).concat().concat() {
            // Eleven binary digits, from the one of 2⁻²⁴ on.
            let digits = f64::from(channel) * 2f64.powi(24);
            assert_eq!(digits.fract(), 0.0, "{expression}: {channel:?}");
            let digits = channel.to_bits() & 0x1FFF;
            assert_eq!(digits, 0, "{expression}: {channel:?}");
        }
    }
}

/// DRAW-73, DRAW-75: the curve through some points begins and ends at the first and the last, and a tolerance
/// that is larger needs no more pieces.
#[test]
fn a_looser_curve_has_no_more_pieces() {
    let vertices = |tolerance: &str| {
        let points = "[(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0) (vec2 3.0 -1.0) (vec2 4.0 0.0) (vec2 5.0 zeit)]";
        values(&format!("(fit-curve {points} :tolerance {tolerance})"))
    };
    let mut before: Option<Vec<usize>> = None;
    for tolerance in ["0.001", "0.05", "0.5", "10.0"] {
        let curves = vertices(tolerance).into_iter().map(|curve| match curve {
            Value::Curve(of) => {
                assert_eq!(of.len() % 3, 1);
                of.len()
            }
            other => panic!("no curve: {other:?}"),
        });
        let curves: Vec<usize> = curves.collect();
        if let Some(before) = &before {
            assert!(curves.iter().zip(before).all(|(now, before)| now <= before));
        }
        before = Some(curves);
    }
    assert!(before.is_some_and(|last| last.iter().all(|&vertices| vertices == 4)));
}

fn stop(text: &str) -> String {
    let program = Program { text, size: SIZE };
    match run(&program, &Recording::ticks(2)) {
        Outcome::Stop { reason, .. } => reason,
        other => panic!("no stop at {text}: {other:?}"),
    }
}

/// ADR-0053 sentence 5: a program stops at a limit of the engine before a drawing takes more memory or time
/// than a computer has. Each of these asks for thousands of millions of values or steps.
#[test]
fn a_drawing_has_limits() {
    let strokes = |of: &str, vertices: usize, rest: &str| {
        format!(
            "(draw-strokes {of} :width (fn [s] 0.1) :color (fn [s] (rgb 1.0 1.0 1.0)) {rest} :curve
             (fn [s] (curve (for-each [k (range {vertices})] (vec2 (float k) 0.0)))))"
        )
    };
    let mesh = "(mesh (for-each [k (range 6000)] (vec2 (float k) 0.0)))";
    let white = ":fragment (fn [f i] (rgb 1.0 1.0 1.0))";
    let large = "(mesh [(vec2 -9.0 -9.0) (vec2 9.0 -9.0) (vec2 0.0 9.0)])";
    for text in [
        // The points of the strokes and the vertices of the instances.
        strokes("(range 2000)", 1000, ""),
        strokes("(range 1000)", 1000, ":grow (fn [s] 0.5)"),
        format!("(draw {mesh} :instances (range 6000) {white})"),
        format!("(draw {mesh} :instances (range 600000) :vertex (fn [v i] v) {white})"),
        format!("(draw {mesh} :instances (generate (pixels 200 200) (fn [p] 1.0)) {white})"),
        // The probes of the rows that are painted at once.
        format!("(draw {large} :size (pixels 33000000 1) {white})"),
    ] {
        let reason = stop(&text);
        let is_a_limit = reason.starts_with("more ") && reason.ends_with(" than the engine counts");
        assert!(is_a_limit, "{reason}: {text}");
    }
}

/// The same for the texels of a raster, of which each can hold much more than a colour.
#[test]
fn a_raster_of_large_records_has_a_limit() {
    let mut text = String::from("(defrecord D0 (a Vec3) (b Vec3))\n");
    let mut value = String::from("(D0 :a v :b v)");
    for n in 1..7 {
        text += &format!("(defrecord D{n} (a D{0}) (b D{0}))\n", n - 1);
        value = format!("(let [x {value}] (D{n} :a x :b x))");
    }
    let fields = ".a".repeat(7);
    for raster in [
        format!("(generate (pixels 4000 4000) (fn [p] (let [v (vec3 p.uv.x)] {value})))"),
        format!("(let [v (vec3 1.0)] (fill (pixels 4000 4000) {value}))"),
    ] {
        let text = format!("{text}(let [img {raster}] img{fields}.x)");
        assert_eq!(stop(&text), "larger sizes than the engine counts", "{text}");
    }
}

/// DRAW-58: for thousands of strokes with an `id` made of parts each finds its own; those with the same are
/// one, wherever they stand. So it draws the same as with a number for each such `id`.
#[test]
fn an_id_can_be_made_of_parts() {
    let of_id = |id: &str| {
        drawn(&format!(
            "(draw-strokes (range 20000) :id (fn [s] {id}) :width (fn [s] 0.2) :color (fn [s] (rgba 1.0 0.5 0.25 0.5))
               :curve (fn [s] (if (< s 19990) (curve [(vec2 0.0 0.0)])
                 (let [x (* 0.1 (float (- s 19995)))] (curve [(vec2 x -1.0) (vec2 zeit 0.0) (vec2 0.0 x) (vec2 x 1.0)])))))"
        ))
    };
    let one = of_id("(mod s 3)");
    assert_eq!(one, of_id("(float (mod s 3))"));
    // The two zeros are equal (NUM-17).
    assert_eq!(
        one,
        of_id("(vec2 (if (< s 19995) 0.0 -0.0) (float (mod s 3)))")
    );
    assert_ne!(
        one,
        of_id("(vec2 (if (< s 19995) 0.0 1.0) (float (mod s 3)))")
    );
}

/// A type of the program can have the name of one of the library, and then the name means it, also at a port
/// (PORT-17).
#[test]
fn a_type_of_the_program_can_be_called_as_one_of_the_library() {
    let of_name = |name: &str| {
        let text = "(defrecord Name (a Int))
            (defisland b :tick 30 :out [(k Name :init (Name :a 1))] (send (Name :a 2) -> k))
            (let [k (port b k)] k.a)";
        let text = text.replace("Name", name);
        let program = Program {
            text: &text,
            size: SIZE,
        };
        match run(&program, &Recording::ticks(3)) {
            Outcome::Values { ticks, .. } => format!("{ticks:?}"),
            other => panic!("no values for {text}: {other:?}"),
        }
    };
    let own = of_name("Kamera");
    for name in ["Camera", "Curve", "Mesh", "StrokePoint", "Color", "Vec3"] {
        assert_eq!(of_name(name), own, "{name}");
    }
}

/// REC-01: a field called like a drawing draws nothing and needs no size of reference (DRAW-22).
#[test]
fn a_field_can_be_called_as_a_drawing() {
    for name in ["draw", "draw-strokes"] {
        let text = format!("(defrecord S ({name} Int) (width Float))\n1");
        let of = |size| {
            let program = Program { text: &text, size };
            run(&program, &Recording::ticks(1))
        };
        assert!(matches!(of(SIZE), Outcome::Values { .. }), "{text}");
        assert_eq!(of(Size::Without), of(SIZE), "{text}");
    }
}

/// STATE-41: two values that hold rasters are not compared, also those of a `draw` with depths. A `history` compares
/// nothing.
#[test]
fn the_rasters_of_a_drawing_are_not_compared() {
    let of = |form: &str| {
        format!(
            "(let [d (draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 0.0 1.0)])
               :depth true :fragment (fn [p i] (rgb 1.0 0.5 0.25)))] {form})"
        )
    };
    for form in ["(changed? d)", "(changed? [d])", "(debounce d 0.1)"] {
        let text = of(form);
        let outcome = run(
            &Program {
                text: &text,
                size: SIZE,
            },
            &Recording::ticks(2),
        );
        let Outcome::Error { findings } = outcome else {
            panic!("{text}: {outcome:?}");
        };
        assert!(findings.iter().all(|of| of.code == "E-LIFT-02"), "{form}");
    }
    let program = Program {
        text: &of("(history d :depth 2)"),
        size: SIZE,
    };
    let kept = run(&program, &Recording::ticks(2));
    assert!(matches!(kept, Outcome::Values { .. }), "{kept:?}");
}
