//! Relations between the answers to programs with `defop` (AGENTS.md rule 30). What such a program
//! gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

/// The values of the ticks with the bits of each `Float`; none where there are no values.
fn bits(text: &str) -> Option<Vec<String>> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => Some(
            ticks
                .iter()
                .map(|t| match t.value {
                    Some(Value::Float(x)) => format!("Float {:08x}", x.to_bits()),
                    ref other => format!("{other:?}"),
                })
                .collect(),
        ),
        _ => None,
    }
}

/// Bodies of one result, `Int`, with and without state of their own.
const BODIES: &[&str] = &[
    "7",
    "(+ 1 2)",
    "(prev 1 0)",
    "(let [n (+ (prev n 0) 1)] n)",
    "(let [n (+ (prev n 100) 3)] (* n n))",
    "(let [g (not (prev g false))] (if g (let [n (+ (prev n 0) 1)] n) 9))",
    "(let [g (not (prev g false))] (reset-when g (let [n (+ (prev n 0) 1)] n)))",
    "(let [g (not (prev g false))] (every-when g (let [n (+ (prev n 0) 1)] n)))",
    "(if (entered?) 1 2)",
];

/// Conditions of the caller.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(let [g (not (prev g false))] g)",
    "(let [n (+ (prev n 0) 1)] (= (mod n 3) 0))",
];

fn defined(body: &str) -> String {
    format!("(defop f [] -> Int {body}) ")
}

/// DEFOP-02, DEFOP-03, DEFOP-19: a call gives what the body gives where the call stands, and two
/// calls have cells of their own, as the body written twice has.
#[test]
fn a_call_is_its_body_with_cells_of_its_own() {
    for body in BODIES {
        let alone = bits(body).expect("values");
        let defop = defined(body);
        assert_eq!(bits(&format!("{defop}(f)")), Some(alone), "{body}");
        let twice = bits(&format!("(+ {body} {body})")).expect("values");
        assert_eq!(bits(&format!("{defop}(+ (f) (f))")), Some(twice), "{body}");
    }
}

/// DEFOP-03: a `defop` that calls a `defop` has cells of its own for each of its calls.
#[test]
fn cells_are_found_by_the_way_of_calls() {
    for body in BODIES {
        let twice = bits(&format!("(+ {body} {body})")).expect("values");
        let inner = defined(body);
        let program = format!("{inner}(defop g [] -> Int (f)) (+ (g) (g))");
        assert_eq!(bits(&program), Some(twice), "{body}");
    }
}

/// IF-02, PREV-03, RESET-02, EVERY-02, DEFOP-17: a call in a branch, under `reset-when` and under
/// `every-when` gives what the body written there gives.
#[test]
fn what_is_around_a_call_reaches_into_the_body() {
    for condition in CONDITIONS {
        for body in BODIES {
            let defop = defined(body);
            for around in [
                |c: &str, e: &str| format!("(if {c} {e} 5)"),
                |c: &str, e: &str| format!("(if {c} 5 {e})"),
                |c: &str, e: &str| format!("(reset-when {c} {e})"),
                |c: &str, e: &str| format!("(every-when {c} {e})"),
            ] {
                let written = bits(&around(condition, body)).expect("values");
                let called = format!("{defop}{}", around(condition, "(f)"));
                assert_eq!(bits(&called), Some(written), "{called}");
            }
        }
    }
}

/// DEFOP-02, DEFOP-03: the parameters have the values of the arguments, in their order.
#[test]
fn a_parameter_has_the_value_of_its_argument() {
    const ARGUMENTS: &[&str] = &["7", "(+ 1 2)", "(let [n (+ (prev n 0) 1)] n)", "(prev 4 0)"];
    for first in ARGUMENTS {
        for second in ARGUMENTS {
            let written = bits(&format!("(let [x {first} y {second}] (- (* x 10) y))"));
            let called =
                format!("(defop f [(x Int) (y Int)] -> Int (- (* x 10) y)) (f {first} {second})");
            assert!(written.is_some());
            assert_eq!(bits(&called), written, "{called}");
        }
    }
}

