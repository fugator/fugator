//! Relations between the answers to programs that compare, order, hash and mix records, enums, texts and lists
//! by the interfaces of the library (AGENTS.md rule 30). What such a program gives is not stated here; the
//! comparison with the model judges that.

#[path = "shared/device.rs"]
mod device;

use device::StepByStep;
use fugator::{Outcome, Program, Recording, Size, Tick, run, run_on};

const TICKS: usize = 5;

/// The size of reference of every program.
const REFERENCE: Size = Size::Of(3, 2);

fn answer(text: &str) -> Outcome {
    let program = Program {
        text,
        size: REFERENCE,
    };
    run(&program, &Recording::ticks(TICKS))
}

/// The value of each tick, as it is shown: 0.0 and -0.0 are two.
fn values(text: &str) -> String {
    match answer(text) {
        Outcome::Values { ticks, .. } => format!("{ticks:?}"),
        other => panic!("no values for {text}: {other:?}"),
    }
}

fn alike(one: &str, other: &str) {
    assert_eq!(values(one), values(other), "{one}\n{other}");
}

/// Definitions that every program begins with: records and enums that hold one another, with an instance of every
/// interface that can have one.
const TYPES: &str = "(defrecord V (a Int) (b Float) (c Bool2))
(derive Eq Ord Hash V)
(defenum Bool2 (No) (Yes))
(derive Ord Bool2)
(defrecord W (n Int) (v V))
(derive Eq Ord Hash W)
(defenum E (Dot) (Line W) (Arc Int Float) (Box V Int))
(derive Ord Hash E)
(defenum Look (Hell) (Matt) (Fahl))
";

/// Values of these types, some of them alike, that hang on `t`, a number that counts.
const V: [&str; 5] = [
    "(V :a t :b 0.5 :c (No))",
    "(V :a 1 :b 0.5 :c (Yes))",
    "(V :a 1 :b (* 0.25 (float t)) :c (No))",
    "(V :a 1 :b -0.0 :c (No))",
    "(V :a 1 :b 0.0 :c (No))",
];
const W: [&str; 3] = [
    "(W :n (mod t 2) :v (V :a 1 :b 0.5 :c (No)))",
    "(W :n 1 :v (V :a t :b 0.5 :c (No)))",
    "(W :n 1 :v (V :a 1 :b 0.5 :c (Yes)))",
];
const E: [&str; 7] = [
    "(Dot)",
    "(Line (W :n t :v (V :a 1 :b 0.5 :c (No))))",
    "(Line (W :n 2 :v (V :a 1 :b 0.5 :c (Yes))))",
    "(Arc 1 0.5)",
    "(Arc t 0.5)",
    "(Arc 1 (float t))",
    "(Box (V :a 1 :b 0.5 :c (No)) t)",
];
const TEXTS: [&str; 5] = [
    "\"\"",
    "\"a\"",
    "\"ab\"",
    "(if (= t 2) \"a\" \"b\")",
    "\"\u{e4}\"",
];

/// A program that computes this, where `t` counts its ticks.
fn ticking(definitions: &str, last: &str) -> String {
    format!("{TYPES}{definitions}(let [t (+ (prev t 0) 1) it {last}] it)")
}

/// All pairs of these values as what `x` and `y` stand for.
fn pairs(of: &[&str]) -> Vec<String> {
    let pair = |x: &str, y: &str| format!("x {x} y {y}");
    let all = of.iter().flat_map(|x| of.iter().map(|y| pair(x, y)));
    all.collect()
}

/// `defop`s that say of two values of these types which one stands before the other.
const ORDERED: &str = "(defop no [(e E)] -> Int
  (match e ((Dot) 0) ((Line w) 1) ((Arc n f) 2) ((Box v n) 3)))
