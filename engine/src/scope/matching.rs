//! `match` (`58-match`) and `xfade` (`63-transitions`): the forms, their patterns and the names they
//! bind (MATCH-01, MATCH-02, MATCH-09, MATCH-10, FADE-22, FADE-23, FADE-49).

use std::collections::HashSet;

use super::{Context, Frame, Hole, NON_FINITE, Role, Step, Walk};
use crate::civil;
use crate::leaf::{self, Kind};
use crate::library::Generic;
use crate::module;
use crate::part;
use crate::read::Tree;
use crate::stateful::Stateful;

/// What stands in an `xfade` that is written as one.
pub(super) struct Fading<'t> {
    pub(super) value: usize,
    pub(super) time: Option<usize>,
    resets: bool,
    pub(super) branches: &'t [usize],
}

/// The branches of a `match` that is written as `(match wert (muster ausdruck) …)` (MATCH-09).
pub(super) fn branches_of_a_match<'t>(tree: &'t Tree<'_>, node: usize) -> Option<&'t [usize]> {
    let branches = tree.children(node).get(2..)?;
    are_branches(tree, branches).then_some(branches)
}

/// Whether these are branches, each a pattern and an expression, and at least one.
fn are_branches(tree: &Tree<'_>, branches: &[usize]) -> bool {
    let is_a_pair = |&k: &usize| tree.call_of(k).is_some_and(|pair| pair.len() == 2);
    !branches.is_empty() && branches.iter().all(is_a_pair)
}

