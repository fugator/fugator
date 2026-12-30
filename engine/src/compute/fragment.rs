//! `:fragment` of a drawing that a device draws (ADR-0184): a kernel, of which each texel that a shape covers is a lane. What
//! it learns of the shape there the device computes: what lies between the corners of a triangle (DRAW-35), or the point of
//! a stroke (DRAW-65).

use std::rc::Rc;
use std::sync::Arc;

use super::blocks::{self, How};
use super::held::{Held, What};
use super::kernel::{Builder, Callee, NO_KERNEL, OfATexel};
use super::outside::{Shape, Type, numbers_of};
use super::vertex::{between, mixes, names_of_a_stroke_point};
use super::{Task, Walk};

use crate::column::{Data, Extent, Function, Names, Of, Raster};
use crate::drawing::{self, Takes};
use crate::kernel::{self, Outside, Step};
use crate::library::Vector;

/// Its kernel, and how a hit gets a texel of each raster that the kernel reads at the place of its lane.
pub(super) struct Fragment {
    of: OfATexel,
    takes: Vec<Option<Takes>>,
}

/// What becomes of a slot.
pub(super) enum Made {
    /// These expressions outside it must be computed before.
    Needs(Vec<Task>),
    Fragment(Box<Fragment>),
}

/// What the slot learns of the shape.
#[derive(Clone, Copy)]
pub(super) enum Learns<'d> {
    /// The vertex between these three in a row for each triangle.
    AVertex(&'d Data),
    /// A point of the stroke.
    APoint,
}

/// Where the hits of a band lie in the shapes.
pub(super) struct Hits {
    /// The first corner of the triangle of each, with the shares of the three.
    pub(super) corners: Vec<(usize, [f32; 3])>,
    /// The parts of the point of its stroke, all of the first one, then all of the next.
    pub(super) points: Vec<Data>,
    /// The instance or the element of each.
    pub(super) elements: Vec<usize>,
}

impl<'t> Walk<'t, '_, '_> {
    /// The kernel of this slot, which gives a value for each of these fields of the target: from what it learns of the
    /// shape, and from the instance or the element, one of these.
    pub(super) fn fragment(
        &self,
        slot: Function,
        (learns, elements): (Learns<'_>, &Data),
        fields: &[Option<String>],
    ) -> Result<Made, &'static str> {
        let slot = self.outside(slot)?;
        self.built(|mut builder| {
            let mut takes = Vec::new();
            let shape = match learns {
                Learns::AVertex(vertices) => builder.of_vertices(vertices, &mut takes)?,
                Learns::APoint => {
                    let point = any_point();
                    let shape = builder.shape_of(&point, Type::Unknown)?;
                    takes.extend((0..builder.rasters.len()).map(Takes::Point));
                    shape
                }
            };
            let of_the_shape = builder.at_the_place(&shape)?;
            let element = builder.of_each_element(elements)?;
            takes.resize(builder.rasters.len(), Takes::Element);
            let given = vec![of_the_shape, element];
            builder.of_a_fragment(slot.clone(), given, (fields, takes))
        })
    }
}

/// The names of the point are all that counts of it: a device computes its numbers.
fn any_point() -> Data {
    let number = Data::Float(vec![0.0].into());
    let vector = |of: Vector| Data::record(&of.names(), vec![number.clone(); of.count], 1);
    let fields = vec![vector(Vector::COLOR), number.clone(), vector(Vector::VEC3)];
    Data::record(&Arc::new(names_of_a_stroke_point()), fields, 1)
}

impl Builder<'_, '_, '_, '_> {
    /// The shape of the vertex between others: a field that does not mix is that of the first ([`between`]).
    fn of_vertices(
        &mut self,
        vertices: &Data,
        takes: &mut Vec<Takes>,
    ) -> Result<Shape, &'static str> {
        let mut field = |field: &Data| {
            let shape = self.shape_of(field, Type::Unknown)?;
            let mixes = match mixes(field) {
                true => Takes::Between,
                false => Takes::First,
            };
            takes.resize(self.rasters.len(), mixes);
            Ok(shape)
        };
        match vertices {
            Data::Record(record) if vertices.vector().is_none() => {
                let fields = vertices.fields().iter().map(field);
                let fields = fields.collect::<Result<_, &'static str>>()?;
                Ok(Shape::Record(Arc::clone(record.names()), fields))
            }
            vector => field(vector),
        }
    }

    fn of_a_fragment(
        mut self,
        slot: Callee,
        given: Vec<Held>,
        (fields, takes): (&[Option<String>], Vec<Takes>),
    ) -> Result<Made, &'static str> {
        let body = self.body(slot, given)?;
        let result = self.result_of(body);
        let walked = self.walk_through(result);
        // What it met without them says nothing.
        if !self.needs.is_empty() {
            return Ok(Made::Needs(self.needs));
        }
        walked?;
        let value = self.given(result);
        let value = self.for_fields(&value, fields)?;
        let of = self.that_gives(value)?;
        // A device cannot say why there is no value where a texel needs one.
        if !of.ready.kernel.asks().is_empty() || of.ready.readers.iter().any(|of| of.always) {
            return Err(NO_KERNEL);
        }
        let mut is_read = vec![false; takes.len()];
        for step in of.ready.kernel.steps() {
            if let &Step::Texel(raster) = step {
                is_read[raster] = true;
            }
        }
        let takes = takes.into_iter().zip(is_read);
        let takes = takes.map(|(takes, is_read)| is_read.then_some(takes));
        Ok(Made::Fragment(Box::new(Fragment {
            takes: takes.collect(),
            of,
        })))
    }

    /// What of this value mixes into each of these fields of a target (DRAW-91).
    fn for_fields(
        &mut self,
        value: &Held,
        fields: &[Option<String>],
    ) -> Result<Held, &'static str> {
        let mut parts = Vec::new();
        for name in fields {
            let of_a_record = match (&value.what, name) {
                (What::Record(of), Some(name)) => of.names.parts.iter().any(|part| part == name),
                _ => false,
            };
            let part = match name {
                Some(name) if of_a_record => self.field(value.clone(), name)?,
                _ => value.clone(),
            };
            if !is_made_of_numbers(&part) {
                return Err(NO_KERNEL);
            }
            parts.push(part);
        }
        if let [None] = fields {
            return Ok(parts.remove(0));
        }
        let names = fields.iter().map(|name| name.clone().unwrap_or_default());
        let names = Names {
            name: String::new(),
            parts: names.collect(),
            of: Of::Named,
        };
        self.record(Arc::new(names), parts)
    }
}

