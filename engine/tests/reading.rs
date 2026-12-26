//! Relations between the answers to programs that read rasters: `texel` and `sample`, their edge rules
//! and filters, the vectors that are places, the aggregates over a raster, and the values on the GPU
//! that they all give (AGENTS.md rule 30). What such a program gives is not stated here; the comparison
//! with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Texels, Value, run};

const TICKS: usize = 3;

/// The size of reference of every program: powers of two, so that the middle of a texel is a `Float`.
const REFERENCE: Size = Size::Of(4, 2);

const EDGES: [&str; 5] = [
    "",
    ":edge :clamp",
    ":edge :zero",
    ":edge :wrap",
    ":edge :mirror",
];

fn answer(text: &str) -> Outcome {
    let program = Program {
        text,
        size: REFERENCE,
    };
    run(&program, &Recording::ticks(TICKS))
}

/// The size of the raster of each tick, none for a value on the GPU, and its texels as they are shown:
/// 0.0 and -0.0 are two.
fn rasters(text: &str) -> Vec<(Vec<u32>, Vec<String>)> {
    let outcome = answer(text);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    let texels = |texels| -> Vec<String> {
        match texels {
            Texels::Int(of) => of.iter().map(|n| format!("{n:?}")).collect(),
            Texels::Float(of) => of.iter().map(|x| format!("{x:?}")).collect(),
            Texels::Bool(of) => of.iter().map(|b| format!("{b:?}")).collect(),
            of => of.values().map(|value| format!("{value:?}")).collect(),
        }
    };
    let ticks = ticks.into_iter().map(|tick| match tick.value {
        Some(Value::Raster { size, texels: of }) => (size, texels(of)),
        other => panic!("no raster for {text}: {other:?}"),
    });
    ticks.collect()
}

/// The one texel of each tick of a value on the GPU.
fn on_the_gpu(text: &str) -> Vec<String> {
    let one = |(size, texels): (Vec<u32>, Vec<String>)| {
        assert!(size.is_empty() && texels.len() == 1, "{text}: {size:?}");
        texels.concat()
    };
    rasters(text).into_iter().map(one).collect()
}

/// The findings as code and line, where the program has an error.
fn errors(text: &str) -> Vec<(String, u32)> {
    match answer(text) {
        Outcome::Error { findings } => findings.into_iter().map(|f| (f.code, f.line)).collect(),
        other => panic!("no error in {text}: {other:?}"),
    }
}

/// A program that ends with this expression. Its rasters hang on the tick; the texels of `f` and `w`
/// are few bits long, so that what is mixed of them is exact.
fn program(last: &str) -> String {
    format!(
        "(defop twice [(x Float)] -> Float (+ x x))
(let [t (+ (prev t 0) 1)
      h (if (= (mod t 2) 0) 0.25 0.5)
      f (generate (rel 1.0) (fn [p] (- (* p.uv.x (+ p.uv.y 1.0)) h)))
      i (generate (rel 1.0) (fn [p] (- (+ p.px.x (* 4 p.px.y)) t)))
      b (generate (rel 1.0) (fn [p] (= (mod (+ p.px.x p.px.y) 2) (mod t 2))))
      w (generate (vox 4 1 2) (fn [p] (- (* p.uvw.x (+ p.uvw.z 1.0)) h)))
      k (generate (vox 3 2 2) (fn [p] (- (* p.px.x (+ p.px.z 1)) (* p.px.y t))))
      o (generate (rel 1.75) (fn [p] (+ (* p.uv.x 0.1) p.uv.y)))]
  {last})"
    )
}

/// RASTER-42, RASTER-61: a place in the raster gives the texel there under every edge rule, by its
/// number with `texel` and by what lies under it with `:filter :nearest`.
#[test]
fn a_place_inside_gives_the_texel_there() {
    for raster in ["f", "i", "b", "w", "k", "o"] {
        let uv = if raster == "w" || raster == "k" {
            "uvw"
        } else {
            "uv"
        };
        let whole = rasters(&program(raster));
        for edge in EDGES {
            for read in [
                format!("(texel {raster} p.px {edge})"),
                format!("(sample {raster} p.{uv} :filter :nearest {edge})"),
                format!("(let [q p] (texel {raster} q.px {edge}))"),
            ] {
                let read = format!("(generate (size-of {raster}) (fn [p] {read}))");
                assert_eq!(rasters(&program(&read)), whole, "{read}");
            }
        }
    }
}

