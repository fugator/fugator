//! What the names of `78-math` give that are made of other names and operators: the vectors of an angle, the
//! edges, `fbm` over its octaves, and the operators over colours.
//!
//! Each is written once, over what computes its steps ([`Steps`]): columns, lane by lane, or a kernel, in
//! which each step has a number. What is no finite number on the way stops the program where the value
//! needs it, although it may come back into the finite numbers: `(clamp x 0.0 1.0)` of infinity is 1.0.

use std::convert::Infallible;

use std::rc::Rc;

use super::held::{Held, What, number_of};
use super::kernel::{Builder, NO_KERNEL};
use super::library::noises;
use super::operators::apply;
use super::spatial;
use crate::column::{Column, Data, Names, finite_in_both};
use crate::draw;
use crate::kernel::{Scalar, Step};
use crate::library::{Head, NONE, Noise, SOME, Vector, names_of_an_option};
use crate::op::Op;
use crate::row::Row;

/// The least and the most octaves that count, and those of an `fbm` that does not say (MATH-39).
const OCTAVES: [i32; 2] = [1, 12];
const UNSAID: i32 = 5;
/// How much of each channel the eye takes for brightness (MATH-46).
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// What computes the steps of such a name.
pub(super) trait Steps {
    type Value: Clone;
    /// The reason to stop at a step.
    type Stop;

    fn literal(&mut self, value: Scalar) -> Result<Self::Value, Self::Stop>;

    /// What this operator or name gives.
    fn call(&mut self, op: Op, args: &[&Self::Value]) -> Result<Self::Value, Self::Stop>;

    /// The first one where the condition holds, else the second; the other one is not needed (IF-02).
    fn either(
        &mut self,
        condition: &Self::Value,
        a: &Self::Value,
        b: &Self::Value,
    ) -> Result<Self::Value, Self::Stop>;

    /// The noise at the place with these components (MATH-30).
    fn noise(&mut self, at: &[Self::Value], seed: &Self::Value) -> Result<Self::Value, Self::Stop>;

    /// The record or the vector with these names of these fields.
    fn record(
        &mut self,
        names: Rc<Names>,
        fields: Vec<Self::Value>,
    ) -> Result<Self::Value, Self::Stop>;

    /// The fields of a record or the components of a vector.
    fn parts(&self, of: &Self::Value) -> Vec<Self::Value>;

    /// A `Some` of this where the condition holds, else a `None`, which does not need it.
    fn option(
        &mut self,
        is_there: &Self::Value,
        of: &Self::Value,
    ) -> Result<Self::Value, Self::Stop>;

    /// `2·tan(fov/2)` for an angle in degrees, rounded once (CAM-11); any number for one of 0 or less, or of 180 or
    /// more.
    fn double_tangent(&mut self, fov: &Self::Value) -> Result<Self::Value, Self::Stop>;

    /// The `Int` that this is everywhere, where that is known.
    fn known(&self, of: &Self::Value) -> Option<i32>;

    /// The vector of these components.
    fn vector(&mut self, components: &[Self::Value]) -> Result<Self::Value, Self::Stop> {
        let of = Vector {
            of_int: false,
            count: components.len(),
        };
        self.record(of.names(), components.to_vec())
    }

    fn float(&mut self, x: f32) -> Result<Self::Value, Self::Stop> {
        self.literal(Scalar::Float(x))
    }

    fn int(&mut self, n: i32) -> Result<Self::Value, Self::Stop> {
        self.literal(Scalar::Int(n))
    }

    fn name(&mut self, head: Head, args: &[&Self::Value]) -> Result<Self::Value, Self::Stop> {
        self.call(Op::Library(head), args)
    }

    fn plus(&mut self, a: &Self::Value, b: &Self::Value) -> Result<Self::Value, Self::Stop> {
        self.call(Op::Add, &[a, b])
    }

    fn minus(&mut self, a: &Self::Value, b: &Self::Value) -> Result<Self::Value, Self::Stop> {
        self.call(Op::Subtract, &[a, b])
    }

    fn times(&mut self, a: &Self::Value, b: &Self::Value) -> Result<Self::Value, Self::Stop> {
        self.call(Op::Multiply, &[a, b])
    }

    fn over(&mut self, a: &Self::Value, b: &Self::Value) -> Result<Self::Value, Self::Stop> {
        self.call(Op::Divide, &[a, b])
    }

    /// `(clamp x lo hi)`.
    fn within(&mut self, x: &Self::Value, [lo, hi]: [f32; 2]) -> Result<Self::Value, Self::Stop> {
        let [lo, hi] = [self.float(lo)?, self.float(hi)?];
        self.name(Head::Clamp, &[x, &lo, &hi])
    }
}

