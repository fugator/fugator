//! What a run says to its host behind the ticks of `show`, so that the next start finds it (STORE-22, STORE-24): how the
//! islands stand that go on over a restart, again and again, and for a large state between two of these what their ticks have
//! read since, with which they are computed once more.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::again::{Heading, Screen};
use super::left::Left;
use super::{Session, Version};
use crate::civil::Setting;
use crate::island::Clock;
use crate::journal::{Journal, Writes};
use crate::kept::Kept;
use crate::play::{Host, Snapshot};

/// How many bytes of what the islands leave to the next start a tick of `show` has time for: what is larger is written
/// down more rarely, so that it takes a tick neither long nor often, and a disk not much more than 4 MB in a second.
const EACH: usize = 1 << 15;

/// How many ticks of `show` there are in a second.
const SECOND: u64 = 120;

/// For how many ticks of `show` what was saved stands in a snapshot, too: by then it lies in its file.
const RECENT: u64 = 10 * SECOND;

/// What of a run the next start is to find.
#[derive(Default)]
pub(super) struct Leaves {
    /// Whether the version has islands that go on over a restart; none before that has been looked at.
    is_any: Option<bool>,
    text: Arc<str>,
    /// Before which tick of `show` that was written down last, and how many ticks of these islands had begun then.
    last: Option<(u64, u64)>,
    /// How many bytes it took, and how many what was said of the ticks since then.
    size: usize,
    since: usize,
    /// The version reads what cannot be said, so that nothing is said between two snapshots.
    says_nothing: bool,
    /// From when to when the computer stood still before the ticks of which is said next what they read.
    pub(super) stood: Option<[i128; 2]>,
    /// And how many pictures a second the screen shows from a time on, where that has changed.
    pub(super) shows: Option<Screen>,
    /// How the wall clock was set last, as that was said.
    clock: Option<Setting>,
    /// The names of the `Stored` into which something was saved not long ago, and before which tick of `show` it was there.
    saved: HashMap<String, u64>,
    /// The islands of which the host was told that their state is not kept.
    unkept: HashSet<String>,
}

impl Leaves {
    pub(super) fn of(text: &str) -> Leaves {
        Leaves {
            text: Arc::from(text),
            ..Leaves::default()
        }
    }

    /// Another version performs from now on.
    pub(super) fn is_of(&mut self, text: &str) {
        self.text = Arc::from(text);
        (self.is_any, self.last, self.says_nothing) = (None, None, false);
    }

    /// Tells the host how the islands stand that go on, before the first tick.
    pub(super) fn begins(
        &mut self,
        host: &mut dyn Host,
        (session, version): (&mut Session, &Version<'_>),
        kept: &Kept,
        k: u64,
    ) {
        if self.is_any(host, version) {
            self.is_there(kept, k);
            self.snaps(host, (session, version), kept, k);
        }
    }

    /// What was saved since the last time.
    fn is_there(&mut self, kept: &Kept, k: u64) {
        let news = kept.news.iter().map(|name| (name.clone(), k));
        self.saved.extend(news);
    }

    /// Tells the host what there is to find where the run stops now, before this tick of `show`.
    pub(super) fn tell(
        &mut self,
        host: &mut dyn Host,
        (session, version): (&mut Session, &Version<'_>),
        kept: &Kept,
        k: u64,
    ) {
        if !self.is_any(host, version) {
            return;
        }
        self.is_there(kept, k);
        let computer = (self.stood.take(), self.shows.take());
        self.notes(host, session, kept, (computer, k));
        if self.is_time(session, version, k) {
            self.snaps(host, (session, version), kept, k);
        }
    }

    /// The same where the run is over. What was saved is on its way into its file.
    pub(super) fn ends(
        &mut self,
        host: &mut dyn Host,
        (session, version): (&mut Session, &Version<'_>),
        kept: &Kept,
        k: u64,
    ) {
        let is_there = self.last.is_some_and(|(last, _)| last == k) && self.saved.is_empty();
        if self.is_any(host, version) && !is_there {
            self.saved.clear();
            self.snaps(host, (session, version), kept, k);
        }
    }

    fn is_any(&mut self, host: &mut dyn Host, version: &Version<'_>) -> bool {
        *self.is_any.get_or_insert_with(|| {
            let is_any = version.to_resume().next().is_some();
            if !is_any {
                host.snaps(None);
            }
            is_any
        })
    }

    /// Whether it is time to write down how the islands stand.
    fn is_time(&self, session: &mut Session, version: &Version<'_>, k: u64) -> bool {
        let Some((last, before)) = self.last else {
            return true;
        };
        let ticks = k - last;
        // A disk had time for all of it, and where what has come since is known, it is no hurry. Where no tick began, only
        // the show time has gone on.
        let is_known = matches!(session.post.book.journal(), Journal::Written(_));
        ticks >= (self.size + self.since).div_ceil(EACH) as u64
            && (ticks >= SECOND || !is_known && session.has_begun(version) != before)
    }

    /// Says what the islands have read since the last time, as long as all of that was said since the snapshot.
    fn notes(
        &mut self,
        host: &mut dyn Host,
        session: &mut Session,
        kept: &Kept,
        ((stood, shows), k): ((Option<[i128; 2]>, Option<Screen>), u64),
    ) {
        let post = &mut session.post;
        let Journal::Written(writes) = post.book.journal() else {
            return;
        };
        let clock = post.clock.as_ref();
        let clock = clock.filter(|&now| self.clock.as_ref() != Some(now));
        let heading = Heading {
            stood,
            shows,
            k,
            clock: clock.cloned(),
            saved: kept.saved(kept.news.iter()),
        };
        let tick = heading
            .above(writes)
            .inspect_err(|_| self.says_nothing = true);
        self.clock = heading.clock.or(self.clock.take());
        let said = tick.map(|tick| {
            self.since += tick.len();
            host.notes(tick);
        });
        // What takes more than the state itself is no gain.
        if said.is_err() || self.since > self.size {
            *post.book.journal() = Journal::Closed;
        }
    }

    fn snaps(
        &mut self,
        host: &mut dyn Host,
        (session, version): (&mut Session, &Version<'_>),
        kept: &Kept,
        k: u64,
    ) {
        self.saved.retain(|_, there| *there + RECENT > k);
        let saved = kept.saved(self.saved.keys());
        let at = Clock::SHOW.due(k);
        let Left {
            state,
            islands,
            unkept,
        } = session.leaves(version, at, &saved, self.size);
        for (island, why) in unkept {
            if self.unkept.insert(island.to_string()) {
                host.forgets(island, why);
            }
        }
        // One that is written behind each tick needs no more.
        let says = state.len() > EACH && !self.says_nothing;
        *session.post.book.journal() = match says {
            true => Journal::Written(Box::new(Writes::of(islands))),
            false => Journal::Closed,
        };
        self.last = Some((k, session.has_begun(version)));
        (self.size, self.since) = (state.len(), 0);
        self.clock = session.post.clock.clone();
        host.snaps(Some(Snapshot {
            text: Arc::clone(&self.text),
            state,
            journal: Vec::new(),
        }));
    }
}

impl Session {
    /// How many ticks have begun of the islands that go on over a restart.
    fn has_begun(&self, version: &Version<'_>) -> u64 {
        self.resuming(version)
            .map(|island| island.pulse.begun())
            .sum()
    }
}
