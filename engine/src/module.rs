//! Programs of several modules (`70-modules`): which modules belong to the program (MOD-33), which
//! names each of them sees (MOD-01 to MOD-14, MOD-19 to MOD-31), and what the checker finds on
//! `module` and `use` (MOD-34 to MOD-46).
//!
//! The rest of the engine knows one program and no modules. So this step writes the modules as one
//! tree: it takes the root and every module that `use` reaches from it, in the order of the text,
//! and gives each name that a module defines the mark of its module, `glow{fx}`, wherever a word
//! means it: so it is the same name in two versions of a program (SWAP-08). No word of a text holds a brace (READ-01), so no such name meets a written one. A word
//! that means a name its module does not see is written on the name it could mean and marked
//! ([`Unseen`]); the walk over the program says later whether a `let`, a parameter or a pattern
//! binds it (LET-08).
//!
//! The reasons to stop here:
//!
//! - [`UNREACHED`]: a module behind the first line `;; ---` without a `(module …)`: ADR-0075 does not
//!   allow such a block.
//! - [`part::FAULT`]: where the model does what a rule of the modules contradicts.

pub mod links;

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use crate::desk::{Board, is_of_the_desk};
use crate::device::Kind as Device;
use crate::leaf::{self, Kind};
use crate::meaning::defines_an_operator;
use crate::native::DEFNATIVE;
use crate::op::Op;
use crate::part;
use crate::read::{self, Item, Tree, apart};
use crate::scope::{self, CORE_FORMS, TOP_LEVEL_FORMS, states};
use crate::{Events, Finding, Texels, Value};

/// The reason to stop at a block with a module that no `use` can reach.
const UNREACHED: &str = "module without a name";

/// The forms whose first word names an island or a declaration (MOD-14, MOD-21).
const ASKING: [&str; 20] = [
    "port", "control", "stored", "fired?", "Save", "output", "ok?", "ready?", "age", "position",
    "texture", "audio", "file", "model", "ended?", "duration", "track", "playhead", "passed?",
    "Clip",
];

/// The forms that name a declaration behind `:font`.
const WITH_A_FONT: [&str; 2] = ["layout", "text"];

/// Whether the first word of a form with this head names an island or a declaration; the head may have the prefix of
/// a module of the library.
pub(crate) fn is_asking(head: &str) -> bool {
    ASKING.contains(&without_a_prefix(head))
}

/// The modules of the library (LIB-01), each with the names that LIB-02 puts into it. Of every other
/// name only the library says where it lies.
const OF_THE_LIBRARY: [(&str, &str); 16] = [
    (
        "core",
        "+ - * / mod < = not and or > <= >= min max clamp abs sqrt floor ceil round fract \
         floor-int ceil-int round-int int float mix Vec2 Vec3 IVec2 IVec3 vec2 vec3 ivec2 ivec3 \
         dot length distance normalize rgb Color or-else first last remove-where update-where \
         flatten take take-last drop-last find find-last not= sin cos tan asin acos atan atan2 \
         exp log pow step smoothstep fade pi tau cross angle-of limit-length unit-circle noise2 \
         noise3 fbm luma shift-hue gradient-map paper-grain Hit project Pose Quat pose compose \
         invert place rotate turn Pair Map pair get entries keys values put remove from-entries \
         group-by sort-by sort reverse drop set-at contains? distinct points length-of is-none at at! \
         str format upper lower trim join split chars graphemes drop-last-grapheme parse-int \
         parse-float starts-with? pulse-every pulse-rate changed? first? rising falling time-true time-scaled \
         since-enter added removed history smooth debounce gather ease-in ease-out ease-in-out \
         and-then delay first! get! last! oks raise is-nan finite? finite",
    ),
    (
        "input",
        "StrokeId NoteEvent NoteOn NoteOff ControlChange TouchPoint Body ClockReading PenSample PenStroke PenEvent \
         Committed",
    ),
    ("show", ""),
    ("stage", ""),
    ("audio", ""),
    (
        "time",
        "seconds cycle ShowTime Duration Anim anim anim-at fit-anim WallTime Date TimeOfDay \
         Weekday Monday Tuesday Wednesday Thursday Friday Saturday Sunday wall-clock wall-time \
         format-time parse-time parse-date parse-wall-time days-between time-between? Clip Edit \
         Insert Remove Replace Score clip clips edit play record score score-at",
    ),
    ("text", "Font Layout layout text extent draw-text hud"),
    ("sel", ""),
    ("scene", ""),
    (
        "media",
        "Image Images Video Sound Audio Timeline Stereo texture audio duration ended? silence track \
         playhead passed? stereo pan Model model Joint Motion Part Corner",
    ),
    ("view", ""),
    ("net", ""),
    ("files", "File Folder CsvLog WriteText WriteImage file"),
    ("ui", ""),
    ("cluster", ""),
    ("test", ""),
];

/// The built-in names that lie in no module of the library (LIB-02).
const IN_NO_MODULE: &str = "now tick-dt merge Some None Option Ok Err Result Error is became? hold-when try catch \
     state-time";

/// The built-in types and cases, which no definition hides (MOD-31).
const BUILT_IN: &str = "Int Float Bool String Keyword Unit Id List Fn Events Pool Seq Option Result Error Ok Err Some None";

/// The other names every module sees without a `use` (MOD-05): the core forms and the heads of the
/// rewrites (kern 1.1, 1.2), what is built in (kern 1.3), and what decided text gives the library
/// without saying in which module it lies.
const GIVEN: &str = "module use defop defrecord defenum definterface instance defisland derive fn let do if \
     match for-each prev reset-when every-when catch states try when hold-when every xfade |> \
     with sequence Tracker wait wait-for stay repeat together entered? pulse-every tick-rate send emit \
     nothing output port control fired? Control Trigger Pen list range count append filter fold \
     iterate iterate-until iterate-all any all sum mean min-of max-of bounded pool event-id \
     id-of new-id hash hash-float random random2 random3 lerp retain Stored stored Save Keep \
     Moved readback generate fill pixels size-of rel vox select texel sample camera curve over mesh \
     draw draw-strokes fit-curve rgba cond OscIn Serial AudioIn MidiIn Timecode Gpio Keyboard Touch \
     AudioOut DmxOut OscOut MidiOut NdiIn NdiOut Venue osc ok? ready? age position Presets Cues Bindings";

/// The interfaces that decided text gives the library.
const INTERFACES: &str = "Eq Ord Hash Lerp";

/// The types that decided text gives the library without saying in which module they lie (REC-14).
const TYPES: &str = "GpuValue Texture Volume Pool Retained Curve Mesh Camera OscMessage";

/// The names of the score of a `Timeline` as a value (SCORE-40), all of them in `time`.
pub(crate) const OF_A_SCORE: &str =
    "Clip Edit Insert Remove Replace Score clip clips edit play record score score-at";

/// In which of the lists above a name stands: a bit for each module of the library, and behind them one for each of the
/// others. Every word of a program is looked up here, some more than once.
static LISTED: LazyLock<HashMap<&str, u32>> = LazyLock::new(|| {
    let modules = OF_THE_LIBRARY.iter().enumerate();
    let modules = modules.map(|(of, (_, names))| (1 << of, *names));
    let others = [
        (OF_NO_KNOWN_MODULE, INTERFACES),
        (OF_NO_KNOWN_MODULE, TYPES),
        (IS_IN_NO_MODULE, IN_NO_MODULE),
        (IS_BUILT_IN, BUILT_IN),
        (IS_GIVEN, GIVEN),
    ];
    let mut listed = HashMap::new();
    for (bit, names) in modules.chain(others) {
        for name in names.split(' ') {
            *listed.entry(name).or_default() |= bit;
        }
    }
    listed
});

const IN_A_MODULE: u32 = (1 << OF_THE_LIBRARY.len()) - 1;
const OF_NO_KNOWN_MODULE: u32 = IN_A_MODULE + 1;
const IS_IN_NO_MODULE: u32 = OF_NO_KNOWN_MODULE << 1;
const IS_BUILT_IN: u32 = OF_NO_KNOWN_MODULE << 2;
const IS_GIVEN: u32 = OF_NO_KNOWN_MODULE << 3;

/// Whether a name stands in one of these lists.
fn stands_in(lists: u32, name: &str) -> bool {
    LISTED.get(name).is_some_and(|of| of & lists != 0)
}

/// Whether a name is one of the library.
pub(crate) fn is_of_the_library(name: &str) -> bool {
    stands_in(IN_A_MODULE | OF_NO_KNOWN_MODULE, name)
}

/// All names that a node could have which no program defines.
#[cfg(test)]
pub(crate) fn names_of_nodes() -> std::collections::BTreeSet<&'static str> {
    let of_the_library = OF_THE_LIBRARY.iter().map(|(_, names)| *names);
    let names = of_the_library.chain([IN_NO_MODULE, GIVEN]);
    names.flat_map(str::split_whitespace).collect()
}

/// The names that no program defines: those of the library and of what is built in.
pub(crate) fn names<'n>() -> impl Iterator<Item = &'n str> {
    let of_the_library = OF_THE_LIBRARY.iter().map(|(_, names)| *names);
    let names = of_the_library.chain([GIVEN, IN_NO_MODULE, BUILT_IN, INTERFACES, TYPES]);
    names.flat_map(str::split_whitespace)
}

/// Whether every module sees the name without a `use` (MOD-05).
pub(crate) fn is_given(name: &str) -> bool {
    LISTED.contains_key(name)
}

/// Whether it is a built-in type or a case of one (MOD-31).
pub(crate) fn is_built_in(name: &str) -> bool {
    stands_in(IS_BUILT_IN, name)
}

/// Whether it is a name with a prefix: a `/` stands between two characters (MOD-20).
pub(crate) fn is_prefixed(word: &str) -> bool {
    let mut inner = word.chars();
    inner.next();
    inner.next_back();
    inner.as_str().contains('/')
}

/// The mark of the root ([`Module::mark`]).
const OF_THE_ROOT: &str = "0";

/// The parts of a name with the mark of a module: the name itself, the mark, and a path of fields behind them. A text in
/// quotes is no name, whatever stands in it.
fn marked(word: &str) -> Option<(&str, &str, &str)> {
    let (name, behind) = word.split_once('{').filter(|_| !word.starts_with('"'))?;
    let (mark, path) = behind.split_once('}')?;
    Some((name, mark, path))
}

/// The name as the program writes it, without the mark of its module.
pub(crate) fn written(name: &str) -> &str {
    name.split('{').next().unwrap_or(name)
}

/// A form as the program writes it, without the mark of a module at any name in it.
pub(crate) fn unmarked(form: &str) -> String {
    let mut parts = form.split('{');
    let first = parts.next().unwrap_or_default().to_string();
    parts.fold(first, |written, part| {
        written + part.split_once('}').map_or("", |(_, behind)| behind)
    })
}

/// A word as the program writes it, without the mark of a module in it: the name before a path of
/// fields can carry one.
pub(crate) fn without_a_mark(word: &str) -> Cow<'_, str> {
    match marked(word) {
        Some((name, _, "")) => name.into(),
        Some((name, _, path)) => format!("{name}{path}").into(),
        None => word.into(),
    }
}

/// A word with the name of its module, and one of the root with none: so two versions of a program write alike what is the
/// same definition, whether they have several modules or not.
pub(crate) fn told(word: &str) -> Cow<'_, str> {
    match marked(word) {
        // The place of a module stands where it has no name of its own.
        Some((_, mark, _)) if mark.bytes().all(|byte| byte.is_ascii_digit()) => {
            without_a_mark(word)
        }
        Some((name, mark, path)) => format!("{name}{{{}}}{path}", mark.replace(';', ".")).into(),
        None => word.into(),
    }
}

