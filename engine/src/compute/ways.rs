//! Two ways to make the steps of a `fold` that only put something behind what there is so far
//! ([`Scoped::gathering`]): all of them at once, or one after the other. Most often the first takes far less. But where a few
//! of them take much longer than the others, all wait for those; and where one fails, those behind it are made for nothing.
//! Which way takes less shows only when one goes it. So the walk makes the steps in one way as long as that takes no more
//! than so many steps of the tick, goes back then and tries the other one with twice as many, and so on. Together that takes a few times
//! as long as the shorter way, whatever the program computes. The next tick begins with the way that has led to the end.
//!
//! A way that comes to its end so leaves nothing behind, as a function has no state (FN-02), and does not count. Whoever
//! looks into the program sees what the steps give in either way, but those behind one that fails give something only at once.
//!
//! [`Scoped::gathering`]: crate::scope::Scoped::gathering

use std::ops::Range;

use super::cells::Key;
use super::collections::{EXPRESSION, STEPS};
use super::instances::STATELESS;
use super::limits::Counted;
use super::{Todo, Walk};

/// The walk goes back, as a way takes more than it may. No program stops for that reason.
pub(super) const ANOTHER_WAY: &str = "another way";

/// How many steps a way takes at least before the walk tries the other one: so many, and so many more for each step of
/// the `fold`, about as many as that takes by itself where it does little.
const AT_LEAST: u64 = 1 << 16;
const FOR_A_STEP: u64 = 8 * EXPRESSION as u64;

/// After how many times one after the other the walk tries again whether all at once takes less by now.
const TIMES: u8 = 16;

#[derive(Clone, Copy)]
pub(super) struct Way {
    /// Whether all steps are made at once.
    pub(super) at_once: bool,
    /// How many steps of the tick it takes at most.
    most: u64,
    /// How many times in a row it led to the end.
    times: u8,
}

/// A `fold` that goes one of the ways and is not at its end.
pub(super) struct Trial {
    at: Key,
    way: Way,
    /// Its place among all that is begun.
    place: usize,
    before: Counted,
    /// How many steps the tick has made when this way ends.
    end: u64,
    /// The instances that this way makes have numbers from this one on, but for those that belong to something else.
    from: usize,
    others: Vec<Range<usize>>,
    /// While the walk computes something else that a step reads first, such as the value of a name: its place, and how far the
    /// tick was.
    waits: Option<(usize, usize, Counted)>,
}

impl Trial {
    fn holds(&self, instance: usize) -> bool {
        instance >= self.from && !self.others.iter().any(|of| of.contains(&instance))
    }

    fn is_over(&self, steps: u64) -> bool {
        self.waits.is_none() && steps > self.end
    }
}

