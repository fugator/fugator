//! What nobody knows (ADR-0010): the walk passes over it and goes on around it. Nothing under it
//! is read, so nothing under it has a finding, and what it gives is a hole for the checker
//! (`check/unknown.rs`). A program with such a part has no value.
//!
//! Passed over are a bracket without a name at its head, a map, a field path with no name before
//! its first point, `_` where an expression stands, and a name that nothing binds and that names
//! no part of Fuga. At a part that Fuga has and the engine lacks, the walk still stops
//! (`part.rs`): what the checker says around it depends on what the part means. And it stops for
//! [`GPU_BODIES`] where the program has a form of rasters, too.

use super::{Context, FN_FINDINGS, GPU_BODIES, Role, Step, Walk, finding};
use crate::check::FINDINGS_ON_PREV_AND_IF;
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item, Tree};

/// The names of the forms of rasters and of the vectors, which are places in one.
const OF_RASTERS: [&str; 12] = [
    "generate", "select", "rel", "vox", "size-of", "texel", "sample", "vec2", "vec3", "ivec2",
    "ivec3", "readback",
];

impl Walk<'_, '_> {
    /// Passes over a node, whatever stands in it.
    pub(super) fn pass_over(
        &mut self,
        node: usize,
        reason: &'static str,
    ) -> Result<(), &'static str> {
        self.out.roles[node] = Role::Unknown;
        self.out.order.push(node);
        self.out.unknown.get_or_insert(reason);
        Ok(())
    }

    /// A call whose head is a name that nothing binds.
    pub(super) fn call_of_unbound(&mut self, node: usize, head: &str) -> Result<(), &'static str> {
        match part::of_head(head) {
            part::UNKNOWN => self.pass_over(node, part::UNKNOWN),
            lacked => Err(lacked),
        }
    }

    /// A case in a pattern that the program does not define.
    pub(super) fn unknown_case(&mut self, node: usize, head: &str) -> Result<(), &'static str> {
        match part::of_head(head) {
            part::UNKNOWN => {
                self.out.roles[node] = Role::Unknown;
                self.out.unknown.get_or_insert(part::UNKNOWN);
                Ok(())
            }
            lacked => Err(lacked),
        }
    }

    /// A call on the top level whose head begins with a capital letter (TICK-05). What it means,
    /// the chapter of its form says; no rule says of another one that it has a finding.
    pub(super) fn declaration(
        &mut self,
        node: usize,
        head: &str,
        arguments: &[usize],
    ) -> Result<(), &'static str> {
        // A chain "is" the call it writes out (DEFOP-31), and its own head is no name with a
        // capital letter: whether it is a declaration, no rule says (#434).
        if self.tree.nodes()[node].written().is_empty() {
            return Err(FN_FINDINGS);
        }
        // Whether what stands in it is read where a `defop`, a type or a case has that name, no
        // rule says (#434). In a value there is nothing to find.
        let known = self.defined.contains_key(head) || self.builders.contains_key(head);
        if known && !arguments.iter().all(|&k| self.is_value(k)) {
            return Err(FN_FINDINGS);
        }
        self.call_of_unbound(node, head)
    }

    fn is_value(&self, node: usize) -> bool {
        self.leaf(node).is_some_and(|text| {
            matches!(
                leaf::kind(text),
                Kind::Number | Kind::Bool | Kind::String | Kind::Keyword
            )
        })
    }

    /// A name that nothing binds, as a value.
    pub(super) fn unbound(&mut self, node: usize, name: &str) -> Result<(), &'static str> {
        // Whether the name of a core form means the `defop` that has it, no rule says: LET-10 keeps
        // it for a call.
        if self.core_names.contains(name) {
            return Err(FN_FINDINGS);
        }
        self.call_of_unbound(node, name)
    }

    /// A `prev` that looks back at a name nothing binds.
    pub(super) fn prev_of_unbound(
        &mut self,
        node: usize,
        target: usize,
        name: &str,
        start: Option<usize>,
        inside: Context,
    ) -> Result<(), &'static str> {
        // The name of a case has no value to look back at without its brackets (ENUM-02).
        if !self.defined.contains_key(name)
            && !self.core_names.contains(name)
            && let Some(&builder) = self.builders.get(name)
        {
            let is_path = self.leaf(target) != Some(name);
            if start.is_some() {
                self.bare_builder(target, builder?, is_path)?;
            }
            return self.prev_of_unknown(node, part::UNKNOWN, start, inside);
        }
        match self.lacks_the_binding(name) {
            part::UNKNOWN => self.prev_of_unknown(node, part::UNKNOWN, start, inside),
            lacked => Err(lacked),
        }
    }

    /// Why the engine stops at a `readback` that looks back at a name nothing binds: what is known of
    /// a value on the GPU that nobody knows, no rule says.
    pub(super) fn readback_of_unbound(&self, name: &str) -> &'static str {
        match self.lacks_the_binding(name) {
            part::UNKNOWN => GPU_BODIES,
            lacked => lacked,
        }
    }

    /// The part a program needs that looks back at a name nothing binds.
    fn lacks_the_binding(&self, name: &str) -> &'static str {
        if self.defined.contains_key(name) || self.core_names.contains(name) {
            // What a `prev` on the name of a `defop` looks back at, no rule says.
            FN_FINDINGS
        } else {
            part::of_head(name)
        }
    }

    /// A `prev` that looks back at what may be a name and may be none: whose cell it reads is
    /// open, so it has neither the hint of a `prev` without a name (PREV-05) nor a cell of its own
    /// in a start value or a `fn` (PREV-06, FN-02). That it needs a start value holds of every
    /// `prev` (PREV-01), and the start value is read.
    pub(super) fn prev_of_unknown(
        &mut self,
        node: usize,
        reason: &'static str,
        start: Option<usize>,
        inside: Context,
    ) -> Result<(), &'static str> {
        self.out.unknown.get_or_insert(reason);
        self.out.roles[node] = Role::PrevOfUnknown { start };
        let line = self.line(node);
        let nodes = self.tree.nodes();
        let mut inner = nodes[node..self.out.ends[node]].iter();
        let one_line = inner.all(|n| n.line == line);
        // No state arises behind `:key` (COLL-58), whatever its cell is. Where that may be the cell
        // of a name, the model says nothing.
        if reason != part::UNKNOWN {
            let keys = self.fns.iter();
            let keys = keys.filter(|&&of| matches!(self.out.roles[of], Role::ForEach { .. }));
            self.state_in_a_fn(node, keys.count(), one_line);
        }
        self.steps.push(Step::Leave(node));
        match start {
            Some(start) => {
                self.steps.push(Step::Started);
                self.steps.push(Step::Enter(start, inside));
                self.steps.push(Step::Start(start));
            }
            None => {
                if !one_line {
                    self.unstated(FINDINGS_ON_PREV_AND_IF);
                }
                self.out.findings.push(finding("E-ZUSTAND-02", line));
            }
        }
        Ok(())
    }

    /// What computes on the GPU the model reads in the text, also in a part that nobody knows, and it
    /// reports some of what it finds there: a raster as a condition (GPU-30), a list, a `send` or a
    /// `random` in a GPU body (GPU-29, GPU-36, RAND-08). Whether that part is read there, no rule
    /// says; it is passed over everywhere else (ADR-0010).
    pub(super) fn beside_the_unknown(&mut self) {
        if self.out.unknown.is_none() {
            return;
        }
        let of_rasters = self.out.roles.iter().any(Role::is_of_rasters);
        if of_rasters || self.rasters_in_the_unknown() {
            self.unstated(GPU_BODIES);
        }
    }

    /// Whether a form of rasters, or a part that may be one, is called in a part that nobody knows.
    fn rasters_in_the_unknown(&self) -> bool {
        let roles = self.out.roles.iter().enumerate();
        let mut unknown = roles.filter(|(_, role)| matches!(role, Role::Unknown));
        unknown.any(|(at, _)| {
            (at..self.out.ends[at]).any(|id| {
                self.tree.head(id).is_some_and(|head| {
                    OF_RASTERS.contains(&head)
                        || ![part::UNKNOWN, part::LIBRARY].contains(&part::of_head(head))
                })
            })
        })
    }
}

/// Whether a form on the top level is a declaration, which is no expression of `main` (TICK-05):
/// its head is a name with a capital letter first.
pub(super) fn declares(tree: &Tree<'_>, top: usize) -> bool {
    let Item::Seq {
        bracket: Bracket::Round,
        children,
    } = &tree.nodes()[top].item
    else {
        return false;
    };
    children.first().is_some_and(|&head| {
        matches!(tree.nodes()[head].item, Item::Leaf(text)
            if leaf::kind(text) == Kind::Name && text.starts_with(char::is_uppercase))
    })
}
