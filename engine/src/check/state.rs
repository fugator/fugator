//! `if`, `prev`, `reset-when` and `every-when` (`35-if`, `40-state`, `42-reset-when`,
//! `44-every-when`): a condition is a `Bool`, the branches of a form get their type together, and the
//! start value alone gives a cell its type (PREV-07, PREV-08).

use std::rc::Rc;

use super::types::{ANY, KEYWORD, Name, Type};
use super::waiting::Later;
use super::{Before, Cell, Checker, MISFIT, Step};
use crate::collection::CHANGES_SIDES;
use crate::scope::{self, Cases, Kinds, Role, Target};

impl Checker<'_, '_> {
    /// An `if` with its condition and its two branches (IF-04, TYPE-04).
    pub(super) fn choice(&mut self, id: usize, [condition, then, otherwise]: [usize; 3]) -> Type {
        self.condition(condition);
        let given = [then, otherwise].map(|branch| (self.typ(branch), branch));
        let of = self.together(&given);
        self.no_function(of, id)
    }

    /// A `cond` with several cases: each condition is that of an `if`, and the values get their type together, like the
    /// branches of a `match` (COND-06). The `if` of a later case has no type of its own. Each fits the values before it
    /// as soon as it has its type: a `prev` in a later one lets the checks run that wait.
    pub(super) fn enter_cases(&mut self, id: usize, cases: &Cases) {
        self.steps.push(Step::Leave(id));
        for &value in cases.values.iter().rev() {
            self.steps.push(Step::Value(id, value));
            self.steps.push(Step::Enter(value));
        }
        for &condition in cases.conditions.iter().rev() {
            self.steps.push(Step::Condition(id, condition));
            self.steps.push(Step::Enter(condition));
        }
        let of = self.types.var(self.line(id));
        self.conds.insert(id, (of, true));
    }

    pub(super) fn value_of_a_case(&mut self, form: usize, value: usize) {
        let (of, _) = self.conds[&form];
        if !self.expect(of, self.typ(value), value, MISFIT) {
            self.conds.insert(form, (of, false));
        }
    }

    pub(super) fn choice_of_cases(&mut self, id: usize) -> Type {
        // Where they do not fit, only that is a finding (TYPE-25).
        match self.conds.remove(&id).expect("its cases are behind") {
            (of, true) => self.no_function(of, id),
            (_, false) => ANY,
        }
    }

