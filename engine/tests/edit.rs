//! What a gesture writes into a text (`fugator::edit`). The texts here are what the text is to be
//! afterwards; what a program gives is stated nowhere, only that it gives the same (AGENTS.md
//! rule 30).

use std::ops::Range;

use fugator::edit::{Change, Gesture, Input, Place, Refusal, change};
use fugator::read::{Item, Tree, read};
use fugator::{Outcome, Program, Recording, Value, run};

/// The program that every gesture of the table changes.
const LIGHT: &str = "\
;; Licht, das der Hand folgt
(Control abstand :default 0.5 :range [0 10])

(defop weich [(ziel Float) :tempo (tempo Float :default 0.5)] -> Float   ; hat Gedaechtnis
  (let [hell (let [alt (prev hell 0.0)] (+ alt (* tempo (- ziel alt))))]
    hell))

(let [nah    (< (control abstand) 1.0)        ; Hand da?
      ziel   (if nah 1.0 0.0)
      licht  (* 8.0 (weich ziel))]
  licht)
";

fn tree(text: &str) -> Tree<'_> {
    read(text).unwrap_or_else(|why| panic!("{why:?} in\n{text}"))
}

/// The place of the node between `«` and `»` in a piece of the text that stands there once.
fn at(text: &str, marked: &str) -> Place {
    let windows = text.contains('\r');
    let marked = &marked.replace('\n', if windows { "\r\n" } else { "\n" });
    let (before, rest) = marked.split_once('«').expect("«");
    let (node, behind) = rest.split_once('»').expect("»");
    let piece = format!("{before}{node}{behind}");
    let mut found = text.match_indices(&piece);
    let (start, _) = found
        .next()
        .unwrap_or_else(|| panic!("{piece} does not stand in\n{text}"));
    assert!(found.next().is_none(), "{piece} stands twice in\n{text}");
    let range = start + before.len()..start + before.len() + node.len();
    let tree = tree(text);
    let node = tree.nodes().iter().position(|n| n.range() == range);
    tree.place(node.unwrap_or_else(|| panic!("no node is {marked} in\n{text}")))
}

fn input(text: &str, marked: &str) -> Input {
    Input::At(at(text, marked))
}

fn changed(text: &str, gesture: &Gesture) -> Change {
    let change =
        change(text, gesture).unwrap_or_else(|why| panic!("{gesture:?}: {why} in\n{text}"));
    keeps(text, &change);
    change
}

/// The comments of a text.
fn comments(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut in_a_string = false;
    let mut rest = text.char_indices();
    while let Some((k, c)) = rest.next() {
        match c {
            '\\' if in_a_string => drop(rest.next()),
            '"' => in_a_string = !in_a_string,
            ';' if !in_a_string => {
                let line = text[k..].split('\n').next().expect("a line");
                out.push(line.trim_end_matches('\r'));
                let _ = rest.by_ref().find(|&(_, c)| c == '\n');
            }
            _ => {}
        }
    }
    out
}

/// What holds for every change: the text can be read, all between its splices is as it was, and the
/// ways of what moved lead to nodes.
fn keeps(old: &str, change: &Change) {
    let (mut again, mut at) = (String::new(), 0);
    for splice in &change.splices {
        assert!(at <= splice.range.start, "{:?}", change.splices);
        again.push_str(&old[at..splice.range.start]);
        again.push_str(&splice.text);
        at = splice.range.end;
    }
    again.push_str(&old[at..]);
    assert_eq!(again, change.text, "the splices are not the change");
    tree(&change.text);
    for side in change
        .moved
        .iter()
        .flat_map(|of| [(&of.from, old), (&of.to, &change.text)])
    {
        let (way, text) = side;
        for range in way {
            let nodes = tree(text);
            assert!(nodes.nodes().iter().any(|n| n.range() == *range), "{way:?}");
        }
    }
}

/// The ways of a change, each as the texts of its expressions.
fn ways(old: &str, change: &Change) -> Vec<String> {
    let shown = |way: &[Range<usize>], text: &str| {
        let steps = way.iter().map(|range| &text[range.clone()]);
        steps.collect::<Vec<_>>().join(" / ")
    };
    let pairs = change.moved.iter();
    pairs
        .map(|of| {
            format!(
                "{} => {}",
                shown(&of.from, old),
                shown(&of.to, &change.text)
            )
        })
        .collect()
}

/// A gesture on a text, whose nodes it finds there.
type Step = Box<dyn Fn(&str) -> Gesture>;

/// One of the gestures of a table: what is done, one step after another, and which pieces of the
/// text are others afterwards. Everything else is as it was.
struct Case {
    name: &'static str,
    steps: Vec<Step>,
    pieces: Vec<(&'static str, &'static str)>,
}

