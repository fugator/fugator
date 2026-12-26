//! A swap in a run (`69-swap`): the islands of the new version go on where those of the old one
//! were.

use super::{Running, Session, Version};
use crate::compute::{Firm, Roots, Side, carried, ended};
use crate::device;
use crate::part::FAULT;
use crate::port::{Owner, Reads};
use crate::scope::{Reader, Role, TimelineRead};

impl<'v> Version<'v> {
    pub(crate) fn side(&'v self) -> Side<'v> {
        Side {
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

    /// Whether an island beside `main` may read what was sent.
    fn reads_messages(&self) -> bool {
        let (scoped, main) = (&self.scoped, self.scoped.main(&self.tree));
        let in_main = |node: usize| {
            main.iter()
                .any(|&root| (root..scoped.ends[root]).contains(&node))
        };
        let mut roles = scoped.roles.iter().enumerate();
        roles.any(|(node, role)| {
            matches!(
                role,
                Role::Read(_)
                    | Role::Content { .. }
                    | Role::Fired(_)
                    | Role::Status { .. }
                    | Role::Look { .. }
                    | Role::Reads(TimelineRead {
                        by: Reader::Texture | Reader::Audio,
                        ..
                    })
            ) && !in_main(node)
        }) || (scoped.outside.islands.iter()).any(|island| !island.inputs.is_empty())
    }
}

impl Session {
    /// The run after a swap before the next tick of `main`: the new version, the second one, begins then,
    /// with the messages on their way, what the `Stored` hold, and in each island what the swap finds a
    /// place for (SWAP-03, SWAP-13). Where it finds none for a cell, the swap needs a word that confirms
    /// it, and without that there is no such run, and this one goes on (SWAP-01, SWAP-12, SWAP-14).
    pub(super) fn swapped(
        &self,
        [from, to]: [&Version<'_>; 2],
        confirm: bool,
    ) -> Result<Option<Self>, &'static str> {
        let sides = [from.side(), to.side()];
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
                if ended(sides[0], node, &before.cells) {
                    lost = Firm::Yes;
                }
                continue;
            };
            // To the model an island that goes on over a restart has computed a tick.
            if before.resumed && !before.cells.ran() {
                return Err(FAULT);
            }
            let bodies = [from.body(before.owner), to.body(island.owner)];
            let heads = [from.head(before.owner), to.head(island.owner)];
            let is_guarded = [from.is_guarded(before.owner), to.is_guarded(island.owner)];
            let roots = [0, 1].map(|k| Roots {
                head: heads[k],
                body: &bodies[k],
                is_guarded: is_guarded[k],
            });
            let of_island = carried(sides, roots, &before.cells, before.exact)?;
            // Only `main` has state on the GPU, and to it the model comes first.
            if let Some(reason) = of_island.untold.filter(|_| !confirm) {
                return Err(reason);
            }
            (island.cells, island.ticks) = (of_island.cells, before.ticks);
            lost = lost.max(of_island.lost);
        }
        // The model remembers in which tick of its old clock a message reaches an island.
        session.read_by.clone_from(&self.read_by);
        if from.reads_messages() {
            for before in &self.running {
                let by = session.read_by.entry(before.name.clone());
                by.or_insert(before.clock);
            }
        }
        let by_another = |island: &Running| {
            let by = session.read_by.get(&island.name);
            by.is_some_and(|&clock| clock != island.clock)
        };
        if to.reads_messages() && session.running.iter().any(by_another) {
            return Err(FAULT);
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
