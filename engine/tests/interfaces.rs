//! Relations between the answers to programs with interfaces and type variables (AGENTS.md rule
//! 30). What such a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 7;

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// The value of each tick; `None` where there are no values.
fn values(text: &str) -> Option<Vec<Option<Value>>> {
    match answer(text) {
        Outcome::Values { ticks, .. } => Some(ticks.into_iter().map(|tick| tick.value).collect()),
        _ => None,
    }
}

fn alike(one: &str, other: &str) {
    let first = values(one);
    assert!(first.is_some(), "{one}");
    assert_eq!(first, values(other), "{one}\n{other}");
}

/// Types with an argument of each and bodies over it, free of state (PURE-22).
const INSTANCES: &[(&str, &[&str], &[&str])] = &[
    (
        "Int",
        &["7", "(let [n (+ (prev n 0) 1)] n)"],
        &["x", "(+ x 1)", "(if (< x 3) x (* x x))"],
    ),
    (
        "Float",
        &["0.5", "(let [n (+ (prev n 0.0) 0.25)] n)"],
        &["x", "(/ x 3)", "(let [y (* x x)] (- y x))"],
    ),
    (
        "Bool",
        &["true", "(let [g (not (prev g false))] g)"],
        &["x", "(not x)"],
    ),
    (
        "P",
        &["(P :a 1 :b 2)", "(P :a (let [n (+ (prev n 0) 1)] n) :b 0)"],
        &["x", "(with x :a (+ x.a x.b))"],
    ),
];

const TYPES: &str = "(defrecord P (a Int) (b Int))\n";

/// `main` over an expression, which is not a record's constructor on the top level (REC-15).
fn main(of: &str) -> String {
    format!("(let [it {of}] it)")
}

/// IFACE-11: a method gives what a `defop` with the body of the instance gives, called by its name
/// and as a value (FN-16).
#[test]
fn a_method_is_the_body_of_its_instance() {
    for (of, arguments, bodies) in INSTANCES {
        for argument in *arguments {
            for body in *bodies {
                let interface = format!(
                    "{TYPES}(definterface Z [t] (z [(x t)] -> t))\n(instance Z {of} (z [x] {body}))"
                );
                let defop = format!("{TYPES}(defop z [(x {of})] -> {of} {body})");
                for call in ["(z ARG)", "(let [f z] (f ARG))", "(z (z ARG))"] {
                    let main = main(&call.replace("ARG", argument));
                    alike(&format!("{interface}\n{main}"), &format!("{defop}\n{main}"));
                }
            }
        }
    }
}

/// IFACE-11: which instances an interface has for other types changes nothing, nor where they
/// stand.
#[test]
fn other_instances_change_nothing() {
    let interface = "(definterface Z [t] (z [(x t)] -> t))";
    let instances: Vec<String> = INSTANCES
        .iter()
        .map(|(of, _, bodies)| format!("(instance Z {of} (z [x] {}))", bodies[1]))
        .collect();
    let all = instances.join("\n");
    for ((_, arguments, _), instance) in INSTANCES.iter().zip(&instances) {
        for argument in *arguments {
            let main = main(&format!("(z {argument})"));
            let alone = format!("{TYPES}{interface}\n{instance}\n{main}");
            alike(&alone, &format!("{TYPES}{interface}\n{all}\n{main}"));
            alike(&alone, &format!("{main}\n{all}\n{interface}\n{TYPES}"));
        }
    }
}

