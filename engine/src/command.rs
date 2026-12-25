//! What one can ask the engine for, whoever asks: the command line, a language model over MCP, and later
//! an editor (ADR-0120 sentence 4). A command takes data and answers with data.

use std::ops::ControlFlow;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::dmx::Levels;
use crate::json::Json;
use crate::kernel::Device;
use crate::network::Network;
use crate::osc::Message;
use crate::picture::{NO_RASTER, Picture};
use crate::play::{self, Change, Host, Incoming, New, Peripheral, begins_at};
use crate::project::Project;
use crate::shown::{readable_value, shortened_value, tame};
use crate::zone::follows::{self, Follows};
use crate::{Effect, Finding, Outcome, Place, Program, Recording, Size, Tick, Value, run_each};

/// The most texels of a raster that an answer writes out.
const TEXELS: usize = 64;

/// A rehearsal of a program: it is computed as fast as the engine can, and what happens outside is
/// what the lines `;; @` of its file say (ADR-0091).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rehearsal {
    /// How many ticks it takes.
    pub ticks: usize,
    /// How large the picture of the program is.
    pub size: Size,
    /// After how long no further tick begins; without it all of them are computed.
    pub limit: Option<Duration>,
}

/// What the engine says to a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub findings: Vec<Placed>,
    /// Each tick that was computed, in order; none where a finding is an error. Where the engine
    /// stops in a later tick, those before it are what a shorter run gives.
    pub ticks: Vec<Shown>,
    /// What the engine lacks to go on, where it stopped, or that the time was over.
    pub stops: Option<Reason>,
}

/// Why the engine does not do something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// The reason in words.
    pub says: String,
    /// Where the program gives it, if that is one place that the engine knows.
    pub at: Option<At>,
}

/// A place in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct At {
    /// The word that stands there.
    pub word: Option<String>,
    /// The name of the file.
    pub file: String,
    /// The line of that file, counted from 1.
    pub line: u32,
}

impl From<&str> for Reason {
    fn from(says: &str) -> Reason {
        let says = says.to_string();
        Reason { says, at: None }
    }
}

impl Reason {
    /// A reason that the engine gives, with its place in a file of the project.
    fn of(project: &Project, says: &str, at: Option<&Place>) -> Reason {
        let at = at.map(|Place { word, line }| {
            let (file, line) = project.place(*line);
            At {
                word: word.clone(),
                file: file.name.clone(),
                line,
            }
        });
        Reason { at, ..says.into() }
    }
}

/// A finding in its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub code: String,
    /// The name of the file.
    pub file: String,
    /// The line of that file, counted from 1.
    pub line: u32,
    /// Whether it is an error and not a hint.
    pub error: bool,
}

/// What a tick gives, as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The value of the program; none where it has no expression.
    pub value: Option<String>,
    /// Each value that is sent, with the name of where it goes.
    pub effects: Vec<(String, String)>,
    /// Where its picture is, if one was taken.
    pub picture: Option<String>,
    /// Why there is none, where one was to be taken.
    pub no_picture: Option<String>,
}

/// What keeps the picture of a tick, by the number of the tick, counted from 1: it says where the
/// picture is, if the answer is to name it, or why it cannot be kept.
pub type Keep<'k> = &'k mut dyn FnMut(usize, Picture) -> Result<Option<String>, String>;

/// Opens the device on which the rasters and pools of a program compute in the place of the CPU, or says
/// why there is none. What it lacks never moves to the CPU by itself (GPU-09).
pub type Opens = fn() -> Result<Opened, String>;

/// A device that was opened.
pub type Opened = Box<dyn Device + Send>;

