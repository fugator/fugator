//! What is wrong with rasters (`67-rasters`) once the types are known: two whose sizes the text shows to differ
//! (RASTER-22), a size that lies on the GPU (RASTER-28), a `:resize` that names nothing (RASTER-73), a `sample`
//! past an own `Lerp` (RASTER-75), and rasters in another island than `main`.

use std::collections::{BTreeSet, HashMap};

use super::types::{Name, Type, Types};
use super::{Checker, NON_FINITE};
use crate::leaf::{self, Kind};
use crate::part::{FAULT, ISLAND_RASTERS};
use crate::reading::Filter;
use crate::scope::{Geometry, Kinds, Parts, Role};

/// How many types the engine looks at on the ways through one.
const MOST_STEPS: usize = 10_000;

/// What the text shows as the value of an expression, in each of its branches.
#[derive(Default)]
pub(super) struct ShownBehind {
    /// In one branch nobody sees it.
    is_unseen: bool,
    /// In one branch it will still come: a hole stands there (HOLE-05).
    pub(super) is_to_come: bool,
    /// What stands there in the others.
    pub(super) literals: Vec<usize>,
}

/// The sizes that rasters come from, each as far as somebody has asked for it: none where the text does not
/// show it.
type Sources = HashMap<usize, Option<usize>>;

impl Checker<'_, '_> {
    /// What is wrong with the rasters of the program.
    pub(super) fn over_rasters(&mut self) {
        self.resizes();
        self.without_a_size();
        if !super::raster::computes_on_the_gpu(self.scoped) {
            return;
        }
        self.sizes_that_differ();
        self.sizes_on_the_gpu();
        self.readings_past_a_lerp();
        self.rasters_of_islands();
    }

    /// RASTER-17, RASTER-64, DRAW-22: without a size of reference each `(rel k)` that `main` measures has a
    /// finding, and each target that takes it, but none that another island reaches, or that stands in an operator
    /// which `main` does not reach.
    fn without_a_size(&mut self) {
        let scoped = self.scoped;
        if scoped.unmeasured.is_empty() {
            return;
        }
        let is_defined = |&top: &usize| matches!(scoped.roles[top], Role::Defop(_) | Role::Island);
        let tops = self.tree.tops().iter().copied();
        let main = self.reached(tops.filter(|top| !is_defined(top)).collect());
        let elsewhere = self.in_other_islands();
        for &id in &scoped.unmeasured {
            if !elsewhere[id] && (main[id] || scoped.defop_around(id).is_none()) {
                self.found_there("E-GROESSE-02", self.line(id));
            }
        }
    }

    /// For each node whether an island other than `main` reaches it, or the declaration of a Control.
    fn in_other_islands(&self) -> Vec<bool> {
        let is_one = |role: &Role| matches!(role, Role::Island | Role::Source(Some(_)));
        self.reached(self.scoped.all(is_one))
    }

    /// RASTER-22, RASTER-26, RASTER-79: rasters that are lifted together and whose sizes the text shows to
    /// differ, by their dimensions or by a number. A number that no `Float` holds is none (NUM-10):
    /// what differs from it no rule says, and the model gives no finding of the program there.
    fn sizes_that_differ(&mut self) {
        let mut sites: Vec<usize> = self.lifts.iter().copied().collect();
        sites.sort_unstable();
        let mut sources = Sources::new();
        for id in sites {
            let rasters = self.lifted_there(id);
            let over = |&raster: &usize| self.over_sides(raster);
            let mut dimensions = rasters.iter().filter_map(over);
            let first = dimensions.next();
            let sizes = rasters.iter();
            let sizes: Vec<usize> = sizes
                .filter_map(|&raster| self.source_of(raster, &mut sources))
                .collect();
            let differ = dimensions.any(|of| Some(of) != first)
                || match self.differ(&sizes) {
                    Ok(differ) => differ,
                    Err(NoFloat) => {
                        self.unstated.get_or_insert(NON_FINITE);
                        return;
                    }
                };
            if differ {
                self.found_there("E-GROESSE-01", self.line(id));
            }
        }
    }