/// DEFOP-12, READ-09: a letter beyond ASCII that is a capital or a small one counts like one of
/// ASCII, at the head of a definition and of a call.
#[test]
fn a_letter_beyond_ascii_counts_like_one_of_ascii() {
    let of = |name: &str| {
        let program = format!("(defop {name} [(x Int)] -> Int (+ x (prev x 0)))\n({name} 1)");
        run(&Program::new(&program), &Recording::ticks(TICKS))
    };
    for small in ["über", "é", "жук"] {
        assert_eq!(of(small), of("over"), "{small}");
    }
    for capital in ["Über", "É", "Жук"] {
        assert_eq!(of(capital), of("Over"), "{capital}");
    }
}

/// READ-26: what Unicode leads neither as a small letter nor as a capital is none of both, though it calls some of these
/// small. A definition may not begin with it, as it may not with a capital.
#[test]
fn what_only_looks_like_a_letter_is_neither_small_nor_a_capital() {
    let of = |name: &str| {
        let program = format!("(defop {name} [(n Int)] -> Int n)\n1");
        run(&Program::new(&program), &Recording::ticks(TICKS))
    };
    for small in ["ß", "µ", "ς", "𝐚"] {
        assert_eq!(of(&format!("{small}x")), of("nx"), "{small}");
    }
    let capital = of("Nx");
    assert!(matches!(capital, Outcome::Error { .. }), "{capital:?}");
    for wrong in ["𝐀", "ª", "ǅ", "ⓐ", "ⅻ", "ʕ", "日"] {
        assert_eq!(of(&format!("{wrong}x")), capital, "{wrong}");
    }
}

/// TICK-05, DEFOP-12: a call on the top level whose head begins with a capital letter is a
/// declaration, also where a `defop` has that name, so nothing hangs on what stands in it.
#[test]
fn a_declaration_is_no_call_of_a_defop() {
    let with = |arguments: &str| {
        let program = format!("(defop Foo [(x Int)] -> Int x)\n(Foo {arguments})");
        run(&Program::new(&program), &Recording::ticks(TICKS))
    };
    for arguments in ["", "1.5", "true", "1 2"] {
        assert_eq!(with(arguments), with("1"), "{arguments}");
    }
}

/// DEFOP-34, DEFOP-36: an argument too many has no parameter; the engine still answers, also where
/// it is a `fn` whose calls the hints follow.
#[test]
fn an_argument_without_a_parameter_ends_in_an_answer() {
    for around in [
        "(d (fn [] 1))",
        "(every-when true (reset-when 2 (d (fn [] 1))))",
    ] {
        for params in ["[]", "[(g Int)]", "[(_ Int)]"] {
            for arguments in ["", "1 ", "1 2 "] {
                let call = around.replace("(d ", &format!("(d {arguments}"));
                let program = format!("(defop d {params} -> Int 1)\n{call}");
                let outcome = run(&Program::new(&program), &Recording::ticks(TICKS));
                assert!(!matches!(outcome, Outcome::Values { .. }), "{program}");
            }
        }
    }
}

/// DEFOP-30: a default left out is the value it would be as an argument, also where the call
/// stands in another operator, and wherever the definition stands (DEFOP-07).
#[test]
fn a_default_left_out_is_the_same_as_written() {
    let users = [
        "CALL",
        "(let [a (if true 1 CALL)] (/ a 2))",
        "(let [g (fn [] CALL)] (g))",
        "(reset-when (let [g (not (prev g false))] g) CALL)",
    ];
    for (of, default) in [
        ("Int", "7"),
        ("Float", "7"),
        ("Float", "0.5"),
        ("Bool", "true"),
    ] {
        let f = format!("(defop f [(a Int) :b (b {of} :default {default})] -> {of} b)");
        for user in users
            .iter()
            .filter(|user| of != "Bool" || !user.contains('/'))
        {
            for (outer, call) in [("", ""), ("(defop h [(x Int)] -> OF (f x BY)) ", "(h 1)")] {
                let with = |by: &str| {
                    let outer = outer.replace("OF", of).replace("BY", by);
                    let inner = format!("(f 1 {by})");
                    let main = user.replace("CALL", if call.is_empty() { &inner } else { call });
                    [
                        bits(&format!("{f} {outer}{main}")),
                        bits(&format!("{outer}{f} {main}")),
                        bits(&format!("{main} {f} {outer}")),
                    ]
                };
                let left_out = with("");
                assert!(left_out[0].is_some(), "{f} {outer}{user}");
                assert_eq!(
                    left_out,
                    with(&format!(":b {default}")),
                    "{f} {outer}{user}"
                );
                assert_eq!(left_out[0], left_out[1], "{f} {outer}{user}");
                assert_eq!(left_out[0], left_out[2], "{f} {outer}{user}");
            }
        }
    }
}