/// The device that was opened, as [`rehearse`] and [`perform`] take it.
pub fn computes(opened: &mut Option<Opened>) -> Option<&mut (dyn Device + 'static)> {
    opened
        .as_mut()
        .map(|device| &mut **device as &mut (dyn Device + 'static))
}

/// Rehearses a program, its rasters and pools on this device or on the CPU, and shows its values in this
/// way. With a `keep`, each tick whose value is a picture gives it that; where it fails, the rehearsal ends
/// without an answer.
pub fn rehearse(
    project: &Project,
    rehearsal: Rehearsal,
    device: Option<&mut (dyn Device + 'static)>,
    show: fn(&Value) -> String,
    mut keep: Option<Keep<'_>>,
) -> Result<Answer, String> {
    let program = Program {
        text: project.text(),
        size: rehearsal.size,
    };
    let recording = Recording::of_block(&project.program().text, rehearsal.ticks);
    let mut ticks = Vec::new();
    let mut failed = None;
    let mut screen = Screen::default();
    let begun = Instant::now();
    let is_over = || {
        rehearsal
            .limit
            .is_some_and(|limit| begun.elapsed() >= limit)
    };
    let mut each = |tick| {
        match shown(ticks.len() + 1, tick, show, &mut keep, &mut screen) {
            Ok(tick) => ticks.push(tick),
            Err(problem) => failed = Some(problem),
        }
        match failed.is_some() || is_over() {
            true => ControlFlow::Break(()),
            false => ControlFlow::Continue(()),
        }
    };
    let outcome = run_each(&program, &recording, device, &mut each);
    if let Some(problem) = failed {
        return Err(problem);
    }
    let (findings, stops) = match outcome {
        Outcome::Values { findings, .. } => {
            let is_whole = ticks.len() == rehearsal.ticks;
            let over = || "the time for the rehearsal was over".into();
            (findings, (!is_whole).then(over))
        }
        Outcome::Error { findings } => (findings, None),
        Outcome::Stop {
            reason,
            findings,
            at,
        } => (findings, Some(Reason::of(project, &reason, at.as_ref()))),
    };
    Ok(Answer {
        findings: placed(project, &findings),
        ticks,
        stops,
    })
}

/// What an output for a picture shows, which is the picture of a program that has one: it stays until the
/// program gives it something else, also over a swap (DEVICE-63). Of several outputs it is the one to which the
/// program, or the version that performs, gave something first.
#[derive(Default)]
struct Screen {
    /// The name of the output and what it shows.
    shows: Option<(String, Value)>,
    is_of_a_version_before: bool,
}

impl Screen {
    fn is_given(&mut self, effects: &[Effect]) {
        for Effect { target, value, .. } in effects.iter().filter(|of| of.is_shown) {
            let is_of_it = self.shows.as_ref().is_none_or(|(name, _)| name == target);
            if is_of_it || self.is_of_a_version_before {
                self.shows = Some((target.clone(), value.clone()));
                self.is_of_a_version_before = false;
            }
        }
    }
}

/// What a tick gives, as text, with its picture kept, or why it has none: what an output shows, or else the value.
fn shown(
    number: usize,
    tick: Tick,
    show: fn(&Value) -> String,
    keep: &mut Option<Keep<'_>>,
    screen: &mut Screen,
) -> Result<Shown, String> {
    let Tick { value, effects } = tick;
    let (mut picture, mut no_picture) = (None, None);
    if let Some(keep) = keep {
        screen.is_given(&effects);
        let given = screen.shows.as_ref().map(|(_, value)| value);
        let nothing = || Err("the program has no value".to_string());
        match given.or(value.as_ref()).map_or_else(nothing, Picture::of) {
            Ok(of) => picture = keep(number, of)?,
            Err(why) => no_picture = Some(why),
        }
    }
    let effects = effects.into_iter();
    Ok(Shown {
        value: value.as_ref().map(show),
        effects: effects.map(|of| (show(&of.value), of.target)).collect(),
        picture,
        no_picture,
    })
}

/// Each finding in its file.
fn placed(project: &Project, findings: &[Finding]) -> Vec<Placed> {
    let placed = |of: &Finding| {
        let (file, line) = project.place(of.line);
        Placed {
            code: of.code.clone(),
            file: file.name.clone(),
            line,
            error: of.is_error(),
        }
    };
    findings.iter().map(placed).collect()
}

/// A performance of a program: it runs on in time, and what happens outside comes in as lines
/// ([`play`](crate::play)).
#[derive(Debug)]
pub struct Performance<'r> {
    /// How large the picture of the program is.
    pub size: Size,
    /// After how many ticks it ends; without them it goes on until someone ends it.
    pub ticks: Option<usize>,
    /// The lines that come in, and what comes in and is no text, as far as it can be shown. When no
    /// one sends any more, the run goes on without them.
    pub lines: &'r Receiver<Result<String, String>>,
    /// Other versions of the program, each of which is to take the place of the one that plays. Of those
    /// that came in one after the other only the last counts.
    pub changes: Option<&'r Receiver<Changed>>,
}

/// What is to change of the program that performs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Changed {
    /// Another version is to take its place.
    Version {
        /// The program with its modules, or why there is none.
        project: Result<Project, String>,
        /// Whether what the program holds may get lost.
        confirm: bool,
    },
    /// The last version, which was not taken because something would get lost, is to come all the same. Who
    /// says so says it at this time, and it holds only for a version that this was told of before.
    Confirm(Instant),
}

/// What there is to tell of a performance, in the order it happens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// What the checker says, once and before everything else. Where one is an error, nothing
    /// follows; else the performance begins.
    Findings(Vec<Placed>),
    /// A line was taken in this tick of the island `show`, behind the tick of the program with this number,
    /// 0 where it had given none.
    Took { at: u64, after: usize, line: String },
    /// A line was not taken, for this reason, and changes nothing.
    Refused { line: String, reason: String },
    /// How it is with a device from now on.
    Device { name: String, state: State },
    /// What a device delivered in this tick of `show`, or that it went or came back, or how the clock of the computer
    /// stood, as [`Told::Took`] says it of a line.
    Heard { at: u64, after: usize, line: String },
    /// The program takes nothing of a message for a device, for this reason. Of each address this is told once.
    Missed {
        device: String,
        message: String,
        reason: String,
    },
    /// What a tick gives, with its number, counted from 1.
    Tick {
        number: usize,
        shown: Shown,
        /// How long after its time it was done, where that is later than the next one is to begin.
        late: Option<Duration>,
    },
    /// Another version of the program performs.
    Swapped {
        /// The number of the first tick that it gives.
        from: usize,
        findings: Vec<Placed>,
        /// Its text, the modules in it.
        text: String,
        /// Whether a loss was confirmed.
        confirm: bool,
    },
    /// Another version cannot take the place of the one that performs, for this reason, and changes nothing.
    Kept {
        reason: Reason,
        findings: Vec<Placed>,
    },
    /// What the engine lacks to go on; nothing follows.
    Stops(Reason),
}

