//! What the script says of the computer (`68-lag`): when it computes nothing (LAG-27), how long a tick computes (LAG-34), and
//! how many pictures a second its screens show (LAG-28). It holds for all versions of a run, and with it the clock of each
//! island as the computer keeps up with it: with the times in which it stands still, and on the display with the rate of its
//! screen (LAG-21 to LAG-26).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::device::Shows;
use crate::island::{Busy, CATCHUP, Clock, Display, FAST, Moment, SECOND, Takes};
use crate::leaf::{self, Kind};
use crate::port::Outside;
use crate::read::{self, is_space};
use crate::source::NO_LINE;
use crate::time::LONG;

/// So many pictures a second: a fraction in its lowest terms, the number above and the one below.
pub(crate) type Rate = (i128, i128);

/// The display without a screen, and without a rate in the text (LAG-25).
const ALONE: Rate = (Clock::DISPLAY.rate, Clock::DISPLAY.step);

/// The reason to stop at a display of which one tick lasts for hours.
const SLOW: &str = "a slower display than the engine counts";

/// What one line of a script says of the computer.
#[derive(Clone, Debug)]
pub(crate) enum Host {
    /// From the first time to the second one this island computes nothing, or none does.
    Stands(Option<String>, i128, i128),
    /// The next tick of this island that begins from this time on computes for so long.
    Takes(String, i128, i128),
    /// From this time on the screen of this output shows so many pictures a second, or none.
    Shows(i128, String, Option<Rate>),
}

/// Up to this time of the show a standstill can last, some 420 days: the numbers of the ticks behind it can be counted on
/// every clock.
const LONGEST: i128 = i64::MAX as i128;

/// For so long at least a standstill makes a difference to which tick reads what has been sent: longer than the slowest
/// clock takes from one tick to the next for which a run keeps what a version to come could read.
const RECENT: i128 = 2 * SECOND;

/// The words by which a line of a script says something of the computer.
const STANDS: &str = ":stands";
const TAKES: &str = ":takes";
pub(crate) const SHOWS: &str = ":shows";

/// Whether a line of a script with this word says something of the computer, and not of the program.
pub(crate) fn is_of_the_computer(word: &str) -> bool {
    matches!(word, STANDS | TAKES | SHOWS)
}

impl Host {
    /// What stands behind the tick of a line of a script, which begins at this time, where it says something of the computer
    /// on which this program runs; or why it is no such line.
    pub(crate) fn written(
        text: &str,
        now: i128,
        program: &Outside,
    ) -> Option<Result<Host, &'static str>> {
        let word = |text: &'_ str| -> (String, String) {
            let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
            (word.to_string(), rest.trim_matches(is_space).to_string())
        };
        let (first, rest) = word(text);
        let (name, says, number) = match is_of_the_computer(&first) {
            true => (None, first, rest),
            false => {
                let (says, number) = word(&rest);
                (Some(first), says, number)
            }
        };
        match &*says {
            STANDS => Some(Host::standing(name, now, &number, program)),
            TAKES => Some(Host::taking(name, now, &number, program)),
            SHOWS => Some(Host::showing(name, now, &number, program)),
            _ => None,
        }
    }

    /// For so many seconds from this time on the island computes nothing, or none does (LAG-27).
    fn standing(
        name: Option<String>,
        now: i128,
        number: &str,
        program: &Outside,
    ) -> Result<Host, &'static str> {
        let is_one =
            |name: &String| matches!(&**name, "main" | "show") || program.is_an_island(name);
        if !name.as_ref().is_none_or(is_one) {
            return Err(NO_LINE);
        }
        Ok(Host::Stands(name, now, now + lasting(now, number)?))
    }

    /// The next tick that begins from this time on computes for so many seconds: one of an island, as `show` computes nothing
    /// that takes long (LAG-34).
    fn taking(
        name: Option<String>,
        now: i128,
        number: &str,
        program: &Outside,
    ) -> Result<Host, &'static str> {
        let name = name.filter(|name| name == "main" || program.is_an_island(name));
        let name = name.ok_or(NO_LINE)?;
        Ok(Host::Takes(name, now, lasting(now, number)?))
    }

    /// The screen of the output of this name shows so many pictures a second from this time on, or none (LAG-28).
    fn showing(
        name: Option<String>,
        now: i128,
        number: &str,
        program: &Outside,
    ) -> Result<Host, &'static str> {
        let shows_pictures = |name: &String| {
            let sink = program.sink(name);
            sink.is_some_and(|sink| program.sinks[sink].shows == Shows::Picture)
        };
        let name = name.filter(shows_pictures).ok_or(NO_LINE)?;
        if !is_a_number(number) {
            return Err(NO_LINE);
        }
        let rate = match is_nothing(number) {
            true => None,
            false => Some(rate_of_a_screen(number).ok_or(beyond(number))?),
        };
        Ok(Host::Shows(now, name, rate))
    }
}

