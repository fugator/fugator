//! Relations between the answers to programs with a part that the model does not know (ADR-0010;
//! AGENTS.md rule 30): the checker passes over it and says around it what it would say around any
//! other one. What such a program gives is not stated here; the comparison with the model judges
//! that. Each relation asks for an error on both sides, so it fails where both stop.

use fugator::{Finding, Outcome, Program, Recording, Tick, run};

/// Parts nobody knows, one of each kind, some with an error in them.
const UNKNOWN: &[&str] = &[
    "_",
    "nobody",
    "nobody.x",
    ".5",
    "(1 2)",
    "()",
    "((fn [x] x) (+ 1 true))",
    "([1] 1)",
    "(nobody 1)",
    "(nobody (+ 1 true) (let [a a] a))",
    "(nobody (prev 1))",
];

/// Expressions with an error of their own that no type around them changes.
const WRONG: &[&str] = &[
    "(not 1)",
    "(mod 1.5 2)",
    "(+ true 1)",
    "(let [c c] 1)",
    "1x",
];

fn outcome(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(3))
}

/// The ticks of a program that runs.
fn ticks(text: &str) -> Vec<Tick> {
    let outcome = outcome(text);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("no values for {text}: {outcome:?}");
    };
    ticks
}

/// The findings of a program with an error.
fn findings(text: &str) -> Vec<Finding> {
    let outcome = outcome(text);
    let Outcome::Error { findings } = outcome else {
        panic!("no error for {text}: {outcome:?}");
    };
    findings
}

fn same(left: &str, right: &str) {
    assert_eq!(findings(left), findings(right), "{left}\n{right}");
}

/// ADR-0010, TYPE-06: which unknown part stands at a place, and what stands in it, changes no
/// finding around it.
#[test]
fn one_unknown_part_is_as_good_as_another() {
    for wrong in WRONG {
        for around in [
            format!("(let [a ?] {wrong})"),
            format!("(let [a {wrong}] (if true ? ?))"),
            format!("(let [a (if ? 1 2)] {wrong})"),
            format!("(= ? {wrong})"),
            format!("(let [f (fn [x] ?)] {wrong})"),
            format!("(defop f [(x Int)] -> Int ?) {wrong}"),
            format!("(defop f [(x Int)] -> Int x) (let [a (f ?)] {wrong})"),
            format!("(reset-when ? {wrong})"),
            format!("(every-when ? {wrong})"),
            format!("(let [a [? 1]] {wrong})"),
            format!("(let [a (for-each [x [1 2]] ?)] {wrong})"),
            format!("(defrecord P (x Float)) (let [a (with ? :x 1.5)] {wrong})"),
            format!("(do (send ? -> out) {wrong})"),
        ] {
            let first = around.replace('?', UNKNOWN[0]);
            for unknown in UNKNOWN {
                same(&around.replace('?', unknown), &first);
            }
        }
    }
}

/// TYPE-06: an unknown part fits a place as an expression of the right type does.
#[test]
fn an_unknown_part_fits_every_place() {
    for unknown in UNKNOWN {
        for wrong in WRONG {
            for (around, fitting) in [
                ("(let [a (+ ? 1)] !)", "1"),
                ("(let [a (not ?)] !)", "true"),
                ("(let [a (if ? 1 2)] !)", "true"),
                ("(let [a (if true 1.5 ?)] !)", "2.5"),
                ("(let [a (mod ? 2)] !)", "3"),
                ("(defop f [(x Bool)] -> Bool x) (let [a (f ?)] !)", "false"),
                ("(defop f [(x Bool)] -> Bool ?) !", "false"),
            ] {
                let around = around.replace('!', wrong);
                same(&around.replace('?', unknown), &around.replace('?', fitting));
            }
        }
    }
}

/// TYPE-06, TYPE-07: the same in lists and over them, in records and cases, and in the library.
#[test]
fn an_unknown_part_fits_every_place_of_a_larger_value() {
    const TYPES: &str = "(defrecord P (x Float)) (defenum E (A (n Int)) (B))";
    for unknown in UNKNOWN {
        for wrong in WRONG {
            for (around, fitting) in [
                ("(let [a [? 1]] !)", "2"),
                ("(let [a (append [1] ?)] !)", "[2]"),
                ("(let [a (count ?)] !)", "[1 2]"),
                ("(let [a (for-each [x ?] 1)] !)", "[1 2]"),
                ("(let [a (P :x ?)] !)", "1.5"),
                ("(let [a (with (P :x 1.5) :x ?)] !)", "2.5"),
                ("(let [a (match ? ((A n) n) ((B) 0))] !)", "(A 1)"),
                ("(let [a (match (A 1) ((A n) ?) ((B) 0))] !)", "2"),
                ("(let [a (min ? 1)] !)", "2"),
                ("(let [a (mix 1.0 ? 0.5)] !)", "2.0"),
            ] {
                let around = format!("{TYPES} {}", around.replace('!', wrong));
                same(&around.replace('?', unknown), &around.replace('?', fitting));
            }
        }
    }
}

