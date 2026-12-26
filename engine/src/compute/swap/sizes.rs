//! The size of a raster in a cell at a swap (SWAP-64). Where the new version gives the start value another size, a
//! `prev` reads the raster in that size from then on (RASTER-77). That is not built yet: the swap stops there.

use super::fleeting::Of;
use super::{NEW, OLD, Pair, Side, Swap, active};
use std::rc::Rc;

use crate::column::{Column, Data};
use crate::compute::kernel::fields_of;
use crate::scope::{Role, Target};

/// The reason to stop where a swap may change the size of a raster in a cell.
pub(super) const SIZES: &str = "a raster that gets another size with a swap";

impl Swap<'_, '_> {
    /// Stops where a raster in this cell may get another size, for the start value of a `prev` that reads it says
    /// another one.
    pub(super) fn keeps_its_size(
        &mut self,
        pair: &Pair,
        of: [Of; 2],
        column: &Column,
    ) -> Result<(), &'static str> {
        let holds_one = |data: &Data| {
            let is_one = |data: &Data, _: &[usize], _: Option<&_>| matches!(data, Data::Raster(_));
            data.any_within(&active(column), None, &[], &is_one)
        };
        if self.looks || !holds_one(&column.data) {
            return Ok(());
        }
        let versions = Rc::clone(&self.versions);
        let begins = [OLD, NEW].map(|side| beginnings(versions[side].side, of[side]));
        let mut sizes = [Vec::new(), Vec::new()];
        for side in [OLD, NEW] {
            for &(fields, start) in &begins[side] {
                let from = (start, pair.calls[side]);
                let size = self.ways[side].size(&mut self.codes, &versions[side], from);
                sizes[side].push((fields, size));
            }
            sizes[side].sort_unstable();
            sizes[side].dedup();
        }
        let of_the = |side: usize, fields: &str| {
            let sizes = sizes[side].iter().filter(move |(of, _)| *of == fields);
            sizes.map(|&(_, size)| size).collect::<Vec<u32>>()
        };
        for &(fields, _) in &begins[NEW] {
            if of_the(OLD, fields) != of_the(NEW, fields)
                && holds_one(&column.data.behind(fields_of(fields)))
            {
                return Err(SIZES);
            }
        }
        Ok(())
    }
}

/// The start value of each `prev` that reads the cell, with the field path by which it does, and the first argument
/// of an operator with state.
fn beginnings(side: Side<'_>, of: Of) -> Vec<(&str, usize)> {
    let scoped = side.scoped;
    match of {
        Of::Name(binding) => {
            let reads = scoped.roles.iter().filter_map(|role| match *role {
                Role::Prev {
                    target: Target::Name(used),
                    start: Some(start),
                    delay: None,
                } if scoped.uses[used].binding == binding => {
                    Some((side.tree.fields(scoped.uses[used].node), start))
                }
                _ => None,
            });
            reads.collect()
        }
        Of::Form(node) | Of::Readback(node) => match scoped.roles[node] {
            Role::Prev {
                start: Some(start),
                delay: None,
                ..
            } => vec![("", start)],
            Role::Stateful { .. } => vec![("", side.tree.children(node)[1])],
            _ => Vec::new(),
        },
    }
}