fn case(name: &'static str, pieces: &[(&'static str, &'static str)], steps: Vec<Step>) -> Case {
    Case {
        name,
        steps,
        pieces: pieces.to_vec(),
    }
}

fn step(of: impl Fn(&str) -> Gesture + 'static) -> Step {
    Box::new(of)
}

fn set(marked: &'static str, new: &'static str) -> Step {
    step(move |text| Gesture::Set {
        input: input(text, marked),
        text: new.into(),
    })
}

fn connect(from: &'static str, to: &'static str) -> Step {
    step(move |text| Gesture::Connect {
        from: at(text, from),
        to: input(text, to),
    })
}

fn insert(marked: &'static str, node: &'static str) -> Step {
    step(move |text| Gesture::Insert {
        at: at(text, marked),
        node: node.into(),
    })
}

fn add(name: &'static str, node: &'static str) -> Step {
    step(move |text| Gesture::Add {
        at: at(text, "\n  «licht»)"),
        name: Some(name.into()),
        node: node.into(),
    })
}

fn named(marked: &'static str, name: &'static str) -> Step {
    step(move |text| Gesture::Name {
        node: at(text, marked),
        name: name.into(),
    })
}

fn delete(marked: &'static str, through: Option<usize>) -> Step {
    step(move |text| Gesture::Delete {
        node: at(text, marked),
        through,
    })
}

fn declare(new: &'static str) -> Step {
    step(move |_| Gesture::Declare { text: new.into() })
}

