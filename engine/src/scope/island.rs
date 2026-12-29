//! `defisland` (`60-islands`): how an island is written (ISLAND-09 to ISLAND-14) and what the
//! checker finds on its head.
//!
//! The model is not determined at a word of the head that another package brings (ISLAND-12) and at
//! the display clock with `:replicate :exact`.

use super::events::Paths;
use super::{Context, Frame, Role, Scoped, Step, Walk};
use crate::calls::LARGE;
use crate::island::{CATCHUP, Clock, FAST, Island, MAX_DT, SECOND};
use crate::leaf::{self, Kind};
use crate::part::ISLAND_RASTERS;
use crate::read::Tree;
use crate::time;

/// The box of the model at what several machines make of an island.
const CLUSTER: &str = "cluster";
/// The box of the model at a run without a clock of its own.
const OFFLINE: &str = "offline";

/// The words of the head of an island (ISLAND-09, ISLAND-11, ISLAND-12), each with the box of the
/// model where another package says what it does.
pub(super) const WORDS: [(&str, Option<&str>); 15] = [
    (":tick", None),
    (":block", None),
    (":in", None),
    (":out", None),
    (":replicate", None),
    (":resume", None),
    (":max-dt", None),
    (":on-overrun", None),
    (":max-catchup", None),
    (":nan-guard", None),
    (":phase", Some("phase")),
    (":size", Some(ISLAND_RASTERS)),
    (":runs-on", Some(CLUSTER)),
    (":placement", Some(CLUSTER)),
    (":reanchor", Some(CLUSTER)),
];

impl Walk<'_, '_> {
    /// Reads the head of a `defisland` (ISLAND-09 to ISLAND-14, PORT-01); none where it is not
    /// written so.
    pub(super) fn head_of_island(&mut self, node: usize, children: &[usize]) -> Option<Island> {
        let name = self.name(*children.get(1)?)?;
        let tree = self.tree;
        let text = |k: usize| tree.leaf(k);
        let mut rest = &children[2..];
        let mut pairs: Vec<(&str, usize)> = Vec::new();
        while let Some(word) = rest.first().and_then(|&k| tree.keyword(k)) {
            let &value = rest.get(1)?;
            let known = WORDS.iter().any(|&(known, _)| known == word);
            if !known || pairs.iter().any(|&(other, _)| other == word) {
                return None;
            }
            pairs.push((word, value));
            rest = &rest[2..];
        }
        if rest.is_empty() {
            return None;
        }
        let of = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        let tick = of(":tick")?;
        let rate = self.positive(tick);
        let display = text(tick) == Some(":display");
        let mut clock = match rate {
            Some(rate) => Clock::raster(rate),
            None if display => Clock::DISPLAY,
            None => self.block_clock(tick)?,
        };
        if let Some(block) = of(":block") {
            rate?;
            let block = self.positive(block)?;
            clock.block = u64::try_from(block).unwrap_or(u64::MAX);
        }
        if clock.rate > SECOND || clock.step > SECOND || clock.block == u64::MAX {
            self.unstated(FAST);
            clock = Clock::DISPLAY;
        }
        let longest = match of(":max-dt") {
            Some(node) => self.above_zero(node)?,
            None => MAX_DT,
        };
        // The clock of the display does not catch up, and that of samples only where its head says how far (LAG-08).
        let skips = of(":on-overrun").and_then(text) == Some(":skip") || of(":block").is_some();
        let catches_up = match of(":max-catchup").and_then(|node| self.seconds(node)) {
            Some(longest) => longest,
            None if skips || display => 0,
            None => CATCHUP,
        };
        let exact = of(":replicate").and_then(text) == Some(":exact");
        let mut boxes: Vec<&'static str> = Vec::new();
        for (word, value) in &pairs {
            boxes.extend(WORDS.iter().find(|w| w.0 == *word).and_then(|w| w.1));
            if *word == ":replicate" && text(*value) != Some(":exact") {
                boxes.push(CLUSTER);
            }
        }
        if exact && display {
            boxes.push(OFFLINE);
        }
        let entries = |side: &str, words: &[&str]| match of(side) {
            Some(vector) => self.entries(vector, words),
            None => Some(Vec::new()),
        };
        Some(Island {
            node,
            name: name.to_string(),
            clock,
            display,
            samples: of(":block").is_some(),
            blocks: rate.is_none() && !display,
            exact,
            longest,
            catches_up,
            boxes,
            resume: of(":resume"),
            guard: of(":nan-guard"),
            catchup: of(":max-catchup"),
            overrun: of(":on-overrun"),
            size: of(":size"),
            inputs: entries(":in", &[":from", ":init", ":read", ":offset", ":on"])?,
            outputs: entries(":out", &[":init", ":to"])?,
            body: rest.to_vec(),
        })
    }

    /// A whole number above 0, written as a literal. One that is larger than a clock counts is as good as the
    /// largest.
    fn positive(&self, node: usize) -> Option<i128> {
        let counted = self.counted(node)?;
        Some(i128::try_from(counted).unwrap_or(i128::MAX))
    }

    /// A number above 0, written as a literal: so many seconds (ISLAND-40, ISLAND-41).
    fn above_zero(&self, node: usize) -> Option<i128> {
        let text = self.leaf(node)?;
        let is_above = leaf::kind(text) == Kind::Number && text.parse::<f32>().ok()? > 0.0;
        is_above.then(|| self.seconds(node))?
    }

