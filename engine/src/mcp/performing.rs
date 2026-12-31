//! The program that plays beside the server, in a thread of its own.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use super::request::Given;
use super::{in_brief, named};
use crate::Size;
use crate::command::{
    Changed, Keep, Opened, Performance, State, Taken, Told, Watches, computes, perform_and_look,
};
use crate::files::{Record, as_recorded};
use crate::json::Json;
use crate::picture::Picture;
use crate::play::Seen;
use crate::project::Project;
use crate::sight::{Question, Sight};

/// What has been told of it, as far as someone may still ask for it.
#[derive(Debug, Default)]
struct Known {
    findings: Option<Told>,
    /// What became of the lines, in their order, until the call that sent them has it.
    judged: Vec<Told>,
    /// What became of another version, until the call that sent it has it.
    changed: Option<Told>,
    tick: Option<Told>,
    /// The picture of that tick.
    picture: Option<Picture>,
    /// Whether Panic is on: that counts for the picture that is to be seen, too (CUE-49).
    is_put_out: bool,
    /// How it is with each device that is open or gone, in the order they came.
    devices: Vec<Told>,
    /// The islands that go on where a run before has left them.
    resumed: Vec<Told>,
    /// The islands that leave out ticks, the last message of each.
    behind: Vec<Told>,
    /// The messages that no device took.
    missed: Vec<Told>,
    /// What can no longer be written.
    lost: Vec<Told>,
    /// What the engine lacks to go on.
    stops: Option<Told>,
    /// The performance has ended, and with a problem if there was one.
    ended: Option<Result<(), String>>,
    /// Someone wants it to end.
    is_to_end: bool,
}

#[derive(Debug, Default)]
struct Shared {
    known: Mutex<Known>,
    changed: Condvar,
}

impl Shared {
    fn known(&self) -> MutexGuard<'_, Known> {
        // Nothing here is half done where a thread panics.
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, change: impl FnOnce(&mut Known)) {
        change(&mut self.known());
        self.changed.notify_all();
    }

    /// Waits until this holds, or until the performance has ended.
    fn wait(&self, holds: impl Fn(&Known) -> bool) -> MutexGuard<'_, Known> {
        let goes_on = |known: &mut Known| known.ended.is_none() && !holds(known);
        let known = self.changed.wait_while(self.known(), goes_on);
        known.unwrap_or_else(PoisonError::into_inner)
    }
}

/// Ends with what is told of it: also where the engine panics, nobody waits for ever.
struct Ending(Arc<Shared>);

impl Drop for Ending {
    fn drop(&mut self) {
        self.0.change(|known| {
            let broken =
                || Err("the engine broke down, which is a fault of the engine".to_string());
            known.ended.get_or_insert_with(broken);
        });
    }
}

#[derive(Debug)]
pub(super) struct Performing {
    lines: Sender<Result<String, String>>,
    changes: Sender<Changed>,
    /// Where the recording goes.
    record: Option<PathBuf>,
    shared: Arc<Shared>,
    /// What there is to see of its expressions, once someone asks.
    sight: Arc<Sight>,
    thread: Option<JoinHandle<()>>,
}

