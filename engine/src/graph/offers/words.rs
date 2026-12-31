//! The words with which one that somebody types can go on: those that stand in the text already, those that the program
//! defines, and those of the library; behind a `:` the keywords that the form around it knows.
//!
//! While somebody types a text nobody can read it, so all this goes by its [pieces](crate::lexed). A bracket at the very
//! left of a line begins a form of its own there.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::{Input, Item, Offer, own, trial};
use crate::device::Kind;
use crate::lexed::{Sort, is_a_name};
use crate::module;
use crate::project::Project;
use crate::scope;

/// The keywords of forms, as far as neither the list of nodes nor a list of the checker or of the devices says them.
const KEYWORDS: [(&str, &str); 40] = [
    ("module", ":private"),
    ("use", ":as :only"),
    ("defop", ":where :pure :gpu"),
    (
        "defnative",
        ":crate :symbol :wasm :export :pure :deterministic :total :small :domain :state :snapshot",
    ),
    ("defrecord", ":version"),
    ("Output", ":display :fallback"),
    ("Go", ":cue"),
    ("block", ":of"),
    ("format-time", ":lang"),
    ("Cues", ":update-fade"),
    ("Cue", ":recall :set :fade :do :then"),
    ("Key", ":ease"),
    ("Clip", ":until :from :fade-in :fade-out"),
    ("control", ":init :read :offset"),
    ("port", ":init :read :offset"),
    ("texture", ":on :else"),
    ("audio", ":on"),
    ("output", ":fit"),
    ("playhead", ":run :to :leave"),
    ("cond", ":else"),
    ("try", ":else :hold"),
    ("xfade", ":time :inactive"),
    ("prev", ":reset :resize"),
    ("states", ":events"),
    ("to", ":on :when :after"),
    ("back-to", ":on :when :after"),
    ("wait", ":step"),
    ("wait-for", ":timeout :step"),
    ("stay", ":for :until :timeout :step"),
    ("repeat", ":times"),
    ("delay", ":max"),
    ("readback", ":delay :latest :scale"),
    ("at", ":edge"),
    ("fit-anim", ":tolerance"),
    ("camera", ":near :far"),
    ("layout", ":font :size :width :align :anchor :line :digits"),
    (
        "text",
        ":font :size :width :align :anchor :line :digits :at :color :pose :opacity :into :blend :camera",
    ),
    (
        "draw-text",
        ":text :size :at :color :pose :into :blend :camera :order :depth",
    ),
    (
        "draw",
        ":vertex :fragment :instances :size :into :blend :camera :order :depth",
    ),
    (
        "draw-strokes",
        ":curve :width :color :fragment :id :grow :offset :pose :size :into :blend :camera :order :depth",
    ),
];

/// Names that no module of the library has: parts of a declaration, types, and what is written as a value.
const NAMES: &str =
    "Track Marker Loop Preset Bind Send Panic key midi-cc PenEvent StrokePoint true false";

/// The heads of forms of which the words behind them name no thing of this module.
const OF_MODULES: [&str; 2] = ["module", "use"];

/// What a program knows of words, beside the text that somebody types.
#[derive(Clone, Debug, Default)]
pub struct Words {
    /// The nodes that the program defines, and then those of the library.
    nodes: Vec<Offer>,
    /// How many of them the program defines.
    own: usize,
    /// The names of what other files define, as this one writes them.
    names: Vec<String>,
}

/// A word that one can write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub word: String,
    /// The node of this name.
    pub node: Option<Offer>,
    /// What stands behind this keyword.
    pub input: Option<Input>,
}

/// The pieces of a text, as [`pieces`](crate::lexed::pieces) gives them.
type Pieces = [(Range<usize>, Sort)];

impl Words {
    /// What one can write in the file of this number of a program.
    pub fn of(project: &Project, file: usize) -> Words {
        let at = project.places().nth(file).map_or(0, |of| of.start);
        let own = own::all(project.written(), at);
        let is_new = |of: &&Item| own.iter().all(|own| own.name != of.name);
        let library = trial::library().iter().filter(is_new);
        let nodes = own.iter().chain(library).map(|of| of.offer(None));
        Words {
            nodes: nodes.collect(),
            own: own.len(),
            names: own::names(project.written(), at),
        }
    }

