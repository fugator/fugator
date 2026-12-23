//! `if`, `prev`, `reset-when` and `every-when` (`35-if`, `40-state`, `42-reset-when`,
//! `44-every-when`): a condition is a `Bool`, the branches of a form get their type together, and the
//! start value alone gives a cell its type (PREV-07, PREV-08).

use super::types::{ANY, Name, Type};
use super::waiting::Later;
use super::{Cell, Checker, MISFIT, Step};
use crate::scope::{Role, Target};

impl Checker<'_, '_> {
    /// An `if` with its condition and its two branches (IF-04, TYPE-04).
    pub(super) fn choice(&mut self, id: usize, [condition, then, otherwise]: [usize; 3]) -> Type {
        self.condition(condition);
        let of = self.typ(then);
        self.beside.push(vec![then, otherwise]);
        // Only that, and not also that the `if` does not fit its place (TYPE-25).
        match self.expect(of, self.typ(otherwise), otherwise, MISFIT) {
            true => self.no_function(of, id),
            false => ANY,
        }
    }

    /// The start value comes before what the `prev` looks back at.
    pub(super) fn enter_prev(&mut self, id: usize) {
        let scoped = self.scoped;
        self.steps.push(Step::Leave(id));
        let start = match scoped.roles[id] {
            Role::Prev { target, start, .. } => {
                self.steps.push(match target {
                    Target::Name(used) => Step::Named(scoped.uses[used].node, used),
                    Target::Expression(node) | Target::Given(node) => Step::Enter(node),
                });
                start
            }
            Role::PrevOfUnknown { start } => start,
            _ => unreachable!("a prev"),
        };
        if let Some(start) = start {
            let (literals, names) = (self.literals.len(), self.names.len());
            self.steps.push(Step::Started(id, literals, names));
            self.steps.push(Step::Enter(start));
        }
    }

    /// The names that were bound since get to meet their uses: those in the start value of a `prev`.
    fn meet_since(&mut self, names: usize) {
        for binding in self.names[names..].to_vec() {
            self.meet(binding);
            self.met[binding] = true;
        }
        self.run_waiting();
    }

    /// Whether something in a start value names what is bound outside of it.
    fn names_from_outside(&self, start: usize) -> bool {
        let first = self.uses.partition_point(|&(node, _)| node < start);
        let mut within = self.uses[first..].iter();
        within
            .by_ref()
            .take_while(|&&(node, _)| self.lies_in(node, start))
            .any(|&(_, binding)| !self.lies_in(self.scoped.bindings[binding].form(), start))
    }

    /// The start value of a `prev` has its type: where it names nothing from outside, that is the type of
    /// the cell now, else an earlier round has found it.
    pub(super) fn started(&mut self, id: usize, literals: usize, names: usize) {
        let (Role::Prev { start, .. } | Role::PrevOfUnknown { start }) = self.scoped.roles[id] else {
            unreachable!("a prev")
        };
        let start = start.expect("it has one");
        let own = self.typ(start);
        self.meet_since(names);
        if !self.names_from_outside(start) {
            let literals = self.literals[literals..].to_vec();
            self.are_ints(&literals);
            if self.types.has_open(own) && !self.types.has_function(own) {
                let left = self.types.left_open();
                self.left_in(own, &left, true);
                self.give_up(&[own]);
            }
        }
        let cell = if self.is_whole(own) {
            self.types.now(own)
        } else {
            match self.starts.get(&id) {
                Some(&of) => of,
                None => self.types.var(self.line(id)),
            }
        };
        if self.types.has_function(cell) {
            let (of, _) = self.blamed(start, MISFIT);
            self.report("E-FUNKTION-02", self.line(of));
            self.give_up(&[own, cell]);
        }
        self.begun.insert(id, cell);
    }

    /// Whether a type is known as far as a cell needs it: whole, or a function in it, which no cell holds
    /// (FN-27).
    fn is_whole(&mut self, of: Type) -> bool {
        self.types.has_function(of) || !self.types.has_open(of)
    }

    pub(super) fn leave_prev(&mut self, id: usize, target: Target, start: Option<usize>) -> Type {
        let Some(start) = start else {
            return ANY;
        };
        let target = match target {
            Target::Name(used) => self.scoped.uses[used].node,
            Target::Expression(node) | Target::Given(node) => node,
        };
        let cell = self.begun.remove(&id).unwrap_or(ANY);
        let written = self.typ(target);
        self.beside.push(vec![start, target]);
        let own = self.typ(start);
        if !self.is_whole(own) {
            self.cells.push(Cell {
                prev: id,
                target,
                start,
                own,
                cell,
                written,
            });
        }
        if self.types.is_open(cell) {
            // A type that no round has found yet expects nothing.
            return cell;
        }
        if self.reads_events() {
            self.at_end.push(Later::Cell {
                cell,
                written,
                target,
            });
        } else {
            self.fits_cell(cell, written, target);
        }
        cell
    }

    /// What a `prev` writes has the type of its cell (PREV-07); of events PREV-13 says what holds, and
    /// their type nothing more.
    pub(super) fn fits_cell(&mut self, cell: Type, written: Type, target: usize) {
        if self.types.name(written) != Some(Name::Events) {
            self.expect(cell, written, target, "E-TYP-05");
        }
    }

    /// A `prev` that looks back at what nobody knows.
    pub(super) fn leave_prev_of_unknown(&mut self, id: usize) -> Type {
        self.begun.remove(&id).unwrap_or(ANY)
    }

    /// Whether the program reads events: then a `prev` may stand over some, which only shows once the
    /// types are known.
    fn reads_events(&self) -> bool {
        self.scoped.outside.reads.iter().any(|read| read.events)
    }
}
