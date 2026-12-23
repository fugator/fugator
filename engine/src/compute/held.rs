//! What a node of a GPU body gives while its kernel is built ([`super::kernel`]): the step of a value,
//! or a record, a value of an enum or a vector whose parts are such steps. A kernel has steps only
//! for numbers and `Bool`; that a value is made of others, only the text of the program says, the
//! same for all texels. So an `if` over two records is one over each of their fields.

use std::rc::Rc;

use super::kernel::{Builder, Callee, NO_KERNEL};
use super::loops::List;
use super::{DEEPEST_VALUE, LARGE_VALUES, MOST_IN_A_VALUE};
use crate::column::{Data, Names};
use crate::kernel::{Field, Scalar, Step};
use crate::library::{Head, Vector};
use crate::op::Op;

/// What a node gives.
#[derive(Clone)]
pub(super) struct Held {
    pub(super) what: What,
    /// The step of its value. For what no step gives, a step with all that is computed on the way
    /// there, such as the other arguments of the call that gave it.
    pub(super) step: Option<usize>,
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
    Record(Rc<Record>),
    /// A value of an enum.
    Case(Rc<Case>),
    /// A raster from outside, by its number.
    Raster(usize),
    /// One of two rasters, or of two values that no kernel computes with: the first one where this
    /// step holds.
    Either(usize, Rc<[Held; 2]>),
    Function(Callee),
    /// A list, or a `Seq`: how each of its elements is computed.
    List(Rc<List>),
    /// What no kernel computes with and all texels have alike, such as a time or a size: a column of
    /// one lane. The CPU computes what comes of it.
    Same(Rc<Data>),
    /// Something else that no kernel computes with.
    Other,
    /// Something from outside that is not computed yet, or that hangs on it.
    Unknown,
}

/// A record or a vector with its fields.
pub(super) struct Record {
    pub(super) names: Rc<Names>,
    pub(super) fields: Vec<Held>,
    extent: Extent,
}

/// A value of an enum: the step of the number of its case, and for each case that it can have, by
/// its number, the payload. In a texel of another case that has no meaning.
pub(super) struct Case {
    pub(super) case: usize,
    pub(super) payloads: Vec<(usize, Vec<Held>)>,
    extent: Extent,
}

