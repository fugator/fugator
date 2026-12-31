//! The run of a program: its islands beside each other, also through the restarts of the host
//! (`65-stored`) and the swaps to other versions (`69-swap`).
//!
//! Each island has a clock of its own ([`Clock`]) and state of its own (ISLAND-19). The run takes
//! the ticks in the order of their begin, those that begin at one time in the order of the names
//! of their islands (ISLAND-25). In this run a tick takes no time: it is done when it begins, and
//! so what it sends leaves then (ISLAND-07), and a tick reads what was sent before it (ISLAND-03,
//! `port.rs`). So the order among ticks of one time has no effect
//! on what they read. A run ends with the last tick of `main` that its recording holds.
//!
//! A line `;; === restart k` or `;; === swap k` of a block takes effect before the next tick of `main`
//! begins; what other islands begin before that belongs to the run before it.

mod again;
mod apart;
mod beside;
mod gap;
mod hands;
mod leaves;
mod left;
mod live;
mod swap;
mod together;
mod trial;

use std::collections::HashMap;
use std::ops::ControlFlow;
use std::panic::resume_unwind;
use std::thread;
use std::time::{Duration, Instant};

use crate::behind::{Took, Watch};
use crate::block::{Kind, Stage};
use crate::check::Checked;
use crate::civil::{Setting, WallClock};
use crate::compute::{self, Cells, Costs, Glances, Ways};
use crate::cost::OfAnIsland;
use crate::device::Shows;
use crate::earlier::{Before, Reads};
use crate::effect::Goal;
use crate::glance::Looked;
use crate::island::{Clock, Limit, Moment, Pulse};
use crate::kernel::{By, Timed};
use crate::light::Lights;
use crate::media::Played;
use crate::module::Modules;
use crate::pace::{Computer, Host, Rate};
use crate::play::Seen;
use crate::port::{Outside, Owner, Post, Turn};
use crate::read::Tree;
use crate::row;
use crate::sampled::Sampled;
use crate::scope::Scoped;
use crate::shelf::Shelf;
use crate::sound::Sounds;
use crate::source::{Halt, Happens, Show};
use crate::{Effect, Input, Size, Tick, Value};

use again::Screen;
use gap::Gap;
use hands::Hands;
use left::Rest;
use live::Onlooker;
pub(crate) use live::{After, Judged, Loaded, play};
use together::{Lent, Together};

/// The reason to stop at a restart of the computer while a script says that it stands still.
const IN_A_STANDSTILL: &str = "a restart while the computer stands still";
/// The same while a tick computes for so long as a script says.
const IN_A_TICK: &str = "a restart while a tick computes";
/// The box of the model where an island may have to wait after a standstill for the ticks of another one that still computes.
const LAG_ORDER: &str = "lag-order";

/// A program that the checker has passed.
pub(crate) struct Version<'b> {
    pub(crate) text: &'b str,
    /// How large its picture is.
    pub(crate) size: Size,
    /// The modules of the program as one tree, before any `|>` in it is written out.
    pub(crate) written: Tree<'b>,
    pub(crate) modules: &'b Modules,
    pub(crate) tree: Tree<'b>,
    /// What stands in its text once but runs beside several forms ([`Tree::same_as_the_first`]).
    pub(crate) same: HashMap<usize, usize>,
    pub(crate) scoped: Scoped,
    pub(crate) checked: Checked,
}

impl Version<'_> {
    /// Whether it is the same program, wherever its lines stand.
    fn is_the_same(&self, other: &Version<'_>) -> bool {
        let (these, those) = (self.written.nodes().iter(), other.written.nodes().iter());
        these
            .map(|node| &node.item)
            .eq(those.map(|node| &node.item))
    }

    /// How many pictures a second its text says for the display (LAG-22).
    fn rate(&self) -> Option<Rate> {
        self.checked.display.as_ref().and_then(|of| of.rate)
    }

    /// The computer as this version begins to run on it at this time.
    fn on(&self, computer: &Computer, now: i128) -> Computer {
        let display = self.checked.display.as_ref();
        let output = display.map(|of| of.output.as_str());
        computer.with(output, self.rate(), now)
    }

    /// How long ago a tick of this island may have been due and is still computed.
    fn catches_up(&self, owner: Owner) -> i128 {
        match owner {
            Owner::Island(k) => self.scoped.outside.islands[k].catches_up,
            _ => 0,
        }
    }

    /// The clock of `main` or of an island as this computer keeps up with it.
    fn clock_on(&self, computer: &Computer, owner: Owner) -> Clock {
        let (name, written) = match owner {
            Owner::Island(k) => {
                let island = &self.scoped.outside.islands[k];
                (&*island.name, &island.clock)
            }
            _ => ("main", &Clock::DISPLAY),
        };
        computer.clock(name, written, self.catches_up(owner))
    }

    /// Whether it says the same, also where one of the two writes a chain with `|>`: a swap from one to the other
    /// changes nothing (ZS-26), and each node has the same number in both.
    fn says_the_same(&self, other: &Version<'_>) -> bool {
        let (these, those) = (self.tree.nodes().iter(), other.tree.nodes().iter());
        these
            .map(|node| &node.item)
            .eq(those.map(|node| &node.item))
    }
}

