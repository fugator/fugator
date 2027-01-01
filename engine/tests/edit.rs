//! What a gesture writes into a text (`fugator::edit`). The texts here are what the text is to be
//! afterwards; what a program gives is stated nowhere, only that it gives the same (AGENTS.md
//! rule 30).

use std::ops::Range;

use fugator::edit::{Change, Gesture, Input, Place, Refusal, change, change_at};
use fugator::files::rewrite;
use fugator::project::{File, Project};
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

/// What holds for every change: the text can be read, all between its splices is as it was, the ways of
/// what moved lead to nodes, and a name that the tool chose is bound where the change says it.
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
    let mut at = 0;
    for kept in &change.kept {
        assert!(at <= kept.to, "{:?}", change.kept);
        at = kept.to + kept.from.len();
        assert_eq!(old[kept.from.clone()], change.text[kept.to..at]);
    }
    let new = tree(&change.text);
    for range in &change.named {
        let binder = new.nodes().iter().position(|n| n.range() == *range);
        let binder = new.place(binder.expect("a node"));
        let name = &change.text[range.clone()];
        assert!(binder.len() > 1, "{name} is bound in\n{}", change.text);
        assert!(!tree(old).nodes().iter().any(|n| &old[n.range()] == name));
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

fn moves(from: &'static str, to: &'static str) -> Step {
    step(move |text| Gesture::Move {
        at: at(text, from),
        to: input(text, to),
    })
}

fn insert(marked: &'static str, node: &'static str) -> Step {
    step(move |text| Gesture::Insert {
        at: at(text, marked),
        node: node.into(),
        hole: 0,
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

/// The name of a source or a device is none of a node (FILE-76, DEVICE-44, DEVICE-46), but behind `texture` it
/// may be one.
#[test]
fn the_name_of_a_source_stays() {
    let film = "\
(let [film (tint 0.5)
      bild (texture film)
      zeit (mod (seconds now) (duration film))]
  (when (ok? film) (output ton (audio film zeit)))
  (if (and (ended? film) (ready? film)) bild (texture film))) ; (age film)
";
    let table = vec![case(
        "a node gets another name",
        &[
            ("[film (tint", "[farbe (tint"),
            ("bild (texture film)\n", "bild (texture farbe)\n"),
            ("(texture film)))", "(texture farbe)))"),
        ],
        vec![named("[«film» (tint", "farbe")],
    )];
    holds(film, table);
}

/// LINE-01, LINE-05, LINE-09, LINE-30: what a `Timeline`, a track, a marker or a source is called is none of a node, but
/// the value of a `Key` is an expression.
#[test]
fn the_names_on_a_timeline_stay() {
    let sheet = "\
(defop licht [] -> Float 0.5)
(defop bild [] -> Float 1.0)
(Timeline t
  (Track licht (Key 0:00 0.0) (Key 0:01 (licht) :ease :in)) ; licht
  (Track b (Clip bild 0:00 :fade-in 1)) (Marker licht 0:00.05) (Loop 1 2))
(let [t (playhead t :run (> (licht) 0.0))]
  (if (passed? t.licht t) (track t.licht t) (bild)))
";
    let table = vec![
        case(
            "a node gets another name",
            &[
                ("(let [t (", "(let [kopf ("),
                ("t.licht t) (track", "t.licht kopf) (track"),
                ("(track t.licht t)", "(track t.licht kopf)"),
            ],
            vec![named("[«t» (playhead", "kopf")],
        ),
        case(
            "an operator gets another name",
            &[
                ("(defop licht", "(defop hell"),
                ("0:01 (licht)", "0:01 (hell)"),
                ("(> (licht)", "(> (hell)"),
            ],
            vec![named("(defop «licht»", "hell")],
        ),
        case(
            "an operator with the name of a source gets another name",
            &[
                ("(defop bild", "(defop eins"),
                ("t) (bild)))", "t) (eins)))"),
            ],
            vec![named("(defop «bild»", "eins")],
        ),
    ];
    holds(sheet, table);
}

/// The name of a step is none of a node, also where one has the same (STEP-33).
#[test]
fn the_name_of_a_step_stays() {
    let steps = "\
(let [x 2]
  (sequence
    (wait (float x) :step x) ; warten
    (wait-for (= x 3) :timeout 1.0 :step y)
    (stay (send x -> p) :until (> x 4) :step x)
    (stay (send 1 -> p))))
";
    let table = vec![case(
        "a node gets another name",
        &[
            ("[x 2]", "[zwei 2]"),
            ("(float x)", "(float zwei)"),
            ("(= x 3)", "(= zwei 3)"),
            ("(send x", "(send zwei"),
            ("(> x 4)", "(> zwei 4)"),
        ],
        vec![named("[«x» 2]", "zwei")],
    )];
    holds(steps, table);
}

/// A program with two `cond`.
const SCENES: &str = "\
(let [n (mod 7 3) b 0.25]
  (cond ((= n 2) (send (Gruss) -> pult))
        :else    (nothing))
  (cond ((= n 1) (+ 0.5 b)) ; hell
        :else    (+ 0.1 b)))
";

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

/// COND-01, COND-03: the value of a case is a body of its own, its condition is none, and the last case stands behind
/// `:else` without brackets.
#[test]
fn the_cases_of_a_cond_are_changed_as_they_are_written() {
    let table = vec![
        case(
            "the value of a case gets a name in the case",
            &[("(+ 0.5 b)", "(let [x (+ 0.5 b)] x)")],
            vec![named("«(+ 0.5 b)»", "x")],
        ),
        case(
            "a condition gets one around the `cond`",
            &[("b 0.25]", "b 0.25 x (= n 1)]"), ("((= n 1)", "(x")],
            vec![named("«(= n 1)»", "x")],
        ),
        case(
            "the value of the last case gets one there, too",
            &[("(+ 0.1 b)", "(let [x (+ 0.1 b)] x)")],
            vec![named("«(+ 0.1 b)»", "x")],
        ),
        case(
            "the value of a case deleted leaves a hole",
            &[("(+ 0.5 b)", "_")],
            vec![delete("«(+ 0.5 b)»", None)],
        ),
        case(
            "two effects of a case stand in a `do`",
            &[(
                "(send (Gruss) -> pult)",
                "(do (send (Gruss) -> pult) (send (Gruss) -> pult))",
            )],
            vec![step(|text| Gesture::Copy {
                node: at(text, "«(send (Gruss) -> pult)»"),
            })],
        ),
    ];
    holds(SCENES, table);
}