/// RASTER-49: in the middle of a texel nothing of another one is mixed in.
#[test]
fn a_filter_gives_the_texel_in_its_middle() {
    for (raster, uv) in [("f", "uv"), ("w", "uvw")] {
        let whole = rasters(&program(raster));
        for edge in EDGES {
            let read =
                format!("(generate (size-of {raster}) (fn [p] (sample {raster} p.{uv} {edge})))");
            assert_eq!(rasters(&program(&read)), whole, "{read}");
        }
    }
}

/// What the raster gives at 25 places in one row, from 12 texels before its first one on.
fn row(raster: &str, edge: &str) -> Vec<Vec<String>> {
    let row = program(&format!(
        "(generate (vox 25 1 1) (fn [p] (texel {raster} (ivec2 (- p.px.x 12) 1) {edge})))"
    ));
    rasters(&row)
        .into_iter()
        .map(|(_, texels)| texels)
        .collect()
}

/// RASTER-42 to RASTER-46: what each edge rule says of the places outside, whose raster has four
/// texels in a row.
#[test]
fn an_edge_rule_repeats_what_lies_inside() {
    let at = |x: usize| x + 12;
    for raster in ["f", "i", "b"] {
        assert_eq!(row(raster, ""), row(raster, ":edge :clamp"));
        for texels in row(raster, ":edge :clamp") {
            assert!(texels[..at(0)].iter().all(|of| *of == texels[at(0)]));
            assert!(texels[at(3)..].iter().all(|of| *of == texels[at(3)]));
        }
        for texels in row(raster, ":edge :wrap") {
            assert_eq!(texels[4..], texels[..21]);
        }
        for texels in row(raster, ":edge :mirror") {
            // The edge stands between -1 and 0, and between 3 and 4.
            for k in 0..12 {
                assert_eq!(texels[at(0) + k], texels[at(0) - 1 - k]);
            }
            assert_eq!(texels[8..], texels[..17]);
        }
        let neutral = if raster == "b" {
            "(not (= b b))".to_string()
        } else {
            format!("(- {raster} {raster})")
        };
        let neutral = rasters(&program(&neutral));
        for (texels, (_, neutral)) in row(raster, ":edge :zero").iter().zip(neutral) {
            let outside = texels[..at(0)].iter().chain(&texels[at(4)..]);
            assert!(outside.into_iter().all(|of| *of == neutral[0]));
        }
    }
}

/// RASTER-42, RASTER-61: a place far outside gives with `:filter :nearest` what a `texel` gives there.
#[test]
fn a_filter_has_the_edge_rules_of_a_texel() {
    for raster in ["f", "i", "b"] {
        for edge in EDGES {
            let by_place = format!(
                "(generate (vox 25 1 1) (fn [p]
  (sample {raster} (vec2 (- (* p.uvw.x 6.25) 3.0) 0.75) :filter :nearest {edge})))"
            );
            let read = rasters(&program(&by_place));
            for ((_, texels), row) in read.iter().zip(row(raster, edge)) {
                assert_eq!(*texels, row, "{by_place}");
            }
        }
    }
}

/// RASTER-94: a place that no `Int` counts reads the texel at the nearer end of that range.
#[test]
fn a_place_beyond_every_int_is_the_last_one() {
    let far = "1000000000000000000000000000000.0";
    let ends = [
        (far.to_string(), "2147483647"),
        (format!("-{far}"), "(- -2147483647 1)"),
    ];
    for raster in ["f", "i", "b"] {
        for (edge, (place, end)) in EDGES
            .iter()
            .flat_map(|edge| ends.iter().map(move |of| (edge, of)))
        {
            let by_place = format!("(sample {raster} (vec2 {place} 0.75) :filter :nearest {edge})");
            let by_index = format!("(texel {raster} (ivec2 {end} 1) {edge})");
            let [by_place, by_index] = [by_place, by_index].map(|read| on_the_gpu(&program(&read)));
            assert_eq!(by_place, by_index, "{raster} {place} {edge}");
        }
    }
}