/// The gestures that were written by hand before there was a tool for them, each on `LIGHT`.
fn table() -> Vec<Case> {
    let group = |marked: &'static [&'static str], name: &'static str| {
        step(move |text| Gesture::Group {
            nodes: marked.iter().map(|marked| at(text, marked)).collect(),
            name: name.into(),
            types: vec![("nah".into(), "Bool".into())],
            result: "Float".into(),
        })
    };
    vec![
        case(
            "01 a number from a slider",
            &[("8.0", "16.0")],
            vec![set("(* «8.0»", "16.0")],
        ),
        case(
            "02 a new node, all of it wired",
            &[(
                "(weich ziel))]",
                "(weich ziel))\n      halb   (* 0.5 licht)]",
            )],
            vec![add("halb", "(* 0.5 _)"), connect("\n  «licht»)", "0.5 «_»")],
        ),
        case(
            "03 a new node with an open input",
            &[("(weich ziel))]", "(weich ziel))\n      halb   (* 0.5 _)]")],
            vec![add("halb", "(* 0.5 _)")],
        ),
        case(
            "04 a wire onto an input that has one",
            &[(
                "(weich ziel))]\n  licht)",
                "(weich ziel))\n      halb   (* 0.5 licht)]\n  halb)",
            )],
            vec![
                add("halb", "(* 0.5 licht)"),
                connect("«halb»", "\n  «licht»)"),
            ],
        ),
        case(
            "05 a wire taken off",
            &[("(weich ziel)", "(weich _)")],
            vec![step(|text| Gesture::Disconnect {
                at: at(text, "(weich «ziel»)"),
            })],
        ),
        case(
            "06 a node on a wire, before one with memory",
            &[("(weich ziel)", "(weich (* 0.5 ziel))")],
            vec![insert("(weich «ziel»)", "(* 0.5 _)")],
        ),
        case(
            "07 a node on a wire, behind it",
            &[("(weich ziel)", "(sqrt (weich ziel))")],
            vec![insert("«(weich ziel)»", "(sqrt _)")],
        ),
        case(
            "08 a node deleted, its wire goes through",
            &[("(* 8.0 (weich ziel))", "(weich ziel)")],
            vec![delete("«(* 8.0 (weich ziel))»", Some(2))],
        ),
        case(
            "09 a second wire out of a node without a name",
            &[(
                "licht  (* 8.0 (weich ziel))]\n  licht)",
                "weich1 (weich ziel)\n      licht  (* 8.0 weich1)]\n  (+ licht weich1))",
            )],
            vec![
                insert("\n  «licht»)", "(+ _ _)"),
                connect("«(weich ziel)»", "(+ licht «_»)"),
            ],
        ),
        case(
            "10 a node with memory renamed",
            &[("licht  (*", "lampe  (*"), ("\n  licht)", "\n  lampe)")],
            vec![named("«licht»  (*", "lampe")],
        ),
        case(
            "11 a node without memory renamed",
            &[("nah    (<", "da     (<"), ("(if nah", "(if da")],
            vec![named("«(< (control abstand) 1.0)»", "da")],
        ),
        case(
            "12 another operator",
            &[
                (
                    "(let [nah",
                    "(defop traege [(ziel Float)] -> Float\n  ziel)\n\n(let [nah",
                ),
                ("(weich ziel)", "(traege ziel)"),
            ],
            vec![
                declare("(defop traege [(ziel Float)] -> Float\n  ziel)"),
                set("(«weich» ziel)", "traege"),
            ],
        ),
        case(
            "13 a parameter shown and set",
            &[("(weich ziel)", "(weich ziel :tempo 0.1)")],
            vec![step(|text| Gesture::Set {
                input: Input::Named {
                    node: at(text, "«(weich ziel)»"),
                    word: ":tempo".into(),
                },
                text: "0.1".into(),
            })],
        ),
        case(
            "14 a new input of a definition",
            &[
                (
                    ":default 0.5)]",
                    ":default 0.5) :mehr (mehr Float :default 1.0)]",
                ),
                ("(* tempo (-", "(* mehr tempo (-"),
            ],
            vec![
                step(|_| Gesture::Parameter {
                    definition: vec![1],
                    name: "mehr".into(),
                    of: "Float".into(),
                    default: "1.0".into(),
                }),
                step(|text| Gesture::Connect {
                    from: at(text, "(«mehr» Float"),
                    to: Input::Extra {
                        node: at(text, "«(* tempo (- ziel alt))»"),
                        number: 1,
                    },
                }),
            ],
        ),
        case(
            "15 a definition renamed",
            &[
                ("(defop weich", "(defop sanft"),
                ("(weich ziel)", "(sanft ziel)"),
            ],
            vec![named("(defop «weich»", "sanft")],
        ),
        case(
            "16 nodes with memory put into a definition",
            &[
                (
                    "(let [nah",
                    "(defop lampe [(nah Bool)] -> Float\n  (let [ziel   (if nah 1.0 0.0)\n        \
                     licht  (* 8.0 (weich ziel))]\n    licht))\n\n(let [nah",
                ),
                (
                    "\n      ziel   (if nah 1.0 0.0)\n      licht  (* 8.0 (weich ziel))]\n  licht)",
                    "\n      licht  (lampe nah)]\n  licht)",
                ),
            ],
            vec![group(&["«(if nah 1.0 0.0)»", "«licht»  (*"], "lampe")],
        ),
        case(
            "17 a node without memory put into a definition",
            &[
                (
                    "(let [nah",
                    "(defop ziel-von [(nah Bool)] -> Float (if nah 1.0 0.0))\n\n(let [nah",
                ),
                ("ziel   (if nah 1.0 0.0)", "ziel   (ziel-von nah)"),
            ],
            vec![group(&["«(if nah 1.0 0.0)»"], "ziel-von")],
        ),
        case(
            "18 a definition dissolved in one place",
            &[(
                "licht  (* 8.0 (weich ziel))",
                "hell   (let [alt (prev hell 0.0)] (+ alt (* 0.5 (- ziel alt))))\n      \
                 licht  (* 8.0 hell)",
            )],
            vec![step(|text| Gesture::Dissolve {
                call: at(text, "«(weich ziel)»"),
            })],
        ),
        case(
            "19 a node drawn into a branch",
            &[("(* 8.0 (weich ziel))", "(if nah (* 8.0 (weich ziel)) 0.0)")],
            vec![insert("«(* 8.0 (weich ziel))»", "(if nah _ 0.0)")],
        ),
        case(
            "20 a node copied",
            &[(
                "(weich ziel))]\n  licht)",
                "(weich ziel))\n      licht2 (* 8.0 (weich ziel))]\n  (+ licht licht2))",
            )],
            vec![
                step(|text| Gesture::Copy {
                    node: at(text, "«licht»  (*"),
                }),
                insert("\n  «licht»)", "(+ _ _)"),
                connect("«licht2»", "(+ licht «_»)"),
            ],
        ),
        case(
            "21 a wire back in the same tick",
            &[("(weich ziel)", "(weich (- ziel licht))")],
            vec![
                insert("(weich «ziel»)", "(- _ _)"),
                connect("\n  «licht»)", "(- ziel «_»)"),
            ],
        ),
        case(
            "22 a wire back over one tick",
            &[("(weich ziel)", "(weich (- ziel (* 0.1 (prev licht 0.0))))")],
            vec![
                insert("(weich «ziel»)", "(- _ (* 0.1 _))"),
                step(|text| Gesture::Back {
                    from: at(text, "\n  «licht»)"),
                    to: input(text, "(* 0.1 «_»)"),
                    start: "0.0".into(),
                }),
            ],
        ),
        case(
            "23 a wrong wire",
            &[("(weich ziel)", "(weich nah)")],
            vec![connect("«nah»    (<", "(weich «ziel»)")],
        ),
        case(
            "24 nested calls written as a chain",
            &[("(* 8.0 (weich ziel))", "(|> ziel (weich) (* 8.0))")],
            vec![set("«(* 8.0 (weich ziel))»", "(|> ziel (weich) (* 8.0))")],
        ),
        case(
            "25 a comment changed",
            &[("; Hand da?", "; ist die Hand am Sensor?")],
            vec![step(|text| Gesture::Remark {
                node: at(text, "«(< (control abstand) 1.0)»"),
                text: "ist die Hand am Sensor?".into(),
            })],
        ),
        case(
            "26 a node that nobody reads yet",
            &[("(weich ziel))]", "(weich ziel))\n      fremd  3.0]")],
            vec![add("fremd", "3.0")],
        ),
        case(
            "27 a new Control, and its wire",
            &[
                (
                    "(Control abstand :default 0.5 :range [0 10])",
                    "(Control abstand :default 0.5 :range [0 10])\n\
                     (Control tempo :default 0.1 :range [0 1])",
                ),
                ("(weich ziel)", "(weich ziel :tempo (control tempo))"),
            ],
            vec![
                declare("(Control tempo :default 0.1 :range [0 1])"),
                step(|text| Gesture::Set {
                    input: Input::Named {
                        node: at(text, "«(weich ziel)»"),
                        word: ":tempo".into(),
                    },
                    text: "(control tempo)".into(),
                }),
            ],
        ),
        case(
            "28 a name taken off",
            &[
                ("ziel   (if nah 1.0 0.0)\n      ", ""),
                ("(weich ziel)", "(weich (if nah 1.0 0.0))"),
            ],
            vec![step(|text| Gesture::Unname {
                node: at(text, "«ziel»   (if"),
            })],
        ),
        case(
            "29 a node without memory bypassed",
            &[("(* 8.0 (weich ziel))", "(bypass true (* 8.0 (weich ziel)))")],
            vec![insert("«(* 8.0 (weich ziel))»", "(bypass true _)")],
        ),
        case(
            "30 a node with memory bypassed",
            &[("(weich ziel)", "(bypass true (weich ziel))")],
            vec![insert("«(weich ziel)»", "(bypass true _)")],
        ),
        case(
            "31 a node with memory deleted",
            &[("(weich ziel)", "ziel")],
            vec![delete("«(weich ziel)»", Some(1))],
        ),
    ]
}

