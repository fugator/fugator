//! A swap or a restart in a gap: while an island is behind, the next version comes. Of the ticks that were due before it the
//! island computes the last one, if none is due behind it by the time the island computes again (LAG-02, LAG-08, LAG-12),
//! and which are due then the versions to come say. So they are tried first.

use std::collections::VecDeque;

use super::swap::ahead;
use super::{Session, Version};
use crate::block::{Kind, Stage};

/// The question of the model at a swap that finds a place for everything only with or only without the last tick before it.
const LAST_TICK: &str = "NR-253";
/// The box of the model for a second swap in a gap of which the same holds for a tick between the two.
const LATER_SWAP: &str = "lag-swaps";

/// What a run knows of the stages to come before the ticks have run that wait for the end of a gap.
#[derive(Default)]
pub(super) struct Gap {
    /// See [`Gap::is_tried`].
    is_tried: bool,
    /// Whether it leads to the new version, and each one after it, as far as they have been tried.
    lead: VecDeque<bool>,
}

impl Gap {
    /// Whether the stage that comes next has been tried since the one before it.
    pub(super) fn is_tried(&self) -> bool {
        self.is_tried
    }

    /// Whether the versions to come say which of the ticks before `end` run that have not run yet.
    pub(super) fn is_open(&self, session: &Session, end: i128) -> bool {
        !self.is_tried && session.waits_until(end).is_some()
    }

    /// Finds out with the stages to come, the first of which comes at `end`, when each island has its first tick after that,
    /// in the first version that has one before it ends itself, and tells the islands. `reads` gives the version of a stage
    /// as one that comes after another version.
    pub(super) fn tries<'s, 'v: 's>(
        &mut self,
        session: &mut Session,
        mut version: &'s Version<'v>,
        stages: &[Stage],
        end: i128,
        reads: &mut dyn FnMut(&Stage, &Version<'v>) -> Result<&'s Version<'v>, &'static str>,
    ) -> Result<(), &'static str> {
        (self.is_tried, self.lead) = (true, VecDeque::new());
        let waits = session.waits_until(end).unwrap_or(end);
        let mut firsts: Vec<Option<i128>> = vec![None; session.running.len()];
        // To try them nothing runs, and afterwards each island is where it was.
        let islands = session.running.iter();
        let were: Vec<_> = islands.map(|of| (of.pulse.clone(), of.ticks)).collect();
        let show = session.show.clone();
        session.leaves_out(end);
        let (mut trial, mut now) = (None, end);
        for (k, stage) in stages.iter().enumerate() {
            let from = trial.as_ref().unwrap_or(&*session);
            let to = reads(stage, version)?;
            let after = match stage.kind {
                Kind::Swap => {
                    from.swapped([version, to], stage.confirm, &mut ahead([version, to]))?
                }
                Kind::Restart => {
                    let number = from.number + 1;
                    Some(Session::begin(to, number, now, true, &from.computer)?)
                }
            };
            self.lead.push_back(after.is_some());
            if after.is_some() {
                (trial, version) = (after, to);
            }
            let from = trial.as_ref().unwrap_or(&*session);
            let next = stages.get(k + 1).map(|next| from.comes_at(next));
            for (island, first) in session.running.iter().zip(&mut firsts) {
                let there = from.running.iter().find(|of| of.name == island.name);
                let due = there.map(|of| of.pulse.is_known());
                *first = first.or(due.filter(|due| next.is_none_or(|next| *due < next)));
            }
            now = match next {
                Some(next) if next <= waits => next,
                _ => break,
            };
            trial.as_mut().unwrap_or(&mut *session).leaves_out(now);
        }
        session.show = show;
        for (island, (pulse, ticks)) in session.running.iter_mut().zip(were) {
            (island.pulse, island.ticks) = (pulse, ticks);
        }
        for (island, first) in session.running.iter_mut().zip(firsts) {
            island.pulse.ends(end, first);
        }
        Ok(())
    }

    /// The next stage has come, and this says whether it has led to the new version.
    pub(super) fn passes(&mut self, has_led: bool) -> Result<(), &'static str> {
        let waited = std::mem::take(&mut self.is_tried);
        match self.lead.pop_front() {
            Some(would_lead) if would_lead != has_led => match waited {
                true => Err(LAST_TICK),
                false => Err(LATER_SWAP),
            },
            _ => Ok(()),
        }
    }
}

impl Session {
    /// When this stage comes: before the tick of `main` with its number.
    pub(super) fn comes_at(&self, stage: &Stage) -> i128 {
        self.main().pulse.clock().due(stage.after as u64)
    }

    /// When the last island begins its last tick due before `end` of those that have not begun theirs, if there is one.
    fn waits_until(&self, end: i128) -> Option<i128> {
        let pulses = self.running.iter().map(|island| &island.pulse);
        pulses.filter_map(|pulse| pulse.waits_until(end)).max()
    }
}
