//! `random`, `new-id`, `id-of`, `hash` and `hash-float` (`75-identity`), lane by lane.

use super::cells::Key;
use super::{LANES, Walk};
use crate::Value;
use crate::column::{Column, Data};
use crate::identity::{Hash, Id, Maker};

/// The box of the model where an operator is called as the value of a name, or in a method: the way
/// to its calls has a call that is no call site (RAND-02).
const CALL_SITES: &str = "call-sites";

impl Walk<'_, '_, '_> {
    /// The call site of a call (RAND-02): the text of its own place, behind those of the calls of
    /// the operators it stands in. A `fn` makes something of its place where it stands (FN-20).
    fn call_site(&self, (instance, id): Key) -> Result<String, &'static str> {
        let sites = self.scoped.sites.as_ref().map_err(|&reason| reason)?;
        let mut parts = vec![sites.get(&id).ok_or(CALL_SITES)?.as_str()];
        let mut at = instance;
        loop {
            let frame = &self.frames[&at];
            if let Some(around) = frame.around().filter(|_| frame.is_fn(self.scoped)) {
                at = around;
                continue;
            }
            let Some((caller, call)) = frame.call() else {
                break;
            };
            parts.push(sites.get(&call).ok_or(CALL_SITES)?);
            at = caller;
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
        let tick = self.turn.k;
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
            Maker::Random => {
                let mut site = Hash::default();
                site.text(&self.call_site(at)?);
                let lanes = (0..LANES).map(|lane| {
                    let mut hash = Hash::default();
                    // The seed of every island is 0 (RAND-03, RAND-04).
                    for word in [0, site.bits(), tick as u32, (tick >> 32) as u32] {
                        hash.word(word);
                    }
                    mix(&mut hash, lane);
                    hash.float()
                });
                Data::Float(lanes.collect())
            }
            Maker::NewId => {
                let site = self.call_site(at)?;
                let made = || Some((site.clone(), tick));
                Data::Id(
                    (0..LANES)
                        .map(|lane| Id::new(made(), values(lane)))
                        .collect(),
                )
            }
            Maker::IdOf => Data::Id((0..LANES).map(|lane| Id::new(None, values(lane))).collect()),
            Maker::Hash => Data::Int((0..LANES).map(|lane| mixed(lane).int()).collect()),
            Maker::HashFloat => Data::Float((0..LANES).map(|lane| mixed(lane).float()).collect()),
            Maker::EventId => unreachable!("the checker stops at it"),
        };
        Ok(Column::new(data, active))
    }
}