/// How long so many seconds last from this time on.
fn lasting(now: i128, number: &str) -> Result<i128, &'static str> {
    if !is_a_number(number) || is_nothing(number) {
        return Err(NO_LINE);
    }
    let (above, below) = exactly(number).ok_or(LONG)?;
    let lasts = above.checked_mul(SECOND).ok_or(LONG)?.div_euclid(below);
    let ends = now.checked_add(lasts).filter(|&ends| ends <= LONGEST);
    ends.map(|_| lasts).ok_or(LONG)
}

/// How a line of a script says so long a time in seconds, but at least the first of these and at most the second one, and how
/// long that is for it. It has as few digits as that takes, and at least those of a microsecond.
pub(crate) fn seconds_between([least, most]: [i128; 2], lasts: i128) -> (String, i128) {
    let lasts = lasts.clamp(least, most);
    let written = (6..=13).find_map(|digits| {
        let below = 10i128.pow(digits);
        let first = lasts * below / SECOND;
        let mut near = [first, first + 1].into_iter();
        let above = near.find(|above| (least..=most).contains(&(above * SECOND / below)))?;
        let (whole, part) = (above / below, above % below);
        let digits = digits as usize;
        Some((format!("{whole}.{part:0digits$}"), above * SECOND / below))
    });
    written.expect("a unit of show time is longer than a step of the last digit")
}

/// Whether this text is one number, not below 0.
fn is_a_number(text: &str) -> bool {
    let tree = read::read(text).ok();
    let leaf = tree.as_ref().and_then(|tree| match tree.tops() {
        &[top] => tree.leaf(top),
        _ => None,
    });
    leaf == Some(text) && leaf::kind(text) == Kind::Number && !text.starts_with('-')
}

/// Whether this number is 0.
fn is_nothing(number: &str) -> bool {
    number.bytes().all(|of| matches!(of, b'0' | b'.'))
}

/// The computer on which a run goes on over its versions.
#[derive(Clone, Debug)]
pub(crate) struct Computer {
    says: Arc<Vec<Host>>,
    /// When the version that runs began, and by their islands the ticks before it that compute for a while.
    begun: i128,
    busy: Arc<BTreeMap<String, Vec<Busy>>>,
    /// The clock of the display of the version that runs.
    display: Clock,
}

impl Default for Computer {
    fn default() -> Computer {
        Computer::of(Vec::new())
    }
}

impl Computer {
    /// One of which a script says this, in the order of its lines.
    pub(crate) fn of(says: Vec<Host>) -> Computer {
        Computer {
            says: Arc::new(says),
            begun: 0,
            busy: Arc::default(),
            display: Clock::DISPLAY,
        }
    }

    /// One of which no script says anything, and whose display has gone like this until now.
    pub(crate) fn with_display(display: Display) -> Computer {
        Computer {
            display: Clock::of(display),
            ..Computer::default()
        }
    }

    /// Where the ticks of the display lie.
    pub(crate) fn display(&self) -> Display {
        self.display.display()
    }

    /// The same as a version begins at this time whose `main` writes to this output first and says that rate there: what
    /// has changed before that stays, for the ticks before it lay where they lay (LAG-26).
    pub(crate) fn with(&self, output: Option<&str>, written: Option<Rate>, now: i128) -> Computer {
        let of_this = |of: &Host| match of {
            Host::Shows(from, name, rate) if Some(&**name) == output => Some((*from, *rate)),
            _ => None,
        };
        // The lines of a script stand in the order of their ticks.
        let screens: Vec<(i128, Option<Rate>)> = self.says.iter().filter_map(of_this).collect();
        let begun = screens.partition_point(|of| of.0 <= now);
        let shows = begun.checked_sub(1).and_then(|last| screens[last].1);
        // The tick at a swap is one of the new version (LAG-12).
        let first = (rate_of_the_display(written, shows), now, now - 1);
        let later = screens[begun..].chunk_by(|one, other| one.0 == other.0);
        let later = later.filter_map(|of| {
            let &(at, shows) = of.last()?;
            Some((rate_of_the_display(written, shows), at, at))
        });
        let display = self.display.known_before(now);
        let display = display.turned(std::iter::once(first).chain(later));
        Computer {
            begun: now,
            display,
            ..self.clone()
        }
    }

