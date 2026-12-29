//! Records and enums (`56-records`): their definitions, the calls that build a value of one, and
//! `with` (REC-01 to REC-17, ENUM-01 to ENUM-05, TYPE-09 to TYPE-11).

use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use super::defop::Reading;
use super::interface::Common;
use super::names::circles;
use super::{Context, Declared, Dimensions, Geometry, Role, Scoped, Walk};
use crate::check::LARGE_TYPES;
use crate::civil::WEEKDAYS;
use crate::column::{Names, Of};
use crate::leaf::{self, Initial};
use crate::library::{self, BuiltIn, Figured, Input, Spatial, Vector};
use crate::module::{self, Modules};
use crate::part::FAULT;
use crate::read::Tree;

/// How deep types may hold one another before the engine stops, so that no walk over a value is
/// deep.
const DEEPEST: usize = 64;

/// The heads of the types that hold values of other types, but for a list (TYPE-11).
const HOLDERS: [&str; 11] = [
    "Events", "Texture", "Volume", "GpuValue", "Option", "Result", "Curve", "Mesh", "Anim", "Pair",
    "Map",
];

/// A record or an enum that the program defines, whose name holds in the whole program (REC-14); `Option` or
/// `Result`, which are built in (LIB-44, FAIL-27) and of which only the cases are the same for every type in them;
/// `Weekday` (TIME-26); `Error`, a record that is built in (FAIL-17); or one that the library brings (POSE-02,
/// POSE-05, POSE-14, TRACK-02).
#[derive(Debug)]
pub(crate) struct Defined {
    /// Its definition; none for one of the library.
    pub(crate) node: Option<usize>,
    /// Its name, and those of its fields or its cases.
    pub(crate) names: Arc<Names>,
    pub(crate) parts: Parts,
    /// The cases of an enum whose name means that of an enum before it: what they hold counts where the text of the
    /// definition does, but no value has it.
    pub(crate) meant_elsewhere: HashSet<usize>,
    /// Each type that stands behind a name that two fields of a record have, with the number of the field.
    pub(crate) twice: Vec<(usize, Declared)>,
    /// Whether another definition has its name, too: what it is then shows only the repair (TYPE-33).
    pub(crate) has_two: bool,
}

impl Scoped {
    /// Whether a call of a name that has two definitions names a record of the program, too.
    pub(crate) fn is_named_like_a_record(&self, tree: &Tree<'_>, call: usize) -> bool {
        let named = self.types.iter().filter(|of| of.node.is_some());
        let mut named = named.filter(|of| matches!(of.parts, Parts::Record(_)));
        tree.head(call)
            .is_some_and(|head| named.any(|of| of.names.name == head))
    }

    /// The same for a case of an enum.
    pub(crate) fn is_named_like_a_case(&self, tree: &Tree<'_>, call: usize) -> bool {
        let named = self.types.iter().filter(|of| of.node.is_some());
        let mut named = named.filter(|of| matches!(of.parts, Parts::Enum(_)));
        let head = tree.head(call);
        head.is_some_and(|head| named.any(|of| of.names.parts.iter().any(|case| case == head)))
    }

    /// The first case that has the name of this one, with its enum.
    pub(crate) fn first_of_a_case(&self, of: usize, case: usize) -> Option<(usize, usize)> {
        let name = &self.types[of].names.parts[case];
        let enums = self.types.iter().enumerate();
        let mut enums = enums.filter(|(_, of)| matches!(of.parts, Parts::Enum(_)));
        enums.find_map(|(of, defined)| {
            let mut cases = defined.names.parts.iter();
            Some((of, cases.position(|of| of == name)?))
        })
    }

    /// The number of this enum.
    pub(crate) fn built_in(&self, of: BuiltIn) -> usize {
        match of {
            BuiltIn::Option => self.option,
            BuiltIn::Result => self.result,
        }
    }

    /// The number of this record of the library.
    pub(crate) fn spatial(&self, of: Spatial) -> usize {
        self.error + 1 + of as usize
    }

