//! The program that performs, on a thread of its own: it keeps its time however long the window takes for a frame, and
//! the window always shows the last tick that is ready.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use fugator::Size;
use fugator::command::{
    Changed, END, ENDED, Opened, Opens, Performance, Shown, Taken, Told, Watches, computes,
    in_short, perform_and_look,
};
use fugator::files::{Record, Watched};
use fugator::keys::{Keyboard, Stroke};
use fugator::learn::{Ear, Heard};
use fugator::lighting::Lighting;
use fugator::line::aside;
use fugator::media::Media;
use fugator::mode::Mode;
use fugator::pen::{Drawn, Mouse};
use fugator::picture::{Format, Picture};
use fugator::play::Seen;
use fugator::project::Project;
use fugator::refresh::Refresh;
use fugator::sight::Sight;
use fugator::sight::beside::Offer;
use fugator::together::{Follower, Leader, Together};
use fugator::touch::{TouchScreen, Touched};
use fugator::wall::{Look, Outputs, Wall};

use crate::report;
use crate::sheet::Over;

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
    pub mode: Mode,
    /// Whoever others can follow.
    pub lead: Option<Leader>,
    /// Whom this one follows. The program and all that belongs to it come from there; where `program` would lie are the
    /// pictures, films, sounds and fonts, and what is kept for this computer.
    pub follow: Option<Follower>,
}

/// The parts that the engine itself does not have, as they take crates from outside.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parts {
    /// Opens the device that computes the rasters and pools of a program; without one the CPU does.
    pub device: Option<Opens>,
    /// Reads the pictures, films and sounds of a program and plays its sound; without it such a file is as one that no
    /// one can read.
    pub media: Option<fn() -> Arc<dyn Media>>,
    /// The folder in which stands how other processes on this computer see what the expressions of the program give and cost
    /// ([`Offer`]); without one they cannot.
    pub beside: Option<fn() -> Option<PathBuf>>,
}

/// What the performance tells the window, in its order. The ticks stand in [`Latest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// A performance of this program begins. What the engine finds in it comes behind it.
    Begins(Project),
    /// It comes from a leader, whose picture has this size and which performs in this mode. That is told ahead of it.
    Follows(Size, Mode),
    Told(Told),
    /// What the tick with this number did beside its picture: each value that it sent, with the name of where it went, and
    /// how much too late it was. It comes for each tick, also where the window leaves out its picture.
    Ticked {
        number: usize,
        effects: Vec<(String, String)>,
        late: Option<Duration>,
    },
    /// What there is to hear of the MIDI devices, while someone wants to know which control is turned.
    Learns(Heard),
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
    /// None where its value is no picture. While `Panic` is on it is the one that would be seen without.
    pub picture: Option<Picture>,
    /// How large the picture is that is to be seen with it, and how it lies there: its own, or what the output for the
    /// picture shows without one. None where its value is to be seen.
    pub sees: Option<Format>,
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
    touch_screen: TouchScreen,
    mouse: Mouse,
    news: Receiver<News>,
    latest: Arc<Mutex<Option<Latest>>>,
    walls: Arc<Walls>,
    /// How far the window that has this looked at the output that it shows.
    seen: Cell<u64>,
    begins_anew: Arc<AtomicBool>,
    follows: bool,
    /// What there is to see of the expressions of the program, here and from beside.
    sight: Arc<Sight>,
    _offer: Option<Offer>,
    is_over: Arc<AtomicBool>,
    media: Option<fn() -> Arc<dyn Media>>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// What listens to the MIDI devices for the window, if something does.
    ear: RefCell<Option<(String, Ear)>>,
    thread: Option<JoinHandle<()>>,
}

/// What the output for the picture shows, for each window that looks at it. None of them waits for the screen of
/// another one: each looks when its own takes a picture, and sees the newest.
#[derive(Clone)]
pub struct View {
    wall: Arc<Mutex<Wall>>,
    front: Arc<Mutex<Front>>,
}

/// What each output for a picture shows. All of them hear the same of the program, whether someone looks at one or not.
struct Walls {
    /// That of the output that is given something first.
    first: View,
    /// Those of the outputs by their names: of each one that was given something, or that someone has asked for.
    each: Mutex<BTreeMap<String, View>>,
    /// The output that the desk shows; none for the first.
    at: Mutex<Option<String>>,
}

impl Walls {
    /// That of the output of this name.
    fn of(&self, output: &str) -> View {
        let mut each = held(&self.each);
        if let Some(view) = each.get(output) {
            return view.clone();
        }
        let wall = held(&self.first.wall).beside(output);
        let view = View::of(Arc::new(Mutex::new(wall)));
        each.insert(output.to_string(), view.clone());
        view
    }

