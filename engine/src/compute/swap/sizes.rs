//! The size of a raster in a cell at a swap (SWAP-64). Where the new version gives the start value another size, a
//! `prev` reads the raster in that size from then on ([`crate::compute::resized`]). Here the swap notes which rasters
//! these are, and whether one of them loses something: a smaller one is a loss, if it is held for the logic (SWAP-59),
//! and so is one that begins anew with `:resize :reset`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use super::fleeting::{Firm, Of};
use super::{Key, NEW, OLD, Pair, Side, Swap, active};
use crate::check::shown_behind;
use crate::column::{Column, Data, Extent, Raster};
use crate::compute::kernel::fields_of;
use crate::compute::resized::{Anew, Sizes, Unread};
use crate::part::FAULT;
use crate::scope::{Role, Target};

/// What a cell begins with in a version.
#[derive(Clone, Copy)]
struct Beginning<'v> {
    /// The field path by which a `prev` reads the cell.
    fields: &'v str,
    start: usize,
    /// What stands behind the `:resize` of that `prev`.
    how: Option<usize>,
}

/// The sizes of start values: the code of each, and how large it is in this run, where the text shows it.
type Begun = BTreeMap<u32, Option<Extent>>;

/// A raster in a cell whose size a swap changes, with the sizes that the start values had for it.
struct Changed<'v> {
    fields: &'v str,
    lane: usize,
    raster: Raster,
    sizes: Rc<Begun>,
}

/// What a swap has found of the sizes of rasters.
#[derive(Default)]
pub(super) struct Resized<'v> {
    /// The rasters of the new version whose size it changes, each in its cell.
    changed: Vec<(Key, Changed<'v>)>,
    /// Whether one of them loses something.
    pub(super) lost: Firm,
    /// The model asks of one whether it does, and the text does not show it.
    pub(super) untold: bool,
}

/// Whether a raster loses something with its new size.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Loses {
    Nothing,
    Some,
    Untold,
}

/// What a text shows behind a `:resize`, or that none is there.
struct Shown {
    may_reset: bool,
    /// It says `:reset` for sure.
    resets: bool,
}