/// Makes each gesture of a table and compares the text with what it is to be.
fn holds(before: &str, table: Vec<Case>) {
    for Case {
        name,
        steps,
        pieces,
    } in table
    {
        let mut wanted = before.to_string();
        for (old, new) in pieces {
            assert_eq!(wanted.matches(old).count(), 1, "{name}: {old}");
            wanted = wanted.replace(old, new);
        }
        // The same text with the line ends of Windows gives the same text with those.
        for end in ["\n", "\r\n"] {
            let mut text = before.replace('\n', end);
            for step in &steps {
                text = changed(&text, &step(&text)).text;
            }
            assert_eq!(text.replace("\r\n", "\n"), wanted, "{name}\n{text}");
        }
    }
}

/// Each gesture gives the text that a person wrote for it, and leaves every other byte as it was.
#[test]
fn a_gesture_changes_its_place_and_nothing_else() {
    let table = table();
    assert_eq!(table.len(), 31);
    holds(LIGHT, table);
}

/// A program whose lines and comments have to move along.
const DESK: &str = "\
(defop pult [(x Float)] -> Float
  (let [;; erst das eine,
        ;; dann mehr
        a (* x 2.0) ; doppelt
        ;; das andere
        b (+ a ; plus
             (sqrt x)) ; zusammen
        c (max b
               ;; mitten drin
               (min a
                    1.0))] ; fertig
    ;; am Ende
    (if (< a 1.0)
      (mix b
           c 0.5) ; Mitte
      0.0)))

(defop kurz [(x Float)] -> Float (max x (abs x)))

(let [p (pult 0.5) q (kurz (kurz p))] (+ q p))
";

