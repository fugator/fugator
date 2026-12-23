//! What is read of a raster (`67-rasters`): the texels that a `texel` or a `sample` takes at a place
//! (RASTER-42 to RASTER-49, RASTER-61), and what an aggregate gives over all of them (RASTER-54,
//! RASTER-55); and the vectors that are such places (LIB-31).
//!
//! What they give is a value on the GPU (RASTER-33). Here it is a value as every other,
//! and only the value of the program shows where it lies.

use std::collections::HashMap;
use std::rc::Rc;

use super::Walk;
use super::collections::aggregate;
use crate::check::NON_FINITE;
use crate::collection::Operation;
use crate::column::{Column, Data, Raster};
use crate::library::Vector;
use crate::reading::{Edge, Filter, Reading, between, mixed, texel, under};
use crate::scope::{Declared, Defined, Dimensions, Parts};
use crate::{Texels, Value};

/// What the aggregates of a tick gave. It holds the texels too: as long as they are there, no others
/// lie in the same place.
#[derive(Default)]
pub(super) struct Aggregates {
    /// By where the texels lie.
    given: HashMap<*const Data, Aggregated>,
    /// How much it holds, and how much of that there was when it last let texels go.
    holds: usize,
    held: usize,
}

/// The texels of a raster, and what each aggregate gave over them.
struct Aggregated {
    texels: Rc<Data>,
    by: Vec<(Operation, Data)>,
}

/// What a raster of one texel weighs beside its texel, about.
const RASTER: usize = 32;
/// How much of texels that no one else has any more may lie there.
const LEFT: usize = 1 << 20;

impl Aggregates {
    fn of(&self, of: Operation, texels: &Rc<Data>) -> Option<&Data> {
        let given = self.given.get(&Rc::as_ptr(texels))?;
        let mut given = given.by.iter();
        given.find(|(by, _)| *by == of).map(|(_, data)| data)
    }

    fn keep(&mut self, of: Operation, texels: &Rc<Data>, data: Data) {
        let weight = |texels: &Data| texels.len() + RASTER;
        // A raster that arises for a single texel is gone with that.
        if self.holds > self.held + LEFT {
            let is_there = |of: &Aggregated| Rc::strong_count(&of.texels) > 1;
            self.given.retain(|_, of| is_there(of));
            self.holds = self.given.values().map(|of| weight(&of.texels)).sum();
            self.held = self.holds;
        }
        let given = self.given.entry(Rc::as_ptr(texels)).or_insert_with(|| {
            self.holds += weight(texels);
            Aggregated {
                texels: Rc::clone(texels),
                by: Vec::new(),
            }
        });
        given.by.push((of, data));
    }
}

/// In each direction the texel before a place, and how far that is on the way to the next one.
type Corner = ([i64; 3], [f32; 3]);