    /// What the desk shows.
    fn desk(&self) -> View {
        let at = held(&self.at).clone();
        at.map_or_else(|| self.first.clone(), |at| self.of(&at))
    }

    /// Tells this to every wall, and gives what the first one says. No other one comes to stand beside them meanwhile.
    fn hear<T>(&self, hears: impl Fn(&mut Wall) -> T) -> T {
        let each = held(&self.each);
        let first = hears(&mut held(&self.first.wall));
        for view in each.values() {
            hears(&mut held(&view.wall));
        }
        first
    }
}

/// What was seen last on the wall, and as the how manieth.
#[derive(Default)]
struct Front {
    number: u64,
    look: Option<Look>,
    /// Its picture, for each place at which a window has it, where it is another one there.
    made: Vec<(Option<[u32; 2]>, Picture)>,
}

impl View {
    /// What this wall shows.
    pub fn of(wall: Arc<Mutex<Wall>>) -> View {
        let front = Arc::default();
        View { wall, front }
    }

    /// What the output shows now, if that is something else than what this window has seen: a picture of the program, or
    /// what stands behind its `:fallback`, also where the program hangs or has ended. A window keeps in `seen` how far
    /// it has looked, from 0 on, and says how many pixels the place has where it shows it, if the picture lies there by
    /// itself.
    pub fn shows(&self, seen: &mut u64, place: Option<[u32; 2]>) -> Option<Picture> {
        // Another window that looks just now waits, so that it does not make the same picture a second time; while something
        // fades, each makes one for its place and its moment. The program has nothing to do with this lock.
        let mut front = held(&self.front);
        let look = held(&self.wall).looks(Instant::now());
        if let Some(look) = look {
            // The program goes on meanwhile.
            let picture = look.picture(place);
            held(&self.wall).is_seen(match look.hangs_on_the_place() {
                true => look.clone(),
                false => picture.clone().into(),
            });
            front.number += 1;
            (front.look, front.made) = (Some(look), vec![(place, picture)]);
        }
        if *seen == front.number {
            return None;
        }
        *seen = front.number;
        let Front { look, made, .. } = &mut *front;
        let look = look.as_ref()?;
        let fits = |of: &&(Option<[u32; 2]>, Picture)| of.0 == place || !look.hangs_on_the_place();
        if let Some((_, picture)) = made.iter().find(fits) {
            return Some(picture.clone());
        }
        let picture = look.picture(place);
        made.push((place, picture.clone()));
        Some(picture)
    }

    /// How large the picture is that was seen last in any window, and how it lies there.
    pub fn format(&self) -> Option<Format> {
        held(&self.front).look.as_ref().map(Look::format)
    }

    /// After how long that is something else, though the program gives nothing new.
    pub fn shows_again(&self) -> Option<Duration> {
        held(&self.wall).next(Instant::now())
    }
}

