//! What comes into a kernel from outside: the values of names that are bound around the delegate, as
//! numbers that the device gets beside the kernel, and rasters and lists as rasters.
//!
//! The kernel should be the same in every tick, since a device translates each new one, which takes
//! longer than a tick. So the parts of an enum are those of all its cases, whichever it has: its number
//! comes from outside like any other, and what stands in the payload of another case no one reads. And a
//! list without an element has rasters for them, too. Both take the type that the checker knows
//! ([`crate::check::Typed::outside`]). Where that says too little, such as for a type that holds itself,
//! a kernel has the parts that are there.
//!
//! What a `prev` in the delegate gives is its start value in the first tick and what it looks back at
//! from then on (PREV-06). These are two expressions, so such a delegate has two kernels.

use std::rc::Rc;

use super::held::{Held, What, number_of};
use super::kernel::{Builder, STEPS};
use super::loops;
use crate::check::FromOutside;
use crate::column::{Data, Extent, Lists, Names, Raster};
use crate::identity::Id;
use crate::kernel::{Read, Scalar, Step};
use crate::leaf::{self, Kind};
use crate::library::Vector;
use crate::read::Item;
use crate::reading::Edge;
use crate::scope::{Declared, Parts};

/// How deep the types lie in one another whose values stand for a case that is not there.
const DEEPEST: usize = 8;

/// What is known of the type of a value from outside.
#[derive(Clone, Copy)]
pub(super) enum Type<'t> {
    Unknown,
    Of(&'t Declared),
    Vector(Vector),
    /// A list of vectors.
    Vectors(Vector),
}

/// The payload of a case: its number, its parts and their types.
type Payload<'t> = (usize, Vec<Data>, &'t [Declared]);

impl<'t> Type<'t> {
    fn one_of(these: &'t [Declared], k: usize) -> Type<'t> {
        these.get(k).map_or(Type::Unknown, Type::Of)
    }

    fn of_the_elements(self) -> Type<'t> {
        match self {
            Type::Of(Declared::List(element)) => Type::Of(element),
            Type::Vectors(of) => Type::Vector(of),
            _ => Type::Unknown,
        }
    }
}

