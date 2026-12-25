//! `now`, `tick-dt`, `tick-rate`, `wall-clock`, and the functions over times (`74-time`, `60-islands`): where they
//! are read, and in the body of which `every-when` (EVERY-07).

use super::{Context, Role, Scoped, Walk};
use crate::civil::{self, Dated, Language};
use crate::collection::Operation;
use crate::effect::SIGNATURES;
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::Tree;
use crate::time::{Moment, Timed};

impl<'a> Walk<'_, 'a> {
    /// A name that no binding of the program hides, as a value: one of those the language gives a
    /// value to, or a field path that begins with it.
    pub(super) fn given_name(&mut self, node: usize, name: &'a str) {
        let Some(moment) = Moment::of(name) else {
            if !self.is_constant(node, name) {
                self.unknown_name(node, name);
            }
            return;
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

    /// Whether a call with this head at `node` is one of a function over civil time, whose arguments the walk
    /// reads like those of an operator.
    pub(super) fn is_dated(&mut self, node: usize, head: &str) -> bool {
        let dated = Dated::of(head);
        if let Some(dated) = dated {
            self.out.roles[node] = Role::Dated(dated);
        }
        dated.is_some()
    }

    /// `(format-time x pattern :lang l)` (TIME-44, TIME-47). What the pattern asks for, the type of `x` says. What
    /// another option means, no rule says; beside one the model types the arguments without a look at what their
    /// names mean, which goes well only where they have none.
    pub(super) fn format_time_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some((args, options)) = self.tree.options_apart(&children[1..]) else {
            // The model looks at the prefixes of the names in it all the same (MOD-23), though it cannot read the
            // form (FIND-03).
            let mut inside = self.tree.nodes()[node..self.out.ends[node]].iter();
            return match inside.any(|of| of.unseen().is_some()) {
                true => self.is_lacking(node, part::FAULT),
                false => self.nobody_knows(node, SIGNATURES),
            };
        };
        let mut lang = None;
        for (word, value) in options {
            match self.leaf(word) {
                Some(":lang") => lang = Some(value),
                _ if (args.iter()).all(|&arg| self.leaf(arg).is_some_and(leaf::is_value)) => {
                    self.open_at(node, SIGNATURES);
                }
                _ => return self.is_lacking(node, part::FAULT),
            }
        }
        let string = |of: usize| {
            let text = self.leaf(of);
            let text = text.filter(|text| leaf::kind(text) == Kind::String);
            text.map(leaf::string_of)
        };
        let lang = lang.map(|lang| string(lang).and_then(|lang| Language::of(&lang)));
        let pattern = args.get(1).and_then(|&pattern| string(pattern));
        let pattern = match pattern.map(|text| civil::pattern(&text)).transpose() {
            Ok(pattern) => pattern,
            Err(reason) => {
                self.unstated_at(node, reason);
                None
            }
        };
        self.children(node, &args, context);
        self.out.roles[node] = Role::FormatTime {
            args,
            pattern,
            lang,
        };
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

/// What only the whole program shows: the `every-when` around each node.
pub(super) fn add(tree: &Tree<'_>, scoped: &mut Scoped) {
    // How far an `xfade` goes in a tick rests on the length of that tick, too, and how much of its
    // weight an element of a `retain` loses (FADE-31, FADE-44), what an operator with state counts
    // (ISLAND-35), and how long a waiting step of a `sequence` waits (STEP-08).
    let rests_on_it = |role: &Role| {
        matches!(
            role,
            Role::Moment(_)
                | Role::Sequence(_)
                | Role::Fade { time: Some(_), .. }
                | Role::Operation {
                    of: Operation::Retain,
                    ..
                }
        ) || matches!(role, Role::Stateful { of, .. } if of.rests_on_the_tick())
    };
    if scoped.roles.iter().any(rests_on_it) {
        scoped.slower = slower(tree, scoped);
    }
}