/// A word up to its first point, behind which a path of fields begins, and what stands from there on.
pub(crate) fn before_its_fields(word: &str) -> (&str, &str) {
    word.split_at(word.find('.').unwrap_or(word.len()))
}

/// This name of a program, or one like it that is not taken.
pub(crate) fn free(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let mut free = name.to_string();
    while is_taken(&free) {
        free = match marked(&free) {
            Some((name, mark, _)) => format!("{name}{{{mark}'}}"),
            None => format!("{name}{{{OF_THE_ROOT}'}}"),
        };
    }
    free
}

/// Gives the records and cases in a value the names that the program writes.
pub(crate) fn as_written(value: &mut Value) {
    let mut todo = vec![value];
    while let Some(value) = todo.pop() {
        match value {
            Value::Record { name, fields } => {
                name.truncate(written(name).len());
                todo.extend(fields.iter_mut().map(|(_, value)| value));
            }
            Value::Layers(fields) => todo.extend(fields.iter_mut().map(|(_, value)| value)),
            Value::Case { name, payload } => {
                name.truncate(written(name).len());
                todo.extend(payload);
            }
            Value::List(values)
            | Value::Events(Events { values, .. })
            | Value::Curve(values)
            | Value::Mesh(values)
            | Value::Anim(values) => todo.extend(values),
            Value::Audio(voices) => {
                for voice in voices {
                    voice.name.truncate(written(&voice.name).len());
                }
            }
            Value::Pair(parts) => todo.extend(parts.iter_mut()),
            Value::Map(entries) => {
                todo.extend(entries.iter_mut().flat_map(|(key, value)| [key, value]));
            }
            Value::Pool { places, .. } => todo.extend(places.iter_mut().flatten()),
            Value::Raster { texels, .. } => match texels {
                Texels::Others(values) => todo.extend(values),
                Texels::Int(_) | Texels::Float(_) | Texels::Bool(_) | Texels::Vector(_) => {}
            },
            Value::Int(_)
            | Value::Float(_)
            | Value::Bool(_)
            | Value::String(_)
            | Value::Keyword(_)
            | Value::Unit
            | Value::ShowTime(_)
            | Value::Duration(_)
            | Value::Civil(..)
            | Value::Id(_)
            | Value::Vector(_)
            | Value::Stereo(_)
            | Value::Size(_)
            | Value::Layout(_)
            | Value::ToWrite { .. }
            | Value::OscMessage { .. }
            | Value::Medium(_) => {}
        }
    }
}

/// What a module says about the name that a word in it means.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    pub(crate) unseen: Option<Unseen>,
    pub(crate) prefix: Option<Prefix>,
}

/// The module behind whose prefix a name stood that means what this module holds (MOD-21): the word is without the prefix
/// now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prefix {
    /// One of the program: nothing that a form binds hides the name.
    OfTheProgram,
    /// One of the library: a definition of the program does not hide it either.
    OfTheLibrary,
}

/// A word that means a name its module does not see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unseen {
    pub(crate) why: Why,
    /// The word has a prefix.
    pub(crate) prefixed: bool,
    /// It stands where the name of an island or of a declaration does.
    pub(crate) unique: bool,
}

/// Why a module does not see a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// Two `use` bring it (MOD-12).
    Twice,
    /// It is another module's, or behind a prefix it is none (MOD-13, MOD-23).
    Hidden,
    /// It has the prefix of a module of the library, and only the library says whether that module
    /// holds it (box `library`).
    Library,
}

/// What a name on the top level of a module names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Defop,
    Type,
    Case,
    Interface,
    Method,
    Island,
    Declaration,
}

impl Sort {
    /// What a form with this head defines.
    fn of(head: &str) -> Option<Sort> {
        Some(match head {
            "defop" => Sort::Defop,
            "defisland" => Sort::Island,
            "defrecord" | "defenum" => Sort::Type,
            "definterface" => Sort::Interface,
            _ => return None,
        })
    }

    /// Whether a name of this sort is unique in the program and stays as it is (MOD-15).
    fn is_unique(self) -> bool {
        matches!(self, Sort::Island | Sort::Declaration)
    }
}

/// A name that a module defines or declares on the top level; a case and a method have an owner, their enum or
/// their interface.
#[derive(Clone, Copy, Debug)]
struct Carried<'a> {
    /// The leaf of its name.
    node: usize,
    name: &'a str,
    sort: Sort,
    owner: Option<&'a str>,
}

/// A `use`, with the modules it names.
struct Used<'a> {
    node: usize,
    modules: Vec<&'a str>,
    /// What stands behind them, where it is written as pairs of a keyword and a value.
    options: Option<Vec<(&'a str, usize)>>,
}

impl<'a> Used<'a> {
    /// The last value behind this keyword.
    fn option(&self, word: &str) -> Option<usize> {
        let pairs = self.options.iter().flatten();
        pairs.rev().find(|pair| pair.0 == word).map(|pair| pair.1)
    }
}

/// A module of a block.
struct Module<'a> {
    /// Its place in the block; 0 is the root.
    index: usize,
    /// The name its first `(module …)` gives it (MOD-32).
    name: Option<&'a str>,
    /// What stands in braces behind the names that it defines: [`OF_THE_ROOT`] or its name with a `;` for each point, as a
    /// point begins a field. Where the name is none (MOD-36) or taken (MOD-41), it is its place.
    mark: String,
    /// That form.
    head: Option<usize>,
    /// Its forms on the top level.
    forms: Vec<usize>,
    uses: Vec<Used<'a>>,
    carried: Vec<Carried<'a>>,
    /// What stands below the top level and defines a name.
    nested: Vec<Carried<'a>>,
    /// The names behind `:private` (MOD-26).
    private: HashSet<&'a str>,
}

impl<'a> Module<'a> {
    /// What other modules can see of it by this name: no name that `:private` names, and no case
    /// and no method whose enum or interface it names (MOD-26, MOD-28, MOD-29).
    fn public(&self, name: &str) -> Option<Sort> {
        let mut public = self.all_public();
        public
            .find(|of| of.name == name && !of.sort.is_unique())
            .map(|of| of.sort)
    }

    /// Whether they can see an island or a declaration of this name: one can have the name of a definition
    /// (MOD-15).
    fn shows(&self, name: &str) -> bool {
        let mut public = self.all_public();
        public.any(|of| of.name == name && of.sort.is_unique())
    }

    fn all_public(&self) -> impl Iterator<Item = Carried<'a>> {
        let hidden = |name: &str| self.private.contains(name);
        let carried = self.carried.iter().rev().copied();
        carried.filter(move |of| !hidden(of.name) && !of.owner.is_some_and(hidden))
    }
}

/// What a module sees: its own names and those `use` brings.
#[derive(Default)]
struct Sight<'a> {
    own: HashMap<&'a str, String>,
    /// For each name that `use` brings without a prefix its names in the program, one for each
    /// module that brings it.
    brought: HashMap<&'a str, Vec<String>>,
    /// The module each prefix names (MOD-21); none for one that does not exist.
    prefixed: HashMap<&'a str, Option<usize>>,
    /// The module of the library each prefix names, by its place in [`OF_THE_LIBRARY`].
    library: HashMap<&'a str, usize>,
    /// The names that `:only` chooses, for each prefix of a `use` that has both (MOD-53).
    chosen: HashMap<&'a str, Vec<&'a str>>,
    /// The islands and declarations that it sees (MOD-14).
    unique: HashSet<&'a str>,
    /// A `use` names a module that does not exist (MOD-52): so a word may mean what the module does not
    /// see for a reason that is already reported.
    unsure: bool,
}

impl Sight<'_> {
    /// Whether the `use` with this prefix chooses the name: every one, where it has no `:only`
    /// (MOD-53).
    fn chooses(&self, prefix: &str, name: &str) -> bool {
        self.chosen.get(prefix).is_none_or(|of| of.contains(&name))
    }

    fn brings(&self) -> Brings {
        let brought = self.brought.keys();
        // MOD-11: what the module defines itself comes first.
        let brought = brought.filter(|&word| !self.own.contains_key(word));
        let chosen = |prefix: &str| {
            let names = self.chosen.get(prefix)?.iter();
            Some(names.map(|name| name.to_string()).collect())
        };
        let library = self.library.iter();
        Brings {
            of_the_program: brought.map(|word| word.to_string()).collect(),
            of_the_library: library
                .map(|(prefix, &of)| (prefix.to_string(), (of, chosen(prefix))))
                .collect(),
        }
    }
}

/// What a `use` brings into a module, by the words that mean it there.
#[derive(Clone, Debug, Default)]
pub(crate) struct Brings {
    /// Those that come from other modules of the program without a prefix: they mean nothing of the library (MOD-11).
    of_the_program: HashSet<String>,
    /// For each prefix of a module of the library its place in [`OF_THE_LIBRARY`], and what a `:only` chooses (MOD-21, MOD-53).
    of_the_library: HashMap<String, (usize, Option<Vec<String>>)>,
}

impl Brings {
    pub(crate) fn is_empty(&self) -> bool {
        self.of_the_program.is_empty() && self.of_the_library.is_empty()
    }

    /// Whether another module of the program brings this word.
    pub(crate) fn has_of_the_program(&self, word: &str) -> bool {
        self.of_the_program.contains(word)
    }

    /// Whether a word means with its prefix what a module of the library holds.
    pub(crate) fn has_of_the_library(&self, word: &str) -> bool {
        let parts = behind_a_prefix(word).and_then(|name| Some((word.split_once('/')?.0, name)));
        parts.is_some_and(|(prefix, name)| {
            let of = self.of_the_library.get(prefix);
            of.is_some_and(|(of, chosen)| {
                let is_chosen = |chosen: &Vec<String>| chosen.iter().any(|of| of == name);
                stands_in(1 << of, name) && chosen.as_ref().is_none_or(is_chosen)
            })
        })
    }
}

/// A module of the program.
#[derive(Clone, Debug)]
struct Known {
    /// Its number in the block.
    number: usize,
    /// None is empty.
    name: String,
    /// Whether what it sees is unsure.
    unsure: bool,
}

/// What a run calls the definitions of a program that wandered there from another module, and those that have the names of
/// these now, by their names in the program (SWAP-70, SWAP-71).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Called {
    /// The records, the enums and their cases: the values of the run hold these names, and so they stand in the tree.
    pub(crate) types: BTreeMap<String, String>,
    /// The operators, the interfaces and their methods, as [`Modules::told`] has them.
    pub(crate) others: BTreeMap<String, String>,
}

impl Called {
    /// Gives what lies here under the names of types the names that the run has for them.
    fn name<T>(&self, of: &mut HashMap<String, T>) {
        let before = std::mem::take(of).into_iter();
        of.extend(before.map(|(name, word)| match self.types.get(&name) {
            Some(name) => (name.clone(), word),
            None => (name, word),
        }));
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.types.is_empty() && self.others.is_empty()
    }
}

/// Who reads the names in the value of a script, each by its number in the block (ADR-0186).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Readers {
    /// The module in whose text the line stands.
    pub(crate) line: usize,
    /// The one in which stands what the line names: it reads the names that the first one does not see.
    pub(crate) named: usize,
}

impl Readers {
    /// What stands in the text of a module this one reads alone.
    pub(crate) fn alone(module: usize) -> Readers {
        Readers {
            line: module,
            named: module,
        }
    }
}

