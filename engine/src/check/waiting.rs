//! The checks that need a type which is not known yet: each waits until it is ([`Checker::soon`]), and
//! once something has fixed a type, those that wait for it run in the order in which they came.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::Checker;
use super::operators::Call;
use super::types::{Type, Types};
use crate::op::Op;

/// A check that may have to wait for a type.
#[derive(Clone)]
pub(super) enum Later<'a> {
    /// The field of a value.
    Field {
        of: Type,
        field: &'a str,
        node: usize,
        out: Type,
    },
    /// What a form chooses is no function (FN-29).
    Chosen {
        got: Type,
        node: usize,
    },
    /// No function lies in what is an element, or is held in a cell (FN-27); what the elements of the
    /// collection around it are.
    Held {
        got: Type,
        node: usize,
        element: Option<Type>,
    },
    /// A type variable stands for no function (FN-27).
    NoFunction {
        of: Type,
        node: usize,
    },
    /// A type needs an instance of an interface (IFACE-03).
    Needs {
        interface: usize,
        of: Type,
        node: usize,
    },
    /// The record that `with` changes.
    With {
        of: Type,
        node: usize,
    },
    /// `lerp` over a raster is of the library.
    Lerped {
        of: Type,
    },
    /// Every value fits a branch of a `match`, or of an `xfade` over these cases (MATCH-06).
    Covered {
        of: Type,
        cases: Option<Type>,
        node: usize,
    },
    /// A word in a pattern is no case of the type (MATCH-05).
    Word {
        of: Type,
        leaf: usize,
    },
    /// `<` and `=` at a type.
    Ordering {
        of: Type,
        node: usize,
    },
    Equality {
        of: Type,
        node: usize,
    },
    /// A call whose arguments must be known first.
    Computed {
        call: Call,
        out: Type,
    },
    /// The same with an own sign: a value of it has a type of the program (SIGN-05).
    Own {
        call: Call,
        out: Type,
    },
    /// What such a call gives is known before they are.
    Result {
        call: Call,
        out: Type,
    },
    /// The elements of a collection.
    Element {
        collection: Type,
        node: usize,
        out: Type,
    },
    /// The type of a collection, for an operation that gives another one of it.
    Same {
        collection: Type,
        node: usize,
        out: Type,
    },
    /// An aggregate with one argument more, which may be a delegate (COLL-47).
    Delegate {
        of: Type,
        node: usize,
    },
    /// What a `for-each` gives, over a first collection of this type.
    Each {
        first: Type,
        inner: Type,
        element: Type,
        out: Type,
        node: usize,
        last: usize,
    },
    /// A key (EACH-22).
    Key {
        of: Type,
        node: usize,
    },
    /// A pool holds values of a fixed size (COLL-15).
    FixedSize {
        of: Type,
        node: usize,
    },
    /// `hash` mixes the value (RAND-05).
    Mixed {
        of: Type,
        node: usize,
    },
    /// The value is a part of an `Id`.
    PartOfAnId {
        of: Type,
    },
    /// What a `readback` reads.
    ReadBack {
        read: Type,
        cell: Type,
    },
    /// The type of a form of rasters ([`super::texels`]).
    Raster {
        node: usize,
        out: Type,
    },
    /// An operator that computes over texels as over values.
    OverTexels {
        op: Op,
        args: Vec<(Type, usize)>,
        node: usize,
        out: Type,
    },
    /// A call of a definition that may be lifted.
    Lifted {
        node: usize,
        out: Type,
    },
    /// A raster holds this for each texel.
    Texel {
        of: Type,
    },
    /// A value at a port has the type of the port.
    AtAPort {
        want: Type,
        got: Type,
        node: usize,
    },
    /// What a `prev` writes into its cell.
    Cell {
        cell: Type,
        written: Type,
        target: usize,
    },
}

/// The checks that wait, by the order in which they came.
#[derive(Clone, Default)]
pub(super) struct Waiting<'a> {
    checks: BTreeMap<usize, Later<'a>>,
    next: usize,
    /// For each open type, the checks that wait for it.
    by: HashMap<u32, Vec<usize>>,
    /// The same of those that need nothing but this type: another open type in its place changes nothing.
    by_it_alone: HashMap<u32, Vec<usize>>,
    /// Those of which a type has changed since they were looked at.
    changed: BTreeSet<usize>,
}

