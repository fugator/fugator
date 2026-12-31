//! Islands (`60-islands`): what is written of one, and when its ticks begin. How they run beside
//! each other, `session/` says.

use std::ops::Add;
use std::sync::Arc;

use crate::bytes::in_bytes;
use crate::leaf::{self, Kind};
use crate::port::Entry;
use crate::read::Tree;

/// The units of show time in a second (ISLAND-01).
pub(crate) const SECOND: i128 = 254_016_000_000;

/// So long ago a tick may have been due and is still computed, where the head of its island says nothing else (LAG-03).
pub(crate) const CATCHUP: i128 = SECOND / 10;

/// The reason to stop at a clock with more ticks in a second than show time has units.
pub(crate) const FAST: &str = "faster clocks than the engine counts";

/// 100 ms, the longest `tick-dt` outside `:exact` where the head names no other (ISLAND-28).
pub(crate) const MAX_DT: i128 = SECOND / 10;

/// When a tick begins, and with it leaves what it sends: the time, and where several ticks waited for it, when this one was
/// due (LAG-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Moment {
    pub(crate) begins: i128,
    pub(crate) due: i128,
}

impl Moment {
    /// That of a tick that did not wait.
    pub(crate) const fn at(time: i128) -> Moment {
        Moment {
            begins: time,
            due: time,
        }
    }
}

/// Where the ticks of an island lie in show time, and when they begin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Clock {
    /// Ticks in a second; on the block clock samples in a second (ISLAND-21).
    pub(crate) rate: i128,
    /// On the block clock the samples of a tick, on the clock of the display what the rate is divided by (LAG-23), else 1.
    pub(crate) step: i128,
    /// On the sample clock the ticks of a block, which begin together (ISLAND-22), else 1.
    pub(crate) block: u64,
    /// It is the clock of the display, whose ticks send when they begin (ISLAND-24).
    pub(crate) screen: bool,
    /// Where something of the computer changes it; most clocks have none.
    pub(crate) pace: Option<Arc<Pace>>,
}

/// What the computer does to a clock (`68-lag`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pace {
    /// How the clock of the display has changed, in the order of its ticks (LAG-26).
    turns: Vec<Change>,
    /// From when to when the island computes nothing (LAG-27), in their order; between two of them is some time.
    stands: Vec<(i128, i128)>,
    /// So long ago a tick may have been due and is still computed (LAG-02).
    catchup: i128,
    /// When the version ends, and when the first tick of the island behind that is due, if one is (LAG-12). Without it nobody
    /// knows yet of an end.
    ends: Option<(i128, Option<i128>)>,
}

/// After this tick the ticks of the display follow each other at another rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Change {
    tick: u64,
    /// The time of that tick.
    time: i128,
    rate: i128,
    step: i128,
    /// Since when that is known: no tick after it begins earlier.
    known: i128,
}
in_bytes!(Change {
    tick,
    time,
    rate,
    step,
    known
});

impl Change {
    /// The show time of this tick, which comes after the change.
    fn time_of(&self, k: u64) -> i128 {
        self.time + i128::from(k - self.tick) * self.step * SECOND / self.rate
    }

    /// The first tick whose time lies after `t`, for a `t` that is not before the change.
    fn after(&self, t: i128) -> u64 {
        let k = ((t - self.time + 1) * self.rate - 1) / (self.step * SECOND) + 1;
        self.tick
            .saturating_add(u64::try_from(k).unwrap_or(u64::MAX))
    }
}

/// Where the ticks of a display lie: its first rate, and how it has changed.
#[derive(Clone, Debug)]
pub(crate) struct Display {
    rate: i128,
    step: i128,
    turns: Vec<Change>,
}
in_bytes!(Display { rate, step, turns });

impl Clock {
    /// The clock of a screen, and without one 60 ticks in a second (ISLAND-23, LAG-25).
    pub(crate) const DISPLAY: Clock = Clock {
        rate: 60,
        step: 1,
        block: 1,
        screen: true,
        pace: None,
    };
    /// The clock of the island `show` (PORT-27).
    pub(crate) const SHOW: Clock = Clock::raster(120);

    pub(crate) const fn raster(rate: i128) -> Clock {
        Clock {
            rate,
            step: 1,
            block: 1,
            screen: false,
            pace: None,
        }
    }

    /// How many samples a block has.
    pub(crate) fn block(&self) -> u64 {
        self.block
    }

    /// The last change of which this holds, where it holds of all before that as well, and without one the beginning.
    fn last_change(&self, holds: impl Fn(&Change) -> bool) -> Change {
        let turns = self.turns();
        match turns.partition_point(holds).checked_sub(1) {
            Some(last) => turns[last],
            None => Change {
                tick: 0,
                time: 0,
                rate: self.rate,
                step: self.step,
                known: 0,
            },
        }
    }