/// FN-24, IFACE-42: a `defop` and a method that call a function in another context than it stands in give the same
/// hint and the same values.
#[test]
fn a_method_that_calls_a_function_gives_the_hint_of_a_defop() {
    let findings = |text: &str| match answer(text) {
        Outcome::Values { findings, .. } => findings,
        other => panic!("{text}: {other:?}"),
    };
    let mut hints = 0;
    let interface = "(definterface Z [t] (z [(x t) (g (Fn [] Bool))] -> Int))";
    for body in [
        "(if (g) x 0)",
        "(let [b (g)] (if b x 0))",
        "(if (< x 2) (if (g) x 0) 5)",
        "(if (w g) x 0)",
        "(if (< x 2) (if (w g) x 0) 5)",
        "(if (v g) x 0)",
    ] {
        for call in [
            "(z 1 (fn [] (entered?)))",
            "(z 1 r)",
            "(h (fn [] (entered?)))",
            "(let [n (z 1 (fn [] (entered?)))] n)",
        ] {
            let others = "(defop r [] -> Bool (entered?))
(defop w [(g (Fn [] Bool))] -> Bool (g))
(defop v [(g (Fn [] Bool))] -> Bool (if true (g) false))
(defop h [(g (Fn [] Bool))] -> Int (z 1 g))";
            let defop =
                format!("{others}\n(defop z [(x Int) (g (Fn [] Bool))] -> Int {body})\n{call}");
            let method = format!("{others}\n{interface} (instance Z Int (z [x g] {body}))\n{call}");
            assert!(values(&defop).is_some(), "{defop}");
            assert_eq!(values(&method), values(&defop), "{method}");
            assert_eq!(findings(&method), findings(&defop), "{method}");
            hints += findings(&defop).len();
        }
    }
    assert!(hints > 0);
    // IFACE-18.
    let twice = answer(&format!("{interface} (instance Z Int (z [x x] 1))\n1"));
    assert!(matches!(twice, Outcome::Error { .. }), "{twice:?}");
}

/// TYPE-16, TYPE-18, IFACE-03: a generic operator gives at each call what the operator with the
/// type of its argument gives, through a second generic operator too, with cells of its own
/// (DEFOP-03).
#[test]
fn a_generic_operator_is_one_for_each_type() {
    let interface = "(definterface Z [t] (z [(x t)] -> t))";
    for (of, arguments, bodies) in INSTANCES {
        for body in *bodies {
            let instance = format!("{TYPES}{interface}\n(instance Z {of} (z [x] {body}))");
            for inner in [
                "(z x)",
                "(prev x x)",
                "(let [y (z x)] (prev y x))",
                "(if (entered?) x (z x))",
                "(let [f (fn [q] (z q))] (f x))",
            ] {
                let generic = format!(
                    "{instance}\n(defop g [(x t)] -> t :where [(Z t)] {inner})
                    (defop h [(x s)] -> s :where [(Z s)] (g (g x)))"
                );
                let typed = format!(
                    "{instance}\n(defop g [(x {of})] -> {of} {inner})
                    (defop h [(x {of})] -> {of} (g (g x)))"
                );
                for argument in *arguments {
                    for call in ["g", "h"] {
                        let main = main(&format!("({call} {argument})"));
                        alike(&format!("{generic}\n{main}"), &format!("{typed}\n{main}"));
                    }
                }
            }
        }
    }
}

/// TYPE-18: two calls of a generic operator take two types.
#[test]
fn each_call_fixes_its_own_types() {
    let generic = "(defop pick [(c Bool) (x t) (y t)] -> t (if c x y))";
    for condition in ["true", "(let [g (not (prev g false))] g)"] {
        let calls = "(pick (pick k true false) 1.5 (pick k 0.5 2.5))";
        let written = "(if (if k true false) 1.5 (if k 0.5 2.5))";
        alike(
            &format!("{generic}\n(let [k {condition}] {calls})"),
            &format!("(let [k {condition}] {written})"),
        );
    }
}

/// ADR-0053 sentence 5: definitions that nobody calls end in an answer in every order, also where
/// a `:where` asks for an interface that the engine does not know.
#[test]
fn definitions_nobody_calls_never_abort_the_engine() {
    let bodies = [
        "(z a)",
        "(= a b)",
        "(y a b)",
        "(y (z a) b)",
        "(match a (w w))",
    ];
    for bound in ["Eq", "Lerp", "Z", "Unheard"] {
        let of = |name: &str, body: &str| {
            format!("(defop {name} [(a t) (b t)] -> t :where [(Z t) ({bound} t)] {body})\n")
        };
        for body in bodies {
            let (one, other) = (of("f", body), of("g", "a"));
            let types = "(definterface Z [t] (z [(x t)] -> t) (y [(x t) (w t)] -> t))\n";
            for program in [
                format!("{types}{one}1"),
                format!("{one}{types}{other}1"),
                format!("{other}{types}{one}1"),
            ] {
                // The outcome counts only as one: the engine did not abort.
                answer(&program);
            }
        }
    }
}