/// A comment behind an expression that is gone stays in a line of its own. Where it would divide the text there, the
/// gesture is refused, since nobody could read the text after it.
#[test]
fn no_comment_comes_to_divide_the_text() {
    for (comment, is_refused) in [
        (";; so", false),
        (";;;; ===", false),
        (";; ---- ", false),
        (";; --- so", false),
        (";; ---", true),
        (";; ===", true),
        (";;  === zweiter Teil ===", true),
        (";; === swap 3", true),
    ] {
        let text = format!(
            "(let [a (abs [0.5 {comment}\n              1.0])\n      b (cos 1.0)]\n  (list a b))"
        );
        let gesture = Gesture::Connect {
            from: at(&text, "«(cos 1.0)»"),
            to: input(&text, &format!("«[0.5 {comment}\n              1.0]»")),
        };
        match change(&text, &gesture) {
            Ok(change) => {
                assert!(!is_refused, "{}", change.text);
                assert!(
                    change
                        .text
                        .lines()
                        .any(|line| line.trim() == comment.trim())
                );
            }
            Err(why) => assert!(is_refused && why == Refusal::Divides, "{comment}: {why}"),
        }
    }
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
            hole: 0,
        },
        Refusal::Text("(sqrt 2.0)".into()),
    );
    refused(
        LIGHT,
        Gesture::Grow {
            from: at(LIGHT, "\n      «ziel»  "),
            at: at(LIGHT, "\n  «licht»)"),
            node: "(sqrt _)".into(),
            hole: 1,
        },
        Refusal::Text("(sqrt _)".into()),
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
    // A name that is bound there already, or that two bindings could mean afterwards (LET-04).
    for (text, new) in [
        ("(let [a 1 b 2 _ «(max 3 4)»] a)", "a"),
        ("«(let [a (+ (prev a 3) 1)] a)»", "a"),
    ] {
        let (text, node) = marked(text);
        let name = new.to_string();
        let taken = Refusal::Taken(name.clone());
        refused(&text, Gesture::Name { node, name }, taken);
    }
    // The name by which others reach it.
    let (text, node) = marked(
        "(defisland welt :tick 120 :in [(«e» (Events Int) :from licht)] (send (count e) -> p))",
    );
    let name = "f".to_string();
    refused(&text, Gesture::Name { node, name }, Refusal::Place);
    // What would read itself.
    let (text, node) = marked("(let [«a» (+ a 1.0) b 2.0] b)");
    refused(&text, Gesture::Unname { node }, Refusal::Nested);
    let (text, node) = marked("(let [n (+ «(prev n 0)» 1)] n)");
    let group = Gesture::Group {
        nodes: vec![node],
        name: "teil".into(),
        types: vec![("n".into(), "Int".into())],
        result: "Int".into(),
    };
    refused(&text, group, Refusal::Reach("n".into()));
    for text in ["(defop weich [] -> Int 1)", "(Trigger abstand)"] {
        let text = text.to_string();
        let name = text
            .split([' ', ')'])
            .nth(1)
            .unwrap_or_default()
            .to_string();
        refused(LIGHT, Gesture::Declare { text }, Refusal::Taken(name));
    }
    refused(
        WALL,
        Gesture::Connect {
            from: at(WALL, "«(output wand (|> bild (tint 0.5)))»"),
            to: input(WALL, "(blur «2.0»)"),
        },
        Refusal::Effect,
    );
}

/// The text without the marks, and the place of what stands between them.
fn marked(text: &str) -> (String, Place) {
    let plain = text.replace(['«', '»'], "");
    let place = at(&plain, text);
    (plain, place)
}

/// A gesture on the place that a text marks.
type On<'g> = &'g dyn Fn(Place) -> Gesture;

/// NATIVE-23: the name of a native operator and those of its parameters are changed where they stand and at each call,
/// and no other definition takes its name. It has no body that could stand at a call.
#[test]
fn a_native_operator_is_named_like_a_defop() {
    let text = "(defnative rauschen [(x Float) :gain (gain Float :default 1.0)] -> Float
  :crate \"klang\" :symbol \"rauschen\" :small)   ; aus Rust
(+ (rauschen 1.0) (rauschen 2.0 :gain 0.5))
";
    let name = |marked: &str, name: &str| {
        let node = at(text, marked);
        let name = name.into();
        changed(text, &Gesture::Name { node, name }).text
    };
    let other = text
        .replace("(rauschen", "(wind")
        .replace("defnative rauschen", "defnative wind");
    let whole = &text[..text.find("   ;").expect("a comment")];
    for marked in ["(defnative «rauschen» [", &format!("«{whole}»")] {
        assert_eq!(name(marked, "wind"), other);
    }
    let other = text
        .replace(":gain", ":mal")
        .replace("(gain Float", "(mal Float");
    assert_eq!(name("(«gain» Float", "mal"), other);
    let twice = Gesture::Declare {
        text: "(defop rauschen [] -> Int 1)".into(),
    };
    assert_eq!(change(text, &twice), Err(Refusal::Taken("rauschen".into())));
    let call = at(text, "«(rauschen 1.0)»");
    assert_eq!(
        change(text, &Gesture::Dissolve { call }),
        Err(Refusal::Arguments)
    );
}

/// Small texts at the edges: what is nested stays, leaves stay apart, and no name means another.
#[test]
fn nothing_is_lost_at_the_edges() {
    let delete = |node| Gesture::Delete {
        node,
        through: None,
    };
    let back = |node: Place| Gesture::Back {
        from: node.clone(),
        to: Input::At(node),
        start: "_".into(),
    };
    let disconnect = |at| Gesture::Disconnect { at };
    let dissolve = |call| Gesture::Dissolve { call };
    let name = |node| Gesture::Name {
        node,
        name: "neu".into(),
    };
    let group = |node| Gesture::Group {
        nodes: vec![node],
        name: "davor".into(),
        types: Vec::new(),
        result: "Int".into(),
    };
    let with_two_behind = |node: Place| Gesture::Group {
        nodes: vec![node, vec![0, 1, 3], vec![0, 1, 5]],
        name: "davor".into(),
        types: Vec::new(),
        result: "Int".into(),
    };
    let to_the_first = |from| Gesture::Connect {
        from,
        to: Input::At(vec![0, 1, 1, 1]),
    };
    let table: &[(&str, On, &str)] = &[
        // Several of the last bindings of a `let` at once.
        (
            "(let [c (max _ 1) b 2 «d» (+ b 1)] (+ c b))",
            &to_the_first,
            "(let [b 2 d (+ b 1) c (max d 1)] (+ c b))",
        ),
        (
            "(let [c (max _ 1)\n      b 2 ; zwei\n      «d» (+ b 1)] ; drei\n  (+ c b))",
            &to_the_first,
            "(let [b 2 ; zwei\n      d (+ b 1)\n      c (max d 1)] ; drei\n  (+ c b))",
        ),
        // A comment that stands by itself between them stays.
        (
            "(let [c (max _ 1)\n      b 2\n      ; frei\n\n      «d» (+ b 1)]\n  (+ c b))",
            &to_the_first,
            "(let [b 2\n      d (+ b 1)\n      c (max d 1)\n      ; frei\n      ]\n  (+ c b))",
        ),
        (
            "(let [a «(+ 1 1)»\n      b (* 2 2)\n      ; frei\n\n      c (* 3 3)]\n  a)",
            &with_two_behind,
            "(defop davor [] -> Int\n  (let [a (+ 1 1)\n        b (* 2 2)\n        c (* 3 3)]\n    a))\n\n\
             (let [a (davor)\n      ; frei\n      ]\n  a)",
        ),
        (
            "(let [a «(+ 1 1)» b (* 2 2) c (* 3 3)] a)",
            &with_two_behind,
            "(defop davor [] -> Int\n  (let [a (+ 1 1)\n        b (* 2 2)\n        c (* 3 3)]\n    a))\n\n\
             (let [a (davor)] a)",
        ),
        // The last binding of a `let`, and its only one.
        (
            "(let [a 1 b «(+ a (max 2 3))»] a)",
            &delete,
            "(let [a 1 max1 (max 2 3)] a)",
        ),
        (
            "(let [a 1\n      b «(+ a (max 2 3))»]\n  a)",
            &delete,
            "(let [a 1\n      max1 (max 2 3)]\n  a)",
        ),
        (
            "(let [b «(+ 1 (max 2 3) (min 4 5))»] 0)",
            &delete,
            "(let [max1 (max 2 3) min1 (min 4 5)] 0)",
        ),
        // Lists and chains hold nodes, too.
        (
            "(fold «[(sqrt 1.0) 2.0]» 0.0 max)",
            &disconnect,
            "(let [list1 [(sqrt 1.0) 2.0]] (fold _ 0.0 max))",
        ),
        (
            "(+ 1 «(count [(sqrt 1.0)])»)",
            &delete,
            "(let [list1 [(sqrt 1.0)]] (+ 1 _))",
        ),
        (
            "(|> (abs 4.0) «(sqrt)» (max 3.0))",
            &delete,
            "(let [abs1 (abs 4.0)] (|> _ (max 3.0)))",
        ),
        (
            "(+ 1.0 «(|> (sqrt 9.0) (abs) (max 3.0))»)",
            &delete,
            "(let [abs1 (|> (sqrt 9.0) (abs))] (+ 1.0 _))",
        ),
        // A direct wire becomes one over a tick.
        (
            "(+ 1 «(max 2 3)»)",
            &back,
            "(let [max1 (max 2 3)] (+ 1 (prev max1 _)))",
        ),
        (
            "(+ «1.0» 2.0)",
            &back,
            "(let [value1 1.0] (+ (prev value1 _) 2.0))",
        ),
        // Brackets need no spaces, leaves do.
        (
            "(+ 1.0«(sqrt 2.0)»3.0)",
            &name,
            "(let [neu (sqrt 2.0)] (+ 1.0 neu 3.0))",
        ),
        ("(max 1.0«(count [1 2])»3.0)", &delete, "(max 1.0 _ 3.0)"),
        // A counter goes into a definition with its name.
        (
            "(let [n «(+ (prev n 0) 1)»] n)",
            &group,
            "(defop davor [] -> Int\n  (let [n (+ (prev n 0) 1)]\n    n))\n\n(let [n (davor)] n)",
        ),
        // The body binds the name of its parameter again.
        (
            "(defop f [(x Int)] -> Int (let [x (+ x x)] (* x 2)))\n«(f (max 1 2))»",
            &dissolve,
            "(defop f [(x Int)] -> Int (let [x (+ x x)] (* x 2)))\n\
             (let [x2 (max 1 2) x (+ x2 x2)] (* x 2))",
        ),
        // The signature makes a `Float` of what is written as an `Int` (NUM-08).
        (
            "(defop halb [(x Float)] -> Float (/ x 2))\n«(halb 1)»",
            &dissolve,
            "(defop halb [(x Float)] -> Float (/ x 2))\n(/ 1.0 2)",
        ),
        // Comments that stand by themselves, and a next line that is one.
        (
            "(let [a 1\n      b «(sqrt 2.0)»\n      ;; zu c\n      c 3]\n  a)",
            &delete,
            "(let [a 1\n      ;; zu c\n      c 3]\n  a)",
        ),
        (
            "(let [a (f _)\n\n      ;; frei\n\n      b 2]\n  (+ a «b»))",
            &|from| Gesture::Connect {
                from,
                to: Input::At(vec![0, 1, 1, 1]),
            },
            "(let [b 2\n      a (f b)\n\n      ;; frei\n      ]\n  (+ a b))",
        ),
    ];
    for &(before, gesture, wanted) in table {
        let (text, place) = marked(before);
        assert_eq!(changed(&text, &gesture(place)).text, wanted, "{before}");
    }
}

