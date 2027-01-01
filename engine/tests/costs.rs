//! Relations between the hints on what costs something in every tick (`W-KOSTEN-02`, `71-incremental`)
//! that two programs get (AGENTS.md rule 30). Which programs get one is not stated here; the comparison
//! with the model judges that.

use fugator::{Outcome, Program, Recording, Size, run};

/// The lines of the hints on costs.
fn hints(text: &str) -> Vec<u32> {
    let program = Program {
        text,
        size: Size::Unknown,
    };
    let findings = match run(&program, &Recording::ticks(2)) {
        Outcome::Error { findings }
        | Outcome::Values { findings, .. }
        | Outcome::Stop { findings, .. } => findings,
    };
    let costs = findings.iter().filter(|of| of.code == "W-KOSTEN-02");
    costs.map(|of| of.line).collect()
}

/// A program with the same definitions, all in the first line, and this expression.
fn program(expression: &str) -> String {
    format!(
        "(defop same [(x Float)] -> Float x) (defop total [(x Float)] -> Float (sum [x])) \
         (defop first [(x Float) (y Float)] -> Float x) \
         (defisland now-and-then :tick 60 :out [(n Float :init 0.0)] (send (seconds now) -> n)) \
         (defisland once :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))\n{expression}"
    )
}

/// INCR-28, INCR-29, INCR-36, INCR-38: what a name, a parameter, a cell or a port holds has the rate of what
/// it comes from, by whatever way.
#[test]
fn a_rate_goes_the_way_of_the_value() {
    let (ticking, steady) = ("(seconds now)", "0.5");
    let direct = |value: &str| hints(&program(&format!("(sum [{value}])")));
    assert_ne!(direct(ticking), direct(steady));
    let ways = [
        "(let [t VALUE] (sum [t]))",
        "(let [t VALUE u (+ t 1.0)] (sum [u]))",
        "(let [f (fn [x] (sum [x]))] (f VALUE))",
        "(let [c (+ (prev c 0.0) VALUE)] (sum [c]))",
        "(sum [(same VALUE)])",
        "(sum [(|> 1.0 (first VALUE))])",
        "(sum [(if (< VALUE 1.0) 1.0 2.0)])",
        "(if (< VALUE 1.0) (sum [(if (entered?) 1.0 2.0)]) 0.0)",
    ];
    for way in ways {
        let with = |value: &str| hints(&program(&way.replace("VALUE", value)));
        assert_eq!(with(ticking), direct(ticking), "{way}");
        assert_eq!(with(steady), direct(steady), "{way}");
    }
    assert_eq!(direct("(port now-and-then n)"), direct(ticking));
    assert_eq!(direct("(port once n)"), direct(steady));
}

/// INCR-18, INCR-28: a call of an operator that computes something that is not small is not small either,
/// however far that lies behind it.
#[test]
fn a_call_costs_what_its_operator_costs() {
    let of = |call: &str| hints(&program(call));
    assert_eq!(
        of("(total (seconds now))"),
        of("(let [x (seconds now)] (total x))")
    );
    assert_eq!(of("(total 1.0)"), of("(same 1.0)"));
    assert_eq!(of("(same (seconds now))"), of("(same 1.0)"));
    let behind = |operators: usize| {
        let mut text = String::from("(defop f0 [(x Float)] -> Float (sum [x]))");
        for k in 1..operators {
            text += &format!(" (defop f{k} [(x Float)] -> Float (f{} x))", k - 1);
        }
        format!("{text}\n(f{} (seconds now))", operators - 1)
    };
    let last = |text: &str| hints(text).into_iter().filter(|&line| line == 2).count();
    assert_eq!(last(&behind(1)), last(&behind(5)));
    // The time for each does not grow with their number.
    assert_eq!(last(&behind(1)), last(&behind(5_000)));
}

/// INCR-17, INCR-28: a loop over texels or elements is not small, also where it is called with too few or too
/// many arguments.
#[test]
fn a_wrong_call_costs_what_a_loop_costs() {
    for call in ["(generate VALUE)", "(append VALUE)", "(take VALUE)"] {
        let with = |value: &str| hints(&program(&call.replace("VALUE", value)));
        let right = |value: &str| hints(&program(&format!("(range (int {value}))")));
        assert_eq!(with("(seconds now)"), right("(seconds now)"), "{call}");
        assert_eq!(with("0.5"), right("0.5"), "{call}");
    }
    // What a `generate` computes for each texel costs nothing here, also where one argument is too many.
    for delegate in [
        "1.0",
        "(sum (range 3))",
        "(fold 0.0 (range 3) (fn [s i] (+ s 1.0)))",
    ] {
        for value in ["(seconds now)", "0.5"] {
            let generate = format!("(generate {value} (fn [p] {delegate})");
            let [wrong, right] = [" 2)", ")"].map(|end| hints(&program(&(generate.clone() + end))));
            assert_eq!(wrong, right, "{generate}");
        }
    }
}

