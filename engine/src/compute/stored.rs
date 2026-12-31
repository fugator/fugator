//! `stored` and `Save` (`65-stored`).

use super::cells::Key;
use super::taken::{as_a_start, is_finite};
use super::{Task, Walk};
use crate::column::{Column, Mask};
use crate::effect::Goal;

impl Walk<'_, '_, '_> {
    /// Looks what is in the `Stored`, unless this tick has looked already.
    pub(super) fn begin_content(
        &mut self,
        at: Key,
        of: Option<usize>,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let of = of.expect("the checker saw the Stored");
        let content = self.turn.stored(self.scoped, of)?;
        let content = content.map(|value| Column::of(&value, active, &self.scoped.types));
        match (self.read.get_mut(&at), content) {
            (Some(held), Some(more)) => Column::keep(held, more),
            (Some(_), None) => {}
            (None, content) => {
                self.read.insert(at, content);
            }
        }
        Ok(true)
    }

    /// The expression after `:else`, where nothing is there (STORE-16): it stands on the top level,
    /// which has one lane.
    pub(super) fn needs_of_content(&self, at: Key, of: Option<usize>) -> Vec<Task> {
        match self.read[&at] {
            Some(_) => Vec::new(),
            None => vec![Task {
                at: self.start_of(of),
                active: [true].into(),
            }],
        }
    }

    fn start_of(&self, of: Option<usize>) -> Key {
        let of = &self.scoped.outside.stored.all[of.expect("the checker saw the Stored")];
        (0, of.start.expect("the checker saw its `:else`"))
    }

    pub(super) fn compute_content(
        &self,
        at: Key,
        of: Option<usize>,
        active: Mask,
    ) -> Result<Column, &'static str> {
        Ok(match &self.read[&at] {
            Some(content) => content.clone(),
            None => {
                let start = self.computed(self.start_of(of));
                let start = Column {
                    active: active.clone(),
                    ..start.over(&vec![0; active.len()])
                };
                // FINITE-18.
                match is_finite(&start.data, &active) {
                    true => start,
                    false => Column::new(as_a_start(&start.data)?, active),
                }
            }
        })
    }

    pub(super) fn compute_save(
        &mut self,
        at: Key,
        of: Option<usize>,
        value: usize,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let goal = Goal::Stored(of.expect("the checker saw the Stored"));
        self.compute_send(at, value, goal, active)
    }
}