/// TYPE-06: an unknown part fits a parameter too, and what the `fn` does with it, as an argument of
/// the right type does.
#[test]
fn an_unknown_part_fits_every_parameter() {
    for unknown in UNKNOWN {
        for wrong in WRONG {
            for (body, fitting) in [
                ("(hash k 1)", "2"),
                ("(hash-float 1 k)", "true"),
                ("(random k)", "1.5"),
                ("(cycle now k)", "(seconds 1.5)"),
                ("(count k)", "[1 2]"),
                ("(for-each [x [1] :key k] x)", "2"),
            ] {
                let around = |of: &str| format!("(let [f (fn [k] {body}) a (f {of})] {wrong})");
                same(&around(unknown), &around(fitting));
            }
        }
    }
}

/// FIND-01, FIND-03: where one use of a `fn` is given an unknown part and the other one a name whose
/// type its body does not take, the finding is that of the known use, in whichever order the two stand.
#[test]
fn a_name_beside_an_unknown_part_is_judged_by_what_is_known() {
    for (body, value) in [
        ("(count k)", "1.5"),
        ("(= k l)", "(nothing)"),
        ("(>= k l)", "(new-id)"),
        ("(mix k l 0.5)", "true"),
        ("(hash k)", "(nothing)"),
        ("(* k 2)", "true"),
    ] {
        let around = |calls: &str| format!("(let [f (fn [k l] {body}) r {value}] {calls})");
        let known = around("[(f r r)]");
        for calls in [
            "[(f r r) (f ? ?)]",
            "[(f ? ?) (f r r)]",
            "[(f r ?) (f ? r)]",
        ] {
            for unknown in UNKNOWN {
                same(&around(&calls.replace('?', unknown)), &known);
            }
        }
    }
}

/// TYPE-06, IFACE-09: a method in an instance may lack a parameter, which is an error; the engine
/// gives it, and does not abort, whatever stands in the method.
#[test]
fn a_method_without_a_parameter_is_an_error() {
    let interface = "(definterface W [t] (w [(x t) (g (Fn [t] t))] -> t))";
    for body in ["g", "(g 1)", "_", "(nobody g)"] {
        let program = format!("{interface} (instance W Int (w [g] {body})) (w 1 (fn [y] y))");
        assert!(!findings(&program).is_empty(), "{program}");
    }
}

/// TICK-05: a declaration on the top level is no expression of `main`, and nothing in it is read.
#[test]
fn an_unknown_declaration_changes_no_finding() {
    for wrong in WRONG {
        for declaration in ["(Nobody)", "(Nobody 1 2)", "(Nobody (+ 1 true))"] {
            same(&format!("{declaration} {wrong}"), wrong);
            same(&format!("{wrong} {declaration}"), wrong);
        }
    }
}

/// TICK-05, DEFOP-31: a chain on the top level is what the call is that it stands for, also a declaration that nobody
/// knows where that begins with a name with a capital letter first.
#[test]
fn a_chain_on_the_top_level_is_its_call() {
    for (chain, call) in [
        ("1 (|> 1 (?))", "1 (? 1)"),
        ("(not 1) (|> 1 (+ 2) (? 1))", "(not 1) (? (+ 1 2) 1)"),
    ] {
        for name in ["nobody", "Nobody"] {
            let [chain, call] = [chain, call].map(|text| text.replace('?', name));
            assert_eq!(outcome(&chain), outcome(&call), "{chain}");
        }
    }
}

/// DEFOP-31: a chain stands for a call, and where a parameter, a field, a branch or a method should stand,
/// a call is as wrong as any other thing.
#[test]
fn a_chain_is_no_part_of_a_form() {
    for around in [
        "(defop f [(a Int) ?] -> Int a)",
        "(defrecord P (a Int) ?)",
        "(match 1 ? (_ 1))",
        "(xfade 1 ? (_ 1.0))",
        "(definterface Q [t] ?)",
    ] {
        let other = around.replace('?', "7");
        same(&around.replace('?', "(|> 1 (+ 2))"), &other);
        same(&around.replace('?', "(|> [a] (q 1))"), &other);
    }
}

