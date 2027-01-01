//! `sequence` (`91-sequences`): the waiting steps give the sequence its value (STEP-17), and as an expression
//! each step is `Unit` (STEP-40).
//!
//! A form through which a sequence goes is no expression, and so it has no type: the steps in it have theirs, one
//! after the other in the order of the text.

use std::collections::HashSet;
use std::rc::Rc;

use super::types::{ANY, BOOL, FLOAT, INT, Name, Type, UNIT};
use super::waiting::Later;
use super::{Cell, Checker, MISFIT, Step};
use crate::leaf::{self, Kind};
use crate::scope::{Declared, Limited, Role, Waiting, What};

/// The sequences that the walk is in.
#[derive(Default)]
pub(super) struct Sequences {
    /// What the waiting steps of each, or of the parts of a `together`, give so far: the types of these expressions.
    given: Vec<Vec<(Type, usize)>>,
    /// The steps behind which nothing comes (STEP-20).
    pub(super) never_ending: HashSet<usize>,
    /// The waiting steps whose answer is an `Option`.
    pub(super) options: HashSet<usize>,
    /// What can keep a sequence for ever that comes to it (STEP-59).
    pub(super) staying: HashSet<usize>,
    /// The sequences that surely give other values than `()`.
    pub(super) with_values: HashSet<usize>,
    /// The sequences that give other values than `()`, or of which nobody knows what they give.
    pub(super) valued: HashSet<usize>,
    /// Those of the second kind in which nothing but a hole can give another value.
    waiting_for_a_hole: HashSet<usize>,
    /// The sequences of which no rule says what they are worth once they are at their end.
    pub(super) endless: HashSet<usize>,
}

/// What is to do in a sequence; the number says which of [`Sequences`] a step gives its value to.
pub(super) enum InSequence {
    Step(usize, usize),
    /// The expression of a step has its type.
    Acted(usize),
    /// What a `stay` gives has its type.
    Stays(usize, usize),
    /// A waiting step gives this while the sequence stands in it.
    Gives(usize, Type, usize),
    /// What it waits for, and each expression in it, has its type.
    Answers(usize),
    /// Its answer goes nowhere (STEP-40).
    Unheard(usize),
    /// What a form asks has its type: the form, and which one of what it asks.
    Asked(usize, usize),
    /// The pattern of this branch gets the type of the value; and none is missing.
    Pattern(usize),
    Covered(usize, usize),
    /// The parts of a `together` are behind; and all steps are.
    AllOf(usize),
    End(usize),
}

impl Checker<'_, '_> {
    fn then_in(&mut self, tasks: Vec<Step>) {
        self.steps.extend(tasks.into_iter().rev());
    }

    pub(super) fn enter_sequence(&mut self, id: usize, steps: &[usize]) {
        let number = self.begins(Vec::new());
        let mut tasks: Vec<Step> = steps.iter().map(|&k| step(k, number)).collect();
        tasks.push(Step::InSequence(InSequence::End(number)));
        tasks.push(Step::Leave(id));
        self.then_in(tasks);
    }

    fn begins(&mut self, given: Vec<(Type, usize)>) -> usize {
        self.sequences.given.push(given);
        self.sequences.given.len() - 1
    }

    /// The type of the values of its waiting steps; without one it only acts, and is `Unit` (STEP-17).
    pub(super) fn leave_sequence(&mut self, id: usize) -> Type {
        let given = self.sequences.given.pop().expect("its steps are behind");
        let sequences = &self.scoped.sequences;
        let steps = &sequences.all[sequences.number(id)].steps;
        // What the checker does not know may be a step with a value.
        let mut unknown = steps.iter().any(|&(_, what)| what == What::Unknown);
        if given.is_empty() {
            if !unknown {
                return UNIT;
            }
            self.sequences.waiting_for_a_hole.insert(id);
            return ANY;
        }
        let mut worth = given.iter();
        if worth.all(|&(of, node)| of == UNIT || self.scoped.is_of_a_hole(self.tree, node)) {
            self.sequences.waiting_for_a_hole.insert(id);
        }
        let of = self.together(&given);
        self.at_end.push(Later::MayEnd { of, node: id });
        // What a form asks before a way on may be a waiting step, but not how often a `repeat` goes.
        unknown |= steps.iter().any(|&(step, _)| {
            let form = self.tree.parent(step).map(|form| &self.scoped.roles[form]);
            self.scoped.is_of_a_hole(self.tree, step) && !matches!(form, Some(Role::Repeat { .. }))
        });
        if unknown {
            // That gives a value of this type too (TYPE-35).
            self.holes.push(of);
        }
        self.no_function(of, id)
    }