(defop yes [(b Bool2)] -> Int (match b ((No) 0) ((Yes) 1)))
(defop in-v [(x V) (y V)] -> Bool
  (or (< x.a y.a) (and (= x.a y.a) (or (< x.b y.b) (and (= x.b y.b) (< (yes x.c) (yes y.c)))))))
(defop in-w [(x W) (y W)] -> Bool (or (< x.n y.n) (and (= x.n y.n) (in-v x.v y.v))))
(defop in-e [(x E) (y E)] -> Bool
  (or (< (no x) (no y))
      (match x
        ((Line v) (match y ((Line w) (in-w v w)) (_ false)))
        ((Arc n f) (match y ((Arc m g) (or (< n m) (and (= n m) (< f g)))) (_ false)))
        ((Box v n) (match y ((Box w m) (or (in-v v w) (and (= v w) (< n m)))) (_ false)))
        (_ false))))
";

/// IFACE-21 to IFACE-24: a record stands before another by the first field in which they are not alike, and an
/// enum by its case, and within one by what that holds.
#[test]
fn the_first_part_that_differs_orders_two_values() {
    for (values, written) in [(&V[..], "in-v"), (&W, "in-w"), (&E, "in-e")] {
        for pair in pairs(values) {
            alike(
                &ticking(ORDERED, &format!("(let [{pair}] (< x y))")),
                &ticking(ORDERED, &format!("(let [{pair}] ({written} x y))")),
            );
        }
    }
}

/// LIB-11 to LIB-16: what stands for `<`, and what takes one of two values by it.
#[test]
fn what_orders_values_is_written_out_with_less() {
    let written = [
        ("(> x y)", "(< y x)"),
        ("(<= x y)", "(not (< y x))"),
        ("(>= x y)", "(not (< x y))"),
        ("(= (min x y) x)", "(or (not (< y x)) (= x y))"),
        ("(= (max x y) x)", "(or (not (< x y)) (= x y))"),
        ("(= (min x y) (max y x))", "(= x y)"),
        ("(= (clamp x y y) y)", "true"),
        ("(= (clamp x y x) (min (max x y) x))", "true"),
    ];
    for values in [&V[..], &W, &E, &TEXTS] {
        for pair in pairs(values) {
            for (one, other) in written {
                alike(
                    &ticking("", &format!("(let [{pair}] {one})")),
                    &ticking("", &format!("(let [{pair}] {other})")),
                );
            }
        }
    }
}

/// IFACE-26: the name of a record and those of its fields say nothing to a `hash`, and two values that are alike
/// give the same one, as a number and an `Id` too. DATA-38: lists are alike where their elements are, one after
/// another.
#[test]
fn a_hash_hangs_on_the_values_alone() {
    let other = "(defrecord Other (x Int) (y V))\n(derive Eq Hash Other)\n";
    for w in W {
        for head in ["hash", "hash-float", "random", "id-of"] {
            let same = w.replace("(W :n", "(Other :x").replace(":v (V", ":y (V");
            // The salt of a `random` is its place in the program (RAND-05), so both stand in one.
            let one =
                format!("(let [f (fn [k] ({head} k)) g (fn [k] ({head} k))] (= (f {w}) (f {w})))");
            alike(&ticking(other, &one), &ticking(other, "true"));
            if head.starts_with("hash") {
                let both = format!("(= ({head} {w}) ({head} {same}))");
                alike(&ticking(other, &both), &ticking(other, "true"));
            }
        }
    }
    for pair in pairs(&V) {
        let alike_or_not = format!("(let [{pair}] (or (not (= x y)) (= (hash x) (hash y))))");
        alike(&ticking("", &alike_or_not), &ticking("", "true"));
        let lists = format!("(let [{pair}] (= [x y] [y x]))");
        alike(
            &ticking("", &lists),
            &ticking("", &format!("(let [{pair}] (= x y))")),
        );
        let longer = format!("(let [{pair}] (= [x y] [x]))");
        alike(&ticking("", &longer), &ticking("", "false"));
    }
}

