//! What one can ask the engine for, whoever asks: the command line, a language model over MCP, and later
//! an editor (ADR-0120 sentence 4). A command takes data and answers with data.

mod together;

use std::collections::VecDeque;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use crate::asleep::Sleeps;
use crate::audio::{Microphones, Speakers};
use crate::behind::{Behind, in_ms};
use crate::camera::Cameras;
use crate::disk::Disk;
use crate::dmx::Levels;
use crate::files::LASTS;
use crate::json::Json;
use crate::kept::File;
use crate::kernel::Device;
use crate::light::Falls;
use crate::lighting::Devices;
use crate::media::{Played, Samples, Stretch};
use crate::message::words;
use crate::midi::{Desks, Keys, Synths};
use crate::mode::Mode;
use crate::ndi::{Given, Outlets, Sources};
use crate::osc::Message;
use crate::picture::{NO_RASTER, NO_VALUE, Picture};
use crate::play::{
    Change, Comes, Computed, Contents, Host, Incoming, Looks, New, Peripheral, Seen, Sent,
    Snapshot, Unreadable, begins_at,
};
use crate::project::Project;
use crate::shown::{readable_value, shortened_value, shown_value, tame};
use crate::timecode::Timecodes;
use crate::together::Together;
use crate::typeface::{Face, Faces};
use crate::unfinished::{Lacking, Unfinished, unfinished};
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
    /// What the program still lacks (HOLE-02), also where a finding is an error.
    pub unfinished: Vec<Gap>,
    /// Why the engine does not list that, where it computes the program all the same.
    pub unlisted: Option<String>,
    /// Each tick that was computed, in order; none where a finding is an error. Where the engine
    /// stops in a later tick, those before it are what a shorter run gives.
    pub ticks: Vec<Shown>,
    /// What the engine lacks to go on, where it stopped, or that the time was over.
    pub stops: Option<Reason>,
}

/// Something that is not there yet, in its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    /// The name of the file.
    pub file: String,
    /// The line of that file, counted from 1.
    pub line: u32,
    pub lacks: Lacking,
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
        let at = at.map(|at| At::of(project, at));
        Reason { at, ..says.into() }
    }
}

impl At {
    fn of(project: &Project, at: &Place) -> At {
        let (file, line) = project.place(at.line);
        At {
            word: at.word.clone(),
            file: file.name.clone(),
            line,
        }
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
    /// The output that got this picture in this tick, where one was to be taken: `main` for the value of a program that
    /// gives nothing to an output. None where a picture of before still stands there.
    pub given: Option<String>,
    /// Whether `Panic` is on, so that the picture is black (CUE-49).
    pub is_dark: bool,
}

/// What keeps the picture of a tick, by the number of the tick, counted from 1: it says where the
/// picture is, if the answer is to name it, or why it cannot be kept.
pub type Keep<'k> = &'k mut dyn FnMut(usize, Taken) -> Result<Option<String>, String>;

/// The picture of a tick.
#[derive(Clone, Debug)]
pub struct Taken {
    picture: Picture,
    is_dark: bool,
}

impl Taken {
    /// What is to be seen of it: black while `Panic` is on (CUE-49).
    pub fn seen(self) -> Picture {
        match self.is_dark {
            true => Picture::black(self.picture.size()),
            false => self.picture,
        }
    }

    /// The picture itself, for whoever knows of `Panic` and shows black in its place.
    pub fn given(self) -> Picture {
        self.picture
    }
}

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
    let mut disk = Disk::of(project, rehearsal.size, false);
    let missing = missing_files(project, rehearsal.size, &mut disk);
    let faces = Faces {
        brought: project.font(),
        read: disk.faces().clone(),
    };
    let begun = Instant::now();
    let is_over = || {
        rehearsal
            .limit
            .is_some_and(|limit| begun.elapsed() >= limit)
    };
    let mut each = |tick| {
        match shown(
            ticks.len() + 1,
            tick,
            show,
            (&mut keep, &mut None),
            &mut screen,
            &mut Vec::new(),
        ) {
            (tick, Ok(())) => ticks.push(tick),
            (_, Err(problem)) => failed = Some(problem),
        }
        match failed.is_some() || is_over() {
            true => ControlFlow::Break(()),
            false => ControlFlow::Continue(()),
        }
    };
    let outcome = run_each(&program, &faces, &recording, device, &mut each);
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
    let (unfinished, unlisted) = match unfinished(&program) {
        Ok(found) => (found.into_iter().map(|of| gap(project, of)).collect(), None),
        Err(reason) => (Vec::new(), stops.is_none().then_some(reason)),
    };
    Ok(Answer {
        findings: all_placed(project, &findings, &missing),
        unfinished,
        unlisted,
        ticks,
        stops,
    })
}

/// The name of the output of a program that names none (DEVICE-72).
const MAIN: &str = "main";

/// What an output for a picture shows, which is the picture of a program that has one: it stays until the
/// program gives it something else, also over a swap (DEVICE-63). Of several outputs it is the one to which the
/// program, or the version that performs, gave something first.
#[derive(Default)]
struct Screen {
    /// The name of the output and what it shows, or why that is no picture.
    shows: Option<(String, Result<Picture, String>)>,
    is_of_a_version_before: bool,
    /// Whether the version that performs has no such output.
    is_gone: bool,
    /// Whether it goes out to other programs, and no screen of this computer is there for it (NDI-09).
    is_sent_out: bool,
}

/// What a tick gives the outputs that send their pictures to other programs, by their names (NDI-09).
type SentOut = Vec<(String, Picture)>;

impl Screen {
    /// Takes what a tick gives it, and says whether that is something. Whoever has a screen for every output gets all of
    /// them.
    fn is_given(
        &mut self,
        effects: Vec<Effect>,
        gives: &mut Option<Gives<'_>>,
        sent: &mut SentOut,
    ) -> bool {
        let mut is_given = false;
        for of in effects.into_iter().filter(|of| of.is_shown) {
            let Effect {
                target,
                value,
                is_sent_out,
                fit,
                ..
            } = of;
            let is_of_it = self.shows.as_ref().is_none_or(|(name, _)| *name == target);
            // What goes to other programs is to be seen here only as long as nothing else is (NDI-09).
            let is_of_it = is_of_it
                || match is_sent_out {
                    true => self.is_of_a_version_before && (self.is_sent_out || self.is_gone),
                    false => self.is_of_a_version_before || self.is_sent_out,
                };
            if !is_of_it && !is_sent_out && gives.is_none() {
                continue;
            }
            let picture = Picture::try_from(value).map(|picture| picture.lying(fit));
            if let (true, Ok(picture)) = (is_sent_out, &picture) {
                sent.push((target.clone(), Picture::clone(picture)));
            }
            if let (Some(gives), Ok(picture)) = (gives.as_mut(), &picture) {
                gives(&target, Picture::clone(picture));
            }
            if is_of_it {
                self.shows = Some((target, picture));
                self.is_sent_out = is_sent_out;
                (self.is_of_a_version_before, self.is_gone) = (false, false);
                is_given = true;
            }
        }
        is_given
    }

