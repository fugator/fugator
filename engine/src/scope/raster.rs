//! Rasters (`67-rasters`): the forms `rel`, `vox`, `pixels`, `size-of`, `generate`, `fill`, `select`, `texel`
//! and `sample`, and the findings on them that need no types: a `(rel k)` without a size of reference
//! (RASTER-17), and a size at the head of an island (RASTER-67, RASTER-68). State in a delegate (RASTER-14)
//! finds [`super::purity`], what is wrong with their types the checker (`check/raster.rs`).

use super::{Given, Role, Walk};
use crate::Size;
use crate::effect::head_of;
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item};
use crate::reading::{Edge, Filter, Reading};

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
            ("texel" | "sample", &[raster, place]) => Role::Texel {
                raster,
                place,
                how: self.reading(head, &options),
            },
            _ => return self.called_wrong(node, given, Given::Hole, false, context),
        };
        self.out.roles[node] = role;
        let values = options.iter().map(|&(_, value)| value);
        let values = values.filter(|&value| self.keyword(value).is_none());
        let walked: Vec<usize> = args.iter().copied().chain(values).collect();
        self.children(node, &walked, context);
    }

    /// The edge rule (RASTER-42) and the filter (RASTER-48) that a `texel` or a `sample` writes. At another one
    /// the model stops.
    fn reading(&mut self, head: &str, options: &[(usize, usize)]) -> Reading {
        let mut how = Reading {
            edge: Edge::Clamp,
            filter: match head {
                "sample" => Filter::Linear,
                _ => Filter::None,
            },
        };
        for &(word, value) in options {
            let written = self.leaf(value);
            let is_known = match self.leaf(word) {
                Some(":edge") => {
                    let edge = written.and_then(Edge::of);
                    how.edge = edge.unwrap_or(how.edge);
                    edge.is_some()
                }
                _ => {
                    how.filter = Filter::Nearest;
                    written == Some(":nearest")
                }
            };
            if !is_known {
                self.open(SIGNATURES);
            }
        }
        how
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
        if each.is_empty() {
            return;
        }
        let tops = self.tree.tops().iter().copied();
        let is_defined =
            |&top: &usize| matches!(self.out.roles[top], Role::Defop(_) | Role::Island);
        let main = tops.filter(|top| !is_defined(top)).collect();
        let main = self.out.inside(&self.out.reached(self.tree, main));
        let elsewhere = self.out.in_other_islands(self.tree);
        each.retain(|&id| !elsewhere[id] && (main[id] || self.lies_in(id).is_none()));
        self.found_at_each("E-GROESSE-02", &each);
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