/// ADR-0053 sentence 5: generic operators and methods that call one another, and types in one
/// another, however deep, and a recursion without an end end in an answer.
#[test]
fn no_depth_aborts_the_engine() {
    let interface = "(definterface Z [t] (z [(x t)] -> t))\n";
    let instance = format!("{interface}(instance Z Int (z [x] x))\n");
    for depth in [10, 100, 20_000] {
        let chain: String = (1..depth)
            .map(|n| {
                let of = n - 1;
                format!("(defop g{n} [(x t)] -> t :where [(Z t)] (g{of} x))\n")
            })
            .collect();
        let (heads, ends) = ("(Fn [".repeat(depth), "] Int)".repeat(depth));
        for program in [
            format!("{instance}{}1{}", "(z ".repeat(depth), ")".repeat(depth)),
            format!(
                "{instance}(defop g0 [(x t)] -> t :where [(Z t)] (z x))\n{chain}(g{} 1)",
                depth - 1
            ),
            format!("(definterface Y [t] (y [(x {heads}t{ends})] -> t))\n1"),
            format!("{interface}(instance Z {heads}Int{ends} (z [x] x))\n1"),
            format!("{interface}(instance Z Int (z [x] (z x)))\n(z 1)"),
        ] {
            // The outcome counts only as one: the engine did not abort.
            answer(&program);
        }
    }
}

/// IFACE-11: which instance a method takes never hangs on what a port reads. Where only the type of
/// the port says it, the engine gives no value rather than one that the model may not give.
#[test]
fn a_method_over_a_port_is_the_same_or_none() {
    let types = "(definterface Z [t] (z [(x t) (y t)] -> t))\n\
                 (instance Z Int (z [x y] (+ x y)))\n(instance Z Float (z [x y] (- x y)))\n";
    let island = "(defisland a :tick 60 :out [(n Int :init 2) (f Float :init 2)] (nothing))\n";
    for (port, value) in [("(port a n)", "(+ 1 1)"), ("(port a f)", "(+ 0.5 1.5)")] {
        for body in [
            "(z it 1)",
            "(z 1 it)",
            "(z (+ it 1) it)",
            "(let [m z] (m it 1))",
        ] {
            let of = |it: &str| format!("{types}{island}(let [it {it}] {body})");
            if let Some(read) = values(&of(port)) {
                assert_eq!(Some(read), values(&of(value)), "{body}");
            }
        }
    }
}

/// IFACE-11, PORT-25: where the other arguments say which instance a method takes, it gives with a
/// Control what it gives with the value of that Control.
#[test]
fn a_method_takes_the_value_of_a_control() {
    let program = |weight: &str| {
        format!(
            "(defrecord P (a Float) (b Int)) (Control c :default 0.25)\n\
             (definterface Z [t] (z [(x t) (y t) (w Float)] -> t))\n\
             (instance Z Float (z [x y w] (+ x (* w (- y x)))))\n\
             (instance Z P (z [x y w] (with x :a (z x.a y.a w))))\n\
             (let [p (P :a 1.0 :b 2) q (with p :a 3.0) w {weight} r (z p q w)] (z r q {weight}))"
        )
    };
    let read = values(&program("(control c)"));
    assert!(read.is_some());
    assert_eq!(read, values(&program("0.25")));
}

