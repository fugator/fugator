//! Numbers that are not finite in what a kernel for a device reads out of cells ([`super::kernel`]): what the start value
//! has for a part that was never finite, and what a name shows of which the cell takes only a part. What [`super::taken`]
//! does with texels, here steps do. The CPU has no kernel for these cases: there the walk computes them.

use super::composed::Steps;
use super::held::{Held, What};
use super::kernel::{At, Builder, NO_KERNEL};
use super::taken::{filled_raster, lies_never};
use crate::column::{Data, Of};
use crate::kernel::{Scalar, Step};
use crate::library::Head;
use crate::op::Op;

impl Builder<'_, '_, '_, '_> {
    /// Whether a part lies in what this cell holds that was never finite. Only a device has a kernel then, and only where
    /// the island has a guard: without one a cell can hold other such numbers beside it, which stay. So far no device
    /// computes for such an island (box `island-rasters`).
    pub(super) fn waits(&self, at: At, held: &Data) -> Result<bool, &'static str> {
        match self.walk.waits_for_parts(at, held) {
            true if !self.for_a_device || !self.walk.is_guarded => Err(NO_KERNEL),
            waits => Ok(waits),
        }
    }

    /// This value out of a cell, with what the start value has at the same place for each part that was never finite
    /// (FINITE-13), and the neutral value where that has none (FINITE-14). The start value comes as it was computed: a
    /// raster of another size gets that of the cell before its own such parts count as missing.
    pub(super) fn filled(&mut self, held: &Held, start: &Held) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        let what = match (&held.what, &start.what) {
            (What::Unknown, _) | (_, What::Unknown) => What::Unknown,
            (What::Either(condition, two), _) => {
                let two = [self.filled(&two[0], start)?, self.filled(&two[1], start)?];
                What::Either(*condition, two.into())
            }
            (What::OneOf(number, of, left), _) => {
                let of = of.iter().map(|held| self.filled(held, start));
                What::OneOf(*number, of.collect::<Result<_, _>>()?, *left)
            }
            (_, What::Either(condition, two)) => {
                let two = [self.filled(held, &two[0])?, self.filled(held, &two[1])?];
                What::Either(*condition, two.into())
            }
            (_, What::OneOf(number, of, left)) => {
                let of = of.iter().map(|start| self.filled(held, start));
                What::OneOf(*number, of.collect::<Result<_, _>>()?, *left)
            }
            (What::Value, What::Value) => return Ok(self.finite_or(&[held], &[start])?.remove(0)),
            (What::Record(of), What::Record(start)) => of.with(match of.names.of {
                Of::Vector => {
                    let [of, start] = [of, start].map(|of| of.fields.iter().collect::<Vec<_>>());
                    self.finite_or(&of, &start)?
                }
                _ => self.all_filled(&of.fields, &start.fields)?,
            }),
            (What::Case(of), What::Case(start)) => {
                let mut payloads = Vec::new();
                for (case, payload) in &of.payloads {
                    let none = payload.iter().map(|part| self.as_a_start(part));
                    let mut parts = none.collect::<Result<Vec<_>, _>>()?;
                    if let Some(there) = start.payload(*case) {
                        let is_it = self.is_the_case(start.case, *case)?;
                        let filled = self.all_filled(payload, there)?;
                        let both = filled.iter().zip(&parts);
                        let both = both.map(|(filled, none)| self.either(is_it, filled, none));
                        parts = both.collect::<Result<_, _>>()?;
                    }
                    payloads.push((*case, parts));
                }
                of.with(payloads)
            }
            (What::Raster(of), What::Raster(start)) => {
                let [of, start] = [of, start].map(|&of| self.image_of(of).raster.clone());
                What::Raster(self.image(filled_raster(of, start))?)
            }
            (What::List(of), What::List(start)) => What::List(self.filled_list(of, start)?.into()),
            // Nothing in it is a number that rounds.
            (What::Keyword | What::Place(_) | What::Function(_) | What::Other, _) => {
                held.what.clone()
            }
            (What::Same(of), _) if !lies_never(of) => held.what.clone(),
            _ => return Err(NO_KERNEL),
        };
        let held = Held {
            what,
            step: held.step,
        };
        // Whoever reads such a value has the start value computed, whatever is read of it.
        self.with(held, start.step)
    }

    /// Whether this value out of a cell has no part that was never finite, as far as its steps say it: a raster, a list
    /// and what no kernel computes with do not.
    pub(super) fn is_whole(&mut self, held: &Held) -> Result<usize, &'static str> {
        self.more_parts(1)?;
        let holds = self.push(Step::Literal(Scalar::Bool(true)))?;
        match &held.what {
            What::Value => Ok(self.are_finite(&[held])?.unwrap_or(holds)),
            What::Record(of) => self.are_whole(&of.fields),
            What::Case(of) => {
                let mut all = vec![holds];
                for (case, payload) in &of.payloads {
                    let is_it = self.is_the_case(of.case, *case)?;
                    let are_whole = self.are_whole(payload)?;
                    all.push(self.push(Step::If(is_it, are_whole, holds))?);
                }
                self.all(all)
            }
            What::Keyword | What::Place(_) | What::Function(_) | What::Other => Ok(holds),
            _ => self.push(Step::Literal(Scalar::Bool(false))),
        }
    }

    fn are_whole(&mut self, parts: &[Held]) -> Result<usize, &'static str> {
        let mut all = vec![self.push(Step::Literal(Scalar::Bool(true)))?];
        for part in parts {
            all.push(self.is_whole(part)?);
        }
        self.all(all)
    }

    fn all_filled(&mut self, held: &[Held], start: &[Held]) -> Result<Vec<Held>, &'static str> {
        let both = held.iter().zip(start);
        let both = both.map(|(held, start)| self.filled(held, start));
        both.collect()
    }

    /// Whether these numbers, which count as a whole, are finite; none where that is known of them.
    pub(super) fn are_finite(&mut self, parts: &[&Held]) -> Result<Option<usize>, &'static str> {
        let mut finite = Vec::new();
        for part in parts {
            let step = part.step.expect("a value has a step");
            let is_known = match self.steps[step] {
                Step::Literal(Scalar::Float(x)) => x.is_finite(),
                _ => !matches!(self.zero(step), Scalar::Float(_)),
            };
            if !is_known {
                let is_finite = self.name(Head::IsFinite, &[part])?;
                finite.push(self.number(&is_finite)?);
            }
        }
        match finite.is_empty() {
            true => Ok(None),
            false => self.all(finite).map(Some),
        }
    }

    /// These numbers, which count as a whole, and those of a start value where one of them is not finite.
    fn finite_or(&mut self, parts: &[&Held], others: &[&Held]) -> Result<Vec<Held>, &'static str> {
        let Some(is_finite) = self.are_finite(parts)? else {
            return Ok(parts.iter().map(|&part| part.clone()).collect());
        };
        let others = self.whole_or_none(others)?;
        let both = parts.iter().zip(&others);
        let both = both.map(|(part, other)| self.either(is_finite, part, other));
        both.collect()
    }

    /// Whether the cell at this place holds a value, where this step says whether it has one and this is what it has: not
    /// where that was never finite as a whole (FINITE-12).
    pub(super) fn holds_a_value(
        &mut self,
        (body, node): At,
        has: usize,
        value: &Held,
    ) -> Result<usize, &'static str> {
        let instance = self.bodies[body].state.and_then(|state| state.instance);
        let is_one = instance.is_some_and(|of| self.walk.is_one_on_the_gpu((of, node)));
        let whole = match &value.what {
            _ if is_one => None,
            What::Value => self.are_finite(&[value])?,
            What::Record(of) if of.names.of == Of::Vector => {
                self.are_finite(&of.fields.iter().collect::<Vec<_>>())?
            }
            _ => None,
        };
        match whole {
            Some(is_finite) => self.both(Some(has), is_finite),
            None => Ok(has),
        }
    }

    /// What the name of this expression shows in a body that a device computes for each element, where a `prev` looks back
    /// at it: what its cell holds after the tick (FINITE-16). In the blocks of the CPU no such number is left to the kernel.
    pub(super) fn shown(&mut self, at @ (body, node): At) -> Result<Held, &'static str> {
        let held = self.given(at);
        let name = self.walk.scoped.shown_cell_of(node);
        let name = name.filter(|_| self.for_a_device && self.walk.is_guarded);
        let Some(name) = name.filter(|_| self.bodies[body].state.is_some()) else {
            return Ok(held);
        };
        let Some(elements) = &self.elements else {
            return Ok(held);
        };
        if let Some(shown) = elements.shown.get(&at) {
            return Ok(shown.clone());
        }
        let round = std::mem::replace(&mut self.round, self.bodies[body].round);
        let shown = match self.can_be_other(&held)? {
            true => {
                let (has, before) = self.cell_of_each((body, name), "", &held)?;
                self.beside(&held, (has, &before))?
            }
            false => held,
        };
        self.round = round;
        let elements = self.elements.as_mut().expect("it has some");
        elements.shown.insert(at, shown.clone());
        Ok(shown)
    }

    /// Whether a number that is not finite can lie in a value of this kind.
    fn can_be_other(&mut self, held: &Held) -> Result<bool, &'static str> {
        let mut todo = vec![held];
        while let Some(held) = todo.pop() {
            self.more_parts(1)?;
            match &held.what {
                What::Value => {
                    let step = held.step.expect("a value has a step");
                    if matches!(self.zero(step), Scalar::Float(_)) {
                        return Ok(true);
                    }
                }
                What::Record(of) => todo.extend(&of.fields),
                What::Case(of) => todo.extend(of.payloads.iter().flat_map(|(_, of)| of)),
                _ => {}
            }
        }
        Ok(false)
    }

    /// This value, and for each part of it that is not finite what a cell holds at the same place, if this step says that it
    /// holds something and that is finite.
    fn beside(&mut self, new: &Held, (has, old): (usize, &Held)) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        let what = match (&new.what, &old.what) {
            (What::Value, What::Value) => {
                return Ok(self.finite_beside(&[new], (has, &[old]))?.remove(0));
            }
            (What::Record(of), What::Record(old)) => of.with(match of.names.of {
                Of::Vector => {
                    let [of, old] = [of, old].map(|of| of.fields.iter().collect::<Vec<_>>());
                    self.finite_beside(&of, (has, &old))?
                }
                _ => self.all_beside(&of.fields, (has, &old.fields))?,
            }),
            (What::Case(of), What::Case(old)) => {
                let mut payloads = Vec::new();
                for (case, payload) in &of.payloads {
                    let parts = match old.payload(*case) {
                        Some(there) => {
                            let is_it = self.is_the_case(old.case, *case)?;
                            let has = self.both(Some(has), is_it)?;
                            self.all_beside(payload, (has, there))?
                        }
                        None => payload.clone(),
                    };
                    payloads.push((*case, parts));
                }
                of.with(payloads)
            }
            _ => return Ok(new.clone()),
        };
        Ok(Held {
            what,
            step: new.step,
        })
    }

    fn all_beside(
        &mut self,
        new: &[Held],
        (has, old): (usize, &[Held]),
    ) -> Result<Vec<Held>, &'static str> {
        let both = new.iter().zip(old);
        let both = both.map(|(new, old)| self.beside(new, (has, old)));
        both.collect()
    }

    /// The same for numbers that count as a whole.
    fn finite_beside(
        &mut self,
        new: &[&Held],
        (has, old): (usize, &[&Held]),
    ) -> Result<Vec<Held>, &'static str> {
        let Some(is_finite) = self.are_finite(new)? else {
            return Ok(new.iter().map(|&part| part.clone()).collect());
        };
        let not = self.push(Step::Call(Op::Not, vec![is_finite]))?;
        let mut stays = self.both(Some(not), has)?;
        if let Some(is_finite) = self.are_finite(old)? {
            stays = self.both(Some(stays), is_finite)?;
        }
        let both = new.iter().zip(old);
        let both = both.map(|(new, old)| self.either(stays, old, new));
        both.collect()
    }
}