/// INCR-17, INCR-28: `points` and `length-of` go over the vertices of a curve as others over the elements of a list.
#[test]
fn a_curve_costs_what_a_list_costs() {
    let last = |value: &str, call: &str| {
        let text = format!("(let [xs [(vec2 {value} 0.0)] c (curve xs)]\n{call})");
        let hints = hints(&program(&text));
        hints.into_iter().filter(|&line| line == 3).count()
    };
    for (of_a_curve, of_a_list) in [
        ("(length-of c)", "(count xs)"),
        ("(count (points c))", "(count (take xs 3))"),
        ("(length-of c 1)", "(count xs 1)"),
    ] {
        for value in ["(seconds now)", "0.5"] {
            let (one, other) = (last(value, of_a_curve), last(value, of_a_list));
            assert_eq!(one, other, "{of_a_curve} with {value}");
        }
    }
}

/// INCR-30: nothing in the body of an `every-when` gets the hint.
#[test]
fn what_runs_now_and_then_costs_nothing_in_every_tick() {
    let steady = hints(&program("(sum [1.0])"));
    for around in [
        "(every-when (pulse-every 2) BODY)",
        "(every 2 BODY)",
        "(every 2 (+ 1.0 BODY))",
        "(every 2 (let [f (fn [x] BODY)] (f 1.0)))",
    ] {
        let text = around.replace("BODY", "(sum [(seconds now)])");
        assert_eq!(hints(&program(&text)), steady, "{around}");
    }
}

/// DEFOP-31: a chain costs what the calls cost that it writes out.
#[test]
fn a_chain_costs_what_its_calls_cost() {
    for (chain, calls) in [
        (
            "(|> (seconds now) (same) (total))",
            "(total (same (seconds now)))",
        ),
        (
            "(|> [(seconds now)] (sum) (same))",
            "(same (sum [(seconds now)]))",
        ),
        (
            "(|> 1.0 (first (seconds now)))",
            "(first 1.0 (seconds now))",
        ),
        (
            "(|> [1.0 2.0] (for-each [x] (+ x (seconds now))) (sum))",
            "(sum (for-each [x [1.0 2.0]] (+ x (seconds now))))",
        ),
    ] {
        assert_eq!(hints(&program(chain)), hints(&program(calls)), "{chain}");
    }
}

/// INCR-17, INCR-21: a form that draws runs its slots, so it costs the same whichever of them reads the time, and
/// what it costs where the elements themselves hang on it.
#[test]
fn a_drawing_runs_its_slots() {
    let points = "(curve [(vec2 X 0.0) (vec2 1.0 0.0) (vec2 1.0 1.0) (vec2 2.0 1.0)])";
    let slots = [
        ("curve", points),
        ("width", "X"),
        ("color", "(rgb X 0.5 0.0)"),
        ("pose", "(pose :scale X)"),
    ];
    let drawn = |ticking: &str| {
        let slots = slots.map(|(name, body)| {
            let x = if name == ticking {
                "(seconds now)"
            } else {
                "0.5"
            };
            format!("\n:{name} (fn [e] {})", body.replace('X', x))
        });
        let element = if ticking.is_empty() {
            "(seconds now)"
        } else {
            "0.5"
        };
        hints(&format!("(draw-strokes\n[{element}]{})", slots.concat()))
    };
    let of_the_form = |ticking: &str| drawn(ticking).into_iter().filter(|&line| line == 1).count();
    let steady = of_the_form("none");
    for (name, _) in slots {
        assert_eq!(of_the_form(name), of_the_form(""), "{name}");
        assert_ne!(of_the_form(name), steady, "{name}");
    }
}

/// Beside a hole it matters through which functions a call goes (FIND-17), and those ways may double with each call:
/// the engine comes to an end all the same.
#[test]
fn ways_that_double_with_each_call_come_to_an_end() {
    let mut text = "(defop c0 [(x Int)] -> Int (sum [x (int (seconds now))]))\n".to_string();
    let last = 40;
    for k in 1..=last {
        let called = format!("(c{} x)", k - 1);
        text += &format!("(defop a{k} [(x Int)] -> Int (+ _ {called}))\n");
        text += &format!("(defop b{k} [(x Int)] -> Int (+ _ {called}))\n");
        text += &format!("(defop c{k} [(x Int)] -> Int (+ (a{k} x) (b{k} x)))\n");
    }
    text += &format!("(c{last} 1)");
    assert_eq!(hints(&text), hints(&text));
}

/// A hole that nobody asks for takes no hint on costs away, however long the chain of operators is (FIND-17).
#[test]
fn a_long_chain_beside_a_hole_keeps_its_hints() {
    let mut text = "(defop f0 [(x Int)] -> Int (sum [x (int (seconds now))]))\n".to_string();
    let last = 400;
    for k in 1..=last {
        let called = format!("(f{} x)", k - 1);
        text += &format!("(defop f{k} [(x Int)] -> Int (+ (sum [x 1]) {called}))\n");
    }
    let alone = hints(&format!("{text}(+ (f{last} 1) 1)"));
    assert!(!alone.is_empty());
    assert_eq!(hints(&format!("{text}(+ (f{last} 1) _)")), alone);
}

