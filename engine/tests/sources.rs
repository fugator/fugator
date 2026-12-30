//! Relations between what a program reads from Controls and triggers (AGENTS.md rule 30). What it
//! reads is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn with(text: &str, recording: &Recording) -> Vec<Tick> {
    match run(&Program::new(text), recording) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// The ticks of a block with the script it writes in its comments.
fn ticks(text: &str) -> Vec<Tick> {
    with(text, &Recording::of_block(text, TICKS))
}

fn floats(text: &str) -> Vec<f32> {
    let float = |tick: Tick| match tick.value {
        Some(Value::Float(x)) => x,
        other => panic!("{text}: {other:?}"),
    };
    ticks(text).into_iter().map(float).collect()
}

/// What someone does at the Control `c`, a `Float`, and at the trigger `t`.
const SCRIPTS: &[&str] = &[
    "",
    "\n;; @ 0 c 0.75",
    "\n;; @ 1 c 40.0\n;; @ 1 t\n;; @ 6 c -40.0",
    "\n;; @ 2 c 0.5\n;; @ 2 c 0.25\n;; @ 3 t\n;; @ 3 t\n;; @ 9 t",
];

/// ADR-0091: a script comes in through the recording; for the program its lines are comments.
#[test]
fn a_script_is_a_comment_of_the_program() {
    let program = "(Control c :default 0.5) (Trigger t) (if (fired? t) 9.0 (control c))";
    let clock = Recording::ticks(TICKS);
    for script in SCRIPTS {
        let text = format!("{program}{script}");
        assert_eq!(with(&text, &clock), with(program, &clock), "{script}");
    }
}

/// SRC-16: a Control that nothing reads changes nothing, whatever stands under its `:default`, and also after a swap.
/// Which function may stand there, no rule says.
#[test]
fn a_control_nobody_reads_changes_nothing() {
    let rest = "(defop twice [(x Int)] -> Int (* 2 x)) (let [n (+ (prev n 0) 1)] (twice n))";
    let alone = [rest, rest].join("\n;; === swap 2\n");
    for default in ["1", "0.5", "(twice 1)", "(let [f twice] (f 1))"] {
        let version = format!("(Control c :default {default}) {rest}");
        assert_eq!(ticks(&version), ticks(rest), "{default}");
        let swapped = [&version[..], &version].join("\n;; === swap 2\n");
        assert_eq!(ticks(&swapped), ticks(&alone), "{default}");
    }
}

/// PORT-33: a Control and a Trigger take no message, and whatever name they have, the same is wrong.
#[test]
fn a_control_takes_no_message() {
    let sent = [
        "(send 1 -> NAME)",
        "(when true (send 1 -> NAME))",
        "(defisland i :tick 60 (send 1 -> NAME)) 1",
        "(defop f [] -> Unit (send 1 -> NAME)) (f)",
    ];
    for sent in sent {
        let answer = |declared: &str, name: &str| {
            let text = format!("{declared}\n{sent}").replace("NAME", name);
            run(&Program::new(&text), &Recording::ticks(4))
        };
        let first = answer("(Control NAME)", "st");
        assert!(matches!(first, Outcome::Error { .. }), "{sent}: {first:?}");
        for declared in [
            "(Control NAME)",
            "(Control NAME :default 3)",
            "(Trigger NAME)",
        ] {
            assert_eq!(answer(declared, "st"), first, "{declared} {sent}");
            // These two names no declaration may have (PORT-52).
            for name in ["show", "system"] {
                let Outcome::Error { mut findings } = answer(declared, name) else {
                    panic!("{declared} {name} {sent}");
                };
                findings.retain(|of| of.code != "E-NAME-05");
                assert_eq!(
                    Outcome::Error { findings },
                    first,
                    "{declared} {name} {sent}"
                );
            }
        }
    }
}