    pub(super) fn in_sequence(&mut self, task: InSequence) {
        match task {
            InSequence::Step(node, number) => self.step(node, number),
            InSequence::Acted(node) => {
                self.expect(UNIT, self.typ(node), node, "E-TYP-08");
            }
            InSequence::Stays(node, number) => {
                let of = self.typ(node);
                self.worth(number, of, node);
            }
            InSequence::Gives(number, of, node) => self.worth(number, of, node),
            InSequence::Answers(node) => {
                let of = self.answers(node);
                self.of[node] = Some(of);
                self.seen.push(node);
            }
            InSequence::Unheard(node) => {
                let got = self.typ(node);
                self.soon(Later::Unheard { got, node });
            }
            InSequence::Asked(form, k) => self.is_asked(form, k),
            InSequence::Pattern(branch) => {
                let Role::Branch { value, pattern, .. } = self.scoped.roles[branch] else {
                    unreachable!("a branch")
                };
                self.pattern(pattern, self.typ(value));
            }
            InSequence::Covered(form, value) => {
                let of = self.typ(value);
                self.soon(Later::Covered {
                    of,
                    cases: None,
                    node: form,
                });
            }
            InSequence::AllOf(number) => {
                let given = std::mem::take(&mut self.sequences.given[number]);
                self.together(&given);
            }
            InSequence::End(number) => self.sequences.given.truncate(number + 1),
        }
    }

    /// What a waiting step is worth while the sequence stands in it; all give one type (STEP-17).
    fn worth(&mut self, number: usize, of: Type, node: usize) {
        self.sequences.given[number].push((of, node));
    }

    fn step(&mut self, node: usize, number: usize) {
        let what = self.scoped.sequences.what(node).expect("a step");
        let mut tasks = Vec::new();
        match (what, &self.scoped.roles[node]) {
            (What::Waits, Role::Waits(waiting)) => {
                waits(node, *waiting, number, &mut tasks);
                tasks.push(InSequence::Unheard(node).into());
            }
            // What stands in it gives `()` (STEP-38).
            (What::Together, Role::Together(parts)) => {
                let inside = self.begins(vec![(UNIT, node)]);
                tasks.extend(parts.iter().map(|&k| step(k, inside)));
                tasks.push(InSequence::AllOf(inside).into());
                tasks.push(InSequence::Gives(number, UNIT, node).into());
            }
            (What::Through, _) => self.goes_through(node, number, &mut tasks),
            (What::Lasts(_), _) => {
                tasks.push(Step::Enter(node));
                tasks.push(InSequence::Unheard(node).into());
                tasks.push(InSequence::Gives(number, UNIT, node).into());
            }
            _ => {
                tasks.push(Step::Enter(node));
                tasks.push(InSequence::Acted(node).into());
            }
        }
        self.then_in(tasks);
    }

    /// A form through which a sequence goes: what it asks there has the type that the form expects, and each way on
    /// has steps.
    fn goes_through(&self, node: usize, number: usize, tasks: &mut Vec<Step>) {
        let role = &self.scoped.roles[node];
        let ways = self.scoped.ways(self.tree, node).expect("a form with ways");
        for (k, &asked) in ways.asked.iter().enumerate() {
            match &self.scoped.roles[asked] {
                Role::Waits(waiting) if !matches!(role, Role::Repeat { .. }) => {
                    waits(asked, *waiting, number, tasks);
                }
                _ => tasks.push(Step::Enter(asked)),
            }
            tasks.push(InSequence::Asked(node, k).into());
        }
        if let Role::Match { value, branches } = role {
            tasks.extend(branches.iter().map(|&k| InSequence::Pattern(k).into()));
            tasks.push(InSequence::Covered(node, *value).into());
        }
        tasks.extend(ways.on.iter().flatten().map(|&k| step(k, number)));
    }

    /// What a form asks has its type.
    fn is_asked(&mut self, form: usize, k: usize) {
        match &self.scoped.roles[form] {
            Role::Body { bound, .. } => {
                let of = self.typ(bound[k]);
                if self.bound.contains_key(&bound[k]) {
                    self.bind(bound[k], of);
                    // It is held over ticks (STEP-45).
                    self.soon(Later::Held {
                        got: of,
                        node: bound[k],
                        element: None,
                        among: Rc::default(),
                    });
                }
            }
            &Role::If { condition, .. } => {
                self.expect(BOOL, self.typ(condition), condition, MISFIT);
            }
            &Role::Repeat {
                times: Some(times), ..
            } => {
                self.expect(INT, self.typ(times), times, MISFIT);
            }
            _ => {}
        }
    }

