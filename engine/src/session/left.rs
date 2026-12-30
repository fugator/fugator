//! What the islands that go on over a restart (STORE-22, STORE-24) leave to the next start of the program, and the run that
//! goes on after it (STORE-23). It is written as bytes, for a rehearsal with a line `;; === restart k`, too: so that shows
//! the same as a program that plays, stops and begins again.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

use super::{Running, Session, TIME_VALUES, Version};
use crate::bytes::{In, InBytes, Out, Puts, in_bytes, puts_all};
use crate::civil::Setting;
use crate::compute::Cells;
use crate::earlier::Before;
use crate::island::{Clock, Display};
use crate::kept::Saved;
use crate::kernel::By;
use crate::module::Called;
use crate::pace::{Computer, Rate};
use crate::play::Snapshot;
use crate::port::{Outside, Owner, Post};
use crate::source::Show;
use crate::{Size, Value};

/// Within how many ticks of `main` all islands have to begin together, or none goes on: two seconds. What the others compute
/// until then goes out at once, as if the program had stopped that much later.
const FAR: u64 = 60 * 2;

/// Why a program does not go on.
const OTHER_SIZE: &str = "its picture had another size";
const BROKEN: &str = "what was left cannot be read";
/// The same where a run could not leave the state of an island ([`Left::unkept`]).
pub(super) const UNKEPT: &str = "the run before could not keep it";
/// Where the ticks of an island that begins anew lie no sentence says (#1048).
pub(super) const NOT_TOGETHER: &str =
    "no island beside it has a tick together with `main` within two seconds";

in_bytes!(Size: 0 Of(width, height), 1 Without, 2 Unknown);

/// What stands before all islands: the size, how the run stands, and what it calls what wandered from one module to another
/// ([`Called`]). Behind it stands what was saved not long ago ([`Saved`]).
type Head = ((Size, Stands), [BTreeMap<String, String>; 2]);

/// How a run stands beside its islands.
#[derive(Clone)]
pub(super) struct Stands {
    /// Its number.
    pub(super) run: u64,
    /// The time before which every tick that begins is computed.
    pub(super) at: i128,
    /// How the wall clock was set last.
    pub(super) clock: Option<Setting>,
    /// Where the ticks of its display lie, which another version may have changed (LAG-26).
    pub(super) display: Display,
}
in_bytes!(Stands {
    run,
    at,
    clock,
    display
});

/// An island as the run before has left it.
#[derive(Clone)]
pub(super) struct Rest {
    name: String,
    /// How many of its ticks have begun, and how many it has computed.
    begun: u64,
    ticks: u64,
    /// The time of the last one of them.
    last: Option<i128>,
    /// What went out last at each of its outputs for values (PORT-53).
    went: Vec<(usize, Value)>,
    cells: Cells,
}

/// What a run leaves that stops now.
pub(super) struct Left<'s> {
    pub(super) state: Vec<u8>,
    /// The numbers of the islands whose state stands there.
    pub(super) islands: HashSet<usize>,
    /// The islands whose state the engine does not keep, each with the reason: they begin anew.
    pub(super) unkept: Vec<(&'s str, &'static str)>,
}

/// The run of a version that goes on after what is left.
pub(super) struct GoesOn {
    pub(super) session: Session,
    /// The names of the islands that go on, and of those that should and were not kept.
    pub(super) islands: Vec<String>,
    pub(super) unkept: Vec<String>,
}

impl Running {
    /// Puts down what it needs to go on as if it had not stopped.
    fn puts(&self, post: &Post, outside: &Outside, out: &mut Out) -> Puts {
        self.name.puts(out)?;
        self.pulse.begun().puts(out)?;
        self.ticks.puts(out)?;
        self.last.puts(out)?;
        let went: Vec<_> = post.went_out(outside, self.owner).collect();
        went.len().puts(out)?;
        for (output, value) in went {
            output.puts(out)?;
            value.puts(out)?;
        }
        self.cells.puts(out)
    }

    /// The same behind these bytes; nothing where the engine does not keep it.
    fn puts_behind(&self, post: &Post, outside: &Outside, bytes: &mut Vec<u8>) -> Puts {
        let begin = bytes.len();
        let mut out = Out::behind(std::mem::take(bytes));
        let puts = self.puts(post, outside, &mut out);
        *bytes = out.bytes;
        if puts.is_err() {
            bytes.truncate(begin);
        }
        puts
    }

    fn resumes(&self, version: &Version<'_>) -> bool {
        match self.owner {
            Owner::Island(k) => version.scoped.outside.islands[k].resumes(&version.tree),
            _ => false,
        }
    }
}