    /// The same for the version that comes at this time after one with these islands on these clocks: what a line of the script
    /// says of a tick before that stays, and which tick another line means says the clock of the version to come (LAG-34).
    pub(crate) fn goes_on<'c>(
        &self,
        now: i128,
        clocks: impl Iterator<Item = (&'c str, &'c Clock)>,
    ) -> Computer {
        let mut busy = Arc::clone(&self.busy);
        for (name, clock) in clocks.filter(|(_, clock)| !clock.busy().is_empty()) {
            let before = clock.busy().iter().filter(|of| of.tick.due < now);
            Arc::make_mut(&mut busy).insert(name.to_string(), before.copied().collect());
        }
        Computer {
            busy,
            ..self.clone()
        }
    }

    /// The clock of the island of this name as the computer keeps up with it, where this is the one that its head writes
    /// and a tick that was due so long ago is still computed.
    pub(crate) fn clock(&self, name: &str, written: &Clock, catchup: i128) -> Clock {
        let clock = match written.screen {
            true => &self.display,
            false => written,
        };
        let stands = self.says.iter().filter_map(|of| match of {
            Host::Stands(who, from, to) if who.as_ref().is_none_or(|who| who == name) => {
                Some((*from, *to))
            }
            _ => None,
        });
        let clock = clock.standing(stands.collect(), catchup);
        let lines = self.says.iter().enumerate();
        let lines = lines.filter_map(|(line, of)| match of {
            Host::Takes(who, from, lasts) if who == name => Some((line, *from, *lasts)),
            _ => None,
        });
        let takes = Takes {
            lines: lines.collect(),
            now: self.begun,
            before: self.busy.get(name).cloned().unwrap_or_default(),
        };
        match takes.lines.is_empty() && takes.before.is_empty() {
            true => clock,
            false => clock.busy_with(takes, catchup),
        }
    }

    /// When the others go on that have stood still together with the island of this name on this clock, while that computes and
    /// has more to catch up behind it: whether they wait for that nobody has written down for a script (LAG-11).
    pub(crate) fn others_go_on(&self, name: &str, clock: &Clock) -> Vec<i128> {
        let busy = clock.busy().iter();
        busy.flat_map(|of| self.others_go_on_while(name, clock, of.tick, of.ends))
            .collect()
    }

    /// The same for this one of its ticks, where it computes until then.
    pub(crate) fn others_go_on_while(
        &self,
        name: &str,
        clock: &Clock,
        tick: Moment,
        ends: i128,
    ) -> Vec<i128> {
        let stands = self.says.iter().filter_map(|of| match of {
            Host::Stands(who, from, to) => Some((who.as_deref(), *from, *to)),
            _ => None,
        });
        let stands: Vec<(Option<&str>, i128, i128)> = stands.collect();
        let while_it_computes = |&&(who, _, to): &&(Option<&str>, i128, i128)| {
            who != Some(name) && tick.begins <= to && to < ends
        };
        let next = clock.next_after(tick.due.max(self.begun - 1));
        let ends_there = stands.iter().filter(while_it_computes);
        let go_on = ends_there.filter_map(|&(_, from, to)| {
            let stood = |&(who, begins, ends): &(Option<&str>, i128, i128)| {
                who.is_none_or(|who| who == name) && begins < to && from < ends
            };
            (next < to && stands.iter().any(stood)).then_some(to)
        });
        go_on.collect()
    }

    /// The clock of `show` as the computer keeps up with it.
    pub(crate) fn clock_of_show(&self) -> Clock {
        self.clock("show", &Clock::SHOW, CATCHUP)
    }

    /// From the first of these times to the second one it has computed nothing, or nothing of this island, as someone has
    /// measured who plays.
    pub(crate) fn stood(&mut self, who: Option<&str>, [from, to]: [i128; 2]) {
        let who = who.map(str::to_string);
        Arc::make_mut(&mut self.says).push(Host::Stands(who, from, to));
    }

    /// Whether it has stood still, or one of its islands has, at this time or behind it.
    pub(crate) fn has_stood_since(&self, time: i128) -> bool {
        let mut says = self.says.iter();
        says.any(|of| matches!(of, Host::Stands(_, _, to) if *to >= time))
    }

    /// This tick of the island of this name has computed until then, as someone has measured who plays.
    pub(crate) fn has_computed(&mut self, name: &str, tick: Moment, ends: i128) {
        let busy = Arc::make_mut(&mut self.busy);
        let of_it = busy.entry(name.to_string()).or_default();
        of_it.push(Busy::measured(tick, ends));
    }

    /// The screen of this output shows so many pictures a second from this time on, or there is none.
    pub(crate) fn shows(&mut self, output: &str, rate: Option<Rate>, now: i128) {
        Arc::make_mut(&mut self.says).push(Host::Shows(now, output.to_string(), rate));
    }

    /// The display goes on with the rate of that screen, where the text says this one (LAG-26).
    pub(crate) fn turns(&mut self, written: Option<Rate>, screen: Option<Rate>, now: i128) {
        let rate = (rate_of_the_display(written, screen), now, now);
        self.display = self.display.clone().turned(std::iter::once(rate));
    }

    /// Lets go of the times in which it stood still, or in which a tick has computed, so long ago that no tick to come is
    /// compared with them, and says whether there were any. An island can still need them for its next one, and of this name
    /// it alone where they are its own.
    pub(crate) fn forgets(
        &mut self,
        now: i128,
        needs: impl Fn(Option<&str>, [i128; 2]) -> bool,
    ) -> bool {
        let is_old =
            |who: Option<&str>, times: [i128; 2]| times[1] < now - RECENT && !needs(who, times);
        let stood = |of: &Host| match of {
            Host::Stands(who, from, to) => is_old(who.as_deref(), [*from, *to]),
            Host::Shows(..) | Host::Takes(..) => false,
        };
        let computed = |who: &str, of: &Busy| is_old(Some(who), [of.tick.begins, of.ends]);
        let has_stood = self.says.iter().any(stood);
        if has_stood {
            Arc::make_mut(&mut self.says).retain(|of| !stood(of));
        }
        let mut busy = self.busy.iter();
        let has_computed = busy.any(|(who, all)| all.iter().any(|of| computed(who, of)));
        if has_computed {
            for (who, all) in Arc::make_mut(&mut self.busy) {
                all.retain(|of| !computed(who, of));
            }
        }
        has_stood || has_computed
    }

    /// Whether a tick still computes at this time that was due before.
    pub(crate) fn computes_at(&self, now: i128) -> bool {
        let mut busy = self.busy.values().flatten();
        busy.any(|of| of.tick.due < now && now < of.ends)
    }

    /// Whether this time lies within a standstill, neither at its begin nor at its end.
    pub(crate) fn stands_at(&self, now: i128) -> bool {
        let holds = |of: &Host| matches!(of, Host::Stands(_, from, to) if *from < now && now < *to);
        self.says.iter().any(holds)
    }
}