impl<'v> Swap<'v, '_> {
    /// Notes the rasters in this cell to which the new version gives another size; the first of these places is that in
    /// the cells of the old version, the second one that in the new version.
    pub(super) fn notes_sizes(
        &mut self,
        pair: &Pair,
        of: [Of; 2],
        at: [Key; 2],
        column: &Column,
    ) -> Result<(), &'static str> {
        self.notes_sizes_of(pair, of, at, column, None)
    }

    /// The same of a value of one lane, which such a cell holds in this lane of it.
    pub(super) fn notes_sizes_of(
        &mut self,
        pair: &Pair,
        of: [Of; 2],
        at: [Key; 2],
        column: &Column,
        lies_in: Option<usize>,
    ) -> Result<(), &'static str> {
        let lanes = active(column);
        let is_one = |data: &Data, _: &[usize], _: Option<&_>| matches!(data, Data::Raster(_));
        if self.looks || !column.data.any_within(&lanes, None, &[], &is_one) {
            return Ok(());
        }
        let versions = Rc::clone(&self.plain.versions);
        let begins = [OLD, NEW].map(|side| beginnings(versions[side].side, of[side]));
        let mut sizes: [BTreeMap<&str, Begun>; 2] = Default::default();
        let mut now = Vec::new();
        for side in [OLD, NEW] {
            for begin in &begins[side] {
                let from = (begin.start, pair.calls[side]);
                let size = self.ways[side].size(self.codes, &versions[side], from);
                let measured = size.measured(versions[NEW].side.scoped.size)?;
                let of_the_path = sizes[side].entry(begin.fields).or_default();
                of_the_path.insert(size.code, measured);
                if side == NEW {
                    now.push(measured);
                }
            }
        }
        let before: Vec<(&str, &Begun)> = sizes[OLD].iter().map(|(&path, of)| (path, of)).collect();
        let before = sizes[NEW].keys().map(|&fields| {
            let begun = beside(&column.data, fields, &before);
            (fields, Rc::new(begun))
        });
        let before: BTreeMap<&str, Rc<Begun>> = before.collect();
        let mut changed = Vec::new();
        for (&fields, now) in &sizes[NEW] {
            let (_, lying) = column.data.way_behind(fields_of(fields));
            for &lane in &lanes {
                for raster in lying.rasters(lane) {
                    let lane = lies_in.unwrap_or(lane);
                    // Since an earlier swap it may wait behind this path, or behind another one where the version in between
                    // has not read this one.
                    let waits = self.whole.unread.get(&at[OLD]).into_iter().flatten();
                    let waits = waits.filter(|of| of.lane == lane && of.raster.is(&raster));
                    let is_read = sizes[OLD].contains_key(fields);
                    let mut earlier: Vec<(Arc<str>, Begun)> = Vec::new();
                    for of in waits.filter(|of| *of.fields == *fields || !is_read) {
                        let texts = of.sizes.texts.iter();
                        let texts = texts.map(|text| self.codes.of_a_lasting(text));
                        let begun = texts.map(|code| (code, of.sizes.one)).collect();
                        earlier.push((Arc::clone(&of.fields), begun));
                    }
                    let earlier: Vec<(&str, &Begun)> =
                        earlier.iter().map(|(path, of)| (&**path, of)).collect();
                    let waited = beside(&column.data, fields, &earlier);
                    let sizes = match waited.is_empty() {
                        true => Rc::clone(&before[fields]),
                        false => Rc::new(waited),
                    };
                    if !sizes.keys().eq(now.keys()) {
                        let sizes_told = sizes.values().chain(now.values()).all(Option::is_some);
                        if !self.guides.are_none()
                            && !sizes_told
                            && self.are_called_alike(&begins, fields, pair.calls)
                        {
                            // The model compares the names as they are written, against SWAP-46.
                            return Err(FAULT);
                        }
                        changed.push(Changed {
                            fields,
                            lane,
                            raster,
                            sizes,
                        });
                    }
                }
            }
        }
        if changed.is_empty() {
            return Ok(());
        }
        let shown = |begin: &Beginning<'_>| shown(versions[NEW].side, begin.how);
        let begins: Vec<(&str, Option<Extent>, Shown)> = (begins[NEW].iter().zip(now))
            .map(|(begin, now)| (begin.fields, now, shown(begin)))
            .collect();
        let of_a_lane = |lane: usize| {
            let changed = changed.iter().filter(|of| of.lane == lane);
            loses(&begins, &before, &changed.collect::<Vec<_>>())
        };
        let own = lanes.iter().map(|&lane| lies_in.unwrap_or(lane));
        let losses: Vec<Loses> = own.map(of_a_lane).collect();
        if losses.iter().any(|&of| of != Loses::Nothing) {
            match self.is_a_loss(pair.lying(), of[OLD], Some(column))? {
                Firm::No => {}
                firm @ (Firm::Open | Firm::Disputed) => {
                    self.resized.lost = self.resized.lost.max(firm);
                }
                Firm::Yes => {
                    self.resized.untold |= losses.contains(&Loses::Untold);
                    if losses.contains(&Loses::Some) {
                        self.resized.lost = Firm::Yes;
                    }
                }
            }
        }
        let changed = changed.into_iter().map(|of| (at[NEW], of));
        self.resized.changed.extend(changed);
        Ok(())
    }

    /// Whether the sizes that these start values have behind this field path are the same with the names that hints give.
    fn are_called_alike(
        &mut self,
        begins: &[Vec<Beginning<'_>>; 2],
        fields: &str,
        calls: [usize; 2],
    ) -> bool {
        let versions = Rc::clone(&self.versions);
        let [old, new] = [OLD, NEW].map(|side| {
            let of = begins[side].iter().filter(|begin| begin.fields == fields);
            let codes = of.map(|begin| {
                let from = (begin.start, calls[side]);
                let size = self.ways[side].size(self.codes, &versions[side], from);
                size.code
            });
            codes.collect::<BTreeSet<u32>>()
        });
        old == new
    }

    /// Lets the cells of the new version know which rasters get another size, and says whether it is untold that
    /// something is lost, for which the model stops where no word confirms the swap.
    pub(super) fn tells_the_sizes(&mut self, cut: Firm) -> bool {
        let Resized {
            changed,
            lost,
            untold,
        } = std::mem::take(&mut self.resized);
        let codes: BTreeSet<u32> = changed
            .iter()
            .flat_map(|(_, of)| of.sizes.keys().copied())
            .collect();
        let texts = match codes.is_empty() {
            true => HashMap::new(),
            false => self.codes.lasting(codes.into_iter()),
        };
        self.to.resized = changed.iter().map(|&(at, _)| at).collect();
        let mut told: HashMap<*const Begun, Arc<Sizes>> = HashMap::new();
        for (at, of) in changed {
            let sizes = told.entry(Rc::as_ptr(&of.sizes)).or_insert_with(|| {
                let one = match of.sizes.values().collect::<Vec<_>>()[..] {
                    [&one] => one,
                    _ => None,
                };
                let texts = of.sizes.keys().map(|code| texts[code].clone());
                Arc::new(Sizes {
                    texts: texts.collect(),
                    one,
                })
            });
            let unread = Unread {
                fields: of.fields.into(),
                lane: of.lane,
                raster: of.raster.identity(),
                sizes: Arc::clone(sizes),
                anew: Anew::default(),
            };
            self.to.unread.entry(at).or_default().push(unread);
        }
        self.lost = self.lost.max(lost).max(cut);
        untold && self.lost == Firm::No
    }
}