/// IFACE-21 to IFACE-26, LIB-11 to LIB-16: a kernel orders and hashes values as the CPU does. `t` is the number of
/// the texel, or of the element of the pool.
#[test]
fn what_orders_and_hashes_does_so_in_a_kernel() {
    let places = [
        "(generate (rel 1.0) (fn [p] (let [t p.px.x] BODY)))",
        "(let [ks (pool Int :capacity 3 :init (fn [k] k))] (for-each [t ks] BODY))",
    ];
    for (values, written) in [(&V[..], "in-v"), (&W, "in-w"), (&E, "in-e")] {
        for place in places {
            let of = |outside: &str, body: &str| {
                let place = place.replace("BODY", body);
                both_ways(&format!("{TYPES}{ORDERED}(let [{outside}] {place})"))
            };
            let all = of("", "true");
            for pair in pairs(values) {
                let as_written = format!(
                    "(and (= (< x y) ({written} x y)) (= (> x y) ({written} y x))
  (= (min x y) (if ({written} y x) y x)) (= (max x y) (if ({written} x y) y x)))"
                );
                let as_written = of("", &format!("(let [{pair}] {as_written})"));
                assert_eq!(as_written, all, "{pair} in {place}");
            }
            for value in values {
                let on_the_cpu = |t: usize| {
                    format!("h{t} (let [t {t}] (hash {value})) s{t} (let [t {t}] (hash {value} 7))")
                };
                let outside: Vec<String> = (0..3).map(on_the_cpu).collect();
                let outside = outside.join("\n  ");
                let alike = "(and (= (hash x) (if (= t 0) h0 (if (= t 1) h1 h2)))
  (= (hash x 7) (if (= t 0) s0 (if (= t 1) s1 s2))))";
                let alike = of(&outside, &format!("(let [x {value}] {alike})"));
                assert_eq!(alike, all, "{value} in {place}");
            }
        }
    }
}

/// Definitions for what is mixed: a type with a method of its own, records that `derive` mixes, and `defop`s that
/// say the same.
const MIXED: &str = "(defenum Step (Low) (Mid) (High))
(instance Lerp Step (lerp [a b w] (if (< w 0.5) (match a ((Low) (Mid)) (_ a)) b)))
(defop own [(a Step) (b Step) (w Float)] -> Step
  (if (< w 0.5) (match a ((Low) (Mid)) (_ a)) b))
(instance Lerp Int (lerp [a b w] (+ (* 10 a) (- b (int (* 4.0 w))))))
(defop number [(a Int) (b Int) (w Float)] -> Int (+ (* 10 a) (- b (int (* 4.0 w)))))
(defrecord Plain (x Float) (y Vec2) (z Color))
(derive Lerp Plain)
(defop plain [(a Plain) (b Plain) (w Float)] -> Plain
  (Plain :x (lerp a.x b.x w) :y (lerp a.y b.y w) :z (lerp a.z b.z w)))
(defrecord Deep (n Int) (p Plain) (s Step) (q Float))
(derive Lerp Deep)
(defop deep [(a Deep) (b Deep) (w Float)] -> Deep
  (Deep :n (number a.n b.n w) :p (plain a.p b.p w) :s (own a.s b.s w) :q (lerp a.q b.q w)))
(defop mixed [(a t) (b t) (w Float)] -> t :where [(Lerp t)] (lerp a b w))
";

/// For each of these types the `defop` that says how its values mix, and two values; `u` is a number that hangs on
/// the place, and `i` a whole one.
const MIXES: [(&str, [&str; 2]); 4] = [
    ("own", ["(if (= i 1) (Low) (Mid))", "(High)"]),
    ("number", ["i", "(* 3 i)"]),
    (
        "plain",
        [
            "(Plain :x u :y (vec2 1.0 u) :z (rgb u 0.2 0.3))",
            "(Plain :x 0.1 :y (vec2 u -2.0) :z (rgba 0.7 u 0.13 0.5))",
        ],
    ),
    (
        "deep",
        [
            "(Deep :n i :p (Plain :x u :y (vec2 1.0 u) :z (rgb u 0.2 0.3)) :s (Low) :q 0.1)",
            "(Deep :n 7 :p (Plain :x 0.7 :y (vec2 u 0.3) :z (rgb 0.9 u 0.3)) :s (High) :q u)",
        ],
    ),
];

