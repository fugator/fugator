//! Relations between programs of several modules (AGENTS.md rule 30). What a program gives is not
//! stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, run};

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(5))
}

fn ticks(text: &str) -> Vec<Tick> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// The modules as one block, the first of them the root.
fn block(modules: &[&str]) -> String {
    modules.join("\n;; ---\n")
}

/// Definitions, the names among them that the expression of `main` names, and that expression.
const PROGRAMS: &[(&str, &[&str], &str)] = &[
    (
        "(defop doppelt [(x Int)] -> Int (* x 2))",
        &["doppelt"],
        "(doppelt (doppelt 3))",
    ),
    (
        "(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))",
        &["zaehler"],
        "(+ (zaehler) (* 10 (zaehler)))",
    ),
    (
        "(defrecord Punkt (x Int) (y Int))\n(defop quer [(p Punkt)] -> Int (+ p.x p.y))",
        &["Punkt", "quer"],
        "(let [n (+ (prev n 0) 1)] (quer (with (Punkt :x 1 :y 2) :x n)))",
    ),
    (
        "(defenum Form (Kreis (r Int)) (Leer))",
        &["Kreis", "Leer"],
        "(let [n (+ (prev n 0) 1)] (match (if (< n 3) (Kreis n) (Leer)) ((Kreis r) r) ((Leer) 0)))",
    ),
    (
        "(definterface Mass [t] (mass [(a t)] -> Int))\n(instance Mass Int (mass [a] (* a 3)))\n\
         (defop zweimal [(a t)] -> Int :where [(Mass t)] (+ (mass a) (mass a)))",
        &["mass", "zweimal"],
        "(+ (mass 1) (zweimal 5))",
    ),
];

/// The same with what a module declares: a Control, a trigger, something `Stored`, an island and its output. A
/// definition may have the name of one of them.
const DECLARATIONS: &[(&str, &[&str], &str)] = &[
    ("(Control hell :default 3)", &["hell"], "(control hell)"),
    (
        "(Control hell :default 3)\n(defop hell [] -> Int 5)",
        &["hell"],
        "(+ (control hell) (hell))",
    ),
    ("(Trigger blitz)", &["blitz"], "(fired? blitz)"),
    (
        "(Stored stand :type Int :else 1)",
        &["stand"],
        "(let [n (+ (prev n 0) (stored stand))] (Save stand n) n)",
    ),
    (
        "(defisland uhr :tick 30 :out [(n Int :init 0)]\n (let [c (+ (prev c 0) 1)] (send c -> n)))",
        &["uhr"],
        "(port uhr n)",
    ),
];

/// The expression with a prefix before each of these names.
fn prefixed(main: &str, names: &[&str], prefix: &str) -> String {
    let mut out = String::new();
    let is_part = |c: char| c.is_alphanumeric() || c == '-';
    let mut word = String::new();
    for c in main.chars().chain([' ']) {
        if is_part(c) {
            word.push(c);
            continue;
        }
        if names.contains(&word.as_str()) {
            out.push_str(prefix);
        }
        out.push_str(&word);
        word.clear();
        out.push(c);
    }
    out
}

/// MOD-01, MOD-07, MOD-08, MOD-19, MOD-33: definitions may stand in a module of their own, and it
/// does not matter how a name comes from there.
#[test]
fn definitions_can_stand_in_another_module() {
    for (definitions, names, main) in PROGRAMS.iter().chain(DECLARATIONS) {
        let whole = ticks(&format!("{definitions}\n{main}"));
        let module = format!("(module teile)\n{definitions}");
        for root in [
            format!("(use teile)\n{main}"),
            format!("(module haupt)\n(use teile)\n{main}"),
            format!("(use teile :only [{}])\n{main}", names.join(" ")),
            format!("(use teile :as t)\n{}", prefixed(main, names, "t/")),
        ] {
            assert_eq!(ticks(&block(&[&root, &module])), whole, "{root}");
        }
    }
}

/// MOD-33: a module that nothing reaches is no part of the program, and in which order the modules
/// stand behind the root changes nothing.
#[test]
fn modules_nobody_uses_and_their_order_change_nothing() {
    for (definitions, _, main) in PROGRAMS {
        let root = format!("(use teile)\n{main}");
        let module = format!("(module teile)\n{definitions}");
        let alone = ticks(&block(&[&root, &module]));
        for other in [
            "(module fremd)\n(defop doppelt [(x Int)] -> Int (* x 5))",
            "(module fremd)\n(use teile)\n(+ 1 true)",
            "(module fremd)",
        ] {
            assert_eq!(ticks(&block(&[&root, &module, other])), alone, "{main}");
            assert_eq!(ticks(&block(&[&root, other, &module])), alone, "{main}");
        }
    }
}

