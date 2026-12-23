//! Records and enums (`56-records`): their definitions, the calls that build a value of one, and
//! `with` (REC-01 to REC-15, ENUM-01 to ENUM-05, TYPE-09 to TYPE-11, MOD-17, MOD-18, MOD-30,
//! MOD-31).
//!
//! The reasons to stop here:
//!
//! - [`RECORD_FINDINGS`]: what the checker reports on a record, an enum, a `match` or an interface,
//!   or what it means, where no rule says so (#456).
//! - [`NAMES`]: how many findings a name of a type or a case has that is wrong in two ways, or that
//!   is defined more than twice (#357).
//! - [`part::FAULT`]: what the first of two cases of one name holds, or the second of two records or
//!   two enums, which the model does not look at (#471).
//! - [`KEYWORD_AS_VALUE`]: a keyword where a field of another type or a part of a payload takes its
//!   value. The model does not look at the type of the first (TYPE-05), and reports the second
//!   whatever the type of the part is (#457).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::defop::{Header, Reading};
use super::interface::WrittenInterface;
use super::names::circles;
use super::{CORE_FORMS, Context, Declared, LETTERS, NAMES, Role, Scoped, Walk, finding};
use crate::check::{LARGE_TYPES, LINE_OF_A_FINDING};
use crate::column::Names;
use crate::leaf::{self, Initial, Kind};
use crate::module::{self, Modules};
use crate::part;
use crate::port::TYPE_AT_A_PORT;
use crate::read::{Bracket, Item, Tree};

/// The reason to stop where no rule says what the checker reports on a record, an enum, a `match`
/// or an interface, or what it means.
pub(crate) const RECORD_FINDINGS: &str = "findings on records, match and interfaces";

/// The reason to stop at a keyword where a field or a part of a payload takes its value.
pub(crate) const KEYWORD_AS_VALUE: &str = "keyword as the value of a field";

/// The reason to stop at a record with two fields of one name: the question NR-94 asks it.
const FIELD_TWICE: &str = "NR-94";

/// The reason to stop where the name of a record stands without its brackets: the question NR-90
/// asks what it means.
const BARE_RECORD: &str = "NR-90";

/// How deep types may hold one another before the engine stops, so that no walk over a value is
/// deep.
const DEEPEST: usize = 64;

/// The names of the built-in types and cases that no type and no case of a program has (MOD-31).
const BUILT_IN: [&str; 15] = [
    "Int", "Float", "Bool", "String", "Keyword", "Unit", "Id", "List", "Fn", "Events", "Option",
    "Ok", "Err", "Some", "None",
];

/// A record or an enum that the program defines. Its name holds in the whole program (REC-14).
#[derive(Debug)]
pub(crate) struct Defined {
    pub(crate) node: usize,
    /// Its name, and those of its fields or its cases.
    pub(crate) names: Rc<Names>,
    pub(crate) parts: Parts,
    /// The first `(derive Eq …)` for it (IFACE-14).
    pub(crate) derived: Option<usize>,
}

/// Whether a type has `=`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Equality {
    Has,
    Lacks,
    /// It holds a list, and what two lists are to each other only the library says.
    OfTheLibrary,
    /// It holds what is no type (TYPE-09).
    Unknown,
}

impl Scoped {
    /// Whether the values of a type compare with `=` (IFACE-01).
    pub(crate) fn has_equality(&self, of: &Declared) -> Equality {
        match of {
            Declared::Int
            | Declared::Float
            | Declared::Bool
            | Declared::String
            | Declared::Keyword
            | Declared::ShowTime
            | Declared::Duration
            | Declared::Id => Equality::Has,
            Declared::Named(of) => self.equalities[*of],
            // IFACE-12, FN-27.
            Declared::Unit | Declared::Function(_) => Equality::Lacks,
            // What `=` does at a type variable, NR-95 asks.
            Declared::Untyped | Declared::Variable(_) => Equality::Unknown,
            Declared::List(_) => Equality::OfTheLibrary,
        }
    }

