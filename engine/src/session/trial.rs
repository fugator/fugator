//! The first ticks of a version that is to come, computed once for nothing while the one before plays on: beside the others,
//! behind a tick of `main`, on its thread and with its device. Only they say whether the engine can go on with the version,
//! and on a GPU they compile its shaders. So when it comes, nobody waits for its first picture (LAG-10).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::thread;

use super::live::{Takes, Until, with_loaded};
use super::{Session, Version};
use crate::island::Clock;
use crate::kernel::By;
use crate::play::Incoming;

/// How far it is with the trial of a version.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tries {
    /// It has had none, so many ticks of `show` after it was ready.
    NotYet(u32),
    Runs,
    /// The engine can go on with it, and need not wait for its first ticks where they take long.
    IsSure,
    /// There is none, so these say it.
    IsNotSure,
}

impl Tries {
    /// So long someone who has saved a version waits for its trial.
    const PATIENCE: u32 = 120;

    /// Whether the version can come.
    pub(super) fn is_done(self) -> bool {
        matches!(self, Tries::IsSure | Tries::IsNotSure)
    }

    /// One more tick of `show` has passed.
    pub(super) fn goes_on(self) -> Tries {
        match self {
            Tries::NotYet(ticks) if ticks < Tries::PATIENCE => Tries::NotYet(ticks + 1),
            Tries::NotYet(_) => Tries::IsNotSure,
            other => other,
        }
    }
}

/// The run as it would go on with the version now.
pub(super) struct Trial<'s> {
    pub(super) session: Session,
    pub(super) version: Arc<Version<'s>>,
    /// How the wall clock stands, where a line has said so.
    pub(super) clock: Option<Incoming>,
    /// What stands in the files that the version reads anew. To read that can take long, too.
    pub(super) loaded: Arc<Vec<Incoming>>,
    pub(super) takes: Takes<'s>,
}

/// An island of which the first tick has been tried.
pub(super) struct HasBeenTried {
    pub(super) name: String,
    pub(super) takes_long: bool,
}

/// The islands that have computed, or why the engine stops at one; or the fault of the engine that it has met.
pub(super) type Tried = thread::Result<Result<Vec<HasBeenTried>, &'static str>>;

impl<'s> Trial<'s> {
    pub(super) fn goes(self, by: &mut By<'s>) -> Tried {
        catch_unwind(AssertUnwindSafe(move || {
            let Trial {
                mut session,
                version,
                clock,
                loaded,
                takes,
            } = self;
            let k = Clock::SHOW.first_from(session.now());
            let come = with_loaded(&loaded, clock.into_iter().collect());
            session.takes_in(&version, k, &come, takes);
            let before = session.begun();
            // As when it comes, those of the others that begin with the same tick of `show`.
            let until = Until::Begins(session.the_next_of_show_behind_main());
            let computed = session.computed(&version, until, by, None);
            computed.map_err(|halts| halts.reason)?;
            Ok(session.have_been_tried(&before))
        }))
    }
}
