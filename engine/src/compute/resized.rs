//! The rasters whose size a swap changes (SWAP-64): one of the old version lies in a cell, and the start value of the
//! `prev` that reads it has another size now. The `prev` reads it in that size, converted as RASTER-58 says or as its
//! `:resize` names it (RASTER-71, RASTER-72). An operator with state that goes on from such a raster goes on in the size
//! of what it is given. What a tick of the new version computes keeps its size.

use std::sync::Arc;

use super::Walk;
use super::blocks::middle;
use super::cells::Key;
use super::instances::Lanes;
use super::kernel::fields_of;
use super::lifted::one_of;
use super::raster::AT_ONCE;
use super::reading::{Corner, each_float, filtered};
use super::stateful::delayed;
use super::swap::{GPU_STATE, Lasting};
use super::taken::{as_the_first, lies_never};
use crate::column::{Column, Data, Extent, Identity, Lists, Piece, Raster};
use crate::reading::{Edge, between, texel, under};
use crate::scope::{Role, Target};
use crate::stateful::Stateful;

/// A raster that a swap found in a cell and that no form has read since.
#[derive(Clone, Debug)]
pub(super) struct Unread {
    /// The field path behind which a `prev` reads it.
    pub(super) fields: Arc<str>,
    pub(super) lane: usize,
    pub(super) raster: Identity,
    pub(super) sizes: Arc<Sizes>,
    /// What it became when it was read last, in this size: it stays in its cell as long as nothing takes its place.
    pub(super) anew: Option<(Extent, How, Raster)>,
}

/// The sizes that the start values had for a raster when it came into its cell.
#[derive(Debug)]
pub(super) struct Sizes {
    pub(super) texts: Vec<Lasting>,
    /// How large that is, where it is one and the text shows it.
    pub(super) one: Option<Extent>,
}

impl Unread {
    /// Whether it lies in this value in this lane.
    fn lies_in(&self, (value, lane): (&Data, usize)) -> bool {
        let is_it = |data: &Data, lanes: &[usize], _: Option<&_>| match data {
            Data::Raster(rasters) => lanes.iter().any(|&lane| self.raster.is(&rasters[lane])),
            _ => false,
        };
        value.any_within(&[lane], None, &[], &is_it)
    }
}

/// What a form begins with where its cell holds nothing: the start value of a `prev`, or the first argument of an
/// operator with state.
#[derive(Clone, Copy)]
struct Begun<'d> {
    value: &'d Data,
    lane: usize,
    how: How,
}

/// How a raster gets its new size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    Filtered,
    Nearest,
    /// It begins anew (RASTER-72).
    Reset,
}

impl How {
    /// What this keyword says behind a `:resize`.
    fn of(word: &str) -> How {
        match word {
            ":reset" => How::Reset,
            _ => How::Nearest,
        }
    }
}

/// Whether a raster stands in this value where no field names it, as in a list.
fn is_listed(value: &Data, lane: usize) -> bool {
    match value {
        Data::Raster(_) => false,
        Data::Record(_) => value.fields().iter().any(|field| is_listed(field, lane)),
        _ => {
            let is_one = |data: &Data, _: &[usize], _: Option<&_>| matches!(data, Data::Raster(_));
            value.any_within(&[lane], None, &[], &is_one)
        }
    }
}

/// Whether the rasters that the fields of these two name have the same sizes.
fn are_as_large([held, begun]: [&Data; 2], lanes: [usize; 2]) -> bool {
    match (held, begun) {
        (Data::Raster(held), Data::Raster(begun)) => held[lanes[0]].size == begun[lanes[1]].size,
        (Data::Record(_), Data::Record(_)) => {
            let mut fields = held.fields().iter().zip(begun.fields());
            fields.all(|(held, begun)| are_as_large([held, begun], lanes))
        }
        _ => true,
    }
}

/// The same with another one for each raster that waits and to which only lists lead. Of a record in a list the model
/// takes only that anew, and not what stands in it.
fn with_others_in_lists(data: &Data, waits: &dyn Fn(&Raster) -> bool) -> Option<Data> {
    match data {
        Data::Raster(_) => data.with_rasters(&|raster| waits(raster).then(|| raster.as_another())),
        Data::List(lists) => with_others_in_lists(&lists.of, waits).map(|of| {
            Data::List(Lists {
                spans: lists.spans.clone(),
                of: Arc::new(of),
            })
        }),
        _ => None,
    }
}