/// FIND-12: a `defop` that is written wrong tells nothing of what it takes, and its calls are holes.
#[test]
fn a_call_of_a_wrong_defop_says_nothing_more() {
    let defop = "(defop foo [(x Int)] -> Int)";
    for calls in [
        "(|> 1 (foo))",
        "(foo (+ 1 2))",
        "(foo foo)",
        "(let [a (foo 1 2)] a)",
    ] {
        same(&format!("{defop} {calls}"), &format!("{defop} 1"));
    }
}

/// DEFOP-06, FIND-12: a `defop` that stands where a type has its fields, cases or methods defines nothing, so
/// the call of its name is as unknown as any other.
#[test]
fn a_defop_in_a_type_defines_nothing() {
    for (around, wrong) in [
        ("(defrecord P (a Int) ?)", "(defop f [(x Int)] -> Int x)"),
        ("(defenum E (A) ?)", "(defop f [(x Int)] -> Int (sum [x]))"),
        ("(definterface I [t] ?)", "(defop f [(x t)] -> t x)"),
    ] {
        for main in [
            "(f 1)",
            "(+ (f 1) true)",
            "(count [(f true)])",
            "(let [g f] (g 1 2))",
        ] {
            let of = |name: &str| {
                let main = main
                    .replace("(f", &format!("({name}"))
                    .replace(" f]", &format!(" {name}]"));
                format!("{}\n{main}", around.replace('?', wrong))
            };
            same(&of("f"), &of("nobody"));
        }
    }
}

/// DEFOP-06, FIND-12, MOD-23: what a definition that does not stand on the top level defines, nobody knows. Its name
/// is none that a module does not see, and what uses it adds nothing.
#[test]
fn a_definition_beside_the_top_level_says_nothing_of_its_uses() {
    let module = ";; ---\n(module fx)\n(defop f [] -> Int 1)\n(defrecord F (n Int))";
    let operator = "(defop ? [] -> Int 2)";
    let record = "(defrecord ? (n Int))";
    for (definition, names, uses) in [
        (
            operator,
            ["f", "g", "x/g"],
            &["(?)", "(not (?))", "(let [by ?] 1)"][..],
        ),
        (
            record,
            ["F", "G", "x/G"],
            &[
                "(? :n 1)",
                "(not (? 1))",
                "(? :n true)",
                "(not (? :n true))",
            ],
        ),
    ] {
        for around in ["(let [z 1] ?)", "(let [z] ?)", "(let z ?)", "(+ 1 ?)"] {
            for name in names {
                // Where the checker does not look, the model finds the prefix only once something uses the name.
                if name.contains('/') && around.starts_with("(let") && !around.contains("z 1") {
                    continue;
                }
                let definition = around.replace('?', &definition.replace('?', name));
                let of = |used: &str| format!("(use fx :as x)\n{definition}\n{used}\n{module}");
                for used in uses {
                    let is_declared = definition.contains("defrecord") && used.starts_with("(?");
                    // A declaration is no expression, so the one before it is the last one (LET-12).
                    let other = match is_declared {
                        true => "(Nobody)",
                        false => "1",
                    };
                    same(&of(&used.replace('?', name)), &of(other));
                }
            }
        }
    }
}

/// ADR-0010, FIND-09, FIND-15: an instance or a `derive` in an unknown part, or in a form that is not written as
/// it must be, is not looked at. It gives no type an interface and is no second one.
#[test]
fn an_instance_in_an_unknown_part_gives_nothing() {
    let z = "(definterface Z [t] (z [(a t)] -> Int))\n";
    for (instance, with_it) in [
        ("(derive Ord Bool)", "(< true false)"),
        ("(derive Ord Bool)", "(derive Ord Bool)"),
        ("(instance Z Int (z [a] 1))", "(z 1)"),
    ] {
        for around in ["(nobody ?)", "(+ 1 (nobody ?))", "(let ? 1)"] {
            let of = |part: &str| format!("{z}{with_it}\n{}", around.replace('?', part));
            same(&of(instance), &of("1"));
        }
    }
}

/// ADR-0010, GPU-30, GPU-36, RAND-08: what stands in an unknown part is read for no rule, also for none of
/// GPU bodies and of rasters as conditions.
#[test]
fn a_raster_in_an_unknown_part_is_not_read() {
    let raster = "(generate (vox 2 1 1) (fn [p] 1.0))";
    for wrong in WRONG {
        let around = |of: &str| format!("(let [r {raster} a {of}] {wrong})");
        for unknown in [
            format!("(nobody (if {raster} 1 2))"),
            format!("([1] (if {raster} 1 2))"),
            "(generate (vox 2 1 1) (fn [p] (nobody (random 1))))".to_string(),
            "(generate (vox 2 1 1) (fn [p] (nobody (send 1 -> out))))".to_string(),
        ] {
            same(&around(&unknown), &around("_"));
        }
    }
}

