//! A `fn` in the place of the bare name of an operator of the library, which calls it (LIB-63).

use std::collections::HashMap;
use std::sync::LazyLock;

use super::write::Part;
use super::{Bracket, Tree};

/// How many parameters such a `fn` may have.
pub(crate) const MOST_PARAMETERS: usize = 1 << 10;

/// The names of its parameters are the ends of this one word, each with one letter more in front than the one before. No
/// text has such a name, as a space is in it (READ-01).
static PARAMETERS: LazyLock<String> = LazyLock::new(|| "v".repeat(MOST_PARAMETERS) + OF_A_NAME);
const OF_A_NAME: &str = " of a name";

fn parameter(k: usize) -> &'static str {
    &PARAMETERS[MOST_PARAMETERS - 1 - k..]
}

impl<'a> Tree<'a> {
    /// Whether this is a parameter of such a `fn`, or its name in the call.
    pub(crate) fn is_of_a_bare_name(&self, node: usize) -> bool {
        self.leaf(node)
            .is_some_and(|text| text.ends_with(OF_A_NAME))
    }

    /// The tree with the `fn` that calls it with so many arguments in the place of each of these names, as in
    /// `(fn [x] (sin x))` for `sin`. There are no more of them than [`MOST_PARAMETERS`].
    pub(crate) fn with_names_called(&self, names: &HashMap<usize, usize>) -> Tree<'a> {
        self.written_out((), |node, ()| {
            let &count = names.get(&node)?;
            let parameters = || (0..count).map(|k| Part::Word(parameter(k), node));
            let call = [Part::Within(node, Vec::new())]
                .into_iter()
                .chain(parameters());
            let parts = vec![
                Part::Word("fn", node),
                Part::New(Bracket::Square, node, parameters().collect()),
                Part::New(Bracket::Round, node, call.collect()),
            ];
            Some((Part::New(Bracket::Round, node, parts), ()))
        })
    }
}