impl Walk<'_, '_, '_> {
    /// The way that a `fold` at this node with so many steps goes next.
    pub(super) fn next_way(&self, node: usize, steps: usize) -> Way {
        let least = AT_LEAST.saturating_add(FOR_A_STEP.saturating_mul(steps as u64));
        let first = Way {
            at_once: true,
            most: least,
            times: 0,
        };
        if self.one_by_one.contains(&node) {
            return Way {
                at_once: false,
                most: u64::MAX,
                times: 0,
            };
        }
        match self.cells.folds.get(&node) {
            Some(&way) if way.at_once || way.times < TIMES => Way {
                most: way.most.max(least),
                ..way
            },
            _ => first,
        }
    }

    pub(super) fn goes_this_way(&mut self, at: Key, way: Way) {
        let before = self.counted();
        self.trials.push(Trial {
            at,
            way,
            place: self.place,
            end: self.steps.saturating_add(way.most),
            before,
            from: self.next_instance(),
            others: Vec::new(),
            waits: None,
        });
        self.looks_when_a_way_ends();
    }

    fn next_instance(&self) -> usize {
        STATELESS + self.stateless + 1
    }

    fn looks_when_a_way_ends(&mut self) {
        let going = self.trials.iter().filter(|of| of.waits.is_none());
        self.a_way_ends = going.map(|of| of.end).min().unwrap_or(u64::MAX);
    }

    /// The walk comes to this node, which stands at this place among all that is begun.
    pub(super) fn now_at(&mut self, place: usize, at: Key) {
        self.place = place;
        if self.trials.is_empty() {
            return;
        }
        let goes = |of: &Trial| of.place < place || of.place == place && of.at == at;
        let begun = self.trials.partition_point(goes);
        let mut is_new = begun < self.trials.len();
        // Nobody needs the others any more.
        self.trials.truncate(begun);
        let (now, next) = (self.counted(), self.next_instance());
        for of in &mut self.trials {
            if let Some((_, from, since)) = of.waits.take_if(|(there, ..)| place <= *there) {
                of.end = of.end.saturating_add(now.steps_since(&since));
                of.before.goes_on(&since, &now);
                of.others.extend((from < next).then_some(from..next));
                is_new = true;
            }
            if of.waits.is_none() && place > of.place && !of.holds(at.0) {
                of.waits = Some((place, next, now));
                is_new = true;
            }
        }
        if is_new {
            self.looks_when_a_way_ends();
        }
    }

    /// Whether the `fold` at this place goes one of the ways: then its lists hold only so many elements by now
    /// beside what there was before.
    pub(super) fn holds_only(&mut self, at: Key, elements: usize) -> bool {
        let trial = self.trials.iter().rfind(|of| of.at == at);
        let Some(before) = trial.map(|of| of.before.elements) else {
            return false;
        };
        self.elements = before.saturating_add(elements);
        true
    }

    /// This way has led to the end: to a value with so many elements, in all lanes or not.
    pub(super) fn is_at_the_end(&mut self, at: Key, elements: usize, in_all: bool) {
        self.holds_only(at, elements);
        let Some(k) = self.trials.iter().rposition(|of| of.at == at) else {
            return;
        };
        let trial = self.trials.swap_remove(k);
        self.trials.truncate(k);
        self.looks_when_a_way_ends();
        if trial.way.at_once && !in_all {
            // One after the other does not make those behind one that fails.
            self.parts = trial.before.parts;
        }
        let took = self.steps - trial.before.steps;
        if let Some(way) = self.cells.folds.get_mut(&at.1) {
            *way = Way {
                most: took.saturating_mul(2),
                times: trial.way.times.saturating_add(1),
                ..trial.way
            };
        }
    }

    /// Where the tick comes to an end for this reason, the walk goes back to a `fold` that goes one of the ways and tries the
    /// other: to the outermost one whose way takes too much. Where it is for another reason, all steps at once can be the
    /// cause: one that fails is the last of those that follow each other, and one after the other they hold less. Whether
    /// there is such a `fold` among what is to do, which begins at this place.
    pub(super) fn goes_back(
        &mut self,
        why: &'static str,
        todo: &mut Vec<Todo>,
        begin: usize,
    ) -> bool {
        let mut here = self.trials.iter().enumerate();
        let mut here = here.by_ref().filter(|(_, of)| of.place >= begin);
        let back = match why {
            ANOTHER_WAY => here.find(|(_, of)| of.is_over(self.steps)),
            // It has gone both ways about as far as a tick may.
            STEPS => None,
            _ => here.rfind(|(_, of)| of.way.at_once && of.waits.is_none()),
        };
        let Some((k, _)) = back else {
            return false;
        };
        let trial = self.trials.swap_remove(k);
        self.trials.truncate(k);
        self.looks_when_a_way_ends();
        let node = trial.at.1;
        todo.truncate(trial.place - begin + 1);
        todo.last_mut().expect("it is there").waits_in = None;
        // Whoever looks sees only the steps of the way that leads to the end.
        let glances = self.turn.glances.take();
        self.begins_anew(trial.at);
        self.turn.glances = glances;
        self.counts_from(trial.before);
        self.failed = None;
        let mut next = Way {
            at_once: false,
            times: 0,
            ..trial.way
        };
        if why == ANOTHER_WAY {
            next.at_once = !trial.way.at_once;
            next.most = trial.way.most.saturating_mul(2);
        } else {
            self.one_by_one.insert(node);
        }
        self.cells.folds.insert(node, next);
        true
    }
}
