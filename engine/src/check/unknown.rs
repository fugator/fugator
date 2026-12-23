//! The type of what nobody knows ([`Type::Unknown`]): of what the walk passed over
//! (`scope/unknown.rs`) and of what comes out of it. It fits every place, also through a name
//! (TYPE-06), and an operator over it is not checked and gives a value of that type (TYPE-07).
//! A value whose type nothing but it fixes is no `E-TYP-01` (TYPE-13).
//!
//! What it leaves of a type that is open where the two meet, no rule says (#447): the parameter of
//! a `fn` that is called with a hole and with a `true`, a number behind a name in one branch of an
//! `if` whose other branch is a hole, that `if` itself, the elements of a list with a hole in it,
//! what a type variable stands for that a hole and a value bring. So such a program is checked in two
//! readings: in [`Reading::Least`] what meets the unknown type is unknown itself and gives no
//! finding any more, in [`Reading::Most`] the unknown type fixes nothing, and everything else that
//! fixes the type counts. The engine gives the findings only where both readings have the same
//! ones; else it stops for [`BESIDE_UNKNOWN`].

use std::collections::HashSet;

use super::types::{Number, ShapeKind, Type};
use super::{Checked, Checker, Given, Node, UNSEEN};

/// The reason to stop where no rule says what a type has become beside one that nobody knows.
pub(super) const BESIDE_UNKNOWN: &str = "types beside an unknown part";

/// What becomes of an open type that meets the unknown one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Reading {
    /// It is unknown itself.
    #[default]
    Least,
    /// It stays open for what else fixes it.
    Most,
}

impl Checker<'_, '_> {
    /// What a type stands for, as far as it is known. A number that met the unknown type is
    /// unknown in [`Reading::Least`].
    pub(super) fn seen(&mut self, t: Type) -> Type {
        match self.types.now(t) {
            Type::Number(group) if self.numbers.kind(group) == Some(Number::Unknown) => {
                Type::Unknown
            }
            t => t,
        }
    }