/// SWAP-02, SWAP-05, SWAP-08, MOD-33: neither the order in which the modules stand nor one that
/// nothing reaches makes a swap lose what the operators of a module hold. Where the model leaves the
/// rules because it counts the modules, the engine stops.
#[test]
fn a_swap_finds_a_module_wherever_it_stands() {
    let root = "(use links rechts)\n(+ (zaehle 1) (zaehle-mit 10))";
    let one = |name: &str, operator: &str| {
        format!("(module {name})\n(defop {operator} [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))")
    };
    let (left, right) = (one("links", "zaehle"), one("rechts", "zaehle-mit"));
    let old = block(&[root, &left, &right]);
    let plain = ticks(&old);
    let mut agreed = 0;
    for new in [
        block(&[root, &left, &right]),
        block(&[root, &right, &left]),
        block(&[root, "(module fremd)", &left, &right]),
        block(&[root, &left, "(module fremd)", &right]),
    ] {
        match answer(&format!("{old}\n;; === swap 2\n{new}")) {
            Outcome::Values { ticks, .. } => {
                assert_eq!(ticks, plain, "{new}");
                agreed += 1;
            }
            Outcome::Stop { findings, .. } => assert!(findings.is_empty(), "{new}"),
            other => panic!("{new}: {other:?}"),
        }
    }
    assert!(agreed > 0);
}

/// MOD-04, SWAP-02, SWAP-07, STORE-03: a value with a type of a module stays the same value where the
/// modules stand in another order: in a `Stored`, in a cell and as the key of an element. Where the
/// model takes it for another one, the engine stops.
#[test]
fn a_value_keeps_its_type_wherever_the_module_stands() {
    let modules = [
        "(module eins)\n(defenum Farbe (Blau) (Rot))",
        "(module zwei)\n(defenum Farbe (Rot) (Blau))",
    ];
    let uses = "(use eins :as e)\n(use zwei :as z)\n(defrecord Bild (farbe z/Farbe))\n";
    let is_red = "(match b.farbe ((z/Rot) 1) ((z/Blau) 2))";
    for (names, main) in [
        (
            "(Stored s :type Bild :else (Bild :farbe (z/Rot)))\n",
            format!("(let [b (stored s)] (Save s (Bild :farbe (z/Blau))) {is_red})"),
        ),
        (
            "",
            format!(
                "(let [t (+ (prev t 0) 1)\n\
                 \x20     b (if (= t 1) (Bild :farbe (z/Blau)) (prev b (Bild :farbe (z/Rot))))]\n\
                 \x20 {is_red})"
            ),
        ),
        (
            "",
            "(for-each [f [(z/Rot) (z/Blau)] :key f] (let [n (+ (prev n 0) 1)] n))".to_string(),
        ),
    ] {
        let root = format!("{uses}{names}{main}");
        let old = block(&[&root, modules[0], modules[1]]);
        let plain = ticks(&old);
        assert_eq!(ticks(&format!("{old}\n;; === swap 2\n{old}")), plain);
        let new = block(&[&root, modules[1], modules[0]]);
        assert_eq!(ticks(&new), plain, "{new}");
        match answer(&format!("{old}\n;; === swap 2\n{new}")) {
            Outcome::Values { ticks, .. } => assert_eq!(ticks, plain, "{new}"),
            Outcome::Stop { findings, .. } => assert!(findings.is_empty(), "{new}"),
            other => panic!("{new}: {other:?}"),
        }
    }
}

/// MOD-01, MOD-03, MOD-04: a name that two modules define means two things, as two names would.
#[test]
fn equal_names_of_two_modules_are_apart() {
    let module = |name: &str, helper: &str, factor: usize| {
        format!(
            "(module {name})\n(defrecord Mass{helper} (n Int))\n\
             (defop hilfe{helper} [(x Int)] -> Mass{helper} (Mass{helper} :n (* x {factor})))\n\
             (defop {name}-von [(x Int)] -> Int (let [m (hilfe{helper} x) k (+ (prev k 0) m.n)] k))"
        )
    };
    let root = "(use links rechts)\n(+ (links-von 1) (* 100 (rechts-von 2)))";
    let same = block(&[root, &module("links", "", 3), &module("rechts", "", 7)]);
    let apart = block(&[root, &module("links", "-l", 3), &module("rechts", "-r", 7)]);
    assert_eq!(ticks(&same), ticks(&apart));
}