    /// A version with these outputs performs from now on. What is shown stays (DEVICE-63).
    fn goes_on(&mut self, outputs: &[String]) {
        self.is_of_a_version_before = true;
        let shows = self.shows.as_ref();
        self.is_gone = shows.is_some_and(|(name, _)| !outputs.contains(name));
    }

    /// Takes the value of a tick. It is to be seen as long as nothing was given to an output that is a screen, and where the
    /// version that performs has not got that output any more: whoever deletes a `Venue` sees the picture that is the value
    /// then. Gives none where an output shows something.
    fn is_worth(&mut self, value: Option<Value>) -> Option<Result<Picture, String>> {
        if self.shows.is_some() && !self.is_gone && !self.is_sent_out {
            return None;
        }
        let nothing = || Err(NO_VALUE.to_string());
        let picture = value.map_or_else(nothing, Picture::try_from);
        if picture.is_ok() {
            (self.shows, self.is_gone, self.is_sent_out) = (None, false, false);
        }
        self.shows.is_none().then_some(picture)
    }
}

/// What a tick gives, as text, with its picture kept, or why it has none: what an output shows, or else the value. Under
/// `Panic` it is black, as the engine stops at the only output that would stay bright, one with a `:role` (CUE-49).
/// Beside it stands why the picture cannot be kept.
fn shown(
    number: usize,
    tick: Tick,
    show: fn(&Value) -> String,
    (keep, gives): (&mut Option<Keep<'_>>, &mut Option<Gives<'_>>),
    screen: &mut Screen,
    sent: &mut SentOut,
) -> (Shown, Result<(), String>) {
    let Tick {
        value,
        lack,
        effects,
        is_dark,
    } = tick;
    // Before the pictures, which take the values with them: that way none is copied.
    let mut shown = Shown {
        value: match lack {
            Some(_) => Some("_".to_string()),
            None => value.as_ref().map(show),
        },
        effects: effects
            .iter()
            .map(|of| (show(&of.value), of.target.clone()))
            .collect(),
        picture: None,
        no_picture: None,
        given: None,
        is_dark,
    };
    let mut kept = Ok(());
    if let Some(keep) = keep {
        let is_new = screen.is_given(effects, gives, sent);
        let value = screen.is_worth(value);
        let output = screen.shows.as_ref().map(|(name, _)| name.clone());
        let is_new = is_new || output.is_none();
        let given = screen.shows.as_ref().map(|(_, picture)| picture.clone());
        match value.or(given).unwrap_or_else(|| Err(NO_VALUE.to_string())) {
            Ok(picture) => {
                if let (Some(gives), None) = (gives, &output) {
                    gives(MAIN, picture.clone());
                }
                shown.given = is_new.then(|| output.unwrap_or_else(|| MAIN.to_string()));
                match keep(number, Taken { picture, is_dark }) {
                    Ok(at) => shown.picture = at,
                    Err(problem) => kept = Err(problem),
                }
            }
            Err(why) => shown.no_picture = Some(why),
        }
    } else {
        // Nobody looks at the pictures here, and those for other programs go out all the same.
        let effects = effects.into_iter().filter(|of| of.is_sent_out);
        let pictures = effects.filter_map(|of| Some((of.target, of.value.try_into().ok()?)));
        sent.extend(pictures);
    }
    (shown, kept)
}

/// A source of a program that reads from a file.
struct Reads {
    /// The line of its declaration.
    line: u32,
    of: Peripheral,
    /// Whether that file is missing or cannot be read.
    is_missing: bool,
}

/// The sources of a program that read from files.
fn sources(program: &Comes<'_>, disk: &mut Disk) -> Vec<Reads> {
    let mut sources = Vec::new();
    program.sources(&mut |source| {
        sources.push(Reads {
            line: source.line,
            of: source.of.clone(),
            is_missing: !disk.can_read(source),
        });
    });
    sources
}

/// A hint at each source whose file is missing or cannot be read (FILE-72).
fn missing(sources: &[Reads]) -> Vec<Finding> {
    let missing = sources.iter().filter(|source| source.is_missing);
    let hint = |source: &Reads| Finding {
        code: "W-HINWEIS-24".to_string(),
        line: source.line,
    };
    missing.map(hint).collect()
}

/// The same hints at a program that nobody has read yet.
fn missing_files(project: &Project, size: Size, disk: &mut Disk) -> Vec<Finding> {
    let program = Comes {
        text: project.text(),
        size,
        version: None,
    };
    missing(&sources(&program, disk))
}

/// These findings and those at the files of a program, each in its file.
fn all_placed(project: &Project, findings: &[Finding], of_files: &[Finding]) -> Vec<Placed> {
    let mut all = [findings, of_files].concat();
    crate::in_order(&mut all);
    placed(project, &all)
}

