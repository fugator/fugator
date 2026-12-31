//! What is read of a raster (`67-rasters`): the texels that a `texel` or a `sample` takes at a place
//! (RASTER-42 to RASTER-49, RASTER-61), and what an aggregate gives over all of them (RASTER-54,
//! RASTER-55); and the vectors that are such places (LIB-31).
//!
//! What they give is a value on the GPU (RASTER-33). Here it is a value as every other,
//! and only the value of the program shows where it lies.

use std::collections::HashMap;
use std::sync::Arc;

use super::Walk;
use super::cells::Key;
use super::collections::{mean_of, over_lists};
use super::late::Late;
use super::lifted::Texel;
use crate::collection::Operation;
use crate::column::{Column, Data, Mask, Raster};
use crate::half::in_format;
use crate::library::{Generic, Vector};
use crate::reading::{Edge, Filter, Reading, between, mixed, texel, under};
use crate::row::{InRows, Row};
use crate::scope::{Declared, Defined, Dimensions, Parts};
use crate::{Texels, Value};

/// What the aggregates of a tick gave. It holds the texels too: as long as they are there, no others
/// lie in the same place.
#[derive(Default)]
pub(super) struct Aggregates {
    /// By where what holds the texels lies.
    given: HashMap<*const Data, Aggregated>,
    /// How much it holds, and how much of that there was when it last let texels go.
    holds: usize,
    held: usize,
}

/// What holds the texels of a raster, and what each aggregate gave over them: of a raster of records also
/// over those of a field, which lie there too.
struct Aggregated {
    holder: Arc<Data>,
    by: Vec<(Operation, *const Data, Given)>,
}

/// What an aggregate gave in one lane.
#[derive(Clone)]
enum Given {
    Now(Data),
    Late(Arc<Late>),
}

/// What a raster of one texel weighs beside its texel, about.
const RASTER: usize = 32;
/// How much of texels that no one else has any more may lie there.
const LEFT: usize = 1 << 20;

impl Aggregates {
    fn of(&self, of: Operation, raster: &Raster) -> Option<&Given> {
        let given = self.given.get(&Arc::as_ptr(raster.holder()))?;
        let texels: *const Data = raster.texels();
        let mut given = given.by.iter();
        given
            .find(|(by, over, _)| (*by, *over) == (of, texels))
            .map(|(_, _, data)| data)
    }

    fn keep(&mut self, of: Operation, raster: &Raster, data: Given) {
        let weight = |texels: &Data| texels.len().saturating_mul(texels.size()) + RASTER;
        // A raster that arises for a single texel is gone with that.
        if self.holds > self.held + LEFT {
            let is_there = |of: &Aggregated| Arc::strong_count(&of.holder) > 1;
            self.given.retain(|_, of| is_there(of));
            self.holds = self.given.values().map(|of| weight(&of.holder)).sum();
            self.held = self.holds;
        }
        let holder = raster.holder();
        let given = self.given.entry(Arc::as_ptr(holder)).or_insert_with(|| {
            self.holds += weight(holder);
            Aggregated {
                holder: Arc::clone(holder),
                by: Vec::new(),
            }
        });
        given.by.push((of, raster.texels(), data));
    }
}

/// In each direction the texel before a place, and how far that is on the way to the next one.
pub(super) type Corner = ([i64; 3], [f32; 3]);