/// PORT-29, SRC-16: a Control that nobody moves is its `:default`.
#[test]
fn a_control_nobody_moves_is_its_default() {
    for value in [
        "0.5",
        "3",
        "true",
        "\"s\"",
        ":k",
        "(+ 0.1 0.2)",
        "(seconds 2)",
    ] {
        assert_eq!(
            ticks(&format!("(Control c :default {value}) (control c)")),
            ticks(value),
            "{value}"
        );
    }
}

/// PORT-20, PORT-26: three ways to read a Control give one value.
#[test]
fn a_control_is_an_output_of_show() {
    let island = |head: &str, read: &str| {
        format!(
            "(Control c :default 0.5 :range [-1 1]) (Trigger t) \
             (defisland a :tick 40 {head} :out [(n Float :init 0.0)] (send {read} -> n)) (port a n)"
        )
    };
    for script in SCRIPTS {
        let of = |head: &str, read: &str| ticks(&format!("{}{script}", island(head, read)));
        let control = of("", "(control c)");
        assert_eq!(of("", "(port show c)"), control, "{script}");
        assert_eq!(of(":in [(c Float :from show)]", "c"), control, "{script}");
    }
}

/// SRC-19, SRC-20, SRC-22: `(fired? t)` says whether events of the trigger came, however they are
/// read.
#[test]
fn a_trigger_fires_where_its_events_come() {
    for script in SCRIPTS {
        let of = |head: &str, read: &str| {
            ticks(&format!(
                "(Control c :default 0.5) (Trigger t) \
                 (defisland a :tick 40 {head} :out [(b Bool :init false)] (send {read} -> b)) \
                 (port a b){script}"
            ))
        };
        let fired = of("", "(fired? t)");
        assert_eq!(of("", "(< 0 (count (port show t)))"), fired, "{script}");
        let head = ":in [(presses (Events Unit) :from t)]";
        assert_eq!(of(head, "(< 0 (count presses))"), fired, "{script}");
        let head = ":in [(t (Events Unit) :from show)]";
        assert_eq!(of(head, "(< 0 (count t))"), fired, "{script}");
    }
}

/// SRC-20, SRC-02: a call of `fired?` with a name that no declaration has is a `Bool` all the same, and only
/// the name is one finding more.
#[test]
fn a_fired_without_its_trigger_is_a_bool() {
    for around in [
        "(+ {} 1)",
        "(if true {} 0.5)",
        "(let [f (fn [] {})] (- (f) 2))",
    ] {
        let of = |call: &str| {
            let text = format!("(Trigger t) {}", around.replace("{}", call));
            match run(&Program::new(&text), &Recording::ticks(TICKS)) {
                Outcome::Error { findings } => findings,
                other => panic!("{text}: {other:?}"),
            }
        };
        let mut unknown = of("(fired? x)");
        let the_name = unknown
            .iter()
            .position(|finding| finding.code == "E-QUELLE-03");
        unknown.remove(the_name.expect("a finding for the name"));
        assert_eq!(unknown, of("(fired? t)"), "{around}");
    }
}

/// SRC-18, ISLAND-25: `:owner`, the order of the marks and that of the declarations change nothing.
#[test]
fn owner_and_order_change_nothing() {
    let read = "(if (fired? t) (- (control c)) (control c))";
    for script in SCRIPTS {
        let of = |tops: &str| ticks(&format!("{tops}{script}"));
        let plain = of(&format!(
            "(Control c :default 0.5 :range [0 1] :slew 0.1) (Trigger t) {read}"
        ));
        for other in [
            format!("(Control c :default 0.5 :range [0 1] :slew 0.1 :owner :x) (Trigger t) {read}"),
            format!("(Trigger t) (Control c :slew 0.1 :range [0 1] :default 0.5) {read}"),
            format!("{read} (Trigger t) (Control c :range [0 1] :default 0.5 :slew 0.1)"),
            format!(
                "(Control b :default 1) (Trigger t) (Control c :default 0.5 :range [0 1] :slew 0.1) {read}"
            ),
        ] {
            assert_eq!(of(&other), plain, "{other}{script}");
        }
    }
}