/// MOD-10: a definition of the module itself hides one of the same name that `use` brings.
#[test]
fn a_name_of_its_own_hides_one_that_comes() {
    let root = "(use teile)\n(defop f [(x Int)] -> Int (+ x 1))\n(+ (f 1) (g 1))";
    let with = |more: &str| {
        let module = format!("(module teile)\n(defop g [(x Int)] -> Int (* x 10))\n{more}");
        ticks(&block(&[root, &module]))
    };
    assert_eq!(with("(defop f [(x Int)] -> Int (* x 1000))"), with(""));
}

/// ADR-0075: a module behind the first `;; ---` says its name; at any other block the engine stops
/// and finds nothing.
#[test]
fn a_module_without_a_name_stops() {
    for text in [
        "1\n;; ---\n2",
        "1\n;; ---\n",
        "1\n;; ---\n(module m)\n;; ---\n1",
    ] {
        match answer(text) {
            Outcome::Stop { findings, .. } => assert!(findings.is_empty(), "{text}"),
            other => panic!("{text}: {other:?}"),
        }
    }
}

/// DEFOP-31, MOD-11, MOD-13, MOD-23: a chain says what the calls say that it writes out, also where what it hands on
/// is a name that another module holds, or that none holds. The model reads the words of a module before it writes
/// a chain out; where that is not the same, the engine stops and finds nothing.
#[test]
fn a_chain_names_what_its_calls_name() {
    let held = [
        "",
        "(Control h :default 3)",
        "(Trigger h)",
        "(Stored h :type Int :else 1)",
        "(defop h [] -> Int 2)",
        "(Control h :default 3)\n(defop h [] -> Int 2)",
        "(defisland h :tick 30 :out [(n Int :init 0)] (send 1 -> n))",
        "(defrecord h (n Int))",
    ];
    let ways = [
        ("(|> NAME (control))", "(control NAME)"),
        ("(|> NAME (control) (+ 1))", "(+ (control NAME) 1)"),
        ("(|> NAME (stored))", "(stored NAME)"),
        ("(|> NAME (fired?))", "(fired? NAME)"),
        ("(|> NAME (count))", "(count NAME)"),
        ("(|> NAME (port n))", "(port NAME n)"),
        ("(|> h (port NAME))", "(port h NAME)"),
        ("(|> NAME (Save 1))", "(Save NAME 1)"),
        ("(|> h (Save NAME))", "(Save h NAME)"),
        ("(|> NAME (not) (stored))", "(stored (not NAME))"),
        ("(|> (count [NAME]) (+ 1))", "(+ (count [NAME]) 1)"),
        ("(|> (NAME) (+ 1) (* 2))", "(* (+ (NAME) 1) 2)"),
        ("(|> 1 (NAME) (NAME))", "(NAME (NAME 1))"),
    ];
    let (mut agreed, mut stopped) = (0, 0);
    for (held, used) in held.iter().flat_map(|held| {
        ["", "(use teile)", "(use teile :as x)", "(use fern)"].map(|used| (held, used))
    }) {
        let here = "(defop k [(n Int)] -> Int n)";
        for (chain, calls) in ways {
            // A stage is a call, and none begins with a field path.
            let path = (!chain.contains("(NAME)")).then_some("h.n");
            for name in ["h", "x/h", "teile/h", "y/h", "k"].into_iter().chain(path) {
                let of = |main: &str| {
                    let root = format!("{used}\n{here}\n{}", main.replace("NAME", name));
                    let far = "(module fern)\n(use teile)";
                    answer(&block(&[&root, &format!("(module teile)\n{held}"), far]))
                };
                match (of(chain), of(calls)) {
                    (Outcome::Stop { findings, .. }, _) | (_, Outcome::Stop { findings, .. }) => {
                        assert!(findings.is_empty(), "{held}\n{used}\n{chain} of {name}");
                        stopped += 1;
                    }
                    (chained, called) => {
                        assert_eq!(chained, called, "{held}\n{used}\n{chain} of {name}");
                        agreed += 1;
                    }
                }
            }
        }
    }
    // At three of the ways the model tells nearly every name otherwise.
    assert!(3 * agreed > stopped, "{agreed} agree, {stopped} stop");
}