/// What the rest of the engine asks about the modules of a program.
#[derive(Debug, Default)]
pub(crate) struct Modules {
    /// The modules of the program in the order of the text.
    modules: Vec<Known>,
    /// For each form on the top level its module.
    of: Vec<usize>,
    /// The module in which the value of a script is read. Where the program does not reach that one, it
    /// stands behind those that it reaches.
    of_a_value: usize,
    are_many: bool,
    /// The names that mean something of the program in the last module of the block, behind which stands what a run
    /// takes ([`crate::Input::Script`]): there none of them says what the library calls so.
    pub(crate) hides: HashSet<String>,
    /// The words that mean a type of the program or one of its cases there, by its name in the program; none for
    /// one that this module does not see.
    types: HashMap<String, String>,
    /// For each module of the program the words that mean them in it, each with whether it means nothing where those of
    /// `types` are read: there a line that names something of this module means by them what this one does (ADR-0186).
    types_within: Vec<HashMap<String, (String, bool)>>,
    /// What the checker finds on the modules, `module` and `use`.
    pub(crate) findings: Vec<Finding>,
    /// Why these are not known.
    pub(crate) unstated: Option<&'static str>,
    /// For each module, by its number in the block, the names that two `use` bring it (MOD-12): by what the first of them
    /// is called in the program what the others are called there.
    pub(crate) brought_twice: HashMap<(usize, String), Vec<String>>,
    /// The names of the cells of its `hold-when` and `try`.
    pub(crate) names_of_cells: read::Cells,
    pub(crate) called: Called,
}

impl Modules {
    /// The module of a form on the top level, or the one in which this value of a script is read.
    pub(crate) fn of(&self, tree: &Tree<'_>, top: usize) -> usize {
        let place = tree.tops().binary_search(&top).ok();
        let of = place.and_then(|k| self.of.get(k).copied());
        of.unwrap_or(self.of_a_value)
    }

    /// The number in the block of the module in which this node stands.
    pub(crate) fn in_the_block(&self, tree: &Tree<'_>, node: usize) -> usize {
        let after = tree.tops().partition_point(|&top| top <= node);
        let top = tree.tops()[after - 1];
        self.modules[self.of(tree, top)].number
    }

    /// The word that means this type of the program, or one of its cases, in a line that `play` writes on what stands in the
    /// form at this node; none where no line can name it.
    pub(crate) fn word_for(&self, tree: &Tree<'_>, node: usize, name: &str) -> Option<&str> {
        let within = || self.types_within.get(self.of(tree, node))?.get(name);
        let beside = || within().filter(|word| word.1).map(|word| &word.0);
        let word = self.types.get(name).or_else(beside);
        word.map(String::as_str)
    }

    /// The word that means the same in the text of the module in which this node stands.
    pub(crate) fn word_within(&self, tree: &Tree<'_>, node: usize, name: &str) -> Option<&str> {
        let word = self.types_within.get(self.of(tree, node))?.get(name);
        word.map(|word| word.0.as_str())
    }

    pub(crate) fn name(&self, module: usize) -> &str {
        self.modules.get(module).map_or("", |of| &of.name)
    }

    /// Whether the program has several.
    pub(crate) fn are_many(&self) -> bool {
        self.are_many
    }

    /// The same as [`told`], and what wandered as the run calls it.
    pub(crate) fn told<'w>(&self, word: &'w str) -> Cow<'w, str> {
        let (name, fields) = before_its_fields(word);
        match self.called.others.get(name) {
            Some(name) => format!("{name}{fields}").into(),
            None => told(word),
        }
    }

    /// The same as [`told`] of what stands in the text, whatever the run calls it.
    pub(crate) fn told_in_the_text<'w>(&self, word: &'w str) -> Cow<'w, str> {
        let mut types = self.called.types.iter();
        match types.find(|(_, name)| *name == word) {
            Some((name, _)) => told(name).into_owned().into(),
            None => told(word),
        }
    }

    /// Whether a word in this module may mean what a `use` would bring that names no module
    /// (MOD-52).
    pub(crate) fn is_unsure(&self, module: usize) -> bool {
        self.modules.get(module).is_some_and(|of| of.unsure)
    }
}

/// The modules of a text as one program: which forms on the top level it has, and what the words in
/// them are called there.
pub(crate) struct Written {
    /// The forms on the top level of the program, and behind them the values of a script.
    tops: Vec<usize>,
    words: Words,
    pub(crate) modules: Modules,
}

/// What the words of a tree mean in the program.
#[derive(Default)]
struct Words {
    /// Those that are written otherwise than in the text.
    written: HashMap<usize, String>,
    unseen: HashMap<usize, Unseen>,
    prefixes: HashMap<usize, Prefix>,
    /// Those that the model takes for something else, against the rules.
    misread: HashSet<usize>,
    /// Those that name an island or a declaration, if there is one of that name.
    named: Vec<usize>,
    /// Those that the program writes as the text does, though a definition of the root can have that name.
    same: HashSet<usize>,
}

impl Words {
    fn extend(&mut self, more: Words) {
        self.written.extend(more.written);
        self.unseen.extend(more.unseen);
        self.prefixes.extend(more.prefixes);
        self.misread.extend(more.misread);
        self.named.extend(more.named);
        self.same.extend(more.same);
    }

    /// The names that the module does not see.
    fn hidden(&self) -> HashSet<usize> {
        let unseen = self.unseen.iter();
        let hidden = unseen.filter(|(_, of)| of.why == Why::Hidden);
        hidden.map(|(&node, _)| node).collect()
    }

    /// Lets each name that the module does not see mean what another one means by it, if that one sees it (ADR-0186).
    fn take_from(&mut self, mut other: Words) {
        let taken = &self.hidden() - &other.hidden();
        for node in &taken {
            self.written.remove(node);
            self.unseen.remove(node);
            self.prefixes.remove(node);
            self.misread.remove(node);
            self.same.remove(node);
            self.written.extend(other.written.remove_entry(node));
            self.unseen.extend(other.unseen.remove_entry(node));
            self.prefixes.extend(other.prefixes.remove_entry(node));
            self.misread.extend(other.misread.take(node));
            self.same.extend(other.same.take(node));
        }
    }
}

impl Written {
    /// The tree of the program.
    pub(crate) fn tree<'b, 'a: 'b>(&'b self, tree: &Tree<'a>) -> Tree<'b> {
        tree.of_these(&self.tops, |node| {
            let word = self.words.written.get(&node).map(String::as_str);
            let marks = Marks {
                unseen: self.words.unseen.get(&node).copied(),
                prefix: self.words.prefixes.get(&node).copied(),
            };
            (word, marks)
        })
    }

    /// Gives the types of the program in this tree the names that the values of a run hold for them.
    pub(crate) fn call(&mut self, tree: &Tree<'_>, called: Called) {
        if !called.types.is_empty() {
            for node in self.tops.iter().flat_map(|&top| top..tree.end(top)) {
                let written = self.words.written.get(&node).map(String::as_str);
                let Some(word) = written.or(tree.leaf(node)) else {
                    continue;
                };
                let (name, fields) = before_its_fields(word);
                if let Some(name) = called.types.get(name) {
                    let word = format!("{name}{fields}");
                    self.words.written.insert(node, word);
                }
            }
            let Modules {
                types,
                types_within,
                ..
            } = &mut self.modules;
            called.name(types);
            types_within.iter_mut().for_each(|of| called.name(of));
        }
        self.modules.called = called;
    }
}

/// What a module is called, and the modules that its `use` name.
pub(crate) struct Named {
    pub(crate) name: Option<String>,
    pub(crate) uses: Vec<String>,
}

impl Named {
    fn of(module: &Module<'_>) -> Named {
        let uses = module.uses.iter().flat_map(|used| &used.modules);
        Named {
            name: module.name.map(str::to_string),
            uses: uses.map(|name| name.to_string()).collect(),
        }
    }
}

/// The modules of a text; none where it cannot be read.
pub(crate) fn named(text: &str) -> Option<Vec<Named>> {
    let tree = read::read(text).ok()?;
    let modules = View { tree: &tree }.pieces(text, tree.tops()).ok()?;
    Some(modules.iter().map(Named::of).collect())
}

/// A module of the program, for whoever writes a declaration into its text or one that is there anew.
pub(crate) struct Declares<'a> {
    /// The numbers of its forms among those on the top level of the text.
    pub(crate) forms: Vec<usize>,
    /// The prefixes behind which it sees names of other modules (MOD-20).
    pub(crate) prefixes: Vec<&'a str>,
}

/// The modules that belong to the program (MOD-33), in the order of the text; none where nobody can say which it has.
pub(crate) fn of_the_program<'a>(text: &str, tree: &Tree<'a>) -> Option<Vec<Declares<'a>>> {
    let view = View { tree };
    let block = view.pieces(text, tree.tops()).ok()?;
    let modules = reached(&block).into_iter().map(|m| {
        let number = |form: &usize| tree.tops().partition_point(|top| top < form);
        let prefixes = m.uses.iter().filter_map(|used| used.option(":as"));
        Declares {
            forms: m.forms.iter().map(number).collect(),
            prefixes: prefixes.filter_map(|node| tree.name(node)).collect(),
        }
    });
    Some(modules.collect())
}

/// A file as one module, where a program has more than its own file.
pub(crate) struct InAFile {
    pub(crate) named: Named,
    /// Whether it is that module and nothing else. A file with a second `module`, whatever divides the two, or with
    /// something before the first one, is no module: a recording has all of a program in itself.
    pub(crate) is_whole: bool,
    /// The names of all modules in it.
    pub(crate) names: Vec<String>,
}

/// This text as one module; none where it cannot be read.
pub(crate) fn in_a_file(text: &str) -> Option<InAFile> {
    let text = crate::block::undivided(text);
    let tree = read::read(&text).ok()?;
    let view = View { tree: &tree };
    let is_one = |of: &usize| tree.head(*of) == Some("module");
    let modules: Vec<usize> = tree.tops().iter().copied().filter(is_one).collect();
    let name = |&of: &usize| tree.call_of(of)?.get(1).map(|&name| view.text(name));
    let names = modules.iter().filter_map(name).map(str::to_string);
    Some(InAFile {
        named: Named::of(&view.module(0, tree.tops().to_vec()).ok()?),
        is_whole: modules.len() == 1 && tree.tops().first() == modules.first(),
        names: names.collect(),
    })
}

/// The places of a text at which a word means what a `use` brings into its module.
#[derive(Default)]
pub(crate) struct Brought {
    /// Here a word with the prefix of a module of the library means what that one holds (MOD-21, MOD-23, MOD-53).
    pub of_the_library: HashSet<usize>,
    /// Here stands the bare name of something that another module of the program brings (MOD-07), or that of a case of its
    /// behind its prefix.
    pub of_the_program: HashSet<usize>,
    /// Where that is a case, the names of the fields of its payload, for each whether it has one (ENUM-01).
    pub cases: HashMap<usize, Vec<Option<String>>>,
}

/// Adds the places of a program. There are none where the block does not say which modules it has.
pub(crate) fn brought_in(text: &str, tree: &Tree<'_>, out: &mut Brought) {
    what_they_see(text, tree, |tree, (m, all), sight, cases| {
        let (view, brings) = (View { tree }, sight.brings());
        let case_behind = |prefix: &str, name: &str| {
            let of = sight.prefixed.get(prefix).copied().flatten()?;
            let of = all.iter().find(|u| u.index == of)?;
            let mut public = of.all_public();
            let case = public.find(|of| of.name == name && of.sort == Sort::Case)?;
            sight.chooses(prefix, name).then_some(case.node)
        };
        for node in m.forms.iter().flat_map(|&form| form..tree.end(form)) {
            let Some(word) = tree.leaf(node) else {
                continue;
            };
            let at = tree.nodes()[node].range().start;
            // LET-07
            let word = view.path(node).unwrap_or(word);
            // MOD-11: what the module defines itself comes first.
            if sight.own.contains_key(word) {
                continue;
            }
            let mut case = None;
            if let Some(names) = sight.brought.get(word) {
                out.of_the_program.insert(at);
                case = names.iter().find_map(|name| cases.get(name)).copied();
            }
            if let Some((prefix, name)) = word.split_once('/').filter(|_| is_prefixed(word)) {
                if brings.has_of_the_library(word) {
                    out.of_the_library.insert(at);
                }
                case = case_behind(prefix, name);
            }
            let form = case.and_then(|name| tree.parent(name));
            if let Some(form) = form.filter(|&form| tree.children(form).first() == case.as_ref()) {
                out.of_the_program.insert(at);
                let payload = &tree.children(form)[1..];
                out.cases.insert(at, names_of(tree, payload));
            }
        }
    });
}