/// SRC-11: with a `:range` no value lies outside it.
#[test]
fn a_range_holds() {
    for slew in ["", ":slew 0.02", ":slew 1.0"] {
        for script in SCRIPTS {
            let text = format!(
                "(Control c :default 0.5 :range [-1.5 2] {slew}) (Trigger t) (control c){script}"
            );
            for x in floats(&text) {
                assert!((-1.5..=2.0).contains(&x), "{text}: {x}");
            }
        }
    }
}

/// SRC-14, SRC-15: with a `:slew` a Control goes at most its step in each tick of `show`, and there
/// are two of these in one of `main` (PORT-27, ISLAND-23).
#[test]
fn a_slew_makes_no_jump() {
    for (slew, seconds) in [("0.1", 0.1_f32), ("0.5", 0.5), ("2", 2.0)] {
        for script in SCRIPTS {
            let text = format!(
                "(Control c :default 0.5 :range [0 1] :slew {slew}) (Trigger t) (control c){script}"
            );
            let step = 1.0 / (seconds * 120.0);
            let seen = floats(&text);
            for pair in seen.windows(2) {
                let jump = (pair[1] - pair[0]).abs();
                assert!(jump <= 2.0 * step + 4.0 * f32::EPSILON, "{text}: {jump}");
            }
        }
    }
}

/// SRC-24, SRC-16, ZS-26: a swap is no jump either, whatever the new version says of the Control, and one that
/// changes nothing is none at all. A Control that only the new version has begins at its `:default`.
#[test]
fn a_slew_goes_on_after_a_swap() {
    let version = |name: &str, default: &str, options: &str| {
        format!("(Control {name} :default {default} {options}) (control {name})")
    };
    let slewed = ":range [0 1] :slew 0.1";
    let swapped = |first: &str, second: &str| floats(&format!("{first}\n;; === swap 3\n{second}"));
    let step = 1.0 / (0.1 * 120.0);
    for default in ["0.0", "0.25", "1.0"] {
        for before in ["", ":range [0 1]", ":range [-1 2] :slew 2.0", slewed] {
            let first = version("c", "0.5", before);
            let values = swapped(&first, &version("c", default, slewed));
            for two in values.windows(2) {
                assert!((two[1] - two[0]).abs() <= 2.0 * step + 1e-6, "{two:?}");
            }
            let new = version("d", default, slewed);
            let alone = floats(&new);
            assert_eq!(swapped(&first, &new)[3..], alone[..alone.len() - 3]);
        }
        let same = version("c", default, slewed);
        assert_eq!(swapped(&same, &same), floats(&same));
    }
}

/// FIND-02, SRC-12, SRC-17: what the numbers of a Control are found to be does not change because the checker
/// does not know another form, and neither does a script that fits no Control hide an error (ADR-0091).
#[test]
fn what_nobody_knows_hides_no_wrong_control() {
    let found = |text: &str| match run(&Program::new(text), &Recording::of_block(text, 2)) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    };
    for control in [
        "(Control c :default 1.5 :range [0 1])",
        "(Control c :default (* 2.0 3.0) :range [0 (- 3.0 2.0)])",
        "(Control c :default 0.5 :range [0 1] :slew 0.0)",
        "(Control c :default 0.5 :range [1 0])",
    ] {
        let alone = found(control);
        for beside in ["(unheard-of 1)", "( 1 true)", "_"] {
            assert_eq!(found(&format!("{control} {beside}")), alone);
            assert_eq!(found(&format!("{beside} {control}")), alone);
        }
        assert_eq!(found(&format!("{control}\n;; @ 1 nobody 0.5")), alone);
    }
}

