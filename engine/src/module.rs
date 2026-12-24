//! Programs of several modules (`70-modules`): which modules belong to the program (MOD-33), which
//! names each of them sees (MOD-01 to MOD-14, MOD-19 to MOD-31), and what the checker finds on
//! `module` and `use` (MOD-34 to MOD-46).
//!
//! The rest of the engine knows one program and no modules. So this step writes the modules as one
//! tree: it takes the root and every module that `use` reaches from it, in the order of the text,
//! and gives each name that a module defines the number of its module, `glow{1}`, wherever a word
//! means it. No word of a text holds a brace (READ-01), so no such name meets a written one. A word
//! that means a name its module does not see is written on the name it could mean and marked
//! ([`Unseen`]); the walk over the program says later whether a `let`, a parameter or a pattern
//! binds it (LET-08).
//!
//! The reasons to stop here:
//!
//! - [`UNREACHED`]: a module behind the first line `;; ---` without a `(module …)`: ADR-0075 does not
//!   allow such a block.
//! - [`part::FAULT`]: where the model does what a rule of the modules contradicts, also at two brackets of the
//!   same tree where names of modules stand: it takes them for one name, although a bracket is none.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use crate::device;
use crate::leaf::{self, Initial, Kind};
use crate::op::Op;
use crate::part;
use crate::read::{self, Item, Tree};
use crate::scope::{CORE_FORMS, LETTERS, TOP_LEVEL_FORMS};
use crate::{Finding, Value};

/// The reason to stop at a program of several modules with a device or an output for a picture: which of them
/// sees its name (MOD-13, MOD-14) the engine does not know yet.
const IN_MODULES: &str = "device beside modules";
/// The reason to stop at a block with a module that no `use` can reach.
const UNREACHED: &str = "module without a name";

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
         invert place rotate turn",
    ),
    ("input", "StrokeId"),
    ("show", ""),
    ("stage", ""),
    ("audio", ""),
    (
        "time",
        "seconds cycle ShowTime Duration Anim anim anim-at fit-anim",
    ),
    ("text", ""),
    ("sel", ""),
    ("scene", ""),
    ("media", ""),
    ("view", ""),
    ("net", ""),
    ("files", ""),
    ("ui", ""),
    ("cluster", ""),
    ("test", ""),
];

/// The built-in names that lie in no module of the library (LIB-02).
const IN_NO_MODULE: &str = "now tick-dt merge Some None Option is";

/// The built-in types and cases, which no definition hides (MOD-31).
const BUILT_IN: &str =
    "Int Float Bool String Keyword Unit Id List Fn Events Op Seq Option Ok Err Some None";

/// The other names every module sees without a `use` (MOD-05): the core forms and the heads of the
/// rewrites (kern 1.1, 1.2), what is built in (kern 1.3), and what decided text gives the library
/// without saying in which module it lies.
const GIVEN: &str = "module use defop defrecord defenum definterface instance defisland derive fn let do if \
     match for-each prev reset-when every-when catch frame try when hold-when every xfade |> \
     with sequence wait wait-for stay repeat together entered? pulse-every tick-rate send emit \
     nothing output port control fired? Control Trigger Pen list range count append filter fold \
     iterate iterate-until iterate-all any all sum mean min-of max-of bounded pool event-id \
     id-of new-id hash hash-float random random2 random3 lerp retain Stored stored Save Keep \
     Moved readback generate fill pixels size-of rel vox select texel sample camera curve over mesh \
     draw draw-strokes fit-curve rgba Result";

/// The interfaces that decided text gives the library.
const INTERFACES: &str = "Eq Ord Hash Lerp";

/// Whether a name is one of the library, so that a type, a case or an interface of the program may
/// hide it (MOD-30).
fn is_of_the_library(name: &str) -> bool {
    OF_THE_LIBRARY.iter().any(|(_, names)| holds(names, name))
        || holds(INTERFACES, name)
        || name == "Result"
}

/// Whether every module sees the name without a `use` (MOD-05).
pub(crate) fn is_given(name: &str) -> bool {
    holds(GIVEN, name) || is_of_the_library(name) || holds(IN_NO_MODULE, name) || is_built_in(name)
}

/// Whether it is a built-in type or a case of one (MOD-31).
pub(crate) fn is_built_in(name: &str) -> bool {
    holds(BUILT_IN, name)
}

