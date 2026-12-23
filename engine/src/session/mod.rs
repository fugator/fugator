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

mod live;
mod swap;

use std::collections::HashSet;
use std::ops::ControlFlow;

use crate::block::{Kind, Stage};
use crate::check::Checked;
use crate::compute::{self, Cells};
use crate::effect::Goal;
use crate::island::Clock;
use crate::kernel::Device;
use crate::module::Modules;
use crate::part::FAULT;
use crate::port::{Owner, Post, Turn};
use crate::read::Tree;
use crate::scope::Scoped;
use crate::source::{Script, Show};
use crate::{Input, Recording, Tick};

pub(crate) use live::play;

/// The box of the model where an island would begin after a restart at another time than the restart.
const TIME_VALUES: &str = "time-values";

/// A program that the checker has passed.
pub(crate) struct Version<'b> {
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
}

/// One island in a run, `main` among them; `show` is a [`Show`].
struct Running<'v> {
    owner: Owner,
    name: &'v str,
    clock: Clock,
    samples: bool,
    exact: bool,
    /// What a tick computes: the inputs, then the expressions.
    roots: Vec<usize>,
    /// How many ticks have begun.
    begun: u64,
    /// The number of its first tick in this run (RAND-03).
    first: Option<u64>,
    /// It has gone on over a restart (STORE-23).
    resumed: bool,
    cells: Cells,
}

impl Running<'_> {
    fn begins(&self) -> i128 {
        self.clock.begins(self.begun)
    }
}

/// A run: a version of the program, and what of it changes from tick to tick.
struct Session<'v> {
    version: &'v Version<'v>,
    /// Its number among the runs of the block (ID-03).
    number: u32,
    /// In the order of their names.
    running: Vec<Running<'v>>,
    show: Option<Show>,
    post: Post,
    /// The names of the islands that ended with a swap.
    gone: HashSet<String>,
}

