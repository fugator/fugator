//! Relations between the answers to programs with `fn`, `defop`, recursion and `|>` (AGENTS.md
//! rule 30). What such a program gives is not stated here; the comparison with the model judges
//! that. Each relation asks for values on both sides, so it fails where both stop.

use fugator::{Finding, Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

/// The values of the ticks with the bits of each `Float`.
fn bits(text: &str) -> Vec<String> {
    let outcome = run(&Program::new(text), &Recording::ticks(TICKS));
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    ticks
        .iter()
        .map(|t| match t.value {
            Some(Value::Float(x)) => format!("Float {:08x}", x.to_bits()),
            ref other => format!("{other:?}"),
        })
        .collect()
}

fn same(left: &str, right: &str) {
    assert_eq!(bits(left), bits(right), "{left}\n{right}");
}

/// A name that holds `true` in every other tick.
const TURN: &str = "(let [g (not (prev g false))] g)";

/// Bodies of an `Int` with `x` and `y` from their arguments, without state.
const BODIES: &[&str] = &["(+ x y)", "(- (* x 10) y)", "(if (< x y) x y)", "7"];

/// Arguments that change from tick to tick and ones that do not.
const ARGUMENTS: &[&str] = &["3", "(let [n (+ (prev n 0) 1)] n)", "(prev 4 0)"];

/// FN-01, FN-03, DEFOP-02: a `fn` bound by a `let`, the same `fn` given to a `defop` that calls
/// it, a `defop` with that body and the body with the arguments bound by a `let` agree.
#[test]
fn a_call_of_a_fn_is_its_body_with_the_arguments() {
    for body in BODIES {
        for first in ARGUMENTS {
            for second in ARGUMENTS {
                let written = format!("(let [x {first} y {second}] {body})");
                same(
                    &format!("(let [f (fn [x y] {body})] (f {first} {second}))"),
                    &written,
                );
                same(
                    &format!(
                        "(defop give [(f (Fn [Int Int] Int))] -> Int (f {first} {second})) \
                         (give (fn [x y] {body}))"
                    ),
                    &written,
                );
                same(
                    &format!("(defop f [(x Int) (y Int)] -> Int {body}) (f {first} {second})"),
                    &written,
                );
            }
        }
    }
}

/// FN-03, FN-04: a `fn` reads a name from outside where it stands, also one that changes per tick
/// and also where the call stands under another binding of that name.
#[test]
fn a_fn_reads_a_name_from_outside_where_it_stands() {
    for outside in ARGUMENTS {
        same(
            &format!("(let [k {outside} f (fn [x] (+ x k))] (let [k 100] (f k)))"),
            &format!("(let [k {outside}] (+ 100 k))"),
        );
    }
}

/// FN-02, DEFOP-16: a `prev` on a name of the `defop` in a `fn` is the cell of the `defop`.
#[test]
fn a_prev_in_a_fn_on_a_name_of_the_defop_is_a_cell_of_the_defop() {
    same(
        "(defop f [(x Int)] -> Int (let [g (fn [y] (+ y (prev x 0)))] (g 0))) \
         (f (let [n (+ (prev n 0) 1)] n))",
        "(defop f [(x Int)] -> Int (prev x 0)) (f (let [n (+ (prev n 0) 1)] n))",
    );
}

/// IF-02, RESET-02, EVERY-02: a call of the value of a name in a branch and under the two forms of
/// a cue gives what the body written there gives.
#[test]
fn what_is_around_a_call_of_a_fn_holds_for_its_body() {
    for body in ["(+ 1 2)", "(* k k)"] {
        for around in [
            |c: &str, e: &str| format!("(if {c} {e} 5)"),
            |c: &str, e: &str| format!("(reset-when {c} {e})"),
            |c: &str, e: &str| format!("(every-when {c} {e})"),
        ] {
            let bound = "(let [k (let [n (+ (prev n 0) 1)] n)]";
            same(
                &format!("{bound} (let [f (fn [] {body})] {}))", around(TURN, "(f)")),
                &format!("{bound} {})", around(TURN, body)),
            );
        }
    }
}

/// PURE-26: a pure recursive operator gives what its calls written out give.
#[test]
fn a_recursive_operator_is_its_calls_written_out() {
    let power = "(defop power [(n Int)] -> Int (if (< n 1) 1 (* 3 (power (- n 1))))) ";
    let mut written = String::from("1");
    for n in 0..4 {
        same(&format!("{power}(power {n})"), &written);
        written = format!("(* 3 {written})");
    }
}

/// FN-03, PURE-31: a function lies in the calls around the place where it stands, so one that is
/// given down a recursion may call a recursive operator there as it may where it stands.
#[test]
fn a_function_lies_where_it_stands() {
    let deep = "(defop deep [(n Int)] -> Int (if (< n 1) 0 (+ 1 (deep (- n 1)))))";
    let down =
        "(defop down [(n Int) (f (Fn [Int] Int))] -> Int (if (< n 1) (f 1) (down (- n 1) f)))";
    for n in 0..4 {
        same(
            &format!("{deep} {down} (down {n} (fn [y] (deep y)))"),
            &format!("{deep} (deep 1)"),
        );
        same(
            &format!("{deep} {down} (down {n} deep)"),
            &format!("{deep} (deep 1)"),
        );
    }
}

/// CYCLE-01: functions that call each other without a `prev` between them are a circle wherever a call of one
/// stands, and the engine finds it instead of going round it, also where each calls the next more than once: the
/// findings of the circle alone, each once.
#[test]
fn a_circle_of_functions_is_found_wherever_it_is_called() {
    let found = |text: &str| match run(&Program::new(text), &Recording::ticks(2)) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    };
    let alone = found("(let [u0 (fn [q] (u0 1))] 1)");
    let of_many = |count: usize| {
        let of = |k: usize| {
            let next = (k + 1) % count;
            format!("u{k} (fn [q] (+ (u{next} q) (u{next} 1)))")
        };
        (0..count).map(of).collect::<Vec<_>>().join(" ")
    };
    for functions in ["u0 (fn [q] (u0 1))", &of_many(2), &of_many(40)] {
        for call in [
            "(u0 1)",
            "(for-each [r [1 2]] (u0 r))",
            "(for-each [r [1 2] :key r] (u0 r))",
            "(fold 0 [1 2] (fn [a b] (u0 a)))",
            "(every 2 (u0 1))",
            "(generate (vox 2 1 1) (fn [p] (u0 p.px.x)))",
        ] {
            let text = format!("(let [{functions}] {call})");
            let findings = found(&text);
            for circle in &alone {
                let same = findings.iter().filter(|of| *of == circle);
                assert_eq!(same.count(), 1, "{text}");
            }
        }
    }
}