/// Whether one of the words, with a space between each two, is this name.
fn holds(words: &str, name: &str) -> bool {
    words.split(' ').any(|word| word == name)
}

/// Whether it is a name with a prefix: a `/` stands between two characters (MOD-20).
pub(crate) fn is_prefixed(word: &str) -> bool {
    let mut inner = word.chars();
    inner.next();
    inner.next_back();
    inner.as_str().contains('/')
}

/// The name as the program writes it, without the number of its module.
pub(crate) fn written(name: &str) -> &str {
    name.split('{').next().unwrap_or(name)
}

/// A word as the program writes it, without the number of a module in it: the name before a path of
/// fields can carry one.
pub(crate) fn without_a_number(word: &str) -> Cow<'_, str> {
    match word.split_once('{').zip(word.split_once('}')) {
        Some(((name, _), (_, ""))) => name.into(),
        Some(((name, _), (_, path))) => format!("{name}{path}").into(),
        None => word.into(),
    }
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
            Value::Case { name, payload } => {
                name.truncate(written(name).len());
                todo.extend(payload);
            }
            Value::List(values) | Value::Events(values) => todo.extend(values),
            Value::Pool { places, .. } => todo.extend(places.iter_mut().flatten()),
            Value::Int(_)
            | Value::Float(_)
            | Value::Bool(_)
            | Value::String(_)
            | Value::Keyword(_)
            | Value::Unit
            | Value::ShowTime(_)
            | Value::Duration(_)
            | Value::Id(_)
            | Value::Vector(_)
            | Value::Size(_)
            | Value::Raster { .. } => {}
        }
    }
}

/// A word that means a name its module does not see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unseen {
    pub(crate) why: Why,
    /// The word has a prefix.
    pub(crate) prefixed: bool,
    /// It stands where the name of an island does.
    pub(crate) island: bool,
}

/// Why a module does not see a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// Two `use` bring it (MOD-12).
    Twice,
    /// It is another module's (MOD-13, MOD-23).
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
}

/// A name that a module defines on the top level; a case and a method have an owner, their enum or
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
    /// That form.
    head: Option<usize>,
    /// Its forms on the top level.
    forms: Vec<usize>,
    uses: Vec<Used<'a>>,
    carried: Vec<Carried<'a>>,
    /// The names behind `:private` (MOD-26).
    private: HashSet<&'a str>,
}

impl<'a> Module<'a> {
    /// What other modules can see of it by this name: no name that `:private` names, and no case
    /// and no method whose enum or interface it names (MOD-26, MOD-28, MOD-29).
    fn public(&self, name: &str) -> Option<Sort> {
        self.all_public()
            .find(|of| of.name == name)
            .map(|of| of.sort)
    }

    fn all_public(&self) -> impl Iterator<Item = Carried<'a>> {
        let hidden = |name: &str| self.private.contains(name);
        let carried = self.carried.iter().rev().copied();
        carried.filter(move |of| !hidden(of.name) && !of.owner.is_some_and(hidden))
    }

    fn sort(&self, name: &str) -> Option<Sort> {
        let mut carried = self.carried.iter();
        carried.find(|of| of.name == name).map(|of| of.sort)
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
    islands: HashSet<&'a str>,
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
}

/// A module of the program.
#[derive(Clone, Debug)]
struct Known {
    /// Its number in the block, which the names in the program carry.
    number: usize,
    /// None is empty.
    name: String,
    /// Whether what it sees is unsure.
    unsure: bool,
}

/// What the rest of the engine asks about the modules of a program.
#[derive(Debug, Default)]
pub(crate) struct Modules {
    /// The modules of the program in the order of the text.
    modules: Vec<Known>,
    /// For each form on the top level its module.
    of: Vec<usize>,
    /// What the checker finds on the modules, `module` and `use`.
    pub(crate) findings: Vec<Finding>,
    /// Why these are not known.
    pub(crate) unstated: Option<&'static str>,
}

impl Modules {
    /// The module of a form on the top level; the root where the form is a value of a script.
    pub(crate) fn of(&self, tree: &Tree<'_>, top: usize) -> usize {
        let place = tree.tops().binary_search(&top).ok();
        place.and_then(|k| self.of.get(k).copied()).unwrap_or(0)
    }

