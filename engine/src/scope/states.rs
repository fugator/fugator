//! `states` (`94-states`): how it, its groups and their lines are written (STATES-01, STATES-02, STATES-07,
//! STATES-27), what the patterns in it bind (STATES-09), what is pure in it like the body of a `fn` (STATES-25,
//! STATES-26), and where a `(state-time)` has a state whose time it is (STATES-20 to STATES-22).

use super::sequence::What;
use super::{Context, Frame, Role, Step, Walk};
use crate::leaf::{self, Kind};
use crate::module;
use crate::read::Tree;

/// A line of a group (STATES-02).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    /// The state to which it leads, or the pattern of the one to which it goes back (STATES-19).
    pub(crate) aim: usize,
    pub(crate) goes_back: bool,
    /// The pattern behind `:on`, and what stands behind `:after` and `:when`.
    pub(crate) on: Option<usize>,
    pub(crate) after: Option<usize>,
    pub(crate) when: Option<usize>,
}

/// Whose time a `(state-time)` says.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Timing {
    /// That of the state with which the group around it computes: this group (STATES-20).
    Here(usize),
    /// That of the `states` to which the name in this use is bound (STATES-21).
    Of(usize),
    /// That of the `states` which may still come where this leaf, a hole or a name for one, stands (FIND-17).
    Open(usize),
    /// Nobody's (STATES-22).
    Nothing,
}

/// The parts of a `states`.
struct Parts<'t> {
    start: usize,
    events: Option<usize>,
    groups: &'t [usize],
}

fn parts_of<'t>(tree: &'t Tree<'_>, node: usize) -> Option<Parts<'t>> {
    let (&start, rest) = tree.children(node).get(1..)?.split_first()?;
    let (events, groups) = match *rest {
        [word, events, ..] if tree.leaf(word) == Some(":events") => (Some(events), &rest[2..]),
        _ => (None, rest),
    };
    (!groups.is_empty()).then_some(Parts {
        start,
        events,
        groups,
    })
}

/// The pattern and the lines of a group, `(muster zeile …)`.
fn group_of<'t>(tree: &'t Tree<'_>, node: usize) -> Option<(usize, &'t [usize])> {
    let (&pattern, lines) = tree.call_of(node)?.split_first()?;
    (!lines.is_empty()).then_some((pattern, lines))
}

/// `(to ziel :on m :when c)` or `(back-to muster …)`: behind the aim at least one word, each once, and `:on` not
/// beside `:after` (STATES-02, STATES-07).
fn line_of(tree: &Tree<'_>, node: usize) -> Option<Line> {
    let &[head, aim, ref words @ ..] = tree.call_of(node)? else {
        return None;
    };
    let goes_back = match tree.leaf(head)? {
        "to" => false,
        "back-to" => true,
        _ => return None,
    };
    let mut line = Line {
        aim,
        goes_back,
        on: None,
        after: None,
        when: None,
    };
    for pair in words.chunks(2) {
        let &[word, value] = pair else {
            return None;
        };
        let place = match tree.leaf(word)? {
            ":on" => &mut line.on,
            ":after" => &mut line.after,
            ":when" => &mut line.when,
            _ => return None,
        };
        if place.replace(value).is_some() {
            return None;
        }
    }
    (!words.is_empty() && !(line.on.is_some() && line.after.is_some())).then_some(line)
}

impl Walk<'_, '_> {
    /// `(states start :events e (muster zeile …) …)` (STATES-01).
    pub(super) fn states_form(&mut self, node: usize, context: Context) {
        let tree = self.tree;
        let Some(parts) = parts_of(tree, node) else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        let mut wrong = Vec::new();
        for &group in parts.groups {
            let Some((_, lines)) = group_of(tree, group) else {
                wrong.push(group);
                continue;
            };
            wrong.extend(lines.iter().filter(|&&line| {
                // STATES-27.
                line_of(tree, line).is_none_or(|of| of.on.is_some() && parts.events.is_none())
            }));
        }
        if !wrong.is_empty() {
            for part in wrong {
                self.found("E-FORM-03", self.line(part));
            }
            return self.apart(node, &[], context);
        }
        self.out.roles[node] = Role::States {
            start: parts.start,
            events: parts.events,
            groups: parts.groups.to_vec(),
        };
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        for &group in parts.groups.iter().rev() {
            self.steps.push(Step::Group(group, node, context));
        }
        if let Some(events) = parts.events {
            self.steps.push(Step::Enter(events, context));
        }
        self.enter_pure(parts.start, &[parts.start], context);
    }