/// The values of these lanes, where there are some in their place.
fn with_these(data: &Data, others: &[Option<Data>]) -> Data {
    let pieces = others.iter().enumerate().map(|(lane, other)| match other {
        Some(other) => (other, 0, 1),
        None => (data, lane, 1),
    });
    Data::joined(&pieces.collect::<Vec<Piece<'_>>>())
}

/// The values that a `history` or a `delay` has kept (NATIVE-18); none for an operator that keeps only one.
fn kept_values(of: Stateful, held: &Data) -> Option<&Lists> {
    let kept = match of {
        Stateful::History => held,
        Stateful::Delay => &held.fields()[0],
        _ => return None,
    };
    let Data::List(kept) = kept else {
        unreachable!("they are kept as a list")
    };
    Some(kept)
}

impl Walk<'_, '_, '_> {
    /// The lanes in which a `prev` reads a raster that has waited since a swap: there it needs its start value.
    pub(super) fn waits_for_a_size(
        &self,
        (at, lanes): &(Key, Option<Lanes>),
        path: &str,
        active: &[bool],
    ) -> Vec<bool> {
        let active = active.iter().enumerate();
        let waits = active.map(|(lane, &on)| {
            let there = lanes.as_ref().map_or(lane, |lanes| lanes[lane]);
            on && self.waits_in(*at, there, path)
        });
        waits.collect()
    }

    /// Whether such a raster lies in this lane of the cell.
    pub(super) fn waits_in(&self, at: Key, lane: usize, path: &str) -> bool {
        if !self.cells.unread.contains_key(&at) {
            return false;
        }
        let mut all = self.cells.waiting((at, lane), path);
        let cell = self.cells.values.get(&at);
        cell.filter(|cell| cell.active.get(lane) == Some(&true))
            .is_some_and(|cell| {
                let (_, lying) = cell.data.way_behind(fields_of(path));
                all.any(|of| of.lies_in((lying, lane)))
            })
    }

    /// What stands behind the `:resize` of a `prev`, where that is an expression.
    pub(super) fn resize_of(&self, prev: usize) -> Option<usize> {
        let how = *self.scoped.resizes.get(&prev)?;
        self.keyword_at(how).is_none().then_some(how)
    }

    /// Whether this `prev` converts a raster in this lane, once it has its start value: then it asks what stands behind its
    /// `:resize`.
    pub(super) fn asks_how(&self, (instance, prev): Key, lane: usize) -> bool {
        let Role::Prev {
            target,
            start: Some(start),
            ..
        } = self.scoped.roles[prev]
        else {
            return false;
        };
        let (at, lanes) = match target {
            Target::Name(used) => self.cell_of_name(instance, used),
            Target::Expression(_) | Target::Unsaid(_) => ((instance, prev), None),
        };
        let path = self.path_behind(target);
        let there = lanes.as_ref().map_or(lane, |lanes| lanes[lane]);
        let start = self.column((instance, start));
        let Some(start) = start.filter(|of| of.active[lane] && self.waits_in(at, there, path))
        else {
            return false;
        };
        let (_, lying) = self.cells.values[&at].data.way_behind(fields_of(path));
        let mut waiting = self.cells.waiting((at, there), path);
        let before = waiting.find(|of| of.lies_in((lying, there)));
        let before = before.and_then(|of| of.sizes.one);
        match (lying, &start.data) {
            (Data::Raster(held), Data::Raster(start)) => {
                let size = start[lane].size;
                held[there].size != size && before != Some(size)
            }
            _ => false,
        }
    }

    fn keyword_at(&self, node: usize) -> Option<&str> {
        self.tree.leaf(node).filter(|text| text.starts_with(':'))
    }

    /// What this `prev` reads of what its cell holds, where a raster in it has waited since a swap.
    pub(super) fn read_after_a_swap(
        &mut self,
        (instance, prev): Key,
        start: usize,
        cell: &(Key, Option<Lanes>),
        path: &str,
        held: &mut Column,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let waits = self.waits_for_a_size(cell, path, active);
        if !waits.contains(&true) {
            return Ok(());
        }
        let (at, lanes) = cell;
        let begun = self.computed((instance, start)).data.clone();
        let words = self
            .resize_of(prev)
            .and_then(|how| Some(self.column((instance, how))?.data.clone()));
        let written = self
            .scoped
            .resizes
            .get(&prev)
            .and_then(|&how| self.keyword_at(how));
        let written = written.map_or(How::Filtered, How::of);
        let whole = Arc::clone(&self.cells.values[at]);
        let (_, lying) = whole.data.way_behind(fields_of(path));
        let mut others = vec![None; active.len()];
        for lane in (0..active.len()).filter(|&lane| waits[lane]) {
            let how = match &words {
                Some(Data::Keyword(words)) => How::of(&words[lane]),
                _ => written,
            };
            let begun = Begun {
                value: &begun,
                lane,
                how,
            };
            let there = lanes.as_ref().map_or(lane, |lanes| lanes[lane]);
            let held = (&held.data, lane);
            others[lane] = self.after_a_swap((*at, there), path, held, (lying, there), begun)?;
        }
        held.data = self.anew(with_these(&held.data, &others));
        Ok(())
    }

    /// An operator with state goes on from what its cell holds, in the size of what it is given.
    pub(super) fn goes_on_after_a_swap(
        &mut self,
        at: Key,
        of: Stateful,
        given: usize,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let held = self.cells.values.get(&at).map(|cell| cell.data.clone());
        let waits = self.waits_for_a_size(&(at, None), "", active);
        if !waits.contains(&true) {
            return Ok(());
        }
        let begun = self.computed((at.0, given)).data.clone();
        let held = held.expect("it holds one");
        let mut others = vec![None; active.len()];
        for lane in (0..active.len()).filter(|&lane| waits[lane]) {
            let begun = Begun {
                value: &begun,
                lane,
                how: How::Filtered,
            };
            others[lane] = match kept_values(of, &held) {
                // Each value that it has kept goes on by itself.
                Some(kept) => {
                    let (values, first, length) = kept.piece(lane);
                    let anew = (first..first + length).map(|k| (values, k));
                    let anew = anew.map(|of| self.after_a_swap((at, lane), "", of, of, begun));
                    let anew: Vec<Option<Data>> = anew.collect::<Result<_, _>>()?;
                    let pieces = anew.iter().enumerate().map(|(k, of)| match of {
                        Some(of) => (of, 0, 1),
                        None => (values, first + k, 1),
                    });
                    let values = Data::joined(&pieces.collect::<Vec<_>>());
                    let values = Data::List(Lists::of_lengths([length], values));
                    Some(match of {
                        Stateful::Delay => {
                            let ages = Data::joined(&[(&held.fields()[1], lane, 1)]);
                            delayed([values, ages], 1)
                        }
                        _ => values,
                    })
                }
                None => {
                    let of = (&held, lane);
                    self.after_a_swap((at, lane), "", of, of, begun)?
                }
            };
        }
        others.resize(self.cells.values[&at].active.len(), None);
        let anew = self.anew(with_these(&held, &others));
        let cell = self.cells.values.get_mut(&at).expect("it holds one");
        let cell = Arc::make_mut(cell);
        cell.data = anew;
        Ok(())
    }

    /// What was in a cell and has another size now, as a new cell takes it.
    fn anew(&self, data: Data) -> Data {
        match self.is_guarded {
            true => as_the_first(data),
            false => data,
        }
    }

    /// The same for an `added` or a `removed` that compares these elements with those of now.
    pub(super) fn compares_after_a_swap(
        &mut self,
        at: Key,
        held: &mut Column,
        now: &Lists,
        active: &[bool],
    ) -> Result<(), &'static str> {
        let now = Data::List(now.clone());
        let Data::List(lists) = &held.data else {
            unreachable!("they are kept as a list")
        };
        let mut elements = vec![None; lists.of.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane] && held.active[lane]) {
            let begun = Begun {
                value: &now,
                lane,
                how: How::Filtered,
            };
            let (values, first, length) = lists.piece(lane);
            for (k, other) in elements.iter_mut().enumerate().skip(first).take(length) {
                *other = self.after_a_swap((at, lane), "", (values, k), (values, k), begun)?;
            }
        }
        if elements.iter().any(Option::is_some) {
            held.data = Data::List(Lists {
                spans: lists.spans.clone(),
                of: Arc::new(with_these(&lists.of, &elements)),
            });
        }
        Ok(())
    }

    /// What is read of this value of a cell instead; none where it is read as it is. A field path that leads into the texels
    /// of a raster gives a part of the one that lies in the cell.
    fn after_a_swap(
        &mut self,
        (at, lane): (Key, usize),
        path: &str,
        (held, k): (&Data, usize),
        lying: (&Data, usize),
        begun: Begun<'_>,
    ) -> Result<Option<Data>, &'static str> {
        let mut waiting = self.cells.waiting((at, lane), path);
        let Some(first) = waiting.find(|of| of.lies_in(lying)) else {
            return Ok(None);
        };
        let (before, kept) = (first.sizes.one, first.anew.clone());
        drop(waiting);
        if is_listed(begun.value, begun.lane) {
            return Err(GPU_STATE);
        }
        match (held, begun.value) {
            (Data::Raster(held), Data::Raster(start)) => {
                let (held, start) = (held[k].clone(), &start[begun.lane]);
                let read = if held.size == start.size || before == Some(start.size) {
                    // Once read, it is one of the new version.
                    held.as_another()
                } else if before.is_none() {
                    return Err(GPU_STATE);
                } else if begun.how == How::Reset {
                    start.clone()
                } else {
                    let (size, how) = (start.size, begun.how);
                    match kept {
                        Some((of, by, anew)) if (of, by) == (size, how) => anew.as_another(),
                        _ => {
                            let anew = self.converted(&held, size, how)?;
                            self.keeps((at, lane), path, lying, (size, how, anew.clone()));
                            anew
                        }
                    }
                };
                Ok(Some(Data::Raster(vec![read])))
            }
            (Data::List(_), _) => {
                let all: Vec<&Unread> = self.cells.waiting((at, lane), path).collect();
                let waits = |raster: &Raster| all.iter().any(|of| of.raster.is(raster));
                let held = Data::joined(&[(held, k, 1)]);
                Ok(with_others_in_lists(&held, &waits))
            }
            // Only a list without one is no start value for it.
            (Data::Raster(held), _) => Ok(Some(Data::Raster(vec![held[k].as_another()]))),
            // Which size the start value of the old version had for each of them, the model does not know.
            _ if !are_as_large([held, begun.value], [k, begun.lane]) => Err(GPU_STATE),
            _ => Ok(None),
        }
    }

    /// Keeps what a raster that waits in this lane became, for as long as it waits there.
    fn keeps(
        &mut self,
        (at, lane): (Key, usize),
        path: &str,
        lying: (&Data, usize),
        anew: (Extent, How, Raster),
    ) {
        let mut all = self.cells.unread.get_mut(&at).into_iter().flatten();
        let is_it = |of: &&mut Unread| of.lane == lane && *of.fields == *path && of.lies_in(lying);
        if let Some(of) = all.find(is_it) {
            of.anew = Some(anew);
        }
    }

    /// The raster in this size.
    fn converted(
        &mut self,
        raster: &Raster,
        size: Extent,
        how: How,
    ) -> Result<Raster, &'static str> {
        self.count(size)?;
        let old = raster.texels();
        old.bring()?;
        self.more_texels(old.size(), size.texels() as usize)?;
        Ok(in_a_cell(raster, size, how))
    }
}