    /// Whether the type of this number is one of those.
    pub(crate) fn is_spatial(&self, of: usize) -> bool {
        (self.spatial(Spatial::ALL[0])..self.input(Input::ALL[0])).contains(&of)
    }

    /// The number of this type of the module `input`.
    pub(crate) fn input(&self, of: Input) -> usize {
        self.error + 1 + Spatial::ALL.len() + of as usize
    }

    /// The number of this record of a model file.
    pub(crate) fn figured(&self, of: Figured) -> usize {
        self.input(Input::ALL[0]) + Input::ALL.len() + of as usize
    }

    /// Finds out which types have `=`, once every `derive` is read: an enum where every part of
    /// every payload does, also where it holds itself (IFACE-01, IFACE-08); a record after
    /// `(derive Eq …)`, which has the finding where a field lacks `=` (IFACE-14).
    pub(super) fn find_equalities(&mut self) {
        self.equalities = vec![true; self.types.len()];
        // For each type the enums that hold it, also in a list.
        let mut holders = vec![Vec::new(); self.types.len()];
        let mut todo = Vec::new();
        for (of, defined) in self.types.iter().enumerate() {
            if !defined.is_an_enum() {
                if !self.has(Common::Eq, &Declared::Named(of)) {
                    todo.push(of);
                }
                continue;
            }
            for held in defined.held().flat_map(Declared::innermost) {
                match held {
                    Declared::Named(held) => holders[*held].push(of),
                    other if !self.has(Common::Eq, other) => todo.push(of),
                    _ => {}
                }
            }
        }
        while let Some(of) = todo.pop() {
            if std::mem::replace(&mut self.equalities[of], false) {
                todo.extend(&holders[of]);
            }
        }
    }
}

/// What a value of a record or an enum holds.
#[derive(Debug)]
pub(crate) enum Parts {
    /// The type of each field.
    Record(Vec<Declared>),
    /// For each case the types of its payload (ENUM-05).
    Enum(Vec<Vec<Declared>>),
}

impl Declared {
    /// What an `Option` or a `Result` holds in the end, of another type itself: they are enums that hold it, and
    /// have `=` and are keys where that is so of it (IFACE-01, EACH-24, FAIL-27).
    fn behind_the_built_in(&self) -> Vec<&Declared> {
        let (mut behind, mut todo) = (Vec::new(), vec![self]);
        while let Some(of) = todo.pop() {
            match of {
                Declared::Option(_) | Declared::Result(_) => todo.extend(of.args()),
                other => behind.push(other),
            }
        }
        behind
    }
}

impl Defined {
    pub(crate) fn is_an_enum(&self) -> bool {
        matches!(self.parts, Parts::Enum(_))
    }

    /// Whether the model reads its definition as that of a program, also where the library has it: only the records of
    /// `79-poses` it has otherwise.
    pub(crate) fn is_as_written(&self) -> bool {
        self.node.is_some() || Spatial::named(&self.names.name).is_none()
    }

    /// Whether every part of every payload is a key (EACH-21); one that holds itself does not count against
    /// itself. A record is none (EACH-22).
    pub(crate) fn is_a_key(&self, types: &[Defined]) -> bool {
        let (mut todo, mut met) = (vec![self], HashSet::new());
        while let Some(of) = todo.pop() {
            if !of.is_an_enum() {
                return false;
            }
            for held in of.held().flat_map(Declared::behind_the_built_in) {
                match held {
                    Declared::Int
                    | Declared::String
                    | Declared::Id
                    | Declared::StrokeId
                    | Declared::Untyped => {}
                    Declared::Named(of) if met.insert(*of) => todo.push(&types[*of]),
                    Declared::Named(_) => {}
                    _ => return false,
                }
            }
        }
        true
    }

    /// The types that a value of it can hold.
    pub(crate) fn held(&self) -> impl Iterator<Item = &Declared> {
        let (fields, cases) = match &self.parts {
            Parts::Record(fields) => (&fields[..], &[][..]),
            Parts::Enum(cases) => (&[][..], &cases[..]),
        };
        let cases = cases.iter().enumerate();
        let own = cases.filter(|(case, _)| !self.meant_elsewhere.contains(case));
        fields.iter().chain(own.flat_map(|(_, payload)| payload))
    }