    /// The last change before tick `k`.
    fn change_before(&self, k: u64) -> Change {
        self.last_change(|of| of.tick < k)
    }

    /// The show time of tick `k` (ISLAND-01, ISLAND-21).
    pub(crate) fn time(&self, k: u64) -> i128 {
        self.change_before(k).time_of(k)
    }

    /// When tick `k` is due: with the first tick of its block (LAG-01).
    pub(crate) fn due(&self, k: u64) -> i128 {
        self.time(k - k % self.block)
    }

    /// Whether the ticks around tick `k` have all one length, to the unit.
    pub(crate) fn is_even(&self, k: u64) -> bool {
        let of = self.change_before(k);
        of.step * SECOND % of.rate == 0
    }

    /// How long the time from tick `k` to the next one is.
    pub(crate) fn lasts(&self, k: u64) -> i128 {
        self.time(k + 1) - self.time(k)
    }

    /// When tick `k` is due and the island knows it: of one behind a change of the display not before that (LAG-26).
    fn known(&self, k: u64) -> i128 {
        self.change_before(k).known.max(self.due(k))
    }

    /// When tick `k` begins: when it is due, or when the island computes again.
    pub(crate) fn begins(&self, k: u64) -> i128 {
        self.moment(k).begins
    }

    /// When tick `k` begins and when it is due.
    pub(crate) fn moment(&self, k: u64) -> Moment {
        let due = self.due(k);
        let Some(pace) = &self.pace else {
            return Moment::at(due);
        };
        let known = self.known(k);
        let begins = pace.standstill_at(known).map_or(known, |of| of.1);
        Moment { begins, due }
    }

    /// The send time of what tick `k` sends (ISLAND-02): on the display it is known only once the tick begins (ISLAND-24).
    pub(crate) fn sends(&self, k: u64) -> i128 {
        match self.screen {
            true => self.begins(k),
            false => self.time(k),
        }
    }

    /// The first tick from `k` on that the island computes: it leaves out one that was due longer ago than it catches up,
    /// but for the last one that is due (LAG-02, LAG-08).
    pub(crate) fn next_run(&self, k: u64) -> u64 {
        match &self.pace {
            Some(pace) => self.next_behind(pace, k),
            None => k,
        }
    }

    fn next_behind(&self, pace: &Pace, mut k: u64) -> u64 {
        loop {
            let to = self.catches_up(k, self.moment(k).begins, pace.catchup);
            if to == k {
                return k;
            }
            k = to;
        }
    }

    /// The first tick from `k` on that is not left out where the island computes again at this time.
    pub(crate) fn catches_up(&self, k: u64, now: i128, catchup: i128) -> u64 {
        if now - self.due(k) <= catchup {
            return k;
        }
        // Nobody knows yet of a change that comes later.
        let last = self.last_change(|of| of.known <= now).after(now) - 1;
        let last = last - last % self.block;
        let young = self.first_from(now - catchup);
        let ends = self.pace.as_ref().and_then(|pace| pace.ends);
        let to = match ends.map(|(end, first)| (self.first_known(end), first)) {
            // Behind the last tick of this version lies the first one of the next.
            Some((next, first)) if k < next && next <= last + self.block => {
                let is_followed = first.is_some_and(|first| first <= now);
                let last = next - self.block;
                if young > last && is_followed {
                    next
                } else {
                    last.min(young)
                }
            }
            _ => last.min(young),
        };
        to.max(k)
    }

    /// The first of the ticks right before tick `k` that the island leaves out; `k` itself where there is none. Only for a
    /// clock that is not that of the display.
    pub(crate) fn left_out(&self, k: u64) -> u64 {
        let Some(pace) = &self.pace else {
            return k;
        };
        match k.checked_sub(1) {
            Some(before) if self.next_run(before) != before => {
                let stands = pace.standstill_at(self.due(before));
                stands.map_or(k, |of| self.first_from(of.0))
            }
            _ => k,
        }
    }

    /// How many ticks of `show` begin from one block of ticks to the next, at least one.
    pub(crate) fn ticks_of_show(&self) -> u64 {
        Clock::SHOW
            .begun(Moment::at(self.time(self.block) - 1))
            .max(1)
    }

    /// The first tick whose time lies after `t`, for a `t` that is not before the show.
    fn after(&self, t: i128) -> u64 {
        self.last_change(|of| of.time <= t).after(t)
    }