/// The raster of a cell in this size. A part that was never finite there is no number, and what is mixed with it was
/// not finite either.
fn in_a_cell(raster: &Raster, size: Extent, how: How) -> Raster {
    let anew = convert(raster, size, how);
    match lies_never(raster.texels()) {
        true => Raster::new(size, Arc::new(as_the_first(anew.texels().clone()))),
        false => anew,
    }
}

/// The raster in this size as a `prev` reads it (RASTER-58).
pub(super) fn in_size(raster: &Raster, size: Extent) -> Raster {
    in_a_cell(raster, size, How::Filtered)
}

/// The raster in this size: each texel reads the old one at its place `p.uv` with `:clamp`, a `Float` with the
/// filter if it is `Filtered`, and anything else the texel that lies there (RASTER-58, RASTER-71).
fn convert(raster: &Raster, size: Extent, how: How) -> Raster {
    let old = raster.texels();
    let count = size.texels() as usize;
    let sides = size.sides();
    let mut parts = Vec::new();
    for first in (0..count).step_by(AT_ONCE) {
        let part = first..count.min(first + AT_ONCE);
        let (mut at, mut corners) = (Vec::new(), Vec::new());
        for mut k in part.clone() {
            let (mut nearest, mut corner) = ([0; 3], Corner::default());
            for (d, &side) in sides.iter().enumerate() {
                let u = middle((k % side as usize) as u32, side);
                k /= side as usize;
                nearest[d] = under(u, raster.size.sides()[d]);
                (corner.0[d], corner.1[d]) = between(u, raster.size.sides()[d]);
            }
            at.push(texel(nearest, raster.size.sides(), Edge::Clamp));
            corners.push(corner);
        }
        let texels = vec![old; part.len()];
        parts.push(match how {
            How::Filtered => {
                let mixed = |lane: usize, texels: &[f32]| {
                    filtered(raster, texels, corners[lane], Edge::Clamp)
                };
                each_float(&texels, &at, &mixed)
            }
            _ => Data::texels_at(&texels, &at),
        });
    }
    Raster::held(size, one_of(parts))
}