/// DEFOP-31: a chain is the calls written out, also with state in a stage.
#[test]
fn a_chain_is_its_calls_written_out() {
    same("(|> 1 (+ 2) (* 3))", "(* (+ 1 2) 3)");
    same(
        "(let [n (|> (prev n 0) (+ 1))] n)",
        "(let [n (+ (prev n 0) 1)] n)",
    );
    same(
        "(defop f [(x Int) (y Int)] -> Int (- x y)) (|> (prev 5 0) (f 2) (f 1))",
        "(defop f [(x Int) (y Int)] -> Int (- x y)) (f (f (prev 5 0) 2) 1)",
    );
}

/// PURE-31: only the calls in a circle count for its depth, so an operator that calls itself for the only element
/// of a `for-each` goes as deep as one that calls itself.
#[test]
fn a_for_each_in_a_circle_is_no_call() {
    for depth in 0..25 {
        let of = |call: &str| {
            let text =
                format!("(defop deep [(n Int)] -> Int (if (= n 0) 0 (+ 1 {call}))) (deep {depth})");
            run(&Program::new(&text), &Recording::ticks(2))
        };
        let plain = of("(deep (- n 1))");
        assert_eq!(
            of("(sum (for-each [x [n]] (deep (- x 1))))"),
            plain,
            "{depth}"
        );
    }
}

/// The findings of a program without an error.
fn hints(text: &str) -> Vec<Finding> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { findings, .. } => findings,
        other => panic!("no values for {text}: {other:?}"),
    }
}

