//! `random`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`), lane by lane.

use super::Walk;
use super::cells::Key;
use crate::Value;
use crate::column::{Column, Data};
use crate::identity::{Hash, Id, Maker};
use crate::library::Vector;

/// The box of the model where an operator is called as the value of a name, or in a method: the way
/// to its calls has a call that is no call site (RAND-02).
const CALL_SITES: &str = "call-sites";

impl Walk<'_, '_, '_> {
    /// The call site of a call (RAND-02): the text of its own place, behind those of the calls of
    /// the operators it stands in. A `fn` makes something of its place where it stands (FN-20), and
    /// an element of a `for-each` is no part of it.
    fn call_site(&self, (instance, id): Key) -> Result<String, &'static str> {
        let sites = self.scoped.sites.as_ref().map_err(|&reason| reason)?;
        let mut parts = vec![sites.get(&id).ok_or(CALL_SITES)?.as_str()];
        let mut at = instance;
        loop {
            let frame = &self.frames[&at];
            at = match (frame.call(), frame.around()) {
                (Some((caller, call)), _) => {
                    parts.push(sites.get(&call).ok_or(CALL_SITES)?);
                    caller
                }
                (None, Some(&(around, _))) => around,
                (None, None) => break,
            };
        }
        parts.reverse();
        Ok(parts.concat())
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
        // The number of the tick since the start of the island in this run (RAND-03).
        let tick = self.turn.since;
        let mix = |hash: &mut Hash, lane: usize| {
            for of in &args {
                match of.data.cases() {
                    // An enum without a payload is the number of its case (RAND-05).
                    Some(cases) => hash.word(cases[lane] as u32),
                    None => hash.value(&of.value(lane)),
                }
            }
        };
        let mixed = |lane: usize| {
            let mut hash = Hash::default();
            mix(&mut hash, lane);
            hash
        };
        let data = match maker {
            Maker::Random | Maker::RandomVector(_) => {
                let mut site = Hash::default();
                site.text(&self.call_site(at)?);
                let salted = each(&active, |lane| {
                    let mut hash = Hash::default();
                    // The seed of every island is 0 (RAND-03, RAND-04).
                    for word in [0, site.bits(), tick as u32, (tick >> 32) as u32] {
                        hash.word(word);
                    }
                    mix(&mut hash, lane);
                    hash
                });
                let floats = |of: &dyn Fn(Hash) -> f32| {
                    Data::Float(salted.iter().map(|&hash| of(hash)).collect())
                };
                match maker {
                    // The number of a component is its last salt (RAND-01).
                    Maker::RandomVector(count) => {
                        let component = |k: usize| {
                            floats(&|mut hash: Hash| {
                                hash.word(k as u32);
                                hash.float()
                            })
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
                    _ => floats(&Hash::float),
                }
            }
            Maker::NewId => {
                let site = self.call_site(at)?;
                let made = || Some((self.turn.run, site.clone(), tick));
                Data::Id(each(&active, |lane| Id::new(made(), values(lane))))
            }
            Maker::IdOf => Data::Id(each(&active, |lane| Id::new(None, values(lane)))),
            Maker::Hash => Data::Int(each(&active, |lane| mixed(lane).int())),
            Maker::HashFloat => Data::Float(each(&active, |lane| mixed(lane).float())),
            Maker::EventId => unreachable!("the checker stops at it"),
        };
        Ok(Column::new(data, active))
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
