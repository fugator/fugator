//! Forms that are not written as they must be, and what nobody knows (ADR-0109, ADR-0010, `92-findings`).
//!
//! The checker goes on beside such a form (FIND-02). Of one that is written wrong it looks at some parts,
//! each for itself, but at nothing in one that would bind names (FIND-09, FIND-10); of one that nobody
//! knows at none. The form is like a hole (FIND-03, FIND-12), and so is what comes out of `_`, of a field
//! path without a name before its first point, and of a name that nobody knows.
//!
//! At a part that Fuga has and the engine lacks, the engine stops (`part.rs`): what the checker says around
//! it depends on what the part means.

use super::collections::is_of_collections;
use super::{Context, Hole, Role, Step, Walk, rates};
use crate::civil::{self, Dated};
use crate::device::Kind;
use crate::effect::SIGNATURES;
use crate::library::{Generic, Head};
use crate::module::{self, Why};
use crate::part;
use crate::read::Tree;
use crate::stateful::Stateful;
use crate::text::Text;

impl Walk<'_, '_> {
    /// A form that is not written as its chapter says: a finding in its line (FIND-07), and these parts of it
    /// are read.
    pub(super) fn broken(&mut self, node: usize, code: &str, parts: &[usize], context: Context) {
        self.found(code, self.line(node));
        self.apart(node, parts, context);
    }

    /// A form of which the checker looks at these parts alone, in the order of the text. A name that stands
    /// in it elsewhere may get its type there (FIND-04, FIND-14).
    pub(super) fn apart(&mut self, node: usize, parts: &[usize], context: Context) {
        let parts: Vec<(usize, Context)> = parts.iter().map(|&part| (part, context)).collect();
        self.apart_in(node, &parts);
    }

    /// The same with a context for each of the parts.
    pub(super) fn apart_in(&mut self, node: usize, parts: &[(usize, Context)]) {
        self.out.roles[node] = Role::Apart(parts.iter().map(|of| of.0).collect());
        if parts.is_empty() && self.may_run_in_every_tick(node) {
            self.unstated_at(node, part::FAULT);
        }
        let mut at = node;
        for &(part, _) in parts {
            self.may_be_fixed_in(at..part);
            at = self.out.ends[part];
        }
        self.may_be_fixed_in(at..self.out.ends[node]);
        self.steps.push(Step::Leave(node));
        for &(part, context) in parts.iter().rev() {
            self.steps.push(Step::Enter(part, context));
        }
    }

    /// Whether the checker looks at nothing in this call, although a chain writes something into it that goes over
    /// a collection and is another value in every tick. In a chain the model gives the hint on that
    /// (`W-KOSTEN-02`), in the call that the chain stands for (DEFOP-31) it does not.
    fn may_run_in_every_tick(&self, node: usize) -> bool {
        let Some(value) = self.tree.value_of_a_stage(node) else {
            return false;
        };
        let goes_over = |k: &usize| {
            let head = self.tree.head(*k);
            head.is_some_and(|head| head == "for-each" || is_of_collections(head))
        };
        (value..self.out.ends[value]).filter(goes_over).any(|k| {
            let mut inside = k..self.out.ends[k];
            inside.any(|k| rates::is_rated(self.tree.head(k)))
        })
    }

    fn may_be_fixed_in(&mut self, nodes: std::ops::Range<usize>) {
        for node in nodes {
            if self.leaf(node).is_some() {
                self.may_be_fixed(node);
            }
        }
    }

    /// A form that the model does not know (ADR-0010).
    pub(super) fn nobody_knows(&mut self, node: usize, reason: &'static str) {
        self.open_at(node, reason);
        self.apart(node, &[], Context::default());
    }

    /// A form of the language that the engine lacks.
    pub(super) fn is_lacking(&mut self, node: usize, part: &'static str) {
        self.unstated_at(node, part);
        self.apart(node, &[], Context::default());
    }