/// How it is with a device of the program that performs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It is open, and so.
    Open(String),
    /// It is not, for this reason. The program goes on without it, and the engine tries again.
    Gone(String),
    /// The program does not have it any more.
    Closed,
}

/// Hears what there is to tell; where it fails, the performance ends with that problem.
pub type Hear<'h> = &'h mut dyn FnMut(Told) -> Result<(), String>;

/// Performs a program, and computes its rasters and pools, shows its values and keeps its pictures as
/// [`rehearse`] does.
///
/// Every tick is computed, in its order. One that the engine cannot compute in its time is late, and
/// those after it follow without a pause until they are on time again.
pub fn perform(
    project: &Project,
    performance: &Performance<'_>,
    device: Option<&mut (dyn Device + 'static)>,
    show: fn(&Value) -> String,
    keep: Option<Keep<'_>>,
    hear: Hear<'_>,
) -> Result<(), String> {
    let program = Program {
        text: project.text(),
        size: performance.size,
    };
    let mut stage = Stage {
        project,
        performance,
        show,
        keep,
        hear,
        begun: None,
        ticks: 0,
        coming: None,
        losing: None,
        network: Network::default(),
        clock: WallClock::default(),
        screen: Screen::default(),
        failed: None,
    };
    let outcome = play::play(&program, device, &mut stage);
    if let Some(problem) = stage.failed {
        return Err(problem);
    }
    let (findings, stops) = match outcome {
        Outcome::Error { findings } | Outcome::Values { findings, .. } => (findings, None),
        Outcome::Stop {
            reason,
            findings,
            at,
        } => (findings, Some(Reason::of(project, &reason, at.as_ref()))),
    };
    if stage.begun.is_none() {
        hear(Told::Findings(placed(project, &findings)))?;
    }
    stops.map_or(Ok(()), |reason| hear(Told::Stops(reason)))
}

/// The most lines that come in within one tick; those behind them wait for the next.
const LINES: usize = 1000;

/// How much of a message is told where the program takes nothing of it.
const MESSAGE: usize = 200;

/// The line that stands for [`Changed::Confirm`].
pub const CONFIRM: &str = ";; confirm";

/// The line that ends a performance, as the last of its ticks does: what a device waits for is said.
pub const END: &str = ";; end";

/// Why a version is not taken that would lose something.
pub const LOSS: &str = "something that the program holds would get lost";

/// How many ticks of `show` begin with each one of `main` (PORT-27, ISLAND-23).
const OF_SHOW: u64 = 2;

/// How the wall clock of a performance goes.
#[derive(Default)]
enum Goes {
    /// No version so far can read it.
    #[default]
    Unread,
    /// It is the one of the computer.
    With(Follows),
    /// A line from outside has set it, or the computer says no time zone: it goes on as it is.
    Alone,
}

/// The wall clock of a performance. Only a program that can read it is told of it.
#[derive(Default)]
struct WallClock {
    goes: Goes,
    /// What the version that performs has to do with it.
    now: follows::Says,
    /// The same of the one that is on its way.
    next: Option<follows::Says>,
}

impl WallClock {
    /// This version of the program is on its way.
    fn is_for(&mut self, text: &str) {
        let next = follows::Says::of(text);
        if matches!(self.goes, Goes::Unread) && next.reads {
            self.goes = Goes::With(Follows::begin());
        }
        self.next = Some(next);
    }

    /// The version that was on its way performs now, or the one before still does.
    fn is_decided(&mut self, performs: bool) {
        if let Some(next) = self.next.take_if(|_| performs) {
            self.now = next;
        }
        self.next = None;
    }

    /// The line that sets it with tick `k` of `show`, if one is to, or why the computer says no time zone.
    fn line(&mut self, k: u64, begun: Instant) -> Option<Result<String, String>> {
        let line = match &mut self.goes {
            Goes::With(clock) if self.now.reads || self.next.is_some_and(|next| next.reads) => {
                clock.line(k, begun)?
            }
            _ => return None,
        };
        if line.is_err() {
            self.goes = Goes::Alone;
        }
        Some(line)
    }

    /// To the version that performs its name means something else. The one on its way can mean the clock by it.
    fn is_refused(&mut self) {
        self.now.reads = false;
        if let Goes::With(clock) = &mut self.goes {
            clock.is_refused();
        }
    }
}

/// Where a program performs.
struct Stage<'s, 'k, 'h> {
    project: &'s Project,
    performance: &'s Performance<'s>,
    show: fn(&Value) -> String,
    keep: Option<Keep<'k>>,
    hear: Hear<'h>,
    begun: Option<Instant>,
    ticks: usize,
    /// The version that is on its way, and whether a loss is confirmed.
    coming: Option<(Project, bool)>,
    /// The one that was not taken because of a loss, and when that was told.
    losing: Option<(Project, Instant)>,
    network: Network,
    clock: WallClock,
    screen: Screen,
    failed: Option<String>,
}

