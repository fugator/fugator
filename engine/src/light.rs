//! Where the lamps of a program stand. Each stays at what was given to it last (DEVICE-63, DEVICE-65), also over
//! a swap, by its name, and what a tick gives it holds from the show time of the tick on: a block begins before
//! that. The pictures that a program gives to its outputs only `main` computes, so whoever shows them finds
//! them among its effects.

use std::collections::{HashMap, VecDeque};

use crate::Value;
use crate::device::{self, Shows};
use crate::dmx::Levels;
use crate::port::Outside;
use crate::read::Tree;

/// The lamps, each by its name.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lights {
    lamps: HashMap<String, Lamp>,
}

#[derive(Clone, Debug)]
struct Lamp {
    /// Where its channels stand, from its first one on. There are as many as a universe has, as a version to come may
    /// give it more of them.
    stands: Box<Levels>,
    /// What it was given for later, each with its time.
    coming: VecDeque<(i128, Vec<Option<u8>>)>,
}

impl Lights {
    /// A tick with this time that begins at `begins` has given this value to this one of [`Outside::sinks`].
    pub(crate) fn give(
        &mut self,
        (time, begins): (i128, i128),
        outside: &Outside,
        sink: usize,
        value: &Value,
    ) {
        let sink = &outside.sinks[sink];
        if !matches!(sink.shows, Shows::Light { .. }) {
            return;
        }
        let lamp = self.lamps.entry(sink.name.clone());
        let lamp = lamp.or_insert_with(|| Lamp {
            stands: Box::new([0; 512]),
            coming: VecDeque::new(),
        });
        let given = match value {
            Value::List(each) => each.as_slice(),
            one => std::slice::from_ref(one),
        };
        // No one asks any more how it stood before.
        lamp.goes_on(begins);
        lamp.coming
            .push_back((time, given.iter().flat_map(levels).collect()));
    }

    /// Where the channels of a device stand at this time, which is not before the begin of any tick that is
    /// computed: at 0 before something is given to them (DEVICE-88).
    pub(crate) fn levels(
        &mut self,
        now: i128,
        tree: &Tree<'_>,
        outside: &Outside,
        of: usize,
    ) -> Levels {
        let mut out = [0; 512];
        for sink in &outside.sinks {
            let Shows::Light { device, entry } = sink.shows else {
                continue;
            };
            let Some(lamp) = self.lamps.get_mut(&sink.name).filter(|_| device == of) else {
                continue;
            };
            lamp.goes_on(now);
            let (first, count) = device::channels(tree, outside.lamp(device, entry));
            // The checker has seen that they lie in the universe (DEVICE-89).
            let first = usize::try_from(first - 1).expect("from 1 on");
            let count = usize::try_from(count).expect("at least one");
            out[first..first + count].copy_from_slice(&lamp.stands[..count]);
        }
        out
    }
}

impl Lamp {
    /// Lets it stand as at this time.
    fn goes_on(&mut self, now: i128) {
        while let Some((_, given)) = self.coming.pop_front_if(|of| of.0 <= now) {
            // Where the list is too short, the rest is dark, and of a long one the last do not count (DEVICE-84).
            let given = given.into_iter().chain(std::iter::repeat(Some(0)));
            for (level, given) in self.stands.iter_mut().zip(given) {
                *level = given.unwrap_or(*level);
            }
        }
    }
}

/// The levels that a lamp gets for an element (DEVICE-85 to DEVICE-87); none for a number that is not finite, where
/// the channel stays (DEVICE-99).
fn levels(of: &Value) -> Vec<Option<u8>> {
    let parts = match of {
        Value::Int(level) => return vec![Some((*level).clamp(0, 255) as u8)],
        // A colour holds its channels multiplied with its opacity, and that comes last.
        Value::Vector(channels) => &channels[..3],
        one => std::slice::from_ref(one),
    };
    let level = |part: &Value| match part {
        // It lies between 0 and 255.
        Value::Float(x) if x.is_finite() => {
            Some((255.0 * x.clamp(0.0, 1.0)).round_ties_even() as u8)
        }
        _ => None,
    };
    parts.iter().map(level).collect()
}

#[cfg(test)]
mod tests {
    use super::{Lamp, VecDeque, levels};
    use crate::Value;

    /// DEVICE-99.
    #[test]
    fn a_channel_stays_at_a_number_that_is_not_finite() {
        let given = [f32::NAN, f32::INFINITY, 0.0].map(Value::Float);
        let mut lamp = Lamp {
            stands: Box::new([7; 512]),
            coming: VecDeque::from([(3, given.iter().flat_map(levels).collect())]),
        };
        lamp.goes_on(2);
        assert_eq!(lamp.stands[..4], [7; 4]);
        lamp.goes_on(3);
        assert_eq!(lamp.stands[..4], [7, 7, 0, 0]);
    }
}
