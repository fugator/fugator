//! Relations between the answers to programs with the names of `78-math` (AGENTS.md rule 30). What such a
//! program gives is not stated here; the comparison with the model judges that. Most rules of the chapter say
//! a name by others, and that is what these tests hold.

use fugator::{Outcome, Program, Recording, Size, run};

/// Numbers that change from tick to tick, so that nothing here is known before the program runs: `f` goes
/// through [`FLOATS`], and the others follow it.
const TICKS: usize = FLOATS.len();

/// Around 0, 1 and whole numbers, both zeros, angles around a quarter and a half turn, and far out.
const FLOATS: [&str; 26] = [
    "0.0",
    "-0.0",
    "0.1",
    "-0.1",
    "0.25",
    "0.5",
    "-0.5",
    "0.7",
    "0.9999999",
    "1.0",
    "-1.0",
    "1.5",
    "-1.5707964",
    "2.0",
    "-2.5",
    "3.0",
    "3.1415927",
    "-6.0",
    "7.25",
    "-33.3",
    "88.0",
    "1234.5",
    "-70000.25",
    "16777216.0",
    "-1000000000.0",
    "0.00000001",
];

/// The value of each tick, as it is shown: 0.0 and -0.0 are two.
fn values(body: &str) -> Vec<String> {
    match answer(body) {
        Outcome::Values { ticks, .. } => ticks
            .iter()
            .map(|tick| format!("{:?}", tick.value))
            .collect(),
        other => panic!("no values for {body}: {other:?}"),
    }
}

fn answer(body: &str) -> Outcome {
    let number = FLOATS.iter().enumerate().rev();
    let number = number.fold(String::from("0.0"), |others, (k, x)| {
        format!("(if (= i {k}) {x} {others})")
    });
    let text = format!(
        "(let [t (+ (prev t -1) 1) at (fn [n] (let [i (mod (+ t n) {TICKS})] {number}))
               f (at 0) g (at 7) h (at 12) k (- (mod (* t 5) 17) 3)
               v (vec2 f g) w (vec3 g h f)
               c (rgb (fract f) (fract g) 0.4) d (rgba (fract h) 0.3 (fract f) 0.5)]
           {body})"
    );
    let program = Program {
        text: &text,
        size: Size::Of(8, 4),
    };
    run(&program, &Recording::ticks(TICKS))
}

fn same(pairs: &[(&str, &str)]) {
    for (left, right) in pairs {
        assert_eq!(values(left), values(right), "{left} and {right}");
    }
}

/// MATH-07, MATH-08, MATH-14, MATH-16, MATH-17, MATH-22, NUM-20, NUM-21: what is the same number is rounded to the
/// same `Float`.
#[test]
fn the_functions_agree_with_each_other() {
    same(&[
        ("pi", "(acos -1.0)"),
        ("pi", "(* 2.0 (asin 1.0))"),
        ("tau", "(* 2.0 pi)"),
        ("(sin (- f))", "(- (sin f))"),
        ("(cos (- f))", "(cos f)"),
        ("(tan (- f))", "(- (tan f))"),
        ("(asin (sin (- f)))", "(- (asin (sin f)))"),
        ("(atan f)", "(atan2 f 1.0)"),
        ("(atan (- f))", "(- (atan f))"),
        ("(atan2 f g)", "(atan2 (* 4.0 f) (* 4.0 g))"),
        (
            "(atan2 (- (abs f)) h)",
            "(if (and (= f 0.0) (< h 0.0)) pi (- (atan2 (abs f) h)))",
        ),
        ("(atan2 (* 0.0 f) (- (- (abs g)) 1.0))", "pi"),
        ("(atan2 (* 0.0 f) (* 0.0 g))", "0.0"),
        ("(pow f 0.0)", "1.0"),
        ("(pow f 1.0)", "f"),
        ("(pow f 2.0)", "(* f f)"),
        ("(pow (+ 0.5 (abs f)) -1.0)", "(/ 1.0 (+ 0.5 (abs f)))"),
        ("(pow (abs f) 0.5)", "(sqrt (abs f))"),
        ("(pow (- f) 3.0)", "(- (pow f 3.0))"),
        (
            "(pow 2.0 (float k))",
            "(if (< k 0) (/ 1.0 (pow 2.0 (float (- k)))) (float (fold 1 (range k) (fn [s i] (* s 2)))))",
        ),
        ("(exp (* 0.0 f))", "(pow 1.0 f)"),
        ("(log (exp (* 0.0 f)))", "0.0"),
    ]);
}

/// MATH-15, MATH-18, MATH-19, NUM-22: outside its range a function gives what a quotient by zero is.
#[test]
fn a_function_without_a_value_gives_no_finite_number() {
    let [none, most, least] = ["(/ 0.0 0.0)", "(/ 1.0 0.0)", "(/ -1.0 0.0)"];
    for (body, of) in [
        ("(asin 1.0000001)", none),
        ("(acos -1.0000001)", none),
        ("(log -0.1)", none),
        ("(log 0.0)", least),
        ("(log -0.0)", least),
        ("(pow -2.0 0.5)", none),
        ("(pow 0.0 -1.0)", most),
        ("(exp 88.8)", most),
        ("(exp 1000.0)", most),
    ] {
        let [given, due] = [body, of].map(|text| format!("{:?}", answer(text)));
        assert_eq!(given, due, "{body}");
    }
}

