//! Rasters (`67-rasters`): the sizes that `rel` and `vox` give, and the texels that a `generate`
//! computes, in an instance of its delegate with a lane for each texel (RASTER-09). Where a device
//! computes them, it gets the delegate as a kernel instead.

use std::rc::Rc;

use super::cells::Key;
use super::kernel::Built;
use super::{Task, Walk, put};
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Extent, Place, Raster};
use crate::kernel::{Field, Refusal};
use crate::{Size, Texels};

/// The reason to stop at a size with a side, or a raster with texels, beyond what the engine counts.
const LARGE: &str = "larger sizes than the engine counts";

/// The largest side of a size of reference that a `Float` holds exactly, and so does every
/// smaller one.
const MOST_IN_A_FLOAT: u32 = 1 << 24;

impl Walk<'_, '_> {
    /// The size that `(rel k)` or `(vox x y z)` gives begins once its arguments are computed.
    pub(super) fn begin_size(
        &mut self,
        at: Key,
        sides: &[usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        if sides
            .iter()
            .any(|&side| !self.has((instance, side), active))
        {
            return Ok(false);
        }
        let columns = sides.iter().map(|&side| self.computed((instance, side)));
        let columns: Vec<&Data> = columns.map(|column| &column.data).collect();
        let mut extents = vec![Extent::default(); active.len()];
        for (lane, _) in active.iter().enumerate().filter(|&(_, &a)| a) {
            extents[lane] = match columns[..] {
                [Data::Float(k)] => self.of_reference(k[lane])?,
                [Data::Int(x), Data::Int(y), Data::Int(z)] => {
                    // RASTER-20: a side under 1 counts as 1.
                    let side = |of: &[i32]| u32::try_from(of[lane]).map_or(1, |n| n.max(1));
                    Extent::of(&[side(x), side(y), side(z)])
                }
                _ => unreachable!("the checker gives a size its sides"),
            };
        }
        put(self.extents.entry(at).or_default(), &extents, active);
        Ok(true)
    }

    /// RASTER-18: the size of reference times `k` in each direction, computed in binary32, rounded
    /// down, at least 1.
    fn of_reference(&self, k: f32) -> Result<Extent, &'static str> {
        let Size::Of(width, height) = self.size else {
            unreachable!("without a size of reference it is an error (RASTER-17)")
        };
        let mut sides = [0; 2];
        for (side, of) in sides.iter_mut().zip([width, height]) {
            if of > MOST_IN_A_FLOAT {
                return Err(LARGE);
            }
            let product = of as f32 * k;
            if !product.is_finite() {
                return Err(NON_FINITE);
            }
            let down = product.floor().max(1.0);
            if down >= u32::MAX as f32 {
                return Err(LARGE);
            }
            *side = down as u32;
        }
        Ok(Extent::of(&sides))
    }

    pub(super) fn compute_size(&self, at: Key, active: Vec<bool>) -> Column {
        Column::new(Data::Size(self.extents[&at].clone()), active)
    }
}

/// How many texels a raster has at most: more than one of 7680 × 4320.
const MOST_TEXELS: usize = 1 << 25;

/// How many texels the rasters of a tick have at most together: rasters computed for the texels of
/// others are held at once.
const MOST_IN_A_TICK: usize = 1 << 27;

/// How many texels are computed at once. What a delegate computes on the way to them is gone before
/// the next ones, so that a large raster takes no more memory than its texels.
const AT_ONCE: usize = 1 << 10;

/// What a `generate` has computed so far.
#[derive(Default)]
pub(super) struct Generated {
    /// The raster of each lane, once it is computed.
    rasters: Vec<Option<Raster>>,
    /// The raster it computes.
    current: Option<Current>,
    /// What the kernel for a device needs from outside, as far as it is not computed yet.
    outside: Vec<Task>,
}

struct Current {
    lane: usize,
    size: Extent,
    /// The texels so far, none before the first ones.
    texels: Option<Data>,
    /// The instance that computes the next ones, and how many.
    delegate: usize,
    lanes: usize,
}

