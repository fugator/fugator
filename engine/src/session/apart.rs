//! An island whose tick takes long, where a program plays: the tick goes on beside the others while they compute what
//! comes behind it, so that the show does not wait for it (LAG-29). What it sends leaves once it has ended (ISLAND-07).
//!
//! Which tick has seen what it sent then hangs on how fast the computer was. So a line of a script says for how long it has
//! computed (LAG-34), wherever another tick has begun since: with it a rehearsal computes the same.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Scope;
use std::time::{Duration, Instant};

use super::hands::Hands;
use super::together::{self, Lent};
use super::{Given, Reckoned, Running, Session, Version};
use crate::island::{Clock, Moment, SECOND};
use crate::kernel::{Blocks, By};
use crate::module::without_a_mark;
use crate::pace::{Computer, seconds_between};
use crate::port::{Owner, Post};
use crate::row;

/// For how many ticks behind one that has taken long an island counts as one whose ticks take long: with one that does so
/// only now and then, the show is to wait for none of these.
const LATELY: u64 = 60;

/// A tick that has ended beside the others.
struct Back {
    /// Which hand has computed it.
    hand: usize,
    /// The island as the tick has left it, and what the tick has read.
    island: Running,
    post: Post,
    given: together::Given,
    /// How long it has taken since it was begun, also until a hand was free for it.
    lasted: Duration,
}

/// The ticks that go on beside the others.
pub(super) struct Apart<'s, 'e> {
    hands: Hands<'s, 'e>,
    /// How many of them each hand has still to compute.
    todo: Vec<usize>,
    says: Sender<Back>,
    said: Receiver<Back>,
    /// Those that have ended and are not taken back yet.
    back: Vec<Back>,
}

impl<'s, 'e> Apart<'s, 'e> {
    pub(super) fn new(scope: &'s Scope<'s, 'e>) -> Self {
        let (says, said) = channel();
        Apart {
            hands: Hands::new(scope),
            todo: Vec::new(),
            says,
            said,
            back: Vec::new(),
        }
    }

    /// The next tick of this island begins and goes on beside the others.
    pub(super) fn takes(
        &mut self,
        (version, looks): (Lent<'s, 's>, bool),
        run: u64,
        island: &mut Running,
        post: &mut Post,
        blocks: Blocks,
    ) {
        // One processor stays for those who do not wait.
        self.todo.resize(blocks.threads.max(2) - 1, 0);
        let hands = self.todo.iter().enumerate();
        let (hand, _) = hands.min_by_key(|of| of.1).expect("there is one");
        self.todo[hand] += 1;
        // Until it is back nobody can look into it.
        island.seen = looks.then(|| island.is_seen(&version));
        let reads = post.for_a_tick(&island.reads());
        let begun = island.begins(post);
        let mut there = island.as_it_leaves();
        island.away = Some(begun);
        let (says, since) = (self.says.clone(), Instant::now());
        let work = move || {
            let tick = || there.reckons(&version, run, &begun, &reads, By::Cpu(blocks), true);
            let given = together::given_by(tick);
            row::a_tick_is_over();
            drop(version);
            // Where the program does not play any more nobody waits for it.
            let _ = says.send(Back {
                hand,
                island: there,
                post: reads,
                given,
                lasted: since.elapsed(),
            });
        };
        self.hands.does(hand, Box::new(work));
    }

    /// Hears of all that have ended; where there is none and someone waits for one, that is the next one that ends.
    fn hears(&mut self, waits: bool) {
        let first = (waits && self.back.is_empty()).then(|| self.said.recv().ok());
        for back in first.flatten().into_iter().chain(self.said.try_iter()) {
            self.todo[back.hand] -= 1;
            self.back.push(back);
        }
    }
}