impl Stage<'_, '_, '_> {
    /// How long after its begin tick `k` of `show` is now.
    fn since(&self, k: u64) -> Duration {
        let begun = self.begun.map_or(Duration::ZERO, |begun| begun.elapsed());
        begun.saturating_sub(begins_at(k))
    }

    /// Tells it; after a problem nothing more.
    fn tell(&mut self, told: Told) -> ControlFlow<()> {
        if self.failed.is_some() {
            return ControlFlow::Break(());
        }
        match (self.hear)(told) {
            Ok(()) => ControlFlow::Continue(()),
            Err(problem) => {
                self.failed = Some(problem);
                ControlFlow::Break(())
            }
        }
    }
}

impl Stage<'_, '_, '_> {
    fn tell_all(&mut self, all: Vec<Told>) {
        let _ = all.into_iter().try_for_each(|told| self.tell(told));
    }

    /// Tells that a message is of no use for this reason, unless one with its address was told before.
    fn miss(&mut self, device: &str, message: &Message, reason: &str) {
        if !self.network.misses(device, &message.address) {
            return;
        }
        let mut shown = message.to_string();
        if shown.len() > MESSAGE {
            shown.truncate(shown.floor_char_boundary(MESSAGE));
            shown.push('…');
        }
        let _ = self.tell(Told::Missed {
            device: device.to_string(),
            message: shown,
            reason: reason.to_string(),
        });
    }

    /// The lines that have come in until this moment; none after a problem, or behind the last one.
    fn lines_until(&mut self, begins: Instant) -> Option<Vec<Incoming>> {
        let left = || begins.saturating_duration_since(Instant::now());
        let mut lines = Vec::new();
        for _ in 0..LINES {
            match self.performance.lines.recv_timeout(left()) {
                Ok(Ok(line)) if line.trim() == END => return None,
                Ok(Ok(line)) => lines.push(Incoming::Line(line)),
                Ok(Err(line)) => {
                    let reason = "no text in UTF-8".to_string();
                    if self.tell(Told::Refused { line, reason }).is_break() {
                        return None;
                    }
                }
                Err(RecvTimeoutError::Timeout) => return Some(lines),
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        std::thread::sleep(left());
        Some(lines)
    }
}

impl Host for Stage<'_, '_, '_> {
    fn begins(&mut self, findings: &[Finding]) {
        let _ = self.tell(Told::Findings(placed(self.project, findings)));
        self.clock.is_for(self.project.text());
        self.clock.is_decided(true);
        self.begun = Some(Instant::now());
    }

    fn opens(&mut self, devices: &[Peripheral]) {
        let told = self.network.opens(devices);
        self.tell_all(told);
        self.screen.is_of_a_version_before = true;
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        // The last tick of `main` ends as in a rehearsal: when the next one would begin.
        let is_over = |ticks| k >= OF_SHOW * ticks as u64;
        if self.performance.ticks.is_some_and(is_over) || self.failed.is_some() {
            return None;
        }
        let begun = self.begun?;
        let lines = self.lines_until(begun + begins_at(k))?;
        let mut incoming = Vec::new();
        match self.clock.line(k, begun) {
            Some(Ok(line)) => incoming.push(Incoming::Clock(line)),
            Some(Err(reason)) => {
                let line = follows::WORD.to_string();
                let _ = self.tell(Told::Refused { line, reason });
            }
            None => {}
        }
        incoming.extend(lines);
        let (from_devices, told) = self.network.comes_in();
        self.tell_all(told);
        incoming.extend(from_devices);
        Some(incoming)
    }

    fn judged(&mut self, k: u64, of: &Incoming, line: &str, judged: Result<(), &'static str>) {
        let (at, after) = (k, self.ticks);
        let sets_the_clock = |line: &str| line.split_whitespace().next() == Some(follows::WORD);
        match (judged, of) {
            (Ok(()), Incoming::Line(line)) if sets_the_clock(line) && !self.clock.now.names => {
                self.clock.goes = Goes::Alone;
            }
            (Err(_), Incoming::Clock(_)) => return self.clock.is_refused(),
            _ => {}
        }
        let line = line.to_string();
        let _ = self.tell(match (judged, of) {
            (Ok(()), Incoming::Line(_)) => Told::Took { at, after, line },
            (Ok(()), _) => Told::Heard { at, after, line },
            (Err(reason), Incoming::Message(device, message)) => {
                return self.miss(device, message, reason);
            }
            (Err(reason), _) => Told::Refused {
                line,
                reason: reason.to_string(),
            },
        });
    }

    fn passes_by(&mut self, device: &str, message: &Message) {
        self.miss(device, message, "no entry of the device takes it");
    }

    fn shines(&mut self, lights: &[(&str, Levels)]) {
        let told = self.network.shines(lights);
        self.tell_all(told);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        if self.failed.is_some() {
            return ControlFlow::Break(());
        }
        let k = OF_SHOW * self.ticks as u64;
        self.ticks += 1;
        let (keep, screen) = (&mut self.keep, &mut self.screen);
        match shown(self.ticks, tick, self.show, keep, screen) {
            Ok(shown) => {
                let since = self.since(k);
                self.tell(Told::Tick {
                    number: self.ticks,
                    shown,
                    late: (since > begins_at(OF_SHOW)).then_some(since),
                })
            }
            Err(problem) => {
                self.failed = Some(problem);
                ControlFlow::Break(())
            }
        }
    }

    fn changes(&mut self) -> Option<New> {
        let mut next = None;
        for changed in self.performance.changes?.try_iter() {
            match changed {
                Changed::Version { project, confirm } => {
                    self.losing = None;
                    next = Some((project, confirm));
                }
                Changed::Confirm(at) => match self.losing.take_if(|(_, told)| *told <= at) {
                    Some((project, _)) => next = Some((Ok(project), true)),
                    None => {
                        let _ = self.tell(Told::Refused {
                            line: CONFIRM.to_string(),
                            reason: "no version waited for it".to_string(),
                        });
                    }
                },
            }
        }
        let (project, confirm) = next?;
        match project {
            Ok(project) => {
                let text = project.text().to_string();
                self.clock.is_for(&text);
                self.coming = Some((project, confirm));
                Some(New { text, confirm })
            }
            Err(problem) => {
                let _ = self.tell(Told::Kept {
                    reason: problem.as_str().into(),
                    findings: Vec::new(),
                });
                None
            }
        }
    }

    fn changed(&mut self, change: Change<'_>, findings: &[Finding]) {
        let Some((project, confirm)) = self.coming.take() else {
            return;
        };
        let findings = placed(&project, findings);
        self.clock
            .is_decided(matches!(change, Change::Swapped { .. }));
        let reason = match change {
            Change::Swapped { after } => {
                let _ = self.tell(Told::Swapped {
                    from: usize::try_from(after + 1).unwrap_or(usize::MAX),
                    findings,
                    text: project.text().to_string(),
                    confirm,
                });
                return;
            }
            Change::Loses => {
                self.losing = Some((project, Instant::now()));
                LOSS.into()
            }
            Change::Wrong => "it has an error".into(),
            Change::Kept { reason, at } => Reason::of(&project, reason, at),
        };
        let _ = self.tell(Told::Kept { reason, findings });
    }
}

