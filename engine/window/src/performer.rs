//! The program that performs, on a thread of its own: it keeps its time however long the window takes for a frame, and
//! the window always shows the last tick that is ready.

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use fugator::Size;
use fugator::command::{
    Changed, Opened, Opens, Performance, Shown, Told, computes, in_short, perform_and_look,
};
use fugator::files::{Record, Watched};
use fugator::keys::{Keyboard, Stroke};
use fugator::media::Media;
use fugator::picture::Picture;
use fugator::play::Seen;
use fugator::project::Project;

use crate::report;

/// How the window was called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub program: PathBuf,
    /// Where the modules lie that the program uses.
    pub others: Vec<PathBuf>,
    /// How large its picture is.
    pub size: Size,
    /// Where a recording goes. Where a performance has ended and another one begins, that has a file of its own, with a
    /// number behind the name.
    pub record: Option<PathBuf>,
    /// Whether what a new program has no place for may get lost.
    pub confirm: bool,
}

/// The parts that the engine itself does not have, as they take crates from outside.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parts {
    /// Opens the device that computes the rasters and pools of a program; without one the CPU does.
    pub device: Option<Opens>,
    /// Reads the pictures, films and sounds of a program and plays its sound; without it such a file is as one that no
    /// one can read.
    pub media: Option<fn() -> Arc<dyn Media>>,
}

/// What the performance tells the window, in its order. The ticks stand in [`Latest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// A performance of this program begins. What the engine finds in it comes behind it.
    Begins(Project),
    Told(Told),
    /// The performance has ended, by an error or a stop that was told before, or by this problem. The next version of
    /// the program begins anew, and so does [`Performer::again`].
    Ended(Option<String>),
}

impl News {
    /// Whether another program performs from now on, or another version of it.
    pub fn is_another_version(&self) -> bool {
        matches!(self, News::Begins(_) | News::Told(Told::Swapped { .. }))
    }
}

/// The last tick that is ready.
#[derive(Clone, Debug, PartialEq)]
pub struct Latest {
    /// Its number, counted from 1.
    pub number: usize,
    pub shown: Shown,
    /// None where its value is no picture.
    pub picture: Option<Picture>,
    /// How many ticks have been late.
    pub late: usize,
    /// What there is to see behind it, and of which version of a program: that of so many as were told to begin or to
    /// take the place of another one.
    pub seen: Arc<Seen>,
    pub version: usize,
}

