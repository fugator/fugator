//! Islands (`60-islands`): how a `defisland` is written, what the checker finds on it, when the
//! ticks of each island begin, and the run of all islands of a program beside each other.
//!
//! Each island has a clock of its own ([`Clock`]) and state of its own (ISLAND-19). The run takes
//! the ticks in the order of their begin, those that begin at one time in the order of the names
//! of their islands (ISLAND-25); what a tick sends leaves when it begins, and a tick reads what
//! was sent before it (ISLAND-03, `port.rs`). So the order among ticks of one time has no effect
//! on what they read. A run ends with the last tick of `main` that its recording holds.
//!
//! Where the model is not determined, the engine stops: at a word of the head that another
//! package brings (ISLAND-12) and at the display clock with `:replicate :exact`.

use crate::check::{Checked, Checker, LINE_OF_A_FINDING, Node, unit_before_last};
use crate::compute::{self, Cells};
use crate::effect::Goal;
use crate::leaf::{self, Kind};
use crate::port::{Entry, Owner, Post, Turn};
use crate::read::{Bracket, Item, Tree};
use crate::scope::{Context, Role, Scoped, Step, Walk, finding};
use crate::{Input, Recording, Tick};

/// The units of show time in a second (ISLAND-01).
pub(crate) const SECOND: i128 = 254_016_000_000;

/// 100 ms, the longest `tick-dt` outside `:exact` (ISLAND-28).
const MAX_DT: i128 = SECOND / 10;

/// The box of the model at what several machines make of an island.
const CLUSTER: &str = "cluster";
/// The box of the model at a run without a clock of its own.
const OFFLINE: &str = "offline";
/// The reason to stop at a clock with more ticks in a second than show time has units.
const FAST: &str = "faster clocks than the engine counts";

/// The words of the head of an island (ISLAND-09, ISLAND-11, ISLAND-12), each with the box of the
/// model where another package says what it does.
const WORDS: [(&str, Option<&str>); 15] = [
    (":tick", None),
    (":block", None),
    (":in", None),
    (":out", None),
    (":replicate", None),
    (":resume", None),
    (":max-dt", Some("time-values")),
    (":on-overrun", Some("overrun")),
    (":max-catchup", Some("overrun")),
    (":nan-guard", Some("non-finite")),
    (":phase", Some("phase")),
    (":size", Some("island-rasters")),
    (":runs-on", Some(CLUSTER)),
    (":placement", Some(CLUSTER)),
    (":reanchor", Some(CLUSTER)),
];

/// Where the ticks of an island lie in show time, and when they begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Clock {
    /// Ticks in a second; on the block clock samples in a second (ISLAND-21).
    rate: i128,
    /// On the block clock the samples of a tick, else 1.
    step: i128,
    /// On the sample clock the ticks of a block, which begin together (ISLAND-22), else 1.
    block: u64,
}

impl Clock {
    /// The clock of a screen, and without one 60 ticks in a second (ISLAND-23).
    pub(crate) const DISPLAY: Clock = Clock::raster(60);
    /// The clock of the island `show` (PORT-27).
    #[expect(dead_code)]
    pub(crate) const SHOW: Clock = Clock::raster(120);

