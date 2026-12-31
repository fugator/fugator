//! What a node of a GPU body gives while its kernel is built ([`super::kernel`]): the step of a value,
//! or a record, a value of an enum or a vector whose parts are such steps. A kernel has steps only
//! for numbers and `Bool`; that a value is made of others, only the text of the program says, the
//! same for all texels. So an `if` over two records is one over each of their fields.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use super::composed::Steps;
use super::in_words::{are_of_a_time, of_parts};
use super::kernel::{Builder, Callee, NO_KERNEL};
use super::lifted::same_lanes;
use super::loops::List;
use super::outside::Type;
use super::picked::images_of;
use super::taken::{as_a_start, is_finite, raster_in_place};
use super::unrolled::Items;
use super::{DEEPEST_VALUE, LARGE_VALUES, MOST_IN_A_VALUE, Walk};
use crate::column::{Counts, Data, Names, Of, Raster};
use crate::kernel::{Field, Scalar, Step};
use crate::library::Vector;
use crate::op::Op;

/// Between how many rasters, or values that no kernel computes with, a loop chooses at most: each is read
/// or computed for every texel.
const MOST_OPTIONS: usize = 32;

/// A raster that a kernel reads in the place of what a cell holds, if it holds one, and a start value.
pub(super) struct InPlace {
    held: Option<Raster>,
    start: Raster,
    read: Raster,
}

/// What a node gives.
#[derive(Clone)]
pub(super) struct Held {
    pub(super) what: What,
    /// The step of its value. For what no step gives, a step with all that is computed on the way
    /// there, such as the other arguments of the call that gave it.
    pub(super) step: Option<usize>,
}

/// A value that no kernel computes with, as a column of one lane.
pub(super) struct Fixed {
    data: Arc<Data>,
    /// Whether the builder has looked at it. Many a record holds a time that no texel reads.
    is_read: AtomicBool,
}

/// What kind of thing a node gives, the same for all texels but for the values of steps.
#[derive(Clone)]
pub(super) enum What {
    /// The value of the step.
    Value,
    /// A keyword: the step gives a number that no other one has.
    Keyword,
    /// The place `p`, in a raster of so many directions.
    Place(usize),
    /// A record or a vector.
    Record(Arc<Record>),
    /// A value of an enum.
    Case(Arc<Case>),
    /// A raster from outside, by the number of its image ([`super::outside::Image`]).
    Raster(usize),
    /// One of two rasters, or of two values that no kernel computes with: the first one where this
    /// step holds.
    Either(usize, Arc<[Held; 2]>),
    Function(Callee),
    /// A list, or a `Seq`: how each of its elements is computed.
    List(Arc<List>),
    /// A list in the kernel of a sample: each of its elements.
    Items(Arc<Items>),
    /// What no kernel computes with and all texels have alike, such as a time or a size: a column of
    /// one lane. The CPU computes what comes of it.
    Same(Arc<Fixed>),
    /// The one of these that has the number which the step gives: rasters, or values that no kernel
    /// computes with. Only what a loop keeps from round to round is said so ([`Builder::choices`]), and
    /// beside them in how many rounds others can still join them.
    OneOf(usize, Arc<[Held]>, u64),
    /// Something else that no kernel computes with.
    Other,
    /// Something from outside that is not computed yet, or that hangs on it.
    Unknown,
}

/// Which number a raster gets that a loop keeps, or a value that no kernel computes with.
#[derive(Clone, Copy)]
pub(super) enum Among<'h> {
    /// The one among those between which it is chosen itself, in a loop of at most so many rounds.
    Its(u64),
    /// The one among those of this value, which is of the same type.
    Those(&'h Held),
    /// Any: no one reads it.
    NoMatter,
}

/// A record or a vector with its fields.
pub(super) struct Record {
    pub(super) names: Arc<Names>,
    pub(super) fields: Vec<Held>,
    extent: Extent,
}

/// A value of an enum: the step of the number of its case, and for each case that it can have, by
/// its number, the payload. In a texel of another case that has no meaning.
pub(super) struct Case {
    pub(super) names: Arc<Names>,
    pub(super) case: usize,
    pub(super) payloads: Vec<(usize, Vec<Held>)>,
    extent: Extent,
}

impl Record {
    /// The same with these fields, which are as large.
    pub(super) fn with(&self, fields: Vec<Held>) -> What {
        What::Record(Arc::new(Record {
            names: Arc::clone(&self.names),
            fields,
            extent: self.extent,
        }))
    }
}

impl Case {
    /// The same with these payloads, which are as large.
    pub(super) fn with(&self, payloads: Vec<(usize, Vec<Held>)>) -> What {
        What::Case(Arc::new(Case {
            names: Arc::clone(&self.names),
            case: self.case,
            payloads,
            extent: self.extent,
        }))
    }

    /// The payloads lie by the numbers of their cases, however the value comes about: so two of one type
    /// with the same cases have their leaves in one order, such as the value so far of a loop and the
    /// next one.
    fn of(
        names: &Arc<Names>,
        case: usize,
        mut payloads: Vec<(usize, Vec<Held>)>,
    ) -> Result<What, &'static str> {
        payloads.sort_by_key(|&(case, _)| case);
        let extent = Extent::around(payloads.iter().flat_map(|(_, payload)| payload))?;
        Ok(What::Case(Arc::new(Self {
            names: Arc::clone(names),
            case,
            payloads,
            extent,
        })))
    }

    pub(super) fn payload(&self, case: usize) -> Option<&Vec<Held>> {
        let mut payloads = self.payloads.iter();
        payloads.find(|(of, _)| *of == case).map(|(_, held)| held)
    }
}

/// Of how many values one is made, and how deep they lie in one another, as on the CPU
/// ([`crate::column::Data::size`]).
#[derive(Clone, Copy)]
struct Extent {
    size: usize,
    depth: usize,
}