/// DATA-04 to DATA-06: a name in a vector that takes a pair apart goes along like any other, in a
/// `let`, a `fn` and a `for-each`.
#[test]
fn what_takes_a_pair_apart_goes_along() {
    let name = |node| Gesture::Name {
        node,
        name: "neu".into(),
    };
    let delete = |node| Gesture::Delete {
        node,
        through: None,
    };
    let copy = |node| Gesture::Copy { node };
    let unname = |node| Gesture::Unname { node };
    let dissolve = |call| Gesture::Dissolve { call };
    let group = |node| Gesture::Group {
        nodes: vec![node],
        name: "teil".into(),
        types: ["a", "b", "k", "v"]
            .map(|of| (of.into(), "Int".into()))
            .into(),
        result: "Int".into(),
    };
    // The first binding of the `let`, or the whole body, reads what is marked.
    let to_the_first = |from| Gesture::Connect {
        from,
        to: Input::At(vec![0, 1, 1, 1]),
    };
    let to_the_body = |from| Gesture::Connect {
        from,
        to: Input::At(vec![0, 2, 1]),
    };
    let written: &[(&str, On, &str)] = &[
        (
            "(let [[«a» b] (pair 1 2) c a] (+ a b c))",
            &name,
            "(let [[neu b] (pair 1 2) c neu] (+ neu b c))",
        ),
        (
            "(let [f (fn [[a «b»] c] (+ a b c))] (f (pair 1 2) 3))",
            &name,
            "(let [f (fn [[a neu] c] (+ a neu c))] (f (pair 1 2) 3))",
        ),
        (
            "(for-each [[«k» v] (entries {1 2}) :key k] (+ k v))",
            &name,
            "(for-each [[neu v] (entries {1 2}) :key neu] (+ neu v))",
        ),
        // The name behind hides the one before (DATA-06).
        (
            "(let [a 1 f (fn [a [«a» _]] a)] (f a (pair 1 2)))",
            &name,
            "(let [a 1 f (fn [a [neu _]] neu)] (f a (pair 1 2)))",
        ),
        // A node that is taken apart takes both of its names with it, and its copy has one.
        (
            "(let [[a b] «(pair 1 (max 2 3))» c 3] (+ a b c))",
            &delete,
            "(let [max1 (max 2 3) c 3] (+ _ _ c))",
        ),
        (
            "(let [[a b] «(pair 1 2)»] (+ a b))",
            &copy,
            "(let [[a b] (pair 1 2) pair1 (pair 1 2)] (+ a b))",
        ),
        // A wire from one of its names, also to what stood before it.
        (
            "(let [c (max _ 1) [a «b»] (pair 1 2)] (+ c a))",
            &to_the_first,
            "(let [[a b] (pair 1 2) c (max b 1)] (+ c a))",
        ),
        (
            "(for-each [[k «v»] (entries {1 2})] (+ _ k))",
            &to_the_body,
            "(for-each [[k v] (entries {1 2})] (+ v k))",
        ),
        // What needs such a name goes with the binding that gives it.
        (
            "(let [c (max _ 1) [a b] (pair 1 2) «d» (+ b 1)] (+ c a))",
            &to_the_first,
            "(let [[a b] (pair 1 2) d (+ b 1) c (max d 1)] (+ c a))",
        ),
        // Into the place of its one reader, also into a pair that is taken apart.
        (
            "(let [«x» (max 1 2) [a b] (pair x 3)] (+ a b))",
            &unname,
            "(let [[a b] (pair (max 1 2) 3)] (+ a b))",
        ),
        // The names in such a vector become parameters of a definition.
        (
            "(let [[a b] (pair 1 2)] «(+ a b)»)",
            &group,
            "(defop teil [(a Int) (b Int)] -> Int (+ a b))\n\n(let [[a b] (pair 1 2)] (teil a b))",
        ),
        (
            "(for-each [[k v] (entries {1 2})] «(+ k v)»)",
            &group,
            "(defop teil [(k Int) (v Int)] -> Int (+ k v))\n\n\
             (for-each [[k v] (entries {1 2})] (teil k v))",
        ),
        // A method of an `instance` takes no pair apart.
        (
            "(defop «a» [] -> Int 1)\n(instance Mass P (mass [[a b]] (a)))\n(a)",
            &name,
            "(defop neu [] -> Int 1)\n(instance Mass P (mass [[a b]] (neu)))\n(neu)",
        ),
        // In a definition that is dissolved they get other names where theirs are taken.
        (
            "(defop f [(p (Pair Int Int))] -> Int (let [[a b] p] (+ a b)))\n\
             (let [a 1] «(f (pair a 2))»)",
            &dissolve,
            "(defop f [(p (Pair Int Int))] -> Int (let [[a b] p] (+ a b)))\n\
             (let [a 1 [a2 b] (pair a 2)] (+ a2 b))",
        ),
        (
            "(defop f [(m (Map Int Int))] -> (List Int) (for-each [[a b] (entries m) :key a] b))\n\
             (let [a 1] «(f {a 2})»)",
            &dissolve,
            "(defop f [(m (Map Int Int))] -> (List Int) (for-each [[a b] (entries m) :key a] b))\n\
             (let [a 1] (for-each [[a2 b] (entries {a 2}) :key a2] b))",
        ),
    ];
    for &(before, gesture, wanted) in written {
        let (text, place) = marked(before);
        assert_eq!(changed(&text, &gesture(place)).text, wanted, "{before}");
    }
    let taken = Refusal::Taken("neu".into());
    let refused: &[(&str, On, Refusal)] = &[
        ("(let [[«a» neu] (pair 1 2)] a)", &name, taken.clone()),
        ("(let [neu 1 [«a» b] (pair 1 2)] a)", &name, taken.clone()),
        ("(let [«a» 1 [b neu] (pair 1 2)] a)", &name, taken.clone()),
        ("(for-each [[«k» v] m neu l] k)", &name, taken),
        // The pair has two names and no third, and no expression of its own for one of them.
        ("(let [[a b] «(pair 1 2)»] a)", &name, Refusal::Place),
        ("(let [[«a» b] (pair 1 2)] a)", &unname, Refusal::Place),
        ("(let [[a b] «(pair 1 2)»] a)", &unname, Refusal::Place),
        ("(let [[«a» b] (pair 1 2)] a)", &delete, Refusal::Place),
        ("(let [«[a b]» (pair 1 2)] a)", &delete, Refusal::Place),
        (
            "(let [c (max _ 1) [a b] «(pair 1 2)»] c)",
            &to_the_first,
            Refusal::Place,
        ),
        // Its copy would look back at what has no name there.
        (
            "(let [[a b] «(pair (+ (prev a 0) 1) 2)»] a)",
            &copy,
            Refusal::Place,
        ),
    ];
    for (before, gesture, why) in refused {
        let (text, place) = marked(before);
        assert_eq!(change(&text, &gesture(place)), Err(why.clone()), "{before}");
    }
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
    // What stood on the top level itself.
    let whole = "(+ (sqrt 1.0) 2.0)";
    assert_eq!(
        moved(whole, named("«(+ (sqrt 1.0) 2.0)»", "neu")),
        ["(+ (sqrt 1.0) 2.0) => (+ (sqrt 1.0) 2.0)"]
    );
    // The place of a node that is taken apart is its vector, and one of its names is a part of it.
    let pairs = "(let [[a b] (pair 1 2) [c d] (pair (+ a 1) b)] (+ c d))";
    assert_eq!(
        moved(pairs, named("[«c» d]", "neu")),
        ["(pair (+ a 1) b) => (pair (+ a 1) b)"]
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
    match chance.below(17) {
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
        6 => {
            let (new, hole) = NEW[chance.below(NEW.len())];
            let new = new.into();
            Gesture::Insert {
                at: node,
                node: new,
                hole,
            }
        }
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
        13 => Gesture::Move { at: node, to },
        15 => Gesture::Pass { node },
        14 => {
            let (new, hole) = NEW[chance.below(NEW.len())];
            let new = new.into();
            Gesture::Grow {
                from: node,
                at: other,
                node: new,
                hole,
            }
        }
        _ => Gesture::Remark {
            node,
            text: "so".into(),
        },
    }
}

/// New nodes, each with the hole that gets the wire.
const NEW: [(&str, usize); 4] = [
    ("(sqrt _)", 0),
    ("(if a _ 0.0)", 0),
    ("(mix _ _ 0.5)", 1),
    ("(f (fn [x] _) _ :t _)", 2),
];

/// A new node into which a wire goes comes into the body where one lets go of the wire, and what was nested at the other
/// end of it has a name afterwards. The wire goes into any hole of the node, and the others stay open.
#[test]
fn a_wire_leads_to_a_new_node() {
    let grow = |from: &'static str, node: &'static str, hole| {
        step(move |text| Gesture::Grow {
            from: at(text, from),
            at: at(text, "\n  «licht»)"),
            node: node.into(),
            hole,
        })
    };
    let last = "licht  (* 8.0 (weich ziel))";
    holds(
        LIGHT,
        vec![
            case(
                "from a node with a name",
                &[(
                    last,
                    "licht  (* 8.0 (weich ziel))\n      max1   (max ziel _)",
                )],
                vec![grow("\n      «ziel»  ", "(max _ _)", 0)],
            ),
            case(
                "into the second hole",
                &[(
                    last,
                    "licht  (* 8.0 (weich ziel))\n      if1    (if _ nah 0.0)",
                )],
                vec![grow("«nah»    (<", "(if _ _ 0.0)", 1)],
            ),
            case(
                "from a nested node",
                &[(
                    last,
                    "weich1 (weich ziel)\n      licht  (* 8.0 weich1)\n      sqrt1  (sqrt weich1)",
                )],
                vec![grow("«(weich ziel)»", "(sqrt _)", 0)],
            ),
        ],
    );
}

/// Where the new node goes into a body that stands before what it reads, that is bound before it, with what it needs.
#[test]
fn a_wire_leads_to_a_new_node_inside() {
    let before = "\
(let [a    (sin 0.5)
      ys   (for-each [x (range 3)] (+ a 1.0))
      half (* a 0.5)
      b    (+ (cos half) 0.25)]
  (+ b (sum ys)))