impl Performing {
    pub(super) fn begin(
        project: Project,
        size: Size,
        mut device: Option<Opened>,
        mut record: Option<Record>,
    ) -> Performing {
        let (send, lines) = channel();
        let (changes, changed) = channel();
        let recorded = record.as_ref().map(|record| record.to().to_path_buf());
        let shared = Arc::new(Shared::default());
        let ending = Ending(Arc::clone(&shared));
        let sight = Arc::new(Sight::default());
        let seen = Arc::clone(&sight);
        let thread = std::thread::spawn(move || {
            let shared = &ending.0;
            let performance = Performance {
                size,
                keeps_up: true,
                ticks: None,
                lines: &lines,
                writes: false,
                confirm: false,
                changes: Some(&changed),
            };
            // It is there before its tick is told.
            let next = Cell::new(None);
            let mut keep = |_, picture: Taken| {
                next.set(Some(picture.given()));
                Ok(None)
            };
            let mut hear = |mut of: Told| {
                let lost = record.as_mut().map(|record| record.hear(&of));
                let lost = lost.transpose()?.flatten();
                if let Told::Tick { shown, .. } = &mut of {
                    shown.hide_no_raster();
                }
                match &of {
                    Told::Begins => seen.has(Some(&project)),
                    Told::Swapped { project, .. } => seen.has(Some(project)),
                    _ => {}
                }
                let mut is_to_end = false;
                shared.change(|known| {
                    is_to_end = known.is_to_end;
                    match of {
                        Told::Findings(_) => known.findings = Some(of),
                        Told::Took { .. } | Told::Refused { .. } => known.judged.push(of),
                        Told::Device { name, state } => known.is_with_a_device(name, state),
                        Told::Missed { .. } | Told::Dropped { .. } => known.missed.push(of),
                        Told::Resumed { .. } => known.resumed.push(of),
                        Told::Behind(ref behind) => {
                            known.keeps_up(&behind.island);
                            known.behind.push(of);
                        }
                        Told::KeepsUp { island } => known.keeps_up(&island),
                        Told::Lost { .. } => known.lost.push(of),
                        Told::Begins
                        | Told::Found { .. }
                        | Told::Left { .. }
                        | Told::Heard { .. }
                        | Told::Lasted { .. }
                        | Told::Moved { .. } => {}
                        Told::PutOut { is_dark } => known.is_put_out = is_dark,
                        Told::Swapped { .. } | Told::Kept { .. } => known.changed = Some(of),
                        Told::Tick { .. } => {
                            known.tick = Some(of);
                            known.picture = next.take();
                        }
                        Told::Stops(_) => known.stops = Some(of),
                    }
                    known.lost.extend(lost);
                });
                match is_to_end {
                    true => Err(String::new()),
                    false => Ok(()),
                }
            };
            let device = computes(&mut device);
            let mut look = |of: Seen| seen.sees(&of);
            let watches = Watches {
                keep: Some(&mut keep as Keep<'_>),
                look: Some(&mut look),
                values: Some(seen.values()),
                costs: Some(seen.costs()),
                rests: true,
                ..Watches::default()
            };
            let ended =
                perform_and_look(&project, &performance, device, in_brief, watches, &mut hear);
            seen.has(None);
            shared.change(|known| {
                let ended = if known.is_to_end { Ok(()) } else { ended };
                known.ended = Some(ended);
            });
        });
        Performing {
            lines: send,
            changes,
            record: recorded,
            shared,
            sight,
            thread: Some(thread),
        }
    }

    /// The file into which the program is recorded.
    pub(super) fn record(&self) -> Option<&Path> {
        self.record.as_deref()
    }

    pub(super) fn goes_on(&self) -> bool {
        self.shared.known().ended.is_none()
    }

    /// What the checker says, and whether the program plays.
    pub(super) fn begun(&self) -> Given {
        let mut known = self.shared.wait(|known| known.tick.is_some());
        let findings = known.findings.as_ref().map(Told::entries);
        let mut entries = findings.unwrap_or_default();
        entries.extend(
            known
                .resumed
                .first()
                .map(|_| ("resumed", Json::list(&known.resumed, Told::json))),
        );
        // Where the version that has left something performs instead, why.
        let kept = known.changed.take().filter(|_| known.tick.is_some());
        let kept = kept.as_ref().map(Told::entries).unwrap_or_default();
        entries.extend(kept.into_iter().filter(|(name, _)| *name != "findings"));
        entries.extend(known.beside_the_ticks());
        known.given(entries)
    }

    /// What became of these lines.
    pub(super) fn sent(&self, lines: Vec<String>) -> Result<Given, String> {
        let count = lines.len();
        for line in lines {
            // Where nobody takes it any more, the answer says so.
            let _ = self.lines.send(Ok(line));
        }
        let mut known = self.shared.wait(|known| known.judged.len() >= count);
        let judged = std::mem::take(&mut known.judged);
        let judged = Json::list(&judged, Told::json);
        Ok(known.given(vec![("lines", judged)]))
    }

    /// What became of another version of the program.
    pub(super) fn swapped(&self, project: Project, confirm: bool) -> Result<Given, String> {
        if self.record.is_some() {
            as_recorded(&project)?;
        }
        let project = Ok(project);
        let _ = self.changes.send(Changed::Version { project, confirm });
        let mut known = self.shared.wait(|known| known.changed.is_some());
        let changed = known.changed.take();
        let entries = changed.as_ref().map(Told::entries);
        Ok(known.given(entries.unwrap_or_default()))
    }

    /// Its last tick, with the picture.
    pub(super) fn looked_at(&self) -> Given {
        let mut known = self.shared.known();
        let is_put_out = known.is_put_out;
        if let Some(Told::Tick { shown, .. }) = &mut known.tick {
            shown.is_dark = is_put_out;
        }
        let mut entries = known.tick.as_ref().map(Told::entries).unwrap_or_default();
        let mut pictures = Vec::new();
        let black = known.picture.as_ref().filter(|_| is_put_out);
        let black = black.map(|of| Picture::black(of.size()));
        let picture = black.as_ref().or(known.picture.as_ref());
        entries.extend(picture.map(|of| ("picture", Json::Text(named(&mut pictures, of)))));
        entries.extend(known.beside_the_ticks());
        let given = known.given(entries);
        Given { pictures, ..given }
    }

    /// What its expressions give and what they cost.
    pub(super) fn asked(&self, question: &Question) -> Result<Given, String> {
        let data = self.sight.asked(question)?;
        Ok(Given {
            data,
            pictures: Vec::new(),
        })
    }

    pub(super) fn stop(&mut self) {
        self.shared.change(|known| known.is_to_end = true);
        drop(self.shared.wait(|_| false));
        if let Some(thread) = self.thread.take() {
            // A panic of it has been told already.
            let _ = thread.join();
        }
    }
}

/// The server ends with its input, and the program with the server.
impl Drop for Performing {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Known {
    fn is_with_a_device(&mut self, name: String, state: State) {
        let is_of_it = |of: &Told| matches!(of, Told::Device { name: other, .. } if *other == name);
        let at = self.devices.iter().position(is_of_it);
        let is_closed = state == State::Closed;
        let now = Told::Device { name, state };
        match at {
            Some(at) if is_closed => drop(self.devices.remove(at)),
            Some(at) => self.devices[at] = now,
            None => self.devices.push(now),
        }
    }