/// What a function reads where it stands, as a body of the type `Int`.
const READERS: &[&str] = &[
    "(if (entered?) 1 2)",
    "(if (< tick-dt (seconds 1)) 1 2)",
    "(if (< tick-rate 50.0) 1 2)",
    "(if (< (random 1) 0.5) 1 2)",
    "(* 2 3)",
];

/// Places where the function `f` is called; the `defop`s take one and call it in the same context or in
/// another one.
const PLACES: &[&str] = &[
    "(f)",
    "(if true (f) 0)",
    "(every 2 (f))",
    "(reset-when false (f))",
    "(once f)",
    "(in-a-branch f)",
    "(in-an-every f)",
    "(passes-on f)",
];

const TAKERS: &str = "(defop once [(g (Fn [] Int))] -> Int (g)) \
     (defop in-a-branch [(g (Fn [] Int))] -> Int (if true (g) 0)) \
     (defop in-an-every [(g (Fn [] Int))] -> Int (every 2 (g))) \
     (defop passes-on [(g (Fn [] Int))] -> Int (in-a-branch g))\n";

/// FN-16, FN-17, FN-21, FN-24: whether a call has the hint, depends on what the function reads and on where it
/// is called, and not on the way its name comes there: by a second name, one that a `let` gives beside the
/// call, by a `defop` that gives it back, or as the bare name of a `defop` that reads the same.
#[test]
fn the_hint_of_a_function_does_not_depend_on_its_name() {
    let mut with_a_hint = 0;
    for reader in READERS {
        // Where a `random` stands when a `defop` calls its function or its bare name has it, is an open question
        // (boxes `small-instances` and `call-sites`).
        let is_random = reader.contains("random");
        for place in PLACES {
            if is_random && place.ends_with(" f)") {
                continue;
            }
            let text = |before: &str, value: &str, place: &str| {
                format!("{TAKERS}{before}\n(let [{value}]\n {place})")
            };
            let plain = text("", &format!("f (fn [] {reader})"), place);
            let first = hints(&plain);
            with_a_hint += usize::from(!first.is_empty());
            let mut others = vec![
                text("", &format!("g (fn [] {reader}) f g"), place),
                text(
                    "",
                    &format!("g (fn [] {reader})"),
                    &format!("(let [f g] {place})"),
                ),
                text(
                    "(defop same [(h (Fn [] Int))] -> (Fn [] Int) h)",
                    &format!("g (fn [] {reader}) f (same g)"),
                    place,
                ),
            ];
            if !is_random {
                let before = format!("(defop reads [] -> Int {reader})");
                others.push(text(&before, "f reads", place));
            }
            for other in others {
                assert_eq!(hints(&other), first, "{plain}\n{other}");
            }
        }
    }
    assert!(with_a_hint > 0);
}

/// DEFOP-23, DEFOP-24, DEFOP-33: named arguments go to their names in any order, and a missing one
/// has its default.
#[test]
fn a_named_argument_goes_to_its_name() {
    let f = "(defop f [(x Int) :a (a Int) :b (b Int :default 7)] -> Int (+ x (- (* a 10) b))) ";
    let call = |arguments: &str| format!("{f}(f {arguments})");
    same(&call("1 :a 2 :b 3"), &call("1 :b 3 :a 2"));
    same(&call("1 :a 2"), &call("1 :a 2 :b 7"));
}

/// TYPE-02, LET-07: a loop that hands its vector on as it is gives that vector, and its fields are the same ones. The type of
/// such a value comes from the name that it goes to: the checker finds an end there.
#[test]
fn a_vector_that_a_loop_hands_on_has_its_fields() {
    let vector = "(vec2 q 2.5)";
    let program = |given: &str, field: &str| {
        format!(
            "(let [n (+ (prev n 0.5) 1.0) f (fn [q] (let [w {given}] (- w.{field} (* 3.0 w.y))))]
               (f n))"
        )
    };
    for handed_on in [
        "(fold VECTOR (range 3) (fn [a i] a))",
        "(iterate VECTOR 3 (fn [a i] a))",
        "(let [v (fold VECTOR (range 3) (fn [a i] a))] (iterate v 2 (fn [b i] b)))",
        // Several types stand in the circle, and one name goes there by another.
        "(iterate VECTOR 2 (fn [a i] (let [l a] l)))",
        "(let [v VECTOR u (iterate v 2 (fn [a i] a)) x u.x] (fold u (range 2) (fn [b i] (if (< x 99.0) b v))))",
    ] {
        let handed_on = handed_on.replace("VECTOR", vector);
        same(&program(&handed_on, "x"), &program(vector, "x"));
        let without = |given: &str| {
            let text = program(given, "q");
            match run(&Program::new(&text), &Recording::ticks(TICKS)) {
                Outcome::Error { findings, .. } => findings,
                other => panic!("no finding for {text}: {other:?}"),
            }
        };
        assert_eq!(without(&handed_on), without(vector), "{handed_on}");
    }
}

