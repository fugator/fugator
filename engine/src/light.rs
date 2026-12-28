//! Where the lamps of a program stand. Each stays at what was given to it last (DEVICE-63, DEVICE-65), also over
//! a swap, by its name, and what a tick gives it holds from the show time of the tick on: a block begins before
//! that. The pictures that a program gives to its outputs only `main` computes, so whoever shows them finds
//! them among its effects.
//!
//! Where something stands behind its `:fallback`, a lamp does not stay for ever ([`Falls`]). That goes on also while the
//! program does not compute, so whoever sends the light lets it go on.

use std::collections::{HashMap, VecDeque};
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use crate::device::{self, Shows};
use crate::dmx::Levels;
use crate::fallback::{self, Of, Shown, Step};
use crate::port::{Entry, Outside, Post};
use crate::read::Tree;
use crate::session::Version;
use crate::{Value, compute};

/// The lamps, each by its name.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lights {
    lamps: HashMap<String, Lamp>,
    /// Those that this version of the program has.
    falls: Vec<Falls>,
}

/// The lamps of an entry, and what they show when nothing new comes (FALLBACK-01).
#[derive(Clone, Debug)]
pub struct Falls {
    /// The name of the device and that of the entry.
    pub device: String,
    pub entry: String,
    /// Where their channels lie.
    channels: Range<usize>,
    /// How often they were given a value, also by the versions before.
    pub given: u64,
    /// The levels of one lamp at each step; none where it stays at what came last. No step where it always does.
    chain: Arc<[Step<Option<OfALamp>>]>,
    /// The levels of one lamp at the last step that is written, also where one before it has no end; none where that is what
    /// came last.
    last: Option<OfALamp>,
}

impl Falls {
    /// Lets them stand as so long after their last value, or after the show began where there was none (FALLBACK-04,
    /// FALLBACK-05): they jump from one step to the next (FALLBACK-07).
    pub fn stand(&self, since: Duration, levels: &mut Levels) {
        let (step, _) = fallback::now(&self.chain, since, |_| true);
        self.shine(
            step.and_then(|step| self.chain[step].shows.as_ref()),
            levels,
        );
    }

    /// Lets them stand as they are to once nobody sends to them any more (FALLBACK-19).
    pub(crate) fn end(&self, levels: &mut Levels) {
        self.shine(self.last.as_ref(), levels);
    }

    fn shine(&self, of_a_lamp: Option<&OfALamp>, levels: &mut Levels) {
        // With `:count` it is what each of them shows (FALLBACK-11).
        let given = of_a_lamp.into_iter().flat_map(|of| of.iter().cycle());
        for (level, given) in levels[self.channels.clone()].iter_mut().zip(given) {
            *level = given.unwrap_or(*level);
        }
    }
}

#[derive(Clone, Debug)]
struct Lamp {
    /// Where its channels stand, from its first one on. There are as many as a universe has, as a version to come may
    /// give it more of them.
    stands: Box<Levels>,
    /// What it was given for later, each with its time.
    coming: VecDeque<(i128, OfALamp)>,
    /// How often it was given something until now.
    given: u64,
}

/// The levels that lamps get, one for each channel; none for one that stays (DEVICE-99).
type OfALamp = Vec<Option<u8>>;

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
            given: 0,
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
            let channels = channels(tree, outside.lamp(device, entry));
            out[channels.clone()].copy_from_slice(&lamp.stands[..channels.len()]);
        }
        out
    }

    /// From now on this version of the program says what a lamp falls back to. The error says why the engine stops.
    pub(crate) fn fall_as(&mut self, version: &mut Version<'_>) -> Result<(), &'static str> {
        self.falls.clear();
        for of in 0..version.scoped.outside.sinks.len() {
            let sink = &version.scoped.outside.sinks[of];
            let Shows::Light { device, entry } = sink.shows else {
                continue;
            };
            // A chain with a hole says nothing yet, so the lamp stays (DEVICE-63).
            let chain = |written| fallback::chain(&version.tree, written, Of::Lamp);
            let chain = sink.fallback.and_then(chain).unwrap_or_default();
            let (mut steps, mut last) = (Vec::<Step<_>>::new(), None);
            let count = chain.len();
            for (k, Step { shows, lasts }) in chain.into_iter().enumerate() {
                // What stands behind one without an end never shines (FALLBACK-03), but for the last one, once nobody sends any
                // more (FALLBACK-19).
                let is_reached = steps.last().is_none_or(|before| before.lasts.is_some());
                let is_last = k + 1 == count;
                if !is_reached && !is_last {
                    continue;
                }
                let shows = match shows {
                    Shown::Value(x) => Some(shone(version, x)?),
                    Shown::Last | Shown::Still(_) | Shown::Black => None,
                };
                if is_last {
                    last.clone_from(&shows);
                }
                if is_reached {
                    steps.push(Step { shows, lasts });
                }
            }
            let outside = &version.scoped.outside;
            let entry = outside.lamp(device, entry);
            self.falls.push(Falls {
                device: outside.sources.devices[device].name.clone(),
                entry: entry.word.clone(),
                channels: channels(&version.tree, entry),
                given: 0,
                chain: steps.into(),
                last,
            });
        }
        Ok(())
    }

    /// The lamps of the program, as they were asked for last.
    pub(crate) fn falls(&self) -> Vec<Falls> {
        let lamps = self.falls.iter().map(|of| {
            let lamp = self.lamps.get(&format!("{}.{}", of.device, of.entry));
            Falls {
                given: lamp.map_or(0, |lamp| lamp.given),
                ..of.clone()
            }
        });
        lamps.collect()
    }
}

/// The levels of a lamp at `(value x)` (FALLBACK-11). That it does not fail the checker has seen (FAIL-43), and that it is
/// finite, unless a hole stands in it (FALLBACK-15): then the channel stays at that (DEVICE-99).
fn shone(version: &mut Version<'_>, x: usize) -> Result<OfALamp, &'static str> {
    let (tree, scoped) = (&version.tree, &version.scoped);
    let mut post = Post::new(tree, scoped, 0)?;
    let value = compute::alone(tree, scoped, &version.checked.typed, x, &mut post);
    let shines = value.map(|value| match value {
        Ok(value) => levels(&value),
        // Then it hangs on a hole, and the lamp is dark (FALLBACK-16).
        Err(_) => vec![Some(0)],
    });
    shines.inspect_err(|reason| {
        version.scoped.stops_at(x, reason);
    })
}

/// Where the channels of the lamps of an entry lie, counted from 0. The checker has seen that they lie in the universe
/// (DEVICE-89).
fn channels(tree: &Tree<'_>, entry: &Entry) -> Range<usize> {
    let (first, count) = device::channels(tree, entry);
    let first = usize::try_from(first - 1).expect("from 1 on");
    first..first + usize::try_from(count).expect("at least one")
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
            self.given += 1;
        }
    }
}

/// The levels that a lamp gets for an element (DEVICE-85 to DEVICE-87); none for a number that is not finite, where
/// the channel stays (DEVICE-99).
fn levels(of: &Value) -> OfALamp {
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
            given: 0,
        };
        lamp.goes_on(2);
        assert_eq!(lamp.stands[..4], [7; 4]);
        lamp.goes_on(3);
        assert_eq!(lamp.stands[..4], [7, 7, 0, 0]);
    }
}
