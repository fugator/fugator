//! Relations between programs in which a value lacks and those that `88-failure` compares them with: what `catch` and `try`
//! stand for, a call without its argument and a branch that does not run, a hole and a `raise`, and a program beside its
//! own next version (AGENTS.md rule 30). What a program gives is not stated here; the comparison with the model judges that.

use fugator::{Finding, Outcome, Program, Recording, Size, Tick, Value, run};

const TICKS: usize = 9;

fn answer(text: &str) -> Outcome {
    let program = Program {
        size: Size::Of(2, 2),
        ..Program::new(text)
    };
    run(&program, &Recording::ticks(TICKS))
}

/// Each tick of a program without an error.
fn ticks(text: &str) -> Vec<Tick> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// What each tick of it gives.
fn values(text: &str) -> Vec<Option<Value>> {
    ticks(text).into_iter().map(|tick| tick.value).collect()
}

fn findings(text: &str) -> Vec<Finding> {
    match answer(text) {
        Outcome::Error { findings } | Outcome::Values { findings, .. } => findings,
        other => panic!("{text}: {other:?}"),
    }
}

fn is_computed(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Values { .. })
}

/// The two say the same: the same findings, values and effects, and the same reasons where a value lacks.
fn same(left: &str, right: &str) {
    let outcome = answer(left);
    assert!(is_computed(&outcome), "{left}: {outcome:?}");
    assert_eq!(outcome, answer(right), "{left}\n{right}");
}