/// What such a name gives over its arguments.
fn composed<S: Steps>(s: &mut S, head: Head, args: &[S::Value]) -> Result<S::Value, S::Stop> {
    match (head, args) {
        // MATH-20.
        (Head::UnitCircle, [u]) => {
            let tau = s.float(std::f32::consts::TAU)?;
            let angle = s.times(&tau, u)?;
            let components = [Head::Cos, Head::Sin].map(|head| s.name(head, &[&angle]));
            let [x, y] = components;
            s.vector(&[x?, y?])
        }
        // MATH-21.
        (Head::AngleOf, [v]) => {
            let v = s.parts(v);
            s.name(Head::Atan2, &[&v[1], &v[0]])
        }
        // MATH-23.
        (Head::Rotate, [v, angle]) => {
            let v = s.parts(v);
            let [cos, sin] = [Head::Cos, Head::Sin].map(|head| s.name(head, &[angle]));
            let (cos, sin) = (cos?, sin?);
            let (a, b) = (s.times(&v[0], &cos)?, s.times(&v[1], &sin)?);
            let x = s.minus(&a, &b)?;
            let (a, b) = (s.times(&v[0], &sin)?, s.times(&v[1], &cos)?);
            let y = s.plus(&a, &b)?;
            s.vector(&[x, y])
        }
        (Head::LimitLength, [v, most]) => limited(s, v, most),
        // MATH-26.
        (Head::NotEqual, [a, b]) => {
            let equal = s.call(Op::Equal, &[a, b])?;
            s.call(Op::Not, &[&equal])
        }
        (Head::Smoothstep, [a, b, x]) => smooth(s, [a, b], x),
        (Head::Step, [edge, x]) => stepped(s, edge, x),
        (Head::Noise { of, seed, octaves }, [place, options @ ..]) => {
            let place = s.parts(place);
            let none = s.int(0)?; // MATH-31
            let given = if seed { &options[0] } else { &none };
            match of {
                Noise::Two | Noise::Three => s.noise(&place, given),
                Noise::Sum => {
                    let octaves = octaves.then(|| &options[usize::from(seed)]);
                    in_octaves(s, &place, given, octaves)
                }
            }
        }
        // MATH-40.
        (Head::Fade, [c, k]) => {
            let share = s.within(k, [0.0, 1.0])?;
            s.times(&share, c)
        }
        (Head::ShiftHue, [c, k]) => turned(s, c, k),
        // MATH-46.
        (Head::Luma, [c]) => {
            let c = s.parts(c);
            let mut products = Vec::new();
            for (share, channel) in LUMA.into_iter().zip(&c) {
                let share = s.float(share)?;
                products.push(s.times(&share, channel)?);
            }
            let sum = s.plus(&products[0], &products[1])?;
            s.plus(&sum, &products[2])
        }
        (Head::GradientMap, [x, colours @ ..]) => between(s, x, colours),
        _ => spatial::of_poses(s, head, args),
    }
}

/// `limit-length` (MATH-24, MATH-25).
fn limited<S: Steps>(s: &mut S, v: &S::Value, most: &S::Value) -> Result<S::Value, S::Stop> {
    let none = s.float(0.0)?;
    let is_below = s.call(Op::Less, &[most, &none])?;
    let most = s.either(&is_below, &none, most)?;
    let length = s.name(Head::Length, &[v])?;
    let is_longer = s.name(Head::Greater, &[&length, &most])?;
    let direction = s.over(v, &length)?;
    let shorter = s.times(&direction, &most)?;
    s.either(&is_longer, &shorter, v)
}

/// `step` (MATH-29).
fn stepped<S: Steps>(s: &mut S, edge: &S::Value, x: &S::Value) -> Result<S::Value, S::Stop> {
    let is_there = s.name(Head::AtMost, &[edge, x])?;
    let [one, none] = [s.float(1.0)?, s.float(0.0)?];
    s.either(&is_there, &one, &none)
}

/// `smoothstep` (MATH-27), which is `step` where the two edges are equal (MATH-28).
fn smooth<S: Steps>(s: &mut S, [a, b]: [&S::Value; 2], x: &S::Value) -> Result<S::Value, S::Stop> {
    let is_one_edge = s.call(Op::Equal, &[a, b])?;
    let sharp = stepped(s, a, x)?;
    let (from, wide) = (s.minus(x, a)?, s.minus(b, a)?);
    let t = s.over(&from, &wide)?;
    let t = s.within(&t, [0.0, 1.0])?;
    let [two, three] = [s.float(2.0)?, s.float(3.0)?];
    let square = s.times(&t, &t)?;
    let twice = s.times(&two, &t)?;
    let rest = s.minus(&three, &twice)?;
    let soft = s.times(&square, &rest)?;
    s.either(&is_one_edge, &sharp, &soft)
}