impl Extent {
    fn around<'h>(parts: impl Iterator<Item = &'h Held>) -> Result<Extent, &'static str> {
        let mut all = Extent { size: 1, depth: 1 };
        for part in parts {
            let part = match &part.what {
                What::Record(of) => of.extent,
                What::Case(of) => of.extent,
                _ => Extent { size: 1, depth: 0 },
            };
            all.size = all.size.saturating_add(part.size);
            all.depth = all.depth.max(part.depth + 1);
        }
        match all.size > MOST_IN_A_VALUE || all.depth > DEEPEST_VALUE {
            true => Err(LARGE_VALUES),
            false => Ok(all),
        }
    }
}

impl From<What> for Held {
    fn from(what: What) -> Self {
        Held { what, step: None }
    }
}

impl Fixed {
    fn new(data: Data) -> Arc<Fixed> {
        let (data, is_read) = (Arc::new(data), AtomicBool::new(false));
        Arc::new(Fixed { data, is_read })
    }

    /// What it is. The kernel hangs on it from now on.
    pub(super) fn read(&self) -> &Arc<Data> {
        self.is_read.store(true, Relaxed);
        &self.data
    }

    pub(super) fn is_read(&self) -> bool {
        self.is_read.load(Relaxed)
    }

    /// Whether a kernel that has read this one stays the same with that one.
    pub(super) fn is_like(&self, before: &Fixed) -> bool {
        !before.is_read() || same_lanes(&self.data, &before.data, &[true])[0]
    }
}

impl Held {
    /// A value that no kernel computes with and all texels have alike.
    pub(super) fn the_same(data: Data) -> Held {
        What::Same(Fixed::new(data)).into()
    }

    pub(super) fn of_step(step: usize) -> Held {
        Held {
            what: What::Value,
            step: Some(step),
        }
    }

    /// Where among its leaves the channels of each colour begin that is no part of a payload.
    pub(super) fn colors_among(&self, leaves: &[usize]) -> Vec<usize> {
        let (mut colors, mut next) = (Vec::new(), 0);
        let mut todo = vec![self];
        while let Some(held) = todo.pop() {
            let What::Record(of) = &held.what else {
                continue;
            };
            if of.names != Vector::COLOR.names() {
                todo.extend(of.fields.iter().rev());
                continue;
            }
            let channels: Option<Vec<usize>> =
                of.fields.iter().map(|channel| channel.step).collect();
            let channels = channels.unwrap_or_default();
            let behind = leaves[next..].windows(4).position(|of| *of == channels[..]);
            debug_assert!(behind.is_some(), "a colour is given channel by channel");
            if let Some(behind) = behind {
                colors.push(next + behind);
                next += behind + 4;
            }
        }
        colors
    }

    /// Of how many values it is made ([`crate::column::Data::size`]).
    pub(super) fn size(&self) -> usize {
        match &self.what {
            What::Record(of) => of.extent.size,
            What::Case(of) => of.extent.size,
            What::Same(of) => of.data.size(),
            _ => 1,
        }
    }

    /// Whether it is a raster, or one of two.
    pub(super) fn is_a_raster(&self) -> bool {
        matches!(self.one().what, What::Raster(_))
    }

    /// Whether all texels have it alike, or one of two such values, and no kernel computes with it.
    pub(super) fn is_the_same(&self) -> bool {
        matches!(self.one().what, What::Same(_))
    }

    /// Whether it is a list out of which a `filter` takes elements.
    pub(super) fn has_gaps(&self) -> bool {
        matches!(&self.what, What::List(list) if list.has_gaps)
    }

    /// Whether a column can be made of what a kernel gives for it ([`Walk::data_of`]): not where it chooses
    /// one of several rasters, or of several values that no kernel computes with, as a loop can.
    pub(super) fn can_be_given(&self) -> bool {
        let mut todo = vec![self];
        while let Some(held) = todo.pop() {
            match &held.what {
                What::Value | What::Keyword => {}
                What::Same(of) => _ = of.read(),
                What::Record(of) => todo.extend(&of.fields),
                What::Case(of) => todo.extend(of.payloads.iter().flat_map(|(_, payload)| payload)),
                What::Items(of) => todo.extend(&of.elements),
                _ => return false,
            }
        }
        true
    }

    /// Itself, or one of those between which it is chosen; they are of one kind.
    fn one(&self) -> &Held {
        let mut one = self;
        while let What::Either(_, two) = &one.what {
            one = &two[0];
        }
        one
    }
}

/// How two values agree.
#[derive(Clone, Copy)]
pub(super) enum Agree {
    /// As `=` takes them (NUM-05).
    Equal,
    /// Bit for bit (STATE-27).
    Bits,
}

/// The leaves of a value, and other steps that count.
type LeavesAndMore = (Vec<usize>, Vec<usize>);

