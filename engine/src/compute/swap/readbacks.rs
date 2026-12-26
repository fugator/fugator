//! What a `readback` still waits for at a swap (GPU-53): the values that it has read and not given yet, and its start
//! value. They go along where the new version has the `readback`, and where the name that it reads takes its cell
//! along; one that has waited longer than the new `:delay` looks back falls away (GPU-57).

use std::collections::HashMap;
use std::rc::Rc;

use super::fleeting::{Lying, Of};
use super::pools::Cell;
use super::{Key, NEW, OLD, Pair, Swap};
use crate::compute::cells::{self, Cells};
use crate::compute::instances::TOP;
use crate::compute::readback::Held;
use crate::part::FAULT;
use crate::scope::{Role, Target};

/// A `readback` that found a place.
pub(super) struct Waiting {
    from: Key,
    to: Key,
    lying: Lying,
    /// The calls around the one of the new version, and whether that lies in an element of a pool on the GPU.
    calls: usize,
    there: bool,
    /// The lanes in which another one has gone there.
    taken: Vec<bool>,
}

impl Swap<'_, '_> {
    /// What the `readback` at this node holds goes to that one of the new version, if there is one, but for the lanes in
    /// which that is taken; not before all names have their places.
    pub(super) fn waits(
        &mut self,
        pair: &Pair,
        lying: Lying,
        [node, other]: [usize; 2],
        taken: Vec<bool>,
    ) -> Result<(), &'static str> {
        let of = Of::Readback(node);
        // What it read last says for all that it holds where that lies.
        let last = self.whole.values.get(&(pair.instances[OLD], node));
        let last = last.map(|cell| &**cell);
        let last = last.filter(|column| column.active.contains(&true));
        if !self.goes_on(pair, of, [node, other], other, last)? {
            return self.loses(lying, of, None);
        }
        self.waiting.push(Waiting {
            from: (pair.instances[OLD], node),
            to: (pair.instances[NEW], other),
            lying,
            calls: pair.calls[NEW],
            there: pair.there[NEW],
            taken,
        });
        Ok(())
    }

    /// Hands on what each `readback` holds that found a place.
    pub(super) fn readbacks(&mut self) -> Result<(), &'static str> {
        let waiting = std::mem::take(&mut self.waiting);
        if waiting.is_empty() {
            return Ok(());
        }
        let around = [self.whole.around(), self.to.around()];
        for of in &waiting {
            let own = Of::Readback(of.from.1);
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
            let mut held = self.held_back(of.lying, of.from);
            held.leave(&of.taken);
            self.follows_what_it_reads(of, &around[OLD], &mut held)?;
            if !held.lanes().contains(&true) {
                continue;
            }
            let instances = [of.from.0, of.to.0];
            let calls = [of.lying.calls, of.calls];
            let pair = Pair::of_a_cell(instances, calls, [of.lying.there, of.there]);
            for column in held.columns() {
                if column.active.contains(&true) {
                    *column = self.refitted(&pair, own, nodes, Cell::Start(start), column, None)?;
                }
            }
            // Also what falls away here had to fit before.
            if held.looks_back(before, now) {
                self.lost = self.lost.max(self.is_a_loss(of.lying, own, None)?);
            }
            let at = self.moved(of.from, of.to);
            let there = self.to.readbacks.entry(at).or_default();
            // Where two that read a name go to one, the model takes what the later one of them holds.
            let both = there.lanes().into_iter().zip(held.lanes());
            if both.into_iter().any(|(a, b)| a && b) {
                return Err(FAULT);
            }
            there.join(held);
        }
        // What it read in the last tick lies in the cell of what it reads now. Where there is nothing in that, the model
        // gives what it read before then a second time (#857).
        for (&at, held) in &self.to.readbacks {
            let older = held.lanes_of_older();
            let last = match self.read_by(NEW, &around[NEW], at, older.len()) {
                Some((name, lanes)) => self.lanes_of(&self.to, name, &lanes),
                None => self.lanes_of(&self.to, at, &(0..older.len()).collect::<Vec<_>>()),
            };
            if older.iter().zip(last).any(|(&older, last)| older && !last) {
                return Err(FAULT);
            }
        }
        Ok(())
    }

    /// What the `readback` at this place of the old version holds, of which this has found no place by itself.
    pub(super) fn held_back(&self, lying: Lying, at: Key) -> Held {
        let left = self.from.readbacks.get(&at);
        if !lying.rest {
            return left.cloned().unwrap_or_default();
        }
        let mut out = self.whole.readbacks[&at].clone();
        out.leave(&left.map_or(Vec::new(), Held::lanes));
        out
    }

    /// Where the name that a `readback` of the old version reads finds no place, it begins anew.
    fn follows_what_it_reads(
        &mut self,
        of: &Waiting,
        around: &HashMap<usize, Key>,
        held: &mut Held,
    ) -> Result<(), &'static str> {
        let lanes = held.lanes();
        let Some((name, lanes_of_it)) = self.read_by(OLD, around, of.from, lanes.len()) else {
            return Ok(());
        };
        let went = self.went.get(&name);
        let went = |lane: &usize| went.is_some_and(|went| went.get(*lane) == Some(&true));
        let gone: Vec<bool> = lanes_of_it.iter().map(|lane| !went(lane)).collect();
        if lanes.iter().zip(&gone).any(|(&holds, &gone)| holds && gone) {
            self.loses(of.lying, Of::Readback(of.from.1), None)?;
            held.leave(&gone);
        }
        // What it read itself before an earlier swap gave it the name to read still lies in its own cell.
        let Some(own) = self.whole.values.get(&of.from) else {
            return Ok(());
        };
        let stays = self.name_read(NEW, of.to.1).is_some();
        let mut off = vec![false; own.active.len()];
        for (lane, off) in off.iter_mut().enumerate() {
            if own.active[lane] && lanes.get(lane) == Some(&true) {
                match gone[lane] {
                    true => *off = true,
                    // The model gives it as what it read in the last tick (#857).
                    false if !stays => return Err(FAULT),
                    false => {}
                }
            }
        }
        if let Some(column) = self.to.values.get_mut(&of.to) {
            cells::off(Rc::make_mut(column).lanes_mut(), &off);
        }
        Ok(())
    }

    /// The lanes of these in which a name or a form holds a value at this place.
    fn lanes_of(&self, cells: &Cells, at: Key, lanes: &[usize]) -> Vec<bool> {
        let active = cells.values.get(&at).map(|of| &of.active);
        let holds = |&lane: &usize| active.is_some_and(|of| of.get(lane) == Some(&true));
        lanes.iter().map(holds).collect()
    }

    /// The name that this `readback` of a version reads; none where it reads another expression.
    fn name_read(&self, side: usize, node: usize) -> Option<usize> {
        let scoped = self.versions[side].side.scoped;
        match scoped.roles[node] {
            Role::Prev {
                target: Target::Name(used),
                ..
            } => Some(scoped.bindings[scoped.uses[used].binding].name),
            _ => None,
        }
    }

    /// The cell of that name, and in which of its lanes each of so many lanes of the `readback` lies.
    fn read_by(
        &self,
        side: usize,
        around: &HashMap<usize, Key>,
        (mut instance, node): Key,
        lanes: usize,
    ) -> Option<(Key, Vec<usize>)> {
        let name = self.name_read(side, node)?;
        let cells = [self.whole, &self.to][side];
        let mut lanes: Vec<usize> = (0..lanes).collect();
        // It is bound in this instance or in one around it.
        while !cells.values.contains_key(&(instance, name)) && instance != TOP {
            if let Some(elements) = cells.elements.get(&instance) {
                let around = |lane: usize| elements.get(lane)?.as_ref().map(|of| of.around);
                for lane in &mut lanes {
                    // A free lane holds nothing.
                    *lane = around(*lane).unwrap_or(usize::MAX);
                }
            }
            (instance, _) = around[&instance];
        }
        Some(((instance, name), lanes))
    }
}
