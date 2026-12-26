//! Relations between the answers to programs with records and enums (AGENTS.md rule 30). What such
//! a program gives is not stated here; the comparison with the model judges that.

use fugator::{Finding, Outcome, Program, Recording, Value, run};

const TICKS: usize = 7;

const TYPES: &str = "(defrecord P (a Int) (b Float) (c Bool))
(defenum E (A) (B Int) (C P (n Int)))
(defrecord Q (p P) (e E))
";

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

/// The value of each tick, with the bits of each `Float` in it.
fn values(text: &str) -> Vec<String> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks
            .iter()
            .map(|tick| shown(tick.value.as_ref().expect("`main` has a value")))
            .collect(),
        other => panic!("{text}: {other:?}"),
    }
}

fn shown(value: &Value) -> String {
    match value {
        Value::Float(x) => format!("{:08x}", x.to_bits()),
        Value::Record { name, fields } => {
            let fields = fields
                .iter()
                .map(|(field, value)| format!("{field} {}", shown(value)));
            format!("{name}[{}]", fields.collect::<Vec<_>>().join(" "))
        }
        Value::Case { name, payload } => {
            let payload = payload.iter().map(shown);
            format!("{name}({})", payload.collect::<Vec<_>>().join(" "))
        }
        other => format!("{other:?}"),
    }
}

/// GPU-61: a value on the GPU is the same alone and where it lies in others: it says that it lies there.
#[test]
fn a_value_on_the_gpu_is_one_in_a_field_too() {
    fn innermost(value: &Value) -> &Value {
        match value {
            Value::List(values)
            | Value::Case {
                payload: values, ..
            } => innermost(&values[0]),
            Value::Record { fields, .. } => innermost(&fields[0].1),
            other => other,
        }
    }
    let types = "(defrecord G (x (GpuValue Int))) (defenum H (K G))";
    let value = "(sum (generate (vox 2 1 1) (fn [p] (+ p.px.x 1))))";
    let of = |around: &str| {
        let text = format!("{types} {}", around.replace('?', value));
        let Outcome::Values { ticks, .. } = answer(&text) else {
            panic!("{text}: {:?}", answer(&text));
        };
        let values = ticks
            .into_iter()
            .map(|tick| tick.value.expect("`main` has a value"));
        values
            .map(|value| innermost(&value).clone())
            .collect::<Vec<_>>()
    };
    for around in ["[?]", "[(G :x ?)]", "[(K (G :x ?))]"] {
        assert_eq!(of(around), of("?"), "{around}");
    }
}

/// Expressions for the fields `a`, `b` and `c` of `P`, with and without state.
const INTS: &[&str] = &["7", "(+ 1 2)", "(let [n (+ (prev n 0) 1)] n)"];
const FLOATS: &[&str] = &["0.5", "2", "(let [x (+ (prev x 0.0) 0.25)] x)"];
const BOOLS: &[&str] = &["true", "(let [g (not (prev g false))] g)"];

/// Each expression of the three lists once with those of the two others.
fn fields() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut all = Vec::new();
    for a in INTS {
        for b in FLOATS {
            all.extend(BOOLS.iter().map(|c| (*a, *b, *c)));
        }
    }
    all
}

/// REC-01: the pairs of a constructor stand in any order.
#[test]
fn the_order_of_the_pairs_changes_nothing() {
    for (a, b, c) in fields() {
        let (a, b, c) = (format!(":a {a}"), format!(":b {b}"), format!(":c {c}"));
        let written = values(&format!("{TYPES}(let [p (P {a} {b} {c})] p)"));
        for order in [
            [&a, &c, &b],
            [&b, &a, &c],
            [&b, &c, &a],
            [&c, &a, &b],
            [&c, &b, &a],
        ] {
            let [x, y, z] = order;
            let other = values(&format!("{TYPES}(let [p (P {x} {y} {z})] p)"));
            assert_eq!(other, written, "{x} {y} {z}");
        }
    }
}