/// A value as an answer shows it: as the vault does, a large raster by its size alone.
pub fn in_short(value: &Value) -> String {
    shortened_value(value, TEXELS)
}

/// The same as text for a person, who knows a Float by its shortest number, and whose terminal a text that came
/// from outside is to leave alone.
pub fn as_text(value: &Value) -> String {
    tame(&readable_value(value, TEXELS))
}

impl Answer {
    /// Whether the program was computed: no finding is an error, and nothing stopped the engine.
    pub fn is_whole(&self) -> bool {
        self.stops.is_none() && !self.findings.iter().any(|of| of.error)
    }

    /// The answer as JSON, with the names and the texts that the model uses in its answers over MCP
    /// (`model/mcp_server.py`): what the engine lacks stands under `stops`, what a finding means it
    /// does not say. Without a picture and without a stop their names are left out.
    pub fn json(&self) -> Json {
        self.with(Json::list(&self.ticks, |of| Json::object(of.entries())))
    }

    /// The same with one entry for ticks that show the same one after the other: `times` says how many.
    pub fn in_brief(&self) -> Json {
        let ticks: Vec<&[Shown]> = self.ticks.chunk_by(|a, b| a == b).collect();
        self.with(Json::list(&ticks, |same| {
            let mut entries = same[0].entries();
            if same.len() > 1 {
                entries.push(("times", Json::Int(same.len() as i64)));
            }
            Json::object(entries)
        }))
    }

