//! A `defnative` written out as the `defop` whose body is the foreign code (NATIVE-23): so what holds for a `defop` holds
//! for it, and nothing that checks has to know it.

use std::collections::HashSet;

use super::write::Part;
use super::{Bracket, Tree};
use crate::native::CODE;

/// The head, the name, the parameters, `->` and the type come before the options.
const WRITTEN: usize = 5;

impl<'a> Tree<'a> {
    /// The tree with each of these forms with the head `defnative` as such a `defop`. Its options stand in the body; a
    /// `:pure` is one of the `defop` too (NATIVE-35). A form that is too short for a body is a `defop` that has none.
    pub(crate) fn natives_written_out(&self, natives: &HashSet<usize>) -> Tree<'a> {
        self.written_out((), |node, ()| {
            natives.contains(&node).then(|| (self.as_a_defop(node), ()))
        })
    }

    /// Whether this `defop` stands in the text as a `defnative`: its head came in for the whole form.
    pub(crate) fn was_a_native(&self, node: usize) -> bool {
        let head = self.children(node).first();
        head.is_some_and(|&head| self.nodes[head].from == self.nodes[node].from)
    }

    fn as_a_defop(&self, node: usize) -> Part<'a> {
        let children = self.children(node);
        let (written, options) = children.split_at(children.len().min(WRITTEN));
        let mut parts = vec![Part::Word("defop", node)];
        parts.extend(written[1..].iter().map(|&k| Part::Old(k)));
        if written.len() == WRITTEN {
            let is_pure = |&&k: &&usize| self.leaf(k) == Some(":pure");
            parts.extend(options.iter().filter(is_pure).map(|&k| Part::Old(k)));
            let code = [Part::Word(CODE, node)].into_iter();
            let code = code.chain(options.iter().map(|&k| Part::Old(k)));
            parts.push(Part::New(Bracket::Round, node, code.collect()));
        }
        Part::Within(node, parts)
    }
}
