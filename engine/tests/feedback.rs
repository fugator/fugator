//! Relations between the answers to programs that keep rasters from tick to tick or hand them on: in
//! cells, in lists, as the value so far of a loop, and by a `readback`; and between a loop in a GPU body
//! and the same one outside (AGENTS.md rule 30). What such a program gives is not stated here; the
//! comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Value, run};

const TICKS: usize = 6;

fn answer(text: &str) -> Outcome {
    answer_after(text, TICKS)
}

fn answer_after(text: &str, ticks: usize) -> Outcome {
    let program = Program {
        text,
        size: Size::Of(4, 2),
    };
    run(&program, &Recording::ticks(ticks))
}

/// The value of each tick.
fn values(text: &str) -> Vec<Value> {
    let outcome = answer(text);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    let values = ticks.into_iter().map(|tick| tick.value);
    values.map(|value| value.expect("a value")).collect()
}

/// A value as it is shown, so that 0.0 and -0.0 are two.
fn shown(value: &Value) -> String {
    format!("{value:?}")
}

/// The texels of a raster, or the elements of a list, as values. Those of a list may lie on the GPU
/// themselves, where they have one texel.
fn parts(value: &Value) -> Vec<Value> {
    match value {
        Value::Raster { texels, .. } => texels.values().collect(),
        Value::List(of) => {
            let each = of.iter().map(|of| match of {
                Value::Raster { .. } => parts(of),
                of => vec![of.clone()],
            });
            each.collect::<Vec<_>>().concat()
        }
        other => panic!("no raster and no list: {other:?}"),
    }
}

/// The findings as code and line, where the program has an error.
fn errors(text: &str) -> Vec<(String, u32)> {
    match answer(text) {
        Outcome::Error { findings } => findings.into_iter().map(|f| (f.code, f.line)).collect(),
        other => panic!("no error in {text}: {other:?}"),
    }
}

/// `t` counts the ticks from 1 on, `r` and `s` are rasters of one size, of which `r` changes from tick
/// to tick, and `xs` is a list whose length does.
fn program(last: &str) -> String {
    format!(
        "(let [t (+ (prev t 0) 1)
               r (generate (vox 3 2 1) (fn [p] (* (float t) (- p.uvw.x (* p.uvw.y 0.7)))))
               s (generate (vox 3 2 1) (fn [p] (+ p.uvw.x (float p.px.y))))
               xs (if (= (mod t 2) 0) [3 1 2] [7])]
           {last})"
    )
}

/// PREV-01, PREV-06: a cell holds a raster and a value on the GPU as it holds any other value: it gives
/// what was there in the tick before, and in the first tick its start value.
#[test]
fn a_cell_gives_what_was_there_a_tick_before() {
    for (now, start) in [
        ("r", "s"),
        ("(+ r s)", "(* s 2.0)"),
        ("(sum r)", "(sum s)"),
        ("(texel r (ivec3 1 1 0))", "(sum s)"),
        ("(let [q r] (- q 1.0))", "r"),
    ] {
        let before = values(&program(&format!("(let [a {now} b {start}] (prev a b))")));
        let first = values(&program(start));
        let now = values(&program(now));
        assert_eq!(shown(&before[0]), shown(&first[0]), "{start}");
        for k in 1..TICKS {
            assert_eq!(shown(&before[k]), shown(&now[k - 1]), "tick {k}");
        }
    }
}

/// The same where the raster is computed from the one before: adding a raster in each tick is
/// multiplying it with the number of the tick, as long as no step rounds.
#[test]
fn a_feedback_goes_on_from_the_raster_before() {
    let of_a_texel = "(+ (* 4 p.px.y) p.px.x)";
    let fed_back = format!(
        "(let [zero (generate (vox 3 2 1) (fn [p] 0))
               img (generate (vox 3 2 1) (fn [p] (+ (texel (prev img zero) p.px) {of_a_texel})))]
           img)"
    );
    let lifted = format!(
        "(let [zero (generate (vox 3 2 1) (fn [p] 0)) one (generate (vox 3 2 1) (fn [p] {of_a_texel}))
               img (+ (prev img zero) one)]
           img)"
    );
    let at_once =
        format!("(let [t (+ (prev t 0) 1)] (generate (vox 3 2 1) (fn [p] (* t {of_a_texel}))))");
    let at_once: Vec<String> = values(&at_once).iter().map(shown).collect();
    for text in [fed_back, lifted] {
        let values: Vec<String> = values(&text).iter().map(shown).collect();
        assert_eq!(values, at_once, "{text}");
    }
}