/// DEFOP-30, DEFOP-33: a default that is computed is the value it would be as an argument, in every call that leaves it
/// out and wherever such a call stands: under state, in a `for-each`, and behind the name of the operator (FN-16).
#[test]
fn a_computed_default_left_out_is_the_same_as_written() {
    let more = "(defrecord P (x Float) (y Float)) (defop half [(x Float)] -> Float (/ x 2.0)) ";
    for (of, default, body) in [
        ("Float", "(+ 1.0 0.5)", "(* x k)"),
        (
            "Float",
            "(half 3.0)",
            "(let [s (+ (prev s 0.0) k)] (+ s x))",
        ),
        ("Float", "(let [z 2.0] (* z z))", "(+ x (prev k 0.0))"),
        ("Int", "(count [1 2 3])", "(if (= k 3) x 0.0)"),
        (
            "(List Float)",
            "(for-each [z [1.0 2.0]] (half z))",
            "(fold x k (fn [a b] (+ a b)))",
        ),
        ("(Fn [Float] Float)", "half", "(k x)"),
        (
            "(Fn [Float] Float)",
            "(let [z 3.0] (fn [a] (* a z)))",
            "(k x)",
        ),
        ("P", "(P :x (half 1.0) :y 2.0)", "(+ x k.y)"),
        ("Color", "(rgb 1.0 0.5 0.0)", "(* x k.g)"),
    ] {
        let f =
            format!("{more}(defop f [(x Float) :k (k {of} :default {default})] -> Float {body}) ");
        for user in [
            "(f 1.0 BY)",
            "(+ (f 1.0 BY) (f 2.0 BY))",
            "(let [g (fn [z] (f z BY))] (+ (g 1.0) (g 2.0)))",
            "(for-each [e [1.0 2.0 3.0]] (f e BY))",
            "(reset-when (let [g (not (prev g false))] g) (f 1.0 BY))",
            "(fold 0.0 [1.0 2.0] (fn [a b] (+ a (f b BY))))",
        ] {
            let with = |by: &str| bits(&format!("{f}{}", user.replace("BY", by)));
            let left_out = with("");
            assert_eq!(left_out, with(&format!(":k {default}")), "{f}{user}");
            assert!(left_out.is_some() || body.contains("prev"), "{f}{user}");
        }
        // What a name for it calls has no state of its own (FN-15).
        if !body.contains("prev") {
            let by_name = bits(&format!("{f}(let [g f] (g 1.0))"));
            assert_eq!(by_name, bits(&format!("{f}(f 1.0)")), "{f}");
            assert!(by_name.is_some(), "{f}");
        }
    }
}

/// FAIL-02, DEFOP-33: a call that leaves out a default without a value has none; one that gives the parameter does not ask.
#[test]
fn a_default_that_fails_leaves_only_the_calls_without_it() {
    let f = "(defop f [(x Int) :k (k Int :default (first! []))] -> Int (+ x k)) ";
    let given = bits(&format!("{f}(f 1 :k 2)")).expect("values");
    assert_eq!(bits(&format!("{f}(try (f 1) :else 3)")), Some(given));
    let failing = "(first! (filter [1] (fn [a] false)))";
    let written = bits(&format!("{f}(f 1 :k {failing})"));
    assert_eq!(bits(&format!("{f}(f 1)")), written);
    assert_ne!(written, bits(&format!("{f}(f 1 :k 2)")));
}