    /// Finds out which types have `=`, once every `derive` is read: an enum where every part of
    /// every payload does, also where it holds itself (IFACE-01, IFACE-08); a record after
    /// `(derive Eq …)`, which has the finding where a field lacks `=` (IFACE-14).
    pub(super) fn find_equalities(&mut self) {
        self.equalities = vec![Equality::Has; self.types.len()];
        // For each type the enums that hold it.
        let mut holders = vec![Vec::new(); self.types.len()];
        let mut found = Vec::new();
        for (of, defined) in self.types.iter().enumerate() {
            match &defined.parts {
                Parts::Record(_) if defined.derived.is_none() => found.push((of, Equality::Lacks)),
                Parts::Record(_) => {}
                Parts::Enum(cases) => {
                    for held in cases.iter().flatten() {
                        match held {
                            Declared::Named(held) => holders[*held].push(of),
                            other => found.push((of, self.has_equality(other))),
                        }
                    }
                }
            }
        }
        // One part that lacks it counts more than one that is unknown.
        for equality in [Equality::Unknown, Equality::OfTheLibrary, Equality::Lacks] {
            let mut todo: Vec<usize> = found
                .iter()
                .filter_map(|&(of, found)| (found == equality).then_some(of))
                .collect();
            while let Some(of) = todo.pop() {
                if self.equalities[of] != equality {
                    self.equalities[of] = equality;
                    todo.extend(&holders[of]);
                }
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

impl Defined {
    /// The types that a value of it can hold.
    pub(crate) fn held(&self) -> impl Iterator<Item = &Declared> {
        let (fields, cases) = match &self.parts {
            Parts::Record(fields) => (&fields[..], &[][..]),
            Parts::Enum(cases) => (&[][..], &cases[..]),
        };
        fields.iter().chain(cases.iter().flatten())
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
            self.leaf(case)?;
            cases.push((case, payload.to_vec()));
        }
        Some(Written { name, parts: cases })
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

impl Scoped {
    /// The definitions of these records and enums and of all that they name, each as every version
    /// of the program writes it that has the same; and each name with the number of its module, by
    /// which the model tells the values apart.
    pub(crate) fn definitions(
        &self,
        tree: &Tree<'_>,
        modules: &Modules,
        of: &[usize],
    ) -> BTreeSet<String> {
        let (mut todo, mut seen) = (of.to_vec(), HashSet::new());
        let mut out = BTreeSet::new();
        while let Some(of) = todo.pop() {
            if !seen.insert(of) {
                continue;
            }
            let node = self.types[of].node;
            out.insert(self.types[of].names.name.clone());
            // A type variable is none of the names that a module defines.
            out.insert(tree.text_as(node, |_, word| match leaf::initial(word) {
                Initial::Small => module::without_a_number(word),
                _ => modules.told(word),
            }));
            for k in node..self.ends[node] {
                let named = |name| self.types.iter().position(|of| of.names.name == name);
                todo.extend(tree.leaf(k).and_then(named));
            }
        }
        out
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// The records and enums on the top level: their names hold everywhere, before the walk begins.
    pub(super) fn define_types(&mut self) {
        let tree = self.tree;
        let mut written = Vec::new();
        for &top in tree.tops() {
            let Item::Seq {
                bracket: Bracket::Round,
                children,
            } = &tree.nodes()[top].item
            else {
                continue;
            };
            let head = children.first().and_then(|&k| self.leaf(k));
            let parts = match head {
                Some("defrecord") => self.tree.record_parts(children),
                Some("defenum") => self.tree.enum_parts(children),
                _ => continue,
            };
            match parts {
                Some(parts) => written.push((top, head == Some("defrecord"), parts)),
                None => {
                    self.out.unread.insert(top);
                    self.unread.insert(top, Header::Wrong(self.line(top)));
                    self.names_in_a_wrong_form(children);
                }
            }
        }
        let interfaces = self.written_interfaces();
        self.name_types(&written, &interfaces);
        let mut names = HashSet::new();
        for (top, is_record, parts) in &written {
            let first = names.insert((*is_record, self.leaf(parts.name)));
            self.hold(*top, *is_record, parts, first);
        }
        for interface in interfaces {
            self.define_interface(interface);
        }
        self.define_lerp();
        self.types_in_types();
    }

    pub(super) fn keyword(&self, node: usize) -> Option<&'a str> {
        self.tree.keyword(node)
    }

    /// What stands in a round bracket that is not empty.
    pub(super) fn call_of(&self, node: usize) -> Option<&'t [usize]> {
        self.tree.call_of(node)
    }

    /// Whether the names in a definition that is not written as one have findings, too, no rule
    /// says.
    pub(super) fn names_in_a_wrong_form(&mut self, children: &[usize]) {
        let named = children.iter().skip(1).filter_map(|&item| {
            let head = self.call_of(item).and_then(|call| call.first().copied());
            head.or((item == children[1]).then_some(item))
        });
        let small = |node: usize| {
            self.name(node)
                .is_some_and(|text| leaf::initial(text) != Initial::Capital)
        };
        // The name of a field begins small.
        let is_enum = self.leaf(children[0]) == Some("defenum");
        let mut heads = named.filter(|&node| is_enum || Some(&node) == children.get(1));
        if heads.any(small) {
            self.unstated(RECORD_FINDINGS);
        }
    }

    /// Gives each type, each case and each interface its name, with the findings on them (REC-13,
    /// REC-14, MOD-17, MOD-18, MOD-31).
    fn name_types(
        &mut self,
        written: &[(usize, bool, Written)],
        interfaces: &[WrittenInterface<'a>],
    ) {
        // The leaf of each name and its definition.
        let mut namings = Vec::new();
        for (index, (top, is_record, parts)) in written.iter().enumerate() {
            let text = self.leaf(parts.name).expect("a name");
            namings.push((parts.name, *top));
            let mut texts = HashSet::new();
            let twice = *is_record && {
                let mut fields = parts
                    .parts
                    .iter()
                    .filter_map(|&(field, _)| self.leaf(field));
                fields.any(|field| !texts.insert(field))
            };
            if twice {
                self.out.boxed = Some(FIELD_TWICE);
            }
            let of = if twice { Err(FIELD_TWICE) } else { Ok(index) };
            self.types.entry(text).or_insert(of);
            let builder = |case| of.map(|of| Builder { of, case });
            if *is_record {
                self.builders.entry(text).or_insert(builder(None));
                continue;
            }
            for (number, &(case, _)) in parts.parts.iter().enumerate() {
                let text = self.leaf(case).expect("a leaf");
                self.builders.entry(text).or_insert(builder(Some(number)));
                namings.push((case, *top));
            }
        }
        namings.extend(interfaces.iter().map(|of| (of.name, of.definition)));
        // How often each name came before, and the leaf where it came first.
        let mut earlier: HashMap<&str, (usize, usize)> = HashMap::new();
        let mut small = HashSet::new();
        for (name, top) in namings {
            let text = self.leaf(name).expect("a leaf");
            let mut found = Vec::new();
            if leaf::kind(text) != Kind::Name || ["Op", "Seq"].contains(&text) {
                // What a case is whose first leaf is no name, no rule says, nor whether `Op`
                // and `Seq` are names of a built-in type.
                self.unstated(RECORD_FINDINGS);
            } else if leaf::initial(text) == Initial::Unsaid {
                self.unstated(LETTERS);
            } else if leaf::initial(text) != Initial::Capital {
                // REC-13: each such name has its finding, also two in one line.
                let line = self.line(name);
                if small.insert(line) {
                    found.push("E-NAME-04");
                } else {
                    self.out.repeated.push(finding("E-NAME-04", line));
                }
            }
            if CORE_FORMS.contains(&text) {
                found.push("E-NAME-04");
            }
            let (before, first) = earlier.entry(text).or_insert((0, name));
            // Whichever of the two is a case or a type, one of the three rules speaks.
            if *before > 0 {
                found.push("E-NAME-02");
                // An interface comes after the types here. Where it stands before one in the text,
                // no rule says at which of the two the finding is.
                if name < *first && self.line(name) != self.line(*first) {
                    self.out.unstated.get_or_insert(RECORD_FINDINGS);
                }
            }
            if *before > 1 {
                self.unstated(NAMES);
            }
            *before += 1;
            if BUILT_IN.contains(&module::written(text)) {
                found.push("E-NAME-02");
            }
            if found.contains(&"E-NAME-02") {
                // Which of the two a use means, no rule says.
                self.builders.insert(text, Err(NAMES));
                self.types.insert(text, Err(NAMES));
            }
            for code in found {
                self.at_the_definition(code, name, top);
            }
        }
    }

    /// Reads the types that a record or an enum holds, and whether it is the first of its name.
    fn hold(&mut self, top: usize, is_record: bool, written: &Written, first: bool) {
        let mut cases = Vec::new();
        for (_, types) in &written.parts {
            let mut payload = Vec::new();
            for &node in types {
                let node = match is_record {
                    true => node,
                    false => self.payload_part(node),
                };
                let of = self.type_at(node, top);
                // FN-27: a payload is no field of a declaration.
                if !is_record && matches!(of.innermost(), Declared::Function(_)) {
                    self.at_the_definition("E-FUNKTION-02", node, top);
                }
                payload.push(of);
            }
            cases.push(payload);
        }
        // A function, the type itself, a list or what is no type is a finding or can lead to one
        // (FN-27, TYPE-09, TYPE-11, COLL-15). Of two records or two enums of one name (REC-14) the
        // model looks at the first only, of two cases of one name at the later one.
        let mut later = HashSet::new();
        for (&(name, _), payload) in written.parts.iter().zip(&cases).rev() {
            let plain =
                |of: &Declared| matches!(of, Declared::Int | Declared::Float | Declared::Bool);
            let is_seen = first && (is_record || later.insert(self.leaf(name)));
            if !is_seen && !payload.iter().all(plain) {
                self.unstated(part::FAULT);
            }
        }
        self.out.roles[top] = Role::Definition;
        let texts = written.parts.iter().map(|&(name, _)| self.leaf(name));
        let parts = texts.flatten().map(str::to_string).collect();
        let name = self.leaf(written.name).expect("a name").to_string();
        self.out.types.push(Defined {
            node: top,
            names: Rc::new(Names {
                name,
                parts,
                of_a_vector: false,
            }),
            parts: match is_record {
                true => Parts::Record(cases.into_iter().flatten().collect()),
                false => Parts::Enum(cases),
            },
            derived: None,
        });
    }

    /// The type that stands at a node of a definition, with a finding where none does (TYPE-09).
    pub(super) fn type_at(&mut self, node: usize, top: usize) -> Declared {
        let mut reading = Reading::default();
        let of = self.declared(node, 0, &mut reading);
        for node in reading.wrong {
            self.at_the_definition("E-TYP-03", node, top);
        }
        of.unwrap_or_else(|part| {
            self.unread.insert(top, Header::Lacks(part));
            Declared::Untyped
        })
    }

    /// The type of a part of a payload: `(id StrokeId)` names its field, a type alone does not
    /// (ENUM-01, ENUM-03).
    fn payload_part(&mut self, node: usize) -> usize {
        let Some(&[name, of]) = self.call_of(node) else {
            return node;
        };
        let text = self.leaf(name).unwrap_or("");
        if !text.starts_with(char::is_lowercase) {
            return node;
        }
        // What a field path or a word such as `true` names there, no rule says.
        if leaf::kind(text) != Kind::Name {
            self.unstated(RECORD_FINDINGS);
        }
        of
    }

    /// A finding at a node of a definition. No rule names its line where that is another one than
    /// that of the definition.
    pub(super) fn at_the_definition(&mut self, code: &str, node: usize, top: usize) {
        let line = self.line(node);
        if line != self.line(top) {
            self.unstated(LINE_OF_A_FINDING);
        }
        self.out.findings.push(finding(code, line));
    }

    /// TYPE-11: a type that holds itself directly is `E-TYP-15` at its definition. Without one,
    /// how deep the types hold one another.
    fn types_in_types(&mut self) {
        let types = &self.out.types;
        let holds: Vec<Vec<usize>> = types
            .iter()
            .map(|of| {
                let held = of.held().filter_map(|held| match held {
                    Declared::Named(k) => Some(*k),
                    _ => None,
                });
                held.collect()
            })
            .collect();
        let circle = circles(&holds);
        let mut found = Vec::new();
        for (of, on_circle) in types.iter().zip(&circle) {
            if on_circle.is_some() {
                found.push(finding("E-TYP-15", self.line(of.node)));
            }
        }
        if !found.is_empty() {
            self.out.findings.append(&mut found);
            return;
        }
        // Each type once all it holds are known, the way down kept apart.
        let mut depth = vec![0; holds.len()];
        for start in 0..holds.len() {
            let mut path = vec![(start, 0)];
            while let Some((of, next)) = path.pop() {
                if depth[of] > 0 {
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

    /// A definition the walk meets: on the top level it is read already (REC-12).
    pub(super) fn type_definition(&mut self, node: usize) -> Result<(), &'static str> {
        if self.tree.tops().binary_search(&node).is_err() {
            self.broken(node, "E-FORM-04");
            return Ok(());
        }
        match self.unread.get(&node) {
            None => Ok(()),
            Some(&Header::Lacks(part)) => Err(part),
            Some(_) => {
                self.broken(node, "E-FORM-03");
                Ok(())
            }
        }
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
            self.children(node, args, context);
            return;
        }
        let (values, paired) = self.values(args);
        let defined = &self.out.types[of];
        let field = |word: Option<usize>| defined.field(&self.leaf(word?)?[1..]);
        let mut values: Vec<(Option<usize>, usize)> = values
            .into_iter()
            .map(|(word, value)| (field(word), value))
            .collect();
        let walked: Vec<usize> = values.iter().map(|&(_, value)| value).collect();
        // Every field once, in any order (REC-01, REC-07).
        let mut seen = HashSet::new();
        let complete = paired
            && values
                .iter()
                .all(|&(field, _)| field.is_some_and(|f| seen.insert(f)))
            && seen.len() == defined.names.parts.len();
        if complete {
            values.sort_unstable();
        }
        self.out.roles[node] = Role::Record {
            of,
            values,
            complete,
        };
        self.children(node, &walked, context);
    }

    /// How many parts the payload of the case has that it builds; none for a record.
    pub(super) fn payload(&self, builder: Builder) -> Option<usize> {
        match &self.out.types[builder.of].parts {
            Parts::Enum(cases) => Some(cases[builder.case?].len()),
            Parts::Record(_) => None,
        }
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
            self.broken(node, "E-AUFRUF-01");
            return;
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

    /// The name of a record or a case without its brackets (ENUM-02).
    pub(super) fn bare_builder(
        &mut self,
        node: usize,
        builder: Builder,
        is_path: bool,
    ) -> Result<(), &'static str> {
        if builder.case.is_none() {
            return Err(BARE_RECORD);
        }
        // What a field path on the name of a case means, no rule says.
        if is_path {
            return Err(RECORD_FINDINGS);
        }
        // The model does not type what stands under `:init` in the head of an island, and finds
        // nothing there.
        if self.out.is_in_a_head(node) {
            return Err(TYPE_AT_A_PORT);
        }
        self.broken(node, "E-AUFRUF-02");
        Ok(())
    }
}