    /// There is nothing to say of this island any more.
    fn keeps_up(&mut self, island: &str) {
        let is_of_it = |of: &Told| matches!(of, Told::Behind(of) if of.island == island);
        self.behind.retain(|of| !is_of_it(of));
    }

    /// The devices, where the program has one, which islands do not keep up, what the devices missed, and what can no longer be written.
    fn beside_the_ticks(&self) -> impl Iterator<Item = (&'static str, Json)> {
        let of = [
            ("devices", &self.devices),
            ("behind", &self.behind),
            ("missed", &self.missed),
            ("lost", &self.lost),
        ];
        let told = of.into_iter().filter(|(_, told)| !told.is_empty());
        told.map(|(name, told)| (name, Json::list(told, Told::json)))
    }

    /// The data of an answer, and behind it whether the program goes on, or why not.
    fn given(&self, mut entries: Vec<(&'static str, Json)>) -> Given {
        entries.push(("plays", Json::Bool(self.ended.is_none())));
        entries.extend(self.stops.iter().flat_map(Told::entries));
        if let Some(Err(problem)) = &self.ended {
            entries.push(("problem", problem.as_str().into()));
        }
        Given {
            data: Json::object(entries),
            pictures: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Arc, Ending, Known, Performing, Project, Shared, Size, State, Told};
    use crate::project::File;

    #[test]
    fn it_ends_with_whoever_has_it() {
        let file = File {
            name: String::new(),
            text: "1".to_string(),
        };
        let project = Project::new(file, Vec::new()).unwrap();
        let performing = Performing::begin(project, Size::Unknown, None, None);
        performing.begun();
        assert!(performing.goes_on());
        let shared = Arc::clone(&performing.shared);
        drop(performing);
        assert_eq!(shared.known().ended, Some(Ok(())));
    }

    /// CUE-49: Panic counts for the picture that is there, not only for the next one, and takes nothing from it.
    #[test]
    fn panic_counts_for_the_last_picture() {
        let file = File {
            name: String::new(),
            text: "(generate (rel 1.0) (fn [p] 0.5))".to_string(),
        };
        let project = Project::new(file, Vec::new()).unwrap();
        let mut performing = Performing::begin(project, Size::Of(2, 1), None, None);
        performing.begun();
        performing.sent(vec!["(Panic)".to_string()]).unwrap();
        // The last one has come while it was on.
        let is_dark = |of: &Told| matches!(of, Told::Tick { shown, .. } if shown.is_dark);
        let comes = |known: &Known| known.tick.as_ref().is_some_and(is_dark);
        assert!(comes(&performing.shared.wait(comes)));
        performing.stop();
        let mut looks = |is_put_out| {
            performing
                .shared
                .change(|known| known.is_put_out = is_put_out);
            let given = performing.looked_at();
            assert_eq!(given.data.get("dark").is_some(), is_put_out);
            assert_eq!(given.pictures.len(), 1);
            given.pictures
        };
        let [bright, dark, again] = [false, true, false].map(&mut looks);
        assert_ne!(bright, dark);
        assert_eq!(bright, again);
    }

    #[test]
    fn nobody_waits_for_a_performance_that_broke_down() {
        let shared = Arc::new(Shared::default());
        drop(Ending(Arc::clone(&shared)));
        let known = shared.wait(|known| known.tick.is_some());
        assert!(known.ended.as_ref().unwrap().is_err());
    }

    /// Of each device it says once how it is now, where it stood before, and of one that the program has no more nothing.
    #[test]
    fn a_device_is_as_it_was_told_last() {
        let mut known = Known::default();
        let mut is = |name: &str, state: State| {
            known.is_with_a_device(name.to_string(), state);
            let told = known.devices.iter().map(|of| match of {
                Told::Device { name, state } => (name.clone(), state.clone()),
                _ => panic!("{of:?}"),
            });
            told.collect::<Vec<_>>()
        };
        let open = || State::Open("it is there".to_string());
        let gone = || State::Gone("it is gone".to_string());
        let of = |name: &str, state: State| (name.to_string(), state);
        assert_eq!(is("a", open()), [of("a", open())]);
        assert_eq!(is("b", gone()), [of("a", open()), of("b", gone())]);
        assert_eq!(is("a", gone()), [of("a", gone()), of("b", gone())]);
        assert_eq!(is("a", State::Closed), [of("b", gone())]);
        assert_eq!(is("b", State::Closed), []);
    }
}
