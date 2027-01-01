//! A name gets another one everywhere that it is meant. What a program gives nobody says here: a test says only that each
//! place has the new name that meant the old one, and no other, and that nothing else of the program is another one.

use std::collections::BTreeSet;

use fugator::Program;
use fugator::edit::{
    Beside, Change, Gesture, Refusal, Renamed, Splice, change_at, everywhere, places,
};
use fugator::graph::{End, Entry, Graph, of_text};
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// The text without the sign that marks a place in it, and the places.
fn unmarked(marked: &str) -> (String, Vec<usize>) {
    let (mut text, mut places) = (String::new(), Vec::new());
    for c in marked.chars() {
        match c {
            '»' => places.push(text.len()),
            _ => text.push(c),
        }
    }
    (text, places)
}

fn written(text: &str, splices: &[Splice]) -> String {
    let mut text = text.to_string();
    for of in splices.iter().rev() {
        text.replace_range(of.range.clone(), &of.text);
    }
    text
}

/// From each word behind a `»` of this text the name there becomes this one behind each of them, and nowhere else. Back it goes
/// from each of them as well.
fn becomes(marked: &str, was: &str, to: &str) {
    becomes_beside(marked, was, to, &[]);
}

/// The same, and this is another one by it as well.
fn becomes_beside(marked: &str, was: &str, to: &str, beside: &[Beside]) {
    let (text, asked) = unmarked(marked);
    let new = marked.replace(&format!("»{was}"), to);
    assert!(!new.contains('»') && !asked.is_empty(), "{marked}");
    // Nobody asks from the line of a script, which is a comment.
    let is_code = |text: &str, at: usize| {
        let line = text[..at].rsplit('\n').next();
        !line.unwrap_or_default().starts_with(";;")
    };
    let (_, afterwards) = unmarked(&marked.replace(&format!("»{was}"), &format!("»{to}")));
    let back = afterwards.into_iter().find(|&at| is_code(&new, at));
    let back = back.expect("a place that is no comment");
    for &at in asked.iter().filter(|&&at| is_code(&text, at)) {
        assert_eq!(
            places(&text, at).map(|of| of.len()),
            Some(asked.len()),
            "{marked}"
        );
        let there = everywhere(&text, at, to).unwrap_or_else(|why| panic!("{why}: {text}"));
        assert_eq!(written(&text, &there.splices), new);
        assert_eq!(there.beside, beside, "{marked}");
        let back = everywhere(&new, back, was).expect("the way back");
        assert_eq!(written(&new, &back.splices), text);
        assert_eq!(back.beside, beside, "{marked}");
    }
    assert_eq!(skeleton(&text), skeleton(&new));
}

/// The graph of a text without its words.
fn skeleton(text: &str) -> impl PartialEq + std::fmt::Debug + use<> {
    skeleton_of(of_text(text).expect("it can be read"))
}

fn skeleton_of(Graph { nodes, wires }: Graph) -> impl PartialEq + std::fmt::Debug + use<> {
    let nodes = nodes.into_iter().map(|of| {
        let inputs: Vec<_> = of.inputs.iter().map(|of| of.of).collect();
        let names = (of.names.len(), of.lines.len(), of.reads.len());
        let says = (of.state, of.gives, of.takes_more);
        (
            of.kind, of.parent, of.inner, names, inputs, of.effect, of.place, says,
        )
    });
    let ends = wires.iter().map(|of| (of.from, of.to));
    (nodes.collect::<Vec<_>>(), ends.collect::<Vec<_>>())
}

/// The name at the `»` of this text cannot become this one.
fn refuses(marked: &str, to: &str, why: Refusal) {
    let (text, places) = unmarked(marked);
    assert_eq!(everywhere(&text, places[0], to), Err(why), "{marked}");
}

/// LET-04, FN-01: a binding and a parameter, and nothing that is only called the same.
#[test]
fn a_binding_gets_another_name() {
    becomes(
        "; the a of it\n(let [»a 1.0 b (+ »a 1.0)] (let [a (* »a 2.0)] (+ a b)))\n(text \"a\")",
        "a",
        "first",
    );
    becomes(
        "(let [»p (vec2 1.0 2.0)] (+ »p.x (prev »p »p).y))",
        "p",
        "place",
    );
    becomes("(map [1 2] (fn [»x] (+ »x 1)))\n(let [x 2] x)", "x", "y");
}

/// DEFOP-07, DEFOP-23, TYPE-12: an operator, its parameter and that behind a keyword with it.
#[test]
fn an_operator_and_its_parameter_get_another_name() {
    becomes(
        "(»f 1.0)\n(defop »f [(x Float)] -> Float (* x 2.0))\n(|> 2.0 »f (»f))\n(let [f 1] f)",
        "f",
        "twice",
    );
    becomes(
        "(defop f [(»x Float) (y Float)] -> Float (+ »x y))\n(f 1.0 2.0)",
        "x",
        "z",
    );
    becomes(
        "(defop f [(x Float) :»by (»by Float)] -> Float (* x »by))\n(f 1.0 :»by 2.0)\n(let [by 1.0] (f by :»by by))",
        "by",
        "with",
    );
}

/// REC-02, ENUM-01, IFACE-01: a type, a case and a method.
#[test]
fn a_type_gets_another_name() {
    let ball = "(defrecord »Ball (x Float))\n(defop f [(b »Ball)] -> »Ball (»Ball :x (+ b.x 1.0)))\n(f (»Ball :x 1.0)).x";
    becomes(&ball.replace(").x", ")"), "Ball", "Disc");
    becomes(
        "(defenum Mode (Day) (»Night Int))\n(defop f [(m Mode)] -> Int (match m ((Day) 0) ((»Night k) k)))\n(f (»Night 1))",
        "Night",
        "Late",
    );
    becomes(
        "(definterface Form [t] (»area [(a t)] -> Float))\n(defrecord Ball (x Float))\n\
         (instance Form Ball (»area [b] b.x))\n(»area (Ball :x 1.0))",
        "area",
        "size",
    );
}

