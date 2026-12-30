//! Islands (`60-islands`): what is written of one, and when its ticks begin. How they run beside
//! each other, `session/` says.

use std::ops::Add;

use crate::leaf::{self, Kind};
use crate::port::Entry;
use crate::read::Tree;

/// The units of show time in a second (ISLAND-01).
pub(crate) const SECOND: i128 = 254_016_000_000;

/// 100 ms, the longest `tick-dt` outside `:exact` where the head names no other (ISLAND-28).
pub(crate) const MAX_DT: i128 = SECOND / 10;

/// Where the ticks of an island lie in show time, and when they begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Clock {
    /// Ticks in a second; on the block clock samples in a second (ISLAND-21).
    pub(crate) rate: i128,
    /// On the block clock the samples of a tick, else 1.
    pub(crate) step: i128,
    /// On the sample clock the ticks of a block, which begin together (ISLAND-22), else 1.
    pub(crate) block: u64,
}

impl Clock {
    /// The clock of a screen, and without one 60 ticks in a second (ISLAND-23).
    pub(crate) const DISPLAY: Clock = Clock::raster(60);
    /// The clock of the island `show` (PORT-27).
    pub(crate) const SHOW: Clock = Clock::raster(120);

    pub(crate) const fn raster(rate: i128) -> Clock {
        Clock {
            rate,
            step: 1,
            block: 1,
        }
    }

    /// How many samples a block has.
    pub(crate) fn block(&self) -> u64 {
        self.block
    }

    /// The show time of tick `k` (ISLAND-01, ISLAND-21).
    pub(crate) fn time(&self, k: u64) -> i128 {
        i128::from(k) * self.step * SECOND / self.rate
    }

    /// When tick `k` begins: with the first tick of its block.
    pub(crate) fn begins(&self, k: u64) -> i128 {
        self.time(k - k % self.block)
    }

    /// How long the time from tick `k` to the next one is.
    pub(crate) fn lasts(&self, k: u64) -> i128 {
        self.time(k + 1) - self.time(k)
    }

    /// How many ticks of `show` begin from one block of ticks to the next, at least one.
    pub(crate) fn ticks_of_show(&self) -> u64 {
        Clock::SHOW.begun(self.time(self.block) - 1).max(1)
    }

    /// The first tick whose time lies after `t`, for a `t` that is not before the show.
    fn after(&self, t: i128) -> u64 {
        let k = ((t + 1) * self.rate - 1) / (self.step * SECOND) + 1;
        u64::try_from(k).unwrap_or(u64::MAX)
    }

    /// How many ticks have begun at time `t`: all of each block that has.
    fn begun(&self, t: i128) -> u64 {
        self.after(t).div_ceil(self.block) * self.block
    }

    /// The first tick that begins at time `t` or later.
    pub(crate) fn first_from(&self, t: i128) -> u64 {
        match t {
            0 => 0,
            _ => self.begun(t - 1),
        }
    }

    /// The tick that reads a message with this send time that leaves at `leaves`: the first after
    /// its send time that has not begun by then (ISLAND-03, ISLAND-05, ISLAND-32), and for events
    /// on the sample clock so many samples later (ISLAND-33).
    pub(crate) fn arrival(&self, sent: i128, leaves: i128, offset: u64) -> u64 {
        let sent = sent + i128::from(offset) * SECOND / self.rate;
        self.after(sent).max(self.begun(leaves))
    }

    /// The time that ends with tick `k`: since the tick that the island computed last, which lay at this time, in the first
    /// one a period (ISLAND-27, ISLAND-29).
    pub(crate) fn lapse(&self, k: u64, last: Option<i128>, limit: Limit) -> Lapse {
        let period = match k.checked_sub(1) {
            Some(before) => self.time(k) - self.time(before),
            None => self.step * SECOND / self.rate,
        };
        let whole = last.map_or(period, |last| self.time(k) - last);
        let beat = period.min(whole);
        let dt = whole.min(limit.longest);
        Lapse {
            dt: if limit.exact { dt.max(beat) } else { dt },
            whole,
            beat,
        }
    }
}

/// How long the `tick-dt` of an island can be (ISLAND-28): at most this, and in `:exact` at least a period (LAG-09).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limit {
    pub(crate) longest: i128,
    pub(crate) exact: bool,
}

impl Limit {
    /// That of `main`, and of an island whose head names no other.
    pub(crate) const USUAL: Limit = Limit {
        longest: MAX_DT,
        exact: false,
    };
}

/// The time from one tick that an island computes to the next, in units of show time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Lapse {
    /// `tick-dt`, as a program reads it.
    pub(crate) dt: i128,
    /// All of it, also what goes beyond the longest `tick-dt`: so much counts the language itself (LAG-14).
    pub(crate) whole: i128,
    /// The part of that which is no gap (LAG-15).
    pub(crate) beat: i128,
}