    /// The type of the answer of a waiting step, whose times are a `Float` and which waits for a `Bool` or an `Option`.
    fn answers(&mut self, node: usize) -> Type {
        let Role::Waits(waiting) = self.scoped.roles[node] else {
            unreachable!("a waiting step")
        };
        let Some(until) = waiting.until else {
            return UNIT;
        };
        let of = self.typ(until);
        let out = self.types.var(self.line(until));
        self.soon(Later::Answer {
            of,
            until,
            limited: waiting.limited,
            out,
        });
        self.at_end.push(Later::Answered {
            step: node,
            out,
            waited: matches!(waiting.limited, Limited::Timeout).then_some(of),
        });
        out
    }

    /// The answer, once it is known what the step waits for (STEP-14, STEP-47): with a `:timeout` what that is then. The
    /// one to what is wrong is not wrong again (TYPE-20).
    pub(super) fn answer(&mut self, of: Type, until: usize, limited: Limited, out: Type) {
        let is_an_option = self.types.name(of) == Some(Name::Option);
        let fits = is_an_option || self.expect(BOOL, of, until, MISFIT);
        let answer = match limited {
            Limited::For => UNIT,
            _ if !fits || self.types.is_any(of) => ANY,
            Limited::Timeout => of,
            Limited::Plainly if is_an_option => self.types.args(of)[0],
            Limited::Plainly => UNIT,
        };
        self.becomes(answer, out, until);
    }

    /// What uses the answer may say what it is, also where the step waits for a hole (STEP-57), and so may a cell that
    /// begins with it (PREV-07).
    pub(super) fn is_answered(&mut self, step: usize, out: Type, waited: Option<Type>) {
        if !self.types.is_open(out) {
            return;
        }
        let mark = self.types.mark();
        for k in 0..self.cells.len() {
            let Cell { own, cell, .. } = self.cells[k];
            self.types.unify(own, cell);
        }
        if let Some(waited) = waited {
            self.types.unify(out, waited);
        }
        let used = match self.types.now(out) {
            whole @ Type::Con(_) => Some(self.types.with_nothing_known(whole)),
            whole => {
                let is_taken_apart = |&of: &Type| self.types.now(of) == whole;
                match self.types.open_texel(whole) {
                    Some(texel) => Some(self.types.now(texel)),
                    // It may be an `Option` or a `Result`, and the second it is never.
                    None if self.taken_apart.iter().any(is_taken_apart) => Some(self.option(ANY)),
                    // As long as nothing says that it is an `Option` (STEP-14).
                    None => waited.map(|_| BOOL),
                }
            }
        };
        self.types.undo(mark);
        if used.is_some() {
            self.of[step] = used;
        }
    }

    /// STEP-20: the type of its values is known, or the checker tries what a hole may be (TYPE-35).
    pub(super) fn gives_values_and_ends(&mut self, of: Type, node: usize) {
        if self.types.now(of) == UNIT || self.types.is_any(of) {
            return;
        }
        let is_unit = |node: usize| self.types.now(self.typ(node)) == UNIT;
        let stays = self.scoped.never_ending(self.tree, true, is_unit);
        let Role::Sequence(items) = &self.scoped.roles[node] else {
            unreachable!("a sequence")
        };
        if !items.iter().any(|k| stays[k]) {
            self.report("E-ABLAUF-03", self.line(node));
        }
    }

    /// Outside of a sequence E-ABLAUF-01 says all of a waiting step, a `repeat` or a `together` (STEP-03).
    pub(super) fn step_elsewhere(&mut self, parts: &[usize]) -> Type {
        let of: Vec<Type> = parts.iter().map(|&k| self.typ(k)).collect();
        self.give_up(&of);
        ANY
    }