    /// The start value comes before what the `prev` looks back at.
    pub(super) fn enter_prev(&mut self, id: usize) {
        let (tree, scoped) = (self.tree, self.scoped);
        let how = scoped.resizes.get(&id).copied();
        if let Some(how) = how.filter(|&how| tree.keyword(how).is_none()) {
            self.steps.extend([Step::Resized(how), Step::Enter(how)]);
        }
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

    /// What stands behind a `:resize` is a `Keyword`. Anything else is E-GROESSE-03 already, and nothing follows from it
    /// (RASTER-73, RASTER-78, TYPE-20).
    pub(super) fn resized(&mut self, how: usize) {
        let of = self.typ(how);
        if !self.types.unify(KEYWORD, of) {
            self.give_up(&[of]);
        }
    }

    /// The names that were bound since at this place get to meet their uses, once: those in the start value of a `prev`.
    pub(super) fn meet_since(&mut self, names: usize, place: usize) {
        for k in names..self.names.len() {
            let binding = self.names[k];
            if !std::mem::replace(&mut self.met[binding], true) {
                self.meet(binding);
            }
        }
        self.run_waiting_in(Some(place));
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
            || self
                .like_names
                .iter()
                .any(|&read| self.lies_in(read, start))
    }

    /// What the walk has met by now.
    pub(super) fn met_so_far(&self) -> Before {
        Before {
            literals: self.literals.len(),
            names: self.names.len(),
            calls: self.computed.len(),
        }
    }

    /// What stands at this place alone gives a type, that of a cell or of a Control (PREV-07, SRC-25): nothing outside
    /// fixes what is open in it, but for what an expression in a hole there says (TYPE-35), and a number without a point
    /// is an `Int` (PREV-08). What came behind these stands there.
    pub(super) fn fixed_alone(&mut self, of: Type, place: usize, before: Before) {
        let free = self.left_to_holes(place);
        self.raised_beside(before.calls, &free);
        self.errors_left_open([of], &free);
        let mut literals = self.literals_since(before.literals);
        literals.retain(|&(_, of)| self.types.root(of).is_none_or(|v| !free.contains(&v)));
        let numbers: Vec<Type> = literals.iter().map(|&(_, of)| of).collect();
        self.are_ints(&numbers, Some(place));
        // What a use that was wrong might have fixed (TYPE-20).
        let mut spoiled = self.open_in(&self.spoiled.clone());
        spoiled.retain(|v| !free.contains(v));
        let spoiled: Vec<Type> = spoiled.into_iter().map(Type::Var).collect();
        self.give_up(&spoiled);
        self.run_waiting_in(Some(place));
        if self.types.has_open(of) && !self.types.has_function(of) {
            let left = self.types.left_open();
            for v in self.types.open(of) {
                // Whether it is a raster, the end of the round says.
                if self.types.open_texel(Type::Var(v)).is_none() && !free.contains(&v) {
                    self.left_in(Type::Var(v), &left, true);
                    self.types.unify(Type::Var(v), ANY);
                }
            }
        }
    }

    /// The start value of a `prev` has its type: where it names nothing from outside, that is the type of
    /// the cell now, else an earlier round has found it. Where a hole stands in it, what the `prev` writes says more of
    /// it, and so does each use of the cell (TYPE-35).
    pub(super) fn started(&mut self, id: usize, before: Before) {
        let Role::Prev { start, .. } = self.scoped.roles[id] else {
            unreachable!("a prev")
        };
        let start = start.expect("it has one");
        let own = self.typ(start);
        self.meet_since(before.names, start);
        if !self.names_from_outside(start) {
            self.fixed_alone(own, start, before);
        }
        let open = self.types.open(own);
        let is_beside_a_hole = !open.is_empty() && {
            let free = self.left_to_holes(start);
            open.iter().any(|v| free.contains(v))
        };
        let cell = if is_beside_a_hole || self.is_whole(own) {
            self.types.now(own)
        } else {
            let line = self.line(id);
            match self.starts.get(&id) {
                Some(&of) => self.types.reopened(of, line),
                None => self.types.var(line),
            }
        };
        if self.types.has_function(cell) {
            let (line, _) = self.blamed(start, MISFIT);
            self.report("E-FUNKTION-02", line);
            self.give_up(&[own, cell]);
        }
        if is_beside_a_hole {
            self.begun_with_a_hole.insert(id);
            self.soon(Later::Held {
                got: cell,
                node: start,
                element: None,
                among: Rc::default(),
            });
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
            return self.apart(id, self.args(id));
        }
        let target = match target {
            Target::Name(used) => self.scoped.uses[used].node,
            Target::Expression(node) | Target::Unsaid(node) => node,
        };
        let Some(start) = start else {
            return self.apart(id, &[target]);
        };
        self.on_one_side(id, target, start);
        let cell = self.begun.remove(&id).unwrap_or(ANY);
        let written = self.typ(target);
        let own = self.typ(start);
        let is_beside_a_hole = self.begun_with_a_hole.remove(&id);
        if !(is_beside_a_hole || self.is_whole(own)) {
            self.cells.push(Cell {
                prev: id,
                target,
                start,
                own,
                cell,
                written,
            });
        }
        if self.types.is_open(cell) && !(is_beside_a_hole || self.types.is_number(cell)) {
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

    /// A pool that a `prev` writes lies on the side of its start value (COLL-78). Where the text shows both for that and
    /// the `prev` writes others than its own, the engine stops (NR-247).
    fn on_one_side(&mut self, id: usize, target: usize, start: usize) {
        let sides = self.sides_of_pools();
        let [begins, writes] = [start, target].map(|of| sides.shown(of));
        let writes = writes.on_the_sides();
        if begins == Kinds::POOL.or(Kinds::GPU_POOL) {
            let besides = scope::sides_besides(self.tree, self.scoped, Some(id));
            if besides[target].on_the_sides() != Kinds::NONE {
                self.leave_open_at(id, CHANGES_SIDES);
            }
        } else if begins.lies_there().is_some() && writes.without(begins) != Kinds::NONE {
            self.report("E-TYP-05", self.line(id));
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
