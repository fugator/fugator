//! `module` and `use`, and the names that a module does not see (`70-modules`): MOD-12, MOD-13,
//! MOD-23, MOD-24, MOD-42, MOD-50. What needs only the forms themselves, `module.rs` finds.

use std::collections::{HashMap, HashSet};

use super::effect::top_of;
use super::{Context, Role, Walk};
use crate::medium::Look;
use crate::module::{self, Why};
use crate::part;

impl Walk<'_, '_> {
    /// `(module …)` or `(use …)` where the walk meets it: a definition, which `module.rs` has read
    /// (MOD-51), and nowhere else than on the top level (MOD-42).
    pub(super) fn module_form(&mut self, node: usize) {
        if self.tree.tops().binary_search(&node).is_err() {
            return self.beside_the_top(node);
        }
        self.out.roles[node] = Role::Definition;
    }

    /// A definition of a name, or a form about a module, that stands beside the top level.
    pub(super) fn beside_the_top(&mut self, node: usize) {
        let before = self.out.under_unknown.len();
        self.broken(node, "E-FORM-04", &[], Context::default());
        for unseen in &mut self.out.under_unknown[before..] {
            unseen.is_in_a_definition = true;
        }
    }

    /// Whether the `use` of a module that does not exist may bring the name at this node: then that the
    /// name is unknown is no finding (MOD-52). Nor is it one where the module does not see what has the name
    /// (MOD-13, MOD-23); a field path without a prefix is no name of an island or of a declaration (LET-07).
    pub(super) fn may_be_brought(&self, name: usize) -> bool {
        let top = top_of(self.tree, name);
        let is_a_path = self.leaf(name).is_some_and(|word| word.contains('.'));
        let unseen = self.tree.nodes()[name].unseen();
        unseen.is_some_and(|unseen| !is_a_path || unseen.prefixed)
            || self.modules.is_unsure(self.modules.of(self.tree, top))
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
        for binding in 0..self.out.bindings.len() {
            // MOD-24.
            let (name, form) = (
                self.out.bindings[binding].name,
                self.out.bindings[binding].form(),
            );
            let is_prefixed = self.leaf(name).is_some_and(module::is_prefixed);
            if is_prefixed && !self.has_an_option_nobody_knows(form) {
                self.found("E-NAME-04", self.line(name));
            }
        }
        for (code, line) in self.unseen_names() {
            self.found(code, line);
        }
        if self.names_what_nobody_looks_at() {
            self.unstated(part::FAULT);
        }
        for line in self.instances_in_two_modules() {
            self.found("E-TYP-14", line);
        }
    }