/// Definitions that every program begins with. An operator with state stands once in an expression.
const DEFOPS: &str = "(defop up [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defop rise [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defop over [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defop anew [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defop again [(x Int)] -> Int (let [n (+ (prev n 0) x)] n))
(defop twice [(x Int)] -> Int (* 2 x))
(defop odd [(x Int)] -> Int (if (= (mod x 2) 1) x (raise \"even\")))
(defop call [(f (Fn [Int] Int)) (x Int)] -> Int (f x))
(defop deep [(n Int)] -> Int (if (< n 1) 0 (+ 1 (deep (- n 1)))))
";

/// Whether something lacks, over the tick `t`.
const CONDITIONS: [&str; 5] = [
    "(< t 4)",
    "(> t 4)",
    "(= (mod t 3) 0)",
    "(= (mod t 2) 1)",
    "(< (mod t 5) 3)",
];

/// Values over `t` that lack in some ticks, or in all.
const LACKING: [&str; 10] = [
    "(+ 1 _)",
    "(+ 1 (raise \"x\"))",
    "(if (= (mod t 3) 0) _ t)",
    "(if (< t 4) (raise \"early\") t)",
    "(first! (range (mod t 2)))",
    "(at! [5 6 7 8] t)",
    "(odd t)",
    "(call (fn [x] (at! [1 2 3] (mod x 4))) t)",
    "(last! (range (mod t 3)))",
    "(+ (odd t) (let [k (+ (prev k 0) (odd (+ t 1)))] k))",
];

/// Values over `t` that are always there.
const THERE: [&str; 4] = [
    "7",
    "(+ t 100)",
    "(up t)",
    "(if (= (mod t 2) 0) (rise 1) (prev t 0))",
];

/// Where one of them stands: `HERE` is its place.
const PLACES: [&str; 8] = [
    "(let [t (+ (prev t 0) 1)] HERE)",
    "(let [t (+ (prev t 0) 1) x HERE] (+ x (prev x 1)))",
    "(let [t (+ (prev t 0) 1)] (over HERE))",
    "(let [t (+ (prev t 0) 1)] (reset-when (= (mod t 5) 0) HERE))",
    "(let [t (+ (prev t 0) 1)] (if (< (mod t 4) 2) HERE 1))",
    "(let [t (+ (prev t 0) 1)] (let [x HERE] (do (when (= (mod t 3) 1) (send x -> out)) x)))",
    "(let [u (+ (prev u 0) 1)] (for-each [t [u 4 (mod u 3)]] HERE))",
    "(let [t (+ (prev t 0) 1)] (every-when (= (mod t 4) 2) HERE))",
];

fn at(place: &str, form: &str) -> String {
    format!("{DEFOPS}{}", place.replace("HERE", form))
}

/// FAIL-22: a `try` with `:else` is the `match` over its `catch`.
#[test]
fn a_try_is_a_match_over_a_catch() {
    for place in PLACES {
        for e in LACKING.iter().chain(&THERE) {
            for y in THERE {
                let y = y.replace("(up ", "(anew ").replace("(rise ", "(again ");
                let written = format!("(match (catch {e}) ((Ok v) v) ((Err _) {y}))");
                same(
                    &at(place, &format!("(try {e} :else {y})")),
                    &at(place, &written),
                );
            }
        }
    }
}

/// FAIL-23: a `try` with `:hold` is that `match` with a cell of its own.
#[test]
fn a_try_holds_what_a_cell_holds() {
    for place in PLACES {
        for e in LACKING.iter().chain(&THERE) {
            for start in ["7", "(twice 21)"] {
                let held = format!("((Ok v) v) ((Err _) (prev held {start}))");
                let written = format!("(let [held (match (catch {e}) {held})] held)");
                let short = at(place, &format!("(try {e} :hold {start})"));
                assert_eq!(values(&short), values(&at(place, &written)), "{short}");
            }
        }
    }
}

/// HOLE-01, FAIL-14: a hole and a `raise` have no value alike; only what a `catch` says tells them apart.
#[test]
fn a_hole_lacks_as_a_raise_does() {
    for place in PLACES {
        for e in LACKING.iter().filter(|e| e.contains('_')) {
            for around in [
                "HERE",
                "(twice HERE)",
                "(try HERE :else (up 1))",
                "(+ (up t) HERE)",
            ] {
                let [hole, raised] = [e, &*e.replace('_', "(raise \"x\")")]
                    .map(|e| ticks(&at(place, &around.replace("HERE", e))));
                let shown = |ticks: Vec<Tick>| -> Vec<_> {
                    ticks.into_iter().map(|of| (of.value, of.effects)).collect()
                };
                assert_eq!(shown(hole), shown(raised), "{place} {around} {e}");
            }
        }
    }
}

/// FAIL-03, FAIL-04: an operator that lacks an argument pauses as in a branch that does not run, and so does what fails in
/// its body.
#[test]
fn a_call_without_its_argument_pauses() {
    for place in &PLACES[..5] {
        for lacks in CONDITIONS {
            let paused = at(place, &format!("(if {lacks} -1 (up t))"));
            for call in [
                "(up (if LACKS (raise \"x\") t))",
                "(up (+ t (if LACKS _ 0)))",
            ] {
                let call = format!("(try {} :else -1)", call.replace("LACKS", lacks));
                assert_eq!(values(&at(place, &call)), values(&paused), "{place} {call}");
            }
        }
    }
}

/// FAIL-07, FAIL-12: a cell whose new value lacks keeps the one it has, and without one a `prev` gives its start value.
#[test]
fn a_cell_keeps_what_it_has() {
    for lacks in CONDITIONS {
        for value in ["t", "(+ (prev x 3) t)"] {
            let program = |instead: &str| {
                let x = format!("(if {lacks} {instead} {value})");
                at("(let [t (+ (prev t 0) 1) x HERE] (prev x 3))", &x)
            };
            let kept = values(&program("(prev x 3)"));
            assert_eq!(values(&program("(raise \"x\")")), kept, "{lacks} {value}");
            assert_eq!(values(&program("_")), kept, "{lacks} {value}");
        }
    }
}

/// FAIL-06: a form without its condition runs nothing in it.
#[test]
fn a_form_without_its_condition_does_nothing() {
    for lacks in CONDITIONS {
        for (form, instead) in [
            ("(if C (up 1) (rise 10))", "0"),
            (
                "(match (if C (Some t) (None)) ((Some x) (up x)) ((None) (rise 10)))",
                "0",
            ),
            ("(reset-when C (up 1))", "0"),
        ] {
            let condition = "(if (= (mod t 2) 0) true false)";
            let lacking = form.replace('C', &format!("(if {lacks} (raise \"x\") {condition})"));
            let there = form.replace('C', condition);
            let caught = at(PLACES[0], &format!("(try {lacking} :else {instead})"));
            let paused = at(PLACES[0], &format!("(if {lacks} {instead} {there})"));
            assert_eq!(values(&caught), values(&paused), "{caught}");
        }
    }
}

/// FAIL-08: a `send` without its value sends nothing.
#[test]
fn a_send_without_its_value_sends_nothing() {
    for lacks in CONDITIONS {
        let sent = |form: String| -> Vec<_> {
            let program = at(PLACES[0], &format!("(do {form} t)"));
            ticks(&program).into_iter().map(|of| of.effects).collect()
        };
        let quiet = sent(format!("(when (not {lacks}) (send t -> out))"));
        assert_eq!(
            sent(format!("(send (if {lacks} _ t) -> out)")),
            quiet,
            "{lacks}"
        );
        let asked = format!("(when (if {lacks} (raise \"x\") true) (send t -> out))");
        assert_eq!(sent(asked), quiet, "{lacks}");
    }
}

/// FAIL-14, FAIL-17: what a `raise` passes on is the error that it got.
#[test]
fn a_raise_passes_an_error_on() {
    let said = "((Ok v) v) ((Err e) (if e.unfinished -1 (if (= e.text \"x\") -2 (if (= e.text \"even\") -3 -4))))";
    for place in &PLACES[..5] {
        for e in LACKING {
            let on = format!("(match (catch {e}) ((Ok v) v) ((Err f) (raise f)))");
            let [once, twice] = [e, &on].map(|e| {
                let said = format!("(match (catch {e}) {said})");
                values(&at(place, &said))
            });
            assert_eq!(once, twice, "{place} {e}");
        }
    }
}

/// FAIL-18: how an error of the language itself is called.
#[test]
fn a_limit_has_its_name() {
    let mesh = "(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])";
    let blend =
        format!("(let [k (fn [k] k)] (draw {mesh} :blend (k :mix) :fragment (fn [f i] 1.0)))");
    let sizes =
        "(+ (generate (pixels t 1) (fn [p] 1.0)) (generate (pixels (twice t) 1) (fn [p] 1.0)))";
    for (e, name) in [
        ("_", "_"),
        ("(first! (range 0))", "first!"),
        ("(deep 3000)", "depth"),
        (sizes, "size"),
        (&blend, "blend"),
    ] {
        let said = |e: &str| format!("(match (catch {e}) ((Ok _) \"\") ((Err e) e.text))");
        let [there, raised] =
            [e, &format!("(+ 1 (raise \"{name}\"))")].map(|e| values(&at(PLACES[0], &said(e))));
        assert_eq!(there, raised, "{e}");
    }
}

/// FAIL-30 to FAIL-33: what the library does over a `Result` or an `Option` a `match` does as well, and the names with a
/// `!` fail where the others give `(None)`.
#[test]
fn the_library_reads_a_result_as_a_match_does() {
    let list = "(for-each [x (range (mod t 5))] (+ x t))";
    // Over a list of which a hole hides the type, the model has not decided yet (box `signatures`).
    let is_told = |e: &&str| !e.contains("prev") && *e != "(+ 1 _)";
    for e in LACKING.into_iter().filter(is_told) {
        let of_each = e
            .replace(" t)", " x)")
            .replace("- t", "- x")
            .replace("mod t", "mod x");
        for (short, long) in [
            (
                format!("(or-else (catch {e}) (up 1))"),
                format!("(let [y (up 1)] (match (catch {e}) ((Ok v) v) ((Err _) y)))"),
            ),
            (
                format!(
                    "(try (match (and-then (catch {e}) (fn [v] (catch (odd v)))) ((Ok v) v) ((Err f) (raise f))) :else -1)"
                ),
                format!("(try (odd {e}) :else -1)"),
            ),
            (
                format!("(sum (oks (for-each [x {list}] (catch {of_each}))))"),
                format!("(sum (for-each [x {list}] (try {of_each} :else 0)))"),
            ),
        ] {
            let [short, long] = [short, long].map(|form| at(PLACES[0], &form));
            assert_eq!(values(&short), values(&long), "{short}");
        }
    }
    for of in ["first", "last"] {
        let failing = at(PLACES[0], &format!("(try ({of}! {list}) :else -1)"));
        let option = at(PLACES[0], &format!("(or-else ({of} {list}) -1)"));
        assert_eq!(values(&failing), values(&option), "{of}");
    }
}

/// STEP-57, FAIL-31, FAIL-32: what waits for a hole until its time is up has an answer that holds nothing, whether a
/// `match` or the library says that it is an `Option`.
#[test]
fn a_wait_for_a_hole_ends_without_a_value() {
    let after = |form: &str| {
        format!("(sequence (let [e (wait-for _ :timeout 0.02)] {form}) (send 7 -> out))")
    };
    let long = after("(send (match e ((Some x) x) ((None) 3)) -> out)");
    for short in [
        "(send (or-else e 3) -> out)",
        "(send (or-else (and-then e (fn [x] (Some (+ x 1)))) 3) -> out)",
        "(for-each [i (range 1)] (send (or-else e 3) -> out))",
    ] {
        let short = after(short);
        let effects = |text: &str| -> Vec<_> {
            let ticks = ticks(text).into_iter();
            ticks.map(|tick| tick.effects).collect()
        };
        assert_eq!(effects(&short), effects(&long), "{short}");
    }
}

/// HOLE-04: a `prev` over a hole gives its start value in every tick.
#[test]
fn a_prev_over_a_hole_is_its_start_value() {
    for place in PLACES {
        for start in ["t", "7", "(twice t)"] {
            let over = at(place, &format!("(prev _ {start})"));
            assert_eq!(values(&over), values(&at(place, start)), "{over}");
        }
    }
}

/// FAIL-37, FIND-17: a hint is given in a branch `_`, which is a pattern and no hole, as in one that names its case.
#[test]
fn a_branch_for_the_rest_hides_no_hint() {
    let lacking = "(let [n (+ (prev n 0) (raise \"x\"))] n)";
    for program in [
        "(defenum Z (A) (B)) (match (states (A) (HEAD (to (raise \"x\") :when true))) ((A) 1) ((B) 2))",
        "(defenum Z (A) (B)) (match (states (A) (HEAD (to (B) :when (raise \"x\")))) ((A) 1) ((B) 2))",
        &format!("(defenum Z (A)) (match (A) (HEAD {lacking}))"),
        &format!("(defenum Z (A)) (let [x (match (A) (HEAD {lacking}))] (prev x 0))"),
    ] {
        let [named, rest] = ["(A)", "_"].map(|head| findings(&program.replace("HEAD", head)));
        assert!(!named.is_empty(), "{program}");
        assert_eq!(named, rest, "{program}");
    }
}

/// GPU-54, FAIL-37: a `readback` over a name keeps what the name stands for, as a `prev` does, and so where that name is
/// bound; over an expression it has a cell of its own where it stands.
#[test]
fn a_readback_over_a_name_keeps_what_a_prev_does() {
    for form in [
        "(reset-when (= t (raise \"x\")) (LOOK 0))",
        "(if (= t (raise \"x\")) (LOOK 0) 1)",
        "(every-when (raise \"x\") (LOOK 0))",
        "(match (if (= t 2) (Some 1) (raise \"x\")) ((Some n) (LOOK n)) ((None) 0))",
    ] {
        let program = |look: &str| {
            let form = form.replace("LOOK", look);
            let sum = "(sum (generate (vox 2 1 1) (fn [p] t)))";
            findings(&format!(
                "(let [t (+ (prev t 0) 1) u (+ t 1) s {sum}] {form})"
            ))
        };
        assert!(!program("readback (+ s 0)").is_empty(), "{form}");
        assert_eq!(program("readback s"), program("prev u"), "{form}");
    }
}

/// HOLE-01: a hole that nothing needs changes nothing around it.
#[test]
fn a_hole_beside_a_program_changes_nothing() {
    for program in [
        "(up t)",
        "(every 3 (up t))",
        "(sequence (send 1 -> out) (wait 0.05) (let [e (wait-for (= t 5) :timeout 0.1)] (send 2 -> out)))",
        "(let [p (for-each [x (prev p (pool Int :capacity 3))] (+ x t)) q (append p [t])] (sum q))",
        "(for-each [x [t (+ t 1)] :key x] (up x))",
        "(smooth (float t) 0.1)",
    ] {
        let alone = ticks(&at(PLACES[0], program));
        for hole in ["_", "(up _)", "(first! (range 0))", "[_ (up t)]"] {
            let beside = at(PLACES[0], &format!("(let [beside {hole}] {program})"));
            assert_eq!(ticks(&beside), alone, "{beside}");
        }
    }
}

/// SWAP-02: a swap to the same text changes nothing, whatever lacks before it and behind it.
#[test]
fn a_swap_to_the_same_program_changes_nothing() {
    let caught = LACKING.map(|e| format!("(try {e} :hold (twice 1))"));
    let every = ["(every 3 _)", "(every 3 (if (= t 1) (None) (Some _)))"].map(String::from);
    let waiting = "(every-when (if (< t 5) _ (= (mod t 3) 0)) t)".to_string();
    let lacking = LACKING.map(String::from).into_iter();
    for form in lacking.chain(caught).chain(every).chain([waiting]) {
        // What an `every` gives are events, with which no other place computes.
        let places = if form.starts_with("(every ") { 1 } else { 6 };
        for place in &PLACES[..places] {
            let text = at(place, &form);
            let stays = answer(&text);
            assert!(is_computed(&stays), "{text}: {stays:?}");
            for tick in [2, 5] {
                let swapped = format!("{text}\n;; === swap {tick}\n{text}");
                let Outcome::Values { ticks: after, .. } = answer(&swapped) else {
                    panic!("{swapped}: {:?}", answer(&swapped));
                };
                assert_eq!(after, ticks(&text), "{swapped}");
            }
        }
    }
}

/// SWAP-02, HOLE-01: a swap that fills a hole goes on with all that the program holds beside it.
#[test]
fn a_swap_that_fills_a_hole_keeps_the_rest() {
    let program = |x: &str| at(PLACES[0], &format!("(let [n (up t) x {x}] n)"));
    let alone = values(&program("t"));
    for hole in LACKING {
        for filled in ["t", "(twice t)", "_"] {
            for tick in [2, 5] {
                let (old, new) = (program(hole), program(filled));
                let text = format!("{old}\n;; === swap {tick} confirm\n{new}");
                assert_eq!(values(&text), alone, "{text}");
            }
        }
    }
}

/// FAIL-25, FIND-09: however else a `catch` or a `try` is written, it is wrong in the same way, and what is wrong in it is
/// found all the same.
#[test]
fn a_try_is_written_in_two_ways() {
    let first = findings("(catch)");
    for wrong in [
        "(catch 1 2)",
        "(try)",
        "(try 1)",
        "(try 1 2)",
        "(try 1 :else)",
        "(try 1 :hold)",
        "(try 1 2 :else 3)",
        "(try 1 :otherwise 2)",
        "(try 1 :else 2 :hold 3)",
        "(try 1 :else 2 3)",
    ] {
        assert_eq!(findings(wrong), first, "{wrong}");
        let inside = findings(&wrong.replace(" 1", " (not 1)"));
        assert!(first.iter().all(|of| inside.contains(of)), "{wrong}");
        assert_eq!(inside.len() > first.len(), wrong.contains(" 1"), "{wrong}");
    }
}

/// FAIL-34, FAIL-37: what can fail in an operator, or in a function that it gets, can fail at the call.
#[test]
fn a_call_fails_as_its_body_does() {
    let holds = |e: &str| findings(&at("(let [t (+ (prev t 0) 1) n (+ (prev n 0) HERE)] n)", e));
    let (fails, stays) = (holds("(raise \"x\")"), holds("t"));
    assert_ne!(fails, stays);
    for (e, can_fail) in [
        ("(odd t)", true),
        ("(call (fn [x] (first! [x])) t)", true),
        ("(twice (odd t))", true),
        ("(up t)", false),
        ("(call (fn [x] (twice x)) t)", false),
        ("(try (odd t) :else 0)", false),
        ("(or-else (catch (odd t)) 0)", false),
    ] {
        assert_eq!(
            holds(e),
            if can_fail { &fails } else { &stays }.clone(),
            "{e}"
        );
    }
}

/// DEFOP-36, FAIL-02, RASTER-30: a parameter `_` needs its argument no more where it lacks than where it does not, but a
/// raster there says which size the call has.
#[test]
fn a_parameter_that_nobody_reads_needs_nothing() {
    let around = |a: &str, b: &str| {
        format!(
            "(defop second [(_ Float) (b Float)] -> Float (* 2.0 b)) \
             (let [t (+ (prev t 0) 1) r (generate (vox 20 20 1) (fn [p] p.uvw.x))] (second {a} {b}))"
        )
    };
    for b in ["(float t)", "r"] {
        let without = values(&around("1.0", b));
        assert!(without.iter().all(Option::is_some), "{b}");
        for a in [
            "_",
            "(raise \"x\")",
            "(+ 1.0 (first! (list Float)))",
            "(if (= t 2) (raise \"x\") 1.0)",
        ] {
            assert_eq!(values(&around(a, b)), without, "{a} {b}");
        }
        let lacks = values(&around("(generate (vox 20 20 1) (fn [p] _))", b));
        assert!(lacks.iter().all(Option::is_none), "{b}");
    }
}

/// TYPE-35, TYPE-39: a number whose type a hole leaves open computes like any other, and where nobody asks what comes of two
/// that are mixed, nothing depends on it. One branch of an `xfade` alone gives what it says (FADE-17).
#[test]
fn a_number_beside_a_hole_computes_until_two_are_mixed() {
    for (left, right) in [
        ("(+ _ (mix 2 3 0.5))", "(+ _ 2)"),
        ("(* 2 (- (lerp 2 3 0.5) 1) _)", "(* 2 _)"),
        ("(lerp 2 _ 0.5)", "(+ 2 _)"),
        ("(let [x (lerp 0 _ 0.5)] 7)", "7"),
        ("(defenum D (P) (C)) (xfade (P) ((P) 1) ((C) _))", "1"),
        ("(let [n (if true 3 _)] (smooth n 0.5))", "3"),
    ] {
        assert_eq!(values(left), values(right), "{left}\n{right}");
    }
}

/// HOLE-01: beside a hole that leaves open which instance a method takes, its bare name has no value either.
#[test]
fn the_name_of_a_method_lacks_what_its_call_does() {
    let around = |n: &str, of: &str| {
        format!(
            "(definterface Join [t] (join [(a t) (b t)] -> t)) (instance Join Int (join [a b] (+ a b))) \
             (let [n (if false {n} 1)] {of})"
        )
    };
    for of in [
        "(join n n)",
        "(fold 0 [n] join)",
        "(fold 0 (filter [n] (fn [x] false)) join)",
    ] {
        assert!(values(&around("2", of)).iter().all(Option::is_some), "{of}");
        assert!(values(&around("_", of)).iter().all(Option::is_none), "{of}");
    }
}

/// FAIL-38: where nothing can fail there is nothing to catch, however that is written; a hole and a recursion are something.
#[test]
fn a_try_needs_something_that_can_fail() {
    let caught = |e: &str| findings(&at(PLACES[0], &format!("(try {e} :else 0)")));
    let nothing = caught("7");
    for e in ["t", "(twice t)", "(up t)", "(or-else (first [t]) 1)"] {
        assert_eq!(caught(e), nothing, "{e}");
    }
    let something = caught("(raise \"x\")");
    assert_ne!(something, nothing);
    for e in [
        "_",
        "(odd t)",
        "(deep t)",
        "(at! [1] t)",
        "(try (odd t) :else 1)",
        "(let [x (odd t)] x)",
    ] {
        assert_eq!(caught(e), something, "{e}");
    }
}

/// RASTER-33, RASTER-83: what a texel or an aggregate gives lies on the GPU, also where a hole leaves the type of the texels
/// open, and it stays there in whatever holds it.
#[test]
fn a_hole_beside_a_raster_leaves_its_values_on_the_gpu() {
    let raster = "(generate (rel 1.0) (fn [p] 1))";
    let forms = [
        "(sum r)",
        "(texel r (ivec2 0 0))",
        "[(sum r) (texel r (ivec2 1 0))]",
        "(Some (sum r))",
        "(let [s (sum r)] (prev s s))",
        "(first! [(sum r)])",
        "(send (sum r) -> out)",
    ];
    for form in forms {
        let over = |raster: &str| at(PLACES[0], &format!("(let [r {raster}] {form})"));
        let alone = ticks(&over(raster));
        for open in ["(if true R _)", "(try R :else _)", "(try R :hold _)"] {
            let beside = over(&open.replace('R', raster));
            assert_eq!(ticks(&beside), alone, "{beside}");
        }
    }
}

/// PREV-13: no cell holds events, and `:hold` has one (FAIL-23). Where only what was tried says that they are events, the
/// checker does not see it, as behind `:else`.
#[test]
fn a_try_holds_no_events() {
    let send = "(defisland beat :tick 60 :out [(e (Events Int))] (send 1 -> e))\n";
    let held = |form: &str| answer(&format!("{send}(let [es {form}] (count (prev es _)))"));
    for form in [
        "(try (port beat e) :hold (port beat e))",
        "(try (port beat e) :else (port beat e))",
        "(try _ :hold (port beat e))",
        "(try _ :else (port beat e))",
    ] {
        let Outcome::Error { findings } = held(form) else {
            panic!("{form}")
        };
        assert!(
            findings.iter().any(|of| of.code == "E-ZUSTAND-01"),
            "{form}: {findings:?}"
        );
    }
    let otherwise = held("(try (port beat e) :else _)");
    assert!(matches!(otherwise, Outcome::Stop { .. }), "{otherwise:?}");
    assert_eq!(held("(try (port beat e) :hold _)"), otherwise);
}

/// GPU-20, RASTER-24: a raster lacks as a whole, whether a delegate, a slot or an operator over its texels lacks a value. What
/// stands in a function that they get as a value stops the engine at most.
#[test]
fn a_raster_lacks_as_a_whole() {
    let mesh = "(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])";
    let forms = [
        "(generate (rel 1.0) (fn [p] (F p.uv.x)))".to_string(),
        format!("(draw {mesh} :blend :replace :fragment (fn [f i] (F 0.5)))"),
        "(let [r (generate (rel 1.0) (fn [p] p.uv.x))] (+ 1.0 (generate (rel 1.0) (fn [p] (F (texel r p.px))))))"
            .to_string(),
    ];
    let other = "(generate (rel 1.0) (fn [p] 0.25))";
    for form in forms {
        let direct = form.replace("(F ", "(+ _ ");
        let caught = at(PLACES[0], &format!("(try {direct} :else {other})"));
        assert_eq!(values(&caught), values(&at(PLACES[0], other)), "{caught}");
        let defop = format!("(defop drawn [(g (Fn [Float] Float))] -> (Texture Float) {form})");
        for body in ["(+ x _)", "(if (< x 0.0) x _)", "(if (< x 9.0) x _)"] {
            let given = format!("{} (drawn (fn [x] {body}))", defop.replace("(F ", "(g "));
            match answer(&given) {
                Outcome::Values { .. } => {
                    let named = form.replace("(F ", "(g ");
                    let named = format!("(let [g (fn [x] {body})] {named})");
                    assert_eq!(values(&given), values(&named), "{given}");
                }
                Outcome::Stop { reason, .. } => assert_eq!(reason, "fault of the model", "{given}"),
                Outcome::Error { findings } => panic!("{given}: {findings:?}"),
            }
        }
    }
}

/// DEFOP-33, FAIL-43: whether what a lamp falls back to can fail hangs on what its calls compute: a default that a call leaves
/// out counts as if it stood there, and one in whose place the call gives something does not.
#[test]
fn a_lamp_falls_back_to_what_its_calls_compute() {
    let mut some = 0;
    for default in [
        "(first! [])",
        "(kreis 3)",
        "(try (first! []) :else 0.0)",
        "(try (kreis 3) :else 0.0)",
        "0.5",
    ] {
        let found = |value: &str| {
            findings(&format!(
                "(defop kreis [(n Int)] -> Float (if (< n 1) 1.0 (kreis (- n 1)))) \
                 (defop f [(x Float) :k (k Float :default {default})] -> Float (* x k)) \
                 (defop g [(x Float)] -> Float (f x))\n\
                 (DmxOut buehne :universe 1 :in [(nebel Float :at 40\n\
                 :fallback [:hold 2.0 (value {value})])])"
            ))
        };
        let written = found(default);
        some += written.len();
        for call in ["(f 1.0)", "(g 1.0)", "(+ (f 1.0) (f 1.0 :k 0.5))"] {
            assert_eq!(found(call), written, "{call} with {default}");
        }
        let given = "(f 1.0 :k 0.5)";
        assert_eq!(found(given), found("0.5"), "{given} with {default}");
        assert_eq!(found(&format!("(f 1.0 :k {default})")), written);
    }
    assert!(some > 0);
}