    /// The number of the field of this name; none for an enum, which has cases and no fields.
    pub(crate) fn field(&self, name: &str) -> Option<usize> {
        match self.parts {
            Parts::Record(_) => self.names.parts.iter().position(|part| part == name),
            Parts::Enum(_) => None,
        }
    }
}

/// What a name builds: a value of this type, and for an enum that of this case.
#[derive(Clone, Copy, Debug)]
pub(super) struct Builder {
    pub(super) of: usize,
    pub(super) case: Option<usize>,
}

/// A definition as it is written: its name, and each field or case with the types behind it.
pub(crate) struct Written {
    name: usize,
    pub(crate) parts: Vec<(usize, Vec<usize>)>,
}

impl Tree<'_> {
    /// `(defrecord Name :version n (feld Typ :else wert :was [alt …]) …)` (REC-05, REC-06): what a
    /// hot swap reads of it is read there, not here.
    pub(crate) fn record_parts(&self, children: &[usize]) -> Option<Written> {
        let (&name, items) = children.get(1..)?.split_first()?;
        self.name(name)?;
        let options = self.keyword_pairs(items, &[":version"])?;
        let mut fields = Vec::new();
        for &item in &items[options..] {
            let &[field, of, ref options @ ..] = self.call_of(item)? else {
                return None;
            };
            self.name(field)?;
            let pairs = self.keyword_pairs(options, &[":else", ":was"])?;
            if self.keyword(of).is_some() || pairs != options.len() {
                return None;
            }
            fields.push((field, vec![of]));
        }
        Some(Written {
            name,
            parts: fields,
        })
    }

    /// `(defenum Name (Fall) (Fall (feld Typ)) (Fall Typ) …)` (ENUM-01, ENUM-02, ENUM-03).
    pub(crate) fn enum_parts(&self, children: &[usize]) -> Option<Written> {
        let (&name, items) = children.get(1..)?.split_first()?;
        self.name(name)?;
        let mut cases = Vec::new();
        for &item in items {
            let (&case, payload) = self.call_of(item)?.split_first()?;
            self.name(case)?;
            if !payload.iter().all(|&part| self.is_a_payload(part)) {
                return None;
            }
            cases.push((case, payload.to_vec()));
        }
        Some(Written { name, parts: cases })
    }

    /// Whether a part of a payload is written as one: what begins with a small letter in front of a type names
    /// the field, so it is a name (ENUM-01).
    fn is_a_payload(&self, part: usize) -> bool {
        let field = match self.call_of(part) {
            Some(&[field, _]) => self
                .leaf(field)
                .filter(|text| leaf::begins_small(text))
                .map(|_| field),
            _ => None,
        };
        field.is_none_or(|field| self.name(field).is_some())
    }

    /// How many of the first items are pairs of one of these keywords and what stands behind it;
    /// none where one of them stands there twice, has nothing behind it or is another one.
    fn keyword_pairs(&self, items: &[usize], words: &[&str]) -> Option<usize> {
        let mut seen = Vec::new();
        while let Some(word) = items.get(2 * seen.len()).and_then(|&k| self.keyword(k)) {
            if !words.contains(&word) || seen.contains(&word) || items.len() < 2 * seen.len() + 2 {
                return None;
            }
            seen.push(word);
        }
        Some(2 * seen.len())
    }
}

/// How a type is written, with the definitions of all that it names, by which two versions of a program have the
/// same one (SWAP-11, DEVICE-55).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Spelled {
    /// As the model reads it, which tells the modules apart by their numbers in the block.
    by_number: Spelling,
    /// With the name of each module instead.
    by_module: Arc<Spelling>,
}

/// The text of a type and those of the definitions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Spelling {
    pub(crate) text: String,
    pub(crate) definitions: BTreeSet<String>,
}

