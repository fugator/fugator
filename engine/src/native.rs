//! What the text says of a native operator that a `defnative` declares (`docs/spec/89-native.md`, NATIVE-22 to
//! NATIVE-32): where its code lies and what it says of itself. The engine neither has that code nor runs it.

use crate::leaf::{self, Kind};
use crate::read::Tree;

/// The head of a declaration.
pub(crate) const DEFNATIVE: &str = "defnative";

/// The head of the body that the `defop` has as which the reader writes a `defnative` out: no leaf of a text holds a
/// bracket (READ-01).
pub(crate) const CODE: &str = "(code)";

/// The words with a text behind them that say where the code lies: one of these pairs (NATIVE-24).
const PLACES: [[&str; 2]; 2] = [[":crate", ":symbol"], [":wasm", ":export"]];

/// What a native operator says of itself; what it does not say holds with caution (NATIVE-26 to NATIVE-31).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Native {
    /// `:state :opaque`: it has state.
    pub(crate) state: bool,
    /// `:snapshot`: its state can be saved.
    pub(crate) snapshot: bool,
    /// `:deterministic`: the same inputs give the same bits.
    pub(crate) deterministic: bool,
    /// `:total`: it cannot fail.
    pub(crate) total: bool,
    /// `:small`: it counts as small.
    pub(crate) small: bool,
    /// `:domain :gpu`: it computes on the GPU.
    pub(crate) on_the_gpu: bool,
}

impl Native {
    /// What these options say, those behind the type that it gives. Where they do not say it as they must, the first
    /// that is wrong (NATIVE-25, NATIVE-32), or none where the text names no code or two (NATIVE-24).
    pub(crate) fn read(tree: &Tree<'_>, options: &[usize]) -> Result<Native, Option<usize>> {
        let mut found: Vec<(&str, usize)> = Vec::new();
        let mut rest = options.iter().copied();
        while let Some(option) = rest.next() {
            let word = tree.keyword(option).unwrap_or_default();
            let mut is_behind = |fits: &dyn Fn(&str) -> bool| {
                let value = rest.next().and_then(|value| tree.leaf(value));
                value.is_some_and(fits)
            };
            let is_one = match word {
                ":snapshot" | ":deterministic" | ":pure" | ":total" | ":small" => true,
                ":state" => is_behind(&|value| value == ":opaque"),
                ":domain" => is_behind(&|value| value == ":gpu"),
                _ => {
                    PLACES.as_flattened().contains(&word)
                        && is_behind(&|value| leaf::kind(value) == Kind::String)
                }
            };
            if !is_one || found.iter().any(|&(other, _)| other == word) {
                return Err(Some(option));
            }
            found.push((word, option));
        }
        let at = |word: &str| found.iter().find(|of| of.0 == word).map(|of| of.1);
        let says = |word: &str| at(word).is_some();
        let named = PLACES.map(|words| words.map(says));
        if !matches!(
            named,
            [[true, true], [false, false]] | [[false, false], [true, true]]
        ) {
            return Err(None);
        }
        if let (Some(snapshot), None) = (at(":snapshot"), at(":state")) {
            return Err(Some(snapshot));
        }
        Ok(Native {
            state: says(":state"),
            snapshot: says(":snapshot"),
            deterministic: says(":deterministic"),
            total: says(":total"),
            small: says(":small"),
            on_the_gpu: says(":domain"),
        })
    }
}

/// The options of the native operator that this `defop` stands for, given what stands in it; none where it is one
/// that the text writes.
pub(crate) fn options<'t>(tree: &'t Tree<'_>, children: &[usize]) -> Option<&'t [usize]> {
    let code = children.last().and_then(|&body| tree.call_of(body))?;
    let (&head, options) = code.split_first()?;
    (tree.leaf(head) == Some(CODE)).then_some(options)
}