/// DEFOP-33: a default stands in the operator, not at the call: names around the call do not change it (LET-08).
#[test]
fn a_computed_default_means_what_it_means_at_its_operator() {
    let f = "(defop g [(x Int)] -> Int (* x 2)) (defop f [(x Int) :k (k Int :default (g 3))] -> Int (+ x k)) ";
    let alone = bits(&format!("{f}(f 1)")).expect("values");
    for around in [
        "(let [g 5] (f 1))",
        "(let [k 9] (f 1))",
        "(let [g (fn [x] 0) x 7] (f 1))",
    ] {
        assert_eq!(
            bits(&format!("{f}{around}")),
            Some(alone.clone()),
            "{around}"
        );
    }
}

/// DEFOP-31: a chain says what the call it writes out says, also where the hints on the two cues
/// look at what a condition reads.
#[test]
fn a_chain_is_the_call_it_writes_out() {
    let defop = "(defop f [(t Int) (k Int)] -> Int (+ t (prev k 0)))\n";
    let chains = [
        ("(|> 1 (f 2))", "(f 1 2)"),
        ("(|> (every 3 1) (f 2) (+ 1))", "(+ (f (every 3 1) 2) 1)"),
        (
            "(|> 1 (+ (reset-when (pulse-every 2) 1)))",
            "(+ 1 (reset-when (pulse-every 2) 1))",
        ),
    ];
    let around = [
        "IT",
        "(reset-when (pulse-every 2) IT)",
        "(every-when (pulse-every 2) IT)",
    ];
    for (chain, call) in chains {
        for around in around {
            let of = |it: &str| {
                let program = format!("{defop}{}", around.replace("IT", it));
                run(&Program::new(&program), &Recording::ticks(TICKS))
            };
            assert_eq!(of(chain), of(call), "{around}");
        }
    }
}

/// LET-11, DEFOP-08: where the program calls something else `|>` or like the head of a rewrite, that is what the
/// name means there, in a chain as in the call it writes out, and nowhere else (LET-08, DEFOP-13, MATCH-02).
#[test]
fn a_chain_sees_what_hides_a_rewrite() {
    let programs = [
        // What binds the name of a stage: a `let`, a parameter, a pattern, an element and a definition.
        (
            "(let [when (fn [a b] (- a b))] IT)",
            "(|> 5 (when 2))",
            "(when 5 2)",
        ),
        (
            "(let [f (fn [when] IT)] (f (fn [a b] (- a b))))",
            "(|> 5 (when 2))",
            "(when 5 2)",
        ),
        ("(match 3 (when IT))", "(|> 5 (- when))", "(- 5 when)"),
        (
            "(sum (for-each [when [1 2]] IT))",
            "(|> 5 (- when))",
            "(- 5 when)",
        ),
        (
            "(defop when [(a Int) (b Int)] -> Int (- a b))\nIT",
            "(|> 5 (when 2))",
            "(when 5 2)",
        ),
        (
            "(definterface I [t] (when [(a t) (b t)] -> t))\n(instance I Int (when [a b] (- a b)))\nIT",
            "(|> 5 (when 2))",
            "(when 5 2)",
        ),
        ("(defenum E (when Int))\nIT", "(|> 5 (when))", "(when 5)"),
        // Beside its body a binding hides nothing.
        ("(+ (match 1 (|> 4)) IT)", "(|> 5 (- 2))", "(- 5 2)"),
        ("(+ (let [|> 1] |>) IT)", "(|> 5 (- 2))", "(- 5 2)"),
        (
            "(let [f (fn [|>] |>)] (+ (f 1) IT))",
            "(|> 5 (- 2))",
            "(- 5 2)",
        ),
        // A stage that is a form stays an error, whatever is bound elsewhere.
        (
            "(+ (let [when 1] when) IT)",
            "(|> true (when 2))",
            "(|> true (frame 2))",
        ),
        // A `|>` that is bound is a call, and its arguments are no stages.
        (
            "(let [|> (fn [a b] (- a b)) f |>] IT)",
            "(|> 5 (+ 1 1))",
            "(f 5 (+ 1 1))",
        ),
    ];
    for (around, chain, call) in programs {
        let of = |it: &str| {
            run(
                &Program::new(&around.replace("IT", it)),
                &Recording::ticks(TICKS),
            )
        };
        let (chain, call) = (of(chain), of(call));
        assert_eq!(chain, call, "{around}");
        assert!(
            !matches!(chain, Outcome::Stop { .. }),
            "{around}: {chain:?}"
        );
    }
}

