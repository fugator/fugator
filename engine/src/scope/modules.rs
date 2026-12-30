//! `module` and `use`, and the names that a module does not see (`70-modules`): MOD-12, MOD-13,
//! MOD-23, MOD-24, MOD-42, MOD-50. What needs only the forms themselves, `module.rs` finds.

use std::collections::{HashMap, HashSet};

use super::effect::top_of;
use super::{Context, Role, Walk};
use crate::leaf;
use crate::medium::Look;
use crate::module::{self, Why};
use crate::part;

impl Walk<'_, '_> {
    /// `(module …)` or `(use …)` where the walk meets it: a definition, which `module.rs` has read
    /// (MOD-51), and nowhere else than on the top level (MOD-42).
    pub(super) fn module_form(&mut self, node: usize) {
        if self.tree.tops().binary_search(&node).is_err() {
            return self.broken(node, "E-FORM-04", &[], Context::default());
        }
        self.out.roles[node] = Role::Definition;
    }

    /// Whether the `use` of a module that does not exist may bring the name at this node: then that the
    /// name is unknown is no finding (MOD-52). Nor is it one where the module does not see what has the name
    /// (MOD-13, MOD-23).
    pub(super) fn may_be_brought(&self, name: usize) -> bool {
        self.tree.nodes()[name].unseen().is_some() || self.is_unsure(name)
    }

    /// Whether a `use` in the module of this node names a module that does not exist.
    pub(super) fn is_unsure(&self, node: usize) -> bool {
        let top = top_of(self.tree, node);
        self.modules.is_unsure(self.modules.of(self.tree, top))
    }

    /// Notes a word that no `let`, parameter or pattern binds.
    pub(super) fn is_unbound(&mut self, node: usize) {
        if self.tree.nodes()[node].unseen().is_some() {
            self.meant.insert(node);
        }
    }

    /// What only the whole program shows.
    pub(super) fn of_modules(&mut self) {
        let found = self.modules.findings.iter().cloned();
        self.out.findings.extend(found);
        if let Some(reason) = self.modules.unstated {
            self.unstated(reason);
        }
        // For the model that of an interface whose name a definition has is none any more (#1097).
        let definitions = self.tree.tops().iter().copied();
        let interfaces = definitions.filter(|&top| self.tree.head(top) == Some("definterface"));
        let variables = interfaces.filter_map(|top| self.square(*self.tree.children(top).get(2)?));
        let mut variables = variables.flatten().copied();
        let is_named_in_a_module = |&of: &usize| self.leaf(of).is_some_and(|of| of.contains('{'));
        if let Some(variable) = variables.find(is_named_in_a_module) {
            self.unstated_at(variable, part::FAULT);
            self.out.misreads_an_interface = true;
        }
        for binding in 0..self.out.bindings.len() {
            // MOD-24.
            let (name, form) = (
                self.out.bindings[binding].name,
                self.out.bindings[binding].form(),
            );
            let is_prefixed =
                self.has_a_prefix(name) || self.leaf(name).is_some_and(module::is_prefixed);
            if is_prefixed && !self.has_an_option_nobody_knows(form) {
                self.found("E-NAME-04", self.line(name));
            }
        }
        for (code, line) in self.unseen_names() {
            self.found(code, line);
        }
        for line in self.instances_in_two_modules() {
            self.found("E-TYP-14", line);
            self.out.given_in_two_modules.push(line);
        }
    }

