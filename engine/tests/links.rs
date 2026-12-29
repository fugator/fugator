//! Which word of a program means which name in it. What a program gives nobody says here: a test says only that a word leads
//! to the place where the text gives its name.

use fugator::links::{Link, link_at, links};

/// Each word behind a `»` of this text leads to the name behind the `«`. What stands behind a `·` leads nowhere.
fn leads(marked: &str) {
    let (mut text, mut asked, mut given, mut free) = (String::new(), vec![], vec![], vec![]);
    for c in marked.chars() {
        match c {
            '»' => asked.push(text.len()),
            '«' => given.push(text.len()),
            '·' => free.push(text.len()),
            _ => text.push(c),
        }
    }
    let links = links(&text).expect("a text that can be read");
    has_one_name_for_each(&text, &links);
    let to = |at: usize| link_at(&links, at).map(|of| of.to.start);
    let &[given] = &given[..] else {
        panic!("one name is given: {marked}");
    };
    assert!(asked.len() + free.len() > 0, "nothing is asked: {marked}");
    let line = |at: usize| text[..at].matches('\n').count() + 1;
    for at in asked {
        assert_eq!(to(at), Some(given), "line {}: {marked}", line(at));
    }
    for at in free {
        assert_ne!(to(at), Some(given), "line {}: {marked}", line(at));
    }
    assert_eq!(to(given), Some(given), "it means itself: {marked}");
}

/// A name and the place that gives it say the same, and that place leads on to itself or to another that says the same.
fn has_one_name_for_each(text: &str, links: &[Link]) {
    for of in links {
        assert_eq!(text[of.at.clone()], text[of.to.clone()], "{of:?}\n{text}");
        assert!(of.word.start <= of.at.start && of.at.end <= of.word.end);
        let then = link_at(links, of.to.start).expect("the name leads somewhere");
        assert_eq!(then.at, of.to, "{of:?}\n{text}");
    }
    let is_in_order = |of: &[Link]| of[0].at.end <= of[1].at.start;
    assert!(links.windows(2).all(is_in_order), "{text}");
}

/// LET-04, LET-06, FN-01, MATCH-02, EACH-04: the name that a form binds around the word, the nearest one of several.
#[test]
fn a_word_leads_to_what_binds_it() {
    leads("(let [a 1 «b (+ a 1)] (* »b »b.x a))");
    leads("(let [«a 1 b »a] (let [a 2] (+ ·a b)))");
    leads("(let [a 1 b a] (let [«a 2] (+ »a b)))");
    leads("(map [1 2] (fn [«x] (+ »x 1)))");
    leads("(let [x 1] (map [1 2] (fn [«x] (+ »x 1))) ·x)");
    leads("(for-each [«p ps :index i] (circle »p.x i))");
    leads("(match (first xs) ((Some «x) »x) (None 0))");
    leads("(let [[a «b] (pair 1 2)] (+ a »b))");
    leads("(defop f [(a Float) («b Float)] -> Float (+ a »b))\n(f 1.0 2.0)");
}

/// DEFOP-07, REC-01, ENUM-01: a definition of the module, over and under it.
#[test]
fn a_word_leads_to_its_definition() {
    leads("(let [a (»f 1.0)] (|> a »f (»f)))\n(defop «f [(x Float)] -> Float x)");
    leads("(defop «f [(x Float)] -> Float x)\n(let [f 1] ·f)\n\"f\" ; f");
    leads("(defrecord «Ball (x Float))\n(defop f [(b »Ball)] -> »Ball b)\n(f (»Ball :x 1.0))");
    leads("(defenum Mode (Day) («Night Int))\n(match m (Day 0) ((»Night k) k))\n(»Night 1)");
    leads(
        "(definterface Form [t] («area [(a t)] -> Float))\n(instance Form Ball (»area [b] b.x))\n(»area b)",
    );
    leads("(defnative «f [(x Float)] -> Float :crate \"a\" :symbol \"f\")\n(»f 1.0)");
}

/// DEFOP-23, REC-02: a keyword names a parameter or a field.
#[test]
fn a_keyword_leads_to_its_parameter_or_field() {
    leads(
        "(defop f [(x Float) :by («by Float)] -> Float (* x »by))\n(f 1.0 »:by 2.0)\n(|> 1.0 (f »:by 1.0))",
    );
    leads("(defrecord Ball («x Float) (y Float))\n(Ball :y 1.0 »:x 1.0)\n(other ·:x 1.0)");
    // What has no name can be a keyword, too.
    leads("(defop f [(k Keyword) :by («by Float)] -> Float by)\n(f ·:by »:by 2.0)");
}

