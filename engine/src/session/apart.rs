//! An island whose tick takes long, where a program plays: the tick goes on beside the others while they compute what
//! comes behind it, so that the show does not wait for it (LAG-29). What it sends leaves once it has ended (ISLAND-07).
//! So does `main`, and with it the device that draws: however long a picture takes, the sound goes on (LAG-10).
//!
//! Which tick has seen what it sent then hangs on how fast the computer was. So a line of a script says for how long it has
//! computed (LAG-34), wherever another tick has begun since: with it a rehearsal computes the same.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Scope;
use std::time::{Duration, Instant};

use super::hands::Hands;
use super::together::{self, Lent};
use super::trial::{HasBeenTried, Trial, Tried};
use super::{Given, Reckoned, Running, Session, Version};
use crate::compute::Glances;
use crate::device::Shows;
use crate::effect::Goal;
use crate::island::{Clock, Moment, Pulse, SECOND};
use crate::kernel::{Blocks, By};
use crate::module::without_a_mark;
use crate::pace::{Computer, seconds_between};
use crate::port::{Outside, Owner, Post};
use crate::row;

/// For how many ticks behind one that has taken long an island counts as one whose ticks take long: with one that does so
/// only now and then, the show is to wait for none of these.
const LATELY: u64 = 60;

/// How much later than another one is due a tick of `main` ends that makes way for a version: a line of a script can say one
/// of the times up to then.
const SHORT: i128 = SECOND / 100_000;

/// How much longer than one of another island a tick of `main` has to take for that: see [`Blocks::apart`].
const OF_MAIN: u32 = 4;

/// A tick that has ended beside the others.
struct Back<'s> {
    /// Which hand has computed it.
    hand: usize,
    /// The island as the tick has left it, and what the tick has read.
    island: Running,
    post: Post,
    given: together::Given,
    /// How long it has taken since it was begun, also until a hand was free for it.
    lasted: Duration,
    /// What has computed it: with `main` goes the device.
    by: By<'s>,
    /// What came of the trial that has gone with it.
    tried: Option<Tried>,
}