/// MATCH-09, MOD-23: a branch is a pattern and an expression, so what stands in it means the same, whatever name the
/// pattern binds, also that of a form that reads a declaration or of one that defines something.
#[test]
fn a_branch_is_no_call() {
    let bound = ["stored", "port", "control", "age", "count", "send"];
    // No pattern binds the name of a core form (LET-10).
    let refused = ["use", "module", "defop", "defisland", "defrecord"];
    let forms = bound.map(|form| (form, "sonst")).into_iter();
    let forms: Vec<_> = forms.chain(refused.map(|form| (form, "let"))).collect();
    let held = [
        "",
        "(Control h :default 3)",
        "(Stored h 4)",
        "(defop h [] -> Int 2)",
    ];
    let inside = ["NAME", "(NAME)", "(+ NAME 1)", "(+ (NAME) 1)", "[NAME 1]"];
    let (mut agreed, mut stopped) = (0, 0);
    for (held, used) in held
        .iter()
        .flat_map(|held| ["", "(use teile)", "(use teile :as x)"].map(|used| (held, used)))
    {
        for (&(form, other), inside) in
            (forms.iter()).flat_map(|form| inside.map(|inside| (form, inside)))
        {
            for name in ["h", "x/h", "y/h"] {
                let inside = inside.replace("NAME", name);
                for branches in ["(match 1 (WORD OF))", "(match 1 (2 0) (WORD OF))"] {
                    let of = |word: &str| {
                        let main = branches.replace("WORD", word).replace("OF", &inside);
                        answer(&block(&[
                            &format!("{used}\n{main}"),
                            &format!("(module teile)\n{held}"),
                        ]))
                    };
                    match (of(form), of(other)) {
                        (Outcome::Stop { .. }, _) | (_, Outcome::Stop { .. }) => stopped += 1,
                        (one, other) => {
                            assert_eq!(one, other, "{held}\n{used}\n{form} at {inside}");
                            agreed += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(2 * agreed > stopped, "{agreed} agree, {stopped} stop");
}

/// `72-sources`: the value of a line of a script is read by the module in whose text the line stands, so a name there
/// means what it means in that module.
#[test]
fn a_line_of_a_script_is_read_by_its_module() {
    let show = |lines: [&str; 3], root: &str, module: &str| {
        let root = format!(
            "{root}(defop wert [] -> Float 1.0)\n(Control k :default 0.0)\n(control k){}",
            lines[0]
        );
        let teile = format!(
            "(module teile)\n(defop wert [] -> Float 2.0)\n(defop mehr [(x Float)] -> Float (+ x (wert))){}",
            lines[1]
        );
        let last = format!("(module letzte)\n{module}{}", lines[2]);
        let text = block(&[&root, &teile, &last]);
        match run(&Program::new(&text), &Recording::of_block(&text, 5)) {
            Outcome::Values { ticks, .. } => ticks,
            other => panic!("{text}: {other:?}"),
        }
    };
    let last = "(use teile :as t)\n(defop wert [] -> Float 3.0)\n";
    for root in ["(use teile)\n(use letzte)\n", "(use letzte)\n"] {
        let written = [
            "\n;; @ 1 k (wert)",
            "\n;; @ 3 k (wert)\n;; @ 4 k (mehr 0.5)",
            "\n;; @ 5 k (wert)\n;; @ 7 k (t/mehr (wert))",
        ];
        let computed = [
            "\n;; @ 1 k 1.0",
            "\n;; @ 3 k 2.0\n;; @ 4 k (+ 0.5 2.0)",
            "\n;; @ 5 k 3.0\n;; @ 7 k (+ 3.0 2.0)",
        ];
        assert_eq!(
            show(written, root, last),
            show(computed, root, last),
            "{root}"
        );
    }
}

/// Definitions with state, and types of which cells hold values.
const COUNTS: &str = "(defrecord Stand (n Int) (lage Lage))\n(defenum Lage (Aus) (An Int))\n\
    (definterface Zahl [t] (zahl [(x t)] -> Int))\n(instance Zahl Int (zahl [x] x))\n\
    (defop weiter [(s Stand) (k Int)] -> Stand (Stand :n (+ s.n k) :lage (An s.n)))\n\
    (defop zaehler [(k Int)] -> Int\n\
    \u{20} (let [s (weiter (prev s (Stand :n 0 :lage (Aus))) k)] s.n))\n\
    (defop summe [(x a)] -> Int :where [(Zahl a)] (let [n (+ (prev n 0) (zahl x))] n))";

/// What `main` computes with them.
const WITH_THEM: &str = "(let [k (Stand :n (+ (let [v (prev k (Stand :n 0 :lage (Aus)))] v.n) 1)\n\
    \u{20}                :lage (An 7))\n\
    \u{20}     l (prev l (An 3))\n\
    \u{20}     e (every-when (= k.n 1) (let [s (Stand :n k.n :lage (Aus))] s.n))]\n\
    \u{20} [k.n (zaehler 2) (summe 3) (match l ((An n) n) ((Aus) 0)) e (match k.lage ((An n) n) ((Aus) 0))])";

/// P15 of ADR-0074, SWAP-04, SWAP-70: what a swap finds as it was in another module stays what it was, wherever it goes from
/// there and whatever comes in its place: nothing gets lost, and no `every-when` runs again.
#[test]
fn what_wanders_to_another_module_stays_what_it_was() {
    let (types, others) = COUNTS.split_at(COUNTS.find("(definterface").unwrap());
    let root = |uses: &str| format!("(module haupt)\n{uses}\n{WITH_THEM}");
    let module = |name: &str, of: &str| format!("(module {name})\n{of}");
    let others = format!("(use t.u)\n{others}");
    let alike =
        "(defrecord Stand (x Float))\n(defenum Lage (An) (Weg))\n(defop zaehler [] -> Int 1)";
    let ways = [
        format!("{COUNTS}\n{WITH_THEM}"),
        block(&[&root("(use a)"), &module("a", COUNTS)]),
        block(&[&root("(use b)"), &module("b", COUNTS)]),
        block(&[
            &root("(use b)\n(use a :as x)"),
            &module("a", alike),
            &module("b", COUNTS),
        ]),
        block(&[
            &root("(use t.u b)"),
            &module("t.u", types),
            &module("b", &others),
        ]),
    ];
    let plain = ticks(&ways[0]);
    for (k, first) in ways.iter().enumerate() {
        for (j, second) in ways.iter().enumerate() {
            let third = &ways[(k + j) % ways.len()];
            let text = format!("{first}\n;; === swap 2\n{second}\n;; === swap 4\n{third}");
            assert_eq!(ticks(&text), plain, "{text}");
        }
    }
}

/// SWAP-70, EVERY-20: two interfaces that change places are the ones that they were, so an `every-when` that calls a method
/// of one does not run again; it does where the word that stands there means the method of the other one now.
#[test]
fn two_interfaces_can_change_places() {
    let interface = |by: &str, of: &str| {
        format!(
            "(definterface Zahl [t] (zahl [({of} t)] -> Int))\n\
             (instance Zahl Int (zahl [n] (* {by} n)))"
        )
    };
    let [one, two] = [interface("1", "x"), interface("2", "y")];
    let program = |uses: [&str; 2], [a, b]: [&str; 2]| {
        let root = format!(
            "(module haupt)\n(use {} :as x)\n(use {} :as y)\n\
             (let [t (+ (prev t 0) 1)]\n\
             \u{20} [t (every-when (= t 1) (* 10 (x/zahl t))) (every-when (= t 1) (y/zahl t))])",
            uses[0], uses[1]
        );
        block(&[
            &root,
            &format!("(module a)\n{a}"),
            &format!("(module b)\n{b}"),
        ])
    };
    let first = program(["a", "b"], [&one, &two]);
    let went = program(["b", "a"], [&two, &one]);
    let third = |second: &str| format!("{first}\n;; === swap 2\n{second}\n;; === swap 4\n{first}");
    assert_eq!(ticks(&third(&went)), ticks(&first), "{went}");
    let other = program(["a", "b"], [&two, &one]);
    assert_ne!(ticks(&third(&other)), ticks(&first), "{other}");
}

/// SWAP-04, SWAP-70: an operator goes with the interface whose method it calls. So where two modules change what they hold,
/// its call goes on behind the name of the other module as if nothing had changed, and behind that of the same one, where
/// it stands as it stood, with the method that is there now.
#[test]
fn an_operator_goes_with_the_interface_that_it_calls() {
    let module = |by: &str, more: &str| {
        format!(
            "(definterface Zahl [t] (zahl [(x t)] -> Int){more})\n\
             (instance Zahl Int (zahl [n] (* {by} n)){})\n\
             (defop summe [(s Int)] -> Int (let [n (+ (prev n 0) (zahl s))] n))",
            match more {
                "" => "",
                _ => " (halb [n] n)",
            }
        )
    };
    let [one, two] = [module("1", ""), module("2", " (halb [(x t)] -> Int)")];
    let program = |of: &str, [a, b]: [&str; 2]| {
        let root = format!(
            "(module haupt)\n(use a :as x)\n(use b :as y)\n\
             (let [t (+ (prev t 0) 1)] [t ({of}/summe t)])"
        );
        block(&[
            &root,
            &format!("(module a)\n{a}"),
            &format!("(module b)\n{b}"),
        ])
    };
    let first = program("x", [&one, &two]);
    let swapped = |second: &str| ticks(&format!("{first}\n;; === swap 2\n{second}"));
    let changed = [two.as_str(), one.as_str()];
    assert_eq!(swapped(&program("y", changed)), ticks(&first));
    let other_method = swapped(&program("x", [&two, &two]));
    assert_eq!(swapped(&program("x", changed)), other_method);
    assert_ne!(other_method, ticks(&first));
}

/// MOD-21, SWAP-04, SWAP-05, SWAP-70: a call finds its state again whether the name of the operator stands behind a prefix or
/// not, also where no binding tells which call it is, and also where the operator has just gone into a module of its own.
#[test]
fn a_prefix_makes_no_other_operator() {
    let counter = "(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))\n\
        (defop doppelt [(s Int)] -> Int (* 2 (zaehler s)))";
    let main = |of: &str, by: &str| {
        format!(
            "[(* {by} ({of}zaehler 1)) (* {by} ({of}doppelt 3))\n\
             (fold 0 (for-each [i [1 2]] (* {by} ({of}zaehler i))) (fn [a b] (+ a b)))]"
        )
    };
    let ways = |by: &str| {
        let with = |uses: &str, of: &str| {
            let root = format!("(module haupt)\n{uses}\n{}", main(of, by));
            block(&[&root, &format!("(module b)\n{counter}")])
        };
        [
            format!("{counter}\n{}", main("", by)),
            with("(use b)", ""),
            with("(use b :as x)", "x/"),
            with("(use b :as y)", "y/"),
        ]
    };
    let [first, second] = [ways("1"), ways("10")];
    let swapped = |was: &str, is: &str| ticks(&format!("{was}\n;; === swap 3\n{is}"));
    let plain = swapped(&first[0], &second[0]);
    for was in &first {
        for is in &second {
            assert_eq!(swapped(was, is), plain, "{was}\n{is}");
        }
    }
}

/// SWAP-04, SWAP-05, SWAP-71: a counter goes on where its code changes, and nothing takes its state away: no copy of what it
/// was in another module, and none that was there and goes.
#[test]
fn a_copy_in_another_module_takes_nothing() {
    let counter =
        |by: &str| format!("(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) {by})] n))");
    let of = |calls: [&str; 2], modules: &[(&str, &str)]| {
        let uses: String = modules
            .iter()
            .map(|(name, _)| format!("(use {name} :as {name})"))
            .collect();
        let main = format!(
            "(let [t (+ (prev t 0) 1)] [({} t) ({} 10)])",
            calls[0], calls[1]
        );
        let modules = modules
            .iter()
            .map(|(name, by)| format!("(module {name})\n{}", counter(by)));
        let all: Vec<String> = [format!("(module haupt)\n{uses}\n{main}")]
            .into_iter()
            .chain(modules)
            .collect();
        block(&all.iter().map(String::as_str).collect::<Vec<_>>())
    };
    let swapped = |first: &str, second: &str| ticks(&format!("{first}\n;; === swap 3\n{second}"));
    let (is, was) = ("(* 5 s)", "s");
    let one = ["a/zaehler"; 2];
    let first = of(one, &[("a", was)]);
    let plain = swapped(&first, &of(one, &[("a", is)]));
    for modules in [
        [("a", is), ("b", was)],
        [("b", was), ("a", is)],
        [("a", is), ("b", is)],
    ] {
        assert_eq!(swapped(&first, &of(one, &modules)), plain, "{modules:?}");
    }

    let both = [("a", was), ("b", was)];
    let stays = swapped(&first, &first);
    for (calls, then) in [
        (["a/zaehler", "b/zaehler"], one),
        (["b/zaehler", "b/zaehler"], one),
        (["b/zaehler", "a/zaehler"], ["b/zaehler"; 2]),
    ] {
        let left = &both[usize::from(then != one)];
        let swapped = swapped(&of(calls, &both), &of(then, &[*left]));
        assert_eq!(swapped, stays, "{calls:?}");
    }

    // Each has the code of the other one now, and so its counts.
    let two = of(["a/zaehler", "b/zaehler"], &[("a", was), ("b", is)]);
    let crossed = of(["b/zaehler", "a/zaehler"], &[("a", is), ("b", was)]);
    assert_eq!(swapped(&two, &crossed), swapped(&two, &two));
}

/// EVERY-16: a text in quotes is no name, whatever stands in it: at a swap another one is another code, also where it looks
/// like a name with the mark of a module.
#[test]
fn a_text_in_quotes_is_no_name() {
    let of = |text: &str| {
        let main = "(module haupt)\n(use teile)\n\
                    (let [t (+ (prev t 0) 1)] (every-when (= t 1) (wert t \"<text>\")))";
        let part =
            "(module teile)\n(defop wert [(t Int) (of String)] -> Int (if (= of \"x\") 0 t))";
        block(&[&main.replace("<text>", text), part])
    };
    let swapped = |from: &str, to: &str| ticks(&format!("{}\n;; === swap 3\n{}", of(from), of(to)));
    let stays = swapped("a", "a");
    assert_ne!(swapped("a", "b"), stays);
    for (from, to) in [("a{0}", "a{1}"), ("a{haupt}", "a{teile}"), ("{0}", "")] {
        assert_eq!(swapped(from, to), swapped("a", "b"), "{from} {to}");
        assert_eq!(swapped(from, from), stays, "{from}");
    }
}

/// SWAP-43, SWAP-71: where all copies of an operator become the one that stays, each call goes on with what it has counted,
/// however many there were, in whichever order the modules stand and whichever stays.
#[test]
fn copies_that_become_one_keep_what_they_counted() {
    let counter = "(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))";
    let names = ["a", "b", "c", "d"];
    let program = |modules: &[&str], calls: &[&str]| {
        let uses = modules.iter().map(|of| format!("(use {of} :as {of})\n"));
        let calls = calls.iter().enumerate();
        let calls: Vec<String> = calls
            .map(|(k, of)| format!("({of}/zaehler {})", 10_i32.pow(k as u32)))
            .collect();
        let uses: String = uses.collect();
        let root = format!("(module haupt)\n{uses}[{}]", calls.join(" "));
        let held = modules.iter().map(|of| format!("(module {of})\n{counter}"));
        let all: Vec<String> = std::iter::once(root).chain(held).collect();
        block(&all.iter().map(String::as_str).collect::<Vec<_>>())
    };
    for many in 2..=names.len() {
        for turned in [false, true] {
            let mut copies = names[..many].to_vec();
            if turned {
                copies.reverse();
            }
            let first = program(&copies, &names[..many]);
            let plain = ticks(&first);
            for stays in &names[..many] {
                let second = program(&[stays], &vec![*stays; many]);
                let swapped = format!("{first}\n;; === swap 3\n{second}");
                assert_eq!(ticks(&swapped), plain, "{swapped}");
            }
        }
    }
}

/// SWAP-70, SWAP-71, EVERY-20: an `every-when` over an operator that is another one now runs again, and one over the same
/// operator in another module does not, also where a copy of it stood in that module before.
#[test]
fn a_body_runs_again_only_where_its_operator_is_another_one() {
    let module =
        |name: &str, by: &str| format!("(module {name})\n(defop mal [(x Int)] -> Int (* {by} x))");
    let program = |of: &str, modules: &[(&str, &str)]| {
        let uses: String = modules
            .iter()
            .map(|(name, _)| format!("(use {name} :as {name})\n"))
            .collect();
        let root = format!(
            "(module haupt)\n{uses}(let [t (+ (prev t 0) 1)] (every-when (= t 1) ({of}/mal t)))"
        );
        let held = modules.iter().map(|(name, by)| module(name, by));
        let all: Vec<String> = std::iter::once(root).chain(held).collect();
        block(&all.iter().map(String::as_str).collect::<Vec<_>>())
    };
    let first = program("a", &[("a", "2"), ("b", "2")]);
    let plain = ticks(&first);
    let swapped = |second: &str| ticks(&format!("{first}\n;; === swap 3\n{second}"));
    for (same, other) in [
        (program("b", &[("b", "2")]), program("b", &[("b", "3")])),
        (program("a", &[("a", "2")]), program("a", &[("a", "3")])),
    ] {
        assert_eq!(swapped(&same), plain, "{same}");
        assert_ne!(swapped(&other), plain, "{other}");
    }
}

/// SCORE-40, MOD-24: the words of a score lie in the module `time`, as others of the library do, so a program can define
/// each of them itself, and its own meaning counts there.
#[test]
fn a_word_of_the_score_is_free_for_the_program() {
    for word in [
        "clip", "clips", "edit", "play", "record", "score", "score-at",
    ] {
        let of = |name: &str| {
            ticks(&format!(
                "(defop {name} [(x Int)] -> Int (* 2 x))\n({name} 21)"
            ))
        };
        assert_eq!(of(word), of("eigen"), "{word}");
    }
    for word in ["Clip", "Edit", "Insert", "Remove", "Replace", "Score"] {
        let of = |name: &str| {
            ticks(&format!(
                "(defrecord {name} (x Int))\n(let [e ({name} :x 21)] e.x)"
            ))
        };
        assert_eq!(of(word), of("Eigen"), "{word}");
    }
}

/// `72-sources`, MOD-24: in a line of a script a name that no module of the program gives is no value, wherever its prefix
/// would point to; the program itself says what it says without that line, and nothing panics.
#[test]
fn a_line_with_a_name_of_a_module_that_is_not_there_is_refused() {
    let program = |uses: &str, line: &str| {
        let root = format!("{uses}\n(Control k :default 0.0)\n(control k)\n{line}");
        block(&[&root, "(module b)\n(defop wert [] -> Float 8.0)"])
    };
    for uses in ["", "(use b)", "(use b :as x)"] {
        for name in ["y/wert", "nirgends/wert", "b.c/wert"] {
            let text = program(uses, &format!(";; @ 1 k ({name})"));
            let read = Recording::of_block(&text, 5);
            let answer = run(&Program::new(&text), &read);
            assert!(
                !matches!(answer, Outcome::Values { .. }),
                "{text}: {answer:?}"
            );
            assert!(matches!(
                run(&Program::new(&program(uses, "")), &Recording::ticks(5)),
                Outcome::Values { .. }
            ));
        }
    }
}

/// ADR-0133, MOD-30: behind `count` a word is the device of that name that the module sees, also where the program defines
/// the name, but not where a `let` or a parameter binds it; and nowhere else.
#[test]
fn a_device_behind_count_comes_before_a_definition() {
    let devices = [
        "(Images NAME :folder \"bilder/\" :watch true)",
        "(OscIn NAME :port 9000 :out [(e (Events Int))])",
    ];
    let found = |text: &str| match answer(text) {
        Outcome::Error { findings } => format!("{findings:?}"),
        other => format!("{other:?}"),
    };
    for device in devices {
        let module = format!("(module geraete)\n{}", device.replace("NAME", "klick"));
        let program = |root: &str| block(&[&format!("(use geraete)\n{root}"), &module]);
        let with = |name: &str, value: &str| {
            found(&program(&format!("(defop {name} [] -> Int 1)\n{value}")))
        };
        assert_eq!(
            with("klick", "(count klick)"),
            with("eigen", "(count klick)")
        );
        assert_eq!(with("klick", "(klick)"), with("eigen", "(eigen)"));
        for bound in [
            "(let [NAME [1 2 3]] (count NAME))",
            "(let [f (fn [NAME] (count NAME))] (f [1 2 3]))",
            "(match (Some [1 2]) ((Some NAME) (count NAME)) ((None) 0))",
        ] {
            let [one, other] = ["klick", "eigen"].map(|name| bound.replace("NAME", name));
            assert_eq!(with("klick", &one), with("eigen", &other), "{bound}");
            assert_eq!(with("k", &one), with("k", &other), "{bound}");
        }
    }
}

/// MOD-22: the last part of a word says whether it is a type or a declaration, however many stand before it.
#[test]
fn the_last_part_says_what_a_head_is() {
    let says = |head: &str| {
        let form = format!("({head} a)");
        match answer(&block(&[
            "(module haupt)\n(use m)\n1",
            &format!("(module m)\n{form}"),
        ])) {
            Outcome::Values { .. } => panic!("{form} says nothing"),
            other => format!("{other:?}"),
        }
    };
    assert_eq!(says("x/y/Foo"), says("x/Foo"));
    assert_eq!(says("x/Y/foo"), says("x/foo"));
    assert_ne!(says("x/Foo"), says("x/foo"));
}
