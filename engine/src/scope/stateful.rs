//! The operators with state (`83-state-operators`): what their calls say in the text of the program.

use std::cmp::Ordering;

use super::{Context, Given, Role, TimelineRead, Walk};
use crate::leaf;
use crate::stateful::Stateful;

/// The box of the model where an operator with state stands at several places, one of them in a branch: the warning
/// of EACH-34 it does not give (`52-defop`).
const INSTANCES: &str = "instances";

impl Role {
    /// The operator with state that this calls, also in a way that it does not take.
    pub(crate) fn stateful(&self) -> Option<Stateful> {
        match self {
            Role::Stateful { of, .. }
            | Role::Miscalled {
                gives: Given::State(of),
                ..
            } => Some(*of),
            _ => None,
        }
    }

    /// The expression whose type tells what a cell without a name holds, beside that of the form itself: the value that
    /// a `changed?` keeps, and the function that gives `added` and `removed` their keys.
    pub(crate) fn holds_too(&self) -> Option<usize> {
        match self {
            Role::Stateful { of, args, .. } if *of == Stateful::Changed => Some(args[0]),
            Role::Stateful { of, args, .. } if of.compares_lists() => Some(args[1]),
            _ => None,
        }
    }
}

impl Walk<'_, '_> {
    /// A call of an operator with state.
    pub(super) fn stateful_call(
        &mut self,
        node: usize,
        of: Stateful,
        children: &[usize],
        context: Context,
    ) {
        let given = &children[1..];
        self.numbers_in_the_text(node, of, given);
        let args = of.args(given, |k| self.leaf(k));
        let Some(args) = args else {
            return self.called_wrong(node, given, Given::State(of), true, context);
        };
        self.out.roles[node] = Role::Stateful {
            of,
            args: args.clone(),
            branch: context.branch,
            reader: context.reader,
        };
        self.site(node, context);
        self.children(node, &args, context);
    }

    /// The depth of a `history` is a whole number from 1 on (STATE-31), the rate of a `pulse-rate` a number above 0
    /// (STATE-35), and one says how far a `delay` goes back, each written there.
    fn numbers_in_the_text(&mut self, node: usize, of: Stateful, given: &[usize]) {
        let wrong = match of {
            Stateful::History => {
                let pairs = given.windows(2);
                let depths = pairs.filter(|pair| self.leaf(pair[0]) == Some(":depth"));
                let depths: Vec<usize> = depths.map(|pair| pair[1]).collect();
                let wrong = |&k: &usize| self.counted_or_to_come(k).is_none();
                depths.into_iter().filter(wrong).count()
            }
            Stateful::PulseRate => match given.first() {
                Some(&rate) => {
                    let is_one = self.leaf(rate).is_some_and(leaf::is_above_zero);
                    usize::from(!is_one && !self.is_to_come(rate))
                }
                None => 0,
            },
            Stateful::Delay => usize::from(self.is_no_way_back(given)),
            _ => 0,
        };
        for _ in 0..wrong {
            self.found("E-FORM-03", self.line(node));
        }
    }

    /// Whether the text does not say how far a `delay` with these arguments goes back: behind its `:max` stands a number
    /// above 0 (NATIVE-14), and without one its time is a number from 0 on (NATIVE-12). Of a call that does not fit it says
    /// nothing.
    fn is_no_way_back(&mut self, given: &[usize]) -> bool {
        let is_the_word = |k: usize| self.leaf(k) == Some(":max");
        let pairs = given.windows(2).filter(|pair| is_the_word(pair[0]));
        let mut written: Vec<usize> = pairs.map(|pair| pair[1]).collect();
        if !given.iter().any(|&k| is_the_word(k)) {
            written.extend(given.get(1));
        }
        for k in written {
            self.is_to_come(k);
        }
        let Some((args, options)) = self.tree.options_apart(given) else {
            return false;
        };
        let &[_, time] = &args[..] else {
            return false;
        };
        let most = options
            .iter()
            .find(|&&(word, _)| self.leaf(word) == Some(":max"));
        let (number, least) = match most {
            Some(&(_, most)) => (most, Ordering::Greater),
            None => (time, Ordering::Equal),
        };
        let side = self.leaf(number).and_then(leaf::side_of_zero);
        side.is_none_or(|side| side < least) && !self.is_to_come(number)
    }

    /// W-HINWEIS-22 at each `history` and each `delay` in the body of an `every-when` over a name that is bound outside
    /// it (STATE-32, NATIVE-21).
    pub(super) fn histories_of_outer_names(&mut self) {
        let bodies = |role: &Role| match role {
            Role::EveryWhen { body, .. } => body.clone(),
            _ => Vec::new(),
        };
        let bodies: Vec<usize> = self.out.roles.iter().flat_map(bodies).collect();
        for node in 0..self.out.roles.len() {
            let of = self.out.roles[node].stateful();
            if !of.is_some_and(Stateful::gives_a_value_again) {
                continue;
            }
            let over = self.tree.children(node).get(1).copied();
            let Some(&Role::Name(used)) = over.map(|over| &self.out.roles[over]) else {
                continue;
            };
            let name = self.out.bindings[self.out.uses[used].binding].name;
            let within = |body: usize, k: usize| (body..self.out.ends[body]).contains(&k);
            if bodies
                .iter()
                .any(|&body| within(body, node) && !within(body, name))
            {
                self.found("W-HINWEIS-22", self.line(node));
            }
        }
    }

    /// The model stops where one of these operators, `playhead` or `passed?` stands at several places, one of them in a
    /// branch or in a step of a `sequence`.
    pub(super) fn stateful_in_branches(&mut self) {
        let calls = self.sites.iter().filter_map(|site| {
            let of = match &self.out.roles[site.node] {
                Role::Reads(TimelineRead { by, .. }) if by.has_state() => Err(*by as usize),
                role => Ok(role.stateful()? as usize),
            };
            Some((of, site.is_in_a_branch))
        });
        let mut calls: Vec<(Result<usize, usize>, bool)> = calls.collect();
        calls.sort_unstable_by_key(|&(of, _)| of);
        let mut alike = calls.chunk_by(|a, b| a.0 == b.0);
        if alike
            .any(|calls| calls.len() > 1 && calls.iter().any(|&(_, is_in_a_branch)| is_in_a_branch))
        {
            self.open(INSTANCES);
        }
    }
}
