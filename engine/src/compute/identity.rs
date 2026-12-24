//! `random`, `random2`, `random3`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`), lane by
//! lane; and those of them that give numbers, in a kernel.

use super::Walk;
use super::cells::Key;
use super::held::Held;
use super::kernel::{Around, At, Builder, Caller, NO_KERNEL};
use super::lifted::Texel;
use crate::Value;
use crate::column::{Column, Data};
use crate::identity::{Hash, Id, Maker};
use crate::kernel::{Scalar, Step};
use crate::library::Vector;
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
        let sites = self.scoped.sites.as_ref().map_err(|&reason| reason)?;
        sites.get(&id).map(String::as_str).ok_or(CALL_SITES)
    }

    /// The call site whose last parts are these, from the inside out, behind those of the calls that
    /// lead to this instance.
    fn site_behind<'s>(
        &'s self,
        mut instance: usize,
        mut parts: Vec<&'s str>,
    ) -> Result<String, &'static str> {
        loop {
            let frame = &self.frames[&instance];
            instance = match (frame.call(), frame.around()) {
                (Some((caller, call)), _) => {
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

    /// What `random` at this call site has mixed before its salts (RAND-04).
    fn before_the_salts(&self, site: &str) -> Hash {
        let mut text = Hash::default();
        text.text(site);
        // The number of the tick since the start of the island in this run (RAND-03).
        let tick = self.turn.since;
        let mut hash = Hash::default();
        // The seed of every island is 0 (RAND-03).
        for word in [0, text.bits(), tick as u32, (tick >> 32) as u32] {
            hash.word(word);
        }
        hash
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
        active: Vec<bool>,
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
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let values = |lane: usize| -> Vec<Value> { args.iter().map(|of| of.value(lane)).collect() };
        let mix = |hash: &mut Hash, lane: usize| {
            for of in args {
                match of.data.cases() {
                    // An enum without a payload is the number of its case (RAND-05).
                    Some(cases) => hash.word(cases[lane] as u32),
                    None => hash.value(&of.value(lane)),
                }
            }
        };
        let mixed = |mut hash: Hash, lane: usize| {
            mix(&mut hash, lane);
            hash
        };
        let before = self.before_its_salts(maker, at)?.unwrap_or_default();
        let data = match maker {
            Maker::Random | Maker::HashFloat => {
                Data::Float(each(&active, |lane| mixed(before, lane).float()))
            }
            // The number of a component is its last salt (RAND-01).
            Maker::RandomVector(count) => {
                let salted = each(&active, |lane| mixed(before, lane));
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
                let of = Vector {
                    of_int: false,
                    count,
                };
                Data::record(
                    &of.names(),
                    (0..count).map(component).collect(),
                    active.len(),
                )
            }
            Maker::NewId => {
                let site = self.call_site(at)?;
                let made = || Some((self.turn.run, site.clone(), self.turn.since));
                Data::Id(each(&active, |lane| Id::new(made(), values(lane))))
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
        let mut hash = match before {
            Some(before) => {
                let before = self.outside(Scalar::Int(before.int()))?;
                self.number(&before)?
            }
            None => self.push(Step::Literal(Scalar::Int(0)))?,
        };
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
                let of = Vector {
                    of_int: false,
                    count,
                };
                self.record(of.names(), components)?
            }
            _ => Held::of_step(self.push(Step::HashFloat(hash))?),
        };
        self.with(given, args.iter().filter_map(|arg| arg.step))
    }
}

/// One value for each lane; a lane that does not compute has that of one that does.
fn each<T: Clone>(active: &[bool], value: impl Fn(usize) -> T) -> Vec<T> {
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