/// PREV-01, PREV-05: a `prev` needs a start value, whatever it looks back at; that it looks back at
/// a call, and at no name, shows without knowing the call.
#[test]
fn a_prev_on_an_unknown_part_needs_a_start_value() {
    for unknown in UNKNOWN {
        let first = if unknown.starts_with('(') {
            "(prev (nobody))"
        } else {
            "(prev nobody)"
        };
        same(&format!("(prev {unknown})"), first);
    }
}

/// ADR-0010, TYPE-07: a program with such a part has no value, also where the part is needed for
/// none.
#[test]
fn a_program_with_an_unknown_part_has_no_value() {
    // A hole is no unknown part any more: the next test asks about it.
    for unknown in UNKNOWN.iter().filter(|&&unknown| unknown != "_") {
        for around in [
            "?",
            "(+ ? 1)",
            "(let [a ?] 1)",
            "(if true 1 ?)",
            "(prev ? 0)",
        ] {
            let program = around.replace('?', unknown);
            let outcome = outcome(&program);
            assert!(
                !matches!(outcome, Outcome::Values { .. }),
                "{program}: {outcome:?}"
            );
        }
    }
}

/// HOLE-01, FAIL-02, FAIL-17: around a hole the program runs. What needs the hole has no value, and what does not has the one it
/// has with a number there.
#[test]
fn only_what_needs_a_hole_has_no_value() {
    for around in ["?", "(+ ? 1)"] {
        let ticks = ticks(&around.replace('?', "_"));
        let is_missing = |tick: &Tick| tick.lack.as_ref().is_some_and(|of| of.unfinished);
        assert!(ticks.iter().all(is_missing), "{around}");
    }
    for around in ["(let [a ?] 1)", "(if true 1 ?)", "(prev ? 0)"] {
        let [hole, number] = ["_", "0"].map(|part| ticks(&around.replace('?', part)));
        assert_eq!(hole, number, "{around}");
    }
}

/// HOLE-03, HOLE-05: a hole where a call wants something written in the text is no error, and neither is one at the
/// head of a call. What is wrong beside it is found as beside any other expression.
#[test]
fn a_hole_where_something_is_written_is_no_error() {
    for call in [
        "_",
        "(_ 1 2.0)",
        "(every _ 1)",
        "(pulse-every _)",
        "(pulse-every 2 :phase _)",
        "(pulse-every _ :phase _)",
        "(pulse-rate _)",
        "(history 1 :depth _)",
        "(format _ 1)",
        "(format-time now-day _)",
        "(pool _ :capacity 2 :domain :cpu)",
        "(generate (vox 1 1 1) (fn [p] (random _)))",
        "(generate (vox 1 1 1) (fn [p] (let [i _] (random i))))",
        "(generate (vox 1 1 1) (fn [p] (iterate 0.0 _ (fn [x k] x))))",
        "(for-each [x [1 2]] _ (_ x))",
    ] {
        for wrong in ["(not 1)", "(+ true 1)", "1x", "(mod 1.5 2)"] {
            let of = |call: &str| format!("(let [now-day 2026-05-07 a {call}]\n {wrong})");
            same(&of(call), &of("1"));
        }
    }
}

