//! A raster on a device whose name shows what its cell holds (FINITE-16).
//!
//! The cell takes each part of a texel that is finite, and keeps what it holds where one is not (FINITE-05 to FINITE-11); the name
//! shows the same. Whether there is such a part only the device can say, so that the CPU would wait for it at each such name in
//! each tick. So the kernel takes care of that itself: where a part that it gives is not finite, it gives what the cell holds
//! ([`Kernel::or_else`]). What comes of that is finite everywhere, and nobody has to ask.
//!
//! For that the cell must hold a raster of the same size that is known to be finite, as it mostly does from the second tick on. In
//! any other case `compute/taken.rs` does it, with what the device has found.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use super::Walk;
use super::cells::Key;
use super::costs::Origins;
use super::held::{Held, What};
use super::kernel::OfATexel;
use super::raster::given_for_all;
use super::taken::is_a_finite_raster;
use crate::column::{Column, Data, Extent, Of, Raster};
use crate::kernel::{Kernel, Kind, Part, Refusal};

/// The kernels that have been made so, by where those lie from which they come. They are no state: without them the next tick makes
/// the same ones anew.
#[derive(Debug, Default)]
pub(super) struct Settling(RefCell<BTreeMap<usize, Settles>>);

#[derive(Clone, Debug)]
struct Settles {
    /// The one from which it comes. No other one can lie in its place as long as this stands here.
    from: Weak<Kernel>,
    kernel: Arc<Kernel>,
    origins: Arc<Origins>,
    /// For so many texels it was too much for the device.
    refused: Option<u128>,
}

impl Clone for Settling {
    fn clone(&self) -> Settling {
        Settling::default()
    }
}

/// The values of a kernel that count as one part, each with its number, and with what a cell holds of it.
type Beside = Vec<(usize, Raster)>;

/// Puts beside each part of the value whose leaves begin with this one what the cell holds of it; none where the value has a
/// part that no kernel gives, or another form than what is held.
fn put_beside(
    value: &Held,
    held: &Raster,
    next: &mut usize,
    parts: &mut Vec<Beside>,
) -> Option<()> {
    match (&value.what, held.texels()) {
        (What::Record(of), Data::Record(there)) if of.names == *there.names() => {
            let before = parts.len();
            for (k, field) in of.fields.iter().enumerate() {
                put_beside(field, &held.part(k), next, parts)?;
            }
            if of.names.of == Of::Vector {
                let whole: Beside = parts.drain(before..).flatten().collect();
                parts.extend((!whole.is_empty()).then_some(whole));
            }
        }
        (What::Case(of), _) if !of.payloads.is_empty() => return None,
        (What::Value | What::Keyword | What::Case(_), texels) => {
            if texels.kind() == Some(Kind::Float) {
                parts.push(vec![(*next, held.clone())]);
            }
            *next += 1;
        }
        _ => return None,
    }
    Some(())
}

impl Settling {
    /// The kernel that comes of this one with these parts beside it, and where its steps come from; none where that was too much
    /// for the device for no more texels than these.
    fn of(
        &self,
        of: &OfATexel,
        parts: &[Part],
        texels: u128,
    ) -> Option<(Arc<Kernel>, Arc<Origins>)> {
        let from = &of.ready.kernel;
        let place = Arc::as_ptr(from).addr();
        let mut all = self.0.borrow_mut();
        if !all.contains_key(&place) {
            all.retain(|_, of| of.from.strong_count() > 0);
        }
        let settles = all.entry(place).or_insert_with(|| {
            let kernel = from.or_else(parts);
            let origins = of.ready.origins.with_more_at_the_end(kernel.steps().len());
            Settles {
                from: Arc::downgrade(from),
                kernel: Arc::new(kernel),
                origins: Arc::new(origins),
                refused: None,
            }
        });
        debug_assert_eq!(
            *settles.kernel,
            from.or_else(parts),
            "one kernel gives one value"
        );
        let may_be = settles.refused.is_none_or(|refused| texels < refused);
        may_be.then(|| (Arc::clone(&settles.kernel), Arc::clone(&settles.origins)))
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
        let Some(parts) = self.beside_what_is_held(of_the_cell, &of.value, size) else {
            return self.texels_of_the_device(&of, size);
        };
        let first = of.ready.rasters.len();
        let mut numbers = first..;
        let numbered = parts.iter().map(|part| {
            let numbered = part.iter().zip(&mut numbers);
            numbered.map(|(&(k, _), raster)| (k, raster)).collect()
        });
        let numbered: Vec<Part> = numbered.collect();
        let texels = size.texels();
        let Some((kernel, origins)) = self.cells.settling.of(&of, &numbered, texels) else {
            return self.texels_of_the_device(&of, size);
        };
        self.does_more_than_steps();
        // They are counted already, and what the cell keeps is no step of the program.
        self.more_on_the_device(&of.ready, texels as usize)?;
        let alone = std::mem::replace(&mut of.ready.kernel, kernel);
        let origins = std::mem::replace(&mut of.ready.origins, origins);
        let held = parts.into_iter().flatten().map(|(_, held)| held);
        of.ready.rasters.extend(held);
        let mut given = self.of_the_device(&of.ready, size, true);
        let is_settled = !matches!(given, Err(Refusal::TooLarge));
        if !is_settled {
            self.cells.settling.is_refused(&alone, texels);
            (of.ready.kernel, of.ready.origins) = (alone, origins);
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

    /// The parts of this value whose numbers can be other ones than finite, each beside what the cell holds of it whose content the
    /// name of this expression shows in this lane; none where the kernel cannot take it from there.
    fn beside_what_is_held(
        &self,
        ((instance, node), lane): (Key, usize),
        value: &Held,
        size: Extent,
    ) -> Option<Vec<Beside>> {
        let name = self
            .scoped
            .shown_cell_of(node)
            .filter(|_| self.is_guarded)?;
        let held = held_in(self.cells.values.get(&(instance, name))?, lane)?;
        if held.size != size || !is_a_finite_raster(held) {
            return None;
        }
        let mut parts = Vec::new();
        put_beside(value, held, &mut 0, &mut parts)?;
        (!parts.is_empty()).then_some(parts)
    }

    /// Whether the cell whose content the name of this expression shows still holds these rasters in these lanes. Then a kernel that
    /// has taken from the cell gives the same once more: where it gives nothing finite, that is what it gave the last time.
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
        let mut lanes = (0..lanes.len()).filter(|&lane| lanes[lane]);
        lanes.all(|lane| match (held_in(cell, lane), held_in(given, lane)) {
            (Some(held), Some(given)) => held.is_one_with(given),
            _ => false,
        })
    }
}

/// The raster that this column has in this lane, if it computes.
fn held_in(cell: &Column, lane: usize) -> Option<&Raster> {
    match &cell.data {
        Data::Raster(of) if cell.active.get(lane) == Some(&true) => of.get(lane),
        _ => None,
    }
}
