//! Relations between what the names of the library give over vectors and colours and what they give over
//! single numbers (AGENTS.md rule 30). What such a program gives is not stated here; the comparison with
//! the model judges that.

use fugator::{Outcome, Program, Recording, Texels, Value, run};

const TICKS: usize = 5;

/// A type whose values are computed component by component.
struct Kind {
    fields: &'static [&'static str],
    /// Two values and a third to bound with, none with a component that is 0.
    values: [&'static str; 3],
    of_int: bool,
}

/// A number that changes from tick to tick, so that nothing here is known before the program runs.
const COUNT: &str = "n (+ (prev n 0) 1) f (/ (float n) 3.0)";

const KINDS: &[Kind] = &[
    Kind {
        fields: &["x", "y"],
        values: ["(vec2 f -2.5)", "(vec2 0.1 (- f 9.0))", "(vec2 0.7 f)"],
        of_int: false,
    },
    Kind {
        fields: &["x", "y", "z"],
        values: [
            "(vec3 f -2.5 1000000.5)",
            "(vec3 (vec2 0.1 7.5) (- f 9.0))",
            "(vec3 0.7)",
        ],
        of_int: false,
    },
    Kind {
        fields: &["x", "y"],
        values: ["(ivec2 n -7)", "(ivec2 3 n)", "(ivec2 2147483647 5)"],
        of_int: true,
    },
    Kind {
        fields: &["x", "y", "z"],
        values: [
            "(ivec3 n -7 40)",
            "(ivec3 3 n -1)",
            "(ivec3 n 2147483647 5)",
        ],
        of_int: true,
    },
    Kind {
        fields: &["r", "g", "b", "a"],
        values: [
            "(rgba f 0.3 2.5 0.6)",
            "(rgb 0.1 f 0.9)",
            "(rgba 0.7 0.2 f 1.5)",
        ],
        of_int: false,
    },
];

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// The bits of every number in this value.
fn bits(of: &Value) -> Vec<String> {
    match of {
        Value::Float(x) => vec![format!("{:08x}", x.to_bits())],
        Value::Vector(components) => components.iter().flat_map(bits).collect(),
        other => vec![format!("{other:?}")],
    }
}

/// What the ticks give, to the bit.
fn values(text: &str) -> Vec<Vec<String>> {
    match answer(text) {
        Outcome::Values { ticks, .. } => {
            let values = ticks.iter().map(|tick| tick.value.as_ref());
            values.map(|of| bits(of.expect("a value"))).collect()
        }
        other => panic!("{text}: {other:?}"),
    }
}

impl Kind {
    /// This expression over the values `v`, `w` and `u` of the type.
    fn with(&self, body: &str) -> String {
        let [v, w, u] = self.values;
        format!("(let [{COUNT} v {v} w {w} u {u}] {body})")
    }

    /// Each component of this expression by itself, and the same expression over the component of each
    /// value.
    fn is_per_component(&self, call: &str) {
        let whole = values(&self.with(call));
        for (k, field) in self.fields.iter().enumerate() {
            let of_one = values(&self.with(&format!("(let [r {call}] r.{field})")));
            let each = |name: &str| format!("{name}.{field}");
            let over: Vec<String> = call
                .split(' ')
                .map(|word| {
                    let name = word.trim_end_matches(')');
                    match ["v", "w", "u"].contains(&name) {
                        true => each(name) + &word[name.len()..],
                        false => word.to_string(),
                    }
                })
                .collect();
            let over = self.with(&over.join(" "));
            let over = values(&over);
            assert_eq!(of_one, over, "{call} in {field}");
            let of_whole: Vec<_> = whole.iter().map(|tick| vec![tick[k].clone()]).collect();
            assert_eq!(of_whole, over, "{call} in {field}");
        }
    }
}