/// MATH-20 to MATH-29: angles, lengths and edges are what the rules write.
#[test]
fn angles_lengths_and_edges_are_what_their_rules_write() {
    same(&[
        (
            "(unit-circle f)",
            "(let [w (* tau f)] (vec2 (cos w) (sin w)))",
        ),
        ("(angle-of v)", "(atan2 v.y v.x)"),
        (
            "(rotate v h)",
            "(let [s (sin h) c (cos h)] (vec2 (- (* v.x c) (* v.y s)) (+ (* v.x s) (* v.y c))))",
        ),
        (
            "(limit-length v h)",
            "(let [m (max h 0.0)] (if (> (length v) m) (* (normalize v) m) v))",
        ),
        (
            "(limit-length w h)",
            "(let [m (max h 0.0)] (if (> (length w) m) (* (normalize w) m) w))",
        ),
        ("(not= f g)", "(not (= f g))"),
        ("(not= v (vec2 g f))", "(not (= v (vec2 g f)))"),
        ("(not= k 3)", "(not (= k 3))"),
        ("(step f g)", "(if (<= f g) 1.0 0.0)"),
        ("(smoothstep f f g)", "(step f g)"),
        (
            "(smoothstep f g h)",
            "(if (= f g) (step f h) (let [t (clamp (/ (- h f) (if (= f g) 1.0 (- g f))) 0.0 1.0)]
               (* (* t t) (- 3.0 (* 2.0 t)))))",
        ),
    ]);
}

/// The noise at `p` with the seed `seed` as its rules write it, over these components.
fn noise(fields: &[&str]) -> String {
    let corner = |upper: usize| {
        let ends = fields
            .iter()
            .enumerate()
            .map(|(axis, field)| match upper >> axis & 1 {
                0 => format!("low.{field}"),
                _ => format!("(+ low.{field} 1.0)"),
            });
        let ends: Vec<String> = ends.collect();
        // The upper bits of the hash, one after the other as the sign of an `Int`.
        let parts = fields
            .iter()
            .zip(&ends)
            .enumerate()
            .map(|(axis, (field, end))| {
                format!(
                    "(* (if (< (* h {}) 0) -1.0 1.0) (- f.{field} (- {end} low.{field})))",
                    1 << axis
                )
            });
        let parts: Vec<String> = parts.collect();
        format!(
            "(let [h (hash seed {})] (+ {}))",
            ends.join(" "),
            parts.join(" ")
        )
    };
    let mut values: Vec<String> = (0..1 << fields.len()).map(corner).collect();
    for field in fields {
        let pairs = values.chunks(2).map(|pair| {
            let weight =
                format!("(let [t f.{field}] (* (* (* t t) t) (+ (* t (- (* t 6.0) 15.0)) 10.0)))");
            format!("(mix {} {} {weight})", pair[0], pair[1])
        });
        values = pairs.collect();
    }
    let value = match fields.len() {
        3 => format!("(/ {} 1.5)", values[0]),
        _ => values[0].clone(),
    };
    format!("(let [low (floor p) f (fract p)] (clamp {value} -1.0 1.0))")
}

/// MATH-30 to MATH-37: noise is what its rules write.
#[test]
fn noise_is_what_its_rules_write() {
    for (name, fields, places) in [
        (
            "noise2",
            &["x", "y"][..],
            ["v", "(* v 0.37)", "(vec2 (fract f) -0.0)"],
        ),
        (
            "noise3",
            &["x", "y", "z"][..],
            ["w", "(* w 0.37)", "(vec3 (fract f) -0.0 (- (fract g)))"],
        ),
    ] {
        for place in places {
            let written = |seed| format!("(let [p {place} seed {seed}] {})", noise(fields));
            same(&[
                (&format!("({name} {place})"), &written("0")),
                (&format!("({name} {place} :seed k)"), &written("k")),
            ]);
        }
    }
}