impl<'t> Builder<'_, 't, '_, '_> {
    /// The steps of all that this value is made of, in an order that says which is which for every
    /// value of its shape; none where it hangs on what is not computed yet. No loop has states for a
    /// raster or a function.
    pub(super) fn leaves(&mut self, held: &Held) -> Result<Option<Vec<usize>>, &'static str> {
        let (mut leaves, mut todo) = (Vec::new(), vec![held]);
        while let Some(held) = todo.pop() {
            self.more_parts(1)?;
            match &held.what {
                What::Value | What::Keyword => leaves.push(held.step.expect("a value has a step")),
                What::Record(of) => todo.extend(of.fields.iter().rev()),
                What::Case(of) => {
                    leaves.push(of.case);
                    let parts = of.payloads.iter().flat_map(|(_, payload)| payload);
                    todo.extend(parts.rev());
                }
                What::OneOf(number, of, _) => leaves.extend((of.len() > 1).then_some(*number)),
                What::Place(_) => {}
                What::Unknown => return Ok(None),
                _ => return Err(NO_KERNEL),
            }
        }
        Ok(Some(leaves))
    }

    /// The same value as a raster holds it: each channel of a colour, also of one in a record, in binary16
    /// (RASTER-50).
    pub(super) fn in_format(&mut self, held: &Held) -> Result<Held, &'static str> {
        let What::Record(of) = &held.what else {
            return Ok(held.clone());
        };
        self.more_parts(of.fields.len())?;
        let is_a_colour = of.names == Vector::COLOR.names();
        let fields = of.fields.iter().map(|field| match is_a_colour {
            true => {
                let channel = self.number(field)?;
                self.value(Step::Half(channel))
            }
            false => self.in_format(field),
        });
        let fields = fields.collect::<Result<_, _>>()?;
        let rounded = self.record(Arc::clone(&of.names), fields)?;
        self.with(rounded, held.step)
    }

    /// The same leaves, but what stands in the payload of a case counts only where the value has that
    /// case: elsewhere it has no meaning, and may be no finite number, so there another value stands. Beside them the
    /// steps that were computed on the way to a part of the value, which count as well (IF-02).
    pub(super) fn leaves_that_count(
        &mut self,
        held: &Held,
    ) -> Result<Option<LeavesAndMore>, &'static str> {
        let (mut leaves, mut more) = (Vec::new(), Vec::new());
        let mut todo = vec![(held, None)];
        while let Some((held, condition)) = todo.pop() {
            self.more_parts(1)?;
            if matches!(held.what, What::Value | What::Keyword) {
                let step = held.step.expect("a value has a step");
                let otherwise = match held.what {
                    What::Keyword => {
                        let any = self.anything_like(held)?.ok_or(NO_KERNEL)?;
                        self.scalar(&any, 0).ok_or(NO_KERNEL)?.1
                    }
                    _ => self.zero(step),
                };
                leaves.push(self.only_where(condition, step, otherwise)?);
                continue;
            }
            if let Some(step) = held.step {
                let zero = self.zero(step);
                more.push(self.only_where(condition, step, zero)?);
            }
            match &held.what {
                What::Record(of) => {
                    let fields = of.fields.iter().rev();
                    todo.extend(fields.map(|field| (field, condition)));
                }
                What::Case(of) => {
                    let Some(&(first, _)) = of.payloads.first() else {
                        return Err(NO_KERNEL);
                    };
                    leaves.push(self.only_where(condition, of.case, number_of(first))?);
                    let mut parts = Vec::new();
                    for (case, payload) in &of.payloads {
                        let here = match of.payloads.len() {
                            1 => condition,
                            _ if payload.is_empty() => None,
                            _ => {
                                let here = self.is_the_case(of.case, *case)?;
                                Some(self.both(condition, here)?)
                            }
                        };
                        parts.extend(payload.iter().map(|part| (part, here)));
                    }
                    todo.extend(parts.into_iter().rev());
                }
                What::Items(of) => {
                    let elements = of.elements.iter().rev();
                    todo.extend(elements.map(|element| (element, condition)));
                }
                What::OneOf(number, of, _) if of.len() > 1 => {
                    leaves.push(self.only_where(condition, *number, Scalar::Int(0))?);
                }
                What::Place(_) | What::Same(_) | What::OneOf(..) => {}
                What::Unknown => return Ok(None),
                _ => return Err(NO_KERNEL),
            }
        }
        Ok(Some((leaves, more)))
    }

    /// These leaves of a value, with what else counts beside the first of them. A value of the program from
    /// outside has none.
    pub(super) fn with_the_first(
        &mut self,
        mut leaves: Vec<usize>,
        more: Vec<usize>,
    ) -> Result<Vec<usize>, &'static str> {
        if leaves.is_empty() {
            leaves.push(self.push(Step::Literal(Scalar::Bool(true)))?);
        }
        if !more.is_empty() {
            leaves[0] = self.push(Step::With(leaves[0], more))?;
        }
        Ok(leaves)
    }

    /// This step, where the condition holds, else this value.
    fn only_where(
        &mut self,
        condition: Option<usize>,
        step: usize,
        otherwise: Scalar,
    ) -> Result<usize, &'static str> {
        match condition {
            None => Ok(step),
            Some(condition) => {
                let otherwise = self.push(Step::Literal(otherwise))?;
                self.push(Step::If(condition, step, otherwise))
            }
        }
    }

    /// The value of the same shape whose parts these steps give, as [`Builder::leaves`] names them.
    pub(super) fn of_leaves(
        &mut self,
        shape: &Held,
        leaves: &mut dyn Iterator<Item = usize>,
    ) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        let mut leaf = || leaves.next().expect("there is a step for each part");
        let what = match &shape.what {
            What::Value | What::Keyword => {
                return Ok(Held {
                    what: shape.what.clone(),
                    step: Some(leaf()),
                });
            }
            What::Record(of) => {
                let fields = of.fields.iter().map(|field| self.of_leaves(field, leaves));
                What::Record(Arc::new(Record {
                    names: Arc::clone(&of.names),
                    fields: fields.collect::<Result<_, _>>()?,
                    extent: of.extent,
                }))
            }
            What::Case(of) => {
                let case = leaf();
                let mut payloads = Vec::new();
                for (number, payload) in &of.payloads {
                    let parts = payload.iter().map(|part| self.of_leaves(part, leaves));
                    payloads.push((*number, parts.collect::<Result<_, _>>()?));
                }
                What::Case(Arc::new(Case {
                    names: Arc::clone(&of.names),
                    case,
                    payloads,
                    extent: of.extent,
                }))
            }
            What::OneOf(_, of, _) if of.len() > 1 => {
                let number = leaf();
                return self.chosen(number, of);
            }
            What::OneOf(_, of, _) => return Ok(of[0].clone()),
            what => what.clone(),
        };
        Ok(what.into())
    }

    /// The one of these that has the number of this step.
    pub(super) fn chosen(&mut self, number: usize, of: &[Held]) -> Result<Held, &'static str> {
        self.more_parts(of.len())?;
        // Most often one step reads the raster that is chosen, and takes the number alone.
        let images = images_of(of);
        let is_spare = std::mem::replace(&mut self.is_spare, images.is_some());
        let held = self.one_after_the_other(number, of);
        self.is_spare = is_spare;
        Ok(match images {
            Some(images) => self.as_a_pick(held?, number, images),
            None => held?,
        })
    }

    /// The same, chosen between two for each of them.
    fn one_after_the_other(&mut self, number: usize, of: &[Held]) -> Result<Held, &'static str> {
        let (last, others) = of.split_last().expect("there is one");
        let mut held = last.clone();
        for (k, one) in others.iter().enumerate().rev() {
            let here = self.is_the_case(number, k)?;
            held = self.either(here, one, &held)?;
        }
        Ok(held)
    }

    /// The value with its rasters, and the parts that no kernel computes with, as one of those between
    /// which each is chosen, by a number: a loop keeps that.
    pub(super) fn choices(&mut self, held: &Held, among: Among<'_>) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        let all = |builder: &mut Self, parts: &[Held], like: Option<&[Held]>| {
            let parts = parts.iter().enumerate().map(|(k, part)| {
                let among = like.map_or(among, |like| Among::Those(&like[k]));
                builder.choices(part, among)
            });
            parts.collect::<Result<Vec<_>, _>>()
        };
        let what = match &held.what {
            What::Record(of) => {
                let like = match among {
                    Among::Those(Held {
                        what: What::Record(like),
                        ..
                    }) => Some(&like.fields[..]),
                    _ => None,
                };
                What::Record(Arc::new(Record {
                    names: Arc::clone(&of.names),
                    fields: all(self, &of.fields, like)?,
                    extent: of.extent,
                }))
            }
            What::Case(of) => {
                let mut payloads = Vec::new();
                for (case, payload) in &of.payloads {
                    let like = match among {
                        Among::Those(Held {
                            what: What::Case(like),
                            ..
                        }) => like.payload(*case).map(|payload| &payload[..]),
                        _ => None,
                    };
                    payloads.push((*case, all(self, payload, like)?));
                }
                What::Case(Arc::new(Case {
                    names: Arc::clone(&of.names),
                    case: of.case,
                    payloads,
                    extent: of.extent,
                }))
            }
            What::Same(of) if !is_told(of.read()) => return Err(NO_KERNEL),
            What::Raster(_) | What::Same(_) | What::Either(..) | What::Other => {
                let (of, left) = match among {
                    Among::Those(Held {
                        what: What::OneOf(_, of, left),
                        ..
                    }) => (Arc::clone(of), *left),
                    Among::Its(rounds) => (self.options(held)?.into(), rounds),
                    _ => (self.options(held)?.into(), 0),
                };
                let number = match among {
                    Among::NoMatter => self.push(Step::Literal(number_of(0)))?,
                    _ => self.number_among(held, &of)?,
                };
                What::OneOf(number, of, left)
            }
            _ => return Ok(held.clone()),
        };
        Ok(Held {
            what,
            step: held.step,
        })
    }

    /// Those between which such a value is chosen, each once. Two times that are equal are one here, and
    /// so is the same raster: a loop may compute or read the same one anew each time it is written.
    fn options(&mut self, held: &Held) -> Result<Vec<Held>, &'static str> {
        let (mut options, mut todo) = (Vec::<Held>::new(), vec![held]);
        while let Some(held) = todo.pop() {
            self.more_parts(1 + options.len())?;
            match &held.what {
                What::Either(_, two) => todo.extend(two.iter().rev()),
                What::OneOf(_, of, _) => todo.extend(of.iter().rev()),
                _ if options.iter().any(|one| self.is_that_one(one, held)) => {}
                what => options.push(what.clone().into()),
            }
        }
        match options.len() > MOST_OPTIONS {
            true => Err(self.too_large()),
            false => Ok(options),
        }
    }

    /// Whether two rasters, or two values that no kernel computes with, are the same one. A loop is written several
    /// times, and each time a raster that it reads has another number.
    fn is_that_one(&self, one: &Held, other: &Held) -> bool {
        match (&one.what, &other.what) {
            (What::Raster(a), What::Raster(b)) => self.are_one([*a, *b]),
            // No kernel reads any of them.
            (What::Other, What::Other) => true,
            (What::Same(a), What::Same(b)) => match (&**a.read(), &**b.read()) {
                (Data::Size(a), Data::Size(b)) => a == b,
                (a, b) => a.equal(b, 1)[0],
            },
            _ => false,
        }
    }

    /// The step of the number that such a value has among these. It is one of them, or no round comes to
    /// it.
    fn number_among(&mut self, held: &Held, of: &[Held]) -> Result<usize, &'static str> {
        self.more_parts(of.len())?;
        if let What::Either(condition, two) = &held.what {
            let [a, b] = [&two[0], &two[1]].map(|one| self.number_among(one, of));
            return self.push(Step::If(*condition, a?, b?));
        }
        let number = of.iter().position(|one| self.is_that_one(one, held));
        self.push(Step::Literal(number_of(number.unwrap_or(0))))
    }

    /// The value with the payloads of all cases that an enum in the other one can have, which is of the
    /// same type; none where it has them all. A payload of another case has no meaning, so `filling`
    /// says what stands there.
    pub(super) fn as_wide_as(
        &mut self,
        held: &Held,
        other: &Held,
        filling: &mut dyn FnMut(&mut Self, &Held) -> Result<Held, &'static str>,
    ) -> Result<Option<Held>, &'static str> {
        self.more_parts(1)?;
        let mut wider = |builder: &mut Self, a: &[Held], b: &[Held]| {
            let (mut parts, mut changed) = (Vec::new(), false);
            for (a, b) in a.iter().zip(b) {
                let part = builder.as_wide_as(a, b, filling)?;
                changed |= part.is_some();
                parts.push(part.unwrap_or_else(|| a.clone()));
            }
            Ok((parts, changed))
        };
        let (what, changed) = match (&held.what, &other.what) {
            (What::Record(a), What::Record(b)) => {
                let (fields, changed) = wider(self, &a.fields, &b.fields)?;
                let extent = Extent::around(fields.iter())?;
                let record = Record {
                    names: Arc::clone(&a.names),
                    fields,
                    extent,
                };
                (What::Record(Arc::new(record)), changed)
            }
            (What::Case(a), What::Case(b)) => {
                let (mut payloads, mut changed) = (Vec::new(), false);
                for (case, payload) in &a.payloads {
                    let other = b.payload(*case).unwrap_or(payload);
                    let (payload, more) = wider(self, payload, other)?;
                    payloads.push((*case, payload));
                    changed |= more;
                }
                for (case, payload) in &b.payloads {
                    if a.payload(*case).is_none() {
                        let parts = payload.iter().map(|part| filling(self, part));
                        payloads.push((*case, parts.collect::<Result<_, _>>()?));
                        changed = true;
                    }
                }
                (Case::of(&a.names, a.case, payloads)?, changed)
            }
            // Each round brings those that it makes of the ones before it. After the last nothing joins.
            (What::OneOf(_, _, 0), _) => return Ok(None),
            (What::OneOf(number, of, left), _) => {
                let mut all = of.to_vec();
                for option in self.options(other)? {
                    if !of.iter().any(|one| self.is_that_one(one, &option)) {
                        all.push(option);
                    }
                }
                if all.len() > MOST_OPTIONS {
                    return Err(self.too_large());
                }
                let changed = all.len() > of.len();
                (What::OneOf(*number, all.into(), left - 1), changed)
            }
            _ => return Ok(None),
        };
        Ok(changed.then_some(Held {
            what,
            step: held.step,
        }))
    }

    /// The number of the step whose value this is.
    pub(super) fn number(&self, held: &Held) -> Result<usize, &'static str> {
        match held.what {
            What::Value => Ok(held.step.expect("a value has a step")),
            // No kernel comes of this walk; it only finds out what else it needs.
            What::Unknown => Ok(0),
            _ => Err(NO_KERNEL),
        }
    }

    /// The same as what is held, where these steps are computed too.
    pub(super) fn with(
        &mut self,
        mut held: Held,
        also: impl IntoIterator<Item = usize>,
    ) -> Result<Held, &'static str> {
        // What is there anyway says nothing on the way.
        let is_there = |&step: &usize| {
            let of = self.steps.get(step);
            matches!(
                of,
                Some(
                    Step::Literal(_)
                        | Step::Outside(_)
                        | Step::Texel(_)
                        | Step::Side(_, _, None)
                        | Step::Place(..)
                        | Step::State(..)
                )
            )
        };
        let mut also: Vec<usize> = also.into_iter().filter(|step| !is_there(step)).collect();
        also.retain(|&step| held.step != Some(step));
        if also.is_empty() {
            return Ok(held);
        }
        // What no step gives has no value: any of the steps can stand in front.
        let value = held.step.unwrap_or_else(|| also.remove(0));
        held.step = match also[..] {
            [] => Some(value),
            _ => Some(self.push(Step::With(value, also))?),
        };
        Ok(held)
    }

    /// A record or a vector of these fields.
    pub(super) fn record(
        &mut self,
        names: Arc<Names>,
        fields: Vec<Held>,
    ) -> Result<Held, &'static str> {
        self.more_parts(fields.len())?;
        let steps: Vec<usize> = fields.iter().filter_map(|field| field.step).collect();
        let extent = Extent::around(fields.iter())?;
        let of = What::Record(Arc::new(Record {
            names,
            fields,
            extent,
        }));
        self.with(of.into(), steps)
    }

    /// A value of the enum with these names whose case this step says, with these payloads.
    pub(super) fn case(
        &mut self,
        names: &Arc<Names>,
        case: usize,
        payloads: Vec<(usize, Vec<Held>)>,
    ) -> Result<Held, &'static str> {
        let parts = payloads.iter().flat_map(|(_, payload)| payload);
        self.more_parts(parts.clone().count())?;
        let steps: Vec<usize> = parts.filter_map(|part| part.step).collect();
        let of = Case::of(names, case, payloads)?;
        self.with(of.into(), steps.into_iter().chain([case]))
    }

    /// The vector of these numbers, or of this one for all of them (LIB-31).
    pub(super) fn vector(&mut self, of: Vector, parts: Vec<Held>) -> Result<Held, &'static str> {
        let mut components = Vec::new();
        let mut steps = Vec::new();
        for part in parts {
            match &part.what {
                What::Unknown => return Ok(What::Unknown.into()),
                What::Record(vector) => components.extend(vector.fields.iter().cloned()),
                _ => components.push(part.clone()),
            }
            steps.extend(part.step);
        }
        if let [one] = &components[..] {
            components = vec![one.clone(); of.count];
        }
        let vector = self.record(of.names(), components)?;
        self.with(vector, steps)
    }

    /// What this path reads of a value: a field of a place or a record (RASTER-10, REC-04), a
    /// component of a vector (LIB-32), or one after another.
    pub(super) fn field(&mut self, held: Held, path: &str) -> Result<Held, &'static str> {
        let mut held = held;
        let mut path = path;
        while !path.is_empty() {
            let (name, rest) = path.split_once('.').unwrap_or((path, ""));
            let field = match &held.what {
                What::Raster(_) | What::Either(..) => return self.field_of_a_raster(&held, path),
                What::Place(directions) => {
                    let (field, direction) = Field::of(path);
                    let place = match direction {
                        Some(direction) => self.value(Step::Place(field, direction))?,
                        None => self.vector_of_a_place(field, *directions)?,
                    };
                    return self.with(place, held.step);
                }
                What::Record(of) => {
                    let number = of.names.parts.iter().position(|part| part == name);
                    of.fields[number.expect("the checker passes only fields of the record")].clone()
                }
                What::Same(of) if matches!(**of.read(), Data::Civil(..)) => {
                    let part = of.read().pick(&[0]);
                    let names = std::iter::once(name);
                    let part = self.walk.now().parts_of_a_time(part, names, &[true])?;
                    self.held_outside(&part, 0, Type::Unknown)?
                }
                What::Unknown => return Ok(held),
                _ => return Err(NO_KERNEL),
            };
            held = self.with(field, held.step)?;
            path = rest;
        }
        Ok(held)
    }

    /// The raster of the field that this path reads of each texel (RASTER-08, RASTER-81), or of one of the two
    /// rasters.
    fn field_of_a_raster(&mut self, of: &Held, path: &str) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        if path.is_empty() {
            return Ok(of.clone());
        }
        let what = match &of.what {
            &What::Raster(image) => {
                let raster = Data::Raster(vec![self.raster_now(image).clone()]);
                match raster.behind(path.split('.')).into_owned() {
                    Data::Raster(mut rasters) => {
                        // A loop that is written again asks for the same one.
                        let at = (image, path.to_string());
                        let known = self.fields.get(&at).copied();
                        let image = match known {
                            Some(image) => image,
                            None => self.image(rasters.remove(0))?,
                        };
                        self.fields.insert(at, image);
                        What::Raster(image)
                    }
                    _ => unreachable!("a field of a raster is one"),
                }
            }
            What::Either(condition, two) => {
                let [a, b] = [&two[0], &two[1]].map(|of| self.field_of_a_raster(of, path));
                What::Either(*condition, Arc::new([a?, b?]))
            }
            _ => return Err(NO_KERNEL),
        };
        Ok(Held {
            what,
            step: of.step,
        })
    }

    fn vector_of_a_place(&mut self, field: Field, count: usize) -> Result<Held, &'static str> {
        let of_int = field != Field::Uv;
        let steps = (0..count).map(|direction| self.value(Step::Place(field, direction)));
        let steps: Result<_, _> = steps.collect();
        self.record(Vector::new(of_int, count).names(), steps?)
    }

    /// The first one where the step holds, else the other (IF-01). What is computed on the way to
    /// one of them counts only where it is taken (IF-02).
    pub(super) fn either(
        &mut self,
        condition: usize,
        a: &Held,
        b: &Held,
    ) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        if let Some([x, y]) = self.both_in_words(a, b)? {
            return self.either(condition, &x, &y);
        }
        let what = match (&a.what, &b.what) {
            (What::Unknown, _) | (_, What::Unknown) => What::Unknown,
            (What::Value, What::Value) | (What::Keyword, What::Keyword) => {
                let [x, y] = [a, b].map(|of| of.step.expect("a value has a step"));
                return Ok(Held {
                    what: a.what.clone(),
                    step: Some(self.push(Step::If(condition, x, y))?),
                });
            }
            (What::Place(directions), What::Place(_)) => What::Place(*directions),
            (What::Record(x), What::Record(y)) => {
                let fields = x.fields.iter().zip(&y.fields);
                let fields = fields.map(|(x, y)| self.either(condition, x, y));
                let fields = fields.collect::<Result<_, _>>()?;
                What::Record(Arc::new(Record {
                    names: Arc::clone(&x.names),
                    fields,
                    extent: x.extent,
                }))
            }
            (What::Case(x), What::Case(y)) => self.either_case(condition, x, y)?,
            _ if a.is_a_raster() && b.is_a_raster() => {
                What::Either(condition, Arc::new([a.clone(), b.clone()]))
            }
            (What::List(x), What::List(y)) => self.either_list(condition, x, y)?,
            (What::Items(x), What::Items(y)) if x.elements.len() != y.elements.len() => {
                return self.the_one_taken(condition, a, b);
            }
            (What::Items(x), What::Items(y)) => {
                let elements = x.elements.iter().zip(&y.elements);
                let elements = elements.map(|(x, y)| self.either(condition, x, y));
                let elements = elements.collect::<Result<_, _>>()?;
                What::Items(Arc::new(Items { elements }))
            }
            // Whether they are equal in this tick is no question here: the kernel would hang on it.
            (What::Same(x), What::Same(y)) if Arc::ptr_eq(x, y) => a.what.clone(),
            _ if a.is_the_same() && b.is_the_same() => {
                What::Either(condition, Arc::new([a.clone(), b.clone()]))
            }
            // No program chooses between two functions (FN-05), and no kernel computes with what is
            // left.
            _ => What::Other,
        };
        let step = match (a.step, b.step) {
            (None, None) => condition,
            both => {
                let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
                let mut of = |step: Option<usize>| match step {
                    Some(step) => self.push(Step::With(holds, vec![step])),
                    None => Ok(holds),
                };
                let [a, b] = [of(both.0)?, of(both.1)?];
                self.push(Step::If(condition, a, b))?
            }
        };
        Ok(Held {
            what,
            step: Some(step),
        })
    }

    fn either_case(&mut self, condition: usize, a: &Case, b: &Case) -> Result<What, &'static str> {
        let case = self.push(Step::If(condition, a.case, b.case))?;
        let mut payloads = Vec::new();
        for (of, payload) in &a.payloads {
            self.more_parts(payload.len())?;
            let payload = match b.payload(*of) {
                None => payload.clone(),
                Some(other) => {
                    let parts = payload.iter().zip(other);
                    let parts = parts.map(|(a, b)| self.either(condition, a, b));
                    parts.collect::<Result<_, _>>()?
                }
            };
            payloads.push((*of, payload));
        }
        for (of, payload) in &b.payloads {
            if a.payload(*of).is_none() {
                self.more_parts(payload.len())?;
                payloads.push((*of, payload.clone()));
            }
        }
        Case::of(&a.names, case, payloads)
    }

    /// Whether two values are equal: numbers, `Bool` and keywords by themselves, two values of an
    /// enum in one case with equal payloads (IFACE-01), two of a record field by field (IFACE-14).
    pub(super) fn equal(&mut self, a: &Held, b: &Held) -> Result<Held, &'static str> {
        let equal = self.agree(a, b, Agree::Equal)?;
        self.with(Held::of_step(equal), a.step.into_iter().chain(b.step))
    }

    /// Whether the two agree in this way.
    pub(super) fn agree(&mut self, a: &Held, b: &Held, how: Agree) -> Result<usize, &'static str> {
        self.more_parts(1)?;
        if let Some([a, b]) = self.both_in_words(a, b)? {
            return self.agree(&a, &b, how);
        }
        match (&a.what, &b.what) {
            (What::Unknown, _) | (_, What::Unknown) => Ok(0),
            (What::Value, What::Value) | (What::Keyword, What::Keyword) => {
                let [a, b] = [a, b].map(|of| of.step.expect("a value has a step"));
                self.push(match how {
                    Agree::Equal => Step::Call(Op::Equal, vec![a, b]),
                    Agree::Bits => Step::Same(a, b),
                })
            }
            _ if a.is_the_same() && b.is_the_same() => {
                let of = [a.clone(), b.clone()];
                let agree = self.computed_before(&of, &mut |_, of| {
                    Ok(Data::Bool(match how {
                        Agree::Equal => of[0].equal(of[1], 1),
                        Agree::Bits => of[0]
                            .same(of[1], &[[0, 0]], Counts::Bits, &mut { usize::MAX })
                            .into(),
                    }))
                })?;
                self.number(&agree)
            }
            (What::Record(a), What::Record(b)) => self.all_agree(&a.fields, &b.fields, how),
            (What::Items(a), What::Items(b)) => match a.elements.len() == b.elements.len() {
                true => self.all_agree(&a.elements, &b.elements, how),
                false => self.push(Step::Literal(Scalar::Bool(false))),
            },
            (What::Case(a), What::Case(b)) => {
                // Only where both have one case is there anything in both payloads.
                let mut all = vec![self.push(Step::Call(Op::Equal, vec![a.case, b.case]))?];
                for (of, payload) in &a.payloads {
                    if let Some(other) = b.payload(*of)
                        && !payload.is_empty()
                    {
                        let here = self.is_the_case(a.case, *of)?;
                        let agree = self.all_agree(payload, other, how)?;
                        let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
                        all.push(self.push(Step::If(here, agree, holds))?);
                    }
                }
                self.all(all)
            }
            _ => Err(NO_KERNEL),
        }
    }

    fn all_agree(&mut self, a: &[Held], b: &[Held], how: Agree) -> Result<usize, &'static str> {
        let parts = a.iter().zip(b);
        let parts = parts.map(|(a, b)| self.agree(a, b, how));
        let parts = parts.collect::<Result<_, _>>()?;
        self.all(parts)
    }

    /// Whether the step gives the number of this case.
    pub(super) fn is_the_case(&mut self, step: usize, case: usize) -> Result<usize, &'static str> {
        let case = self.push(Step::Literal(number_of(case)))?;
        self.push(Step::Call(Op::Equal, vec![step, case]))
    }

    /// Whether all of these steps hold. Each is needed only where all before it do.
    pub(super) fn all(&mut self, steps: Vec<usize>) -> Result<usize, &'static str> {
        let mut all = None;
        for step in steps {
            all = Some(self.both(all, step)?);
        }
        match all {
            Some(all) => Ok(all),
            None => self.push(Step::Literal(Scalar::Bool(true))),
        }
    }

    /// This start value as the guard has it: the neutral value for each part that is not finite (FINITE-15).
    pub(super) fn as_the_guard_has_it(&mut self, start: &Held) -> Result<Held, &'static str> {
        match self.walk.is_guarded() {
            true => self.as_a_start(start),
            false => Ok(start.clone()),
        }
    }

    /// The same where the island has no guard, as at a port (FINITE-18). For the CPU there is no kernel over a list or a
    /// raster here: the walk computes it.
    pub(super) fn as_a_start(&mut self, start: &Held) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        let all = |builder: &mut Self, parts: &[Held]| {
            let parts = parts.iter().map(|part| builder.as_a_start(part));
            parts.collect::<Result<Vec<_>, _>>()
        };
        let what = match &start.what {
            What::Value => return Ok(self.whole_or_none(&[start])?.remove(0)),
            What::Record(of) => of.with(match of.names.of {
                Of::Vector => self.whole_or_none(&of.fields.iter().collect::<Vec<_>>())?,
                _ => all(self, &of.fields)?,
            }),
            What::Case(of) => {
                let mut payloads = Vec::new();
                for (case, payload) in &of.payloads {
                    payloads.push((*case, all(self, payload)?));
                }
                of.with(payloads)
            }
            What::Items(of) => What::Items(Arc::new(Items {
                elements: all(self, &of.elements)?,
            })),
            What::Keyword | What::Place(_) | What::Unknown => return Ok(start.clone()),
            What::Same(of) if is_finite(of.read(), &[true]) => return Ok(start.clone()),
            _ if !self.for_a_device => return Err(NO_KERNEL),
            What::Same(of) => What::Same(Fixed::new(as_a_start(of.read())?)),
            What::Raster(image) => {
                let raster = self.raster_now(*image).clone();
                if is_finite(&Data::Raster(vec![raster.clone()]), &[true]) {
                    return Ok(start.clone());
                }
                What::Raster(self.image_in_place(None, raster)?)
            }
            What::List(list) => What::List(Arc::new(self.list_as_a_start(list)?)),
            What::Either(condition, two) => {
                let two = [self.as_a_start(&two[0])?, self.as_a_start(&two[1])?];
                What::Either(*condition, Arc::new(two))
            }
            What::OneOf(..) => return Err(NO_KERNEL),
            What::Function(_) | What::Other => return Ok(start.clone()),
        };
        Ok(Held {
            what,
            step: start.step,
        })
    }

    /// The raster that a kernel reads in the place of what a cell holds, with this start value beside it, or of a start value
    /// alone. A loop that is written again asks again, and then it is the same one.
    pub(super) fn image_in_place(
        &mut self,
        held: Option<Raster>,
        start: Raster,
    ) -> Result<usize, &'static str> {
        self.more_parts(1 + self.in_place.len())?;
        let is_it = |of: &&InPlace| {
            let holds_it = match (&of.held, &held) {
                (Some(one), Some(other)) => are_one(one, other),
                (one, other) => one.is_none() && other.is_none(),
            };
            holds_it && are_one(&of.start, &start)
        };
        let known = self.in_place.iter().find(is_it);
        let read = match known {
            Some(of) => of.read.clone(),
            None => {
                let read = raster_in_place(held.clone(), start.clone());
                self.in_place.push(InPlace {
                    held,
                    start,
                    read: read.clone(),
                });
                read
            }
        };
        self.image(read)
    }

    /// These numbers, which count as a whole, and zeros where one of them is not finite.
    pub(super) fn whole_or_none(&mut self, parts: &[&Held]) -> Result<Vec<Held>, &'static str> {
        let Some(is_finite) = self.are_finite(parts)? else {
            return Ok(parts.iter().map(|&part| part.clone()).collect());
        };
        let none = self.float(0.0)?;
        let parts = parts.iter();
        let parts = parts.map(|part| self.either(is_finite, part, &none));
        parts.collect()
    }

    /// What stands for a value that is not there yet, where whoever needs that needs this mark. On the CPU each
    /// of its parts takes it: of what hangs on one of them a texel can say nothing before
    /// ([`Kernel::trace_with`](crate::kernel::Kernel::trace_with)).
    pub(super) fn with_its_mark(&mut self, held: &Held, mark: usize) -> Result<Held, &'static str> {
        if self.for_a_device {
            return self.with(held.clone(), [mark]);
        }
        self.more_parts(1)?;
        let all = |builder: &mut Self, parts: &[Held]| {
            let parts = parts.iter().map(|part| builder.with_its_mark(part, mark));
            parts.collect::<Result<Vec<_>, _>>()
        };
        let what = match &held.what {
            What::Record(of) => What::Record(Arc::new(Record {
                names: Arc::clone(&of.names),
                fields: all(self, &of.fields)?,
                extent: of.extent,
            })),
            What::Case(of) => {
                let mut payloads = Vec::new();
                for (case, payload) in &of.payloads {
                    payloads.push((*case, all(self, payload)?));
                }
                What::Case(Arc::new(Case {
                    names: Arc::clone(&of.names),
                    case: self.push(Step::With(of.case, vec![mark]))?,
                    payloads,
                    extent: of.extent,
                }))
            }
            What::Raster(image) => What::Raster(self.late_image(*image, mark)),
            What::List(list) => What::List(Arc::new(self.late(list, mark)?)),
            // It is never one of several, and of what is left no kernel reads a part.
            what => what.clone(),
        };
        let step = held.step;
        self.with(Held { what, step }, [mark])
    }
}