/// The performance, as the window has it.
pub struct Performer {
    lines: Sender<Result<String, String>>,
    changes: Sender<Changed>,
    keyboard: Keyboard,
    news: Receiver<News>,
    latest: Arc<Mutex<Option<Latest>>>,
    begins_anew: Arc<AtomicBool>,
    is_over: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Performer {
    /// Reads the program and lets it perform with these parts of the engine. Each time there is something new, it
    /// wakes the window. The error says why there is nothing to perform.
    pub fn of(
        call: &Call,
        parts: Parts,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Performer, String> {
        let device = parts.device.map(|opens| opens()).transpose()?;
        let record = call.record.as_deref();
        let (project, watched) = Watched::gathered(&call.program, &call.others, record)?;
        if let Some(to) = record {
            Record::of(&project, to)?;
        }
        let (lines, lines_in) = channel();
        let (changes, changes_in) = channel();
        let (news_out, news) = channel();
        let latest = Arc::new(Mutex::new(None));
        let begins_anew = Arc::new(AtomicBool::new(false));
        let is_over = Arc::new(AtomicBool::new(false));
        watched.tells(changes.clone(), call.confirm);
        let keyboard = Keyboard::default();
        let stage = Stage {
            call: call.clone(),
            parts,
            lines: lines_in,
            changes: changes_in,
            keyboard: keyboard.clone(),
            news: news_out,
            latest: Arc::clone(&latest),
            begins_anew: Arc::clone(&begins_anew),
            is_over: Arc::clone(&is_over),
            wake: Box::new(wake),
            versions: Cell::new(0),
        };
        let thread = std::thread::spawn(move || stage.performs(project, device));
        Ok(Performer {
            lines,
            changes,
            keyboard,
            news,
            latest,
            begins_anew,
            is_over,
            thread: Some(thread),
        })
    }

    /// Lets a line come in, such as `speed 1.5`.
    pub fn send(&self, line: String) {
        // Nobody hears it any more only where the window is about to close.
        let _ = self.lines.send(Ok(line));
    }

    /// Lets a key do this. Says whether a `Keyboard` of the program hears it.
    pub fn is_struck(&self, stroke: Stroke) -> bool {
        self.keyboard.is_struck(stroke)
    }

    /// Lets the version come that waits because something would get lost.
    pub fn confirm(&self) {
        let _ = self.changes.send(Changed::Confirm(Instant::now()));
    }

    /// Lets the program begin anew where it has ended, as its files are now.
    pub fn again(&self) {
        self.begins_anew.store(true, Ordering::Relaxed);
    }

    /// What was told since the last time.
    pub fn news(&self) -> impl Iterator<Item = News> {
        self.news.try_iter()
    }

    /// The last tick, if there is one since the last time.
    pub fn latest(&self) -> Option<Latest> {
        held(&self.latest).take()
    }
}

impl Drop for Performer {
    /// Ends the performance behind the tick that is computed, so that a recording is whole.
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// How long the thread waits for a new version before it looks whether the window is still there.
const PATIENCE: Duration = Duration::from_millis(50);

/// The performance, as its thread has it.
struct Stage {
    call: Call,
    parts: Parts,
    lines: Receiver<Result<String, String>>,
    changes: Receiver<Changed>,
    keyboard: Keyboard,
    news: Sender<News>,
    latest: Arc<Mutex<Option<Latest>>>,
    begins_anew: Arc<AtomicBool>,
    is_over: Arc<AtomicBool>,
    wake: Box<dyn Fn() + Send>,
    /// How many versions of a program have performed.
    versions: Cell<usize>,
}

impl Stage {
    fn performs(&self, mut project: Project, mut first: Option<Opened>) {
        loop {
            project = project.with_media(self.parts.media.map(|media| media()));
            // What was turned while nothing performed was turned at another program.
            self.lines.try_iter().for_each(drop);
            self.begins_anew.store(false, Ordering::Relaxed);
            self.tell(News::Begins(project.clone()));
            project = project.with_keyboard(Some(self.keyboard.clone()));
            // Whatever breaks down in the engine, the window stays, and the program can begin anew.
            let performance = AssertUnwindSafe(|| {
                // The device of the performance before may be lost, so each one after the first opens its own.
                let mut device = match first.take() {
                    None => self.parts.device.map(|opens| opens()).transpose()?,
                    device => device,
                };
                self.performance(&project, &mut device)
            });
            let ended = catch_unwind(performance).unwrap_or_else(|_| {
                let where_and_why = report::last_panic();
                Err(format!("the engine broke down: {where_and_why}"))
            });
            if self.is_over() {
                return;
            }
            self.tell(News::Ended(ended.err()));
            match self.next() {
                Some(next) => project = next,
                None => return,
            }
        }
    }

    fn performance(&self, project: &Project, device: &mut Option<Opened>) -> Result<(), String> {
        let record = self.call.record.as_deref().map(Record::unused);
        let mut record = record.map(|to| Record::of(project, &to)).transpose()?;
        let performance = Performance {
            size: self.call.size,
            ticks: None,
            lines: &self.lines,
            writes: true,
            changes: Some(&self.changes),
        };
        let taken = RefCell::new(None);
        let mut keep = |_, picture| {
            taken.replace(Some(picture));
            Ok(None)
        };
        let looked = RefCell::new(Arc::<Seen>::default());
        let mut look = |seen: Seen| drop(looked.replace(Arc::new(seen)));
        let mut lateness = 0;
        let mut hear = |of: Told| {
            if let Some(record) = &mut record {
                record.hear(&of)?;
            }
            match of {
                Told::Tick {
                    number,
                    shown,
                    late,
                } => {
                    lateness += usize::from(late.is_some());
                    let latest = Latest {
                        number,
                        shown,
                        picture: taken.take(),
                        late: lateness,
                        seen: looked.borrow().clone(),
                        version: self.versions.get(),
                    };
                    *held(&self.latest) = Some(latest);
                    (self.wake)();
                }
                told => self.tell(News::Told(told)),
            }
            match self.is_over() {
                true => Err("the window is closed".to_string()),
                false => Ok(()),
            }
        };
        let device = computes(device);
        perform_and_look(
            project,
            &performance,
            device,
            in_short,
            Some(&mut keep),
            Some(&mut look),
            &mut hear,
        )
    }

    /// The program that begins next: its next version once there is one, or as its files are where it is to begin anew.
    /// None where the window closes before that.
    fn next(&self) -> Option<Project> {
        while !self.is_over() {
            let project = match self.changes.recv_timeout(PATIENCE) {
                Ok(Changed::Version { project, .. }) => project,
                Err(RecvTimeoutError::Disconnected) => return None,
                // Nothing waits that a confirmation could mean.
                _ if self.begins_anew.swap(false, Ordering::Relaxed) => {
                    let (program, others) = (&self.call.program, &self.call.others);
                    let gathered = Watched::gathered(program, others, self.call.record.as_deref());
                    gathered.map(|(project, _)| project)
                }
                _ => continue,
            };
            match project {
                Ok(project) => return Some(project),
                Err(problem) => self.tell(News::Ended(Some(problem))),
            }
        }
        None
    }

    fn is_over(&self) -> bool {
        self.is_over.load(Ordering::Relaxed)
    }

    fn tell(&self, news: News) {
        if news.is_another_version() {
            self.versions.set(self.versions.get() + 1);
        }
        let _ = self.news.send(news);
        (self.wake)();
    }
}

/// What a lock holds. Where the other thread broke down holding it, it still is a whole tick.
fn held<T>(of: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
