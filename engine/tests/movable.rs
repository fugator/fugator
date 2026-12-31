//! `fugator::movable`: the Controls and the triggers of a program. What a program gives is not stated here
//! (AGENTS.md rule 30): only what stands in its declarations.

use std::ops::ControlFlow;

use fugator::movable::{Choice, Control, Movable};
use fugator::play::{Host, Incoming, play};
use fugator::project::{File, Project};
use fugator::shown::shown_value;
use fugator::typeface::Faces;
use fugator::{Finding, Program, Tick, Value};

fn movable(text: &str) -> Option<Movable> {
    Movable::of(&Program::new(text), &Faces::default())
}

fn control(name: &str, default: Option<Value>, range: Option<[Value; 2]>) -> Control {
    let name = name.to_string();
    // A `Float` with `:range` is one that a control of MIDI can move (CUE-44).
    let can_be_turned = matches!(range, Some([Value::Float(_), Value::Float(_)]));
    let turned_by = can_be_turned.then(Vec::new);
    Control {
        name,
        default,
        range,
        choices: Vec::new(),
        turned_by,
    }
}

/// Each stands there as it is declared, in the order of the text (SRC-09, SRC-10, SRC-16, SRC-19).
#[test]
fn a_program_says_what_one_can_move() {
    let text = "\
(Trigger flash)
(Control speed :default 1.0 :range [0 4] :slew 0.5)
(Trigger bang)
(Control many :default 3 :range [1 9])
(Control on :default false)
(Control later)
(if (control on) (control speed) (+ (control later :init 0.0) (float (control many))))";
    let expected = Movable {
        controls: vec![
            control(
                "speed",
                Some(Value::Float(1.0)),
                Some([Value::Float(0.0), Value::Float(4.0)]),
            ),
            control(
                "many",
                Some(Value::Int(3)),
                Some([Value::Int(1), Value::Int(9)]),
            ),
            control("on", Some(Value::Bool(false)), None),
            control("later", None, None),
        ],
        triggers: vec!["flash".to_string(), "bang".to_string()],
        outputs: vec!["main".to_string()],
        ..Movable::default()
    };
    assert_eq!(movable(text), Some(expected));
    let nothing = Movable {
        outputs: vec!["main".to_string()],
        ..Movable::default()
    };
    assert_eq!(movable("1.0"), Some(nothing));
    // Beside a vector that takes a pair apart (DATA-04).
    let of = |body: &str| movable(&format!("(Control speed :default 1.0)\n{body}"));
    let own = of("(control speed)");
    assert!(own.is_some());
    assert_eq!(
        of("(let [[a b] (pair 1 2)] (+ (control speed) (float a)))"),
        own
    );
}

/// The outputs for a picture stand there as the `Venue` names them, and lamps and sound are none (DEVICE-72, DEVICE-73).
#[test]
fn a_program_says_which_outputs_it_has() {
    let outputs = |text: &str| movable(text).unwrap().outputs;
    let venue = "\
(Venue halle (Output links :display 1) (Output rechts :display 2))
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output rechts (generate (pixels 2 2) (fn [p] 1.0)))";
    assert_eq!(outputs(venue), ["links", "rechts"]);
    assert_eq!(outputs("(generate (pixels 2 2) (fn [p] 1.0))"), ["main"]);
}

/// The lists of cues and the keys come with their names (CUE-02, CUE-41, CUE-42).
#[test]
fn a_program_says_which_keys_it_takes() {
    let text = "\
(Trigger flash)
(Control w :default 0.5 :range [0 1])
(Cues Evening (Cue 1 :set {w 1.0}))
(Cues Side (Cue 1 :set {w 0.0}))
(Bindings Desk (Bind (key :space) (Go Evening)) (Bind (midi-cc 7) w))
(Bindings Stage (Bind (key :f) flash) (Bind (key :escape) (Panic)))
(if (fired? flash) 0.0 (control w))";
    let movable = movable(text).unwrap();
    let lists = movable.lists.iter().map(|of| of.name.as_str());
    assert_eq!(lists.collect::<Vec<_>>(), ["Evening", "Side"]);
    let keys: Vec<(&str, &str)> = movable
        .keys
        .iter()
        .map(|(key, line)| (key.as_str(), line.as_str()))
        .collect();
    let expected = [
        ("escape", "Stage (key :escape)"),
        ("f", "Stage (key :f)"),
        ("space", "Desk (key :space)"),
    ];
    assert_eq!(keys, expected);
}