impl Walk<'_, '_, '_> {
    /// The value whose parts have these texels, in the order in which [`Builder::leaves`] names
    /// them, as a column with so many lanes.
    pub(super) fn data_of(
        &self,
        held: &Held,
        texels: &mut dyn Iterator<Item = Arc<Data>>,
        lanes: usize,
    ) -> Data {
        let numbers = |texels: Option<Arc<Data>>| {
            let texels = texels.expect("the kernel gives it");
            texels.numbers_of_cases()
        };
        match &held.what {
            What::Value => {
                let texels = texels.next().expect("the kernel gives it");
                Arc::try_unwrap(texels).unwrap_or_else(|texels| Data::clone(&texels))
            }
            What::Keyword => {
                let words = numbers(texels.next()).into_iter();
                let words = words.map(|node| match node.checked_sub(self.tree.nodes().len()) {
                    Some(stranger) => Arc::clone(&self.strangers.borrow()[stranger]),
                    None => self.tree.leaf(node).expect("a keyword is a leaf").into(),
                });
                Data::Keyword(words.collect())
            }
            What::Record(of) => {
                let fields = of.fields.iter();
                let fields = fields.map(|field| self.data_of(field, texels, lanes));
                match are_of_a_time(&of.names) {
                    true => of_parts(&of.names, fields.collect(), 1),
                    false => Data::record(&of.names, fields.collect(), lanes),
                }
            }
            What::Case(of) => {
                let cases = texels.next().expect("the kernel gives it");
                if let Data::Away(cases) = &*cases {
                    // Those of a texel have no payload (RASTER-90).
                    return Data::Away(Arc::new(cases.of_an_enum(&of.names)));
                }
                let cases = cases.numbers_of_cases();
                let payloads = of.payloads.iter().map(|(case, payload)| {
                    let parts = payload.iter();
                    let parts = parts.map(|part| self.data_of(part, texels, lanes));
                    (*case, parts.collect())
                });
                let mut payloads: Vec<(usize, Vec<Data>)> = payloads.collect();
                payloads.retain(|(case, _)| cases.contains(case));
                Data::of_cases(&of.names, cases, payloads)
            }
            What::Same(of) => of.read().pick(&vec![0; lanes]),
            _ => unreachable!("a kernel gives no such value"),
        }
    }
}

/// Whether these are the same raster, and not only two with the same texels.
pub(super) fn are_one(a: &Raster, b: &Raster) -> bool {
    a.size == b.size && std::ptr::eq(a.texels(), b.texels())
}

/// The number of a case, or of a keyword, as a kernel holds it.
pub(super) fn number_of(of: usize) -> Scalar {
    Scalar::Int(i32::try_from(of).expect("a program has fewer nodes than an Int counts"))
}

/// Whether the engine can tell two of these from each other, which no kernel computes with.
fn is_told(of: &Data) -> bool {
    matches!(
        of,
        Data::ShowTime(_)
            | Data::Duration(_)
            | Data::Civil(..)
            | Data::String(_)
            | Data::Id(_)
            | Data::Size(_)
    )
}