impl Later<'_> {
    /// Whether the check always runs as soon as one type is known.
    fn needs_one_type(&self) -> bool {
        matches!(
            self,
            Later::Field { .. }
                | Later::Chosen { .. }
                | Later::NoFunction { .. }
                | Later::With { .. }
                | Later::Lerped { .. }
                | Later::Covered { .. }
                | Later::Word { .. }
                | Later::Ordering { .. }
                | Later::Equality { .. }
                | Later::Result { .. }
                | Later::Key { .. }
                | Later::FixedSize { .. }
                | Later::Mixed { .. }
                | Later::PartOfAnId { .. }
                | Later::ReadBack { .. }
        )
    }
}

impl<'a> Checker<'_, 'a> {
    /// The open types that a check waits for: none where it can run.
    fn waits_for(&mut self, check: &Later<'a>) -> Vec<u32> {
        // Until it is known at all, or known that it is a number.
        let root = |types: &mut Types, of: Type| {
            types.shorten(of);
            match types.now(of) {
                Type::Var(v) => vec![v],
                Type::Con(_) => Vec::new(),
            }
        };
        let plain = |types: &mut Types, of: Type| match types.is_plain(of) {
            true => root(types, of),
            false => Vec::new(),
        };
        match check {
            Later::Field { of, .. }
            | Later::Chosen { got: of, .. }
            | Later::NoFunction { of, .. }
            | Later::With { of, .. }
            | Later::Lerped { of }
            | Later::Covered { of, .. }
            | Later::Word { of, .. }
            | Later::Ordering { of, .. }
            | Later::Equality { of, .. }
            | Later::Result { out: of, .. }
            | Later::Key { of, .. }
            | Later::FixedSize { of, .. }
            | Later::Mixed { of, .. }
            | Later::PartOfAnId { of }
            | Later::ReadBack { read: of, .. } => root(&mut self.types, *of),
            Later::Element { collection: of, .. }
            | Later::Same { collection: of, .. }
            | Later::Delegate { of, .. }
            | Later::Texel { of } => plain(&mut self.types, *of),
            Later::Each { first, inner, .. } => {
                let mut waits = plain(&mut self.types, *inner);
                waits.extend(plain(&mut self.types, *first));
                waits
            }
            Later::Held { got, .. } => {
                match self.types.is_open(*got) || !self.types.has_function(*got) {
                    true => self.types.open(*got),
                    false => Vec::new(),
                }
            }
            Later::Needs { of, .. } => self.types.open(*of),
            Later::Computed { call, .. } => {
                let is_wrong = self.is_wrong_now(call);
                let is_plain = |&(of, _): &(Type, usize)| self.types.is_plain(of);
                if is_wrong || !call.args.iter().any(is_plain) {
                    return Vec::new();
                }
                let args = call.args.iter();
                args.flat_map(|&(of, _)| self.types.open(of)).collect()
            }
            Later::Own { call, .. } => self.own_waits_for(call),
            Later::Raster { node, .. } => {
                let needed = self.needed_of_a_raster(*node).into_iter();
                needed.flat_map(|of| plain(&mut self.types, of)).collect()
            }
            Later::OverTexels { args, .. } => {
                let args = args.iter();
                args.flat_map(|&(of, _)| plain(&mut self.types, of))
                    .collect()
            }
            Later::Lifted { node, .. } => {
                let args = self.args_of_a_call(*node).into_iter();
                args.flat_map(|of| plain(&mut self.types, of)).collect()
            }
            Later::AtAPort { .. } | Later::Cell { .. } => Vec::new(),
        }
    }

    /// A check runs now where the types that it needs are known, else once they are.
    pub(super) fn soon(&mut self, check: Later<'a>) {
        let waits = self.waits_for(&check);
        if waits.is_empty() {
            self.run(check);
        } else {
            let number = self.waiting.next;
            self.waiting.next += 1;
            self.waiting.checks.insert(number, check);
            self.wait(number, waits);
        }
    }

    fn wait(&mut self, check: usize, types: Vec<u32>) {
        let needs_one_type = match self.waiting.checks[&check] {
            Later::Held { got: of, .. } | Later::Needs { of, .. } => self.types.is_open(of),
            ref check => check.needs_one_type(),
        };
        let by = match needs_one_type {
            true => &mut self.waiting.by_it_alone,
            false => &mut self.waiting.by,
        };
        for of in types {
            let waits = by.entry(of).or_default();
            if waits.last() != Some(&check) {
                waits.push(check);
            }
        }
    }

    /// Notes the checks that wait for what has been fixed since.
    fn note_changes(&mut self) {
        for of in std::mem::take(&mut self.types.fixed) {
            if let Some(checks) = self.waiting.by.remove(&of) {
                self.waiting.changed.extend(checks);
            }
            let Some(mut checks) = self.waiting.by_it_alone.remove(&of) else {
                continue;
            };
            self.types.shorten(Type::Var(of));
            match self.types.now(Type::Var(of)) {
                Type::Var(other) => {
                    // The longer list takes the shorter one in.
                    let there = self.waiting.by_it_alone.entry(other).or_default();
                    if there.len() < checks.len() {
                        std::mem::swap(there, &mut checks);
                    }
                    there.append(&mut checks);
                }
                Type::Con(_) => self.waiting.changed.extend(checks),
            }
        }
        if std::mem::take(&mut self.types.let_go) {
            self.waiting.changed.extend(self.waiting.checks.keys());
        }
    }

    /// Runs the checks that wait until none of them gets further: over and over from the first to the
    /// last, those too that came meanwhile.
    pub(super) fn run_waiting(&mut self) {
        let mut from = 0;
        loop {
            self.note_changes();
            let Some(&number) = self.waiting.changed.range(from..).next() else {
                if from == 0 || self.types.is_large() {
                    return;
                }
                from = 0;
                continue;
            };
            self.waiting.changed.remove(&number);
            from = number + 1;
            let Some(check) = self.waiting.checks.get(&number).cloned() else {
                continue;
            };
            let waits = self.waits_for(&check);
            if waits.is_empty() {
                self.waiting.checks.remove(&number);
                self.run(check);
            } else {
                self.wait(number, waits);
            }
        }
    }

    pub(super) fn run(&mut self, check: Later<'a>) {
        match check {
            Later::Field {
                of,
                field,
                node,
                out,
            } => self.field(of, field, node, out),
            Later::Chosen { got, node } => {
                if self.types.is_function(got) {
                    self.report("E-FUNKTION-01", self.line(node));
                    self.give_up(&[got]);
                }
            }
            Later::Held { got, node, element } => self.held(got, node, element),
            Later::NoFunction { of, node } => {
                if self.types.is_function(of) {
                    self.report("E-FUNKTION-03", self.line(node));
                }
            }
            Later::Needs {
                interface,
                of,
                node,
            } => self.needs(interface, of, node),
            Later::With { of, node } => self.with_of(of, node),
            Later::Lerped { of } => self.over_a_raster(of),
            Later::Covered { of, cases, node } => self.covered(node, of, cases),
            Later::Word { of, leaf } => self.word(of, leaf),
            Later::Ordering { of, node } => self.ordering(of, node),
            Later::Equality { of, node } => self.equality(of, node),
            Later::Own { call, out } => self.own_sign(&call, out),
            Later::Computed { call, out } => self.computes(&call, out),
            Later::Result { call, out } => self.result(&call, out),
            Later::Element {
                collection,
                node,
                out,
            } => self.element(collection, node, out),
            Later::Same {
                collection,
                node,
                out,
            } => self.same(collection, node, out),
            Later::Delegate { of, node } => self.may_be_a_delegate(of, node),
            Later::Each {
                first,
                inner,
                element,
                out,
                node,
                last,
            } => self.each(first, inner, element, out, node, last),
            Later::Key { of, node } => self.key(of, node),
            Later::FixedSize { of, node } => self.fixed_size(of, node),
            Later::Mixed { of, node } => self.mixes(of, node),
            Later::PartOfAnId { of } => self.part_of_an_id(of),
            Later::ReadBack { read, cell } => self.read_back(read, cell),
            Later::Raster { node, out } => {
                let of = self.raster_form(node);
                self.becomes(of, out, node);
            }
            Later::OverTexels {
                op,
                args,
                node,
                out,
            } => {
                let of = self.over_texels(node, op, &args);
                self.becomes(of, out, node);
            }
            Later::Lifted { node, out } => {
                let of = self.may_be_lifted(node);
                self.becomes(of, out, node);
            }
            Later::Texel { of } => self.is_a_texel(of),
            Later::AtAPort { want, got, node } => self.at_a_port(want, got, node),
            Later::Cell {
                cell,
                written,
                target,
            } => self.fits_cell(cell, written, target),
        }
    }
}