/// One island in a run, `main` among them; `show` is a [`Show`].
struct Running {
    owner: Owner,
    name: String,
    pulse: Pulse,
    samples: bool,
    exact: bool,
    /// How long its `tick-dt` can be (ISLAND-28).
    limit: Limit,
    /// What a tick computes: the inputs, then the expressions.
    roots: Vec<usize>,
    /// The time of the tick that it computed last (ISLAND-27).
    last: Option<i128>,
    /// The number of its next tick since the first one that it has computed in this run, over every swap (RAND-03). Those
    /// that are left out count, too.
    ticks: u64,
    /// How many ticks it may still begin: `main` only as many as the host wants ([`Host::wants`](crate::play::Host::wants)).
    rests: u64,
    /// It has gone on over a restart (STORE-23).
    resumed: bool,
    /// It lags, and its next tick says which expression takes longest (LAG-31).
    lags: bool,
    /// How long it computed its last tick, as far as someone asked for that; nothing before its first one ([`together`]).
    takes: Duration,
    /// Whether a tick of it can go on beside the others, which is so only where a program plays ([`apart`]).
    can_leave: bool,
    /// For how many of the ticks that it computes next that is worth it, since the last one that has taken long.
    long: u64,
    /// When the last of its ticks began that has taken no time in the show, as far as others behind it have begun.
    quiet: Option<i128>,
    /// The tick of it that goes on beside the others, and what there was to see before that where someone looks.
    away: Option<Begun>,
    seen: Option<Seen>,
    /// What its expressions gave and what they cost as someone was told last, for as long as such a tick has all of that.
    looked: Vec<Looked>,
    told: Option<OfAnIsland>,
    /// What a device has said meanwhile of the time that its passes took.
    timed: Vec<Timed>,
    /// What it was before the last swap.
    before: Before,
    cells: Cells,
    /// How many of its samples are computed at once, if it has any.
    ways: Ways,
    /// What its expressions give, as long as someone looks.
    glances: Option<Glances>,
    /// Whether its next tick is looked at, and whether the last one was.
    is_looked_at: bool,
    was_looked_at: bool,
    /// What its expressions cost, as long as someone asks, and from which tick of `show` on, or from when, the next one is measured.
    costs: Option<Costs>,
    is_measured_from: (u64, Instant),
}

impl Running {
    /// When the next tick begins that it computes: as long as one goes on beside the others, nobody knows that.
    fn moment(&self) -> Moment {
        match self.away {
            Some(_) => Moment::at(i128::MAX),
            None => self.pulse.moment(),
        }
    }

    /// Its clock goes on as this computer keeps up with it.
    fn keeps_up(&mut self, version: &Version<'_>, computer: &Computer) {
        self.pulse.goes_on(version.clock_on(computer, self.owner));
    }

    /// It computes no more what was due before this time.
    fn leaves_out(&mut self, end: i128) {
        let left_out = self.pulse.leaves_out(end);
        self.counts(left_out);
    }

    /// So many ticks are left out behind the last one that it has computed, if it has computed any.
    fn counts(&mut self, left_out: u64) {
        if self.last.is_some() {
            self.ticks += left_out;
        }
    }

    fn reads(&self) -> Reads {
        Reads {
            clock: self.pulse.clock().clone(),
            samples: self.samples,
            before: self.before.clone(),
            begun: self.pulse.begun(),
        }
    }
}

/// What was sent to a device that takes messages.
struct Told {
    /// Which of [`Outside::sinks`](crate::port::Outside) it is.
    sink: usize,
    /// The island that sent it, when its tick began and when the message leaves.
    island: String,
    begins: i128,
    leaves: i128,
    /// What the wall clock shows in that tick, once something has set it.
    wall_clock: Option<WallClock>,
    message: Value,
}

/// A tick of an island in a program that sends to a `MidiOut`.
struct Ticked {
    island: String,
    /// The devices, each one of [`Outside::sinks`](crate::port::Outside), to which it has a `send` without a value.
    lacks: Vec<usize>,
}

/// What the ticks give beside what goes on within the run.
#[derive(Default)]
struct Given {
    /// What `main` does in each of its ticks.
    ticks: Vec<Tick>,
    /// When each of them begins, and when the next one does.
    lie: Vec<[i128; 2]>,
    /// What goes out to devices; none where there is no one around.
    out: Option<Out>,
}

impl Given {
    /// Nothing so far of what someone around is to get.
    fn to_go_out() -> Given {
        Given {
            out: Some(Out::default()),
            ..Given::default()
        }
    }
}

/// What goes out to devices beside what `main` shows.
#[derive(Default)]
struct Out {
    /// What was sent to them, in its order.
    told: Vec<Told>,
    /// The ticks of the islands, in their order, where a `MidiOut` is to know that they compute.
    ticked: Vec<Ticked>,
    /// What the outputs for sound get from each tick that can give something there, in its order.
    heard: Vec<(String, Played)>,
    /// And from the ticks of islands in the clock of samples.
    sampled: Vec<Sampled>,
    /// What each tick of an island took.
    took: Vec<(Owner, Took)>,
}

/// What of a run changes from tick to tick. The version of the program that it computes stands beside it,
/// as another one can take its place.
struct Session {
    /// Its number among the runs of the block (ID-03).
    number: u64,
    /// In the order of their names.
    running: Vec<Running>,
    show: Show,
    post: Post,
    lights: Lights,
    sounds: Sounds,
    computer: Computer,
    /// From when on every island but that of the name may have to wait for it, and nobody has written down how (LAG-11).
    waits: Vec<(i128, String)>,
    /// When the last ticks began, and the last ones of islands: `show` reads nothing of what an island sends. One of `main` can
    /// begin before the last one ([`Session::welcomes`]).
    last: Option<Moment>,
    read: Option<Moment>,
    /// Whether another version waits for a tick of `main`, and whether that has to come while nobody goes on beside it
    /// ([`Session::lets_main_go`]).
    makes_way: bool,
    stays: bool,
    /// The lines of a script, not told yet, that say how long ticks have computed that others did not wait for, each with its
    /// tick of `show`.
    lines: Vec<(u64, String)>,
    /// The last one of which something went to a device: when that left, and the place of its island in the order of the names.
    went: Option<(Moment, usize)>,
    onlooker: Onlooker,
    /// Whether the host has heard last that Panic is on.
    is_put_out: bool,
}

/// Reads the version with this number once more, as one that comes after this other version.
pub(crate) type Anew<'r, 'v> =
    &'r mut dyn FnMut(usize, &Version<'v>) -> Result<Version<'v>, &'static str>;

/// The versions of a program, each read as one that comes after the one before it, and which one comes when.
pub(crate) struct Block<'r, 'v> {
    pub(crate) versions: &'r [Version<'v>],
    pub(crate) stages: &'r [Stage],
    pub(crate) anew: Anew<'r, 'v>,
}