/// SRC-12, SRC-17: whether the numbers of a Control fit asks for their values, whichever way they are computed,
/// and whatever is wrong elsewhere (FIND-02).
#[test]
fn a_wrong_number_is_as_wrong_out_of_a_definition() {
    let found = |text: &str| match run(&Program::new(text), &Recording::ticks(1)) {
        Outcome::Error { findings } => findings,
        other => panic!("{text}: {other:?}"),
    };
    for (control, number) in [
        ("(Control c :default NUMBER :range [0.0 1.0])", "2.0"),
        ("(Control c :default 0.5 :range [NUMBER 1.0])", "3.0"),
        ("(Control c :default 0.5 :range [0.0 NUMBER])", "-1.0"),
        ("(Control c :default 0.5 :slew NUMBER)", "0.0"),
    ] {
        for beside in ["1", "(+ 1 true)", "(nobody 1)"] {
            let with = |number: &str| {
                let control = control.replace("NUMBER", number);
                found(&format!(
                    "(defop same [(x Float)] -> Float x)\n{control}\n{beside}"
                ))
            };
            let alone = with(number);
            for call in ["(same IT)", "(let [f same] (f IT))", "(+ 0.0 (same IT))"] {
                assert_eq!(
                    with(&call.replace("IT", number)),
                    alone,
                    "{call}: {control}"
                );
            }
        }
    }
}

/// SRC-12, SRC-13, FALLBACK-15, FIND-02: whether a number of a Control or of a lamp is wrong hangs on what computes it alone:
/// an error in another definition, also in an instance for another type, changes nothing.
#[test]
fn what_a_number_does_not_compute_hides_no_finding() {
    let codes = |text: &str| match run(&Program::new(text), &Recording::ticks(1)) {
        Outcome::Error { findings } => findings.into_iter().map(|of| of.code).collect::<Vec<_>>(),
        other => panic!("{text}: {other:?}"),
    };
    let before = "(definterface Mass [t] (mass [(x t)] -> Float)) (instance Mass Float (mass [x] (* x 9.0))) \
                  (defop same [(x Float)] -> Float x) ";
    for number in [
        "(Control c :default (mass 1.0) :range [0.0 (same 1.0)])",
        "(Control c :default 0.5 :range [(mass 1.0) (same 1.0)])",
        "(DmxOut o :universe 1 :in [(n Float :at 1 :fallback [:hold (value (/ (mass 1.0) (same 0.0)))])])",
    ] {
        let alone = codes(&format!("{before}{number}"));
        assert!(!alone.is_empty(), "{number}");
        for beside in [
            "(instance Mass Bool (mass [x] true))",
            "(defop other [(x Float)] -> Float (+ x true))",
            "(defop other [(x Float)] -> Float (same true))",
            "(Control d :default (same true))",
            "(+ 1 true)",
        ] {
            let own = codes(&format!("{before}{beside}"));
            let both = codes(&format!("{before}{number} {beside}"));
            for code in &alone {
                let count = |of: &[String]| of.iter().filter(|of| *of == code).count();
                assert_eq!(
                    count(&both),
                    count(&alone) + count(&own),
                    "{number} {beside}"
                );
            }
        }
    }
}