/// MOD-10, MOD-20, MOD-26: what another module uses, by itself, behind a prefix and behind `:only`, and what a module names as
/// its own.
#[test]
fn it_gets_the_name_in_every_module() {
    let light = "(module light :private [»secret])\n(defop glow [(x Float)] -> Float (»secret x))\n\
                 (defop »secret [(x Float)] -> Float x)";
    let main = "(module main)\n(use light)\n(defop secret [] -> Float 1.0)\n(+ (glow 1.0) (secret))\n;; ---\n";
    becomes(&format!("{main}{light}"), "secret", "hidden");
    let main = "(module main)\n(use light :as l)\n(use more)\n(defop glow [] -> Float 1.0)\n(+ (l/»glow 1.0) (glow) (more))\n";
    let more = "(module more)\n(use light :only [»glow])\n(defop more [] -> Float (»glow 2.0))\n";
    let light = "(module light)\n(defop »glow [(x Float)] -> Float x)";
    becomes(
        &format!("{main};; ---\n{more};; ---\n{light}"),
        "glow",
        "shine",
    );
    becomes(
        "(module main)\n(use »light)\n(use »light :as l)\n(+ (glow 1.0) (l/glow 1.0))\n;; ---\n(module »light)\n\
         (defop glow [(x Float)] -> Float x)",
        "light",
        "lights.far",
    );
}

/// MOD-14, PORT-18, PORT-19, CUE-07, CUE-08: what a program declares, what its islands give and take, and its cues.
#[test]
fn a_declaration_gets_another_name() {
    becomes(
        "(Control »hell :default 0.5 :range [0 1])\n(Presets Looks (Preset dark {»hell 0.1}))\n(Cues M (Cue 1 :recall dark))\n\
         (defisland a :tick 60 :in [(»hell Float :from show)] :out [(n Float :init 0.0)] (send »hell -> n))\n\
         (let [hell (control »hell)] (+ hell (port a n)))",
        "hell",
        "bright",
    );
    let islands = "(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))\n\
                   (defisland b :tick 60 :in [(n Int :from a :init 0)] :out [(m Int :init 0)] (send (+ n 1) -> m))\n\
                   (+ (port a n) (port b m))";
    let named = islands.replace("defisland a", "defisland »a");
    let named = named
        .replace(":from a", ":from »a")
        .replace("port a", "port »a");
    becomes(&named, "a", "first");
    let entry = islands
        .replace("(n Int", "(»n Int")
        .replace("-> n", "-> »n");
    let entry = entry
        .replace("(+ n", "(+ »n")
        .replace("port a n", "port a »n");
    becomes(&entry, "n", "count");
    becomes(
        "(Timeline piece (Track »moon (Key 0:00 0.0) (Key 0:10 1.0)) (Marker end 0:10))\n(track piece.»moon)",
        "moon",
        "sun",
    );
    let desk = "(Control h :default 0.5 :range [0 1])\n(Presets Looks (Preset »dark {h 0.1}))\n\
                (Cues M (Cue 1 :recall »dark) (Cue 2 :recall »dark))\n(control h)";
    becomes(desk, "dark", "night");
    let go = "(Control h :default 0.5 :range [0 1])\n(Cues M (Cue »1 :set {h 0.1}) (Cue 2 :set {h 1.0}))\n\
              (Bindings Desk (Bind (key :space) (Go M :cue »1)))\n(control h)";
    becomes(go, "1", "begin");
}

/// A name that is taken, or that would come between a word and what it means, is refused.
#[test]
fn a_taken_name_is_refused() {
    let taken = |to: &str| Refusal::Taken(to.to_string());
    refuses("(let [»a 1 b 2] (+ a b))", "b", taken("b"));
    // Another one is around it, or within it, or of the library.
    refuses("(let [b 1] (let [»a 2] (+ a b)))", "b", taken("b"));
    refuses("(let [»a 1] (let [b 2] (+ a b)))", "b", taken("b"));
    refuses("(let [»a 1] (+ a pi))", "pi", taken("pi"));
    let two = "(defop »f [] -> Int 1)\n(defop g [] -> Int 2)\n(+ (f) (g))";
    refuses(two, "g", taken("g"));
    refuses(
        "(Control »a :default 0.5)\n(Control b :default 0.5)\n(control a)",
        "b",
        taken("b"),
    );
    let used = "(module main)\n(use light)\n(defop own [] -> Float 1.0)\n(+ (glow) (own))\n;; ---\n\
                (module light)\n(defop »glow [] -> Float 1.0)";
    refuses(used, "own", taken("own"));
    refuses(
        &used.replace('»', "").replace("defop own", "defop »own"),
        "glow",
        taken("glow"),
    );
}

/// What cannot be a name there is none, and a type stays one.
#[test]
fn what_is_no_name_is_refused() {
    let no = |to: &str| Refusal::Name(to.to_string());
    for to in [
        "", "a b", "1", ":k", "\"s\"", "l/a", "a.b", "(a)", "let", "Big", "_",
    ] {
        refuses("(let [»a 1] a)", to, no(to));
    }
    refuses("(defop »f [] -> Int 1)\n(f)", "define", no("define"));
    refuses(
        "(defrecord »Ball (x Float))\n(Ball :x 1.0)",
        "ball",
        no("ball"),
    );
    refuses("(+ 1 »2)", "a", Refusal::Place);
    refuses("(»abs 2)", "a", Refusal::Place);
    refuses("(let [»a 1] a", "b", Refusal::Unread);
    refuses(
        "(let [»a 1] a)\n;; ===\n(let [a 1] a)",
        "b",
        Refusal::Several,
    );
}