/// `fbm` (MATH-38, MATH-39): each octave has twice the frequency of the one before, half its strength and a
/// seed of its own.
fn in_octaves<S: Steps>(
    s: &mut S,
    place: &[S::Value],
    seed: &S::Value,
    octaves: Option<&S::Value>,
) -> Result<S::Value, S::Stop> {
    let [least, most] = OCTAVES;
    let count = octaves.map_or(Some(UNSAID), |octaves| s.known(octaves));
    let mut sum = s.noise(place, seed)?;
    let mut strength = s.float(1.0)?;
    let (mut scale, mut share, mut whole) = (1.0, 1.0, 1.0);
    for k in 1..count.map_or(most, |count| count.clamp(least, most)) {
        scale *= 2.0;
        share *= 0.5;
        whole += share;
        let factor = s.float(scale)?;
        let mut at = Vec::new();
        for component in place {
            at.push(s.times(component, &factor)?);
        }
        let number = s.int(k)?;
        let seed = s.plus(seed, &number)?;
        let noise = s.noise(&at, &seed)?;
        let factor = s.float(share)?;
        let term = s.times(&factor, &noise)?;
        let (next, so_strong) = (s.plus(&sum, &term)?, s.float(whole)?);
        (sum, strength) = match octaves.filter(|_| count.is_none()) {
            None => (next, so_strong),
            Some(octaves) => {
                let counts = s.call(Op::Less, &[&number, octaves])?;
                (
                    s.either(&counts, &next, &sum)?,
                    s.either(&counts, &so_strong, &strength)?,
                )
            }
        };
    }
    let mean = s.over(&sum, &strength)?;
    s.within(&mean, [-1.0, 1.0])
}

/// `shift-hue`: the hue in the hexagon of the model HSV (MATH-41 to MATH-45).
fn turned<S: Steps>(s: &mut S, c: &S::Value, k: &S::Value) -> Result<S::Value, S::Stop> {
    let channels = s.parts(c);
    let [r, g, b, a] = &channels[..] else {
        unreachable!("a colour has four channels")
    };
    let [none, one, two, four, six] = [0.0, 1.0, 2.0, 4.0, 6.0].map(|x| s.float(x));
    let (none, one, two, four, six) = (none?, one?, two?, four?, six?);
    // MATH-42.
    let larger = s.name(Head::Max, &[r, g])?;
    let top = s.name(Head::Max, &[&larger, b])?;
    let smaller = s.name(Head::Min, &[r, g])?;
    let bottom = s.name(Head::Min, &[&smaller, b])?;
    let spread = s.minus(&top, &bottom)?;
    let is_grey = s.call(Op::Equal, &[&spread, &none])?;
    // MATH-43.
    let side = |s: &mut S, from: &S::Value, to: &S::Value| {
        let between = s.minus(from, to)?;
        s.over(&between, &spread)
    };
    let red = side(s, g, b)?;
    let is_below = s.call(Op::Less, &[&red, &none])?;
    let around = s.plus(&red, &six)?;
    let red = s.either(&is_below, &around, &red)?;
    let green = side(s, b, r)?;
    let green = s.plus(&green, &two)?;
    let blue = side(s, r, g)?;
    let blue = s.plus(&blue, &four)?;
    let is_red = s.call(Op::Equal, &[&top, r])?;
    let is_green = s.call(Op::Equal, &[&top, g])?;
    let hue = s.either(&is_green, &green, &blue)?;
    let hue = s.either(&is_red, &red, &hue)?;
    // MATH-44.
    let part = s.name(Head::Fract, &[k])?;
    let way = s.times(&six, &part)?;
    let hue = s.plus(&hue, &way)?;
    let hue = once_around(s, &hue, &six)?;
    // MATH-45.
    let mut turned = Vec::new();
    for number in [5.0, 3.0, 1.0] {
        let number = s.float(number)?;
        let q = s.plus(&number, &hue)?;
        let q = once_around(s, &q, &six)?;
        let back = s.minus(&four, &q)?;
        let share = s.name(Head::Min, &[&q, &back])?;
        let share = s.name(Head::Clamp, &[&share, &none, &one])?;
        let away = s.times(&spread, &share)?;
        turned.push(s.minus(&top, &away)?);
    }
    turned.push(a.clone());
    let turned = s.vector(&turned)?;
    s.either(&is_grey, c, &turned)
}

