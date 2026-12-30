//! A name gets another one everywhere that it is meant. What a program gives nobody says here: a test says only that each
//! place has the new name that meant the old one, and no other, and that nothing else of the program is another one.

use std::collections::BTreeSet;
use std::path::Path;

use fugator::edit::{Beside, Refusal, Renamed, Splice, everywhere, places};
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
    becomes_beside(marked, was, to, &[]);
}

/// The same, and this is another one by it as well.
fn becomes_beside(marked: &str, was: &str, to: &str, beside: &[Beside]) {
    let (text, asked) = unmarked(marked);
    let new = marked.replace(&format!("»{was}"), to);
    assert!(!new.contains('»') && !asked.is_empty(), "{marked}");
    // Nobody asks from the line of a script, which is a comment.
    let is_code = |at: &&usize| {
        let line = text[..**at].rsplit('\n').next();
        !line.unwrap_or_default().starts_with(";;")
    };
    for &at in asked.iter().filter(is_code) {
        assert_eq!(
            places(&text, at).map(|of| of.len()),
            Some(asked.len()),
            "{marked}"
        );
        let there = everywhere(&text, at, to).unwrap_or_else(|why| panic!("{why}: {text}"));
        assert_eq!(written(&text, &there.splices), new);
        assert_eq!(there.beside, beside, "{marked}");
        let back = everywhere(&new, there.splices[0].range.start, was).expect("the way back");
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

/// The programs in the notes below a folder, one text each.
fn programs(folder: &Path, found: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|of| of.unwrap().path())
        .collect();
    entries.sort();
    for of in entries {
        if of.is_dir() {
            programs(&of, found);
        } else if of.extension().is_some_and(|of| of == "md") {
            let text = std::fs::read_to_string(&of).unwrap();
            let blocks = text.split("```fuga").skip(1);
            let blocks = blocks.filter_map(|of| of.split_once('\n')?.1.split_once("\n```"));
            found.extend(blocks.map(|(block, _)| block.to_string()));
        }
    }
}

/// Whether the graph draws a call of this name in its own way, as that of a form or of the library, also where the program
/// gives the name to something else (#1196).
fn is_drawn_as_its_own(name: &str) -> bool {
    let other = if name.starts_with(char::is_uppercase) {
        "Zqx"
    } else {
        "zqx"
    };
    skeleton(&format!("({name} 1)")) != skeleton(&format!("({other} 1)"))
}

/// Over the programs of the specification, with another name for one of theirs: each place that meant it has it, every other
/// word stays, the graph is the same but for the name, and from there it goes back. In every third program the name is one
/// that stands there most often, in every seventh any other.
#[test]
fn every_program_stays_what_it_is() {
    let mut texts = Vec::new();
    programs(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/spec"),
        &mut texts,
    );
    assert!(texts.len() > 1000);
    let (mut renamed, mut asked) = (0, 0);
    for (k, text) in texts.iter().enumerate() {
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
            if let (Ok(before), Ok(after)) = (of_text(text), of_text(&new))
                && !is_drawn_as_its_own(was)
            {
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
