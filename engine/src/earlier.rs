//! Which tick of an island reads a message, also over a swap that gives the island another clock (ISLAND-03, ISLAND-33,
//! ISLAND-36, PORT-04): what a tick of the version before has read no tick reads again, and the rest reads the first
//! tick of the new version that it reaches.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::island::{Clock, Moment};

/// The box of the model where an island has read the same events with more than one `:offset`, and reads them with yet
/// another one after a swap.
const OFFSETS: &str = "offsets";
/// The reason to stop at an `:offset` of more samples than the engine counts.
const FAR: &str = "later events than the engine counts";

/// When a message was sent, and when it left.
pub(crate) type Times = (i128, Moment);

/// Which messages: those at this port of an island, a device or `show`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mail<'r> {
    pub(crate) sender: &'r str,
    pub(crate) port: &'r str,
    /// Who reads them has sent them itself.
    pub(crate) is_own: bool,
    /// What is written behind the `:offset` of the reader, nothing where it has none; none at a port of values.
    pub(crate) offset: Option<&'r str>,
}

impl Mail<'_> {
    /// Values that somebody else has sent.
    pub(crate) const VALUES: Mail<'static> = Mail {
        sender: "",
        port: "",
        is_own: false,
        offset: None,
    };
}

/// An island that reads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reader<'r> {
    pub(crate) clock: &'r Clock,
    /// It computes on the sample clock: only there events have an `:offset` (PORT-23).
    pub(crate) samples: bool,
    pub(crate) before: &'r Before,
}

/// What an island was before.
#[derive(Clone, Debug, Default)]
pub(crate) enum Before {
    /// It began with this version.
    #[default]
    Nothing,
    /// It went on over a swap.
    Swap(Arc<Earlier>),
    /// The same, and what left before this time it has read long ago: of each port one message is left of that at most. The
    /// rest its first tick after that swap reads, or a later one.
    Read(i128, u64),
}

/// An island in the version before a swap that it went on over.
#[derive(Debug)]
pub(crate) struct Earlier {
    pub(crate) clock: Clock,
    pub(crate) samples: bool,
    pub(crate) before: Before,
    /// The first tick that it did not compute there.
    pub(crate) next: u64,
    /// Its first tick after the swap, and when the swap was.
    pub(crate) first: u64,
    pub(crate) at: i128,
    /// What stands behind the `:offset` of those that have read events there.
    pub(crate) offsets: Offsets,
    /// The latest `:offset` of that version.
    pub(crate) latest: u64,
}

impl Before {
    /// Whether whoever has the one before it and the same clock reads each message in the same tick as with the other.
    fn is_like(&self, other: &Before) -> bool {
        match (self, other) {
            (Before::Nothing, Before::Nothing) => true,
            (Before::Read(until, first), Before::Read(a, b)) => (until, first) == (a, b),
            (Before::Swap(one), Before::Swap(other)) => {
                let says = |of: &Earlier| (of.samples, of.next, of.first, of.at, of.latest);
                Arc::ptr_eq(one, other)
                    || says(one) == says(other)
                        && one.clock == other.clock
                        && one.before.is_like(&other.before)
            }
            _ => false,
        }
    }
}

/// By sender and port what stands behind the `:offset` of those that have read events there.
pub(crate) type Offsets = HashMap<(String, String), HashSet<String>>;

/// How many samples stand behind an `:offset`.
pub(crate) fn samples(text: &str) -> Result<u64, &'static str> {
    // -0 is 0.
    text.trim_start_matches('-').parse().map_err(|_| FAR)
}

impl Reader<'_> {
    /// The clock by which it reads these messages, and how many samples later they come.
    pub(crate) fn counts(&self, mail: &Mail<'_>) -> Result<(Clock, u64), &'static str> {
        // What an island sent itself it reads as with blocks of one sample (ISLAND-36).
        let clock = match mail.is_own {
            true => Clock {
                block: 1,
                ..self.clock.clone()
            },
            false => self.clock.clone(),
        };
        // On the sample clock events come a block later, or as many samples as `:offset` says (ISLAND-33).
        let offset = match mail.offset {
            Some("") if self.samples => clock.block(),
            Some(text) if self.samples => samples(text)?,
            _ => 0,
        };
        Ok((clock, offset))
    }

    /// The tick that reads a message with these times; one of the version before counts back from the first tick of
    /// this one.
    pub(crate) fn arrival(&self, mail: &Mail<'_>, times: Times) -> Result<i128, &'static str> {
        let (clock, offset) = self.counts(mail)?;
        let there = |of: &Earlier| of.reader().arrival(&of.mail(mail)?, times);
        self.over_a_swap(clock.arrival(times.0, times.1, offset), times, &there)
    }

    /// The latest tick at which any port may bring one with these times, where no `:offset` is later than this.
    fn at_the_latest(&self, times: Times, latest: u64) -> i128 {
        let offset = match self.samples {
            true => latest.max(self.clock.block()),
            false => 0,
        };
        let there = |of: &Earlier| Ok(of.reader().at_the_latest(times, of.latest));
        let at = self.clock.arrival(times.0, times.1, offset);
        let at = self.over_a_swap(at, times, &there);
        at.expect("no offset is asked for")
    }

    /// The tick that reads it, where by the clock of this version it is `at`, and in the version before `there`. A tick that
    /// is left out reads nothing (LAG-05), and no tick of the version before reads what one of this version sends.
    fn over_a_swap(
        &self,
        at: u64,
        (_, leaves): Times,
        there: &dyn Fn(&Earlier) -> Result<i128, &'static str>,
    ) -> Result<i128, &'static str> {
        let first = match self.before {
            Before::Swap(of) => {
                if leaves.due < of.at {
                    let back = i128::from(of.next) - there(of)?;
                    if back > 0 {
                        return Ok(i128::from(of.first) - back);
                    }
                }
                of.first
            }
            Before::Read(until, _) if leaves.due < *until => return Ok(i128::MIN / 2),
            Before::Read(_, first) => *first,
            Before::Nothing => 0,
        };
        Ok(self.clock.next_run(at.max(first)).into())
    }

    /// Whether a message with these times left before the last swap that the island went on over.
    pub(crate) fn was_before(&self, (_, leaves): Times) -> bool {
        match self.before {
            Before::Nothing => false,
            Before::Swap(of) => leaves.due < of.at,
            Before::Read(until, _) => leaves.due < *until,
        }
    }
}