";
    let grow = |from: &'static str| {
        step(move |text| Gesture::Grow {
            from: at(text, from),
            at: at(text, "«(+ a 1.0)»"),
            node: "(max _ _)".into(),
            hole: 0,
        })
    };
    let rest = "\n      half (* a 0.5)\n      b    (+ (cos half) 0.25)]";
    holds(
        before,
        vec![
            case(
                "from one before",
                &[("(+ a 1.0)", "(let [max1 (max a _)] (+ a 1.0))")],
                vec![grow("«a»    (")],
            ),
            case(
                "from a name behind",
                &[
                    (rest, "]"),
                    (
                        "      ys ",
                        "      half (* a 0.5)\n      b    (+ (cos half) 0.25)\n      ys ",
                    ),
                    ("(+ a 1.0)", "(let [max1 (max b _)] (+ a 1.0))"),
                ],
                vec![grow("«b»    (")],
            ),
            case(
                "from a nested one behind",
                &[
                    (rest, "\n      b    (+ cos1 0.25)]"),
                    (
                        "      ys ",
                        "      half (* a 0.5)\n      cos1 (cos half)\n      ys ",
                    ),
                    ("(+ a 1.0)", "(let [max1 (max cos1 _)] (+ a 1.0))"),
                ],
                vec![grow("«(cos half)»")],
            ),
        ],
    );
}

