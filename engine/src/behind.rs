//! Which islands of a performance do not keep up with the time, and when there is something to say of them (LAG-31,
//! LAG-32): ticks that are left out now and then are only counted.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::{Duration, Instant};

use crate::Place;
use crate::island::{Clock, SECOND};

/// An island that leaves out ticks, and what there is to say of it (LAG-31).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Behind<P = Place> {
    pub island: String,
    pub beat: Beat,
    /// How many of them it computes in a second, and how many it should.
    pub computes: u32,
    pub of: u32,
    /// How long one takes, and how much time it has.
    pub takes: Duration,
    pub has: Duration,
    /// The expression of the program that took most of one of them, without what it consists of, and how long.
    pub dearest: Option<(P, Duration)>,
    /// Where that is another island, the one that computes longest, and for how much of each second: meanwhile this one
    /// waits.
    pub waits_for: Option<(String, Duration)>,
    /// The number of the last swap before it began, if there was one.
    pub since_swap: Option<u64>,
}

/// What the ticks of an island are called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    /// On the clock of the display.
    Picture,
    Tick,
    /// Of samples.
    Block,
}

impl Beat {
    pub(crate) fn called(self) -> &'static str {
        match self {
            Beat::Picture => "pictures",
            Beat::Tick => "ticks",
            Beat::Block => "blocks",
        }
    }
}

impl<P> Behind<P> {
    /// The same with another kind of place.
    pub(crate) fn placed<Q>(self, place: impl FnOnce(P) -> Q) -> Behind<Q> {
        Behind {
            dearest: self.dearest.map(|(at, time)| (place(at), time)),
            island: self.island,
            beat: self.beat,
            computes: self.computes,
            of: self.of,
            takes: self.takes,
            has: self.has,
            waits_for: self.waits_for,
            since_swap: self.since_swap,
        }
    }

    /// In a line, without what takes most of it.
    pub fn says(&self) -> String {
        let (takes, has) = (in_ms(self.takes), in_ms(self.has));
        let mut says = format!(
            "{} computes {} of {} {} a second, one takes {takes} ms and has {has}",
            self.island,
            self.computes,
            self.of,
            self.beat.called(),
        );
        if let Some((island, time)) = self.waits_for.as_ref().filter(|_| self.takes < self.has) {
            let time = in_ms(*time);
            says += &format!(", but {island} takes {time} ms of each second");
        }
        if let Some(swap) = self.since_swap {
            says += &format!(", since swap {swap}");
        }
        says
    }
}