    /// The findings on sequences that need the types of their steps: one with values that may end (STEP-20), a step to
    /// which it never comes (STEP-21), and one that lasts and gives a value (STEP-29).
    pub(super) fn of_sequences(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        if scoped.sequences.is_empty() {
            return;
        }
        let is_unit = |node: usize| self.types.now(self.typ(node)) == UNIT;
        let [never, maybe_never] =
            [false, true].map(|hole| scoped.never_ending(tree, hole, is_unit));
        let (mut found, mut options) = (Vec::new(), HashSet::new());
        let (mut valued, mut with_values) = (HashSet::new(), HashSet::new());
        let mut endless = HashSet::new();
        for sequence in &scoped.sequences.all {
            let Role::Sequence(items) = &scoped.roles[sequence.node] else {
                unreachable!("a sequence")
            };
            let gives_values = |node: usize| {
                let of = self.types.now(self.typ(node));
                of != UNIT && !self.types.is_any(of)
            };
            if gives_values(sequence.node) {
                with_values.insert(sequence.node);
            }
            if !is_unit(sequence.node) {
                valued.insert(sequence.node);
                let may_end = self.sequences.waiting_for_a_hole.contains(&sequence.node)
                    && !with_values.contains(&sequence.node)
                    && !self.is_taken(sequence.node);
                if !may_end {
                    endless.insert(sequence.node);
                }
            }
            let mut series = vec![items.clone()];
            for &(node, what) in &sequence.steps {
                if matches!(what, What::Lasts(_)) && gives_values(node) {
                    found.push(("E-ABLAUF-01", node));
                }
                let ways = match what {
                    What::Through | What::Unknown => scoped.ways(tree, node),
                    _ => None,
                };
                let (asked, on) = ways.map(|of| (of.asked, of.on)).unwrap_or_default();
                let waiting = asked.into_iter().chain([node]);
                options.extend(waiting.filter(|&node| {
                    matches!(scoped.roles[node], Role::Waits(_))
                        && self.types.name(self.typ(node)) == Some(Name::Option)
                }));
                series.extend(on);
            }
            for steps in &series {
                for pair in steps.windows(2) {
                    if never[&pair[0]] {
                        found.push(("W-HINWEIS-27", pair[1]));
                    }
                }
            }
        }
        for (code, node) in found {
            self.found_there(code, self.line(node));
        }
        let never = never.into_iter().filter(|&(_, never)| never);
        self.sequences.never_ending = never.map(|(step, _)| step).collect();
        self.sequences.options = options;
        self.sequences.staying = scoped.staying(maybe_never);
        self.sequences.valued = valued;
        self.sequences.with_values = with_values;
        self.sequences.endless = endless;
    }

    /// Whether something in the program takes the value of this expression and may expect another one than `()`.
    fn is_taken(&self, node: usize) -> bool {
        let scoped = self.scoped;
        let mut seen = HashSet::from([node]);
        let mut todo = vec![node];
        while let Some(node) = todo.pop() {
            let Some(form) = self.tree.parent(node) else {
                continue;
            };
            // The pairs of a `let` have a bracket of their own.
            let around = self.tree.parent(form).map(|form| &scoped.roles[form]);
            let given_on: Vec<usize> = match &scoped.roles[form] {
                _ if matches!(around, Some(Role::Body { bound, .. }) if bound.contains(&node)) => {
                    let mut names = scoped.bindings.iter();
                    let binding = names.position(|of| of.expression == node);
                    let uses = scoped.uses.iter().filter(|of| Some(of.binding) == binding);
                    uses.map(|of| of.node).collect()
                }
                Role::Body { body, .. }
                | Role::ResetWhen { body, .. }
                | Role::EveryWhen { body, .. }
                | Role::ForEach { body, .. }
                    if body.contains(&node) =>
                {
                    let is_last = body.last() == Some(&node);
                    is_last.then_some(form).into_iter().collect()
                }
                Role::If {
                    then, otherwise, ..
                } if [*then, *otherwise].contains(&node) => vec![form],
                Role::Match { branches, .. } if branches.contains(&node) => vec![form],
                Role::Branch { expression, .. } if *expression == node => vec![form],
                Role::Defop(defop) => {
                    let of = &scoped.defops[*defop];
                    if of.body.last() == Some(&node) && of.result != Declared::Unit {
                        return true;
                    }
                    Vec::new()
                }
                Role::Repeat { steps, .. } if steps.contains(&node) => Vec::new(),
                Role::Island | Role::Sequence(_) | Role::Together(_) => Vec::new(),
                _ => return true,
            };
            let is_a_field = |&node: &usize| {
                let leaf = self.tree.leaf(node).map(leaf::kind);
                leaf == Some(Kind::FieldPath)
            };
            if given_on.iter().any(is_a_field) {
                return true;
            }
            todo.extend(given_on.into_iter().filter(|&node| seen.insert(node)));
        }
        false
    }
}

impl From<InSequence> for Step {
    fn from(task: InSequence) -> Step {
        Step::InSequence(task)
    }
}

fn step(node: usize, number: usize) -> Step {
    InSequence::Step(node, number).into()
}

/// A waiting step: what it is worth, its times, and what it waits for.
fn waits(node: usize, waiting: Waiting, number: usize, tasks: &mut Vec<Step>) {
    match waiting.value {
        Some(value) => {
            tasks.push(Step::Enter(value));
            tasks.push(InSequence::Stays(value, number).into());
        }
        None => tasks.push(InSequence::Gives(number, UNIT, node).into()),
    }
    if let Some(limit) = waiting.limit {
        tasks.push(Step::Enter(limit));
        tasks.push(Step::Expect(FLOAT, limit));
    }
    tasks.extend(waiting.until.map(Step::Enter));
    tasks.push(InSequence::Answers(node).into());
}