/// The last expression of a `let` gives what the whole gives (LET-05), and the name of the whole is not seen within it
/// (LET-06).
#[test]
fn a_wire_goes_from_a_result_back_into_its_let() {
    let grow = |marked: &'static str| {
        step(move |text| Gesture::Grow {
            from: at(text, marked),
            at: at(text, marked),
            node: "(max _ 2.0)".into(),
            hole: 0,
        })
    };
    let value = "(let [a 0.5\n      b (sin a)]\n  1.0)\n";
    let whole = "«(let [a 0.5\n      b (sin a)]\n  1.0)»";
    holds(
        value,
        vec![
            case(
                "a value gets a name there, before the one that reads it",
                &[
                    ("      b (sin a)", "      value1 1.0\n      b (sin value1)"),
                    ("  1.0)", "  value1)"),
                ],
                vec![connect(whole, "(sin «a»)")],
            ),
            case(
                "to a new node",
                &[
                    (
                        "(sin a)]",
                        "(sin a)\n      value1 1.0\n      max1 (max value1 2.0)]",
                    ),
                    ("  1.0)", "  value1)"),
                ],
                vec![grow(whole)],
            ),
        ],
    );
    let field = "(let [p (vec2 0.5 1.0)\n      b (sin 0.5)]\n  p.x)\n";
    let whole = "«(let [p (vec2 0.5 1.0)\n      b (sin 0.5)]\n  p.x)»";
    holds(
        field,
        vec![
            case(
                "a field is read there once more",
                &[("(sin 0.5)", "(sin p.x)")],
                vec![connect(whole, "(sin «0.5»)")],
            ),
            case(
                "to a new node",
                &[("(sin 0.5)]", "(sin 0.5)\n      max1 (max p.x 2.0)]")],
                vec![grow(whole)],
            ),
        ],
    );
    let nested = "(let [a (sin 0.5)]\n  (do (send a -> x) (let [b (prev _ 0.5)] 2.0)))\n";
    let whole = "«(let [a (sin 0.5)]\n  (do (send a -> x) (let [b (prev _ 0.5)] 2.0)))»";
    holds(
        nested,
        vec![case(
            "through a `do`",
            &[
                ("[b (prev _ 0.5)]", "[value1 2.0 b (prev value1 0.5)]"),
                (" 2.0)))", " value1)))"),
            ],
            vec![connect(whole, "(prev «_»")],
        )],
    );
    // The value of a name that is read outside of the `let`.
    let read = "(let [x (let [a 0.5\n            b (sin a)]\n        1.0)]\n  (+ x 2.0))\n";
    let value: [(&str, &str); 2] = [
        (
            "            b (sin a)",
            "            value1 1.0\n            b (sin value1)",
        ),
        ("        1.0)", "        value1)"),
    ];
    holds(
        read,
        vec![
            case(
                "from where the name is read",
                &value,
                vec![connect("(+ «x» 2.0)", "(sin «a»)")],
            ),
            case(
                "from the name itself",
                &value,
                vec![connect("[«x» (let", "(sin «a»)")],
            ),
            case(
                "the wire at its other end",
                &[value[0], value[1], ("(+ x 2.0)", "(+ _ 2.0)")],
                vec![moves("(+ «x» 2.0)", "(sin «a»)")],
            ),
            case(
                "from a second name for it",
                &[value[0], value[1], ("(+ x 2.0)", "(let [y x] (+ y 2.0))")],
                vec![
                    set("«(+ x 2.0)»", "(let [y x] (+ y 2.0))"),
                    connect("(+ «y» 2.0)", "(sin «a»)"),
                ],
            ),
        ],
    );
    // Where a name stands for itself no value is found, and the search for it ends.
    for (text, from) in [
        ("(let [x (let [a 0.5 b (sin a)] x)] (+ x 1.0))", "(+ «x»"),
        ("(let [x (let [a 0.5 b (sin a)] x)] (+ x 1.0))", "[«x»"),
        (
            "(let [x (let [a 0.5 b (sin a)] y) y x] (+ y 1.0))",
            "(+ «y»",
        ),
    ] {
        let wire = change(text, &connect(from, "(sin «a»)")(text)).expect("a change");
        let name = from.trim_matches(['(', '+', ' ', '[', '«', '»']);
        assert!(
            wire.text.contains(&format!("(sin {name})")),
            "{}",
            wire.text
        );
    }
    // A `prev` sees the name of the whole from within it (LET-03).
    for (text, to) in [
        ("(let [a 0.5 b (prev a 0.5)] 2.0)", "(prev «a» 0.5)"),
        (
            "(let [p (vec2 (prev p.y 0.5) 1.0) b (sin 0.5)] p.x)",
            "(prev «p.y» 0.5)",
        ),
    ] {
        let wire = Gesture::Connect {
            from: at(text, &format!("«{text}»")),
            to: input(text, to),
        };
        let new = change(text, &wire).expect("a change").text;
        let within = text.replace(&to.replace(['«', '»'], ""), "(prev let1 0.5)");
        assert_eq!(new, format!("(let [let1 {within}] let1)"));
    }
    let outside = "(+ (let [a 0.5] 1.0) (sin 0.5))\n";
    let new = change(
        outside,
        &Gesture::Connect {
            from: at(outside, "«(let [a 0.5] 1.0)»"),
            to: input(outside, "(sin «0.5»)"),
        },
    );
    let new = new.expect("a change").text;
    assert_eq!(new, "(let [let1 (let [a 0.5] 1.0)] (+ let1 (sin let1)))\n");
}

/// A step is a value only where its `sequence` takes it, such as in a binding (STEP-03), so no wire leads from it.
#[test]
fn no_wire_comes_from_a_step() {
    for (text, from) in [
        (
            "(let [a (sin 0.5)] (sequence (stay 1.0) (stay a)))",
            "«(stay a)»",
        ),
        (
            "(let [a (sin 0.5)] (sequence (wait-for true) (stay a)))",
            "«(wait-for true)»",
        ),
        (
            "(let [a (sin 0.5)] (sequence (if true (stay a) (stay 2.0))))",
            "«(if true (stay a) (stay 2.0))»",
        ),
        (
            "(let [a (sin 0.5)] (sequence (if true (stay a) (stay 2.0))))",
            "«(stay 2.0)»",
        ),
        (
            "(let [a (sin 0.5)] (sequence (repeat (stay a))))",
            "«(repeat (stay a))»",
        ),
    ] {
        let wire = Gesture::Connect {
            from: at(text, from),
            to: input(text, "(sin «0.5»)"),
        };
        assert_eq!(change(text, &wire), Err(Refusal::Step), "{text} {from}");
        let grow = Gesture::Grow {
            from: at(text, from),
            at: at(text, &format!("«{text}»")),
            node: "(max _ 2.0)".into(),
            hole: 0,
        };
        assert_eq!(change(text, &grow), Err(Refusal::Step), "{text} {from}");
        // What a step holds is a value.
        let value = Gesture::Connect {
            from: at(text, "«(sin 0.5)»"),
            to: input(text, "(stay «a»)"),
        };
        assert!(change(text, &value).is_ok(), "{text}");
    }
}

/// A step has a place only in its `sequence` (STEP-05). So one that waits for what a `match` or a condition asks goes where
/// it makes room for a wire, and what it reads stays.
#[test]
fn a_step_makes_room_for_a_wire() {
    let text = "(let [a (Some 2)]\n  (sequence\n    (match (wait-for (if (now) (Some 2) (None)))\n      (x (send x -> p)))\n    (if (wait-for true) (stay 1.0) (stay (sin 0.5)))\n    (do (wait 0.1) (send (sin 0.4) -> p))))\n";
    holds(
        text,
        vec![
            case(
                "what a `match` looks at",
                &[
                    (
                        "(Some 2)]",
                        "(Some 2)\n      if1 (if (now) (Some 2) (None))]",
                    ),
                    ("(match (wait-for (if (now) (Some 2) (None)))", "(match a"),
                ],
                vec![connect(
                    "«(Some 2)»]",
                    "(match «(wait-for (if (now) (Some 2) (None)))»",
                )],
            ),
            case(
                "a condition",
                &[("(if (wait-for true)", "(if _")],
                vec![step(|text| Gesture::Disconnect {
                    at: at(text, "(if «(wait-for true)»"),
                })],
            ),
        ],
    );
    // Where only a step can stand nothing makes room.
    for place in [
        "«(if (wait-for true) (stay 1.0) (stay (sin 0.5)))»",
        "«(stay 1.0)»",
        "«(stay (sin 0.5))»",
        "«(do (wait 0.1) (send (sin 0.4) -> p))»",
        "«(wait 0.1)»",
        "«(send (sin 0.4) -> p)»",
    ] {
        let wire = Gesture::Connect {
            from: at(text, "«(Some 2)»]"),
            to: input(text, place),
        };
        assert_eq!(change(text, &wire), Err(Refusal::Step), "{place}");
        let off = Gesture::Disconnect {
            at: at(text, place),
        };
        assert_eq!(change(text, &off), Err(Refusal::Step), "{place}");
    }
}