/// So many milliseconds, with a digit behind the point where they are few, and two where it is not even one.
pub(crate) fn in_ms(time: Duration) -> String {
    let ms = time.as_secs_f64() * 1000.0;
    let digits = match ms {
        ..0.995 => 2,
        ..99.5 => 1,
        _ => return format!("{ms:.0}"),
    };
    let ms = format!("{ms:.digits$}");
    ms.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// What there is to say of an island.
pub(crate) enum Says {
    Behind(Behind),
    /// For a minute it has left out none.
    KeepsUp(String),
}

/// What a tick of an island took.
pub(crate) struct Took {
    /// How many ticks it has left out right before.
    pub(crate) left_out: u64,
    /// Whether it is the first one of its block: without blocks each is.
    pub(crate) begins_a_block: bool,
    pub(crate) time: Duration,
    /// The expression that took most of that, where that was measured.
    pub(crate) dearest: Option<(usize, Duration)>,
}

/// The time that each expression takes in a tick, without what it consists of.
pub(crate) struct Costs {
    since: Instant,
    /// The expression that is computed now.
    node: Option<usize>,
    of: HashMap<usize, Duration>,
}

impl Costs {
    pub(crate) fn begin() -> Costs {
        Costs {
            since: Instant::now(),
            node: None,
            of: HashMap::new(),
        }
    }

    /// From now on this expression is computed.
    pub(crate) fn goes_to(&mut self, node: usize) {
        if self.node != Some(node) {
            self.goes_on(Some(node));
        }
    }

    fn goes_on(&mut self, node: Option<usize>) {
        let now = Instant::now();
        if let Some(before) = std::mem::replace(&mut self.node, node) {
            *self.of.entry(before).or_default() += now - self.since;
        }
        self.since = now;
    }

    /// The one that took most.
    pub(crate) fn dearest(mut self) -> Option<(usize, Duration)> {
        self.goes_on(None);
        self.of
            .into_iter()
            .max_by_key(|&(node, time)| (time, usize::MAX - node))
    }
}

/// In so many seconds, one after the other, ticks are left out before there is something to say.
const IN_A_ROW: usize = 3;

/// So many seconds lie between two messages of an island, and without a tick left out before it keeps up again.
const MINUTE: u64 = 60;

/// What an island has done in a second.
#[derive(Clone, Copy, Default)]
struct Second {
    number: u64,
    computed: u64,
    left_out: u64,
    took: Duration,
}

#[derive(Default)]
struct Watched {
    now: Second,
    /// Those before it in which ticks were left out, one after the other, up to the last few.
    row: VecDeque<Second>,
    /// The last second in which one was left out, and that of the last message, as long as it is not over.
    last: u64,
    said: Option<u64>,
    since_swap: Option<u64>,
    /// The expression that took most in the last tick in which that was measured, and whether it was in this second.
    dearest: Option<(Place, Duration)>,
    is_measured: bool,
    beat: Option<(Beat, Duration)>,
}

/// Who watches the islands of a performance.
#[derive(Default)]
pub(crate) struct Watch {
    /// By their names.
    islands: BTreeMap<String, Watched>,
    /// The second of the performance that goes on.
    second: u64,
    swaps: u64,
}

impl Watch {
    /// An island on this clock has computed a tick.
    pub(crate) fn takes(
        &mut self,
        island: &str,
        (clock, samples): (&Clock, bool),
        of: Took,
        place: impl FnOnce(usize) -> Place,
    ) {
        if !self.islands.contains_key(island) {
            self.islands.insert(island.to_string(), Watched::default());
        }
        let watched = self.islands.get_mut(island).expect("it is there");
        let block = clock.block();
        watched.beat = Some(match (clock.screen, samples) {
            (true, _) => (Beat::Picture, period(clock)),
            (_, true) => (Beat::Block, period(clock)),
            _ => (Beat::Tick, period(clock)),
        });
        let now = &mut watched.now;
        // The ticks of a block are one.
        now.left_out += of.left_out / block;
        now.computed += u64::from(of.begins_a_block);
        now.took += of.time;
        if let Some((node, time)) = of.dearest {
            // Only one tick is measured, and the others of its block compute the same.
            let time = time * u32::try_from(block).unwrap_or(u32::MAX);
            (watched.dearest, watched.is_measured) = (Some((place(node), time)), true);
        }
    }

    /// Whether to measure what the expressions of this island take in its next tick: once in a second in which it lags.
    pub(crate) fn measures(&self, island: &str) -> bool {
        let watched = self.islands.get(island);
        watched.is_some_and(|of| of.now.left_out > 0 && !of.is_measured)
    }

    /// Another version performs, with these islands.
    pub(crate) fn is_swapped(&mut self, is_there: impl Fn(&str) -> bool) {
        self.swaps += 1;
        self.islands.retain(|island, _| is_there(island));
        for of in self.islands.values_mut() {
            (of.dearest, of.is_measured) = (None, false);
        }
    }

    /// This second of the performance goes on. Says what there is to say of the one before.
    pub(crate) fn goes_to(&mut self, second: u64) -> Vec<Says> {
        if second == self.second {
            return Vec::new();
        }
        let over = std::mem::replace(&mut self.second, second);
        let longest = self.islands.iter().max_by_key(|(_, of)| of.now.took);
        let longest = longest.map(|(island, of)| (island.clone(), of.now.took));
        let swaps = (self.swaps > 0).then_some(self.swaps);
        let mut says = Vec::new();
        for (island, of) in &mut self.islands {
            let waits_for = longest.clone().filter(|(longest, _)| longest != island);
            says.extend(of.is_over(over, swaps).map(|is_behind| match is_behind {
                true => Says::Behind(of.behind(island, waits_for)),
                false => Says::KeepsUp(island.clone()),
            }));
            (of.now, of.is_measured) = (Second::default(), false);
        }
        says
    }
}

/// How much time a tick has, or a block of them.
fn period(clock: &Clock) -> Duration {
    let units = clock.time(clock.block());
    let nanos = units * 1_000_000_000 / SECOND;
    Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX))
}

impl Watched {
    /// This second is over. Says whether the island is behind, where there is something to say of it (LAG-32).
    fn is_over(&mut self, second: u64, swaps: Option<u64>) -> Option<bool> {
        let now = Second {
            number: second,
            ..self.now
        };
        if now.left_out > 0 {
            if self.row.is_empty() && self.said.is_none() {
                self.since_swap = swaps;
            }
            if self.row.len() == IN_A_ROW {
                self.row.pop_front();
            }
            self.row.push_back(now);
            self.last = second;
            let is_time = match self.said {
                Some(said) => second - said >= MINUTE,
                None => self.row.len() == IN_A_ROW,
            };
            if is_time {
                self.said = Some(second);
                return Some(true);
            }
            return None;
        }
        // A second in which it computes nothing at all is none in which it keeps up.
        if now.computed > 0 {
            self.row.clear();
        }
        let is_over = self.said.is_some() && second - self.last >= MINUTE;
        is_over.then(|| {
            self.said = None;
            false
        })
    }