/// Computes programs without an error for each tick of the recording: the first, and then as the
/// stages say. The ticks of `main` are those of the inputs; the other islands go along. `each`
/// gets what `main` does in a tick as soon as it is computed, and can break the run off. `found` gets the number of the
/// version that runs when a stage comes. The script says what happens to the program and to the computer.
pub(crate) fn run<'v>(
    block: Block<'_, 'v>,
    inputs: &mut dyn Iterator<Item = &Input>,
    (script, computer): (Vec<Happens>, Vec<Host>),
    by: By<'_>,
    found: &mut Vec<usize>,
    each: &mut dyn FnMut(Tick) -> ControlFlow<()>,
) -> Result<(), Halt> {
    let Block {
        versions,
        stages,
        anew,
    } = block;
    let read_again = Shelf::new();
    thread::scope(|scope| {
        let (mut hands, mut by) = (Hands::new(scope), by.shorter());
        let (mut version, mut number) = (&versions[0], 0);
        let computer = Computer::of(computer);
        let mut session = Session::begin(version, 0, 0, !stages.is_empty(), &computer)?;
        let store = &mut session.post.store;
        session.show.follow(script, version, store)?;
        let (mut stages, mut gap) = (stages, Gap::default());
        // Where a swap was refused the next one comes after another version than the one before it in the text.
        let mut reads = |stage: &Stage, version: &Version<'v>| {
            let to = &versions[stage.version];
            match version.has_what_wanders_to(to) {
                true => Ok(read_again.keep(anew(stage.version, version)?)),
                false => Ok(to),
            }
        };
        let mut given = Given::default();
        let (mut wanted, mut computed) = (0, 0);
        for input in inputs.map(Some).chain([None]) {
            match input {
                Some(Input::Tick) => wanted += 1,
                Some(Input::Script { .. }) => continue,
                // Whether what has run in a gap was to run hangs on the next version, so a run does not end before that.
                None if gap.is_tried() => {}
                None => break,
            }
            // Until `main` has computed so many ticks: every tick that begins before its next one.
            loop {
                // A tick that is due before the next version comes belongs to this one, however late it begins (LAG-12).
                let end = stages.first().map(|stage| session.comes_at(stage));
                let next = session.next_before(end);
                if let Some(end) = end
                    && next.is_none_or(|next| next.begins >= end)
                    && gap.is_open(&session, end)
                {
                    if computed == wanted {
                        break;
                    }
                    gap.tries(&mut session, version, stages, end, &mut reads)?;
                    continue;
                }
                let is_done = computed == wanted;
                let goes_on = is_done && input.is_none() && gap.is_tried();
                let is_over = |now: &Moment| is_done && *now >= session.main().moment();
                if next.as_ref().is_some_and(is_over) && !goes_on {
                    break;
                }
                if let Some(now) = next.filter(|now| !is_over(now)) {
                    let together = Some(Together {
                        hands: &mut hands,
                        version: Lent::For(version),
                        apart: None,
                    });
                    session.compute(version, now, &mut given, &mut by, together)?;
                    // A version to come may have an island that reads what no one here reads again.
                    if end.is_none() {
                        session.forget(None);
                    }
                    computed += given.ticks.len();
                    let mut ticks = given.ticks.drain(..);
                    if ticks.try_for_each(&mut *each).is_break() {
                        return Ok(());
                    }
                    continue;
                }
                if is_done && !goes_on {
                    break;
                }
                let (stage, to_come) = stages
                    .split_first()
                    .expect("without one a tick always comes");
                stages = to_come;
                found.push(number);
                session.leaves_out(end.expect("it comes at a time"));
                let to = &versions[stage.version];
                let changes = match stage.kind {
                    Kind::Swap => true,
                    // Then a swap leads to the version the host starts with, if it is another one
                    // (STORE-29).
                    Kind::Restart => {
                        session = session.restarted(version)?;
                        !version.is_the_same(to)
                    }
                };
                let mut has_led = stage.kind == Kind::Restart;
                if changes {
                    let to = reads(stage, version)?;
                    // As where a program plays, so that this shows what comes of it there.
                    let mut ahead = swap::ahead([version, to]);
                    if let Some(after) =
                        session.swapped([version, to], stage.confirm, &mut ahead)?
                    {
                        (session, version, number) = (after, to, stage.version);
                        has_led = true;
                    }
                }
                gap.passes(has_led)?;
            }
        }
        Ok(())
    })
}