    fn with(&self, ticks: Json) -> Json {
        let mut entries = vec![("findings", Json::list(&self.findings, Placed::json))];
        entries.push(("ticks", ticks));
        entries.extend(self.stops.iter().flat_map(|of| of.entries("stops")));
        Json::object(entries)
    }
}

impl Reason {
    /// The reason under this name, and beside it `where` it is.
    fn entries(&self, name: &'static str) -> Vec<(&'static str, Json)> {
        let mut entries = vec![(name, self.says.as_str().into())];
        entries.extend(self.at.as_ref().map(|at| ("where", at.json())));
        entries
    }
}

impl At {
    fn json(&self) -> Json {
        let word = self.word.as_deref();
        let mut entries: Vec<_> = word.map(|word| ("word", word.into())).into_iter().collect();
        entries.push(("file", self.file.as_str().into()));
        entries.push(("line", Json::Int(self.line.into())));
        Json::object(entries)
    }
}

impl Placed {
    fn json(&self) -> Json {
        Json::object([
            ("code", self.code.as_str().into()),
            ("file", self.file.as_str().into()),
            ("line", Json::Int(self.line.into())),
            ("error", Json::Bool(self.error)),
        ])
    }
}

impl Shown {
    /// Who has not asked for a picture sees by the value itself that it is no raster.
    pub(crate) fn hide_no_raster(&mut self) {
        let is_seen = self.value.is_none() || self.no_picture.as_deref() == Some(NO_RASTER);
        self.no_picture.take_if(|_| is_seen);
    }

