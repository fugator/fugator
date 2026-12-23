//! Rasters (`67-rasters`): the forms `rel`, `vox`, `pixels`, `size-of`, `generate`, `select`, `texel` and
//! `sample`, and the findings on them that need no types: a `(rel k)` without a size of reference (RASTER-17),
//! two sizes that differ (RASTER-22), a size that lies on the GPU (RASTER-28) and one at the head of an island
//! (RASTER-67, RASTER-68). State in a delegate (RASTER-14) finds [`super::purity`]. What the text shows of a
//! raster says [`super::shown`], and what computes on the GPU [`super::gpu`].

use super::shown::{Shown, arguments};
use super::{Given, MANY_FINDINGS, Role, Walk};
use crate::Size;
use crate::effect::head_of;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::part::FAULT;
use crate::reading::{Edge, Filter, Reading};

/// The box of the model for other arguments and options than the forms take, and for what no rule says of the
/// types of rasters.
pub(crate) const SIGNATURES: &str = "raster-signatures";

/// The box of the model for rasters in another island than `main`, and in the `:default` of a Control.
const IN_ISLANDS: &str = "island-rasters";

impl<'t, 'a> Walk<'t, 'a> {
    /// `(rel k)`, `(vox x y z)`, `(pixels x y)`, `(size-of r)`, `(generate size delegate)`, `(select c a b)`,
    /// `(texel r place)` and `(sample r place)`. With other arguments or options the model does not know them.
    pub(super) fn raster_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: super::Context,
    ) {
        let Some((args, options)) = self.tree.options_apart(&children[1..]) else {
            return self.nobody_knows(node, SIGNATURES);
        };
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
        let role = match (head, &args[..]) {
            ("rel", &[k]) => Role::Rel(k),
            ("vox", &[_, _, _]) | ("pixels", &[_, _]) => Role::Sides(args.clone()),
            ("size-of", &[raster]) => Role::SizeOf(raster),
            ("generate", &[size, delegate]) => {
                self.delegates.insert(delegate);
                Role::Generate { size, delegate }
            }
            ("select", &[condition, then, otherwise]) => Role::Select([condition, then, otherwise]),
            ("texel" | "sample", &[raster, place]) => Role::Texel {
                raster,
                place,
                how: self.reading(head, &options),
            },
            _ => return self.nobody_knows(node, SIGNATURES),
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

    /// What the whole program says about its rasters and about what computes on the GPU, once the walk has
    /// seen it.
    pub(super) fn rasters(&mut self) {
        self.sizes_of_islands();
        let is_of_the_gpu = |role: &Role| match role {
            Role::Pool { kind, .. } => kind.on_the_gpu,
            Role::Miscalled {
                gives: Given::Pool { on_the_gpu, .. },
                ..
            } => *on_the_gpu,
            Role::Vector { .. } => false,
            _ => role.is_of_rasters(),
        };
        if !self.out.roles.iter().any(is_of_the_gpu) {
            return;
        }
        self.out.kinds = super::kinds(self.tree, &self.out, |_| None);
        match Shown::of(self.tree, &self.out, &self.delegates) {
            Some(shown) => self.out.shown = shown,
            None => return self.unstated(MANY_FINDINGS),
        }
        self.gpu_bodies();
        self.sizes_that_differ();
        self.sizes_on_the_gpu();
        self.without_a_size();
        self.findings_on_the_gpu();
    }

    /// What stands behind `:size` at the head of an island: no size with two axes (RASTER-67), or one that
    /// is measured at the size it is to say (RASTER-68). Any other one is of the box `island-rasters`. The
    /// checker does not look at it, so what it is, its text alone says.
    fn sizes_of_islands(&mut self) {
        let islands = self.out.outside.islands.iter();
        let sizes: Vec<usize> = islands.filter_map(|island| island.size).collect();
        for size in sizes {
            let mut of = size;
            while let Some("size-of" | "generate") = self.tree.head(of)
                && let Some(&first) = arguments(self.tree, of).first()
            {
                of = first;
            }
            let is_literal = match self.leaf(size).map(leaf::kind) {
                Some(kind) => !matches!(
                    kind,
                    Kind::Name | Kind::FieldPath | Kind::Blank | Kind::NoNumber
                ),
                None => self.tree.call_of(size).is_none(),
            };
            match self.tree.head(of) {
                _ if is_literal => self.found("E-TYP-09", self.line(size)),
                Some("vox") => self.found("E-TYP-09", self.line(size)),
                Some("rel") => self.found("E-GROESSE-02", self.line(of)),
                _ => {}
            }
        }
    }

    /// RASTER-22, RASTER-26, RASTER-79: rasters that are lifted together and whose sizes the text shows to
    /// differ, by their dimensions or by a number. A number that no `Float` holds is none (NUM-10):
    /// what differs from it no rule says, and there the model reports no error of the program any more,
    /// which FIND-01 excludes. It comes to the operators first, then to `select`, then to the calls of a
    /// `defop`.
    fn sizes_that_differ(&mut self) {
        let mut sites: Vec<(u8, usize)> = Vec::new();
        for (id, role) in self.out.roles.iter().enumerate() {
            match *role {
                // A name of the library is not lifted.
                Role::Operator(Op::Library(_)) => {}
                Role::Operator(_) => sites.push((0, id)),
                Role::Select(_) => sites.push((1, id)),
                Role::Call { defop, .. } if self.out.defops[defop].method.is_none() => {
                    sites.push((2, id));
                }
                _ => {}
            }
        }
        sites.sort_by_key(|&(of, _)| of);
        let mut each = Vec::new();
        for (_, id) in sites {
            let args = arguments(self.tree, id).iter();
            let rasters = args.filter_map(|&arg| Some((arg, self.out.shown_raster(arg)?)));
            let mut dimensions = rasters.clone().map(|(_, of)| of);
            let first = dimensions.next();
            let sizes = rasters.filter_map(|(arg, _)| self.out.shown_size(arg));
            let differ = dimensions.any(|of| Some(of) != first)
                || match self.differ(sizes) {
                    Ok(differ) => differ,
                    Err(NoFloat) => return self.unstated(FAULT),
                };
            if differ {
                each.push(id);
            }
        }
        self.found_at_each("E-GROESSE-01", &each);
    }

    /// Whether two of these `(rel k)`, two of these `(vox x y z)` or two of these `(pixels x y)` have different
    /// numbers at the same place in the text.
    fn differ(&self, sizes: impl Iterator<Item = usize>) -> Result<bool, NoFloat> {
        // The number at each place: that of a `rel`, then those of a `vox` and of a `pixels`.
        let mut numbers: [Option<String>; 6] = Default::default();
        for size in sizes {
            let (first, sides) = match &self.out.roles[size] {
                Role::Rel(k) => (0, std::slice::from_ref(k)),
                Role::Sides(sides) if sides.len() == 3 => (1, sides.as_slice()),
                Role::Sides(sides) => (4, sides.as_slice()),
                _ => continue,
            };
            for (at, &side) in (first..).zip(sides) {
                let Some(number) = self.leaf(side).and_then(value_of) else {
                    continue;
                };
                let number = number?;
                if *numbers[at].get_or_insert_with(|| number.clone()) != number {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// RASTER-28: a value on the GPU as an argument of `rel` or `vox`, where the text shows one.
    fn sizes_on_the_gpu(&mut self) {
        let is_on_the_gpu = |&side: &usize| self.out.shows_a_value_of_the_gpu(side);
        let each = self.out.all(|role| match role {
            Role::Rel(side) => is_on_the_gpu(side),
            Role::Sides(sides) => sides.len() == 3 && sides.iter().any(is_on_the_gpu),
            _ => false,
        });
        self.found_at_each("E-GPU-02", &each);
    }

    /// RASTER-17, RASTER-64: without a size of reference each `(rel k)` that `main` measures has a finding, but
    /// none that another island reaches, or that stands in an operator which `main` does not reach. In
    /// another island, and in a Control, the model does not compute with rasters (box `island-rasters`).
    fn without_a_size(&mut self) {
        let roles = self.out.roles.len();
        let marked = |walk: &Self, places: Vec<usize>| {
            let mut inside = vec![false; roles];
            for place in walk.reached(places) {
                inside[place..walk.out.ends[place]].fill(true);
            }
            inside
        };
        let islands = self
            .out
            .all(|role| matches!(role, Role::Island(_) | Role::Source(Some(_))));
        let elsewhere = marked(self, islands);
        let is_there = |id: usize| {
            let is_a_call = self.tree.head(id).is_some();
            let role = &self.out.roles[id];
            matches!(role, Role::Rel(_) | Role::Prev { delay: Some(_), .. })
                || is_a_call && self.out.shows_a_value_of_the_gpu(id)
        };
        if (0..roles).any(|id| elsewhere[id] && is_there(id)) {
            self.open(IN_ISLANDS);
        }
        let is_without = match self.out.size {
            Size::Of(..) => false,
            Size::Without => true,
            // An output gives `main` the size of its device (RASTER-16).
            Size::Unknown => !self.has_an_output(),
        };
        if !is_without {
            return;
        }
        let tops = self.tree.tops().iter().copied();
        let is_defined =
            |&top: &usize| matches!(self.out.roles[top], Role::Defop(_) | Role::Island(_));
        let main = marked(self, tops.filter(|top| !is_defined(top)).collect());
        let mut each = self.out.all(|role| matches!(role, Role::Rel(_)));
        each.retain(|&id| !elsewhere[id] && (main[id] || self.lies_in(id).is_none()));
        self.found_at_each("E-GROESSE-02", &each);
    }

    fn has_an_output(&self) -> bool {
        let mut roles = self.out.roles.iter().enumerate();
        roles
            .any(|(id, role)| matches!(role, Role::Act) && head_of(self.tree, id) == Some("output"))
    }
}

/// A number with a point beyond the finite ones (NUM-10).
struct NoFloat;

/// The value of a number as it is written, in full: 1 and 1.0 are the same, and so are two numbers
/// with a point that are one Float (NUM-08 to NUM-10). None for anything else.
fn value_of(text: &str) -> Option<Result<String, NoFloat>> {
    if leaf::kind(text) != Kind::Number {
        return None;
    }
    let digits = text.strip_prefix('-').unwrap_or(text);
    let value = if text.contains('.') {
        let value: f32 = digits.parse().ok()?;
        if !value.is_finite() {
            return Some(Err(NoFloat));
        }
        if value.fract() == 0.0 {
            format!("{value:.0}")
        } else {
            value.to_string()
        }
    } else {
        digits.trim_start_matches('0').to_string()
    };
    Some(Ok(match value.as_str() {
        "" | "0" => "0".to_string(),
        _ if digits.len() < text.len() => format!("-{value}"),
        _ => value,
    }))
}