/// RASTER-33: a list holds rasters and values on the GPU, a `for-each` and a loop go over them, and
/// each is computed as it is without a list.
#[test]
fn a_list_holds_rasters() {
    let alone = |of: &str| -> Vec<Vec<Value>> { values(&program(of)).iter().map(parts).collect() };
    let [r, s] = ["(sum (* r 2.0))", "(sum (* s 2.0))"].map(alone);
    for list in [
        "[(sum (* r 2.0)) (sum (* s 2.0))]",
        "(for-each [a [(* r 2.0) (* s 2.0)]] (sum a))",
        "(let [l [(* r 2.0) (* s 2.0) r]] (bounded (for-each [a l] (sum a)) 2))",
    ] {
        for (k, both) in alone(list).iter().enumerate() {
            let expected = [&r[k][..], &s[k][..]].concat();
            assert_eq!(format!("{both:?}"), format!("{expected:?}"), "{list}");
        }
    }
    let shown_of = |of: &str| -> Vec<String> { values(&program(of)).iter().map(shown).collect() };
    for (looped, written) in [
        (
            "(fold r [s r] (fn [a b] (- (* a 2.0) b)))",
            "(- (* (- (* r 2.0) s) 2.0) r)",
        ),
        ("(iterate r 3 (fn [a i] (+ a s)))", "(+ (+ (+ r s) s) s)"),
        (
            "(iterate r 2 (fn [a i] (generate (size-of r) (fn [p] (* 0.5 (texel a p.px))))))",
            "(* 0.5 (* 0.5 r))",
        ),
    ] {
        assert_eq!(shown_of(looped), shown_of(written), "{looped}");
    }
}

/// GPU-55, GPU-57, GPU-59: a `readback` gives the value of the GPU as one of the CPU, `k` ticks later,
/// and until then what its start value was in the first tick; without a word it is one tick.
#[test]
fn a_readback_gives_what_was_there_some_ticks_before() {
    let on_the_gpu = "(let [q (* t (sum (generate (vox 2 2 1) (fn [p] (+ p.px.x t)))))] q)";
    let on_the_gpu: Vec<Vec<Value>> = values(&program(on_the_gpu)).iter().map(parts).collect();
    let read = |words: &str| {
        values(&program(&format!(
            "(let [q (* t (sum (generate (vox 2 2 1) (fn [p] (+ p.px.x t)))))]
               (readback q (* t 100) {words}))"
        )))
    };
    let start = values(&program("(* t 100)")).swap_remove(0);
    for (words, delay) in [
        ("", 1),
        (":latest", 1),
        (":delay 1", 1),
        (":delay 2", 2),
        (":delay 4", 4),
        (":delay 5000", 5000),
    ] {
        for (k, value) in read(words).iter().enumerate() {
            match k.checked_sub(delay) {
                Some(before) => {
                    assert_eq!(std::slice::from_ref(value), &on_the_gpu[before], "{words}")
                }
                None => assert_eq!(*value, start, "{words}"),
            }
        }
    }
}