/// How many ticks a second the display has: what the text says, or what the screen shows, or as many as without both. Where
/// the screen shows nearly a multiple of what the text says, each tick belongs to one of its pictures (LAG-21 to LAG-25).
fn rate_of_the_display(written: Option<Rate>, screen: Option<Rate>) -> Rate {
    let (Some(written), Some(screen)) = (written, screen) else {
        return written.or(screen).unwrap_or(ALONE);
    };
    // Both over one denominator.
    let (pictures, ticks) = (screen.0 * written.1, written.0 * screen.1);
    // The nearest multiple, of two the smaller one.
    let times = (2 * pictures - ticks + 2 * ticks - 1).div_euclid(2 * ticks);
    match times > 0 && 100 * (pictures - times * ticks).abs() <= pictures {
        true => lowest(screen.0, screen.1 * times),
        false => written,
    }
}

/// The fraction in its lowest terms.
fn lowest(above: i128, below: i128) -> Rate {
    let (mut a, mut b) = (above, below);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    (above / a, below / a)
}

/// The reason to stop at a number that is no rate for a clock: at one below 1 it is the denominator that is too large.
pub(crate) fn beyond(number: &str) -> &'static str {
    match number.parse().is_ok_and(|number: f64| number < 1.0) {
        true => SLOW,
        false => FAST,
    }
}

/// The rate of a screen that a line of a script says with this number; none where a clock does not count so.
pub(crate) fn rate_of_a_screen(number: &str) -> Option<Rate> {
    exactly(number).and_then(counted)
}

/// The rate that this number says, exactly as a program reads it (NUM-08 to NUM-10); none where it is too large or too small
/// for a clock.
pub(crate) fn rate_of_a_number(text: &str) -> Option<Rate> {
    if !text.contains('.') {
        return counted((text.parse().ok()?, 1));
    }
    let number: f32 = text.parse().ok()?;
    // It is this many times a power of two.
    let (many, power) = match (number.to_bits() & 0x7f_ffff, number.to_bits() >> 23) {
        (part, 0) => (part, -149),
        (_, 255..) => return None,
        (part, power) => (part | 0x80_0000, power as i32 - 150),
    };
    match u32::try_from(power) {
        Ok(power) => counted((i128::from(many).checked_mul(1i128.checked_shl(power)?)?, 1)),
        Err(_) => counted((many.into(), 1i128.checked_shl(power.unsigned_abs())?)),
    }
}

/// A number above 0 as a fraction, exactly as it stands in a line of the script; none where that has more digits than the
/// engine counts.
fn exactly(text: &str) -> Option<Rate> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    // Zeros at the end of it say nothing.
    let part = part.trim_end_matches('0');
    let below = 10i128.checked_pow(part.len().try_into().ok()?)?;
    Some(lowest(format!("{whole}{part}").parse().ok()?, below))
}

/// This fraction in its lowest terms, where a clock can count so many ticks a second.
fn counted((above, below): Rate) -> Option<Rate> {
    if above <= 0 {
        return None;
    }
    let (above, below) = lowest(above, below);
    (above <= SECOND && below <= SECOND).then_some((above, below))
}