impl Session {
    /// A run of this version from time `now` on: each island begins without state, with its first
    /// tick from then on. Another version may follow where the cells keep everything. The computer is that of the run before.
    fn begin(
        version: &Version<'_>,
        number: u64,
        now: i128,
        keeps: bool,
        computer: &Computer,
    ) -> Result<Self, &'static str> {
        let Version {
            tree,
            scoped,
            checked,
            ..
        } = version;
        let computer = version.on(computer, now);
        let from_now = |clock: Clock| {
            let first = clock.first_from(now);
            Pulse::new(clock, first)
        };
        let clock = version.clock_on(&computer, Owner::Main);
        let main = Running {
            owner: Owner::Main,
            name: "main".to_string(),
            samples: false,
            exact: false,
            limit: Limit::USUAL,
            roots: scoped.main(tree),
            pulse: from_now(clock),
            last: None,
            ticks: 0,
            rests: u64::MAX,
            resumed: false,
            lags: false,
            takes: Duration::ZERO,
            can_leave: false,
            long: 0,
            quiet: None,
            away: None,
            seen: None,
            looked: Vec::new(),
            told: None,
            timed: Vec::new(),
            before: Before::Nothing,
            cells: Cells::new(keeps),
            ways: Ways::default(),
            glances: None,
            is_looked_at: false,
            was_looked_at: false,
            costs: None,
            is_measured_from: (0, Instant::now()),
        };
        let mut running = vec![main];
        for (index, island) in scoped.outside.islands.iter().enumerate() {
            let inputs = island.inputs.iter().map(|entry| entry.name);
            let clock = version.clock_on(&computer, Owner::Island(index));
            running.push(Running {
                owner: Owner::Island(index),
                name: island.name.clone(),
                samples: island.samples,
                exact: island.exact,
                limit: island.limit(),
                roots: inputs.chain(island.body.iter().copied()).collect(),
                pulse: from_now(clock),
                last: None,
                ticks: 0,
                rests: u64::MAX,
                resumed: false,
                lags: false,
                takes: Duration::ZERO,
                can_leave: false,
                long: 0,
                quiet: None,
                away: None,
                seen: None,
                looked: Vec::new(),
                told: None,
                timed: Vec::new(),
                before: Before::Nothing,
                cells: Cells::new(keeps),
                ways: Ways::default(),
                glances: None,
                is_looked_at: false,
                was_looked_at: false,
                costs: None,
                is_measured_from: (0, Instant::now()),
            });
        }
        running.sort_by(|a, b| a.name.cmp(&b.name));
        let mut session = Session {
            number,
            running,
            waits: Vec::new(),
            show: Show::begin(tree, scoped, checked, now, computer.clock_of_show())?,
            post: Post::new(tree, scoped, now)?,
            lights: Lights::default(),
            sounds: Sounds::default(),
            computer,
            last: None,
            read: None,
            lines: Vec::new(),
            went: None,
            makes_way: false,
            stays: false,
            onlooker: Onlooker::default(),
            is_put_out: false,
        };
        session.waits = session.others_wait();
        Ok(session)
    }

    /// The computer as the version finds it that comes at this time.
    fn computer_at(&self, now: i128) -> Computer {
        let clocks = self.running.iter().map(|of| (&*of.name, of.pulse.clock()));
        self.computer.goes_on(now, clocks)
    }

    /// See [`Session::waits`].
    fn others_wait(&self) -> Vec<(i128, String)> {
        let islands = self.running.iter().flat_map(|of| {
            let from = self.computer.others_go_on(&of.name, of.pulse.clock());
            from.into_iter().map(|from| (from, of.name.clone()))
        });
        islands.collect()
    }

    /// Whether an island that begins a tick at this time may have to wait for another one.
    fn may_wait(&self, now: Moment) -> bool {
        let islands = self.running.iter().map(|of| (&*of.name, of.moment()));
        let show = self.show.is_there();
        let show = show.then(|| ("show", self.show.moment()));
        let mut begin = islands.chain(show).filter(|of| of.1 == now);
        let waits = |name: &str| {
            self.waits
                .iter()
                .any(|of| of.0 <= now.begins && of.1 != name)
        };
        !self.waits.is_empty() && begin.any(|(name, _)| waits(name))
    }

    fn main(&self) -> &Running {
        let mut islands = self.running.iter();
        let main = islands.find(|island| island.owner == Owner::Main);
        main.expect("main runs")
    }

    /// When the next tick of `main` is due: a restart and a swap take effect then.
    fn now(&self) -> i128 {
        self.main().pulse.is_due()
    }

    /// How many ticks of `main` have begun, or were left out.
    fn ticks_of_main(&self) -> u64 {
        self.main().pulse.begun()
    }

    /// Whether no island has begun a tick that is due at this time or later.
    fn has_begun_none_from(&self, time: i128) -> bool {
        let mut islands = self.running.iter();
        islands.all(|of| of.pulse.has_begun_none_from(time)) && self.show.has_begun_none_from(time)
    }

    /// `main` begins only so many ticks from now on, where that is known.
    fn is_to_have(&mut self, ticks: Option<usize>) {
        let mut islands = self.running.iter_mut();
        let main = islands.find(|island| island.owner == Owner::Main);
        main.expect("main runs").rests = ticks.map_or(u64::MAX, |ticks| ticks as u64);
    }

    /// When the tick of `main` would begin that nobody wants any more, once those before it have been computed.
    fn ends_before(&self) -> Option<Moment> {
        let main = self.main();
        (main.rests == 0).then(|| main.moment())
    }

    /// When the next tick begins of those that are due before the end, if there is one.
    fn next_before(&self, end: Option<i128>) -> Option<Moment> {
        let islands = self.running.iter().map(Running::moment);
        let moments = islands.chain([self.show.moment()]);
        moments
            .filter(|of| end.is_none_or(|end| of.due < end))
            .min()
            .filter(|of| self.ends_before().is_none_or(|last| *of < last))
    }

    /// No island computes any more what was due before this time.
    fn leaves_out(&mut self, end: i128) {
        for island in &mut self.running {
            island.leaves_out(end);
        }
        self.show.leaves_out(end);
    }

    /// The computer has computed nothing from the first of these times to the second one, and does so again. Where an island
    /// leaves out ticks for that (LAG-02, LAG-08) all go on as after a standstill, and it says who has stood still: everything
    /// where nobody is named; else it was no standstill. An island whose ticks go on beside the others has stood through
    /// nothing: its next one goes on beside them, too, and it leaves out what is too old behind that. `main` does not: what it
    /// has to show is the last picture (LAG-08). Neither does one where another version `comes`, for all wait for what is due
    /// before that. And one that catches up can have begun a tick behind where the standstill does.
    fn stands_still(
        &mut self,
        version: &Version<'_>,
        times: [i128; 2],
        comes: bool,
    ) -> Option<Vec<Option<String>>> {
        let [from, now] = times;
        let leaves =
            |of: &Running| !comes && of.owner != Owner::Main && of.is_to_leave(&self.computer);
        let goes_on = |of: &&Running| {
            of.away.is_some() || of.pulse.has_begun_since(from, of.last) || leaves(of)
        };
        let (go_on, stand): (Vec<_>, Vec<_>) = self.running.iter().partition(goes_on);
        let leaves_out =
            |of: &&Running| (of.pulse).would_leave_out(now, version.catches_up(of.owner));
        if !stand.iter().any(leaves_out) && !self.show.would_leave_out(now) {
            return None;
        }
        let names = stand.iter().map(|of| of.name.clone());
        let who: Vec<Option<String>> = match go_on.is_empty() {
            true => vec![None],
            false => names.chain(["show".to_string()]).map(Some).collect(),
        };
        for name in &who {
            self.computer.stood(name.as_deref(), times);
        }
        self.keeps_up(version);
        Some(who)
    }

    /// From this time on the screen of the output to which `main` writes first shows so many pictures a second, or there is
    /// none.
    fn is_shown(&mut self, version: &Version<'_>, output: &str, (now, rate): Screen) {
        self.computer.shows(output, rate, now);
        self.computer.turns(version.rate(), rate, now);
        self.keeps_up(version);
    }

    /// The clocks go on as the computer keeps up with them now.
    fn keeps_up(&mut self, version: &Version<'_>) {
        for island in &mut self.running {
            island.keeps_up(version, &self.computer);
        }
        self.show.goes_on(self.computer.clock_of_show());
    }

    /// The version that was to come has not, so this one goes on with what is due from then on. That can begin before the last
    /// tick of those that were due until then, for one of these can have waited for the end of another.
    fn plays_on(&mut self, version: &Version<'_>) {
        self.keeps_up(version);
        (self.last, self.read) = (None, None);
    }

    /// The next tick of an island that lags says what its expressions take, where nobody knows it yet.
    fn lag(&mut self, watch: &Watch) {
        for island in &mut self.running {
            island.lags = watch.measures(&island.name);
        }
    }

    /// Tells who watches the islands what their ticks took.
    fn took(&self, version: &Version<'_>, out: &mut Out, watch: &mut Watch) {
        for (owner, took) in std::mem::take(&mut out.took) {
            let island = self.running.iter().find(|of| of.owner == owner);
            let island = island.expect("it has computed");
            let on = (island.pulse.clock(), island.samples);
            watch.takes(&island.name, on, took, |node| {
                crate::place_of(&version.tree, node)
            });
        }
    }

    /// Computes the ticks that begin at this time. Where one of `main` goes on beside the others, the device goes with it, and
    /// until it is back the CPU computes the others, as it always does.
    fn compute<'s>(
        &mut self,
        version: &Version<'_>,
        now: Moment,
        given: &mut Given,
        by: &mut By<'s>,
        mut together: Option<Together<'_, 's, '_, 's>>,
    ) -> Result<(), Halt> {
        // Who plays has written down nothing that leaves this open.
        if given.out.is_none() && self.may_wait(now) {
            return Err(LAG_ORDER.into());
        }
        let Session {
            number,
            running,
            show,
            post,
            lights,
            sounds,
            computer,
            last,
            read,
            went,
            onlooker,
            ..
        } = self;
        // Only one of `main` can begin before others that are computed already, and it goes on beside them.
        let is_behind = *last > Some(now);
        *last = (*last).max(Some(now));
        if running.iter().any(|of| of.moment() == now) {
            *read = (*read).max(Some(now));
        }
        show.comes(now.begins, post, version)?;
        if show.moment() == now {
            let told = show.turn(post, version)?;
            let (heard, sampled) = sounds.go_on_in_silence(show.is_dark(), now.begins);
            if let Some(out) = &mut given.out {
                let told = told.into_iter().map(|(sink, message)| Told {
                    sink,
                    island: "show".to_string(),
                    begins: now.begins,
                    leaves: now.begins,
                    wall_clock: post
                        .clock
                        .as_ref()
                        .and_then(|clock| clock.tells(now.begins)),
                    message,
                });
                out.told.extend(told);
                out.heard.extend(heard);
                out.sampled.extend(sampled);
                // The notes that a cue has begun go on as long as `show` computes (FALLBACK-13).
                if version.scoped.outside.has_instruments() {
                    out.ticked.push(Ticked {
                        island: "show".to_string(),
                        lacks: Vec::new(),
                    });
                }
            }
        }
        let is_timed = given.out.is_some() || together.is_some();
        let mut is_of_main = false;
        let mut tells =
            |at: (usize, &mut Running), begun: &Begun, reckoned: Reckoned, post: &mut Post| {
                let (place, island) = at;
                if reckoned.goes_out(&version.scoped.outside) {
                    *went = (*went).max(Some((now, place)));
                }
                let out = given.out.as_mut().map(|out| (&mut *sounds, out));
                let out = (post, &mut *lights, out);
                let is_dark = show.is_dark_at(begun.leaves.begins, version);
                let tick = island.tells(version, *number, begun, reckoned, out, is_dark)?;
                if island.owner == Owner::Main {
                    given.ticks.push(tick);
                    given.lie.push([now.begins, island.moment().begins]);
                    is_of_main = true;
                }
                Ok::<(), &'static str>(())
            };
        if let Some(Together {
            apart: Some(apart),
            version,
            ..
        }) = &mut together
        {
            let begin = running.iter_mut().filter(|of| of.moment() == now);
            for island in begin.filter(|of| of.is_to_leave(computer)) {
                let version = (version.clone(), onlooker.is_there);
                apart.takes(version, *number, island, post, by);
            }
        }
        let together = together.zip(together::shares(running, now, by));
        let mut ahead = Vec::new();
        if let Some((together, shares)) = together {
            let begun = running.iter_mut().zip(&shares);
            let begun = begun.map(|(island, share)| share.is_ahead().then(|| island.begins(post)));
            let begun: Vec<Option<Begun>> = begun.collect();
            let given = together.reckon(*number, running, &begun, &shares, (post, by.again()));
            ahead = begun.into_iter().zip(given).collect();
        }
        let mut ahead = ahead.into_iter();
        for (place, island) in running.iter_mut().enumerate() {
            if let Some((Some(begun), Some(given))) = ahead.next() {
                let given = given.unwrap_or_else(|fault| resume_unwind(fault));
                tells((place, &mut *island), &begun, given?, post)?;
            }
            // The ticks of a block begin together, and each reads what the island has sent in the one before (ISLAND-22).
            while island.moment() == now {
                debug_assert!(!is_behind, "what it sends the others have not seen");
                let begun = island.begins(post);
                let given = island.reckons(version, *number, &begun, post, by.again(), is_timed);
                tells((place, &mut *island), &begun, given?, post)?;
            }
        }
        post.pictures.get_mut().unwrap().forget(now.begins);
        // An island can have a far quicker clock, and `main` needs its memory in its next tick again.
        if is_of_main {
            row::a_tick_is_over();
        }
        Ok(())
    }

    /// Drops the messages that no tick to come reads, also none of an island with this clock that a
    /// swap may bring and that looks one tick back.
    fn forget(&mut self, to_come: Option<Clock>) {
        let to_come = to_come.map(|clock| Reads {
            begun: clock.first_from(self.now()).saturating_sub(1),
            clock,
            samples: false,
            before: Before::Nothing,
        });
        let islands = &self.running;
        let there = || islands.iter().map(Running::reads).collect();
        self.post.forget(there, to_come);
    }

    /// The host starts anew, before the next tick of `main`: `main` and every island that does not
    /// resume begin as at the first start, and one that does goes on; the `Stored` hold what the run
    /// left, and no message of it arrives (STORE-21 to STORE-24, STORE-28).
    fn restarted(self, version: &Version<'_>) -> Result<Self, &'static str> {
        let now = self.now();
        // It would end the standstill, and no line of a script says so (LAG-27).
        if self.computer.stands_at(now) {
            return Err(IN_A_STANDSTILL);
        }
        let computer = self.computer_at(now);
        if computer.computes_at(now) {
            return Err(IN_A_TICK);
        }
        let mut session = Session::begin(version, self.number + 1, now, true, &computer)?;
        let islands = self.resuming(version);
        let rests = islands.map(|island| Rest::of(island, &self.post, version));
        let taken = session.takes_up(rests.collect());
        taken.expect("they are the islands of this version");
        session.post.store = self.post.store.left();
        Ok(session)
    }
}