/// Where values are mixed: on the CPU, for each element of a list, and for each texel and each element of a pool.
const PLACES: [&str; 4] = [
    "(let [t (+ (prev t 0) 1) i (mod t 3) u (* 0.3 (float t)) it BODY] it)",
    "(for-each [i [0 1 2]] (let [u (* 0.3 (float i))] BODY))",
    "(generate (rel 1.0) (fn [p] (let [i p.px.x u p.uv.y] BODY)))",
    "(let [xs (pool Int :capacity 3 :init (fn [k] k))]
  (for-each [i xs] (let [u (* 0.3 (float i))] BODY)))",
];

const WEIGHTS: [&str; 4] = ["0.0", "0.3", "1.0", "(* 0.4 u)"];

/// What a program in one of these places gives without a device and with one.
fn both_ways(text: &str) -> String {
    let program = Program {
        text,
        size: REFERENCE,
    };
    let mut device = StepByStep::default();
    let on_a_device = run_on(&program, &Recording::ticks(TICKS), &mut device);
    let without = answer(text);
    assert!(
        matches!(without, Outcome::Values { .. }),
        "{text}: {without:?}"
    );
    assert_eq!(format!("{on_a_device:?}"), format!("{without:?}"), "{text}");
    format!("{without:?}")
}

/// IFACE-28: `lerp` calls the method of an instance of the program, and mixes a record after `derive` field by
/// field; LIB-29: `mix` is `lerp`. In the same way where a `:where` asks for `Lerp` (IFACE-03), and with a kernel.
#[test]
fn what_mixes_is_written_out() {
    for (written, [a, b]) in MIXES {
        for place in PLACES {
            for weight in WEIGHTS {
                let of = |head: &str| {
                    let body = format!("({head} {a} {b} {weight})");
                    both_ways(&format!("{MIXED}{}", place.replace("BODY", &body)))
                };
                let written = of(written);
                for head in ["lerp", "mix", "mixed"] {
                    assert_eq!(of(head), written, "{head} {a} {b} {weight} in {place}");
                }
            }
        }
    }
}

/// FADE-52, IFACE-36: over rasters each texel is mixed by itself, as the rasters have it, also with a raster as the
/// weight.
#[test]
fn rasters_mix_texel_by_texel() {
    let raster =
        |body: &str| format!("(generate (rel 1.0) (fn [p] (let [i p.px.x u p.uv.y] {body})))");
    let texel = |of: &str| format!("(texel {of} (ivec2 p.px.x p.px.y))");
    for (written, [a, b]) in MIXES {
        for weight in ["0.3", "0.7", "w"] {
            let of = |last: &str| {
                let [a, b, w] = [a, b, "u"].map(raster);
                both_ways(&format!("{MIXED}(let [a {a}\n  b {b}\n  w {w}]\n  {last})"))
            };
            let share = match weight {
                "w" => texel("w"),
                _ => weight.to_string(),
            };
            let one_by_one = format!("({written} {} {} {share})", texel("a"), texel("b"));
            let one_by_one = of(&format!("(generate (rel 1.0) (fn [p] {one_by_one}))"));
            for head in ["lerp", "mix", "mixed"] {
                // The weight of the operator of the program is no raster (RASTER-31).
                if (head, weight) != ("mixed", "w") {
                    assert_eq!(
                        of(&format!("({head} a b {weight})")),
                        one_by_one,
                        "{head} {a}"
                    );
                }
            }
        }
    }
}