impl Spelled {
    /// Whether both are one type; the reason to stop where a module has another place in the block or another
    /// name, so that the two readings say something else.
    pub(crate) fn is(&self, other: &Spelled) -> Result<bool, &'static str> {
        let is_same = self.by_number == other.by_number;
        match is_same == (self.by_module == other.by_module) {
            true => Ok(is_same),
            false => Err(FAULT),
        }
    }

    /// How it is written where a module goes by its name: that means the same in every run.
    pub(crate) fn by_module(&self) -> &Arc<Spelling> {
        &self.by_module
    }
}

impl Scoped {
    /// The type of this text, which names these records and enums.
    pub(crate) fn spelled(
        &self,
        tree: &Tree<'_>,
        modules: &Modules,
        text: String,
        named: &[usize],
    ) -> Spelled {
        // A type variable is none of the names that a module defines.
        fn told<'w>(modules: &Modules, word: &'w str) -> Cow<'w, str> {
            match leaf::initial(word) {
                Initial::Small => module::without_a_number(word),
                _ => modules.told(word),
            }
        }
        let (mut by_number, mut by_module) = (BTreeSet::new(), BTreeSet::new());
        for node in self.definitions(tree, named) {
            by_number.insert(tree.text(node));
            by_module.insert(tree.text_as(node, |_, word| told(modules, word)));
        }
        let is_between = |c: char| "()[] ".contains(c);
        let words = text.split_inclusive(is_between).map(|part| {
            let word = part.trim_end_matches(is_between);
            format!("{}{}", told(modules, word), &part[word.len()..])
        });
        let by_module = Spelling {
            text: words.collect(),
            definitions: by_module,
        };
        let by_number = Spelling {
            text,
            definitions: by_number,
        };
        Spelled {
            by_number,
            by_module: Arc::new(by_module),
        }
    }

    /// The nodes of the definitions of these records and enums and of all that they name.
    fn definitions(&self, tree: &Tree<'_>, of: &[usize]) -> Vec<usize> {
        let (mut todo, mut seen) = (of.to_vec(), HashSet::new());
        let mut out = Vec::new();
        while let Some(of) = todo.pop() {
            if !seen.insert(of) {
                continue;
            }
            let Some(node) = self.types[of].node else {
                continue;
            };
            out.push(node);
            for k in node..self.ends[node] {
                let named = |name| self.types.iter().position(|of| of.names.name == name);
                todo.extend(tree.leaf(k).and_then(named));
            }
        }
        out
    }
}

/// A definition on the top level that is written as one, with the types that stand in it as the text gives
/// them.
pub(super) struct Definition<'a> {
    top: usize,
    is_record: bool,
    name: &'a str,
    written: Written,
}