/// Where only types say that the program reads it, it is refused instead of half done.
#[test]
fn what_only_types_know_is_refused() {
    let ball = "(defrecord Ball (»x Float) (y Float))\n(defop f [(b Ball)] -> Float b.x)\n(f (Ball :x 1.0 :y 2.0))";
    refuses(ball, "z", Refusal::Read("x".to_string()));
    // The other one nobody reads in this way.
    becomes(
        "(defrecord Ball (x Float) (»y Float))\n(defop f [(b Ball)] -> Float b.x)\n(f (Ball :x 1.0 :»y 2.0))",
        "y",
        "z",
    );
}

/// RAND-02, RAND-04: the names around a `random` are in its numbers, also those of an operator that calls it.
#[test]
fn it_says_that_random_gives_other_numbers() {
    let random = |marked: &str, was: &str| becomes_beside(marked, was, "other", &[Beside::Random]);
    random("(let [»a (random)] »a)", "a");
    let spark = "(defop spark [(x Float)] -> Float (* x (random)))\n(defop calm [] -> Float 1.0)\n\
                 (let [a (spark 1.0) b (calm)] (+ a b))";
    random(&spark.replace("spark", "»spark"), "spark");
    random(&spark.replace("[a", "[»a").replace("(+ a", "(+ »a"), "a");
    // RAND-11: also where only the name of one stands.
    random("(let [»g random] (»g 3))", "g");
    random(
        "(defop roll [(y Int)] -> Float (random y))\n(let [»g roll] (»g 3))",
        "g",
    );
    // Nothing random stands here.
    becomes(&spark.replace("calm", "»calm"), "calm", "other");
    becomes(
        &spark.replace("b (", "»b (").replace("a b)", "a »b)"),
        "b",
        "other",
    );
    becomes(
        &spark.replace("(x F", "(»x F").replace("* x", "* »x"),
        "x",
        "other",
    );
}

/// TEXT-08: the text of a value says the name of its case.
#[test]
fn it_says_that_a_text_has_the_new_name() {
    let mode =
        "(defenum Mode (»Day) (Night))\n(defenum Other (Up) (Down))\n(let [m (»Day)] (str m))";
    becomes_beside(mode, "Day", "Noon", &[Beside::Text]);
    becomes_beside(
        &mode.replace("(str m)", "(|> m (str \"!\"))"),
        "Day",
        "Noon",
        &[Beside::Text],
    );
    becomes(&mode.replace('»', "").replace("Up", "»Up"), "Up", "Top");
    becomes(&mode.replace("(str m)", "(is m »Day)"), "Day", "Noon");
}

/// ISLAND-25, SRC-07: a tick reads what islands and devices send at once in the order of their names.
#[test]
fn it_says_that_what_comes_at_once_has_another_order() {
    let two = "(defisland »b :tick 60 :out [(e (Events Int))] (send 1 -> e))\n\
               (defisland c :tick 60 :out [(e (Events Int))] (send 2 -> e))\n\
               (merge (port »b e) (port c e))";
    becomes_beside(two, "b", "d", &[Beside::Order]);
    becomes(two, "b", "a");
    // A value has no order among others.
    let values = two.replace("(e (Events Int))", "(e Int :init 0)");
    becomes(&values.replace("merge", "+"), "b", "d");
    let devices = "(OscIn »b :port 9000 :out [(e (Events Int) :at \"/x\")])\n\
                   (OscIn c :port 9001 :out [(e (Events Int) :at \"/x\")])\n\
                   (merge (port »b e) (port c e))\n;; @ 1 »b e 1\n;; @ 1 c e 2";
    becomes_beside(devices, "b", "d", &[Beside::Order]);
    becomes(devices, "b", "a");
    // The show is one of them.
    let show = "(Trigger go)\n(OscIn »b :port 9000 :out [(e (Events Unit) :at \"/x\")])\n\
                (merge (port »b e) (port show go))";
    becomes_beside(show, "b", "z", &[Beside::Order]);
    becomes(show, "b", "c");
    // Also where an operator sends it.
    let lines = "(defrecord R (n Int))\n(CsvLog log :file \"x.csv\" :type R)\n\
                 (defop say [(k Int)] -> Unit (send (R :n k) -> log))\n\
                 (defisland »b :tick 60 (say 1))\n(defisland c :tick 60 (say 2))\n1";
    becomes_beside(lines, "b", "d", &[Beside::Order]);
    becomes(&lines.replace("60 (say 2)", "60 (nothing)"), "b", "d");
}

/// Where the engine stops at something of the program, it cannot look for any of that.
#[test]
fn it_says_that_it_does_not_know() {
    // Unicode 14.0 does not know the second name (box `unicode`).
    let text = "(let [»a (random) \u{378} 2] »a)";
    becomes_beside(text, "a", "b", &[Beside::Unknown]);
}

/// An error in the same line cannot hide that a place stays behind.
#[test]
fn an_error_hides_no_place() {
    let text =
        "(defrecord Ball (»x Float))\n(let [b (Ball :x 1.0)] [(with b :x 2.0) (with b :q 3.0)])";
    refuses(text, "z", Refusal::Read("x".to_string()));
    // One in another form is none of its business.
    becomes(
        "(defop big [(»size Float)] -> Vec2 (vec2 »size 1.0))\n(defop bad [] -> Float \"no\")\n\
         (str :size)",
        "size",
        "wide",
    );
}

