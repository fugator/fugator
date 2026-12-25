//! What a `readback` still waits for at a swap (GPU-53): the values that it has read and not given yet, and its start
//! value. They go along where the new version has the `readback`, and where the name that it reads takes its cell
//! along; one that has waited longer than the new `:delay` looks back falls away (GPU-57).

use std::collections::HashSet;

use super::fleeting::{Lying, Of};
use super::pools::Cell;
use super::{Key, NEW, OLD, Pair, Swap};
use crate::compute::instances::TOP;
use crate::scope::{Role, Target};

/// A `readback` that found a place.
pub(super) struct Waiting {
    from: Key,
    pub(super) to: Key,
    lying: Lying,
    /// The calls around the one of the new version, and whether that lies in an element of a pool on the GPU.
    calls: usize,
    there: bool,
}

impl Swap<'_, '_> {
    /// What the `readback` at this node holds goes to that one of the new version, if there is one; not before all
    /// names have their places.
    pub(super) fn waits(
        &mut self,
        pair: &Pair,
        node: usize,
        other: Option<usize>,
    ) -> Result<(), &'static str> {
        let of = Of::Readback(node);
        let goes_on = match other {
            Some(other) => self.goes_on(pair, of, [node, other], other, None)?,
            None => false,
        };
        match other.filter(|_| goes_on) {
            Some(other) => {
                self.waiting.push(Waiting {
                    from: (pair.instances[OLD], node),
                    to: (pair.instances[NEW], other),
                    lying: pair.lying(),
                    calls: pair.calls[NEW],
                    there: pair.there[NEW],
                });
                Ok(())
            }
            None => self.loses(pair.lying(), of, None),
        }
    }

    /// Hands on what each `readback` holds that found a place.
    pub(super) fn readbacks(&mut self) -> Result<(), &'static str> {
        let waiting = std::mem::take(&mut self.waiting);
        if waiting.is_empty() {
            return Ok(());
        }
        let gone: HashSet<Key> = self.moves.iter().map(|&[from, _]| from).collect();
        for of in waiting {
            let own = Of::Readback(of.from.1);
            let read = self.read_by(of.from);
            if read.is_some_and(|name| !gone.contains(&name)) {
                self.loses(of.lying, own, None)?;
                continue;
            }
            let nodes = [of.from.1, of.to.1];
            let [(before, _), (now, start)] =
                [OLD, NEW].map(
                    |side| match self.versions[side].side.scoped.roles[nodes[side]] {
                        Role::Prev {
                            delay: Some(delay),
                            start: Some(start),
                            ..
                        } => (delay, start),
                        _ => unreachable!("a readback"),
                    },
                );
            let left = self.from.readbacks.get(&of.from);
            let mut held = left
                .unwrap_or_else(|| &self.whole.readbacks[&of.from])
                .clone();
            if held.looks_back(before, now) && self.is_a_loss(of.lying, own, None)? {
                self.lost = true;
            }
            let instances = [of.from.0, of.to.0];
            let calls = [of.lying.calls, of.calls];
            let pair = Pair::of_a_cell(instances, calls, [of.lying.there, of.there]);
            for column in held.columns() {
                if column.active.contains(&true) {
                    *column = self.refitted(&pair, own, nodes, Cell::Start(start), column, None)?;
                }
            }
            let at = self.moved(of.from, of.to);
            self.to.readbacks.insert(at, held);
        }
        Ok(())
    }

    /// The cell of the name that this `readback` of the old version reads; none where it reads another expression.
    fn read_by(&mut self, (mut instance, node): Key) -> Option<Key> {
        let scoped = self.versions[OLD].side.scoped;
        let Role::Prev {
            target: Target::Name(used),
            ..
        } = scoped.roles[node]
        else {
            return None;
        };
        let name = scoped.bindings[scoped.uses[used].binding].name;
        // It is bound in this instance or in one around it.
        while !self.whole.values.contains_key(&(instance, name)) && instance != TOP {
            (instance, _) = self.way_to(instance);
        }
        Some((instance, name))
    }
}
