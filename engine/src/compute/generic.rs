//! What the cases of `Option`, `or-else` and `flatten` give (`73-library`).

use super::Walk;
use super::collections::empty_lists;
use crate::column::{Column, Data, Lists, Piece};
use crate::library::{Generic, SOME};

impl Walk<'_, '_, '_> {
    pub(super) fn compute_generic(
        &mut self,
        instance: usize,
        of: Generic,
        args: &[usize],
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        match (of.case(), args) {
            (Some(case), _) => {
                let of = (self.scoped.option, case);
                Ok(self.compute_case(instance, of, args, active))
            }
            (None, &[option, otherwise]) => {
                let column = self.compute_or_else(instance, [option, otherwise], &active);
                self.more_elements(column.data.entries(false))?;
                Ok(column)
            }
            _ => self.compute_flatten(instance, args[0], active),
        }
    }

    /// In each lane what is in the `Some`, else the other value (LIB-45); both are computed.
    fn compute_or_else(
        &self,
        instance: usize,
        [option, otherwise]: [usize; 2],
        active: &[bool],
    ) -> Column {
        let otherwise = self.computed((instance, otherwise));
        let (cases, payload) = self.computed((instance, option)).data.payload(SOME);
        // No lane has a payload that is not there.
        let held = payload
            .first()
            .map(|held| Column::new(held.clone(), active.to_vec()));
        let is_there: Vec<bool> = cases
            .iter()
            .map(|&case| case == SOME && held.is_some())
            .collect();
        Column::select(&is_there, held.as_ref(), Some(otherwise), active)
    }

    /// The elements of each list in the list of a lane, one list after the other (LIB-49).
    fn compute_flatten(
        &mut self,
        instance: usize,
        lists: usize,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let outer = self.elements_in((instance, lists));
        // Where no lane has a list in its own, nothing says of what they are.
        let Data::List(inner) = &*outer.of else {
            return Ok(empty_lists(active));
        };
        let (mut lengths, mut pieces) = (vec![0; active.len()], Vec::<Piece<'_>>::new());
        for (lane, length) in lengths
            .iter_mut()
            .enumerate()
            .filter(|&(lane, _)| active[lane])
        {
            let (_, begin, count) = outer.piece(lane);
            self.more_steps(count)?;
            for list in begin..begin + count {
                *length += inner.length(list);
                pieces.extend((inner.length(list) > 0).then(|| inner.piece(list)));
            }
        }
        self.more_elements(lengths.iter().fold(0, |all, &n| all.saturating_add(n)))?;
        let lists = Lists::of_lengths(lengths, Data::joined(&pieces));
        Ok(Column::new(Data::List(lists), active))
    }
}