/// DEVICE-02, DEVICE-04, FILE-53, FILE-77: what comes in or goes out is told by a name of the program.
#[test]
fn what_is_known_outside_is_refused() {
    let outside = |name: &str| Refusal::Outside(name.to_string());
    let pad = "(OscIn pad :port 9000 :out [(»hell Float :init 0.0)])\n(port pad hell)";
    refuses(pad, "dim", outside("hell"));
    becomes(
        "(OscIn pad :port 9000 :out [(»hell Float :at \"/hell\" :init 0.0)])\n(port pad »hell)",
        "hell",
        "dim",
    );
    becomes(&pad.replace('»', "").replace("pad", "»pad"), "pad", "desk");
    let calls = "(defenum Call (»Go) (Scene (name String)))\n(OscIn pad :port 8000 :out [(op (Events Call) :at \"/pad\")])\n\
                 (fold 0 (port pad op) (fn [n _] (+ n 1)))";
    refuses(calls, "Start", outside("Go"));
    becomes(
        &calls.replace('»', "").replace("Call", "»Call"),
        "Call",
        "Order",
    );
    let guests = "(defenum Kind (»Child) (Adult))\n(defrecord Guest (»kind Kind) (»age Int))\n(defrecord Own (»size Int))\n\
                  (CsvLog log :file \"guests.csv\" :type Guest)\n(send (Guest :kind (Child) :age 7) -> log)\n(Own :size 1)";
    let (text, places) = unmarked(guests);
    for (at, to) in places.into_iter().zip(["Young", "sort", "years", "length"]) {
        let there = everywhere(&text, at, to);
        assert_eq!(there.is_ok(), to == "length", "{to}: {there:?}");
        assert!(
            there.is_ok() || matches!(there, Err(Refusal::Outside(_))),
            "{to}"
        );
    }
}

/// ADR-0091: the lines of a script name what is declared, and the ports of it.
#[test]
fn the_lines_of_a_script_go_along() {
    let level = "(Control »level :default 0.5)\n(Gpio level-button :pin 17)\n(control »level)\n;; @ 1 »level 0.25\n\
                 ;; level\n;; @ 2 level-button pressed";
    becomes(level, "level", "light");
    becomes(
        &level
            .replace('»', "")
            .replace("level-button", "»level-button"),
        "level-button",
        "key",
    );
    let pad = "(OscIn »pad :port 9000 :out [(pad Float :at \"/x\" :init 0.0)])\n(port »pad pad)\n;; @ 1 »pad pad 0.25";
    becomes(pad, "pad", "desk");
    let entry = pad.replace('»', "").replace("(pad F", "(»pad F");
    let entry = entry
        .replace("pad pad)", "pad »pad)")
        .replace("1 pad pad", "1 pad »pad");
    becomes(&entry, "pad", "dim");
    let cues = "(Control h :default 0.5 :range [0 1])\n(Cues M (Cue »1 :set {h 0.1}) (Cue 2 :set {h 1.0}))\n(control h)\n\
                ;; @ 1 (Go M :cue »1)\n;; @ 1 h 1";
    becomes(cues, "1", "begin");
    becomes(&cues.replace('»', "").replace("M ", "»M "), "M", "Evening");
}

/// An output that a `Venue` holds is one of the declarations that a line names (LAG-28).
#[test]
fn a_line_names_an_output_of_a_venue() {
    let wall = "(Venue Foyer (Output »wall :display 1) (Output other :display 2))\n(output »wall 1.0)\n;; @ 0 »wall :shows 144\n\
                ;; @ 1 other :shows 60";
    becomes(wall, "wall", "ceiling");
    // A definition can have the same name. A line begins with the output, and a value calls the definition.
    let definition = "(Venue Foyer (Output wall :display 1))\n(defop »wall [(x Float)] -> Float x)\n(Control h :default 0.0)\n\
                      (output wall (»wall (control h)))\n;; @ 0 wall :shows 144\n;; @ 1 h (»wall 0.7)";
    becomes(definition, "wall", "ceiling");
    let output = definition
        .replace("»", "")
        .replace("Output wall", "Output »wall");
    let output = output
        .replace("(output wall", "(output »wall")
        .replace("0 wall", "0 »wall");
    becomes(&output, "wall", "ceiling");
}

/// A name with a prefix in a line is the one of the module that a `use` names with that (MOD-21, ADR-0186).
#[test]
fn a_line_names_what_another_module_gives() {
    let program = "(use one :as o)\n(use two :as t)\n(Control h :default 0.0)\n(control h)\n;; @ 1 h (o/»three 1.0)\n\
                   ;; @ 2 h (+ (t/four 1.0) (o/»three 2.0))\n;; ---\n(module one)\n\
                   (defop »three [(x Float)] -> Float (* 3.0 x))\n;; ---\n(module two)\n\
                   (defop four [(x Float)] -> Float (* 4.0 x))";
    becomes(program, "three", "triple");
    // Of two operators with one name the prefix says which.
    let both = program.replace("four", "three");
    becomes(&both, "three", "triple");
    let of_two = both.replace('»', "");
    let of_two = of_two.replace("t/three", "t/»three").replace(
        "three [(x Float)] -> Float (* 4",
        "»three [(x Float)] -> Float (* 4",
    );
    becomes(&of_two, "three", "triple");
    let case = "(use kinds :as k)\n(Control c :default (k/Off))\n(control c)\n;; @ 1 c (k/»On)\n;; ---\n(module kinds)\n\
                (defenum Lamp (Off) (»On))";
    becomes(case, "On", "Bright");
    // The library has the prefix, so the word is its own.
    let of_the_library = "(use core :as c)\n(defop »half [(x Float)] -> Float (* 0.5 x))\n(Control h :default 0.0)\n\
                          (+ (control h) (»half 1.0))\n;; @ 1 h (c/half 1.0)";
    becomes(of_the_library, "half", "third");
    // Each line is read in its own module, which nobody asks here.
    let two = "(use one :as o)\n(use other)\n(Control h :default 0.0)\n(+ (control h) (g))\n;; @ 1 h (o/three 1.0)\n;; ---\n\
               (module other)\n(use two :as o)\n(defop g [] -> Float (o/four 1.0))\n;; ---\n(module one)\n\
               (defop »three [(x Float)] -> Float (* 3.0 x))\n;; ---\n(module two)\n\
               (defop four [(x Float)] -> Float (* 4.0 x))";
    refuses(two, "triple", Refusal::Read("three".into()));
}

