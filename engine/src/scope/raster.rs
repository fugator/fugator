//! Rasters (`67-rasters`): the forms `rel`, `vox`, `pixels`, `size-of`, `generate`, `fill`, `select`, `texel`
//! and `sample`, and the findings on them that need no types: a `(rel k)` or a target without a size of
//! reference (RASTER-17, DRAW-22), and a size at the head of an island (RASTER-67, RASTER-68). State in a delegate (RASTER-14)
//! finds [`super::purity`], what is wrong with their types the checker (`check/raster.rs`).

use super::device::is_an_output;
use super::{Given, Role, Says, Walk, rates};
use crate::Size;
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item};
use crate::reading::{Edge, Filter};

/// The box of the model for options that no text names.
pub(crate) const SIGNATURES: &str = "raster-signatures";

/// The reason to stop where `main` has the size of an output that nobody says.
pub(crate) const OUTPUT_SIZE: &str = "output-size";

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
    /// that no text names: a run stops there ([`SIGNATURES`]) as soon as it reads a texel.
    fn reading(
        &mut self,
        head: &str,
        options: &[(usize, usize)],
    ) -> (Option<Edge>, Option<Filter>) {
        let value = |word: &str| {
            let option = options.iter().find(|of| self.leaf(of.0) == Some(word));
            option.map(|of| of.1)
        };
        let [at_edge, at_filter] = [":edge", ":filter"].map(value);
        let word = |value: usize| self.leaf(value).unwrap_or_default();
        let edge = at_edge.map_or(Some(Edge::Clamp), |value| Edge::of(word(value)));
        let filter = match (head, at_filter) {
            ("sample", None) => Some(Filter::Linear),
            ("sample", Some(value)) => (word(value) == ":nearest").then_some(Filter::Nearest),
            _ => Some(Filter::None),
        };
        let unnamed = [
            at_edge.filter(|_| edge.is_none()),
            at_filter.filter(|_| filter.is_none()),
        ];
        if let Some(first) = unnamed.into_iter().flatten().min() {
            self.out.stops_at(first, SIGNATURES);
        }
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
    /// checker does not look at it, so what it is, its text alone says, and so a chain is any other one.
    fn sizes_of_islands(&mut self) {
        let islands = self.out.outside.islands.iter();
        let sizes: Vec<usize> = islands.filter_map(|island| island.size).collect();
        for size in sizes {
            let mut of = size;
            let head = |node: usize| self.tree.head(node).filter(|_| !self.tree.is_a_chain(node));
            while let Some("size-of" | "generate" | "fill") = head(of)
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
            match head(of) {
                _ if is_literal => self.found("E-TYP-09", self.line(size)),
                Some("vox") => self.found("E-TYP-09", self.line(size)),
                Some("rel") => self.found("E-GROESSE-02", self.line(of)),
                _ => {}
            }
        }
    }

    /// RASTER-17, RASTER-64, DRAW-22: without a size of reference each `(rel k)` that `main` measures has a
    /// finding, and each target that takes it, but none that another island reaches, or that stands in an operator
    /// which `main` does not reach. An output gives `main` the size of its device (RASTER-16), and where nobody says
    /// that one, a run stops at the first of them ([`OUTPUT_SIZE`]).
    fn without_a_size(&mut self) {
        let (is_without, is_unsaid) = match self.out.size {
            Size::Of(..) => (false, false),
            Size::Without => (true, false),
            Size::Unknown => {
                let has_an_output = self.has_an_output();
                (!has_an_output, has_an_output)
            }
        };
        self.misread_as_a_drawing(is_without);
        let mut each = self.out.all(|role| match role {
            Role::Rel(_) => true,
            Role::Draw(drawing) => {
                let of = [Says::Size, Says::Into].map(|says| drawing.option(says));
                of == [None, None]
            }
            _ => false,
        });
        let Some(&first) = each.first() else {
            return;
        };
        if is_unsaid {
            self.out.stops_at(first, OUTPUT_SIZE);
        }
        if !is_without {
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

    /// A field, a case or a pattern called `draw` or `draw-strokes` draws nothing, and the model reports there what
    /// it reports at a target: that it has no size, or what is wrong with its options.
    fn misread_as_a_drawing(&mut self, is_without_a_size: bool) {
        let is_word = |head: &str| matches!(head, "draw" | "draw-strokes");
        let mut each = rates::misread(self.tree, &self.out, is_word);
        // It takes what a chain hands on for one also where the checker does not look.
        let is_in_a_chain = |node: usize| {
            let mut around = std::iter::successors(Some(node), |&node| self.tree.parent(node));
            around.any(|node| self.tree.nodes()[node].chain().is_some())
        };
        each.retain(|&node| {
            rates::is_looked_at_by_the_model(self.tree, &self.out, node) || is_in_a_chain(node)
        });
        let has_options = |&id: &usize| {
            let parts = self.tree.children(id).iter();
            parts.skip(1).any(|&part| self.keyword(part).is_some())
        };
        let with_options = each.iter().copied().find(has_options);
        let first = each.first().copied().filter(|_| is_without_a_size);
        if let Some(at) = first.or(with_options) {
            self.unstated_at(at, part::FAULT);
        }
    }

    /// The same finding at each of these forms, also where two begin in one line.
    fn found_at_each(&mut self, code: &str, forms: &[usize]) {
        for &id in forms {
            self.found(code, self.line(id));
        }
    }

    fn has_an_output(&self) -> bool {
        let mut roles = self.out.roles.iter().enumerate();
        roles.any(|(id, role)| is_an_output(self.tree, id, role))
    }
}
