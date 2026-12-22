//! Controls, triggers and `fired?` (`72-sources`): the types in a declaration (SRC-10, SRC-14) and
//! the findings on its numbers (SRC-12, SRC-13, SRC-17), which the checker computes.

use std::collections::HashMap;

use super::types::Type;
use super::{Checked, Checker, Given, NUMBER_OF_FINDINGS, Node, UNSEEN, within};
use crate::Finding;
use crate::part;
use crate::port::{Element, Post};
use crate::read::Tree;
use crate::scope::{Declared, Scoped};
use crate::{compute, source};

impl Checker<'_, '_> {
    /// A declaration gives no value. The bounds of a `:range` have the type of the `:default`, a
    /// `:slew` is a `Float`; each finding stands in the line of what it is about.
    pub(super) fn check_source(&mut self, control: Option<usize>) -> Node {
        let Some(control) = control else {
            return UNSEEN;
        };
        let control = &self.scoped.outside.sources.controls[control];
        if let Some(default) = control.default {
            for &bound in control.bounds.iter().flatten() {
                let (line, of) = (self.line(bound), self.known[bound]);
                let wanted = self.known[default];
                let by_themselves = of.anchor.is_some() && wanted.anchor.is_some();
                self.where_one_stands(
                    line,
                    of,
                    wanted.given,
                    by_themselves,
                    within(of.names, line),
                );
            }
        }
        if let Some(slew) = control.slew {
            let (line, of) = (self.line(slew), self.known[slew]);
            self.expected(line, of, &Declared::Float, within(of.names, line));
        }
        UNSEEN
    }

    /// `(fired? t)` is a `Bool` (SRC-20).
    pub(super) fn check_fired(&mut self) -> Node {
        Node {
            given: Given::Typed(Type::Bool),
            ..UNSEEN
        }
    }
}

/// Adds the findings on the numbers of the Controls. The checker computes those of a declaration
/// in whose lines it has found nothing and in which nothing is open.
pub(super) fn add_findings(tree: &Tree<'_>, scoped: &Scoped, checked: &mut Checked) {
    let sources = &scoped.outside.sources;
    if checked.unstated.is_some() {
        return;
    }
    let mut computed = HashMap::new();
    let mut found = Vec::new();
    let mut stopped: Option<&'static str> = None;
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
        let nodes = &tree.nodes()[control.node..scoped.ends[control.node]];
        let here = |line: u32| nodes.iter().any(|node| node.line == line);
        let typed = |f: &Finding| f.code.starts_with("E-TYP") && here(f.line);
        if checked.findings.iter().any(typed) || sources.open.iter().any(|&line| here(line)) {
            continue;
        }
        // Which of the other findings the model has given where it stops at one, no rule says.
        let mut stop = |reason: &'static str| {
            stopped.get_or_insert(reason);
        };
        let element = checked.sent.get(&default).map_or(Element::Other, |of| of.0);
        if element != Element::Float && (element != Element::Int || control.slew.is_some()) {
            stop(part::LIBRARY);
            continue;
        }
        let value = |node: usize| {
            let mut post = Post::new(tree, scoped)?;
            compute::alone(tree, scoped, &checked.floats, node, &mut post)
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
    if let Some(reason) = stopped {
        if checked.findings.iter().any(Finding::is_error) {
            checked.unstated = Some(NUMBER_OF_FINDINGS);
        } else {
            checked.open.get_or_insert(reason);
        }
    }
}