/// Comments go with what they stand at, lines with the node they belong to, and one line stays one.
#[test]
fn comments_and_lines_go_with_their_node() {
    let copy = |marked: &'static str| {
        step(move |text| Gesture::Copy {
            node: at(text, marked),
        })
    };
    let table = vec![
        case(
            "a node gets a name, above the comments of its reader",
            &[(
                "        ;; das andere\n        b (+ a ; plus\n             (sqrt x)) ; zusammen",
                "        wurzel (sqrt x)\n        ;; das andere\n        b (+ a ; plus\n             \
                     wurzel) ; zusammen",
            )],
            vec![named("«(sqrt x)»", "wurzel")],
        ),
        case(
            "a node of two lines gets a name",
            &[
                (
                    "        c (max b",
                    "        klein (min a\n                   1.0)\n        c (max b",
                ),
                ("(min a\n                    1.0))]", "klein)]"),
            ],
            vec![named("«(min a\n                    1.0)»", "klein")],
        ),
        case(
            "a branch gets a body with a name",
            &[(
                "      (mix b\n           c 0.5) ; Mitte",
                "      (let [misch (mix b\n                       c 0.5)]\n        misch) ; Mitte",
            )],
            vec![named("«(mix b\n           c 0.5)»", "misch")],
        ),
        case(
            "a binding goes with its comments before the one that reads it",
            &[
                (
                    "        ;; das andere\n        b (+ a ; plus\n             (sqrt x)) ; zusammen\n",
                    "",
                ),
                (
                    "  (let [;; erst das eine,\n        ;; dann mehr\n        a (* x 2.0) ; doppelt",
                    "  (let [;; das andere\n        b (+ _ ; plus\n             (sqrt x)) ; zusammen\n        \
                     ;; erst das eine,\n        ;; dann mehr\n        a (* b 2.0) ; doppelt",
                ),
            ],
            vec![
                step(|text| Gesture::Disconnect {
                    at: at(text, "(+ «a» ; plus"),
                }),
                connect("«b» (+", "(* «x» 2.0)"),
            ],
        ),
        case(
            "the last binding goes with its comments, and the `let` closes behind the comment left",
            &[(
                "        ;; das andere\n        b (+ a ; plus\n             (sqrt x)) ; zusammen\n        \
                     c (max b\n               ;; mitten drin\n               (min a\n                    \
                     1.0))] ; fertig",
                "        c (max _\n               ;; mitten drin\n               (min a\n                    \
                     1.0))\n        ;; das andere\n        b (+ c ; plus\n             \
                     (sqrt x)) ; zusammen\n        ] ; fertig",
            )],
            vec![
                step(|text| Gesture::Disconnect {
                    at: at(text, "(max «b»\n"),
                }),
                connect("«c» (max", "(+ «a» ; plus"),
            ],
        ),
        case(
            "a wire that closes a circle leaves the order as it is",
            &[("(* x 2.0)", "(* c 2.0)")],
            vec![connect("«c» (max", "(* «x» 2.0)")],
        ),
        case(
            "a deleted node leaves its comments and what was nested in it",
            &[
                (
                    "        ;; das andere\n        b (+ a ; plus\n             (sqrt x)) ; zusammen\n",
                    "        sqrt1 (sqrt x)\n        ;; das andere\n        ; plus\n        ; zusammen\n",
                ),
                ("(max b", "(max _"),
                ("(mix b", "(mix _"),
            ],
            vec![delete("«(+ a ; plus\n             (sqrt x))»", None)],
        ),
        case(
            "a node put around one of several lines moves them",
            &[(
                "(max b\n               ;; mitten drin\n               (min a\n                    1.0))]",
                "(abs (max b\n                    ;; mitten drin\n                    \
                 (min a\n                         1.0)))]",
            )],
            vec![insert(
                "«(max b\n               ;; mitten drin\n               (min a\n                    1.0))»",
                "(abs _)",
            )],
        ),
        case(
            "a node copied stands behind it, with the comments in it and not those at it",
            &[(
                "(sqrt x)) ; zusammen",
                "(sqrt x)) ; zusammen\n        b2 (+ a ; plus\n              (sqrt x))",
            )],
            vec![copy("«b» (+")],
        ),
        case(
            "a comment put behind a line, changed and taken away",
            &[
                ("(if (< a 1.0)\n", "(if (< a 1.0)  ; klein\n"),
                ("; doppelt", "; zweifach"),
                (" ; Mitte", ""),
            ],
            vec![
                step(|text| Gesture::Remark {
                    node: at(text, "«(< a 1.0)»"),
                    text: "klein".into(),
                }),
                step(|text| Gesture::Remark {
                    node: at(text, "«(* x 2.0)»"),
                    text: "zweifach".into(),
                }),
                step(|text| Gesture::Remark {
                    node: at(text, "c «0.5»"),
                    text: String::new(),
                }),
            ],
        ),
        case(
            "a `let` in one line stays in one",
            &[(
                "q (kurz (kurz p))]",
                "innen (kurz p) q (kurz innen) abs1 (abs _)]",
            )],
            vec![
                named("(kurz «(kurz p)»)", "innen"),
                step(|text| Gesture::Add {
                    at: at(text, "«(+ q p)»"),
                    name: None,
                    node: "(abs _)".into(),
                }),
            ],
        ),
        case(
            "a body without a `let` gets one, in its line",
            &[("(max x (abs x))", "(let [betrag (abs x)] (max x betrag))")],
            vec![named("«(abs x)»", "betrag")],
        ),
    ];
    holds(DESK, table);
}