/// FIND-12, FIND-15: a number that takes something with an error in it is not found to be wrong itself, whichever way it
/// takes it: from an operator, from what this one calls, from an instance or from a default.
#[test]
fn a_number_out_of_something_wrong_has_no_finding() {
    let codes = |text: &str| match run(&Program::new(text), &Recording::ticks(1)) {
        Outcome::Error { findings } => findings.into_iter().map(|of| of.code).collect::<Vec<_>>(),
        Outcome::Values { .. } => Vec::new(),
        other => panic!("{text}: {other:?}"),
    };
    let control = " (Control c :default (f 7.0) :range [0.0 1.0])";
    for program in [
        "(defop f [(x Float)] -> Float (let [y WRONG] x))",
        "(defop f [(x Float)] -> Float (g x)) (defop g [(x Float)] -> Float (let [y WRONG] x))",
        "(defop f [(x Float) :k (k Int :default WRONG)] -> Float x)",
        "(definterface F [t] (f [(x t)] -> Float)) (instance F Float (f [x] (let [y WRONG] x)))",
        "(defop f [(x Float)] -> Float (m x)) (definterface M [t] (m [(x t)] -> Float)) \
         (instance M Float (m [x] (let [y WRONG] x)))",
    ] {
        let adds_one = |inside: &str| {
            let without = program.replace("WRONG", inside);
            codes(&format!("{without}{control}")) != codes(&without)
        };
        assert!(adds_one("1"), "{program}");
        assert!(!adds_one("(+ 1 true)"), "{program}");
    }
}

/// SRC-08: an input without `:from` reads what the script sends to it, as a Control reads its fader.
#[test]
fn an_open_input_reads_what_is_sent_to_it() {
    let of = |tops: &str, script: &str| ticks(&format!("{tops} (port a n){script}"));
    let input = of(
        "(defisland a :tick 40 :in [(c Float :init 0.5)] :out [(n Float :init 0.0)] (send c -> n))",
        "\n;; @ 0 a c 0.75\n;; @ 4 a c 0.25",
    );
    let control = of(
        "(Control c :default 0.5) \
         (defisland a :tick 40 :in [(c Float :from show)] :out [(n Float :init 0.0)] (send c -> n))",
        "\n;; @ 0 c 0.75\n;; @ 4 c 0.25",
    );
    assert_eq!(input, control);
}

/// SRC-09, ENUM-05, REC-01: a Control gives a record or a case whole, field by field what the value
/// itself gives, before and after someone moves it.
#[test]
fn a_control_gives_a_record_whole() {
    let types = "(defrecord P (a Int) (b E)) (defenum E (K) (L (x Float) Bool))";
    let values = ["(P :a 1 :b (K))", "(P :b (L 0.5 true) :a -3)"];
    for (first, second) in [(0, 1), (1, 0), (1, 1)] {
        let [first, second] = [values[first], values[second]];
        for of in ["it", "it.a", "it.b", "(match it.b ((K) 1.5) ((L x y) x))"] {
            let program = format!(
                "{types} (Control c :default {first}) (let [it (control c)] {of})\n;; @ 4 c {second}"
            );
            let given = ticks(&program);
            let alone = |value: &str| ticks(&format!("{types} (let [it {value}] {of})"));
            let (before, after) = (alone(first), alone(second));
            assert_eq!(given[0], before[0], "{program}");
            assert_eq!(given[TICKS - 1], after[TICKS - 1], "{program}");
            for (k, tick) in given.iter().enumerate() {
                assert!(*tick == before[k] || *tick == after[k], "{program}");
            }
        }
    }
}

/// ADR-0053 sentence 5: a declaration that starts with what it is itself, or that is wrong in what
/// it calls, ends in an answer.
#[test]
fn no_declaration_aborts_the_engine() {
    let reads = "(defop g [(x Int)] -> Float (control c))\n";
    let calls = "(defop h [(k (Fn [Int] Float))] -> Float (k 1))\n";
    let enums = "(defenum E (A) (B))\n(defop w [(x Int)] -> Int (match (B) ((A) x)))\n";
    let wrong = "(defrecord P (a Int))\n(defop v [(x Int)] -> Int (with (P :a x) :b 1))\n";
    for default in [
        "(g 1)",
        "(let [f g] (f 1))",
        "(let [f (fn [x] (g x))] (f 1))",
        "(h g)",
        "(h (fn [x] (g x)))",
        "(w 1)",
        "(match (B) ((A) 9))",
        "(match A (B 1.0))",
        "(v 1)",
        "(abs 1 2)",
    ] {
        for words in ["", " :slew 0.1", " :range [0 5]"] {
            let control = format!("(Control c :default {default}{words})\n(control c)");
            let island = format!(
                "(defisland a :tick 60 :out [(n Float :init {default})] (nothing))\n(port a n)"
            );
            let own = "(defop g [(x Int)] -> Float (port a n))\n";
            for program in [
                format!("{reads}{calls}{enums}{wrong}{control}"),
                format!("{own}{calls}{enums}{wrong}{island}"),
            ] {
                // The outcome counts only as one: the engine did not abort.
                run(&Program::new(&program), &Recording::ticks(TICKS));
            }
        }
    }
}

