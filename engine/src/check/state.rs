//! `if`, `prev`, `reset-when` and `every-when` (`35-if`, `40-state`, `42-reset-when`,
//! `44-every-when`): a condition is a `Bool`, the branches of a form get their type together, and the
//! start value alone gives a cell its type (PREV-07, PREV-08).

use super::types::{ANY, Name, Type};
use super::waiting::Later;
use super::{Before, Cell, Checker, MISFIT, Step};
use crate::scope::{Cases, Role, Target};

impl Checker<'_, '_> {
    /// An `if` with its condition and its two branches (IF-04, TYPE-04).
    pub(super) fn choice(&mut self, id: usize, [condition, then, otherwise]: [usize; 3]) -> Type {
        self.condition(condition);
        let given = [then, otherwise].map(|branch| (self.typ(branch), branch));
        let of = self.together(&given);
        self.no_function(of, id)
    }

    /// A `cond` with several cases: each condition is that of an `if`, and the values get their type together, like the
    /// branches of a `match` (COND-06). The `if` of a later case has no type of its own.
    pub(super) fn choice_of_cases(&mut self, id: usize, cases: &Cases) -> Type {
        for &condition in &cases.conditions {
            self.condition(condition);
        }
        let given = cases.values.iter().map(|&value| (self.typ(value), value));
        let given: Vec<(Type, usize)> = given.collect();
        self.in_cases.extend(&given);
        let of = match self.tree.misreads() {
            true => self.together_beside(&given, id),
            false => self.together(&given),
        };
        self.no_function(of, id)
    }

    /// The same as the model does it: behind a hole in a case it can expect nothing of the others, against TYPE-34.
    fn together_beside(&mut self, given: &[(Type, usize)], id: usize) -> Type {
        let whole = self.types.var(self.line(id));
        let mut fit = true;
        for &(got, node) in given {
            fit &= self.expect(whole, got, node, MISFIT);
        }
        if fit { whole } else { ANY }
    }

    /// The start value comes before what the `prev` looks back at.
    pub(super) fn enter_prev(&mut self, id: usize) {
        let scoped = self.scoped;
        self.steps.push(Step::Leave(id));
        let Role::Prev { target, start, .. } = scoped.roles[id] else {
            unreachable!("a prev")
        };
        if scoped.miswritten.contains(&id) {
            let parts = self.args(id).iter().rev();
            self.steps.extend(parts.map(|&part| Step::Enter(part)));
            return;
        }
        self.steps.push(match target {
            Target::Name(used) => Step::Named(scoped.uses[used].node, used),
            Target::Expression(node) | Target::Unsaid(node) => Step::Enter(node),
        });
        if let Some(start) = start {
            self.steps.push(Step::Started(id, self.met_so_far()));
            self.steps.push(Step::Enter(start));
        }
    }

    /// The names that were bound since get to meet their uses: those in the start value of a `prev`.
    pub(super) fn meet_since(&mut self, names: usize) {
        for k in names..self.names.len() {
            let binding = self.names[k];
            if self.met[binding].is_none() {
                self.met[binding] = Some(self.meet(binding));
            }
        }
        self.run_waiting();
    }

    /// The literals from here on that no start value within this one has counted.
    fn literals_since(&mut self, from: usize) -> Vec<(usize, Type)> {
        let mut parts = Vec::new();
        let mut end = self.literals.len();
        while let Some(&(first, last)) = self.counted.last().filter(|&&(first, _)| first >= from) {
            parts.push(last..end);
            end = first;
            self.counted.pop();
        }
        parts.push(from..end);
        self.counted.push((from, self.literals.len()));
        let parts = parts.into_iter().rev();
        parts
            .flat_map(|part| self.literals[part].iter().copied())
            .collect()
    }

    /// Whether something in a start value names what is bound outside of it.
    fn names_from_outside(&self, start: usize) -> bool {
        let first = self.uses.partition_point(|&(node, _)| node < start);
        let mut within = self.uses[first..].iter();
        within
            .by_ref()
            .take_while(|&&(node, _)| self.lies_in(node, start))
            .any(|&(_, form)| form.is_none_or(|form| !self.lies_in(form, start)))
    }

    /// What the walk has met by now.
    pub(super) fn met_so_far(&self) -> Before {
        Before {
            literals: self.literals.len(),
            names: self.names.len(),
            calls: self.computed.len(),
        }
    }