/// GPU-57: also where its place comes and goes, a `readback` over `k` ticks gives what `k` of `prev`
/// give, each around the one before, over the same number computed on the CPU.
#[test]
fn a_readback_over_some_ticks_is_as_many_prevs() {
    let list = "(if (= (mod t 3) 0) [1 2] (if (= (mod t 3) 1) [5 2 1 4] [4]))";
    for place in [
        "_",
        &format!("(for-each [k {list} :key k] (+ k _))"),
        &format!("(for-each [k {list} :key (mod (+ k t) 7)] _)"),
        "(for-each [k [0 1 2 3] :key k] (if (< (mod (+ t k) 3) 2) _ 7))",
        "(for-each [k [0 1 2] :key k] (reset-when (= (mod t 5) k) _))",
        "(every-when (< (mod t 3) 2) _)",
    ] {
        let program = |number: &str, state: &str| {
            let state = place.replace('_', state);
            format!("(let [t (+ (prev t 0) 1) s (* t {number})] {state})")
        };
        for delay in 1..6 {
            let of_the_gpu = "(sum (generate (vox 2 1 1) (fn [p] (+ t p.px.x))))";
            let read = format!("(readback s (* t 100) :delay {delay})");
            let prevs = (0..delay).fold("s".to_string(), |of, _| format!("(prev {of} (* t 100))"));
            let both = [program(of_the_gpu, &read), program("(+ t (+ t 1))", &prevs)];
            // Their warnings are not the same.
            let [read, prevs] = both.map(|text| match answer_after(&text, 17) {
                Outcome::Values { ticks, .. } => format!("{ticks:?}"),
                outcome => panic!("{text}: {outcome:?}"),
            });
            assert_eq!(read, prevs, "{place}, {delay}");
        }
    }
}

/// A `readback` over many ticks costs each of them no more than one over few, and one over more than a
/// computer holds stops.
#[test]
fn a_readback_over_many_ticks_ends() {
    let program = |delay: usize| {
        format!(
            "(let [s (sum (generate (vox 2 1 1) (fn [p] p.px.x)))] (readback s 7 :delay {delay}))"
        )
    };
    let outcome = answer_after(&program(1_000_000), 20_000);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    match answer_after(&program(100_000_000), 1) {
        Outcome::Stop { reason, .. } => assert_eq!(reason, "more elements than the engine counts"),
        outcome => panic!("{outcome:?}"),
    }
}

/// A `readback` is state as a `prev` without a name is (PREV-05): where one may not stand, no more may
/// the other.
#[test]
fn a_readback_is_as_wrong_as_a_prev() {
    for place in [
        "(let [f (fn [a] {})] (f 1))",
        "(let [k (+ (prev k {}) 1)] k)",
        "(generate (vox 2 1 1) (fn [p] {}))",
    ] {
        let [prev, readback] = ["(prev (* t 2) 0)", "(readback (sum s) 0)"].map(|state| {
            let last = place.replace("{}", state);
            let mut found = errors(&program(&last));
            // That a `prev` has no name is a hint of its own.
            found.retain(|(code, _)| code.starts_with('E'));
            found
        });
        assert!(!prev.is_empty(), "{place}");
        // On the GPU nothing is read back, which is a finding of its own.
        assert!(prev.iter().all(|found| readback.contains(found)), "{place}");
    }
}

/// Bodies over the `Int` x, which may stand anywhere.
const BODIES: &[&str] = &[
    "(fold x (range 4) (fn [a i] (- (* a 3) i)))",
    "(fold 0.0 (range 5) (fn [a i] (+ (* a 0.3) (float (- x i)))))",
    "(iterate 1.0 x (fn [a i] (/ a 3.0)) :max 3)",
    "(iterate-until x (fn [a i] (+ (* a 2) 1)) (fn [a] (> a 20)) :max 9)",
    "(sum (for-each [i (range 9)] (* 0.1 (float (+ i x)))))",
    "(sum (filter (range 9) (fn [i] (< x i))))",
    "(count (filter (for-each [i (range 6)] (mod i 3)) (fn [m] (= m x))))",
    "(max-of (for-each [i (range 5)] (mod (* i x) 4)) :else -1)",
    "(mean (for-each [i (filter (range 4) (fn [i] (< i x)))] (float i)) :else 0.5)",
    "(any (for-each [i (range 3)] (= i x)))",
    "(sum (bounded xs 2))",
    "(fold x (bounded xs 3) (fn [a b] (- (* a 2) b)))",
    "(+ x (count (bounded xs 5)))",
    "(let [q (fold (vec2 1.0 0.5) (range 3) (fn [v i] (vec2 v.y (* v.x (float x)))))] (- q.x q.y))",
];