/// FILE-30: `count` names a folder of pictures, and else a value.
#[test]
fn what_counts_the_pictures_of_a_folder_goes_along() {
    for read in [
        "(count »shots)",
        "(|> »shots (count))",
        "(|> »shots count (+ 1))",
        "(let [n (count »shots)] (+ n (count (map (fn [shots] (* shots 2)) [1 2]))))",
    ] {
        let text = format!("(Images »shots :folder \"shots/\" :watch true)\n{read}");
        becomes(&text, "shots", "views");
    }
    let bound = "(Images shots :folder \"shots/\" :watch true)\n(let [»own [1 2]] (+ (count »own) (count shots)))";
    becomes(bound, "own", "list");
    let there = "(use files2 :as f)\n(+ (count f/»shots) 1)\n;; ---\n(module files2)\n\
                 (Images »shots :folder \"shots/\" :watch true)";
    becomes(there, "shots", "views");
}

/// SWAP-39: what a `Moved` names it finds by its name.
#[test]
fn what_a_moved_names_is_refused() {
    let moved = "(Moved [main t] [main beat])\n(let [»beat (+ (prev beat 0) 1)] beat)";
    refuses(moved, "takt", Refusal::Read("beat".to_string()));
}

/// Where the checker finds something else although nothing has the new name, the program reads the old one.
#[test]
fn the_reason_says_what_is_in_the_way() {
    let pen = "(Pen pen)\n(defisland a :tick 60 :in [(»pen (Events _) :from pen)] :out [(n Int :init 0)] (send 1 -> n))\n(port a n)";
    let (text, places) = unmarked(pen);
    let there = everywhere(&text, places[0], "zqx");
    assert!(!matches!(there, Err(Refusal::Taken(_))), "{there:?}");
}

/// Names of forms and operators of the library.
const NAMES: [&str; 48] = [
    "age",
    "audio",
    "cond",
    "control",
    "delay",
    "derive",
    "duration",
    "emit",
    "ended?",
    "entered?",
    "every",
    "file",
    "fired?",
    "format",
    "frame",
    "hash",
    "hold-when",
    "layout",
    "list",
    "model",
    "new-id",
    "now",
    "ok?",
    "output",
    "passed?",
    "playhead",
    "port",
    "pulse-every",
    "random",
    "readback",
    "ready?",
    "rel",
    "repeat",
    "retain",
    "rgb",
    "send",
    "smooth",
    "stay",
    "stored",
    "text",
    "texture",
    "together",
    "try",
    "vec2",
    "wait",
    "wait-for",
    "when",
    "xfade",
];

/// LET-11, DEFOP-08, MOD-11, MOD-30: what the program names as the library names something of its own is drawn as that of the
/// program, also where a `use` brings it. A type is, too, beside one of the library that is called with a prefix (MOD-21).
#[test]
fn a_name_of_the_library_is_no_other_one_in_the_program() {
    let operators = [
        "(defop NAME [(x Int)] -> Int x)\n(NAME 3)",
        "(defop NAME [(x Int)] -> Int x)\n(defop f [(x Int)] -> Int (+ (NAME x) 1))\n(f 3)",
        "(definterface P [t] (NAME [(x t)] -> Int))\n(instance P Int (NAME [x] x))\n(+ (NAME 3) 1)",
        "(use m)\n(+ (NAME 3) 1)\n;; ---\n(module m)\n(defop NAME [(x Int)] -> Int x)",
        "(use m)\n(NAME 3)\n;; ---\n(module m)\n(defop NAME [(x Int)] -> Int x)",
        "(use m)\n(f 3)\n;; ---\n(module m)\n(use n)\n(defop f [(x Int)] -> Int (NAME x))\n;; ---\n\
         (module n)\n(defop NAME [(x Int)] -> Int x)",
        "(use m)\n(map [1 2] NAME)\n;; ---\n(module m)\n(defop NAME [(x Int)] -> Int x)",
        "(use m)\n(+ NAME.beat 1)\n;; ---\n(module m)\n(defrecord Uhr (beat Int))\n\
         (defop NAME [] -> Uhr (Uhr :beat 1))",
        "(defnative NAME [(x Int)] -> Int :crate \"a\" :symbol \"f\")\n(NAME 3)",
        "(use m)\n(NAME 3)\n;; ---\n(module m)\n(defnative NAME [(x Int)] -> Int :crate \"a\" :symbol \"f\")",
    ];
    let types = [
        "(defrecord NAME (n Int))\n(let [a (NAME :n 3)] a.n)",
        "(defenum E (NAME Int) (B))\n(match (NAME 3) ((NAME n) n) ((B) 0))",
        "(use m)\n(let [a (NAME :n 3)] a.n)\n;; ---\n(module m)\n(defrecord NAME (n Int))",
        "(use input :as in)\n(defrecord NAME (n Int))\n(let [a (NAME :n 3) b (in/TouchPoint :id 1)] (+ a.n b.id))",
    ];
    let are_alike = |programs: &[&str], names: &[&str], other: &str| {
        for program in programs {
            let drawn = skeleton(&program.replace("NAME", other));
            for name in names {
                let program = program.replace("NAME", name);
                assert_eq!(skeleton(&program), drawn, "{program}");
            }
        }
    };
    are_alike(&operators, &NAMES, "zqx");
    are_alike(&types, &["Model", "Save", "TouchPoint", "Video"], "Zqx");
}