    /// These expressions are pure like the body of a `fn` that stands at `place` (STATES-25, STATES-26).
    fn enter_pure(&mut self, place: usize, expressions: &[usize], context: Context) {
        self.steps.push(Step::PureDone);
        for &expression in expressions.iter().rev() {
            self.steps.push(Step::Enter(expression, context));
        }
        self.steps.push(Step::Pure(place));
    }

    /// A group: the names of its pattern hold in all its lines (STATES-09). It is no context for `(entered?)`
    /// (STATES-18).
    pub(super) fn group_of_states(&mut self, node: usize, states: usize, context: Context) {
        let (pattern, lines) = group_of(self.tree, node).expect("a group");
        let frame = self.frames.len();
        let names = self.pattern(node, pattern, states, frame);
        self.out.roles[node] = Role::Group {
            pattern,
            lines: lines.to_vec(),
        };
        self.out.order.push(node);
        self.frames.push(Frame {
            ready: usize::MAX,
            names,
        });
        self.steps.push(Step::Exit(frame));
        for &line in lines.iter().rev() {
            self.steps.push(Step::Line(line, states, context));
        }
    }

    /// A line: the names of the pattern behind `:on` hold in its aim and behind its `:when`, and those of a pattern
    /// behind `back-to` nowhere (STATES-09).
    pub(super) fn line_of_states(&mut self, node: usize, states: usize, context: Context) {
        let line = line_of(self.tree, node).expect("a line");
        let frame = self.frames.len();
        let mut names = Vec::new();
        if let Some(on) = line.on {
            names = self.pattern(node, on, states, frame);
        }
        self.frames.push(Frame {
            ready: usize::MAX,
            names,
        });
        self.out.roles[node] = Role::Line(line);
        self.out.order.push(node);
        if line.goes_back {
            let frame = self.frames.len();
            let names = self.pattern(line.aim, line.aim, states, frame);
            self.frames.push(Frame {
                ready: usize::MAX,
                names,
            });
            self.leave_frame(frame);
        }
        self.steps.push(Step::Exit(frame));
        let aim = (!line.goes_back).then_some(line.aim);
        if line.on.is_some() {
            // It computes once for each event that fits (STATES-25), as a `fn` for each call.
            let expressions: Vec<usize> = aim.into_iter().chain(line.when).collect();
            return self.enter_pure(node, &expressions, context);
        }
        for expression in [line.when, line.after].into_iter().flatten() {
            self.steps.push(Step::Enter(expression, context));
        }
        if let Some(aim) = aim {
            self.enter_pure(aim, &[aim], context);
        }
    }

    /// `(state-time)` or `(state-time x)`: whose time it is, the whole program shows ([`Walk::times_of_states`]).
    pub(super) fn state_time_form(&mut self, node: usize, children: &[usize], context: Context) {
        self.out.roles[node] = Role::StateTime(Timing::Nothing);
        self.children(node, &children[1..], context);
    }

    /// Whose time each `(state-time)` says; `E-AUTOMAT-01` where it is nobody's (STATES-22).
    pub(super) fn times_of_states(&mut self) {
        let mut found = Vec::new();
        for node in 0..self.out.roles.len() {
            if !matches!(self.out.roles[node], Role::StateTime(_)) {
                continue;
            }
            let timing = match *self.tree.children(node) {
                [_] => self.group_behind_when(node).map(Timing::Here),
                // A name that nobody knows says that already (LET-08); of one that the language or the library gives, no
                // `let` binds it.
                [_, name]
                    if self.is_a_name_nobody_binds(name)
                        && matches!(self.out.roles[name], Role::Hole { .. } | Role::Apart(_))
                        && !self.is_given(name) =>
                {
                    continue;
                }
                [_, name] if self.may_become_states(name) => {
                    self.out.roles[node] = Role::StateTime(Timing::Open(name));
                    continue;
                }
                [_, name] => self.use_of_states(name).map(Timing::Of),
                _ => None,
            };
            let states = match timing {
                Some(Timing::Here(group)) => self.tree.parent(group),
                Some(Timing::Of(used)) => {
                    let binding = &self.out.bindings[self.out.uses[used].binding];
                    // STATES-34.
                    if self.is_computed_once(binding.form()) {
                        found.push(node);
                    }
                    Some(binding.expression)
                }
                _ => None,
            };
            self.out.timed.extend(states);
            match timing {
                Some(timing) => self.out.roles[node] = Role::StateTime(timing),
                None => found.push(node),
            }
        }
        for node in found {
            self.found("E-AUTOMAT-01", self.line(node));
        }
    }