/// REC-04: a field path gives what the constructor took for the field, also through a record in a
/// record.
#[test]
fn a_field_path_gives_the_value_of_the_field() {
    for (a, b, c) in fields() {
        let p = format!("(P :a {a} :b {b} :c {c})");
        for (field, value) in [("a", a), ("c", c)] {
            let alone = values(value);
            let near = values(&format!("{TYPES}(let [p {p}] p.{field})"));
            assert_eq!(near, alone, "{p} {field}");
            let deep = format!("{TYPES}(let [q (Q :p {p} :e (A))] q.p.{field})");
            assert_eq!(values(&deep), alone, "{p} {field}");
        }
    }
}

/// REC-09: `with` gives the record that the constructor gives with the new values, and leaves the
/// record it is given as it was.
#[test]
fn with_is_the_constructor_with_new_values() {
    for (a, b, c) in fields() {
        let of = |a: &str, b: &str| format!("(P :a {a} :b {b} :c {c})");
        let built = values(&format!("{TYPES}(let [p {}] p)", of(a, b)));
        let one = format!("{TYPES}(let [p (with {} :a {a})] p)", of("100", b));
        assert_eq!(values(&one), built, "{one}");
        let two = format!("{TYPES}(let [p (with {} :b {b} :a {a})] p)", of("1", "9.5"));
        assert_eq!(values(&two), built, "{two}");
        let before = format!("{TYPES}(let [p {} q (with p :a 100)] p)", of(a, b));
        assert_eq!(values(&before), built, "{before}");
    }
}

/// PREV-02, REC-09: a cell holds a record or a case as it holds a number: in each tick after the
/// first what the expression was in the tick before.
#[test]
fn a_cell_holds_whole_values() {
    for (a, b, c) in fields() {
        for (value, start) in [
            (
                format!("(P :a {a} :b {b} :c {c})"),
                "(P :a 0 :b 0.0 :c true)",
            ),
            (format!("(C (P :a {a} :b {b} :c {c}) {a})"), "(A)"),
            (format!("(B {a})"), "(B 0)"),
        ] {
            let now = values(&format!("{TYPES}(let [v {value}] v)"));
            let cell = values(&format!("{TYPES}(let [v {value}] (prev v {start}))"));
            assert_eq!(cell[1..], now[..TICKS - 1], "{value}");
            assert_eq!(
                cell[0],
                values(&format!("{TYPES}(let [v {start}] v)"))[0],
                "{value}"
            );
        }
    }
}

/// IFACE-14: after `(derive Eq P)` two records are compared field by field.
#[test]
fn records_compare_field_by_field() {
    let types = format!("{TYPES}(derive Eq P)\n");
    for (a, b, c) in fields() {
        for (x, y, z) in [("7", "0.5", "true"), ("3", "2.0", "false")] {
            let both = format!("[p (P :a {a} :b {b} :c {c}) q (P :a {x} :b {y} :c {z})]");
            let whole = values(&format!("{types}(let {both} (= p q))"));
            let each = "(if (= p.a q.a) (if (= p.b q.b) (= p.c q.c) false) false)";
            assert_eq!(whole, values(&format!("{types}(let {both} {each})")));
        }
    }
}

/// REC-14: a type means the same wherever it is defined.
#[test]
fn a_definition_may_stand_anywhere() {
    let main = "(let [q (Q :p (P :a 1 :b 2 :c true) :e (B 3))] (with q :e (C q.p q.p.a)))";
    let before = values(&format!("{TYPES}{main}"));
    assert_eq!(values(&format!("{main}\n{TYPES}")), before);
    let turned: Vec<&str> = TYPES.lines().rev().collect();
    assert_eq!(values(&format!("{}\n{main}", turned.join("\n"))), before);
}

