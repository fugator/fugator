//! Records and enums (`56-records`): the values that are built of others, and `with`.

use super::Walk;
use super::cells::Key;
use crate::column::{Column, Data};
use crate::read::Item;

impl Walk<'_, '_, '_> {
    fn data(&self, instance: usize, node: usize) -> Data {
        self.computed((instance, node)).data.clone()
    }

    /// A record of the values of its fields, in their order (REC-01).
    pub(super) fn compute_record(
        &self,
        instance: usize,
        of: usize,
        values: &[(Option<usize>, usize)],
        active: Vec<bool>,
    ) -> Column {
        let fields = values.iter().map(|&(_, value)| self.data(instance, value));
        let names = &self.scoped.types[of].names;
        Column::new(Data::record(names, fields.collect(), active.len()), active)
    }

    /// A case with its payload (ENUM-05).
    pub(super) fn compute_case(
        &self,
        instance: usize,
        (of, case): (usize, usize),
        parts: &[usize],
        active: Vec<bool>,
    ) -> Column {
        let payload = parts.iter().map(|&part| self.data(instance, part));
        let names = &self.scoped.types[of].names;
        let data = Data::case(names, case, payload.collect(), active.len());
        Column::new(data, active)
    }

    /// The record with new values in the fields that `with` names (REC-09).
    pub(super) fn compute_with(
        &self,
        (instance, _): Key,
        record: usize,
        values: &[(Option<usize>, usize)],
        active: Vec<bool>,
    ) -> Column {
        let new = values.iter().map(|&(word, value)| {
            let word = word.expect("the checker passes only pairs");
            let Item::Leaf(word) = self.tree.nodes()[word].item else {
                unreachable!("a keyword is a leaf")
            };
            (&word[1..], self.data(instance, value))
        });
        let data = self.computed((instance, record)).data.with(new);
        Column::new(data, active)
    }
}