    /// What stands at one place alone gives a type, that of a cell or of a Control (PREV-07, SRC-25): nothing outside
    /// fixes what is open in it, and a number without a point is an `Int` (PREV-08). What came behind these stands there.
    pub(super) fn fixed_alone(&mut self, of: Type, before: Before) {
        self.raised_beside(before.calls);
        self.errors_left_open([of]);
        let literals = self.literals_since(before.literals);
        self.are_ints(&literals);
        if self.types.has_open(of) && !self.types.has_function(of) {
            let left = self.types.left_open();
            for v in self.types.open(of) {
                // Whether it is a raster, the end of the round says.
                if self.types.open_texel(Type::Var(v)).is_none() {
                    self.left_in(Type::Var(v), &left, true);
                    self.types.unify(Type::Var(v), ANY);
                }
            }
        }
    }

    /// The start value of a `prev` has its type: where it names nothing from outside, that is the type of
    /// the cell now, else an earlier round has found it.
    pub(super) fn started(&mut self, id: usize, before: Before) {
        let Role::Prev { start, .. } = self.scoped.roles[id] else {
            unreachable!("a prev")
        };
        let start = start.expect("it has one");
        let own = self.typ(start);
        self.meet_since(before.names);
        if self.types.holds_any(own) {
            self.begun_with_a_hole.insert(id);
        }
        if !self.names_from_outside(start) {
            self.fixed_alone(own, before);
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
            let (line, _) = self.blamed(start, MISFIT);
            self.report("E-FUNKTION-02", line);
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
        if self.scoped.miswritten.contains(&id) {
            return self.apart(self.args(id));
        }
        let target = match target {
            Target::Name(used) => self.scoped.uses[used].node,
            Target::Expression(node) | Target::Unsaid(node) => node,
        };
        let Some(start) = start else {
            return self.apart(&[target]);
        };
        let cell = self.begun.remove(&id).unwrap_or(ANY);
        let written = self.typ(target);
        let own = self.typ(start);
        if self.begun_with_a_hole.remove(&id) {
            return self.beside_a_hole(own, written, id, target);
        }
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

    /// The type of a cell whose start value has a hole: there it is the type of what the `prev` writes (TYPE-34), now or,
    /// where that is still open, at the end of the round.
    fn beside_a_hole(&mut self, own: Type, written: Type, prev: usize, target: usize) -> Type {
        let open = self.types.open(written);
        let is_known = !open.iter().any(|&v| self.types.is_plain(Type::Var(v)));
        let of = match is_known {
            true => self.of_the_written(own, written, target),
            false => self.types.var(self.line(target)),
        };
        self.soon(Later::Held {
            got: of,
            node: target,
            element: None,
        });
        if !is_known {
            self.at_end.push(Later::CellOfAHole {
                own,
                written,
                out: of,
                prev,
                target,
            });
        }
        of
    }

    fn of_the_written(&mut self, own: Type, written: Type, target: usize) -> Type {
        let cell = self.types.completed(own, written);
        let written = self.types.completed(written, own);
        self.fits_cell(cell, written, target);
        cell
    }

    pub(super) fn cell_of_a_hole(
        &mut self,
        own: Type,
        written: Type,
        out: Type,
        prev: usize,
        target: usize,
    ) {
        let cell = self.of_the_written(own, written, target);
        self.becomes(cell, out, prev);
        if self.types.is_plain(out) {
            self.give_up(&[out]); // nothing says it: it never has a value
        }
    }

    /// What a `prev` writes has the type of its cell (PREV-07); of events PREV-13 says what holds, and
    /// their type nothing more.
    pub(super) fn fits_cell(&mut self, cell: Type, written: Type, target: usize) {
        if self.types.name(written) != Some(Name::Events) {
            self.expect(cell, written, target, "E-TYP-05");
        }
    }

    /// Whether the program reads events: then a `prev` may stand over some, which only shows once the
    /// types are known. What a trigger fires no `prev` stands over: a `fired?` asks only whether it did.
    fn reads_events(&self) -> bool {
        let is_asked = |node: usize| matches!(self.scoped.roles[node], Role::Fired(_));
        let mut reads = self.scoped.outside.reads.iter();
        reads.any(|read| read.seen && !is_asked(read.node))
    }
}
