//! `random`, `random2`, `random3`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`), lane by
//! lane; and those of them that give numbers, in a kernel.

use super::Walk;
use super::cells::{Element, Key};
use super::held::Held;
use super::kernel::{Around, At, Builder, Caller, NO_KERNEL};
use super::lifted::Texel;
use crate::Value;
use crate::column::{Column, Data, Mask};
use crate::identity::{Hash, Id, Made, Maker};
use crate::kernel::{Scalar, Step};
use crate::library::Vector;
use crate::part::FAULT;
use crate::scope::Role;

/// The box of the model where an operator is called as the value of a name, or in a method: the way
/// to its calls has a call that is no call site (RAND-02).
const CALL_SITES: &str = "call-sites";

impl Walk<'_, '_, '_> {
    /// The call site of a call (RAND-02): the text of its own place, behind those of the calls of
    /// the operators it stands in. A `fn` makes something of its place where it stands (FN-20), and
    /// an element of a `for-each` is no part of it.
    fn call_site(&self, (instance, id): Key) -> Result<String, &'static str> {
        self.site_behind(instance, vec![self.site(id)?])
    }

    /// The text of the place of this call.
    fn site(&self, id: usize) -> Result<&str, &'static str> {
        let site = self.scoped.sites.get(&id).ok_or(CALL_SITES)?;
        Ok(site)
    }

    /// The call site whose last parts are these, from the inside out, behind those of the calls that
    /// lead to this instance. In a recursion the model takes the way to the outermost call for that to each (#794).
    fn site_behind<'s>(
        &'s self,
        mut instance: usize,
        mut parts: Vec<&'s str>,
    ) -> Result<String, &'static str> {
        let mut recursive = Vec::new();
        loop {
            let frame = &self.frames[&instance];
            instance = match (frame.call(), frame.around()) {
                (Some((caller, call)), _) => {
                    if self.is_recursive(frame.base()) {
                        if recursive.contains(&frame.base()) {
                            return Err(FAULT);
                        }
                        recursive.push(frame.base());
                    }
                    parts.push(self.site(call)?);
                    caller
                }
                (None, Some(&(around, _))) => around,
                (None, None) => break,
            };
        }
        parts.reverse();
        Ok(parts.concat())
    }

    /// The elements of the `for-each` around this lane of an instance, the innermost first (ID-03).
    fn elements_around(&self, mut instance: usize, mut lane: usize) -> Vec<&Element> {
        let mut elements = Vec::new();
        loop {
            let frame = &self.frames[&instance];
            let held = self.cells.elements.get(&instance);
            let held = held.and_then(|held| held.get(lane)?.as_ref());
            elements.extend(held.or_else(|| frame.for_ids.get(lane)));
            (instance, lane) = match (frame.call(), frame.around()) {
                (Some((caller, _)), _) => (caller, lane),
                (None, Some((around, lanes))) => (*around, lanes[lane]),
                (None, None) => return elements,
            };
        }
    }

    /// Where and when a `new-id` makes the `Id` of each lane.
    fn places_of_ids(&self, at: Key, active: &[bool]) -> Result<Vec<Made>, &'static str> {
        let site = self.call_site(at)?;
        Ok(each(active, |lane| {
            let around = self.elements_around(at.0, lane);
            let around = around.iter().map(|of| (of.key.clone(), of.rank));
            let mut makers = self.makers.borrow_mut();
            let next = makers.len();
            Made {
                run: self.turn.run,
                site: site.clone(),
                tick: self.turn.since,
                elements: *makers.entry(around.collect()).or_insert(next),
            }
        }))
    }

    /// What `random` at this call site has mixed before its salts (RAND-04).
    fn before_the_salts(&self, site: &str) -> Hash {
        // The number of the tick since the start of the island in this run (RAND-03).
        before_the_salts(bits_of(site), self.turn.since)
    }

    /// What is mixed before the arguments of this call; nothing for a `hash`.
    pub(super) fn before_its_salts(
        &self,
        maker: Maker,
        at: Key,
    ) -> Result<Option<Hash>, &'static str> {
        match maker {
            Maker::Random | Maker::RandomVector(_) => {
                Ok(Some(self.before_the_salts(&self.call_site(at)?)))
            }
            _ => Ok(None),
        }
    }

    /// What this call gives; over rasters each a raster of what it gives for each texel (LIB-59).
    pub(super) fn compute_made(
        &mut self,
        at: Key,
        maker: Maker,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let nodes = self.arguments(id);
        if let Some(rasters) =
            self.over_rasters(&Texel::Made(maker, at), (instance, nodes), &active)?
        {
            return Ok(rasters);
        }
        // An `Id` holds its arguments, and the others go through each byte of a text.
        let text = nodes
            .iter()
            .map(|&k| self.computed((instance, k)).data.text());
        let text = text.fold(0, usize::saturating_add);
        match maker {
            Maker::NewId | Maker::IdOf => self.more_elements(text)?,
            _ => self.more_steps(text)?,
        }
        let args = nodes.iter().map(|&k| self.computed((instance, k)));
        self.made(at, maker, &args.collect::<Vec<_>>(), active)
    }

    /// What this call gives in each lane for these arguments.
    pub(super) fn made(
        &self,
        at: Key,
        maker: Maker,
        args: &[&Column],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let values = |lane: usize| -> Vec<Value> { args.iter().map(|of| of.value(lane)).collect() };
        let mixed = |mut hash: Hash, lane: usize| {
            args.iter().for_each(|of| of.data.mix(lane, &mut hash));
            hash
        };
        let before = self.before_its_salts(maker, at)?.unwrap_or_default();
        let data = match maker {
            Maker::Random | Maker::HashFloat => {
                Data::Float(each(&active, |lane| mixed(before, lane).float()))
            }
            // The number of a component is its last salt (RAND-01).
            Maker::RandomVector(count) => {
                let salted: Vec<_> = each(&active, |lane| mixed(before, lane));
                let component = |k: usize| {
                    Data::Float(
                        salted
                            .iter()
                            .map(|&of| {
                                let mut hash = of;
                                hash.word(k as u32);
                                hash.float()
                            })
                            .collect(),
                    )
                };
                Data::record(
                    &Vector::new(false, count).names(),
                    (0..count).map(component).collect(),
                    active.len(),
                )
            }
            Maker::NewId => {
                let made = self.places_of_ids(at, &active)?;
                let id = |lane: usize| Id::new(Some(made[lane].clone()), values(lane));
                Data::Id(each(&active, id))
            }
            Maker::IdOf => Data::Id(each(&active, |lane| Id::new(None, values(lane)))),
            Maker::Hash => Data::Int(each(&active, |lane| mixed(before, lane).int())),
            Maker::EventId => unreachable!("the checker stops at it"),
        };
        Ok(Column::new(data, active))
    }
}