impl Running {
    /// What of it computes a tick that goes on beside the others: its state goes with that.
    fn as_it_leaves(&mut self) -> Running {
        Running {
            owner: self.owner,
            name: self.name.clone(),
            pulse: self.pulse.clone(),
            samples: self.samples,
            exact: self.exact,
            limit: self.limit,
            roots: self.roots.clone(),
            last: self.last,
            ticks: self.ticks,
            resumed: self.resumed,
            lags: std::mem::take(&mut self.lags),
            takes: self.takes,
            can_leave: self.can_leave,
            long: self.long,
            quiet: self.quiet,
            away: None,
            seen: None,
            looked: Vec::new(),
            told: None,
            timed: Vec::new(),
            before: self.before.clone(),
            cells: std::mem::take(&mut self.cells),
            ways: std::mem::take(&mut self.ways),
            glances: self.glances.take(),
            is_looked_at: std::mem::take(&mut self.is_looked_at),
            was_looked_at: self.was_looked_at,
            costs: self.costs.take(),
            is_measured_from: self.is_measured_from,
        }
    }

    /// The tick has ended, and what computed it is one with the island again. Where that was looked at or measured, this is
    /// the time to say so: the next tick may be on its way before anyone asks.
    fn takes_back(&mut self, version: &Version<'_>, of: Running) {
        (self.cells, self.ways, self.seen) = (of.cells, of.ways, None);
        (self.takes, self.long) = (of.takes, of.long);
        // Whether someone looks, and how, may have changed since, and they may have asked for the next one.
        self.glances = match (self.glances.take(), of.glances) {
            (Some(anew), Some(of)) if anew.is_like(&of) => Some(of),
            (anew, _) => anew,
        };
        self.is_looked_at |= of.is_looked_at;
        self.was_looked_at = of.was_looked_at;
        if self.was_looked_at {
            self.looked = self.looks_like(version);
        }
        self.costs = of.costs;
        let timed = std::mem::take(&mut self.timed);
        if let Some(costs) = &self.costs {
            costs.hears(&timed);
            if costs.has_measured() {
                self.told = self.costs();
            }
        }
    }

    /// Whether its next tick is to go on beside the others, as one of its last ones has taken long. A line of a script means
    /// the first tick from a tick of `show` on that none before it means (LAG-34), so there must be none between the two
    /// that no line tells of; and no script can say who waits where several have stood still at once and this one still has
    /// to catch up with that (LAG-11).
    pub(super) fn is_to_leave(&self, computer: &Computer) -> bool {
        let is_long = self.long.is_some_and(|at| self.ticks <= at + LATELY);
        if !self.can_leave || !is_long || self.away.is_some() {
            return false;
        }
        let (clock, now) = (self.pulse.clock(), self.pulse.moment());
        let of_show = Clock::SHOW.time(tick_of_show(now.begins));
        // That it has ended is noticed with the next tick of `show`: one with a quicker clock would fall behind.
        let is_slow = clock.rate <= Clock::SHOW.rate * clock.step;
        let is_told = self.quiet.is_none_or(|quiet| quiet < of_show);
        let others = || computer.others_go_on_while(&self.name, clock, now, i128::MAX);
        is_slow && is_told && others().is_empty()
    }
}

impl Version<'_> {
    /// Whether the ticks of this island can go on beside the others: `main` computes with the device, in a block each reads
    /// what the one before has sent, sound comes in its order, and what an island reads that goes on over a restart is
    /// written down behind each tick.
    fn can_leave(&self, owner: Owner) -> bool {
        let Owner::Island(k) = owner else {
            return false;
        };
        let outside = &self.scoped.outside;
        let island = &outside.islands[k];
        let sounds = outside.sounds.iter().any(|of| of.by == owner);
        let resumes = self.to_resume().any(|name| name == island.name);
        !island.samples && island.clock.block() == 1 && !sounds && !resumes
    }
}

/// The last tick of `show` that is due at this time or before.
fn tick_of_show(time: i128) -> u64 {
    Clock::SHOW.first_from(time + 1) - 1
}

impl Session {
    /// From now on ticks that take long go on beside the others.
    pub(super) fn waits_for_none(&mut self, version: &Version<'_>) {
        for island in &mut self.running {
            island.can_leave = version.can_leave(island.owner);
        }
    }