/// LIB-63, FN-05: the bare name of an operator of the library is the `fn` that calls it, with as many parameters as its
/// place wants, or the use of the name that a `let` binds to it.
#[test]
fn a_name_of_the_library_is_the_fn_that_calls_it() {
    let answer = |text: &str| run(&Program::new(text), &Recording::ticks(TICKS));
    let turn = "(+ (prev t 0) 1)";
    for (name, written, around) in [
        ("+", "(fn [a b] (+ a b))", "(fold 0 [1 t 3] OF)"),
        ("-", "(fn [a] (- a))", "(sort-by [t 5 -1] OF)"),
        ("-", "(fn [a] (- a))", "(let [f OF g f] (g t))"),
        ("+", "(fn [a b c] (+ a b c))", "(let [f OF] (f 1 t 3))"),
        (
            "sin",
            "(fn [x] (sin x))",
            "(let [f OF] (f (/ (float t) 3.0)))",
        ),
        (
            "sin",
            "(fn [x] (sin x))",
            "(sort-by [0.5 (float t) 3.0] OF)",
        ),
        ("max", "(fn [a b] (max a b))", "(fold 0 [t (* t t)] OF)"),
        ("*", "(fn [a b c] (* a b c))", "(drei OF)"),
        ("list", "(fn [a b] (list a b))", "(let [f OF] (f t 1))"),
        // Those that are wrong are so alike: one that does not take so many, and two uses that want different numbers.
        ("*", "(fn [a b] (* a b))", "(sort-by [3 t 2] OF)"),
        ("+", "(fn [a b] (+ a b))", "(let [f OF] (f 1))"),
        ("sin", "(fn [x] (sin x))", "(let [f OF] (f 1.0 2.0))"),
        ("sin", "(fn [x] (sin x))", "(let [f OF] (f \"a\"))"),
    ] {
        let of = |function: &str| {
            format!(
                "(defop drei [(f (Fn [Float Float Float] Float))] -> Float (f 1.0 2.0 3.0))\n\
                 (let [t {turn}] {})",
                around.replace("OF", function)
            )
        };
        let bare = answer(&of(name));
        assert!(
            !matches!(bare, Outcome::Stop { .. }),
            "{}: {bare:?}",
            of(name)
        );
        assert_eq!(bare, answer(&of(written)), "{}", of(name));
    }
}

/// RAND-11: a bare `random` counts among the calls around it as the `fn` in its place does.
#[test]
fn a_bare_random_is_a_call_at_its_place() {
    let of = |function: &str| {
        let first = |k: usize| format!("(float (first! (sort-by [{k} 2 3 4 5 6 7 8] {function})))");
        format!("[(random 1) {} (random 3) {}]", first(1), first(9))
    };
    let bare = bits(&of("random"));
    assert_eq!(bare, bits(&of("(fn [k] (random k))")));
    assert_ne!(bare, bits(&of("(fn [k] 0.5)")));
}

/// LIB-64: what takes its parts as they stand, and what only means something in a form, is no function.
#[test]
fn a_form_has_no_bare_name() {
    let answer = |name: &str| {
        let text = format!("(let [f {name}] 1)");
        run(&Program::new(&text), &Recording::ticks(1))
    };
    let first = answer("if");
    assert!(matches!(first, Outcome::Error { .. }), "{first:?}");
    for name in [
        "match", "for-each", "prev", "let", "fn", "xfade", "to", "is", "and",
    ] {
        assert_eq!(answer(name), first, "{name}");
    }
}
