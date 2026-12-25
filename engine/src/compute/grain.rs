//! `paper-grain` (`78-math`, MATH-49 to MATH-51): each texel of a picture in colour darker by a noise of its
//! place, like paper that takes the colour thinner in its valleys.
//!
//! The places of the noise are quotients that are rounded once, so the CPU computes them, for each column of
//! the picture and for each row; a kernel reads them.

use std::ops::Range;
use std::rc::Rc;

use super::Walk;
use super::composed::{Lanes, Steps};
use super::held::Held;
use super::kernel::Builder;
use super::lifted::Texel;
use super::outside::Shape;
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Extent, Raster};
use crate::kernel::{Field, Read, Scalar, Step};
use crate::noise::noise;
use crate::reading::Edge;
use crate::row::Row;

/// How many of the noises lie above one another where the call does not say it (MATH-51).
const UNSAID: f32 = 400.0;
/// The seed of the noise (MATH-50).
const SEED: i32 = 0;

impl Walk<'_, '_, '_> {
    pub(super) fn compute_grain(
        &mut self,
        instance: usize,
        (picture, strength, scale): (usize, usize, Option<usize>),
        active: &[bool],
    ) -> Result<Column, &'static str> {
        let args = [picture, strength].map(|k| self.computed((instance, k)).clone());
        let scales = match scale.map(|k| &self.computed((instance, k)).data) {
            None => Row::all(UNSAID, active.len()),
            Some(Data::Float(scales)) => scales.clone(),
            Some(_) => unreachable!("the checker gives a scale the type Float"),
        };
        let mut rasters = vec![Raster::none(); active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let size = self.common_size([&args[0]].into_iter(), lane)?;
            let places = places(size, scales[lane]).ok_or(NON_FINITE)?;
            rasters[lane] = self.raster_over(&Texel::Grain(places), &[&args[0], &args[1]], lane)?;
        }
        Ok(Column::new(Data::Raster(rasters), active.to_vec()))
    }
}

/// Where the noise lies in each column and in each row of a picture of this size (MATH-51); none where a
/// place is no finite number.
fn places(size: Extent, scale: f32) -> Option<[Raster; 2]> {
    let &[wide, high] = size.sides() else {
        unreachable!("a picture has two sides")
    };
    let of = |side: u32| {
        // The product has at most 50 bits, so the quotient is the only step here that rounds, and between a
        // quotient of so many bits and the middle of two Float there is more than its error.
        let place = |k: u32| {
            let twice = f64::from(scale) * f64::from(2 * k + 1);
            (twice / (2.0 * f64::from(high))) as f32
        };
        let places: Row<f32> = (0..side).map(place).collect();
        let is_finite = places.iter().all(|place| place.is_finite());
        is_finite.then(|| Raster::new(Extent::of(&[side, 1]), Rc::new(Data::Float(places))))
    };
    Some([of(wide)?, of(high)?])
}

/// The noise of these texels of the picture.
pub(super) fn noises(places: &[Raster; 2], texels: Range<usize>) -> Row<f32> {
    let [columns, rows] = places.each_ref().map(|places| match places.texels() {
        Data::Float(places) => &places[..],
        _ => unreachable!("a place is a Float"),
    });
    let place = |k: usize| [columns[k % columns.len()], rows[k / columns.len()]];
    texels.map(|k| noise(place(k), SEED)).collect()
}

/// What it gives for each of these texels, with these noises.
pub(super) fn over_lanes(args: &[&Column], noises: Row<f32>) -> Column {
    let active = vec![true; noises.len()];
    let noise = Column::new(Data::Float(noises), active.clone());
    let Ok(column) = darker(&mut Lanes(&active), args[0], args[1], &noise);
    column
}

/// The texel with less of its colour: `(- 1.0 (* (clamp k 0.0 1.0) (* 0.5 (- 1.0 g))))` of it (MATH-50).
fn darker<S: Steps>(
    s: &mut S,
    texel: &S::Value,
    strength: &S::Value,
    noise: &S::Value,
) -> Result<S::Value, S::Stop> {
    let [half, one] = [s.float(0.5)?, s.float(1.0)?];
    let strength = s.within(strength, [0.0, 1.0])?;
    let valley = s.minus(&one, noise)?;
    let valley = s.times(&half, &valley)?;
    let less = s.times(&strength, &valley)?;
    let factor = s.minus(&one, &less)?;
    let mut channels = s.parts(texel);
    for channel in &mut channels[..3] {
        *channel = s.times(channel, &factor)?;
    }
    s.vector(&channels)
}

impl Builder<'_, '_, '_, '_> {
    /// What it gives in a kernel for a texel, whose arguments these are.
    pub(super) fn grained(
        &mut self,
        args: &[Held],
        places: &[Raster; 2],
    ) -> Result<Held, &'static str> {
        let first = self.push(Step::Literal(Scalar::Int(0)))?;
        let mut at = Vec::new();
        for (direction, places) in places.iter().enumerate() {
            let along = self.push(Step::Place(Field::Px, direction))?;
            let image = self.image(places.clone())?;
            let Shape::Value(raster) = *self.images[image].shape else {
                unreachable!("a place is one Float")
            };
            at.push(self.push(Step::Read(Read {
                raster,
                edge: Edge::Clamp,
                at: vec![(along, false), (first, false)],
            }))?);
        }
        let seed = self.push(Step::Literal(Scalar::Int(SEED)))?;
        let noise = self.value(Step::Noise(at, seed))?;
        let held = darker(self, &args[0], &args[1], &noise)?;
        self.with(held, args.iter().filter_map(|arg| arg.step))
    }
}