/// For each of these modules of a text what a `use` brings into it.
pub(crate) fn brought_to(text: &str, modules: &[Range<usize>]) -> Vec<Brings> {
    let mut out = vec![Brings::default(); modules.len()];
    // One that is alone in its text sees by it only what has a prefix.
    let is_alone = crate::block::separators(text).is_empty();
    let can_use = |of: &Range<usize>| {
        let text = &text[of.clone()];
        text.contains("use") && (!is_alone || text.contains(":as"))
    };
    if !modules.iter().any(can_use) {
        return out;
    }
    // Where another module cannot be read, nobody knows what comes from it.
    if let Ok(tree) = read::read(text) {
        what_they_see(text, &tree, |tree, (m, _), sight, _| {
            let begin = m
                .forms
                .first()
                .map(|&form| tree.nodes()[form].range().start);
            let is_it = |of: &Range<usize>| begin.is_some_and(|at| of.contains(&at));
            if let Some(k) = modules.iter().position(is_it) {
                out[k] = sight.brings();
            }
        });
    }
    out
}

/// Goes through the modules of a program with what each of them sees, and with where each case stands by its name in the
/// program.
fn what_they_see(
    text: &str,
    tree: &Tree<'_>,
    mut of: impl FnMut(&Tree<'_>, (&Module<'_>, &[&Module<'_>]), &Sight<'_>, &HashMap<String, usize>),
) {
    // NATIVE-23
    let as_an_operator = |node: usize| (tree.leaf(node) == Some(DEFNATIVE)).then_some("defop");
    let tree = &tree.of_these(tree.tops(), |node| (as_an_operator(node), Marks::default()));
    let view = View { tree };
    let mut block = view.pieces(text, tree.tops()).unwrap_or_default();
    let many = block.len() > 1;
    let signs = view.signs(&block.iter().collect::<Vec<_>>(), many);
    without_signs(&mut block, &signs);
    let all: Vec<&Module<'_>> = block.iter().collect();
    let carried = all
        .iter()
        .flat_map(|m| m.carried.iter().map(move |of| (m, of)));
    let cases = carried.filter(|(_, of)| of.sort == Sort::Case);
    let cases: HashMap<String, usize> = cases
        .map(|(m, of)| (in_program(m, of.name, of.sort, many), of.node))
        .collect();
    for m in &all {
        of(tree, (m, &all), &view.sight(m, &all, many), &cases);
    }
}

/// The names of the entries `(name T)`; one that is a type has none, as `(List T)`.
pub(crate) fn names_of(tree: &Tree<'_>, entries: &[usize]) -> Vec<Option<String>> {
    let name = |&entry| {
        let head = tree.head(entry);
        head.filter(|name| !leaf::begins_with_a_capital(name))
    };
    let names = entries.iter().map(name);
    names.map(|name| name.map(str::to_string)).collect()
}

/// Whether the library has a module of this name (LIB-01).
pub(crate) fn is_a_library(name: &str) -> bool {
    OF_THE_LIBRARY.iter().any(|of| of.0 == name)
}

/// Reads the modules of a text (MOD-33). With `value` the last form is the value of a script and no part of the
/// program: these modules read it.
pub(crate) fn read(
    text: &str,
    tree: &Tree<'_>,
    value: Option<Readers>,
) -> Result<Written, &'static str> {
    read_with(text, tree, value, false)
}

/// The tree of a text with every chain of `|>` written out as the calls it stands for (DEFOP-31), and every `defnative` as
/// a `defop` (NATIVE-23). What a word names hangs on its place in its call, and what is a chain on the names: so they are
/// looked for, also in the expressions that belong to no program (MOD-25), until there is none. Which names a pair gives
/// that is taken apart (DATA-04), only a tree says in which it is written out: there they are looked for.
pub(crate) fn written_out<'a>(
    text: &str,
    mut tree: Tree<'a>,
    value: Option<Readers>,
) -> Result<Tree<'a>, &'static str> {
    let is_a_head = |tree: &Tree<'_>, node: usize| {
        let word = tree.leaf(node);
        word.is_some_and(|word| matches!(word, "|>" | DEFNATIVE))
    };
    while (0..tree.size()).any(|node| is_a_head(&tree, node)) {
        let pairs = apart::Names::of(&tree);
        let written = tree.clone().with_pairs_apart(&pairs);
        let read = read_with(text, &written, value, true)?;
        let program = read.tree(&written);
        let forms = read.tops.len() - usize::from(value.is_some());
        let program = program.with_values_behind(forms);
        let tops: Vec<usize> = (program.tops().iter().chain(program.values()).copied()).collect();
        let in_the_text = |node: usize| {
            let place = tops.partition_point(|&top| top <= node) - 1;
            read.tops[place] + node - tops[place]
        };
        let (chains, natives) = scope::chains_and_natives(&program, &read.modules);
        // Each head stands once in both, at its place in the text.
        let place = |tree: &Tree<'_>, node: usize| tree.nodes()[node].range().start;
        let of_the_text = |forms: Vec<usize>| -> HashSet<usize> {
            let heads = forms.into_iter().map(in_the_text);
            let heads = heads.filter_map(|form| written.children(form).first());
            let heads: HashSet<usize> = heads.map(|&head| place(&written, head)).collect();
            let there = (0..tree.size()).filter(|&node| is_a_head(&tree, node));
            let there = there.filter(|&node| heads.contains(&place(&tree, node)));
            there.filter_map(|node| tree.parent(node)).collect()
        };
        let natives = of_the_text(natives);
        if !natives.is_empty() {
            tree = tree.natives_written_out(&natives);
            continue;
        }
        let chains = of_the_text(chains);
        if chains.is_empty() {
            break;
        }
        tree = tree.chains_written_out(&chains);
    }
    Ok(tree)
}

/// Takes the own signs away from what the modules define: they hide nothing (SIGN-02).
fn without_signs(block: &mut [Module<'_>], signs: &HashSet<usize>) {
    for m in block {
        m.carried.retain(|of| !signs.contains(&of.node));
        m.nested.retain(|of| !signs.contains(&of.node));
    }
}

/// The modules of a text, with `every` also the expressions of those behind the root.
fn read_with(
    text: &str,
    tree: &Tree<'_>,
    value: Option<Readers>,
    every: bool,
) -> Result<Written, &'static str> {
    let view = View { tree };
    let values = usize::from(value.is_some());
    let (forms, behind) = tree.tops().split_at(tree.tops().len() - values);
    let mut block = view.pieces(text, forms)?;
    let signs = view.signs(&reached(&block), block.len() > 1);
    without_signs(&mut block, &signs);
    let program = reached(&block);
    let many = block.len() > 1;
    let mut out = Written {
        tops: Vec::new(),
        words: Words::default(),
        modules: Modules {
            are_many: many,
            names_of_cells: read::Cells::of(text),
            ..Modules::default()
        },
    };
    // The islands and declarations of the program.
    let unique = program.iter().flat_map(|m| &m.carried);
    let unique: HashSet<&str> = unique
        .filter(|of| of.sort.is_unique())
        .map(|of| of.name)
        .collect();
    let mut dropped = Vec::new();
    let sights: Vec<Sight<'_>> = (program.iter())
        .map(|m| view.sight(m, &program, many))
        .collect();
    for (number, (&m, sight)) in program.iter().zip(&sights).enumerate() {
        let within = Within {
            view: &view,
            module: m,
            sight,
            program: &program,
            many,
        };
        for (first, others) in sight.brought.values().filter_map(|of| of.split_first()) {
            if !others.is_empty() {
                let name = (m.index, first.clone());
                out.modules.brought_twice.insert(name, others.to_vec());
            }
        }
        let names_derive = sight.brought.contains_key("derive") || names_derive(tree, &m.forms);
        for &form in &m.forms {
            // MOD-25: only the root has expressions.
            if m.index > 0 && !every && !view.is_definition(form, names_derive) {
                dropped.push(form);
                continue;
            }
            out.tops.push(form);
            out.modules.of.push(number);
            within.write(form, Some(&unique), &mut out.words);
        }
        out.modules.modules.push(Known {
            number: m.index,
            name: m.name.unwrap_or("").to_string(),
            unsure: sight.unsure,
        });
    }
    let last = Reader::new(&view, &block[block.len() - 1], &block, &program);
    out.modules.hides = last.hides();
    out.modules.types = last.types();
    let within = (program.iter().zip(&sights)).map(|(&module, sight)| {
        let within = Within {
            view: &view,
            module,
            sight,
            program: &program,
            many,
        };
        let types = within.types(&program).into_iter();
        let types = types.map(|(name, word)| {
            let is_unseen = !out.modules.types.contains_key(&name)
                && last.within().meaning(&word).1 == Some(Why::Hidden);
            (name, (word, is_unseen))
        });
        types.collect()
    });
    out.modules.types_within = within.collect();
    // The modules that read the value, and what they see.
    let reader = value.map(|readers| {
        let readers = [readers.line, readers.named].map(|number| &block[number]);
        let all: Vec<_> = block.iter().collect();
        readers.map(|module| {
            let mut sight = view.sight(module, &all, many);
            // Behind the prefix of a module that the program does not reach nothing means something of the program.
            for of in sight.prefixed.values_mut() {
                *of = of.filter(|of| program.iter().any(|u| u.index == *of));
            }
            (module, sight)
        })
    });
    if let Some([(module, sight), (other, its)]) = &reader {
        let [mut words, theirs] = [(*module, sight), (*other, its)].map(|(module, sight)| {
            let within = Within {
                view: &view,
                module,
                sight,
                program: &program,
                many,
            };
            let mut words = Words::default();
            (behind.iter()).for_each(|&form| within.write(form, None, &mut words));
            words
        });
        words.take_from(theirs);
        out.words.extend(words);
        let place = program.iter().position(|m| m.index == module.index);
        out.modules.of_a_value = place.unwrap_or(program.len());
        if place.is_none() {
            out.modules.modules.push(Known {
                number: module.index,
                name: module.name.unwrap_or("").to_string(),
                unsure: sight.unsure,
            });
        }
    }
    out.tops.extend(behind);
    if !out.words.misread.is_empty() {
        out.modules.unstated = Some(part::FAULT);
    }
    out.modules.findings = view.findings(&program, &out.modules, &dropped);
    Ok(out)
}

/// A module on its way to read what stands behind the program in its text, as the value of a script does
/// (`72-sources`). Where the program does not reach that module, it may use one that the program does not reach either
/// (MOD-01, MOD-05).
struct Reader<'v, 't, 'a> {
    view: &'v View<'t, 'a>,
    module: &'v Module<'a>,
    /// The modules of the block that its names can come from: those of the program, or all where that is not
    /// reached.
    all: Vec<&'v Module<'a>>,
    program: &'v [&'v Module<'a>],
    /// What it sees of all.
    sight: Sight<'a>,
    many: bool,
}

impl<'v, 't, 'a> Reader<'v, 't, 'a> {
    fn new(
        view: &'v View<'t, 'a>,
        module: &'v Module<'a>,
        block: &'v [Module<'a>],
        program: &'v [&'v Module<'a>],
    ) -> Self {
        let is_reached = program.iter().any(|m| m.index == module.index);
        let all: Vec<_> = match is_reached {
            true => program.to_vec(),
            false => block.iter().collect(),
        };
        let sight = view.sight(module, &all, block.len() > 1);
        Reader {
            view,
            module,
            all,
            program,
            sight,
            many: block.len() > 1,
        }
    }

    /// What the words mean in the module.
    fn within(&self) -> Within<'_, 't, 'a> {
        Within {
            view: self.view,
            module: self.module,
            sight: &self.sight,
            program: &self.all,
            many: self.many,
        }
    }

    /// The names that mean something of the program in the module.
    fn hides(&self) -> HashSet<String> {
        let seen = self.sight.own.keys().chain(self.sight.brought.keys());
        seen.map(|name| name.to_string()).collect()
    }

    /// The words that mean the types of the program and their cases in the module, by their names in the program:
    /// the name alone, or behind the prefix of its module.
    fn types(&self) -> HashMap<String, String> {
        self.within().types(self.program)
    }
}