/// GPU-05, GPU-41, GPU-42, GPU-46, COLL-33: a loop in a GPU body gives for a texel what it gives for an
/// element of a list.
#[test]
fn a_loop_gives_a_texel_what_it_gives_an_element() {
    for body in BODIES {
        let texels = format!("(generate (vox 5 1 1) (fn [p] (let [x p.px.x] {body})))");
        let elements = format!("(for-each [x (range 5)] {body})");
        let [texels, elements] = [texels, elements].map(|last| {
            let values = values(&program(&last));
            let parts: Vec<Vec<Value>> = values.iter().map(parts).collect();
            format!("{parts:?}")
        });
        assert_eq!(texels, elements, "{body}");
    }
}

/// GPU-28, GPU-41, GPU-42, GPU-46: a GPU body has to know how long a list is and how often a loop turns
/// at most. What is an error there for that alone is none on the CPU, nor with a `bounded` or a `:max`.
#[test]
fn a_gpu_body_knows_how_long_a_list_can_be() {
    for (open, known) in [
        ("(sum xs)", "(sum (bounded xs 3))"),
        ("(count xs)", "(count (bounded xs 3))"),
        (
            "(fold 0 xs (fn [a x] (- a x)))",
            "(fold 0 (bounded xs 3) (fn [a x] (- a x)))",
        ),
        (
            "(sum (for-each [x xs] (* x 2)))",
            "(sum (for-each [x (bounded xs 3)] (* x 2)))",
        ),
        (
            "(iterate 1 t (fn [a i] (* a 2)))",
            "(iterate 1 t (fn [a i] (* a 2)) :max 8)",
        ),
    ] {
        let of_a_texel = |body: &str| program(&format!("(generate (vox 1 1 1) (fn [p] {body}))"));
        let found = errors(&of_a_texel(open));
        assert!(!found.is_empty(), "{open}");
        let known: Vec<Value> = values(&of_a_texel(known)).iter().flat_map(parts).collect();
        assert_eq!(known, values(&program(open)), "{open}");
    }
}

/// SWAP-02, SWAP-08: a swap to the same text leaves a raster and what is on its way back from the GPU where it is.
#[test]
fn a_swap_never_loses_what_lies_on_the_gpu() {
    let summed = "(sum (generate (vox 2 1 1) (fn [p] (+ t p.px.x))))";
    for last in [
        "(let [r (+ (prev r (generate (vox 2 1 1) (fn [p] 0))) t)] r)".to_string(),
        format!("(readback {summed} 0 :delay 3)"),
        format!("(let [s (+ (prev s {summed}) 1)] s)"),
    ] {
        let text = format!("(let [t (+ (prev t 0) 1)] {last})");
        let plain: Vec<String> = values(&text).iter().map(shown).collect();
        for k in [1, 3] {
            let swapped = values(&format!("{text}\n;; === swap {k}\n{text}"));
            assert_eq!(swapped.iter().map(shown).collect::<Vec<_>>(), plain);
        }
    }
}

/// SWAP-60: a name says nothing about a raster in a cell, so another one changes nothing, wherever the cell lies; what
/// waits in a `readback` goes along.
#[test]
fn a_new_name_loses_no_raster() {
    let feedback = "(+ (prev NAME (generate (vox 2 1 1) (fn [p] (float p.px.x)))) t)";
    let read = "(let [r (generate (vox 2 1 1) (fn [p] (+ t (float p.px.x)))) NAME (* 2.0 (sum r))]
                  (readback NAME 0.0 :delay 2))";
    let bound = format!("(let [NAME {feedback}] NAME)");
    for whole in [
        bound.clone(),
        format!("(for-each [i [1 2] :key i] {bound})"),
        format!("(for-each [i [1 2] :key i] (for-each [k (range i)] {bound}))"),
        format!("(sequence (stay {bound} :for 10.0) (stay (fill (vox 2 1 1) 0.0)))"),
        "(let [NAME [(fill (vox 2 1 1) t) (fill (vox 2 1 1) (* t t))]]
           (prev NAME [(fill (vox 2 1 1) 0.0)]))"
            .to_string(),
        read.to_string(),
    ] {
        let text = |name: &str| {
            let whole = whole.replace("NAME", name);
            format!("(let [t (+ (prev t 0.0) 1.0)] {whole})")
        };
        let plain: Vec<String> = values(&text("a")).iter().map(shown).collect();
        for k in [1, 3] {
            let swapped = format!("{}\n;; === swap {k}\n{}", text("a"), text("b"));
            let given: Vec<String> = values(&swapped).iter().map(shown).collect();
            assert_eq!(given, plain, "{swapped}");
        }
    }
}

