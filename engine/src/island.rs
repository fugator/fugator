//! Islands (`60-islands`): when the ticks of each island begin, and the run of all islands of a
//! program beside each other.
//!
//! Each island has a clock of its own ([`Clock`]) and state of its own (ISLAND-19). The run takes
//! the ticks in the order of their begin, those that begin at one time in the order of the names
//! of their islands (ISLAND-25). In this run a tick takes no time: it is done when it begins, and
//! so what it sends leaves then (ISLAND-07), and a tick reads what was sent before it (ISLAND-03,
//! `port.rs`). So the order among ticks of one time has no effect
//! on what they read. A run ends with the last tick of `main` that its recording holds.

use crate::check::Checked;
use crate::compute::{self, Cells};
use crate::effect::Goal;
use crate::kernel::Device;
use crate::port::{Entry, Owner, Post, Turn};
use crate::read::Tree;
use crate::scope::Scoped;
use crate::source::{Script, Show};
use crate::{Input, Recording, Tick};

/// The units of show time in a second (ISLAND-01).
pub(crate) const SECOND: i128 = 254_016_000_000;

/// 100 ms, the longest `tick-dt` outside `:exact` (ISLAND-28).
pub(crate) const MAX_DT: i128 = SECOND / 10;

/// Where the ticks of an island lie in show time, and when they begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Clock {
    /// Ticks in a second; on the block clock samples in a second (ISLAND-21).
    pub(crate) rate: i128,
    /// On the block clock the samples of a tick, else 1.
    pub(crate) step: i128,
    /// On the sample clock the ticks of a block, which begin together (ISLAND-22), else 1.
    pub(crate) block: u64,
}

impl Clock {
    /// The clock of a screen, and without one 60 ticks in a second (ISLAND-23).
    pub(crate) const DISPLAY: Clock = Clock::raster(60);
    /// The clock of the island `show` (PORT-27).
    pub(crate) const SHOW: Clock = Clock::raster(120);

    pub(crate) const fn raster(rate: i128) -> Clock {
        Clock {
            rate,
            step: 1,
            block: 1,
        }
    }

    /// How many samples a block has.
    pub(crate) fn block(&self) -> u64 {
        self.block
    }

    /// The show time of tick `k` (ISLAND-01, ISLAND-21).
    pub(crate) fn time(&self, k: u64) -> i128 {
        i128::from(k) * self.step * SECOND / self.rate
    }

    /// When tick `k` begins: with the first tick of its block.
    pub(crate) fn begins(&self, k: u64) -> i128 {
        self.time(k - k % self.block)
    }

    /// The first tick whose time lies after `t`, for a `t` that is not before the show.
    fn after(&self, t: i128) -> u64 {
        let k = ((t + 1) * self.rate - 1) / (self.step * SECOND) + 1;
        u64::try_from(k).unwrap_or(u64::MAX)
    }

    /// How many ticks have begun at time `t`: all of each block that has.
    fn begun(&self, t: i128) -> u64 {
        self.after(t).div_ceil(self.block) * self.block
    }

    /// The tick that reads a message with this send time that leaves at `leaves`: the first after
    /// its send time that has not begun by then (ISLAND-03, ISLAND-05, ISLAND-32), and for events
    /// on the sample clock so many samples later (ISLAND-33).
    pub(crate) fn arrival(&self, sent: i128, leaves: i128, offset: u64) -> u64 {
        let sent = sent + i128::from(offset) * SECOND / self.rate;
        self.after(sent).max(self.begun(leaves))
    }

    /// `tick-dt` in tick `k`: the time since the tick before, in the first tick the time to the
    /// second (ISLAND-27, ISLAND-29), outside `:exact` at most 100 ms (ISLAND-28).
    pub(crate) fn tick_dt(&self, k: u64, exact: bool) -> i128 {
        let k = k.max(1);
        let period = self.time(k) - self.time(k - 1);
        if exact { period } else { period.min(MAX_DT) }
    }
}

/// An island as it is written on the top level.
#[derive(Clone, Debug)]
pub(crate) struct Island {
    /// Its `defisland`.
    pub(crate) node: usize,
    pub(crate) name: String,
    pub(crate) clock: Clock,
    /// It computes on the sample clock (ISLAND-22).
    pub(crate) samples: bool,
    /// `:replicate :exact` (ISLAND-13).
    pub(crate) exact: bool,
    /// The boxes of the model at the words of its head.
    pub(crate) boxes: Vec<&'static str>,
    /// What stands behind its `:resume`.
    pub(crate) resume: Option<usize>,
    pub(crate) inputs: Vec<Entry>,
    pub(crate) outputs: Vec<Entry>,
    pub(crate) body: Vec<usize>,
}

