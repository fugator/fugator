//! Names, `let` and `do` (`30-names`).
//!
//! Only what the value of `main` and the cells need is computed (INCR-01, INCR-27): a binding when
//! its name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05).

use super::cells::Key;
use super::collections::has_room;
use super::raster::{field_of_a_place, vector_of_a_place};
use super::{Task, Walk};
use crate::column::{Column, Data};
use crate::kernel::Field;
use crate::leaf::{self, Kind};
use crate::read::Item;

impl Walk<'_, '_, '_> {
    /// The expression that a use of a name reads.
    pub(super) fn expression(&self, used: usize) -> usize {
        self.scoped.bindings[self.scoped.uses[used].binding].expression
    }

    /// The value of a name, or for a field path that of the field at its end (LET-07, REC-04).
    pub(super) fn compute_name(
        &self,
        (instance, id): Key,
        used: usize,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let Item::Leaf(text) = self.tree.nodes()[id].item else {
            unreachable!("a name is a leaf")
        };
        let expression = self.expression(used);
        let (owner, lanes) = self.owner(instance, expression);
        let of = &self.computed((owner, expression)).data;
        if leaf::kind(text) != Kind::FieldPath {
            if lanes.is_some() {
                has_room(of, active.len())?;
            }
            return Ok(Column {
                active,
                ..self.read(instance, used)
            });
        }
        let of_these = |data: &Data| match &lanes {
            None => Ok(data.clone()),
            Some(lanes) => has_room(data, lanes.len()).map(|()| data.pick(lanes)),
        };
        let data = match (of, text.split_once('.')) {
            (Data::TexelPlace(places), Some((_, path))) => of_these(&match Field::of(path) {
                (field, Some(direction)) => field_of_a_place(places, field, direction),
                (field, None) => vector_of_a_place(places, field),
            }),
            _ => of_these(&of.behind(text.split('.').skip(1))),
        }?;
        Ok(Column::new(data, active))
    }

    /// What the name has in each lane of this instance, also where it is bound in one around its
    /// `fn` (FN-03).
    pub(super) fn read(&self, instance: usize, used: usize) -> Column {
        let expression = self.expression(used);
        let (owner, lanes) = self.owner(instance, expression);
        let column = self.computed((owner, expression));
        match lanes {
            None => column.clone(),
            Some(lanes) => column.over(&lanes),
        }
    }

    /// Whether the name is computed in all of these lanes.
    pub(super) fn has_name(&self, instance: usize, used: usize, active: &[bool]) -> bool {
        let read = Task {
            at: (instance, self.expression(used)),
            active: active.into(),
        };
        let there = self.of_the_owner(read);
        self.has(there.at, &there.active)
    }

    pub(super) fn needs_of_a_body(
        &self,
        instance: usize,
        bound: &[usize],
        body: &[usize],
        active: &[bool],
    ) -> Vec<Task> {
        let eager = bound.iter().filter(|&&k| self.scoped.eager[k]);
        let nodes = eager.chain(body).copied();
        Task::each(instance, nodes, active)
    }

    /// The value of the last expression. The cell of a name runs with its `let` (PREV-03,
    /// PREV-04).
    pub(super) fn compute_body(
        &mut self,
        instance: usize,
        bound: &[usize],
        body: &[usize],
    ) -> Column {
        self.write_bound(instance, bound);
        self.value_of_body(instance, body).clone()
    }

    /// Writes down what the names of these bindings hold once the tick has ended.
    pub(super) fn write_bound(&mut self, instance: usize, bound: &[usize]) {
        for &expression in bound {
            if let Some(name) = self.scoped.cell_of(expression) {
                let written = self.computed((instance, expression)).clone();
                self.written.push(((instance, name), written));
            }
        }
    }
}
