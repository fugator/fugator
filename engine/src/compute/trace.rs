//! A kernel computed on the CPU, step by step: what a device is compared with.

use std::ops::Range;

use super::operators::apply;
use super::raster::{field_of_a_place, place};
use super::reading::read_of;
use crate::Texels;
use crate::column::{Column, Data, Extent, TexelPlace};
use crate::identity::Hash;
use crate::kernel::{Kernel, Outside, Read, Scalar, Slice, Step};
use crate::reading;

/// What the CPU gives in some texels, step by step.
#[derive(Clone, Debug)]
pub struct Traced {
    /// For each step its value in each of these texels.
    pub values: Vec<Texels>,
    /// For each step whether each of these texels needs its value.
    pub needed: Vec<Vec<bool>>,
}

impl Kernel {
    /// Computes these texels of a raster of this size on the CPU, by their numbers along the rows and
    /// then the layers (RASTER-10): what a device has to give, and all that it computes on the way
    /// there.
    pub fn trace(&self, sides: &[u32], outside: Outside<'_>, texels: Range<usize>) -> Traced {
        let size = Extent::of(sides);
        let lanes = texels.len();
        let places = texels.clone().map(|texel| place(size, texel));
        let places: Vec<TexelPlace> = places.collect();
        let all = |value: Scalar| match value {
            Scalar::Int(x) => Data::Int(vec![x; lanes]),
            Scalar::Float(x) => Data::Float(vec![x; lanes]),
            Scalar::Bool(x) => Data::Bool(vec![x; lanes]),
        };
        let on = vec![true; lanes];
        let mut columns: Vec<Column> = Vec::new();
        for step in self.steps() {
            let column = match step {
                Step::Literal(value) => Column::new(all(*value), on.clone()),
                Step::Outside(k) => Column::new(all(outside.values[*k]), on.clone()),
                Step::Texel(k) => {
                    let texels = texels.clone();
                    let data = match outside.rasters[*k].texels {
                        Slice::Int(of) => Data::Int(of[texels].to_vec()),
                        Slice::Float(of) => Data::Float(of[texels].to_vec()),
                        Slice::Bool(of) => Data::Bool(of[texels].to_vec()),
                    };
                    Column::new(data, on.clone())
                }
                Step::Side(k, direction) => {
                    let side = outside.rasters[*k].sides[*direction] as f32;
                    Column::new(all(Scalar::Float(side)), on.clone())
                }
                Step::Read(read) => {
                    let raster = outside.rasters[read.raster];
                    let texel = (0..lanes).map(|lane| texel(read, raster.sides, &columns, lane));
                    let texel: Vec<Option<usize>> = texel.collect();
                    let data = match raster.texels {
                        Slice::Int(of) => Data::Int(read_of(of, &texel)),
                        Slice::Float(of) => Data::Float(read_of(of, &texel)),
                        Slice::Bool(of) => Data::Bool(read_of(of, &texel)),
                    };
                    Column::new(data, on.clone())
                }
                Step::Place(field, k) => {
                    Column::new(field_of_a_place(&places, *field, *k), on.clone())
                }
                Step::Call(op, args) => {
                    let args: Vec<&Column> = args.iter().map(|&k| &columns[k]).collect();
                    apply(*op, &args, on.clone())
                }
                Step::Hash(before, value) => {
                    let before = hashes(&columns[*before]);
                    let mixed = before.enumerate().map(|(lane, mut hash)| {
                        hash.value(&columns[*value].value(lane));
                        hash.int()
                    });
                    Column::new(Data::Int(mixed.collect()), on.clone())
                }
                Step::HashFloat(of) => {
                    let floats = hashes(&columns[*of]).map(Hash::float).collect();
                    Column::new(Data::Float(floats), on.clone())
                }
                Step::If(condition, then, otherwise) => {
                    let [then, otherwise] = [then, otherwise].map(|&k| Some(&columns[k]));
                    Column::select(holds(&columns[*condition]), then, otherwise, &on)
                }
                Step::With(value, _) => columns[*value].clone(),
            };
            columns.push(column);
        }
        let mut needed = vec![vec![false; lanes]; columns.len()];
        for (step, needs) in self.needs().iter().enumerate().rev() {
            if step + 1 == columns.len() {
                needed[step] = on.clone();
            }
            for need in needs {
                for lane in 0..lanes {
                    let under = |(k, holding): (usize, bool)| holds(&columns[k])[lane] == holding;
                    needed[step][lane] |= needed[need.by][lane] && need.under.is_none_or(under);
                }
            }
        }
        let values = columns.into_iter().map(|column| match column.data {
            Data::Int(values) => Texels::Int(values),
            Data::Float(values) => Texels::Float(values),
            Data::Bool(values) => Texels::Bool(values),
            _ => unreachable!("a step gives a number or a Bool"),
        });
        Traced {
            values: values.collect(),
            needed,
        }
    }
}

/// The values of a condition.
fn holds(condition: &Column) -> &[bool] {
    let Data::Bool(holds) = &condition.data else {
        unreachable!("the checker gives a condition the type Bool")
    };
    holds
}

/// The number of the texel that is read in this lane, none for the neutral value.
fn texel(read: &Read, sides: &[u32], columns: &[Column], lane: usize) -> Option<usize> {
    let index = |&((step, next), &side): &((usize, bool), &u32)| {
        let index = match &columns[step].data {
            Data::Int(of) => i64::from(of[lane]),
            Data::Float(of) => reading::index(of[lane], side),
            _ => unreachable!("an index is a number"),
        };
        index + i64::from(next)
    };
    let at = read.at.iter().copied().zip(sides);
    reading::texel(at.map(|at| index(&at)), sides, read.edge)
}

/// What `hash` has given so far in each lane.
fn hashes(given: &Column) -> impl Iterator<Item = Hash> {
    let Data::Int(given) = &given.data else {
        unreachable!("a hash is an Int")
    };
    given.iter().map(|&given| Hash::after(given))
}