    /// The modules of these forms on the top level, in a tree that has no others ([`Tree::only`]).
    pub(crate) fn only(&self, tree: &Tree<'_>, kept: &HashSet<usize>) -> Modules {
        let tops = tree.tops().iter().filter(|top| kept.contains(top));
        Modules {
            of: tops.map(|&top| self.of(tree, top)).collect(),
            modules: self.modules.clone(),
            ..Modules::default()
        }
    }

    pub(crate) fn name(&self, module: usize) -> &str {
        self.modules.get(module).map_or("", |of| &of.name)
    }

    /// Whether there are several.
    pub(crate) fn are_many(&self) -> bool {
        self.modules.len() > 1
    }

    /// The name of the module whose number a word carries; empty for the root and where it carries
    /// none.
    pub(crate) fn named(&self, word: &str) -> &str {
        let number = word
            .split_once('{')
            .and_then(|(_, rest)| rest.split_once('}'));
        let number = number.and_then(|(number, _)| number.parse::<usize>().ok());
        let mut modules = self.modules.iter().skip(1);
        let of = modules.find(|of| Some(of.number) == number);
        of.map_or("", |of| &of.name)
    }

    /// A word with the name of its module instead of the number, which says where the module stands
    /// in its block: so two versions of a program write alike what is the same definition.
    pub(crate) fn told<'w>(&self, word: &'w str) -> Cow<'w, str> {
        match (self.named(word), word.split_once('{'), word.split_once('}')) {
            (module, Some((name, _)), Some((_, path))) if !module.is_empty() => {
                format!("{name}{{{module}}}{path}").into()
            }
            _ => without_a_number(word),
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
    /// The words that are written otherwise than in the text.
    words: HashMap<usize, String>,
    unseen: HashMap<usize, Unseen>,
    pub(crate) modules: Modules,
}

impl Written {
    /// The tree of the program.
    pub(crate) fn tree<'b, 'a: 'b>(&'b self, tree: &Tree<'a>) -> Tree<'b> {
        tree.of_these(&self.tops, |node| {
            let word = self.words.get(&node).map(String::as_str);
            (word, self.unseen.get(&node).copied())
        })
    }
}

/// What a module is called, and the modules that its `use` name.
pub(crate) struct Named {
    pub(crate) name: Option<String>,
    pub(crate) uses: Vec<String>,
}

/// The modules of a text; none where it cannot be read.
pub(crate) fn named(text: &str) -> Option<Vec<Named>> {
    let tree = read::read(text).ok()?;
    let modules = View { tree: &tree }.pieces(text, tree.tops()).ok()?;
    let named = modules.iter().map(|of| Named {
        name: of.name.map(str::to_string),
        uses: (of.uses.iter().flat_map(|used| &used.modules))
            .map(|name| name.to_string())
            .collect(),
    });
    Some(named.collect())
}

/// Whether the library has a module of this name (LIB-01).
pub(crate) fn is_a_library(name: &str) -> bool {
    OF_THE_LIBRARY.iter().any(|of| of.0 == name)
}

/// What the tree of a bracket holds, in the order of the text, whatever stands between its leaves.
fn parts_of(bracket: &str) -> Vec<String> {
    let tree = read::read(bracket).expect("it stands in a text that is read");
    let of = |node: &read::Node<'_>| match &node.item {
        Item::Leaf(leaf) => leaf.to_string(),
        Item::Seq { bracket, children } => format!("{bracket:?} {}", children.len()),
    };
    tree.nodes().iter().map(of).collect()
}