/// What these hold beside a field path into this value: what this very path has, else what each one has that leads to the
/// same place, as into the texels of one raster.
fn beside(value: &Data, fields: &str, all: &[(&str, &Begun)]) -> Begun {
    let place = |path: &str| {
        let (steps, _) = value.way_behind(fields_of(path));
        let names = fields_of(path).take(steps).map(str::to_string);
        names.collect::<Vec<String>>()
    };
    let is_there = all.iter().any(|&(path, _)| path == fields);
    let near = all.iter().filter(|&&(path, _)| match is_there {
        true => path == fields,
        false => place(path) == place(fields),
    });
    let sizes = near.flat_map(|(_, sizes)| sizes.iter());
    sizes.map(|(&code, &size)| (code, size)).collect()
}

/// Whether the rasters of one lane of a cell lose something with the sizes that the new version begins it with, each with
/// its field path, its size and what stands behind its `:resize`; `before` are those of the old version. What is lost for
/// sure comes before what is not told (SWAP-59).
fn loses(
    begins: &[(&str, Option<Extent>, Shown)],
    before: &BTreeMap<&str, Rc<Begun>>,
    changed: &[&Changed<'_>],
) -> Loses {
    let mut out = Loses::Nothing;
    for (fields, now, shown) in begins {
        let texts = &before[fields];
        let known = match texts.values().collect::<Vec<_>>()[..] {
            [&one] => one.filter(|_| now.is_some()),
            _ => None,
        };
        for of in changed.iter().filter(|of| of.fields == *fields) {
            let size = of.raster.size;
            // Where it waits for a smaller one that was confirmed, that one counts.
            let least = match known {
                Some(known) if !of.sizes.keys().eq(texts.keys()) => smaller_of(known, size),
                _ => size,
            };
            let Some(now) = *now else {
                out = Loses::Untold;
                continue;
            };
            if now == size || known == Some(now) {
                continue;
            }
            let mut sides = now.sides().iter().zip(least.sides());
            let is_smaller = sides.any(|(now, before)| now < before);
            if !is_smaller && !shown.may_reset {
                continue;
            }
            if known.is_some() && (is_smaller || shown.resets) {
                return Loses::Some;
            }
            out = Loses::Untold;
        }
    }
    out
}

/// The smaller one of these two in each direction.
fn smaller_of(one: Extent, other: Extent) -> Extent {
    let sides = one.sides().iter().zip(other.sides());
    Extent::of(&sides.map(|(&a, &b)| a.min(b)).collect::<Vec<u32>>())
}

/// What stands behind a `:resize`.
fn shown(side: Side<'_>, how: Option<usize>) -> Shown {
    let Some(how) = how else {
        return Shown {
            may_reset: false,
            resets: false,
        };
    };
    let shown = shown_behind(side.tree, side.scoped, how);
    let is_a_reset = |&node: &usize| side.tree.leaf(node) == Some(":reset");
    let may_reset = shown.is_unseen || shown.literals.iter().any(is_a_reset);
    let is_told = !shown.is_unseen && !shown.has_a_hole;
    Shown {
        may_reset,
        resets: may_reset && is_told && shown.literals.iter().all(is_a_reset),
    }
}

/// What the cell begins with: the start value of each `prev` that reads it, the first argument of an operator with
/// state, and the start of a `states`.
fn beginnings(side: Side<'_>, of: Of) -> Vec<Beginning<'_>> {
    let scoped = side.scoped;
    let of_a_prev = |node: usize, fields, start| Beginning {
        fields,
        start,
        how: scoped.resizes.get(&node).copied(),
    };
    match of {
        Of::Name(binding) => {
            let reads = scoped.roles.iter().enumerate();
            let reads = reads.filter_map(|(node, role)| match *role {
                Role::Prev {
                    target: Target::Name(used),
                    start: Some(start),
                    delay: None,
                } if scoped.uses[used].binding == binding => {
                    let fields = side.tree.fields(scoped.uses[used].node);
                    Some(of_a_prev(node, fields, start))
                }
                _ => None,
            });
            reads.collect()
        }
        Of::Form(node) | Of::Readback(node) => match scoped.roles[node] {
            Role::Prev {
                start: Some(start),
                delay: None,
                ..
            } => vec![of_a_prev(node, "", start)],
            Role::Stateful { .. } => vec![Beginning {
                fields: "",
                start: side.tree.children(node)[1],
                how: None,
            }],
            Role::States { start, .. } => vec![Beginning {
                fields: "",
                start,
                how: None,
            }],
            _ => Vec::new(),
        },
    }
}
