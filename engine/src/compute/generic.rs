//! What the names of the library give that take values of any type: the cases of `Option` and `or-else`
//! (`73-library`), and `points` and `length-of` (`85-data`); the rest stands in `lists.rs`, `maps.rs` and
//! `elements.rs`.

use super::Walk;
use super::cells::Key;
use crate::column::{Column, Data, Mask};
use crate::library::{Generic, SOME};

impl Walk<'_, '_, '_> {
    pub(super) fn compute_generic(
        &mut self,
        at: Key,
        of: Generic,
        args: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, _) = at;
        for (place, &arg) in args.iter().enumerate() {
            if of.takes_no_events(place) {
                self.no_events((instance, arg))?;
            }
        }
        match (of, args) {
            (Generic::Some | Generic::None, _) => {
                let case = of.case().expect("it builds one");
                Ok(self.compute_case(instance, (self.scoped.option, case), args, active))
            }
            (Generic::OrElse, &[option, otherwise]) => {
                let column = self.compute_or_else(instance, [option, otherwise], &active);
                self.more_elements(column.data.entries(false))?;
                Ok(column)
            }
            _ if of.is_of_pairs() => self.compute_of_pairs(at, of, args, active),
            // DATA-39.
            (Generic::Points, &[curve]) => {
                let vertices = self.computed((instance, curve)).data.vertices().clone();
                Ok(Column::new(Data::List(vertices), active))
            }
            (Generic::LengthOf, &[curve]) => self.compute_length((instance, curve), active),
            (Generic::IsNone, &[option]) => Ok(self.compute_is_none((instance, option), active)),
            _ => self.compute_over_lists(at, of, args, active),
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
}
