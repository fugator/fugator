//! What a tick may make and hold before the engine stops. Where the CPU draws because a device is not ready yet
//! ([`Refusal::NotYet`]), what it makes for that does not count: no program stops there that goes on once the device is ready.
//! It has an end all the same, as all that the CPU draws so in a tick takes it no long time ([`Drawing::is_light`]).
//!
//! [`Refusal::NotYet`]: crate::kernel::Refusal::NotYet
//! [`Drawing::is_light`]: crate::drawing::Drawing::is_light

use super::collections::{MOST_ELEMENTS, MOST_STEPS};
use super::instances::{MOST_INSTANCES, MOST_PLACES};
use super::{MOST_IN_A_TICK, Walk};

#[derive(Clone, Copy)]
pub(super) struct Limits {
    /// How many steps it makes, and how many parts of values it makes and compares.
    pub(super) steps: u64,
    pub(super) parts: usize,
    /// How many elements its lists hold at once, how many instances there are and how many places their expressions have.
    pub(super) elements: usize,
    pub(super) instances: usize,
    pub(super) places: usize,
}

impl Limits {
    pub(super) const OF_A_TICK: Limits = Limits {
        steps: MOST_STEPS,
        parts: MOST_IN_A_TICK,
        elements: MOST_ELEMENTS,
        instances: MOST_INSTANCES,
        places: MOST_PLACES,
    };
    const NONE: Limits = Limits {
        steps: u64::MAX,
        parts: usize::MAX,
        elements: usize::MAX,
        instances: usize::MAX,
        places: usize::MAX,
    };
}

/// What counted before something that does not count.
#[derive(Clone)]
pub(super) struct Aside {
    limits: Limits,
    steps: u64,
    parts: usize,
    elements: usize,
}

/// What counted before something that is computed only for a look.
#[derive(Clone)]
pub(super) struct ForALook {
    before: Aside,
    instances: usize,
    places: usize,
    texels: usize,
}

/// How far a tick was before something that the walk can also make in another way.
#[derive(Clone, Copy)]
pub(super) struct Counted {
    limits: Limits,
    pub(super) steps: u64,
    pub(super) parts: usize,
    pub(super) elements: usize,
}

impl Counted {
    /// How many steps came since then.
    pub(super) fn steps_since(&self, since: &Counted) -> u64 {
        self.steps.saturating_sub(since.steps)
    }

    /// What came between these two was there before, too.
    pub(super) fn goes_on(&mut self, from: &Counted, to: &Counted) {
        self.steps += to.steps_since(from);
        self.parts += to.parts.saturating_sub(from.parts);
        self.elements += to.elements.saturating_sub(from.elements);
    }
}

impl Walk<'_, '_, '_> {
    pub(super) fn counted(&self) -> Counted {
        Counted {
            limits: self.most,
            steps: self.steps,
            parts: self.parts,
            elements: self.elements,
        }
    }

    /// Nothing that came since then counts.
    pub(super) fn counts_from(&mut self, before: Counted) {
        (self.steps, self.parts, self.elements) = (before.steps, before.parts, before.elements);
        self.most = before.limits;
    }

    /// So many elements are gone.
    pub(super) fn fewer_elements(&mut self, elements: usize) {
        // What a `fold` computes besides its steps may have been counted as one of them.
        self.elements = self.elements.saturating_sub(elements);
    }

    /// From now on nothing counts, until [`Walk::counts_again`].
    pub(super) fn counts_not(&mut self) -> Aside {
        Aside {
            limits: std::mem::replace(&mut self.most, Limits::NONE),
            steps: self.steps,
            parts: self.parts,
            elements: self.elements,
        }
    }

    /// As much is left as before. The instances that came since then are gone.
    pub(super) fn counts_again(&mut self, before: Aside) {
        let Aside {
            limits,
            steps,
            parts,
            elements,
        } = before;
        self.most = Limits {
            steps: limits.steps.saturating_add(self.steps - steps),
            parts: limits.parts.saturating_add(self.parts - parts),
            ..limits
        };
        self.elements = elements;
    }

    /// What is computed from now on is there only for whoever looks into the program, and counts not, until
    /// [`Walk::ends_for_a_look`].
    pub(super) fn begins_for_a_look(&mut self) -> ForALook {
        ForALook {
            before: self.counts_not(),
            instances: self.frames.len(),
            places: self.places,
            // What has no limit of its own here begins anew: it was computed in one tick before.
            texels: self.texels.replace(0),
        }
    }

    /// As much is left as before. What came since then may still be there, so the limits lie higher by that.
    pub(super) fn ends_for_a_look(&mut self, of: ForALook) {
        let since = |now: usize, before: usize| now.saturating_sub(before);
        let Limits {
            steps,
            parts,
            elements,
            instances,
            places,
        } = of.before.limits;
        self.most = Limits {
            steps: steps.saturating_add(self.steps - of.before.steps),
            parts: parts.saturating_add(self.parts - of.before.parts),
            elements: elements.saturating_add(since(self.elements, of.before.elements)),
            instances: instances.saturating_add(since(self.frames.len(), of.instances)),
            places: places.saturating_add(since(self.places, of.places)),
        };
        self.texels.set(of.texels);
    }
}
