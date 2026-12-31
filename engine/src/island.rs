//! Islands (`60-islands`): what is written of one, and when its ticks begin. How they run beside
//! each other, `session/` says.

use std::collections::HashSet;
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

/// When a tick begins, or when it ends and leaves what it sends: the time, and where several ticks waited for it, when this one
/// was due (LAG-11).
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
    /// The ticks that compute for a while (LAG-34), in their order: each begins once the one before it has ended.
    busy: Vec<Busy>,
    /// What says which ticks these are; nothing where no line does.
    takes: Option<Arc<Takes>>,
    /// So long ago a tick may have been due and is still computed (LAG-02).
    catchup: i128,
    /// When the version ends, and when the first tick of the island behind that is due, if one is (LAG-12). Without it nobody
    /// knows yet of an end.
    ends: Option<(i128, Option<i128>)>,
}

/// A tick, or a block of them, that computes for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Busy {
    pub(crate) tick: Moment,
    pub(crate) ends: i128,
    /// The line of the script that says so; none where someone has measured it who plays.
    line: Option<usize>,
}

impl Busy {
    /// One that has computed until then, as someone has measured who plays.
    pub(crate) fn measured(tick: Moment, ends: i128) -> Busy {
        Busy {
            tick,
            ends,
            line: None,
        }
    }
}

