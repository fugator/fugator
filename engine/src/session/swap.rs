//! A swap in a run (`69-swap`): the islands of the new version go on where those of the old one
//! were.

use std::rc::Rc;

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
        // With one clock and without an `:offset` each tick reads what it would have read without the swap.
        if was.clock == is.clock && !was.samples && !is.samples {
            return was.before.clone();
        }
        let before = match &was.before {
            Before::Swap(of) if self.post.has_read_all_before(of.at, &was.reads()) => {
                Before::Read(of.at)
            }
            before => before.clone(),
        };
        Before::Swap(Rc::new(Earlier {
            clock: was.clock,
            samples: was.samples,
            before,
            next: was.begun,
            first: is.begun,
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
        let mut session = Session::begin(to, self.number, self.now(), true)?;
        let mut lost = Firm::No;
        for before in &self.running {
            let mut islands = session.running.iter_mut();
            let Some(island) = islands.find(|island| island.name == before.name) else {
                let Owner::Island(index) = before.owner else {
                    unreachable!("every version has main")
                };
                let node = from.scoped.outside.islands[index].node;
                lost = lost.max(ended(sides[0], node, &before.cells));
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
                &before.cells,
                before.exact,
                &hints,
                ahead,
            )?;
            // Only `main` has state on the GPU, and to it the model comes first.
            if let Some(reason) = of_island.untold.filter(|_| !confirm) {
                return Err(reason);
            }
            (island.cells, island.ticks) = (of_island.cells, before.ticks);
            island.before = self.before(from, before, island);
            lost = lost.max(of_island.lost);
        }
        match lost {
            _ if confirm => {}
            Firm::Yes => return Ok(None),
            Firm::Disputed => return Err(FAULT),
            Firm::No => {}
        }
        let islands: Vec<Reads> = session.running.iter().map(Running::reads).collect();
        session.post.take_over(&self.post, sides, &islands)?;
        session.show.take_over(&self.show, [from, to])?;
        session.lights = self.lights.clone();
        session.sounds = match from.says_the_same(to) {
            true => self.sounds.clone(),
            false => {
                let devices = to.scoped.outside.sources.devices.iter();
                let devices = devices.zip(device::stay(sides)?);
                let stay = devices.filter(|(of, last)| of.is_a_source() && last.is_some());
                let stay: Vec<&str> = stay.map(|(of, _)| of.name.as_str()).collect();
                self.sounds.of_another_version(&stay)
            }
        };
        Ok(Some(session))
    }
}