/// SIGN-02: a sign that another module of the program has for a type of its own hides none of the library.
#[test]
fn a_sign_of_another_module_hides_none() {
    let root = "(use geo)\n(let [a (- 5)] (+ a 1 (- 5)))";
    let of = "[(a Meter) (b Meter)] -> Meter (Meter :wert 1.0)";
    let with = |name: &str| {
        let module = format!("(module geo)\n(defrecord Meter (wert Float))\n(defop {name} {of})");
        skeleton(&format!("{root}\n;; ---\n{module}"))
    };
    for sign in ["-", "+"] {
        assert_eq!(with(sign), with("f"), "{sign}");
    }
}

/// What the call of this name takes.
fn inputs(text: &str, of: &str) -> Vec<(Option<String>, Entry)> {
    let graph = of_text(text).unwrap();
    let node = graph.nodes.into_iter().find(|node| node.title == of);
    let inputs = node.unwrap().inputs.into_iter();
    inputs.map(|of| (of.name, of.of)).collect()
}

/// ENUM-05, MOD-11, MOD-21: a case of another module takes its values by their number, as one of the same module does, also
/// behind the prefix of that one.
#[test]
fn a_case_of_another_module_takes_what_it_takes() {
    let of = "(defenum E (Go Keyword (n Int)) (B))";
    for root in ["(let [a (Go :an 3)] a)", "(let [b 1] (Go :an b))"] {
        let own = inputs(&format!("{root}\n{of}"), "Go");
        assert_eq!(own.len(), 2);
        let module = format!("(module m)\n{of}");
        assert_eq!(
            inputs(&format!("(use m)\n{root}\n;; ---\n{module}"), "Go"),
            own
        );
        for used in ["(use m :as q)", "(use m :as q :only [Go])"] {
            let root = root.replace("Go", "q/Go");
            let text = format!("{used}\n{root}\n;; ---\n{module}");
            assert_eq!(inputs(&text, "q/Go"), own);
        }
    }
}

/// MOD-11: what a module defines itself hides a case of the same name that a `use` brings.
#[test]
fn an_own_case_comes_before_one_of_another_module() {
    let brings = "\n;; ---\n(module m)\n(defenum E (Go Keyword (n Int)) (B))";
    let own = ["(defenum F (Go (x Int) Int) (C))", "(defrecord Go (n Int))"];
    for of in own {
        for call in ["(Go b 2)", "(Go :n b)"] {
            let root = format!("{of}\n(let [b 1] {call})");
            let there = inputs(&format!("(use m)\n{root}{brings}"), "Go");
            assert_eq!(there, inputs(&root, "Go"), "{root}");
        }
    }
}

/// What each of many gestures makes of a text, or why it does not go.
fn what_gestures_do(text: &str, name: &str) -> Vec<String> {
    let graph = of_text(text).unwrap();
    let said = |of: Result<Change, Refusal>| of.map_or_else(|why| format!("{why:?}"), |of| of.text);
    let mut out = Vec::new();
    let ends = graph.nodes.iter().enumerate().flat_map(|(k, node)| {
        let inputs = 0..node.inputs.len() + usize::from(node.takes_more);
        std::iter::once(End::Output(k)).chain(inputs.map(move |input| End::Input(k, input)))
    });
    let ends: Vec<End> = ends.collect();
    for &from in &ends {
        out.push(said(graph.disconnect(text, from)));
        out.extend(ends.iter().map(|&to| said(graph.connect(text, from, to))));
    }
    for (k, of) in graph.nodes.iter().enumerate() {
        let node = || of.place.clone();
        let gestures = [
            Gesture::Delete {
                node: node(),
                through: None,
            },
            Gesture::Apart { node: node() },
            Gesture::Copy { node: node() },
            Gesture::Unname { node: node() },
            Gesture::Name {
                node: node(),
                name: "neu".to_string(),
            },
            Gesture::Add {
                at: node(),
                name: None,
                node: format!("({name} 1)"),
            },
            Gesture::Grow {
                from: node(),
                at: node(),
                node: format!("({name} _)"),
                hole: 0,
            },
        ];
        let at = of.range.start;
        out.extend(gestures.map(|gesture| said(change_at(text, at, &gesture))));
        if !graph.is_one_to_choose(k) {
            continue;
        }
        let copy = graph.copy(text, &[k]);
        let body = (0..graph.nodes.len()).find(|&k| graph.has_a_body(k));
        out.push(said(
            copy.and_then(|(clip, _)| graph.paste(text, body, &clip)),
        ));
        let group = graph.group(&Program::new(text), &[k]);
        out.push(said(group.map(|of| of.change)));
    }
    out
}

/// Holds what one can do in the graph with what the program names so against the same with another name, in each of these
/// bodies and frames, and says how many gestures that were.
fn is_as_with_another_name(name: &str, frames: &[&str], bodies: &[&str]) -> usize {
    is_as_with_another(name, "", frames, bodies)
}