impl Case {
    /// The payloads lie by the numbers of their cases, however the value comes about: so two of one type
    /// with the same cases have their leaves in one order, such as the value so far of a loop and the
    /// next one.
    fn of(case: usize, mut payloads: Vec<(usize, Vec<Held>)>) -> Result<What, &'static str> {
        payloads.sort_by_key(|&(case, _)| case);
        let extent = Extent::around(payloads.iter().flat_map(|(_, payload)| payload))?;
        Ok(What::Case(Rc::new(Self {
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

impl Held {
    /// A value that no kernel computes with and all texels have alike.
    pub(super) fn the_same(data: Data) -> Held {
        What::Same(Rc::new(data)).into()
    }

    pub(super) fn of_step(step: usize) -> Held {
        Held {
            what: What::Value,
            step: Some(step),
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

    /// Itself, or one of those between which it is chosen; they are of one kind.
    fn one(&self) -> &Held {
        let mut one = self;
        while let What::Either(_, two) = &one.what {
            one = &two[0];
        }
        one
    }
}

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
                What::Place(_) => {}
                What::Unknown => return Ok(None),
                _ => return Err(NO_KERNEL),
            }
        }
        Ok(Some(leaves))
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
                What::Record(Rc::new(Record {
                    names: Rc::clone(&of.names),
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
                What::Case(Rc::new(Case {
                    case,
                    payloads,
                    extent: of.extent,
                }))
            }
            what => what.clone(),
        };
        Ok(what.into())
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
                    names: Rc::clone(&a.names),
                    fields,
                    extent,
                };
                (What::Record(Rc::new(record)), changed)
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
                (Case::of(a.case, payloads)?, changed)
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
                        | Step::Side(..)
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
        names: Rc<Names>,
        fields: Vec<Held>,
    ) -> Result<Held, &'static str> {
        self.more_parts(fields.len())?;
        let steps: Vec<usize> = fields.iter().filter_map(|field| field.step).collect();
        let extent = Extent::around(fields.iter())?;
        let of = What::Record(Rc::new(Record {
            names,
            fields,
            extent,
        }));
        self.with(of.into(), steps)
    }

    /// A value of an enum whose case this step says, with these payloads.
    pub(super) fn case(
        &mut self,
        case: usize,
        payloads: Vec<(usize, Vec<Held>)>,
    ) -> Result<Held, &'static str> {
        let parts = payloads.iter().flat_map(|(_, payload)| payload);
        self.more_parts(parts.clone().count())?;
        let steps: Vec<usize> = parts.filter_map(|part| part.step).collect();
        let of = Case::of(case, payloads)?;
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
                What::Unknown => return Ok(held),
                _ => return Err(NO_KERNEL),
            };
            held = self.with(field, held.step)?;
            path = rest;
        }
        Ok(held)
    }

    fn vector_of_a_place(&mut self, field: Field, count: usize) -> Result<Held, &'static str> {
        let of_int = field != Field::Uv;
        let steps = (0..count).map(|direction| self.value(Step::Place(field, direction)));
        let steps: Result<_, _> = steps.collect();
        self.record(Vector { of_int, count }.names(), steps?)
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
                What::Record(Rc::new(Record {
                    names: Rc::clone(&x.names),
                    fields,
                    extent: x.extent,
                }))
            }
            (What::Case(x), What::Case(y)) => self.either_case(condition, x, y)?,
            _ if a.is_a_raster() && b.is_a_raster() => {
                What::Either(condition, Rc::new([a.clone(), b.clone()]))
            }
            (What::List(x), What::List(y)) => self.either_list(condition, x, y)?,
            // Whether they are equal in this tick is no question here: the kernel would hang on it.
            (What::Same(x), What::Same(y)) if Rc::ptr_eq(x, y) => a.what.clone(),
            _ if a.is_the_same() && b.is_the_same() => {
                What::Either(condition, Rc::new([a.clone(), b.clone()]))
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
        Case::of(case, payloads)
    }

    /// Whether two values are equal: numbers, `Bool` and keywords by themselves, two values of an
    /// enum in one case with equal payloads (IFACE-01), two of a record field by field (IFACE-14).
    pub(super) fn equal(&mut self, a: &Held, b: &Held) -> Result<Held, &'static str> {
        let equal = self.equal_step(a, b)?;
        self.with(Held::of_step(equal), a.step.into_iter().chain(b.step))
    }

    fn equal_step(&mut self, a: &Held, b: &Held) -> Result<usize, &'static str> {
        self.more_parts(1)?;
        match (&a.what, &b.what) {
            (What::Unknown, _) | (_, What::Unknown) => Ok(0),
            (What::Value, What::Value) | (What::Keyword, What::Keyword) => {
                let [a, b] = [a, b].map(|of| of.step.expect("a value has a step"));
                self.push(Step::Call(Op::Equal, vec![a, b]))
            }
            _ if a.is_the_same() && b.is_the_same() => {
                let of = [a.clone(), b.clone()];
                let equal =
                    self.computed_before(&of, &mut |_, of| Ok(Data::Bool(of[0].equal(of[1], 1))))?;
                self.number(&equal)
            }
            (What::Record(a), What::Record(b)) => self.all_equal(&a.fields, &b.fields),
            (What::Case(a), What::Case(b)) => {
                let mut all = vec![self.push(Step::Call(Op::Equal, vec![a.case, b.case]))?];
                for (of, payload) in &a.payloads {
                    if let Some(other) = b.payload(*of)
                        && !payload.is_empty()
                    {
                        let here = self.is_the_case(a.case, *of)?;
                        let equal = self.all_equal(payload, other)?;
                        let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
                        all.push(self.push(Step::If(here, equal, holds))?);
                    }
                }
                self.all(all)
            }
            _ => Err(NO_KERNEL),
        }
    }

    fn all_equal(&mut self, a: &[Held], b: &[Held]) -> Result<usize, &'static str> {
        let parts = a.iter().zip(b);
        let parts = parts.map(|(a, b)| self.equal_step(a, b));
        let parts = parts.collect::<Result<_, _>>()?;
        self.all(parts)
    }

    /// Whether the step gives the number of this case.
    pub(super) fn is_the_case(&mut self, step: usize, case: usize) -> Result<usize, &'static str> {
        let case = self.push(Step::Literal(number_of(case)))?;
        self.push(Step::Call(Op::Equal, vec![step, case]))
    }

    /// Whether all of these steps hold.
    pub(super) fn all(&mut self, mut steps: Vec<usize>) -> Result<usize, &'static str> {
        match steps.len() {
            0 => self.push(Step::Literal(Scalar::Bool(true))),
            1 => Ok(steps.remove(0)),
            _ => {
                let mut all = steps.remove(0);
                for step in steps {
                    all = self.push(Step::Call(Op::Library(Head::And), vec![all, step]))?;
                }
                Ok(all)
            }
        }
    }
}

/// The number of a case, or of a keyword, as a kernel holds it.
pub(super) fn number_of(of: usize) -> Scalar {
    Scalar::Int(i32::try_from(of).expect("a program has fewer nodes than an Int counts"))
}
