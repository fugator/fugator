//! Native operators (`89-native`): the foreign code of one that a `defnative` declares.

use super::{Context, Hole, Role, Walk};
use crate::native::{CODE, DEFNATIVE, Native};
use crate::part;

impl Walk<'_, '_> {
    /// The foreign code of a native operator. With `:state :opaque` it has state at its place, as a `defop` has its cells
    /// (NATIVE-40). What it gives the engine does not know, and the model does not either (box `native-code`): it
    /// stops at the name of the operator.
    pub(super) fn native_code(&mut self, node: usize, children: &[usize], context: Context) {
        let Ok(of) = Native::read(self.tree, &children[1..]) else {
            // A definition that is not written as one is not read. This one stands in a chain that is wrong (DEFOP-32).
            self.out.roles[node] = Role::Hole {
                args: Vec::new(),
                of: Hole::Anything,
            };
            return self.children(node, &[], context);
        };
        self.out.roles[node] = Role::Native(of);
        if of.state {
            self.site(node, context);
        }
        let form = self.tree.parent(node).expect("it is the body of a `defop`");
        self.open_at(self.tree.children(form)[1], part::NATIVE);
        self.children(node, &[], context);
    }

    /// Where the word `defnative` is the name of something else, a port, a method, a parameter of one, a part of a case or
    /// what a `for-each` binds, the model takes the bracket that begins with it for a declaration all the same (#876).
    pub(super) fn natives_that_are_none(&mut self) {
        let tree = self.tree;
        let begins = |&node: &usize| tree.head(node) == Some(DEFNATIVE);
        for node in (0..tree.size()).filter(begins) {
            let is_seen = match self.out.roles[node] {
                Role::Apply(used) => {
                    let form = self.out.bindings[self.out.uses[used].binding].form();
                    let is_a_branch = matches!(self.out.roles[form], Role::Branch { .. });
                    is_a_branch || matches!(tree.head(form), Some("let" | "fn" | "defop"))
                }
                _ => self.is_no_declaration_to_the_model(node),
            };
            if !is_seen {
                self.unstated_at(node, part::FAULT);
            }
        }
    }

    /// Whether the model, too, sees that this bracket with the head `defnative` declares nothing: it is the field of a record,
    /// a case, a branch or a pattern, or it stands where a form binds a name.
    fn is_no_declaration_to_the_model(&self, node: usize) -> bool {
        let tree = self.tree;
        let mut around = std::iter::successors(tree.parent(node), |&of| tree.parent(of));
        let [Some(form), outer] = [around.next(), around.next()] else {
            return false;
        };
        let holds_branches = |of: usize| matches!(tree.head(of), Some("match" | "xfade"));
        if holds_branches(form) || matches!(tree.head(form), Some("defrecord" | "defenum")) {
            return true;
        }
        if let Some(outer) = outer
            && tree.square(form).is_some()
        {
            return match tree.head(outer) {
                // To the model the names of a `defnative` hide nothing in it.
                Some("defop") => {
                    let last = tree.children(outer).last();
                    last.and_then(|&body| tree.head(body)) != Some(CODE)
                }
                Some("fn" | "let" | "for-each") => true,
                // An entry of an island or of a device, or a parameter of a method.
                _ => false,
            };
        }
        // A pattern, with all that lies in it.
        let mut around = std::iter::successors(Some(node), |&of| tree.parent(of));
        around.any(|part| {
            let branch = tree.parent(part);
            branch.is_some_and(|branch| {
                tree.children(branch).first() == Some(&part)
                    && tree.parent(branch).is_some_and(holds_branches)
            })
        })
    }
}