/// SWAP-60, STEP-53: each element of a `for-each` goes on for itself: where the swap leads two of them to one place, one
/// by the name and the other one by what it holds, both go on as they do where each has a place of its own.
#[test]
fn an_element_goes_to_another_place_for_itself() {
    let pictures = "(generate (vox 2 1 1) (fn [p] (+ t (float p.px.x))))";
    for [form, other] in [
        [
            "(+ (prev NAME (fill (vox 2 1 1) 0.0)) t)",
            "(+ (prev NAME (fill (vox 2 1 1) 0.0)) (* 2.0 t))",
        ],
        [
            "(every-when (= t 2.0) R)",
            "(every-when (= t 2.0) (* 3.0 R))",
        ],
        [
            "(readback (sum R) 0.0 :delay 2)",
            "(readback (mean R :else 0.0) 0.0 :delay 2)",
        ],
        [
            "(sequence (repeat (let [NAME (* 2.0 R)] (stay NAME :for 0.1))))",
            "(sequence (repeat (let [NAME (* 3.0 R)] (stay NAME :for 0.1))))",
        ],
    ] {
        let named = |form: &str, name: &str| {
            let form = form.replace("NAME", name).replace('R', pictures);
            format!("(let [{name} {form}] {name})")
        };
        let [a, b, a_as_b] = [named(form, "a"), named(other, "b"), named(other, "a")];
        let swapped = |before: &str, after: &str| {
            let of = |last: &str| format!("(let [t (+ (prev t 0.0) 1.0)] {last})");
            values(&format!("{}\n;; === swap 2\n{}", of(before), of(after)))
        };
        let together = swapped(
            &format!("(for-each [x [1 2]] (if (< x 2) {a} {b}))"),
            &format!("(for-each [x [1 2]] {a_as_b})"),
        );
        let apart = swapped(&format!("[{a} {b}]"), &format!("[{a_as_b} {b}]"));
        let shown = |values: &[Value]| values.iter().map(shown).collect::<Vec<_>>();
        assert_eq!(shown(&together), shown(&apart), "{form}");
    }
}

/// SWAP-64: where a swap gives the start value of a `prev` another size, it reads the raster in its cell in that size
/// from then on: as a `sample` at the middle of each texel does (RASTER-58), with the filter that `:resize :nearest`
/// names (RASTER-71), or as the start value after `:resize :reset` (RASTER-72). The same size in other words is none.
#[test]
fn a_prev_reads_a_raster_in_its_new_size() {
    let picture = "(generate (pixels 3 2) (fn [p] (* p.uv.x (+ p.uv.y 0.3))))";
    let before = format!("(let [s (prev s {picture})] s)");
    let unswapped = values(&before);
    let is_as = |after: &str, expected: &[Value]| {
        let swapped = values(&format!("{before}\n;; === swap 2\n{after}"));
        for k in 0..TICKS {
            let expected = if k < 2 { &unswapped } else { expected };
            assert_eq!(shown(&swapped[k]), shown(&expected[k]), "tick {k}, {after}");
        }
    };
    for size in ["(pixels 5 2)", "(pixels 2 1)", "(pixels 1 4)"] {
        let begin = format!("(generate {size} (fn [p] (float p.px.x)))");
        let sampled = |filter: &str| {
            format!(
                "(let [r {picture}] (generate {size} (fn [p] (sample r p.uv :edge :clamp{filter}))))"
            )
        };
        for (resize, same) in [
            ("", sampled("")),
            (" :resize :nearest", sampled(" :filter :nearest")),
            (" :resize :reset", begin.clone()),
        ] {
            let after = format!("(let [s (prev s {begin}{resize})] s)");
            is_as(&after, &values(&same));
        }
    }
    let same_size = "(let [s (prev s (fill (pixels (+ 1 2) 2) 9.0) :resize :reset)] s)";
    is_as(same_size, &unswapped);
}