/// Less six where it is that or more.
fn once_around<S: Steps>(s: &mut S, x: &S::Value, six: &S::Value) -> Result<S::Value, S::Stop> {
    let is_beyond = s.name(Head::AtLeast, &[x, six])?;
    let back = s.minus(x, six)?;
    s.either(&is_beyond, &back, x)
}

/// `gradient-map` (MATH-47, MATH-48).
fn between<S: Steps>(s: &mut S, x: &S::Value, colours: &[S::Value]) -> Result<S::Value, S::Stop> {
    let spans = colours.len() - 1;
    let count = s.float(spans as f32)?;
    let x = s.within(x, [0.0, 1.0])?;
    let at = s.times(&x, &count)?;
    let span = s.name(Head::FloorInt, &[&at])?;
    let last = s.int(spans as i32 - 1)?;
    let span = s.name(Head::Min, &[&span, &last])?;
    let mut ends = [colours[0].clone(), colours[1].clone()];
    for k in 1..spans {
        let number = s.int(k as i32)?;
        let is_there = s.name(Head::AtMost, &[&number, &span])?;
        for (end, colour) in ends.iter_mut().zip(&colours[k..]) {
            *end = s.either(&is_there, colour, end)?;
        }
    }
    let begins = s.name(Head::Float, &[&span])?;
    let share = s.minus(&at, &begins)?;
    s.name(Head::Lerp, &[&ends[0], &ends[1], &share])
}

/// Columns of so many lanes, of which those compute that are `true` here.
pub(super) struct Lanes<'l>(pub(super) &'l [bool]);

impl Lanes<'_> {
    /// Where one of these left the finite numbers, so does what is made of them.
    fn behind(mut of: Column, args: &[&Column]) -> Column {
        for arg in args {
            of.finite = finite_in_both(of.finite.as_ref(), arg.finite.as_ref());
        }
        of
    }
}

impl Steps for Lanes<'_> {
    type Value = Column;
    type Stop = Infallible;

    fn literal(&mut self, value: Scalar) -> Result<Column, Infallible> {
        let lanes = self.0.len();
        let data = match value {
            Scalar::Int(x) => Data::Int(Row::all(x, lanes)),
            Scalar::Float(x) => Data::Float(Row::all(x, lanes)),
            Scalar::Bool(x) => Data::Bool(Row::all(x, lanes)),
        };
        Ok(Column::new(data, self.0))
    }

    fn call(&mut self, op: Op, args: &[&Column]) -> Result<Column, Infallible> {
        Ok(Lanes::behind(apply(op, args, self.0.into()), args))
    }

    fn either(&mut self, condition: &Column, a: &Column, b: &Column) -> Result<Column, Infallible> {
        let Data::Bool(holds) = &condition.data else {
            unreachable!("a condition is a Bool")
        };
        let mut chosen = Column::select(holds, Some(a), Some(b), self.0);
        let is_finite = |of: &Column, lane: usize| of.finite.as_ref().is_none_or(|of| of[lane]);
        if a.finite.is_some() || b.finite.is_some() {
            let of_the_side = holds.iter().enumerate();
            let of_the_side =
                of_the_side.map(|(lane, &holds)| is_finite(if holds { a } else { b }, lane));
            chosen.finite = Some(of_the_side.collect());
        } else {
            chosen.finite = None;
        }
        Ok(Lanes::behind(chosen, &[condition]))
    }

    fn noise(&mut self, at: &[Column], seed: &Column) -> Result<Column, Infallible> {
        let at: Vec<&Column> = at.iter().collect();
        let values = Column::new(Data::Float(noises(&at, seed)), self.0);
        Ok(Lanes::behind(Lanes::behind(values, &at), &[seed]))
    }

    fn record(&mut self, names: Rc<Names>, fields: Vec<Column>) -> Result<Column, Infallible> {
        let data = fields.iter().map(|field| field.data.clone()).collect();
        let record = Data::record(&names, data, self.0.len());
        let fields: Vec<&Column> = fields.iter().collect();
        Ok(Lanes::behind(Column::new(record, self.0.to_vec()), &fields))
    }

    fn option(&mut self, is_there: &Column, of: &Column) -> Result<Column, Infallible> {
        let Data::Bool(holds) = &is_there.data else {
            unreachable!("a condition is a Bool")
        };
        let case = holds.iter().map(|&holds| if holds { SOME } else { NONE });
        let payloads = vec![(SOME, vec![of.data.clone()]), (NONE, Vec::new())];
        let names = Rc::new(names_of_an_option());
        let data = Data::of_cases(&names, case.collect(), payloads);
        let mut option = Column::new(data, self.0.to_vec());
        option.finite = of.finite.as_ref().map(|finite| {
            let lanes = holds.iter().zip(&**finite);
            lanes.map(|(&holds, &finite)| !holds || finite).collect()
        });
        Ok(Lanes::behind(option, &[is_there]))
    }

    fn double_tangent(&mut self, fov: &Column) -> Result<Column, Infallible> {
        let Data::Float(angles) = &fov.data else {
            unreachable!("an angle is a Float")
        };
        let of_each = angles.iter().map(|&fov| match fov > 0.0 && fov < 180.0 {
            true => draw::double_tangent(fov),
            false => 0.0,
        });
        let data = Data::Float(of_each.collect());
        Ok(Lanes::behind(Column::new(data, self.0.to_vec()), &[fov]))
    }

    fn parts(&self, of: &Column) -> Vec<Column> {
        let fields = of.data.fields().iter();
        let part = |data: &Data| Column {
            data: data.clone(),
            ..of.clone()
        };
        fields.map(part).collect()
    }

    fn known(&self, of: &Column) -> Option<i32> {
        match &of.data {
            Data::Int(of) => {
                let first = *of.first()?;
                of.iter().all(|&n| n == first).then_some(first)
            }
            _ => None,
        }
    }
}

