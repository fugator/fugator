//! What goes on over a swap and what is lost there. What a program gives is not stated here (AGENTS.md rule 30): it
//! is held against the same program without a swap, or with another one.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

/// The values of the ticks, of a list each element; none where the engine stops.
fn values(text: &str) -> Option<Vec<Vec<Value>>> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => {
            let elements = |value: Value| match value {
                Value::List(of) => of.to_vec(),
                of => vec![of],
            };
            let values = ticks.into_iter().map(|of| of.value.expect("a value"));
            Some(values.map(elements).collect())
        }
        Outcome::Stop { .. } => None,
        Outcome::Error { findings } => panic!("{text}: {findings:?}"),
    }
}

/// The same with a count of the ticks around the last expression of a version, and a swap to each version after the
/// first one behind its line.
fn counted(first: &str, swaps: &[(&str, &str)]) -> Option<Vec<Vec<Value>>> {
    let version = |text: &str| {
        let (definitions, last) = text.rsplit_once('\n').unwrap_or(("", text));
        format!("{definitions}\n(let [t (+ (prev t 0) 1)] {last})")
    };
    let mut text = version(first);
    for (swap, next) in swaps {
        text += &format!("\n;; === swap {swap}\n{}", version(next));
    }
    values(&text)
}

/// EVERY-14, REWRITE-02, SWAP-19, SWAP-20: `(every n k)` is an `every-when` that counts with a `(pulse-every n)`. So
/// its count goes on in the form that reads the same, where another one stands before it now, also if one of the two is
/// written out.
#[test]
fn an_every_goes_on_where_it_is_written_out() {
    let (every, when) = ("(every 3 t)", "(every-when (pulse-every 3) t)");
    for [one, other] in [[every, when], [when, every], [every, every]] {
        let before = format!("[{one} 0]");
        let unswapped = counted(&before, &[]).expect("values");
        let swapped = counted(&before, &[("2", &format!("[(every 2 (* 2 t)) {other}]"))]);
        let swapped = swapped.expect("values");
        for k in 2..TICKS {
            assert_eq!(swapped[k][1], unswapped[k][0], "tick {k}: {one}, {other}");
        }
    }
}

/// SWAP-12, SWAP-34: the bit of an `(entered?)` that an operator has in a function is lost to the model with its last call
/// there, though it does not lie anywhere (#940). So the engine stops where no word confirms the swap, and goes on
/// where one does, or where there is no such bit.
#[test]
fn a_bit_in_a_function_is_not_lost_in_silence() {
    let version = |body: &str, last: &str| format!("(defop g [(x Int)] -> Int {body})\n{last}");
    let (called, gone) = ("(let [f (fn [x] (g x))] (f t))", "(* 2 t)");
    for (body, is_told) in [("(if (entered?) 0 x)", false), ("(if (< x 1) 0 x)", true)] {
        let swapped = |swap: &str| counted(&version(body, called), &[(swap, &version(body, gone))]);
        assert_eq!(swapped("2").is_some(), is_told, "{body}");
        let after = counted(gone, &[]).expect("values");
        assert_eq!(swapped("2 confirm").expect("values")[2..], after[2..]);
    }
}

/// EVERY-16, EVERY-20: the body of an `every-when` runs once more after a swap that has changed a method which it calls,
/// also through operators that stand for any type and through a function, and then gives what the new version gives there.
#[test]
fn a_body_runs_again_where_a_method_has_changed() {
    let version = |method: &str, condition: &str, body: &str| {
        format!(
            "(definterface Hell [t] (hell [(x t)] -> Int))
(instance Hell Int (hell [x] {method}))
(instance Hell Float (hell [x] (if (< x 1.0) 1 2)))
(defop mehr [(x t)] -> Int :where [(Hell t)] (+ 1 (hell x)))
(defop weiter [(x t)] -> Int :where [(Hell t)] (mehr x))
(defop mit [(f (Fn [Int] Int)) (n Int)] -> Int (f n))
(every-when {condition} {body})"
        )
    };
    let (once, again) = ("(= t 1)", "(or (= t 1) (= t 3))");
    for body in [
        "(+ (mit mehr t) (mehr (float t)))",
        "(+ (mit weiter t) (weiter (float t)))",
        "(+ (mehr (float t)) (mehr t))",
        "(+ (mit (fn [k] (weiter (float k))) t) (mit (fn [k] (weiter k)) t))",
    ] {
        let after = version("(* 2 x)", once, body);
        let swapped = counted(&version("x", once, body), &[("2", &after)]).expect("values");
        let expected = counted(&version("(* 2 x)", again, body), &[]).expect("values");
        assert_eq!(swapped[2..], expected[2..], "{body}");
        assert_ne!(swapped[1], swapped[2], "{body}");
        // It does not run where nothing has changed, and not for a method that it does not call.
        let same = counted(
            &version("x", once, body),
            &[("2", &version("x", once, body))],
        );
        assert_eq!(same, counted(&version("x", once, body), &[]), "{body}");
    }
    let of_a_float = "(weiter (float t))";
    let swapped = counted(
        &version("x", once, of_a_float),
        &[("2", &version("(* 2 x)", once, of_a_float))],
    );
    assert_eq!(
        swapped,
        counted(&version("x", once, of_a_float), &[]),
        "{of_a_float}"
    );
}

