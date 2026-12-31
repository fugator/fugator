//! A swap in a run (`69-swap`): the islands of the new version go on where those of the old one
//! were.

use std::rc::Rc;
use std::sync::Arc;

use super::{Running, Session, Version};
use crate::compute::{Ahead, Firm, Roots, SideOf, carried, ended, said};
use crate::device;
use crate::earlier::{Before, Earlier, Reads};
use crate::part::FAULT;
use crate::port::Owner;

impl<'v> Version<'v> {
    pub(crate) fn side(&self) -> SideOf<'_, 'v> {
        SideOf {
            tree: &self.tree,
            modules: self.modules,
            scoped: &self.scoped,
            checked: &self.checked,
        }
    }

    /// The expressions of an island, without its inputs.
    fn body(&self, owner: Owner) -> Vec<usize> {
        match owner {
            Owner::Island(k) => self.scoped.outside.islands[k].body.clone(),
            _ => self.scoped.main(&self.tree),
        }
    }

    /// The form at whose head an island names what it reads.
    fn head(&self, owner: Owner) -> Option<usize> {
        match owner {
            Owner::Island(k) => Some(self.scoped.outside.islands[k].node),
            _ => None,
        }
    }

    /// Whether the cells of this island take no number that is not finite (ISLAND-43).
    fn is_guarded(&self, owner: Owner) -> bool {
        match owner {
            Owner::Island(k) => !self.scoped.outside.islands[k].takes_everything(&self.tree),
            _ => true,
        }
    }
}

/// What the islands are in whose cells a swap finds its places: what an island gives, its head, and whether it is guarded.
struct Bodies {
    bodies: [Vec<usize>; 2],
    heads: [Option<usize>; 2],
    are_guarded: [bool; 2],
}

impl Bodies {
    /// Those of an island in two versions.
    fn of(versions: [&Version<'_>; 2], owners: [Owner; 2]) -> Bodies {
        Bodies {
            bodies: [0, 1].map(|k| versions[k].body(owners[k])),
            heads: [0, 1].map(|k| versions[k].head(owners[k])),
            are_guarded: [0, 1].map(|k| versions[k].is_guarded(owners[k])),
        }
    }

    fn roots(&self) -> [Roots<'_>; 2] {
        [0, 1].map(|k| Roots {
            head: self.heads[k],
            body: &self.bodies[k],
            is_guarded: self.are_guarded[k],
        })
    }
}

/// What a swap from the first of these versions to the second one finds in their texts, before its tick comes.
pub(super) fn ahead<'v>(versions: [&Version<'v>; 2]) -> Ahead<'v> {
    let [old, new] = versions.map(|version| &version.scoped.outside.islands);
    let islands = old.iter().enumerate().filter_map(|(k, island)| {
        let there = new.iter().position(|of| of.name == island.name)?;
        Some([k, there].map(Owner::Island))
    });
    let owners = std::iter::once([Owner::Main; 2]).chain(islands);
    let bodies: Vec<Bodies> = owners.map(|owners| Bodies::of(versions, owners)).collect();
    let roots: Vec<[Roots<'_>; 2]> = bodies.iter().map(Bodies::roots).collect();
    Ahead::of(versions.map(Version::side), &roots)
}

impl Session {
    /// What an island was before this swap, over which it goes on as the second one.
    fn before(&self, version: &Version<'_>, was: &Running, is: &Running) -> Before {
        // With one clock and without an `:offset` each tick reads what it would have read without the swap, unless a tick
        // of before begins only after the swap.
        let (clock, goes_on) = (was.pulse.clock(), is.pulse.clock());
        let never_waits = clock.pace.is_none();
        if clock == goes_on && never_waits && !was.samples && !is.samples {
            return was.before.clone();
        }
        let before = match &was.before {
            Before::Swap(of) if self.post.has_read_all_before(of.at, &was.reads()) => {
                Before::Read(of.at, of.first)
            }
            before => before.clone(),
        };
        Before::Swap(Arc::new(Earlier {
            clock: clock.clone(),
            samples: was.samples,
            before,
            next: was.pulse.begun(),
            first: is.pulse.begun(),
            at: self.now(),
            offsets: (self.post).offsets(&version.tree, &version.scoped.outside, was.owner),
            latest: self.post.latest(),
        }))
    }