/// REC-06: what stands at a field and at a record beside its type changes no value.
#[test]
fn options_of_a_definition_change_no_value() {
    let main = "(let [p (P :a 1 :b 2)] (with p :a (+ p.a 1)))";
    let plain = values(&format!("(defrecord P (a Int) (b Float))\n{main}"));
    for options in [
        "(defrecord P :version 3 (a Int) (b Float))",
        "(defrecord P (a Int :else 9) (b Float))",
        "(defrecord P :version 1 (a Int) (b Float :else 0.5 :was [x y]))",
    ] {
        assert_eq!(values(&format!("{options}\n{main}")), plain, "{options}");
    }
}

/// REC-04, REC-14: where a record and an enum have one name, a value of either has the fields of the record,
/// so a path to one is no further error.
#[test]
fn a_name_with_two_meanings_brings_no_further_finding() {
    let found = |text: &str| match answer(text) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    };
    let (record, of_an_enum) = ("(defrecord P (a Int))", "(defenum P (A))");
    for [first, second] in [[record, of_an_enum], [of_an_enum, record]] {
        for (value, last) in [
            ("(P :a 1)", "p.a"),
            ("(A)", "p.a"),
            ("(A)", "(with p :a 2)"),
        ] {
            let with = |last: &str| found(&format!("{first}\n{second}\n(let [p {value}]\n{last})"));
            assert_eq!(with(last), with("1"), "{first} {value} {last}");
        }
    }
}

/// FIND-11, FIND-12: a definition that stands in one that is written wrong has its name all the same. What has this
/// name on the top level is then like a hole, as where both stand there.
#[test]
fn a_definition_within_a_wrong_one_takes_its_name() {
    let found = |first: &str, main: &str| {
        let text =
            format!("{first}\n(defrecord Spur (width Float)) (defop f [(x Int)] -> Int x)\n{main}");
        match answer(&text) {
            Outcome::Error { findings } => findings.into_iter().filter(|of| of.line > 2).collect(),
            other => panic!("{text}: {other:?}"),
        }
    };
    let within = |inner: &str, main: &str| -> Vec<Finding> {
        found(&format!("(defenum Art ({inner}) (Blau))"), main)
    };
    let (record, operator) = (
        "(defrecord Spur (width Float))",
        "(defop f [(x Int)] -> Int x)",
    );
    for (same, another, main) in [
        (record, operator, "(append (list Int) (list Spur))"),
        (record, operator, "(+ 1 (Spur :width 1.0))"),
        (record, operator, "(defop g [(x Spur)] -> Int 0.5) (g 1)"),
        (operator, record, "(+ (f true) (f 1 2))"),
    ] {
        assert_eq!(within(same, main), found(same, main), "{same} {main}");
        // One of another name changes nothing.
        let alone = within("(defrecord Andere (width Float))", main);
        assert!(!alone.is_empty(), "{main}");
        assert_eq!(within(another, main), alone, "{another} {main}");
    }
}

/// TYPE-02, NUM-02: definitions of types above a program move its findings by their lines and
/// change nothing else about them.
#[test]
fn definitions_move_a_finding_by_their_lines() {
    let found = |text: &str| match answer(text) {
        Outcome::Error { findings } => findings
            .into_iter()
            .map(|finding| (finding.code, finding.line))
            .collect::<Vec<_>>(),
        other => panic!("{text}: {other:?}"),
    };
    for main in [
        "(let [n 7] (if (< n 0.5) (mod n 2) 1))",
        "(+ 1 true)",
        "(if 1 2 3)",
        "(let [x (prev x 0) y (+ y 1)] y)",
    ] {
        let alone = found(main);
        let below = found(&format!("{TYPES}{main}"));
        let moved: Vec<_> = below
            .into_iter()
            .map(|(code, line)| (code, line - 3))
            .collect();
        assert_eq!(moved, alone, "{main}");
    }
}