impl Earlier {
    fn reader(&self) -> Reader<'_> {
        Reader {
            clock: &self.clock,
            samples: self.samples,
            before: &self.before,
        }
    }

    /// The same messages as they were read there: with the same `:offset`, or with the only one there was.
    fn mail<'r>(&'r self, mail: &Mail<'r>) -> Result<Mail<'r>, &'static str> {
        let Some(offset) = mail.offset.filter(|_| self.samples) else {
            return Ok(*mail);
        };
        let key = (mail.sender.to_string(), mail.port.to_string());
        let offset = match self.offsets.get(&key) {
            Some(there) if !there.contains(offset) => {
                let mut there = there.iter();
                match (there.next(), there.next()) {
                    (Some(only), None) => only,
                    _ => return Err(OFFSETS),
                }
            }
            _ => offset,
        };
        Ok(Mail {
            offset: Some(offset),
            ..*mail
        })
    }
}

/// An island as far as it says which messages it may still read.
#[derive(Clone, Debug)]
pub(crate) struct Reads {
    pub(crate) clock: Clock,
    pub(crate) samples: bool,
    pub(crate) before: Before,
    /// How many of its ticks have begun.
    pub(crate) begun: u64,
}

impl Reads {
    /// Whether a message with these times reaches a tick that has begun, under every `:offset` up to this one.
    pub(crate) fn has_behind(&self, times: Times, latest: u64) -> bool {
        let reader = Reader {
            clock: &self.clock,
            samples: self.samples,
            before: &self.before,
        };
        reader.at_the_latest(times, latest) < self.begun.into()
    }

    /// Of those that have the same messages behind them only one.
    pub(crate) fn each_once(islands: &[Reads]) -> Vec<&Reads> {
        let mut each: Vec<&Reads> = Vec::new();
        for of in islands {
            let is_like = |one: &&Reads| {
                (one.begun, one.samples) == (of.begun, of.samples)
                    && one.clock == of.clock
                    && one.before.is_like(&of.before)
            };
            if !each.iter().any(is_like) {
                each.push(of);
            }
        }
        each
    }
}

/// Of many islands only those are asked that say something else: one that reads any message in another tick than the others
/// is among them, also where only what it was before a swap tells it from them (ISLAND-33, PORT-04).
#[test]
fn of_islands_that_read_alike_one_is_enough() {
    let clocks = [Clock::DISPLAY, Clock::raster(60), Clock::raster(7)];
    let swap = |[clock, before]: [usize; 2], samples, next, first, latest| {
        Before::Swap(Arc::new(Earlier {
            clock: clocks[clock].clone(),
            samples,
            before: [Before::Nothing, Before::Read(Clock::DISPLAY.begins(2), 1)][before].clone(),
            next,
            first,
            at: Clock::DISPLAY.begins(first + 1),
            offsets: Offsets::default(),
            latest,
        }))
    };
    // Each island twice, so that no two have the same `Arc`.
    let all = || {
        let mut before = vec![Before::Nothing, Before::Read(Clock::DISPLAY.begins(5), 2)];
        before.push(Before::Read(Clock::DISPLAY.begins(5), 4));
        before.push(Before::Read(Clock::DISPLAY.begins(6), 2));
        before.extend([0, 1, 2].map(|k| swap([k, 0], false, 4, 3, 0)));
        before.push(swap([0, 1], false, 4, 3, 0));
        before.push(swap([0, 0], true, 4, 3, 0));
        before.push(swap([0, 0], true, 4, 3, 2));
        before.push(swap([0, 0], false, 5, 3, 0));
        before.push(swap([0, 0], false, 4, 2, 0));
        let each = before.into_iter().enumerate();
        let each = each.flat_map(|(k, before)| (0..12).map(move |more| (k, before.clone(), more)));
        each.map(|(k, before, more)| Reads {
            clock: clocks[(k + more) % 3].clone(),
            samples: more % 2 == 1,
            before,
            begun: [3, 9][more / 6],
        })
        .collect::<Vec<_>>()
    };
    let (islands, again) = (all(), all());
    let times = |k: u64| {
        let [sent, leaves] = [k / 12, k % 12].map(|k| Clock::DISPLAY.begins(k));
        (sent, Moment::at(leaves))
    };
    let says = |of: &Reads| -> Vec<bool> {
        let each = (0..144).flat_map(|k| [0, 3].map(|latest| of.has_behind(times(k), latest)));
        each.collect()
    };
    for (k, one) in islands.iter().enumerate() {
        for (n, other) in again.iter().enumerate() {
            let both = [one.clone(), other.clone()];
            let are_alike = Reads::each_once(&both).len() == 1;
            assert!(!are_alike || says(one) == says(other), "{one:?}, {other:?}");
            assert!(are_alike || k != n, "{one:?}");
        }
    }
    let many: Vec<_> = islands.iter().chain(&again).cloned().collect();
    assert_eq!(
        Reads::each_once(&many).len(),
        Reads::each_once(&islands).len()
    );
}