/// A program with a chain and with effects.
const WALL: &str = "\
(let [bild (|> (noise 3) (blur 2.0) (sharpen 0.5))
      an (< (time) 4.0)]
  ;; an die Wand
  (output wand (|> bild (tint 0.5)))
  (when an (send (Gruss) -> pult)) ; nur am Anfang
  bild)
";

/// In a chain a node is one of its steps, and an effect is a statement of its body.
#[test]
fn chains_and_effects_are_changed_as_they_are_written() {
    let table = vec![
        case(
            "a node in the middle of a chain gets a name",
            &[(
                "bild (|> (noise 3) (blur 2.0) (sharpen 0.5))",
                "weich (|> (noise 3) (blur 2.0))\n      bild (|> weich (sharpen 0.5))",
            )],
            vec![named("«(blur 2.0)»", "weich")],
        ),
        case(
            "a node dropped into a chain is a step of it",
            &[("(blur 2.0)", "(blur 2.0) (tint 0.1)")],
            vec![insert("«(blur 2.0)»", "(tint _ 0.1)")],
        ),
        case(
            "one whose wire goes in elsewhere stands around what is before it",
            &[(
                "(|> (noise 3) (blur 2.0) (sharpen",
                "(|> (mix 0.1 (|> (noise 3) (blur 2.0))) (sharpen",
            )],
            vec![insert("«(blur 2.0)»", "(mix 0.1 _)")],
        ),
        case(
            "a step deleted, its wire goes through",
            &[(" (blur 2.0)", "")],
            vec![delete("«(blur 2.0)»", Some(1))],
        ),
        case(
            "an effect deleted leaves its comment, and its input as a node",
            &[
                ("4.0)]", "4.0)\n      tint1 (|> bild (tint 0.5))]"),
                ("  (output wand (|> bild (tint 0.5)))\n", ""),
            ],
            vec![delete("«(output wand (|> bild (tint 0.5)))»", None)],
        ),
        case(
            "an effect added comes after the others",
            &[("; nur am Anfang\n", "; nur am Anfang\n  (output decke _)\n")],
            vec![step(|text| Gesture::Add {
                at: at(text, "\n  «bild»)"),
                name: None,
                node: "(output decke _)".into(),
            })],
        ),
        case(
            "where one expression has its place, two effects stand in a `do`",
            &[(
                "(when an (send (Gruss) -> pult))",
                "(when an (do (send (Gruss) -> pult) (send (Gruss) -> pult)))",
            )],
            vec![step(|text| Gesture::Copy {
                node: at(text, "«(send (Gruss) -> pult)»"),
            })],
        ),
    ];
    holds(WALL, table);
}

/// A gesture that would change what another name means, or that no text says, is refused.
#[test]
fn what_cannot_be_written_is_refused() {
    let refused = |text: &str, gesture: Gesture, why: Refusal| {
        assert_eq!(change(text, &gesture), Err(why), "{gesture:?}");
    };
    let name = |text: &str, marked: &str, name: &str| Gesture::Name {
        node: at(text, marked),
        name: name.into(),
    };
    refused("(+ 1", Gesture::Copy { node: vec![0] }, Refusal::Unread);
    let two = format!("{LIGHT};; === swap 2\n{LIGHT}");
    refused(&two, Gesture::Copy { node: vec![0] }, Refusal::Several);
    refused(LIGHT, Gesture::Copy { node: vec![9] }, Refusal::Place);
    for (marked, new, why) in [
        ("«nah»    (<", "ziel", Refusal::Taken("ziel".into())),
        ("«nah»    (<", "licht", Refusal::Taken("licht".into())),
        ("«nah»    (<", "a.b", Refusal::Name("a.b".into())),
        ("«nah»    (<", "2", Refusal::Name("2".into())),
        (
            "«nah»    (<",
            "zwei worte",
            Refusal::Name("zwei worte".into()),
        ),
        ("«alt» (prev", "ziel", Refusal::Taken("ziel".into())),
        ("«alt» (prev", "hell", Refusal::Taken("hell".into())),
        (":default «0.5» :range", "halb", Refusal::Fixed),
    ] {
        refused(LIGHT, name(LIGHT, marked, new), why);
    }
    refused(
        LIGHT,
        Gesture::Connect {
            from: at(LIGHT, "«alt» (prev"),
            to: input(LIGHT, "(weich «ziel»)"),
        },
        Refusal::Reach("alt".into()),
    );
    refused(
        LIGHT,
        Gesture::Set {
            input: input(LIGHT, "(weich «ziel»)"),
            text: "1.0 2.0".into(),
        },
        Refusal::Text("1.0 2.0".into()),
    );
    refused(
        LIGHT,
        Gesture::Insert {
            at: at(LIGHT, "(weich «ziel»)"),
            node: "(sqrt 2.0)".into(),
        },
        Refusal::Text("(sqrt 2.0)".into()),
    );
    let unname = |text: &str, marked: &str| Gesture::Unname {
        node: at(text, marked),
    };
    refused(DESK, unname(DESK, "«b» (+"), Refusal::Readers(2));
    refused(DESK, unname(DESK, "«c» (max"), Refusal::Nested);
    refused(LIGHT, unname(LIGHT, "«hell» (let"), Refusal::Readers(2));
    let group = |text: &str, marked: &[&str], types: &[(&str, &str)]| Gesture::Group {
        nodes: marked.iter().map(|marked| at(text, marked)).collect(),
        name: "teil".into(),
        types: types
            .iter()
            .map(|&(name, of)| (name.into(), of.into()))
            .collect(),
        result: "Float".into(),
    };
    refused(
        DESK,
        group(DESK, &["«a» (*", "«b» (+"], &[("x", "Float")]),
        Refusal::Results(vec!["a".into(), "b".into()]),
    );
    refused(
        LIGHT,
        group(LIGHT, &["«(if nah 1.0 0.0)»"], &[]),
        Refusal::Type("nah".into()),
    );
    refused(
        LIGHT,
        Gesture::Dissolve {
            call: at(LIGHT, "«(control abstand)»"),
        },
        Refusal::Definition("control".into()),
    );
    refused(
        WALL,
        Gesture::Connect {
            from: at(WALL, "«(output wand (|> bild (tint 0.5)))»"),
            to: input(WALL, "(blur «2.0»)"),
        },
        Refusal::Effect,
    );
}