/// MOD-14, PORT-13, PORT-36: what a form reads, sends to or writes a font by.
#[test]
fn a_word_leads_to_a_declaration() {
    leads("(Control «hell :default 0.5)\n(let [hell 1] (+ ·hell (control »hell)))");
    leads("(Trigger «los)\n(when (fired? »los) (let [los 1] ·los))");
    leads("(Stored «n :type Int :else 0)\n(Save »n 1)\n(stored »n)");
    leads("(Font «gross :file \"a.ttf\")\n(text \"a\" :font »gross)");
    leads("(Timeline «piece (Track moon (Key 0:00 1.0)))\n(track »piece.moon)\n(playhead »piece)");
    leads("(Timeline piece (Track «moon (Key 0:00 1.0)))\n(track piece.»moon)");
}

/// PORT-01, PORT-47, CUE-18: what a device takes and gives.
#[test]
fn a_word_leads_to_an_entry() {
    leads("(OscIn pen :port 9000 :out [(«down Bool) (x Float)])\n(port pen »down)");
    leads("(DmxOut «lamps :in [(front Float :at 1)])\n(output »lamps.front 1.0)");
    leads("(DmxOut lamps :in [(«front Float :at 1)])\n(output lamps.»front 1.0)");
    leads("(defisland w :in [(«n Int)] (f »n))\n(Cues M (Cue 1 :do [(Send w »n 1)]))");
    leads("(defisland «w :in [(n Int)] (f n))\n(Cues M (Cue 1 :do [(Send »w n 1)]))");
}

/// PORT-01, PORT-13, PORT-36: an island, its outputs, and who reads them.
#[test]
fn a_word_leads_to_an_island_and_its_outputs() {
    let island =
        "(defisland show-it :in [(k Int :from other)] :out [(n Int :init 0)] (send k -> n))";
    leads(&island.replace("show-it", "«a").add_line("(port »a n)"));
    leads(
        &island
            .replace("(n Int", "(«n Int")
            .replace("-> n", "-> »n")
            .add_line("(port show-it »n)"),
    );
    leads(
        &island
            .replace("(n Int", "(«n Int")
            .add_line("(defisland b :in [(»n Int :from show-it)] (f n))"),
    );
    leads(
        &island
            .replace("(n Int", "(«n Int")
            .add_line("(Control n :default 1)\n(control ·n)"),
    );
    leads("(Control «hell :default 1)\n(defisland b :in [(»hell Float :from show)] (f hell))");
}

trait Lines {
    fn add_line(self, line: &str) -> String;
}

impl Lines for String {
    fn add_line(self, line: &str) -> String {
        format!("{self}\n{line}")
    }
}

/// MOD-01 to MOD-14, MOD-20 to MOD-29: a name of another module, by itself and behind a prefix.
#[test]
fn a_word_leads_to_another_module() {
    let of = |main: &str, light: &str| {
        leads(&format!(
            "(module main)\n{main}\n;; ---\n(module light)\n{light}"
        ))
    };
    of(
        "(use light)\n(»glow 1.0)",
        "(defop «glow [(x Float)] -> Float x)\n(»glow 2.0)",
    );
    of(
        "(use light :as l)\n(l/»glow 1.0)\n(»l/glow 1.0)\n(·glow 1.0)",
        "(defop «glow [(x Float)] -> Float x)",
    );
    of(
        "(use light :only [»glow])\n(»glow 1.0)",
        "(defop «glow [(x Float)] -> Float x)",
    );
    of(
        "(use light :as l)\n(control l/»bright)",
        "(Control «bright :default 1.0)",
    );
    of(
        "(use light)\n(control »bright)",
        "(Control «bright :default 1.0)",
    );
    of(
        "(use light)\n(defop glow [] -> Float 1.0)\n(·glow)",
        "(defop «glow [(x Float)] -> Float x)\n(»glow 1.0)",
    );
    of(
        "(use light :as l)\n(l/Ball :x 1.0)\n(l/Ball »:x 1.0)",
        "(defrecord Ball («x Float))",
    );
    let main = "(module main)\n(use light)\n(·glow 1.0)\n;; ---\n";
    let light = "(module light :private [»glow])\n(defop «glow [(x Float)] -> Float x)";
    leads(&format!("{main}{light}"));
    leads("(module main)\n(use »light.far :as far)\n1\n;; ---\n(module «light.far)");
}

/// SIGN-02, LET-04: where nobody can say it, a word leads nowhere.
#[test]
fn no_word_leads_somewhere_in_doubt() {
    let text = "(defrecord V (x Float))\n(defop + [(a V) (b V)] -> V a)\n(+ 1 2)";
    let found = links(text).unwrap();
    has_one_name_for_each(text, &found);
    assert_eq!(link_at(&found, text.rfind('+').unwrap()), None);
    assert_eq!(links("(let [a 1] a"), None);
    assert_eq!(link_at(&links("(let [a 1] (max a 2))").unwrap(), 12), None);
}
