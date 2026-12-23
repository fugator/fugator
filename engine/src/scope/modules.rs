//! `module` and `use`, and the names that a module does not see (`70-modules`): MOD-12, MOD-13,
//! MOD-23, MOD-24, MOD-42, MOD-50. What needs only the forms themselves, `module.rs` finds.
//!
//! In one line a rule reports one such name ("Je Zeile steht ein Befund eines Codes",
//! `70-modules`). Where two rules report the same code in one line, no rule says whether they are
//! one finding, and the checker stops as at every other finding that is there twice.

use std::collections::{HashMap, HashSet};

use super::effect::top_of;
use super::{Role, Walk, finding};
use crate::module::{self, Why};
use crate::part;

impl Walk<'_, '_> {
    /// `(module …)` or `(use …)` where the walk meets it: a definition, which `module.rs` has read
    /// (MOD-51), and nowhere else than on the top level (MOD-42).
    pub(super) fn module_form(&mut self, node: usize, children: &[usize]) {
        let says = |word| children.iter().any(|&k| self.leaf(k) == Some(word));
        if says("use") && says(":only") && says(":as") {
            self.open(module::ONLY_AND_AS);
        }
        if self.tree.tops().binary_search(&node).is_err() {
            return self.broken(node, "E-FORM-04");
        }
        self.out.roles[node] = Role::Definition;
    }

    /// A name with a prefix that nothing binds and that names nothing in the program: MOD-23
    /// reports it, MOD-46 the `use` of its module, or only the library knows it. What follows from
    /// it is no finding of its own.
    pub(super) fn waits_for_its_prefix(&mut self, node: usize) {
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
    }

    /// Whether the `use` of a module that does not exist, or one whose names NR-59 asks for, may
    /// bring a name to this node: then that the name is unknown is no finding (MOD-52).
    pub(super) fn may_be_brought(&self, node: usize) -> bool {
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
        let mut lines = Vec::new();
        for binding in &self.out.bindings {
            // MOD-24.
            if self.leaf(binding.name).is_some_and(module::is_prefixed) {
                lines.push(("E-NAME-04", self.line(binding.name)));
            }
        }
        lines.extend(self.unseen_names());
        lines.extend(self.instances_in_two_modules());
        let found = lines.iter().map(|&(code, line)| finding(code, line));
        self.out.findings.extend(found);
    }

    /// The names that a module does not see (MOD-12, MOD-13, MOD-23), each with its code and line.
    fn unseen_names(&mut self) -> Vec<(&'static str, u32)> {
        let mut found = HashSet::new();
        let mut open = false;
        let used: HashSet<usize> = self.out.uses.iter().map(|of| of.node).collect();
        for (node, of) in self.tree.nodes().iter().enumerate() {
            let Some(unseen) = of.unseen() else { continue };
            let code = match unseen.why {
                Why::Twice => "E-NAME-06",
                Why::Hidden => "E-NAME-07",
                Why::Library => {
                    open = true;
                    continue;
                }
            };
            // LET-08: a binding is meant, not the name of a module.
            if used.contains(&node) {
                continue;
            }
            if !self.meant.contains(&node) {
                let word = self.leaf(node).unwrap_or("");
                // A variable of a type (TYPE-08), a method in an instance, or a word that the
                // checker does not read.
                let small = word.starts_with(char::is_lowercase) && !module::is_prefixed(word);
                if small && !unseen.island || self.is_bound_around(node, word) {
                    continue;
                }
            }
            found.insert((code, of.line, unseen.prefixed));
        }
        if open {
            self.open(part::LIBRARY);
        }
        found
            .into_iter()
            .map(|(code, line, _)| (code, line))
            .collect()
    }

    /// Whether a form around the node binds the name.
    fn is_bound_around(&self, node: usize, name: &str) -> bool {
        self.out.bindings.iter().any(|of| {
            let form = of.form();
            form <= node && node < self.out.ends[form] && self.leaf(of.name) == Some(name)
        })
    }

    /// MOD-50: the first of two instances of an interface for one type in two modules. A later one
    /// is reported anyway (IFACE-05).
    fn instances_in_two_modules(&self) -> Vec<(&'static str, u32)> {
        let mut firsts: HashMap<(String, String), (usize, usize, bool)> = HashMap::new();
        for &top in self.tree.tops() {
            let Some(&[head, interface, of, ..]) = self.tree.call_of(top) else {
                continue;
            };
            if !matches!(self.leaf(head), Some("instance" | "derive")) {
                continue;
            }
            let module = self.modules.of(self.tree, top);
            let key = (self.words(interface), self.words(of));
            let first = firsts.entry(key).or_insert((top, module, false));
            first.2 |= first.1 != module;
        }
        let firsts = firsts.values().filter(|first| first.2);
        firsts
            .map(|first| ("E-TYP-14", self.line(first.0)))
            .collect()
    }

    /// The words of a node, however they are laid out.
    fn words(&self, node: usize) -> String {
        let nodes = node..self.out.ends[node];
        let words = nodes.map(|k| self.leaf(k).unwrap_or("("));
        words.collect::<Vec<_>>().join(" ")
    }
}