/// Reads the modules of a text (MOD-33). The last `values` forms are those of a script, which belong
/// to the root.
pub(crate) fn read(text: &str, tree: &Tree<'_>, values: usize) -> Result<Written, &'static str> {
    let view = View { tree };
    let (forms, behind) = tree.tops().split_at(tree.tops().len() - values);
    let mut block = view.pieces(text, forms)?;
    let signs = view.signs(&reached(&block));
    for m in &mut block {
        m.carried.retain(|of| !signs.contains(&of.node));
    }
    let used = block.iter().flat_map(|m| &m.uses);
    let used = used.flat_map(|used| used.modules.iter().copied());
    let names = block.iter().filter_map(|m| m.name).chain(used);
    let brackets = names.filter(|name| name.starts_with(['(', '[', '{']));
    let mut trees = HashSet::new();
    if !brackets.map(parts_of).all(|parts| trees.insert(parts)) {
        return Err(part::FAULT);
    }
    let program = reached(&block);
    let many = program.len() > 1;
    let mut out = Written {
        tops: Vec::new(),
        words: HashMap::new(),
        unseen: HashMap::new(),
        modules: Modules::default(),
    };
    // The module of each island.
    let mut islands = HashMap::new();
    for &m in &program {
        for of in m.carried.iter().filter(|of| of.sort == Sort::Island) {
            islands.insert(of.name, m.index);
        }
    }
    // LET-10: a core form keeps its meaning at the head of a call, whatever is defined. The model
    // takes the definition there, in a program of several modules.
    let is_core = |of: &Carried<'_>| CORE_FORMS.contains(&of.name);
    if many && program.iter().any(|m| m.carried.iter().any(is_core)) {
        return Err(part::FAULT);
    }
    let mut dropped = Vec::new();
    for (number, &m) in program.iter().enumerate() {
        let sight = view.sight(m, &program, many);
        let within = Within {
            view: &view,
            module: m,
            sight: &sight,
            program: &program,
            many,
        };
        for &form in &m.forms {
            // MOD-25: only the root has expressions.
            if m.index > 0 && !view.is_definition(form) {
                dropped.push(form);
                continue;
            }
            out.tops.push(form);
            out.modules.of.push(number);
            within.write(form, &mut out);
            within.islands(form, &islands, &mut out);
        }
        out.modules.modules.push(Known {
            number: m.index,
            name: m.name.unwrap_or("").to_string(),
            unsure: sight.unsure,
        });
        if number == 0 {
            behind.iter().for_each(|&form| within.write(form, &mut out));
        }
    }
    out.tops.extend(behind);
    let (findings, unstated) = view.findings(&program, &out.modules, &dropped);
    out.modules.findings = findings;
    out.modules.unstated = out.modules.unstated.or(unstated);
    Ok(out)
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

/// The name of a definition in the program: with the number of its module in braces, as well as a
/// type, a case or an interface with the name of one of the library, which it hides (MOD-30). An
/// island keeps its name (MOD-15).
fn in_program(module: &Module<'_>, name: &str, sort: Sort, many: bool) -> String {
    let hides = matches!(sort, Sort::Type | Sort::Case | Sort::Interface)
        && is_of_the_library(name)
        && !is_built_in(name);
    if sort == Sort::Island || !(many || hides) {
        name.to_string()
    } else {
        format!("{name}{{{}}}", module.index)
    }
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
            forms[cuts.partition_point(|&cut| cut < self.line(top))].push(top);
        }
        let modules = forms.into_iter().enumerate();
        modules
            .map(|(index, forms)| self.module(index, forms))
            .collect()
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
        let children = head.and_then(|head| self.tree.call_of(head)).unwrap_or(&[]);
        let private = self.options(children, 2).into_iter().flatten();
        let private = private
            .filter(|&(word, _)| word == ":private")
            .flat_map(|(_, names)| self.tree.children(names))
            .map(|&name| self.text(name))
            .collect();
        Ok(Module {
            index,
            name: children.get(1).map(|&name| self.text(name)),
            head,
            uses,
            carried: forms.iter().flat_map(|&form| self.carried(form)).collect(),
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

    /// The names that a form on the top level defines (MOD-01, MOD-14). A form that is not written
    /// as its chapter says defines none.
    /// What a form defines on the top level: its name also where it is not written as it must be (FIND-11).
    fn carried(&self, form: usize) -> Vec<Carried<'a>> {
        let tree = self.tree;
        let children = tree.children(form);
        let sort = match tree.head(form) {
            Some("defop") => Sort::Defop,
            Some("defisland") => Sort::Island,
            Some("defrecord" | "defenum") => Sort::Type,
            Some("definterface") => Sort::Interface,
            _ => return Vec::new(),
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

    /// The names of the own signs, which are none that a module defines (SIGN-02).
    fn signs(&self, program: &[&Module<'a>]) -> HashSet<usize> {
        let many = program.len() > 1;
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
            let mut named = m.carried.iter().filter(is_a_sign).peekable();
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
    fn is_definition(&self, form: usize) -> bool {
        let Some(head) = self.tree.head(form) else {
            return false;
        };
        TOP_LEVEL_FORMS.contains(&head)
            || leaf::kind(head) == Kind::Name && leaf::initial(head) == Initial::Capital
    }

    /// What a module sees of the program.
    fn sight(&self, m: &Module<'a>, program: &[&Module<'a>], many: bool) -> Sight<'a> {
        let mut sight = Sight::default();
        for of in &m.carried {
            if of.sort == Sort::Island {
                sight.islands.insert(of.name);
            } else {
                let name = in_program(m, of.name, of.sort, many);
                sight.own.insert(of.name, name);
            }
        }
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
                        if of.sort == Sort::Island {
                            sight.islands.insert(of.name);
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

    /// The places under a call where a word names nothing that a module defines: the field of a
    /// record or of a payload, the name of an island and of its entries, a port, a control and a
    /// target.
    fn kept(&self, children: &[usize]) -> Vec<usize> {
        let tree = self.tree;
        // A field and a case begin with a word; what begins otherwise is none.
        let begun = |&of: &usize| tree.call_of(of).filter(|of| tree.leaf(of[0]).is_some());
        match tree.leaf(children[0]) {
            Some("defrecord") => children.iter().filter_map(begun).map(|of| of[0]).collect(),
            Some("defenum") => {
                let parts = children.iter().filter_map(begun).flatten();
                let named = parts.filter_map(|&part| match tree.call_of(part) {
                    Some(&[name, _]) if self.text(name).starts_with(char::is_lowercase) => {
                        tree.leaf(name).map(|_| name)
                    }
                    _ => None,
                });
                named.collect()
            }
            Some("defisland") => {
                let entries = self.entries(children).into_iter();
                let names = entries.filter_map(|entry| tree.children(entry).first().copied());
                let own = children.get(1).copied().into_iter();
                own.chain(names).chain(self.references(children)).collect()
            }
            Some("port" | "control") => children.iter().skip(1).take(2).copied().collect(),
            Some("send" | "emit") => self.references(children),
            _ => Vec::new(),
        }
    }

    /// The entries `(name Typ :from i …)` in the vectors of the head of an island.
    fn entries(&self, children: &[usize]) -> Vec<usize> {
        let vectors = children.iter().filter_map(|&k| self.tree.square(k));
        let entries = vectors.flat_map(|of| of.iter().copied());
        entries.filter(|&k| self.tree.leaf(k).is_none()).collect()
    }

    /// The places under a call where a word names an island: behind `port`, behind `:from` in the
    /// head of an island, and a target (MOD-14, MOD-21).
    fn references(&self, children: &[usize]) -> Vec<usize> {
        let behind = |items: &[usize], word: &str| {
            let pairs = items.windows(2);
            let pairs = pairs.filter(|pair| self.text(pair[0]) == word);
            pairs.map(|pair| pair[1]).collect::<Vec<_>>()
        };
        match self.tree.leaf(children[0]) {
            Some("port") => children.get(1).copied().into_iter().collect(),
            Some("send" | "emit") => behind(children, "->"),
            Some("defisland") => {
                let entries = self.entries(children).into_iter();
                entries
                    .flat_map(|entry| behind(self.tree.children(entry), ":from"))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// What the checker finds on the modules of the program, `module` and `use`. Each rule reports
    /// at a form once.
    fn findings(
        &self,
        program: &[&Module<'a>],
        modules: &Modules,
        dropped: &[usize],
    ) -> (Vec<Finding>, Option<&'static str>) {
        let mut out = Vec::new();
        let mut unstated = None;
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
            let many = program.len() > 1;
            // Behind the number of its module the model takes a / at the end of a name for one between
            // two characters (MOD-20).
            let taken_for_a_prefix = |of: &Carried<'_>| {
                !is_prefixed(of.name) && is_prefixed(&in_program(m, of.name, of.sort, many))
            };
            // It leaves the words of a port called `module` or `use` as they are, as if that were the
            // form (MOD-21), also a word with a prefix (MOD-23).
            let taken_for_a_form = |&entry: &usize| {
                let mut words = entry..self.tree.end(entry);
                matches!(self.tree.head(entry), Some("module" | "use"))
                    && (many || words.any(|k| self.tree.leaf(k).is_some_and(is_prefixed)))
            };
            let islands = m.forms.iter().copied();
            let islands = islands.filter(|&form| self.tree.head(form) == Some("defisland"));
            let mut ports = islands.flat_map(|form| self.entries(self.tree.children(form)));
            if m.carried.iter().any(taken_for_a_prefix)
                || ports.any(|entry| taken_for_a_form(&entry))
            {
                unstated = Some(part::FAULT);
            }
            if let Some(head) = m.head {
                let children = self.tree.call_of(head).unwrap_or(&[]);
                // MOD-36.
                match children
                    .get(1)
                    .map_or(Some(false), |&name| self.is_path(name))
                {
                    Some(true) => {}
                    Some(false) => at("E-MODUL-02", head),
                    None => unstated = unstated.or(Some(LETTERS)),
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
                let declared = m.forms.iter().filter(|&&form| {
                    let head = self.tree.head(form).filter(|h| leaf::kind(h) == Kind::Name);
                    head.is_some_and(|h| leaf::initial(h) == Initial::Capital)
                });
                let declared = declared.filter_map(|&form| self.tree.children(form).get(1));
                let own = m.carried.iter().filter(|of| of.sort != Sort::Case);
                let own: HashSet<&str> = own
                    .map(|of| of.name)
                    .chain(declared.map(|&name| self.text(name)))
                    .collect();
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
                let mut unsaid = false;
                let mut known = |&(word, value): &(&str, usize)| match word {
                    ":only" => self.is_vector_of_names(value),
                    ":as" => {
                        let name = self.tree.name(value).filter(|name| !name.contains('/'));
                        let initial = name.map(leaf::initial);
                        unsaid |= initial == Some(Initial::Unsaid);
                        matches!(initial, Some(Initial::Small | Initial::Unsaid))
                    }
                    _ => false,
                };
                let pairs = used.options.as_ref();
                if !pairs.is_some_and(|pairs| pairs.iter().all(&mut known)) {
                    at("E-MODUL-02", used.node);
                } else if unsaid {
                    unstated = unstated.or(Some(LETTERS));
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
                    && texts(only).iter().any(|name| u.public(name).is_none())
                {
                    at("E-NAME-07", used.node);
                }
            }
        }
        if program.len() > 1 && program.iter().any(|m| self.has_a_device(m)) {
            unstated = Some(IN_MODULES);
        }
        // MOD-25.
        dropped.iter().for_each(|&form| at("E-MODUL-03", form));
        (out, unstated)
    }

    /// Whether a device, a `Venue` or what a program does with one stands in a module.
    fn has_a_device(&self, m: &Module<'a>) -> bool {
        let nodes = m.forms.iter().flat_map(|&form| form..self.tree.end(form));
        nodes.into_iter().any(|node| match self.tree.leaf(node) {
            Some(word) => word == ":to",
            None => self.tree.head(node).is_some_and(|head| {
                matches!(head, "Venue" | "output" | "ok?" | "ready?" | "age")
                    || device::Kind::of(head).is_some()
            }),
        })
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
    /// small letter and holds no `/` (MOD-36). None where no rule says whether one does.
    fn is_path(&self, node: usize) -> Option<bool> {
        let mut unsaid = false;
        let mut is_part = |part: &str| {
            let initial = leaf::initial(part);
            unsaid |= initial == Initial::Unsaid;
            matches!(initial, Initial::Small | Initial::Unsaid)
                && leaf::kind(part) == Kind::Name
                && !part.contains('/')
        };
        let is_path = (self.tree.leaf(node)).is_some_and(|text| text.split('.').all(&mut is_part));
        (!is_path || !unsaid).then_some(is_path)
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

impl<'a> Within<'_, '_, 'a> {
    /// Notes the words of a form that are called otherwise in the program, and those that mean what
    /// the module does not see.
    fn write(&self, form: usize, out: &mut Written) {
        let tree = self.view.tree;
        let mut todo = vec![form];
        // What stands under a form and names nothing that a module defines.
        let mut kept = HashSet::new();
        while let Some(node) = todo.pop() {
            if kept.contains(&node) {
                continue;
            }
            match &tree.nodes()[node].item {
                Item::Leaf(text) => self.word(node, text, out),
                Item::Seq { children, .. } => {
                    match tree.head(node) {
                        None => {}
                        Some("module" | "use") => continue,
                        Some(_) => {
                            kept.extend(self.view.kept(children));
                            for word in self.view.references(children) {
                                self.island(word, out);
                            }
                        }
                    }
                    todo.extend(children);
                }
            }
        }
    }

    /// A word that is a name or a field path (LET-07).
    fn word(&self, node: usize, text: &'a str, out: &mut Written) {
        let (first, rest) = match text.split_once('.') {
            Some((first, _)) => (first, &text[first.len()..]),
            None => (text, ""),
        };
        if first.is_empty() || leaf::kind(first) != Kind::Name {
            return;
        }
        let (word, why) = self.meaning(first);
        if word != first {
            out.words.insert(node, format!("{word}{rest}"));
        }
        if let Some(why) = why {
            let mark = Unseen {
                why,
                prefixed: is_prefixed(first),
                island: false,
            };
            out.unseen.insert(node, mark);
        }
    }

    /// The word in the program, and why the module does not see what it means.
    fn meaning(&self, word: &'a str) -> (Cow<'a, str>, Option<Why>) {
        let sight = self.sight;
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
                // MOD-46 reports its `use`.
                Some(None) => return (word.into(), None),
                Some(&Some(module)) => self.program.iter().find(|u| u.index == module),
                None => None,
            };
            if let Some(u) = module
                && let Some(sort) = u.public(name)
            {
                return (in_program(u, name, sort, self.many).into(), None);
            }
            let elsewhere = self.elsewhere(name, module.into_iter().chain(self.program));
            return (elsewhere.map_or(word.into(), Cow::Owned), hidden);
        }
        if let Some(brought) = sight.brought.get(word) {
            // MOD-12.
            let why = (brought.len() > 1).then_some(Why::Twice);
            return (brought[0].clone().into(), why);
        }
        if is_given(word) {
            return (word.into(), None);
        }
        let others = self.program.iter().filter(|u| u.index != self.module.index);
        match self.elsewhere(word, others) {
            Some(name) => (name.into(), hidden),
            None => (word.into(), None),
        }
    }

    /// The name in the program of the first of these modules that defines the name.
    fn elsewhere<'m>(
        &self,
        name: &str,
        modules: impl IntoIterator<Item = &'m &'m Module<'a>>,
    ) -> Option<String>
    where
        'a: 'm,
    {
        modules.into_iter().find_map(|u| {
            let sort = u.sort(name)?;
            Some(in_program(u, name, sort, self.many))
        })
    }

    /// The name of an island with a prefix: the one of the module that `:as` names (MOD-21), or
    /// MOD-23 reports it.
    fn island(&self, node: usize, out: &mut Written) {
        let Some(text) = self.view.tree.leaf(node) else {
            return;
        };
        if !is_prefixed(text) || self.sight.unsure {
            return;
        }
        let (prefix, name) = text.split_once('/').expect("it has a prefix");
        let module = self.sight.prefixed.get(prefix).copied().flatten();
        let module = module.and_then(|m| self.program.iter().find(|u| u.index == m));
        if module.is_some_and(|u| u.public(name) == Some(Sort::Island)) {
            if !self.sight.chooses(prefix, name) {
                // MOD-53: the model takes the island all the same.
                out.modules.unstated = Some(part::FAULT);
            }
            out.words.insert(node, name.to_string());
        } else {
            let mark = Unseen {
                why: Why::Hidden,
                prefixed: true,
                island: true,
            };
            out.unseen.insert(node, mark);
        }
    }

    /// The names of islands that a form reads and its module does not see (MOD-13, MOD-14).
    fn islands(&self, form: usize, islands: &HashMap<&str, usize>, out: &mut Written) {
        let tree = self.view.tree;
        if self.sight.unsure || islands.is_empty() {
            return;
        }
        for node in form..tree.end(form) {
            let Some(children) = tree.call_of(node) else {
                continue;
            };
            if !matches!(tree.head(node), Some("port" | "defisland")) {
                continue;
            }
            for word in self.view.references(children) {
                let name = self.view.text(word);
                let elsewhere = islands.get(name).is_some_and(|&m| m != self.module.index);
                if elsewhere && !self.sight.islands.contains(name) {
                    let mark = Unseen {
                        why: Why::Hidden,
                        prefixed: false,
                        island: true,
                    };
                    out.unseen.insert(word, mark);
                }
            }
        }
    }
}

/// A name with the prefix of a module of the library (MOD-21, MOD-23): the name, where that module
/// holds it; a name that another holds, or none, it does not see.
fn of_the_library<'a>(word: &'a str, name: &'a str, library: usize) -> (Cow<'a, str>, Option<Why>) {
    if holds(OF_THE_LIBRARY[library].1, name) {
        return (name.into(), None);
    }
    let lies_elsewhere =
        holds(IN_NO_MODULE, name) || OF_THE_LIBRARY.iter().any(|(_, names)| holds(names, name));
    let why = if lies_elsewhere {
        Why::Hidden
    } else {
        Why::Library
    };
    (word.into(), Some(why))
}