/// ADR-0053 sentence 5: types and values in one another, however deep, end in an answer.
#[test]
fn no_depth_aborts_the_engine() {
    for depth in [10, 100, 20_000] {
        let mut types = String::from("(defenum E0 (K0 Int))\n(defrecord P0 (a Int))\n");
        for n in 1..depth {
            let of = n - 1;
            types += &format!("(defenum E{n} (K{n} E{of}))\n(defrecord P{n} (a P{of}))\n");
            types += &format!("(derive Eq P{n})\n");
        }
        let heads = |of: fn(usize) -> String| (0..depth).rev().map(of).collect::<String>();
        let ends = ")".repeat(depth);
        let case = heads(|n| format!("(K{n} ")) + "1" + &ends;
        let record = heads(|n| format!("(P{n} :a ")) + "1" + &ends;
        let (withs, news) = ("(with ".repeat(depth), " :a 2)".repeat(depth));
        for main in [
            format!("(let [e {case}] (prev e {case}))"),
            format!("(let [e {case}] (= e e))"),
            format!("(let [p {record}] (= p p))"),
            format!("(let [p {record}] p{})", ".a".repeat(depth)),
            format!("(let [p {withs}(P0 :a 1){news}] p)"),
        ] {
            // The outcome counts only as one: the engine did not abort.
            answer(&format!("{types}{main}"));
        }
    }
}

/// TYPE-11, ADR-0053 sentence 5: a list can hold values of the type that holds the list, so a value
/// can be as deep as a program has steps; it ends in an answer.
#[test]
fn no_depth_of_lists_in_records_aborts_the_engine() {
    let types = "(defenum T (Leaf) (Node (List T)))\n(defrecord P (a Int) (l (List P)))\n";
    for steps in [10, 1000, 200_000] {
        for made in [
            format!("(iterate (Leaf) {steps} (fn [t i] (Node [t])))"),
            format!("(iterate (Leaf) {steps} (fn [t i] (Node [t t])))"),
            format!("(iterate (P :a 1 :l []) {steps} (fn [p i] (P :a i :l [p p])))"),
            format!("(iterate (P :a 1 :l []) {steps} (fn [p i] (with p :l [p])))"),
        ] {
            for main in [
                made.clone(),
                format!("(let [v {made}] (prev v v))"),
                format!("(for-each [x [1 2]] {made})"),
            ] {
                // The outcome counts only as one: the engine did not abort.
                answer(&format!("{types}{main}"));
            }
        }
    }
}

/// ADR-0053 sentence 5: a short program can make values that are together larger than any memory,
/// and compare them for hours; it ends in an answer.
#[test]
fn no_size_aborts_the_engine() {
    let mut types = String::from("(defrecord P0 (a Int) (b Int))\n(derive Eq P0)\n");
    let mut doubled = String::from("p0 (P0 :a 1 :b 2)");
    for n in 1..15 {
        let of = n - 1;
        types += &format!("(defrecord P{n} (a P{of}) (b P{of}))\n(derive Eq P{n})\n");
        doubled += &format!(" p{n} (P{n} :a p{of} :b p{of})");
    }
    let calls: String = (1..11)
        .map(|n| {
            let of = n - 1;
            format!("(defop f{n} [(x P14)] -> Int (+ (f{of} x) (f{of} x)))\n")
        })
        .collect();
    let compared = |condition: &str| {
        let ifs = format!("(if {condition} ").repeat(100);
        let first = format!("(defop f0 [(x P14)] -> Int {ifs}1{})", " 0)".repeat(100));
        format!("{types}{first}\n{calls}(let [{doubled}] (f10 p14))")
    };
    let wide: String = (0..300).map(|n| format!(" (a{n} Int)")).collect();
    let ones: String = (0..300).map(|n| format!(" :a{n} 1")).collect();
    let withs = format!("{}r{}", "(with ".repeat(300), " :a1 2)".repeat(300));
    for program in [
        compared("(= x x)"),
        compared("(= (prev x x) x)"),
        format!("(defrecord R{wide})\n(let [r (R{ones}) s {withs}] s.a1)"),
    ] {
        // The outcome counts only as one: the engine did not abort.
        answer(&program);
    }
}