/// The lines of a script on how long the ticks of an island compute, as a version comes upon them (LAG-34).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Takes {
    /// Each with its number, the time from which on it means the next tick, and how long that computes.
    pub(crate) lines: Vec<(usize, i128, i128)>,
    /// When the version begins, and the ticks of versions before it.
    pub(crate) now: i128,
    pub(crate) before: Vec<Busy>,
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

    /// When tick `k` begins: when it is due, or when the island computes again and has done with the tick before.
    pub(crate) fn begins(&self, k: u64) -> i128 {
        self.moment(k).begins
    }

    /// When tick `k` begins and when it is due.
    pub(crate) fn moment(&self, k: u64) -> Moment {
        let due = self.due(k);
        let Some(pace) = &self.pace else {
            return Moment::at(due);
        };
        let mut moment = Moment {
            begins: self.known(k),
            due,
        };
        while let Some(later) = pace.waits_until(moment) {
            moment.begins = later;
        }
        moment
    }

    /// When what tick `k` sends leaves: when the tick ends (ISLAND-07), and that is at once where nobody says how long it
    /// computes.
    pub(crate) fn leaves(&self, k: u64) -> Moment {
        let moment = self.moment(k);
        let last = self.busy_before(|of| of.tick <= moment);
        let begins = match last.filter(|of| of.tick == moment) {
            Some(of) => of.ends,
            None => moment.begins,
        };
        Moment { begins, ..moment }
    }

    /// The ticks that compute for a while, in their order.
    pub(crate) fn busy(&self) -> &[Busy] {
        self.pace.as_ref().map_or(&[], |pace| &pace.busy)
    }

    /// The last of them of which this holds, where it holds of all before that as well.
    fn busy_before(&self, holds: impl Fn(&Busy) -> bool) -> Option<Busy> {
        let after = self.busy().partition_point(holds);
        Some(self.busy()[after.checked_sub(1)?])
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
                // It has waited for the end of a standstill, or of a tick, and with it all that were due since that began.
                let due = self.due(before);
                let stands = pace.standstill_at(due);
                match self.busy_before(|of| of.tick.due < due) {
                    Some(of) if stands.is_none_or(|stands| stands.0 <= of.ends) => {
                        self.first_from(of.tick.due + 1)
                    }
                    _ => stands.map_or(k, |of| self.first_from(of.0)),
                }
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

    /// When the first tick is known that the island computes of those due behind this time.
    pub(crate) fn next_after(&self, time: i128) -> i128 {
        self.known(self.next_run(self.first_from(time + 1)))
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
            ..Pace::default()
        };
        self.with_pace(pace)
    }

    /// The same where a script says of some of the ticks that they compute for a while, and one that was due so long ago is
    /// still computed behind them.
    pub(crate) fn busy_with(&self, takes: Takes, catchup: i128) -> Clock {
        let pace = Pace {
            takes: Some(Arc::new(takes)),
            catchup,
            ..self.pace.as_deref().cloned().unwrap_or_default()
        };
        self.with_pace(pace)
    }

    /// The clock on which this happens, with the ticks that the lines of the script mean on it: each the next one that its
    /// island computes from then on, and no two the same.
    fn with_pace(&self, mut pace: Pace) -> Clock {
        let takes = pace.takes.clone();
        pace.busy = takes.iter().flat_map(|of| of.before.clone()).collect();
        let mut clock = Clock {
            pace: Some(Arc::new(pace)),
            ..self.clone()
        };
        let Some(takes) = takes else {
            return clock;
        };
        let first = clock.first_from(takes.now);
        let before: HashSet<usize> = takes.before.iter().filter_map(|of| of.line).collect();
        for &(line, from, lasts) in takes.lines.iter().filter(|of| !before.contains(&of.0)) {
            // It begins behind the last one, and behind all that begin before that time.
            let last = clock.busy().last().map(|of| of.tick);
            let behind = (from > 0).then_some(Moment {
                begins: from - 1,
                due: i128::MAX,
            });
            let begun = last.max(behind).map_or(0, |of| clock.begun(of));
            let tick = clock.moment(clock.next_run(first.max(begun)));
            let ends = tick.begins + lasts;
            let pace = clock.pace.as_mut().map(Arc::make_mut);
            let pace = pace.expect("it has one");
            pace.busy.push(Busy {
                tick,
                ends,
                line: Some(line),
            });
        }
        clock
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

    /// Whether the island, whose last computed tick lies at that time, has begun it at this one or later, whenever it was due.
    pub(crate) fn has_begun_since(&self, time: i128, last: Option<i128>) -> bool {
        last.is_some_and(|last| self.clock.begins(self.clock.after(last) - 1) >= time)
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

    /// Whether the island still computes the last tick, or the last block of them, that it knows of before this time.
    pub(crate) fn computes_the_last_before(&self, end: i128) -> bool {
        let last = self.clock.first_known(end).checked_sub(self.clock.block);
        last.is_some_and(|last| self.begun <= last && self.clock.next_run(last) == last)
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
            self.clock = self.clock.with_pace(pace);
            self.goes_to(self.begun);
        }
    }

    /// Whether no tick has begun yet that is due at this time or later.
    pub(crate) fn has_begun_none_from(&self, time: i128) -> bool {
        let last = self.begun.checked_sub(1);
        last.is_none_or(|last| self.clock.due(last) < time)
    }

    /// Whether it still makes a difference for the island, whose last computed tick lies at that time, that the computer has
    /// stood still from the first of these times to the second one, or that one of its ticks has computed for so long: for the
    /// ticks to come, and for which of them reads what has been sent. It does until the island has computed a tick that was due
    /// behind it, and none at all where no tick was due in it and none has waited in it.
    pub(crate) fn needs(&self, [from, to]: [i128; 2], last: Option<i128>) -> bool {
        let clock = &self.clock;
        let was_due_in_it = clock.due(clock.first_from(from)) < to;
        let Some(last) = last.map(|last| clock.after(last) - 1) else {
            return was_due_in_it;
        };
        let has_waited = from <= clock.begins(last);
        clock.due(last) < to && (was_due_in_it || has_waited)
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

    /// Until when a tick waits that would begin at this moment, if it does: until the standstill has ended in which that lies,
    /// and until the tick before it has.
    fn waits_until(&self, moment: Moment) -> Option<i128> {
        let stands = self.standstill_at(moment.begins).map(|of| of.1);
        let before = self.busy.partition_point(|of| of.tick < moment);
        let last = before.checked_sub(1).map(|last| self.busy[last].ends);
        stands.max(last.filter(|&ends| moment.begins < ends))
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

    /// LAG-01, LAG-02, LAG-08, LAG-34: what a clock that lags finds at once is what one finds who goes from tick to tick, each
    /// line means a tick of its own that the island computes, and none begins before the one before it has ended.
    #[test]
    fn a_clock_that_lags_finds_each_tick_at_once() {
        let mut state = 7u32;
        let mut below = |end: i128| {
            // One draw alone is less than a tick of show time.
            let number = (0..2).fold(0, |number, _| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                number << 24 | i128::from(state >> 8)
            });
            number % end
        };
        for _ in 0..300 {
            let (rate, block) =
                [(120, 1), (60, 1), (100, 1), (30, 1), (480, 8), (600, 4)][below(6) as usize];
            let clock = Clock {
                block,
                ..Clock::raster(rate)
            };
            let catchup = [0, SECOND / 20, SECOND / 10, SECOND / 3][below(4) as usize];
            let mut stands = Vec::new();
            for _ in 0..below(3) {
                let from = below(SECOND / 2);
                stands.push((from, from + below(SECOND / 5)));
            }
            let mut lines = Vec::new();
            for line in 0..below(6) as usize {
                lines.push((line, below(SECOND / 2), below(SECOND / 10) + 1));
            }
            lines.sort_by_key(|of| of.1);
            let takes = Takes {
                lines: lines.clone(),
                now: 0,
                before: Vec::new(),
            };
            let clock = clock.standing(stands, catchup).busy_with(takes, catchup);
            let ends = 2 * rate as u64;
            let mut last = Moment::at(-1);
            for k in 0..ends {
                assert!(clock.moment(k) >= last, "{k} {clock:?}");
                last = clock.moment(k);
                let mut first = k;
                while first > 0 && clock.next_run(first - 1) != first - 1 {
                    first -= 1;
                }
                assert_eq!(clock.left_out(k), first, "{k} {clock:?}");
                let begun = (0..2 * ends).take_while(|&k| clock.moment(k) <= last);
                assert_eq!(clock.begun(last), begun.count() as u64, "{k} {clock:?}");
            }
            assert_eq!(clock.busy().len(), lines.len());
            let mut done = Moment::at(-1);
            for (of, (_, from, lasts)) in clock.busy().iter().zip(lines) {
                let mut ticks = (0..2 * ends).filter(|&k| clock.moment(k) == of.tick);
                let tick = ticks.next().expect("a line means one of them");
                assert_eq!(clock.next_run(tick), tick, "{clock:?}");
                assert!(of.tick.begins >= from.max(done.begins) && of.tick > done);
                assert_eq!(clock.leaves(tick).begins, of.tick.begins + lasts);
                done = Moment {
                    begins: of.ends,
                    ..of.tick
                };
            }
        }
    }

    /// LAG-02, LAG-08, LAG-12: the last tick before the end of a version is computed, however old it is, but where the next
    /// version has one of its own by then. This is so also for an island that still computes one from before the standstill.
    #[test]
    fn the_last_tick_before_an_end_is_one_of_its_own() {
        let clock = Clock::raster(60);
        let stands = vec![(clock.due(1) + 1, clock.due(20))];
        let clock = clock.standing(stands, SECOND / 20);
        let end = clock.due(14);
        for begun in 0..3 {
            let mut pulse = Pulse::new(clock.clone(), begun);
            assert!(!pulse.computes_the_last_before(end));
            pulse.ends(end, None);
            assert!(pulse.computes_the_last_before(end));
            pulse.ends(end, Some(end));
            assert!(!pulse.computes_the_last_before(end));
        }
    }

    /// LAG-01, LAG-34, ISLAND-03: a standstill of which `needs` says that an island needs it no more, or a tick that has
    /// computed for long, changes nothing for it from then on: neither when its next ticks begin and which of them it
    /// computes, nor whether a message has come before the next one, comes with it or later.
    #[test]
    fn what_an_island_needs_no_more_changes_nothing() {
        let mut state = 11u32;
        let mut below = |end: i128| {
            // One draw alone is less than a tick of show time.
            let number = (0..2).fold(0, |number, _| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                number << 24 | i128::from(state >> 8)
            });
            number % end
        };
        let mut gone = 0;
        for _ in 0..3000 {
            let (rate, block) =
                [(120, 1), (60, 1), (7, 1), (2, 1), (480, 128), (600, 4)][below(6) as usize];
            let clock = Clock {
                block,
                ..Clock::raster(rate)
            };
            let catchup = [0, SECOND / 20, SECOND / 3, 2 * SECOND][below(4) as usize];
            let mut stands = Vec::new();
            for _ in 0..below(4) {
                let from = below(2 * SECOND);
                stands.push((from, from + below(SECOND / 2) + 1));
            }
            let clock_of = |stands: &[(i128, i128)], before: &[Busy]| {
                let takes = Takes {
                    lines: Vec::new(),
                    now: 0,
                    before: before.to_vec(),
                };
                clock
                    .standing(stands.to_vec(), catchup)
                    .busy_with(takes, catchup)
            };
            let mut busy = Vec::new();
            let stood = clock.standing(stands.clone(), catchup);
            if let Some(pace) = stood.pace {
                stands = pace.stands.clone();
            }
            let mut pulse = Pulse::new(clock_of(&stands, &busy), 0);
            for _ in 0..12 {
                let (tick, now) = (pulse.next(), pulse.moment());
                if below(3) == 0 {
                    busy.push(Busy::measured(now, now.begins + below(SECOND / 2) + 1));
                    pulse.goes_on(clock_of(&stands, &busy));
                }
                pulse.goes_to(tick + block);
                let last = Some(clock.time(tick + block - 1));
                if below(4) == 0 {
                    pulse.leaves_out(now.begins + below(SECOND / 3));
                }
                // Some time before the next one begins.
                let time = now.begins + below((pulse.moment().begins - now.begins).max(1));
                let all = stands.len() + busy.len();
                for at in 0..all {
                    let (mut others, mut ticks) = (stands.clone(), busy.clone());
                    let times = match at.checked_sub(stands.len()) {
                        None => others.remove(at),
                        Some(at) => {
                            let of = ticks.remove(at);
                            (of.tick.begins, of.ends)
                        }
                    };
                    if times.1 > time || pulse.needs([times.0, times.1], last) {
                        continue;
                    }
                    gone += 1;
                    let without = Pulse::new(clock_of(&others, &ticks), pulse.begun());
                    let (one, other) = (&pulse.clock, &without.clock);
                    assert_eq!(without.next(), pulse.next(), "{one:?} {times:?} {tick}");
                    for k in (0..6).map(|of| pulse.begun() + of * block) {
                        assert_eq!(other.moment(k), one.moment(k), "{k} {one:?} {times:?}");
                        assert_eq!(other.next_run(k), one.next_run(k), "{k} {one:?} {times:?}");
                    }
                    for _ in 0..8 {
                        let sent = below(time + 1);
                        let leaves = Moment {
                            begins: sent + below(2) * below(time + 1 - sent),
                            due: sent,
                        };
                        let comes = |clock: &Clock| {
                            let tick = clock.arrival(sent, leaves, 0);
                            clock.next_run(tick).cmp(&pulse.next())
                        };
                        assert_eq!(comes(other), comes(one), "{sent} {one:?} {times:?} {tick}");
                    }
                }
            }
        }
        assert!(gone > 1000, "{gone}");
    }
}