/// MATH-38, MATH-39: the octaves are added up from the first one on, at least one and at most twelve.
#[test]
fn octaves_are_added_up_as_their_rules_write() {
    for (name, place) in [("noise2", "v"), ("noise3", "w")] {
        let octaves = |n: usize| {
            let each = (0..n).map(|k| {
                let by = 1 << k;
                format!("(* (/ 1.0 {by}.0) ({name} (* {place} {by}.0) :seed (+ k {k})))")
            });
            let shares = (0..n).map(|k| format!("(/ 1.0 {}.0)", 1 << k));
            let [sum, all] = [each.collect::<Vec<_>>(), shares.collect()].map(|of| of.join(" "));
            format!("(clamp (/ (+ {sum} 0.0) (+ {all} 0.0)) -1.0 1.0)")
        };
        let fbm = |octaves: &str| format!("(+ (fbm {place} :seed k{octaves}) 0.0)");
        same(&[
            (&fbm(""), &octaves(5)),
            (&fbm(" :octaves 2"), &octaves(2)),
            (&fbm(" :octaves 1"), &octaves(1)),
            (&fbm(" :octaves -7"), &octaves(1)),
            (&fbm(" :octaves 12"), &octaves(12)),
            (&fbm(" :octaves 2147483647"), &octaves(12)),
            (&fbm(" :octaves (- k k -3)"), &octaves(3)),
        ]);
    }
}

/// MATH-40 to MATH-48: the operators over colours are what their rules write.
#[test]
fn colours_are_what_their_rules_write() {
    let channel = |n: usize| {
        format!(
            "(let [q0 (+ {n}.0 turned) q (if (>= q0 6.0) (- q0 6.0) q0)]
               (- most (* chroma (clamp (min q (- 4.0 q)) 0.0 1.0))))"
        )
    };
    let turned = format!(
        "(let [most (max (max e.r e.g) e.b) least (min (min e.r e.g) e.b) chroma (- most least)]
           (if (= chroma 0.0) e
             (let [hue (if (= most e.r) (let [x (/ (- e.g e.b) chroma)] (if (< x 0.0) (+ x 6.0) x))
                         (if (= most e.g) (+ (/ (- e.b e.r) chroma) 2.0) (+ (/ (- e.r e.g) chroma) 4.0)))
                   all (+ hue (* 6.0 (fract h))) turned (if (>= all 6.0) (- all 6.0) all)
                   made (rgb {} {} {})]
               (if (< e.a 1.0) (over made (rgba 0.0 0.0 0.0 0.0)) made))))",
        channel(5),
        channel(3),
        channel(1)
    );
    // Of a colour that covers all, so that `rgb` builds the one that comes out.
    same(&[(
        "(let [e (rgb c.r c.g c.b)] (shift-hue e h))",
        &format!("(let [e (rgb c.r c.g c.b)] {turned})"),
    )]);
    same(&[
        ("(fade d f)", "(* (clamp f 0.0 1.0) d)"),
        ("(let [e (shift-hue d h)] e.a)", "d.a"),
        ("(shift-hue (rgb f f f) h)", "(rgb f f f)"),
        (
            "(luma d)",
            "(+ (* 0.2126 d.r) (* 0.7152 d.g) (* 0.0722 d.b))",
        ),
        ("(gradient-map f c d)", "(lerp c d (clamp f 0.0 1.0))"),
        (
            "(gradient-map g c d (rgb 1.0 0.5 0.0))",
            "(let [s (* (clamp g 0.0 1.0) 2.0)]
               (if (< s 1.0) (lerp c d (- s 0.0)) (lerp d (rgb 1.0 0.5 0.0) (- s 1.0))))",
        ),
    ]);
}

/// MATH-49 to MATH-51: grain takes from each texel what the noise there says. The places are fractions here that
/// a `Float` holds.
#[test]
fn grain_is_what_its_rules_write() {
    let picture = "(generate (rel 1.0) (fn [p] (rgb p.uv.x (fract f) p.uv.y)))";
    for (scale, by) in [
        ("8.0", "2.0"),
        ("1024.0", "256.0"),
        ("0.0", "0.0"),
        ("-3.0", "-0.75"),
    ] {
        let written = format!(
            "(let [img {picture}] (generate (rel 1.0) (fn [p]
               (let [e (texel img p.px) q (* {by} (vec2 (+ (float p.px.x) 0.5) (+ (float p.px.y) 0.5)))
                     s (- 1.0 (* (clamp h 0.0 1.0) (* 0.5 (- 1.0 (noise2 q)))))]
                 (rgb (* s e.r) (* s e.g) (* s e.b))))))"
        );
        same(&[
            (
                &format!("(paper-grain {picture} h :scale {scale})"),
                &written,
            ),
            (
                &format!("(|> {picture} (paper-grain h :scale {scale}))"),
                &written,
            ),
        ]);
    }
    let whole = |of: &str| format!("(let [img {picture}] {of})");
    same(&[(
        &whole("(paper-grain img h)"),
        &whole("(paper-grain img h :scale 400.0)"),
    )]);
}

/// MATH-03, LIB-33: over a raster each name gives at a texel what it gives there.
#[test]
fn over_a_raster_each_texel_is_computed() {
    let r = "(generate (rel 1.0) (fn [p] (- (* 1.7 p.uv.x) (fract f))))";
    for name in ["sin", "cos", "tan", "atan", "exp", "unit-circle"] {
        same(&[(
            &format!("(let [r {r}] ({name} r))"),
            &format!("(let [r {r}] (generate (rel 1.0) (fn [p] ({name} (texel r p.px)))))"),
        )]);
    }
}