impl Walk<'_, '_, '_> {
    /// A vector of these components, or of this one number for all of them (LIB-31).
    pub(super) fn compute_vector(
        &self,
        instance: usize,
        of: Vector,
        parts: &[usize],
        active: Vec<bool>,
    ) -> Column {
        let parts = parts
            .iter()
            .map(|&part| &self.computed((instance, part)).data);
        let components = parts.flat_map(|part| match part {
            Data::Record(_) => part.fields().to_vec(),
            number => vec![number.clone()],
        });
        let mut components: Vec<Data> = components.collect();
        if let [one] = &components[..] {
            components = vec![one.clone(); of.count];
        }
        let data = Data::record(&of.names(), components, active.len());
        Column::new(data, active)
    }

    /// `(texel r place)` or `(sample r place)`, in each lane from its raster at its place.
    pub(super) fn compute_texel(
        &mut self,
        instance: usize,
        [raster, place]: [usize; 2],
        how: Reading,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let texels = match how.filter {
            Filter::None | Filter::Nearest => 1,
            Filter::Linear => 8,
        };
        self.more_steps(texels * active.len())?;
        let Data::Raster(rasters) = &self.computed((instance, raster)).data else {
            unreachable!("the checker gives a reading its raster")
        };
        let place = self.computed((instance, place)).data.fields();
        let lanes = || (0..active.len()).filter(|&lane| active[lane]);
        let first = lanes().next().expect("one lane computes");
        let data = if how.filter == Filter::Linear {
            let mut values = vec![0.0; active.len()];
            for lane in lanes() {
                let raster = &rasters[lane];
                let Data::Float(texels) = &*raster.texels else {
                    unreachable!("the checker passes a filter only over Float")
                };
                let corner = corner(raster, place, lane).ok_or(NON_FINITE)?;
                values[lane] = filtered(raster, texels, corner, how.edge);
            }
            Data::Float(values)
        } else {
            let mut at = vec![None; active.len()];
            for lane in lanes() {
                let raster = &rasters[lane];
                let index = match how.filter {
                    Filter::Nearest => nearest(raster, place, lane).ok_or(NON_FINITE)?,
                    _ => index(raster, place, lane),
                };
                at[lane] = texel(index, raster.size.sides(), how.edge);
            }
            match &*rasters[first].texels {
                Data::Int(_) => Data::Int(gathered(rasters, &at, |of| match of {
                    Data::Int(texels) => texels,
                    _ => &[],
                })),
                Data::Float(_) => Data::Float(gathered(rasters, &at, |of| match of {
                    Data::Float(texels) => texels,
                    _ => &[],
                })),
                Data::Bool(_) => Data::Bool(gathered(rasters, &at, |of| match of {
                    Data::Bool(texels) => texels,
                    _ => &[],
                })),
                _ => unreachable!("a texel is a number or a Bool"),
            }
        };
        Ok(Column::new(data, active))
    }

    /// An aggregate over the texels of the raster of each lane, row by row, as over a list
    /// (RASTER-55). Lanes that share a raster share what it gives.
    pub(super) fn aggregate_of_rasters(
        &mut self,
        id: usize,
        of: Operation,
        rasters: &[Raster],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let float = self.typed.floats[id];
        let mut values: Vec<Option<Data>> = vec![None; active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let texels = &rasters[lane].texels;
            if self.aggregates.borrow().of(of, texels).is_none() {
                self.more_steps(texels.len())?;
            }
            values[lane] = Some(self.aggregate_of_texels(of, texels, float));
        }
        let some = values.iter().flatten().next().expect("one lane computes");
        let pieces = values
            .iter()
            .map(|value| (value.as_ref().unwrap_or(some), 0, 1));
        let data = Data::joined(&pieces.collect::<Vec<_>>());
        Ok(Column::new(data, active))
    }

    /// An aggregate over these texels, in one lane; computed once in a tick, as long as they are
    /// there.
    pub(super) fn aggregate_of_texels(
        &self,
        of: Operation,
        texels: &Rc<Data>,
        float: bool,
    ) -> Data {
        if let Some(given) = self.aggregates.borrow().of(of, texels) {
            return given.clone();
        }
        let given = aggregate(of, (&[(0, texels.len())], texels), &[true], float);
        self.aggregates.borrow_mut().keep(of, texels, given.clone());
        given
    }
}

/// The texel that each lane reads of its raster, the neutral value where it reads none.
fn gathered<T: Copy + Default>(
    rasters: &[Raster],
    at: &[Option<usize>],
    texels: impl Fn(&Data) -> &[T],
) -> Vec<T> {
    let lanes = rasters.iter().zip(at);
    lanes
        .map(|(raster, at)| at.map_or(T::default(), |at| texels(&raster.texels)[at]))
        .collect()
}

/// These texels of a raster, the neutral value where there is none.
pub(super) fn read_of<T: Copy + Default>(texels: &[T], at: &[Option<usize>]) -> Vec<T> {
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

/// The index of the texel that lies under a place (RASTER-61); none where a step is no finite number.
fn nearest(raster: &Raster, place: &[Data], lane: usize) -> Option<[i64; 3]> {
    let mut index = [0; 3];
    for ((index, of), &side) in index.iter_mut().zip(place).zip(raster.size.sides()) {
        *index = under(component(of, lane), side)?;
    }
    Some(index)
}

/// The texel before a place in each direction (RASTER-49); none where a step is no finite number.
fn corner(raster: &Raster, place: &[Data], lane: usize) -> Option<Corner> {
    let mut corner = Corner::default();
    for (k, (of, &side)) in place.iter().zip(raster.size.sides()).enumerate() {
        (corner.0[k], corner.1[k]) = between(component(of, lane), side)?;
    }
    Some(corner)
}

/// The nearest texels mixed, first in `x`, then in `y`, then in `z` (RASTER-49).
fn filtered(raster: &Raster, texels: &[f32], (index, way): Corner, edge: Edge) -> f32 {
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
            texels: match value {
                Value::Int(of) => Texels::Int(vec![of]),
                Value::Float(of) => Texels::Float(vec![of]),
                Value::Bool(of) => Texels::Bool(vec![of]),
                other => Texels::Others(vec![other]),
            },
        },
        (Value::List(values), Declared::List(of)) => {
            let values = values.into_iter();
            Value::List(values.map(|value| on_the_gpu(value, of, types)).collect())
        }
        (Value::Record { name, fields }, &Declared::Named(number)) => {
            let Parts::Record(of) = &types[number].parts else {
                unreachable!("the checker gives a record its type")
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