/// LIB-33, LIB-34, LIB-43: over vectors and colours the operators and names compute per component, a
/// number beside them with each.
#[test]
fn a_vector_computes_like_its_components() {
    for kind in KINDS {
        for call in [
            "(+ v w)",
            "(- v w)",
            "(- v)",
            "(* v w)",
            "(/ v w)",
            "(+ v w u)",
            "(* v 2)",
            "(- 3 v w)",
            "(/ 7 w)",
            "(+ v 1 w)",
            "(min v w)",
            "(max v w)",
            "(min v 1)",
            "(max 1 v)",
            "(abs v)",
            "(clamp v w u)",
            "(clamp v 1 u)",
            "(clamp v -1 1)",
        ] {
            kind.is_per_component(call);
        }
        if !kind.of_int {
            for call in [
                "(floor v)",
                "(ceil v)",
                "(round v)",
                "(fract v)",
                "(* v 0.5)",
                "(sqrt (abs v))",
                "(sqrt u)",
            ] {
                kind.is_per_component(call);
            }
        }
    }
}

/// LIB-35, LIB-43: two of them are the same where each component is.
#[test]
fn vectors_are_the_same_where_their_components_are() {
    for kind in KINDS {
        for (a, b) in [
            ("v", "v"),
            ("v", "w"),
            ("(+ v 0)", "v"),
            ("(min v w)", "v"),
            ("(* v 2)", "(+ v v)"),
        ] {
            let each = kind
                .fields
                .iter()
                .map(|field| format!("(= a.{field} b.{field})"));
            let each: String = each.collect();
            let with = |body: &str| kind.with(&format!("(let [a {a} b {b}] {body})"));
            assert_eq!(
                values(&with("(= a b)")),
                values(&with(&format!("(and {each})"))),
                "{a} {b}"
            );
        }
    }
}

/// LIB-36 to LIB-39, POSE-01: what the rules write for the names that take a vector as one.
#[test]
fn the_names_over_a_vector_are_what_their_rules_write() {
    for kind in KINDS {
        // A colour is none of these.
        if kind.fields.len() == 4 {
            continue;
        }
        let same = |left: &str, right: &str| {
            assert_eq!(
                values(&kind.with(left)),
                values(&kind.with(right)),
                "{left}"
            );
        };
        let products = kind
            .fields
            .iter()
            .map(|field| format!(" (* v.{field} w.{field})"));
        same("(dot v w)", &format!("(+{})", products.collect::<String>()));
        if kind.of_int {
            continue;
        }
        same("(length v)", "(sqrt (dot v v))");
        same("(distance v w)", "(length (- v w))");
        same("(normalize v)", "(/ v (length v))");
        if kind.fields.len() == 3 {
            same(
                "(cross v w)",
                "(vec3 (- (* v.y w.z) (* v.z w.y)) (- (* v.z w.x) (* v.x w.z)) (- (* v.x w.y) (* v.y w.x)))",
            );
        }
    }
}

/// LIB-41, LIB-42, RASTER-53: `rgb` keeps its channels and is opaque; `rgba` multiplies them.
#[test]
fn a_colour_has_the_channels_it_is_built_of() {
    let with = |body: &str| format!("(let [{COUNT}] {body})");
    for (left, right) in [
        ("(rgb f 0.3 2.5)", "(rgba f 0.3 2.5 1.0)"),
        ("(rgba f 0.3 2.5 0.6)", "(+ (* (rgb f 0.3 2.5) 0.6) 0)"),
    ] {
        assert_eq!(values(&with(left)), values(&with(right)), "{left}");
    }
    for (field, value) in [("r", "f"), ("g", "0.3"), ("b", "2.5"), ("a", "1.0")] {
        let opaque = with(&format!("(let [c (rgb f 0.3 2.5)] c.{field})"));
        assert_eq!(values(&opaque), values(&with(value)));
    }
    for (field, value) in [("r", "(* f 0.6)"), ("g", "(* 0.3 0.6)"), ("a", "0.6")] {
        let half = with(&format!("(let [c (rgba f 0.3 2.5 0.6)] c.{field})"));
        assert_eq!(values(&half), values(&with(value)));
    }
}

