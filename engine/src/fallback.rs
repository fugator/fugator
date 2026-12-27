//! What an output shows when nothing new comes: the chain behind `:fallback`, at an entry of a `DmxOut` or at an
//! `Output` in the `Venue` (`86-devices`, FALLBACK-01 to FALLBACK-03). The program does not see what it does. The lamps
//! follow it in [`light`](crate::light) and the picture in [`wall`](crate::wall).

use std::time::Duration;

use crate::leaf::{self, Kind as Leaf, string_of};
use crate::read::Tree;

/// A step of a chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Step<T> {
    pub(crate) shows: T,
    /// How long it holds; none for one without an end.
    pub(crate) lasts: Option<Duration>,
}

/// The step of a chain that holds so long after the last picture or value, and how long it has held; none where that is
/// black, which stands behind the last (FALLBACK-03, FALLBACK-06). What cannot be shown gives its place to the next.
pub(crate) fn now<T>(
    chain: &[Step<T>],
    since: Duration,
    is_there: impl Fn(&T) -> bool,
) -> (Option<usize>, Duration) {
    let mut left = since;
    for (k, step) in chain
        .iter()
        .enumerate()
        .filter(|(_, step)| is_there(&step.shows))
    {
        let is_last = k + 1 == chain.len();
        match step
            .lasts
            .filter(|_| !is_last)
            .and_then(|lasts| left.checked_sub(lasts))
        {
            Some(rest) => left = rest,
            None => return (Some(k), left),
        }
    }
    (None, left)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Shown {
    /// What came last: `:last-frame` or `:hold`.
    Last,
    /// The picture in this file: `(still datei)`.
    Still(String),
    /// `:black`.
    Black,
    /// The value of the expression at this node: `(value x)`.
    Value(usize),
}

/// Whose chain it is; each knows its own steps (FALLBACK-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Of {
    Picture,
    Lamp,
}

/// The chain that is written there, if it is one, with at least one step (FALLBACK-12).
pub(crate) fn chain(tree: &Tree<'_>, written: usize, of: Of) -> Option<Vec<Step<Shown>>> {
    let mut chain: Vec<Step<Shown>> = Vec::new();
    for &item in tree.square(written)? {
        match (step(tree, item, of), chain.last_mut()) {
            (Some(shows), _) => chain.push(Step { shows, lasts: None }),
            (None, Some(last)) if last.lasts.is_none() => last.lasts = Some(seconds(tree, item)?),
            _ => return None,
        }
    }
    (!chain.is_empty()).then_some(chain)
}

fn step(tree: &Tree<'_>, item: usize, of: Of) -> Option<Shown> {
    if let Some(leaf) = tree.leaf(item) {
        return match (of, leaf) {
            (Of::Picture, ":last-frame") | (Of::Lamp, ":hold") => Some(Shown::Last),
            (Of::Picture, ":black") => Some(Shown::Black),
            _ => None,
        };
    }
    let &[head, inner] = tree.call_of(item)? else {
        return None;
    };
    match (of, tree.leaf(head)?) {
        (Of::Picture, "still") => {
            let text = tree.leaf(inner)?;
            (leaf::kind(text) == Leaf::String).then(|| Shown::Still(string_of(text)))
        }
        (Of::Lamp, "value") => Some(Shown::Value(inner)),
        _ => None,
    }
}

/// How long a step lasts: more than nothing (FALLBACK-03).
fn seconds(tree: &Tree<'_>, item: usize) -> Option<Duration> {
    let text = tree.leaf(item).filter(|text| leaf::is_above_zero(text))?;
    let seconds: f64 = match text.contains('.') {
        true => text.parse::<f32>().ok()?.into(), // A number with a point is a `Float` (NUM-09).
        false => text.parse().ok()?,
    };
    Some(Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX))
}

#[cfg(test)]
mod tests {
    use super::{Duration, Step, now};

    /// FALLBACK-03, FALLBACK-06.
    #[test]
    fn what_cannot_be_shown_gives_its_place_to_the_next() {
        let step = |shows, lasts: Option<u64>| Step {
            shows,
            lasts: lasts.map(Duration::from_secs),
        };
        let chain = [step('a', Some(2)), step('b', Some(5)), step('c', Some(1))];
        let at = |since, gone| {
            let (step, held) = now(&chain, Duration::from_secs(since), |&of| of != gone);
            (step.map(|k| chain[k].shows), held.as_secs())
        };
        // The last holds without an end, also with a time behind it.
        for (since, all, without_b, without_c) in [
            (0, (Some('a'), 0), (Some('a'), 0), (Some('a'), 0)),
            (2, (Some('b'), 0), (Some('c'), 0), (Some('b'), 0)),
            (6, (Some('b'), 4), (Some('c'), 4), (Some('b'), 4)),
            (9, (Some('c'), 2), (Some('c'), 7), (None, 2)),
        ] {
            assert_eq!(at(since, ' '), all);
            assert_eq!(at(since, 'b'), without_b);
            assert_eq!(at(since, 'c'), without_c);
        }
    }
}