    /// The unknown type meets another one, which it fits.
    pub(super) fn meet_unknown(&mut self, t: Type) {
        let mut seen = HashSet::new();
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            self.types.visited += 1;
            match self.types.now(t) {
                Type::Var(v) => {
                    self.apart_in_readings = true;
                    match self.reading {
                        Reading::Least => self.types.vars[v].bound = Some(Type::Unknown),
                        Reading::Most => self.types.vars[v].met = true,
                    }
                }
                Type::Number(group) if self.numbers.kind(group).is_none() => {
                    self.apart_in_readings = true;
                    if self.reading == Reading::Least {
                        let root = self.numbers.root(group);
                        self.numbers.fixed[root] = Some(Number::Unknown);
                    }
                }
                Type::Made(shape) if seen.insert(shape) => {
                    self.types.lost.insert(shape);
                    todo.extend(&self.types.shapes[shape].parts);
                }
                _ => {}
            }
        }
    }

    /// The type of an argument, which it has from a name, comes to this parameter. In the model the
    /// type of a name's use is open until the end, so an unknown argument beside it may come first.
    pub(super) fn brings(&mut self, parameter: Type) {
        if let Type::Var(v) = self.types.now(parameter) {
            self.types.vars[v].brought = true;
        }
    }

    /// The same for a value that goes into a function again and again: its type, for this use alone.
    pub(super) fn brought(&mut self, value: Node) -> Node {
        let Given::Typed(of) = value.given else {
            return value;
        };
        // What goes from one such form into the next is one value.
        let again = matches!(of, Type::Var(v) if self.types.vars[v].brought);
        if again || !(value.named || value.applied) {
            return value;
        }
        let Type::Var(v) = self.types.var(0) else {
            unreachable!("a new variable")
        };
        self.types.vars[v].bound = Some(of);
        self.types.vars[v].brought = true;
        Node {
            given: Given::Typed(Type::Var(v)),
            ..value
        }
    }

    /// Whether an argument of this type, of `+ - * /`, is unknown because the value of the call has
    /// turned out so and nothing but a name has brought the argument.
    pub(super) fn brought_to_unknown(&mut self, argument: Type, result: Type) -> bool {
        let mut at = argument;
        while let Type::Var(v) = at
            && let Some(next) = self.types.vars[v].bound
        {
            if self.types.vars[v].brought && self.seen(result) == Type::Unknown {
                self.apart_in_readings = true;
                return self.reading == Reading::Least;
            }
            at = next;
        }
        false
    }

    /// Where one of these types is unknown and the other one that of such a parameter or value,
    /// that one is unknown in [`Reading::Least`].
    pub(super) fn brought_beside_unknown(&mut self, a: Type, b: Type) {
        let mut at = match (self.seen(a), self.seen(b)) {
            (Type::Unknown, of) if of != Type::Unknown => b,
            (of, Type::Unknown) if of != Type::Unknown => a,
            _ => return,
        };
        while let Type::Var(v) = at
            && let Some(next) = self.types.vars[v].bound
        {
            if self.types.vars[v].brought {
                self.apart_in_readings = true;
                if self.reading == Reading::Least {
                    self.meet_unknown(next);
                    self.types.vars[v].bound = Some(Type::Unknown);
                    return;
                }
            }
            at = next;
        }
    }

    /// Where one of two values that meet has a finding and the other one is unknown, the finding may
    /// not stay if it is on a number that nothing has fixed ([`Checker::named_unknown`]).
    pub(super) fn meet_flawed(&mut self, a: Given, b: Given) {
        if let (Given::Typed(Type::Unknown), Given::Spoiled(Some(of)))
        | (Given::Spoiled(Some(of)), Given::Typed(Type::Unknown)) = (a, b)
        {
            self.meet_unknown(of);
        }
    }

    /// The same for what an operation gives a function, and for what it takes from it.
    pub(super) fn delegate_flawed(&mut self, params: &[Given], result: Given, function: Type) {
        let taken = self.types.as_function(function);
        let taken = taken.map(|(params, result)| params.iter().copied().chain([result]).collect());
        let taken: Vec<Type> = match function {
            Type::Unknown => vec![Type::Unknown; params.len() + 1],
            _ => taken.unwrap_or_default(),
        };
        for (&given, of) in params.iter().chain([&result]).zip(taken) {
            let of = self.seen(of);
            self.meet_flawed(given, Given::Typed(of));
        }
    }

    /// A call of an operator with an argument of the unknown type is not checked and gives a value
    /// of that type (TYPE-07). It fixes no argument that is open; whether one that stays so is an
    /// `E-TYP-01` beside a hole, no rule says.
    pub(super) fn over_unknown(&mut self, args: &[Type]) -> Given {
        for &arg in args {
            if let Type::Var(v) = self.types.now(arg) {
                self.types.vars[v].beside = true;
            }
        }
        Given::Typed(Type::Unknown)
    }

    /// The same, where what gave the value of the call is known only now: its place may expect a
    /// type already that no operator gives.
    pub(super) fn turned_out_unknown(&mut self, args: &[Type], result: Type, line: u32) {
        self.over_unknown(args);
        match self.seen(result) {
            Type::Var(v) => {
                // It is that of an argument, too.
                if self.types.vars[v].beside {
                    self.unstated(BESIDE_UNKNOWN);
                }
                self.types.vars[v].bound = Some(Type::Unknown);
            }
            Type::Number(_) | Type::Unknown => {}
            _ => {
                self.apart_in_readings = true;
                if self.reading == Reading::Most {
                    self.fault("E-TYP-09", line);
                }
            }
        }
    }

    /// Whether a `cycle` with an argument that turned out unknown is not checked (TYPE-07). What it
    /// gives is a `Float` whatever its arguments are, and the other argument still has to fit
    /// (TIME-12); this counts in [`Reading::Most`].
    pub(super) fn cycle_is_unknown(&mut self) -> bool {
        self.apart_in_readings = true;
        self.reading == Reading::Least
    }

    /// What a call of the value of a name gives. Where that is of the unknown type, the type that
    /// its place expects counts in [`Reading::Most`].
    pub(super) fn given_by_a_fn(&mut self, result: Type, line: u32) -> Type {
        if self.seen(result) != Type::Unknown {
            return result;
        }
        self.apart_in_readings = true;
        match self.reading {
            Reading::Least => Type::Unknown,
            Reading::Most => {
                let open = self.types.var(line);
                self.meet_unknown(open);
                open
            }
        }
    }

    /// The type of two branches of which one has the unknown type.
    pub(super) fn branch_beside_unknown(&mut self, a: Type, b: Type) -> Type {
        self.unify(a, b);
        let other = if a == Type::Unknown { b } else { a };
        if other == Type::Unknown {
            return other;
        }
        self.apart_in_readings = true;
        match self.reading {
            Reading::Least => Type::Unknown,
            Reading::Most => other,
        }
    }

    /// The same for two branches whose types are made of others, such as functions: where one of
    /// them has the unknown type as a part and the other one does not, what the `if` has there, no
    /// reading says.
    pub(super) fn parts_beside_unknown(&mut self, a: Type, b: Type) {
        let mut seen = HashSet::new();
        let mut todo = vec![(a, b)];
        while let Some((a, b)) = todo.pop() {
            self.types.visited += 1;
            match (self.seen(a), self.seen(b)) {
                (a, b) if a == b => {}
                (Type::Unknown, _) | (_, Type::Unknown) => self.unstated(BESIDE_UNKNOWN),
                (Type::Made(f), Type::Made(g)) if seen.insert((f, g)) => {
                    let (f, g) = (&self.types.shapes[f], &self.types.shapes[g]);
                    todo.extend(f.parts.iter().copied().zip(g.parts.iter().copied()));
                }
                _ => {}
            }
        }
    }

    /// The type that a form has from these parts of it, such as a list from its elements, or a
    /// type variable from the arguments of a call. Where one part is unknown, or holds something
    /// unknown, that may stand for the others too: the type of a name or of another call is told
    /// only later.
    pub(super) fn type_of_parts(&mut self, parts: &[usize], of: Type) -> Type {
        let beside = parts.iter().any(|&k| self.is_unknown(k));
        self.apart_in_readings |= beside;
        match self.reading {
            Reading::Least if beside => Type::Unknown,
            _ => of,
        }
    }

    /// A `prev` that looks back at an unknown part: what its start value is (PREV-07). It writes
    /// nothing into a cell that the engine knows.
    pub(super) fn check_prev_of_unknown(&mut self, id: usize, start: Option<usize>) -> Node {
        let line = self.line(id);
        let node = Node {
            given: Given::Spoiled(None),
            names: Some((line, line)),
            ..UNSEEN
        };
        let Some(start) = start else {
            return node;
        };
        let mut node = self.started(node, start, line);
        if self.known[start].outer < start {
            node.given = self.start_beside_unknown(node.given);
        }
        self.no_function(node.given, node.named, "E-FUNKTION-02", line);
        node
    }

    /// What such a `prev` is whose start value reads a name from outside.
    fn start_beside_unknown(&mut self, start: Given) -> Given {
        match start {
            Given::Typed(of) if self.seen(of) != Type::Unknown => {
                self.meet_unknown(of);
                self.apart_in_readings = true;
                match self.reading {
                    Reading::Least => Given::Typed(Type::Unknown),
                    Reading::Most => start,
                }
            }
            start => start,
        }
    }

    /// Whether a function behind a name, or one in a value behind it, is unknown in this reading, as
    /// it met the unknown type.
    pub(super) fn lost_behind_a_name(&mut self, of: Type) -> bool {
        let (mut todo, mut seen, mut met) = (vec![of], HashSet::new(), false);
        while let Some(of) = todo.pop() {
            self.types.visited += 1;
            if let Type::Made(shape) = self.types.now(of)
                && seen.insert(shape)
            {
                let function = self.types.shapes[shape].kind == ShapeKind::Function;
                met |= function && self.types.lost.contains(&shape);
                todo.extend(self.types.parts(shape));
            }
        }
        self.apart_in_readings |= met;
        met && self.reading == Reading::Least
    }

    /// A finding on values of these types.
    pub(super) fn fault_on(&mut self, of: &[Type], code: &str, line: u32) {
        let (mut todo, mut seen) = (of.to_vec(), HashSet::new());
        while let Some(t) = todo.pop() {
            self.types.visited += 1;
            match self.types.now(t) {
                Type::Number(group) if self.numbers.kind(group).is_none() => self.named.push(group),
                Type::Made(shape) if seen.insert(shape) => todo.extend(self.types.parts(shape)),
                _ => {}
            }
        }
        self.fault(code, line);
    }

    /// Where a finding is on a number that nothing had fixed by then and that met the unknown type
    /// later, no rule says whether it stays.
    pub(super) fn named_unknown(&mut self) {
        let mut named = std::mem::take(&mut self.named).into_iter();
        if named.any(|group| self.numbers.kind(group) == Some(Number::Unknown)) {
            self.unstated(BESIDE_UNKNOWN);
        }
    }

    /// Whether nothing but the unknown type has fixed this one by now.
    pub(super) fn met_unknown(&mut self, of: Type) -> bool {
        match self.seen(of) {
            Type::Var(v) => self.types.vars[v].met,
            of => of == Type::Unknown,
        }
    }

    /// What a `for-each` gives is of the kind of its first collection (EACH-03): over an unknown one
    /// it is a list or a pool.
    pub(super) fn list_or_pool(&mut self, first: Option<Type>, all: Type) {
        if let (Some(Type::Unknown), Type::Made(shape)) = (first, all) {
            self.types.either.insert(shape);
        }
    }

    /// Two types that are made of others meet.
    pub(super) fn kind_beside_unknown(&mut self, f: usize, g: usize) {
        let kinds = [f, g].map(|shape| self.types.shapes[shape].kind);
        let collections = !kinds.contains(&ShapeKind::Function);
        let either = [f, g].iter().any(|shape| self.types.either.contains(shape));
        if either && collections && kinds[0] != kinds[1] {
            self.unstated(BESIDE_UNKNOWN);
        }
    }

    /// Whether the unknown type is that of this expression or lies in it.
    pub(super) fn is_unknown(&mut self, node: usize) -> bool {
        let of = self.known[node].given.any_type();
        of.is_some_and(|of| self.holds_unknown(of))
    }

    /// Whether the unknown type lies in this one.
    pub(super) fn holds_unknown(&mut self, t: Type) -> bool {
        let (mut todo, mut seen) = (vec![t], HashSet::new());
        while let Some(t) = todo.pop() {
            self.types.visited += 1;
            match self.seen(t) {
                Type::Unknown => return true,
                Type::Made(shape) if seen.insert(shape) => todo.extend(self.types.parts(shape)),
                _ => {}
            }
        }
        false
    }

    /// Once nothing else fixes a type that met the unknown one, it is unknown. Whether there was
    /// one.
    pub(super) fn left_unknown(&mut self) -> bool {
        let mut any = false;
        for var in &mut self.types.vars {
            if var.met && var.bound.is_none() {
                var.bound = Some(Type::Unknown);
                any = true;
            }
        }
        any
    }
}

/// The findings of a program in both readings, where they are the same.
pub(super) fn agreed(least: Checked, most: Checked) -> Checked {
    let unstated = least.unstated.or(most.unstated);
    let same = least.findings == most.findings;
    Checked {
        unstated: unstated.or((!same).then_some(BESIDE_UNKNOWN)),
        ..least
    }
}