/// FADE-17: with two branches that run, an `xfade` gives the first value mixed with the second by its share, which
/// is what the same `xfade` gives between 0.0 and 1.0; with one it gives its value as it is.
#[test]
fn a_transition_mixes_its_branches() {
    let places = [
        "(let [t (+ (prev t 0) 1) i (mod t 3) u (* 0.3 (float t)) look LOOK it BODY] it)",
        "(for-each [i [0 1 2]] (let [t (+ (prev t i) 1) u (* 0.3 (float i)) look LOOK] BODY))",
        "(let [xs (pool Int :capacity 3 :init (fn [k] k))]
  (for-each [i xs] (let [t (+ (prev t i) 1) u (* 0.3 (float i)) look LOOK] BODY)))",
    ];
    for (written, [a, b]) in MIXES {
        for place in places {
            for time in ["0.05", "0.1"] {
                let of = |body: &str| {
                    let place = place.replace("LOOK", "(if (< t 3) (Hell) (Matt))");
                    let place = place.replace("BODY", body);
                    both_ways(&format!("(defenum Look (Hell) (Matt))\n{MIXED}{place}"))
                };
                let fade = format!("(xfade look :time {time} ((Hell) {a}) ((Matt) {b}))");
                let by_the_share = format!(
                    "(let [s (xfade look :time {time} ((Hell) 0.0) ((Matt) 1.0))]
  (if (= s 0.0) {a} (if (= s 1.0) {b} ({written} {a} {b} s))))"
                );
                assert_eq!(of(&fade), of(&by_the_share), "{fade} in {place}");
            }
        }
    }
}

/// STATE-24, STATE-25, STATE-27: a `smooth` mixes what it gave last with the value, always by the same share, and
/// is there where the two are alike. That share is what one from 0.0 to 1.0 gives in its first step.
#[test]
fn a_smooth_mixes_with_what_it_gave_last() {
    const SHARE: &str = "v (smooth (if (< t 2) 0.0 1.0) TIME) w (if (< t 3) v (prev w 0.0))";
    let definitions = format!("{MIXED}(derive Eq Plain)\n(derive Eq Deep)\n");
    let places = [
        "(let [t (+ (prev t 0) 1) SHARE i (if (< t 4) (mod t 3) 1) u (* 0.3 (float i)) x VALUE it BODY] it)",
        "(for-each [k [0 1 2]] (let [t (+ (prev t 0) 1) SHARE i (if (< t 4) (+ t k) 1) u (* 0.3 (float i)) x VALUE
  it BODY] it))",
        "(let [ks (pool Int :capacity 3 :init (fn [k] k))]
  (for-each [k ks] (let [t (+ (prev t 0) 1) SHARE i (if (< t 4) (+ t k) 1) u (* 0.3 (float i)) x VALUE
    it BODY] it)))",
        "(let [t (+ (prev t 0) 1) SHARE
      x (generate (rel 1.0) (fn [p] (let [i (if (< t 4) (+ t p.px.x) 1) u (* p.uv.y (float i))] VALUE)))
      it RASTER] it)",
    ];
    for (written, [value, _]) in MIXES {
        for place in places {
            for time in ["0.05", "0.3"] {
                let of = |body: &str, raster: &str| {
                    let place = place.replace("SHARE", SHARE).replace("TIME", time);
                    let place = place.replace("VALUE", value).replace("BODY", body);
                    both_ways(&format!("{definitions}{}", place.replace("RASTER", raster)))
                };
                let smooth = format!("(smooth x {time})");
                let goes = |last: &str, x: &str| {
                    format!("(if (= {last} {x}) {x} ({written} {last} {x} w))")
                };
                let texel = |of: &str| format!("(texel {of} (ivec2 p.px.x p.px.y))");
                let texel = goes(&texel("last"), &texel("x"));
                let over_texels = format!(
                    "(let [last (prev it x)] (if (< t 2) x (generate (rel 1.0) (fn [p] {texel}))))"
                );
                let written_out = of(
                    &format!("(if (< t 2) x {})", goes("(prev it x)", "x")),
                    &over_texels,
                );
                assert_eq!(of(&smooth, &smooth), written_out, "{smooth} in {place}");
            }
        }
    }
}

