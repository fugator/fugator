//! A raster on a device whose name shows what its cell holds (FINITE-16).
//!
//! The cell takes each part of a texel that is finite, and keeps what it holds where one is not (FINITE-05 to FINITE-11); the name
//! shows the same. Whether there is such a part only the device can say, so that the CPU would wait for it at each such name in
//! each tick. So the kernel takes care of that itself: where a part that it gives is not finite, it gives what the cell holds
//! ([`Kernel::or_else`]). What comes of that is finite everywhere, and nobody has to ask.
//!
//! For that the cell must hold a raster of the same size that is known to be finite, as it mostly does from the second tick on. In
//! any other case `compute/taken.rs` does it, with what the device has found. A value from outside tells the kernel which of both
//! it is, so that a device needs one shader for the expression, from the first tick on and also where the cell begins anew.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use super::Walk;
use super::blocks::kinds;
use super::cells::Key;
use super::costs::Origins;
use super::held::{Held, What};
use super::kernel::OfATexel;
use super::raster::given_for_all;
use super::stands::unchanged;
use super::taken::is_a_finite_raster;
use crate::column::{Column, Data, Extent, Of, Raster};
use crate::kernel::{Kernel, Kind, Part, Refusal, Scalar};
use crate::row::Row;

/// The kernels that have been made so, by where those lie from which they come. They are no state: without them the next tick makes
/// the same ones anew.
#[derive(Debug, Default)]
pub(super) struct Settling(RefCell<BTreeMap<usize, Settles>>);

#[derive(Debug)]
struct Settles {
    /// The one from which it comes. No other one can lie in its place as long as this stands here.
    from: Weak<Kernel>,
    /// None where no part of its value can be anything but finite, or a part is one that no kernel gives.
    settled: Option<Arc<Settled>>,
    /// For so many texels it was too much for the device.
    refused: Option<u128>,
}

/// A kernel that takes from a cell itself.
#[derive(Debug)]
struct Settled {
    kernel: Arc<Kernel>,
    origins: Arc<Origins>,
    /// Which of the values that it gives are numbers of `Float`: for each of them it takes a raster more.
    are_floats: Vec<bool>,
}

impl Clone for Settling {
    fn clone(&self) -> Settling {
        Settling::default()
    }
}

/// Adds the parts of this value whose leaves begin with this one, those of `Float` alone, each with the numbers of its values;
/// none where the value has a part that no kernel gives.
fn add_parts(
    value: &Held,
    are_floats: &[bool],
    next: &mut usize,
    parts: &mut Vec<Vec<usize>>,
) -> Option<()> {
    match &value.what {
        What::Record(of) => {
            let before = parts.len();
            for field in of.fields.iter() {
                add_parts(field, are_floats, next, parts)?;
            }
            // Of a vector no part is taken without the others (FINITE-05).
            if of.names.of == Of::Vector {
                let whole: Vec<usize> = parts.drain(before..).flatten().collect();
                parts.extend((!whole.is_empty()).then_some(whole));
            }
        }
        What::Case(of) if !of.payloads.is_empty() => return None,
        What::Value | What::Keyword | What::Case(_) => {
            parts.extend(are_floats.get(*next)?.then(|| vec![*next]));
            *next += 1;
        }
        _ => return None,
    }
    Some(())
}

/// Adds in the same order what a cell holds of these parts; none where that has another form.
fn add_held(
    value: &Held,
    held: &Raster,
    are_floats: &[bool],
    next: &mut usize,
    all: &mut Vec<Raster>,
) -> Option<()> {
    match (&value.what, held.texels()) {
        (What::Record(of), Data::Record(there)) if of.names == *there.names() => {
            for (k, field) in of.fields.iter().enumerate() {
                add_held(field, &held.part(k), are_floats, next, all)?;
            }
        }
        (What::Value | What::Keyword | What::Case(_), texels) => {
            let is_float = *are_floats.get(*next)?;
            if is_float != (texels.kind() == Some(Kind::Float)) {
                return None;
            }
            all.extend(is_float.then(|| held.clone()));
            *next += 1;
        }
        _ => return None,
    }
    Some(())
}