    /// The run after a swap before the next tick of `main`: the new version, the second one, begins then,
    /// with the messages on their way, what the `Stored` hold, and in each island what the swap finds a
    /// place for (SWAP-03, SWAP-13). Where it finds none for a cell, the swap needs a word that confirms
    /// it, and without that there is no such run, and this one goes on (SWAP-01, SWAP-12, SWAP-14). What is known of the
    /// two texts [`ahead`] of it makes only a difference to how long this takes.
    pub(super) fn swapped<'v>(
        &self,
        [from, to]: [&Version<'v>; 2],
        confirm: bool,
        ahead: &mut Ahead<'v>,
    ) -> Result<Option<Self>, &'static str> {
        let sides = [from.side(), to.side()];
        let hints = Rc::new(said(sides)?.hints);
        self.post.fits(sides)?;
        let computer = self.computer_at(self.now());
        let mut session = Session::begin(to, self.number, self.now(), true, &computer)?;
        let mut lost = Firm::No;
        for before in &self.running {
            let mut islands = session.running.iter_mut();
            let Some(island) = islands.find(|island| island.name == before.name) else {
                let Owner::Island(index) = before.owner else {
                    unreachable!("every version has main")
                };
                let node = from.scoped.outside.islands[index].node;
                if ended(sides[0], node, &before.cells.settled()) {
                    lost = Firm::Yes;
                }
                continue;
            };
            // To the model an island that goes on over a restart has computed a tick.
            if before.resumed && !before.cells.ran() {
                return Err(FAULT);
            }
            let bodies = Bodies::of([from, to], [before.owner, island.owner]);
            let of_island = carried(
                sides,
                bodies.roots(),
                &before.cells.settled(),
                before.exact,
                &hints,
                ahead,
            )?;
            // Only `main` has state on the GPU, and to it the model comes first.
            if let Some(reason) = of_island.untold.filter(|_| !confirm) {
                return Err(reason);
            }
            (island.cells, island.ticks) = (of_island.cells, before.ticks);
            (island.last, island.rests) = (before.last, before.rests);
            (island.long, island.quiet) = (before.long, before.quiet);
            island.before = self.before(from, before, island);
            lost = lost.max(of_island.lost);
        }
        if !confirm {
            if lost == Firm::Yes {
                return Ok(None);
            }
            if let Some(reason) = lost.stops() {
                return Err(reason);
            }
        }
        let islands: Vec<Reads> = session.running.iter().map(Running::reads).collect();
        session.post.take_over(&self.post, sides, &islands)?;
        session.show.take_over(&self.show, [from, to])?;
        session.lights = self.lights.clone();
        session.is_put_out = self.is_put_out;
        session.sounds = match from.says_the_same(to) {
            true => self.sounds.clone(),
            false => {
                let devices = to.scoped.outside.sources.devices.iter();
                let devices = devices.zip(device::stay(sides));
                let stay = devices.filter(|(of, last)| of.is_a_source() && last.is_some());
                let stay: Vec<&str> = stay.map(|(of, _)| of.name.as_str()).collect();
                self.sounds.of_another_version(&stay)
            }
        };
        Ok(Some(session))
    }
}

#[cfg(test)]
mod tests {
    use super::ahead;
    use crate::compute::Ahead;
    use crate::island::Clock;
    use crate::kernel::By;
    use crate::pace::Computer;
    use crate::session::{self, Session};
    use crate::{Given, Program, Recording, Version, of_versions};

    /// SWAP-03, SWAP-13: what is gathered before a swap makes no difference to what comes over in it. The islands here have
    /// operators and sequences in common, each with a state of its own.
    #[test]
    fn what_is_known_ahead_changes_nothing() {
        let adds = "(defop adds [(n Int)] -> Int (let [m (+ (prev m 0) n)] m))\n";
        let island = |name: &str, n: usize| {
            format!(
                "(defisland {name} :tick 60 :out [(o Int :init 0) (q Int :init 0)]\n\
                 \u{20} (let [a (adds {n}) b (for-each [x [1 2] :key x] (+ (adds x) a)) c (adds 2)]\n\
                 \u{20}   (send (fold a b (fn [y z] (+ y z))) -> o)\n\
                 \u{20}   (sequence (send c -> q) (wait 0.4) (let [d (adds 5)] (send d -> q)))))\n"
            )
        };
        let main = "(let [c (adds 7) d (if (< c 200) (let [e (+ (prev e 0) 1)] e) 5)]\n\
                    \u{20} [c d (port a o) (port a q) (port b o) (port b q)])";
        let [a, b] = ["a", "b"].map(|name| [1, 3].map(|n| island(name, n)));
        let first = format!("{adds}{}{}{main}", a[0], b[1]);
        let others = [
            format!("{adds}{}{}{main}", a[1], b[0]),
            format!("{adds}{}{}{}", b[1], a[0], main.replace('7', "9")),
            format!("{}{}{}{main}", adds.replace("m 0", "m 1"), b[1], a[1]),
        ];
        let computed = |session: &mut Session, version: &Version<'_>, ticks: u64| {
            let mut given = session::Given::default();
            while let Some(now) = session.next_before(Some(Clock::DISPLAY.due(ticks))) {
                let computed = session.compute(version, now, &mut given, &mut By::of(None), None);
                assert!(computed.is_ok());
            }
            given.ticks
        };
        for [from, to] in others.iter().flat_map(|of| [[&first, of], [of, &first]]) {
            let texts = [&**from, &**to];
            let given = Given::new(Program::new(texts[0]));
            let outcome = of_versions(&texts, &[], given, &Recording::ticks(1), |block, _, _| {
                let versions = [&block.versions[0], &block.versions[1]];
                let mut session = Session::begin(versions[0], 0, 0, true, &Computer::default())?;
                let before = computed(&mut session, versions[0], 20);
                assert_eq!(before.len(), 20);
                let [known, alone] = [ahead(versions), Ahead::default()].map(|mut ahead| {
                    let after = session.swapped(versions, true, &mut ahead).unwrap();
                    computed(&mut after.unwrap(), versions[1], 40)
                });
                assert_eq!(known.len(), 20);
                assert_eq!(known, alone, "{from}\n{to}");
                Ok(())
            });
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    }
}
