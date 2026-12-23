//! `defisland` (`60-islands`): how an island is written (ISLAND-09 to ISLAND-14) and what the
//! checker finds on its head.
//!
//! The model is not determined at a word of the head that another package brings (ISLAND-12) and at
//! the display clock with `:replicate :exact`. A raster where the type of a port stands stops the
//! engine for [`TYPE_AT_A_PORT`] (#356).

use super::{Context, Role, Step, Walk, finding};
use crate::check::LINE_OF_A_FINDING;
use crate::island::{Clock, Island, MAX_DT, SECOND};
use crate::leaf::{self, Kind};
use crate::port::{Entry, TYPE_AT_A_PORT};
use crate::read::{Bracket, Item};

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

impl Walk<'_, '_> {
    /// Reads the head of a `defisland` (ISLAND-09 to ISLAND-14, PORT-01); none where it is not
    /// written so.
    pub(super) fn head_of_island(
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
    pub(super) fn island_form(&mut self, node: usize) {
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
        if let Some(value) = island.resume
            && !matches!(self.leaf(value), Some("true" | "false"))
        {
            found.push(finding("E-FORM-03", self.line(value)));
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
        // What is no type at a port has no finding, and yet the model sees a raster there (#356).
        let mut types = island.inputs.iter().chain(&island.outputs);
        let on_the_gpu = |k| matches!(self.leaf(k), Some("rel" | "generate" | "readback"));
        if types.any(|entry| (entry.of..self.out.ends[entry.of]).any(on_the_gpu)) {
            self.unstated(TYPE_AT_A_PORT);
        }
        // ISLAND-31.
        if !island.exact && SECOND * island.clock.step > MAX_DT * island.clock.rate {
            found.push(finding("W-HINWEIS-09", line));
        }
        self.out.repeated.append(&mut found);
    }
}