/// The root and every module that `use` reaches from it, each once, in the order of the block
/// (MOD-33, MOD-47).
fn reached<'b, 'a>(block: &'b [Module<'a>]) -> Vec<&'b Module<'a>> {
    let mut found = vec![false; block.len()];
    let mut todo = vec![0];
    while let Some(m) = todo.pop() {
        if std::mem::replace(&mut found[m], true) {
            continue;
        }
        let named: HashSet<&str> = block[m]
            .uses
            .iter()
            .flat_map(|of| &of.modules)
            .copied()
            .collect();
        let next = block
            .iter()
            .filter(|b| b.name.is_some_and(|n| named.contains(n)));
        todo.extend(next.map(|b| b.index));
    }
    block.iter().filter(|m| found[m.index]).collect()
}

/// The name of a definition in the program: with the mark of its module in braces, as well as a
/// type, a case or an interface with the name of one of the library or of a function, which it hides (MOD-30), or of a
/// built-in one, from which the mark tells it (MOD-31), or with the arrow for a name, which is none then; and a type with a
/// small letter (REC-13), from which it tells a type variable of that name. An island and a declaration keep their names
/// (MOD-15), and so does what has the name of a core form (LET-10).
///
/// Any other type, case or interface of the root keeps its name, too: values hold it, and so it is the same in a version of
/// the program that has a single module.
fn in_program(module: &Module<'_>, name: &str, sort: Sort, many: bool) -> String {
    let is_of_a_type = matches!(sort, Sort::Type | Sort::Case | Sort::Interface);
    let hides = is_of_a_type
        && (is_of_the_library(name)
            || is_built_in(name)
            || name == "->"
            || sort == Sort::Type && leaf::begins_small(name)
            || is_given(name) && !leaf::begins_with_a_capital(name));
    let is_told = many && !(is_of_a_type && module.index == 0);
    if sort.is_unique() || CORE_FORMS.contains(&name) || !(is_told || hides) {
        name.to_string()
    } else {
        format!("{name}{{{}}}", module.mark)
    }
}

/// The names that a form on the top level defines or declares, a case and a method each with the name of what it belongs to.
pub(crate) fn carried<'a>(tree: &Tree<'a>, form: usize) -> Vec<(&'a str, Option<&'a str>)> {
    let carried = View { tree }.carried(form).into_iter();
    carried.map(|of| (of.name, of.owner)).collect()
}

/// The tree of a text, looked at form by form.
struct View<'t, 'a> {
    tree: &'t Tree<'a>,
}

impl<'t, 'a> View<'t, 'a> {
    fn line(&self, node: usize) -> u32 {
        self.tree.nodes()[node].line
    }