/// A tick that has begun.
#[derive(Clone)]
struct Begun {
    k: u64,
    begins: i128,
    /// When it ends, and with that leaves what it sends.
    leaves: Moment,
    /// How many ticks of the island are left out right before it.
    left_out: u64,
    /// The time of the one that the island computed before.
    last: Option<i128>,
    /// How many of the island in this run come before it.
    since: u64,
    /// How the wall clock is set for it: a line can set it anew while the tick computes.
    wall_clock: Option<Setting>,
}

/// What a tick has given, before anyone hears of it.
struct Reckoned {
    of: compute::Given,
    /// Of several samples that were computed at once where among all messages those of each end; none of a single tick.
    ends: Vec<usize>,
    /// The expression that took most of it, where someone asked for that.
    dearest: Option<(usize, Duration)>,
}

/// What an island keeps from tick to tick.
struct Memory {
    cells: Cells,
    ways: Ways,
    costs: Option<Costs>,
    glances: Option<Glances>,
}

impl Reckoned {
    /// Whether something of it goes to a device.
    fn goes_out(&self, outside: &Outside) -> bool {
        let (_, sent, _) = &self.of;
        sent.iter().any(|(goal, _)| match *goal {
            Goal::Main(output) | Goal::Own(output) => outside.outputs[output].to.is_some(),
            Goal::Shown(_) | Goal::Told(_) => true,
            Goal::Stored(_) | Goal::None => false,
        })
    }
}

