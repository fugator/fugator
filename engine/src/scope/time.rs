//! `now`, `tick-dt`, `tick-rate`, `seconds` and `cycle` (`74-time`, `60-islands`): where they are
//! read, and in the body of which `every-when` (EVERY-07).

use super::{Role, Scoped, Walk};
use crate::collection::Operation;
use crate::read::Tree;
use crate::time::{Moment, Timed};

/// The reason to stop at a program that reads the time and holds something that is not small: the engine
/// does not know the hint on what computes in every tick (`W-KOSTEN-02`, INCR-28).
const RATES: &str = "rates";

impl<'a> Walk<'_, 'a> {
    /// A name that no binding of the program hides, as a value: one of those the language gives a
    /// value to, or a field path that begins with it.
    pub(super) fn given_name(&mut self, node: usize, name: &'a str) {
        let Some(moment) = Moment::of(name) else {
            return self.unknown_name(node, name);
        };
        self.out.roles[node] = Role::Moment(moment);
        self.out.order.push(node);
    }

    /// Whether a call with this head at `node` is one of `seconds` or `cycle`, whose arguments the
    /// walk reads like those of an operator.
    pub(super) fn is_timed(&mut self, node: usize, head: &str) -> bool {
        let timed = Timed::of(head);
        if let Some(timed) = timed {
            self.out.roles[node] = Role::Timed(timed);
        }
        timed.is_some()
    }
}

/// For each node the innermost `every-when` in whose body it stands, also through a `fn`: there
/// `tick-dt` is the time since the last run (EVERY-07).
fn slower(tree: &Tree<'_>, scoped: &Scoped) -> Vec<Option<usize>> {
    let mut slower = vec![None; tree.nodes().len()];
    // A node comes before what stands in it.
    for node in 0..slower.len() {
        for &child in tree.children(node) {
            slower[child] = slower[node];
        }
        if let Role::EveryWhen { body, .. } = &scoped.roles[node] {
            for &k in body {
                slower[k] = Some(node);
            }
        }
    }
    slower
}

/// What only the whole program shows: the `every-when` around each node, and where the engine stops for
/// the rates.
pub(super) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    // How far an `xfade` goes in a tick rests on the length of that tick, too, and how much of its
    // weight an element of a `retain` loses (FADE-31, FADE-44).
    let rests_on_it = |role: &Role| {
        matches!(
            role,
            Role::Moment(_)
                | Role::Fade { time: Some(_), .. }
                | Role::Operation {
                    of: Operation::Retain,
                    ..
                }
        )
    };
    if scoped.roles.iter().any(rests_on_it) {
        scoped.slower = slower(tree, scoped);
    }
    // What reads the number or the time of the tick and what is not small.
    let ticks = |role: &Role| {
        matches!(role, Role::Moment(Moment::Now))
            || matches!(role, Role::Make(maker) if maker.reads_its_place())
    };
    let is_costly = |role: &Role| {
        matches!(role, Role::Call { .. } | Role::Bare { .. } | Role::List(_))
            || role.is_over_a_collection()
    };
    if scoped.roles.iter().any(ticks) && scoped.roles.iter().any(is_costly) {
        scoped.unstated.get_or_insert(RATES);
    }
}