/// The kernel that comes of this one; none where nothing is to take from a cell.
fn settled(of: &OfATexel) -> Option<Settled> {
    let kernel = &of.ready.kernel;
    let values: Vec<Kind> = of.ready.values.iter().map(|value| value.kind()).collect();
    let rasters = of.ready.rasters_of_a_kernel();
    let rasters: Vec<Kind> = rasters.iter().map(|raster| raster.texels.kind()).collect();
    let kinds = kinds(kernel.steps(), &values, &rasters);
    let given = kernel.gives().0.iter();
    let are_floats: Vec<bool> = given.map(|&step| kinds[step] == Kind::Float).collect();
    let mut parts = Vec::new();
    add_parts(&of.value, &are_floats, &mut 0, &mut parts)?;
    if parts.is_empty() {
        return None;
    }
    let mut numbers = rasters.len()..;
    let parts = parts.into_iter().map(|part| {
        let part = part.into_iter().zip(&mut numbers);
        part.collect()
    });
    let kernel = kernel.or_else(&parts.collect::<Vec<Part>>(), values.len());
    let origins = of.ready.origins.with_more_at_the_end(kernel.steps().len());
    Some(Settled {
        kernel: Arc::new(kernel),
        origins: Arc::new(origins),
        are_floats,
    })
}

impl Settling {
    /// The kernel that comes of this one; none where there is none, or where it was too much for the device for no more texels than
    /// these.
    fn of(&self, of: &OfATexel, texels: u128) -> Option<Arc<Settled>> {
        let from = &of.ready.kernel;
        let place = Arc::as_ptr(from).addr();
        let mut all = self.0.borrow_mut();
        if !all.contains_key(&place) {
            all.retain(|_, of| of.from.strong_count() > 0);
            #[cfg(test)]
            tests::MOST.with(|most| most.set(most.get().max(all.len() + 1)));
        }
        let settles = all.entry(place).or_insert_with(|| Settles {
            from: Arc::downgrade(from),
            settled: settled(of).map(Arc::new),
            refused: None,
        });
        debug_assert_eq!(
            settles.settled.as_ref().map(|of| Arc::clone(&of.kernel)),
            settled(of).map(|of| of.kernel),
            "one kernel gives one value"
        );
        let may_be = settles.refused.is_none_or(|refused| texels < refused);
        settles.settled.clone().filter(|_| may_be)
    }

    /// The one that comes of this kernel is too much for the device for so many texels.
    fn is_refused(&self, from: &Arc<Kernel>, texels: u128) {
        let mut all = self.0.borrow_mut();
        if let Some(settles) = all.get_mut(&Arc::as_ptr(from).addr()) {
            settles.refused = Some(texels);
        }
    }
}