impl Walk<'_, '_, '_> {
    /// A vector of these components, or of this one number for all of them (LIB-31); over rasters a raster of
    /// such.
    pub(super) fn compute_vector(
        &mut self,
        at: Key,
        of: Vector,
        parts: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let instance = at.0;
        let nodes = parts.iter().map(|&part| (instance, part));
        let gives = move |parts: &[&Column]| vector(of, parts, [true].into()).data;
        if let Some(late) = self.of_late_ones(nodes, gives) {
            return Ok(late);
        }
        if let Some(rasters) = self.over_rasters(&Texel::Vector(of), (at, parts), &active)? {
            return Ok(rasters);
        }
        let parts = parts.iter().map(|&part| self.computed((instance, part)));
        Ok(vector(of, &parts.collect::<Vec<_>>(), active))
    }

    /// `(texel r place)` or `(sample r place)`, in each lane from its raster at its place.
    pub(super) fn compute_texel(
        &mut self,
        instance: usize,
        [raster, place]: [usize; 2],
        how: Reading,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let texels = match how.filter {
            Filter::None | Filter::Nearest => 1,
            Filter::Linear => 8,
        };
        let rasters = |walk: &Self| match &walk.computed((instance, raster)).data {
            Data::Raster(rasters) => rasters.clone(),
            _ => unreachable!("the checker gives a reading its raster"),
        };
        let rasters = rasters(self);
        let first = active.iter().position(|&a| a).expect("one lane computes");
        let parts = rasters[first].texels().size();
        self.more_steps(texels * active.len() * parts)?;
        let place = self.computed((instance, place)).data.fields();
        // A lane that does not compute has a raster of another type.
        let lanes = active.iter().enumerate();
        let of_lanes = lanes.map(|(lane, &a)| &rasters[if a { lane } else { first }]);
        let of_lanes: Vec<&Raster> = of_lanes.collect();
        if let Some(raster) = the_same(&of_lanes) {
            // Numbers can lie there until someone needs them.
            let is_late = active.len() == 1 && raster.texels().is_of_numbers();
            match self.some_texels(raster, place, how, is_late)? {
                Some(there) if is_late => {
                    let gives = |there: &Data| in_format(there.as_the_cpu_has_it(), &[true]);
                    let late = self.late.late(there, gives);
                    return Ok(self.comes_late(late));
                }
                Some(data) => return Ok(Column::new(in_format(data, &active), active)),
                None if is_late && raster.texels().is_away() => {
                    let (raster, place) = (raster.clone(), place.to_vec());
                    let late = self.late.late(raster.texels().clone(), move |_| {
                        texels_at(&[&raster], &place, how, &[true])
                    });
                    return Ok(self.comes_late(late));
                }
                None => {}
            }
        }
        for raster in &of_lanes {
            raster.texels().bring()?;
        }
        let data = texels_at(&of_lanes, place, how, &active);
        Ok(Column::new(data, active))
    }

    /// An aggregate over the texels of the raster of each lane, row by row, as over a list
    /// (RASTER-55). Lanes that share a raster share what it gives.
    pub(super) fn aggregate_of_rasters(
        &mut self,
        id: usize,
        of: Operation,
        rasters: &[Raster],
        active: Mask,
    ) -> Result<Column, &'static str> {
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let texels = rasters[lane].texels();
            let is_new = self.aggregates.borrow().of(of, &rasters[lane]).is_none();
            if is_new && !self.is_gathered(texels) {
                self.more_steps(texels.len())?;
            }
        }
        if let [raster] = rasters
            && let Given::Late(late) = self.aggregated(id, of, raster)?
        {
            return Ok(self.comes_late(late));
        }
        let mut values: Vec<Option<Data>> = vec![None; active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            values[lane] = Some(self.aggregate_of_texels(id, of, &rasters[lane])?);
        }
        let some = values.iter().flatten().next().expect("one lane computes");
        let pieces = values
            .iter()
            .map(|value| (value.as_ref().unwrap_or(some), 0, 1));
        let data = Data::joined(&pieces.collect::<Vec<_>>());
        Ok(Column::new(data, active))
    }

    /// An aggregate over the texels of a raster, in one lane; computed once in a tick, as long as they are
    /// there.
    pub(super) fn aggregate_of_texels(
        &self,
        id: usize,
        of: Operation,
        raster: &Raster,
    ) -> Result<Data, &'static str> {
        match self.aggregated(id, of, raster)? {
            Given::Now(data) => Ok(data),
            Given::Late(late) => late.data().cloned(),
        }
    }

    /// The same, which a device may have.
    fn aggregated(&self, id: usize, of: Operation, raster: &Raster) -> Result<Given, &'static str> {
        if let Some(given) = self.aggregates.borrow().of(of, raster) {
            return Ok(given.clone());
        }
        let texels = raster.texels();
        let late = |there: &Data, of: Operation, many: Option<usize>| {
            let kinds = self.kinds_of(id, of, there)?;
            Ok(Given::Late(self.late.late(there.clone(), move |there| {
                let all = &[(0, there.len())];
                let given = over_lists(of, (all, there), &[true], kinds);
                let given = match many {
                    Some(many) => mean_of(given, |_| many),
                    None => given,
                };
                in_format(given, &[true])
            })))
        };
        let given = match (self.gathered(of, raster)?, of) {
            (Some(few), Operation::Mean) => late(&few, Operation::Sum, Some(texels.len()))?,
            (Some(few), _) => late(&few, of, None)?,
            // How many there are does not hang on what they are.
            (None, _) if of != Operation::Count && texels.is_away() && texels.is_of_numbers() => {
                late(texels, of, None)?
            }
            (None, _) => {
                if of != Operation::Count {
                    texels.bring()?;
                }
                let given = self.aggregate(id, of, (&[(0, texels.len())], texels), &[true])?;
                Given::Now(in_format(given, &[true]))
            }
        };
        self.aggregates.borrow_mut().keep(of, raster, given.clone());
        Ok(given)
    }
}