    /// The text of a node.
    fn text(&self, node: usize) -> &'a str {
        self.tree.nodes()[node].written()
    }

    /// The modules of a block (ADR-0075 sentence 1): a line `;; ---` divides them, the first is the
    /// root.
    fn pieces(&self, text: &str, tops: &[usize]) -> Result<Vec<Module<'a>>, &'static str> {
        let cuts = crate::block::separators(text);
        let mut forms = vec![Vec::new(); cuts.len() + 1];
        for &top in tops {
            forms[crate::block::module(&cuts, self.line(top))].push(top);
        }
        let modules = forms.into_iter().enumerate();
        let mut modules: Vec<Module<'a>> = modules
            .map(|(index, forms)| self.module(index, forms))
            .collect::<Result<_, _>>()?;
        let mut taken: HashSet<&str> = modules[0].name.into_iter().collect();
        for m in modules.iter_mut().skip(1) {
            let word = m.head.and_then(|head| self.tree.call_of(head)?.get(1));
            let name = m.name.filter(|name| taken.insert(name));
            if let Some(name) = name.filter(|_| word.is_some_and(|&word| self.is_path(word))) {
                m.mark = name.replace('.', ";");
            }
        }
        Ok(modules)
    }

    fn module(&self, index: usize, forms: Vec<usize>) -> Result<Module<'a>, &'static str> {
        let of = |head| {
            let forms = forms.iter().copied();
            forms.filter(move |&form| self.tree.head(form) == Some(head))
        };
        // MOD-35: the first alone names the module.
        let head = of("module").next();
        if index > 0 && head.is_none() {
            return Err(UNREACHED);
        }
        let uses = of("use").map(|node| self.used(node)).collect();
        let mut carried: Vec<_> = forms.iter().flat_map(|&form| self.carried(form)).collect();
        // Of a definition and an island or a declaration of one name (MOD-15) a word means the definition.
        carried.sort_by_key(|of| of.sort.is_unique());
        let nested = forms.iter().flat_map(|&form| self.nested(form)).collect();
        let children = head.and_then(|head| self.tree.call_of(head)).unwrap_or(&[]);
        let private = self.options(children, 2).into_iter().flatten();
        let private = private
            .filter(|&(word, _)| word == ":private")
            .flat_map(|(_, names)| self.tree.children(names))
            .map(|&name| self.text(name))
            .collect();
        Ok(Module {
            index,
            mark: match index {
                0 => OF_THE_ROOT.to_string(),
                _ => index.to_string(),
            },
            name: children.get(1).map(|&name| self.text(name)),
            head,
            uses,
            carried,
            nested,
            private,
            forms,
        })
    }

    fn used(&self, node: usize) -> Used<'a> {
        let children = self.tree.call_of(node).unwrap_or(&[]);
        let items = children[1..].iter();
        let named = items.take_while(|&&item| self.tree.keyword(item).is_none());
        let modules: Vec<&str> = named.map(|&item| self.text(item)).collect();
        Used {
            node,
            options: self.options(children, 1 + modules.len()),
            modules,
        }
    }

    /// The pairs of a keyword and its value from this place on; none where they are not written as
    /// pairs.
    fn options(&self, children: &[usize], from: usize) -> Option<Vec<(&'a str, usize)>> {
        let pairs = children.get(from..).unwrap_or(&[]).chunks(2);
        pairs
            .map(|pair| match *pair {
                [word, value] => Some((self.tree.keyword(word)?, value)),
                _ => None,
            })
            .collect()
    }

    /// What a form on the top level defines or declares (MOD-01, MOD-14): its name also where it is not written
    /// as it must be (FIND-11).
    fn carried(&self, form: usize) -> Vec<Carried<'a>> {
        let tree = self.tree;
        let children = tree.children(form);
        let sort = match tree.head(form).and_then(Sort::of) {
            Some(sort) => sort,
            None if is_a_declaration(tree, form) => return self.declared(form),
            None => return Vec::new(),
        };
        let Some((node, name)) = children.get(1).and_then(|&k| Some((k, tree.name(k)?))) else {
            return Vec::new();
        };
        let own = Carried {
            node,
            name,
            sort,
            owner: None,
        };
        let owned = |node: usize, sort| Carried {
            node,
            name: self.text(node),
            sort,
            owner: Some(name),
        };
        let mut out = vec![own];
        match tree.head(form) {
            Some("defenum") => {
                let cases = tree
                    .enum_parts(children)
                    .map(|of| of.parts)
                    .unwrap_or_default();
                out.extend(cases.iter().map(|&(case, _)| owned(case, Sort::Case)));
            }
            Some("definterface") => {
                let parts = tree.interface_parts(form, &children[1..]);
                let methods = parts.into_iter().flat_map(|parts| parts.methods);
                out.extend(methods.map(|of| owned(of.name, Sort::Method)));
            }
            _ => {}
        }
        out
    }

    /// What defines a name in this form, but not on the top level: the name is taken all the same (FIND-11).
    fn nested(&self, form: usize) -> Vec<Carried<'a>> {
        let tree = self.tree;
        let defines_none = no_definitions_in(tree, form..tree.end(form));
        let inner = (form + 1..tree.end(form)).filter(|node| !defines_none.contains(node));
        let named = inner.filter_map(|node| {
            let &[head, name, ..] = tree.call_of(node)? else {
                return None;
            };
            Some(Carried {
                node: name,
                name: tree.name(name)?,
                sort: Sort::of(tree.leaf(head)?)?,
                owner: None,
            })
        });
        named.collect()
    }

    /// The name of a declaration, and those of what a `Venue` names.
    fn declared(&self, form: usize) -> Vec<Carried<'a>> {
        let mut forms = vec![form];
        if self.tree.head(form) == Some("Venue") {
            let inner = self.tree.children(form).iter().copied();
            forms.extend(inner.filter(|&of| is_a_declaration(self.tree, of)));
        }
        let named = forms.iter().filter_map(|&of| self.tree.children(of).get(1));
        let named = named.filter_map(|&node| Some((node, self.tree.name(node)?)));
        let named = named.map(|(node, name)| Carried {
            node,
            name,
            sort: Sort::Declaration,
            owner: None,
        });
        named.collect()
    }

    /// The names of the own signs, which are none that a module defines (SIGN-02).
    fn signs(&self, program: &[&Module<'a>], many: bool) -> HashSet<usize> {
        let carried = program
            .iter()
            .flat_map(|m| m.carried.iter().map(move |of| (m, of)));
        let types = carried.filter(|(_, of)| of.sort == Sort::Type);
        let types: HashSet<String> = types
            .map(|(m, of)| in_program(m, of.name, of.sort, many))
            .collect();
        let mut signs = HashSet::new();
        for m in program {
            let is_a_sign =
                |of: &&Carried<'_>| of.sort == Sort::Defop && Op::of_a_sign(of.name).is_some();
            let named = m.carried.iter().chain(&m.nested);
            let mut named = named.filter(is_a_sign).peekable();
            if named.peek().is_none() {
                continue;
            }
            let within = Within {
                view: self,
                module: m,
                sight: &self.sight(m, program, many),
                program,
                many,
            };
            let is_own = |of: usize| {
                let name = self.tree.leaf(of);
                name.is_some_and(|name| types.contains(&*within.meaning(name).0))
            };
            let named = named.filter(|of| {
                let form = self.tree.parent(of.node).expect("its definition");
                self.tree.sign(form, is_own).is_some()
            });
            signs.extend(named.map(|of| of.node));
        }
        signs
    }

    /// Whether the form may stand on the top level of a module that is not the root (MOD-25):
    /// `module`, `use`, a definition or a declaration.
    fn is_definition(&self, form: usize, names_derive: bool) -> bool {
        // A native operator is one, too, before it is written out as a `defop`.
        is_a_definition(self.tree, form, names_derive)
            || self.tree.head(form) == Some(DEFNATIVE)
            || is_a_declaration(self.tree, form)
    }

    /// What a module sees of the program.
    fn sight(&self, m: &Module<'a>, program: &[&Module<'a>], many: bool) -> Sight<'a> {
        let mut sight = Sight::default();
        for of in m.nested.iter().chain(&m.carried) {
            if !of.sort.is_unique() {
                let name = in_program(m, of.name, of.sort, many);
                // Of two definitions of a name the mark that one of them gives it stays (MOD-30).
                let own = sight.own.entry(of.name).or_default();
                *own = name.max(std::mem::take(own));
            }
        }
        let unique = m.carried.iter().filter(|of| of.sort.is_unique());
        sight.unique.extend(unique.map(|of| of.name));
        for used in &m.uses {
            let (only, prefix) = (used.option(":only"), used.option(":as"));
            let only: Option<Vec<&str>> = only.map(|only| {
                let names = self.tree.children(only).iter();
                names.map(|&name| self.text(name)).collect()
            });
            if let (Some(only), Some(prefix)) = (&only, prefix) {
                sight.chosen.insert(self.text(prefix), only.clone());
            }
            for &name in &used.modules {
                let found = || program.iter().filter(|u| u.name == Some(name));
                let of_the_library = OF_THE_LIBRARY.iter().position(|of| of.0 == name);
                let first = found().next().map(|u| u.index);
                sight.unsure |= first.is_none() && of_the_library.is_none();
                if let Some(prefix) = prefix {
                    let prefix = self.text(prefix);
                    match of_the_library {
                        Some(library) if first.is_none() => {
                            sight.library.insert(prefix, library);
                        }
                        _ => {
                            sight.prefixed.insert(prefix, first);
                        }
                    }
                    continue;
                }
                for u in found() {
                    for of in u.all_public() {
                        if only.as_ref().is_some_and(|only| !only.contains(&of.name)) {
                            continue;
                        }
                        if of.sort.is_unique() {
                            sight.unique.insert(of.name);
                            continue;
                        }
                        let name = in_program(u, of.name, of.sort, many);
                        let brought = sight.brought.entry(of.name).or_default();
                        if !brought.contains(&name) {
                            brought.push(name);
                        }
                    }
                }
            }
        }
        sight
    }

    /// The places under a call where a word names no definition of a module: the field of a record or of a
    /// payload, the name of an island and of its outputs, what a form reads, a port, a target, the word that
    /// begins a line of a `states`, and the name of a step behind `:step` (STEP-34).
    fn kept(&self, children: &[usize]) -> Vec<usize> {
        let tree = self.tree;
        // A field and a case begin with a word; what begins otherwise is none.
        let begun = |&of: &usize| tree.call_of(of).filter(|of| tree.leaf(of[0]).is_some());
        match tree.leaf(children[0]) {
            Some("defrecord") => children.iter().filter_map(begun).map(|of| of[0]).collect(),
            Some("defenum") => {
                let parts = children.iter().filter_map(begun).flatten();
                let named = parts.filter_map(|&part| match tree.call_of(part) {
                    Some(&[name, _]) if leaf::begins_small(self.text(name)) => {
                        tree.leaf(name).map(|_| name)
                    }
                    _ => None,
                });
                named.collect()
            }
            Some("defisland") => {
                let names = names_of_entries(tree, children, ":out");
                let name = children.get(1).copied();
                (name.into_iter().chain(names).chain(self.unique(children))).collect()
            }
            Some("states") => {
                let groups = children.windows(2).skip(1);
                let groups = groups.filter(|pair| tree.keyword(pair[0]).is_none());
                let lines = groups.flat_map(|pair| tree.children(pair[1]));
                let lines = lines.filter_map(|&line| Some(tree.call_of(line)?[0]));
                let is_a_word = |&head: &usize| tree.leaf(head).is_some_and(states::begins_a_line);
                lines.filter(is_a_word).collect()
            }
            head => {
                let mut kept = self.unique(children);
                kept.extend(children.get(2).filter(|_| head == Some("port")));
                kept.extend(self.goals(children));
                let steps = children.windows(2);
                let steps = steps.filter(|pair| tree.leaf(pair[0]) == Some(":step"));
                kept.extend(steps.map(|pair| pair[1]));
                kept
            }
        }
    }

    /// The places where a declaration on the top level names itself, its entries, and a `Venue` or a `Timeline` what
    /// stands in it: the words there, such as `Output` and `Key`, are its own; and in one for the desk the words that
    /// are its own or name an island or a declaration.
    fn named_by_itself(&self, form: usize) -> Vec<usize> {
        if !is_a_declaration(self.tree, form) {
            return Vec::new();
        }
        let children = self.tree.children(form);
        let mut named: Vec<usize> = children.get(1).copied().into_iter().collect();
        let entries = entries(self.tree, children).into_iter();
        named.extend(entries.filter_map(|entry| self.tree.children(entry).first().copied()));
        if matches!(self.tree.head(form), Some("Venue" | "Timeline")) {
            let declares = |of: &&usize| is_a_declaration(self.tree, **of);
            for part in children.iter().filter(declares) {
                let inside = self.tree.children(*part);
                named.extend(inside.iter().take(2));
                let inner = inside.iter().filter(declares);
                named.extend(inner.map(|&of| self.tree.children(of)[0]));
            }
        }
        let (own, of_others) = Board::words(self.tree, form);
        named.into_iter().chain(own).chain(of_others).collect()
    }

    /// The names that hide a form of theirs in this call: those that a `let`, a `fn` or a `defop` binds in its vector
    /// (LET-08).
    fn hiding(&self, head: &str, children: &[usize]) -> Vec<&'a str> {
        let step = match head {
            "let" => 2,
            "fn" | "defop" => 1,
            _ => return Vec::new(),
        };
        let mut vectors = children.iter().filter_map(|&k| self.tree.square(k));
        let bound = vectors.next().unwrap_or(&[]).iter().step_by(step);
        let names = bound.map(|&of| self.tree.head(of).unwrap_or_else(|| self.text(of)));
        names.collect()
    }

    /// Those that a pattern binds in its branch.
    fn hiding_in(&self, branch: usize) -> Vec<&'a str> {
        let pattern = self.tree.children(branch).first();
        let nodes = pattern.into_iter().flat_map(|&of| of..self.tree.end(of));
        nodes.filter_map(|node| self.tree.leaf(node)).collect()
    }

    /// The first name of a word that is a name or a field path (LET-07).
    fn path(&self, node: usize) -> Option<&'a str> {
        let first = without_fields(self.tree.leaf(node)?);
        (!first.is_empty() && leaf::kind(first) == Kind::Name).then_some(first)
    }

    /// The places under a call where a word names an island or a declaration and nothing else: what a form
    /// reads, saves or gives out to, a `:font`, what a declaration for the desk names, and what stands behind `:from`
    /// and `:to` in the head of an island (MOD-14, MOD-21).
    fn unique(&self, children: &[usize]) -> Vec<usize> {
        let head = self.tree.leaf(children[0]).unwrap_or("");
        if WITH_A_FONT.contains(&without_a_prefix(head)) {
            let pairs = children.windows(2);
            let fonts = pairs.filter(|pair| self.tree.leaf(pair[0]) == Some(":font"));
            let named = fonts.filter(|pair| self.tree.name(pair[1]).is_some());
            return named.map(|pair| pair[1]).collect();
        }
        // The name of a type, or a clip whose source is a `fn`: that names what every `fn` does (LINE-40).
        if without_a_prefix(head) == "Clip"
            && (children.len() < 3 || self.tree.call_of(children[1]).is_some())
        {
            return Vec::new();
        }
        if is_asking(head) {
            let of_the_show = head == "port"
                && (children.get(1)).is_some_and(|&of| self.tree.leaf(of) == Some("show"));
            let named = children.get(if of_the_show { 2 } else { 1 });
            return named.copied().into_iter().collect();
        }
        if is_of_the_desk(head) {
            let form = self.tree.parent(children[0]);
            return form.map_or_else(Vec::new, |form| Board::words(self.tree, form).1);
        }
        if head != "defisland" {
            return Vec::new();
        }
        let entries = entries(self.tree, children).into_iter();
        let named = entries.flat_map(|entry| {
            let pairs = self.tree.children(entry).windows(2);
            let named =
                pairs.filter(|pair| matches!(self.tree.leaf(pair[0]), Some(":from" | ":to")));
            named.map(|pair| pair[1])
        });
        named.collect()
    }

    /// The targets of a `send`: each an island, a declaration or an output (PORT-13).
    fn goals(&self, children: &[usize]) -> Vec<usize> {
        if !matches!(self.tree.leaf(children[0]), Some("send" | "emit")) {
            return Vec::new();
        }
        let pairs = children.windows(2);
        let goals = pairs.filter(|pair| self.tree.leaf(pair[0]) == Some("->"));
        goals.map(|pair| pair[1]).collect()
    }

    /// The names of the inputs of an island that read from `show`: each is that of the Control it reads.
    fn names_from_show(&self, children: &[usize]) -> Vec<usize> {
        if self.tree.leaf(children[0]) != Some("defisland") {
            return Vec::new();
        }
        let entries = entries(self.tree, children).into_iter();
        let read = entries.filter(|&entry| {
            let mut pairs = self.tree.children(entry).windows(2);
            pairs.any(|pair| {
                [pair[0], pair[1]].map(|k| self.tree.leaf(k)) == [Some(":from"), Some("show")]
            })
        });
        read.filter_map(|entry| self.tree.children(entry).first().copied())
            .collect()
    }

    /// What the checker finds on the modules of the program, `module` and `use`. Each rule reports
    /// at a form once.
    fn findings(
        &self,
        program: &[&Module<'a>],
        modules: &Modules,
        dropped: &[usize],
    ) -> Vec<Finding> {
        let mut out = Vec::new();
        let mut at = |code: &str, node: usize| {
            out.push(Finding {
                code: code.to_string(),
                line: self.line(node),
            });
        };
        let texts = |vector: usize| {
            let names = self.tree.children(vector).iter();
            names.map(|&name| self.text(name)).collect::<Vec<_>>()
        };
        let twice = |names: &[&str]| names.iter().collect::<HashSet<_>>().len() < names.len();
        for (number, m) in program.iter().enumerate() {
            let heads = m
                .forms
                .iter()
                .filter(|&&form| self.tree.head(form) == Some("module"));
            for (k, &head) in heads.enumerate() {
                // MOD-34, MOD-35.
                if k > 0 || head != m.forms[0] {
                    at("E-MODUL-02", head);
                }
            }
            if let Some(head) = m.head {
                let children = self.tree.call_of(head).unwrap_or(&[]);
                // MOD-36.
                if !children.get(1).is_some_and(|&name| self.is_path(name)) {
                    at("E-MODUL-02", head);
                }
                // MOD-37.
                let pairs = self.options(children, 2);
                let known = |&(word, names): &(&str, usize)| {
                    word == ":private" && self.is_vector_of_names(names)
                };
                if !pairs.as_ref().is_some_and(|pairs| pairs.iter().all(known)) {
                    at("E-MODUL-02", head);
                }
                let named = children[1..].iter();
                let named = named
                    .take_while(|&&k| self.tree.keyword(k).is_none())
                    .count();
                self.pairs_twice(head, self.options(children, 1 + named), &mut at);
                // MOD-27: what the module defines or declares, and no case.
                let own = m.carried.iter().filter(|of| of.sort != Sort::Case);
                let own: HashSet<&str> = own.map(|of| of.name).collect();
                if !m.private.is_subset(&own) {
                    at("E-MODUL-02", head);
                }
                // MOD-41: at both.
                let named = |u: &&Module<'_>| u.index != m.index && u.name == m.name;
                if m.name.is_some() && program.iter().any(named) {
                    at("E-NAME-02", head);
                }
            }
            let mut seen: Vec<&str> = Vec::new();
            for used in &m.uses {
                let missing = |name: &&&str| {
                    !program.iter().any(|u| u.name == Some(**name)) && !is_a_library(name)
                };
                // MOD-46.
                for _ in used.modules.iter().filter(missing) {
                    at("E-MODUL-01", used.node);
                }
                // MOD-38.
                let known = |&(word, value): &(&str, usize)| match word {
                    ":only" => self.is_vector_of_names(value),
                    ":as" => {
                        let name = self.tree.name(value).filter(|name| !name.contains('/'));
                        name.is_some_and(leaf::begins_small)
                    }
                    _ => false,
                };
                let pairs = used.options.as_ref();
                if !pairs.is_some_and(|pairs| pairs.iter().all(known)) {
                    at("E-MODUL-02", used.node);
                }
                self.pairs_twice(used.node, used.options.clone(), &mut at);
                // MOD-43.
                if used.modules.iter().any(|name| seen.contains(name)) || twice(&used.modules) {
                    at("E-MODUL-02", used.node);
                }
                seen.extend(&used.modules);
                // MOD-44.
                if m.name.is_some_and(|name| used.modules.contains(&name)) {
                    at("E-MODUL-02", used.node);
                }
                // MOD-45.
                let items = self.tree.children(used.node).iter();
                let with_options = items.copied().any(|item| self.tree.keyword(item).is_some());
                if used.modules.len() != 1 && with_options {
                    at("E-MODUL-02", used.node);
                }
                // MOD-09, silent where what the module sees is unsure (MOD-52).
                if let (&[name], false) = (used.modules.as_slice(), modules.is_unsure(number))
                    && let Some(u) = program.iter().find(|u| u.name == Some(name))
                    && let Some(only) = used.option(":only")
                    && self.tree.leaf(only).is_none()
                    && (texts(only).iter()).any(|name| u.public(name).is_none() && !u.shows(name))
                {
                    at("E-NAME-07", used.node);
                }
            }
        }
        // MOD-25.
        dropped.iter().for_each(|&form| at("E-MODUL-03", form));
        out
    }

    /// MOD-39, MOD-40: an option that stands twice, and a name that stands twice in its vector.
    fn pairs_twice(
        &self,
        form: usize,
        pairs: Option<Vec<(&'a str, usize)>>,
        at: &mut impl FnMut(&str, usize),
    ) {
        let pairs = pairs.unwrap_or_default();
        let mut words = HashSet::new();
        if !pairs.iter().all(|pair| words.insert(pair.0)) {
            at("E-MODUL-02", form);
        }
        for (_, value) in pairs {
            let mut names = HashSet::new();
            let children = self.tree.children(value).iter();
            if !children
                .map(|&name| self.text(name))
                .all(|name| names.insert(name))
            {
                at("E-MODUL-02", form);
            }
        }
    }

    /// Whether it is a vector of names.
    fn is_vector_of_names(&self, node: usize) -> bool {
        let names = self.tree.square(node);
        names.is_some_and(|names| names.iter().all(|&name| self.tree.name(name).is_some()))
    }

    /// Whether it is the name of a module: parts divided by points, each a name that begins with a
    /// small letter and holds no `/` (MOD-36).
    fn is_path(&self, node: usize) -> bool {
        let is_part = |part: &str| {
            leaf::begins_small(part) && leaf::kind(part) == Kind::Name && !part.contains('/')
        };
        (self.tree.leaf(node)).is_some_and(|text| text.split('.').all(is_part))
    }
}

/// What the words of a module mean.
struct Within<'v, 't, 'a> {
    view: &'v View<'t, 'a>,
    module: &'v Module<'a>,
    sight: &'v Sight<'a>,
    program: &'v [&'v Module<'a>],
    many: bool,
}