/// Where its place does not say which expression was which, the change does, so that a swap can
/// leave its state with it: the calls from outside inwards, and last the expression.
#[test]
fn what_moves_is_named() {
    let moved = |text: &str, step: Step| {
        let change = changed(text, &step(text));
        ways(text, &change)
    };
    // A node that gets a name, because a second wire goes out of it.
    assert_eq!(
        moved(LIGHT, connect("«(weich ziel)»", "\n  «licht»)")),
        ["(weich ziel) => (weich ziel)"]
    );
    // Another name, for a node and for a definition.
    assert_eq!(
        moved(LIGHT, named("«licht»  (*", "lampe")),
        ["(* 8.0 (weich ziel)) => (* 8.0 (weich ziel))"]
    );
    assert_eq!(
        moved(LIGHT, named("(defop «weich»", "sanft")),
        ["(weich ziel) => (sanft ziel)"]
    );
    // Into a definition, and out of one: the way goes through its call.
    let group = step(|text| Gesture::Group {
        nodes: vec![at(text, "«(if nah 1.0 0.0)»"), at(text, "«licht»  (*")],
        name: "lampe".into(),
        types: vec![("nah".into(), "Bool".into())],
        result: "Float".into(),
    });
    assert_eq!(
        moved(LIGHT, group),
        [
            "(if nah 1.0 0.0) => (lampe nah) / (if nah 1.0 0.0)",
            "(* 8.0 (weich ziel)) => (lampe nah) / (* 8.0 (weich ziel))",
        ]
    );
    let dissolve = step(|text| Gesture::Dissolve {
        call: at(text, "«(weich ziel)»"),
    });
    let first = &moved(LIGHT, dissolve)[0];
    assert_eq!(
        first,
        "(weich ziel) / (let [alt (prev hell 0.0)] (+ alt (* tempo (- ziel alt)))) => \
         (let [alt (prev hell 0.0)] (+ alt (* 0.5 (- ziel alt))))"
    );
    // What stays where it was, and a copy, are named nowhere.
    for step in [
        set("(* «8.0»", "16.0"),
        step(|text| Gesture::Copy {
            node: at(text, "«licht»  (*"),
        }),
    ] {
        assert!(moved(LIGHT, step).is_empty());
    }
}

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        let next = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = next.wrapping_add(1);
        (self.0 >> 33) as usize % n
    }

    fn of<'t>(&mut self, all: &[&'t str]) -> &'t str {
        all[self.below(all.len())]
    }
}