/// RASTER-49: what a filter mixes lies between what it is mixed of, and a raster turned round gives at
/// the place turned round the same.
#[test]
fn a_filter_mixes_what_lies_around() {
    let read = |raster: &str, edge: &str, place: &str| {
        let read = format!("(generate (vox 64 4 1) (fn [p] (sample r {place} {edge})))");
        let read = format!("(let [r {raster}] {read})");
        let texels = rasters(&program(&read)).into_iter();
        let texels = texels.map(|(_, of)| of.iter().map(|x| x.parse().unwrap()).collect());
        texels.collect::<Vec<Vec<f32>>>()
    };
    let turned = "(generate (rel 1.0) (fn [q] (texel f (ivec2 (- 3 q.px.x) q.px.y))))";
    for edge in EDGES {
        let mixed = read("f", edge, "(vec2 (- (* p.uvw.x 2.0) 0.5) p.uvw.y)");
        let back = read(turned, edge, "(vec2 (- 1.5 (* p.uvw.x 2.0)) p.uvw.y)");
        assert_eq!(mixed, back, "{edge}");
        if edge == ":edge :zero" {
            continue;
        }
        for (mixed, (_, whole)) in mixed.iter().zip(rasters(&program("f"))) {
            let whole: Vec<f32> = whole.iter().map(|x| x.parse().unwrap()).collect();
            let least = whole.iter().copied().fold(f32::INFINITY, f32::min);
            let most = whole.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            assert!(mixed.iter().all(|x| (least..=most).contains(x)), "{edge}");
            // They are not all one of the texels.
            assert!(mixed.iter().any(|x| !whole.contains(x)), "{edge}");
        }
    }
}

/// LIB-31, LIB-32: a vector is its components, however it is put together.
#[test]
fn a_vector_is_its_components() {
    let same = [
        ["(texel i (ivec2 t))", "(texel i (ivec2 t t))"],
        ["(texel k (ivec3 (ivec2 t 1) 0))", "(texel k (ivec3 t 1 0))"],
        ["(texel k (ivec3 t (ivec2 1 0)))", "(texel k (ivec3 t 1 0))"],
        ["(sample f (vec2 h))", "(sample f (vec2 h h))"],
        [
            "(sample w (vec3 (vec2 h 0.5) 0.7))",
            "(sample w (vec3 h 0.5 0.7))",
        ],
        ["(let [v (ivec2 t 1)] (texel i v))", "(texel i (ivec2 t 1))"],
        [
            "(let [v (ivec2 t 1)] (texel i (ivec2 v.y v.x)))",
            "(texel i (ivec2 1 t))",
        ],
        [
            "(texel i (if (= t 2) (ivec2 1 0) (ivec2 t 1)))",
            "(texel i (ivec2 (if (= t 2) 1 t) (if (= t 2) 0 1)))",
        ],
    ];
    for [one, other] in same {
        assert_eq!(
            on_the_gpu(&program(one)),
            on_the_gpu(&program(other)),
            "{one}"
        );
        // In a delegate as well, where the place may hang on the texel too.
        let [one, other] = [one, other].map(|of| {
            let of = format!("(generate (vox 5 1 1) (fn [p] (let [t p.px.x] {of})))");
            rasters(&program(&of))
        });
        assert_eq!(one, other);
    }
}

/// RASTER-26, RASTER-33: what `texel`, `sample` and an aggregate give lies on the GPU, and so does what
/// is computed with it, beside a raster as each of its texels.
#[test]
fn what_is_read_stays_on_the_gpu() {
    let values = [
        "(texel f (ivec2 t 0))",
        "(sample f (vec2 h 0.3))",
        "(sum f)",
        "(mean f :else 0.0)",
        "(min-of o :else 0.0)",
        "(+ (sum f) 1.0)",
        "(twice (texel f (ivec2 1 t)))",
        "(select (any b) (sum f) h)",
        "(let [x (max-of f :else 0.0)] (- x))",
    ];
    for value in values {
        let one = on_the_gpu(&program(value));
        let sizes = ["(vox 1 1 1)", "(rel 1.0)"];
        for size in sizes {
            let spread = format!("(generate {size} (fn [p] {value}))");
            for ((_, texels), one) in rasters(&program(&spread)).iter().zip(&one) {
                assert!(texels.iter().all(|texel| texel == one), "{spread}");
            }
        }
        let beside = rasters(&program(&format!("(+ o {value})")));
        let written = format!("(generate (size-of o) (fn [p] (+ (texel o p.px) {value})))");
        assert_eq!(beside, rasters(&program(&written)), "{value}");
    }
}

