//! Forms that are not written as they must be, and what nobody knows (ADR-0109, ADR-0010, `92-findings`).
//!
//! The checker goes on beside such a form (FIND-02). Of one that is written wrong it looks at some parts,
//! each for itself, but at nothing in one that would bind names (FIND-09, FIND-10); of one that nobody
//! knows at none. The form is like a hole (FIND-03, FIND-12), and so is what comes out of `_`, of a field
//! path without a name before its first point, and of a name that nobody knows.
//!
//! At a part that Fuga has and the engine lacks, the engine stops (`part.rs`): what the checker says around
//! it depends on what the part means.

use super::{CORE_FORMS, Context, Hole, Role, Step, Walk, rates};
use crate::civil::{self, Dated};
use crate::effect::SIGNATURES;
use crate::leaf::{self, Kind as Leaf};
use crate::library::Spatial;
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

    /// Whether a `_` stands anywhere in this part of the program.
    pub(super) fn holds_a_hole(&self, node: usize) -> bool {
        (node..self.tree.end(node)).any(|k| self.is_a_hole(k))
    }

    pub(super) fn is_a_hole(&self, node: usize) -> bool {
        let text = self.leaf(node);
        text.is_some_and(|text| leaf::kind(text) == Leaf::Blank)
    }

    /// The holes in a declaration: those in its expressions that the walk read, and those in its fields, its entries
    /// and its lists. A `_` that binds nothing stands only in a core form.
    pub(super) fn holes_in_declarations(&mut self) {
        let tree = self.tree;
        for blank in self.out.blanks.clone() {
            if self.in_a_declaration(blank) {
                self.open_at(blank, part::HOLES);
            }
        }
        for &top in tree.tops() {
            if !declares(tree, top) || matches!(self.out.roles[top], Role::Apart(_)) {
                continue;
            }
            let mut todo = tree.children(top)[1..].to_vec();
            while let Some(node) = todo.pop() {
                if !matches!(self.out.roles[node], Role::Other) {
                    continue;
                }
                if self.is_a_hole(node) {
                    self.open_at(node, part::HOLES);
                }
                let head = tree
                    .children(node)
                    .first()
                    .and_then(|&head| self.leaf(head));
                if !head.is_some_and(|head| CORE_FORMS.contains(&head)) {
                    todo.extend(tree.children(node));
                }
            }
        }
    }

    /// A leaf, or a declaration, of which nobody knows what it gives.
    pub(super) fn hole(&mut self, node: usize, reason: &'static str) {
        self.open_at(node, reason);
        self.no_value(node);
    }

    /// Nothing gives a value here.
    pub(super) fn no_value(&mut self, node: usize) {
        self.out.roles[node] = Role::Hole {
            args: Vec::new(),
            of: Hole::Anything,
        };
        self.out.order.push(node);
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
        // The engine has what the library brings. What such a name is as a value or as a declaration, no rule says, as
        // of one that nobody knows.
        if !matches!(part, part::UNKNOWN | part::LIBRARY) {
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
            Some(_) => self.hole(node, part),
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
            // What the declaration of a case means, no rule says (REC-15), nor what that of a record of the library does.
            "Some" | "None" | "Ok" | "Err" | "Error" => self.nobody_knows(node, part::LIBRARY),
            _ if civil::weekday(head).is_some() || Spatial::named(head).is_some() => {
                self.nobody_knows(node, part::LIBRARY);
            }
            _ => match part::of_declaration(head) {
                Some(part) => self.is_lacking(node, part),
                None => self.unknown_name(node, head),
            },
        }
    }
}

/// Whether a form on the top level is a declaration, which is no expression of `main` (TICK-05):
/// its head is a name with a capital letter first.
pub(super) fn declares(tree: &Tree<'_>, top: usize) -> bool {
    module::is_a_declaration(tree, top)
}