/// A binding within the `sequence` is one of the places where a step stands (STEP-03, STEP-22).
#[test]
fn a_step_gets_a_name_within_its_sequence() {
    let text =
        "(let [a (sin 0.5)]\n  (sequence\n    (let [k 0.05] (stay a :for k))\n    (stay 2.0)))\n";
    holds(
        text,
        vec![case(
            "in the `let` of a step",
            &[("(stay a :for k))", "(let [s (stay a :for k)] s))")],
            vec![named("«(stay a :for k)»", "s")],
        )],
    );
    let text = "(let [a (sin 0.5)]\n  (sequence\n    (do (send 1 -> p) (let [k 0.05] (stay a :for k)))\n    (stay 3.0)))\n";
    holds(
        text,
        vec![case(
            "its steps go with a `do`, in a `let` too",
            &[(
                "    (do (send 1 -> p) (let [k 0.05] (stay a :for k)))\n",
                "",
            )],
            vec![delete(
                "«(do (send 1 -> p) (let [k 0.05] (stay a :for k)))»",
                None,
            )],
        )],
    );
}

/// A node on a wire takes it at any of its holes.
#[test]
fn a_wire_goes_through_any_hole() {
    let through = |node: &'static str, hole| {
        step(move |text| Gesture::Insert {
            at: at(text, "(weich «ziel»)"),
            node: node.into(),
            hole,
        })
    };
    holds(
        LIGHT,
        vec![
            case(
                "the second",
                &[("weich ziel)", "weich (- 1.0 ziel))")],
                vec![through("(- 1.0 _)", 0)],
            ),
            case(
                "one behind others",
                &[("weich ziel)", "weich (mix _ ziel (f _)))")],
                vec![through("(mix _ _ (f _))", 1)],
            ),
        ],
    );
}

/// A wire that is taken off one input goes in at another one with all that it takes of the value, and what was nested at
/// the first is a node with a name afterwards. A `prev` looks back at whatever has a name, also at a later one (LET-03).
#[test]
fn a_wire_goes_from_one_input_to_another() {
    let text = "(let [a (vec2 0.5 0.25)\n      b (* a.x (cos 0.5)) ; so\n      c (prev d 0.0)\n      d (+ b _)]\n  d)";
    let case = |name, pieces: &[_], step| case(name, pieces, vec![step]);
    holds(
        text,
        vec![
            case(
                "with what it takes",
                &[("a.x", "_"), ("+ b _", "+ b a.x")],
                moves("(* «a.x»", "(+ b «_»)"),
            ),
            case(
                "over another one",
                &[("a.x", "_"), ("+ b _", "+ a.x _")],
                moves("(* «a.x»", "(+ «b» _)"),
            ),
            case(
                "a nested node",
                &[
                    (
                        "b (* a.x (cos 0.5)) ; so",
                        "cos1 (cos 0.5)\n      b (* a.x _) ; so",
                    ),
                    ("+ b _", "+ b cos1"),
                ],
                moves("«(cos 0.5)»", "(+ b «_»)"),
            ),
            case(
                "to a `prev`",
                &[("+ b _", "+ _ _"), ("prev d", "prev b")],
                moves("(+ «b» _)", "(prev «d» 0.0)"),
            ),
            case(
                "off a `prev`",
                &[("+ b _", "+ b d"), ("prev d", "prev _")],
                moves("(prev «d» 0.0)", "(+ b «_»)"),
            ),
            case(
                "a new wire to a `prev`, from a node without a name",
                &[
                    ("prev d", "prev cos1"),
                    ("(cos 0.5)) ; so", "cos1) ; so"),
                    ("\n      b", "\n      cos1 (cos 0.5)\n      b"),
                ],
                connect("«(cos 0.5)»", "(prev «d» 0.0)"),
            ),
        ],
    );
    // Nothing else than a name can stand there.
    let field = moves("(* «a.x»", "(prev «d» 0.0)")(text);
    assert_eq!(change(text, &field), Err(Refusal::Name("a.x".into())));
    // The name goes, and what only stood for it has a hole.
    let text = "(let [a (cos 0.5)\n      b a]\n  (+ b _))";
    let of_a_name = moves("b «a»", "(+ b «_»)")(text);
    let new = change(text, &of_a_name).expect("a change");
    assert_eq!(
        new.text,
        text.replace("b a", "b _").replace("+ b _", "+ b a")
    );
}

/// A value that one draws to where it stands stays there, without a name.
#[test]
fn what_is_there_already_changes_nothing() {
    let text = "(+ (sin 1.0) _)";
    for marked in ["(+ «(sin 1.0)»", "«_»)"] {
        for gesture in [connect(marked, marked), moves(marked, marked)] {
            let change = change(text, &gesture(text)).expect("a change");
            assert_eq!((&change.text[..], change.splices.len()), (text, 0));
        }
    }
}

/// A name that nothing in the text binds, such as one of a `Control`, means the same where a wire takes it. Where another
/// thing has that name, the gesture is refused.
#[test]
fn a_name_from_outside_is_not_caught() {
    let text = "(list (+ licht 1) (let [licht 2] (+ _ licht)) (+ _ 3))";
    let to = |end| connect("(+ «licht» 1)", end)(text);
    let caught = change(text, &to("(+ «_» licht)"));
    assert_eq!(caught, Err(Refusal::Taken("licht".into())));
    let free = change(text, &to("(+ «_» 3)")).expect("a change");
    assert_eq!(free.text, text.replace("(+ _ 3)", "(+ licht 3)"));
}

/// A gesture in one module of a text is the gesture in that module alone: the others stay as they are, and all that the
/// change names stands in the whole text. In a text of several versions nothing is written.
#[test]
fn a_gesture_counts_in_its_module() {
    let modules = [
        "(module a)\n(defop f [(x Float)] -> Float (sin x)) ; ä\n",
        LIGHT,
        "(sin (cos 0.5))",
    ];
    let text = modules.join("\n;; ---\n");
    let mut chance = Chance(3);
    let (mut written, mut named) = (0, 0);
    for (k, module) in modules.iter().enumerate() {
        let begins: usize = modules[..k]
            .iter()
            .map(|of| of.len() + "\n;; ---\n".len())
            .sum();
        for _ in 0..250 {
            let gesture = any(module, &mut chance);
            let within = begins + chance.below(module.len());
            let (alone, whole) = (change(module, &gesture), change_at(&text, within, &gesture));
            let (alone, whole) = match (alone, whole) {
                (Ok(alone), Ok(whole)) => (alone, whole),
                (alone, whole) => {
                    assert_eq!(alone, whole);
                    continue;
                }
            };
            let mut others = modules.map(String::from);
            others[k].clone_from(&alone.text);
            // What a gesture puts behind the last line of a module stands before the line between the two.
            assert_eq!(
                whole.text.replace("\n\n;; ---", "\n;; ---"),
                others.join("\n;; ---\n").replace("\n\n;; ---", "\n;; ---")
            );
            keeps(&text, &whole);
            assert_eq!(ways(module, &alone), ways(&text, &whole));
            let names = |of: &Change| {
                let names = of.named.iter().map(|at| of.text[at.clone()].to_string());
                names.collect::<Vec<_>>()
            };
            assert_eq!(names(&alone), names(&whole));
            named += whole.named.len();
            written += 1;
        }
    }
    assert!(written > 150 && named > 20, "{written} {named}");
    let versions = text.replacen(";; ---", ";; === swap 3", 1);
    let gesture = Gesture::Disconnect { at: vec![0, 1] };
    for at in [0, versions.len() - 1] {
        assert_eq!(change_at(&versions, at, &gesture), Err(Refusal::Several));
    }
}