impl Performer {
    /// Reads the program and lets it perform with these parts of the engine. Each time there is something new, it
    /// wakes the window. The error says why there is nothing to perform. The light of the program before goes on until the
    /// show begins, and that of this one after it has ended. It computes as many pictures as the screen shows (LAG-21).
    pub fn of(
        call: &Call,
        parts: Parts,
        lighting: &Lighting,
        refresh: &Refresh,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Performer, String> {
        let device = parts.device.map(|opens| opens()).transpose()?;
        let record = call.record.as_deref();
        let (project, watched) = match &call.follow {
            None => {
                let read = Watched::gathered(&call.program, &call.others, record)?;
                (read.0, Some(read.1))
            }
            Some(_) => (Project::empty(), None),
        };
        if let Some(to) = record {
            Record::of(&project, to)?;
        }
        let (lines, lines_in) = channel();
        let (changes, changes_in) = channel();
        let (news_out, news) = channel();
        let latest = Arc::new(Mutex::new(None));
        let wall = Wall::new(call.mode, call.size, Instant::now());
        let walls = Arc::new(Walls {
            first: View::of(Arc::new(Mutex::new(wall))),
            each: Mutex::default(),
            at: Mutex::default(),
        });
        let begins_anew = Arc::new(AtomicBool::new(false));
        let sight = Arc::new(Sight::default());
        let offer = parts.beside.and_then(|beside| beside()).and_then(|folder| {
            let offer = Offer::of(Arc::clone(&sight), &folder);
            // The show does not hang on it.
            let trouble = |e| aside(&format!("{}: {e}\n", folder.display()));
            offer.map_err(trouble).ok()
        });
        let is_over = Arc::new(AtomicBool::new(false));
        if let Some(watched) = watched {
            watched.tells(changes.clone(), call.confirm);
        }
        let keyboard = Keyboard::default();
        let touch_screen = TouchScreen::default();
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
        let mouse = Mouse::default();
        let stage = Stage {
            call: call.clone(),
            parts,
            lighting: lighting.clone(),
            lines: lines_in,
            changes: changes_in,
            keyboard: keyboard.clone(),
            touch_screen: touch_screen.clone(),
            refresh: refresh.clone(),
            mouse: mouse.clone(),
            news: news_out,
            latest: Arc::clone(&latest),
            walls: Arc::clone(&walls),
            begins_anew: Arc::clone(&begins_anew),
            sight: Arc::clone(&sight),
            is_over: Arc::clone(&is_over),
            wake: Arc::clone(&wake),
            versions: Cell::new(0),
            size: Cell::new(call.size),
            mode: Cell::new(call.mode),
        };
        let thread = std::thread::spawn(move || stage.performs(project, device));
        Ok(Performer {
            lines,
            changes,
            keyboard,
            touch_screen,
            mouse,
            news,
            latest,
            walls,
            seen: Cell::new(0),
            begins_anew,
            follows: call.follow.is_some(),
            sight,
            _offer: offer,
            is_over,
            media: parts.media,
            wake,
            ear: RefCell::default(),
            thread: Some(thread),
        })
    }

    /// Whether one sees what the expressions of the program give, or what they cost: only then the engine says it.
    pub fn is_watched(&self, over: Over) {
        self.sight.shows(over == Over::Values, over == Over::Times);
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

    /// Lets a finger do this. Says whether a `Touch` of the program hears it.
    pub fn is_touched(&self, touched: Touched) -> bool {
        self.touch_screen.is_touched(touched)
    }

    /// Lets the mouse draw this. Says whether a `Pen` of the program hears it.
    pub fn draws(&self, drawn: Drawn) -> bool {
        self.mouse.draws(drawn)
    }

    /// The name of the output whose picture is to be seen; none before the first picture.
    pub fn output(&self) -> Option<String> {
        held(&self.walls.desk().wall).output().map(str::to_string)
    }

    /// The name of the output whose `:fallback` is to be seen before the first picture, where there is one.
    pub fn first(&self) -> Option<String> {
        held(&self.walls.desk().wall).first().map(str::to_string)
    }

    /// Shows this output from now on, or the one that is given something first.
    pub fn turns_to(&self, output: Option<&str>) {
        let mut at = held(&self.walls.at);
        if at.as_deref() != output {
            *at = output.map(str::to_string);
            self.seen.set(0);
        }
    }

    /// Lets the version come that waits because something would get lost.
    pub fn confirm(&self) {
        let _ = self.changes.send(Changed::Confirm(Instant::now()));
    }

    /// Lets the program begin anew where it has ended, as its files are now.
    pub fn again(&self) {
        self.begins_anew.store(true, Ordering::Relaxed);
    }

    /// The Control for which someone wants to know which control of a MIDI device is turned: only then it listens to them, and
    /// anew for each, so that it says again which there are and nothing that was turned for another one is still to come.
    pub fn is_learning(&self, control: Option<&str>) {
        let mut ear = self.ear.borrow_mut();
        if control != ear.as_ref().map(|(of, _)| of.as_str()) {
            *ear = control.map(|control| {
                let wake = Arc::clone(&self.wake);
                let ear = Ear::listens(self.media.map(|media| media()), move || wake());
                (control.to_string(), ear)
            });
        }
    }

    /// What was told since the last time.
    pub fn news(&self) -> impl Iterator<Item = News> {
        let ear = self.ear.borrow();
        let heard: Vec<Heard> = ear.iter().flat_map(|(_, ear)| ear.hears()).collect();
        self.news
            .try_iter()
            .chain(heard.into_iter().map(News::Learns))
    }

    /// The last tick, if there is one since the last time.
    pub fn latest(&self) -> Option<Latest> {
        held(&self.latest).take()
    }

    /// What the output for the picture shows now at a place of so many pixels, if that is something else than the last time
    /// ([`View::shows`]).
    pub fn shows(&self, place: Option<[u32; 2]>) -> Option<Picture> {
        let mut seen = self.seen.get();
        let picture = self.walls.desk().shows(&mut seen, place);
        self.seen.set(seen);
        picture
    }

    /// How large that picture is, or the one into which it goes over, and how it lies there.
    pub fn format(&self) -> Option<Format> {
        self.walls.desk().format()
    }

    /// After how long that is something else, though the program gives nothing new.
    pub fn shows_again(&self) -> Option<Duration> {
        self.walls.desk().shows_again()
    }

    /// What this output shows, for another window. Its picture stays there, whatever the others are given (DEVICE-63).
    pub fn view(&self, output: &str) -> View {
        self.walls.of(output)
    }
}

impl Drop for Performer {
    /// Ends the performance behind the tick that is computed, so that a recording is whole, and behind those of islands that
    /// are due before that, for which it waits only so long ([`fugator::play::Host::waits_at_the_end`]).
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Relaxed);
        if self.follows {
            // It may wait for its leader and tell nothing.
            self.send(END.to_string());
        }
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
    lighting: Lighting,
    lines: Receiver<Result<String, String>>,
    changes: Receiver<Changed>,
    keyboard: Keyboard,
    touch_screen: TouchScreen,
    refresh: Refresh,
    mouse: Mouse,
    news: Sender<News>,
    latest: Arc<Mutex<Option<Latest>>>,
    walls: Arc<Walls>,
    begins_anew: Arc<AtomicBool>,
    sight: Arc<Sight>,
    is_over: Arc<AtomicBool>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// How many versions of a program have performed.
    versions: Cell<usize>,
    /// How large the picture is, and how it performs: a follower does as its leader.
    size: Cell<Size>,
    mode: Cell<Mode>,
}

impl Stage {
    fn performs(&self, mut project: Project, mut first: Option<Opened>) {
        loop {
            project = match &self.call.follow {
                None => project.with_mode(self.call.mode),
                Some(leader) => match self.joins(leader) {
                    Some(project) => project,
                    None => return,
                },
            };
            project = project.with_media(self.parts.media.map(|media| media()));
            if let Some(leader) = &self.call.lead {
                project = project.with_together(Some(Together::Leads(leader.clone())));
            }
            // What was turned while nothing performed was turned at another program.
            self.lines.try_iter().for_each(drop);
            self.begins_anew.store(false, Ordering::Relaxed);
            self.tell(News::Begins(project.clone()));
            project = project.with_keyboard(Some(self.keyboard.clone()));
            project = project.with_touch_screen(Some(self.touch_screen.clone()));
            project = project.with_refresh(Some(self.refresh.clone()));
            project = project.with_mouse(Some(self.mouse.clone()));
            project = project.with_lighting(Some(self.lighting.clone()));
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
            self.sight.has(None);
            self.tell(News::Ended(ended.err()));
            if self.call.follow.is_some() {
                // What performs there now, it joins from its beginning.
                std::thread::sleep(PATIENCE);
                continue;
            }
            match self.next() {
                Some(next) => project = next,
                None => return,
            }
        }
    }