impl Rest {
    fn takes(from: &mut In<'_>) -> Option<Rest> {
        Some(Rest {
            name: InBytes::takes(from)?,
            begun: InBytes::takes(from)?,
            ticks: InBytes::takes(from)?,
            last: InBytes::takes(from)?,
            went: InBytes::takes(from)?,
            cells: InBytes::takes(from)?,
        })
    }

    /// What this island leaves, in the engine that goes on with it.
    pub(super) fn of(island: &Running, post: &Post, version: &Version<'_>) -> Rest {
        let outside = &version.scoped.outside;
        let mut bytes = Vec::new();
        match island.puts_behind(post, outside, &mut bytes) {
            Ok(()) => {
                let rest = Rest::takes(&mut version.reads(&bytes));
                rest.expect("what was just written can be read")
            }
            Err(_) => {
                let went = post.went_out(outside, island.owner);
                Rest {
                    name: island.name.clone(),
                    begun: island.pulse.begun(),
                    ticks: island.ticks,
                    last: island.last,
                    went: went
                        .map(|(output, value)| (output, value.clone()))
                        .collect(),
                    cells: island.cells.settled().into_owned(),
                }
            }
        }
    }
}

impl Version<'_> {
    /// Reads what the values of this version were written as.
    pub(super) fn reads<'b>(&self, bytes: &'b [u8]) -> In<'b> {
        let names = self.scoped.types.iter().map(|of| Arc::clone(&of.names));
        In::of(bytes, names.collect())
    }

    /// The names of its islands that go on over a restart.
    pub(super) fn to_resume(&self) -> impl Iterator<Item = &str> {
        let islands = self.scoped.outside.islands.iter();
        let islands = islands.filter(|island| island.resumes(&self.tree));
        islands.map(|island| &*island.name)
    }

    /// Whether `show` computes something itself, a fader or a desk. Of what only comes in there, no tick of it makes a
    /// difference but the one with which it comes.
    fn moves_at_show(&self) -> bool {
        let sources = &self.scoped.outside.sources;
        !sources.controls.is_empty() || sources.board.has_a_desk
    }

    /// The first time from this one on at which `main` and every island but these has a tick: where they begin otherwise no
    /// sentence says (box `time-values`).
    fn begins_together(
        &self,
        computer: &Computer,
        from: i128,
        but: &BTreeSet<&str>,
    ) -> Option<i128> {
        let islands = self.scoped.outside.islands.iter();
        let anew = islands.filter(|island| !but.contains(&*island.name));
        let clocks = anew.map(|island| computer.clock(&island.name, &island.clock, 0));
        let clocks: Vec<Clock> = clocks.collect();
        let main = computer.clock("main", &Clock::DISPLAY, 0);
        let first = main.first_from(from);
        let times = (first..first + FAR).map(|k| main.due(k));
        let begins = |clock: &Clock, now| clock.due(clock.first_from(now)) == now;
        let mut times = times.filter(|&now| !self.moves_at_show() || begins(&Clock::SHOW, now));
        times.find(|&now| clocks.iter().all(|clock| begins(clock, now)))
    }
}

impl Session {
    /// The islands that go on over a restart.
    pub(super) fn resuming(&self, version: &Version<'_>) -> impl Iterator<Item = &Running> {
        let islands = self.running.iter();
        islands.filter(|island| island.resumes(version))
    }