/// SWAP-64, NATIVE-18: what waits in a `delay` when a swap gives its raster another size comes out in that size, as a
/// `sample` at the middle of each texel reads it (RASTER-58).
#[test]
fn a_delay_gives_what_waits_in_the_new_size() {
    let program = |body: &str| format!("(let [t (+ (prev t 0.0) 1.0)] {body})");
    let of = |size: &str| {
        format!("(delay (generate {size} (fn [p] (* t p.uv.x (+ p.uv.y 0.3)))) 0.03 :max 0.05)")
    };
    let old = of("(pixels 3 2)");
    let before = program(&old);
    let unswapped = values(&before);
    for size in ["(pixels 5 2)", "(pixels 2 1)", "(pixels 1 4)"] {
        let after = program(&of(size));
        let always = values(&after);
        let sampled = values(&program(&format!(
            "(let [r {old}] (generate {size} (fn [p] (sample r p.uv :edge :clamp))))"
        )));
        // It gives what it was given two ticks ago.
        for at in [2, 3] {
            let swapped = values(&format!("{before}\n;; === swap {at}\n{after}"));
            for k in 0..TICKS {
                let expected = match k {
                    _ if k < at => &unswapped,
                    _ if k < at + 2 => &sampled,
                    _ => &always,
                };
                assert_eq!(
                    shown(&swapped[k]),
                    shown(&expected[k]),
                    "swap {at}, tick {k}, {size}"
                );
            }
        }
    }
}

/// SWAP-60: a value that its content leads into another loop comes to the element with the same key there, whatever the
/// order of the two: it goes on as if it had always been there.
#[test]
fn a_value_finds_its_element_in_another_loop() {
    let fed_back =
        |name: &str, by: &str| format!("{name} (+ (prev {name} (fill (vox 2 1 1) 0.0)) {by})");
    let program = |one: &str, other: &str| {
        format!(
            "(let [t (+ (prev t 0.0) 1.0)
                   a (for-each [x [3 1 2] :key x] {one})
                   b (for-each [x [1 2 3] :key x] {other})]
               [a b])"
        )
    };
    let [one, moved] = ["one", "moved"].map(|name| fed_back(name, "(float x)"));
    let other = fed_back("other", "(* t (float x))");
    let before = program(
        &format!("(let [{one}] one)"),
        &format!("(let [{other}] other)"),
    );
    let after = program(
        "(fill (vox 2 1 1) (float x))",
        &format!("(let [{other} {moved}] (- other (* 2.0 moved)))"),
    );
    let (unswapped, always) = (values(&before), values(&after));
    for at in [1, 3] {
        let swapped = values(&format!("{before}\n;; === swap {at}\n{after}"));
        for k in 0..TICKS {
            let expected = if k < at { &unswapped } else { &always };
            assert_eq!(
                shown(&swapped[k]),
                shown(&expected[k]),
                "swap {at}, tick {k}"
            );
        }
    }
}

