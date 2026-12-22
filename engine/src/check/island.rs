//! `defisland` (`60-islands`).

use super::Checker;

impl Checker<'_, '_> {
    /// An island gives no value: each expression of its body before the last has the type `Unit`
    /// (LET-12), and what stands under `:init` in its head is an expression by itself.
    pub(super) fn check_island(&mut self, island: usize) -> super::Node {
        let island = &self.scoped.outside.islands[island];
        if let Some((_, before_last)) = island.body.split_last() {
            self.unit_before_last(before_last);
        }
        super::UNSEEN
    }
}