/// The names that stand for something else than their form in a part of the program (LET-08).
struct Bound<'a> {
    names: Vec<&'a str>,
    around: Option<Arc<Bound<'a>>>,
}

impl<'a> Bound<'a> {
    /// These names inside those around.
    fn within(names: Vec<&'a str>, around: Option<Arc<Bound<'a>>>) -> Option<Arc<Bound<'a>>> {
        match names.is_empty() {
            true => around,
            false => Some(Arc::new(Bound { names, around })),
        }
    }

    /// Whether this name is one of these, or of those around.
    fn holds(mut bound: Option<&Bound<'_>>, name: &str) -> bool {
        while let Some(of) = bound {
            if of.names.contains(&name) {
                return true;
            }
            bound = of.around.as_deref();
        }
        false
    }
}

/// A form where the words get their names in the program.
struct Place<'a> {
    node: usize,
    bound: Option<Arc<Bound<'a>>>,
    /// The entries of the island around, which a `send` there names first (PORT-36).
    own: Arc<HashSet<&'a str>>,
    /// Its words stay as they are.
    stays: bool,
}

impl<'a> Within<'_, '_, 'a> {
    /// Notes the words of a form that are called otherwise in the program, and those that mean what
    /// the module does not see. The program has these islands and declarations; without them the form is the value of a
    /// script, which declares nothing.
    fn write(&self, form: usize, unique: Option<&HashSet<&str>>, out: &mut Words) {
        let tree = self.view.tree;
        let mut todo = vec![Place {
            node: form,
            bound: None,
            own: Arc::default(),
            stays: false,
        }];
        // What names no definition of a module.
        let named = unique.map(|_| self.view.named_by_itself(form));
        let mut kept: HashSet<usize> = named.into_iter().flatten().collect();
        // The brackets that are no call.
        let mut plain: HashSet<usize> = HashSet::new();
        // The names that the inputs of an island bind.
        let mut binders: HashSet<usize> = HashSet::new();
        while let Some(place) = todo.pop() {
            let (node, stays) = (place.node, place.stays || kept.contains(&place.node));
            let children = match &tree.nodes()[node].item {
                Item::Leaf(text) => {
                    if !stays {
                        self.word(node, text, binders.contains(&node), out);
                    }
                    continue;
                }
                Item::Seq { children, .. } => children,
            };
            let is_no_call = plain.contains(&node);
            let head = tree.head(node);
            // A place that a `Moved` names is named as it is written (SWAP-39).
            let is_of_names = !is_no_call && matches!(head, Some("module" | "use" | "Moved"));
            let stays = stays || is_of_names;
            let (mut bound, mut own) = (place.bound, place.own);
            let mut within = Vec::new();
            if let Some(head) = head {
                if head == "defisland" {
                    binders.extend(names_of_entries(tree, children, ":in"));
                    let entries = entries(tree, children).into_iter();
                    let names = entries.filter_map(|entry| tree.children(entry).first());
                    own = Arc::new(names.map(|&name| self.view.text(name)).collect());
                }
                let goals = self.view.goals(children);
                let mut names = Vec::new();
                // Only a definition of the program could have this name, which it may not have (DEFOP-12).
                let is_taken = self.is_taken(head, bound.as_deref());
                // On the top level it always defines an operator (NATIVE-23).
                if head == DEFNATIVE && !is_no_call && (!is_taken || node == form) {
                    kept.insert(children[0]);
                }
                // The name of a field is no form.
                if !is_no_call && !is_taken {
                    kept.extend(self.view.kept(children));
                    names = self.view.unique(children);
                    let brackets = no_calls(tree, node);
                    plain.extend(&brackets);
                    if !stays {
                        names.iter().for_each(|&name| self.unique(name, false, out));
                        goals.iter().for_each(|&goal| self.unique(goal, true, out));
                        // Maybe the pictures of a folder.
                        if let ("count", Some(&of)) = (head, children.get(1)) {
                            if self.seen(of).is_some() {
                                self.unique(of, true, out);
                                kept.insert(of);
                            } else if self.is_a_device(of, bound.as_deref()) {
                                kept.insert(of);
                            }
                        }
                    }
                    if matches!(head, "match" | "xfade") {
                        within = brackets;
                    }
                }
                if !is_no_call {
                    names.extend(self.view.names_from_show(children));
                    let others = goals.into_iter();
                    names.extend(others.filter(|&goal| !own.contains(self.view.text(goal))));
                    if let Some(unique) = unique {
                        names
                            .iter()
                            .for_each(|&name| self.is_seen(name, unique, out));
                        out.named.extend(names);
                    }
                }
                let names = self.view.hiding(head, children);
                bound = Bound::within(names, bound);
            }
            todo.extend(children.iter().map(|&node| {
                let around = bound.clone();
                let bound = match within.contains(&node) {
                    true => Bound::within(self.view.hiding_in(node), around),
                    false => around,
                };
                Place {
                    node,
                    bound,
                    own: Arc::clone(&own),
                    stays,
                }
            }));
        }
    }

    /// Whether this head of a call means a definition that the module sees, or what a `let` or a parameter
    /// binds, and not the form of that name (DEFOP-08, LET-08).
    fn is_taken(&self, head: &str, bound: Option<&Bound<'_>>) -> bool {
        let sight = self.sight;
        let is_prefixed_there = || {
            let (prefix, name) = head.split_once('/')?;
            self.module_of(prefix)?.public(name)
        };
        Bound::holds(bound, head)
            || sight.own.contains_key(head)
            || sight.brought.contains_key(head)
            || is_prefixed(head) && is_prefixed_there().is_some()
    }

