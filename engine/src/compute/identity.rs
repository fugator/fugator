//! `random`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`), lane by lane; and those of them
//! that give a number, in a kernel.

use super::Walk;
use super::cells::Key;
use super::held::Held;
use super::kernel::{Around, At, Builder, Caller, NO_KERNEL};
use crate::Value;
use crate::column::{Column, Data};
use crate::identity::{Hash, Id, Maker};
use crate::kernel::{Scalar, Step};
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

    pub(super) fn compute_made(
        &self,
        at: Key,
        maker: Maker,
        active: Vec<bool>,
    ) -> Result<Column, &'static str> {
        let (instance, id) = at;
        let args: Vec<&Column> = self
            .arguments(id)
            .iter()
            .map(|&k| self.computed((instance, k)))
            .collect();
        let values = |lane: usize| -> Vec<Value> { args.iter().map(|of| of.value(lane)).collect() };
        let mix = |hash: &mut Hash, lane: usize| {
            for of in &args {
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
        let nothing = Hash::default();
        let data = match maker {
            Maker::Random => {
                let before = self.before_the_salts(&self.call_site(at)?);
                Data::Float(each(&active, |lane| mixed(before, lane).float()))
            }
            Maker::NewId => {
                let site = self.call_site(at)?;
                let made = || Some((self.turn.run, site.clone(), self.turn.since));
                Data::Id(each(&active, |lane| Id::new(made(), values(lane))))
            }
            Maker::IdOf => Data::Id(each(&active, |lane| Id::new(None, values(lane)))),
            Maker::Hash => Data::Int(each(&active, |lane| mixed(nothing, lane).int())),
            Maker::HashFloat => Data::Float(each(&active, |lane| mixed(nothing, lane).float())),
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

    /// `random`, `hash` or `hash-float` over these arguments. What `random` has mixed before them is
    /// another number at each call and in each tick, and the kernel the same.
    pub(super) fn made(
        &mut self,
        at: At,
        maker: Maker,
        args: &[Held],
    ) -> Result<Held, &'static str> {
        let mut hash = match maker {
            Maker::Random => {
                let before = self.walk.before_the_salts(&self.call_site(at)?);
                let before = self.outside(Scalar::Int(before.int()))?;
                self.number(&before)?
            }
            Maker::Hash | Maker::HashFloat => self.push(Step::Literal(Scalar::Int(0)))?,
            Maker::NewId | Maker::IdOf | Maker::EventId => return Err(NO_KERNEL),
        };
        for arg in args {
            hash = self.mixed(hash, arg)?;
        }
        if maker != Maker::Hash {
            hash = self.push(Step::HashFloat(hash))?;
        }
        self.with(Held::of_step(hash), args.iter().filter_map(|arg| arg.step))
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