/// FIND-17: what one content of a hole heals is no error beside the hole.
#[test]
fn what_a_hole_may_heal_is_no_error() {
    for (around, healed) in [
        ("? (port main p :init 0)", "(send 1 -> p)"),
        (
            "(let [p (append (pool Int :capacity 2 :domain ?) [1])] (count p))",
            ":cpu",
        ),
        (
            "(let [p (append (pool ? :capacity 2) [1])] (count p))",
            "Int",
        ),
        (
            "(let [xs [1.0 2.0]] (generate (pixels 2 1) (fn [p] (sum ?))))",
            "(bounded xs 2)",
        ),
        (
            "(defenum Z (A) (B)) (states (A) ((A) (to (B) :when true)) (? (to (A) :when true)))",
            "(B)",
        ),
        (
            "(Timeline t (Track a ? (Key 0.5 2.0))) (track t.a (seconds 0.1))",
            "(Key 0 1.0)",
        ),
        (
            "(defop halb [(x Float)] -> Float (* x ?))
             (Control h :default (halb 1.0) :range [0.0 1.0]) (control h)",
            "0.5",
        ),
        ("(Control h :default 0.5 :range [? 1.0]) (control h)", "0.0"),
        (
            "(let [r (generate ? (fn [p] 1.0)) q (generate (pixels 2 1) (fn [p] 2.0))] (sum (+ r q)))",
            "(pixels 2 1)",
        ),
        ("(let [n (+ (prev n 0) 1)] (prev n ?))", "0"),
        ("(let [f (fn [x] (? x))] (+ 1 (f 2)))", "-"),
        ("(let [a (? 1.5)] (+ a 1))", "int"),
        (
            "(Control c) (+ (control c :init ?) (control c :init 2))",
            "2",
        ),
        (
            "(let [n (+ (prev n -1) 1)] (sequence (repeat (if (< n 2) (wait 0.02) ?))))",
            "(wait 0.05)",
        ),
        (
            "(let [n (+ (prev n -1) 1)] (sequence (repeat (when ? (nothing)) (wait 0.02))))",
            "(< n 2)",
        ),
        ("(sequence (repeat (let [x ?] (nothing))))", "(wait 0.05)"),
        (
            "(for-each [x [1 2] :key ?] (let [n (+ (prev n 0) x)] n))",
            "x",
        ),
    ] {
        ticks(&around.replace('?', healed));
        let beside = outcome(&around.replace('?', "_"));
        assert!(
            !matches!(beside, Outcome::Error { .. }),
            "{around}: {beside:?}"
        );
    }
}

/// TYPE-34: beside the others a hole in a list or a map has their type, wherever it stands.
#[test]
fn a_hole_beside_others_has_their_type() {
    for (all, value, end) in [
        ("[1 ?]", "7", "(or-else (first xs) true)"),
        ("[? 1]", "7", "(or-else (first xs) true)"),
        ("{1 0.5 ? 0.5}", "7", "(or-else (get xs 1) true)"),
        ("{? 0.5 1 0.5}", "7", "(or-else (get xs 1) true)"),
        ("{1 0.5 2 ?}", "0.25", "(or-else (get xs 1) true)"),
        ("{1 ? 2 0.5}", "0.25", "(get xs true)"),
    ] {
        let of = |part: &str| format!("(let [xs {}]\n {end})", all.replace('?', part));
        same(&of("_"), &of(value));
    }
}

/// The reason to stop at an unknown name is that name, also where a `fn` that nobody uses leaves open a type that a GPU
/// body needs (#831).
#[test]
fn an_unknown_name_is_told_beside_a_function_that_nobody_uses() {
    for [used, unused, image] in [
        ["(* nobody q.x)", "(z q)", "(z p.uv)"],
        ["q.x", "(* nobody (z q))", "(z p.uv)"],
        ["q.x", "(z q)", "(* nobody (z p.uv))"],
    ] {
        let functions = format!("z (fn [q] {used}) w (fn [q] {unused})");
        let text = format!("(let [{functions}] (generate (pixels 2 2) (fn [p] {image})))");
        let outcome = outcome(&text);
        let is_told = matches!(&outcome, Outcome::Stop { reason, .. } if *reason == "unknown name");
        assert!(is_told, "{text}: {outcome:?}");
    }
}

/// FAIL-37, IFACE-09: what goes to a parameter of a method goes there also where another one is not written as one, and where
/// a hole leaves open which instance the call takes.
#[test]
fn an_argument_goes_to_its_own_parameter() {
    let of = |first: &str, value: &str| {
        let text = format!(
            "(definterface Mal [t]\n  (mal [(x t) (r (Texture Float))] -> (Texture Float)))\n\
             (instance Mal Int (mal [{first} r] r))\n\
             (let [r (fill (pixels 2 1) 1.0) s (fill (pixels 3 1) 1.0)\n      \
             z (+ (prev z r) (mal {value} s))]\n  z)"
        );
        let found = match outcome(&text) {
            Outcome::Error { findings } | Outcome::Values { findings, .. } => findings,
            stop => panic!("{text}: {stop:?}"),
        };
        let found = found.into_iter();
        found.filter(|of| of.line == 5).collect::<Vec<_>>()
    };
    let known = of("a", "1");
    assert_eq!(known.len(), 1, "{known:?}");
    for [first, value] in [["a", "_"], ["\"a\"", "1"], ["\"a\"", "_"]] {
        assert_eq!(of(first, value), known, "{first} {value}");
    }
}