    const fn raster(rate: i128) -> Clock {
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
    exact: bool,
    /// The boxes of the model at the words of its head.
    boxes: Vec<&'static str>,
    /// What stands behind its `:resume`.
    resume: Option<usize>,
    pub(crate) inputs: Vec<Entry>,
    pub(crate) outputs: Vec<Entry>,
    pub(crate) body: Vec<usize>,
}

impl Walk<'_, '_> {
    /// Reads the head of a `defisland` (ISLAND-09 to ISLAND-14, PORT-01); none where it is not
    /// written so.
    pub(crate) fn head_of_island(
        &self,
        node: usize,
        children: &[usize],
    ) -> Result<Option<Island>, &'static str> {
        let text = |k: usize| self.leaf(k);
        let is = |k: usize, kind: Kind| text(k).is_some_and(|t| leaf::kind(t) == kind);
        let Some(&name) = children.get(1).filter(|&&k| is(k, Kind::Name)) else {
            return Ok(None);
        };
        let mut rest = &children[2..];
        let mut pairs: Vec<(&str, usize)> = Vec::new();
        while let Some(word) = rest.first().and_then(|&k| text(k)) {
            if leaf::kind(word) != Kind::Keyword {
                break;
            }
            let Some(&value) = rest.get(1) else {
                return Ok(None);
            };
            let known = WORDS.iter().any(|&(known, _)| known == word);
            if !known || pairs.iter().any(|&(other, _)| other == word) {
                return Ok(None);
            }
            pairs.push((word, value));
            rest = &rest[2..];
        }
        let of = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        let (false, Some(tick)) = (rest.is_empty(), of(":tick")) else {
            return Ok(None);
        };
        let mut raster = false;
        let mut clock = match self.positive(tick)? {
            Some(rate) => {
                raster = true;
                Clock::raster(i128::from(rate))
            }
            None if text(tick) == Some(":display") => Clock::DISPLAY,
            None => match self.block_clock(tick)? {
                Some(clock) => clock,
                None => return Ok(None),
            },
        };
        if let Some(block) = of(":block") {
            match self.positive(block)? {
                Some(block) if raster => clock.block = block,
                _ => return Ok(None),
            }
        }
        if clock.rate > SECOND || clock.step > SECOND {
            return Err(FAST);
        }
        let exact = of(":replicate").and_then(text) == Some(":exact");
        let mut boxes: Vec<&'static str> = Vec::new();
        for (word, value) in &pairs {
            boxes.extend(WORDS.iter().find(|w| w.0 == *word).and_then(|w| w.1));
            if *word == ":replicate" && text(*value) != Some(":exact") {
                boxes.push(CLUSTER);
            }
        }
        if exact && text(tick) == Some(":display") {
            boxes.push(OFFLINE);
        }
        let (Some(inputs), Some(outputs)) = (
            self.entries(of(":in"), true),
            self.entries(of(":out"), false),
        ) else {
            return Ok(None);
        };
        Ok(Some(Island {
            node,
            name: text(name).expect("a name").to_string(),
            clock,
            samples: of(":block").is_some(),
            exact,
            boxes,
            resume: of(":resume"),
            inputs,
            outputs,
            body: rest.to_vec(),
        }))
    }