/// RASTER-33, RASTER-54, RASTER-56: the aggregates over a raster among each other. What stands after
/// `:else` is not taken, as a raster has a texel (RASTER-20).
#[test]
fn aggregates_over_a_raster_fit_together() {
    let same = [
        ["(count o)", "(sum (generate (size-of o) (fn [p] 1)))"],
        ["(count i)", "(count f)"],
        [
            "(count i)",
            "(+ (max-of (generate (rel 1.0) (fn [p] (+ p.px.x (* 4 p.px.y)))) :else 0) 1)",
        ],
        ["(any b)", "(not (all (not b)))"],
        ["(max-of k :else 0)", "(- (min-of (- k) :else 0))"],
        ["(max-of o :else 0.0)", "(- (min-of (- o) :else 0.0))"],
        ["(mean f :else 0.0)", "(mean f :else 7.0)"],
        ["(mean f :else 0.0)", "(/ (sum f) 8.0)"],
        ["(min-of i :else 100)", "(texel i (ivec2 0 0))"],
        ["(max-of i :else -100)", "(texel i (ivec2 9 9))"],
        [
            "(sum (generate (rel 1.0) (fn [p] (sum i))))",
            "(* (sum i) (count i))",
        ],
    ];
    for [one, other] in same {
        assert_eq!(
            on_the_gpu(&program(one)),
            on_the_gpu(&program(other)),
            "{one}"
        );
    }
    let sums = on_the_gpu(&program("(sum i)"));
    for ((_, texels), sum) in rasters(&program("i")).iter().zip(sums) {
        let all: i32 = texels.iter().map(|n| n.parse::<i32>().unwrap()).sum();
        assert_eq!(all.to_string(), sum);
    }
}

/// COLL-46, DEFOP-34, RASTER-56: an aggregate over a raster takes no other arguments than one over a
/// list, and finds the same at a call that does not fit.
#[test]
fn a_wrong_aggregate_is_as_wrong_as_over_a_list() {
    let heads = ["sum", "count", "mean", "min-of", "max-of"];
    let rest = ["2", "2 3", ":max 2", "2 :max 3", "[1]", "(fn [x] x)"];
    for head in heads {
        for rest in rest {
            let over = |of: &str| errors(&format!("(let [v {of}] ({head} v {rest}))"));
            let found = over("(generate (vox 2 1 1) (fn [p] p.px.x))");
            assert!(!found.is_empty(), "{head} {rest}");
            assert_eq!(found, over("[0 1]"), "{head} {rest}");
        }
    }
}

/// GPU-40, RASTER-48: texels that do not mix are read without a filter that mixes, and the finding on
/// one that does stands at the `sample`.
#[test]
fn only_what_mixes_has_a_filter() {
    for raster in ["i", "b", "(generate (rel 1.0) (fn [p] p.px.x))"] {
        on_the_gpu(&program(&format!(
            "(sample {raster} (vec2 h h) :filter :nearest)"
        )));
        let found = errors(&program(&format!("(sample {raster} (vec2 h h))")));
        let below = errors(&program(&format!(
            "(let [r {raster}]\n(sample r (vec2 h h)))"
        )));
        assert_eq!(found.len(), 1, "{raster}");
        assert_eq!(below, [(found[0].0.clone(), found[0].1 + 1)], "{raster}");
    }
}

/// GPU-02, GPU-27, GPU-30: a value on the GPU decides nothing on the CPU, neither a branch nor a size,
/// also behind a name.
#[test]
fn a_value_on_the_gpu_decides_nothing() {
    for (value, takes) in [
        ("(any b)", "(if V 1 2)"),
        ("(texel b (ivec2 0 0))", "(if V 1 2)"),
        ("(any b)", "(match V (x 1))"),
        ("(sum i)", "(match V (x x))"),
        ("(count f)", "(generate (vox V 1 1) (fn [p] 1))"),
        ("(sum i)", "(generate (vox 1 V 1) (fn [p] 1))"),
        ("(texel f (ivec2 0 0))", "(generate (rel V) (fn [p] 1))"),
    ] {
        let found = errors(&program(&takes.replace('V', value)));
        assert_eq!(found.len(), 1, "{takes}");
        let named = format!("(let [v {value}] {})", takes.replace('V', "v"));
        assert_eq!(errors(&program(&named)), found, "{named}");
    }
}