/// The next tick of an island, and its messages on their way.
fn turn(
    version: &Version<'_>,
    run: u64,
    island: &mut Running,
    (post, lights): (&mut Post, &mut Lights),
    by: By<'_>,
) -> Result<Tick, &'static str> {
    let begun = island.begins(post);
    let given = island.reckons(version, run, &begun, post, by, false)?;
    island.tells(version, run, &begun, given, (post, lights, None), false)
}

impl Running {
    /// Its next tick begins.
    fn begins(&mut self, post: &mut Post) -> Begun {
        let (k, begins) = (self.pulse.next(), self.pulse.moment().begins);
        let leaves = self.pulse.clock().leaves(k);
        let left_out = k - self.pulse.begun();
        self.counts(left_out);
        self.pulse.goes_to(k + 1);
        let last = self.last.replace(self.pulse.clock().time(k));
        self.quiet = Some(begins);
        self.long = self.long.saturating_sub(1);
        post.book.begins(self.owner);
        let since = self.ticks;
        self.ticks += 1;
        self.rests = self.rests.saturating_sub(1);
        Begun {
            k,
            begins,
            leaves,
            left_out,
            last,
            since,
            wall_clock: post.clock.clone(),
        }
    }

    fn turn<'r>(
        &'r self,
        version: &'r Version<'_>,
        run: u64,
        begun: &Begun,
        post: &'r Post,
        by: By<'r>,
    ) -> Turn<'r> {
        Turn {
            owner: self.owner,
            name: &self.name,
            k: begun.k,
            since: begun.since,
            run,
            clock: self.pulse.clock(),
            last: begun.last,
            samples: self.samples,
            before: &self.before,
            limit: self.limit,
            elements: &version.checked.elements,
            post,
            by,
            glances: None,
            costs: None,
        }
    }

    /// Computes a tick that has begun; of an island in the clock of samples also the next ones, as far as they can be
    /// computed at once.
    fn reckons(
        &mut self,
        version: &Version<'_>,
        run: u64,
        begun: &Begun,
        post: &Post,
        mut by: By<'_>,
        is_timed: bool,
    ) -> Result<Reckoned, &'static str> {
        let since = is_timed.then(Instant::now);
        let blocks = by.on_the_cpu();
        let mut memory = Memory {
            cells: std::mem::take(&mut self.cells),
            ways: std::mem::take(&mut self.ways),
            costs: self.costs.take(),
            glances: self.glances.take(),
        };
        let mut given = self.samples(version, run, begun, (post, by.again()), &mut memory);
        if let Ok(None) = given {
            let given_alone = self.computes(version, run, begun, (post, by), &mut memory);
            given = given_alone.map(Some);
        }
        (self.cells, self.ways) = (memory.cells, memory.ways);
        (self.costs, self.glances) = (memory.costs, memory.glances);
        if let Some(since) = since {
            self.takes = since.elapsed();
            self.is_long_on(blocks);
        }
        Ok(given?.expect("it was computed alone then"))
    }

    /// All the samples from this one on that can be computed at once, if there are any.
    fn samples(
        &mut self,
        version: &Version<'_>,
        run: u64,
        begun: &Begun,
        (post, mut by): (&Post, By<'_>),
        memory: &mut Memory,
    ) -> Result<Option<Reckoned>, &'static str> {
        let Version {
            tree,
            scoped,
            checked,
            ..
        } = version;
        let (Owner::Island(index), By::Cpu(blocks)) = (self.owner, &by) else {
            return Ok(None);
        };
        let outside = &scoped.outside;
        // An instrument asks of each tick to which outputs nothing went.
        if !self.samples || !blocks.samples || outside.has_instruments() {
            return Ok(None);
        }
        let (k, clock) = (begun.k, self.pulse.clock());
        // Behind a gap one sample counts more than the others.
        if clock.lapse(k, begun.last, self.limit).gap() > 0 {
            return Ok(None);
        }
        let own = self.lags.then(Costs::of_one_tick);
        let costs = memory.costs.as_ref().filter(|of| of.is_on());
        let mut turn = Turn {
            costs: own.as_ref().or(costs),
            ..self.turn(version, run, begun, post, by.again())
        };
        let program = (tree, scoped, &checked.typed);
        let body = (outside.islands[index].node, &self.roots[..]);
        let most = clock.block() - k % clock.block();
        let Memory { cells, ways, .. } = memory;
        let sent = compute::block(program, body, cells, &mut turn, ways, most)?;
        let Some(compute::Sent { all, ends }) = sent else {
            return Ok(None);
        };
        let many = ends.len() as u64;
        let of_a_sample = |time: Duration| time / u32::try_from(many).unwrap_or(u32::MAX);
        let dearest = own.as_ref().and_then(Costs::dearest);
        self.lags &= own.is_none();
        // The first of them has begun already.
        self.last = Some(clock.time(k + many - 1));
        self.pulse.goes_to(k + many);
        self.ticks += many - 1;
        Ok(Some(Reckoned {
            of: (None, all, Vec::new()),
            ends,
            dearest: dearest.map(|(node, time)| (node, of_a_sample(time))),
        }))
    }

    /// This tick alone.
    fn computes(
        &mut self,
        version: &Version<'_>,
        run: u64,
        begun: &Begun,
        (post, mut by): (&Post, By<'_>),
        memory: &mut Memory,
    ) -> Result<Reckoned, &'static str> {
        let Version {
            tree,
            scoped,
            checked,
            ..
        } = version;
        let Memory {
            cells,
            ways,
            costs,
            glances,
        } = memory;
        // A tick is looked at or measured. Of an island whose ticks are all due for a look they take turns.
        // For whoever watches over an island that lags one is measured apart from that (LAG-31): of samples none right behind a
        // gap, which costs more than those that follow.
        let is_due = self.lags && (begun.left_out == 0 || !self.samples);
        let own = is_due.then(Costs::of_one_tick);
        self.lags &= !is_due;
        let is_measured = own.is_none()
            && costs.as_ref().is_some_and(Costs::is_on)
            && (!self.is_looked_at || self.was_looked_at);
        self.was_looked_at = self.is_looked_at && !is_measured;
        if let Some(glances) = glances {
            glances.look(self.was_looked_at);
        }
        let mut turn = Turn {
            glances: glances.as_mut(),
            costs: match &own {
                Some(own) => Some(own),
                None => costs.as_ref().filter(|_| is_measured),
            },
            ..self.turn(version, run, begun, post, by.again())
        };
        let typed = &checked.typed;
        let of = compute::tick(
            tree,
            scoped,
            typed,
            &self.roots,
            (cells, Some(ways)),
            &mut turn,
        )?;
        // What was due and is measured instead is looked at next.
        self.is_looked_at &= is_measured;
        Ok(Reckoned {
            of,
            ends: Vec::new(),
            dearest: own.as_ref().and_then(Costs::dearest),
        })
    }

    /// Its messages go on their way.
    fn tells(
        &self,
        version: &Version<'_>,
        run: u64,
        begun: &Begun,
        reckoned: Reckoned,
        (post, lights, mut out): (&mut Post, &mut Lights, Option<(&mut Sounds, &mut Out)>),
        is_dark: bool,
    ) -> Result<Tick, &'static str> {
        let Version { tree, scoped, .. } = version;
        let &Begun {
            k,
            begins,
            leaves,
            left_out,
            ..
        } = begun;
        let Reckoned {
            of: (value, sent, unsent),
            ends,
            dearest,
        } = reckoned;
        let outside = &scoped.outside;
        if let Some((_, out)) = &mut out
            && outside.has_instruments()
        {
            let lacks = unsent.into_iter().filter_map(|goal| match goal {
                Goal::Main(output) | Goal::Own(output) => outside.outputs[output].to,
                Goal::Told(sink) => Some(sink),
                Goal::Shown(_) | Goal::Stored(_) | Goal::None => None,
            });
            out.ticked.push(Ticked {
                island: self.name.clone(),
                lacks: lacks.collect(),
            });
        }
        let clock = self.pulse.clock();
        let alone = [sent.len()];
        let ends = if ends.is_empty() { &alone[..] } else { &ends };
        let mut begin = 0;
        // Those that were computed at once lie in one block, and so they are due at once.
        for (k, &end) in (k..).zip(ends) {
            let sent = &sent[begin..end];
            begin = end;
            if let Some((sounds, out)) = &mut out {
                match self.samples {
                    true => {
                        let of = (self.owner, k, clock);
                        sounds.takes_samples(outside, of, sent, &mut out.sampled);
                    }
                    false => {
                        let turn = self.turn(version, run, begun, post, By::of(None));
                        out.heard.extend(sounds.hear((tree, scoped), &turn, sent));
                    }
                }
            }
            let of = (&*self.name, clock.sends(k), (begins, leaves));
            let to = (&mut *post, &mut *lights, &mut out);
            tells(version, of, to, sent, begun.wall_clock.as_ref())?;
        }
        let effects = sent.into_iter().map(|(_, effect)| effect).collect();
        if let Some((_, out)) = out {
            let took = Took {
                left_out,
                begins_a_block: k.is_multiple_of(self.pulse.clock().block()),
                time: self.takes,
                dearest,
            };
            out.took.push((self.owner, took));
        }
        let (value, lack) = match value {
            Some(Err(lack)) => (None, Some(lack)),
            value => (value.and_then(Result::ok), None),
        };
        Ok(Tick {
            value,
            lack,
            effects,
            is_dark,
        })
    }
}

