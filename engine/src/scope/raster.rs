//! Rasters (`67-rasters`): the forms `rel`, `vox`, `pixels`, `size-of`, `generate`, `fill`, `select`, `texel`
//! and `sample`, and the findings on them that need no types: a `(rel k)` without a size of reference
//! (RASTER-17), and a size at the head of an island (RASTER-67, RASTER-68). State in a delegate (RASTER-14)
//! finds [`super::purity`], what is wrong with their types the checker (`check/raster.rs`).

use std::collections::HashSet;

use super::{Given, Role, Walk, rates};
use crate::Size;
use crate::effect::head_of;
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item};
use crate::reading::{Edge, Filter};

/// The box of the model for options that no text names.
pub(crate) const SIGNATURES: &str = "raster-signatures";

impl<'t, 'a> Walk<'t, 'a> {
    /// `(rel k)`, `(vox x y z)`, `(pixels x y)`, `(size-of r)`, `(generate size delegate)`, `(fill size value)`,
    /// `(select c a b)`, `(texel r place)` and `(sample r place)`. What an option is that no text names, nobody
    /// knows; other arguments do not fit.
    pub(super) fn raster_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: super::Context,
    ) {
        let given = &children[1..];
        let parts = self.tree.options_apart(given);
        let (args, options) = parts.unwrap_or_default();
        let taken: &[&str] = match head {
            "texel" => &[":edge"],
            "sample" => &[":edge", ":filter"],
            _ => &[],
        };
        let is_taken =
            |&(word, _): &(usize, usize)| self.leaf(word).is_some_and(|word| taken.contains(&word));
        if !options.iter().all(is_taken) {
            return self.nobody_knows(node, SIGNATURES);
        }
        // One of a `generate` with more arguments is a delegate too (EFFECT-02).
        if let ("generate", &[_, delegate, ..]) = (head, &args[..]) {
            self.delegates.insert(delegate);
        }
        let role = match (head, &args[..]) {
            ("rel", &[k]) => Role::Rel(k),
            ("vox", &[_, _, _]) | ("pixels", &[_, _]) => Role::Sides(args.clone()),
            ("size-of", &[raster]) => Role::SizeOf(raster),
            ("generate", &[size, delegate]) => Role::Generate { size, delegate },
            ("fill", &[size, value]) => Role::Fill { size, value },
            ("select", &[condition, then, otherwise]) => Role::Select([condition, then, otherwise]),
            ("texel" | "sample", &[raster, place]) => {
                let (edge, filter) = self.reading(head, &options);
                Role::Texel {
                    raster,
                    place,
                    edge,
                    filter,
                }
            }
            _ => return self.called_wrong(node, given, Given::Hole, false, context),
        };
        self.out.roles[node] = role;
        let values = options.iter().map(|&(_, value)| value);
        let values = values.filter(|&value| self.keyword(value).is_none());
        let walked: Vec<usize> = args.iter().copied().chain(values).collect();
        self.children(node, &walked, context);
    }

    /// The edge rule (RASTER-42) and the filter (RASTER-48) that a `texel` or a `sample` writes; none for one
    /// that no text names ([`SIGNATURES`]).
    fn reading(&self, head: &str, options: &[(usize, usize)]) -> (Option<Edge>, Option<Filter>) {
        let written = |word: &str| {
            let option = options.iter().find(|of| self.leaf(of.0) == Some(word));
            option.map(|&(_, value)| self.leaf(value).unwrap_or_default())
        };
        let edge = written(":edge").map_or(Some(Edge::Clamp), Edge::of);
        let filter = match (head, written(":filter")) {
            ("sample", None) => Some(Filter::Linear),
            ("sample", Some(word)) => (word == ":nearest").then_some(Filter::Nearest),
            _ => Some(Filter::None),
        };
        (edge, filter)
    }

    /// What the whole program says about its rasters, once the walk has seen it.
    pub(super) fn rasters(&mut self) {
        self.gpu_bodies();
        self.sizes_of_islands();
        self.without_a_size();
    }

    /// What stands behind `:size` at the head of an island: no size with two axes (RASTER-67), or one that
    /// is measured at the size it is to say (RASTER-68). Any other one is of the box `island-rasters`. The
    /// checker does not look at it, so what it is, its text alone says.
    fn sizes_of_islands(&mut self) {
        let islands = self.out.outside.islands.iter();
        let sizes: Vec<usize> = islands.filter_map(|island| island.size).collect();
        for size in sizes {
            let mut of = size;
            while let Some("size-of" | "generate" | "fill") = self.tree.head(of)
                && let Some(&first) = self.tree.children(of).get(1)
            {
                of = first;
            }
            let is_literal = match self.leaf(size).map(leaf::kind) {
                Some(kind) => !matches!(
                    kind,
                    Kind::Name | Kind::FieldPath | Kind::Blank | Kind::NoNumber
                ),
                None => {
                    let bracket = &self.tree.nodes()[size].item;
                    !matches!(
                        bracket,
                        Item::Seq {
                            bracket: Bracket::Round,
                            ..
                        }
                    )
                }
            };
            match self.tree.head(of) {
                _ if is_literal => self.found("E-TYP-09", self.line(size)),
                Some("vox") => self.found("E-TYP-09", self.line(size)),
                Some("rel") => self.found("E-GROESSE-02", self.line(of)),
                _ => {}
            }
        }
    }

    /// RASTER-17, RASTER-64: without a size of reference each `(rel k)` that `main` measures has a finding, but
    /// none that another island reaches, or that stands in an operator which `main` does not reach.
    fn without_a_size(&mut self) {
        let is_without = match self.out.size {
            Size::Of(..) => false,
            Size::Without => true,
            // An output gives `main` the size of its device (RASTER-16).
            Size::Unknown => !self.has_an_output(),
        };
        if !is_without {
            return;
        }
        let mut each = self.out.all(|role| matches!(role, Role::Rel(_)));
        let mut drawings = rates::misread(self.tree, &self.out, rates::is_a_drawing);
        // It takes what a chain hands on for one also where the checker does not look.
        let is_in_a_chain = |node: usize| {
            let mut around = std::iter::successors(Some(node), |&node| self.tree.parent(node));
            around.any(|node| self.tree.nodes()[node].chain().is_some())
        };
        drawings.retain(|&node| {
            let is_looked_at = rates::is_looked_at(self.tree, &self.out, node);
            (is_looked_at || is_in_a_chain(node)) && self.is_without_a_target(node)
        });
        if each.is_empty() && drawings.is_empty() {
            return;
        }
        let tops = self.tree.tops().iter().copied();
        let is_defined =
            |&top: &usize| matches!(self.out.roles[top], Role::Defop(_) | Role::Island);
        let main = tops.filter(|top| !is_defined(top)).collect();
        let main = self.out.inside(&self.out.reached(self.tree, main));
        let elsewhere = self.out.in_other_islands(self.tree);
        let is_measured = |id: usize| !elsewhere[id] && (main[id] || self.lies_in(id).is_none());
        // The model takes the bracket of a case or a field for a drawing that needs a size, too (DRAW-22).
        if drawings.into_iter().any(is_measured) {
            self.unstated(part::FAULT);
            return;
        }
        each.retain(|&id| is_measured(id));
        self.found_at_each("E-GROESSE-02", &each);
    }

    /// Whether what stands in this bracket would be a call whose options name neither a size nor a target.
    fn is_without_a_target(&self, node: usize) -> bool {
        let parts = self.tree.children(node);
        let first = parts.iter().position(|&part| self.keyword(part).is_some());
        let options = parts[first.unwrap_or(parts.len())..].chunks(2);
        let words: Vec<Option<&str>> = options
            .map(|option| {
                (option.len() == 2)
                    .then(|| self.keyword(option[0]))
                    .flatten()
            })
            .collect();
        let mut seen = HashSet::new();
        words.iter().all(|&word| {
            word.is_some_and(|word| seen.insert(word) && !matches!(word, ":size" | ":into"))
        })
    }

    /// The same finding at each of these forms, also where two begin in one line.
    fn found_at_each(&mut self, code: &str, forms: &[usize]) {
        for &id in forms {
            self.found(code, self.line(id));
        }
    }

    fn has_an_output(&self) -> bool {
        let mut roles = self.out.roles.iter().enumerate();
        roles
            .any(|(id, role)| matches!(role, Role::Act) && head_of(self.tree, id) == Some("output"))
    }
}
