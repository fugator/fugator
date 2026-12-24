//! The numbers in a Control (`72-sources`, SRC-12, SRC-13, SRC-17): the checker computes them.
//!
//! It does so where the declaration has no finding of its types beside the definitions alone: whatever
//! else is wrong in the program or keeps the checker from an answer does not matter there, not even in
//! the same line (FIND-02).

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::result::alone;
use super::types::{FLOAT, INT, Types};
use super::{Checked, Checker};
use crate::Finding;
use crate::module::Modules;
use crate::part;
use crate::port::Post;
use crate::read::Tree;
use crate::scope::{Role, Scoped, resolve};
use crate::source::Control;
use crate::{compute, source};

/// The reason to stop where a Control calls an operator that has a finding, or something that no rule
/// explains.
const BROKEN_OPERATOR: &str = "value of a broken operator";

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

/// Why the numbers of a Control are not known.
enum Stop {
    /// The program cannot be computed.
    Open(&'static str),
    /// They may have a finding.
    Unstated(&'static str),
}

/// Adds the findings on the numbers of the Controls.
pub(super) fn add_findings(
    tree: &Tree<'_>,
    modules: &Modules,
    scoped: &Scoped,
    checked: &mut Checked,
) {
    if checked.unstated.is_some() {
        return;
    }
    let is_whole = checked.open.is_none() && !checked.findings.iter().any(Finding::is_error);
    for control in &scoped.outside.sources.controls {
        let mut codes = Vec::new();
        // SRC-17.
        if control.slew.is_some() && !control.has_range {
            codes.push("E-QUELLE-02");
        }
        if control.default.is_some() && (control.has_range || control.slew.is_some()) {
            let found = match is_whole {
                true => codes_of_numbers(tree, scoped, checked, control),
                false => codes_beside_definitions(tree, modules, scoped, control),
            };
            match found {
                Ok(found) => codes.extend(found),
                Err(Stop::Open(reason)) => _ = checked.open.get_or_insert(reason),
                Err(Stop::Unstated(reason)) => _ = checked.unstated.get_or_insert(reason),
            }
        }
        let line = tree.nodes()[control.node].line;
        checked
            .findings
            .extend(codes.into_iter().map(|code| Finding {
                code: code.to_string(),
                line,
            }));
    }
    checked
        .findings
        .sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
}

/// The codes of the findings on the numbers of a Control in a program of which only the definitions count
/// that it uses.
fn codes_beside_definitions(
    tree: &Tree<'_>,
    modules: &Modules,
    scoped: &Scoped,
    control: &Control,
) -> Result<Vec<&'static str>, Stop> {
    let kept = with_definitions(tree, control.node);
    let (modules, tree) = (modules.only(tree, &kept), tree.only(&kept));
    let scoped = resolve(&tree, &modules, scoped.size);
    let [control] = &scoped.outside.sources.controls[..] else {
        unreachable!("the one that is kept")
    };
    codes_of_numbers(&tree, &scoped, &alone(&tree, &scoped), control)
}

/// This form on the top level and the definitions that it can use: each that says something about a word in
/// one of them.
fn with_definitions(tree: &Tree<'_>, top: usize) -> HashSet<usize> {
    let mut about: HashMap<&str, Vec<usize>> = HashMap::new();
    for &top in tree.tops() {
        let parts = tree.children(top).get(1..).unwrap_or_default();
        let named = |&part: &usize| tree.leaf(part);
        let words: Vec<&str> = match tree.head(top) {
            Some("defop" | "defrecord" | "instance") => {
                parts.iter().take(1).filter_map(named).collect()
            }
            // The cases, the methods, or the types that it is for.
            Some("defenum" | "definterface" | "derive") => {
                let inner = |&part: &usize| tree.leaf(part).or(tree.head(part));
                parts.iter().filter_map(inner).collect()
            }
            _ => continue,
        };
        for word in words {
            about.entry(word).or_default().push(top);
        }
    }
    let mut kept = HashSet::from([top]);
    let mut todo = vec![top];
    while let Some(top) = todo.pop() {
        for word in (top..tree.end(top)).filter_map(|node| tree.leaf(node)) {
            let of = about.remove(word).unwrap_or_default();
            todo.extend(of.into_iter().filter(|&of| kept.insert(of)));
        }
    }
    kept
}

/// The codes of the findings on the numbers of a Control (SRC-12, SRC-13).
fn codes_of_numbers(
    tree: &Tree<'_>,
    scoped: &Scoped,
    checked: &Checked,
    control: &Control,
) -> Result<Vec<&'static str>, Stop> {
    let Some(default) = control.default.filter(|_| control.known) else {
        return Ok(Vec::new());
    };
    let checker = Checker::of_a_control(tree, scoped, control.node);
    if checker.found.iter().any(|&(line, _)| line >= ALONE) {
        return Ok(Vec::new());
    }
    if let Some(reason) = checker.unstated.or(checker.open) {
        return Err(Stop::Unstated(reason));
    }
    let mut roles = scoped.roles[control.node..scoped.ends[control.node]].iter();
    let calls = roles.any(|role| matches!(role, Role::Call { .. } | Role::Bare { .. }));
    let is_broken = checked.unstated.or(checked.open).is_some()
        || checked.findings.iter().any(Finding::is_error);
    if calls && is_broken {
        return Err(Stop::Unstated(BROKEN_OPERATOR));
    }
    let of = checker.types.now(checker.typ(default));
    if of != FLOAT && (of != INT || control.slew.is_some()) {
        return Err(Stop::Open(part::LIBRARY));
    }
    let value = |node: usize| {
        let mut post = Post::new(tree, scoped)?;
        compute::alone(tree, scoped, &checked.typed, node, &mut post)
    };
    let mut computed = HashMap::new();
    for node in control.computed() {
        computed.insert(node, value(node).map_err(Stop::Unstated)?);
    }
    let of = |node: usize| &computed[&node];
    let bounds = control
        .bounds
        .map(|bounds| bounds.map(|node| of(node).clone()));
    Ok(source::findings_on(
        of(default),
        bounds.as_ref(),
        control.slew.map(of),
    ))
}