/// What a `texel` or a `sample` reads in each of these lanes, of a raster whose texels the CPU has.
fn texels_at(of_lanes: &[&Raster], place: &[Data], how: Reading, active: &[bool]) -> Data {
    let texels: Vec<&Data> = of_lanes.iter().map(|raster| raster.texels()).collect();
    let mut at = vec![None; active.len()];
    let mut corners = vec![Corner::default(); active.len()];
    for lane in (0..active.len()).filter(|&lane| active[lane]) {
        let raster = of_lanes[lane];
        let index = match how.filter {
            Filter::None => index(raster, place, lane),
            Filter::Nearest => nearest(raster, place, lane),
            Filter::Linear => {
                corners[lane] = corner(raster, place, lane);
                corners[lane].0
            }
        };
        at[lane] = texel(index, raster.size.sides(), how.edge);
    }
    if how.filter != Filter::Linear {
        return in_format(Data::texels_at(&texels, &at), active);
    }
    let mixed = |lane: usize, texels: &[f32]| {
        if !active[lane] {
            return 0.0;
        }
        filtered(of_lanes[lane], texels, corners[lane], how.edge)
    };
    in_format(each_float(&texels, &at, &mixed), active)
}

/// The raster of all lanes, where they have one.
fn the_same<'r>(of_lanes: &[&'r Raster]) -> Option<&'r Raster> {
    let (first, others) = of_lanes.split_first()?;
    let is_it = |of: &&Raster| of.is_one_with(first);
    others.iter().all(is_it).then_some(first)
}

/// The vector of these components, or of this one number for all of them, in each lane.
pub(super) fn vector(of: Vector, parts: &[&Column], active: Mask) -> Column {
    let components = parts.iter().flat_map(|part| match &part.data {
        Data::Record(_) => part.data.fields().to_vec(),
        number => vec![number.clone()],
    });
    let mut components: Vec<Data> = components.collect();
    if let [one] = &components[..] {
        components = vec![one.clone(); of.count];
    }
    let data = Data::record(&of.names(), components, active.len());
    Column::new(data, active)
}

/// What a filter gives in each lane: each `Float` in the texels mixed for itself, and anything else that of
/// this one texel (RASTER-49).
pub(super) fn each_float(
    rasters: &[&Data],
    at: &[Option<usize>],
    mixed: &dyn Fn(usize, &[f32]) -> f32,
) -> Data {
    match rasters[0].here() {
        Data::Float(_) => {
            let lanes = rasters
                .iter()
                .enumerate()
                .map(|(lane, of)| match of.here() {
                    Data::Float(texels) => mixed(lane, texels),
                    _ => unreachable!("the checker gives the rasters one type"),
                });
            Data::Float(lanes.collect())
        }
        Data::Record(first) => {
            let fields = (0..rasters[0].fields().len()).map(|k| {
                let fields: Vec<&Data> = rasters.iter().map(|of| &of.fields()[k]).collect();
                each_float(&fields, at, mixed)
            });
            Data::record(first.names(), fields.collect(), at.len())
        }
        _ => Data::texels_at(rasters, at),
    }
}

/// These texels of a raster, the neutral value where there is none.
pub(super) fn read_of<T: InRows + Default>(texels: &[T], at: &[Option<usize>]) -> Row<T> {
    let at = at.iter();
    at.map(|at| at.map_or(T::default(), |at| texels[at]))
        .collect()
}

/// The index that a place of `Int` names in each direction.
fn index(raster: &Raster, place: &[Data], lane: usize) -> [i64; 3] {
    let mut index = [0; 3];
    for ((index, of), _) in index.iter_mut().zip(place).zip(raster.size.sides()) {
        let Data::Int(of) = of else {
            unreachable!("the checker gives a texel a place of Int")
        };
        *index = i64::from(of[lane]);
    }
    index
}

/// The component of a place between 0 and 1 in a direction.
fn component(of: &Data, lane: usize) -> f32 {
    match of {
        Data::Float(of) => of[lane],
        _ => unreachable!("the checker gives a sample a place of Float"),
    }
}