    /// The textures and volumes that something is lifted over here.
    pub(super) fn lifted_there(&self, id: usize) -> Vec<usize> {
        let mut over = match &self.scoped.roles[id] {
            // An `xfade` mixes its branches.
            Role::Fade { branches, .. } => {
                let branches = branches.iter();
                let expressions = branches.filter_map(|&branch| match self.scoped.roles[branch] {
                    Role::Branch { expression, .. } => Some(expression),
                    _ => None,
                });
                expressions.collect()
            }
            _ => self.args(id).to_vec(),
        };
        over.retain(|&k| self.over_sides(k).is_some());
        over
    }

    /// The `(rel k)`, `(vox x y z)` or `(pixels x y)` that this size is, or the size of this raster, as far as the
    /// text shows it: through names, `size-of`, `generate` and `fill`, and through the first raster that
    /// something is lifted over.
    fn source_of(&self, node: usize, known: &mut Sources) -> Option<usize> {
        let (mut at, mut way) = (node, Vec::new());
        let source = loop {
            if let Some(&source) = known.get(&at) {
                break source;
            }
            // A way that comes back to itself shows nothing.
            known.insert(at, None);
            way.push(at);
            let head = self.scoped.form_at(self.tree, at);
            let next = match head {
                Some("rel" | "vox" | "pixels") => break Some(at),
                Some("size-of" | "generate" | "fill") => self.args(at).first().copied(),
                None if self.tree.leaf(at).is_some() => self.scoped.expression_of(self.tree, at),
                _ if self.lifts.contains(&at) => self.lifted_there(at).first().copied(),
                _ => None,
            };
            match next {
                Some(next) => at = next,
                None => break None,
            }
        };
        known.extend(way.into_iter().map(|node| (node, source)));
        source
    }