/// RASTER-50 to RASTER-52: a raster, and a value on the GPU, holds each channel of a colour in binary16,
/// however it came about, so with at most eleven digits; what the body of a delegate computes has all.
#[test]
fn a_raster_holds_colours_in_sixteen_bits() {
    let bits_of = |body: &str| {
        let picture = "(generate (vox 3 2 1) (fn [p] (rgba p.uvw.x f 0.3 0.7)))";
        let own = "(defrecord P (c Color)) (defop dimmed [(c Color)] -> Color (* c 0.3))";
        let text = format!("{own} (let [{COUNT} b {picture}] {body})");
        let Outcome::Values { ticks, .. } = answer(&text) else {
            panic!("no values for {text}")
        };
        let mut floats: Vec<u32> = Vec::new();
        for tick in ticks {
            let Some(Value::Raster { texels, .. }) = tick.value else {
                panic!("no raster: {text}")
            };
            match texels {
                Texels::Float(texels) => {
                    floats.extend(texels.iter().map(|x| x.to_bits()));
                }
                texels @ (Texels::Vector(_) | Texels::Others(_)) => {
                    let texels = texels.values().flat_map(|value| bits(&value));
                    floats.extend(texels.map(|x| u32::from_str_radix(&x, 16).expect("a Float")));
                }
                other => panic!("no colours: {other:?}"),
            }
        }
        floats
    };
    let is_binary16 = |bits: &u32| {
        // None after the 24th place.
        let digits = f64::from(f32::from_bits(*bits)) * 2f64.powi(24);
        bits & 0x1fff == 0 && digits.fract() == 0.0
    };
    for colours in [
        "b",
        "(* b 0.3)",
        "(rgb b.r 0.1 b.a)",
        "(lerp b (fill (vox 3 2 1) (rgb f 0.1 0.2)) 0.3)",
        "(fill (vox 3 2 1) (rgb f 0.1 0.2))",
        "(let [r (fill (vox 3 2 1) (P :c (rgb f 0.1 0.2)))] r.c)",
        "(sum b)",
        "(* (sum b) 0.3)",
        "(dimmed b)",
        "(dimmed (sum b))",
        "(let [c (dimmed (sum b))] c)",
        "(texel b (ivec3 1 0 0))",
        "(sample b (vec3 0.4 0.3 0.2))",
        "(generate (vox 3 2 1) (fn [p] (* (texel b p.px) 0.3)))",
    ] {
        let given = bits_of(colours);
        assert!(
            !given.is_empty() && given.iter().all(is_binary16),
            "{colours}"
        );
    }
    let in_a_body = "(generate (vox 3 2 1) (fn [p] (let [c (rgb 0.1 f 0.2)] c.r)))";
    assert!(!bits_of(in_a_body).iter().any(is_binary16));
}

/// LIB-40: `lerp` over them is the one over `Float` for each component.
#[test]
fn a_vector_goes_over_component_by_component() {
    for kind in KINDS.iter().filter(|kind| !kind.of_int) {
        for call in ["(lerp v w 0.25)", "(lerp v w f)", "(lerp v v 0.3)"] {
            kind.is_per_component(call);
        }
    }
}

/// COLL-71, COLL-72: `sum` and `mean` go over the elements like `+` and `/`, and a sum over none is 0 in
/// each component.
#[test]
fn a_sum_of_vectors_is_the_vector_of_the_sums() {
    for kind in KINDS {
        for list in [
            "[v w u]",
            "[v]",
            "(filter [v w u] (fn [q] (= q v)))",
            "[v v v v w]",
        ] {
            let of = |body: &str| kind.with(&format!("(let [l {list}] {body})"));
            let whole = values(&of("(sum l)"));
            for (k, field) in kind.fields.iter().enumerate() {
                let one = values(&of(&format!("(sum (for-each [q l] q.{field}))")));
                let of_whole: Vec<_> = whole.iter().map(|tick| vec![tick[k].clone()]).collect();
                assert_eq!(of_whole, one, "{list} in {field}");
            }
            if !kind.of_int {
                assert_eq!(
                    values(&of("(mean l :else v)")),
                    values(&of("(/ (sum l) (float (count l)))")),
                    "{list}"
                );
            }
        }
        let empty = kind.with("(sum (filter [v w] (fn [q] false)))");
        assert_eq!(values(&empty), values(&kind.with("(- v v)")));
    }
}

