//! What a GPU body reads and no kernel computes with: times, sizes and texts (GPU-11). All texels have
//! the same one, so the CPU computes what comes of it, once, and the kernel gets a number or a `Bool`
//! from outside, as in `(* p.uv.x (seconds now))`. Of a keyword a kernel has a number that no other one
//! has; only `hash` asks for its text.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::held::{Held, What, number_of};
use super::kernel::{Around, At, Builder, NO_KERNEL, Slower};
use super::outside::Type;
use super::raster::size_of;
use crate::Value;
use crate::column::Data;
use crate::identity::words_of;
use crate::kernel::{Kernel, Mark, Outside, Raster, Scalar, Step};
use crate::op::Op;
use crate::time::Moment;

/// What the CPU computes over such values.
type Computes<'c, B> = dyn FnMut(&mut B, &[&Data]) -> Result<Data, &'static str> + 'c;

/// The same where that is no plain value, with the arguments that these came from.
type Finds<'c, B> = dyn FnMut(&mut B, &[Held], &[&Data]) -> Result<Held, &'static str> + 'c;

impl Builder<'_, '_, '_, '_> {
    /// What this gives over arguments that are the same in all texels.
    pub(super) fn computed_before(
        &mut self,
        args: &[Held],
        of: &mut Computes<'_, Self>,
    ) -> Result<Held, &'static str> {
        self.found_before(args, &mut |builder, _, known| {
            let value = of(builder, known)?;
            builder.held_outside(&value, 0, Type::Unknown)
        })
    }

    /// What this finds for arguments that are the same in all texels: where they are one of two, for each of the two.
    pub(super) fn found_before(
        &mut self,
        args: &[Held],
        of: &mut Finds<'_, Self>,
    ) -> Result<Held, &'static str> {
        if args.iter().any(|arg| matches!(arg.what, What::Unknown)) {
            return Ok(What::Unknown.into());
        }
        // One of two such values gives one of two results, and all that the same condition chooses go
        // together.
        let chosen = args.iter().find_map(|arg| match arg.what {
            What::Either(condition, _) => Some(condition),
            _ => None,
        });
        if let Some(condition) = chosen {
            self.more_parts(args.len())?;
            let mut steps = Vec::new();
            let [mut firsts, mut seconds] = [args.to_vec(), args.to_vec()];
            for (k, arg) in args.iter().enumerate() {
                if let What::Either(by, two) = &arg.what
                    && *by == condition
                {
                    (firsts[k], seconds[k]) = (two[0].clone(), two[1].clone());
                    steps.extend(arg.step);
                }
            }
            let a = self.found_before(&firsts, of)?;
            let b = self.found_before(&seconds, of)?;
            let held = self.either(condition, &a, &b)?;
            return self.with(held, steps);
        }
        let known = args.iter().map(|arg| match &arg.what {
            What::Same(of) => Some(Arc::clone(of.read())),
            What::Value => self.known(arg.step?).map(Arc::new),
            _ => None,
        });
        let known: Option<Vec<Arc<Data>>> = known.collect();
        let known = known.ok_or(NO_KERNEL)?;
        let held = of(
            self,
            args,
            &known.iter().map(|data| &**data).collect::<Vec<_>>(),
        )?;
        self.with(held, args.iter().filter_map(|arg| arg.step))
    }

    /// The value of a step that is the same in all texels, as a column of one lane; none where it
    /// hangs on the texel or on the round of a loop.
    pub(super) fn known(&self, step: usize) -> Option<Data> {
        Some(self.known_and_late(step)?.0)
    }

    /// The same, and whether a mark is needed on the way there: then another value may stand there later.
    fn known_and_late(&self, step: usize) -> Option<(Data, bool)> {
        if !self.needs.is_empty() {
            // The step may stand for a value that is not there yet.
            return None;
        }
        let (mut all, mut todo) = (BTreeSet::new(), vec![step]);
        while let Some(step) = todo.pop() {
            if !all.insert(step) {
                continue;
            }
            match self.steps.get(step)? {
                Step::Texel(_)
                | Step::Read(_)
                | Step::Words(..)
                | Step::Place(..)
                | Step::Loop(_)
                | Step::State(..)
                | Step::While(..)
                | Step::Next(..)
                | Step::After(..)
                | Step::Give(..) => return None,
                Step::Outside(k) => self.is_exact(*k),
                Step::Side(..) => _ = self.walk.now(),
                of => todo.extend(of.takes().into_iter().map(|(step, _)| step)),
            }
        }
        let mut place = vec![0; step + 1];
        for (k, &step) in all.iter().enumerate() {
            place[step] = k;
        }
        let steps = all.iter().map(|&step| {
            let mut of = self.steps[step].clone();
            of.renumber(&place);
            of
        });
        let steps: Vec<Step> = steps.collect();
        let marks = steps.iter().enumerate();
        let marks = marks.filter(|(_, step)| matches!(step, Step::Mark));
        let gives = Step::Give(
            vec![all.len() - 1],
            Vec::new(),
            marks.map(|(k, _)| k).collect(),
        );
        let kernel = Kernel {
            steps: steps.into_iter().chain([gives]).collect(),
            wholes: Vec::new(),
            colors: Vec::new(),
            gives_colors: Vec::new(),
            is_for_a_cell: false,
            mark: Mark::default(),
        };
        let rasters = self.rasters.iter().map(|of| Raster {
            sides: of.size.sides(),
            texels: of.texels().slice(),
        });
        let outside = Outside {
            values: &self.outside,
            rasters: &rasters.collect::<Vec<_>>(),
        };
        let mut traced = kernel.trace(&[1, 1], outside, 0..1);
        let is_late = traced.given.needed.contains(&true);
        let value = Data::of_a_kernel(traced.given.texels.pop()?);
        Some((value, is_late))
    }

    /// Whether a value that is the same in all texels hangs on one that is not there yet; none where only a texel can
    /// say so.
    pub(super) fn is_late(&self, held: &Held) -> Option<bool> {
        match held.step.filter(|_| self.is_marked(held)) {
            Some(step) => Some(self.known_and_late(step)?.1),
            None => Some(false),
        }
    }

    /// The value of all texels, as a column of one lane, where it is the same in all of them; none where
    /// it hangs on what is not computed yet.
    pub(super) fn alike(&mut self, held: &Held) -> Result<Option<Data>, &'static str> {
        match &held.what {
            What::Same(of) => return Ok(Some(Data::clone(of.read()))),
            What::Place(_) => return Err(NO_KERNEL),
            _ => {}
        }
        let Some(leaves) = self.leaves(held)? else {
            return Ok(None);
        };
        let parts = leaves.iter().map(|&leaf| self.known(leaf).map(Arc::new));
        let parts = parts.collect::<Option<Vec<_>>>().ok_or(NO_KERNEL)?;
        let parts = &mut parts.into_iter();
        // The number of a keyword that the text does not have stands for another one in another tick.
        self.walk.strangers();
        Ok(Some(self.walk.beside().data_of(held, parts, 1)))
    }

    /// Whether a mark was made on the way to this value.
    pub(super) fn is_marked(&self, held: &Held) -> bool {
        let (mut todo, mut parts) = (Vec::new(), vec![held]);
        while let Some(held) = parts.pop() {
            todo.extend(held.step);
            match &held.what {
                What::Record(of) => parts.extend(&of.fields),
                What::Case(of) => {
                    todo.push(of.case);
                    parts.extend(of.payloads.iter().flat_map(|(_, payload)| payload));
                }
                What::Either(condition, two) => {
                    todo.push(*condition);
                    parts.extend(two.iter());
                }
                _ => {}
            }
        }
        let mut met = BTreeSet::new();
        while let Some(step) = todo.pop() {
            match self.steps.get(step) {
                Some(Step::Mark) => return true,
                Some(of) if met.insert(step) => {
                    todo.extend(of.takes().into_iter().map(|(step, _)| step));
                }
                _ => {}
            }
        }
        false
    }

    /// The size with these sides.
    pub(super) fn size(&mut self, body: usize, sides: &[usize]) -> Result<Held, &'static str> {
        let sides = sides.iter().map(|&side| self.given((body, side)));
        let sides: Vec<Held> = sides.collect();
        self.computed_before(&sides, &mut |builder, sides| {
            let size = size_of(builder.walk.scoped.size, sides, 0)?;
            Ok(Data::Size(vec![size]))
        })
    }

    /// `now`, `tick-dt`, `tick-rate` or `wall-clock`.
    pub(super) fn moment(&mut self, at: At, moment: Moment) -> Result<Held, &'static str> {
        let rests_on_the_length = !matches!(moment, Moment::Now | Moment::WallClock);
        if moment == Moment::Now && self.has_times_in_words() {
            return self.now_of_a_sample();
        }
        let slower = match self.slower(at) {
            None => None,
            // Every element has its own.
            Some(Slower::Inside(_)) if rests_on_the_length => return Err(NO_KERNEL),
            Some(_) if rests_on_the_length && self.is_of_a_tick() => return Err(NO_KERNEL),
            Some(Slower::Inside(_)) => None,
            Some(Slower::Outside(every, lane)) => Some((every, lane)),
        };
        if moment == Moment::TickDt && self.is_of_a_tick() {
            return self.length_of_a_tick();
        }
        let value = self.walk.now().one_moment(at.1, moment, slower)?;
        self.held_outside(&value, 0, Type::Unknown)
    }

    /// The innermost `every-when` in whose body a node stands, as `Walk::slower`.
    pub(super) fn slower(&self, (body, node): At) -> Option<Slower> {
        match *self.walk.scoped.slower.get(node)? {
            Some(every) => Some(match self.owner(body, every) {
                Around::Outside(instance, lane) => Slower::Outside((instance, every), lane),
                Around::Body(owner) => Slower::Inside((owner, every)),
            }),
            None => self.bodies[body].slower,
        }
    }

    /// The step of what `hash` has after one more argument (RAND-05, RAND-06).
    pub(super) fn mixed(&mut self, hash: usize, value: &Held) -> Result<usize, &'static str> {
        match &value.what {
            // An enum is the number of its case, and behind it the values of its payload (IFACE-26).
            What::Case(of) => {
                let number = self.push(Step::Hash(hash, of.case))?;
                let mut hash = number;
                for (case, payload) in of.payloads.iter().filter(|(_, of)| !of.is_empty()) {
                    let here = self.is_the_case(of.case, *case)?;
                    let behind = self.mixed_one_by_one(number, payload)?;
                    hash = self.push(Step::If(here, behind, hash))?;
                }
                Ok(hash)
            }
            // A vector or a record is its components or fields, one after the other.
            What::Record(of) => self.mixed_one_by_one(hash, &of.fields),
            // Of the two that a texel chooses between, each.
            What::Either(condition, two) => {
                self.more_parts(1)?;
                let [a, b] = [&two[0], &two[1]].map(|of| self.mixed(hash, of));
                self.push(Step::If(*condition, a?, b?))
            }
            // A time. It is another one in the next tick, and the kernel the same.
            What::Same(of) => {
                let mut hash = hash;
                for word in words(&of.read().value(0)) {
                    let word = self.outside(Scalar::Int(word))?;
                    let word = self.number(&word)?;
                    hash = self.push(Step::Hash(hash, word))?;
                }
                Ok(hash)
            }
            What::Keyword => {
                let word = value.step.expect("a value has a step");
                // One of those that stand in the text, or of the strangers.
                let mut all = BTreeSet::new();
                let mut mixed = None;
                let keywords = self.keywords().map(|(first, text)| (first, text.into()));
                let mut keywords: Vec<(usize, Arc<str>)> = keywords.collect();
                keywords.extend(self.walk.strangers());
                for (first, text) in keywords {
                    let here = match all.insert(Arc::clone(&text)) {
                        true => self.mixed_with(hash, &text)?,
                        false => continue,
                    };
                    mixed = Some(match mixed {
                        None => here,
                        Some(others) => {
                            let first = self.push(Step::Literal(number_of(first)))?;
                            let is_it = self.push(Step::Call(Op::Equal, vec![word, first]))?;
                            self.push(Step::If(is_it, here, others))?
                        }
                    });
                }
                mixed.ok_or(NO_KERNEL)
            }
            _ => {
                let value = self.number(value)?;
                self.push(Step::Hash(hash, value))
            }
        }
    }

    /// The same after each of these values.
    fn mixed_one_by_one(&mut self, hash: usize, of: &[Held]) -> Result<usize, &'static str> {
        self.more_parts(of.len())?;
        of.iter()
            .try_fold(hash, |hash, value| self.mixed(hash, value))
    }

    /// The same after a keyword.
    fn mixed_with(&mut self, hash: usize, text: &str) -> Result<usize, &'static str> {
        let mut hash = hash;
        for word in words(&Value::Keyword(text.into())) {
            let word = self.push(Step::Literal(Scalar::Int(word)))?;
            hash = self.push(Step::Hash(hash, word))?;
        }
        Ok(hash)
    }
}

/// The words of a value that `hash` mixes, as a kernel holds them.
fn words(value: &Value) -> Vec<i32> {
    let mut words = Vec::new();
    words_of(value, &mut |word| words.push(word.cast_signed()));
    words
}