    /// Whether a word where the checker looks has one of the names [`Self::prefixed_where_nobody_looks`].
    fn names_what_nobody_looks_at(&self) -> bool {
        let names = self.prefixed_where_nobody_looks();
        if names.is_empty() {
            return false;
        }
        let hidden = self.hidden(false);
        (0..hidden.len()).any(|node| {
            let word = self.leaf(node).map(module::without_fields);
            word.is_some_and(|word| names.contains(word))
                && !self.is_the_name_of_a_definition(node)
                && !hidden[self.tree.headed_by(node).unwrap_or(node)]
        })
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
        let hidden = self.hidden(false);
        let hidden_in_the_text = self.hidden(true);
        for (node, unseen) in unseen {
            let code = match unseen.why {
                Why::Twice => "E-NAME-06",
                Why::Hidden | Why::Declared | Why::Head => "E-NAME-07",
                // The model looks for the pictures of a folder under a `count` (FILE-30), and says that nothing has the
                // name, whatever the library holds.
                Why::Library => {
                    let form = self
                        .tree
                        .parent(node)
                        .and_then(|form| self.tree.call_of(form));
                    match form {
                        Some(&[head, of, ..]) if of == node && self.leaf(head) == Some("count") => {
                            self.unstated_at(node, part::LIBRARY);
                        }
                        _ => self.open_at(node, part::LIBRARY),
                    }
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
            // The model writes the name of a declaration without its prefix, and so it finds nothing where a definition
            // or a binding has it, against MOD-24, and takes it for that of a definition below the top level.
            let declared = self.leaf(node).filter(|_| unseen.why == Why::Declared);
            let declared =
                declared.map(|word| module::without_fields(module::without_a_prefix(word)));
            if declared.is_some_and(|name| {
                self.is_defined_or_bound_at(node) || self.is_defined_beside_the_top(name).is_some()
            }) {
                self.unstated_at(node, part::FAULT);
                continue;
            }
            if hidden[place] {
                let mut around = std::iter::successors(Some(place), |&of| self.tree.parent(of));
                let unread = around.find(|&of| !hidden[of]);
                let is_in_a_format =
                    unread.is_some_and(|form| self.tree.head(form) == Some("format-time"));
                let word = self.leaf(node).unwrap_or("");
                // The model looks where the word stands in the text, before a chain hands it on (DEFOP-31).
                match hidden_in_the_text[place] {
                    // One that cannot be read binds no name, so MOD-23 holds in it all the same (FIND-10).
                    true if is_in_a_format && module::is_prefixed(word) => {
                        if !self.is_bound_around(node, word) {
                            found.push((code, self.line(node)));
                        }
                    }
                    true if !is_in_a_format => {}
                    _ => self.unstated_at(node, part::FAULT),
                }
                continue;
            }
            let word = self.leaf(node).unwrap_or("");
            let is_meant = self.meant.contains(&node);
            let is_unique = unseen.unique || self.is_a_folder_that_is_counted(node);
            // The model forgets the prefix, so that it takes the word for what a `let`, a parameter or a pattern
            // binds, for a variable of a type, for what the library has or for a call that nobody knows, against
            // MOD-23, and at the type of a `pool` it does not see that nobody knows it.
            let small = |name: &str| name.starts_with(char::is_lowercase);
            let is_a_fault = match declared {
                Some(name) => {
                    // What stands in a definition nobody knows, the model reads for a name of the library.
                    let holds_a_form = |form| {
                        let mut parts = self.tree.children(form).iter();
                        parts.any(|&part| !self.tree.children(part).is_empty())
                    };
                    let is_a_top = form.is_some_and(|form| {
                        self.tree.parent(form).is_none()
                            && !self.tree.is_a_chain(form)
                            && !holds_a_form(form)
                    });
                    let around = self
                        .tree
                        .parent(node)
                        .and_then(|form| self.tree.call_of(form));
                    let is_of_a_pool = around.is_some_and(|call| {
                        self.leaf(call[0]) == Some("pool") && call.get(1) == Some(&node)
                    });
                    let is_a_case = matches!(name, "Some" | "None" | "Ok" | "Err");
                    let is_taken = match form {
                        Some(_) => small(name) || module::is_given(name) && !is_a_top,
                        None if is_meant => is_a_case,
                        None => small(name) || module::is_given(name),
                    };
                    is_taken || is_of_a_pool || self.is_bound_around(node, name)
                }
                None if unseen.prefixed && !is_unique && !module::is_prefixed(word) => {
                    used.contains(&node) || small(word) && !is_meant
                }
                None => false,
            };
            if is_a_fault {
                self.unstated_at(node, part::FAULT);
                continue;
            }
            // The model asks what a form with a name as `control` reads, also where a `let` binds that name.
            if !is_unique && !is_meant && self.has_the_place_of_a_source(node) {
                self.unstated_at(node, part::FAULT);
                continue;
            }
            if unseen.why == Why::Head && self.is_written_as_another(node) {
                self.unstated_at(node, part::FAULT);
                continue;
            }
            // LET-08: a binding is meant, not the name of a module. An island or a declaration is no value.
            if !is_unique && used.contains(&node) {
                continue;
            }
            if !is_unique && !is_meant {
                // A variable of a type (TYPE-08), a method in an instance, or a word that the
                // checker does not read.
                let is_one = small(word) && !module::is_prefixed(word);
                if is_one || self.is_bound_around(node, word) {
                    continue;
                }
            }
            // What a definition that does not stand on the top level defines, nobody knows (FIND-12). The model
            // finds the name in a pattern or a type all the same. One that lost its prefix is another name (MOD-24).
            let is_itself = unseen.prefixed == module::is_prefixed(word);
            let beside = (!is_unique).then(|| self.is_defined_beside_the_top(word));
            if let Some(is_followed) = beside.flatten() {
                if !(is_itself && is_followed && is_meant) {
                    self.unstated_at(node, part::FAULT);
                }
                continue;
            }
            if unseen.why == Why::Head {
                self.unstated_at(node, part::FAULT);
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

    /// Whether the model takes this word, the head of a rewrite that another module defines, for another one than where
    /// the program names the same: that of an input keeps its name where the island has it, but not in the body, and a
    /// declaration that does not stand on the top level loses it.
    fn is_written_as_another(&self, node: usize) -> bool {
        let is_seen = |name: usize| self.tree.nodes()[name].unseen().is_none();
        let uses = self.out.uses.iter().filter(|of| of.node == node);
        let mut bindings = uses.map(|of| self.out.bindings[of.binding].name);
        let form = self.tree.parent(node);
        let is_declared = form.is_some_and(|form| {
            self.tree.children(form).get(1) == Some(&node) && self.tree.head(form) == Some("Stored")
        });
        is_declared || bindings.any(is_seen)
    }

    /// Whether the word at this node stands where a form that a `let` or a `defop` does not hide has the name of an
    /// island or of a declaration.
    fn has_the_place_of_a_source(&self, node: usize) -> bool {
        let form = self.tree.parent(node);
        let Some(call) = form.and_then(|form| self.tree.call_of(form)) else {
            return false;
        };
        match self.leaf(call[0]) {
            Some("send" | "emit") => {
                let mut pairs = call.windows(2);
                pairs.any(|pair| self.leaf(pair[0]) == Some("->") && pair[1] == node)
            }
            Some(head) => module::is_asking(head) && call.get(1) == Some(&node),
            None => false,
        }
    }

    /// For each node, whether it stands in a form where the checker does not look; in the text the value of a
    /// chain stands before the form that the chain hands it to.
    pub(super) fn hidden(&self, in_the_text: bool) -> Vec<bool> {
        let ends = &self.out.ends;
        let mut hidden = vec![false; ends.len()];
        for node in 0..ends.len() {
            if let Role::Apart(parts) = &self.out.roles[node] {
                let around = hidden[node];
                hidden[node + 1..ends[node]].fill(true);
                let handed = in_the_text.then(|| self.tree.value_of_a_stage(node));
                for part in parts.iter().copied().chain(handed.flatten()) {
                    hidden[part..ends[part]].fill(around);
                }
            }
        }
        hidden
    }

    /// What a chain hands to a form where the checker does not look.
    pub(super) fn handed_on(&self) -> Vec<usize> {
        let nodes = self.tree.nodes();
        if nodes.iter().all(|node| node.chain().is_none()) {
            return Vec::new();
        }
        let (hidden, hidden_in_the_text) = (self.hidden(false), self.hidden(true));
        let is_handed = |&node: &usize| hidden[node] && !hidden_in_the_text[node];
        (0..nodes.len()).filter(is_handed).collect()
    }

    /// Whether a definition, a `let`, a parameter or a pattern has its name at this node.
    fn is_defined_or_bound_at(&self, node: usize) -> bool {
        let mut bindings = self.out.bindings.iter();
        self.is_the_name_of_a_definition(node) || bindings.any(|of| of.name == node)
    }

    /// Whether a form around the node binds the name.
    fn is_bound_around(&self, node: usize, name: &str) -> bool {
        self.out.bindings.iter().any(|of| {
            let form = of.form();
            form <= node && node < self.out.ends[form] && self.leaf(of.name) == Some(name)
        })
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
