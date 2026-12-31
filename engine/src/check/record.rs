//! Records, enums and `with` (`56-records`).

use super::types::{ANY, Name, Type};
use super::{Checker, MISFIT};
use crate::library::{BuiltIn, ERR, SOME};
use crate::scope::{Declared, Parts};

impl<'t> Checker<'t, '_> {
    /// The types of the fields of a record.
    fn fields_of_type(&self, of: usize) -> Option<&'t [Declared]> {
        match &self.scoped.types[of].parts {
            Parts::Record(fields) => Some(fields),
            Parts::Enum(_) => None,
        }
    }

    /// The record of this name. A name with two definitions names both, a record and an enum, so that a value
    /// of the enum has the fields of the record beside the finding on the names (E-NAME-02). A record of the library
    /// keeps out of it.
    fn record_of(&self, of: usize) -> usize {
        let types = &self.scoped.types;
        let is_it = |&other: &usize| {
            let other = &types[other];
            let is_defined = other.node.is_some() && !other.is_an_enum();
            is_defined && other.names.name == types[of].names.name
        };
        match types[of].is_an_enum() {
            true => (0..types.len()).find(is_it).unwrap_or(of),
            false => of,
        }
    }

    /// The type of the field of this name in a record (REC-04).
    pub(super) fn field_of_a_record(&mut self, of: usize, name: &str) -> Option<Type> {
        let of = self.record_of(of);
        let number = self.scoped.types[of].field(name)?;
        let declared = &self.fields_of_type(of)?[number];
        Some(self.declared(declared))
    }

    /// The type of this field of a `Clip` that carries this (SCORE-03).
    fn field_of_a_clip(&mut self, what: Type, field: usize) -> Type {
        let fields = self.fields_of_type(self.scoped.clip());
        match &fields.expect("it is a record")[field] {
            Declared::Untyped => what,
            of => self.declared(of),
        }
    }

    /// The type of the field of this name in a `Clip` that carries this.
    pub(super) fn named_field_of_a_clip(&mut self, what: Type, name: &str) -> Option<Type> {
        let field = self.scoped.types[self.scoped.clip()].field(name)?;
        Some(self.field_of_a_clip(what, field))
    }

    /// A record is built by field names, every field once, also one with `:else` (REC-01, REC-02,
    /// REC-07): otherwise `E-TYP-04`. Each value has the type of its field (TYPE-05); a field of a type of
    /// a function is no data here (REC-03).
    pub(super) fn record(
        &mut self,
        id: usize,
        of: usize,
        values: &[(Option<usize>, usize)],
        paired: bool,
    ) -> Type {
        let fields = self.fields_of_type(of).expect("a record is built");
        let line = self.line(id);
        let carried = (of == self.scoped.clip()).then(|| self.types.var(line));
        let is_whole = paired && values.len() == fields.len();
        for &(field, value) in values {
            let given = self.typ(value);
            match field.filter(|_| paired) {
                Some(field) => {
                    let want = match carried {
                        Some(what) => self.field_of_a_clip(what, field),
                        None => self.declared(&fields[field]),
                    };
                    // What stands in a `Clip` that is not whole is like the parts of a form that is not written as it must be
                    // (FIND-12): its place fixes nothing there.
                    if carried.is_none() || is_whole || !self.types.fits(want, given) {
                        self.expect(want, given, value, MISFIT);
                    }
                }
                None => self.give_up(&[given]),
            }
        }
        if !is_whole {
            self.report("E-TYP-04", line);
            if carried.is_some() {
                self.unplaced.extend(values.iter().map(|&(_, value)| value));
            }
        }
        if let Some(what) = carried {
            return self
                .types
                .made(Name::Clip, &[if is_whole { what } else { ANY }]);
        }
        if fields.iter().any(Declared::holds_a_function) {
            self.report("E-FUNKTION-02", line);
        }
        self.types.atom(Name::Defined(of))
    }

    /// The payload of a case stands by position (ENUM-05), each part with its type (TYPE-05); otherwise
    /// `E-AUFRUF-02`.
    pub(super) fn case(&mut self, id: usize, of: usize, case: usize, parts: &[usize]) -> Type {
        let Parts::Enum(cases) = &self.scoped.types[of].parts else {
            unreachable!("a case is one of an enum")
        };
        let payload = &cases[case];
        let given: Vec<Type> = parts.iter().map(|&part| self.typ(part)).collect();
        if parts.len() != payload.len() {
            self.report("E-AUFRUF-02", self.line(id));
            self.give_up(&given);
        } else {
            for ((want, got), &part) in payload.iter().zip(given).zip(parts) {
                let want = self.declared(want);
                self.expect(want, got, part, MISFIT);
            }
        }
        self.types.atom(Name::Defined(of))
    }

    /// `(with r :field value …)` has the type of `r` (REC-09, REC-10).
    pub(super) fn with(&mut self, id: usize, record: usize) -> Type {
        let of = self.typ(record);
        let one = self.types.off_the_gpu(of);
        if self.types.is_open(one) && !self.types.is_number(one) {
            self.soon(super::Later::With { of, node: id });
            return of;
        }
        self.with_of(of, id)
    }

    /// The type of the record that `with` changes is known: each value has the type of its field; an
    /// unknown field or one twice is `E-TYP-04`. What it gives has the same type, and none where that is no
    /// record (TYPE-30).
    pub(super) fn with_of(&mut self, of: Type, node: usize) -> Type {
        let got = of;
        let crate::scope::Role::With {
            record,
            values,
            paired,
        } = &self.scoped.roles[node]
        else {
            unreachable!("only `with` waits so")
        };
        let given: Vec<Type> = values.iter().map(|&(_, value)| self.typ(value)).collect();
        let of = self.one_texel(of, *record);
        if self.types.is_any(of) || self.types.name(of) == Some(Name::New) {
            self.give_up(&given);
            return got;
        }
        let defined = match self.types.name(of) {
            Some(Name::Defined(of)) => {
                let of = self.record_of(of);
                self.fields_of_type(of).map(|fields| (of, fields))
            }
            Some(Name::Clip) => {
                let clip = self.scoped.clip();
                self.fields_of_type(clip).map(|fields| (clip, fields))
            }
            _ => None,
        };
        let Some((number, fields)) = defined else {
            let (line, _) = self.blamed(*record, MISFIT);
            self.report(MISFIT, line);
            self.give_up(&[of]);
            return ANY;
        };
        let mut numbers = Vec::new();
        for &(word, _) in values {
            let name = word.and_then(|word| self.tree.keyword(word));
            let field = name.and_then(|name| self.scoped.types[number].field(&name[1..]));
            numbers.extend(field.filter(|field| !numbers.contains(field)));
        }
        if !paired || numbers.len() != values.len() {
            self.report("E-TYP-04", self.line(node));
            self.give_up(&given);
            return got;
        }
        for ((field, got), &(_, value)) in numbers.into_iter().zip(given).zip(values) {
            let want = match self.types.name(of) {
                Some(Name::Clip) => self.field_of_a_clip(self.types.args(of)[0], field),
                _ => self.declared(&fields[field]),
            };
            self.expect(want, got, value, MISFIT);
        }
        got
    }

    /// The type of a case that a pattern names, and those of its payload.
    pub(super) fn payload(&mut self, of: usize, case: usize, line: u32) -> (Type, Vec<Type>) {
        if of == self.scoped.option {
            let held = self.types.var(line);
            let payload = Vec::from_iter((case == SOME).then_some(held));
            return (self.option(held), payload);
        }
        if of == self.scoped.built_in(BuiltIn::Result) {
            let [value, error] = [0; 2].map(|_| self.types.var(line));
            let held = if case == ERR { error } else { value };
            return (self.a_result(value, error), vec![held]);
        }
        if of == self.scoped.built_in(BuiltIn::Edit) {
            let what = self.types.var(line);
            let payload = self.payload_of_an_edit(case, what);
            return (self.types.made(Name::Edit, &[what]), payload);
        }
        let Parts::Enum(cases) = &self.scoped.types[of].parts else {
            return (ANY, Vec::new());
        };
        let payload = cases[case].iter().map(|part| self.declared(part));
        let payload = payload.collect();
        (self.types.atom(Name::Defined(of)), payload)
    }
}