/// The same, where the bodies call it by this prefix.
fn is_as_with_another(name: &str, prefix: &str, frames: &[&str], bodies: &[&str]) -> usize {
    // As long as the name, so that all stands at the same places, and with the same digit or sign at its end, on which it
    // depends what a new name looks like.
    let word = name.trim_end_matches(|c: char| !c.is_alphabetic());
    let begins = if word.starts_with(char::is_uppercase) {
        "Z"
    } else {
        "z"
    };
    let of_other = format!("{begins}{}", "q".repeat(word.len() - 1));
    let other = name.replace(word, &of_other);
    let mut held = 0;
    for frame in frames {
        // What the body needs of the library keeps its name.
        for body in bodies.iter().filter(|of| !of.contains(name)) {
            let body = body.replace("NAME", &format!("{prefix}NAME"));
            let text = frame.replace("BODY", &body);
            let called = |name: &str| format!("{prefix}{name}");
            let as_other = what_gestures_do(&text.replace("NAME", &other), &called(&other));
            let back = |of: String| {
                let of = of.replace(&of_other, word);
                of.replace(&of_other.to_lowercase(), &word.to_lowercase())
            };
            let as_other: Vec<_> = as_other.into_iter().map(back).collect();
            let text = text.replace("NAME", name);
            let as_it_is = what_gestures_do(&text, &called(name));
            for (is, should) in as_it_is.iter().zip(&as_other) {
                assert_eq!(is, should, "of\n{text}");
            }
            assert_eq!(as_it_is.len(), as_other.len(), "{text}");
            held += as_it_is.len();
        }
    }
    held
}

const CALLS: [&str; 6] = [
    "(NAME (+ 1 2))",
    "(let [a (* 2 3)] (NAME (+ a 2)))",
    "(let [a (+ 1 2) b (NAME (+ a 1))] (+ b a))",
    "(let [a (NAME 3)] (+ a (NAME a)))",
    "(|> (+ 1 2) (NAME) (+ 1))",
    "(cond ((> 1 2) 1) ((> (NAME 3) 2) 5) :else 3)",
];

/// MOD-11: nor is it for what one does in the graph, such as drawing a wire, giving a name, setting apart and copying.
#[test]
fn what_one_does_with_it_is_the_same() {
    let brought = "(use m)\nBODY\n;; ---\n(module m)\n(defop NAME [(x Int)] -> Int x)";
    let others = [
        "BODY\n(defop NAME [(x Int)] -> Int x)",
        "(use m)\nBODY\n;; ---\n(module m)\n(defnative NAME [(x Int)] -> Int :crate \"a\" :symbol \"b\")",
    ];
    for (k, name) in NAMES.iter().enumerate() {
        assert!(is_as_with_another_name(name, &[brought], &CALLS) > 300);
        is_as_with_another_name(name, &others, &[CALLS[k % 5], CALLS[5]]);
    }
}

/// MOD-21, MOD-22: with the prefix of its module a word of the library means the same, also for a gesture.
#[test]
fn what_one_does_with_a_prefix_is_the_same() {
    let of_media = [
        "audio", "duration", "ended?", "model", "passed?", "playhead", "texture", "track",
    ];
    let of_core = [
        "abs",
        "changed?",
        "debounce",
        "delay",
        "format",
        "length",
        "pulse-every",
        "smooth",
    ];
    let modules = [
        ("media", "(P/Sound lied \"a.wav\")", &of_media[..]),
        (
            "text",
            "(P/Font lied \"a.ttf\")",
            &["draw-text", "extent", "layout", "text"],
        ),
        ("files", "(P/File lied \"a.txt\")", &["file"]),
        ("core", "(Knob lied)", &of_core),
    ];
    let bodies = [
        "(P/NAME lied)",
        "(let [a (P/NAME lied)] (+ a 1))",
        "(let [a (* 2 3)] (P/NAME (+ a 2) lied))",
        "(|> (+ 1 2) (P/NAME) (+ 1))",
        "(P/NAME \"a\" :font lied :size (+ 1 2))",
        "(cond ((> 1 2) 1) ((> (P/NAME 3) 2) 5) :else 3)",
        "(let [a (pool Hit :capacity 4) b (P/NAME a)] (count b))",
    ];
    for (module, declares, names) in modules {
        for name in names {
            // The bare word cannot be a new name as well.
            let word = name.trim_end_matches(|c: char| !c.is_alphabetic());
            let bare = |of: String| {
                let of = of.replace("q/", "").replace(&format!("{word}-2"), word);
                of.replace(&format!("{word}-1"), word)
            };
            let mut held = 0;
            for body in bodies {
                let body = match module {
                    "core" => body.replace("Hit", "P/Hit"),
                    _ => body.to_string(),
                };
                let text =
                    format!("(use {module} :as q)\n{declares}\n{body}").replace("NAME", name);
                let with = what_gestures_do(&text.replace("P/", "q/"), &format!("q/{name}"));
                let without = what_gestures_do(&text.replace("P/", ""), name);
                // What stands there stays, with its prefix.
                let used = format!("(use {module} :as q)");
                let calls = |of: &[String], call: &str| -> Vec<usize> {
                    let new = ["1", "2", "-1", "-2"].map(|end| format!("{word}{end}"));
                    let of = of.iter().map(|of| {
                        let of = of.replace(&used, "");
                        let of = new.iter().fold(of, |of, new| of.replace(new, ""));
                        of.matches(call).count()
                    });
                    of.collect()
                };
                let should = calls(&without, name);
                assert_eq!(
                    calls(&with, &format!("q/{name}")),
                    should,
                    "of {name} in {body}"
                );
                let with: Vec<_> = with.into_iter().map(bare).collect();
                let without: Vec<_> = without.into_iter().map(bare).collect();
                for (is, should) in with.iter().zip(&without) {
                    assert_eq!(is, should, "of {name} in {body}");
                }
                assert_eq!(with.len(), without.len(), "of {name} in {body}");
                held += with.len();
            }
            assert!(held > 300, "{name}: {held}");
        }
    }
}

/// MOD-11, MOD-21: behind the prefix of a module of the program a word means what stands there, also where the library has one
/// of that name, and where the module is called as one of the library.
#[test]
fn what_one_does_with_the_prefix_of_ones_own_module_is_the_same() {
    let frames = [
        "(use media :as q)\nBODY\n;; ---\n(module media)\n(defop NAME [(x Int)] -> Int x)",
        "(use m :as q)\nBODY\n;; ---\n(module m)\n(defop NAME [(x Int)] -> Int x)",
    ];
    for name in ["audio", "track", "playhead", "smooth", "abs", "delay"] {
        assert!(is_as_with_another(name, "q/", &frames, &CALLS) > 600);
    }
}