    /// The bytes of the word that ends at this place of a text, and all that begin like it: that word itself first, if it is
    /// known, and last those that differ by a capital. A place without a word before it has all that can stand there. None
    /// where no word can stand, as in a comment, or where one goes on behind the place.
    pub fn at(&self, text: &str, pieces: &Pieces, at: usize) -> Option<(Range<usize>, Vec<Word>)> {
        let behind = pieces.partition_point(|(of, _)| of.start < at);
        let last = behind.checked_sub(1).map(|k| &pieces[k]);
        let touches = last.filter(|(of, _)| of.end >= at);
        let typed = match touches {
            Some((of, _)) if of.end > at => return None,
            Some((of, sort)) if is_a_name(*sort) || *sort == Sort::Keyword => of.clone(),
            Some((of, _)) if !matches!(&text[of.clone()], "(" | "[" | "{") => return None,
            _ => at..at,
        };
        let is_beside = |of: &(Range<usize>, Sort)| of.0.start == at && of.1 != Sort::Bracket;
        if typed.is_empty() && pieces.get(behind).is_some_and(is_beside) {
            return None;
        }
        let place = Place {
            text,
            pieces,
            own: behind - usize::from(!typed.is_empty()),
            word: &text[typed.clone()],
        };
        let mut words = match place.word.starts_with(':') {
            true => self.keywords(&place),
            false => self.names(&place),
        };
        words.sort_by_key(|of| place.rank(&of.word));
        Some((typed, words))
    }

    /// The bytes of the word around this place of a text, and what there is to say about it as it stands there; none where the
    /// list of nodes says nothing of it.
    pub fn of_the_one(
        &self,
        text: &str,
        pieces: &Pieces,
        at: usize,
    ) -> Option<(Range<usize>, Word)> {
        let is_there = |(of, _): &&(Range<usize>, Sort)| of.start <= at && at <= of.end;
        let mut there = pieces.iter().filter(is_there);
        let (place, _) = there.find(|(_, sort)| is_a_name(*sort) || *sort == Sort::Keyword)?;
        let (_, words) = self.at(text, pieces, place.end)?;
        // What the library has behind the prefix of one of its modules is what it has by the name alone.
        let word = &text[place.clone()];
        let name = word.rsplit_once('/').map_or(word, |of| of.1);
        let is_it = |of: &&Offer| of.name == name;
        let is_said = |of: &Word| of.word == word && (of.node.is_some() || of.input.is_some());
        let word = words.into_iter().find(is_said).or_else(|| {
            Some(Word {
                word: word.to_string(),
                node: Some(self.nodes[self.own..].iter().find(is_it)?.clone()),
                input: None,
            })
        });
        Some((place.clone(), word?))
    }

    /// The names that go on like the one there: those that stand in the same form first, then those that the other ones
    /// define, then the nodes, and at last all else that has a name.
    fn names(&self, place: &Place<'_>) -> Vec<Word> {
        let mut nodes = BTreeMap::new();
        for of in &self.nodes {
            nodes.entry(of.name.as_str()).or_insert(of);
        }
        let near: BTreeSet<&str> = place.near();
        let defined = place.defined();
        let listed = self.nodes.iter().map(|of| of.name.as_str());
        // What reads a declaration has two words, and its name is one that the program defines.
        let listed = listed.filter(|of| !of.contains(' '));
        let elsewhere = self.names.iter().map(String::as_str);
        let all = near.into_iter().chain(defined);
        let all = all.chain(elsewhere).chain(listed);
        let all = all
            .chain(module::names())
            .chain(KEYWORDS.iter().map(|of| of.0))
            .chain(NAMES.split(' '));
        let mut seen = BTreeSet::new();
        let new = all.filter(|of| place.rank(of).is_some() && seen.insert(*of));
        new.map(|name| Word {
            word: name.to_string(),
            node: nodes.get(name).map(|&of| of.clone()),
            input: None,
        })
        .collect()
    }