/// One island in a run, `main` among them; `show` is a [`Show`].
struct Running<'s> {
    owner: Owner,
    name: &'s str,
    clock: Clock,
    samples: bool,
    /// What a tick computes: the inputs, then the expressions.
    roots: Vec<usize>,
    /// How many ticks have begun.
    begun: u64,
    cells: Cells,
}

/// Computes a program without an error for each tick of the recording. The ticks of `main` are
/// those of the recording; the other islands go along.
pub(crate) fn run(
    tree: &Tree<'_>,
    scoped: &Scoped,
    checked: &Checked,
    recording: &Recording,
    script: &Script<'_>,
    mut device: Option<&mut (dyn Device + 'static)>,
) -> Result<Vec<Tick>, &'static str> {
    let main = Running {
        owner: Owner::Main,
        name: "main",
        clock: Clock::DISPLAY,
        samples: false,
        roots: scoped.main(tree),
        begun: 0,
        cells: Cells::default(),
    };
    let mut running = vec![main];
    for (index, island) in scoped.outside.islands.iter().enumerate() {
        let inputs = island.inputs.iter().map(|entry| entry.name);
        running.push(Running {
            owner: Owner::Island(index),
            name: &island.name,
            clock: island.clock,
            samples: island.samples,
            roots: inputs.chain(island.body.iter().copied()).collect(),
            begun: 0,
            cells: Cells::default(),
        });
    }
    running.sort_by_key(|island| island.name);
    let mut show = Show::begin(tree, scoped, checked, script)?;
    let mut post = Post::new(tree, scoped)?;
    let mut ticks = Vec::new();
    let mut wanted = 0;
    for input in recording.inputs() {
        match input {
            Input::Tick => wanted += 1,
            Input::Script(_) => continue,
        }
        // Every tick that begins before the next one of `main` does.
        let end = Clock::DISPLAY.begins(wanted);
        loop {
            let begins = |island: &Running<'_>| island.clock.begins(island.begun);
            let now = running.iter().map(begins).min().expect("main runs");
            let now = show.iter().map(Show::begins).fold(now, i128::min);
            if now >= end {
                break;
            }
            if let Some(show) = show.as_mut().filter(|show| show.begins() == now) {
                show.turn(&mut post)?;
            }
            for island in &mut running {
                while begins(island) == now {
                    let device = device.as_deref_mut();
                    let tick = turn(tree, scoped, checked, island, &mut post, device)?;
                    if island.owner == Owner::Main {
                        ticks.push(tick);
                    }
                }
            }
            post.forget(|| counts(&running));
        }
    }
    Ok(ticks)
}

/// For each island its clock and how many of its ticks have begun.
fn counts(running: &[Running<'_>]) -> Vec<(Clock, u64)> {
    let islands = running.iter();
    islands.map(|island| (island.clock, island.begun)).collect()
}

/// The next tick of an island, and its messages on their way.
fn turn(
    tree: &Tree<'_>,
    scoped: &Scoped,
    checked: &Checked,
    island: &mut Running<'_>,
    post: &mut Post,
    device: Option<&mut (dyn Device + 'static)>,
) -> Result<Tick, &'static str> {
    let k = island.begun;
    island.begun += 1;
    let mut turn = Turn {
        owner: island.owner,
        k,
        clock: island.clock,
        samples: island.samples,
        exact: matches!(island.owner, Owner::Island(index) if scoped.outside.islands[index].exact),
        elements: &checked.elements,
        post,
        device,
    };
    let cells = &mut island.cells;
    let typed = &checked.typed;
    let (value, sent) = compute::tick(tree, scoped, typed, &island.roots, cells, &mut turn)?;
    let mut effects = Vec::new();
    for (goal, effect) in sent {
        if let Goal::Main(output) | Goal::Own(output) = goal {
            let (sent, leaves) = (island.clock.time(k), island.clock.begins(k));
            post.send(output, sent, leaves, &effect.value)?;
        }
        effects.push(effect);
    }
    Ok(Tick { value, effects })
}