/// RAND-01, RAND-02: each component is the `random` of its place with its number as the last salt, for the
/// three are numbered as one.
#[test]
fn a_random_vector_is_a_random_number_for_each_component() {
    for (head, fields) in [("random2", &["x", "y"][..]), ("random3", &["x", "y", "z"])] {
        for salt in ["", " 5", " :a 0.5"] {
            for (k, field) in fields.iter().enumerate() {
                for (before, after) in [("", ""), ("b (random) ", ""), ("", " c (random3 1)")] {
                    let of = |call: &str, body: &str| {
                        values(&format!("(let [{before}a {call}{after}] {body})"))
                    };
                    let one = of(&format!("({head}{salt})"), &format!("a.{field}"));
                    assert_eq!(one, of(&format!("(random{salt} {k})"), "a"), "{head}{salt}");
                }
                // Among others under one name, which it counts with.
                let of = |call: &str| values(&format!("(let [a (+ (random) {call} (random))] a)"));
                let unit = (0..fields.len()).map(|of| if of == k { " 1.0" } else { " 0.0" });
                let unit = format!("(vec{}{})", fields.len(), unit.collect::<String>());
                let one = of(&format!("(dot ({head}{salt}) {unit})"));
                assert_eq!(one, of(&format!("(random{salt} {k})")), "{head}{salt}");
            }
        }
    }
}

/// LIB-39: a vector without a length has no direction: each component is what a number divided by zero gives. Beside it
/// the others stay as they are (NUM-22).
#[test]
fn a_component_that_is_no_number_leaves_the_others() {
    for (text, by_hand) in [
        ("(normalize (vec2 z z))", "(vec2 (/ z z) (/ z z))"),
        (
            "(/ (vec3 1.0 z 2.0) (vec3 1.0 z 1.0))",
            "(vec3 1.0 (/ z z) 2.0)",
        ),
    ] {
        let of = |body: &str| values(&format!("(let [z (* 0.0 (random))] {body})"));
        assert_eq!(of(text), of(by_hand), "{text}");
    }
}

/// The texels of a raster of vectors or colours come out component by component, each one as the raster of
/// this component alone, and as a value for each texel they are the same; so does the one texel of a value
/// on the GPU (RASTER-33).
#[test]
fn a_raster_hands_vectors_over_component_by_component() {
    let texels_of = |body: &str| -> Vec<(Vec<u32>, Texels)> {
        let text = format!("(let [{COUNT} {body})");
        let Outcome::Values { ticks, .. } = answer(&text) else {
            panic!("no values for {text}")
        };
        let raster = |value| match value {
            Some(Value::Raster { size, texels }) => (size, texels),
            other => panic!("no raster for {text}: {other:?}"),
        };
        ticks.into_iter().map(|tick| raster(tick.value)).collect()
    };
    for kind in KINDS {
        let [first, second, _] = kind.values;
        let whole = format!("b (generate (vox 3 2 1) (fn [p] (if (< p.px.x 1) {first} {second})))");
        let alone = kind.fields.iter().map(|field| {
            let of = format!("(fn [p] (let [v (texel b p.px)] v.{field}))");
            texels_of(&format!("{whole}] (generate (vox 3 2 1) {of})"))
        });
        let alone: Vec<_> = alone.collect();
        for (tick, (size, texels)) in texels_of(&format!("{whole}] b")).iter().enumerate() {
            let components = alone.iter().map(|of| of[tick].1.clone()).collect();
            assert_eq!(
                (&size[..], texels),
                (&[3, 2, 1][..], &Texels::Vector(components))
            );
            assert_eq!((texels.len(), texels.values().count()), (6, 6));
            let each: Vec<Value> = texels.values().collect();
            assert_eq!(format!("{texels:?}"), format!("Vector({each:?})"));
            for (k, value) in each.into_iter().enumerate() {
                let of = |of: &Vec<(Vec<u32>, Texels)>| of[tick].1.value(k);
                assert_eq!(value, Value::Vector(alone.iter().map(of).collect()));
            }
        }
        let pool = "ps (pool Int :capacity 2 :init (fn [i] i))";
        let sum = format!("{pool} b (sum (for-each [i ps] {first}))");
        let alone = kind.fields.iter().map(|field| {
            let of = format!("(fn [p] (let [v b] v.{field}))");
            texels_of(&format!("{sum}] (generate (vox 1 1 1) {of})"))
        });
        let alone: Vec<_> = alone.collect();
        for (tick, (size, texels)) in texels_of(&format!("{sum}] b")).iter().enumerate() {
            let components = alone.iter().map(|of| of[tick].1.clone()).collect();
            assert_eq!((&size[..], texels), (&[][..], &Texels::Vector(components)));
        }
    }
}