    /// The keywords that go on like the one there, of those that the form around it knows and has not yet.
    fn keywords(&self, place: &Place<'_>) -> Vec<Word> {
        let known = match place.around() {
            Around::Nothing => Vec::new(),
            Around::Says(words) => words.iter().map(|word| (*word, None)).collect(),
            Around::Call(head) => self.of_a_call(head),
        };
        let mut seen = place.had();
        let known = known.into_iter();
        let new = known.filter(|(word, _)| place.rank(word).is_some() && seen.insert(word));
        new.map(|(word, input)| Word {
            word: word.to_string(),
            node: None,
            input: input.cloned(),
        })
        .collect()
    }

    /// The keywords of a call or a declaration with this head, each with its input where the list of nodes says one.
    fn of_a_call(&self, head: &str) -> Vec<(&str, Option<&Input>)> {
        let node = self.nodes.iter().position(|of| of.name == head);
        let inputs = node.into_iter().flat_map(|k| &self.nodes[k].inputs);
        let named = inputs.filter_map(|of| Some((of.word.as_deref()?, Some(of))));
        let mut found: Vec<(&str, Option<&Input>)> = named.collect();
        if node.is_some_and(|k| k < self.own) {
            return found;
        }
        // Behind the prefix of a module stands the name that the library has.
        let name = head.rsplit('/').next().unwrap_or(head);
        let table = KEYWORDS.iter().filter(|of| of.0 == name);
        let table = table.flat_map(|of| of.1.split(' '));
        let options = Kind::of(name).map_or(&[][..], |of| of.options);
        let more = scope::keywords(name).into_iter().chain(table);
        found.extend(more.chain(options.iter().copied()).map(|word| (word, None)));
        found
    }
}

/// What stands around a keyword.
enum Around<'t> {
    /// A form with this head.
    Call(&'t str),
    /// A piece of a declaration that knows these.
    Says(&'static [&'static str]),
    /// No form that knows any, or a keyword before it to which a value belongs.
    Nothing,
}

/// The place of a word in a text.
struct Place<'t> {
    text: &'t str,
    pieces: &'t Pieces,
    /// The number of its piece, or of the one that would come behind it.
    own: usize,
    /// It itself, as far as it is typed.
    word: &'t str,
}

