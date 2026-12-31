//! Names, `let` and `do` (`30-names`).
//!
//! Only what the value of `main` and the cells need is computed (INCR-01, INCR-27): a binding when
//! its name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05).

use super::cells::Key;
use super::civil::civil_on;
use super::collections::has_room;
use super::kernel::fields_of;
use super::raster::{field_of_a_place, vector_of_a_place};
use super::{Task, Walk};
use crate::column::{Column, Data, Mask};
use crate::kernel::Field;
use std::borrow::Cow;

/// What the fields on this path give, one of the other, of the value of the name before them: also of the
/// place of a texel (RASTER-10, RASTER-11). An empty path gives the value itself.
pub(super) fn of_a_path<'d>(of: &'d Data, path: &str) -> Cow<'d, Data> {
    match of {
        Data::TexelPlace(places) if !path.is_empty() => Cow::Owned(match Field::of(path) {
            (field, Some(direction)) => field_of_a_place(places, field, direction),
            (field, None) => vector_of_a_place(places, field),
        }),
        _ => match of.behind(fields_of(path)) {
            // A field of the texels, which each use gives anew (RASTER-08).
            Cow::Owned(rasters) => Cow::Owned(rasters.as_others().unwrap_or(rasters)),
            of => of,
        },
    }
}

impl Walk<'_, '_, '_> {
    /// The expression that a use of a name reads.
    pub(super) fn expression(&self, used: usize) -> usize {
        self.scoped.bindings[self.scoped.uses[used].binding].expression
    }

    /// The value of a name, or for a field path that of the field at its end (LET-07, REC-04).
    pub(super) fn compute_name(
        &mut self,
        (instance, id): Key,
        used: usize,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let expression = self.expression(used);
        let (owner, lanes) = self.owner(instance, expression);
        let path = self.tree.fields(id);
        if lanes.is_none() && active.len() == 1 && !path.is_empty() {
            let path = path.to_string();
            let gives = move |of: &[&Column]| of_a_path(&of[0].data, &path).into_owned();
            if let Some(late) = self.of_late_ones([(owner, expression)].into_iter(), gives) {
                return Ok(late);
            }
        }
        let of = &self.computed((owner, expression)).data;
        if path.is_empty() {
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
        let data = match civil_on(of, path) {
            Some((time, names)) => self.parts_of_a_time(of_these(time)?, names, &active)?,
            None => of_these(&of_a_path(of, path))?,
        };
        Ok(Column::new(data, active))
    }

    /// The value of a parameter that its call leaves out: its default, which the instance has computed (DEFOP-33).
    pub(super) fn compute_param(&mut self, at: Key, active: Mask) -> Result<Column, &'static str> {
        let (instance, param) = at;
        let default = self.scoped.default_of(param).expect("it has one");
        let column = Column {
            active,
            ..self.computed((instance, default)).clone()
        };
        let is_stateless = self.frames[&instance].is_stateless();
        if let Some(name) = self.scoped.cell_of(param).filter(|_| !is_stateless) {
            let column = self.shows(at, column.clone().into())?;
            self.write((instance, name), column);
        }
        Ok(column)
    }

    /// What the fields on this path give of one of these values, and the lane in which it stands there.
    pub(super) fn in_a_lane<'d>(
        &self,
        of: &'d Data,
        lane: usize,
        path: &str,
    ) -> Result<(Cow<'d, Data>, usize), &'static str> {
        Ok(match civil_on(of, path) {
            Some((time, names)) => {
                let part = self.parts_of_a_time(time.pick(&[lane]), names, &[true])?;
                (Cow::Owned(part), 0)
            }
            None => (of_a_path(of, path), lane),
        })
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

    pub(super) fn needs_of_a_body<'n>(
        &'n self,
        bound: &'n [usize],
        body: &'n [usize],
    ) -> impl Iterator<Item = usize> + 'n {
        let eager = bound.iter();
        let eager = eager.filter(|&&k| self.scoped.eager[k] && !self.is_ahead(k));
        eager.chain(body).copied()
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
            if let Some(name) = self.scoped.cell_of(expression)
                && !self.is_ahead(expression)
            {
                self.write_the_value((instance, name), (instance, expression));
            }
        }
    }
}