/// ADR-0053 sentence 5: neither does a form that is not written as one, wherever a Control names
/// what it computes, in the declaration itself or in a definition it calls.
#[test]
fn no_broken_form_in_a_control_aborts_the_engine() {
    for form in [
        "(prev)",
        "(let)",
        "(if)",
        "(fn)",
        "(match)",
        "(for-each)",
        "(+)",
        "(reset-when)",
        // MOD-23: no module has the prefix.
        "F/a",
        "(F/a)",
    ] {
        for words in [
            format!(":slew {form}"),
            format!(":default {form}"),
            format!(":default 0.5 :slew {form}"),
            format!(":default 0.5 :range [0 {form}]"),
            format!(":default 0.5 :range [{form} 1] :slew 0.1"),
            format!(":default {form} :range [0 1]"),
            ":default (f) :range [0 1]".to_string(),
        ] {
            for text in [
                format!("(Control c {words})\n1"),
                format!("(defop f [] -> Float {form})\n(Control c {words})\n(control c)"),
                format!("(defop f [] -> Float 1.0)\n(Control c {words})\n{form}"),
            ] {
                let outcome = run(&Program::new(&text), &Recording::ticks(TICKS));
                assert!(!matches!(outcome, Outcome::Values { .. }), "{text}");
            }
        }
    }
}

/// PLUG-20: a `NoteOff` for a note that is not held changes nothing for whoever reads the notes, also where the instrument
/// was gone in between, which ends each (DEVICE-42).
#[test]
fn what_ends_no_note_does_not_arrive() {
    let reads = [
        "(count (port tasten notes))",
        "(for-each [e (port tasten notes)] (match e ((NoteOn n s) n) ((NoteOff n) (- 0 n))))",
        "(+ (prev n 0) (fold 0 (for-each [e (port tasten notes)] (match e ((NoteOn _ _) 1) ((NoteOff _) -1))) +))",
    ];
    let mut chance = 7_u32;
    let mut next = |most: u32| {
        chance = chance.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (chance >> 16) % most
    };
    let mut dropped = 0;
    for _ in 0..200 {
        let (mut all, mut heard) = (String::new(), String::new());
        let (mut held, mut is_there) = ([0_u32; 3], true);
        for k in 0..12 {
            let note = next(3);
            let line = match next(8) {
                0..3 if is_there => {
                    held[note as usize] += 1;
                    format!("notes (NoteOn {note} 0.5)")
                }
                3..7 if is_there => {
                    let line = format!("notes (NoteOff {note})");
                    match held[note as usize] {
                        0 => {
                            all += &format!("\n;; @ {k} tasten {line}");
                            dropped += 1;
                            continue;
                        }
                        _ => held[note as usize] -= 1,
                    }
                    line
                }
                7 => {
                    held = [0; 3];
                    is_there = !is_there;
                    [":gone", ":back"][usize::from(is_there)].to_string()
                }
                _ => continue,
            };
            let line = format!("\n;; @ {k} tasten {line}");
            all += &line;
            heard += &line;
        }
        for read in reads {
            let program = format!("(MidiIn tasten)\n(let [n {read}] n)");
            assert_eq!(ticks(&(program.clone() + &all)), ticks(&(program + &heard)));
        }
    }
    assert!(dropped > 100);
}