impl<'t> Place<'t> {
    fn of(&self, piece: usize) -> &'t str {
        &self.text[self.pieces[piece].0.clone()]
    }

    /// How well a word goes on like the one that is typed; none where it does not.
    fn rank(&self, word: &str) -> Option<u8> {
        let begins = word.get(..self.word.len());
        match begins {
            Some(of) if of == self.word => Some(u8::from(word != self.word)),
            _ => {
                let small = word.to_lowercase();
                small.starts_with(&self.word.to_lowercase()).then_some(2)
            }
        }
    }

    /// Whether a form of its own begins with this piece: a bracket at the very left of a line.
    fn begins(&self, piece: usize) -> bool {
        let at = self.pieces[piece].0.start;
        self.of(piece) == "(" && (at == 0 || self.text[..at].ends_with('\n'))
    }

    /// The pieces of the form in which the word stands.
    fn here(&self) -> Range<usize> {
        let first = (0..self.own).rev().find(|&k| self.begins(k)).unwrap_or(0);
        let mut behind = self.own + 1..self.pieces.len();
        first
            ..behind
                .find(|&k| self.begins(k))
                .unwrap_or(self.pieces.len())
    }

    /// The names that stand in the form of the word, beside it.
    fn near(&self) -> BTreeSet<&'t str> {
        let is_it = |k: &usize| *k == self.own && !self.word.is_empty();
        let others = self
            .here()
            .filter(|k| !is_it(k) && is_a_name(self.pieces[*k].1));
        others.map(|k| self.of(k)).collect()
    }

    /// The names that the other forms define: the first one behind the head of each, and the cases of an enumeration.
    fn defined(&self) -> BTreeSet<&'t str> {
        let here = self.here();
        let mut found = BTreeSet::new();
        let others = (0..here.start).chain(here.end..self.pieces.len());
        let others: Vec<usize> = others
            .filter(|&k| self.pieces[k].1 != Sort::Comment)
            .collect();
        let forms = others.chunk_by(|_, &k| !self.begins(k));
        let is_one = |form: &&[usize]| {
            form.len() > 2 && self.begins(form[0]) && !OF_MODULES.contains(&self.of(form[1]))
        };
        for form in forms.filter(is_one) {
            let is_an_enumeration = self.of(form[1]) == "defenum";
            let mut depth = 0;
            for &k in &form[2..] {
                match self.of(k) {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" if depth == 0 => break,
                    ")" | "]" | "}" => depth -= 1,
                    // A case with parts is the head of its own form.
                    name if is_a_name(self.pieces[k].1)
                        && (depth == 0 || depth == 1 && self.pieces[k].1 == Sort::Head) =>
                    {
                        found.insert(name);
                    }
                    _ => {}
                }
                if !is_an_enumeration {
                    break;
                }
            }
        }
        found
    }

    /// The numbers of the brackets that are open at the word, the nearest first.
    fn open(&self) -> Vec<usize> {
        let mut open = Vec::new();
        let mut closed = 0;
        for k in (0..self.own).rev() {
            match self.of(k) {
                ")" | "]" | "}" => closed += 1,
                "(" | "[" | "{" if closed == 0 => open.push(k),
                "(" | "[" | "{" => closed -= 1,
                _ => {}
            }
            if self.begins(k) {
                break;
            }
        }
        open
    }

    /// The pieces that stand directly in the form that this bracket opens, each with its number, but for comments.
    fn directly_in(&self, bracket: usize) -> impl Iterator<Item = usize> {
        let mut depth = 0;
        let inside = (bracket + 1..self.pieces.len()).map(move |k| {
            let before = depth;
            match self.of(k) {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
            (k, before, depth)
        });
        let inside = inside.take_while(|of| of.2 >= 0);
        let direct = inside.filter(|of| of.1 == 0).map(|of| of.0);
        direct.filter(|&k| self.pieces[k].1 != Sort::Comment)
    }

    /// The keywords that the form has beside this one.
    fn had(&self) -> BTreeSet<&'t str> {
        let bracket = self.open().into_iter().take(1);
        let there = bracket.flat_map(|of| self.directly_in(of));
        let there = there.filter(|&k| k != self.own && self.pieces[k].1 == Sort::Keyword);
        there.map(|k| self.of(k)).collect()
    }

    /// What stands around the word, which is a keyword.
    fn around(&self) -> Around<'t> {
        let open = self.open();
        let head = |bracket: usize| match self.pieces.get(bracket + 1) {
            Some((of, Sort::Head)) => Some(&self.text[of.clone()]),
            _ => None,
        };
        let Some(&own) = open.first() else {
            return Around::Nothing;
        };
        let is_a_vector = |bracket: usize| self.of(bracket) == "[";
        // How many pieces stand in the form there before this one.
        let before = |bracket: usize, k: usize| -> Vec<usize> {
            self.directly_in(bracket).take_while(|&of| of < k).collect()
        };
        if is_a_vector(own) {
            let around = open.get(1).and_then(|&of| head(of));
            return match around {
                Some("for-each") => Around::Says(&[":index", ":key", ":wrap"]),
                _ => Around::Nothing,
            };
        }
        let Some(name) = head(own) else {
            return Around::Nothing;
        };
        let beside = before(own, self.own);
        let keywords = beside.iter().rev();
        let keywords = keywords.take_while(|&&k| self.pieces[k].1 == Sort::Keyword);
        // What an operator says of itself has no value behind it.
        if keywords.count() % 2 == 1 && !matches!(name, "defop" | "defnative") {
            return Around::Nothing;
        }
        // Where something is declared the first word is its name, and no head.
        match open[1..] {
            [around, ..] if head(around) == Some("defrecord") => Around::Says(&[":else", ":was"]),
            [vector, around, ..] if is_a_vector(vector) => {
                let beside = before(around, vector);
                let last = beside.last().map(|&k| self.of(k));
                match head(around) {
                    Some("defop" | "defnative") if beside.len() == 2 => Around::Says(&[":default"]),
                    Some("defisland") if last == Some(":in") => {
                        Around::Says(&[":from", ":init", ":read", ":offset", ":on"])
                    }
                    Some("defisland") if last == Some(":out") => Around::Says(&[":init", ":to"]),
                    of => {
                        let kind = of.and_then(Kind::of);
                        let entries = kind.and_then(|of| of.ports.entries());
                        let entries = entries.filter(|(word, _)| last == Some(word));
                        entries.map_or(Around::Call(name), |(_, words)| Around::Says(words))
                    }
                }
            }
            _ => Around::Call(name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{KEYWORDS, Word, Words};
    use crate::device::Kind;
    use crate::lexed::pieces;
    use crate::project::{File, Project};
    use crate::scope;

    const TEXT: &str = "\
; Ein Satz (mit Wort
(module stadt)
(use licht :as l)
(defenum Art Hell (Dunkel (tiefe Float)))
; Wie laut es ist
(defop laut [(ton Float) :mal (mal Float :default 1.0)] -> Float (* ton mal))
(Control tempo :default 1.0 :range [0.0 2.0])
(defisland main []
  (let [lauf (* now (control tempo))
        langsam (smooth lauf 2.0)]
    [\"ein Wort\" lauf langsam 1.5]))
";

    const OTHER: &str =
        "(module licht) (defop lampe [(x Float)] -> Float x) (defop laut [(x Float)] -> Float x)";

    fn words() -> Words {
        let file = |name: &str, text: &str| File {
            name: name.to_string(),
            text: text.to_string(),
        };
        let others = vec![file("licht.fuga", OTHER)];
        let project = Project::new(file("stadt.fuga", TEXT), others).unwrap();
        Words::of(&project, 0)
    }

    /// The words with which one goes on where `|` stands in a text; none where no word can stand.
    fn at(words: &Words, text: &str) -> Option<Vec<Word>> {
        let at = text.find('|').unwrap();
        let text = text.replacen('|', "", 1);
        let (range, found) = words.at(&text, &pieces(&text), at)?;
        assert_eq!(range.end, at);
        let typed = text[range].to_lowercase();
        let is_one = |of: &Word| of.word.to_lowercase().starts_with(&typed);
        assert!(found.iter().all(is_one), "{typed}: {found:?}");
        Some(found)
    }

    fn names(words: &Words, text: &str) -> Vec<String> {
        let found = at(words, text).unwrap_or_else(|| panic!("no word in {text}"));
        found.into_iter().map(|of| of.word).collect()
    }

    /// What stands in the form there comes first, then what the program defines, and then the library; a text without its
    /// brackets has them, too.
    #[test]
    fn the_nearest_names_come_first() {
        let words = words();
        for end in ["", " 1.0))"] {
            let text = TEXT.replace("(smooth lauf 2.0)]", &format!("(la|{end}"));
            let found = names(&words, &text);
            let place = |name: &str| found.iter().position(|of| of == name);
            let order = ["langsam", "lauf", "laut", "last"].map(place);
            assert!(
                order.iter().all(Option::is_some) && order.is_sorted(),
                "{found:?}"
            );
        }
        // The one that is typed as a whole stands first, and one with a capital behind all others.
        let found = names(&words, &TEXT.replace("(* now", "(mix|"));
        assert_eq!(found[0], "mix");
        let found = names(&words, &TEXT.replace("(* now", "(du|"));
        let place = |name: &str| found.iter().position(|of| of == name);
        assert!(place("duration") < place("Dunkel"), "{found:?}");
        assert_eq!(names(&words, &TEXT.replace("(* now", "(Dun|")), ["Dunkel"]);
        // One that stands in its text already has what the program says of it.
        let found = at(&words, &TEXT.replace("(* now", "(laut|")).unwrap();
        let node = found[0].node.as_ref().expect("the program defines it");
        assert_eq!(
            (node.inputs.len(), node.says.as_str()),
            (2, "Wie laut es ist")
        );
        let found = names(&words, &TEXT.replace("(* now", "(l/|"));
        assert_eq!(found, ["l/lampe", "l/laut"]);
    }

    /// The names of one form are not those of another one, but for what that defines.
    #[test]
    fn a_name_within_another_form_is_none_here() {
        let words = words();
        let found = names(&words, &TEXT.replace("(* ton mal)", "(* to|"));
        assert!(found.iter().any(|of| of == "ton"), "{found:?}");
        let found = names(&words, &TEXT.replace("(* now", "(* to|"));
        assert!(found.iter().all(|of| of != "ton"), "{found:?}");
        let found = names(&words, &TEXT.replace("(* now", "(* t|"));
        assert!(found.iter().any(|of| of == "tempo"), "{found:?}");
        assert!(found.iter().all(|of| of != "tiefe"), "{found:?}");
    }

    /// Behind a colon stand the keywords of the form around it, but for those that it has.
    #[test]
    fn a_form_knows_its_keywords() {
        let words = words();
        let in_the_text = |form: &str| names(&words, &TEXT.replace("(* now", form));
        for (form, has, has_not) in [
            ("(noise2 v :|", ":seed", ":octaves"),
            ("(fbm v :octaves 3 :|", ":seed", ":octaves"),
            ("(fbm v :| :octaves 3)", ":seed", ":octaves"),
            ("(laut 1.0 :|", ":mal", ":seed"),
            ("(xfade a (fbm v :seed 1) :|", ":time", ":seed"),
        ] {
            let found = in_the_text(form);
            assert!(found.iter().any(|of| of == has), "{form}: {found:?}");
            assert!(found.iter().all(|of| of != has_not), "{form}: {found:?}");
        }
        let found = names(&words, &TEXT.replace(":range [0.0 2.0]", ":|"));
        assert!(found.iter().any(|of| of == ":range") && !found.contains(&":default".to_string()));
        let found = names(&words, &format!("(OscIn pult :p|\n{TEXT}"));
        assert_eq!(found, [":port"]);
        // Its own operator is not the one of the library, and a list has no keywords.
        assert_eq!(in_the_text("[lauf :|"), Vec::<String>::new());
        let project = File {
            name: "a.fuga".to_string(),
            text: "(defop delay [(x Float) :um (um Float)] -> Float x) (delay 1.0 :um 1.0)"
                .to_string(),
        };
        let own = Words::of(&Project::new(project, Vec::new()).unwrap(), 0);
        assert_eq!(names(&own, "(delay 1.0 :|"), [":um"]);
    }

    /// In a comment, a string, a number, and in the middle of a word no word can stand.
    #[test]
    fn some_places_take_no_word() {
        let words = words();
        for (before, after) in [
            ("Ein Satz", "Ein Sa|tz"),
            ("mit Wort", "mit Wort|"),
            ("\"ein Wort", "\"ein Wo|"),
            ("1.5]", "1.5|]"),
            ("smooth", "smo|oth"),
            ("smooth", "|smooth"),
            ("2.0)]", "2.0)|]"),
        ] {
            let text = TEXT.replacen(before, after, 1);
            assert_eq!(at(&words, &text), None, "{after}");
        }
        assert!(names(&words, "(|").len() > 300);
        assert!(names(&words, "|").len() > 300);
    }

    /// At each place of a text, as far as one has typed it, it finds words or none, and none twice.
    #[test]
    fn each_place_has_an_answer() {
        let words = words();
        for end in (0..TEXT.len()).step_by(3) {
            for text in [&TEXT[..end], &TEXT[end..]] {
                let pieces = pieces(text);
                for at in (0..=text.len()).step_by(7) {
                    let Some((range, mut found)) = words.at(text, &pieces, at) else {
                        continue;
                    };
                    assert_eq!(range.end, at);
                    let count = found.len();
                    found.sort_by(|a, b| a.word.cmp(&b.word));
                    found.dedup_by(|a, b| a.word == b.word);
                    assert_eq!(found.len(), count);
                }
            }
        }
    }

    /// Where something is declared the first word of a bracket is its name, whatever it is called.
    #[test]
    fn a_name_that_is_declared_is_no_head() {
        let words = words();
        for (before, has, has_not) in [
            ("(defop f [(delay Float :|", ":default", ":max"),
            (
                "(defop f [(x Float)] -> Float (delay x :|",
                ":max",
                ":default",
            ),
            ("(defrecord P (text String :|", ":was", ":default"),
            ("(defisland a :in [(text String :|", ":from", ":font"),
            (
                "(defisland a :tick :display :out [(text String :|",
                ":to",
                ":from",
            ),
            ("(defisland a :out [(n Int)] [(delay n :|", ":max", ":to"),
            (
                "(OscIn a :port 1 :out [(x \"/x\" Float :|",
                ":init",
                ":port",
            ),
            ("(for-each [x xs :|", ":key", ":max"),
        ] {
            let found = names(&words, before);
            assert!(found.iter().any(|of| of == has), "{before}: {found:?}");
            assert!(found.iter().all(|of| of != has_not), "{before}: {found:?}");
        }
        // Behind a keyword stands its value, and only behind that another one.
        assert_eq!(names(&words, "(draw m :blend :|"), Vec::<String>::new());
        assert!(names(&words, "(draw m :blend :add :|").contains(&":into".to_string()));
        assert!(names(&words, "(defop f :pure :|").contains(&":gpu".to_string()));
    }

    /// What a module keeps for itself no other one can write, and its own name is that of no value.
    #[test]
    fn what_is_private_is_no_word() {
        let file = |name: &str, text: &str| File {
            name: name.to_string(),
            text: text.to_string(),
        };
        let program = "(module stadt)\n(use licht)\n(lampe 1.0)\n";
        let other = "(module licht :private [lampion Art]) (defop lampion [(x Float)] -> Float x) \
                     (defenum Art Lampig) (defop lampe [(x Float)] -> Float (lampion x))";
        let others = vec![file("licht.fuga", other)];
        let project = Project::new(file("stadt.fuga", program), others).unwrap();
        let words = Words::of(&project, 0);
        assert_eq!(names(&words, &format!("{program}(lamp|")), ["lampe"]);
        let found = names(&words, &format!("{program}(l|"));
        assert!(!found.contains(&"licht".to_string()), "{found:?}");
        let words = Words::of(&project, 1);
        assert_eq!(names(&words, "(lamp|"), ["lampion", "lampe"]);
    }

    /// What another file declares has its name here, too, as it is written here.
    #[test]
    fn what_another_file_declares_is_a_word() {
        let file = |name: &str, text: &str| File {
            name: name.to_string(),
            text: text.to_string(),
        };
        let program = "(module stadt)\n(use abend.licht :as l)\n(use ton :only [laut])\n1.0\n";
        let licht = "(module abend.licht :private [lager Geheim]) (Control lampe :default 1.0)
(Timeline ablauf (Track licht (Key 0:00 1.0))) (defrecord Farbe (rot Float))
(defenum Art (Hell) (Dunkel (tiefe Float))) (Control lager :default 1.0)
(defisland leuchten [] 1.0) (defop hell [(x Float)] -> Float x)
(defop + [(a Farbe) (b Farbe)] -> Farbe a) (MidiIn :device \"x\")
(definterface Form [T] (groesse [(of T)] -> Float)) (definterface Geheim [T] (leise [(of T)] -> Float))
(Venue halle (Output wand))";
        let ton = "(module ton) (Control laut :default 1.0) (Control lauter :default 1.0)";
        let others = vec![file("licht.fuga", licht), file("ton.fuga", ton)];
        let project = Project::new(file("stadt.fuga", program), others).unwrap();
        let words = Words::of(&project, 0);
        let mut found = names(&words, &format!("{program}(l/|"));
        found.sort_unstable();
        let has = [
            "Art", "Dunkel", "Farbe", "Form", "Hell", "ablauf", "groesse", "halle", "hell",
            "lampe", "leuchten", "wand",
        ];
        assert_eq!(found, has.map(|of| format!("l/{of}")));
        assert_eq!(names(&words, &format!("{program}(lau|")), ["laut"]);
    }

    /// The table says no form twice, and none of its words stands in another list already.
    #[test]
    fn the_table_says_nothing_twice() {
        let program = File {
            name: "a.fuga".to_string(),
            text: "1.0".to_string(),
        };
        let nodes = Words::of(&Project::new(program, Vec::new()).unwrap(), 0).nodes;
        for (k, (head, words)) in KEYWORDS.iter().enumerate() {
            assert!(KEYWORDS[..k].iter().all(|of| of.0 != *head), "{head}");
            assert!(Kind::of(head).is_none(), "{head}");
            let node = nodes.iter().filter(|of| of.name == *head);
            let inputs = node.flat_map(|of| &of.inputs);
            let mut known: Vec<&str> = inputs.filter_map(|of| of.word.as_deref()).collect();
            known.extend(scope::keywords(head));
            for word in words.split(' ') {
                assert!(
                    word.starts_with(':') && !known.contains(&word),
                    "{head} {word}"
                );
            }
        }
    }
}
