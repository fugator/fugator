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

use std::sync::Arc;

use super::held::{Held, What, number_of};
use super::kept::From;
use super::kernel::{Around, Builder, NO_KERNEL, STEPS};
use super::unrolled::MOST_ITEMS;
use super::{Walk, loops};
use crate::check::FromOutside;
use crate::column::{Data, Extent, FIELDS_OF_A_PAIR, Function, Lists, Names, Raster};
use crate::identity::Id;
use crate::kernel::{Read, Scalar, Step};
use crate::leaf::{self, Kind};
use crate::lettering::Layout;
use crate::library::{BuiltIn, INSERT, NONE, REMOVE, REPLACE, SOME, Vector};
use crate::read::Item;
use crate::reading::Edge;
use crate::scope::{Declared, Dimensions, Parts, Role};
use crate::score::{Score, names_of_a_clip};
use crate::{Texels, Value};

/// How deep the types lie in one another whose values stand for a case that is not there.
const DEEPEST: usize = 8;

/// How deep lists without an element lie in one another whose elements have a shape: a type can hold itself in a
/// list (TYPE-11), and then each such shape holds the next one.
const MOST_EMPTY: usize = 2;

/// How deep values may lie in one another in one that a kernel takes from outside: on the way to its rasters each
/// takes some calls. A value of the walk can lie deeper ([`super::DEEPEST_VALUE`]).
const DEEPEST_OUTSIDE: usize = 64;