/// IFACE-09, IFACE-10: a method that an interface has twice is a finding there. An instance has then the findings it
/// has beside the interface with that method once.
#[test]
fn a_method_twice_is_one_for_an_instance() {
    let found = |methods: &str, defined: &str| {
        let text = format!("(definterface Z [t] {methods})\n(instance Z Int {defined})\n(z 1)");
        match answer(&text) {
            Outcome::Error { findings } | Outcome::Values { findings, .. } => findings,
            stop => panic!("{text}: {stop:?}"),
        }
    };
    let (z, g) = ("(z [(x t)] -> t)", "(g [(x t)] -> Int)");
    for (once, twice) in [
        (z.to_string(), format!("{z} {z}")),
        (format!("{z} {g}"), format!("{z} {g} {z}")),
        (format!("{g} {z}"), format!("{g} {z} {g}")),
    ] {
        for defined in [
            "(z [x] x)",
            "(z [x] x) (g [x] 1)",
            "(g [x] 1) (z [x] x)",
            "(z [x] x) (z [x] x)",
            "(z [x] x) (g [x] 1) (z [x] x)",
            "(g [x] 1)",
        ] {
            let mut second = found(&twice, defined);
            assert!(second.iter().any(|of| of.line == 1), "{twice}");
            second.retain(|of| of.line > 1);
            assert_eq!(found(&once, defined), second, "{twice} {defined}");
        }
    }
    // What such a method is to give nobody knows (FIND-12); what is wrong in itself is a finding all the same.
    let twice = |defined: &str| found(&format!("{z} {z}"), defined).len();
    let (fits, does_not, wrong) = ("(z [x] x)", "(z [x] true)", "(z [x] (+ 1 true))");
    assert!(found(z, does_not).len() > found(z, fits).len());
    assert_eq!(twice(does_not), twice(fits));
    assert!(twice(wrong) > twice(fits));
}

/// IFACE-11: an instance that no call takes changes nothing, also where a method has a further type variable, and where that
/// variable stands for the type of another instance.
#[test]
fn a_further_variable_chooses_no_instance() {
    let of = |other: &str, second: &str| {
        format!(
            "(definterface Hell [x] (hell [(t x) (u y)] -> Float))\n{other}\n\
             (instance Hell Int (hell [x y] (* 2.0 (float x))))\n\
             (generate (vox 2 1 1) (fn [p] (hell p.px.x {second})))"
        )
    };
    let other = "(instance Hell Float (hell [x y] (if (= \"a\" \"b\") 1.0 x)))";
    for second in ["1", "true", "1.0"] {
        alike(&of("", second), &of(other, second));
    }
}

/// IFACE-11: an operator that calls itself with a value of another type takes the method for that one there.
#[test]
fn each_depth_of_a_recursion_takes_its_method() {
    const DEFINITIONS: &str = "(definterface N [t] (m [(a t)] -> Int))
        (instance N Float (m [a] 1))
        (instance N Bool (m [a] 2))
        (defop g [(x t) (n Int)] -> Int :where [(N t)] (if (< n 1) (m x) (g true (- n 1))))
        (defop h [(x t) (n Int)] -> Int :where [(N t)] (if (< n 1) (m x) (h x (- n 1))))";
    for (deep, direct) in [
        ("(g 1.5 1)", "(m true)"),
        ("(g 1.5 3)", "(m true)"),
        ("(g true 2)", "(m true)"),
        ("(h 1.5 2)", "(m 1.5)"),
        ("(h true 2)", "(m true)"),
    ] {
        let of = |main: &str| values(&format!("{DEFINITIONS}\n{main}"));
        let there = of(deep);
        assert!(there.is_some(), "{deep}");
        assert_eq!(there, of(direct), "{deep}");
    }
}

/// IFACE-09: an instance that defines a method its interface does not have is wrong in the same way whatever the method is
/// called, also as a form of definition is.
#[test]
fn a_method_that_its_interface_does_not_have_is_wrong_under_each_name() {
    let of = |name: &str| {
        answer(&format!(
            "(definterface I [t] (hell [(x t)] -> Int))
(instance I Int ({name} [x] x) (hell [x] x))
(hell 1)"
        ))
    };
    let Outcome::Error { findings } = of("dunkel") else {
        panic!("{:?}", of("dunkel"));
    };
    for name in ["defrecord", "defenum", "defop", "instance", "derive"] {
        match of(name) {
            Outcome::Error { findings: these } => assert_eq!(these, findings, "{name}"),
            other => panic!("{name}: {other:?}"),
        }
    }
    // The model has a fault where the interface has a method of such a name (#752), so the engine finds nothing wrong there.
    for name in ["defrecord", "defenum"] {
        let one = answer(&format!(
            "(definterface I [t] ({name} [(x t)] -> Int))\n(instance I Int ({name} [x] x))\n1"
        ));
        assert!(!matches!(one, Outcome::Error { .. }), "{name}: {one:?}");
    }
}
