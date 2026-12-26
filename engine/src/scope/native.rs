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
        let around: Vec<usize> = std::iter::successors(tree.parent(node), |&of| tree.parent(of))
            .take(3)
            .collect();
        let head = |k: usize| around.get(k).and_then(|&of| tree.head(of));
        let is_a_parameter = around.first().is_some_and(|&of| tree.square(of).is_some());
        match [head(0), head(1), head(2)] {
            [Some("defrecord" | "defenum" | "match" | "xfade"), ..] => true,
            [Some("definterface" | "instance"), ..] | [_, Some("defenum"), _] => false,
            // To the model the names of a `defnative` hide nothing in it.
            [_, Some("defop"), _] if is_a_parameter => {
                let last = tree.children(around[1]).last();
                last.and_then(|&body| tree.head(body)) != Some(CODE)
            }
            [_, Some("fn" | "let" | "for-each"), _] if is_a_parameter => true,
            [_, _, Some("definterface" | "instance")] => false,
            // An entry of an island or of a device.
            _ => !is_a_parameter,
        }
    }
}