/// Whatever is done, and however often: a gesture is refused or gives a text that can be read,
/// changes nothing but its splices, and loses no comment.
#[test]
fn no_gesture_breaks_a_text() {
    let mut chance = Chance(1);
    let mut written = 0;
    for start in [LIGHT, DESK, WALL, COUNTERS, CLOSE] {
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

/// The same in a file of a module, where a comment such as `;; ===` divides nothing: it keeps its words wherever it goes,
/// and what the file holds after a gesture is what the project holds that shows it, so that the next one can be written.
#[test]
fn a_file_of_a_module_takes_one_gesture_after_another() {
    let folder = std::env::temp_dir().join(format!("fugator-edit-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("farben.fuga");
    let project = |text: &str| {
        let file = |name: &str, text: &str| File {
            name: name.into(),
            text: text.into(),
        };
        let show = file("show.fuga", "(use farben)\n(sin 0.5)");
        Project::new(show, vec![file("farben.fuga", text)]).unwrap()
    };
    let shown = |of: &Project| of.files().map(|of| of.text.clone()).collect::<Vec<_>>();
    let mut chance = Chance(5);
    let mut written = 0;
    for start in [LIGHT, DESK, COUNTERS, CLOSE] {
        let mut start = format!("(module farben)\n{start}");
        let own = comments(&start).into_iter().map(String::from);
        for (k, comment) in own.collect::<Vec<_>>().iter().enumerate() {
            let words = [";; ===", ";; ---", ";; === swap 3"][k % 3];
            start = start.replacen(comment, words, 1);
        }
        start = start.replacen("(let [", "(let [;; ---\n ", 1);
        start = start.replacen("\n  (", "\n  ;; === so\n  (", 3);
        for _ in 0..20 {
            std::fs::write(&path, &start).unwrap();
            let mut now = project(&start);
            for _ in 0..30 {
                let files = shown(&now);
                let begins = now.written().len() - files[1].len();
                let gesture = any(&files[1], &mut chance);
                let Ok(change) = change_at(now.written(), begins, &gesture) else {
                    continue;
                };
                let Some(after) = now.after(&change.splices) else {
                    continue;
                };
                let (was, is) = rewrite(&path, &files[1], &after.splices).unwrap();
                let mut left = comments(&is);
                for comment in comments(&was) {
                    let place = left.iter().position(|other| *other == comment);
                    let is_gone = matches!(gesture, Gesture::Remark { .. });
                    if let Some(place) = place {
                        left.swap_remove(place);
                    } else {
                        assert!(is_gone, "{gesture:?} loses {comment} in\n{was}\n{is}");
                    }
                }
                assert_eq!(shown(&project(&is)), shown(&after.project), "{gesture:?}");
                now = after.project;
                written += 1;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
    assert!(written > 300, "{written} gestures were written");
}

/// A program whose brackets touch, with a chain, lists, a binding without a name, and a definition
/// that binds the name of its parameter again.
const CLOSE: &str = "\
(defop doppelt [(x Float)] -> Float (let [x (+ x x)] (max x 1.0)))
(let [a (+ 1.0(sqrt 2.0)3.0) _ (max a(min 3.0(abs a)4.0))
      b (|> (sqrt a) (max 1.0) (min (abs 4.0)))]
  (+ (sum [(sqrt a) (abs b)])b(doppelt (doppelt a))))
";

/// The heads of the calls of a text, but for those that only hold others.
fn heads(text: &str) -> Vec<String> {
    let tree = tree(text);
    let brackets = tree.nodes().iter().map(|node| node.written());
    let calls = brackets.filter_map(|text| text.strip_prefix('('));
    let heads = calls.map(|text| text.split([' ', '(', ')']).next().unwrap_or(""));
    let heads = heads.filter(|head| !matches!(*head, "let" | "|>" | "x"));
    let mut heads: Vec<String> = heads.map(str::to_string).collect();
    heads.sort();
    heads
}

/// Taking a wire off, wherever it is, leaves every node, and deleting one takes just this one.
#[test]
fn what_is_nested_stays() {
    let before = heads(CLOSE);
    let tree = tree(CLOSE);
    for (k, node) in tree.nodes().iter().enumerate() {
        let written = node.written();
        // What stands in a body of its own goes with it.
        if written.starts_with("(let") || written.starts_with("(defop") {
            continue;
        }
        let place = tree.place(k);
        let to = || Input::At(place.clone());
        let source = at(CLOSE, "«a» (+ 1.0");
        let start = || "1.0".to_string();
        for (gesture, less, more) in [
            (Gesture::Disconnect { at: place.clone() }, 0, 0),
            (
                Gesture::Connect {
                    from: source.clone(),
                    to: to(),
                },
                0,
                0,
            ),
            (
                Gesture::Back {
                    from: source,
                    to: to(),
                    start: start(),
                },
                0,
                1,
            ),
            (
                Gesture::Back {
                    from: place.clone(),
                    to: to(),
                    start: start(),
                },
                0,
                1,
            ),
            (
                Gesture::Delete {
                    node: place.clone(),
                    through: None,
                },
                1,
                0,
            ),
            (
                Gesture::Delete {
                    node: place.clone(),
                    through: Some(1),
                },
                1,
                0,
            ),
        ] {
            let Ok(change) = change(CLOSE, &gesture) else {
                continue;
            };
            let mut after = heads(&change.text);
            after.retain(|head| head != "prev");
            let gone = before.len() - after.len();
            // A leaf is no node, but it can name one.
            let is_a_call = written.starts_with('(');
            let holds = gone == less || gone == 0 && !is_a_call;
            assert!(holds, "{gesture:?} at {written} gives\n{}", change.text);
            assert_eq!(change.text.matches("(prev").count(), more, "{gesture:?}");
        }
    }
}

/// LET-11, MOD-30: where the program gives the head of a form to something of its own, a gesture sees
/// a call like any other.
#[test]
fn what_hides_a_form_is_a_call() {
    let own_case = "(defenum Cmd (Save Int) (Load Int))\n\
                    (let [q 3] (list (Save q) (Load q)))";
    let parameter = "(defop ap [(every (Fn [Int Int] Int))] -> Int (every 2 (+ 1 1)))\n\
                     (ap (fn [a b] (+ a b)))";
    for (text, step, after) in [
        (
            own_case,
            named("[«q» 3]", "zahl"),
            "(defenum Cmd (Save Int) (Load Int))\n\
             (let [zahl 3] (list (Save zahl) (Load zahl)))",
        ),
        (
            parameter,
            named("«(+ 1 1)»", "zwei"),
            "(defop ap [(every (Fn [Int Int] Int))] -> Int (let [zwei (+ 1 1)] (every 2 zwei)))\n\
             (ap (fn [a b] (+ a b)))",
        ),
    ] {
        assert_eq!(changed(text, &step(text)).text, after);
    }
}

/// A text with errors can be changed, too: whoever draws a program has one that is not done yet.
#[test]
fn a_broken_program_can_be_changed() {
    let pieces = [
        "(let [",
        "(let",
        "(fn [",
        "(for-each [",
        "(match a (",
        "(xfade",
        "(defop f [(",
        "(defop",
        "(defisland i :in [(",
        "(instance A B (",
        "(instance L T (let [",
        "(prev",
        "(send a ->",
        "(|> a",
        "(|> (f a)",
        "(if",
        "(do",
        "(when",
        "(module m)",
        "(Control c",
        "[",
        "{",
        ")",
        "]",
        "}",
        ")",
        "]",
        "-> Int",
        ":key",
        ":index",
        ":default",
        "a",
        "b",
        "a.b",
        "f",
        "_",
        "1",
        "; so\n",
    ];
    let mut chance = Chance(3);
    let (mut read_too, mut written) = (0, 0);
    for _ in 0..30_000 {
        let some = (0..4 + chance.below(9)).map(|_| chance.of(&pieces));
        let mut text = some.collect::<Vec<_>>().join(" ");
        // Every bracket that is open is closed, each by its own sign.
        let mut open = Vec::new();
        for c in text
            .lines()
            .flat_map(|line| line.split(';').next())
            .flat_map(str::chars)
        {
            match c {
                '(' => open.push(')'),
                '[' => open.push(']'),
                '{' => open.push('}'),
                ')' | ']' | '}' => drop(open.pop()),
                _ => {}
            }
        }
        text.push('\n');
        text.extend(open.iter().rev());
        if read(&text).is_err() || tree(&text).size() == 0 {
            continue;
        }
        read_too += 1;
        for _ in 0..12 {
            if let Ok(change) = change(&text, &any(&text, &mut chance)) {
                keeps(&text, &change);
                written += 1;
            }
        }
    }
    assert!(
        read_too > 1000 && written > 5000,
        "{read_too} texts, {written} gestures"
    );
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

/// A program that takes pairs apart in a `let`, a `fn` and a `for-each`, with state in one part of
/// a pair and over the elements.
const PAIRS: &str = "\
(defop beide [(p (Pair Int Int)) :mal (mal Int :default 2)] -> Int
  (let [[a b] p] (+ (* a mal) b)))

(let [t       (+ (prev t 0) 1)
      paar    (pair t (* t 2))
      [u v]   (pair (+ (prev u 3) 1) (mod t 4))
      tabelle {t 1 (+ t v 1) u}
      laengen (for-each [[k w] (entries tabelle) :key k] (+ (* k 10) (let [n (+ (prev n 0) w)] n)))
      um      (fn [[l r] n] (pair r (+ l n)))
      [_ r]   (um paar u)
      summe   (fold 0 (keys tabelle) (fn [s k] (+ s k)))]
  (+ (beide paar) (beide (pair v r) :mal 3) (fold 0 laengen (fn [s k] (+ s k))) summe u))
";

/// A program along a `Timeline`, with an operator and a name that are called like something on it.
const SHEET: &str = "\
(defop spur [(k Duration) (x Float)] -> Float (* x (track t.spur k)))
(Timeline t (Track spur (Key 0 (hoch 1.0)) (Key 0.05 (hoch 3.0) :ease :in)) (Marker n 0.05) (Loop 0.05 0.08))
(defop hoch [(x Float)] -> Float (+ x 0.5))
(let [n (+ (prev n 0) 1)
      t (playhead t :run (> n 2))
      m (if (passed? t.n t) 1.0 0.0)]
  [(spur t (float n)) (track t.spur t) m])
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
    let mut written = 0;
    for k in 0..120 {
        let program = [COUNTERS, COUNTERS, PAIRS, SHEET][k % 4];
        let before = values(program);
        let mut text = program.to_string();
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

/// COND-04, PURE-01: a condition behind the first is computed only when those before it do not hold. What keeps a value there, or
/// asks whether its context begins, gets its name there, too, since in the `let` around the `cond` it would see each tick.
#[test]
fn what_keeps_a_value_is_named_where_it_is_computed() {
    let calls = [
        "(P/rising (= 0 (mod n 2)))",
        "(P/falling (= 0 (mod n 2)))",
        "(P/changed? (floor (/ (float n) 5.0)))",
        "(P/first?)",
        "(> (seconds (P/time-true (> n 1))) 0.05)",
        "(> (seconds (P/time-scaled 1.0)) 0.05)",
        "(> (seconds (P/since-enter)) 0.05)",
        "(> (P/smooth (float n) 0.1) 3.0)",
        "(P/debounce (> n 5) 0.04)",
        "(> (count (P/added [(if (< (mod n 4) 2) 0 1)] :key (fn [k] k))) 0)",
        "(> (count (P/removed [(if (< (mod n 4) 2) 0 1)] :key (fn [k] k))) 0)",
        "(P/pulse-rate 20.0)",
        "(P/pulse-every 3)",
        "(> (P/delay n 0.05) 3)",
        // These are forms, and none has a prefix.
        "(became? (if (= 0 (mod n 2)) (Some n) (None)) Some)",
        "(> (try (if (= 0 (mod n 4)) (raise \"x\") n) :hold 0) 6)",
    ];
    let values = |text: &str| match run(&Program::new(text), &Recording::ticks(14)) {
        Outcome::Values { ticks, .. } => ticks.into_iter().map(|of| of.value).collect::<Vec<_>>(),
        other => panic!("{other:?} in\n{text}"),
    };
    for call in calls {
        for prefix in ["", "q/"] {
            let call = call.replace("P/", prefix);
            let program = |names: &str, asks: &str| {
                format!(
                    "(use core :as q)
(let [n (+ (prev n 0) 1) x (< (mod n 5) 3){names}]
  (cond (x 1) ({asks} 2) :else 3))"
                )
            };
            let text = program("", &call);
            let gesture = Gesture::Name {
                node: at(&text, &format!("(«{call}» 2)")),
                name: "neu".to_string(),
            };
            let change = changed(&text, &gesture);
            assert_eq!(values(&change.text), values(&text), "{}", change.text);
            // Around the `cond` it is another program.
            let outside = program(&format!(" neu {call}"), "neu");
            assert_ne!(values(&outside), values(&text), "{outside}");
        }
    }
}

/// Puts each node of a program into a definition of its own, and says how often that was written.
/// Every other name than these is an `Int`, and the node gives one of the results.
fn put_into_definitions(program: &str, types: &[(&str, &str)], results: &[&str]) -> usize {
    let before = values(program);
    let tree = tree(program);
    let names = tree.nodes().iter().filter_map(|node| match node.item {
        Item::Leaf(name) => Some(name),
        _ => None,
    });
    let of = |name: &str| types.iter().find(|(of, _)| *of == name);
    let types: Vec<(String, String)> = names
        .map(|name| (name.into(), of(name).map_or("Int", |(_, of)| of).into()))
        .collect();
    let mut written = 0;
    for node in 0..tree.size() {
        let same = |result: &&str| {
            let gesture = Gesture::Group {
                nodes: vec![tree.place(node)],
                name: "teil".into(),
                types: types.clone(),
                result: result.to_string(),
            };
            let Ok(change) = change(program, &gesture) else {
                return None;
            };
            match run(&Program::new(&change.text), &Recording::ticks(7)) {
                Outcome::Values { ticks, .. } => {
                    let after: Vec<_> = ticks.into_iter().map(|tick| tick.value).collect();
                    Some(after == before)
                }
                _ => Some(false),
            }
        };
        // The one type fits or the other.
        let given: Vec<bool> = results.iter().filter_map(same).collect();
        assert!(
            given.is_empty() || given.contains(&true),
            "{}",
            tree.nodes()[node].written()
        );
        written += usize::from(!given.is_empty());
    }
    written
}

/// Nodes put into a definition give what they gave (DEFOP-02, DEFOP-03).
#[test]
fn a_definition_gives_what_its_nodes_gave() {
    let written = put_into_definitions(COUNTERS, &[("drei", "Bool")], &["Int", "Bool"]);
    assert!(written > 30, "{written} definitions were written");
    let (pair, map, list) = ("(Pair Int Int)", "(Map Int Int)", "(List Int)");
    let of_a_pair = "(Fn [(Pair Int Int) Int] (Pair Int Int))";
    let names = [
        ("paar", pair),
        ("p", pair),
        ("tabelle", map),
        ("laengen", list),
    ];
    let types = [&names[..], &[("um", of_a_pair)]].concat();
    let of_two = "(Fn [Int Int] Int)";
    let results = [
        "Int",
        pair,
        map,
        list,
        of_a_pair,
        of_two,
        "(List (Pair Int Int))",
    ];
    let written = put_into_definitions(PAIRS, &types, &results);
    assert!(written > 30, "{written} definitions were written");
}