    /// What it leaves where it stops at this time, before which every tick that begins is computed, with what was saved not
    /// long ago; in about so many bytes.
    pub(super) fn leaves(
        &self,
        version: &Version<'_>,
        at: i128,
        saved: &[Saved],
        about: usize,
    ) -> Left<'_> {
        let mut out = Out::behind(Vec::with_capacity(about + about / 8));
        let called = &version.modules.called;
        let stands = Stands {
            run: self.number,
            at,
            clock: self.post.clock.clone(),
            display: self.computer.display(),
        };
        let called = [called.types.clone(), called.others.clone()];
        let head: Head = ((version.size, stands), called);
        head.puts(&mut out)
            .expect("numbers and texts can always be kept");
        // What cannot be written like this stands in its file alone.
        let begin = out.bytes.len();
        out.begins_anew();
        if puts_all(saved, &mut out).is_err() {
            out.bytes.truncate(begin);
            puts_all::<Saved>(&[], &mut out).expect("numbers can always be kept");
        }
        let (mut state, mut islands, mut unkept) = (out.bytes, HashSet::new(), Vec::new());
        for island in self.resuming(version) {
            let outside = &version.scoped.outside;
            match island.puts_behind(&self.post, outside, &mut state) {
                Ok(()) => match island.owner {
                    Owner::Island(number) => drop(islands.insert(number)),
                    _ => unreachable!("only an island goes on over a restart"),
                },
                Err(why) => unkept.push((&*island.name, why)),
            }
        }
        Left {
            state,
            islands,
            unkept,
        }
    }

    /// What the run before has called what wandered in it.
    pub(super) fn called(state: &[u8]) -> Result<Called, &'static str> {
        let head = Head::takes(&mut In::of(state, Vec::new()));
        let (_, [types, others]) = head.ok_or(BROKEN)?;
        Ok(Called { types, others })
    }

    /// What it has saved not long before that.
    pub(super) fn saved(state: &[u8]) -> Option<Vec<Saved>> {
        let mut from = In::of(state, Vec::new());
        Head::takes(&mut from)?;
        InBytes::takes(&mut from.anew())
    }

    /// The run of this version that goes on after what is left of the run before; `number` gives it a number after that of
    /// this one. The screens of these outputs show so many pictures a second, or there is none.
    pub(super) fn after(
        version: &Version<'_>,
        Snapshot { state, journal, .. }: &Snapshot,
        number: impl FnOnce(u64) -> u64,
        screens: impl IntoIterator<Item = (String, Option<Rate>)>,
        by: By<'_>,
    ) -> Result<GoesOn, &'static str> {
        let mut left = version.reads(state);
        let ((size, mut stands), _) = Head::takes(&mut left).ok_or(BROKEN)?;
        if size != version.size {
            return Err(OTHER_SIZE);
        }
        left = left.anew();
        Vec::<Saved>::takes(&mut left).ok_or(BROKEN)?;
        let mut rests = Vec::new();
        while !left.is_at_its_end() {
            // Each island was written by itself.
            left = left.anew();
            rests.push(Rest::takes(&mut left).ok_or(BROKEN)?);
        }
        let islands: Vec<String> = rests.iter().map(|rest| rest.name.clone()).collect();
        if islands.is_empty() {
            return Err(UNKEPT);
        }
        if !journal.is_empty()
            && let Some(now) = version.computes_again(stands.clone(), rests.clone(), journal, by)
        {
            (rests, stands) = now;
        }
        let Stands {
            run,
            at,
            clock,
            display,
        } = stands;
        // The screen can show another number of pictures now.
        let mut computer = Computer::with_display(display);
        for (output, rate) in screens {
            computer.shows(&output, rate, at);
        }
        let computer = version.on(&computer, at);
        let go_on: BTreeSet<&str> = islands.iter().map(|name| &**name).collect();
        let now = version
            .begins_together(&computer, at, &go_on)
            .ok_or(NOT_TOGETHER)?;
        let should = version.to_resume().filter(|name| !go_on.contains(name));
        let unkept = should.map(String::from).collect();
        let mut session = Session::begin(version, number(run), now, true, &computer)?;
        session.takes_up(rests).ok_or(BROKEN)?;
        session.begins_at(version, now)?;
        // What comes from outside is there for the ticks before that, too.
        session.show = Show::begin(
            &version.tree,
            &version.scoped,
            &version.checked,
            at,
            computer.clock_of_show(),
        )?;
        session.show.has_the_clock(clock.clone());
        session.post.clock = clock;
        Ok(GoesOn {
            session,
            islands,
            unkept,
        })
    }

    /// These islands go on where they were; none where it has not all of them.
    pub(super) fn takes_up(&mut self, rests: Vec<Rest>) -> Option<()> {
        for rest in rests {
            let mut islands = self.running.iter_mut();
            let island = islands.find(|island| island.name == rest.name)?;
            island.pulse.goes_to(rest.begun);
            island.ticks = rest.ticks;
            island.last = rest.last;
            (island.cells, island.resumed) = (rest.cells, true);
            // No message of the run before arrives.
            island.before = Before::Nothing;
            self.post.goes_on(rest.went)?;
        }
        Some(())
    }

    /// Where the ticks of an island that begins anew lie when none begins at this time, no sentence says; those of `show`
    /// make a difference only where it has something to compute.
    pub(super) fn begins_at(&self, version: &Version<'_>, now: i128) -> Result<(), &'static str> {
        let mut anew = self.running.iter().filter(|island| !island.resumed);
        let is_so = anew.all(|island| island.pulse.is_due() == now);
        let is_so = is_so && (!version.moves_at_show() || self.show.is_due() == now);
        is_so.then_some(()).ok_or(TIME_VALUES)
    }
}