    /// Whether two of these `(rel k)`, two of these `(vox x y z)` or two of these `(pixels x y)` have different
    /// numbers at the same place in the text.
    fn differ(&self, sizes: &[usize]) -> Result<bool, NoFloat> {
        let mut numbers: HashMap<(Option<&str>, usize), String> = HashMap::new();
        for &size in sizes {
            for (at, &side) in self.args(size).iter().enumerate() {
                let Some(number) = self.tree.leaf(side).and_then(value_of) else {
                    continue;
                };
                let number = number?;
                let place = (self.tree.head(size), at);
                if *numbers.entry(place).or_insert_with(|| number.clone()) != number {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// RASTER-28: a value on the GPU, or a pool there, as an argument of `rel`, `vox` or `pixels`.
    fn sizes_on_the_gpu(&mut self) {
        for (id, role) in self.scoped.roles.iter().enumerate() {
            let sides = match role {
                Role::Rel(side) => std::slice::from_ref(side),
                Role::Sides(sides) => sides,
                _ => continue,
            };
            if sides.iter().any(|&side| self.lies_on_the_gpu(side)) {
                self.found_there("E-GPU-02", self.line(id));
            }
        }
    }

    /// Whether the text and the types show a value of the GPU here, or a pool there.
    fn lies_on_the_gpu(&self, node: usize) -> bool {
        let is_a_pool = self.types.name(self.typ(node)) == Some(Name::Pool);
        self.over(node).is_some() || is_a_pool && self.kinds[node].only() == Some(Kinds::GPU_POOL)
    }

    /// E-GROESSE-03 where the text does not show that `:nearest` or `:reset` stands behind a `:resize` (RASTER-73,
    /// RASTER-78), or where no raster lies in the cell (RASTER-73).
    fn resizes(&mut self) {
        let resizes = self.scoped.resizes.iter();
        let mut resizes: Vec<(usize, usize)> = resizes.map(|(&prev, &how)| (prev, how)).collect();
        resizes.sort_unstable();
        for (prev, how) in resizes {
            let shown = self.shown_behind(how);
            let mut literals = shown.literals.iter();
            let is_another =
                literals.any(|&k| !matches!(self.tree.leaf(k), Some(":nearest" | ":reset")));
            if is_another || shown.is_unseen {
                self.found_there("E-GROESSE-03", self.line(how));
            }
            let Role::Prev {
                start: Some(start), ..
            } = self.scoped.roles[prev]
            else {
                continue;
            };
            let cell = self.typ(start);
            if is_another || self.types.is_any(cell) {
                continue;
            }
            match self.holds_a_raster(cell) {
                // The model does not look into a list in a list, an `Option` in an `Option` and so on (RASTER-73).
                true if !self.shows_a_raster(cell, &mut Vec::new(), &mut 0) => {
                    self.unstated.get_or_insert(FAULT);
                }
                true => {}
                false => self.found_there("E-GROESSE-03", self.line(prev)),
            }
        }
    }

    /// Whether a raster lies in a value of this type.
    pub(super) fn holds_a_raster(&mut self, of: Type) -> bool {
        self.holds_anywhere(of, |types, of| {
            matches!(types.name(of), Some(Name::Raster(_)))
        })
    }

    /// The same on a way on which no kind of type comes twice, as far as a few steps show it.
    fn shows_a_raster(&mut self, of: Type, met: &mut Vec<Name>, steps: &mut usize) -> bool {
        *steps += 1;
        let Some(name) = self.types.name(of) else {
            return false;
        };
        if met.contains(&name) || *steps > MOST_STEPS {
            return false;
        }
        if matches!(name, Name::Raster(_)) {
            return true;
        }
        let mut parts = self.types.args(of).to_vec();
        if let Name::Defined(_) = name {
            parts.extend(self.parts_of(of).unwrap_or_default());
        }
        met.push(name);
        let mut parts = parts.into_iter();
        let shows = parts.any(|part| self.shows_a_raster(part, met, steps));
        met.pop();
        shows
    }

    /// Whether this holds for a type or for one that lies in it, as what it is made of or as a part of a value.
    pub(super) fn holds_anywhere(
        &mut self,
        of: Type,
        found: impl Fn(&Types, Type) -> bool,
    ) -> bool {
        self.any_within(of, |_| true, found)
    }

    /// Whether this holds for a type or for one of which a part of a value can be: not for what a function in it
    /// takes or gives.
    pub(super) fn carries(&mut self, of: Type, found: impl Fn(&Types, Type) -> bool) -> bool {
        self.any_within(of, |name| name != Name::Function, found)
    }

    /// Whether a value of this type holds a collection, a curve or a mesh, and whether it holds an animation, also in
    /// a field, in a payload or behind a `Some`; what these hold says nothing (GPU-28, ANIM-24), nor what a raster in
    /// it is made of.
    pub(super) fn unfixed_in(&mut self, of: Type) -> [bool; 2] {
        let (mut held, mut todo, mut met) = ([false; 2], vec![of], BTreeSet::new());
        while let Some(of) = todo.pop() {
            match self.types.name(of) {
                Some(Name::Geometry(Geometry::Anim)) => held[1] = true,
                Some(Name::List | Name::Map | Name::Pool | Name::Events | Name::Geometry(_)) => {
                    held[0] = true;
                }
                Some(Name::Function | Name::Raster(_)) => {}
                Some(Name::Defined(number)) if !met.insert(number) => {}
                Some(Name::Defined(_)) => todo.extend(self.parts_of(of).unwrap_or_default()),
                _ => todo.extend(self.types.args(of)),
            }
        }
        held
    }

    fn any_within(
        &mut self,
        of: Type,
        goes_on: impl Fn(Name) -> bool,
        found: impl Fn(&Types, Type) -> bool,
    ) -> bool {
        let (mut todo, mut met) = (vec![of], BTreeSet::new());
        while let Some(of) = todo.pop() {
            if found(&self.types, of) {
                return true;
            }
            match self.types.name(of) {
                Some(Name::Defined(number)) if !met.insert(number) => {}
                Some(Name::Defined(_)) => todo.extend(self.parts_of(of).unwrap_or_default()),
                Some(name) if !goes_on(name) => {}
                _ => todo.extend(self.types.args(of)),
            }
        }
        false
    }

    /// What the text shows as the value here: the literal, through a name that a `let` binds, in each branch and as
    /// the value of a `let`.
    pub(super) fn shown_behind(&self, how: usize) -> ShownBehind {
        let (mut todo, mut seen) = (vec![how], BTreeSet::new());
        let mut shown = ShownBehind::default();
        while let Some(id) = todo.pop() {
            if !seen.insert(id) {
                continue;
            }
            if let Some(text) = self.tree.leaf(id) {
                match leaf::kind(text) {
                    Kind::Name => match self.scoped.expression_of(self.tree, id) {
                        Some(of) => todo.push(of),
                        None => shown.is_unseen = true,
                    },
                    Kind::Number | Kind::Bool | Kind::String | Kind::Keyword => {
                        shown.literals.push(id);
                    }
                    Kind::Blank => shown.is_to_come = true,
                    _ => shown.is_unseen = true,
                }
                continue;
            }
            match &self.scoped.roles[id] {
                Role::If {
                    then, otherwise, ..
                } => todo.extend([*then, *otherwise]),
                Role::Match { branches, .. } => {
                    todo.extend(branches.iter().filter_map(|&branch| {
                        match self.scoped.roles[branch] {
                            Role::Branch { expression, .. } => Some(expression),
                            _ => None,
                        }
                    }));
                }
                Role::Body { body, .. } if self.tree.head(id) == Some("let") => {
                    todo.extend(body.last())
                }
                // In a `[…]` or a `{…}` nobody sees a size.
                _ if matches!(self.tree.bracket(id), Some("[" | "{")) => shown.literals.push(id),
                _ => shown.is_unseen = true,
            }
        }
        shown
    }

    /// W-HINWEIS-17 at a `sample` that filters a raster of records field by field although the program has an instance
    /// of `Lerp` for them (RASTER-75).
    fn readings_past_a_lerp(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        let mut own = BTreeSet::new();
        for &top in tree.tops() {
            if let [head, interface, of, ..] = *tree.children(top)
                && matches!(scoped.roles[top], Role::Definition)
                && tree.leaf(head) == Some("instance")
                && tree.leaf(interface) == Some("Lerp")
            {
                own.extend(tree.leaf(of));
            }
        }
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::Texel {
                raster,
                filter: Some(Filter::Linear),
                ..
            } = *role
            else {
                continue;
            };
            let texel = self.types.texel_of(self.typ(raster));
            if let Some(Name::Defined(of)) = texel.and_then(|texel| self.types.name(texel))
                && matches!(scoped.types[of].parts, Parts::Record(_))
                && own.contains(scoped.types[of].names.name.as_str())
            {
                self.found_there("W-HINWEIS-17", self.line(id));
            }
        }
    }

    /// In another island than `main`, and in a Control, the model does not compute with rasters (box
    /// `island-rasters`). What stands behind the `:size` of an island has its own findings (RASTER-67).
    fn rasters_of_islands(&mut self) {
        let scoped = self.scoped;
        let is_one = |role: &Role| matches!(role, Role::Island | Role::Source(Some(_)));
        if !scoped.roles.iter().any(is_one) {
            return;
        }
        let elsewhere = self.in_other_islands();
        let islands = scoped.outside.islands.iter();
        let sizes: Vec<usize> = islands.filter_map(|island| island.size).collect();
        let of_a_size = scoped.inside(&sizes);
        let is_there = |id: usize| {
            matches!(scoped.form_at(self.tree, id), Some("rel" | "readback"))
                || self.tree.head(id).is_some()
                    && (self.lies_on_the_gpu(id) || self.types.layers(self.typ(id)).is_some())
        };
        let mut nodes = 0..scoped.roles.len();
        if nodes.any(|id| elsewhere[id] && !of_a_size[id] && is_there(id)) {
            self.leave_open(ISLAND_RASTERS);
        }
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