    /// The names that a module does not see (MOD-12, MOD-13, MOD-23), each with its code and line, where the
    /// checker looks at them (FIND-02, FIND-05).
    fn unseen_names(&mut self) -> Vec<(&'static str, u32)> {
        let nodes = self.tree.nodes().iter().enumerate();
        let unseen = nodes.filter_map(|(node, of)| Some((node, of.unseen()?)));
        let unseen: Vec<_> = unseen.collect();
        if unseen.is_empty() {
            return Vec::new();
        }
        let (mut found, mut places) = (Vec::new(), HashSet::new());
        let used: HashSet<usize> = self.out.uses.iter().map(|of| of.node).collect();
        let hidden = self.hidden();
        // A name that something binds is none that a module could give (PORT-20).
        let binders: HashSet<usize> = self.out.bindings.iter().map(|of| of.name).collect();
        for (node, unseen) in unseen {
            let code = match unseen.why {
                Why::Twice => "E-NAME-06",
                Why::Hidden => "E-NAME-07",
                Why::Library => {
                    self.open_at(node, part::LIBRARY);
                    continue;
                }
            };
            // Of an operator with such an option the model reads nothing (box `options`).
            if self.has_an_option_nobody_knows(top_of(self.tree, node)) {
                continue;
            }
            // The checker sees the head of a form that it does not know.
            let form = self.tree.headed_by(node);
            let place = form.unwrap_or(node);
            if hidden[place] {
                continue;
            }
            let word = self.leaf(node).unwrap_or("");
            let is_unique = unseen.unique || self.is_a_folder_that_is_counted(node);
            // LET-08: a binding is meant, not the name of a module. An island or a declaration is no value.
            if !is_unique && used.contains(&node) {
                continue;
            }
            if !is_unique && !self.meant.contains(&node) {
                // A variable of a type (TYPE-08), a method in an instance, or a word that the
                // checker does not read.
                let is_one = leaf::begins_small(word) && !module::is_prefixed(word);
                if is_one || binders.contains(&node) {
                    continue;
                }
            }
            if !is_unique && self.is_defined_below_the_top(word) {
                continue;
            }
            // A start value stands twice in what a `:reset` stands for, and the finding with it (PREV-15). The model
            // looks for these names before, so it has the finding once.
            if !places.insert(self.tree.nodes()[node].range().start) {
                self.unstated(part::FAULT);
            }
            found.push((code, self.line(node)));
        }
        found
    }

    /// Whether this is the name of an `Images` under a `count` (FILE-30).
    fn is_a_folder_that_is_counted(&self, node: usize) -> bool {
        let form = self.tree.parent(node);
        form.is_some_and(|form| {
            matches!(
                self.out.roles[form],
                Role::Look {
                    look: Look::Count,
                    ..
                }
            )
        })
    }

    /// For each node, whether it stands in a form where the checker does not look. In a form of which it knows the head
    /// but not what the rest says it finds the names that the module does not see, though not in a definition there: that
    /// one has a name which nobody reads (FIND-10). In a field, a payload or an entry the same brackets are no definition.
    fn hidden(&self) -> Vec<bool> {
        let ends = &self.out.ends;
        let mut hidden = vec![false; ends.len()];
        for node in 0..ends.len() {
            if self.out.of_any_type.contains(&node) {
                continue;
            }
            if let Role::Apart(parts) = &self.out.roles[node] {
                let around = hidden[node];
                hidden[node + 1..ends[node]].fill(true);
                for &part in parts {
                    hidden[part..ends[part]].fill(around);
                }
            }
            if let (Role::Other, Some(&[head, name, ..])) =
                (&self.out.roles[node], self.tree.call_of(node))
            {
                let head = self.tree.leaf(head);
                let is_one = matches!(head, Some("defop" | "defnative" | "defrecord"));
                let is_a_call = !self.is_no_call(node);
                if is_one && is_a_call && self.tree.name(name).is_some() {
                    hidden[node + 1..ends[node]].fill(true);
                }
            }
        }
        hidden
    }

    /// MOD-50: the lines of the first of two instances of an interface for one type in two modules. A later
    /// one is reported anyway (IFACE-05).
    fn instances_in_two_modules(&self) -> Vec<u32> {
        let mut firsts: HashMap<(String, String), (usize, usize, bool)> = HashMap::new();
        for &top in self.tree.tops() {
            let Some(&[head, interface, of, ..]) = self.tree.call_of(top) else {
                continue;
            };
            if !matches!(self.leaf(head), Some("instance" | "derive")) {
                continue;
            }
            let module = self.modules.of(self.tree, top);
            let key = (self.tree.text(interface), self.tree.text(of));
            let first = firsts.entry(key).or_insert((top, module, false));
            first.2 |= first.1 != module;
        }
        let firsts = firsts.values().filter(|first| first.2);
        firsts.map(|first| self.line(first.0)).collect()
    }
}
