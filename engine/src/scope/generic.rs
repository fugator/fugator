//! What the library gives for values of any type (`73-library`): the cases of `Option`, `or-else` and the functions
//! over lists.

use super::{Context, Given, Role, Walk};
use crate::library::Generic;

impl Walk<'_, '_> {
    /// A call of one of these names. The parts of a case stand by position like those of every case, so the checker
    /// says where they do not fit (ENUM-05).
    pub(super) fn generic(&mut self, node: usize, of: Generic, given: &[usize], context: Context) {
        if of.case().is_none() && given.len() != of.takes() {
            let gives = match of {
                _ if of.gives_a_list() => Given::List,
                _ if of.gives_an_option() => Given::Option,
                _ => Given::Hole,
            };
            return self.called_wrong(node, given, gives, false, context);
        }
        self.out.roles[node] = Role::Generic {
            of,
            args: given.to_vec(),
        };
        self.children(node, given, context);
    }
}
