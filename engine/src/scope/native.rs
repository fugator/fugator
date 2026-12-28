//! Native operators (`89-native`): the foreign code of one that a `defnative` declares.

use super::{Context, Hole, Role, Walk};
use crate::native::Native;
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
}
