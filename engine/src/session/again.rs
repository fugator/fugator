//! The ticks that the islands that go on over a restart have computed behind the last snapshot: the next start computes them
//! once more with what they have read (STORE-22), to the same bit, and executes nothing of them (STORE-27).

use super::left::{Rest, Stands};
use super::{Session, Version, turn};
use crate::bytes::{In, InBytes, Out, in_bytes};
use crate::civil::Setting;
use crate::island::Clock;
use crate::journal::{Journal, Reads, Row, Writes};
use crate::kept::Saved;
use crate::kernel::By;
use crate::light::Lights;
use crate::pace::{Computer, Rate};
use crate::play::Snapshot;
use crate::port::Owner;

/// From this time on the screen of the display shows so many pictures a second, or there is none.
pub(super) type Screen = (i128, Option<Rate>);

/// What stands above the rows of a tick of `show`.
pub(super) struct Heading {
    /// From when to when the computer stood still before it.
    pub(super) stood: Option<[i128; 2]>,
    /// From when on the screen shows so many pictures a second, or none, where that has changed.
    pub(super) shows: Option<Screen>,
    /// The tick of `show` that comes next.
    pub(super) k: u64,
    /// How the wall clock is set, where that has changed.
    pub(super) clock: Option<Setting>,
    /// What was saved in the tick.
    pub(super) saved: Vec<Saved>,
}
in_bytes!(Heading {
    stood,
    shows,
    k,
    clock,
    saved
});

impl Heading {
    /// It and what has been written since the last time; or why nothing of that can be said.
    pub(super) fn above(&self, writes: &mut Writes) -> Result<Vec<u8>, &'static str> {
        let rows = writes.takes()?;
        let mut out = Out::default();
        self.puts(&mut out)?;
        out.bytes.extend(rows);
        Ok(out.bytes)
    }
}

/// What a run has saved shortly before it broke off, in its order.
pub(super) fn saved(left: &Snapshot) -> Vec<Saved> {
    let mut saved = Session::saved(&left.state).unwrap_or_default();
    let ticks = left.journal.iter();
    let headings = ticks.map_while(|tick| Heading::takes(&mut In::of(tick, Vec::new())));
    saved.extend(headings.flat_map(|heading| heading.saved));
    saved
}

impl Version<'_> {
    /// Where these islands of a run and its wall clock stand after the ticks that its journal tells of, and when they go on;
    /// none where one of them asks for something that does not stand there.
    pub(super) fn computes_again(
        &self,
        Stands {
            run,
            at,
            clock,
            display,
        }: Stands,
        rests: Vec<Rest>,
        journal: &[Vec<u8>],
        mut by: By<'_>,
    ) -> Option<(Vec<Rest>, Stands)> {
        let computer = Computer::with_display(display);
        let mut session = Session::begin(self, run, at, true, &computer).ok()?;
        // The screen shows what it has shown in that run.
        session.computer = computer;
        session.keeps_up(self);
        session.takes_up(rests)?;
        let Session {
            running,
            post,
            computer,
            ..
        } = &mut session;
        *post.book.journal() = Journal::Read(Reads::default());
        post.clock = clock;
        let mut lights = Lights::default();
        let mut next = Clock::SHOW.first_from(at);
        for tick in journal {
            let mut from = self.reads(tick);
            let heading = Heading::takes(&mut from)?;
            if let Some(times) = heading.stood {
                computer.stood(times);
                next = Clock::SHOW.first_from(times[1] + 1) - 1;
            }
            if let Some((now, screen)) = heading.shows {
                computer.turns(self.rate(), screen, now);
            }
            if heading.stood.is_some() || heading.shows.is_some() {
                let islands = running.iter_mut().filter(|island| island.resumed);
                islands.for_each(|island| island.keeps_up(self, computer));
            }
            // What stands behind a tick that is missing does not follow.
            if heading.k != next + 1 {
                break;
            }
            next = heading.k;
            post.clock = heading.clock.or(post.clock.take());
            for row in Row::all(&mut from)? {
                let mut islands = running.iter_mut().filter(|island| island.resumed);
                let island = islands.find(|island| island.owner == Owner::Island(row.island))?;
                let (ticks, mut row) = (row.ticks, Some(row));
                for k in 1..=ticks {
                    if k == ticks {
                        row.take().into_iter().for_each(|row| post.book.tells(row));
                    }
                    let around = (&mut *post, &mut lights, None);
                    turn(self, run, island, around, by.again(), false).ok()?;
                }
            }
            if post.book.lacks() {
                return None;
            }
            post.keeps_the_last();
        }
        let islands = running.iter().filter(|island| island.resumed);
        let rests = islands.map(|island| Rest::of(island, post, self));
        let rests = rests.collect();
        let stands = Stands {
            run,
            at: Clock::SHOW.due(next),
            clock: post.clock.take(),
            display: computer.display(),
        };
        Some((rests, stands))
    }
}
