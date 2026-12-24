//! `match` (`58-match`) and `xfade` (`63-transitions`): the forms, their patterns and the names they
//! bind (MATCH-01, MATCH-02, MATCH-09, MATCH-10, FADE-22, FADE-23, FADE-49).

use std::collections::HashSet;

use super::definitions::Sort;
use super::{Context, Frame, Hole, Role, Step, Walk};
use crate::leaf::{self, Kind};
use crate::library::Generic;
use crate::module;
use crate::part;
use crate::read::Tree;

impl<'t, 'a> Walk<'t, 'a> {
    /// `(match wert (muster ausdruck) …)` (MATCH-09).
    pub(super) fn match_form(&mut self, node: usize, children: &[usize], context: Context) {
        let branches = children.get(2..).unwrap_or(&[]);
        if !self.are_branches(branches) {
            return self.broken(node, "E-FORM-03", &[], context);
        }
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
    /// (LIB-56).
    pub(super) fn is_form(&mut self, node: usize, children: &[usize], context: Context) {
        let written = match *children {
            [_, value, case] => self.name(case).map(|name| (value, name)),
            _ => None,
        };
        let Some((value, name)) = written else {
            // What stands first is the value, but for a name that may be the case.
            let first = children.get(1).filter(|&&first| {
                let name = self.name(first);
                !name.is_some_and(|name| name.starts_with(char::is_uppercase))
            });
            let parts: Vec<usize> = first.copied().into_iter().collect();
            return self.broken(node, "E-FORM-03", &parts, context);
        };
        let case = self.case_named(name);
        if case.is_none() {
            self.open(part::LIBRARY);
        }
        self.out.roles[node] = Role::Is { value, case };
        self.steps.push(Step::Leave(node));
        self.steps.push(Step::Enter(value, context));
    }

    /// The enum that has a case of this name, and the number of the case.
    fn case_named(&self, name: &str) -> Option<(usize, usize)> {
        let of_the_library = || Some((self.out.option, Generic::of(name)?.case()?));
        let known = self.definitions.cases.get(name).copied();
        known.or_else(of_the_library)
    }

    /// Whether these are branches, each a pattern and an expression, and at least one.
    fn are_branches(&self, branches: &[usize]) -> bool {
        let is_a_pair = |&k: &usize| self.part_of(k).is_some_and(|pair| pair.len() == 2);
        !branches.is_empty() && branches.iter().all(is_a_pair)
    }

    /// `(xfade gewichte :time t :inactive :freeze (muster ausdruck) …)` (FADE-22, FADE-23).
    pub(super) fn fade_form(&mut self, node: usize, children: &[usize], context: Context) {
        let mut branches = children.get(2..).unwrap_or(&[]);
        let (mut time, mut inactive) = (None, None);
        let mut whole = true;
        while let Some((&first, others)) = branches.split_first() {
            let option = match self.leaf(first) {
                Some(":time") => &mut time,
                Some(":inactive") => &mut inactive,
                _ => break,
            };
            let &[given, ref rest @ ..] = others else {
                break;
            };
            whole &= option.replace(given).is_none();
            branches = rest;
        }
        let inactive = inactive.map(|k| self.leaf(k));
        whole &= matches!(inactive, None | Some(Some(":freeze" | ":reset")));
        if !whole || !self.are_branches(branches) {
            return self.broken(node, "E-FORM-03", &[], context);
        }
        let value = children[1];
        self.out.roles[node] = Role::Fade {
            value,
            time,
            resets: inactive == Some(Some(":reset")),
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
        let &[pattern, expression] = self.part_of(node).expect("a pair") else {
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
        self.steps
            .push(Step::Enter(expression, context.in_a_branch(node)));
    }

    /// Reads the pattern of a branch and binds its names (MATCH-02), each once (MATCH-10).
    fn pattern(&mut self, branch: usize, pattern: usize, value: usize, frame: usize) -> Vec<usize> {
        let mut names = Vec::new();
        let mut before = HashSet::new();
        let mut todo = vec![pattern];
        while let Some(node) = todo.pop() {
            if let Some(name) = self.name(node) {
                names.push(self.bind(branch, node, value, frame));
                self.out.roles[node] = Role::Caught;
                if !before.insert(name) {
                    self.found("E-NAME-02", self.line(node));
                }
                continue;
            }
            if self.leaf(node).map(leaf::kind) == Some(Kind::Blank) {
                continue;
            }
            if self.tree.is_a_chain(node) {
                // The model writes it out here, but not where it asks what the branches cover (DEFOP-31).
                self.unstated(part::FAULT);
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
            if Sort::of(case).is_some() {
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
                    self.open(part::LIBRARY);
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