/// What stands in an `xfade` that is written as
/// `(xfade gewichte :time t :inactive :freeze (muster ausdruck) …)` (FADE-22, FADE-23).
pub(super) fn fading_of<'t>(tree: &'t Tree<'_>, node: usize) -> Option<Fading<'t>> {
    let children = tree.children(node);
    let mut branches = children.get(2..)?;
    let (mut time, mut inactive) = (None, None);
    while let Some((&first, others)) = branches.split_first() {
        let option = match tree.leaf(first) {
            Some(":time") => &mut time,
            Some(":inactive") => &mut inactive,
            _ => break,
        };
        let (&given, rest) = others.split_first()?;
        if option.replace(given).is_some() {
            return None;
        }
        branches = rest;
    }
    let resets = match inactive.map(|k| tree.leaf(k)) {
        None | Some(Some(":freeze")) => false,
        Some(Some(":reset")) => true,
        Some(_) => return None,
    };
    are_branches(tree, branches).then_some(Fading {
        value: children[1],
        time,
        resets,
        branches,
    })
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(match wert (muster ausdruck) …)` (MATCH-09).
    pub(super) fn match_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some(branches) = branches_of_a_match(self.tree, node) else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        let value = children[1];
        self.out.roles[node] = Role::Match {
            value,
            branches: branches.to_vec(),
        };
        self.steps.push(Step::Leave(node));
        for &branch in branches.iter().rev() {
            self.steps.push(Step::Branch(branch, value, context, None));
        }
        self.steps.push(Step::Enter(value, context));
    }

    /// `(is value F)` stands for a `match` over the value whose first branch has the pattern of the case `F`
    /// (LIB-56), and `(became? value F)` for a `rising` over that `is` (STATE-09, STATE-10).
    pub(super) fn is_form(&mut self, node: usize, children: &[usize], context: Context) {
        let written = match *children {
            [_, value, case] => self.name(case).map(|name| (value, name)),
            _ => None,
        };
        let Some((value, name)) = written else {
            // What stands first is the value, but for a name that may be the case.
            let first = children.get(1).filter(|&&first| {
                let name = self.name(first);
                !name.is_some_and(leaf::begins_with_a_capital)
            });
            let parts: Vec<usize> = first.copied().into_iter().collect();
            return self.broken(node, "E-FORM-03", &parts, context);
        };
        let case = self.case_named(name);
        if case.is_none() {
            self.unknown_case(children[2], name);
        }
        self.steps.push(Step::Leave(node));
        let is = match self.tree.head(node) {
            Some("became?") => {
                let is = children[2];
                self.out.roles[node] = Role::Stateful {
                    of: Stateful::Became,
                    args: vec![is],
                    branch: context.branch,
                    reader: context.reader,
                };
                self.site(node, context);
                self.steps.push(Step::Leave(is));
                is
            }
            _ => node,
        };
        self.out.roles[is] = Role::Is { value, case };
        self.steps.push(Step::Enter(value, context));
    }

    /// Nobody knows the case that stands here ([`Walk::what_is_no_case`]).
    fn unknown_case(&mut self, node: usize, case: &'a str) {
        self.unknown_cases.push((node, case));
        self.opened += 1;
    }

    /// The enum that has a case of this name, and the number of the case.
    fn case_named(&self, name: &str) -> Option<(usize, usize)> {
        let of_the_built_in = || {
            let (of, case) = Generic::of(name)?.case()?;
            Some((self.out.built_in(of), case))
        };
        let of_a_weekday = || Some((self.out.weekday, civil::weekday(name)?));
        let known = self.definitions.cases.get(name).copied();
        known.or_else(of_the_built_in).or_else(of_a_weekday)
    }

    /// `(xfade gewichte :time t :inactive :freeze (muster ausdruck) …)` (FADE-22, FADE-23).
    pub(super) fn fade_form(&mut self, node: usize, context: Context) {
        let Some(fading) = fading_of(self.tree, node) else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        let Fading {
            value,
            time,
            resets,
            branches,
        } = fading;
        self.out.roles[node] = Role::Fade {
            value,
            time,
            resets,
            branches: branches.to_vec(),
        };
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        for &branch in branches.iter().rev() {
            self.steps
                .push(Step::Branch(branch, value, context, Some(node)));
        }
        for given in time.into_iter().chain([value]) {
            self.steps.push(Step::Enter(given, context));
        }
    }

    /// A branch: its names have the parts of the value from the start, and hold in its expression. It is a
    /// context for `(entered?)` like the branch of an `if` (ENTER-16, FADE-27).
    pub(super) fn branch_of_a_match(
        &mut self,
        node: usize,
        value: usize,
        context: Context,
        fade: Option<usize>,
    ) {
        let &[pattern, expression] = self.call_of(node).expect("a pair") else {
            unreachable!("a pair")
        };
        let frame = self.frames.len();
        let names = self.pattern(node, pattern, value, frame);
        self.out.roles[node] = Role::Branch {
            value,
            pattern,
            expression,
            fade,
        };
        // FADE-49.
        if fade.is_some() && self.name(pattern).is_some() {
            self.found("E-MUSTER-04", self.line(pattern));
        }
        self.out.order.push(node);
        self.frames.push(Frame {
            ready: usize::MAX,
            names,
        });
        self.steps.push(Step::Exit(frame));
        let form = self.tree.parent(node).expect("a branch stands in its form");
        let context = self.branch_of(form, node, context);
        self.steps.push(Step::Enter(expression, context));
    }

    /// Reads the pattern of a branch, or one in a `states`, and binds its names (MATCH-02), each once (MATCH-10).
    pub(super) fn pattern(
        &mut self,
        branch: usize,
        pattern: usize,
        value: usize,
        frame: usize,
    ) -> Vec<usize> {
        let leaves = (pattern..self.tree.end(pattern)).filter_map(|k| Some((k, self.leaf(k)?)));
        let leaves: Vec<_> = leaves.collect();
        for (node, text) in leaves {
            self.leaf_of_a_pattern(node, text);
        }
        // The model takes such a branch for the definition whose word is its name.
        if matches!(self.leaf(pattern), Some("defrecord" | "defenum"))
            && let Some(node) = (self.tree.end(pattern)..self.tree.end(branch))
                .find(|&node| self.leaf(node).map(module::without_fields) == self.leaf(pattern))
        {
            self.unstated_at(node, part::FAULT);
        }
        let mut names = Vec::new();
        let mut before = HashSet::new();
        let mut todo = vec![pattern];
        while let Some(node) = todo.pop() {
            if let Some(name) = self.name(node) {
                names.push(self.bind(branch, node, value, frame));
                self.out.roles[node] = Role::Caught;
                // The name of an own sign holds its types (SIGN-02).
                let form = self.tree.parent(node);
                let form = form.filter(|&form| self.tree.children(form).get(1) == Some(&node));
                let sign = form.and_then(|form| self.definitions.signs.get(&form).cloned());
                if !before.insert((name, sign)) {
                    self.found("E-NAME-02", self.line(node));
                }
                continue;
            }
            if self.leaf(node).map(leaf::kind) == Some(Kind::Blank) {
                continue;
            }
            let written = self.tree.call_of(node).and_then(|call| {
                let (&head, parts) = call.split_first()?;
                Some((self.leaf(head)?, parts))
            });
            let Some((case, parts)) = written else {
                // MATCH-01: a pattern is a case, a name or `_`.
                self.found("E-MUSTER-01", self.line(node));
                continue;
            };
            if super::definitions::Sort::of(case).is_some() || self.is_for_an_instance(node) {
                self.definitions.in_patterns.insert(node);
            }
            self.out.roles[node] = match self.case_named(case) {
                Some((of, case)) => Role::Pattern {
                    of,
                    case,
                    parts: parts.to_vec(),
                },
                // What stands in a case that nobody knows is a pattern all the same.
                None => {
                    self.unknown_case(node, case);
                    Role::Hole {
                        args: parts.to_vec(),
                        of: Hole::Anything,
                    }
                }
            };
            todo.extend(parts.iter().rev());
        }
        names
    }

    /// What stands in a pattern and is none may be no number either (READ-20), or one that no `Float` holds.
    fn leaf_of_a_pattern(&mut self, node: usize, text: &str) {
        match leaf::kind(text) {
            Kind::NoNumber if self.may_read_a_leaf(node) => self.open_at(node, part::LIBRARY),
            Kind::NoNumber => self.found("E-BLATT-01", self.line(node)),
            Kind::Number if leaf::is_beyond_a_float(text) => self.open_at(node, NON_FINITE),
            _ => {}
        }
    }
}

/// The case that a pattern is for; none in a bracket, where stands an error (MATCH-01).
fn case<'a>(tree: &Tree<'a>, head: usize) -> &'a str {
    module::written(tree.leaf(head).unwrap_or_default())
}

/// What names a branch of a `match` or an `xfade`: its case; where its pattern is a name or nests another
/// case, the whole pattern with `_` for each name in it (RAND-02, SWAP-21).
pub(crate) fn name_of_a_pattern(tree: &Tree<'_>, pattern: usize) -> String {
    let parts = tree.children(pattern);
    if !parts.is_empty() && parts.iter().all(|&part| tree.leaf(part).is_some()) {
        return case(tree, parts[0]).to_string();
    }
    let mut text = String::new();
    // What is left of each bracket around, the innermost last.
    let mut around = vec![std::slice::from_ref(&pattern)];
    while let Some(rest) = around.last_mut() {
        let Some((&next, more)) = rest.split_first() else {
            around.pop();
            if !around.is_empty() {
                text.push(')');
            }
            continue;
        };
        *rest = more;
        if around.len() > 1 {
            text.push(' ');
        }
        match tree.children(next) {
            [] => text.push('_'),
            [first, parts @ ..] => {
                text.push('(');
                text += case(tree, *first);
                around.push(parts);
            }
        }
    }
    text
}
