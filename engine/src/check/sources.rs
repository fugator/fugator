//! The numbers in a Control (`72-sources`, SRC-12, SRC-13, SRC-17): the checker computes them.
//!
//! It does so where the declaration has no finding of its types beside the definitions alone: whatever
//! else is wrong in the program or keeps the checker from an answer does not matter there, not even in
//! the same line (FIND-02).

use std::collections::HashMap;
use std::ops::Range;

use super::types::{FLOAT, INT, Types};
use super::{Checked, Checker};
use crate::Finding;
use crate::part;
use crate::port::Post;
use crate::read::Tree;
use crate::scope::{Role, Scoped};
use crate::source::Control;
use crate::{compute, source};

/// The reason to stop where a Control calls an operator with a finding: what that gives, no rule says.
const WRONG_OPERATOR: &str = "value of an operator with a finding";

/// What the line of each node has in a declaration that is typed alone: so no other node has its line.
pub(super) const ALONE: u32 = 1 << 31;

impl<'t, 'a> Checker<'t, 'a> {
    /// Types a declaration beside the definitions alone. What the walk over the names left open in it, `known` of
    /// the [`Control`] says; anywhere else it does not matter.
    fn of_a_control(tree: &'t Tree<'a>, scoped: &'t Scoped, node: usize) -> Checker<'t, 'a> {
        let checker = Checker::new(tree, scoped, None, Types::new(), HashMap::new());
        let checker = Checker {
            alone: Some(node..scoped.ends[node]),
            open: None,
            place: None,
            ..checker
        };
        checker.rounds()
    }

    /// What stands in the one declaration.
    pub(super) fn walk_alone(&mut self) {
        let scoped = self.scoped;
        let is_it = |control: &&Control| self.alone.as_ref().is_some_and(is_at(control.node));
        if let Some(control) = scoped.outside.sources.controls.iter().find(is_it) {
            self.control(control);
        }
    }
}

fn is_at(node: usize) -> impl Fn(&Range<usize>) -> bool {
    move |alone| alone.start == node
}

/// Adds the findings on the numbers of the Controls.
pub(super) fn add_findings(tree: &Tree<'_>, scoped: &Scoped, checked: &mut Checked) {
    let sources = &scoped.outside.sources;
    if checked.unstated.is_some() {
        return;
    }
    let mut computed = HashMap::new();
    let mut found = Vec::new();
    let mut stopped: Option<(&'static str, usize)> = None;
    for control in &sources.controls {
        let line = tree.nodes()[control.node].line;
        // SRC-17.
        if control.slew.is_some() && !control.has_range {
            found.push(Finding {
                code: "E-QUELLE-02".to_string(),
                line,
            });
        }
        let Some(default) = control
            .default
            .filter(|_| control.has_range || control.slew.is_some())
        else {
            continue;
        };
        if !control.known {
            continue;
        }
        let checker = Checker::of_a_control(tree, scoped, control.node);
        if checker.found.iter().any(|&(line, _)| line >= ALONE) {
            continue;
        }
        let mut stop = |reason: &'static str| {
            stopped.get_or_insert((reason, control.node));
        };
        if let Some(reason) = checker.unstated.or(checker.open) {
            stop(reason);
            continue;
        }
        let mut roles = scoped.roles[control.node..scoped.ends[control.node]].iter();
        let calls = roles.any(|role| matches!(role, Role::Call { .. } | Role::Bare { .. }));
        if calls && checked.findings.iter().any(Finding::is_error) {
            stop(WRONG_OPERATOR);
            continue;
        }
        if let Some(reason) = checked.open.filter(|_| calls) {
            stop(reason);
            continue;
        }
        let of = checker.types.now(checker.typ(default));
        if of != FLOAT && (of != INT || control.slew.is_some()) {
            stop(part::LIBRARY);
            continue;
        }
        let value = |node: usize| {
            let mut post = Post::new(tree, scoped, 0)?;
            compute::alone(tree, scoped, &checked.typed, node, &mut post)
        };
        for node in control.computed() {
            match value(node) {
                Ok(value) => {
                    computed.insert(node, value);
                }
                Err(reason) => stop(reason),
            }
        }
        let of = |node: usize| computed.get(&node);
        let bounds = control
            .bounds
            .and_then(|[lo, hi]| Some([of(lo)?.clone(), of(hi)?.clone()]));
        if let Some(start) = of(default) {
            let slew = control.slew.and_then(of);
            let codes = source::findings_on(start, bounds.as_ref(), slew);
            found.extend(codes.into_iter().map(|code| Finding {
                code: code.to_string(),
                line,
            }));
        }
    }
    checked.findings.append(&mut found);
    checked
        .findings
        .sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
    if let Some((reason, node)) = stopped {
        checked.place.get_or_insert((reason, node));
        // Beside an error it may hide another one.
        match checked.findings.iter().any(Finding::is_error) {
            true => checked.unstated = Some(reason),
            false => _ = checked.open.get_or_insert(reason),
        }
    }
}