impl Walk<'_, '_> {
    /// A `generate` computes its rasters one after another, each in parts (RASTER-09). It has begun
    /// once all of them are there.
    pub(super) fn begin_generate(
        &mut self,
        at: Key,
        size: usize,
        delegate: usize,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        if !self.has((instance, size), active) || !self.has((instance, delegate), active) {
            return Ok(false);
        }
        let mut generated = match self.generated.remove(&at) {
            Some(generated) => generated,
            None => {
                self.enough_memory((instance, size), active)?;
                Generated::default()
            }
        };
        generated.rasters.resize(active.len(), None);
        if self.device.is_some() {
            let done = self.on_the_device((instance, size), delegate, active, &mut generated)?;
            self.generated.insert(at, generated);
            return Ok(done);
        }
        if let Some(mut current) = generated.current.take() {
            let part = self.computed(self.result_of(current.delegate)).data.clone();
            self.forget(current.delegate);
            match &mut current.texels {
                Some(texels) => texels.append(part),
                None => current.texels = Some(part),
            }
            generated.current = self.next_part(at, delegate, current, &mut generated.rasters)?;
        }
        while generated.current.is_none() {
            let mut lanes = active.iter().zip(&generated.rasters);
            let Some(lane) = lanes.position(|(&a, raster)| a && raster.is_none()) else {
                break;
            };
            let Data::Size(sizes) = &self.computed((instance, size)).data else {
                unreachable!("the checker gives a generate its size")
            };
            let current = Current {
                lane,
                size: sizes[lane],
                texels: None,
                delegate: 0,
                lanes: 0,
            };
            generated.current = self.next_part(at, delegate, current, &mut generated.rasters)?;
        }
        let done = generated.current.is_none();
        self.generated.insert(at, generated);
        Ok(done)
    }