/// The index of the texel that lies under a place (RASTER-61).
fn nearest(raster: &Raster, place: &[Data], lane: usize) -> [i64; 3] {
    let mut index = [0; 3];
    for ((index, of), &side) in index.iter_mut().zip(place).zip(raster.size.sides()) {
        *index = under(component(of, lane), side);
    }
    index
}

/// The texel before a place in each direction (RASTER-49).
fn corner(raster: &Raster, place: &[Data], lane: usize) -> Corner {
    let mut corner = Corner::default();
    for (k, (of, &side)) in place.iter().zip(raster.size.sides()).enumerate() {
        (corner.0[k], corner.1[k]) = between(component(of, lane), side);
    }
    corner
}

/// The nearest texels mixed, first in `x`, then in `y`, then in `z` (RASTER-49).
pub(super) fn filtered(raster: &Raster, texels: &[f32], (index, way): Corner, edge: Edge) -> f32 {
    let directions = raster.size.sides().len();
    // The bits of a number say in which directions it is the next texel.
    let mut values = [0.0; 8];
    for (corner, value) in values.iter_mut().enumerate().take(1 << directions) {
        let mut at = index;
        for (k, at) in at.iter_mut().enumerate() {
            *at += (corner >> k & 1) as i64;
        }
        *value = texel(at, raster.size.sides(), edge).map_or(0.0, |texel| texels[texel]);
    }
    for (k, &way) in way.iter().enumerate().take(directions) {
        for corner in 0..1 << (directions - 1 - k) {
            values[corner] = mixed(values[2 * corner], values[2 * corner + 1], way);
        }
    }
    values[0]
}

/// A value of this type, where each `(GpuValue T)` in it is a raster of no dimension with one texel
/// (RASTER-33).
pub(super) fn on_the_gpu(value: Value, of: &Declared, types: &[Defined]) -> Value {
    let all = |values: Vec<Value>, of: &[Declared]| {
        let values = values.into_iter().zip(of);
        values
            .map(|(value, of)| on_the_gpu(value, of, types))
            .collect()
    };
    match (value, of) {
        (value, Declared::Raster(Dimensions::Zero, _)) => Value::Raster {
            size: Vec::new(),
            texels: Texels::one(value),
        },
        (Value::List(values), Declared::List(of)) => {
            let values = values.into_iter();
            Value::List(values.map(|value| on_the_gpu(value, of, types)).collect())
        }
        (Value::Score { clips, free, reach }, Declared::Score(what)) => {
            let one = Declared::clip(Declared::clone(what));
            let clips = clips.into_iter().map(|clip| on_the_gpu(clip, &one, types));
            Value::Score {
                clips: clips.collect(),
                free,
                reach,
            }
        }
        (
            Value::Case { name, payload },
            of @ (Declared::Option(_) | Declared::Result(_) | Declared::Edit(_)),
        ) => {
            let case = Generic::of(&name).and_then(Generic::case);
            let held = case.and_then(|(_, case)| of.held_in(case));
            Value::Case {
                payload: all(
                    payload,
                    held.expect("the checker gives it one of its cases"),
                ),
                name,
            }
        }
        (Value::Pair(parts), Declared::Pair(of)) => {
            let [first, second] = *parts;
            let parts = [(first, &of[0]), (second, &of[1])];
            Value::Pair(Box::new(
                parts.map(|(part, of)| on_the_gpu(part, of, types)),
            ))
        }
        (Value::Map(entries), Declared::Map(of)) => {
            let entries = entries.into_iter();
            // A key is a value of the CPU (DATA-08).
            Value::Map(
                entries
                    .map(|(k, v)| (k, on_the_gpu(v, &of[1], types)))
                    .collect(),
            )
        }
        (Value::Record { name, fields }, Declared::Named(_) | Declared::Clip(_)) => {
            let of = match of {
                Declared::Named(number) => match &types[*number].parts {
                    Parts::Record(of) => of,
                    Parts::Enum(_) => unreachable!("the checker gives a record its type"),
                },
                _ => of.args(),
            };
            let (names, values): (Vec<String>, Vec<Value>) = fields.into_iter().unzip();
            Value::Record {
                name,
                fields: names.into_iter().zip(all(values, of)).collect(),
            }
        }
        (Value::Case { name, payload }, &Declared::Named(number)) => {
            let Parts::Enum(cases) = &types[number].parts else {
                unreachable!("the checker gives a case its type")
            };
            let of = types[number].names.parts.iter().position(|of| *of == name);
            let of = of.expect("the enum has the case");
            Value::Case {
                name,
                payload: all(payload, &cases[of]),
            }
        }
        (other, _) => other,
    }
}