/// A gesture on nodes of the text, by chance.
fn any(text: &str, chance: &mut Chance) -> Gesture {
    let tree = tree(text);
    let node = tree.place(chance.below(tree.size()));
    let other = tree.place(chance.below(tree.size()));
    let to = match chance.below(6) {
        0 => Input::Named {
            node: other.clone(),
            word: ":neu".into(),
        },
        1 => Input::Extra {
            node: other.clone(),
            number: 1 + chance.below(3),
        },
        _ => Input::At(other.clone()),
    };
    let names = tree.nodes().iter().filter_map(|node| match node.item {
        Item::Leaf(text) => text.split('.').next(),
        _ => None,
    });
    let types = names.map(|name| (name.to_string(), "Float".to_string()));
    match chance.below(14) {
        0 => Gesture::Set {
            input: to,
            text: "(f 1.0 ; so\n   b)".into(),
        },
        1 | 2 => Gesture::Connect { from: node, to },
        3 => Gesture::Back {
            from: node,
            to,
            start: "_".into(),
        },
        4 => Gesture::Disconnect { at: node },
        5 => Gesture::Add {
            at: node,
            name: None,
            node: chance.of(&["(* 0.5 _)", "(output wand _)"]).into(),
        },
        6 => Gesture::Insert {
            at: node,
            node: chance.of(&["(sqrt _)", "(if a _ 0.0)"]).into(),
        },
        7 => Gesture::Delete {
            node,
            through: [None, Some(1), Some(2)][chance.below(3)],
        },
        8 => Gesture::Name {
            node,
            name: chance.of(&["neu", "a", "licht", "x"]).into(),
        },
        9 => Gesture::Unname { node },
        10 => Gesture::Copy { node },
        11 => Gesture::Group {
            types: types.collect(),
            nodes: [vec![node.clone()], vec![node, other]][chance.below(2)].clone(),
            name: "gruppe".into(),
            result: "Float".into(),
        },
        12 => Gesture::Dissolve { call: node },
        _ => Gesture::Remark {
            node,
            text: "so".into(),
        },
    }
}

/// Whatever is done, and however often: a gesture is refused or gives a text that can be read,
/// changes nothing but its splices, and loses no comment.
#[test]
fn no_gesture_breaks_a_text() {
    let mut chance = Chance(1);
    let mut written = 0;
    for start in [LIGHT, DESK, WALL, COUNTERS] {
        for _ in 0..30 {
            let mut text = start.to_string();
            for _ in 0..40 {
                let gesture = any(&text, &mut chance);
                let Ok(change) = change(&text, &gesture) else {
                    continue;
                };
                keeps(&text, &change);
                let mut left = comments(&change.text);
                if !matches!(gesture, Gesture::Remark { .. }) {
                    for comment in comments(&text) {
                        let place = left.iter().position(|other| *other == comment);
                        let place = place.unwrap_or_else(|| {
                            panic!("{gesture:?} loses {comment} in\n{text}\n{}", change.text)
                        });
                        left.swap_remove(place);
                    }
                }
                written += 1;
                text = change.text;
            }
        }
    }
    assert!(written > 1000, "{written} gestures were written");
}

/// A program with memory in its nodes and in its definitions.
const COUNTERS: &str = "\
(defop zaehler [(um Int) :ab (ab Int :default 0)] -> Int
  ;; zaehlt mit jedem Tick
  (let [n (+ (prev n ab) um)] n)) ; bis hier
(defop doppelt [(x Int)] -> Int (+ x x))

(let [t (zaehler 1) ; Ticks
      drei (= (mod t 3) 0)
      ;; mal so, mal so
      a (if drei (doppelt t) (- t))
      b (let [k (prev b 1) l (* k 3)] (mod (+ l a) 101))]
  (+ (doppelt a) (zaehler b :ab 5) (- b
                                          (prev a 7))))
";

/// What a program gives in its first ticks.
fn values(text: &str) -> Vec<Option<Value>> {
    match run(&Program::new(text), &Recording::ticks(7)) {
        Outcome::Values { ticks, .. } => ticks.into_iter().map(|tick| tick.value).collect(),
        other => panic!("{other:?} in\n{text}"),
    }
}

/// Giving and taking names, copying a node, dissolving a definition and writing a comment change a
/// text and not what it gives, however many come one after another (LET-01, DEFOP-01, READ-02).
#[test]
fn what_only_changes_the_text_changes_no_value() {
    let mut chance = Chance(2);
    let before = values(COUNTERS);
    let mut written = 0;
    for _ in 0..60 {
        let mut text = COUNTERS.to_string();
        for _ in 0..60 {
            let gesture = any(&text, &mut chance);
            if !matches!(
                gesture,
                Gesture::Name { .. }
                    | Gesture::Unname { .. }
                    | Gesture::Copy { .. }
                    | Gesture::Dissolve { .. }
                    | Gesture::Remark { .. }
            ) {
                continue;
            }
            let Ok(change) = change(&text, &gesture) else {
                continue;
            };
            assert_eq!(values(&change.text), before, "{gesture:?} in\n{text}");
            written += 1;
            text = change.text;
        }
    }
    assert!(written > 300, "{written} gestures were written");
}