/// Whether the kernel gives a value of a target as it is: a number, a `Bool` or the number of a case, or a vector of them.
pub(super) fn is_made_of_numbers(held: &Held) -> bool {
    match &held.what {
        What::Value => true,
        What::Record(of) => of.fields.iter().all(is_made_of_numbers),
        What::Case(of) => of.payloads.iter().all(|(_, payload)| payload.is_empty()),
        _ => false,
    }
}

/// The value whose parts have these texels, in so many lanes.
fn data_of(held: &Held, texels: &mut dyn Iterator<Item = Data>, lanes: usize) -> Data {
    let mut next = || texels.next().expect("the kernel gives it");
    match &held.what {
        What::Value => next(),
        What::Case(of) => Data::without_payload(&of.names, next().numbers_of_cases()),
        What::Record(of) => {
            let fields = of.fields.iter().map(|field| data_of(field, texels, lanes));
            Data::record(&of.names, fields.collect(), lanes)
        }
        _ => unreachable!("a value of a target is made of numbers"),
    }
}

impl Fragment {
    /// How many steps a texel makes at most.
    pub(super) fn made(&self) -> u64 {
        self.of.ready.made
    }

    /// Whether it reads this of the point of a stroke.
    fn reads(&self, is_that: impl Fn(usize) -> bool) -> bool {
        let mut takes = self.takes.iter().flatten();
        takes.any(|takes| matches!(takes, Takes::Point(part) if is_that(*part)))
    }

    pub(super) fn reads_the_color(&self) -> bool {
        self.reads(|part| part < 4)
    }

    /// Whether it reads where along the stroke the point lies, or to which side.
    pub(super) fn reads_the_place(&self) -> bool {
        self.reads(|part| part >= 4)
    }

    /// Its rasters, as a device takes them.
    pub(super) fn rasters(&self) -> Vec<kernel::Raster<'_>> {
        self.of.ready.rasters_of_a_kernel()
    }

    /// All of it as a device takes it.
    pub(super) fn for_a_device<'a>(
        &'a self,
        rasters: &'a [kernel::Raster<'a>],
    ) -> drawing::Fragment<'a> {
        drawing::Fragment {
            kernel: &self.of.ready.kernel,
            outside: Outside {
                values: &self.of.ready.values,
                rasters,
            },
            takes: &self.takes,
        }
    }

    /// What it gives for these hits on the CPU.
    pub(super) fn on_the_cpu(&self, hits: &Hits) -> Result<Data, &'static str> {
        let ready = &self.of.ready;
        let lanes = hits.elements.len();
        let sides = Extent::of(&[u32::try_from(lanes).map_err(|_| NO_KERNEL)?, 1]);
        let firsts = hits.corners.iter().map(|&(first, _)| first);
        let firsts: Vec<usize> = firsts.collect();
        let mut rasters = Vec::new();
        for (raster, k) in ready.rasters.iter().zip(0..) {
            let texels = raster.texels();
            texels.bring()?;
            let of_the_hits = match self.takes.get(k).copied().flatten() {
                None => {
                    rasters.push(raster.clone());
                    continue;
                }
                Some(Takes::Between) => between(texels, &hits.corners, 1),
                Some(Takes::First) => texels.pick(&firsts),
                Some(Takes::Point(part)) => hits.points[part].clone(),
                Some(Takes::Element) => texels.pick(&hits.elements),
            };
            rasters.push(Raster::new(sides, Rc::new(of_the_hits)));
        }
        // The cases of an enum that came from a device are no numbers any more here.
        let numbers = rasters.iter().map(|of| {
            let cases = of.texels().here().cases();
            cases.map(numbers_of)
        });
        let numbers: Vec<Option<Data>> = numbers.collect();
        let rasters = rasters.iter().zip(&numbers);
        let rasters = rasters.map(|(of, numbers)| kernel::Raster {
            sides: of.size.sides(),
            texels: numbers.as_ref().unwrap_or(of.texels().here()).slice(),
        });
        let outside = Outside {
            values: &ready.values,
            rasters: &rasters.collect::<Vec<_>>(),
        };
        let how = How {
            threads: 1,
            made: ready.made,
            traces_all: true,
            idle: None,
        };
        let given = blocks::texels(&ready.kernel, sides.sides(), outside, how, &mut {
            u64::MAX
        });
        let given = given.map_err(|_| NO_KERNEL)?;
        Ok(data_of(&self.of.value, &mut given.into_iter(), lanes))
    }
}
