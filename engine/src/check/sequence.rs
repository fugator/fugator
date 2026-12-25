//! `sequence` (`91-sequences`): the waiting steps give the sequence its value (STEP-17), and as an expression
//! each step is `Unit` (STEP-40).
//!
//! A form through which a sequence goes is no expression, and so it has no type: the steps in it have theirs, one
//! after the other in the order of the text.

use std::collections::HashSet;

use super::types::{ANY, BOOL, FLOAT, INT, Name, Type, UNIT};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::part::FAULT;
use crate::scope::{Limited, Role, Waiting, What};

/// What the waiting steps of a sequence, or of the parts of a `together`, give so far.
struct Given {
    /// The type that all of them have.
    value: Type,
    /// Whether there is one, and whether all of them fit.
    is_any: bool,
    fit: bool,
}

/// The sequences that the walk is in.
#[derive(Default)]
pub(super) struct Sequences {
    given: Vec<Given>,
    /// The steps behind which nothing comes (STEP-20).
    pub(super) never_ending: HashSet<usize>,
    /// The sequences that give other values than `()`, or of which nobody knows what they give.
    pub(super) valued: HashSet<usize>,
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
    /// All steps are behind.
    End(usize),
}

impl Checker<'_, '_> {
    fn then_in(&mut self, tasks: Vec<Step>) {
        self.steps.extend(tasks.into_iter().rev());
    }

    pub(super) fn enter_sequence(&mut self, id: usize, steps: &[usize]) {
        let value = self.types.var(self.line(id));
        let number = self.begins(value);
        let mut tasks: Vec<Step> = steps.iter().map(|&k| step(k, number)).collect();
        tasks.push(Step::InSequence(InSequence::End(number)));
        tasks.push(Step::Leave(id));
        self.then_in(tasks);
    }

    fn begins(&mut self, value: Type) -> usize {
        self.sequences.given.push(Given {
            value,
            is_any: false,
            fit: true,
        });
        self.sequences.given.len() - 1
    }

    /// The type of the values of its waiting steps; without one it only acts, and is `Unit` (STEP-17).
    pub(super) fn leave_sequence(&mut self, id: usize) -> Type {
        let given = self.sequences.given.pop().expect("its steps are behind");
        if !given.is_any {
            let sequences = &self.scoped.sequences;
            let steps = &sequences.all[sequences.number(id)].steps;
            // What the checker does not know may be a step with a value.
            return match steps.iter().any(|&(_, what)| what == What::Unknown) {
                true => ANY,
                false => UNIT,
            };
        }
        match given.fit {
            true => self.no_function(given.value, id),
            false => ANY,
        }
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
            InSequence::End(number) => self.sequences.given.truncate(number + 1),
        }
    }

    /// What a waiting step is worth while the sequence stands in it; all give one type (STEP-17).
    fn worth(&mut self, number: usize, of: Type, node: usize) {
        let value = self.sequences.given[number].value;
        let fits = self.expect(value, of, node, MISFIT);
        let given = &mut self.sequences.given[number];
        given.is_any = true;
        given.fit &= fits;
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
                let inside = self.begins(UNIT);
                tasks.extend(parts.iter().map(|&k| step(k, inside)));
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
        out
    }

    /// The answer, once it is known what the step waits for (STEP-14, STEP-47): with a `:timeout` what that is then.
    pub(super) fn answer(&mut self, of: Type, until: usize, limited: Limited, out: Type) {
        let is_an_option = self.types.name(of) == Some(Name::Option);
        if !is_an_option {
            self.expect(BOOL, of, until, MISFIT);
        }
        let answer = match limited {
            Limited::For => UNIT,
            Limited::Timeout => of,
            Limited::Plainly if is_an_option => self.types.args(of)[0],
            Limited::Plainly if self.types.is_any(of) => ANY,
            Limited::Plainly => UNIT,
        };
        self.types.unify(out, answer);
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
        let never_ending = |hole: &dyn Fn(usize) -> bool| scoped.never_ending(tree, hole, &is_unit);
        let never = never_ending(&|_| false);
        let maybe_never = never_ending(&|_| true);
        // The model takes a `use` or a `module` in place of a step for one that ends, against FIND-12.
        let has_one = (0..scoped.roles.len()).any(|node| scoped.is_a_nested_module(tree, node));
        let to_the_model =
            has_one.then(|| never_ending(&|node| scoped.is_unknown_by_a_hole(tree, node)));
        let (mut found, mut valued) = (Vec::new(), HashSet::new());
        let mut is_misread = false;
        for sequence in &scoped.sequences.all {
            let Role::Sequence(items) = &scoped.roles[sequence.node] else {
                unreachable!("a sequence")
            };
            let gives_values = |node: usize| {
                let of = self.types.now(self.typ(node));
                of != UNIT && !self.types.is_any(of)
            };
            if gives_values(sequence.node) {
                if !items.iter().any(|k| maybe_never[k]) {
                    found.push(("E-ABLAUF-03", sequence.node));
                } else if let Some(never) = &to_the_model {
                    is_misread |= !items.iter().any(|k| never[k]);
                }
            }
            if self.types.now(self.typ(sequence.node)) != UNIT {
                valued.insert(sequence.node);
            }
            let mut series = vec![items.clone()];
            for &(node, what) in &sequence.steps {
                match what {
                    What::Lasts(_) if gives_values(node) => found.push(("E-ABLAUF-01", node)),
                    What::Through | What::Unknown => {
                        series.extend(scoped.ways(tree, node).into_iter().flat_map(|of| of.on));
                    }
                    _ => {}
                }
            }
            for steps in &series {
                for pair in steps.windows(2) {
                    if never[&pair[0]] {
                        found.push(("W-HINWEIS-27", pair[1]));
                    }
                }
            }
        }
        if is_misread {
            self.unstated.get_or_insert(FAULT);
        }
        for (code, node) in found {
            // A step that is a chain begins where that does.
            let of_the_chain = tree.nodes()[node].chain();
            let of_the_chain =
                of_the_chain.filter(|_| code == "W-HINWEIS-27" && tree.is_a_chain(node));
            self.found_there(code, of_the_chain.unwrap_or(self.line(node)));
        }
        let never = never.into_iter().filter(|&(_, never)| never);
        self.sequences.never_ending = never.map(|(step, _)| step).collect();
        self.sequences.valued = valued;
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