    fn behind(&self, island: &str, waits_for: Option<(String, Duration)>) -> Behind {
        let first = self.row.front().map_or(self.last, |of| of.number);
        let seconds = self.last - first + 1;
        let sum = |of: fn(&Second) -> u64| self.row.iter().map(of).sum::<u64>();
        let (computed, left_out) = (sum(|of| of.computed), sum(|of| of.left_out));
        let took: Duration = self.row.iter().map(|of| of.took).sum();
        let a_second = |of: u64| u32::try_from(of.div_ceil(seconds)).unwrap_or(u32::MAX);
        let (beat, has) = self.beat.unwrap_or((Beat::Tick, Duration::ZERO));
        let one = |of: Duration| of / u32::try_from(computed).unwrap_or(u32::MAX).max(1);
        Behind {
            island: island.to_string(),
            beat,
            computes: a_second(computed),
            of: a_second(computed + left_out),
            takes: one(took),
            has,
            dearest: self.dearest.clone(),
            waits_for,
            since_swap: self.since_swap,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// When something is said where in each second so many ticks are left out, as LAG-32 counts them, and whether the
    /// island is behind then.
    fn said(left_out: impl IntoIterator<Item = u64>) -> Vec<(u64, bool)> {
        let (mut watch, mut said) = (Watch::default(), Vec::new());
        for (second, left_out) in left_out.into_iter().enumerate() {
            let took = Took {
                left_out,
                begins_a_block: true,
                time: Duration::ZERO,
                dearest: None,
            };
            let place = |_| unreachable!("nothing was measured");
            watch.takes("main", (&Clock::DISPLAY, false), took, place);
            for of in watch.goes_to(second as u64 + 1) {
                said.push((second as u64, matches!(of, Says::Behind(_))));
            }
        }
        said
    }

    fn times(of: u64, times: usize) -> impl Iterator<Item = u64> + Clone {
        std::iter::repeat_n(of, times)
    }

    /// The examples of LAG-32.
    #[test]
    fn an_island_is_behind_after_three_seconds_and_keeps_up_after_a_minute() {
        assert_eq!(said([0, 300, 0, 5, 5, 0, 5, 5, 5, 5]), [(8, true)]);
        assert_eq!(said([1, 1, 1]), [(2, true)]);
        assert_eq!(said([1, 1, 0, 1, 1]), []);
        let long = times(5, 130).chain(times(0, 200));
        assert_eq!(
            said(long),
            [(2, true), (62, true), (122, true), (189, false)]
        );
        let once_more = times(5, 3)
            .chain(times(0, 59))
            .chain([5])
            .chain(times(0, 60));
        assert_eq!(said(once_more), [(2, true), (62, true), (122, false)]);
    }

    #[test]
    fn a_second_without_a_tick_is_none_that_keeps_up() {
        let mut watch = Watch::default();
        let mut said = 0;
        for second in 0..6 {
            if second % 2 == 0 {
                let took = Took {
                    left_out: 119,
                    begins_a_block: true,
                    time: Duration::from_secs(2),
                    dearest: None,
                };
                let place = |_| unreachable!("nothing was measured");
                watch.takes("main", (&Clock::DISPLAY, false), took, place);
            }
            for of in watch.goes_to(second + 1) {
                let Says::Behind(of) = of else {
                    panic!("it does not keep up");
                };
                assert_eq!((of.computes, of.of), (1, 72));
                assert_eq!(of.takes, Duration::from_secs(2));
                assert_eq!((of.beat, of.waits_for), (Beat::Picture, None));
                said += 1;
            }
        }
        assert_eq!(said, 1);
    }
    /// An island on the sample clock computes a tick for each sample, and what is said of it counts blocks (LAG-31).
    #[test]
    fn of_an_island_on_the_sample_clock_blocks_are_said() {
        let (rate, block) = (48_000, 480_u64);
        let clock = Clock {
            block,
            ..Clock::raster(rate)
        };
        let mut watch = Watch::default();
        let mut said = Vec::new();
        // Of a hundred blocks in a second it computes forty, each in 25 ms.
        for second in 0..3 {
            for of_the_second in 0..40 {
                for sample in 0..block {
                    let is_first = sample == 0;
                    let took = Took {
                        left_out: match is_first && of_the_second < 30 {
                            true => 2 * block,
                            false => 0,
                        },
                        begins_a_block: is_first,
                        time: Duration::from_millis(25) / 480,
                        dearest: is_first.then_some((0, Duration::from_micros(40))),
                    };
                    let place = |_| Place {
                        word: None,
                        line: 1,
                    };
                    watch.takes("klang", (&clock, true), took, place);
                }
            }
            said.extend(watch.goes_to(second + 1));
        }
        let [Says::Behind(of)] = &said[..] else {
            panic!("it is said once");
        };
        assert_eq!((of.beat, of.computes, of.of), (Beat::Block, 40, 100));
        assert_eq!(of.has, Duration::from_millis(10));
        assert_eq!(of.takes.as_micros() / 100, 249);
        let (_, dearest) = of.dearest.as_ref().expect("one tick was measured");
        assert_eq!(*dearest, Duration::from_micros(40) * 480);
    }
}