/// What such a name gives, lane by lane; a lane that does not compute keeps a value of no meaning.
pub(super) fn over_lanes(head: Head, args: &[&Column], active: &[bool]) -> Column {
    let args: Vec<Column> = args.iter().map(|&arg| arg.clone()).collect();
    let Ok(column) = composed(&mut Lanes(active), head, &args);
    column
}

impl Steps for Builder<'_, '_, '_, '_> {
    type Value = Held;
    type Stop = &'static str;

    fn literal(&mut self, value: Scalar) -> Result<Held, &'static str> {
        self.value(Step::Literal(value))
    }

    fn call(&mut self, op: Op, args: &[&Held]) -> Result<Held, &'static str> {
        let args: Vec<Held> = args.iter().map(|&arg| arg.clone()).collect();
        self.operator(op, &args)
    }

    fn either(&mut self, condition: &Held, a: &Held, b: &Held) -> Result<Held, &'static str> {
        let condition = self.number(condition)?;
        Builder::either(self, condition, a, b)
    }

    fn noise(&mut self, at: &[Held], seed: &Held) -> Result<Held, &'static str> {
        let at = at.iter().map(|component| self.number(component));
        let at = at.collect::<Result<Vec<usize>, _>>()?;
        let seed = self.number(seed)?;
        self.value(Step::Noise(at, seed))
    }

    fn record(&mut self, names: Rc<Names>, fields: Vec<Held>) -> Result<Held, &'static str> {
        Builder::record(self, names, fields)
    }

    fn option(&mut self, is_there: &Held, of: &Held) -> Result<Held, &'static str> {
        let is_there = self.number(is_there)?;
        let names = &self.walk.scoped.types[self.walk.scoped.option].names;
        // What was computed on the way to the value counts only in the `Some`.
        let [some, none] = [(SOME, vec![of.clone()]), (NONE, Vec::new())].map(|(case, payload)| {
            let number = self.push(Step::Literal(number_of(case)))?;
            self.case(names, number, vec![(case, payload)])
        });
        Builder::either(self, is_there, &some?, &none?)
    }

    /// No kernel has the angle of a camera.
    fn double_tangent(&mut self, _: &Held) -> Result<Held, &'static str> {
        Err(NO_KERNEL)
    }

    fn parts(&self, of: &Held) -> Vec<Held> {
        match &of.what {
            What::Record(of) => of.fields.clone(),
            _ => unreachable!("the checker gives these names vectors"),
        }
    }

    fn known(&self, of: &Held) -> Option<i32> {
        match self.steps.get(of.step?)? {
            Step::Literal(Scalar::Int(n)) => Some(*n),
            _ => None,
        }
    }
}

impl Builder<'_, '_, '_, '_> {
    /// What such a name gives in a kernel.
    pub(super) fn composed(&mut self, head: Head, args: &[Held]) -> Result<Held, &'static str> {
        // A field of a pose may hang on what is not computed yet.
        for arg in args {
            if self.leaves(arg)?.is_none() {
                return Ok(What::Unknown.into());
            }
        }
        composed(self, head, args)
    }
}
