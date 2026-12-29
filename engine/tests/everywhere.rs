//! A name gets another one everywhere that it is meant. What a program gives nobody says here: a test says only that each
//! place has the new name that meant the old one, and no other, and that nothing else of the program is another one.

use fugator::edit::{Refusal, Splice, everywhere, places};
use fugator::graph::{Graph, of_text};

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
    let (text, asked) = unmarked(marked);
    let new = marked.replace(&format!("»{was}"), to);
    assert!(!new.contains('»') && !asked.is_empty(), "{marked}");
    for &at in &asked {
        assert_eq!(places(&text, at).map(|of| of.len()), Some(asked.len()));
        let splices = everywhere(&text, at, to).unwrap_or_else(|why| panic!("{why}: {text}"));
        assert_eq!(written(&text, &splices), new);
        let back = everywhere(&new, splices[0].range.start, was);
        assert_eq!(written(&new, &back.expect("the way back")), text);
    }
    assert_eq!(skeleton(&text), skeleton(&new));
}

/// The graph of a text without its words.
fn skeleton(text: &str) -> impl PartialEq + std::fmt::Debug {
    let Graph { nodes, wires } = of_text(text).expect("it can be read");
    let nodes = nodes.into_iter().map(|of| {
        let inputs: Vec<_> = of.inputs.iter().map(|of| of.of).collect();
        let names = (of.names.len(), of.lines.len());
        (
            of.kind, of.parent, of.inner, names, inputs, of.effect, of.place,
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