    /// How many ticks have begun at this moment: all of each block that has, of those that begin at that time for they
    /// waited only the ones due until then.
    fn begun(&self, until: Moment) -> u64 {
        let blocks = self.after(until.begins).div_ceil(self.block);
        if self.pace.is_none() && until.due == until.begins {
            return blocks * self.block;
        }
        let has_begun = |blocks: u64| blocks == 0 || self.moment(blocks * self.block - 1) <= until;
        if has_begun(blocks) {
            return blocks * self.block;
        }
        // One block has begun after the other.
        let (mut some, mut all) = (0, blocks);
        while some + 1 < all {
            let middle = some + (all - some) / 2;
            match has_begun(middle) {
                true => some = middle,
                false => all = middle,
            }
        }
        some * self.block
    }

    /// The first tick that is due at time `t` or later.
    pub(crate) fn first_from(&self, t: i128) -> u64 {
        match t {
            0 => 0,
            _ => self.after(t - 1).div_ceil(self.block) * self.block,
        }
    }

    /// The first tick of which the island knows at time `t` or later that it is due.
    fn first_known(&self, t: i128) -> u64 {
        let mut first = self.first_from(t);
        while first > 0 && self.known(first - 1) >= t {
            first -= self.block;
        }
        first
    }

    /// The tick that reads a message with this send time that leaves at `leaves`: the first after
    /// its send time that has not begun by then (ISLAND-03, ISLAND-05, ISLAND-32), and for events
    /// on the sample clock so many samples later (ISLAND-33).
    pub(crate) fn arrival(&self, sent: i128, leaves: Moment, offset: u64) -> u64 {
        let sent = match offset {
            0 => sent,
            _ => sent + i128::from(offset) * SECOND / self.rate,
        };
        let after = self.after(sent);
        // Of one that leaves at its send time no tick that lies later has begun.
        let is_on_time = leaves == Moment::at(sent) && self.pace.is_none() && self.block == 1;
        match is_on_time {
            true => after,
            false => after.max(self.begun(leaves)),
        }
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

    /// The clock without what is known of it only from this time on.
    pub(crate) fn known_before(&self, now: i128) -> Clock {
        let mut turns = self.turns().to_vec();
        turns.retain(|turn| turn.known < now);
        self.with_turns(turns)
    }

    /// The clock of the display with each of these rates from a time on, in their order: the next tick lies a new period
    /// after the last one that lies at the second time or before (LAG-26).
    pub(crate) fn turned(self, rates: impl Iterator<Item = ((i128, i128), i128, i128)>) -> Clock {
        let mut now = self.last_change(|_| true);
        let (mut begins, mut turns) = ((self.rate, self.step), self.turns().to_vec());
        for ((rate, step), at, last) in rates {
            if (now.rate, now.step) == (rate, step) {
                continue;
            }
            let tick = if at == 0 { 0 } else { now.after(last) - 1 };
            now = Change {
                tick,
                time: now.time_of(tick),
                rate,
                step,
                known: at,
            };
            match at {
                0 => begins = (rate, step),
                _ => turns.push(now),
            }
        }
        let (rate, step) = begins;
        Clock { rate, step, ..self }.with_turns(turns)
    }

    /// Where the ticks of this clock of a display lie, whatever it has stood through.
    pub(crate) fn display(&self) -> Display {
        Display {
            rate: self.rate,
            step: self.step,
            turns: self.turns().to_vec(),
        }
    }

    /// The clock of this display on a computer that never stands still.
    pub(crate) fn of(Display { rate, step, turns }: Display) -> Clock {
        let clock = Clock {
            rate,
            step,
            ..Clock::DISPLAY
        };
        clock.with_turns(turns)
    }

    fn turns(&self) -> &[Change] {
        self.pace.as_ref().map_or(&[], |pace| &pace.turns)
    }

    fn with_turns(&self, turns: Vec<Change>) -> Clock {
        let pace = (!turns.is_empty()).then(|| Pace {
            turns,
            ..Pace::default()
        });
        Clock {
            pace: pace.map(Arc::new),
            ..self.clone()
        }
    }

    /// The clock of an island that computes nothing from the first to the second of each of these times, and then still
    /// computes what was due so long ago.
    pub(crate) fn standing(&self, mut stands: Vec<(i128, i128)>, catchup: i128) -> Clock {
        stands.retain(|(from, to)| from < to);
        stands.sort_unstable();
        // One that begins where another one ends goes on with it.
        stands.dedup_by(|next, last| {
            let is_one = next.0 <= last.1;
            if is_one {
                last.1 = last.1.max(next.1);
            }
            is_one
        });
        if stands.is_empty() {
            return self.clone();
        }
        let pace = Pace {
            turns: self.turns().to_vec(),
            stands,
            catchup,
            ends: None,
        };
        Clock {
            pace: Some(Arc::new(pace)),
            ..self.clone()
        }
    }
}

/// How far an island is on its clock.
#[derive(Clone, Debug)]
pub(crate) struct Pulse {
    clock: Clock,
    /// How many ticks have begun, or were left out.
    begun: u64,
    /// The next tick that it computes, and when that begins.
    next: u64,
    moment: Moment,
}

impl Pulse {
    /// That of an island on this clock of which so many ticks have begun or are left out.
    pub(crate) fn new(clock: Clock, begun: u64) -> Pulse {
        let next = clock.next_run(begun);
        let moment = clock.moment(next);
        Pulse {
            clock,
            begun,
            next,
            moment,
        }
    }

