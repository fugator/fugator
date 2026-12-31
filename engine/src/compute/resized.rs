//! The rasters whose size a swap changes (SWAP-64): one of the old version lies in a cell, and the start value of the
//! `prev` that reads it has another size now. The `prev` reads it in that size, converted as RASTER-58 says or as its
//! `:resize` names it (RASTER-71, RASTER-72). An operator with state that goes on from such a raster goes on in the size
//! of what it is given. What a tick of the new version computes keeps its size.

use std::cell::RefCell;
use std::sync::Arc;

use super::Walk;
use super::blocks::middle;
use super::cells::Key;
use super::held::{Held, What};
use super::instances::Lanes;
use super::kept::Question;
use super::kernel::{Builder, NO_KERNEL, fields_of};
use super::lifted::one_of;
use super::outside::Type;
use super::raster::AT_ONCE;
use super::reading::{Corner, each_float, filtered};
use super::stateful::delayed;
use super::swap::{GPU_STATE, Lasting};
use super::taken::{as_the_first, lies_never};
use crate::column::{Column, Data, Extent, Identity, Lists, Piece, Raster};
use crate::kernel::{Scalar, Step};
use crate::op::Op;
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
    /// What it became when it was read.
    pub(super) anew: Anew,
}

/// What a raster that waits became in the sizes and ways in which it was read last. It can wait for long, as long as
/// nothing takes its place in the cell, and be read in every tick.
#[derive(Clone, Debug, Default)]
pub(super) struct Anew(RefCell<Vec<(Extent, How, Raster)>>);

/// How many of them stay: as many as a body reads beside each other. A start value may have another size in each tick.
const KEPT: usize = 4;

impl Anew {
    /// The one of this size and way, or what this makes.
    fn of(
        &self,
        (size, how): (Extent, How),
        converted: impl FnOnce() -> Result<Raster, &'static str>,
    ) -> Result<Raster, &'static str> {
        let is_it = |of: &&(Extent, How, Raster)| (of.0, of.1) == (size, how);
        if let Some((_, _, known)) = self.0.borrow().iter().find(is_it) {
            return Ok(known.as_another());
        }
        let anew = converted()?;
        let mut all = self.0.borrow_mut();
        if all.len() == KEPT {
            all.remove(0);
        }
        all.push((size, how, anew.clone()));
        Ok(anew)
    }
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
        match &start.data {
            Data::Raster(start) => self.gets_another_size((at, there), path, start[lane].size),
            _ => false,
        }
    }

    /// Whether the raster that waits there is read in another size than its own, where the start value has this one.
    fn gets_another_size(&self, (at, lane): (Key, usize), path: &str, size: Extent) -> bool {
        let (_, lying) = self.cells.values[&at].data.way_behind(fields_of(path));
        let first = self.waiting_first((at, lane), path, (lying, lane));
        let before = first.and_then(|of| of.sizes.one);
        matches!(lying, Data::Raster(held) if held[lane].size != size) && before != Some(size)
    }

    /// What is known of the raster that lies there and has waited since a swap.
    fn waiting_first<'c>(
        &'c self,
        of: (Key, usize),
        path: &'c str,
        lying: (&Data, usize),
    ) -> Option<&'c Unread> {
        let mut waiting = self.cells.waiting(of, path);
        waiting.find(|of| of.lies_in(lying))
    }

    /// What the text says behind the `:resize` of a `prev`, where that is no expression.
    pub(super) fn written(&self, prev: usize) -> How {
        let how = self.scoped.resizes.get(&prev);
        let written = how.and_then(|&how| self.keyword_at(how));
        written.map_or(How::Filtered, How::of)
    }

    fn keyword_at(&self, node: usize) -> Option<&str> {
        self.tree.leaf(node).filter(|text| text.starts_with(':'))
    }

    /// What this `prev` reads of what its cell holds, where a raster in it has waited since a swap, and whether there is
    /// one.
    pub(super) fn read_after_a_swap(
        &mut self,
        (instance, prev): Key,
        start: usize,
        cell: &(Key, Option<Lanes>),
        path: &str,
        held: &mut Column,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let waits = self.waits_for_a_size(cell, path, active);
        if !waits.contains(&true) {
            return Ok(false);
        }
        let (at, lanes) = cell;
        let begun = self.computed((instance, start)).data.clone();
        let words = self
            .resize_of(prev)
            .and_then(|how| Some(self.column((instance, how))?.data.clone()));
        let written = self.written(prev);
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
        Ok(true)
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
        &self,
        (at, lane): (Key, usize),
        path: &str,
        (held, k): (&Data, usize),
        lying: (&Data, usize),
        begun: Begun<'_>,
    ) -> Result<Option<Data>, &'static str> {
        let Some(first) = self.waiting_first((at, lane), path, lying) else {
            return Ok(None);
        };
        let before = first.sizes.one;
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
                    self.in_its_new_size(first, &held, (start.size, begun.how))?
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

    /// This raster, which waits so, in this size.
    fn in_its_new_size(
        &self,
        waiting: &Unread,
        held: &Raster,
        anew: (Extent, How),
    ) -> Result<Raster, &'static str> {
        let (size, how) = anew;
        waiting.anew.of(anew, || self.converted(held, size, how))
    }

    /// The raster in this size.
    fn converted(&self, raster: &Raster, size: Extent, how: How) -> Result<Raster, &'static str> {
        self.count(size)?;
        let old = raster.texels();
        old.bring()?;
        self.more_texels(old.size(), size.texels() as usize)?;
        Ok(in_a_cell(raster, size, how))
    }
}