/// Computes programs without an error for each tick of the recording: the first, and then as the
/// stages say. The ticks of `main` are those of the recording; the other islands go along. `each`
/// gets what `main` does in a tick as soon as it is computed, and can break the run off.
pub(crate) fn run(
    versions: &[Version<'_>],
    stages: &[Stage],
    recording: &Recording,
    script: &Script<'_>,
    mut device: Option<&mut (dyn Device + 'static)>,
    each: &mut dyn FnMut(Tick) -> ControlFlow<()>,
) -> Result<(), &'static str> {
    let mut session = Session::begin(&versions[0], 0, 0, script, !stages.is_empty())?;
    let mut stages = stages.iter().peekable();
    let mut ticks = Vec::new();
    let mut wanted = 0;
    for input in recording.inputs() {
        match input {
            Input::Tick => wanted += 1,
            Input::Script(_) => continue,
        }
        if let Some(stage) = stages.next_if(|stage| stage.after < wanted) {
            let version = &versions[stage.version];
            session = match stage.kind {
                Kind::Restart => session.restarted(version, stage.confirm)?,
                Kind::Swap => session.swapped(version, stage.confirm)?,
            };
        }
        // Every tick that begins before the next one of `main` does.
        let end = Clock::DISPLAY.begins(wanted as u64);
        while let Some(now) = session.next().filter(|&now| now < end) {
            session.compute(now, &mut ticks, device.as_deref_mut())?;
            // A version to come may have an island that reads what no one here reads again.
            if stages.peek().is_none() {
                session.forget();
            }
        }
        if ticks.drain(..).try_for_each(&mut *each).is_break() {
            break;
        }
    }
    Ok(())
}

impl<'v> Session<'v> {
    /// A run of this version from time `now` on: each island begins without state, with its first
    /// tick from then on. Another version may follow where the cells keep everything.
    fn begin(
        version: &'v Version<'v>,
        number: u32,
        now: i128,
        script: &Script<'_>,
        keeps: bool,
    ) -> Result<Self, &'static str> {
        let Version {
            tree,
            scoped,
            checked,
            ..
        } = version;
        let main = Running {
            owner: Owner::Main,
            name: "main",
            clock: Clock::DISPLAY,
            samples: false,
            exact: false,
            roots: scoped.main(tree),
            begun: Clock::DISPLAY.first_from(now),
            first: None,
            resumed: false,
            cells: Cells::new(keeps),
        };
        let mut running = vec![main];
        for (index, island) in scoped.outside.islands.iter().enumerate() {
            let inputs = island.inputs.iter().map(|entry| entry.name);
            running.push(Running {
                owner: Owner::Island(index),
                name: &island.name,
                clock: island.clock,
                samples: island.samples,
                exact: island.exact,
                roots: inputs.chain(island.body.iter().copied()).collect(),
                begun: island.clock.first_from(now),
                first: None,
                resumed: false,
                cells: Cells::new(keeps),
            });
        }
        running.sort_by_key(|island| island.name);
        let show = || Show::begin(tree, scoped, checked, script, now);
        Ok(Session {
            version,
            number,
            running,
            show: Show::is_in(scoped, script).then(show).transpose()?,
            post: Post::new(tree, scoped)?,
            gone: HashSet::new(),
        })
    }

    /// When the next tick of `main` begins: a restart and a swap take effect then.
    fn now(&self) -> i128 {
        let mut islands = self.running.iter();
        let main = islands.find(|island| island.owner == Owner::Main);
        main.expect("main runs").begins()
    }

    /// The next time at which a tick begins.
    fn next(&self) -> Option<i128> {
        let islands = self.running.iter().map(Running::begins);
        islands.chain(self.show.iter().map(Show::begins)).min()
    }

    /// Computes the ticks that begin at this time, and gives what `main` does.
    fn compute(
        &mut self,
        now: i128,
        ticks: &mut Vec<Tick>,
        mut device: Option<&mut (dyn Device + 'static)>,
    ) -> Result<(), &'static str> {
        let Session {
            version,
            number,
            running,
            show,
            post,
            ..
        } = self;
        if let Some(show) = show.as_mut().filter(|show| show.begins() == now) {
            show.turn(post)?;
        }
        for island in running {
            while island.begins() == now {
                let tick = turn(version, *number, island, post, device.as_deref_mut())?;
                if island.owner == Owner::Main {
                    ticks.push(tick);
                }
            }
        }
        Ok(())
    }

    fn forget(&mut self) {
        let islands = &self.running;
        self.post.forget(|| {
            let islands = islands.iter();
            islands.map(|island| (island.clock, island.begun)).collect()
        });
    }

    /// The host starts anew, before the next tick of `main`: `main` and every island that does not
    /// resume begin as at the first start, and one that does goes on; the `Stored` hold what the run
    /// left, and no message of it arrives (STORE-21 to STORE-24, STORE-28). Then a swap leads to the
    /// version the host starts with, if it is another one (STORE-29).
    fn restarted(self, to: &'v Version<'v>, confirm: bool) -> Result<Self, &'static str> {
        let version = self.version;
        let now = self.now();
        let mut session = Session::begin(version, self.number + 1, now, &Script::default(), true)?;
        session.post.store = self.post.store.left()?;
        for (island, before) in session.running.iter_mut().zip(self.running) {
            let resumes = match island.owner {
                Owner::Island(index) => {
                    version.scoped.outside.islands[index].resumes(&version.tree)
                }
                _ => false,
            };
            if resumes {
                // The model lets no `every-when` run after a restart that a swap has changed, though
                // this one goes on as if it had not stopped.
                if before.cells.waits() {
                    return Err(FAULT);
                }
                *island = before;
                island.resumed = true;
            } else if island.begins() != now {
                // Where its ticks lie then, no sentence says.
                return Err(TIME_VALUES);
            }
        }
        if session
            .show
            .as_ref()
            .is_some_and(|show| show.begins() != now)
        {
            return Err(TIME_VALUES);
        }
        match version.is_the_same(to) {
            true => Ok(session),
            false => session.swapped(to, confirm),
        }
    }
}

/// The next tick of an island, and its messages on their way.
fn turn(
    version: &Version<'_>,
    run: u32,
    island: &mut Running<'_>,
    post: &mut Post,
    device: Option<&mut (dyn Device + 'static)>,
) -> Result<Tick, &'static str> {
    let Version {
        tree,
        scoped,
        checked,
        ..
    } = version;
    let k = island.begun;
    island.begun += 1;
    let mut turn = Turn {
        owner: island.owner,
        name: island.name,
        k,
        since: k - *island.first.get_or_insert(k),
        run,
        clock: island.clock,
        samples: island.samples,
        exact: island.exact,
        elements: &checked.elements,
        post,
        device,
    };
    let cells = &mut island.cells;
    let typed = &checked.typed;
    let (value, sent) = compute::tick(tree, scoped, typed, &island.roots, cells, &mut turn)?;
    let mut effects = Vec::new();
    for (goal, effect) in sent {
        let (sent, leaves) = (island.clock.time(k), island.clock.begins(k));
        match goal {
            Goal::Main(output) | Goal::Own(output) => {
                post.send(output, sent, leaves, &effect.value)?;
            }
            Goal::Stored(stored) => {
                let stored = &scoped.outside.stored.all[stored];
                let store = &mut post.store;
                store.save(stored, island.name, (sent, leaves), &effect.value)?;
            }
            Goal::None => {}
        }
        effects.push(effect);
    }
    Ok(Tick { value, effects })
}
