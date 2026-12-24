//! Where the lamps of a program stand. Each stays at what was given to it last (DEVICE-63, DEVICE-65), also over
//! a swap, by its name. The pictures that a program gives to its outputs only `main` computes, so whoever
//! shows them finds them among its effects.

use std::collections::HashMap;

use crate::Value;
use crate::device::{self, Shows};
use crate::dmx::Levels;
use crate::port::Outside;
use crate::read::Tree;

/// For each lamp, by its name, where its channels stand, from its first one on. There are as many as a universe
/// has, as a version to come may give it more of them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lights {
    lamps: HashMap<String, Box<Levels>>,
}

impl Lights {
    /// The program has given this value to this one of [`Outside::sinks`].
    pub(crate) fn give(&mut self, outside: &Outside, sink: usize, value: &Value) {
        let sink = &outside.sinks[sink];
        if sink.shows == Shows::Picture {
            return;
        }
        let lamps = self.lamps.entry(sink.name.clone());
        let lamps = lamps.or_insert_with(|| Box::new([0; 512]));
        let given = match value {
            Value::List(each) => each.as_slice(),
            one => std::slice::from_ref(one),
        };
        // Where the list is too short, the rest is dark, and of a long one the last do not count (DEVICE-84).
        let given = given.iter().flat_map(levels);
        for (level, given) in lamps
            .iter_mut()
            .zip(given.chain(std::iter::repeat(Some(0))))
        {
            *level = given.unwrap_or(*level);
        }
    }

    /// Where the channels of a device stand: at 0 before something is given to them (DEVICE-88).
    pub(crate) fn levels(&self, tree: &Tree<'_>, outside: &Outside, of: usize) -> Levels {
        let mut out = [0; 512];
        for sink in &outside.sinks {
            let Shows::Light { device, entry } = sink.shows else {
                continue;
            };
            let Some(lamps) = self.lamps.get(&sink.name).filter(|_| device == of) else {
                continue;
            };
            let (first, count) = device::channels(tree, outside.lamp(device, entry));
            // The checker has seen that they lie in the universe (DEVICE-89).
            let first = usize::try_from(first - 1).expect("from 1 on");
            let count = usize::try_from(count).expect("at least one");
            out[first..first + count].copy_from_slice(&lamps[..count]);
        }
        out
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
