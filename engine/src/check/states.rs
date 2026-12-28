//! `states` (`94-states`): its states and its aims have one type, an enum (STATES-04), each pattern belongs to the
//! type of what it looks at (STATES-08, STATES-09, STATES-19), and a case of the enum may have no way to it
//! (STATES-23).

use std::collections::BTreeSet;

use super::types::{BOOL, DURATION, FLOAT, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::library::{BuiltIn, ERR, SOME};
use crate::part;
use crate::scope::{Line, Role};

/// What is to do in a `states`.
pub(super) enum InStates {
    /// The start has its type.
    Begins(usize, usize),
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
    /// The states that bring a function, and those whose own type is still open.
    bringing: [Vec<usize>; 2],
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
        let mut tasks = vec![Step::Enter(*start), InStates::Begins(id, *start).into()];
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
        let typed = Typed {
            sent,
            fits: true,
            bringing: Default::default(),
        };
        self.states.insert(id, typed);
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
            InStates::Begins(id, start) => self.look_for_a_function(id, start),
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
                self.look_for_a_function(states, aim);
                let want = self.type_of_the_states(states);
                let fits = self.expect(want, self.typ(aim), aim, MISFIT);
                let known = self.states.get_mut(&states).expect("the walk is in it");
                known.fits &= fits;
            }
        }
    }

    /// Whether this state brings a function, before its type meets those of the others; a case without a payload brings
    /// nothing.
    fn look_for_a_function(&mut self, states: usize, state: usize) {
        let of = self.typ(state);
        let is_bare = self.tree.leaf(state).is_none() && self.tree.children(state).len() == 1;
        let kind = match self.types.has_function(of) {
            true => 0,
            false if !is_bare && self.types.has_open(of) => 1,
            false => return,
        };
        let known = self.states.get_mut(&states).expect("the walk is in it");
        known.bringing[kind].push(state);
    }

    /// Where the aims do not fit, only that is known (TYPE-25).
    pub(super) fn leave_states(&mut self, id: usize) -> Type {
        let of = self.type_of_the_states(id);
        let Role::States { start, .. } = self.scoped.roles[id] else {
            unreachable!("a states")
        };
        self.soon(Later::States { of, start });
        let typed = self.states.remove(&id).expect("its lines are behind");
        let mut bringing = typed.bringing.into_iter();
        let states = bringing.find(|states| !states.is_empty());
        let states = states.unwrap_or(vec![start]);
        self.soon(Later::HeldInStates { of, states });
        match typed.fits {
            true => of,
            false => super::ANY,
        }
    }

    /// Only the value of an enum is a state (STATES-04).
    pub(super) fn are_states(&mut self, of: Type, start: usize) {
        let is_one = self.enum_of_type(of).is_some();
        if !is_one && !self.types.is_any(of) {
            self.report(MISFIT, self.line(start));
        }
    }

    /// A cell holds the state, and so no function stands in it (STATES-04, FN-27).
    pub(super) fn no_function_in_states(&mut self, of: Type, states: &[usize]) {
        let is_an_enum = self.enum_of_type(of).is_some();
        if !is_an_enum || !self.types.has_function(of) {
            return;
        }
        for &state in states {
            let (line, _) = self.blamed(state, MISFIT);
            self.report("E-FUNKTION-02", line);
        }
        self.give_up(&[of]);
    }

    /// The number of the enum that this type is.
    fn enum_of_type(&self, of: Type) -> Option<usize> {
        let scoped = self.scoped;
        match self.types.name(of)? {
            Name::Defined(of) => scoped.types[of].is_an_enum().then_some(of),
            Name::Option => Some(scoped.option),
            Name::Result => Some(scoped.built_in(BuiltIn::Result)),
            _ => None,
        }
    }

    /// The start and each aim of a `states`: the expressions that build its states.
    fn states_built(&self, start: usize, groups: &[usize]) -> Vec<usize> {
        let aims = self.scoped.lines_of(groups).map(|(_, line)| line);
        let aims = aims.filter(|line| !line.goes_back).map(|line| line.aim);
        [start].into_iter().chain(aims).collect()
    }

    /// The case that an expression builds, where the text says it: also by a name that something else has, too, if this
    /// enum, that of the `states`, has the case.
    fn written_case(&self, aim: usize, states: usize) -> Option<(usize, usize)> {
        match &self.scoped.roles[aim] {
            Role::Hole { .. } => {
                let mut cases = self.scoped.types[states].names.parts.iter();
                let head = self.tree.head(aim)?;
                Some((states, cases.position(|case| case == head)?))
            }
            Role::Case { of, case, .. } => Some((*of, *case)),
            Role::Generic { of, .. } => {
                let (of, case) = of.case()?;
                Some((self.scoped.built_in(of), case))
            }
            _ => None,
        }
    }

    /// `E-ZUSTAND-01` at each state of a `states` that brings events, which live for one tick only (STATES-35).
    pub(super) fn events_in_states(&mut self) {
        let scoped = self.scoped;
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::States { start, groups, .. } = role else {
                continue;
            };
            let typ = self.typ(id);
            let Some(of) = self.enum_of_type(typ) else {
                continue;
            };
            let mut holding = Vec::new();
            for case in 0..scoped.types[of].names.parts.len() {
                if self.brings_events(typ, of, case) {
                    holding.push((of, case));
                }
            }
            // Of a case that an enum before it has, too, the model reads what that one holds.
            let elsewhere = scoped.types[of].meant_elsewhere.iter();
            let elsewhere: Vec<_> = elsewhere
                .filter_map(|&case| Some((case, scoped.first_of_a_case(of, case)?)))
                .collect();
            for (case, (of_first, first)) in elsewhere {
                let first = self.brings_events(typ, of_first, first);
                if first != holding.contains(&(of, case)) {
                    self.unstated.get_or_insert(part::FAULT);
                }
            }
            if holding.is_empty() {
                continue;
            }
            let built = self.states_built(*start, groups);
            let brings = |&state: &usize| {
                self.written_case(state, of)
                    .is_none_or(|case| holding.contains(&case))
            };
            let mut bringing: Vec<usize> = built.iter().copied().filter(brings).collect();
            if bringing.is_empty() {
                bringing.push(*start);
            }
            let lines = bringing.into_iter();
            let lines: BTreeSet<u32> = lines.map(|state| self.blamed(state, MISFIT).0).collect();
            for line in lines {
                self.found_there("E-ZUSTAND-01", line);
            }
        }
    }

    /// Whether a case holds events, also deeper in its payload.
    fn brings_events(&mut self, typ: Type, of: usize, case: usize) -> bool {
        let mut parts = self.payload_of(typ, of, case).into_iter();
        parts.any(|part| self.carries_events(part))
    }

    /// The types of the payload of a case of an enum of this type.
    fn payload_of(&mut self, typ: Type, of: usize, case: usize) -> Vec<Type> {
        let args = self.types.args(typ).to_vec();
        match self.types.name(typ) {
            Some(Name::Option) => Vec::from_iter((case == SOME).then(|| args[0])),
            Some(Name::Result) => vec![args[usize::from(case == ERR)]],
            _ => self.payload(of, case, 0).1,
        }
    }

    fn carries_events(&mut self, of: Type) -> bool {
        self.carries(of, |types, of| types.name(of) == Some(Name::Events))
    }

    pub(super) fn time_of_a_state(&mut self, id: usize) -> Type {
        let of: Vec<Type> = self.args(id).iter().map(|&k| self.typ(k)).collect();
        self.give_up(&of);
        DURATION
    }

    /// The first case with this name in the text of the program.
    fn first_case_named(&self, name: &str) -> Option<usize> {
        let tree = self.tree;
        let enums = tree.tops().iter();
        let enums = enums.filter(|&&top| tree.head(top) == Some("defenum"));
        let mut cases = enums.flat_map(|&top| tree.children(top).iter().skip(2));
        cases.find(|&&case| tree.head(case) == Some(name)).copied()
    }

    /// W-HINWEIS-29 at each case of the enum to which neither the `start` nor an aim leads, where the text of each
    /// says which case it is (STATES-23).
    pub(super) fn states_without_a_way(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::States { start, groups, .. } = role else {
                continue;
            };
            let Some(of) = self.enum_of_type(self.typ(id)) else {
                continue;
            };
            let names = &scoped.types[of].names.parts;
            // Where one is a case of another enum, which has a finding there, nothing says which of these is meant.
            let of_this_enum = |state: &usize| {
                let (to, case) = self.written_case(*state, of)?;
                let name = &scoped.types[to].names.parts[case];
                names.contains(name).then_some(name)
            };
            let built = self.states_built(*start, groups);
            let written: Option<Vec<_>> = built.iter().map(of_this_enum).collect();
            let Some(written) = written else {
                continue;
            };
            for case in 0..names.len() {
                // Of two cases of one name only one counts.
                if !written.contains(&&names[case]) && !names[..case].contains(&names[case]) {
                    // One of the library stands nowhere in the program.
                    let defined = scoped.types[of]
                        .node
                        .map(|node| tree.children(node)[2 + case]);
                    let at = defined.unwrap_or(id);
                    // The model puts it at the first case of this name, of whatever enum that is.
                    let first = self.first_case_named(&names[case]);
                    match first.is_none_or(|first| self.line(first) == self.line(at)) {
                        true => self.found_there("W-HINWEIS-29", self.line(at)),
                        false => {
                            self.unstated.get_or_insert(part::FAULT);
                        }
                    }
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