/// Of each cue there is what stands in the text for those at the desk, in its order (CUE-02 to CUE-04, CUE-07), and how
/// long it takes, where that is a time (CUE-13, CUE-63).
#[test]
fn a_program_says_what_its_cues_are() {
    let text = "\
(Control w :default 0.5 :range [0 1])
(Presets Looks (Preset calm {w 0.0}) (Preset storm {w 1.0}))
(Cues Evening :update-fade 2
  (Cue 1 \"Doors \\\"open\\\"\" :recall calm)
  (Cue 12.5 \"Storm\" :recall storm :fade 8)
  (Cue 3 :set {w 0.25} :fade 0.5)
  (Cue out :fade (at! [1.0] 4))
  (Cue end \"End\" :fade -1.0))
(control w)";
    let movable = movable(text).unwrap();
    let [list] = &movable.lists[..] else {
        panic!("{:?}", movable.lists);
    };
    let cues = list.cues.iter().map(|of| {
        let words = (of.title.as_deref(), of.recall.as_deref());
        (of.key.as_str(), words.0, words.1, of.fade)
    });
    let expected = [
        ("1", Some("Doors \"open\""), Some("calm"), None),
        ("12.5", Some("Storm"), Some("storm"), Some(8.0)),
        ("3", None, None, Some(0.5)),
        ("out", None, None, None),
        ("end", Some("End"), None, None),
    ];
    assert_eq!(cues.collect::<Vec<_>>(), expected);
}

/// Where nothing plays there is nothing to move.
#[test]
fn a_program_that_does_not_play_has_none() {
    for text in [
        "(",
        "(Control a :default 2.0 :range [0 1])\n(control a)",
        "(Control a :default 1.0)\n(control b)",
    ] {
        assert_eq!(movable(text), None, "{text}");
    }
}

/// Moves everything in the first tick, and hears what becomes of it.
struct Moves {
    lines: Vec<String>,
    judged: Vec<(String, Result<(), &'static str>)>,
    /// The value of the last tick.
    value: Option<Value>,
    /// To what cues have moved a Control.
    moved: Vec<Value>,
}

impl Moves {
    /// What becomes of these lines in a performance of this program.
    fn of(text: &str, lines: Vec<String>) -> Moves {
        let mut host = Moves {
            lines,
            judged: Vec::new(),
            value: None,
            moved: Vec::new(),
        };
        play(&Program::new(text), None, &mut host);
        host
    }
}

impl Host for Moves {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        // Only a later tick can say what a line did.
        let lines = self.lines.drain(..).map(Incoming::Line);
        (k < 8).then(|| lines.collect())
    }

    fn judged(&mut self, _: u64, _: &Incoming, line: &str, judged: Result<(), &'static str>) {
        self.judged.push((line.to_string(), judged));
    }

    fn moves(&mut self, faders: Vec<(&str, Value)>) {
        self.moved
            .extend(faders.into_iter().map(|(_, value)| value));
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.value = tick.value;
        ControlFlow::Continue(())
    }
}

/// A line with the name takes hold, also of what a module declares.
#[test]
fn a_line_with_the_name_moves_it() {
    let texts = [
        "(Control a :default 1.0)\n(Trigger b)\n(if (fired? b) (control a) 0.0)",
        "\
(module here)
(use other)
(half)
;; ---
(module other)
(Control a :default 1.0)
(defop half [] -> Float (* 0.5 (control a)))",
        "\
(module here)
(use other)
(Bindings Desk (Bind (key :g) (Go List)) (Bind (key :p) (Panic)))
(half)
;; ---
(module other)
(Control a :default 1.0)
(Cues List (Cue 1 :set {a 0.5}))
(defop half [] -> Float (* 0.5 (control a)))",
    ];
    for text in texts {
        let movable = movable(text).unwrap();
        let controls = movable.controls.iter();
        let controls = controls.map(|of| format!("{} 2.0", of.name));
        let lists = movable.lists.iter().map(|of| format!("(Go {})", of.name));
        let keys = movable.keys.into_values();
        let lines = controls.chain(movable.triggers).chain(lists).chain(keys);
        let lines: Vec<String> = lines.collect();
        assert!(!lines.is_empty(), "{text}");
        let taken: Vec<_> = lines.iter().map(|line| (line.clone(), Ok(()))).collect();
        assert_eq!(Moves::of(text, lines).judged, taken, "{text}");
    }
}

/// The project of these files, as it performs.
fn performing(files: &[&str]) -> Project {
    let mut files = files.iter().enumerate().map(|(k, text)| File {
        name: format!("{k}.fuga"),
        text: text.to_string(),
    });
    let program = files.next().unwrap();
    Project::new(program, files.collect()).unwrap().performing()
}

/// An enum that holds nothing is chosen from its cases (ENUM-02), and the line of each moves the Control to its value,
/// whichever module has the enum and whatever else is called like one of its cases.
#[test]
fn the_cases_of_an_enum_are_choices() {
    let programs: [&[&str]; 6] = [
        &["(defenum Sky (Night) (Storm) (Dawn))\n(Control sky :default (Storm))\n(control sky)"],
        &["(defenum Mood (Point) (Mesh) (Low))\n(Control sky :default (Mesh))\n(control sky)"],
        &[
            "(module show)\n(use sky.now)\n(Control sky :default (Storm))\n(control sky)",
            "(module sky.now)\n(defenum Sky (Night) (Storm) (Dawn))",
        ],
        &[
            "(module show)\n(use a :as a)\n(use b)\n(Control sky :default (a/On))\n(control sky)",
            "(module a)\n(defenum Light (On) (Off))",
            "(module b)\n(defenum Sound (Off) (On) (Low))",
        ],
        // The module that reads the lines does not see it, but that of the Control does (ADR-0186).
        &[
            "(use other)\n(defenum Sky (Night) (Storm))\n(Control sky :default (Night))\n(control sky)",
            "(module other)",
        ],
        &[
            "(module show)\n(use a)\n(told)",
            "(module a :private [Sky])\n(defenum Sky (Night) (Storm))\n(Control sky :default (Night))\n\
             (defop told [] -> Sky (control sky))",
        ],
    ];
    for files in programs {
        let project = performing(files);
        let text = project.text();
        let movable = movable(text).unwrap();
        let [sky] = &movable.controls[..] else {
            panic!("{text}");
        };
        let default = sky.default.as_ref().unwrap();
        let it = sky.choices.iter().filter(|of| of.value == *default);
        assert_eq!(it.count(), 1, "{text}");
        assert!(sky.choices.len() > 1, "{text}");
        for of in &sky.choices {
            let line = format!("{} {}", sky.name, of.text);
            let host = Moves::of(text, vec![line.clone()]);
            assert_eq!(host.judged, [(line, Ok(()))], "{text}");
            assert_eq!(host.value.as_ref(), Some(&of.value), "{text}");
        }
    }
}

/// What is told of a cue that moves it is shown like one of its choices, also where a module names its enum.
#[test]
fn a_cue_moves_it_to_one_of_its_choices() {
    let programs: [&[&str]; 2] = [
        &[
            "(defenum Sky (Night) (Dawn))\n(Control sky :default (Night))\n(Cues l (Cue 1 :set {sky (Dawn)}))\n(control sky)",
        ],
        &[
            "(module show)\n(use a :as a)\n(Control sky :default (a/Night))\n(Cues l (Cue 1 :set {sky (a/Dawn)}))\n(control sky)",
            "(module a)\n(defenum Sky (Night) (Dawn))",
        ],
    ];
    for files in programs {
        let project = performing(files);
        let text = project.text();
        let movable = movable(text).unwrap();
        let host = Moves::of(text, vec![format!("(Go {})", movable.lists[0].name)]);
        let [told] = &host.moved[..] else {
            panic!("{text}: {:?}", host.moved);
        };
        let sky = &movable.controls[0];
        let is_told = |of: &&Choice| shown_value(&of.value) == shown_value(told);
        let it: Vec<&Choice> = sky.choices.iter().filter(is_told).collect();
        assert_eq!(it.len(), 1, "{text}");
        assert_ne!(Some(&it[0].value), sky.default.as_ref(), "{text}");
    }
}

/// Where a case holds something, or no line can name the cases, there is nothing to choose from, and it is no fault.
#[test]
fn what_no_line_can_say_is_no_choice() {
    let programs: [&[&str]; 5] = [
        &[
            "(defenum Sky (Night) (Storm (force Float)))\n(Control sky :default (Night))\n(control sky)",
        ],
        &["(Control sky :default (vec2 0.0 1.0))\n(control sky)"],
        &["(Control sky :default (Some 1.0))\n(control sky)"],
        &["(Control sky :default 1.0)\n(control sky)"],
        // Neither the module that reads the lines sees it nor that of the Control.
        &[
            "(module show)\n(use other)\n(Control sky :default (night))\n(control sky)",
            "(module other :private [Sky])\n(defenum Sky (Night) (Storm))\n(defop night [] -> Sky (Night))",
        ],
    ];
    for files in programs {
        let project = performing(files);
        let movable = movable(project.text());
        let movable = movable.unwrap_or_else(|| panic!("{}", project.text()));
        assert_eq!(movable.controls[0].choices, [], "{}", project.text());
    }
}