    /// The program that the leader performs, as soon as there is one. None where the window closes before that.
    fn joins(&self, leader: &Follower) -> Option<Project> {
        let here = self.call.program.parent().unwrap_or(Path::new(""));
        let here = Project::empty().in_folder(here);
        let waited = leader.waits(&here, |why| {
            if let Some(why) = why {
                let name = leader.address();
                self.tell(News::Ended(Some(format!(
                    "this computer waits for {name}: {why}"
                ))));
            }
            !self.is_over()
        });
        let (project, size) = match waited {
            Ok(joined) => joined?,
            Err(problem) => {
                self.tell(News::Ended(Some(problem)));
                return None;
            }
        };
        self.size.set(size);
        self.mode.set(project.mode());
        self.walls.hear(|wall| wall.is_for(project.mode(), size));
        self.tell(News::Follows(size, project.mode()));
        Some(project)
    }

    fn performance(&self, project: &Project, device: &mut Option<Opened>) -> Result<(), String> {
        let record = self.call.record.as_deref().map(Record::unused);
        let mut record = record.map(|to| Record::of(project, &to)).transpose()?;
        let performance = Performance {
            size: self.size.get(),
            keeps_up: true,
            ticks: None,
            lines: &self.lines,
            writes: true,
            changes: Some(&self.changes),
            confirm: self.call.confirm,
        };
        let taken = RefCell::new(None);
        let mut keep = |_, picture: Taken| {
            taken.replace(Some(picture.given()));
            Ok(None)
        };
        let given = RefCell::new(Vec::new());
        let mut gives = |output: &str, picture| {
            given.borrow_mut().push((output.to_string(), picture));
        };
        let looked = RefCell::new(Arc::<Seen>::default());
        let mut look = |seen: Seen| {
            self.sight.sees(&seen);
            looked.replace(Arc::new(seen));
        };
        let mut lateness = 0;
        // What is told last holds for the picture of a tick, too, which has begun before that.
        let mut is_put_out = false;
        let mut hear = |of: Told| {
            let lost = record.as_mut().map(|record| record.hear(&of));
            let lost = lost.transpose()?.flatten();
            match of {
                Told::Tick {
                    number,
                    mut shown,
                    late,
                } => {
                    shown.is_dark = is_put_out;
                    lateness += usize::from(late.is_some());
                    // The window wakes with the tick itself.
                    let _ = self.news.send(News::Ticked {
                        number,
                        effects: shown.effects.clone(),
                        late,
                    });
                    let picture = taken.take();
                    let now = Instant::now();
                    if let Some((output, picture)) = shown.given.as_ref().zip(picture.clone()) {
                        held(&self.walls.first.wall).takes(output, picture, now);
                    }
                    for (output, picture) in given.take() {
                        held(&self.walls.of(&output).wall).takes(&output, picture, now);
                    }
                    // Whoever works on a program sees its value also where the version before was a picture.
                    let is_a_value = self.mode.get() == Mode::Develop
                        && picture.is_none()
                        && held(&self.walls.at).is_none()
                        && shown.value.as_ref().is_some_and(|value| value != "()");
                    let sees = held(&self.walls.desk().wall).sees();
                    let sees = sees.filter(|_| !is_a_value);
                    let latest = Latest {
                        number,
                        shown,
                        picture,
                        sees,
                        late: lateness,
                        seen: looked.borrow().clone(),
                        version: self.versions.get(),
                    };
                    *held(&self.latest) = Some(latest);
                    (self.wake)();
                }
                told => {
                    if let Told::PutOut { is_dark } = told {
                        is_put_out = is_dark;
                        self.walls.hear(|wall| wall.is_put_out(is_dark));
                        if let Some(latest) = held(&self.latest).as_mut() {
                            latest.shown.is_dark = is_dark;
                        }
                    }
                    if matches!(&told, Told::Kept { reason, .. } if reason.says == ENDED) {
                        // It is what the files say now, and nobody else knows of it any more.
                        self.begins_anew.store(true, Ordering::Relaxed);
                    }
                    let version = match &told {
                        Told::Begins => {
                            let now = Instant::now();
                            self.walls.hear(|wall| wall.begins(now));
                            Some(project.clone())
                        }
                        Told::Swapped { project, .. } => Some(project.clone()),
                        _ => None,
                    };
                    self.tell(News::Told(told));
                    if let Some(version) = version {
                        self.sight.has(Some(&version));
                        self.has(&version);
                    }
                }
            }
            if let Some(lost) = lost {
                self.tell(News::Told(lost));
            }
            match self.is_over() {
                true => Err("the window is closed".to_string()),
                false => Ok(()),
            }
        };
        let device = computes(device);
        let watches = Watches {
            keep: Some(&mut keep),
            gives: Some(&mut gives),
            look: Some(&mut look),
            values: Some(self.sight.values()),
            costs: Some(self.sight.costs()),
            // Beside them it shows which cue is on, and how the machines stand.
            rests: false,
        };
        perform_and_look(project, &performance, device, in_short, watches, &mut hear)
    }

    /// This program performs from now on, or this version of it. What its outputs fall back to is read beside its ticks, and
    /// anew where one of the files changes (FILE-66).
    fn has(&self, project: &Project) {
        let Some(version) = self.walls.hear(Wall::is_for_another) else {
            return;
        };
        let project = project
            .clone()
            .with_media(self.parts.media.map(|media| media()));
        let size = self.size.get();
        let (walls, wake) = (Arc::clone(&self.walls), Arc::clone(&self.wake));
        let is_over = Arc::clone(&self.is_over);
        std::thread::spawn(move || {
            let Some(mut outputs) = Outputs::of(&project, size) else {
                return;
            };
            walls.hear(|wall| wall.has(version, &outputs));
            wake();
            while outputs.may_change() && !is_over.load(Ordering::Relaxed) {
                std::thread::sleep(PATIENCE);
                if !held(&walls.first.wall).is_at(version) {
                    return;
                }
                if outputs.change() {
                    walls.hear(|wall| wall.has(version, &outputs));
                    wake();
                }
            }
        });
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