/// FIND-17: no way of calls goes through a function twice, so what calls into a circle with a hole and is not called itself
/// changes no hint in it.
#[test]
fn what_calls_into_a_circle_changes_no_hint_there() {
    let circle = "(let [step (fn [y i] BODY) f (fn [x] (g 1)) g (fn [x] (+ (seconds now) (iterate 1.0 3 step)))MORE] 1)";
    for body in ["(let [a _] (f 1))", "(f _)", "(f 1)", "(let [a _] 1.0)"] {
        let circle = circle.replace("BODY", body);
        let alone = hints(&circle.replace("MORE", ""));
        for more in [" h (fn [q] (g 1))", " h (fn [q] (f q)) k (fn [q] (h q))"] {
            assert_eq!(hints(&circle.replace("MORE", more)), alone, "{body}{more}");
        }
    }
}

/// FIND-17: where every operator is called, a hole beside them changes no hint in them, however many call each other.
#[test]
fn operators_in_a_ring_keep_their_hints_beside_a_hole() {
    let last = 20;
    let mut text = String::new();
    for k in 0..last {
        let calls = [1, 2]
            .map(|next| format!("(f{} (- x 1))", (k + next) % last))
            .join(" ");
        let body = format!("(if (< x 1) 0 (+ {calls} (sum [x (int (seconds now))])))");
        text += &format!("(defop f{k} [(x Int)] -> Int {body})\n");
    }
    let alone = hints(&format!("{text}(+ (f0 1) 1)"));
    assert!(!alone.is_empty());
    assert_eq!(hints(&format!("{text}(+ (f0 1) _)")), alone);
    // Nor where the hole stands in one of them and may call what calls into the ring: from each a way leads through that
    // one to it, by none twice.
    let beside = text.replace("(+ (f2 (- x 1))", "(+ _ (f2 (- x 1))");
    let beside = format!("{beside}(defop g [(x Int)] -> Int (+ (f0 x) (f9 x)))\n");
    let in_the_ring: Vec<_> = alone.into_iter().filter(|&line| line <= last).collect();
    assert_eq!(hints(&format!("{beside}1")), in_the_ring);
}

/// INCR-17, INCR-28, TIME-39, TIME-42: what reads a time from a text is not small, as nothing is that goes over a text. What
/// computes with the times it has read is small.
#[test]
fn a_time_read_from_a_text_is_not_small() {
    let text = "(format \"2026-12-{}\" (floor (* 60.0 (seconds now))))";
    let read = |then: &str| {
        let read = format!("(parse-date {text})");
        hints(&program(&format!(
            "(match {read} ((Some d) {then}) ((None) 0))"
        )))
    };
    assert_eq!(read("0").len(), hints(&program(text)).len() + 1);
    assert_eq!(read("(days-between d d)"), read("0"));
}

/// INCR-15, INCR-28, INCR-43: what computes on both sides costs on each what it costs there alone. So one operator that a body
/// on the GPU and the CPU call has the hints of two operators, one for each side, and a loop with a limit that moves only on
/// the GPU has none.
#[test]
fn each_side_costs_what_it_costs_alone() {
    let loops = [
        "(iterate x 3 (fn [y i] (* y (+ t 0.5))) :max 8)",
        "(fold x (range 4) (fn [y i] (+ y (* t (float i)))))",
        "(+ x (sum (for-each [y (range 3)] (* t (float y)))))",
    ];
    let ways = [
        "(defop NAME [(x Float) (t Float)] -> Float LOOP)",
        "(defop NAME [(x Float) (t Float)] -> Float (let [f (fn [t] LOOP)] (f t)))",
        "(defop inNAME [(x Float) (t Float)] -> Float LOOP) (defop NAME [(x Float) (t Float)] -> Float (inNAME x t))",
    ];
    let (ticking, steady) = ("(seconds now)", "0.5");
    let mut some = 0;
    for of in loops {
        for way in ways {
            let define = |name: &str| way.replace("LOOP", of).replace("NAME", name);
            for (cpu, gpu) in [
                (ticking, ticking),
                (ticking, steady),
                (steady, ticking),
                (steady, steady),
            ] {
                let program = |define: String, [on_cpu, on_gpu]: [&str; 2]| {
                    let mut lines = hints(&format!(
                        "{define}\n(let [a ({on_cpu} 1.0 {cpu})]\n\
                         (generate (rel 1.0) (fn [p]\n(+ a ({on_gpu} p.uv.x {gpu})))))"
                    ));
                    lines.dedup();
                    lines
                };
                let one = program(define("g"), ["g", "g"]);
                let two = program(define("g") + " " + &define("h"), ["g", "h"]);
                assert_eq!(one, two, "{} with {cpu} and {gpu}", define("g"));
                assert_eq!(one.is_empty(), cpu == steady, "{} {cpu} {gpu}", define("g"));
                some += one.len();
            }
        }
    }
    assert!(some > 0);
}
