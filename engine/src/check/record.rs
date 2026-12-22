//! Records and enums (`56-records`): what builds a value of one, field paths and `with` (REC-01
//! to REC-04, REC-08 to REC-11, ENUM-05, TYPE-05), and which of them have `=` (IFACE-01).

use std::collections::HashSet;

use super::later::Later;
use super::types::{Number, Type};
use super::{Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN, within};
use crate::leaf::{self, Kind};
use crate::part::LIBRARY;
use crate::read::Item;
use crate::scope::{Declared, Defined, KEYWORD_AS_VALUE, Parts, RECORD_FINDINGS};

/// The values that a call gives to fields: the number of each field, or none where the type has no
/// such field or no keyword stands before the value.
type Values = [(Option<usize>, usize)];

/// Whether a type has `=`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Equality {
    Has,
    Lacks,
    /// It holds what is no type (TYPE-09).
    Unknown,
}

impl<'t> Checker<'t, '_> {
    pub(super) fn leaf(&self, node: usize) -> Option<&'t str> {
        match self.tree.nodes()[node].item {
            Item::Leaf(text) => Some(text),
            Item::Seq { .. } => None,
        }
    }

    fn defined(&self, of: usize) -> &'t Defined {
        &self.scoped.types[of]
    }

    /// What a value is that is built of others: it holds what stands in them.
    fn built(&mut self, of: usize, parts: impl Iterator<Item = usize>) -> Node {
        let mut node = Node {
            given: Given::Typed(Type::Defined(of)),
            ..UNSEEN
        };
        for part in parts {
            if self.known[part].tainted {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            node.take(self.known[part]);
        }
        node
    }

    /// Whether these expressions begin in this line, and every name in them.
    fn in_line(&self, line: u32, nodes: impl Iterator<Item = usize>) -> bool {
        let mut nodes = nodes;
        nodes.all(|k| self.line(k) == line && within(self.known[k].names, line))
    }

    /// The value of a record is built (REC-01): every field once, else `E-TYP-04` (REC-07), each
    /// with a value of its type (TYPE-05).
    pub(super) fn check_record(
        &mut self,
        id: usize,
        of: usize,
        values: &Values,
        complete: bool,
    ) -> Node {
        let line = self.line(id);
        let nodes = || values.iter().map(|&(_, value)| value);
        let node = self.built(of, nodes());
        let Parts::Record(fields) = &self.defined(of).parts else {
            unreachable!("a record")
        };
        if complete {
            self.values_of_fields(line, fields, values);
        } else {
            self.fault("E-TYP-04", line);
            self.beside_a_wrong_field(fields, values);
        }
        // REC-03: such a record is built in no expression.
        let function = fields.iter().any(|f| matches!(f, Declared::Function(_)));
        if function {
            self.fault("E-FUNKTION-02", line);
        }
        if (function || !complete) && !self.in_line(line, nodes()) {
            self.unstated(LINE_OF_A_FINDING);
        }
        node
    }

    /// Each value has the type of its field (TYPE-05), with a finding in the line of the value.
    fn values_of_fields(&mut self, line: u32, fields: &[Declared], values: &Values) {
        for &(field, value) in values {
            let declared = &fields[field.expect("a field")];
            if self.is_keyword(value) && *declared != Declared::Keyword {
                self.unstated(KEYWORD_AS_VALUE);
                continue;
            }
            self.part(line, value, declared);
        }
    }

    /// A value where a definition names its type.
    fn part(&mut self, line: u32, value: usize, declared: &Declared) {
        let of = self.known[value];
        let same_line = self.in_line(line, [value].into_iter());
        self.follows(of, declared);
        self.expected(self.line(value), of, declared, same_line);
    }

    /// Where a call does not name the fields as it must, no rule says whether a value of another
    /// type than its field is a finding too.
    fn beside_a_wrong_field(&mut self, fields: &[Declared], values: &Values) {
        for &(field, value) in values {
            let given = self.known[value].given.any_type();
            if let Some(t) = given {
                self.types.spoil(t);
            }
            let Some(declared) = field.and_then(|field| fields.get(field)) else {
                continue;
            };
            let wanted = self.declared(declared).given.any_type();
            if !self.alike(given, wanted) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
    }

    fn is_keyword(&self, node: usize) -> bool {
        self.leaf(node)
            .is_some_and(|text| leaf::kind(text) == Kind::Keyword)
    }

    /// A value of an enum is built (ENUM-05): the parts of its payload by position, else
    /// `E-AUFRUF-02`, each of its type (TYPE-05).
    pub(super) fn check_case(
        &mut self,
        id: usize,
        of: usize,
        case: usize,
        parts: &[usize],
    ) -> Node {
        let line = self.line(id);
        let node = self.built(of, parts.iter().copied());
        let Parts::Enum(cases) = &self.defined(of).parts else {
            unreachable!("an enum")
        };
        let payload = &cases[case];
        if parts.len() != payload.len() {
            self.fault("E-AUFRUF-02", line);
            if !self.in_line(line, parts.iter().copied()) {
                self.unstated(LINE_OF_A_FINDING);
            }
            return node;
        }
        // A keyword may be the value of a part, or the name of one that has none (ENUM-05).
        if parts.iter().any(|&k| self.is_keyword(k)) {
            self.unstated(KEYWORD_AS_VALUE);
        }
        for (&value, declared) in parts.iter().zip(payload) {
            self.part(line, value, declared);
        }
        node
    }

    /// `(with r :feld wert …)`: the type of `r`, a record (REC-09, REC-11).
    pub(super) fn check_with(
        &mut self,
        id: usize,
        record: usize,
        values: &Values,
        paired: bool,
    ) -> Node {
        let of = self.known[record];
        let mut node = Node { bare: false, ..of };
        if of.tainted {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        for &(_, value) in values {
            if self.known[value].tainted {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            node.take(self.known[value]);
        }
        match of.given {
            Given::Typed(of) => {
                if !self.with(id, of, record, values, paired) {
                    self.later.push(Later::With {
                        of,
                        id,
                        record,
                        values: values.to_vec(),
                        paired,
                    });
                }
            }
            other => {
                self.passed_over = true;
                // What is found at the values beside a record without a type, no rule says.
                if other.any_type().is_some() {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                self.beside_a_wrong_field(&[], values);
            }
        }
        node
    }

    /// What `with` over a value of this type is, once the type is known; whether it is.
    pub(super) fn with(
        &mut self,
        id: usize,
        of: Type,
        record: usize,
        values: &Values,
        paired: bool,
    ) -> bool {
        let line = self.line(id);
        let before = self.faults.len();
        match self.types.now(of) {
            Type::Var(_) => return false,
            Type::Defined(of) if let Parts::Record(fields) = &self.defined(of).parts => {
                let defined = self.defined(of);
                let numbered: Vec<(Option<usize>, usize)> = values
                    .iter()
                    .map(|&(word, value)| {
                        let field = word.and_then(|word| defined.field(&self.leaf(word)?[1..]));
                        (field, value)
                    })
                    .collect();
                let mut seen = HashSet::new();
                let known = |&(field, _): &(Option<usize>, usize)| {
                    field.is_some_and(|field| seen.insert(field))
                };
                if paired && numbered.iter().all(known) {
                    self.values_of_fields(line, fields, &numbered);
                    return true;
                }
                // REC-10: a field it does not have, or one twice.
                self.fault("E-TYP-04", line);
                self.beside_a_wrong_field(fields, &numbered);
            }
            _ => {
                self.fault("E-TYP-09", line);
                self.beside_a_wrong_field(&[], values);
            }
        }
        let nodes = values.iter().map(|&(_, value)| value).chain([record]);
        if self.faults.len() > before && !self.in_line(line, nodes) {
            self.unstated(LINE_OF_A_FINDING);
        }
        true
    }

    /// A field path on a value (LET-07, REC-04): the type of its last field.
    pub(super) fn check_path(&mut self, id: usize, mut node: Node) -> Node {
        let path = self.fields_of(id);
        node.given = match node.given {
            Given::Typed(of) => self.path(id, of, path),
            Given::Spoiled(of) => {
                if of.is_some() {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                Given::Spoiled(None)
            }
            Given::NoValue => Given::Spoiled(None),
        };
        let number = match node.given {
            Given::Typed(Type::Number(group)) => self.numbers.kind(group),
            _ => None,
        };
        // The definition of the record gives the type, not the expression of the name.
        Node {
            anchor: number,
            pointed: number == Some(Number::Float),
            named: false,
            chosen: false,
            renewed: false,
            tainted: false,
            ..node
        }
    }

    /// The names of the fields that a field path goes through.
    fn fields_of(&self, id: usize) -> Vec<&'t str> {
        let text = self.leaf(id).expect("a field path is a leaf");
        text.split('.').skip(1).collect()
    }

    /// The type at the end of a way through fields: `E-TYP-11` where a type on it has no such
    /// field (REC-04). It waits where a type is not known yet.
    fn path(&mut self, id: usize, mut of: Type, mut path: Vec<&'t str>) -> Given {
        path.reverse();
        while let Some(name) = path.pop() {
            match self.types.now(of) {
                Type::Var(_) => {
                    path.push(name);
                    path.reverse();
                    let result = self.types.var(self.line(id));
                    let left = path.len();
                    self.later.push(Later::Field {
                        of,
                        id,
                        left,
                        result,
                    });
                    return Given::Typed(result);
                }
                Type::Defined(record)
                    if let Some(field) = self.defined(record).field(name)
                        && let Parts::Record(fields) = &self.defined(record).parts =>
                {
                    match self.declared(&fields[field]).given {
                        Given::Typed(t) => of = t,
                        // Its definition has the finding (TYPE-09).
                        other => return other,
                    }
                }
                _ => {
                    self.fault("E-TYP-11", self.line(id));
                    return Given::Spoiled(None);
                }
            }
        }
        Given::Typed(of)
    }

    /// The rest of a field path, the last `left` fields of it, once the type before them is known;
    /// whether it is.
    pub(super) fn rest_of_a_path(
        &mut self,
        id: usize,
        of: Type,
        left: usize,
        result: Type,
    ) -> bool {
        if matches!(self.types.now(of), Type::Var(_)) {
            return false;
        }
        let path = self.fields_of(id);
        let path = path[path.len() - left..].to_vec();
        match self.path(id, of, path) {
            Given::Typed(t) => {
                // What the uses of the path need already is another type than the field has: at
                // which of them the finding stands, no rule says.
                if !self.unify(result, t) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
            _ => self.types.spoil(result),
        }
        true
    }

    /// `=` or `<` over two values of a record or an enum: without `=`, `E-TYP-12` (IFACE-01).
    pub(super) fn compared_values(&mut self, of: usize, less: bool, line: u32) {
        match self.equality(of) {
            // What `<` does at another type than a number, only the library says.
            _ if less => self.open = Some(LIBRARY),
            Equality::Has => {}
            Equality::Lacks => self.fault("E-TYP-12", line),
            Equality::Unknown => self.unstated(RECORD_FINDINGS),
        }
    }

    /// Whether the values of a record or an enum compare with `=`: those of an enum where every
    /// part of every payload does, also where it holds itself (IFACE-01); a record has it only by
    /// `derive`.
    fn equality(&self, of: usize) -> Equality {
        let mut seen = HashSet::from([of]);
        let mut todo = vec![of];
        let mut unknown = false;
        while let Some(of) = todo.pop() {
            let Parts::Enum(cases) = &self.defined(of).parts else {
                return Equality::Lacks;
            };
            for part in cases.iter().flatten() {
                match part {
                    Declared::Function(_) => return Equality::Lacks,
                    Declared::Named(of) if seen.insert(*of) => todo.push(*of),
                    Declared::Untyped => unknown = true,
                    _ => {}
                }
            }
        }
        match unknown {
            true => Equality::Unknown,
            false => Equality::Has,
        }
    }
}