/// MOD-24: no `let`, parameter or `defop` binds a word with a prefix. Where one does, it is what one works on, and no word of
/// the library.
#[test]
fn a_word_with_a_prefix_that_the_program_binds_is_its_own() {
    for (word, other, text) in [
        (
            "pi",
            "zz",
            "(use core :as q)\n(let [q/pi 2 b (+ q/pi 1)] (* b q/pi))",
        ),
        (
            "abs",
            "zzz",
            "(use core :as q)\n(defop q/abs [(x Int)] -> Int (+ x 1))\n(let [a (q/abs (+ 1 2))] (* a 2))",
        ),
        (
            "pi",
            "zz",
            "(use core :as q)\n(let [f (fn [q/pi] (+ q/pi 1))] (f 3))",
        ),
        // Behind the `audio` of the library stands the name of a source and no expression.
        (
            "audio",
            "zzzzz",
            "(use media :as q)\n(defop q/audio [(x Int)] -> Int x)\n(let [a (q/audio (+ 1 2))] (* a 2))",
        ),
    ] {
        // No module has the other one. What the checker takes for the type of such a word is not asked here.
        let with_the_other = |of: String| of.replace(word, other).replace("Float", "Int");
        let call = format!("q/{word}");
        let is: Vec<_> = what_gestures_do(text, &call)
            .into_iter()
            .map(with_the_other)
            .collect();
        let should = what_gestures_do(&text.replace(word, other), &format!("q/{other}"));
        let should: Vec<_> = should.into_iter().map(with_the_other).collect();
        for (is, should) in is.iter().zip(&should) {
            // A second name beside it is no name either.
            if !should.contains(&format!("q/{other}2")) {
                assert_eq!(is, should, "of {text}");
            }
        }
        assert_eq!(is.len(), should.len(), "of {text}");
    }
}

/// LET-11: the same holds of a name that a `let` binds.
#[test]
fn what_one_does_with_a_bound_name_is_the_same() {
    let frames = ["(let [NAME (fn [x] (+ x 1))] BODY)"];
    for name in NAMES {
        assert!(is_as_with_another_name(name, &frames, &CALLS) > 300);
    }
}

/// MOD-30: and of a record and a case that have the name of an effect.
#[test]
fn what_one_does_with_a_record_is_the_same() {
    let frames = [
        "BODY\n(defrecord NAME (x Int))",
        "(use m)\nBODY\n;; ---\n(module m)\n(defrecord NAME (x Int))",
    ];
    let bodies = [
        "(let [a (NAME :x 3)] a.x)",
        "(let [a (+ 1 2) b (NAME :x a) c (with b :x 2)] (+ c.x a))",
    ];
    assert!(is_as_with_another_name("Save", &frames, &bodies) > 300);
    let frames = [
        "BODY\n(defenum E (NAME Int) (B))",
        "(use m)\nBODY\n;; ---\n(module m)\n(defenum E (NAME Int) (B))",
    ];
    let bodies = [
        "(let [a (NAME 3)] (match a ((NAME x) x) (_ 1)))",
        "(let [a (+ 1 2) b (NAME a)] (if (= b (NAME 3)) a 1))",
    ];
    assert!(is_as_with_another_name("Save", &frames, &bodies) > 300);
}

/// Over the programs of the specification, with another name for one of theirs: each place that meant it has it, every other
/// word stays, the graph is the same but for the name, and from there it goes back. In every third program the name is one
/// that stands there most often, in every seventh any other.
#[test]
fn every_program_stays_what_it_is() {
    let texts = programs();
    assert!(texts.len() > 1000);
    let (mut renamed, mut asked) = (0, 0);
    for (k, text) in &texts {
        let Some(links) = fugator::links::links(text) else {
            continue;
        };
        let given: BTreeSet<usize> = links.iter().map(|of| of.to.start).collect();
        let count = |at: usize| links.iter().filter(|of| of.to.start == at).count();
        let most = given.iter().copied().max_by_key(|&at| count(at));
        let one = given.iter().copied().nth(k % given.len().max(1));
        for at in most
            .filter(|_| k % 3 == 0)
            .into_iter()
            .chain(one.filter(|_| k % 7 == 0))
        {
            let of = links.iter().find(|of| of.at.start == at).expect("a name");
            let was = &text[of.at.clone()];
            let to = if was.starts_with(char::is_uppercase) {
                "Zqx"
            } else {
                "zqx"
            };
            asked += 1;
            let Ok(Renamed { splices, .. }) = everywhere(text, at, to) else {
                continue;
            };
            renamed += 1;
            assert!(
                splices.iter().all(|of| &text[of.range.clone()] == was),
                "{text}"
            );
            assert!(splices.iter().any(|of| of.range.start == at), "{text}");
            let new = written(text, &splices);
            if let (Ok(before), Ok(after)) = (of_text(text), of_text(&new)) {
                assert_eq!(skeleton_of(before), skeleton_of(after), "{text}\n{new}");
            }
            // The definition stands behind the places before it. One gives nothing the name of a form.
            let before = splices.iter().filter(|of| of.range.start < at).count();
            let there = at + before * to.len() - before * was.len();
            match everywhere(&new, there, was) {
                Ok(back) => assert_eq!(&written(&new, &back.splices), text),
                Err(why) => assert_eq!(why, Refusal::Name(was.to_string()), "{new}"),
            }
        }
    }
    // Most of them can have another name.
    assert!(renamed * 4 > asked * 3, "{renamed} of {asked}");
}