impl<'t, 'a> Walk<'t, 'a> {
    pub(super) fn keyword(&self, node: usize) -> Option<&'a str> {
        self.tree.keyword(node)
    }

    /// [`Tree::call_of`].
    pub(super) fn call_of(&self, node: usize) -> Option<&'t [usize]> {
        self.tree.call_of(node)
    }

    /// The records and enums on the top level: their names hold everywhere, before the walk begins. Of two
    /// records or two enums of one name the first is read (REC-14); the later enums stand behind them.
    pub(super) fn written_types(&mut self) -> (Vec<Definition<'a>>, Vec<Written>) {
        let tree = self.tree;
        let (mut read, mut later): (Vec<Definition<'a>>, _) = (Vec::new(), Vec::new());
        let mut names = HashSet::new();
        for &top in tree.tops() {
            let is_record = match tree.head(top) {
                Some("defrecord") => true,
                Some("defenum") => false,
                _ => continue,
            };
            let children = tree.children(top);
            let written = match is_record {
                true => tree.record_parts(children),
                false => tree.enum_parts(children),
            };
            let Some(written) = written else {
                self.wrong.insert(top, vec![self.line(top)]);
                continue;
            };
            self.out.roles[top] = Role::Definition;
            if is_record {
                self.fields_with_one_name(&written);
            }
            let name = self.leaf(written.name).expect("a name");
            if !names.insert((is_record, name)) {
                if !is_record {
                    later.push(written);
                }
                continue;
            }
            self.definitions.types.entry(name).or_insert(read.len());
            read.push(Definition {
                top,
                is_record,
                name,
                written,
            });
        }
        (read, later)
    }

    /// Reads the types that the records and enums hold (TYPE-09).
    pub(super) fn define_types(&mut self, (written, later): (Vec<Definition<'a>>, Vec<Written>)) {
        // Those of the library stand behind them.
        self.out.option = written.len();
        self.out.result = written.len() + 1;
        self.out.weekday = written.len() + 2;
        self.out.error = written.len() + 3;
        self.types_in_types(&written);
        for of in written {
            let number = self.out.types.len();
            let (mut twice, mut meant_elsewhere) = (Vec::new(), HashSet::new());
            let (names, parts) = match of.is_record {
                true => self.fields(&of.written, &mut twice),
                false => self.cases(number, &of.written, &mut meant_elsewhere),
            };
            self.out.types.push(Defined {
                node: Some(of.top),
                names: Arc::new(Names {
                    name: of.name.to_string(),
                    parts: names.into_iter().map(str::to_string).collect(),
                    of: Of::Named,
                }),
                parts,
                meant_elsewhere,
                twice,
                has_two: self.definitions.holes.get(of.name) == Some(&true),
            });
        }
        for (_, payload) in later.into_iter().flat_map(|of| of.parts) {
            for part in payload {
                self.type_of_a_payload(part);
            }
        }
        let of_the_library = |names, parts| Defined {
            node: None,
            names,
            parts,
            meant_elsewhere: HashSet::new(),
            twice: Vec::new(),
            has_two: false,
        };
        let of_an_option = vec![vec![Declared::Untyped], Vec::new()];
        let of_a_result = vec![vec![Declared::Untyped], vec![Declared::Untyped]];
        let of_a_weekday = vec![Vec::new(); WEEKDAYS.len()];
        for (names, cases) in [
            (library::names_of_an_option(), of_an_option),
            (library::names_of_a_result(), of_a_result),
            (library::names_of_a_weekday(), of_a_weekday),
        ] {
            let of = of_the_library(Arc::new(names), Parts::Enum(cases));
            self.out.types.push(of);
        }
        let fields = vec![Declared::String, Declared::Bool];
        let names = Arc::new(library::names_of_an_error());
        let of = of_the_library(names, Parts::Record(fields));
        self.out.types.push(of);
        for of in Spatial::ALL {
            let fields = match of {
                Spatial::Quat => vec![Declared::Float; 4],
                Spatial::Pose => vec![
                    Declared::Vector(Vector::VEC3),
                    Declared::Named(self.out.spatial(Spatial::Quat)),
                    Declared::Float,
                ],
                Spatial::Hit => vec![Declared::Vector(Vector::VEC2), Declared::Float],
                Spatial::Text => vec![Declared::Layout],
            };
            let of = of_the_library(of.names(), Parts::Record(fields));
            self.out.types.push(of);
        }
        for of in Input::ALL {
            let parts = match of {
                Input::NoteEvent => Parts::Enum(vec![
                    vec![Declared::Int, Declared::Float],
                    vec![Declared::Int],
                ]),
                Input::ControlChange => Parts::Record(vec![Declared::Int, Declared::Float]),
                Input::TouchPoint => {
                    Parts::Record(vec![Declared::Int, Declared::Vector(Vector::VEC2)])
                }
                Input::Body => {
                    let mut fields = vec![Declared::Vector(Vector::VEC3); 5];
                    fields[0] = Declared::Int;
                    Parts::Record(fields)
                }
            };
            self.out
                .types
                .push(of_the_library(Arc::new(of.names()), parts));
        }
        for of in Figured::ALL {
            let named = |of| Declared::Named(self.out.figured(of));
            let list = |of| Declared::List(Arc::new(of));
            let pose = || Declared::Named(self.out.spatial(Spatial::Pose));
            let fields = match of {
                Figured::Model => {
                    let color = Arc::new(Declared::Vector(Vector::COLOR));
                    vec![
                        list(named(Figured::Joint)),
                        list(named(Figured::Motion)),
                        list(named(Figured::Part)),
                        list(Declared::Raster(Dimensions::Two, color)),
                    ]
                }
                Figured::Joint => vec![Declared::String, Declared::Int, pose()],
                Figured::Motion => vec![Declared::String, Declared::Duration, list(list(pose()))],
                Figured::Part => vec![
                    Declared::Geometry(Geometry::Mesh, Arc::new(named(Figured::Corner))),
                    list(pose()),
                    Declared::Vector(Vector::COLOR),
                    Declared::Int,
                ],
                Figured::Corner => {
                    let mut fields = vec![Declared::Vector(Vector::VEC3); 2];
                    fields.push(Declared::Vector(Vector::VEC2));
                    fields.extend(vec![Declared::Int; 4]);
                    fields.extend(vec![Declared::Float; 4]);
                    fields
                }
            };
            let of = of_the_library(Arc::new(of.names()), Parts::Record(fields));
            self.out.types.push(of);
        }
        self.depth_of_types();
    }

    /// REC-17: the later ones of the fields with one name, also in the second of two records with one name.
    fn fields_with_one_name(&mut self, written: &Written) {
        let mut names = HashSet::new();
        for &(field, _) in &written.parts {
            if !names.insert(self.leaf(field)) {
                self.found("E-NAME-02", self.line(field));
            }
        }
    }

    /// The fields of a record: what a name means that two of them have, only the repair shows (REC-17,
    /// TYPE-33).
    fn fields(
        &mut self,
        written: &Written,
        twice: &mut Vec<(usize, Declared)>,
    ) -> (Vec<&'a str>, Parts) {
        let mut names: Vec<&'a str> = Vec::new();
        let mut types = Vec::new();
        for (field, of) in &written.parts {
            let name = self.leaf(*field).expect("a name");
            let of = self.type_at(of[0]);
            match names.iter().position(|&other| other == name) {
                Some(first) => {
                    let before = std::mem::replace(&mut types[first], Declared::Untyped);
                    twice.extend([(first, before), (first, of)]);
                }
                None => {
                    names.push(name);
                    types.push(of);
                }
            }
        }
        (names, Parts::Record(types))
    }

    /// The cases of an enum, each with what stands behind it; of two of one name the first with what stands behind the
    /// later one, and the later one with nothing.
    fn cases(
        &mut self,
        number: usize,
        written: &Written,
        meant_elsewhere: &mut HashSet<usize>,
    ) -> (Vec<&'a str>, Parts) {
        let names = written.parts.iter().map(|&(case, _)| self.leaf(case));
        let names: Vec<&'a str> = names.map(|name| name.expect("a leaf")).collect();
        let read = written.parts.iter().map(|(_, payload)| {
            let read = payload.iter().map(|&part| self.type_of_a_payload(part));
            Vec::from_iter(read)
        });
        let mut read: Vec<Vec<Declared>> = read.collect();
        let mut last = self.last_of_each_name(written);
        let mut payloads = vec![Vec::new(); names.len()];
        for (case, &name) in names.iter().enumerate() {
            let Some(last) = last.remove(name) else {
                continue;
            };
            payloads[case] = std::mem::take(&mut read[last]);
            match self.definitions.cases.entry(name) {
                Entry::Vacant(free) => _ = free.insert((number, case)),
                Entry::Occupied(_) => _ = meant_elsewhere.insert(case),
            }
        }
        (names, Parts::Enum(payloads))
    }

    /// The last case of each name in a definition: of two of one name only that one counts.
    pub(super) fn last_of_each_name(&self, written: &Written) -> HashMap<&'a str, usize> {
        let cases = written.parts.iter().enumerate();
        cases
            .filter_map(|(case, &(name, _))| Some((self.leaf(name)?, case)))
            .collect()
    }

    /// The type of a part of a payload, which is no field of a declaration (FN-27).
    fn type_of_a_payload(&mut self, part: usize) -> Declared {
        let part = self.payload_part(part);
        let of = self.type_at(part);
        if of.holds_a_function() {
            self.of_a_type("E-FUNKTION-02", self.line(part));
        }
        of
    }

    /// The type that stands at a node of a definition, with a finding where none does (TYPE-09).
    pub(super) fn type_at(&mut self, node: usize) -> Declared {
        let mut reading = Reading::default();
        let of = self.declared(node, 0, &mut reading);
        self.read_types(&reading);
        of
    }

    /// The type of a part of a payload: `(id StrokeId)` names its field, a type alone does not
    /// (ENUM-01, ENUM-03).
    pub(super) fn payload_part(&self, node: usize) -> usize {
        match self.call_of(node) {
            Some(&[name, of]) if self.leaf(name).is_some_and(leaf::begins_small) => of,
            _ => node,
        }
    }

    /// The names of records and enums that a written type holds other than in a list.
    fn held_by(&self, node: usize) -> Vec<&'a str> {
        let (mut todo, mut held) = (vec![node], Vec::new());
        while let Some(node) = todo.pop() {
            match self.name(node) {
                Some(name) if self.definitions.holes.contains_key(name) => {}
                Some(name) if self.definitions.types.contains_key(name) => held.push(name),
                None if self
                    .tree
                    .head(node)
                    .is_some_and(|head| HOLDERS.contains(&head)) =>
                {
                    todo.extend(&self.tree.children(node)[1..]);
                }
                _ => {}
            }
        }
        held
    }

    /// TYPE-11: a type that holds itself, not only in a list, is `E-TYP-15` at its definition.
    fn types_in_types(&mut self, written: &[Definition<'a>]) {
        let circles = self.in_circles(written, |_, _| true);
        // Of two cases with one name the model sees only the payload of the last.
        let last = self.in_circles(written, |of, part| {
            let name = |(name, _): &(usize, Vec<usize>)| self.leaf(*name);
            let mut later = of.written.parts[part + 1..].iter();
            of.is_record || later.all(|later| name(later) != name(&of.written.parts[part]))
        });
        let mut both = circles.iter().zip(&last);
        if let Some(unlike) = both.position(|(circle, last)| circle != last) {
            self.unstated_at(written[unlike].top, FAULT);
        }
        for (of, _) in written.iter().zip(circles).filter(|&(_, circle)| circle) {
            self.of_a_type("E-TYP-15", self.line(of.top));
        }
    }

    /// Whether each of these types holds itself, not only in a list, by the parts that count.
    fn in_circles(
        &self,
        written: &[Definition<'a>],
        counts: impl Fn(&Definition<'a>, usize) -> bool,
    ) -> Vec<bool> {
        let mut holds: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
        for is_record in [true, false] {
            for of in written.iter().filter(|of| of.is_record == is_record) {
                let parts = of.written.parts.iter().enumerate();
                let parts = parts.filter(|&(k, _)| counts(of, k));
                let types = parts.flat_map(|(_, (_, types))| types);
                let types = types.map(|&k| if is_record { k } else { self.payload_part(k) });
                holds.insert(of.name, types.flat_map(|k| self.held_by(k)).collect());
            }
        }
        let names: Vec<&str> = holds.keys().copied().collect();
        let number: HashMap<&str, usize> = names
            .iter()
            .enumerate()
            .map(|(k, &name)| (name, k))
            .collect();
        let edges: Vec<Vec<usize>> = names
            .iter()
            .map(|name| holds[name].iter().map(|held| number[held]).collect())
            .collect();
        let circles = circles(&edges);
        let written = written.iter();
        written
            .map(|of| circles[number[of.name]].is_some())
            .collect()
    }

    /// How deep the types hold one another, where none holds itself.
    fn depth_of_types(&mut self) {
        let types = self.out.types.iter();
        let holds: Vec<Vec<usize>> = types
            .map(|of| {
                let (mut held, mut todo) = (Vec::new(), Vec::from_iter(of.held()));
                while let Some(of) = todo.pop() {
                    match of {
                        Declared::Named(k) => held.push(*k),
                        Declared::Option(_) | Declared::Result(_) | Declared::Pair(_) => {
                            todo.extend(of.args());
                        }
                        _ => {}
                    }
                }
                held
            })
            .collect();
        // Each type once all it holds are known, the way down kept apart.
        let mut depth = vec![0; holds.len()];
        let mut is_open = vec![false; holds.len()];
        for start in 0..holds.len() {
            let mut path = vec![(start, 0)];
            while let Some((of, next)) = path.pop() {
                if depth[of] > 0 || next == 0 && std::mem::replace(&mut is_open[of], true) {
                    continue;
                }
                match holds[of].get(next) {
                    Some(&held) => path.extend([(of, next + 1), (held, 0)]),
                    None => {
                        let deepest = holds[of].iter().map(|&held| depth[held]).max();
                        depth[of] = 1 + deepest.unwrap_or(0);
                    }
                }
            }
        }
        if depth.iter().any(|&depth| depth > DEEPEST) {
            self.unstated(LARGE_TYPES);
        }
    }

    /// The number of the record of the library that has this name.
    pub(super) fn record_of_the_library(&self, name: &str) -> Option<usize> {
        let of_input = Input::record(name).map(|of| self.out.input(of));
        let of_a_figure = || Figured::named(name).map(|of| self.out.figured(of));
        let of_input = of_input.or_else(of_a_figure);
        of_input.or_else(|| Some(self.out.spatial(Spatial::named(name)?)))
    }

    /// A call whose head is the name of a record that is built in or of the library, built as one of the program's own
    /// (FAIL-17, POSE-25).
    pub(super) fn library_record(
        &mut self,
        node: usize,
        of: usize,
        children: &[usize],
        context: Context,
    ) {
        self.build(node, Builder { of, case: None }, &children[1..], context);
    }

    /// A call whose head is the name of a record or a case: it builds a value (REC-01, ENUM-05).
    pub(super) fn build(
        &mut self,
        node: usize,
        Builder { of, case }: Builder,
        args: &[usize],
        context: Context,
    ) {
        if let Some(case) = case {
            let parts = args.to_vec();
            self.out.roles[node] = Role::Case { of, case, parts };
            return self.children(node, args, context);
        }
        let (values, paired) = self.values(args);
        let defined = &self.out.types[of];
        let field = |word: Option<usize>| defined.field(&self.leaf(word?)?[1..]);
        let mut values: Vec<(Option<usize>, usize)> = values
            .into_iter()
            .map(|(word, value)| (field(word), value))
            .collect();
        let walked: Vec<usize> = values.iter().map(|&(_, value)| value).collect();
        // Every field at most once, in any order (REC-01, REC-07).
        let mut seen = HashSet::new();
        let mut fields = values.iter().map(|&(field, _)| field);
        let paired = paired && fields.all(|field| field.is_some_and(|f| seen.insert(f)));
        if paired {
            values.sort_unstable();
        }
        self.out.roles[node] = Role::Record { of, values, paired };
        self.children(node, &walked, context);
    }

    /// The values among these items, each with the keyword before it, and whether the items are
    /// pairs of a keyword and a value.
    fn values(&self, items: &[usize]) -> (Vec<(Option<usize>, usize)>, bool) {
        let words = items.iter().step_by(2);
        if items.len().is_multiple_of(2) && words.copied().all(|k| self.keyword(k).is_some()) {
            let pairs = items.chunks(2).map(|pair| (Some(pair[0]), pair[1]));
            return (pairs.collect(), true);
        }
        let mut values = Vec::new();
        let mut word = None;
        for &item in items {
            if self.keyword(item).is_some() {
                word = Some(item);
            } else {
                values.push((word.take(), item));
            }
        }
        (values, false)
    }

    /// `(with r :feld wert …)` (REC-09).
    pub(super) fn with_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some((&record, items)) = children[1..].split_first() else {
            self.out.roles[node] = Role::miscalled(&[]);
            return self.out.order.push(node);
        };
        let (values, paired) = self.values(items);
        let mut walked = vec![record];
        walked.extend(values.iter().map(|&(_, value)| value));
        self.out.roles[node] = Role::With {
            record,
            values,
            paired,
        };
        self.children(node, &walked, context);
    }
}