impl Builder<'_, '_, '_, '_> {
    /// The call site of a call in a body, as [`Walk::call_site`].
    fn call_site(&self, (mut body, id): At) -> Result<String, &'static str> {
        let mut parts = vec![self.walk.site(id)?];
        let instance = loop {
            let of = &self.bodies[body];
            match (of.call, of.around) {
                (Some(Caller::Body((caller, call))), _) => {
                    parts.push(self.walk.site(call)?);
                    body = caller;
                }
                (Some(Caller::Outside((instance, call))), _) => {
                    parts.push(self.walk.site(call)?);
                    break instance;
                }
                // The delegate, or the function of an operation: its call is no call site.
                _ if matches!(self.walk.scoped.roles[of.code.start], Role::Defop(_)) => {
                    return Err(CALL_SITES);
                }
                (None, Around::Body(around)) => body = around,
                (None, Around::Outside(instance, _)) => break instance,
            }
        };
        self.walk.site_behind(instance, parts)
    }

    /// `random`, `random2`, `random3`, `hash` or `hash-float` over these arguments. What the first three have
    /// mixed before them is another number at each call and in each tick, and the kernel the same.
    pub(super) fn made(
        &mut self,
        at: At,
        maker: Maker,
        args: &[Held],
    ) -> Result<Held, &'static str> {
        let before = match maker {
            Maker::Random | Maker::RandomVector(_) if self.fed.is_some() => {
                let site = bits_of(&self.call_site(at)?);
                let before = self.walk.before_the_salts(&self.call_site(at)?);
                let hash = self.salts_of_a_sample(site, before.int())?;
                return self.mixed_after(hash, maker, args);
            }
            Maker::Random | Maker::RandomVector(_) => {
                Some(self.walk.before_the_salts(&self.call_site(at)?))
            }
            _ => None,
        };
        self.mixed_behind(before, maker, args)
    }

    /// The same behind what is mixed before the arguments.
    pub(super) fn mixed_behind(
        &mut self,
        before: Option<Hash>,
        maker: Maker,
        args: &[Held],
    ) -> Result<Held, &'static str> {
        if let Maker::NewId | Maker::IdOf | Maker::EventId = maker {
            return Err(NO_KERNEL);
        }
        let hash = match before {
            Some(before) => {
                let before = self.outside(Scalar::Int(before.int()))?;
                self.number(&before)?
            }
            None => self.push(Step::Literal(Scalar::Int(0)))?,
        };
        self.mixed_after(hash, maker, args)
    }

    /// The same behind what this step gives.
    fn mixed_after(
        &mut self,
        mut hash: usize,
        maker: Maker,
        args: &[Held],
    ) -> Result<Held, &'static str> {
        for arg in args {
            hash = self.mixed(hash, arg)?;
        }
        let given = match maker {
            Maker::Hash => Held::of_step(hash),
            // The number of a component is its last salt (RAND-01).
            Maker::RandomVector(count) => {
                let mut components = Vec::new();
                for k in 0..count {
                    let k = self.push(Step::Literal(Scalar::Int(k as i32)))?;
                    let salted = self.push(Step::Hash(hash, k))?;
                    components.push(Held::of_step(self.push(Step::HashFloat(salted))?));
                }
                self.record(Vector::new(false, count).names(), components)?
            }
            _ => Held::of_step(self.push(Step::HashFloat(hash))?),
        };
        self.with(given, args.iter().filter_map(|arg| arg.step))
    }
}

/// What stands in a hash for the text of a call site.
fn bits_of(site: &str) -> u32 {
    let mut text = Hash::default();
    text.text(site);
    text.bits()
}

/// What is mixed before the salts of a call at the site with these bits, in the tick of this number.
pub(super) fn before_the_salts(site: u32, tick: u64) -> Hash {
    let mut hash = Hash::default();
    // The seed of every island is 0 (RAND-03).
    for word in [0, site, tick as u32, (tick >> 32) as u32] {
        hash.word(word);
    }
    hash
}

/// One value for each lane; a lane that does not compute has that of one that does.
fn each<T: Clone, V: FromIterator<T>>(active: &[bool], value: impl Fn(usize) -> T) -> V {
    let first = active.iter().position(|&a| a).expect("a lane computes");
    let any = value(first);
    let lanes = active.iter().enumerate();
    lanes
        .map(|(lane, &a)| match a && lane != first {
            true => value(lane),
            false => any.clone(),
        })
        .collect()
}