/// SWAP-02, SWAP-60: what else has state in the loop that such a value comes to goes on beside it, each element for
/// itself: what a branch does the first time, how often a `pulse-every` has run, the time since the last run of an
/// `every-when`, and how far an `xfade`, a `retain`, a `readback` and a sequence have come.
#[test]
fn what_stands_in_a_loop_goes_on_where_another_value_comes_to_it() {
    let program = |one: &str, other: &str, form: &str| {
        format!(
            "(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0.0) 1.0) n (+ (prev n 0) 1)
      a (for-each [x [3 1 2] :key x] {one})
      b (for-each [x [1 2 3] :key x] (let [factor {form}] (* factor {other})))]
  [a b])"
        )
    };
    let fed_back = |name: &str, by: &str| {
        format!("(let [{name} (+ (prev {name} (fill (vox 2 1 1) 0.0)) {by})] {name})")
    };
    let (one, moved) = (fed_back("one", "(float x)"), fed_back("moved", "(float x)"));
    let other = fed_back("other", "(* t (float x))");
    for form in [
        "(let [c (+ (prev c 0.0) (if (< (mod (+ n x) 5) 3) (if (entered?) t 1.0) 0.5))] c)",
        "(every-when (= 0 (mod (+ n x) 2)) (if (pulse-every 2) t 0.5))",
        "(every-when (= 1 (mod n (+ x 1))) (* (float x) (seconds tick-dt)))",
        "(xfade (if (< (mod (+ n x) 5) 3) (Hell) (Dunkel)) :time 0.1 ((Hell) (float x)) ((Dunkel) 7.0))",
        "(float (count (retain (range (mod (+ n x) 4)) :key (fn [k] k) :for 0.05)))",
        "(readback (sum (generate (vox 2 1 1) (fn [p] (+ t (float x))))) 0.0 :delay 2)",
        "(sequence (repeat (let [c (+ (prev c 0.0) (float x))] (stay c :for (* 0.02 (float x)))) (stay t :for 0.03)))",
    ] {
        let before = program(&one, &other, form);
        let after = program(
            "(fill (vox 2 1 1) (float x))",
            &format!("(- {other} (* 2.0 {moved}))"),
            form,
        );
        let (unswapped, always) = (values(&before), values(&after));
        for at in [3, 4] {
            let swapped = values(&format!("{before}\n;; === swap {at}\n{after}"));
            for k in 0..TICKS {
                let expected = if k < at { &unswapped } else { &always };
                let (is, expected) = (shown(&swapped[k]), shown(&expected[k]));
                assert_eq!(is, expected, "swap {at}, tick {k}, {form}");
            }
        }
    }
}

/// GPU-53, GPU-59, STEP-18: beside other elements a `readback` gives what it gives in one that stands alone: its start
/// value from the tick in which its element comes, and again each time a sequence comes to its step anew.
#[test]
fn a_readback_in_an_element_has_a_start_of_its_own() {
    let loops = |from: &str, body: &str| {
        let text = format!(
            "(let [t (+ (prev t 0) 1)] (for-each [x (filter {from} (fn [x] (or (< x 3) (> t 2)))) :key x] {body}))"
        );
        let ticks = answer_after(&text, 12);
        let Outcome::Values { ticks, .. } = ticks else {
            panic!("{text}: {ticks:?}");
        };
        let values = ticks.into_iter().map(|tick| tick.value);
        let elements = values.map(|value| parts(&value.expect("a value")));
        elements.collect::<Vec<_>>()
    };
    let read = |start: &str| {
        format!("(readback (sum (generate (vox 2 1 1) (fn [p] (float t)))) {start} :delay 2)")
    };
    for body in [
        read("(float (+ t (* 100 x)))"),
        format!(
            "(sequence (repeat (stay t :until (> {} (float (* x 7)))) (stay 0 :for 0.02)))",
            read("0.0")
        ),
    ] {
        let together = loops("[4 1 3 2]", &body);
        let alone = ["[4]", "[1]", "[3]", "[2]"].map(|one| loops(one, &body));
        for (tick, together) in together.iter().enumerate() {
            let alone: Vec<Value> = alone.iter().flat_map(|of| of[tick].clone()).collect();
            assert_eq!(together, &alone, "tick {tick}, {body}");
        }
    }
}

/// STEP-18, GPU-53, GPU-59: a step that begins anew in the tick in which it has ended waits for its `readback` as long
/// as it did the first time, however many ticks that looks back.
#[test]
fn a_readback_in_a_step_begins_anew_with_it() {
    for ticks in 2..6 {
        let read =
            format!("(readback (sum (generate (vox 2 1 1) (fn [p] 0.5))) 0.0 :delay {ticks})");
        let text = format!("(sequence (repeat (wait-for (< 0.5 {read})) (send 1 -> p)))");
        let outcome = answer_after(&text, 4 * ticks + 1);
        let Outcome::Values { ticks: all, .. } = outcome else {
            panic!("{text}: {outcome:?}");
        };
        let sent = (0..all.len()).filter(|&k| !all[k].effects.is_empty());
        let expected = (1..=4).map(|pass| pass * ticks);
        assert!(sent.eq(expected), "{text}: {all:?}");
    }
}
