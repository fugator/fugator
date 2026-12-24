//! The program that performs, on a thread of its own: it keeps its time however long the window takes for a frame, and
//! the window always shows the last tick that is ready.

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use fugator::Size;
use fugator::command::{Changed, Opened, Performance, Shown, Told, computes, in_short, perform};
use fugator::files::{Record, Watched};
use fugator::picture::Picture;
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

/// What the performance tells the window, in its order. The ticks stand in [`Latest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// A performance begins, of a program with this text. What the engine finds in it comes behind it.
    Begins(String),
    Told(Told),
    /// The performance has ended, by an error or a stop that was told before, or by this problem. The next version of
    /// the program begins anew.
    Ended(Option<String>),
}

/// The last tick that is ready.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Latest {
    /// Its number, counted from 1.
    pub number: usize,
    pub shown: Shown,
    /// None where its value is no picture.
    pub picture: Option<Picture>,
    /// How many ticks have been late.
    pub late: usize,
}

/// The performance, as the window has it.
pub struct Performer {
    lines: Sender<Result<String, String>>,
    changes: Sender<Changed>,
    news: Receiver<News>,
    latest: Arc<Mutex<Option<Latest>>>,
    is_over: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Performer {
    /// Reads the program and lets it perform on this device, or without one on the CPU. Each time there is something
    /// new, it wakes the window. The error says why there is nothing to perform.
    pub fn of(
        call: &Call,
        device: Option<Opened>,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Performer, String> {
        let record = call.record.as_deref();
        let (project, watched) = Watched::gathered(&call.program, &call.others, record)?;
        if let Some(to) = record {
            Record::of(&project, to)?;
        }
        let (lines, lines_in) = channel();
        let (changes, changes_in) = channel();
        let (news_out, news) = channel();
        let latest = Arc::new(Mutex::new(None));
        let is_over = Arc::new(AtomicBool::new(false));
        watched.tells(changes.clone(), call.confirm);
        let stage = Stage {
            size: call.size,
            record: call.record.clone(),
            lines: lines_in,
            changes: changes_in,
            news: news_out,
            latest: Arc::clone(&latest),
            is_over: Arc::clone(&is_over),
            wake: Box::new(wake),
        };
        let thread = std::thread::spawn(move || stage.performs(project, device));
        Ok(Performer {
            lines,
            changes,
            news,
            latest,
            is_over,
            thread: Some(thread),
        })
    }

    /// Lets a line come in, such as `speed 1.5`.
    pub fn send(&self, line: String) {
        // Nobody hears it any more only where the window is about to close.
        let _ = self.lines.send(Ok(line));
    }

    /// Lets the version come that waits because something would get lost.
    pub fn confirm(&self) {
        let _ = self.changes.send(Changed::Confirm(Instant::now()));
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

/// Where the recording of the next performance goes: to this file, and once that is there, as the one before has
/// written it, to one with a number behind its name, such as `evening-2.fuga`.
pub(crate) fn unused(to: &Path) -> PathBuf {
    let stem = to.file_stem().unwrap_or_default().to_string_lossy();
    let ending = to.extension().map(|of| of.to_string_lossy());
    let ending = ending.map_or_else(String::new, |of| format!(".{of}"));
    let numbered = (2..).map(|k| to.with_file_name(format!("{stem}-{k}{ending}")));
    let mut files = [to.to_path_buf()].into_iter().chain(numbered);
    files
        .find(|file| !file.exists())
        .expect("there are more numbers than files")
}

/// How long the thread waits for a new version before it looks whether the window is still there.
const PATIENCE: Duration = Duration::from_millis(50);

/// The performance, as its thread has it.
struct Stage {
    size: Size,
    record: Option<PathBuf>,
    lines: Receiver<Result<String, String>>,
    changes: Receiver<Changed>,
    news: Sender<News>,
    latest: Arc<Mutex<Option<Latest>>>,
    is_over: Arc<AtomicBool>,
    wake: Box<dyn Fn() + Send>,
}

impl Stage {
    fn performs(&self, mut project: Project, mut device: Option<Opened>) {
        loop {
            // What was turned while nothing performed was turned at another program.
            self.lines.try_iter().for_each(drop);
            self.tell(News::Begins(project.text().to_string()));
            // Whatever breaks down in the engine, the window stays, and the next version can begin.
            let performance = AssertUnwindSafe(|| self.performance(&project, &mut device));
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
        let record = self.record.as_deref().map(unused);
        let mut record = record.map(|to| Record::of(project, &to)).transpose()?;
        let performance = Performance {
            size: self.size,
            ticks: None,
            lines: &self.lines,
            changes: Some(&self.changes),
        };
        let taken = RefCell::new(None);
        let mut keep = |_, picture| {
            taken.replace(Some(picture));
            Ok(None)
        };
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
        perform(
            project,
            &performance,
            device,
            in_short,
            Some(&mut keep),
            &mut hear,
        )
    }

    /// The next version of the program, once there is one; none where the window closes before that.
    fn next(&self) -> Option<Project> {
        while !self.is_over() {
            match self.changes.recv_timeout(PATIENCE) {
                Ok(Changed::Version { project, .. }) => match project {
                    Ok(project) => return Some(project),
                    Err(problem) => self.tell(News::Ended(Some(problem))),
                },
                // Nothing waits that it could mean.
                Ok(Changed::Confirm(_)) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
        None
    }

    fn is_over(&self) -> bool {
        self.is_over.load(Ordering::Relaxed)
    }

    fn tell(&self, news: News) {
        let _ = self.news.send(news);
        (self.wake)();
    }
}

/// What a lock holds. Where the other thread broke down holding it, it still is a whole tick.
fn held<T>(of: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