    /// Whether a sequence computes what this `let` binds only when it comes to it: it goes through the `let`, or that stands
    /// in an action or in a condition that it asks (STEP-23).
    fn is_computed_once(&self, form: usize) -> bool {
        let steps = self.out.sequences.all.iter().flat_map(|of| &of.steps);
        steps.into_iter().any(|&(node, what)| match what {
            What::Through => node == form,
            What::Acts | What::Asked => (node..self.out.ends[node]).contains(&form),
            _ => false,
        })
    }

    /// Whether this may still become the `states` whose time is meant: it is a hole or a form that is like one, or a `let`
    /// binds this name to one (FIND-12, FIND-17).
    fn may_become_states(&self, leaf: usize) -> bool {
        let bound = |used: usize| self.out.bindings[self.out.uses[used].binding].expression;
        // A call that lacks only its operator gives something else.
        let is_headless = |node: usize| matches!(self.out.roles[node], Role::Hole { .. });
        let is_like_one =
            |node: usize| !is_headless(node) && self.out.is_unfinished(self.tree, node);
        let is_a_hole = |node: usize| self.is_a_hole(node) || is_like_one(node);
        is_a_hole(leaf)
            || match self.out.roles[leaf] {
                Role::Name(used) if self.tree.name(leaf).is_some() => {
                    let form = self.out.bindings[self.out.uses[used].binding].form();
                    self.out.roles[form].is_let() && is_a_hole(bound(used))
                }
                _ => false,
            }
    }

    /// The use, where the leaf is the name alone of what a `let` binds to a `states`.
    fn use_of_states(&self, leaf: usize) -> Option<usize> {
        let (Some(_), Role::Name(used)) = (self.tree.name(leaf), &self.out.roles[leaf]) else {
            return None;
        };
        let binding = &self.out.bindings[self.out.uses[*used].binding];
        let is_one = self.out.roles[binding.form()].is_let()
            && matches!(self.out.roles[binding.expression], Role::States { .. });
        is_one.then_some(*used)
    }

    /// Whether the leaf is a name, or a path that begins with one, that no form binds or defines.
    fn is_a_name_nobody_binds(&self, leaf: usize) -> bool {
        let names = self
            .tree
            .leaf(leaf)
            .is_some_and(|text| match leaf::kind(text) {
                Kind::Name => true,
                Kind::FieldPath => super::name_before(text).is_some(),
                _ => false,
            });
        names && !matches!(self.out.roles[leaf], Role::Name(_)) && !self.out.defined.contains(&leaf)
    }

    /// Whether the language or the library gives the name at this leaf, also one before a field. A `frame` is only a step of
    /// a sequence.
    fn is_given(&self, leaf: usize) -> bool {
        let text = self.tree.leaf(leaf).unwrap_or_default();
        text != "frame" && module::is_given(super::name_before(text).unwrap_or(text))
    }

    /// The group of the innermost `states` around a node, where the node stands behind the `:when` of one of its
    /// lines.
    fn group_behind_when(&self, node: usize) -> Option<usize> {
        let up = |&at: &usize| self.tree.parent(at);
        let mut around = std::iter::successors(Some(node), up);
        let mut inner = [None; 3];
        let states = around.find(|&at| {
            let is_one = matches!(self.out.roles[at], Role::States { .. }) && at != node;
            if !is_one {
                inner = [Some(at), inner[0], inner[1]];
            }
            is_one
        });
        states?;
        // The group, the line in it, and what of that line holds the node.
        let [Some(group), Some(line), Some(part)] = inner else {
            return None;
        };
        match self.out.roles[line] {
            Role::Line(of) if of.when == Some(part) => Some(group),
            _ => None,
        }
    }
}

/// Whether a line begins with this word (STATES-02).
pub(crate) fn begins_a_line(word: &str) -> bool {
    matches!(word, "to" | "back-to")
}
