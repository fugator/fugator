//! The vertices of the meshes that stay the same from tick to tick, on a device that draws them (`77-draw`): a mesh with very
//! many of them goes there once and not in each tick. What is kept is no state: without it the next tick brings them again.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::Walk;
use super::cells::Key;
use crate::column::{Data, Extent, LOST};
use crate::kernel::Refusal;

/// The mesh of the last tick at each place, in each lane.
#[derive(Clone, Default)]
pub(super) struct Meshes(BTreeMap<(Key, usize), Mesh>);

#[derive(Clone)]
struct Mesh {
    vertices: Data,
    /// The same on the device; none before the second tick with them, or where it does not take them.
    there: Option<Data>,
    /// Whether they have been brought there, or no one could.
    is_done: bool,
    /// The tick that asked for it last.
    asked: u64,
}

impl Meshes {
    /// The device does not compute what moves this mesh: it is as if there had been none.
    pub(super) fn is_not_for_a_device(&mut self, at: (Key, usize)) {
        self.0.remove(&at);
    }

    /// Lets go what no drawing has asked for in this tick, at its end.
    pub(super) fn end_a_tick(&mut self, tick: u64) {
        self.0.retain(|_, mesh| mesh.asked == tick);
    }
}

impl Walk<'_, '_, '_> {
    /// The vertices of a mesh as the device has them, if they are those of the last tick at this place and in this lane.
    pub(super) fn mesh_there(
        &mut self,
        at: (Key, usize),
        vertices: &Data,
    ) -> Result<Option<Data>, &'static str> {
        let (asked, last) = (self.cells.ticks, self.cells.meshes.0.get_mut(&at));
        let is_the_same = |last: &Mesh| last.vertices.is_one_with(vertices);
        let Some(last) = last.filter(|last| is_the_same(last)) else {
            let mesh = Mesh {
                vertices: vertices.clone(),
                there: None,
                is_done: false,
                asked,
            };
            self.cells.meshes.0.insert(at, mesh);
            return Ok(None);
        };
        last.asked = asked;
        if last.is_done {
            return Ok(last.there.clone());
        }
        let there = self.brought_there(vertices)?;
        let last = self.cells.meshes.0.get_mut(&at).expect("it is there");
        (last.there, last.is_done) = (there.clone(), true);
        Ok(there)
    }

    /// These values on the device, where it can have them.
    fn brought_there(&mut self, values: &Data) -> Result<Option<Data>, &'static str> {
        let built = self.built(|mut builder| {
            let shape = builder.shape_of_all(values)?;
            let held = builder.at_the_place(&shape)?;
            builder.that_gives(held)
        });
        let lanes = values.len();
        let (Ok(of), Ok(row)) = (built, u32::try_from(lanes)) else {
            return Ok(None);
        };
        if of.ready.made.saturating_mul(lanes as u64) > self.steps_left_on_the_device() {
            return Ok(None);
        }
        self.more_on_the_device(&of.ready, lanes)?;
        match self.of_the_device(&of.ready, Extent::of(&[row, 1]), true) {
            Ok(given) => {
                let mut leaves = given.texels.into_iter().map(Data::computed).map(Arc::new);
                Ok(Some(self.data_of(&of.value, &mut leaves, lanes)))
            }
            Err(Refusal::Lost(_)) => Err(LOST),
            Err(_) => Ok(None),
        }
    }
}