/// The ticks that go on beside the others.
pub(super) struct Apart<'s, 'e> {
    hands: Hands<'s, 'e>,
    /// How many of them each hand has still to compute.
    todo: Vec<usize>,
    says: Sender<Back<'s>>,
    said: Receiver<Back<'s>>,
    /// Those that have ended and are not taken back yet.
    back: Vec<Back<'s>>,
    /// What goes with the next one of `main`, and what came of that.
    trial: Option<Trial<'s>>,
    tried: Option<Tried>,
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
            trial: None,
            tried: None,
        }
    }

    /// Lets this trial go with the next tick of `main` that goes on beside the others.
    pub(super) fn tries(&mut self, trial: Trial<'s>) {
        self.trial = Some(trial);
    }

    /// What came of it, once.
    pub(super) fn tried(&mut self) -> Option<Tried> {
        self.tried.take()
    }

    /// Waits for the ticks of this run that still compute. Nobody wants to know any more what they give, only the device
    /// comes back.
    pub(super) fn lets_go(&mut self, run: &Session, by: &mut By<'s>) {
        let mut away = run.running.iter().filter(|of| of.away.is_some()).count();
        while away > 0 {
            self.hears(true);
            for back in self.back.drain(..) {
                away -= 1;
                if back.island.owner == Owner::Main {
                    *by = back.by;
                }
            }
        }
    }

    /// The next tick of this island begins and goes on beside the others.
    pub(super) fn takes(
        &mut self,
        (version, looks): (Lent<'s, 's>, bool),
        run: u64,
        island: &mut Running,
        post: &mut Post,
        by: &mut By<'s>,
    ) {
        let blocks = by.on_the_cpu();
        // `main` has a hand of its own: only that keeps the memory of its long rows, and no other island is to wait for a
        // picture (LAG-10). The others leave one processor for those who do not wait.
        self.todo.resize(blocks.threads.max(2), 0);
        let hands = self.todo.iter().enumerate().skip(1);
        let hand = match island.owner {
            Owner::Main => 0,
            _ => hands.min_by_key(|of| of.1).expect("there is one").0,
        };
        self.todo[hand] += 1;
        let mut by = match island.owner {
            Owner::Main => std::mem::replace(by, By::Cpu(blocks)),
            _ => By::Cpu(blocks),
        };
        // Until it is back nobody can look into it.
        island.seen = looks.then(|| island.is_seen(&version));
        let reads = post.for_a_tick(island.owner, &island.reads());
        let begun = island.begins(post);
        let mut there = island.as_it_leaves();
        island.away = Some(begun.clone());
        let trial = match island.owner {
            Owner::Main => self.trial.take(),
            _ => None,
        };
        let (says, since) = (self.says.clone(), Instant::now());
        let work = move || {
            let tick = || there.reckons(&version, run, &begun, &reads, by.again(), true);
            let given = together::given_by(tick);
            row::a_tick_is_over();
            drop(version);
            let tried = trial.map(|trial| {
                let tried = trial.goes(&mut by);
                row::a_tick_is_over();
                tried
            });
            // Where the program does not play any more nobody waits for it.
            let _ = says.send(Back {
                hand,
                island: there,
                post: reads,
                given,
                lasted: since.elapsed(),
                by,
                tried,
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

    /// Waits at most for so long until the tick of `main` has ended that goes on beside the others, and says whether it has.
    pub(super) fn has_main_within(&mut self, at_most: Duration) -> bool {
        let until = Instant::now() + at_most;
        let is_main = |of: &Back<'_>| of.island.owner == Owner::Main;
        loop {
            self.hears(false);
            if self.back.iter().any(is_main) {
                return true;
            }
            let left = until.saturating_duration_since(Instant::now());
            let Ok(back) = self.said.recv_timeout(left) else {
                return false;
            };
            self.todo[back.hand] -= 1;
            self.back.push(back);
        }
    }
}

impl Running {
    /// What of it computes a tick that goes on beside the others: its state goes with that.
    fn as_it_leaves(&mut self) -> Running {
        // Someone looks as before, until they say otherwise: it can be back before anyone asks them again.
        let anew = self.glances.as_ref().map(Glances::anew);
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
            rests: self.rests,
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
            glances: std::mem::replace(&mut self.glances, anew),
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

    /// It has computed a tick: whether that has taken so long that the next ones are to go on beside the others.
    pub(super) fn is_long_on(&mut self, Blocks { threads, apart, .. }: Blocks) {
        let least = match self.owner {
            Owner::Main => apart.saturating_mul(OF_MAIN),
            _ => apart,
        };
        if threads > 1 && self.takes >= least {
            self.long = LATELY;
        }
    }

    /// Whether one of its last ticks has taken long.
    fn has_taken_long(&self) -> bool {
        self.long > 0
    }

    /// Whether its next tick is to go on beside the others, as one of its last ones has taken long. A line of a script means
    /// the first tick from a tick of `show` on that none before it means (LAG-34), so there must be none between the two
    /// that no line tells of; and no script can say who waits where several have stood still at once and this one still has
    /// to catch up with that (LAG-11).
    pub(super) fn is_to_leave(&self, computer: &Computer) -> bool {
        self.has_taken_long() && self.could_leave(computer)
    }

    /// The same however long the last ones have taken.
    fn could_leave(&self, computer: &Computer) -> bool {
        if !self.can_leave || self.away.is_some() {
            return false;
        }
        let (clock, now) = (self.pulse.clock(), self.pulse.moment());
        let of_show = Clock::SHOW.time(tick_of_show(now.begins));
        // That it has ended is noticed with the next tick of `show`: one with a quicker clock would fall behind. For the end
        // of one of `main` someone waits.
        let is_slow = self.owner == Owner::Main || clock.rate <= Clock::SHOW.rate * clock.step;
        let is_told = self.quiet.is_none_or(|quiet| quiet < of_show);
        let others = || computer.others_go_on_while(&self.name, clock, now, i128::MAX);
        is_slow && is_told && others().is_empty()
    }
}

impl Version<'_> {
    /// Whether the ticks of this island can go on beside the others: in a block each reads what the one before has sent, sound
    /// comes in its order, and what an island reads that goes on over a restart is written down behind each tick. Of `main` see
    /// [`Session::lets_main_go`].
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

    /// Whether the next ticks of `main` that take long do so, too, and whether another version waits for a tick of `main`
    /// behind which nobody has begun one yet (LAG-12).
    pub(super) fn lets_main_go(&mut self, does: bool, makes_way: bool) {
        self.makes_way = makes_way;
        self.stays &= makes_way;
        let does = does && !self.stays;
        let mut islands = self.running.iter_mut();
        let main = islands.find(|of| of.owner == Owner::Main);
        main.expect("main runs").can_leave = does;
    }

    /// Whether a tick of `main` begins now that can go on beside the others.
    pub(super) fn could_let_main_go(&self, now: Moment) -> bool {
        let main = self.main();
        main.moment() == now && main.could_leave(&self.computer)
    }

    /// The next tick of `main` goes on beside the others, however long the last ones have taken.
    pub(super) fn has_main_go(&mut self) {
        self.takes_long(|of| of.owner == Owner::Main, 1);
    }

    /// The next ticks of these islands go on beside the others where they can, at least so many.
    fn takes_long(&mut self, these: impl Fn(&Running) -> bool, ticks: u64) {
        for island in self.running.iter_mut().filter(|of| these(of)) {
            island.long = island.long.max(ticks);
        }
    }

    /// How many ticks each island has begun.
    pub(super) fn begun(&self) -> Vec<u64> {
        let islands = self.running.iter();
        islands.map(|of| of.pulse.begun()).collect()
    }

    /// The islands that have computed since each had begun so many.
    pub(super) fn have_been_tried(&self, before: &[u64]) -> Vec<HasBeenTried> {
        let islands = self.running.iter().zip(before);
        let tried = islands.filter(|(of, before)| of.pulse.begun() > **before);
        let tried = tried.map(|(of, _)| HasBeenTried {
            name: of.name.clone(),
            takes_long: of.has_taken_long(),
        });
        tried.collect()
    }

    /// These islands have been tried in the version that this run goes on with. Where the engine stops at the first tick of
    /// another one, that version is not to come, so all wait for that.
    pub(super) fn has_been_tried(&mut self, version: &Version<'_>, islands: &[HasBeenTried]) {
        self.waits_for_none(version);
        self.lets_main_go(true, false);
        for island in &mut self.running {
            match islands.iter().find(|of| of.name == island.name) {
                None => island.can_leave = false,
                Some(of) if of.takes_long => island.long = island.long.max(LATELY),
                Some(_) => {}
            }
        }
    }

    /// When the tick of `show` begins behind the one with which the next of `main` does.
    pub(super) fn the_next_of_show_behind_main(&self) -> i128 {
        Clock::SHOW.due(tick_of_show(self.main().moment().begins) + 1)
    }

    /// Whether a tick still computes beside the others.
    pub(super) fn is_any_away(&self) -> bool {
        self.running.iter().any(|of| of.away.is_some())
    }

    /// The same for one of `main`.
    pub(super) fn is_main_away(&self) -> bool {
        self.main().away.is_some()
    }

    /// Takes back each island whose tick has ended beside the others, and what that has sent goes on its way, while the
    /// ticks compute that begin `until` then; where someone waits for one, there is no such time, and it is at least one.
    /// Each has computed for as long as it took, but until behind every tick that has begun since, which did not see what
    /// it sends, and until before the next one. What it sends to a device is behind what others have sent there since, for
    /// of those that leave at one time the first is the one of the island with the first name (ISLAND-04). Where one of
    /// `main` sends nothing, no other tick makes a difference, and it is only behind the last one of `show`: so the next
    /// picture does not wait for those that the others have computed ahead. That one then goes on beside them, too, for
    /// what it sends they have not seen either. Where nobody has noticed that it took long, it is as if it had taken no
    /// time (LAG-29): so where only `show` has computed since, nothing goes to a device, and the next tick of the island is
    /// still to come.
    pub(super) fn welcomes<'s>(
        &mut self,
        version: &Version<'_>,
        apart: &mut Apart<'s, '_>,
        given: &mut Given,
        until: Option<i128>,
        by: &mut By<'s>,
    ) -> Result<(), &'static str> {
        let waits = until.is_none();
        apart.hears(waits && self.is_any_away());
        loop {
            let next = self.next_before(None).map(|next| next.begins);
            // Those that begin at the time of the last one do so first, unless nobody computes them before this has ended.
            let latest = self.last;
            let last = latest.max(self.went.map(|went| went.0));
            if !waits && next <= last.map(|last| last.begins) {
                return Ok(());
            }
            let place = |of: &Back| {
                let mut islands = self.running.iter();
                islands.position(|island| island.owner == of.island.owner)
            };
            // Each picture is told by itself, with what there is to see behind it.
            let is_next =
                |of: &Back<'_>| waits || of.island.owner != Owner::Main || given.ticks.is_empty();
            let all = apart.back.iter().enumerate();
            let all = all.filter(|(_, of)| is_next(of));
            let Some((first, _)) = all.min_by_key(|(_, of)| place(of)) else {
                return Ok(());
            };
            let place = place(&apart.back[first]).expect("it has left for a tick");
            let back = apart.back.swap_remove(first);
            let island = &mut self.running[place];
            let mut begun = island.away.take().expect("it has left for a tick");
            island.takes_back(version, back.island);
            self.post.takes_back(island.owner, back.post);
            let is_main = island.owner == Owner::Main;
            if is_main {
                *by = back.by;
            }
            let makes_way = is_main && (self.makes_way || back.tried.is_some());
            apart.tried = back.tried.or(apart.tried.take());
            self.is_measured(by.again());
            let island = &mut self.running[place];
            let tick = Moment {
                begins: begun.begins,
                due: begun.leaves.due,
            };
            let reckoned = back.given.as_ref().ok().and_then(|of| of.as_ref().ok());
            let outside = &version.scoped.outside;
            let goes_out = reckoned.is_some_and(|of| of.goes_out(outside));
            let is_silent = is_main
                && reckoned.is_some_and(|of| of.is_silent(outside))
                && island.has_taken_long()
                && island.can_leave
                && !self.computer.has_stood_since(tick.begins);
            // What it shows is black as long as `Panic` is on when it ends (CUE-49).
            let is_seen = goes_out || is_main && self.show.has_panicked_since(tick);
            let is_noticed =
                |last: &Moment| self.read > Some(tick) || is_seen || island.pulse.moment() < *last;
            let last = latest.filter(|last| *last > tick && is_noticed(last));
            // The others have stood still while it computed: then it has not kept up either, and shows only its last picture
            // (LAG-08).
            let has_stood = is_main && self.computer.has_stood_since(tick.begins);
            let last = last.or(latest.filter(|_| has_stood));
            // Where its next one begins in the same tick of `show`, that can go on beside the others only if a line tells of this
            // one, too.
            let of_show = |of: Moment| tick_of_show(of.begins);
            let is_followed = island.can_leave
                && island.has_taken_long()
                && of_show(island.pulse.moment()) == of_show(tick);
            let last = last.or(is_followed.then_some(tick));
            let went = self.went.filter(|went| goes_out && *went > (tick, place));
            if let Some(last) = last.max(went.map(|went| went.0)) {
                let behind = match is_silent {
                    true => tick.begins,
                    false => last.begins,
                };
                // Where the others have stood still since, nobody has noticed before the end of that.
                let shows = self.show.moment().begins;
                let behind = match is_main {
                    true => behind.max(shows - Clock::SHOW.due(1)),
                    false => behind,
                };
                let least = behind + 1 - tick.begins;
                let most = match next {
                    Some(next) if next > last.begins && !is_silent => next - 1 - tick.begins,
                    _ if is_main => shows - 1 - tick.begins,
                    // Another one is behind, and what that sends is to leave as near to its time as it can.
                    _ => least,
                };
                let most = most.max(least);
                // Where another version waits, it goes on until the first one is due that is behind all that the others compute
                // now: with that the version comes, and nobody waits for the picture before it.
                let way = makes_way.then(|| way_for_another(&island.pulse, until.unwrap_or(shows)));
                // Others can still send something to a device before that, and it is to come there in its order (ISLAND-04).
                let way = way.filter(|_| !reckoned.is_some_and(|of| of.sends_messages(outside)));
                if makes_way && way.is_none() {
                    (self.stays, island.can_leave) = (true, false);
                }
                let [least, most] = match way {
                    Some(due) => [due, due + SHORT].map(|ends| ends - tick.begins),
                    None => [least, most],
                };
                let lasted = i128::try_from(back.lasted.as_micros()).unwrap_or(i128::MAX);
                let lasted = lasted.saturating_mul(SECOND / 1_000_000);
                let (seconds, lasted) = seconds_between([least, most], lasted);
                let ends = tick.begins + lasted;
                self.computer.has_computed(&island.name, tick, ends);
                island.keeps_up(version, &self.computer);
                island.quiet = None;
                if let Some(due) = way {
                    island.leaves_out(due);
                }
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
            let is_dark = self.show.is_dark_at(begun.leaves.begins, version);
            let does = island.tells(version, self.number, &begun, reckoned, out, is_dark)?;
            if is_main {
                given.ticks.push(does);
                given.lie.push([tick.begins, island.moment().begins]);
                row::a_tick_is_over();
            }
        }
    }
}

/// When the first tick of `main` is due that is not due before this tick of `show`, and that begins with one of `show` where
/// it begins a little later than it is due.
fn way_for_another(main: &Pulse, shows: i128) -> i128 {
    let clock = main.clock();
    let first = clock.first_from(shows).max(main.begun());
    let mut due = (first..).map(|k| clock.due(k));
    let is_one = |due: &i128| tick_of_show(*due) == tick_of_show(due + SHORT);
    due.find(is_one).expect("ticks of `show` last longer")
}

impl Reckoned {
    /// Whether it sends something to a device that takes messages.
    fn sends_messages(&self, outside: &Outside) -> bool {
        let (_, sent, _) = &self.of;
        let takes = |sink: usize| matches!(outside.sinks[sink].shows, Shows::Messages(_));
        sent.iter().any(|(goal, _)| match *goal {
            Goal::Main(output) | Goal::Own(output) => outside.outputs[output].to.is_some_and(takes),
            Goal::Shown(sink) | Goal::Told(sink) => takes(sink),
            Goal::Stored(_) | Goal::None => false,
        })
    }

    /// Whether nobody but who sees its pictures can say when it has ended: it sends nothing to an island or to another
    /// device, and saves nothing.
    fn is_silent(&self, outside: &Outside) -> bool {
        let (_, sent, _) = &self.of;
        sent.iter().all(|(goal, _)| match *goal {
            Goal::Shown(sink) => outside.sinks[sink].shows == Shows::Picture,
            Goal::Main(_) | Goal::Own(_) | Goal::Told(_) | Goal::Stored(_) => false,
            Goal::None => true,
        })
    }
}