impl Walk<'_, '_, '_> {
    /// The raster that the device computes with this kernel for this expression in this lane.
    pub(super) fn raster_of_the_device(
        &mut self,
        of_the_cell: (Key, usize),
        mut of: OfATexel,
        size: Extent,
    ) -> Result<Raster, &'static str> {
        let ((instance, node), lane) = of_the_cell;
        let texels = size.texels();
        let name = self.scoped.shown_cell_of(node);
        let settled = name
            .filter(|_| self.is_guarded)
            .and_then(|name| Some((name, self.cells.settling.of(&of, texels)?)));
        let Some((name, settled)) = settled else {
            return self.texels_of_the_device(&of, size);
        };
        let held = self.cells.values.get(&(instance, name));
        let held = held.and_then(|cell| held_in(cell, lane));
        let held = held.filter(|held| held.size == size && is_a_finite_raster(held));
        let are_floats = &settled.are_floats;
        let held = held.and_then(|held| {
            let mut all = Vec::new();
            add_held(&of.value, held, are_floats, &mut 0, &mut all)?;
            Some(all)
        });
        let is_held = held.is_some();
        self.does_more_than_steps();
        // They are counted already, and what the cell keeps is no step of the program.
        self.more_on_the_device(&of.ready, texels as usize)?;
        let alone = std::mem::replace(&mut of.ready.kernel, Arc::clone(&settled.kernel));
        let origins = std::mem::replace(&mut of.ready.origins, Arc::clone(&settled.origins));
        let first = of.ready.rasters.len();
        of.ready.values.push(Scalar::Bool(is_held));
        // Where the cell holds nothing for them, no texel needs these.
        let nothing = || Raster::new(size, Arc::new(Data::Float(Row::default())));
        let count = are_floats.iter().filter(|&&is_float| is_float).count();
        let held = held.unwrap_or_else(|| (0..count).map(|_| nothing()).collect());
        of.ready.rasters.extend(held);
        let mut given = self.of_the_device(&of.ready, size, true);
        let is_settled = is_held && !matches!(given, Err(Refusal::TooLarge));
        if matches!(given, Err(Refusal::TooLarge)) {
            self.cells.settling.is_refused(&alone, texels);
            (of.ready.kernel, of.ready.origins) = (alone, origins);
            of.ready.values.pop();
            of.ready.rasters.truncate(first);
            given = self.of_the_device(&of.ready, size, true);
        }
        let given = given_for_all(&of.ready, given)?.into_iter();
        let mut leaves = given.map(|of| match is_settled {
            true => Arc::new(Data::computed_as_finite(of)),
            false => Arc::new(Data::computed(of)),
        });
        if is_settled {
            self.settles.insert(of_the_cell.0);
        }
        let data = self.data_of(&of.value, &mut leaves, texels as usize);
        Ok(Raster::new(size, Arc::new(data)))
    }

    /// Whether the cell whose content the name of this expression shows still holds these values in these lanes, rasters or records
    /// with some. Then what has taken from the cell gives the same once more: where nothing finite comes, that is what it gave the
    /// last time.
    pub(super) fn is_still_held(
        &self,
        (instance, node): Key,
        given: &Column,
        lanes: &[bool],
    ) -> bool {
        let name = self.scoped.shown_cell_of(node);
        let Some(cell) = name.and_then(|name| self.cells.values.get(&(instance, name))) else {
            return false;
        };
        let lanes = (0..lanes.len()).filter(|&lane| lanes[lane]);
        let lanes: Vec<[usize; 2]> = lanes.map(|lane| [lane, lane]).collect();
        let compute = |of: &Column| {
            let is_on = |&[lane, _]: &[usize; 2]| of.active.get(lane) == Some(&true);
            lanes.iter().all(is_on)
        };
        compute(cell)
            && compute(given)
            && !unchanged(&cell.data, &given.data, &lanes).contains(&false)
    }
}

/// The raster that this column has in this lane, if it computes.
fn held_in(cell: &Column, lane: usize) -> Option<&Raster> {
    match &cell.data {
        Data::Raster(of) if cell.active.get(lane) == Some(&true) => of.get(lane),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::kept::tests::OneByOne;
    use crate::{Outcome, Program, Recording, Size, run, run_on};

    thread_local! {
        /// How many kernels of cells have stood beside each other at most.
        pub(super) static MOST: Cell<usize> = const { Cell::new(0) };
    }

    /// The kernel of a `random` over a whole raster is made anew in each tick, and the one that came of it goes with it.
    #[test]
    fn what_comes_of_a_kernel_goes_with_it() {
        let text = "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (* (float t) p.uv.x))) \
                    a (random r) b (random r 1)] (+ (+ a (prev a r)) (+ b (prev b r))))";
        let program = Program {
            size: Size::Of(4, 3),
            ..Program::new(text)
        };
        let recording = Recording::ticks(20);
        MOST.set(0);
        let with = run_on(&program, &recording, &mut OneByOne);
        assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
        assert_eq!(
            format!("{with:?}"),
            format!("{:?}", run(&program, &recording))
        );
        assert!((1..=2).contains(&MOST.get()), "{} of two cells", MOST.get());
    }
}