    /// Computes the rasters on the device, or finds out which expressions outside the delegate must
    /// be computed before.
    fn on_the_device(
        &mut self,
        size: Key,
        delegate: usize,
        active: &[bool],
        generated: &mut Generated,
    ) -> Result<bool, &'static str> {
        generated.outside.clear();
        let Data::Size(sizes) = &self.computed(size).data else {
            unreachable!("the checker gives a generate its size")
        };
        let Data::Function(functions) = &self.computed((size.0, delegate)).data else {
            unreachable!("the checker gives a generate its delegate")
        };
        let lanes = (0..active.len()).filter(|&lane| active[lane]);
        let lanes = lanes.filter(|&lane| generated.rasters[lane].is_none());
        let lanes: Vec<_> = lanes
            .map(|lane| (lane, sizes[lane], functions[lane]))
            .collect();
        for (lane, size, function) in lanes {
            let (kernel, outside) = match self.kernel(function)? {
                Built::Needs(tasks) => {
                    generated.outside = tasks;
                    return Ok(false);
                }
                Built::Kernel(kernel, outside) => (kernel, outside),
            };
            self.count(size)?;
            let device = self.device.as_mut().expect("there is one");
            let texels = device.texels(&kernel, size.sides(), &outside);
            let texels = texels.map_err(|refusal| match refusal {
                Refusal::NotFinite => NON_FINITE,
                Refusal::TooLarge => LARGE,
            });
            let texels = Rc::new(match texels? {
                Texels::Int(texels) => Data::Int(texels),
                Texels::Float(texels) => Data::Float(texels),
                Texels::Bool(texels) => Data::Bool(texels),
            });
            generated.rasters[lane] = Some(Raster { size, texels });
        }
        Ok(true)
    }

    /// Counts the texels of a raster that is computed next.
    fn count(&mut self, size: Extent) -> Result<(), &'static str> {
        let texels = size.texels();
        if texels > MOST_TEXELS as u128 {
            return Err(LARGE);
        }
        self.texels += texels as usize;
        if self.texels > MOST_IN_A_TICK {
            return Err(LARGE);
        }
        Ok(())
    }

    /// Whether the rasters of all lanes have room beside those before them, asked before the first
    /// of them is computed.
    fn enough_memory(&self, size: Key, active: &[bool]) -> Result<(), &'static str> {
        let Data::Size(sizes) = &self.computed(size).data else {
            unreachable!("the checker gives a generate its size")
        };
        let lanes = sizes.iter().zip(active).filter(|&(_, &active)| active);
        let texels = lanes.fold(self.texels as u128, |sum, (size, _)| {
            sum.saturating_add(size.texels())
        });
        if texels > MOST_IN_A_TICK as u128 {
            return Err(LARGE);
        }
        Ok(())
    }

    /// Makes the instance for the next texels, or puts the raster to the others.
    fn next_part(
        &mut self,
        at: Key,
        delegate: usize,
        mut current: Current,
        rasters: &mut [Option<Raster>],
    ) -> Result<Option<Current>, &'static str> {
        let first = current.texels.as_ref().map_or(0, Data::len);
        if first == 0 {
            self.count(current.size)?;
        }
        let lanes = AT_ONCE.min(current.size.texels() as usize - first);
        if lanes == 0 {
            let texels = Rc::new(current.texels.expect("a raster has a texel"));
            let size = current.size;
            rasters[current.lane] = Some(Raster { size, texels });
            return Ok(None);
        }
        let Data::Function(functions) = &self.computed((at.0, delegate)).data else {
            unreachable!("the checker gives a generate its delegate")
        };
        let functions = vec![functions[current.lane]; lanes];
        let callee = self.callee(&functions, &vec![true; lanes]);
        let params = self.params(callee.code);
        current.delegate = self.make(at, callee, lanes, true)?;
        current.lanes = lanes;
        let places = (first..first + lanes).map(|texel| place(current.size, texel));
        let places = Column::new(Data::Place(places.collect()), vec![true; lanes]);
        let frame = self.frames.get_mut(&current.delegate).expect("made");
        for &param in params {
            frame.set(param, places.clone());
        }
        Ok(Some(current))
    }

    pub(super) fn needs_of_generate(
        &self,
        at: Key,
        size: usize,
        delegate: usize,
        active: &[bool],
    ) -> Vec<Task> {
        let generated = self.generated.get(&at);
        if let Some(generated) = generated.filter(|generated| !generated.outside.is_empty()) {
            return generated.outside.clone();
        }
        match generated.and_then(|generated| generated.current.as_ref()) {
            Some(current) => vec![Task {
                at: self.result_of(current.delegate),
                active: vec![true; current.lanes],
            }],
            None => Task::each(at.0, [size, delegate], active),
        }
    }

    pub(super) fn compute_generate(&self, at: Key, active: Vec<bool>) -> Column {
        let none = || Raster {
            size: Extent::default(),
            texels: Rc::new(Data::Int(Vec::new())),
        };
        let rasters = self.generated[&at].rasters.iter().cloned();
        let rasters = rasters.map(|raster| raster.unwrap_or_else(none)).collect();
        Column::new(Data::Raster(rasters), active)
    }

    pub(super) fn compute_size_of(&self, raster: Key, active: Vec<bool>) -> Column {
        let Data::Raster(rasters) = &self.computed(raster).data else {
            unreachable!("the checker gives size-of a raster")
        };
        let sizes = rasters.iter().map(|raster| raster.size).collect();
        Column::new(Data::Size(sizes), active)
    }
}

/// The place of a texel, counted along the rows and then the layers (RASTER-10).
pub(super) fn place(size: Extent, texel: usize) -> Place {
    let mut left = texel as u32;
    let mut of = [0; 3];
    for (of, &side) in of.iter_mut().zip(size.sides()) {
        *of = left % side;
        left /= side;
    }
    Place { size, texel: of }
}

/// What a field of the place gives on these places, in this direction (RASTER-10, RASTER-11).
pub(super) fn field_of_a_place(places: &[Place], field: Field, k: usize) -> Data {
    let of_place = places.iter().map(|p| (p.texel[k], p.size.sides()[k]));
    match field {
        // No raster has more texels than an `Int` counts.
        Field::Px => Data::Int(of_place.map(|(texel, _)| texel as i32).collect()),
        Field::Size => Data::Int(of_place.map(|(_, side)| side as i32).collect()),
        // The middle of the texel. Both numbers are exact in binary64, and their quotient rounded
        // there lies on the same side of every middle between two binary32 as before: it is so
        // near to none, as both are below 2^27.
        Field::Uv => Data::Float(
            of_place
                .map(|(texel, side)| {
                    ((2.0 * f64::from(texel) + 1.0) / (2.0 * f64::from(side))) as f32
                })
                .collect(),
        ),
    }
}
