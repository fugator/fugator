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
mod beside;
mod gap;
mod leaves;
mod left;
mod live;
mod swap;

use std::ops::ControlFlow;
use std::time::{Duration, Instant};

use crate::behind::{Took, Watch};
use crate::block::{Kind, Stage};
use crate::check::Checked;
use crate::civil::WallClock;
use crate::compute::{self, Cells, Costs, Glances, Ways};
use crate::device::Shows;
use crate::earlier::{Before, Reads};
use crate::effect::Goal;
use crate::island::{Clock, Limit, Moment, Pulse};
use crate::kernel::By;
use crate::light::Lights;
use crate::media::Played;
use crate::module::Modules;
use crate::pace::{Computer, Host, Rate};
use crate::port::{Owner, Post, Turn};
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
use left::Rest;
pub(crate) use live::{After, Judged, Loaded, play};

/// The box of the model where an island would begin after a restart at another time than the restart.
const TIME_VALUES: &str = "time-values";
/// The reason to stop at a restart of the computer while a script says that it stands still.
const IN_A_STANDSTILL: &str = "a restart while the computer stands still";

/// A program that the checker has passed.
pub(crate) struct Version<'b> {
    pub(crate) text: &'b str,
    /// How large its picture is.
    pub(crate) size: Size,
    /// The modules of the program as one tree, before any `|>` in it is written out.
    pub(crate) written: Tree<'b>,
    pub(crate) modules: &'b Modules,
    pub(crate) tree: Tree<'b>,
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
    /// It has gone on over a restart (STORE-23).
    resumed: bool,
    /// It lags, and its next tick says which expression takes longest (LAG-31).
    lags: bool,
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
    /// When the next tick begins that it computes.
    fn moment(&self) -> Moment {
        self.pulse.moment()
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
    /// The island that sent it, and when its tick began.
    island: String,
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
    mut by: By<'_>,
    found: &mut Vec<usize>,
    each: &mut dyn FnMut(Tick) -> ControlFlow<()>,
) -> Result<(), Halt> {
    let Block {
        versions,
        stages,
        anew,
    } = block;
    let read_again = Shelf::new();
    let (mut version, mut number) = (&versions[0], 0);
    let computer = Computer::of(computer);
    let mut session = Session::begin(version, 0, 0, !stages.is_empty(), &computer)?;
    let show = &mut session.show;
    show.follow(script, version)?;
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
                session.compute(version, now, &mut given, by.again())?;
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
                if let Some(after) = session.swapped([version, to], stage.confirm, &mut ahead)? {
                    (session, version, number) = (after, to, stage.version);
                    has_led = true;
                }
            }
            gap.passes(has_led)?;
        }
    }
    Ok(())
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
            resumed: false,
            lags: false,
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
                resumed: false,
                lags: false,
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
        Ok(Session {
            number,
            running,
            show: Show::begin(tree, scoped, checked, now, computer.clock_of_show())?,
            post: Post::new(tree, scoped, now)?,
            lights: Lights::default(),
            sounds: Sounds::default(),
            computer,
        })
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

    /// When the next tick begins of those that are due before the end, if there is one.
    fn next_before(&self, end: Option<i128>) -> Option<Moment> {
        let islands = self.running.iter().map(Running::moment);
        let moments = islands.chain([self.show.moment()]);
        moments
            .filter(|of| end.is_none_or(|end| of.due < end))
            .min()
    }

    /// No island computes any more what was due before this time.
    fn leaves_out(&mut self, end: i128) {
        for island in &mut self.running {
            island.leaves_out(end);
        }
        self.show.leaves_out(end);
    }

    /// The computer has computed nothing from the first of these times to the second one, and does so again. Where an island
    /// leaves out ticks for that (LAG-02, LAG-08) all go on as after a standstill, and it says so; else it was none.
    fn stands_still(&mut self, version: &Version<'_>, times: [i128; 2]) -> bool {
        let [_, now] = times;
        let leaves_out =
            |of: &Running| (of.pulse).would_leave_out(now, version.catches_up(of.owner));
        let is_one = self.running.iter().any(leaves_out) || self.show.would_leave_out(now);
        if is_one {
            self.computer.stood(times);
            self.keeps_up(version);
        }
        is_one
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

    /// Computes the ticks that begin at this time.
    fn compute(
        &mut self,
        version: &Version<'_>,
        now: Moment,
        given: &mut Given,
        mut by: By<'_>,
    ) -> Result<(), Halt> {
        let Session {
            number,
            running,
            show,
            post,
            lights,
            sounds,
            ..
        } = self;
        show.comes(now.begins, post, version)?;
        if show.moment() == now {
            let told = show.turn(post, version)?;
            let (heard, sampled) = sounds.go_on_in_silence(show.is_dark(), now.begins);
            if let Some(out) = &mut given.out {
                let told = told.into_iter().map(|(sink, message)| Told {
                    sink,
                    island: "show".to_string(),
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
        let mut is_of_main = false;
        for island in running {
            while island.moment() == now {
                let out = given.out.as_mut().map(|out| (&mut *sounds, out));
                let out = (&mut *post, &mut *lights, out);
                let (out, are_there) = samples(version, *number, island, out, by.again())?;
                if are_there {
                    continue;
                }
                let tick = turn(version, *number, island, out, by.again(), show.is_dark())?;
                if island.owner == Owner::Main {
                    given.ticks.push(tick);
                    given.lie.push([now.begins, island.moment().begins]);
                    is_of_main = true;
                }
            }
        }
        post.pictures.get_mut().forget(now.begins);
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
        let mut session = Session::begin(version, self.number + 1, now, true, &self.computer)?;
        let islands = self.resuming(version);
        let rests = islands.map(|island| Rest::of(island, &self.post, version));
        let taken = session.takes_up(rests.collect());
        taken.expect("they are the islands of this version");
        session.post.store = self.post.store.left();
        session.begins_at(version, now)?;
        Ok(session)
    }
}

/// Where goes what a tick sends.
type WaysOut<'o> = (
    &'o mut Post,
    &'o mut Lights,
    Option<(&'o mut Sounds, &'o mut Out)>,
);

/// The next ticks of an island in the clock of samples, all that can be computed at once, and their messages on their
/// way; whether there are any.
fn samples<'o>(
    version: &Version<'_>,
    run: u64,
    island: &mut Running,
    (post, lights, mut out): WaysOut<'o>,
    by: By<'_>,
) -> Result<(WaysOut<'o>, bool), &'static str> {
    let Version {
        tree,
        scoped,
        checked,
        ..
    } = version;
    let (Owner::Island(index), By::Cpu(blocks)) = (island.owner, &by) else {
        return Ok(((post, lights, out), false));
    };
    let outside = &scoped.outside;
    // An instrument asks of each tick to which outputs nothing went.
    if !island.samples || !blocks.samples || outside.has_instruments() {
        return Ok(((post, lights, out), false));
    }
    let (k, leaves, clock) = (
        island.pulse.next(),
        island.pulse.moment(),
        island.pulse.clock(),
    );
    let since = out.is_some().then(Instant::now);
    // Behind a gap one sample counts more than the others.
    if clock.lapse(k, island.last, island.limit).gap() > 0 {
        return Ok(((post, lights, out), false));
    }
    let own = island.lags.then(Costs::of_one_tick);
    let mut turn = Turn {
        owner: island.owner,
        name: &island.name,
        k,
        since: island.ticks,
        run,
        clock,
        samples: true,
        before: &island.before,
        last: island.last,
        limit: island.limit,
        elements: &checked.elements,
        post,
        by,
        glances: None,
        costs: own
            .as_ref()
            .or(island.costs.as_ref().filter(|of| of.is_on())),
    };
    let program = (tree, scoped, &checked.typed);
    let body = (outside.islands[index].node, &island.roots[..]);
    let most = clock.block() - k % clock.block();
    let cells = &mut island.cells;
    let sent = compute::block(program, body, cells, &mut turn, &mut island.ways, most)?;
    let Some(compute::Sent { mut all, ends }) = sent else {
        return Ok(((post, lights, out), false));
    };
    let many = ends.len() as u64;
    let mut begin = 0;
    for (k, &end) in (k..).zip(&ends) {
        let sent = &mut all[begin..end];
        begin = end;
        if let Some((sounds, out)) = &mut out {
            sounds.takes_samples(outside, (island.owner, k, clock), sent, &mut out.sampled);
        }
        // They all lie in one block, and so they are due at once.
        let of = (&*island.name, clock.sends(k), leaves);
        tells(version, of, (post, lights, &mut out), sent)?;
    }
    if let Some(((_, out), since)) = out.as_mut().zip(since) {
        let of_a_sample = |time: Duration| time / u32::try_from(many).unwrap_or(u32::MAX);
        let dearest = own.as_ref().and_then(Costs::dearest);
        let took = Took {
            left_out: 0,
            begins_a_block: k.is_multiple_of(clock.block()),
            time: since.elapsed(),
            dearest: dearest.map(|(node, time)| (node, of_a_sample(time))),
        };
        out.took.push((island.owner, took));
    }
    island.lags &= own.is_none();
    island.last = Some(clock.time(k + many - 1));
    island.pulse.goes_to(k + many);
    island.ticks += many;
    Ok(((post, lights, out), true))
}

/// The next tick of an island, and its messages on their way.
fn turn(
    version: &Version<'_>,
    run: u64,
    island: &mut Running,
    (post, lights, mut out): (&mut Post, &mut Lights, Option<(&mut Sounds, &mut Out)>),
    by: By<'_>,
    is_dark: bool,
) -> Result<Tick, &'static str> {
    let Version {
        tree,
        scoped,
        checked,
        ..
    } = version;
    let since = out.is_some().then(Instant::now);
    let (k, leaves) = (island.pulse.next(), island.pulse.moment());
    let left_out = k - island.pulse.begun();
    island.counts(left_out);
    island.pulse.goes_to(k + 1);
    let last = island.last.replace(island.pulse.clock().time(k));
    post.book.begins(island.owner);
    // A tick is looked at or measured. Of an island whose ticks are all due for a look they take turns.
    // For whoever watches over an island that lags one is measured apart from that (LAG-31): of samples none right behind a
    // gap, which costs more than those that follow.
    let is_due = island.lags && (left_out == 0 || !island.samples);
    let own = is_due.then(Costs::of_one_tick);
    island.lags &= !is_due;
    let is_measured = own.is_none()
        && island.costs.as_ref().is_some_and(Costs::is_on)
        && (!island.is_looked_at || island.was_looked_at);
    island.was_looked_at = island.is_looked_at && !is_measured;
    if let Some(glances) = &mut island.glances {
        glances.look(island.was_looked_at);
    }
    let mut turn = Turn {
        owner: island.owner,
        name: &island.name,
        k,
        since: island.ticks,
        run,
        clock: island.pulse.clock(),
        last,
        samples: island.samples,
        before: &island.before,
        limit: island.limit,
        elements: &checked.elements,
        post,
        by,
        glances: island.glances.as_mut(),
        costs: match &own {
            Some(own) => Some(own),
            None => island.costs.as_ref().filter(|_| is_measured),
        },
    };
    island.ticks += 1;
    let cells = &mut island.cells;
    let typed = &checked.typed;
    let (value, sent, unsent) = {
        let state = (cells, Some(&mut island.ways));
        compute::tick(tree, scoped, typed, &island.roots, state, &mut turn)?
    };
    // What was due and is measured instead is looked at next.
    island.is_looked_at &= is_measured;
    if let Some((sounds, out)) = &mut out {
        match turn.samples {
            true => {
                let of = (turn.owner, turn.k, turn.clock);
                sounds.takes_samples(&scoped.outside, of, &sent, &mut out.sampled);
            }
            false => out.heard.extend(sounds.hear((tree, scoped), &turn, &sent)),
        }
    }
    let dearest = own.as_ref().and_then(Costs::dearest);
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
            island: island.name.clone(),
            lacks: lacks.collect(),
        });
    }
    let of = (&*island.name, island.pulse.clock().sends(k), leaves);
    tells(version, of, (&mut *post, &mut *lights, &mut out), &sent)?;
    let effects = sent.into_iter().map(|(_, effect)| effect).collect();
    if let Some(((_, out), since)) = out.zip(since) {
        let took = Took {
            left_out,
            begins_a_block: k.is_multiple_of(island.pulse.clock().block()),
            time: since.elapsed(),
            dearest,
        };
        out.took.push((island.owner, took));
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

/// Brings what a tick has sent on its way.
fn tells(
    version: &Version<'_>,
    (name, sent, leaves): (&str, i128, Moment),
    (post, lights, out): (&mut Post, &mut Lights, &mut Option<(&mut Sounds, &mut Out)>),
    all: &[(Goal, Effect)],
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
                        leaves: leaves.begins,
                        wall_clock: post
                            .clock
                            .as_ref()
                            .and_then(|clock| clock.tells(leaves.begins)),
                        message: effect.value.clone(),
                    });
                }
            }
            Some(sink) => {
                let shines = (sent.max(leaves.begins), leaves.begins);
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
                let around = (&mut *post, &mut *lights, None);
                let tick = turn(&versions[0], 0, island, around, By::of(None), false)?;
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