/// STATE-24, STATE-27: a record that holds a raster is smoothed as its field alone where a method of the program
/// mixes whole rasters (RASTER-32), and it has arrived where the raster has.
#[test]
fn a_smooth_over_a_record_smooths_the_raster_in_it() {
    for method in [
        "(if (< w 0.5) b a)",
        "(generate (size-of a) (fn [p] (+ w (texel b p.px))))",
    ] {
        let definitions = format!(
            "(defrecord Held (of (Volume Float))) (derive Lerp Held)\n\
             (instance Lerp (Volume Float) (lerp [a b w] {method}))"
        );
        let raster = "(generate (vox 3 1 1) (fn [p] (if (< t 3) p.uvw.x (* 0.5 p.uvw.x))))";
        for time in ["0.0", "0.1", "(* 0.02 (float t))"] {
            let alone = ticking(&definitions, &format!("(smooth {raster} {time})"));
            let held = format!("(let [z (smooth (Held :of {raster}) {time})] z.of)");
            alike(&alone, &ticking(&definitions, &held));
        }
    }
}

/// A method can ask for a value of its own type to be mixed, without an end: that has no value (PURE-59, FAIL-18), and in a GPU
/// body the text shows it already, so that it is an error there (GPU-37). Nothing overflows.
#[test]
fn a_method_without_an_end_gives_nothing() {
    for body in ["(lerp b a w)", "(+ (lerp a b w) (lerp b a w))"] {
        for main in [
            "(+ 1 (lerp 1 2 0.5))",
            "(generate (rel 1.0) (fn [p] (lerp p.px.x 2 0.5)))",
            "(lerp (generate (rel 1.0) (fn [p] p.px.x)) 2 0.5)",
        ] {
            let text = format!("(instance Lerp Int (lerp [a b w] {body}))\n{main}");
            match answer(&text) {
                Outcome::Error { .. } if main.contains("generate") => {}
                Outcome::Values { ticks, .. } if !main.contains("generate") => {
                    let is_missing =
                        |tick: &Tick| tick.lack.as_ref().is_some_and(|of| &*of.text == "depth");
                    assert!(ticks.iter().all(is_missing), "{text}");
                }
                other => panic!("{text}: {other:?}"),
            }
        }
    }
}

/// GPU-37: a kernel calls nothing that calls itself, also through a method. That shows in the text, so it is the same
/// with a device and without one, and nothing computes.
#[test]
fn a_method_that_calls_what_calls_itself_has_no_kernel() {
    const RASTER: &str = "(generate (rel 1.0) (fn [p] p.px.x))";
    let own = "(definterface Tief [t] (tief [(a t)] -> t)) (instance Tief Int (tief [a] (deep a)))";
    let library = "(instance Lerp Int (lerp [a b w] (deep a)))";
    for (method, main) in [
        (library, format!("(lerp {RASTER} 3 0.5)")),
        (own, format!("(tief {RASTER})")),
    ] {
        let text = format!(
            "(defop deep [(n Int)] -> Int (if (< n 1) 0 (deep (- n 1))))\n{method}\n{main}"
        );
        let program = Program {
            text: &text,
            size: REFERENCE,
        };
        let mut device = StepByStep::default();
        let on_a_device = run_on(&program, &Recording::ticks(TICKS), &mut device);
        let without = answer(&text);
        assert!(
            matches!(without, Outcome::Error { .. }),
            "{text}: {without:?}"
        );
        assert_eq!(on_a_device, without, "{text}");
    }
}