    /// A number from 0 on, written as a literal: so many seconds.
    fn seconds(&self, node: usize) -> Option<i128> {
        let text = self.leaf(node)?;
        if leaf::kind(text) != Kind::Number {
            return None;
        }
        let seconds: f32 = text.parse().ok()?;
        let units = match text.contains('.') {
            true => time::of_float(seconds),
            false => time::of_int(text.parse().unwrap_or(i32::MAX)),
        };
        (seconds >= 0.0).then(|| units.into())
    }

    /// `(block n :of f)` (ISLAND-10).
    fn block_clock(&self, node: usize) -> Option<Clock> {
        let &[head, samples, of, rate] = self.tree.call_of(node)? else {
            return None;
        };
        if self.leaf(head) != Some("block") || self.leaf(of) != Some(":of") {
            return None;
        }
        Some(Clock {
            step: self.positive(samples)?,
            ..Clock::raster(self.positive(rate)?)
        })
    }

    /// A `defisland` where the walk meets it: first what stands under `:init` and behind `:size` in its head, which
    /// sees no input, then its inputs and its body.
    pub(super) fn island_form(&mut self, node: usize, context: Context) {
        if let Some(name) = self.tree.children(node).get(1).and_then(|&k| self.name(k)) {
            // ISLAND-15.
            if matches!(name, "main" | "system") {
                self.found("E-NAME-05", self.line(node));
            }
            self.out.outside.met.push((node, name.to_string()));
        }
        if self.tree.tops().binary_search(&node).is_err() {
            return self.broken(node, "E-FORM-04", &[], context);
        }
        let Some(index) = self.out.outside.island_at(node) else {
            let faults = self
                .out
                .outside
                .faults
                .iter()
                .filter(|fault| fault.0 == node);
            let lines: Vec<u32> = faults.map(|fault| fault.1).collect();
            if lines.is_empty() {
                return self.broken(node, "E-FORM-03", &[], context);
            }
            for line in lines {
                self.found("E-FORM-03", line);
            }
            return self.apart(node, &[], context);
        };
        let island = self.out.outside.islands[index].clone();
        self.out.roles[node] = Role::Island;
        for reason in &island.boxes {
            self.open_at(node, reason);
        }
        if island.name == "show" {
            self.open_at(node, CLUSTER);
        }
        // PORT-02.
        for side in [&island.inputs, &island.outputs] {
            for (k, entry) in side.iter().enumerate() {
                let name = self.tree.code(entry.name);
                let mut others = side[..k].iter();
                if others.any(|other| self.tree.code(other.name) == name) {
                    self.found("E-NAME-02", self.line(entry.node));
                }
            }
        }
        // ISLAND-31.
        let too_long = SECOND * island.clock.step > island.longest * island.clock.rate;
        if !island.exact && too_long {
            self.found("W-HINWEIS-09", self.line(node));
        }
        self.output_entries(index);
        self.steps.push(Step::Inputs(node, index));
        let entries = island.inputs.iter().chain(&island.outputs);
        let of_its_head = entries.filter_map(|entry| entry.init).chain(island.size);
        // Nobody looks for types in it.
        let size = island.size.map(|size| size..self.out.ends[size]);
        self.untyped.extend(size);
        for expression in of_its_head.collect::<Vec<_>>().into_iter().rev() {
            self.steps.push(Step::Enter(expression, Context::default()));
        }
    }

    /// The inputs of an island, whose names its body sees, and then the body.
    pub(super) fn body_of_island(&mut self, node: usize, index: usize) {
        let island = self.out.outside.islands[index].clone();
        let frame = self.frames.len();
        let mut names = Vec::new();
        for (k, entry) in island.inputs.iter().enumerate() {
            self.input(index, k);
            self.out.order.push(entry.name);
            names.push(self.bind(node, entry.name, entry.name, frame));
        }
        self.frames.push(Frame {
            ready: usize::MAX,
            names,
        });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        for &expression in island.body.iter().rev() {
            self.steps.push(Step::Enter(expression, Context::default()));
        }
    }
}

impl Scoped {
    /// For each node whether islands compute it, but only such with `:nan-guard false` (ISLAND-43); none where the program
    /// has no such island. Only `those` islands count.
    pub(crate) fn without_a_guard(
        &self,
        tree: &Tree<'_>,
        those: impl Fn(usize) -> bool,
    ) -> Result<Option<Vec<bool>>, &'static str> {
        let islands = self.outside.islands.iter().enumerate();
        let islands: Vec<_> = islands.filter(|&(k, _)| those(k)).collect();
        if !islands
            .iter()
            .any(|(_, island)| island.takes_everything(tree))
        {
            return Ok(None);
        }
        let mut paths = Paths::new(self);
        let [mut without, guarded] = [true, false].map(|is_without| {
            let islands = islands.iter().map(|&(_, island)| island);
            let islands = islands.filter(|island| island.takes_everything(tree) == is_without);
            let mut places: Vec<usize> = islands.flat_map(|island| &island.body).copied().collect();
            if !is_without {
                places.extend(self.main(tree));
            }
            paths.reached(&places)
        });
        if paths.is_large() {
            return Err(LARGE);
        }
        for (without, guarded) in without.iter_mut().zip(guarded) {
            *without &= !guarded;
        }
        Ok(Some(without))
    }
}