    pub(crate) fn clock(&self) -> &Clock {
        &self.clock
    }

    /// The same island as the computer keeps up with it now.
    pub(crate) fn goes_on(&mut self, clock: Clock) {
        *self = Pulse::new(clock, self.begun);
    }

    pub(crate) fn begun(&self) -> u64 {
        self.begun
    }

    /// The next tick that the island computes.
    pub(crate) fn next(&self) -> u64 {
        self.next
    }

    /// When that begins.
    pub(crate) fn moment(&self) -> Moment {
        self.moment
    }

    /// When the next tick is due that the island has neither computed nor left out.
    pub(crate) fn is_due(&self) -> i128 {
        self.clock.due(self.begun)
    }

    /// The same, and the island knows it.
    pub(crate) fn is_known(&self) -> i128 {
        self.clock.known(self.begun)
    }

    /// When the last tick due before this time begins, where that has neither begun nor is left out.
    pub(crate) fn waits_until(&self, end: i128) -> Option<i128> {
        let next = self.clock.first_from(end);
        (self.begun < next).then(|| self.clock.begins(next - 1))
    }

    /// The version of the program ends then, and behind that the first tick of the island is due at the second time, if there
    /// is one.
    pub(crate) fn ends(&mut self, end: i128, first: Option<i128>) {
        if let Some(pace) = &self.clock.pace {
            let ends = Some((end, first));
            let pace = Pace {
                ends,
                ..Pace::clone(pace)
            };
            self.clock.pace = Some(Arc::new(pace));
            self.goes_to(self.begun);
        }
    }

    /// Whether no tick has begun yet that is due at this time or later.
    pub(crate) fn has_begun_none_from(&self, time: i128) -> bool {
        let last = self.begun.checked_sub(1);
        last.is_none_or(|last| self.clock.due(last) < time)
    }

    /// Whether the next tick can depend on it that the computer has stood still from the first of these times to the second
    /// one, where the last tick that the island has computed lies at that time: which tick reads what was sent then is certain
    /// once it has computed one that was due behind it. A clock none of whose ticks were due in it knows nothing of it.
    pub(crate) fn needs(&self, [from, to]: [i128; 2], last: Option<i128>) -> bool {
        let clock = &self.clock;
        let is_behind = |last: i128| clock.due(clock.after(last) - 1) >= to;
        clock.due(clock.first_from(from)) < to && !last.is_some_and(is_behind)
    }

    /// Whether the island leaves out a tick where it computes again at this time.
    pub(crate) fn would_leave_out(&self, now: i128, catchup: i128) -> bool {
        self.clock.catches_up(self.next, now, catchup) != self.next
    }

    /// From now on so many ticks have begun or are left out.
    pub(crate) fn goes_to(&mut self, begun: u64) {
        self.begun = begun;
        self.next = self.clock.next_run(begun);
        self.moment = self.clock.moment(self.next);
    }

    /// The island computes no more what was due before this time. Gives how many ticks that are.
    pub(crate) fn leaves_out(&mut self, end: i128) -> u64 {
        let first = self.clock.first_from(end);
        let left_out = first.saturating_sub(self.begun);
        if left_out > 0 {
            self.goes_to(first);
        }
        left_out
    }
}

impl Pace {
    /// The standstill in which this time lies.
    fn standstill_at(&self, time: i128) -> Option<(i128, i128)> {
        let after = self.stands.partition_point(|of| of.0 <= time);
        let last = *self.stands.get(after.checked_sub(1)?)?;
        (time < last.1).then_some(last)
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
    /// So long ago one of its ticks may have been due and is still computed (LAG-02, LAG-04).
    pub(crate) catches_up: i128,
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
        let of = |rate, step, block| {
            let clock = Clock {
                step,
                block,
                ..Clock::raster(rate)
            };
            clock.ticks_of_show()
        };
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
