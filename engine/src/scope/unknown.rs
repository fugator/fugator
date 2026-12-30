//! Forms that are not written as they must be, and what nobody knows (ADR-0109, ADR-0010, `92-findings`).
//!
//! The checker goes on beside such a form (FIND-02). Of one that is written wrong it looks at some parts,
//! each for itself, but at nothing in one that would bind names (FIND-09, FIND-10); of one that nobody
//! knows at none. The form is like a hole (FIND-03, FIND-12), and so is what comes out of `_`, of a field
//! path without a name before its first point, and of a name that nobody knows.
//!
//! At a part that Fuga has and the engine lacks, the engine stops (`part.rs`): what the checker says around
//! it depends on what the part means.

use std::collections::HashSet;
use std::ops::Range;

use super::{CORE_FORMS, Context, Hole, KERN_FORMS, Role, Step, Walk};
use crate::bare::{self, Bare};
use crate::effect::SIGNATURES;
use crate::module;
use crate::moved;
use crate::part;
use crate::read::Tree;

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

    /// A definition of which the checker looks at nothing (FIND-10): what a name in it means that the definition gives
    /// itself, its own or that of a parameter or of a field, stands nowhere else.
    pub(super) fn unread_definition(&mut self, node: usize) {
        let children = self.tree.children(node);
        let mut own: HashSet<&str> = children
            .get(1)
            .and_then(|&name| self.leaf(name))
            .into_iter()
            .collect();
        let is_an_operator = self.tree.head(node) == Some("defop");
        for &child in children {
            let entries = match self.square(child) {
                Some(entries) => entries,
                None if is_an_operator || self.leaf(child).is_some() => continue,
                None => &[child][..],
            };
            let first = |&entry: &usize| (entry..self.out.ends[entry]).find_map(|k| self.leaf(k));
            own.extend(entries.iter().filter_map(first));
        }
        self.apart_beside(node, &[], &own);
    }

    /// The same with a context for each of the parts.
    pub(super) fn apart_in(&mut self, node: usize, parts: &[(usize, Context)]) {
        self.apart_beside(node, parts, &HashSet::new());
    }

    fn apart_beside(&mut self, node: usize, parts: &[(usize, Context)], own: &HashSet<&str>) {
        self.out.roles[node] = Role::Apart(parts.iter().map(|of| of.0).collect());
        let mut at = node;
        let mut has_a_hole = false;
        for &(part, _) in parts {
            has_a_hole |= self.may_be_fixed_in(at..part, own);
            at = self.out.ends[part];
        }
        has_a_hole |= self.may_be_fixed_in(at..self.out.ends[node], own);
        if has_a_hole {
            self.under_a_hole(node);
        }
        self.steps.push(Step::Leave(node));
        for &(part, context) in parts.iter().rev() {
            self.steps.push(Step::Enter(part, context));
        }
    }

    /// Notes the names that stand there; whether a `_` does.
    fn may_be_fixed_in(&mut self, nodes: Range<usize>, own: &HashSet<&str>) -> bool {
        let mut has_a_hole = false;
        for node in nodes {
            if self.leaf(node).is_some() {
                self.may_be_fixed(node, own);
                has_a_hole |= self.is_a_hole(node);
            }
        }
        has_a_hole
    }

    /// A form that the model does not know (ADR-0010).
    pub(super) fn nobody_knows(&mut self, node: usize, reason: &'static str) {
        if reason != SIGNATURES {
            self.of_nobody.insert(node);
        }
        self.open_at(node, reason);
        self.apart(node, &[], Context::default());
    }

    /// The same, and a value of any type may come of it. What stands in it says nothing of the type of a name.
    pub(super) fn nobody_knows_its_type(&mut self, node: usize, reason: &'static str) {
        self.open_at(node, reason);
        self.out.roles[node] = Role::Apart(Vec::new());
        self.out.of_any_type.insert(node);
    }

    /// A form of the language that the engine lacks.
    pub(super) fn is_lacking(&mut self, node: usize, part: &'static str) {
        self.unstated_at(node, part);
        self.apart(node, &[], Context::default());
    }

    /// Whether a hole stands in this part of a declaration, as [`Walk::holes_in_declarations`] finds it: then nothing in
    /// it is wrong yet.
    pub(super) fn holds_a_hole(&self, node: usize) -> bool {
        self.is_a_hole(node) || self.holes_beside(vec![node]).next().is_some()
    }

    /// The holes among these parts of a declaration and in the parts of these. A `_` that binds nothing stands only in a
    /// core form.
    fn holes_beside(&self, mut todo: Vec<usize>) -> impl Iterator<Item = usize> {
        std::iter::from_fn(move || {
            while let Some(node) = todo.pop() {
                let parts = self.tree.children(node);
                let head = parts.first().and_then(|&head| self.leaf(head));
                if !head.is_some_and(|head| CORE_FORMS.contains(&head)) {
                    todo.extend(parts);
                }
                if self.is_a_hole(node) {
                    return Some(node);
                }
            }
            None
        })
    }

    pub(super) fn is_a_hole(&self, node: usize) -> bool {
        self.tree.is_blank(node)
    }

    /// Whether this hole stands where a call wants something written in the text, a number, a string, a type or a word
    /// (HOLE-05): what comes there is no effect (FIND-17).
    pub(super) fn is_unwritten(&self, hole: usize) -> bool {
        let Some(call) = self.tree.parent(hole) else {
            return false;
        };
        let parts = self.tree.children(call);
        let at = parts.iter().position(|&part| part == hole);
        let at = at.expect("it stands in its form");
        let is_behind = |word: &str| at > 0 && self.leaf(parts[at - 1]) == Some(word);
        match self.tree.head(call) {
            Some("pool") => at == 1 || is_behind(":domain") || is_behind(":overflow"),
            Some("format" | "every") => at == 1,
            Some("pulse-every") => at == 1 || is_behind(":phase"),
            Some("format-time") => at == 2,
            Some("readback") => is_behind(":delay"),
            Some("history") => is_behind(":depth"),
            Some("port" | "control") => is_behind(":read"),
            Some("at" | "texel") => is_behind(":edge"),
            Some("sample") => is_behind(":edge") || is_behind(":filter"),
            Some("delay") => {
                let is_most = |&part: &usize| self.leaf(part) == Some(":max");
                is_behind(":max") || at == 2 && !parts.iter().any(is_most)
            }
            _ => false,
        }
    }

    /// The holes in a declaration: those in its expressions that the walk read, and those in its fields, its entries,
    /// its lists and in calls of what nobody knows. A `_` that binds nothing stands only in a core form.
    pub(super) fn holes_in_declarations(&mut self) {
        let tree = self.tree;
        let devices = self.out.outside.sources.devices.iter();
        let values = devices.flat_map(|of| of.values_of_chains(tree));
        let values: Vec<_> = values.map(|(_, at)| at..self.out.ends[at]).collect();
        for blank in self.out.blanks.clone() {
            if values.iter().any(|value| value.contains(&blank)) {
                self.out.stops_at(blank, part::HOLES);
                self.out.leaves_a_lamp_open = true;
            } else if self.in_a_declaration(blank) {
                self.open_at(blank, part::HOLES);
            }
        }
        for &top in tree.tops() {
            let is_read = !matches!(self.out.roles[top], Role::Apart(_));
            let is_defined = self.out.defined.contains(&top);
            let is_known = is_read || !is_defined && tree.head(top).is_some_and(is_declared);
            if !declares(tree, top) || !is_known {
                continue;
            }
            let mut todo = tree.children(top)[1..].to_vec();
            if moved::is_one(tree, top) {
                // In a place that is written a `_` stands for a branch (SWAP-41).
                todo.retain(|&part| self.is_a_hole(part));
            }
            // An entry is no expression, also where its name is that of a form.
            let mut devices = self.out.outside.sources.devices.iter();
            let device = devices.find(|of| of.node == top);
            let entries = device.and_then(|of| of.entries.as_ref()).into_iter();
            todo.extend(
                entries
                    .flatten()
                    .flat_map(|of| &tree.children(of.node)[1..]),
            );
            while let Some(node) = todo.pop() {
                // A list is no form that the checker reads as one, unlike what stands in it.
                let is_a_list = self.square(node).is_some();
                let is_read_there = !is_a_list && !matches!(self.out.roles[node], Role::Other);
                if is_read_there && !self.of_nobody.contains(&node) {
                    continue;
                }
                if self.is_a_hole(node) {
                    self.out.blank_fields.insert(node);
                    if is_read {
                        self.open_at(node, part::HOLES);
                    }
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

    /// `(Moved [old] [new])`, a hint for a swap (SWAP-35). A `_` in the place of one of the two is a hole.
    fn hint_form(&mut self, node: usize) {
        let is_written =
            |&part: &usize| self.is_a_hole(part) || moved::named(self.tree, part).is_some();
        match self.tree.children(node) {
            [_, places @ ..] if places.len() == 2 && places.iter().all(is_written) => {
                self.out.roles[node] = Role::Definition;
            }
            _ => self.broken(node, "E-FORM-03", &[], Context::default()),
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
        // The engine has what the library brings. What such a name is as a value or as a declaration, no rule says, as
        // of one that nobody knows.
        if !matches!(part, part::UNKNOWN | part::LIBRARY) {
            return self.is_lacking(node, part);
        }
        let is_a_form = KERN_FORMS.contains(&name)
            || matches!(name, "to" | "back-to" | "defnative" | "is" | "do");
        let is_an_operator =
            module::is_given(name) && !name.starts_with(|first: char| first.is_ascii_uppercase());
        match self.leaf(node) {
            Some(_) if is_a_form => self.bare_operator(node, Bare::Form, false),
            Some(path) if is_an_operator => match bare::of(name) {
                Ok(of) => self.bare_operator(node, of, path != name),
                Err(part) => {
                    self.unstated_at(node, part);
                    self.no_value(node);
                }
            },
            Some(_) => self.hole(node, part),
            None => self.nobody_knows(node, part),
        }
    }

    /// The name of an operator or of a form of the library that stands where a value does, perhaps in the path of a field:
    /// that of an operator stands for the `fn` that calls it (LIB-63), any other is wrong (LIB-64).
    fn bare_operator(&mut self, node: usize, of: Bare, has_a_field: bool) {
        let line = self.line(node);
        let is_untyped = self.untyped.iter().any(|of| of.contains(&node));
        match of {
            Bare::Operator(numbers) if !has_a_field => {
                self.out.bare.push((node, numbers));
                self.out.roles[node] = Role::BareOperator;
                return self.out.order.push(node);
            }
            Bare::Operator(_) | Bare::Form if is_untyped => {
                return self.hole(node, part::LIBRARY);
            }
            Bare::WantsAWord { has_state } if is_untyped => {
                if has_state {
                    self.of_a_type("E-REIN-01", line);
                }
                return self.hole(node, part::LIBRARY);
            }
            Bare::Operator(_) => self.of_a_type("E-TYP-11", line),
            // It fits no type of a function (FN-31).
            Bare::WantsAWord { has_state } => {
                self.of_a_type("E-TYP-09", line);
                if has_state {
                    self.of_a_type("E-REIN-01", line);
                }
            }
            Bare::Form => self.of_a_type("E-FORM-03", line),
        }
        self.out.roles[node] = Role::Apart(Vec::new());
        self.out.of_any_type.insert(node);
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
            "Model" if !names_a_source(self.tree, node) => {
                self.nobody_knows(node, part::LIBRARY);
            }
            _ if super::source::is_source(head) => self.source_form(node, children, context),
            "Stored" => self.stored_form(node, children, context),
            "Timeline" => self.timeline_form(node, context),
            moved::MOVED => self.hint_form(node),
            // What it saves there, no rule says (TICK-05).
            "Save" if children.len() == 3 => self.hole(node, part::LIBRARY),
            "Save" => self.nobody_knows(node, SIGNATURES),
            // What the declaration of a case means, no rule says (REC-15), nor what that of a record of the library does.
            "Some" | "None" | "Ok" | "Err" | "Error" => self.nobody_knows(node, part::LIBRARY),
            _ if self.case_of_the_library(head).is_some()
                || self.record_of_the_library(head).is_some() =>
            {
                self.nobody_knows(node, part::LIBRARY);
            }
            _ => self.unknown_name(node, head),
        }
    }
}

/// Whether a source has its name behind this head, which is that of a record, too.
pub(super) fn names_a_source(tree: &Tree<'_>, node: usize) -> bool {
    let second = tree.children(node).get(1);
    tree.head(node) == Some("Model") && second.is_some_and(|&name| tree.name(name).is_some())
}

/// Whether the checker looks for holes in a declaration with this head also where it is not written as its chapter says.
pub(super) fn is_declared(head: &str) -> bool {
    head == moved::MOVED || super::source::is_source(head)
}

/// Whether a form on the top level is a declaration, which is no expression of `main` (TICK-05):
/// its head is a name with a capital letter first.
pub(super) fn declares(tree: &Tree<'_>, top: usize) -> bool {
    module::is_a_declaration(tree, top)
}