/// Of which rasters from outside the elements of a list are made: each has one row with a texel for
/// each element.
pub(super) enum Shape {
    Value(usize),
    Keyword(usize),
    Record(Rc<Names>, Vec<Shape>),
    /// The number of the case, and for each case its payload.
    Case(usize, Vec<(usize, Vec<Shape>)>),
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// What this lane of a column outside the delegate gives, which is of this type.
    pub(super) fn held_outside(
        &mut self,
        data: &Data,
        lane: usize,
        of: Type<'t>,
    ) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        if let Some((what, value)) = self.scalar(data, lane) {
            let step = self.outside(value)?.step;
            return Ok(Held { what, step });
        }
        Ok(match data {
            Data::Function(functions) => What::Function(self.walk.outside(functions[lane])?).into(),
            Data::Raster(rasters) => What::Raster(self.raster(rasters[lane].clone())).into(),
            Data::List(lists) => match self.list_outside(lists, lane, of)? {
                Some(list) => list,
                None => What::Other.into(),
            },
            Data::Record(record) => {
                let types = self.types_of_fields(of);
                let mut fields = Vec::new();
                for (k, field) in data.fields().iter().enumerate() {
                    fields.push(self.held_outside(field, lane, Type::one_of(types, k))?);
                }
                self.record(Rc::clone(record.names()), fields)?
            }
            Data::Case(_) => {
                let data = &data.pick(&[lane]);
                let cases = data.cases().expect("it is an enum");
                let number = self.outside(number_of(cases[0]))?;
                let number = self.number(&number)?;
                let mut payloads = Vec::new();
                for (number, there, types) in self.payloads_of(data, cases, of)? {
                    let mut payload = Vec::new();
                    for (k, part) in there.iter().enumerate() {
                        payload.push(self.held_outside(part, 0, Type::one_of(types, k))?);
                    }
                    payloads.push((number, payload));
                }
                self.case(number, payloads)?
            }
            _ => Held::the_same(data.pick(&[lane])),
        })
    }

    /// The value of this lane, where a kernel computes with it.
    pub(super) fn scalar(&self, data: &Data, lane: usize) -> Option<(What, Scalar)> {
        let value = match data {
            Data::Int(values) => Scalar::Int(values[lane]),
            Data::Float(values) => Scalar::Float(values[lane]),
            Data::Bool(values) => Scalar::Bool(values[lane]),
            // By the place where it stands first in the text: two are equal where that is the same
            // one.
            Data::Keyword(words) => {
                let mut nodes = self.walk.tree.nodes().iter();
                let word =
                    |item: &Item<'_>| matches!(item, Item::Leaf(text) if **text == *words[lane]);
                let first = nodes.position(|node| word(&node.item))?;
                return Some((What::Keyword, number_of(first)));
            }
            _ => return None,
        };
        Some((What::Value, value))
    }

    /// One more value from outside.
    pub(super) fn outside(&mut self, value: Scalar) -> Result<Held, &'static str> {
        self.outside.push(value);
        self.value(Step::Outside(self.outside.len() - 1))
    }

    /// The list of this lane of a column outside the delegate; none where no kernel computes with its
    /// elements.
    fn list_outside(
        &mut self,
        lists: &Lists,
        lane: usize,
        of: Type<'t>,
    ) -> Result<Option<Held>, &'static str> {
        let element = of.of_the_elements();
        let (begin, length) = lists.spans[lane];
        let elements: Vec<usize> = (begin..begin + length).collect();
        let of = match length {
            // A raster has a texel, though no round reads it.
            0 => match element {
                Type::Of(of) => self.anything(of, 0)?,
                Type::Vector(of) => Some(any_vector(of)),
                _ => None,
            },
            _ => Some(lists.of.pick(&elements)),
        };
        let of = of.unwrap_or_else(|| Data::Int(vec![0]));
        let Some(shape) = self.shape_of(&of, element)? else {
            return Ok(None);
        };
        let length = i32::try_from(length).map_err(|_| STEPS)?;
        let length = self.outside(Scalar::Int(length))?;
        let length = self.number(&length)?;
        Ok(Some(loops::list_from_outside(shape, length)))
    }

    fn shape_of(&mut self, data: &Data, of: Type<'t>) -> Result<Option<Shape>, &'static str> {
        self.more_parts(1)?;
        Ok(Some(match data {
            Data::Int(_) | Data::Float(_) | Data::Bool(_) => Shape::Value(self.row(data.clone())?),
            Data::Keyword(_) => {
                let words = (0..data.len()).map(|lane| match self.scalar(data, lane) {
                    Some((_, Scalar::Int(word))) => Some(word),
                    _ => None,
                });
                match words.collect() {
                    Some(words) => Shape::Keyword(self.row(Data::Int(words))?),
                    None => return Ok(None),
                }
            }
            Data::Record(record) => {
                let types = self.types_of_fields(of);
                match self.shapes_of(data.fields(), types)? {
                    Some(fields) => Shape::Record(Rc::clone(record.names()), fields),
                    None => return Ok(None),
                }
            }
            Data::Case(_) => {
                let cases = data.cases().expect("it is an enum");
                let numbers = cases.iter().map(|&case| match number_of(case) {
                    Scalar::Int(case) => case,
                    _ => unreachable!("the number of a case is an Int"),
                });
                let numbers = self.row(Data::Int(numbers.collect()))?;
                let mut payloads = Vec::new();
                for (number, payload, types) in self.payloads_of(data, cases, of)? {
                    match self.shapes_of(&payload, types)? {
                        Some(payload) => payloads.push((number, payload)),
                        None if cases.contains(&number) => return Ok(None),
                        None => {}
                    }
                }
                Shape::Case(numbers, payloads)
            }
            _ => return Ok(None),
        }))
    }

    fn shapes_of(
        &mut self,
        of: &[Data],
        types: &'t [Declared],
    ) -> Result<Option<Vec<Shape>>, &'static str> {
        let shapes = of.iter().enumerate();
        let shapes = shapes.map(|(k, of)| self.shape_of(of, Type::one_of(types, k)).transpose());
        let shapes: Option<Result<Vec<Shape>, _>> = shapes.collect();
        shapes.transpose()
    }

    /// The raster of one row with these texels.
    fn row(&mut self, texels: Data) -> Result<usize, &'static str> {
        let sides = [u32::try_from(texels.len()).map_err(|_| STEPS)?, 1];
        Ok(self.raster(Raster::new(Extent::of(&sides), Rc::new(texels))))
    }

    /// The element of this shape at this place, which a list has or not.
    pub(super) fn element_at(&mut self, of: &Shape, place: usize) -> Result<Held, &'static str> {
        let row = self.push(Step::Literal(Scalar::Int(0)))?;
        self.part_at(of, [place, row])
    }

    fn part_at(&mut self, of: &Shape, at: [usize; 2]) -> Result<Held, &'static str> {
        let mut read = |raster: usize| {
            self.push(Step::Read(Read {
                raster,
                edge: Edge::Zero,
                at: at.map(|step| (step, false)).to_vec(),
            }))
        };
        match of {
            Shape::Value(raster) => read(*raster).map(Held::of_step),
            Shape::Keyword(raster) => Ok(Held {
                what: What::Keyword,
                step: Some(read(*raster)?),
            }),
            Shape::Record(names, fields) => {
                let fields = fields.iter().map(|field| self.part_at(field, at));
                let fields = fields.collect::<Result<_, _>>()?;
                self.record(Rc::clone(names), fields)
            }
            Shape::Case(number, payloads) => {
                let number = read(*number)?;
                let mut held = Vec::new();
                for (case, payload) in payloads {
                    let parts = payload.iter().map(|part| self.part_at(part, at));
                    held.push((*case, parts.collect::<Result<_, _>>()?));
                }
                self.case(number, held)
            }
        }
    }
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// The type of what this expression gives, a name bound to it or a `prev`.
    pub(super) fn type_of(&self, node: usize) -> Type<'t> {
        match self.walk.typed.outside.get(&node) {
            Some(FromOutside::Of(of)) => Type::Of(of),
            Some(&FromOutside::Vectors(of)) => Type::Vectors(of),
            None => Type::Unknown,
        }
    }

    /// The types of the fields of a record of this type.
    fn types_of_fields(&self, of: Type<'t>) -> &'t [Declared] {
        if let Type::Of(&Declared::Named(of)) = of
            && let Parts::Record(fields) = &self.walk.scoped.types[of].parts
        {
            return fields;
        }
        &[]
    }

    /// The type that this field path leads to from a value of this type.
    pub(super) fn type_at(&self, mut of: Type<'t>, path: &str) -> Type<'t> {
        for name in path.split('.').filter(|name| !name.is_empty()) {
            let Type::Of(&Declared::Named(number)) = of else {
                return Type::Unknown;
            };
            let mut names = self.walk.scoped.types[number].names.parts.iter();
            let fields = self.types_of_fields(of);
            let field = names.position(|part| part == name);
            of = field.map_or(Type::Unknown, |k| Type::one_of(fields, k));
        }
        of
    }

    /// The payloads of an enum in the order of its cases, each with the types of its parts: of those
    /// that lanes of it have, and where its type says them, of the others, too, with one lane.
    fn payloads_of(
        &mut self,
        data: &Data,
        there: &[usize],
        of: Type<'t>,
    ) -> Result<Vec<Payload<'t>>, &'static str> {
        let cases = match of {
            Type::Of(&Declared::Named(of)) => match &self.walk.scoped.types[of].parts {
                Parts::Enum(cases) => &cases[..],
                Parts::Record(_) => &[],
            },
            _ => &[],
        };
        let last = there.iter().max().map_or(0, |&last| last + 1);
        let mut payloads = Vec::new();
        for number in 0..last.max(cases.len()) {
            let types = cases.get(number).map_or(&[][..], |types| types);
            if there.contains(&number) {
                payloads.push((number, data.payload(number).1.to_vec(), types));
                continue;
            }
            if number < cases.len()
                && let Some(payload) = self.all_of_anything(types, 1)?
            {
                payloads.push((number, payload, types));
            }
        }
        Ok(payloads)
    }

    /// Any value of this type, for a place where no one reads it, as a column of one lane. None for a
    /// function, and where the type holds itself.
    fn anything(&mut self, of: &Declared, depth: usize) -> Result<Option<Data>, &'static str> {
        // Asked before the value is there: types of types multiply.
        self.more_parts(1)?;
        if depth > DEEPEST {
            return Ok(None);
        }
        Ok(Some(match of {
            Declared::Int => Data::Int(vec![0]),
            Declared::Float => Data::Float(vec![0.0]),
            Declared::Bool => Data::Bool(vec![false]),
            Declared::String => Data::String(vec!["".into()]),
            Declared::Unit => Data::Unit(vec![()]),
            Declared::ShowTime => Data::ShowTime(vec![0]),
            // The CPU computes with it; there is no `cycle` over a length of 0.
            Declared::Duration => Data::Duration(vec![1]),
            Declared::Id => Data::Id(vec![Id::new(None, Vec::new())]),
            Declared::Keyword => {
                let mut nodes = self.walk.tree.nodes().iter();
                let word = nodes.find_map(|node| match &node.item {
                    Item::Leaf(text) if leaf::kind(text) == Kind::Keyword => Some(*text),
                    _ => None,
                });
                match word {
                    Some(word) => Data::Keyword(vec![word.into()]),
                    None => return Ok(None),
                }
            }
            Declared::List(element) => match self.anything(element, depth + 1)? {
                Some(of) => Data::List(Lists {
                    spans: vec![(0, 0)],
                    of: Rc::new(of),
                }),
                None => return Ok(None),
            },
            &Declared::Named(of) => {
                let of = &self.walk.scoped.types[of];
                let parts = match &of.parts {
                    Parts::Record(fields) => &fields[..],
                    Parts::Enum(cases) => match cases.first() {
                        Some(first) => first,
                        None => return Ok(None),
                    },
                };
                let Some(parts) = self.all_of_anything(parts, depth + 1)? else {
                    return Ok(None);
                };
                match &of.parts {
                    Parts::Record(_) => Data::record(&of.names, parts, 1),
                    Parts::Enum(_) => Data::case(&of.names, 0, parts, 1),
                }
            }
            &Declared::Vector(of) => any_vector(of),
            Declared::Function(_)
            | Declared::Events(_)
            | Declared::Variable(_)
            | Declared::Untyped => return Ok(None),
        }))
    }

    fn all_of_anything(
        &mut self,
        of: &[Declared],
        depth: usize,
    ) -> Result<Option<Vec<Data>>, &'static str> {
        let each = of.iter().map(|of| self.anything(of, depth).transpose());
        let each: Option<Result<Vec<Data>, _>> = each.collect();
        each.transpose()
    }
}

fn any_vector(of: Vector) -> Data {
    let component = match of.of_int {
        true => Data::Int(vec![0]),
        false => Data::Float(vec![0.0]),
    };
    Data::record(&of.names(), vec![component; of.count], 1)
}