    /// The module of the program that a `use` gives this prefix.
    fn module_of(&self, prefix: &str) -> Option<&Module<'a>> {
        let module = self.sight.prefixed.get(prefix).copied().flatten()?;
        let mut program = self.program.iter();
        program.find(|u| u.index == module).copied()
    }

    /// A word that is a name or a field path (LET-07). One that an input binds is written like every name that something
    /// binds, whatever a module calls so (PORT-20). The arrow is no name (E-NAME-04), and
    /// stays what it is in a program that has a single module.
    fn word(&self, node: usize, text: &'a str, is_of_an_input: bool, out: &mut Words) {
        let Some(first) = self.view.path(node) else {
            return;
        };
        if first == "->" && !self.many {
            return;
        }
        let rest = &text[first.len()..];
        let (word, why) = self.meaning(first);
        if word != first {
            out.written.insert(node, format!("{word}{rest}"));
        } else if self.many && why.is_none() {
            out.same.insert(node);
        }
        if why.is_none() && word != first && is_prefixed(first) {
            let prefix = first.split_once('/').expect("it has a prefix").0;
            let of = match self.sight.library.contains_key(prefix) {
                true => Prefix::OfTheLibrary,
                false => Prefix::OfTheProgram,
            };
            out.prefixes.insert(node, of);
        }
        if is_of_an_input {
            return;
        }
        let is_sought = match why {
            Some(why) => why == Why::Hidden,
            None => self.sight.unsure && !self.is_taken(first, None),
        };
        if is_sought && !is_prefixed(first) && self.many && self.is_behind_an_island(first) {
            out.misread.insert(node);
        }
        if let Some(why) = why {
            let mark = Unseen {
                why,
                prefixed: is_prefixed(first),
                unique: false,
            };
            out.unseen.entry(node).or_insert(mark);
        }
    }

    /// Whether the first other module that has the name defines it, and an island of that name before it. The model
    /// takes the word for the island, and does not find that the module sees no definition (MOD-23).
    fn is_behind_an_island(&self, name: &str) -> bool {
        let mut others = self.program.iter();
        let first = others.find_map(|u| {
            let of = u.carried.iter().find(|of| of.name == name);
            let is_another = u.index != self.module.index;
            Some((u, of.filter(|_| is_another)?))
        });
        first.is_some_and(|(u, of)| {
            let mut islands = u.carried.iter().filter(|of| of.sort == Sort::Island);
            !of.sort.is_unique()
                && islands.any(|island| island.name == name && island.node < of.node)
        })
    }

    /// The words that mean the types of these modules and their cases in the module, by their names in the program: the name
    /// alone, or behind the prefix of its module.
    fn types(&self, of: &[&Module<'a>]) -> HashMap<String, String> {
        let prefixes: BTreeMap<_, _> = self.sight.prefixed.iter().collect();
        let mut words = HashMap::new();
        for u in of {
            let types = u.carried.iter();
            for of in types.filter(|of| matches!(of.sort, Sort::Type | Sort::Case)) {
                let name = in_program(u, of.name, of.sort, self.many);
                let prefix = || {
                    let mut prefixes = prefixes.iter().filter(|of| **of.1 == Some(u.index));
                    let brings = |prefix: &str| self.sight.chooses(prefix, of.name);
                    let is_public = u.public(of.name).is_some();
                    prefixes
                        .find_map(|(&&prefix, _)| (is_public && brings(prefix)).then_some(prefix))
                };
                let word = match self.meaning(of.name) == (name.as_str().into(), None) {
                    true => Some(of.name.to_string()),
                    false => prefix().map(|prefix| format!("{prefix}/{}", of.name)),
                };
                words.extend(word.map(|word| (name, word)));
            }
        }
        words
    }

    /// The word in the program, and why the module does not see what it means.
    fn meaning<'w>(&self, word: &'w str) -> (Cow<'w, str>, Option<Why>) {
        let sight = self.sight;
        // MOD-46 reports the `use` of a module that is not there.
        let hidden = (!sight.unsure).then_some(Why::Hidden);
        if let Some(own) = sight.own.get(word) {
            return (own.clone().into(), None);
        }
        if is_prefixed(word) {
            let (prefix, name) = word.split_once('/').expect("it has a prefix");
            if !sight.chooses(prefix, name) {
                return (word.into(), hidden);
            }
            if let Some(&library) = sight.library.get(prefix) {
                return of_the_library(word, name, library);
            }
            let module = match sight.prefixed.get(prefix) {
                Some(None) => return (word.into(), None),
                Some(&Some(module)) => self.program.iter().find(|u| u.index == module),
                None => None,
            };
            if let Some(u) = module
                && let Some(sort) = u.public(name)
            {
                return (in_program(u, name, sort, self.many).into(), None);
            }
            // An island or a declaration, which is no value, and what a local name binds neither.
            if module.is_some_and(|u| u.shows(name)) {
                let u = module.expect("it shows the name");
                return (in_program(u, name, Sort::Defop, true).into(), None);
            }
            return (word.into(), hidden);
        }
        if let Some(brought) = sight.brought.get(word) {
            // MOD-12.
            let why = (brought.len() > 1).then_some(Why::Twice);
            return (brought[0].clone().into(), why);
        }
        if is_given(word) {
            return (word.into(), None);
        }
        match self.elsewhere(word) {
            Some(name) => (name.into(), hidden),
            None => (word.into(), None),
        }
    }

    /// The name in the program of the first other module that carries the name, but not of an island or a declaration
    /// that this one sees.
    fn elsewhere(&self, name: &str) -> Option<String> {
        let mut others = self.program.iter();
        others.find_map(|u| {
            let mut carried = u.carried.iter().filter(|of| of.name == name);
            let is_seen =
                |of: &Carried<'_>| of.sort.is_unique() && self.sight.unique.contains(name);
            let of = carried.find(|of| u.index != self.module.index && !is_seen(of))?;
            Some(in_program(u, name, of.sort, self.many))
        })
    }

    /// What the word at this node means as the name of an island or of a declaration with a prefix, without
    /// that prefix: the one of the module that `:as` names (MOD-21), if `:only` does not leave it out (MOD-53).
    fn seen(&self, node: usize) -> Option<&'a str> {
        let (prefix, word) = self.prefixed(node)?;
        let name = without_fields(word);
        let is_seen = self.sight.chooses(prefix, name)
            && self.module_of(prefix).is_some_and(|u| u.shows(name));
        is_seen.then_some(word)
    }

    /// Whether the word at this node is the name of a device that the module sees: it comes before a definition of the name
    /// (ADR-0133), but not before what a `let` or a parameter binds.
    fn is_a_device(&self, node: usize, bound: Option<&Bound<'_>>) -> bool {
        let tree = self.view.tree;
        let name = tree.name(node).filter(|name| !Bound::holds(bound, name));
        let Some(name) = name else {
            return false;
        };
        let is_one = |&form: &usize| {
            let of = tree.children(form);
            let is_named = of.get(1).is_some_and(|&of| tree.name(of) == Some(name));
            let is_known = tree
                .head(form)
                .is_some_and(|head| Device::of(head).is_some());
            is_named && is_known && tree.pairs(&of[2..]).is_some()
        };
        let mut forms = self.program.iter().flat_map(|u| &u.forms);
        self.sight.unique.contains(name) && forms.any(is_one)
    }

    /// The prefix of the word at this node, and what stands behind it.
    fn prefixed(&self, node: usize) -> Option<(&'a str, &'a str)> {
        let text = self.view.tree.leaf(node).filter(|text| is_prefixed(text))?;
        text.split_once('/')
    }

    /// Writes the name of an island or of a declaration without its prefix, or notes that the module sees none
    /// of that name (MOD-23). Where it sees a definition of it, that is no island and no declaration, and what
    /// reads it says so; no target is one.
    fn unique(&self, node: usize, is_a_goal: bool, out: &mut Words) {
        let Some((prefix, word)) = self.prefixed(node).filter(|_| !self.sight.unsure) else {
            return;
        };
        let name = without_fields(word);
        if self.seen(node).is_some() {
            out.written.insert(node, word.to_string());
            return;
        }
        let is_a_definition = self.sight.chooses(prefix, name)
            && self
                .module_of(prefix)
                .is_some_and(|u| u.public(name).is_some());
        if is_a_goal || !is_a_definition {
            let mark = Unseen {
                why: Why::Hidden,
                prefixed: true,
                unique: true,
            };
            out.unseen.insert(node, mark);
        }
    }

    /// Notes the name of an island or of a declaration of the program that the module does not see (MOD-13,
    /// MOD-14); the name of a lamp is that of its device.
    fn is_seen(&self, node: usize, unique: &HashSet<&str>, out: &mut Words) {
        let word = self.view.tree.leaf(node).unwrap_or("");
        let name = without_fields(word);
        if unique.contains(name) && !self.sight.unique.contains(name) && !self.sight.unsure {
            let mark = Unseen {
                why: Why::Hidden,
                prefixed: false,
                unique: true,
            };
            out.unseen.insert(node, mark);
        }
    }
}

/// The entries `(name Typ :from i …)` in the vectors of the head of an island or of a device: each vector stands
/// behind its word.
fn entries(tree: &Tree<'_>, children: &[usize]) -> Vec<usize> {
    entries_behind(tree, children, &[":in", ":out"])
}

/// Those in the vectors behind one of these words.
fn entries_behind(tree: &Tree<'_>, children: &[usize], words: &[&str]) -> Vec<usize> {
    let pairs = children.windows(2);
    let vectors = pairs.filter(|pair| tree.leaf(pair[0]).is_some_and(|word| words.contains(&word)));
    let entries = vectors.filter_map(|pair| tree.square(pair[1])).flatten();
    let is_an_entry = |entry: &usize| !tree.children(*entry).is_empty();
    entries.copied().filter(is_an_entry).collect()
}

/// The names of the entries behind this word.
fn names_of_entries(tree: &Tree<'_>, children: &[usize], word: &str) -> Vec<usize> {
    let entries = entries_behind(tree, children, &[word]).into_iter();
    entries.map(|entry| tree.children(entry)[0]).collect()
}

/// The brackets under a form that are no call, whatever their first word is: a branch, a field, a case, a payload, an
/// entry.
fn no_calls(tree: &Tree<'_>, form: usize) -> Vec<usize> {
    let children = tree.children(form);
    let is_written = match tree.head(form) {
        Some(head @ ("match" | "xfade")) => {
            let pairs = children.windows(2).skip(1);
            let branches = pairs.filter(|pair| head == "match" || tree.keyword(pair[0]).is_none());
            return branches.map(|pair| pair[1]).collect();
        }
        Some("defrecord") => tree.record_parts(children).is_some(),
        Some("defenum") => tree.enum_parts(children).is_some(),
        _ => false,
    };
    if is_written {
        let parts = children.iter().map(|&part| tree.children(part));
        return children.iter().chain(parts.flatten()).copied().collect();
    }
    if tree.head(form) == Some("defisland") || is_a_declaration(tree, form) {
        return entries(tree, children);
    }
    Vec::new()
}

/// The same in all these nodes.
pub(crate) fn no_calls_in(tree: &Tree<'_>, nodes: Range<usize>) -> HashSet<usize> {
    let nodes = nodes.filter(|&node| tree.head(node).is_some());
    nodes.flat_map(|node| no_calls(tree, node)).collect()
}

/// The brackets among these nodes that define nothing, whatever their first word is: those that are no call, and every
/// part of the pattern that begins a branch (MATCH-01).
pub(crate) fn no_definitions_in(tree: &Tree<'_>, nodes: Range<usize>) -> HashSet<usize> {
    let mut out = no_calls_in(tree, nodes);
    let branches = out.iter().copied().filter(|&of| {
        let form = tree.parent(of).and_then(|form| tree.head(form));
        matches!(form, Some("match" | "xfade"))
    });
    let patterns = branches.filter_map(|branch| tree.children(branch).first());
    let parts: Vec<_> = patterns.flat_map(|&of| of..tree.end(of)).collect();
    out.extend(parts);
    out
}

/// A word up to its first point.
pub(crate) fn without_fields(word: &str) -> &str {
    word.split('.').next().unwrap_or(word)
}

/// A word without the prefix of a module: its last part, by whose first letter it is a type or a declaration (MOD-22).
pub(crate) fn without_a_prefix(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// What stands in a word behind the prefix of a module, where it has one: the name itself can hold a `/`, as in `c//`.
pub(crate) fn behind_a_prefix(word: &str) -> Option<&str> {
    let parts = word.split_once('/').filter(|_| is_prefixed(word))?;
    Some(parts.1)
}

/// Whether a form on the top level of a program is a definition of it, a `module` or a `use` (TICK-03). A `defop` named
/// `derive` hides that word (LET-11): [`names_derive`].
pub(crate) fn is_a_definition(tree: &Tree<'_>, form: usize, names_derive: bool) -> bool {
    match tree.head(form) {
        Some("derive") => !names_derive,
        head => head.is_some_and(|head| TOP_LEVEL_FORMS.contains(&head)),
    }
}

/// Whether an operator in one of these forms has the name `derive`.
pub(crate) fn names_derive(tree: &Tree<'_>, forms: &[usize]) -> bool {
    let is_its_name = |node: usize| match tree.call_of(node) {
        Some(&[head, name, ..]) => {
            tree.leaf(head).is_some_and(defines_an_operator) && tree.name(name) == Some("derive")
        }
        _ => false,
    };
    let mut inside = forms.iter().flat_map(|&form| form..tree.end(form));
    inside.any(is_its_name)
}

/// Whether it is a declaration (TICK-05): its head is a name with a capital letter first, also behind the
/// prefix of a module.
pub(crate) fn is_a_declaration(tree: &Tree<'_>, form: usize) -> bool {
    tree.head(form).is_some_and(declares)
}

/// Whether this is the head of one.
pub(crate) fn declares(head: &str) -> bool {
    leaf::kind(head) == Kind::Name && leaf::begins_with_a_capital(without_a_prefix(head))
}

/// The declarations on the top level, and what stands in a `Venue` beside its outputs.
pub(crate) fn declarations(tree: &Tree<'_>) -> Vec<usize> {
    let mut declared = tree.tops().to_vec();
    declared.retain(|&top| is_a_declaration(tree, top));
    let venues = declared
        .iter()
        .filter(|&&top| tree.head(top) == Some("Venue"));
    let inner = venues.flat_map(|&top| tree.children(top).iter().skip(2).copied());
    let inner = inner.filter(|&of| is_a_declaration(tree, of) && tree.head(of) != Some("Output"));
    let inner: Vec<usize> = inner.collect();
    declared.extend(inner);
    declared
}

/// A name with the prefix of a module of the library (MOD-21, MOD-23): the name, where that module
/// holds it; a name that another holds, or none, it does not see.
fn of_the_library<'a>(word: &'a str, name: &'a str, library: usize) -> (Cow<'a, str>, Option<Why>) {
    if stands_in(1 << library, name) {
        return (name.into(), None);
    }
    let lies_elsewhere = stands_in(IN_A_MODULE | IS_IN_NO_MODULE, name);
    let why = if lies_elsewhere {
        Why::Hidden
    } else {
        Why::Library
    };
    (word.into(), Some(why))
}