/// Brings what a tick has sent on its way, at whose begin the wall clock was set like this.
fn tells(
    version: &Version<'_>,
    (name, sent, (begins, leaves)): (&str, i128, (i128, Moment)),
    (post, lights, out): (&mut Post, &mut Lights, &mut Option<(&mut Sounds, &mut Out)>),
    all: &[(Goal, Effect)],
    wall_clock: Option<&Setting>,
) -> Result<(), &'static str> {
    let outside = &version.scoped.outside;
    post.next_tick();
    for (goal, effect) in all {
        let sink = match *goal {
            Goal::Main(output) | Goal::Own(output) => {
                post.send(output, sent, leaves, &effect.value)?;
                outside.outputs[output].to // PORT-45
            }
            Goal::Shown(sink) | Goal::Told(sink) => Some(sink),
            Goal::Stored(stored) => {
                let stored = &outside.stored.all[stored];
                let store = &mut post.store;
                store.save(stored, name, (sent, leaves), &effect.value)?;
                None
            }
            Goal::None => None,
        };
        match sink {
            Some(sink) if matches!(outside.sinks[sink].shows, Shows::Messages(_)) => {
                if let Some((_, out)) = out {
                    out.told.push(Told {
                        sink,
                        island: name.to_string(),
                        begins,
                        leaves: leaves.begins,
                        // As the program reads it in this tick, also where that takes long (FILE-78, TIME-22).
                        wall_clock: wall_clock.and_then(|clock| clock.tells(begins)),
                        message: effect.value.clone(),
                    });
                }
            }
            Some(sink) => {
                let shines = (sent.max(leaves.begins), begins);
                lights.give(shines, outside, sink, &effect.value);
            }
            None => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Computer, Session, Version, turn};
    use crate::kernel::By;
    use crate::{Given, Program, Recording, Tick, Value, of_versions};

    /// The first ticks of the only island of a program, however far they lie apart.
    fn ticks_of_the_island(text: &str, ticks: usize) -> Vec<Tick> {
        let mut computed = Vec::new();
        let given = Given::new(Program::new(text));
        let mut of = |versions: &[Version<'_>]| {
            let mut session = Session::begin(&versions[0], 0, 0, false, &Computer::default())?;
            let Session {
                running,
                post,
                lights,
                ..
            } = &mut session;
            let mut islands = running.iter_mut();
            let island = islands.find(|island| island.name != "main");
            let island = island.expect("it has one");
            for _ in 0..ticks {
                let around = (&mut *post, &mut *lights);
                let tick = turn(&versions[0], 0, island, around, By::of(None))?;
                computed.push(tick);
            }
            Ok(())
        };
        let outcome = of_versions(&[text], &[], given, &Recording::ticks(1), |block, _, _| {
            of(block.versions)
        });
        assert!(outcome.is_ok(), "{text}\n{outcome:?}");
        computed
    }

    /// TIME-49, STATE-34, STATE-48: a tick begins every 36 310 200 seconds, so what counts a time lies one tick later just
    /// below the longest `Duration`, and from the next on it stands there. What an operator counts for itself goes on.
    #[test]
    fn a_counted_time_stays_at_its_bound() {
        let text = "(OscIn pult :port 9000 :out [(x Float :init 0.0)])
            (Timeline stueck (Marker m 0:01))
            (defenum Z (A) (B))
            (defisland langsam :tick (block 363102000 :of 10) :replicate :exact
              :out [(holds (List Bool) :init (list Bool))]
              (let [longest (seconds 1000000000000.0)
                    z (states (A) ((A) (to (B) :when false)))
                    y (states (A) ((A) (to (B) :when (= (state-time) longest))))
                    k (+ (prev k -1) 1)
                    counted (if (= k 0) (seconds 0.0) (if (= k 1) tick-dt longest))
                    beats (+ (prev beats 0) (if (pulse-rate 0.00000001) 1 0))
                    late (if (< k 3) 0 1)]
                (send [(= tick-dt (seconds 36310200.0))
                       (= (time-true true) counted) (= (since-enter) counted) (= (state-time z) counted)
                       (= (playhead stueck) counted) (= (age pult) counted)
                       (= (time-scaled 1.0) now) (= (seconds (time-scaled -2.0)) (* -2.0 (seconds now)))
                       (= (is y B) (> k 1))
                       (= beats (+ 1 (floor-int (* 0.00000001 (seconds now)))))
                       (= (debounce late 100000000.0) (if (< k 6) 0 1))
                       (= (delay k 72620400.0 :max 200000000.0) (if (< k 2) 0 (- k 2)))] -> holds)))
            1";
        let ticks = ticks_of_the_island(text, 9);
        for (k, tick) in ticks.iter().enumerate() {
            let [holds] = &tick.effects[..] else {
                panic!("{:?}", tick.effects);
            };
            let Value::List(holds) = &holds.value else {
                panic!("{holds:?}");
            };
            assert!(!holds.is_empty());
            for (which, holds) in holds.iter().enumerate() {
                assert_eq!(*holds, Value::Bool(true), "{which} in tick {k}");
            }
        }
    }
}