    fn entries(&self) -> Vec<(&'static str, Json)> {
        let value = self.value.as_deref().map_or(Json::Null, Json::from);
        let effects = Json::list(&self.effects, |(value, target)| {
            Json::Text(format!("{value}->{target}"))
        });
        let mut entries = vec![("value", value), ("effects", effects)];
        entries.extend(self.picture.as_deref().map(|at| ("picture", at.into())));
        entries.extend(
            self.no_picture
                .as_deref()
                .map(|why| ("no_picture", why.into())),
        );
        entries
    }
}

impl Told {
    /// What is told as JSON, with the names of [`Answer::json`]: `findings`, `took` with the tick `at`
    /// which it was, `refused` with its `reason`, the name of a `device` with how it is `open`, with the reason why it
    /// is `gone`, or `closed`, what was `heard` of one, as `took`, and `missed` with the message that nothing was taken of and the
    /// `reason`, the number of a `tick` with what it gives, `swapped`
    /// with the number of the first tick of another version, or `kept` with the reason why the old one
    /// goes on, each beside the `findings` of the new one, and `stops`. How `late` a tick was stands
    /// there in milliseconds, and only where it was.
    pub fn json(&self) -> Json {
        Json::object(self.entries())
    }

    pub(crate) fn entries(&self) -> Vec<(&'static str, Json)> {
        let number = |n: u128| Json::Int(n.try_into().unwrap_or(i64::MAX));
        match self {
            Told::Findings(findings) => vec![("findings", Json::list(findings, Placed::json))],
            Told::Took { at, after, line } => vec![
                ("took", line.as_str().into()),
                ("at", number((*at).into())),
                ("after", number(*after as u128)),
            ],
            Told::Refused { line, reason } => vec![
                ("refused", line.as_str().into()),
                ("reason", reason.as_str().into()),
            ],
            Told::Device { name, state } => vec![
                ("device", name.as_str().into()),
                match state {
                    State::Open(how) => ("open", how.as_str().into()),
                    State::Gone(reason) => ("gone", reason.as_str().into()),
                    State::Closed => ("closed", Json::Bool(true)),
                },
            ],
            Told::Heard { at, after, line } => vec![
                ("heard", line.as_str().into()),
                ("at", number((*at).into())),
                ("after", number(*after as u128)),
            ],
            Told::Missed {
                device,
                message,
                reason,
            } => vec![
                ("missed", message.as_str().into()),
                ("device", device.as_str().into()),
                ("reason", reason.as_str().into()),
            ],
            Told::Tick {
                number: tick,
                shown,
                late,
            } => {
                let mut entries = vec![("tick", number(*tick as u128))];
                entries.extend(shown.entries());
                entries.extend(late.map(|late| ("late", number(late.as_millis()))));
                entries
            }
            Told::Swapped { from, findings, .. } => vec![
                ("swapped", number(*from as u128)),
                ("findings", Json::list(findings, Placed::json)),
            ],
            Told::Kept { reason, findings } => {
                let mut entries = reason.entries("kept");
                entries.push(("findings", Json::list(findings, Placed::json)));
                entries
            }
            Told::Stops(reason) => reason.entries("stops"),
        }
    }
}
