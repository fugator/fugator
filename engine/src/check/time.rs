//! Times (`74-time`), ids and random numbers (`75-identity`): the types of `now`, `tick-dt` and
//! `tick-rate`, and what `random`, `new-id`, `id-of`, `event-id`, `hash` and `hash-float` take (RAND-05)
//! and give.

use std::collections::HashSet;

use super::places::Side;
use super::types::{ANY, Name, SHOW_TIME, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::identity::Maker;
use crate::part::{LIBRARY, TEMPO};
use crate::scope::{Common, Dimensions};
use crate::time::Moment;

/// The box of the model at `event-id`: what an event is, it does not know.
const EVENT_IDS: &str = "event-ids";

/// The operators that repeat, and the forms that read what may change while the show runs (STATE-53, STATE-54).
const WAVES: [&str; 5] = ["sin", "cos", "tan", "fract", "mod"];
const CHANGING: [&str; 4] = ["control", "port", "fired?", "track"];

/// What only says how two numbers lie to each other: neither goes any further there (STATE-52).
const COMPARING: [&str; 5] = ["=", "<", "<=", ">", ">="];

impl<'a> Checker<'_, 'a> {
    /// The engine stops where the number of the seconds of the show may go into a wave (STATE-53), or into a product or a
    /// quotient with something that may change (STATE-54): it does not follow that number yet (STATE-52).
    pub(super) fn seconds_of_the_show(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        let is_one = |node: usize| {
            let time = tree.children(node).get(1);
            time.is_some_and(|&time| self.types.now(self.typ(time)) == SHOW_TIME)
        };
        let is_called = |words: &[&str]| {
            let mut nodes = 0..scoped.roles.len();
            nodes.any(|node| {
                let head = scoped.form_at(tree, node);
                head.is_some_and(|head| words.contains(&head))
            })
        };
        let is_a_comparison = |node: &usize| {
            let form = scoped.form_at(tree, *node);
            form.is_some_and(|form| COMPARING.contains(&form))
        };
        let nodes = 0..scoped.roles.len();
        let comparisons = nodes.clone().filter(is_a_comparison);
        let compared: HashSet<usize> = comparisons
            .flat_map(|node| tree.children(node))
            .copied()
            .collect();
        let goes_on = |node: usize| {
            scoped.form_at(tree, node) == Some("seconds")
                && !compared.contains(&node)
                && is_one(node)
        };
        if !nodes.clone().any(goes_on) {
            return;
        }
        let mut islands = scoped.outside.islands.iter();
        let is_changing = is_called(&CHANGING) || islands.any(|of| !of.inputs.is_empty());
        if is_called(&WAVES) || is_changing && is_called(&["*", "/"]) {
            self.unstated.get_or_insert(TEMPO);
        }
    }

    /// One of the names the language gives a value, or a field path on it: no time holds a field.
    pub(super) fn moment(&mut self, id: usize, moment: Moment) -> Type {
        let of = self.declared(&moment.declared());
        match self.tree.leaf(id) {
            Some(_) => self.fields(id, of),
            None => of,
        }
    }

    /// A call of one of the functions that make ids and random numbers. Its type rests on no argument.
    pub(super) fn make(&mut self, id: usize, maker: Maker) -> Type {
        let nodes = self.args(id);
        let gives = self.declared(&maker.declared());
        let whole = self.given(nodes);
        // Numbers it makes for each texel (LIB-59), ids it does not.
        let is_lifted = !matches!(maker, Maker::NewId | Maker::IdOf | Maker::EventId);
        let args = match is_lifted {
            true => self.seen_as_texels(&whole),
            false => whole.clone(),
        };
        let mut is_known = true;
        if !maker.takes(nodes.len()) {
            self.miscalled(id, nodes);
            is_known = !self.has_a_hole(&args);
        } else if maker == Maker::EventId {
            // Nor does it say what is none.
            self.leave_open_at(id, EVENT_IDS);
            is_known = !self.unknown(&args);
        } else if self.unknown(&args) {
            is_known = false;
        } else {
            for (of, node) in args {
                self.soon(match is_lifted {
                    true => Later::Mixed { of, node, call: id },
                    false => Later::PartOfAnId { of, call: id },
                });
            }
        }
        match is_lifted {
            true => self.of_the_library_per_texel(gives, &whole, id),
            false if is_known => gives,
            false => ANY,
        }
    }

    /// Of a type without `Hash` the functions of random numbers make nothing (RAND-05, IFACE-25). In a GPU body a value on
    /// the GPU counts as its texel, as a part of a pair too, so what has it only there is a finding on the top level alone
    /// (GPU-79).
    pub(super) fn mixes(&mut self, of: Type, node: usize, call: usize) {
        let inside = self.types.in_a_gpu_body(of);
        if !self.types.is_open(inside) && !self.has(Common::Hash, of, call) {
            if self.has(Common::Hash, inside, call) {
                self.sides.push(Side::new(node, MISFIT));
            } else {
                let (line, _) = self.blamed(node, MISFIT);
                self.report(MISFIT, line);
                self.give_up(&[of]);
            }
        }
        self.mixed_again(of, Later::Mixed { of, node, call });
    }

    /// A pair has `Hash` as long as nothing says what a part of it is (DATA-07): this asks again once something says it.
    fn mixed_again(&mut self, of: Type, asks: Later<'a>) {
        let open = self.types.open_but_numbers(of);
        if !open.is_empty() {
            self.soon(Later::Again {
                open,
                asks: Box::new(asks),
            });
        }
    }

    /// Nor is there an `Id` of one (IFACE-27), and that of a value on the GPU only the library knows.
    pub(super) fn part_of_an_id(&mut self, of: Type, call: usize) {
        if let Some(Name::Raster(Dimensions::Zero)) = self.types.name(of) {
            self.leave_open(LIBRARY);
        } else if !self.has(Common::Hash, of, call) {
            self.mismatched((of, call));
        } else {
            self.mixed_again(of, Later::PartOfAnId { of, call });
        }
    }
}