fn gap(project: &Project, of: Unfinished) -> Gap {
    let (file, line) = project.place(of.line);
    Gap {
        file: file.name.clone(),
        line,
        lacks: of.what,
    }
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
    /// Whether it keeps up with the time where the computer does not: then its islands leave out ticks that have been due for
    /// too long (LAG-02, LAG-08), as a show must. Else it computes each of them, however late: what it gives then depends on
    /// no computer.
    pub keeps_up: bool,
    /// After how many ticks it ends; without them it goes on until someone ends it.
    pub ticks: Option<usize>,
    /// The lines that come in, and what comes in and is no text, as far as it can be shown. When no
    /// one sends any more, the run goes on without them.
    pub lines: &'r Receiver<Result<String, String>>,
    /// Whether the program writes files into its folder.
    pub writes: bool,
    /// Whether what the islands of the program left may get lost where the program has another place for it now
    /// (STORE-30).
    pub confirm: bool,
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
    /// The show begins now, as all that it needs is there.
    Begins,
    /// This `Stored` begins with what a run before has left in this file, which the path names from the folder of the
    /// program on. In a recording a line in the text of the module with this number says so, where one can (STORE-34).
    Found {
        stored: String,
        file: String,
        line: Option<(usize, String)>,
    },
    /// This island goes on where it was when the program stopped the last time (STORE-23). No line of a recording says so.
    Resumed { island: String },
    /// In this file lies something for a `Stored` of this name, and none of the program reads it.
    Left { stored: String, file: String },
    /// A line was taken in this tick of the island `show`, behind the tick of the program with this number,
    /// 0 where it had given none.
    Took { at: u64, after: usize, line: String },
    /// A line was not taken, for this reason, and changes nothing.
    Refused { line: String, reason: String },
    /// How it is with a device from now on.
    Device { name: String, state: State },
    /// What a device delivered in this tick of `show`, that it went or came back, how the clock of the computer stood, or
    /// that a picture was not there yet when a tick read it, as [`Told::Took`] says it of a line.
    Heard { at: u64, after: usize, line: String },
    /// For so long a tick of an island has computed that began with this tick of `show` or after it, before the next one,
    /// while others went on beside it, as a line of a script says it (LAG-34). It is told once the tick has ended, so behind
    /// what belongs to later ticks of `show`; the program had given so many ticks when it began.
    Lasted { at: u64, after: usize, line: String },
    /// In each of the last three seconds this island has left out ticks, as the computer does not keep up with it; once
    /// more after a minute in which that goes on (LAG-32).
    Behind(Behind<At>),
    /// For a minute the island of this name, which was behind, has left out none.
    KeepsUp { island: String },
    /// The program takes nothing of a message for a device, for this reason. Of each address this is told once.
    Missed {
        device: String,
        message: String,
        reason: String,
    },
    /// What someone wanted written of the performance, such as a recording, ends behind this tick, or before the first
    /// one where it is 0, as nothing more can be written there, for this reason. The performance goes on.
    Lost {
        name: String,
        after: usize,
        reason: String,
    },
    /// A cue or a control of the desk that turns has moved the fader of this Control to this value (CUE-23, CUE-24,
    /// CUE-40), as the tick that is told next finds it.
    Moved { control: String, value: String },
    /// Panic is on from now on, or off again: whoever shows a picture shows black as long as it is on (CUE-49). The tick
    /// that is told next can still compute for long, and what is told last holds for its picture, too.
    PutOut { is_dark: bool },
    /// This expression gave a cue, a control of the desk or a `Send` nothing that it could use, so what it was for did not
    /// happen (CUE-65).
    Dropped {
        expression: String,
        file: String,
        line: u32,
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
        /// The number of the first tick that it gives: 1 where the version before goes on, and the program that is to
        /// begin cannot take its place, which [`Told::Kept`] says then (STORE-30).
        from: usize,
        findings: Vec<Placed>,
        project: Project,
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
/// [`rehearse`] does. Where a picture cannot be kept, the tick says why it has none, and the performance goes on.
///
/// The ticks are computed in their order. One that the engine cannot compute in its time is late, and those after it follow
/// without a pause until they are on time again, or some are left out, as [`Performance::keeps_up`] says.
pub fn perform(
    project: &Project,
    performance: &Performance<'_>,
    device: Option<&mut (dyn Device + 'static)>,
    show: fn(&Value) -> String,
    keep: Option<Keep<'_>>,
    hear: Hear<'_>,
) -> Result<(), String> {
    let watches = Watches {
        keep,
        ..Watches::default()
    };
    perform_and_look(project, performance, device, show, watches, hear)
}

/// Takes what there is to see of the program behind a tick, before that is told.
pub type Look<'l> = &'l mut dyn FnMut(Seen);

/// Takes each picture that a tick gives an output, with the name of that, before the tick is told: `main` for the value of a
/// program that gives nothing to an output.
pub type Gives<'g> = &'g mut dyn FnMut(&str, Picture);

/// What someone wants of a performance beside what is told.
#[derive(Default)]
pub struct Watches<'w> {
    /// The picture of each tick, which is that of one output.
    pub keep: Option<Keep<'w>>,
    /// The pictures of all outputs, where there is a `keep`, too.
    pub gives: Option<Gives<'w>>,
    pub look: Option<Look<'w>>,
    /// Whether who looks wants to see what the expressions give, too, as long as this says so ([`Host::watches`]).
    pub values: Option<&'w AtomicBool>,
    /// And whether what they cost ([`Host::measures`]).
    pub costs: Option<&'w AtomicBool>,
    /// Whether who looks sees nothing at all while it wants neither.
    pub rests: bool,
}

/// [`perform`], and someone looks into the program meanwhile.
pub fn perform_and_look(
    project: &Project,
    performance: &Performance<'_>,
    device: Option<&mut (dyn Device + 'static)>,
    show: fn(&Value) -> String,
    watches: Watches<'_>,
    hear: Hear<'_>,
) -> Result<(), String> {
    let program = Program {
        text: project.text(),
        size: performance.size,
    };
    // The versions of a program that another computer leads come from there, and nothing is written here.
    let (versions, come) = channel();
    let own = performance.changes;
    let follows;
    let performance = match project.together() {
        Some(Together::Follows(joined)) => {
            follows = Performance {
                writes: false,
                confirm: joined.confirms(),
                changes: Some(&come),
                ..*performance
            };
            &follows
        }
        _ => performance,
    };
    let Watches {
        keep,
        gives,
        look,
        values,
        costs,
        rests,
    } = watches;
    let mut stage = Stage {
        project,
        performance,
        show,
        keep,
        gives,
        look,
        values,
        costs,
        rests,
        hear,
        begun: None,
        before: Duration::ZERO,
        ahead: 0,
        sleeps: performance.keeps_up.then(Sleeps::begins).flatten(),
        ticks: 0,
        since: VecDeque::new(),
        lies: [Duration::ZERO; 2],
        performs: project.clone(),
        coming: None,
        known: None,
        losing: None,
        network: Devices::of(project),
        disk: Disk::of(project, performance.size, performance.writes),
        speakers: Speakers::of(project.media().cloned()),
        microphones: Microphones::of(project.media().cloned()),
        cameras: Cameras::of(project.media().cloned()),
        sources: Sources::of(project.media().cloned()),
        outlets: Outlets::of(project.media().cloned()),
        sent_out: Given::default(),
        keys: Keys::of(project.media().cloned()),
        timecodes: Timecodes::of(project.media().cloned()),
        desks: Desks::of(project.media().cloned()),
        synths: Synths::of(project.media().cloned()),
        clock: WallClock::default(),
        screen: Screen::default(),
        failed: None,
    };
    let outcome = together::play(&program, device, &mut stage, (versions, own));
    if stage.coming.take().is_some() {
        let _ = stage.tell(Told::Kept {
            reason: ENDED.into(),
            findings: Vec::new(),
        });
    }
    let told = stage.disk.ends();
    stage.tell_all(told);
    if let Some(problem) = stage.failed {
        return Err(problem);
    }
    let (findings, stops) = match outcome {
        Outcome::Error { findings } | Outcome::Values { findings, .. } => (findings, None),
        Outcome::Stop {
            reason,
            findings,
            at,
        } => {
            let project = &stage.performs;
            (findings, Some(Reason::of(project, &reason, at.as_ref())))
        }
    };
    if stage.begun.is_none() {
        let missing = missing_files(project, performance.size, &mut stage.disk);
        hear(Told::Findings(all_placed(project, &findings, &missing)))?;
    }
    stops.map_or(Ok(()), |reason| hear(Told::Stops(reason)))
}

/// The most lines that come in within one tick; those behind them wait for the next.
const LINES: usize = 1000;

/// How long the program waits before it begins for the devices that take a while to open.
const PATIENCE: Duration = Duration::from_secs(5);

/// How much of a message is told where the program takes nothing of it.
const MESSAGE: usize = 200;

/// The line that stands for [`Changed::Confirm`].
pub const CONFIRM: &str = ";; confirm";

/// The line that ends a performance, as the last of its ticks does: what a device waits for is said.
pub const END: &str = ";; end";

/// Why a version is not taken that was on its way when the program ended.
pub const ENDED: &str = "the program has ended before it could take its place";

/// Why a program is not taken in which a name stands that nothing binds.
pub use crate::part::UNKNOWN;

/// Why a version is not taken that would lose something.
pub const LOSS: &str = "something that the program holds would get lost";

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
        let says = follows::Says::of(text);
        let follows = (self.is_unread() && says.reads).then(Follows::begin);
        self.is_said(says, follows);
    }

    /// The same where it is known already what it has to do with the clock, and something follows the one of the computer
    /// if this is the first that can read it.
    fn is_said(&mut self, next: follows::Says, follows: Option<Follows>) {
        if let Some(follows) = follows.filter(|_| self.is_unread()) {
            self.goes = Goes::With(follows);
        }
        self.next = Some(next);
    }

    fn is_unread(&self) -> bool {
        matches!(self.goes, Goes::Unread)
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

    /// Whether what it shows holds: somebody has set it, or the version that performs is told of each change. Behind a swap
    /// to one that cannot read it the last line grows old.
    fn holds(&self) -> bool {
        matches!(self.goes, Goes::Alone) || self.now.reads
    }

    /// To the version that performs its name means something else. The one on its way can mean the clock by it.
    fn is_refused(&mut self) {
        self.now.reads = false;
        self.says_it_again();
    }

    /// The next tick has a line that sets it, whether the program has taken the last one or not.
    fn says_it_again(&mut self) {
        if let Goes::With(clock) = &mut self.goes {
            clock.is_refused();
        }
    }
}

/// What is found out about a version beside the ticks.
struct Known {
    clock: follows::Says,
    /// What follows the clock of the computer, for the first version that can read it.
    follows: Option<Follows>,
    sources: Vec<Reads>,
}

/// Where a program performs.
struct Stage<'s, 'k, 'l, 'h> {
    project: &'s Project,
    performance: &'s Performance<'s>,
    show: fn(&Value) -> String,
    keep: Option<Keep<'k>>,
    gives: Option<Gives<'l>>,
    look: Option<Look<'l>>,
    values: Option<&'l AtomicBool>,
    costs: Option<&'l AtomicBool>,
    rests: bool,
    hear: Hear<'h>,
    begun: Option<Instant>,
    /// What time the show had then: another one than 0 where it is that of another computer.
    before: Duration,
    /// So many ticks of `show` later the program takes what comes in: those that follow need the time.
    ahead: u64,
    /// Who says for how long the computer has slept, where its clock does not.
    sleeps: Option<Sleeps>,
    ticks: usize,
    /// From which tick of `show` on there were so many of them, for each number of the last ten minutes.
    since: VecDeque<(u64, usize)>,
    /// When the last one of them begins, counted from the begin of the run, and when the next one does.
    lies: [Duration; 2],
    performs: Project,
    /// The version that is on its way, whether a loss is confirmed, and its sources, once they are known.
    coming: Option<(Project, bool, Vec<Reads>)>,
    /// Says what was found out about it beside the ticks.
    known: Option<Receiver<Known>>,
    /// The one that was not taken because of a loss, and when that was told.
    losing: Option<(Project, Instant)>,
    network: Devices,
    disk: Disk,
    speakers: Speakers,
    microphones: Microphones,
    cameras: Cameras,
    sources: Sources,
    outlets: Outlets,
    sent_out: Given,
    keys: Keys,
    timecodes: Timecodes,
    desks: Desks,
    synths: Synths,
    clock: WallClock,
    screen: Screen,
    failed: Option<String>,
}

/// A message as it is told where the program takes nothing of it.
pub(crate) fn in_part(mut message: String) -> String {
    if message.len() > MESSAGE {
        message.truncate(message.floor_char_boundary(MESSAGE));
        message.push('…');
    }
    message
}

impl Stage<'_, '_, '_, '_> {
    /// How long this time of the run is ago, without the time that the computer has slept since then.
    fn since(&mut self, at: Duration) -> Duration {
        let slept = self.sleeps.as_ref().map(Sleeps::since);
        if let Some(slept) = slept.filter(|slept| *slept > Duration::ZERO) {
            self.begins_later(slept);
        }
        let begun = self.begun.map_or(Duration::ZERO, |begun| begun.elapsed());
        (self.before + begun).saturating_sub(at)
    }

    /// The run has begun so much later than it did, as nothing of it went on meanwhile.
    fn begins_later(&mut self, by: Duration) {
        if let Some(begun) = &mut self.begun {
            *begun += by;
            self.disk.show.begins(*begun);
        }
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

impl Stage<'_, '_, '_, '_> {
    fn tell_all(&mut self, all: Vec<Told>) {
        let _ = all.into_iter().try_for_each(|told| self.tell(told));
    }

    /// Tells that a message is of no use for this reason, unless one with its address was told before.
    fn miss(&mut self, device: &str, address: &str, message: String, reason: &str) {
        if !self.network.now().misses(device, address) {
            return;
        }
        let _ = self.tell(Told::Missed {
            device: device.to_string(),
            message: in_part(message),
            reason: reason.to_string(),
        });
    }

    /// Takes what was found out about the version that is on its way.
    fn hears_of_it(&mut self) {
        let known = self.known.take().and_then(|known| known.try_recv().ok());
        let Some(Known {
            clock,
            follows,
            sources,
        }) = known
        else {
            return;
        };
        self.clock.is_said(clock, follows);
        if let Some(coming) = &mut self.coming {
            coming.2 = sources;
        }
    }

    fn begins_now(&mut self) {
        let now = Instant::now();
        self.begun = Some(now);
        self.disk.show.begins(now);
    }

    /// Tick `k` of `show` is the next one: when it begins. None where someone has stopped listening.
    fn begins_with(&mut self, k: u64) -> Option<Instant> {
        if self.failed.is_some() {
            return None;
        }
        if self.since.back().is_none_or(|last| last.1 < self.ticks) {
            self.since.push_back((k, self.ticks));
        }
        while self.since.get(1).is_some_and(|of| of.0 + LASTS < k) {
            self.since.pop_front();
        }
        Some(self.begun? + begins_at(k).saturating_sub(self.before))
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

impl Host for Stage<'_, '_, '_, '_> {
    fn mode(&self) -> Mode {
        self.project.mode()
    }

    fn font(&self) -> Option<Face> {
        self.project.font()
    }

    fn begins(&mut self, findings: &[Finding]) {
        let missing = missing_files(self.project, self.performance.size, &mut self.disk);
        let findings = all_placed(self.project, findings, &missing);
        let _ = self.tell(Told::Findings(findings));
        self.clock.is_for(self.project.text());
        self.clock.is_decided(true);
        self.begun = Some(Instant::now());
    }

    fn kept(&mut self) -> Vec<File> {
        self.disk.what_is_stored()
    }

    fn finds(&mut self, stored: &str, file: &str, line: Option<(usize, &str)>) {
        let _ = self.tell(Told::Found {
            stored: stored.to_string(),
            file: self.disk.path_of_stored(file),
            line: line.map(|(module, line)| (module, line.to_string())),
        });
    }

    fn leaves(&mut self, stored: &str, file: &str) {
        let _ = self.tell(Told::Left {
            stored: stored.to_string(),
            file: self.disk.path_of_stored(file),
        });
    }

    fn cannot_take(&mut self, file: &str, why: &str) {
        let _ = self.tell(Told::Device {
            name: self.disk.path_of_stored(file),
            state: State::Gone(why.to_string()),
        });
    }

    fn snapshot(&mut self) -> Option<Result<Snapshot, String>> {
        self.disk.snapshot()
    }

    fn confirms(&self) -> bool {
        self.performance.confirm
    }

    fn wants(&self) -> Option<usize> {
        let there = match self.project.together() {
            Some(Together::Follows(joined)) => joined.wants(),
            _ => None,
        };
        there.into_iter().chain(self.performance.ticks).min()
    }

    fn goes_on(&mut self, islands: &[String], at: Duration) {
        self.disk.show.goes_on(at);
        for island in islands {
            let island = island.clone();
            let _ = self.tell(Told::Resumed { island });
        }
    }

    fn stays_with(&mut self, text: &str, change: Change<'_>, findings: &[Finding]) {
        // As if the program had begun with the version before and this one came at once.
        self.clock.is_for(text);
        self.coming = Some((self.project.as_it_was(text), false, Vec::new()));
        self.changed(Change::Swapped { after: 0 }, &[]);
        let program = Comes {
            text: self.project.text(),
            size: self.performance.size,
            version: None,
        };
        let sources = sources(&program, &mut self.disk);
        self.coming = Some((self.project.clone(), self.performance.confirm, sources));
        self.changed(change, findings);
    }

    fn forgets(&mut self, island: &str, why: &str) {
        let _ = self.tell(Told::Missed {
            device: island.to_string(),
            message: "its state".to_string(),
            reason: why.to_string(),
        });
    }

    fn keeps_snapshots(&self) -> bool {
        self.disk.keeps_snapshots()
    }

    fn snaps(&mut self, snapshot: Option<Snapshot>) {
        let told = self.disk.snaps(snapshot);
        self.tell_all(told.into_iter().collect());
    }

    fn notes(&mut self, tick: Vec<u8>) {
        self.disk.notes(tick);
    }

    fn stands(&mut self, is_the_first_time: bool) {
        let since = Instant::now();
        self.disk.stands(is_the_first_time);
        if is_the_first_time {
            self.begins_later(since.elapsed());
        }
    }

    fn keeps(&mut self, files: Vec<File>) {
        let told = self.disk.stores(files);
        self.tell_all(told.into_iter().collect());
    }

    fn opens(&mut self, devices: &[Peripheral]) {
        let is_first = self.speakers.is_first();
        // The first tick has the devices that are there; afterwards the show does not wait for one.
        let patience = if is_first { PATIENCE } else { Duration::ZERO };
        let told = self.network.opens(devices, patience);
        self.tell_all(told);
        let told = self.disk.opens(devices);
        self.tell_all(told);
        let told = self.speakers.opens(devices);
        self.tell_all(told);
        let told = self.microphones.opens(devices);
        self.tell_all(told);
        let told = self.cameras.opens(devices);
        self.tell_all(told);
        self.sent_out.goes_on(devices);
        let told = self.outlets.opens(devices);
        self.tell_all(told);
        // Behind them, as what the program sends itself is no source for it (NDI-05).
        let told = self.sources.opens(devices);
        self.tell_all(told);
        let told = self.keys.opens(devices);
        self.tell_all(told);
        let told = self.timecodes.opens(devices);
        self.tell_all(told);
        let told = self.desks.opens(devices);
        self.tell_all(told);
        let told = self.synths.opens(devices);
        self.tell_all(told);
        if is_first {
            // To open them takes a while, and the first tick is not to be late for that.
            self.begins_now();
            self.network.now().show_begins();
            let _ = self.tell(Told::Begins);
        }
    }

    fn shows_at(&mut self, outputs: &[String]) {
        self.screen.goes_on(outputs);
    }

    fn loads(&mut self, sources: &[Peripheral]) {
        self.hears_of_it();
        self.disk.loads(sources);
    }

    fn loaded(&mut self, waits: bool) -> Option<Vec<Incoming>> {
        let loaded = self.disk.loaded(waits)?;
        if waits {
            // The show begins once everything is there.
            self.begins_now();
        }
        Some(loaded)
    }

    fn uses(&mut self, sources: Vec<&str>) {
        self.disk.uses(&sources);
    }

    fn is_late(&mut self, k: u64) -> Duration {
        match self.performance.keeps_up {
            true => self.since(begins_at(k)),
            false => Duration::ZERO,
        }
    }

    fn has_time(&mut self, k: u64) -> Option<Duration> {
        let begins = self.begun? + begins_at(k);
        let left = begins.saturating_duration_since(Instant::now());
        (left > Duration::ZERO).then_some(left)
    }

    fn shows(&mut self, output: &str) -> Option<String> {
        self.project.refresh()?.says(output)
    }

    fn waits(&mut self, until: Duration) {
        if let Some(begun) = self.begun {
            let begins = begun + until.saturating_sub(self.before);
            std::thread::sleep(begins.saturating_duration_since(Instant::now()));
        }
    }

    fn runs_like(&mut self, k: u64, line: &str) {
        let (at, after, line) = (k, self.ticks, line.to_string());
        let _ = self.tell(Told::Heard { at, after, line });
    }

    fn took(&mut self, k: u64, line: &str) {
        let begun = self.since.partition_point(|of| of.0 <= k).checked_sub(1);
        let after = begun.map_or(0, |last| self.since[last].1);
        let (at, line) = (k, line.to_string());
        let _ = self.tell(Told::Lasted { at, after, line });
    }

    fn is_behind(&mut self, of: Behind) {
        let of = of.placed(|at| At::of(self.project, &at));
        let _ = self.tell(Told::Behind(of));
    }

    fn is_behind_no_more(&mut self, island: &str) {
        let island = island.to_string();
        let _ = self.tell(Told::KeepsUp { island });
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        let begins = self.begins_with(k)?;
        let lines = self.lines_until(begins)?;
        let begun = self.begun?;
        let mut incoming = Vec::new();
        match self.clock.line(k + self.ahead, begun) {
            Some(Ok(line)) => incoming.push(Incoming::Clock(line)),
            Some(Err(reason)) => {
                let line = follows::WORD.to_string();
                let _ = self.tell(Told::Refused { line, reason });
            }
            None => {}
        }
        let all = [
            self.network.now().comes_in(),
            self.disk.comes_in(),
            self.speakers.comes_in(),
            self.microphones.comes_in(),
            self.cameras.comes_in(),
            self.sources.comes_in(),
            self.sent_out.comes_in(&mut self.outlets),
            self.keys.comes_in(),
            self.timecodes.comes_in(begun + begins_at(k + self.ahead)),
            self.desks.comes_in(),
            self.synths.comes_in(),
        ];
        for (come, told) in all {
            self.tell_all(told);
            incoming.extend(come);
        }
        // Behind what the engine says of the devices: of one that it does not open, someone can say that it is there, also
        // before the first tick, with which the engine says that it is not.
        incoming.extend(lines);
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
                return self.miss(device, &message.address, message.to_string(), reason);
            }
            (Err(reason), Incoming::Words(device, line)) => {
                return self.miss(device, reason, tame(line).to_string(), reason);
            }
            (Err(reason), Incoming::Says(device, says)) => {
                return self.miss(device, reason, says.clone(), reason);
            }
            (Err(reason), Incoming::Turns(device, control, _)) => {
                return self.miss(device, reason, format!("(midi-cc {control})"), reason);
            }
            (Err(reason), Incoming::Picture(device, _)) => {
                return self.miss(device, reason, "a picture".to_string(), reason);
            }
            (Err(reason), Incoming::Draws(device, _)) => {
                return self.miss(device, reason, "a stroke".to_string(), reason);
            }
            (Err(reason), Incoming::File(..)) => Told::Refused {
                line: in_part(line),
                reason: reason.to_string(),
            },
            (Err(reason), _) => Told::Refused {
                line,
                reason: reason.to_string(),
            },
        });
    }

    fn lacks(&mut self, k: u64, line: &str) {
        let (at, after, line) = (k, self.ticks, line.to_string());
        let _ = self.tell(Told::Heard { at, after, line });
    }

    fn passes_by(&mut self, device: &str, message: &Message) {
        let reason = "no entry of the device takes it";
        self.miss(device, &message.address, message.to_string(), reason);
    }

    fn leaves_out(&mut self, device: &str, line: &str) {
        let reason = match words(line).count() {
            0 => return,
            1 => "its word does not fit the entries of the device".to_string(),
            count => format!("its {count} words do not fit the entries of the device"),
        };
        // Once for each number of words: who sends one such line sends many.
        self.miss(device, &reason, tame(line).to_string(), &reason);
    }

    fn reads(&mut self, source: &str, contents: &Contents, read: Result<(), Unreadable>) {
        let told = self.disk.reads(source, contents, read);
        self.tell_all(told.into_iter().collect());
    }

    fn sends(&mut self, mut sent: Vec<Sent>) {
        if !self.clock.holds() {
            sent.iter_mut().for_each(|of| of.wall_clock = None);
        }
        let told = self.network.now().sends(&sent);
        self.tell_all(told);
        self.synths.sends(&sent);
        if let Some(begun) = self.begun {
            let told = self.disk.sends(sent, begun);
            self.tell_all(told);
        }
    }

    fn computes(&mut self, ticks: Vec<Computed>) {
        self.synths.compute(&ticks);
    }

    fn sounds(&mut self, output: &str, tick: Played) {
        self.speakers.plays(output, tick);
    }

    fn hears(&mut self, microphone: &str, ticks: Stretch) -> Option<Vec<[f32; 2]>> {
        self.microphones.samples(microphone, ticks)
    }

    fn samples(&mut self, output: &str, samples: Samples) {
        self.speakers.samples(output, samples);
    }

    fn shines(&mut self, lamps: Vec<Falls>, lights: &[(&str, Levels)]) {
        let told = self.network.now().gives(lamps, lights);
        self.tell_all(told);
    }

    fn moves(&mut self, faders: Vec<(&str, Value)>) {
        let moved = faders.into_iter().map(|(name, value)| Told::Moved {
            control: name.to_string(),
            value: shown_value(&value),
        });
        self.tell_all(moved.collect());
    }

    fn puts_out(&mut self, is_dark: bool) {
        let _ = self.tell(Told::PutOut { is_dark });
    }

    fn drops(&mut self, expressions: Vec<Place>) {
        let project = self.project;
        let dropped = expressions.into_iter().map(|of| {
            let (file, line) = project.place(of.line);
            Told::Dropped {
                expression: of.word.unwrap_or_default(),
                file: file.name.clone(),
                line,
            }
        });
        self.tell_all(dropped.collect());
    }

    fn falls_back(&mut self, lamps: Vec<Falls>) {
        self.network.now().falls_back(lamps);
    }

    fn looks(&self) -> bool {
        self.look.is_some() && (!self.rests || self.watches() || self.measures())
    }

    fn watches(&self) -> bool {
        let wants = |of: &AtomicBool| of.load(Ordering::Relaxed);
        self.values.is_some_and(wants)
    }

    fn measures(&self) -> bool {
        self.costs.is_some_and(|of| of.load(Ordering::Relaxed))
    }

    fn sees(&mut self, seen: Seen) {
        if let Some(look) = &mut self.look {
            look(seen);
        }
    }

    fn lies(&mut self, at: Duration, next: Duration) {
        self.lies = [at, next];
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        if self.failed.is_some() {
            return ControlFlow::Break(());
        }
        self.ticks += 1;
        let takes = (&mut self.keep, &mut self.gives);
        let (is_dark, mut sent) = (tick.is_dark, SentOut::new());
        let (mut shown, kept) = shown(
            self.ticks,
            tick,
            self.show,
            takes,
            &mut self.screen,
            &mut sent,
        );
        self.sent_out.takes(&mut self.outlets, sent, is_dark);
        if let Err(problem) = kept {
            // The show goes on without it, and the next tick tries again.
            (shown.given, shown.no_picture) = (None, Some(problem));
        }
        let [at, next] = self.lies;
        let since = self.since(at);
        self.tell(Told::Tick {
            number: self.ticks,
            shown,
            late: (since > next - at).then_some(since),
        })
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
                self.coming = Some((project, confirm, Vec::new()));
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

    fn looks_at_it(&mut self) -> Option<Looks> {
        let (says, known) = channel();
        self.known = Some(known);
        let mut disk = self.disk.beside(self.project);
        let is_unread = self.clock.is_unread();
        Some(Box::new(move |program| {
            let clock = follows::Says::of(program.text);
            let follows = (is_unread && clock.reads).then(|| Follows::begin().once_known());
            // Where the performance is over no one hears it.
            let _ = says.send(Known {
                clock,
                follows,
                sources: sources(program, &mut disk),
            });
        }))
    }

    fn goes_on_beside(&self) -> bool {
        true
    }

    fn waits_for_no_tick(&self) -> bool {
        // While all others go on beside one, ticks can be left out.
        self.performance.keeps_up
    }

    fn changed(&mut self, change: Change<'_>, findings: &[Finding]) {
        self.hears_of_it();
        let Some((project, confirm, mut sources)) = self.coming.take() else {
            return;
        };
        for source in &mut sources {
            source.is_missing |= self.disk.is_unreadable(&source.of);
        }
        let missing = missing(&sources);
        let is_swapped = matches!(change, Change::Swapped { .. });
        if !is_swapped {
            self.disk.stays();
        }
        self.clock.is_decided(is_swapped);
        let findings = all_placed(&project, findings, &missing);
        let reason = match change {
            Change::Swapped { after } => {
                self.performs = project.clone();
                let _ = self.tell(Told::Swapped {
                    from: usize::try_from(after + 1).unwrap_or(usize::MAX),
                    findings,
                    project,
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
    /// does not say. Where nothing is unfinished, no picture was taken or nothing stops, that name is left out.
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
        if !self.unfinished.is_empty() {
            entries.push(("unfinished", Json::list(&self.unfinished, Gap::json)));
        }
        let unlisted = self.unlisted.as_deref();
        entries.extend(unlisted.map(|why| ("unlisted", why.into())));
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

impl Gap {
    fn json(&self) -> Json {
        Json::object([
            ("file", self.file.as_str().into()),
            ("line", Json::Int(self.line.into())),
            ("text", Json::Text(self.lacks.to_string())),
        ])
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
    /// Who has not asked for a picture sees by the value itself that it is no raster, or that there is none.
    pub(crate) fn hide_no_raster(&mut self) {
        self.no_picture
            .take_if(|why| [NO_RASTER, NO_VALUE].contains(&why.as_str()));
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
        entries.extend(self.is_dark.then_some(("dark", Json::Bool(true))));
        entries
    }
}

impl Told {
    /// What is told as JSON, with the names of [`Answer::json`]: `findings`, `took` with the tick `at`
    /// which it was, `found` with the name of a `Stored` and the `file` in which a run before has left it something,
    /// `resumed` with the name of an island that goes on where it was, `left` with the same where no `Stored` of the program has the name,
    /// `refused` with its `reason`, the name of a `device` with how it is `open`, with the reason why it
    /// is `gone`, or `closed`, what was `heard` of one, as `took`, how long a tick `lasted` that others did not wait for, `behind` with the name of an island that leaves out ticks, how
    /// many it `computes` `of` how many `a_second`, how many milliseconds one `takes` and `has`, `where` the program takes the
    /// `longest` and for how many of them, `waits_for` with the island that computes longest and how much of each second it
    /// takes, and `since_swap`, `keeps_up` with the name of one that leaves out none any more, `missed` with the message that nothing was taken of and the
    /// `reason`, `lost` with the name of what can no longer be written, the number of the last tick in it and the
    /// `reason`, the number of a `tick` with what it gives, `swapped` with the number of the first tick of another
    /// version, or `kept` with the reason why the old one goes on, each beside the `findings` of the new one, and `stops`. How `late` a tick was stands
    /// there in milliseconds, and only where it was.
    pub fn json(&self) -> Json {
        Json::object(self.entries())
    }

    pub(crate) fn entries(&self) -> Vec<(&'static str, Json)> {
        let number = |n: u128| Json::Int(n.try_into().unwrap_or(i64::MAX));
        match self {
            Told::Findings(findings) => vec![("findings", Json::list(findings, Placed::json))],
            Told::Begins => Vec::new(),
            Told::Found { stored, file, line } => {
                let mut entries = vec![
                    ("found", stored.as_str().into()),
                    ("file", file.as_str().into()),
                ];
                if line.is_none() {
                    entries.push(("not_recorded", Json::Bool(true)));
                }
                entries
            }
            Told::Resumed { island } => vec![("resumed", island.as_str().into())],
            Told::Left { stored, file } => {
                vec![
                    ("left", stored.as_str().into()),
                    ("file", file.as_str().into()),
                ]
            }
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
            Told::Lasted { at, after, line } => vec![
                ("lasted", line.as_str().into()),
                ("at", number((*at).into())),
                ("after", number(*after as u128)),
            ],
            Told::Behind(of) => {
                let ms = |time| Json::Number(in_ms(time));
                let mut entries = vec![
                    ("behind", of.island.as_str().into()),
                    ("computes", Json::Int(of.computes.into())),
                    ("of", Json::Int(of.of.into())),
                    ("a_second", of.beat.called().into()),
                    ("takes", ms(of.takes)),
                    ("has", ms(of.has)),
                ];
                if let Some((at, time)) = &of.dearest {
                    entries.extend([("where", at.json()), ("longest", ms(*time))]);
                }
                if let Some((island, time)) = &of.waits_for {
                    entries.push(("waits_for", island.as_str().into()));
                    entries.push(("which_takes", ms(*time)));
                }
                let swap = of
                    .since_swap
                    .map(|swap| ("since_swap", number(swap.into())));
                entries.extend(swap);
                entries
            }
            Told::KeepsUp { island } => vec![("keeps_up", island.as_str().into())],
            Told::Missed {
                device,
                message,
                reason,
            } => vec![
                ("missed", message.as_str().into()),
                ("device", device.as_str().into()),
                ("reason", reason.as_str().into()),
            ],
            Told::Lost {
                name,
                after,
                reason,
            } => vec![
                ("lost", name.as_str().into()),
                ("after", number(*after as u128)),
                ("reason", reason.as_str().into()),
            ],
            Told::Moved { control, value } => vec![
                ("moved", control.as_str().into()),
                ("to", value.as_str().into()),
            ],
            Told::PutOut { is_dark } => vec![("put_out", Json::Bool(*is_dark))],
            Told::Dropped {
                expression,
                file,
                line,
            } => vec![
                ("dropped", expression.as_str().into()),
                ("file", file.as_str().into()),
                ("line", Json::Int((*line).into())),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// FILE-78: what the wall clock was told holds as long as somebody tells it on, or once a line has set it.
    #[test]
    fn a_clock_that_nobody_tells_on_does_not_hold() {
        let mut clock = WallClock::default();
        let performs = |clock: &mut WallClock, text: &str| {
            clock.is_for(text);
            clock.is_decided(true);
            clock.holds()
        };
        for (text, holds) in [("1", false), ("wall-clock", true), ("1", false)] {
            assert_eq!(performs(&mut clock, text), holds, "{text}");
        }
        clock.goes = Goes::Alone;
        assert!(performs(&mut clock, "1"));
    }

    /// DEVICE-63: a picture stays until the same output gets another one, and only a new version may turn to
    /// another output.
    #[test]
    fn a_screen_stays_with_its_output() {
        let given = |target: &str, grey, is_shown| Effect {
            target: target.to_string(),
            value: Value::Raster {
                size: vec![1, 1],
                texels: crate::Texels::Float(vec![grey]),
            },
            is_shown,
            fit: crate::medium::Fit::default(),
            is_sent_out: false,
        };
        let mut screen = Screen::default();
        let mut then = |effects: Vec<Effect>| {
            screen.is_given(effects, &mut None, &mut Vec::new());
            let light = |of: &Result<Picture, String>| of.as_ref().unwrap().light()[0][0];
            let shows = screen.shows.as_ref();
            shows.map(|(name, picture)| (name.clone(), light(picture)))
        };
        let shows = |name: &str, grey| Some((name.to_string(), grey));
        assert_eq!(then(vec![given("a", 0.1, false)]), None);
        let both = vec![given("a", 0.2, true), given("b", 0.3, true)];
        assert_eq!(then(both), shows("a", 0.2));
        assert_eq!(then(vec![given("b", 0.4, true)]), shows("a", 0.2));
        assert_eq!(then(vec![given("a", 0.5, true)]), shows("a", 0.5));

        let outputs = |of: &[&str]| of.iter().map(ToString::to_string).collect::<Vec<_>>();
        screen.goes_on(&outputs(&["a", "b"]));
        let mut then = |effects: Vec<Effect>| {
            screen.is_given(effects, &mut None, &mut Vec::new());
            screen.shows.as_ref().unwrap().0.clone()
        };
        assert_eq!(then(Vec::new()), "a");
        assert_eq!(then(vec![given("b", 0.6, true)]), "b");
        assert_eq!(then(vec![given("a", 0.7, true)]), "b");

        // An output keeps its picture whatever the value is, until a version has no such output.
        let grey = |grey| Some(given("", grey, true).value);
        assert!(screen.is_worth(grey(0.8)).is_none());
        screen.goes_on(&outputs(&["b"]));
        assert!(screen.is_worth(grey(0.8)).is_none());
        screen.goes_on(&outputs(&["main"]));
        assert!(screen.is_worth(Some(Value::Int(1))).is_none());
        assert!(screen.is_worth(None).is_none() && screen.shows.is_some());
        assert!(screen.is_worth(grey(0.8)).unwrap().is_ok());
        assert!(screen.is_worth(grey(0.9)).unwrap().is_ok());
    }

    /// Of a message that is told, a short one is whole, and of a long one stands the begin, up to a whole sign.
    #[test]
    fn a_message_is_told_as_far_as_it_is_short() {
        for sign in ["x", "ü", "€", "🎛"] {
            for length in [
                0,
                1,
                MESSAGE / 4,
                MESSAGE - 1,
                MESSAGE,
                MESSAGE + 1,
                5 * MESSAGE,
            ] {
                let message = sign.repeat(length);
                let told = in_part(message.clone());
                if message.len() <= MESSAGE {
                    assert_eq!(told, message);
                    continue;
                }
                let begin = told.strip_suffix('…').expect("it says that there is more");
                assert!(message.starts_with(begin) && begin.len() <= MESSAGE);
                assert!(begin.len() + sign.len() > MESSAGE, "more of it fits");
            }
        }
    }

    /// NDI-09: a picture that goes to other programs is to be seen only as long as nothing else is.
    #[test]
    fn an_outlet_hides_nothing() {
        let grey = |grey| Value::Raster {
            size: vec![1, 1],
            texels: crate::Texels::Float(vec![grey]),
        };
        let given = |target: &str, is_sent_out| Effect {
            target: target.to_string(),
            value: grey(0.5),
            is_shown: true,
            fit: crate::medium::Fit::default(),
            is_sent_out,
        };
        let outputs = ["main", "ndi", "other"].map(ToString::to_string);
        let mut screen = Screen::default();
        let mut sent = Vec::new();
        let mut then = |screen: &mut Screen, effects| {
            screen.is_given(effects, &mut None, &mut sent);
            screen.shows.as_ref().map(|(name, _)| name.clone())
        };
        let shows = |name: &str| Some(name.to_string());
        // The value comes before it, in each tick, and else it is seen itself.
        for _ in 0..2 {
            assert_eq!(then(&mut screen, vec![given("ndi", true)]), shows("ndi"));
            assert!(screen.is_worth(Some(Value::Int(1))).is_none());
            assert!(screen.is_worth(Some(grey(1.0))).unwrap().is_ok());
        }
        // One of a version before gives way to another one, and to each screen.
        then(&mut screen, vec![given("ndi", true)]);
        screen.goes_on(&outputs);
        assert_eq!(
            then(&mut screen, vec![given("other", true)]),
            shows("other")
        );
        assert_eq!(then(&mut screen, vec![given("main", false)]), shows("main"));
        // What stands on a screen stays there, as long as the program has that.
        for _ in 0..2 {
            assert_eq!(then(&mut screen, vec![given("ndi", true)]), shows("main"));
            screen.goes_on(&outputs);
        }
        screen.goes_on(&outputs[1..]);
        assert_eq!(then(&mut screen, vec![given("ndi", true)]), shows("ndi"));
        assert_eq!(sent.len(), 7);
    }
}
