//! A swap in a run (`69-swap`): the islands of the new version go on where those of the old one
//! were.
//!
//! The model keeps what ends with a swap and gives it to a later version in which it comes back:
//! the messages of a port, and the number of the first tick of an island. No
//! rule says that, and so the engine stops there ([`FAULT`]), as it does where an island gets
//! another clock and reads what was sent before.

use super::{Running, Session, Version};
use crate::compute::{Carried, Side, carried, ended};
use crate::part::FAULT;
use crate::port::{Owner, Reads};
use crate::scope::Role;

impl<'v> Version<'v> {
    pub(super) fn side(&'v self) -> Side<'v> {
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

    /// Whether it is an island whose head names what it reads.
    fn has_inputs(&self, owner: Owner) -> bool {
        matches!(owner, Owner::Island(k) if !self.scoped.outside.islands[k].inputs.is_empty())
    }

    /// Whether an island beside `main` may read what was sent, or anything makes a value of the
    /// number of its tick.
    fn counts_ticks(&self) -> bool {
        let (scoped, main) = (&self.scoped, self.scoped.main(&self.tree));
        let in_main = |node: usize| {
            main.iter()
                .any(|&root| (root..scoped.ends[root]).contains(&node))
        };
        let roles = scoped.roles.iter().enumerate();
        let mut others = roles.filter(|&(node, _)| !in_main(node));
        let made = |role: &Role| matches!(role, Role::Make(of) if of.reads_its_place());
        scoped.roles.iter().any(made)
            || others.any(|(_, role)| {
                matches!(
                    role,
                    Role::Read(_) | Role::Count(_) | Role::Content { .. } | Role::Fired(_)
                )
            })
            || !(scoped.outside.islands.iter()).all(|island| island.inputs.is_empty())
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
        let mut session = Session::begin(to, self.number, self.now(), Vec::new(), true)?;
        let (mut lost, mut doubtful, mut unseen) = (false, false, false);
        session.gone.clone_from(&self.gone);
        for before in &self.running {
            let mut islands = session.running.iter_mut();
            let Some(island) = islands.find(|island| island.name == before.name) else {
                let Owner::Island(index) = before.owner else {
                    unreachable!("every version has main")
                };
                let node = from.scoped.outside.islands[index].node;
                let of_island = ended(sides[0], node, &before.cells);
                lost |= of_island.0;
                doubtful |= of_island.1;
                doubtful |= before.cells.ran() && from.has_inputs(before.owner);
                session.gone.insert(before.name.clone());
                continue;
            };
            // To the model an island that goes on over a restart has computed a tick.
            let unlike = island.clock != before.clock && to.counts_ticks()
                || before.resumed && !before.cells.ran();
            if unlike {
                return Err(FAULT);
            }
            let roots = [from.body(before.owner), to.body(island.owner)];
            let of_island = carried(sides, [&roots[0], &roots[1]], &before.cells)?;
            let Carried { cells, .. } = of_island;
            (island.cells, island.first) = (cells, before.first);
            lost |= of_island.lost;
            doubtful |= of_island.doubtful;
            unseen |= of_island.unseen;
            // To the model an input is a cell, which has no place in the body.
            if before.cells.ran() && from.has_inputs(before.owner) {
                return Err(FAULT);
            }
        }
        let is_back = |island: &Running| self.gone.contains(&island.name);
        if session.running.iter().any(is_back) {
            return Err(FAULT);
        }
        if !confirm && lost {
            return Ok(None);
        }
        // The model takes for state what is none, and so it may see a loss, or finds no place for what
        // has one.
        if unseen || !confirm && doubtful {
            return Err(FAULT);
        }
        let islands: Vec<Reads> = session.running.iter().map(Running::reads).collect();
        session.post.take_over(&self.post, sides, &islands)?;
        let new = (&to.scoped, &to.checked);
        session.show.take_over(&self.show, &from.scoped, new)?;
        Ok(Some(session))
    }
}