    /// A whole number above 0, written as a literal.
    fn positive(&self, node: usize) -> Result<Option<u64>, &'static str> {
        let Some(text) = self.leaf(node).filter(|t| leaf::kind(t) == Kind::Number) else {
            return Ok(None);
        };
        if text.contains('.') || text.starts_with('-') || text.bytes().all(|b| b == b'0') {
            return Ok(None);
        }
        text.parse().map(Some).map_err(|_| FAST)
    }

    /// `(block n :of f)` (ISLAND-10).
    fn block_clock(&self, node: usize) -> Result<Option<Clock>, &'static str> {
        let Item::Seq {
            bracket: Bracket::Round,
            children,
        } = &self.tree.nodes()[node].item
        else {
            return Ok(None);
        };
        let &[head, samples, of, rate] = children.as_slice() else {
            return Ok(None);
        };
        if self.leaf(head) != Some("block") || self.leaf(of) != Some(":of") {
            return Ok(None);
        }
        let (samples, rate) = (self.positive(samples)?, self.positive(rate)?);
        Ok(samples.zip(rate).map(|(samples, rate)| Clock {
            rate: i128::from(rate),
            step: i128::from(samples),
            block: 1,
        }))
    }

    /// A `defisland` where the walk meets it: first what stands under `:init` in its head, which
    /// sees no input, then its inputs and its body.
    pub(crate) fn island_form(&mut self, node: usize) {
        if self.tree.tops().binary_search(&node).is_err() {
            return self.broken(node, "E-FORM-04");
        }
        let Some(index) = self.out.outside.island_at(node) else {
            return self.broken(node, "E-FORM-03");
        };
        let island = self.out.outside.islands[index].clone();
        if !matches!(self.out.roles[node], Role::Island(_)) {
            self.out.roles[node] = Role::Island(index);
            self.of_island(index, &island);
            self.output_entries(index);
            self.steps.push(Step::Enter(node, Context::default()));
            let entries = island.inputs.iter().chain(&island.outputs).rev();
            for init in entries.filter_map(|entry| entry.init) {
                self.steps.push(Step::Enter(init, Context::default()));
            }
            return;
        }
        let names: Vec<usize> = island.inputs.iter().map(|entry| entry.name).collect();
        for (k, entry) in island.inputs.iter().enumerate() {
            self.input(index, k);
            self.out.order.push(entry.name);
        }
        self.sequence(node, &names, &island.body);
    }

    /// What the checker finds on the head of an island.
    fn of_island(&mut self, index: usize, island: &Island) {
        let line = self.line(island.node);
        for reason in &island.boxes {
            self.open(reason);
        }
        if island.name == "show" {
            self.open(CLUSTER);
        }
        let mut found = Vec::new();
        if matches!(island.name.as_str(), "main" | "system") {
            found.push(finding("E-NAME-05", line));
        }
        let before = &self.out.outside.islands[..index];
        if before.iter().any(|other| other.name == island.name) {
            found.push(finding("E-NAME-02", line));
        }
        // STORE-25.
        if let Some(value) = island.resume {
            if !matches!(self.leaf(value), Some("true" | "false")) {
                found.push(finding("E-FORM-03", self.line(value)));
            }
        }
        // PORT-02, the names under `:in` with the other names an island binds.
        for (k, entry) in island.outputs.iter().enumerate() {
            let twice = |other: &Entry| other.word == entry.word;
            if island.outputs[..k].iter().any(twice) {
                found.push(finding("E-NAME-02", self.line(entry.node)));
            }
        }
        if island
            .inputs
            .iter()
            .any(|entry| self.line(entry.node) != self.line(entry.name))
        {
            self.unstated(LINE_OF_A_FINDING);
        }
        // ISLAND-31.
        if !island.exact && SECOND * island.clock.step > MAX_DT * island.clock.rate {
            found.push(finding("W-HINWEIS-09", line));
        }
        self.out.repeated.append(&mut found);
    }
}

impl Checker {
    /// An island: each expression of its body before the last has the type `Unit` (LET-12), and
    /// what stands under `:init` in its head is an expression by itself.
    pub(crate) fn island(
        &mut self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        island: usize,
        known: &[Node],
    ) {
        let island = &scoped.outside.islands[island];
        if let Some((_, before)) = island.body.split_last() {
            unit_before_last(self, tree, scoped, known, before);
        }
    }
}

/// One island in a run, `main` and `show` among them.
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
    let mut post = Post::new(tree, scoped)?;
    let mut ticks = Vec::new();
    let mut wanted = 0;
    for input in recording.inputs() {
        match input {
            Input::Tick => wanted += 1,
        }
        // Every tick that begins before the next one of `main` does.
        let end = Clock::DISPLAY.begins(wanted);
        loop {
            let begins = |island: &Running<'_>| island.clock.begins(island.begun);
            let now = running.iter().map(begins).min().expect("main runs");
            if now >= end {
                break;
            }
            for island in &mut running {
                while begins(island) == now {
                    let tick = turn(tree, scoped, checked, island, &mut post)?;
                    ticks.extend(Some(tick).filter(|_| island.owner == Owner::Main));
                }
            }
            post.forget(&counts(&running));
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
) -> Result<Tick, &'static str> {
    let k = island.begun;
    island.begun += 1;
    let mut turn = Turn {
        owner: island.owner,
        k,
        clock: island.clock,
        samples: island.samples,
        elements: &checked.elements,
        post,
    };
    let cells = &mut island.cells;
    let floats = &checked.floats;
    let (value, sent) = compute::tick(tree, scoped, floats, &island.roots, cells, &mut turn)?;
    let mut effects = Vec::new();
    for (goal, effect) in sent {
        if let Goal::Main(output) | Goal::Own(output) = goal {
            let (sent, leaves) = (island.clock.time(k), island.clock.begins(k));
            post.send(output, sent, leaves, &effect.value);
        }
        effects.push(effect);
    }
    Ok(Tick { value, effects })
}