/// DEFOP-31, PORT-18, PORT-26: a chain on the top level is the call that it writes, also where that one declares
/// something: so the name has the same meaning, and the same is found.
#[test]
fn a_chain_declares_what_its_call_declares() {
    let programs = [
        (
            "(|> k (Control :default 1.0))",
            "(Control k :default 1.0)",
            "(control k)",
        ),
        ("(|> k (Trigger))", "(Trigger k)", "(count (port k k))"),
        ("(|> p (Pen))", "(Pen p)", "(port p x)"),
        (
            "(|> s (OscIn :port 9000 :out [(x Float)]))",
            "(OscIn s :port 9000 :out [(x Float)])",
            "(port s x)",
        ),
    ];
    for (chain, call, reads) in programs {
        let of = |declared: &str| {
            let program = format!("{declared}\n{reads}");
            run(&Program::new(&program), &Recording::ticks(TICKS))
        };
        let found = of(chain);
        assert!(!matches!(found, Outcome::Stop { .. }), "{chain}: {found:?}");
        assert_eq!(found, of(call), "{chain}");
    }
}

/// DEFOP-41: what is wrong with the value of a chain is found in the line of its last step, as at a call that begins
/// there.
#[test]
fn a_finding_stands_at_the_last_step_of_a_chain() {
    let chain = "(|>\n 1\n (str))";
    let call = "\n\n (str 1)";
    let around = [
        "(sin\n IT)",
        "(if\n IT 1 2)",
        "(let [x 1.0]\n (sin (do x\n IT)))",
        "(let [f (fn [a] (sin a))]\n (f\n IT))",
        "(defop f [] -> Float\n IT)\n(f)",
        "(defop f [(x Float :default\n IT)] -> Float x)\n(f)",
        "(defrecord P (x Float))\n(do (P :x\n IT))",
        "(clamp 1.0\n IT\n 2.0)",
        "(let [x (prev x 1.0\n)] x)\n(cos\n IT)",
    ];
    for around in around {
        let of = |it: &str| {
            let program = around.replace("IT", it);
            run(&Program::new(&program), &Recording::ticks(TICKS))
        };
        let found = of(chain);
        assert!(
            matches!(found, Outcome::Error { .. }),
            "{around}: {found:?}"
        );
        assert_eq!(found, of(call), "{around}");
    }
}

/// FN-16: the bare name of a `defop` is a function value, so a call through another name is the
/// call of the `defop`. Where the engine answers both programs, it answers the same.
#[test]
fn a_name_for_a_defop_is_called_like_the_defop() {
    let mut answered = 0;
    for (of, value) in [("Int", "2"), ("Float", "1.5"), ("Bool", "true")] {
        for user in [
            "CALL",
            "(+ CALL 1)",
            "(mod CALL 2)",
            "(not CALL)",
            "(let [b CALL] (mod b 2))",
            "(let [b CALL] (+ b 0.5))",
            "(let [b CALL] (if b 1 2))",
            "(let [b 1 c (mod b 2)] (= CALL b))",
        ] {
            let with = |call: &str, name: &str| {
                let main = user.replace("CALL", call);
                let program = format!("(defop h [(x Int)] -> {of} {value}) (let [{name}] {main})");
                run(&Program::new(&program), &Recording::ticks(TICKS))
            };
            let (direct, named) = (with("(h 1)", "g 1"), with("(g 1)", "g h"));
            if matches!(direct, Outcome::Stop { .. }) || matches!(named, Outcome::Stop { .. }) {
                continue;
            }
            answered += 1;
            assert_eq!(direct, named, "{of} {user}");
        }
    }
    assert!(answered > 0);
}