/// A place of a cell that stands outside a delegate: its instance and node, the lane, and the field path behind which it
/// is read.
pub(super) type Place<'t> = (usize, usize, usize, &'t str);

impl<'t> Builder<'_, 't, '_, '_> {
    /// Whether a `prev` with this start value converts the raster that waits there: then it asks what stands behind its
    /// `:resize`.
    pub(super) fn converts(&self, at: Place<'t>, start: &Held) -> bool {
        match &start.what {
            What::Raster(image) => {
                let (instance, name, lane, path) = at;
                let size = self.size_of_image(*image);
                self.walk
                    .now()
                    .gets_another_size(((instance, name), lane), path, size)
            }
            What::Either(step, two) => match self.known(*step) {
                Some(Data::Bool(holds)) => self.converts(at, &two[usize::from(!holds[0])]),
                _ => two.iter().any(|start| self.converts(at, start)),
            },
            _ => false,
        }
    }

    /// What this `prev` reads there, where a raster has waited since a swap. What stands behind its `:resize` is there
    /// where it asks for it. The two questions are whether it needs the start value, and what the cell holds.
    pub(super) fn reads_after_a_swap(
        &mut self,
        prev: usize,
        at: Place<'t>,
        of: Type<'t>,
        (begun, how): (&Held, Option<&Held>),
        asks: ([Question; 2], (usize, usize)),
    ) -> Result<Held, &'static str> {
        let (instance, name, lane, path) = at;
        let place = (instance, name);
        // Of two start values only the one counts that is chosen, as the other one may have any size.
        let mut on_the_way = Vec::new();
        let begun = &self.all_choose(begun, &mut on_the_way)?;
        if !on_the_way.is_empty() {
            let read = self.reads_after_a_swap(prev, at, of, (begun, how), asks)?;
            return self.with(read, on_the_way);
        }
        let size = match &begun.what {
            What::Unknown => return Ok(What::Unknown.into()),
            What::Either(step, two) => {
                let mut read =
                    |k: usize| self.reads_after_a_swap(prev, at, of, (&two[k], how), asks);
                let two = [read(0)?, read(1)?];
                return self.either(*step, &two[0], &two[1]);
            }
            What::Raster(image) => Some(self.size_of_image(*image)),
            _ => None,
        };
        let cell = self.cell(instance, name, lane).expect("one waits there");
        let (_, lying) = cell.data.way_behind(fields_of(path));
        let walk = self.walk.now();
        let first = walk.waiting_first((place, lane), path, (lying, lane));
        let first = first.expect("one waits there");
        let (data, there) = walk.in_a_lane(&cell.data, lane, path)?;
        if self.may_list_one(begun, of) {
            return Err(NO_KERNEL);
        }
        let held = match (&*data, size) {
            (Data::Raster(held), Some(size)) => match first.sizes.one {
                _ if !self.converts(at, begun) => None,
                // The model does not know it either. But a texel needs it perhaps only where another one is chosen.
                None => return Err(NO_KERNEL),
                Some(_) => Some((&held[there], size)),
            },
            (Data::Raster(_), None) => return Err(NO_KERNEL),
            (Data::List(_), _) => None,
            (held, _) if !self.is_as_large((held, there), begun)? => return Err(NO_KERNEL),
            _ => None,
        };
        let Some((held, size)) = held else {
            let ([starts, cell], begins) = asks;
            let waits = self.whether(starts, begins)?;
            let held = self.ask(cell, begins)?.expect("one waits there");
            return match waits {
                true => self.filled(&held, begun),
                false => Ok(held),
            };
        };
        let written = walk.written(prev);
        let Some(how) = how else {
            return match written {
                How::Reset => self.as_the_guard_has_it(begun),
                how => self.converted(at, of, (first, held), (size, how), begun),
            };
        };
        let word = match (&how.what, how.step) {
            (What::Unknown, _) => return Ok(What::Unknown.into()),
            (What::Keyword, Some(word)) => word,
            _ => return Err(NO_KERNEL),
        };
        let reset = Data::Keyword(vec![":reset".into()]);
        let (_, reset) = self.scalar(&reset, 0).expect("a keyword has a number");
        if let Some(word) = self.known(word) {
            let is_reset =
                matches!((&word, reset), (Data::Int(word), Scalar::Int(reset)) if word[0] == reset);
            let read = match is_reset {
                true => self.as_the_guard_has_it(begun)?,
                false => self.converted(at, of, (first, held), (size, How::Nearest), begun)?,
            };
            return self.with(read, how.step);
        }
        let reset = self.push(Step::Literal(reset))?;
        let is_reset = self.push(Step::Call(Op::Equal, vec![word, reset]))?;
        let start = self.as_the_guard_has_it(begun)?;
        let nearest = self.converted(at, of, (first, held), (size, How::Nearest), begun)?;
        self.either(is_reset, &start, &nearest)
    }

    /// This value with the one of two at each place where they stand and all texels choose the same, and the steps that
    /// choose.
    fn all_choose(&mut self, of: &Held, by: &mut Vec<usize>) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        Ok(match &of.what {
            What::Either(step, two) => match self.known(*step) {
                Some(Data::Bool(holds)) => {
                    by.push(*step);
                    let taken = self.all_choose(&two[usize::from(!holds[0])], by)?;
                    self.with(taken, of.step)?
                }
                _ => of.clone(),
            },
            What::Record(record) => {
                let fields = record.fields.iter().map(|field| self.all_choose(field, by));
                Held {
                    what: record.with(fields.collect::<Result<_, _>>()?),
                    step: of.step,
                }
            }
            _ => of.clone(),
        })
    }

    /// This raster out of a cell in the size of its start value.
    fn converted(
        &mut self,
        at @ (instance, name, ..): Place<'t>,
        of: Type<'t>,
        (waiting, held): (&Unread, &Raster),
        anew: (Extent, How),
        start: &Held,
    ) -> Result<Held, &'static str> {
        let known = self.anew.iter().find(|of| (of.0, of.1) == (at, anew));
        let (held, waits) = match known {
            Some((_, _, held, waits)) => (held.clone(), *waits),
            None => {
                let raster = self.walk.now().in_its_new_size(waiting, held, anew)?;
                let data = self.walk.now().anew(Data::Raster(vec![raster]));
                let waits = self.waits((instance, name), &data)?;
                let held = self.held_outside(&data, 0, of)?;
                self.anew.push((at, anew, held.clone(), waits));
                (held, waits)
            }
        };
        match waits {
            true => self.filled(&held, start),
            false => Ok(held),
        }
    }

    /// Whether a raster may stand in this value where no field names it, as in a list.
    fn may_list_one(&self, held: &Held, of: Type<'t>) -> bool {
        match &held.what {
            What::Record(record) => {
                let types = self.types_of_fields(of);
                let mut fields = record.fields.iter().enumerate();
                fields.any(|(k, field)| self.may_list_one(field, Type::one_of(types, k)))
            }
            What::Either(_, two) => two.iter().any(|held| self.may_list_one(held, of)),
            What::List(_) | What::Case(_) | What::OneOf(..) | What::Other => match of {
                Type::Of(of) => of.can_hold_a_raster(&self.walk.scoped.types),
                Type::Vector(_) | Type::Vectors(_) => false,
                Type::Unknown => true,
            },
            _ => false,
        }
    }

    /// Whether the rasters that the fields of these two name have the same sizes.
    fn is_as_large(&self, held: (&Data, usize), begun: &Held) -> Result<bool, &'static str> {
        let (data, lane) = held;
        Ok(match (data, &begun.what) {
            (_, What::Either(_, two)) => {
                self.is_as_large(held, &two[0])? && self.is_as_large(held, &two[1])?
            }
            (Data::Raster(held), What::Raster(image)) => {
                held[lane].size == self.size_of_image(*image)
            }
            (Data::Record(_), What::Record(of)) => {
                for (field, begun) in data.fields().iter().zip(&of.fields) {
                    if !self.is_as_large((field, lane), begun)? {
                        return Ok(false);
                    }
                }
                true
            }
            (Data::Raster(_), _) => return Err(NO_KERNEL),
            _ => true,
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// As long as a raster waits, each size and way in which it is read is made once, also where some are read in turn, and
    /// of many only the last ones stay.
    #[test]
    fn what_was_converted_stays() {
        let anew = Anew::default();
        let mut made = 0;
        let mut read = |side: u32, how: How| {
            let size = Extent::of(&[side, 1]);
            let raster = anew.of((size, how), || {
                made += 1;
                Ok(Raster::new(
                    size,
                    Arc::new(Data::Int(vec![made; side as usize].into())),
                ))
            });
            let raster = raster.expect("it is made");
            assert_eq!(raster.size, size);
            let Data::Int(texels) = raster.texels() else {
                unreachable!("it is of Ints")
            };
            texels[0]
        };
        let ways = [(3, How::Filtered), (3, How::Nearest), (5, How::Filtered)];
        let first = ways.map(|(side, how)| read(side, how));
        assert_eq!(first, [1, 2, 3]);
        for _ in 0..3 {
            assert_eq!(ways.map(|(side, how)| read(side, how)), first);
        }
        for side in 10..20 {
            read(side, How::Filtered);
        }
        assert_eq!(read(3, How::Filtered), 14);
        assert!(anew.0.borrow().len() <= KEPT);
    }
}