impl Lapse {
    /// How much of it is a gap, in which ticks were left out.
    pub(crate) fn gap(&self) -> i128 {
        self.whole - self.beat
    }

    /// That of so many such ticks.
    pub(crate) fn times(self, many: u64) -> Lapse {
        let many = i128::from(many);
        Lapse {
            dt: many * self.dt,
            whole: many * self.whole,
            beat: many * self.beat,
        }
    }

    /// The same for what begins to compute only in this tick: that has seen no gap (LAG-15).
    pub(crate) fn of_what_begins(self) -> Lapse {
        Lapse {
            whole: self.beat,
            ..self
        }
    }
}

impl Add for Lapse {
    type Output = Lapse;

    fn add(self, more: Lapse) -> Lapse {
        Lapse {
            dt: self.dt + more.dt,
            whole: self.whole + more.whole,
            beat: self.beat + more.beat,
        }
    }
}

/// An island as it is written on the top level.
#[derive(Clone, Debug)]
pub(crate) struct Island {
    /// Its `defisland`.
    pub(crate) node: usize,
    pub(crate) name: String,
    pub(crate) clock: Clock,
    /// It computes on the clock of the display (ISLAND-23).
    pub(crate) display: bool,
    /// It computes on the sample clock (ISLAND-22).
    pub(crate) samples: bool,
    /// It computes a block of samples at once (ISLAND-10).
    pub(crate) blocks: bool,
    /// `:replicate :exact` (ISLAND-13).
    pub(crate) exact: bool,
    /// The longest `tick-dt` outside `:exact`: 100 ms, or what stands behind `:max-dt` (ISLAND-40).
    pub(crate) longest: i128,
    /// The boxes of the model at the words of its head.
    pub(crate) boxes: Vec<&'static str>,
    /// What stands behind its `:resume`.
    pub(crate) resume: Option<usize>,
    /// What stands behind its `:nan-guard`.
    pub(crate) guard: Option<usize>,
    /// What stands behind its `:max-catchup`, and behind its `:on-overrun`.
    pub(crate) catchup: Option<usize>,
    pub(crate) overrun: Option<usize>,
    /// What stands behind its `:size`.
    pub(crate) size: Option<usize>,
    pub(crate) inputs: Vec<Entry>,
    pub(crate) outputs: Vec<Entry>,
    pub(crate) body: Vec<usize>,
}

impl Island {
    /// The `:init` of each entry in its head.
    pub(crate) fn inits(&self) -> impl Iterator<Item = usize> + '_ {
        let entries = self.inputs.iter().chain(&self.outputs);
        entries.filter_map(|entry| entry.init)
    }

    /// How long its `tick-dt` can be (ISLAND-28).
    pub(crate) fn limit(&self) -> Limit {
        Limit {
            longest: self.longest,
            exact: self.exact,
        }
    }

    /// Whether its cells take each number as it is, also one that is not finite: with `:nan-guard false` (ISLAND-43).
    pub(crate) fn takes_everything(&self, tree: &Tree<'_>) -> bool {
        self.guard
            .is_some_and(|node| tree.leaf(node) == Some("false"))
    }

    /// Whether its head says as it must how far it catches up (LAG-04): how many seconds, from 0 on, or whether it does so
    /// at all; neither on the clock of the display, and no seconds where it does not. Beside a hole that is open.
    pub(crate) fn says_how_it_catches_up(&self, tree: &Tree<'_>) -> bool {
        let said = [self.catchup, self.overrun].map(|node| node.map(|node| tree.text(node)));
        let is_a_number = |text: &String| {
            let number = (leaf::kind(text) == Kind::Number).then(|| text.parse::<f32>());
            number.is_some_and(|number| number.is_ok_and(|number| number >= 0.0))
        };
        match &said {
            [None, None] => true,
            said if said.iter().flatten().any(|text| text == "_") => true,
            _ if self.display => false,
            [seconds, None] => seconds.iter().all(is_a_number),
            [seconds, Some(how)] => match how.as_str() {
                ":catch-up" => seconds.iter().all(is_a_number),
                ":skip" => seconds.is_none(),
                _ => false,
            },
        }
    }

    /// Whether it goes on after a restart as if it had not stopped: with `:resume true`, or where it
    /// is exact (STORE-22, STORE-24).
    pub(crate) fn resumes(&self, tree: &Tree<'_>) -> bool {
        self.exact
            || self
                .resume
                .is_some_and(|node| tree.leaf(node) == Some("true"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_island_begins_again_after_so_many_ticks_of_show() {
        let of = |rate, step, block| Clock { rate, step, block }.ticks_of_show();
        // A slow one, `main`, `show` itself, a faster one, and blocks of samples.
        let all = [
            of(1, 1, 1),
            of(60, 1, 1),
            of(120, 1, 1),
            of(240, 1, 1),
            of(48_000, 1, 800),
            of(48_000, 1, 256),
        ];
        assert_eq!(all, [120, 2, 1, 1, 2, 1]);
    }
}