fn is_not_too_deep(data: &Data) -> Result<(), &'static str> {
    match data.depth() > DEEPEST_OUTSIDE {
        true => Err(STEPS),
        false => Ok(()),
    }
}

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
    pub(super) fn one_of(these: &'t [Declared], k: usize) -> Type<'t> {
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
    Record(Arc<Names>, Vec<Shape>),
    /// The number of the case, and for each case its payload.
    Case(Arc<Names>, usize, Vec<(usize, Vec<Shape>)>),
    /// Lists: where the first element of each stands among the elements of all of them, how many it
    /// has, the step of the most that one has, and the elements.
    List {
        begins: usize,
        lengths: usize,
        most: usize,
        of: Arc<Shape>,
    },
    /// Rasters: which of these it is.
    Raster(usize, Arc<[Held]>),
    /// One that stands for what is not there yet: whatever is read of it takes this mark.
    Late(usize, Arc<Shape>),
    /// One of a start value: whatever is read of it counts as a cell with a guard takes it ([`Builder::as_a_start`]).
    Start(Arc<Shape>),
    /// What no kernel reads, such as a text.
    Unread,
}

impl Shape {
    /// One of the rasters it is made of, which all have one size; none where it is made of nothing.
    pub(super) fn first(&self) -> Option<usize> {
        match self {
            Shape::Value(raster) | Shape::Keyword(raster) | Shape::Case(_, raster, _) => {
                Some(*raster)
            }
            Shape::Record(_, fields) => fields.iter().find_map(Shape::first),
            Shape::Late(_, of) | Shape::Start(of) => of.first(),
            Shape::List { .. } | Shape::Raster(..) | Shape::Unread => {
                unreachable!("no texel has such a part")
            }
        }
    }
}

/// The shape of a texel that is one of the cases of this enum, whose numbers are the texels of this raster. No
/// case has a payload there (RASTER-90).
fn every_case(names: &Arc<Names>, numbers: usize) -> Shape {
    let every = (0..names.parts.len()).map(|case| (case, Vec::new()));
    Shape::Case(Arc::clone(names), numbers, every.collect())
}

/// A raster from outside, and of which others it is made for a kernel, that has only numbers and `Bool`: of
/// one for each part of a texel.
pub(super) struct Image {
    pub(super) raster: Raster,
    pub(super) shape: Arc<Shape>,
}

impl Walk<'_, '_, '_> {
    /// The number of a stranger: they come behind the nodes of the text.
    fn stranger(&self, word: &Arc<str>) -> usize {
        let mut strangers = self.strangers.borrow_mut();
        let known = strangers.iter().position(|stranger| stranger == word);
        let place = known.unwrap_or_else(|| {
            strangers.push(Arc::clone(word));
            strangers.len() - 1
        });
        self.tree.nodes().len() + place
    }

    /// The strangers that are known by now, each with its number.
    pub(super) fn strangers(&self) -> Vec<(usize, Arc<str>)> {
        let strangers = self.strangers.borrow();
        let first = self.tree.nodes().len();
        (first..).zip(strangers.iter().cloned()).collect()
    }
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
        is_not_too_deep(data)?;
        if let Some((what, value)) = self.scalar(data, lane) {
            let step = self.outside(value)?.step;
            return Ok(Held { what, step });
        }
        Ok(match data {
            Data::Function(functions) => self.function_outside(functions[lane])?,
            Data::Raster(rasters) => What::Raster(self.image(rasters[lane].clone())?).into(),
            Data::List(lists) if self.fed.is_some() => {
                let (begin, length) = lists.spans[lane];
                let elements = (begin..begin + length.min(MOST_ITEMS + 1))
                    .map(|k| self.held_outside(&lists.of, k, of.of_the_elements()));
                let elements = elements.collect::<Result<_, _>>()?;
                self.items(elements)?
            }
            Data::List(lists) => self.list_outside(lists, None, lane, of)?,
            // What stands in its places (COLL-17).
            Data::Pool(pools) => {
                let places = pools
                    .filled(lane)
                    .map(|k| i32::try_from(k).map_err(|_| STEPS));
                let places = places.collect::<Result<_, _>>()?;
                let is_on_the_gpu = pools.kinds[lane].on_the_gpu;
                self.list_outside(&pools.values, Some((places, is_on_the_gpu)), lane, of)?
            }
            Data::Record(record) => {
                let types = self.types_of_fields(of);
                let mut fields = Vec::new();
                for (k, field) in data.fields().iter().enumerate() {
                    fields.push(self.held_outside(field, lane, Type::one_of(types, k))?);
                }
                self.record(Arc::clone(record.names()), fields)?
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
                let names = data.names_of_cases().expect("it is an enum");
                self.case(names, number, payloads)?
            }
            _ => {
                let held = Held::the_same(data.pick(&[lane]));
                self.fixed_comes(&held);
                held
            }
        })
    }

    fn function_outside(&mut self, of: Function) -> Result<Held, &'static str> {
        self.function_comes();
        let mut of = self.walk.beside().outside(of)?;
        of.from = From::Given(self.functions.len());
        let Around::Outside(instance, lane) = of.around else {
            unreachable!("it stands outside")
        };
        self.functions.push((instance, lane));
        Ok(What::Function(of).into())
    }

    /// The value of this lane, where a kernel computes with it.
    pub(super) fn scalar(&mut self, data: &Data, lane: usize) -> Option<(What, Scalar)> {
        let value = match data {
            Data::Int(values) => Scalar::Int(values[lane]),
            Data::Float(values) => Scalar::Float(values[lane]),
            Data::Bool(values) => Scalar::Bool(values[lane]),
            // By the place where it stands first in the text: two are equal where that is the same
            // one. A stranger comes behind the text.
            Data::Keyword(words) => {
                let word = &words[lane];
                let first = self.keywords().find(|(_, text)| **text == **word);
                let number = first.map(|(place, _)| place);
                let number = number.unwrap_or_else(|| self.walk.beside().stranger(word));
                return Some((What::Keyword, number_of(number)));
            }
            _ => return None,
        };
        Some((What::Value, value))
    }

    /// The keywords that stand in the text as values, not as the names of options or fields, each with
    /// its place.
    pub(super) fn keywords(&self) -> impl Iterator<Item = (usize, &'t str)> {
        let nodes = self.walk.tree.nodes().iter().zip(&self.walk.scoped.roles);
        let nodes = nodes.enumerate();
        nodes.filter_map(|(place, (node, role))| match (role, &node.item) {
            (Role::Literal, Item::Leaf(text)) if leaf::kind(text) == Kind::Keyword => {
                Some((place, *text))
            }
            _ => None,
        })
    }

    /// One more value from outside.
    pub(super) fn outside(&mut self, value: Scalar) -> Result<Held, &'static str> {
        self.value_comes();
        self.outside.push(value);
        self.value(Step::Outside(self.outside.len() - 1))
    }

    /// The list of this lane of a column outside the delegate, or what stands in these places of a
    /// pool, which is on the GPU or not.
    fn list_outside(
        &mut self,
        lists: &Lists,
        pool: Option<(Vec<i32>, bool)>,
        lane: usize,
        of: Type<'t>,
    ) -> Result<Held, &'static str> {
        let (begin, length) = lists.spans[lane];
        self.more_copied(length)?;
        let elements: Vec<usize> = (begin..begin + length).collect();
        let shape = self.shape_of_elements(lists.of.pick(&elements), of.of_the_elements())?;
        let length = i32::try_from(length).map_err(|_| STEPS)?;
        let length = self.outside(Scalar::Int(length))?;
        let length = self.number(&length)?;
        let pool = match pool {
            None => None,
            Some((places, is_on_the_gpu)) => {
                let places = match places.is_empty() {
                    true => vec![0],
                    false => places,
                };
                Some((self.row(Data::Int(places.into()))?, is_on_the_gpu))
            }
        };
        Ok(loops::list_from_outside(
            Arc::new(shape),
            None,
            pool,
            length,
        ))
    }

    /// The shape of these elements of a list, one in each lane, which are of this type.
    fn shape_of_elements(&mut self, of: Data, element: Type<'t>) -> Result<Shape, &'static str> {
        let is_empty = of.len() == 0;
        if is_empty && self.empty == MOST_EMPTY {
            return Ok(Shape::Unread);
        }
        let any = match (of.len(), element) {
            // A raster has a texel, though no round reads it.
            (0, Type::Of(of)) => self.anything(of, 0)?,
            (0, Type::Vector(of)) => Some(any_vector(of)),
            (0, _) => None,
            _ => Some(of),
        };
        let Some(any) = any else {
            return Ok(Shape::Unread);
        };
        self.empty += usize::from(is_empty);
        let shape = self.shape_of(&any, element);
        self.empty -= usize::from(is_empty);
        shape
    }

    /// The shape of this column, one value for each lane, which are of this type.
    pub(super) fn shape_of(&mut self, data: &Data, of: Type<'t>) -> Result<Shape, &'static str> {
        self.more_copied(data.len())?;
        is_not_too_deep(data)?;
        Ok(match data {
            Data::Int(_) | Data::Float(_) | Data::Bool(_) => Shape::Value(self.row(data.clone())?),
            Data::Away(of) => {
                let texels = self.row(data.clone())?;
                match &of.cases {
                    Some(names) => every_case(names, texels),
                    None => Shape::Value(texels),
                }
            }
            Data::Keyword(_) => {
                // Each is looked up.
                self.more_parts(data.len())?;
                let words = (0..data.len()).map(|lane| match self.scalar(data, lane) {
                    Some((_, Scalar::Int(word))) => word,
                    _ => unreachable!("the number of a keyword is an Int"),
                });
                let words = Data::Int(words.collect());
                Shape::Keyword(self.row(words)?)
            }
            Data::Record(record) => {
                let fields = self.shapes_of(data.fields(), self.types_of_fields(of))?;
                Shape::Record(Arc::clone(record.names()), fields)
            }
            Data::Case(_) => {
                let cases = data.cases().expect("it is an enum");
                let numbers = self.row(numbers_of(cases))?;
                let mut payloads = Vec::new();
                for (number, payload, types) in self.payloads_of(data, cases, of)? {
                    payloads.push((number, self.shapes_of(&payload, types)?));
                }
                let names = data.names_of_cases().expect("it is an enum");
                Shape::Case(Arc::clone(names), numbers, payloads)
            }
            Data::List(lists) => {
                let (mut begins, mut lengths) = (Vec::new(), Vec::new());
                let mut elements = Vec::new();
                for &(begin, length) in &lists.spans {
                    begins.push(elements.len());
                    lengths.push(length);
                    elements.extend(begin..begin + length);
                }
                self.more_parts(elements.len())?;
                let of = self.shape_of_elements(lists.of.pick(&elements), of.of_the_elements())?;
                let most = lengths.iter().max().copied().unwrap_or(0);
                let most = self.outside(Scalar::Int(i32::try_from(most).map_err(|_| STEPS)?))?;
                Shape::List {
                    begins: self.numbers(&begins)?,
                    lengths: self.numbers(&lengths)?,
                    most: self.number(&most)?,
                    of: Arc::new(of),
                }
            }
            Data::Raster(rasters) => {
                let mut images = Vec::new();
                for raster in rasters {
                    images.push(What::Raster(self.image(raster.clone())?).into());
                }
                let every: Vec<usize> = (0..images.len()).collect();
                Shape::Raster(self.numbers(&every)?, images.into())
            }
            _ => Shape::Unread,
        })
    }

    fn shapes_of(
        &mut self,
        of: &[Data],
        types: &'t [Declared],
    ) -> Result<Vec<Shape>, &'static str> {
        let shapes = of.iter().enumerate();
        let shapes = shapes.map(|(k, of)| self.shape_of(of, Type::one_of(types, k)));
        shapes.collect()
    }

    /// The raster of one row with these numbers.
    fn numbers(&mut self, of: &[usize]) -> Result<usize, &'static str> {
        let of = of.iter().map(|&n| i32::try_from(n).map_err(|_| STEPS));
        let of = Data::Int(of.collect::<Result<_, _>>()?);
        self.row(of)
    }

    /// One more raster from outside whose texels a kernel reads part by part, and its number. The same one has another
    /// number wherever it is read again, so that the kernel stays the same when two of them become one.
    pub(super) fn image(&mut self, raster: Raster) -> Result<usize, &'static str> {
        self.image_comes();
        let first = self.rasters.len();
        let shape = Arc::new(self.shape_of_a_raster(&raster)?);
        self.wholes.push(first..self.rasters.len());
        self.images.push(Image { raster, shape });
        Ok(self.images.len() - 1)
    }

    /// The shape of numbers that one pass has given, which need not be in the format of a raster.
    pub(super) fn shape_of_a_whole(&mut self, of: &Data) -> Result<Shape, &'static str> {
        let first = self.rasters.len();
        let shape = self.shape_of(of, Type::Unknown)?;
        self.wholes.push(first..self.rasters.len());
        Ok(shape)
    }

    fn shape_of_a_raster(&mut self, raster: &Raster) -> Result<Shape, &'static str> {
        self.more_parts(1)?;
        Ok(match raster.texels() {
            Data::Int(_) | Data::Float(_) | Data::Bool(_) => {
                Shape::Value(self.raster(raster.clone()))
            }
            Data::Away(of) => {
                let texels = self.raster(raster.clone());
                match &of.cases {
                    Some(names) => every_case(names, texels),
                    None => Shape::Value(texels),
                }
            }
            Data::Record(of) => {
                let fields = 0..raster.texels().fields().len();
                let fields = fields.map(|k| self.shape_of_a_raster(&raster.part(k)));
                let fields = fields.collect::<Result<Vec<_>, _>>()?;
                if let [
                    Shape::Value(r),
                    Shape::Value(g),
                    Shape::Value(b),
                    Shape::Value(a),
                ] = fields[..]
                    && *of.names() == Vector::COLOR.names()
                    // A device takes up those in binary16.
                    && raster.known().is_finer.get().is_none()
                {
                    self.colors.push([r, g, b, a]);
                }
                Shape::Record(Arc::clone(of.names()), fields)
            }
            texels => {
                let (names, cases) = texels
                    .names_of_cases()
                    .zip(texels.cases())
                    .ok_or(NO_KERNEL)?;
                self.more_copied(cases.len())?;
                let numbers = numbers_of(cases);
                let numbers = self.raster(Raster::new(raster.size, Arc::new(numbers)));
                every_case(names, numbers)
            }
        })
    }

    /// The same for values of which a kernel may read only some parts: those of a record are not copied.
    pub(super) fn shape_of_all(&mut self, values: &Data) -> Result<Shape, &'static str> {
        let Data::Record(_) = values else {
            return self.shape_of(values, Type::Unknown);
        };
        is_not_too_deep(values)?;
        let row = Extent::of(&[u32::try_from(values.len()).map_err(|_| STEPS)?, 1]);
        self.shape_of_parts(&Raster::new(row, Arc::new(values.clone())))
    }

    fn shape_of_parts(&mut self, of: &Raster) -> Result<Shape, &'static str> {
        self.more_parts(1)?;
        Ok(match of.texels() {
            Data::Int(_) | Data::Float(_) | Data::Bool(_) => Shape::Value(self.raster(of.clone())),
            Data::Record(record) => {
                let fields = 0..of.texels().fields().len();
                let fields = fields.map(|k| self.shape_of_parts(&of.part(k)));
                Shape::Record(
                    Arc::clone(record.names()),
                    fields.collect::<Result<_, _>>()?,
                )
            }
            other => self.shape_of(other, Type::Unknown)?,
        })
    }

    /// The raster of one row with these texels.
    pub(super) fn row(&mut self, texels: Data) -> Result<usize, &'static str> {
        let sides = [u32::try_from(texels.len()).map_err(|_| STEPS)?, 1];
        Ok(self.raster(Raster::new(Extent::of(&sides), Arc::new(texels))))
    }

    /// The element of this shape at this place, which a list has or not.
    pub(super) fn element_at(&mut self, of: &Shape, place: usize) -> Result<Held, &'static str> {
        let row = self.push(Step::Literal(Scalar::Int(0)))?;
        self.element_in(of, &[place, row])
    }

    /// The same for one that lies in several rows, at this place in each direction.
    pub(super) fn element_in(&mut self, of: &Shape, at: &[usize]) -> Result<Held, &'static str> {
        self.read_by(of, &mut |builder, raster| {
            builder.push(at_a_place(raster, at))
        })
    }

    /// The number that stands at this place in a raster of one row.
    pub(super) fn number_at(&mut self, raster: usize, place: usize) -> Result<usize, &'static str> {
        let row = self.push(Step::Literal(Scalar::Int(0)))?;
        self.push(at_a_place(raster, &[place, row]))
    }

    /// The element of this shape at the place of the texel.
    pub(super) fn at_the_place(&mut self, of: &Shape) -> Result<Held, &'static str> {
        self.read_by(of, &mut |builder, raster| builder.push(Step::Texel(raster)))
    }

    /// The value of this shape whose parts these steps read, each of its raster.
    pub(super) fn read_by(
        &mut self,
        of: &Shape,
        read: &mut dyn FnMut(&mut Self, usize) -> Result<usize, &'static str>,
    ) -> Result<Held, &'static str> {
        match of {
            Shape::Value(raster) => read(self, *raster).map(Held::of_step),
            Shape::Keyword(raster) => Ok(Held {
                what: What::Keyword,
                step: Some(read(self, *raster)?),
            }),
            Shape::Record(names, fields) => {
                let fields = fields.iter().map(|field| self.read_by(field, read));
                let fields = fields.collect::<Result<_, _>>()?;
                self.record(Arc::clone(names), fields)
            }
            Shape::Case(names, number, payloads) => {
                let number = read(self, *number)?;
                let mut held = Vec::new();
                for (case, payload) in payloads {
                    let parts = payload.iter().map(|part| self.read_by(part, read));
                    held.push((*case, parts.collect::<Result<_, _>>()?));
                }
                self.case(names, number, held)
            }
            Shape::List {
                begins,
                lengths,
                most,
                of,
            } => {
                let begin = read(self, *begins)?;
                let length = read(self, *lengths)?;
                let length = self.at_most(length, Some(*most))?;
                Ok(loops::list_from_outside(
                    Arc::clone(of),
                    Some(begin),
                    None,
                    length,
                ))
            }
            Shape::Raster(numbers, of) => {
                let number = read(self, *numbers)?;
                self.chosen(number, of)
            }
            Shape::Late(mark, of) => {
                let held = self.read_by(of, read)?;
                self.with_its_mark(&held, *mark)
            }
            Shape::Start(of) => {
                let held = self.read_by(of, read)?;
                self.as_a_start(&held)
            }
            Shape::Unread => Ok(What::Other.into()),
        }
    }

    /// The same image, where whatever is read of it takes this mark, and its number.
    pub(super) fn late_image(&mut self, image: usize, mark: usize) -> usize {
        let raster = self.raster_now(image).clone();
        let shape = Arc::new(Shape::Late(mark, self.shape_of_image(image)));
        self.images.push(Image { raster, shape });
        self.images.len() - 1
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

    /// The types of the fields of a record or a pair of this type.
    pub(super) fn types_of_fields(&self, of: Type<'t>) -> &'t [Declared] {
        match of {
            Type::Of(&Declared::Named(of)) => match &self.walk.scoped.types[of].parts {
                Parts::Record(fields) => fields,
                Parts::Enum(_) => &[],
            },
            Type::Of(of @ (Declared::Pair(_) | Declared::Clip(_))) => of.args(),
            _ => &[],
        }
    }

    /// The type that this field path leads to from a value of this type.
    pub(super) fn type_at(&self, mut of: Type<'t>, path: &str) -> Type<'t> {
        for name in path.split('.').filter(|name| !name.is_empty()) {
            let field = match of {
                Type::Of(&Declared::Named(number)) => {
                    let mut names = self.walk.scoped.types[number].names.parts.iter();
                    names.position(|part| part == name)
                }
                Type::Of(Declared::Pair(_)) => {
                    FIELDS_OF_A_PAIR.iter().position(|part| *part == name)
                }
                Type::Of(Declared::Clip(_)) => {
                    let mut names = names_of_a_clip().parts.iter();
                    names.position(|part| part == name)
                }
                _ => return Type::Unknown,
            };
            let fields = self.types_of_fields(of);
            of = field.map_or(Type::Unknown, |k| Type::one_of(fields, k));
        }
        of
    }

    /// The payloads of an enum in the order of its cases, each with the types of its parts: of those
    /// that lanes of it have, and where its type says them, of the others, too.
    fn payloads_of(
        &mut self,
        data: &Data,
        there: &[usize],
        of: Type<'t>,
    ) -> Result<Vec<Payload<'t>>, &'static str> {
        let types = &self.walk.scoped.types;
        let known = match of {
            Type::Of(&Declared::Named(of)) => Some(of),
            // Its own names say it, too, also those of a value of the version before.
            _ => data
                .names_of_cases()
                .and_then(|names| types.iter().position(|of| of.names == *names)),
        };
        let cases: Vec<&[Declared]> = match (of, known.map(|of| &types[of].parts)) {
            (Type::Of(of @ (Declared::Option(_) | Declared::Result(_))), _) => {
                [0, 1].iter().filter_map(|&case| of.held_in(case)).collect()
            }
            (Type::Of(of @ Declared::Edit(_)), _) => {
                let cases = [INSERT, REMOVE, REPLACE].into_iter();
                cases.filter_map(|case| of.held_in(case)).collect()
            }
            (_, Some(Parts::Enum(cases))) => cases.iter().map(Vec::as_slice).collect(),
            _ => Vec::new(),
        };
        let last = there.iter().max().map_or(0, |&last| last + 1);
        let every_lane = vec![0; data.len()];
        let mut payloads = Vec::new();
        for number in 0..last.max(cases.len()) {
            let types = cases.get(number).copied().unwrap_or(&[]);
            if there.contains(&number) {
                payloads.push((number, data.payload(number).1.to_vec(), types));
                continue;
            }
            if number < cases.len()
                && let Some(payload) = self.all_of_anything(types, 1)?
            {
                let payload = payload.iter().map(|part| part.pick(&every_lane));
                payloads.push((number, payload.collect(), types));
            }
        }
        Ok(payloads)
    }

    /// Any value of this type, for a place where no one reads it, as a column of one lane. None for a
    /// function, and where the type holds itself.
    pub(super) fn anything(
        &mut self,
        of: &Declared,
        depth: usize,
    ) -> Result<Option<Data>, &'static str> {
        // Asked before the value is there: types of types multiply.
        self.more_parts(1)?;
        if depth > DEEPEST {
            return Ok(None);
        }
        Ok(Some(match of {
            Declared::Int => Data::Int(vec![0].into()),
            Declared::Float => Data::Float(vec![0.0].into()),
            Declared::Bool => Data::Bool(vec![false].into()),
            Declared::String => Data::String(vec!["".into()]),
            Declared::Unit => Data::Unit(vec![()]),
            Declared::ShowTime => Data::ShowTime(vec![0]),
            // The CPU computes with it; there is no `cycle` over a length of 0.
            Declared::Duration => Data::Duration(vec![1]),
            Declared::Audio => Data::Audio(vec![Arc::new([])]),
            Declared::Layout => Data::Layout(vec![Arc::new(Layout::empty())]),
            &Declared::ToWrite { is_a_picture } => {
                let content = match is_a_picture {
                    true => Value::Raster {
                        size: vec![1, 1],
                        texels: Texels::Float(vec![0.0]),
                    },
                    false => Value::String(String::new()),
                };
                Data::ToWrite(vec![Arc::new((String::new(), content))])
            }
            Declared::OscMessage => Data::OscMessage(vec![Arc::new((String::new(), Vec::new()))]),
            Declared::Civil(of) => Data::Civil(*of, vec![0]),
            Declared::Id | Declared::StrokeId => Data::Id(vec![Id::new(None, Vec::new())]),
            Declared::Keyword => {
                let word = self.keywords().next().map(|(_, word)| word.into());
                match word.or_else(|| self.walk.now().strangers.borrow().first().cloned()) {
                    Some(word) => Data::Keyword(vec![word]),
                    None => return Ok(None),
                }
            }
            Declared::List(element) => match self.anything(element, depth + 1)? {
                Some(of) => Data::List(Lists {
                    spans: vec![(0, 0)],
                    of: Arc::new(of),
                }),
                None => return Ok(None),
            },
            Declared::Pair(parts) => match self.all_of_anything(&parts[..], depth + 1)? {
                Some(parts) => Data::record(&Names::of_a_pair(), parts, 1),
                None => return Ok(None),
            },
            Declared::Map(_) => Data::map(Data::List(Lists::of_lengths([0], Data::joined(&[]))), 1),
            Declared::Score(_) => Data::Score(vec![Arc::new(Score::default())]),
            Declared::Clip(fields) => match self.all_of_anything(&fields[..], depth + 1)? {
                Some(fields) => Data::record(names_of_a_clip(), fields, 1),
                None => return Ok(None),
            },
            Declared::Edit(_) => {
                let of = self.walk.scoped.built_in(BuiltIn::Edit);
                let names = &self.walk.scoped.types[of].names;
                Data::case(names, REMOVE, vec![Data::Int(vec![0].into())], 1)
            }
            Declared::Option(held) => {
                let names = &self.walk.scoped.types[self.walk.scoped.option].names;
                match self.anything(held, depth + 1)? {
                    Some(held) => Data::case(names, SOME, vec![held], 1),
                    None => Data::case(names, NONE, Vec::new(), 1),
                }
            }
            Declared::Result(held) => {
                let of = self.walk.scoped.built_in(BuiltIn::Result);
                for (case, held) in held.iter().enumerate() {
                    if let Some(held) = self.anything(held, depth + 1)? {
                        let names = &self.walk.scoped.types[of].names;
                        return Ok(Some(Data::case(names, case, vec![held], 1)));
                    }
                }
                return Ok(None);
            }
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
            // What a raster gives as a whole is one value.
            Declared::Raster(Dimensions::Zero, of) => return self.anything(of, depth + 1),
            Declared::Raster(dimensions, of) => {
                let sides = match dimensions {
                    Dimensions::Three => &[1, 1, 1][..],
                    _ => &[1, 1],
                };
                match self.anything(of, depth + 1)? {
                    Some(texel) => {
                        Data::Raster(vec![Raster::new(Extent::of(sides), Arc::new(texel))])
                    }
                    None => return Ok(None),
                }
            }
            Declared::Function(_)
            | Declared::Events(_)
            | Declared::Geometry(..)
            | Declared::Camera
            | Declared::Variable(_)
            | Declared::Untyped => return Ok(None),
        }))
    }

    /// Any value of this type, as a column of one lane, also a raster. None where nobody knows the type, and
    /// where there is none for it.
    pub(super) fn any_outside(&mut self, of: Type<'t>) -> Result<Option<Data>, &'static str> {
        Ok(match of {
            Type::Unknown => None,
            Type::Of(Declared::Raster(raster @ (Dimensions::Two | Dimensions::Three), of)) => {
                let texel = self.anything(of, 0)?;
                let directions = match raster {
                    Dimensions::Three => 3,
                    _ => 2,
                };
                let size = Extent::of(&vec![1; directions]);
                texel.map(|texel| Data::Raster(vec![Raster::new(size, Arc::new(texel))]))
            }
            Type::Of(of) => self.anything(of, 0)?,
            Type::Vector(of) => Some(any_vector(of)),
            Type::Vectors(of) => Some(Data::List(Lists {
                spans: vec![(0, 0)],
                of: Arc::new(any_vector(of)),
            })),
        })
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

impl Builder<'_, '_, '_, '_> {
    /// Any value like this one, as a column of one lane; none where no kernel computes with such a one.
    pub(super) fn anything_like(&mut self, held: &Held) -> Result<Option<Data>, &'static str> {
        self.more_parts(1)?;
        Ok(Some(match &held.what {
            What::Value => match self.zero(held.step.expect("a value has a step")) {
                Scalar::Int(x) => Data::Int(vec![x].into()),
                Scalar::Float(x) => Data::Float(vec![x].into()),
                Scalar::Bool(x) => Data::Bool(vec![x].into()),
            },
            What::Keyword => return self.anything(&Declared::Keyword, 0),
            What::Record(of) => match self.all_like(&of.fields)? {
                Some(fields) => Data::record(&of.names, fields, 1),
                None => return Ok(None),
            },
            What::Case(of) => {
                let Some((case, payload)) = of.payloads.first() else {
                    return Ok(None);
                };
                match self.all_like(payload)? {
                    Some(payload) => Data::case(&of.names, *case, payload, 1),
                    None => return Ok(None),
                }
            }
            _ => return Ok(None),
        }))
    }

    pub(super) fn all_like(&mut self, held: &[Held]) -> Result<Option<Vec<Data>>, &'static str> {
        let each = held.iter().map(|held| self.anything_like(held).transpose());
        let each: Option<Result<Vec<Data>, _>> = each.collect();
        each.transpose()
    }
}

/// The numbers of these cases, as a kernel holds them.
pub(super) fn numbers_of(cases: &[usize]) -> Data {
    let numbers = cases.iter().map(|&case| match number_of(case) {
        Scalar::Int(case) => case,
        _ => unreachable!("the number of a case is an Int"),
    });
    Data::Int(numbers.collect())
}

fn at_a_place(raster: usize, at: &[usize]) -> Step {
    Step::Read(Read {
        raster,
        chosen: None,
        edge: Edge::Zero,
        at: at.iter().map(|&step| (step, false)).collect(),
    })
}

fn any_vector(of: Vector) -> Data {
    let component = match of.of_int {
        true => Data::Int(vec![0].into()),
        false => Data::Float(vec![0.0].into()),
    };
    Data::record(&of.names(), vec![component; of.count], 1)
}