    /// A leaf, or a declaration, of which nobody knows what it gives.
    pub(super) fn hole(&mut self, node: usize, reason: &'static str) {
        self.open_at(node, reason);
        self.out.roles[node] = Role::Hole {
            args: Vec::new(),
            of: Hole::Anything,
        };
        self.out.order.push(node);
    }

    /// Whether this name of a device is what a `count` counts.
    fn is_a_counted_device(&self, node: usize, name: &str) -> bool {
        let tree = self.tree;
        let form = tree
            .parent(node)
            .filter(|&form| tree.head(form) == Some("count"));
        let is_one = |&top: &usize| match tree.call_of(top) {
            Some(&[head, of, ..]) => {
                tree.leaf(of) == Some(name) && tree.leaf(head).and_then(Kind::of).is_some()
            }
            _ => false,
        };
        form.is_some_and(|form| tree.children(form).len() == 2) && tree.tops().iter().any(is_one)
    }

    /// A name that nothing in the program defines and that names no part the engine has: as a value, or at
    /// the head of this call.
    pub(super) fn unknown_name(&mut self, node: usize, name: &str) {
        let part = part::of_head(name);
        let word = self.tree.call_of(node).map_or(node, |call| call[0]);
        let unseen = self.tree.nodes()[word].unseen();
        if unseen.is_some_and(|unseen| unseen.why == Why::Head) {
            self.unstated_at(node, part::FAULT);
        }
        // What a function that the engine calls is as a value, no rule says, as of one it does not know.
        let is_called = name == "is" || Head::of(name).is_some() || Generic::of(name).is_some();
        if part != part::UNKNOWN && !is_called {
            return self.is_lacking(node, part);
        }
        let is_known = |name: &str| {
            matches!(name, "format" | "format-time")
                || Text::of(name).is_some()
                || Dated::of(name).is_some()
                || Stateful::of(name).is_some()
        };
        match self.leaf(node) {
            // What a function of the library is as a value, no rule says.
            Some(_) if is_known(name) => self.hole(node, part::LIBRARY),
            Some(_) => {
                if self.is_a_counted_device(node, name) {
                    self.unstated(part::FILES); // FILE-76
                }
                self.hole(node, part)
            }
            None => self.nobody_knows(node, part),
        }
    }

    /// A call on the top level whose head begins with a capital letter and that no definition means
    /// (TICK-05). What it means, the chapter of its form says.
    pub(super) fn declaration(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        match head {
            _ if super::source::is_source(head) => self.source_form(node, children, context),
            "Stored" => self.stored_form(node, children, context),
            // What it saves there, no rule says (TICK-05), and so neither in which ticks that is another value.
            "Save" if children.len() == 3 => {
                let inside = children[2]..self.out.ends[children[2]];
                if inside
                    .clone()
                    .any(|k| rates::has_its_own_rate(self.tree.head(k)))
                {
                    self.unstated_at(node, part::LIBRARY);
                }
                self.hole(node, part::LIBRARY);
            }
            "Save" => self.nobody_knows(node, SIGNATURES),
            // What the declaration of a case means, no rule says (REC-15). The model stops there at a case of the
            // program and at a day of the week, and passes over one of an `Option`.
            "Some" | "None" => self.is_lacking(node, part::FAULT),
            _ if civil::weekday(head).is_some() => {
                self.open_at(node, part::LIBRARY);
                self.weekday(node, head, children, context);
            }
            _ => match part::of_declaration(head) {
                Some(part) => self.is_lacking(node, part),
                None => self.unknown_name(node, head),
            },
        }
    }
}

/// Whether a form on the top level is a declaration, which is no expression of `main` (TICK-05):
/// its head is a name with a capital letter first. That of a chain is `|>`, whatever it is written
/// out as (DEFOP-31).
pub(super) fn declares(tree: &Tree<'_>, top: usize) -> bool {
    module::is_a_declaration(tree, top)
}