    /// Whether a tick still computes beside the others.
    pub(super) fn is_any_away(&self) -> bool {
        self.running.iter().any(|of| of.away.is_some())
    }

    /// Takes back each island whose tick has ended beside the others, and what that has sent goes on its way; where someone
    /// waits for one, at least one. Each has computed for as long as it took, but until behind every tick that has begun
    /// since, which did not see what it sends, and until before the next one. What it sends to a device is behind what others
    /// have sent there since, for of those that leave at one time the first is the one of the island with the first name
    /// (ISLAND-04). Where nobody has noticed that it took long, it is as if it had taken no time (LAG-29): so where only
    /// `show` has computed since, nothing goes to a device, and the next tick of the island is still to come.
    pub(super) fn welcomes(
        &mut self,
        version: &Version<'_>,
        apart: &mut Apart<'_, '_>,
        given: &mut Given,
        waits: bool,
    ) -> Result<(), &'static str> {
        apart.hears(waits && self.is_any_away());
        loop {
            let next = self.next_before(None).map(|next| next.begins);
            // Those that begin at the time of the last one do so first, unless nobody computes them before this has ended.
            let last = self.last.max(self.went.map(|went| went.0));
            if !waits && next <= last.map(|last| last.begins) {
                return Ok(());
            }
            let place = |of: &Back| {
                let mut islands = self.running.iter();
                islands.position(|island| island.owner == of.island.owner)
            };
            let all = apart.back.iter().enumerate();
            let Some((first, _)) = all.min_by_key(|(_, of)| place(of)) else {
                return Ok(());
            };
            let place = place(&apart.back[first]).expect("it has left for a tick");
            let back = apart.back.swap_remove(first);
            let island = &mut self.running[place];
            let mut begun = island.away.take().expect("it has left for a tick");
            island.takes_back(version, back.island);
            self.is_measured(By::of(None));
            let island = &mut self.running[place];
            self.post.takes_back(back.post);
            let tick = Moment {
                begins: begun.begins,
                due: begun.leaves.due,
            };
            let goes_out = |of: &Reckoned| of.goes_out(&version.scoped.outside);
            let goes_out = matches!(&back.given, Ok(Ok(reckoned)) if goes_out(reckoned));
            let is_noticed =
                |last: &Moment| self.read > Some(tick) || goes_out || island.pulse.moment() < *last;
            let last = self.last.filter(|last| *last > tick && is_noticed(last));
            let went = self.went.filter(|went| goes_out && *went > (tick, place));
            if let Some(last) = last.max(went.map(|went| went.0)) {
                let least = last.begins + 1 - tick.begins;
                let most = match next {
                    Some(next) if next > last.begins => (next - 1 - tick.begins).max(least),
                    _ => least + SECOND,
                };
                let lasted = i128::try_from(back.lasted.as_micros()).unwrap_or(i128::MAX);
                let lasted = lasted.saturating_mul(SECOND / 1_000_000);
                let (seconds, lasted) = seconds_between([least, most], lasted);
                let ends = tick.begins + lasted;
                self.computer.has_computed(&island.name, tick, ends);
                island.keeps_up(version, &self.computer);
                island.quiet = None;
                begun.leaves.begins = ends;
                let line = format!("{} :takes {seconds}", without_a_mark(&island.name));
                self.lines.push((tick_of_show(tick.begins), line));
            }
            if goes_out {
                self.went = self.went.max(Some((begun.leaves, place)));
            }
            let reckoned = back
                .given
                .unwrap_or_else(|fault| std::panic::resume_unwind(fault))?;
            let out = given.out.as_mut().map(|out| (&mut self.sounds, out));
            let out = (&mut self.post, &mut self.lights, out);
            island.tells(
                version,
                self.number,
                &begun,
                reckoned,
                out,
                self.show.is_dark(),
            )?;
        }
    }
}
