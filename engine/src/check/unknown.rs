//! The type of what nobody knows ([`Type::Unknown`]): of what the walk passed over
//! (`scope/unknown.rs`) and of what comes out of it. It fits every place, also through a name
//! (TYPE-06), and an operator over it is not checked and gives a value of that type (TYPE-07).
//! A value whose type nothing but it fixes is no `E-TYP-01` (TYPE-13).
//!
//! What it leaves of a type that is open where the two meet, no rule says (#360): the parameter of
//! a `fn` that is called with a hole and with a `true`, a number behind a name in one branch of an
//! `if` whose other branch is a hole, that `if` itself. So such a program is checked in two
//! readings: in [`Reading::Least`] what meets the unknown type is unknown itself and gives no
//! finding any more, in [`Reading::Most`] the unknown type fixes nothing, and everything else that
//! fixes the type counts. The engine gives the findings only where both readings have the same
//! ones; else it stops for [`BESIDE_UNKNOWN`].

use std::collections::HashSet;

use super::{Checked, Checker, Given, Number, Type};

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

impl Checker {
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
                Type::Function(f) if seen.insert(f) => {
                    self.types.lost.insert(f);
                    let (params, result) = &self.types.functions[f];
                    todo.push(*result);
                    todo.extend(params.iter().copied());
                }
                _ => {}
            }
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

    /// The same for two branches that are functions: where one of them takes or gives the unknown
    /// type and the other one does not, what the `if` takes or gives there, no reading says.
    pub(super) fn functions_beside_unknown(&mut self, a: Type, b: Type) {
        let mut seen = HashSet::new();
        let mut todo = vec![(a, b)];
        while let Some((a, b)) = todo.pop() {
            self.types.visited += 1;
            match (self.seen(a), self.seen(b)) {
                (a, b) if a == b => {}
                (Type::Unknown, _) | (_, Type::Unknown) => self.unstated(BESIDE_UNKNOWN),
                (Type::Function(f), Type::Function(g)) if seen.insert((f, g)) => {
                    let (in_f, to_f) = &self.types.functions[f];
                    let (in_g, to_g) = &self.types.functions[g];
                    todo.push((*to_f, *to_g));
                    todo.extend(in_f.iter().copied().zip(in_g.iter().copied()));
                }
                _ => {}
            }
        }
    }

    /// What a `prev` that looks back at an unknown part is, whose start value reads a name from
    /// outside.
    pub(super) fn start_beside_unknown(&mut self, start: Given) -> Given {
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

    /// Whether a function behind a name is unknown in this reading, as it met the unknown type.
    pub(super) fn lost(&mut self, function: usize) -> bool {
        let met = self.types.lost.contains(&function);
        self.apart_in_readings |= met;
        met && self.reading == Reading::Least
    }

    /// A finding on values of these types.
    pub(super) fn fault_on(&mut self, of: &[Type], code: &str, line: u32) {
        for &t in of {
            if let Type::Number(group) = self.types.now(t)
                && self.numbers.kind(group).is_none()
            {
                self.named.push(group);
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
