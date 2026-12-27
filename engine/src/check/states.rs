//! `states` (`94-states`): its states and its aims have one type, an enum (STATES-04), each pattern belongs to the
//! type of what it looks at (STATES-08, STATES-09, STATES-19), and a case of the enum may have no way to it
//! (STATES-23).

use super::types::{BOOL, DURATION, FLOAT, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::library::BuiltIn;
use crate::part;
use crate::scope::{Line, Role};

/// What is to do in a `states`.
pub(super) enum InStates {
    /// What stands behind `:events` has its type.
    Sent(usize),
    /// The pattern of a group gets the type of the states.
    Holds { states: usize, pattern: usize },
    /// The one behind `:on` gets that of the events.
    Fits { states: usize, pattern: usize },
    /// An aim has its type.
    Aims { states: usize, aim: usize },
}

impl From<InStates> for Step {
    fn from(task: InStates) -> Step {
        Step::InStates(task)
    }
}

/// What the checker knows of a `states` while it is in it.
pub(super) struct Typed {
    /// The type of its events.
    sent: Type,
    /// Whether each aim has the type of the states so far.
    fits: bool,
}

impl Checker<'_, '_> {
    /// The start, the events, and then each line in the order of the rules: the pattern behind `:on`, the aim, and
    /// what stands behind `:after` and `:when`.
    pub(super) fn enter_states(&mut self, id: usize) {
        let scoped = self.scoped;
        let Role::States {
            start,
            events,
            groups,
        } = &scoped.roles[id]
        else {
            unreachable!("a states")
        };
        let mut tasks = vec![Step::Enter(*start)];
        if let Some(events) = *events {
            tasks.push(Step::Enter(events));
            tasks.push(InStates::Sent(id).into());
        }
        for (pattern, line) in scoped.lines_of(groups) {
            tasks.extend(pattern.map(|pattern| {
                Step::InStates(InStates::Holds {
                    states: id,
                    pattern,
                })
            }));
            if let Some(pattern) = line.on {
                tasks.push(
                    InStates::Fits {
                        states: id,
                        pattern,
                    }
                    .into(),
                );
            }
            let aim = line.aim;
            if line.goes_back {
                tasks.push(
                    InStates::Holds {
                        states: id,
                        pattern: aim,
                    }
                    .into(),
                );
            } else {
                tasks.push(Step::Enter(aim));
                tasks.push(InStates::Aims { states: id, aim }.into());
            }
            for (want, given) in [(FLOAT, line.after), (BOOL, line.when)] {
                if let Some(given) = given {
                    tasks.push(Step::Enter(given));
                    tasks.push(Step::Expect(want, given));
                }
            }
        }
        tasks.push(Step::Leave(id));
        self.steps.extend(tasks.into_iter().rev());
        let sent = self.types.var(self.line(id));
        self.states.insert(id, Typed { sent, fits: true });
    }

    /// The type of the states is that of the `start`.
    fn type_of_the_states(&self, id: usize) -> Type {
        match self.scoped.roles[id] {
            Role::States { start, .. } => self.typ(start),
            _ => unreachable!("a states"),
        }
    }

    pub(super) fn in_states(&mut self, task: InStates) {
        match task {
            InStates::Sent(id) => {
                let Role::States {
                    events: Some(events),
                    ..
                } = self.scoped.roles[id]
                else {
                    unreachable!("a states with events")
                };
                let want = self.types.made(Name::Events, &[self.states[&id].sent]);
                self.expect(want, self.typ(events), events, MISFIT);
            }
            InStates::Holds { states, pattern } => {
                self.pattern(pattern, self.type_of_the_states(states));
            }
            InStates::Fits { states, pattern } => self.pattern(pattern, self.states[&states].sent),
            InStates::Aims { states, aim } => {
                let want = self.type_of_the_states(states);
                let fits = self.expect(want, self.typ(aim), aim, MISFIT);
                let known = self.states.get_mut(&states).expect("the walk is in it");
                known.fits &= fits;
            }
        }
    }

    /// Where the aims do not fit, only that is known (TYPE-25).
    pub(super) fn leave_states(&mut self, id: usize) -> Type {
        let of = self.type_of_the_states(id);
        let Role::States { start, .. } = self.scoped.roles[id] else {
            unreachable!("a states")
        };
        self.soon(Later::States { of, start });
        match self.states.remove(&id).expect("its lines are behind").fits {
            true => of,
            false => super::ANY,
        }
    }

    /// Only the value of an enum is a state (STATES-04).
    pub(super) fn are_states(&mut self, of: Type, start: usize) {
        let is_one = self.is_an_enum(of) || self.types.name(of) == Some(Name::Option);
        if !is_one && !self.types.is_any(of) {
            self.report(MISFIT, self.line(start));
        }
    }

    pub(super) fn time_of_a_state(&mut self, id: usize) -> Type {
        let of: Vec<Type> = self.args(id).iter().map(|&k| self.typ(k)).collect();
        self.give_up(&of);
        DURATION
    }

    /// W-HINWEIS-29 at each case of the enum to which neither the `start` nor an aim leads, where the text of each
    /// says which case it is (STATES-23).
    pub(super) fn states_without_a_way(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::States { start, groups, .. } = role else {
                continue;
            };
            let aims = scoped.lines_of(groups).map(|(_, line)| line);
            let aims = aims.filter(|line| !line.goes_back).map(|line| line.aim);
            let aims: Vec<usize> = [*start].into_iter().chain(aims).collect();
            let case = |&aim: &usize| match scoped.roles[aim] {
                Role::Case { of, case, .. } => Some((of, case)),
                Role::Generic { of, .. } => of.case().map(|(of, case)| (scoped.built_in(of), case)),
                _ => None,
            };
            let written: Option<Vec<(usize, usize)>> = aims.iter().map(case).collect();
            let of = match self.types.name(self.typ(id)) {
                Some(Name::Defined(of)) if scoped.types[of].is_an_enum() => of,
                Some(Name::Option) => scoped.option,
                Some(Name::Result) => scoped.built_in(BuiltIn::Result),
                _ => continue,
            };
            let Some(written) = written else {
                // The model takes the call of a value that has the name of a case for that case.
                let names = &scoped.types[of].names.parts;
                let calls_one = |&aim: &usize| {
                    matches!(scoped.roles[aim], Role::Apply(_))
                        && tree
                            .head(aim)
                            .is_some_and(|head| names.iter().any(|name| name == head))
                };
                if let Some(&aim) = aims.iter().find(|aim| calls_one(aim)) {
                    self.place.get_or_insert((part::FAULT, aim));
                    self.unstated.get_or_insert(part::FAULT);
                }
                continue;
            };
            for case in 0..scoped.types[of].names.parts.len() {
                if !written.contains(&(of, case)) {
                    // One of the library stands nowhere in the program.
                    let defined = scoped.types[of]
                        .node
                        .map(|node| tree.children(node)[2 + case]);
                    let at = defined.unwrap_or(id);
                    self.found_there("W-HINWEIS-29", self.line(at));
                }
            }
        }
    }
}

impl crate::scope::Scoped {
    /// The lines of these groups in the order of the text, each first one of a group with the pattern of that.
    pub(crate) fn lines_of(&self, groups: &[usize]) -> impl Iterator<Item = (Option<usize>, Line)> {
        groups.iter().flat_map(|&group| {
            let Role::Group { pattern, lines } = &self.roles[group] else {
                unreachable!("a group")
            };
            lines
                .iter()
                .enumerate()
                .map(|(k, &line)| match self.roles[line] {
                    Role::Line(line) => ((k == 0).then_some(*pattern), line),
                    _ => unreachable!("a line"),
                })
        })
    }
}