/// SWAP-59, SWAP-64: a raster whose value comes to the CPU loses something with a smaller size, so the swap needs a word
/// that confirms it. Where the cell has not run since a swap that made it smaller, the next one is held against that size:
/// one that makes it even smaller needs a word of its own, and without it the version before goes on.
#[test]
fn a_raster_that_waits_for_its_size_loses_the_rest_of_it() {
    let version = |width: usize| {
        format!(
            "(let [r (every-when (or (< t 3) (> t 6)) (let [q (+ (prev q (fill (pixels {width} 1) 0.0)) 1.0)] q))
      n (+ (prev n 0.0) (readback (sum r) 0.0))]
  n)"
        )
        .replace('\n', " ")
    };
    let [four, three, two, one] = [4, 3, 2, 1].map(version);
    let once = counted(&four, &[("3 confirm", &two)]).expect("values");
    assert_ne!(Some(&once), counted(&four, &[]).as_ref());
    let twice = |swap: &str, next: &str| counted(&four, &[("3 confirm", &two), (swap, next)]);
    assert_eq!(twice("4", &one).expect("values"), once);
    assert_ne!(twice("4 confirm", &one).expect("values"), once);
    // To the size between them nothing more is lost.
    assert_eq!(twice("4", &three), twice("4 confirm", &three));
    assert_ne!(twice("4", &three).expect("values"), once);
}

/// DEVICE-35, DEVICE-37, SWAP-64: the picture of a camera is as large as its `:size` says, whichever picture of this size
/// stands there before the first one. So a swap that changes only that one gives no raster another size.
#[test]
fn another_picture_before_the_first_one_is_as_large() {
    let version = |init: &str| {
        format!(
            "(Camera kamera :size [4 3])\n\
             (let [r (prev r (port kamera image :init {init})) \
                   n (+ (prev n 0.0) (readback (sum (generate (pixels 4 3) (fn [p] (let [c (sample r p.uv)] (+ 1.0 c.g))))) 0.0))] n)"
        )
    };
    let pictures = [
        "(fill (pixels 4 3) (rgb 1.0 0.0 0.0))",
        "(fill (pixels 4 3) (rgb 0.0 0.0 1.0))",
        "(generate (pixels 4 3) (fn [p] (rgb p.uv.x 0.0 0.5)))",
    ]
    .map(version);
    for before in &pictures {
        let unswapped = counted(before, &[]);
        assert!(unswapped.is_some(), "{before}");
        for after in &pictures {
            assert_eq!(counted(before, &[("2", after)]), unswapped, "{after}");
        }
    }
}

/// STATE-12, SWAP-64: what a `removed` gives lay in its cell. Where a swap has given it another size, the engine cannot say
/// yet how large it is then, and stops; where the size stays the same, the swap changes nothing.
#[test]
fn a_picture_that_is_removed_after_a_swap_keeps_its_size() {
    let version = |size: &str| {
        format!(
            "(removed (if (< t 4) [(fill {size} (float t))] [(fill {size} 5.0) (fill {size} 6.0)]) :key (fn [r] (mod t 3)))"
        )
    };
    let before = version("(pixels 2 1)");
    let unswapped = counted(&before, &[]);
    assert!(unswapped.is_some());
    for swap in ["2", "2 confirm"] {
        let swapped = |size: &str| counted(&before, &[(swap, &version(size))]);
        assert_eq!(swapped("(pixels 2 1)"), unswapped);
        assert_eq!(swapped("(pixels 4 1)"), None);
    }
}
