//! A program that plays: it runs on in time, and what happens outside comes in while it runs.
//!
//! What comes in is what a line of a script says after its tick (ADR-0091), such as `speed 1.5` for a
//! Control and `flash` for a trigger, and takes effect in the tick of the island `show` that the host
//! names. A message for a device becomes the lines that say what the device delivers of it. The lines that
//! the run took, each with its tick, are a script: a rehearsal of the program with them computes the same
//! run again, to the bit (ZS-10, ADR-0053 sentence 5). That is what [`recorded`] and [`script_line`] write.
//!
//! The devices themselves are with the host: it opens those that [`Host::opens`] names, says when one goes and
//! comes back, and lets shine what [`Host::shines`] gives it.
//!
//! While it plays, another version of the program can take its place, as a swap (`69-swap`): what the new
//! one has a place for goes on. It does so before a tick of `main`, whole or not at all (SWAP-01). Where it
//! has an error, where the engine cannot compute it, or where something would be lost and no one has
//! confirmed that (SWAP-14), the old one plays on. A block with the versions, a line `;; === swap k` before
//! each that came later, is the rehearsal of the same run; [`swap_line`] writes that line.
//!
//! No tick is left out, however late it is: what a program gives never depends on how long the engine
//! takes. What `:on-overrun` and `:max-catchup` do instead (`68-lag`), this does not do yet (#1094), and neither does it take
//! a line that says something of the computer.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::Duration;

use crate::behind::Behind;
use crate::bytes::ENGINE;
use crate::civil::{Setting, WallClock};
use crate::content::reading::{Fails, value_in_file};
use crate::cost::Gathered;
use crate::desk;
use crate::device::{PEN, PICTURE};
use crate::dmx::Levels;
use crate::finite;
use crate::glance::Looked;
use crate::island::{Clock, SECOND};
use crate::kept;
use crate::kernel::{Blocks, By, Device};
pub use crate::light::Falls;
use crate::media::{Played, Samples, Stretch};
use crate::medium::{Medium, Placed};
use crate::message::Heard;
use crate::mode::Mode;
use crate::module::{Called, Readers};
use crate::osc::Message;
use crate::pen::Piece;
use crate::port::Load;
use crate::read::apart;
use crate::scope::{Declared, OfAValue};
use crate::session::{After, Judged, Loaded, Version};
use crate::shelf::Shelf;
use crate::source::{self, Happens, NO_LINE, Script, Show, Written};
use crate::typeface::{Face, Faces};
use crate::zone::{UTC, Zone};
use crate::{
    Finding, Given, Input, Outcome, Place, Program, Recording, Size, Tick, Value, block, carried,
    content, message, module, read, session,
};

/// The reason to stop at a program with lines `;; ===`: when it changes to the next version, a
/// rehearsal says by its ticks. It is no reason of the list of the comparison, which only rehearses.
pub const VERSIONS: &str = "a program of several versions is only rehearsed";

/// The reason not to perform a program, or not to go over to a version: something that it gives to the outside hangs on
/// a hole, or on a form that lacks a case, and only in `develop` that may be (MATCH-08). It is no reason of that list
/// either: a rehearsal of a script has no mode.
pub const UNFINISHED: &str = "what goes out hangs on something unfinished";

/// Why a file cannot be read in which a field is missing: no record holds what stands for that.
const NO_ELSE: &str = "what stands behind the :else of a field is no value of its type that a line of a script can hold";

/// Another version of the program that plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct New {
    pub text: String,
    /// Whether every loss is confirmed (SWAP-12), as by `confirm` in a line `;; === swap k confirm`.
    pub confirm: bool,
}

/// What a host still does with another version of the program once that is read and checked.
pub type Looks = Box<dyn FnOnce(&Comes<'_>) + Send>;

/// What became of another version. Its findings stand beside each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change<'c> {
    /// It plays, from the tick of `main` on that comes after so many.
    Swapped { after: u64 },
    /// Something would be lost, and that is not confirmed (SWAP-14): the old one plays on.
    Loses,
    /// It has an error: the old one plays on.
    Wrong,
    /// The engine cannot go over to it, for this reason: the old one plays on.
    Kept {
        reason: &'c str,
        /// Where the new version gives it, if that is one place that the engine knows.
        at: Option<&'c Place>,
    },
}

/// Something that has come in.
#[derive(Clone, Debug, PartialEq)]
pub enum Incoming {
    /// A line as in a script behind its tick.
    Line(String),
    /// This message for the device of this name.
    Message(String, Message),
    /// This line of words for the `Serial` of this name (DEVICE-06).
    Words(String, String),
    /// What the device of this name says, as a line of a script has it behind the name.
    Says(String, String),
    /// The control of this number stands at this place between 0 and 1, for the `Bindings` of this name (CUE-39).
    Turns(String, u8, f32),
    /// This is held at the device of this name (DEVICE-28, DEVICE-32).
    Held(String, Holds),
    /// The mouse has drawn this for the `Pen` of this name (SRC-30).
    Draws(String, Piece),
    /// The device of this name has gone (DEVICE-52).
    Gone(String),
    /// It has come back.
    Back(String),
    /// A line that sets the wall clock as the computer has it.
    Clock(String),
    /// The camera of this name has delivered this picture, which is as large as the program says (DEVICE-35).
    Picture(String, Arc<Placed>),
    /// Something new stands in the file of the `File` of this name.
    File(String, Contents),
    /// This stands from now on in the picture, the film, the sound or the folder of this name; none where no one can
    /// read what stands there now.
    Medium(String, Option<Medium>),
}

/// What is held at a device.
#[derive(Clone, Debug, PartialEq)]
pub enum Holds {
    /// The names of the keys, at a `Keyboard`.
    Keys(Vec<String>),
    /// The fingers on the picture, at a `Touch`: each with its `id`, and where it is.
    Fingers(Vec<(i64, [f32; 2])>),
}

/// What stands in the file of a source, as the host has read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contents {
    /// What is in the file, or why the host cannot read it.
    pub bytes: Result<Vec<u8>, String>,
    /// What stood there when it could be read last, where the program begins with the file: it holds where that
    /// what stands there now cannot be read (FILE-47).
    pub before: Option<Vec<u8>>,
    /// Whether the file has rested, so that it counts that it cannot be read. If not, someone is still writing
    /// it, and then only what can be read counts (FILE-64).
    pub is_whole: bool,
}

/// Why no value comes of a file (FILE-45).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// The line of the file in which it begins what cannot be read, counted from 1; none where that is the file
    /// itself.
    pub line: Option<u32>,
    pub reason: String,
}

/// What a program has sent to a device that takes messages (PORT-48), such as a `CsvLog`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sent {
    /// The name of the device.
    pub device: String,
    /// The name of the island that sends it.
    pub island: String,
    /// How long after the begin of the run the tick begins that sends it.
    pub begins: Duration,
    /// And how long after it the message leaves: once that tick has ended (ISLAND-07).
    pub at: Duration,
    /// What the wall clock shows in that tick (TIME-22); none where nobody has told the program one.
    pub wall_clock: Option<WallClock>,
    pub message: Value,
}

/// A tick of an island in a program with a `MidiOut`: where one that sends to it computes no more, or lacks a value for
/// it, the notes there are to end (FALLBACK-13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computed {
    pub island: String,
    /// The names of the devices to which it has a `send` without a value in this tick.
    pub lacks: Vec<String>,
}

/// What there is to see of a program while it runs, for a host that looks into it ([`Host::looks`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub states: Vec<Held>,
    pub heads: Vec<Head>,
    /// How each list of cues stands, in the order of the text.
    pub cues: Vec<OnCue>,
    /// What the expressions of the program give, in the order of the text: one before those that stand in it. It is taken
    /// some ten times a second, and is empty where nobody wants to see it ([`Host::watches`]).
    pub values: Arc<[Looked]>,
    /// What they cost, as it was gathered last; none where nobody asks ([`Host::measures`]), and before something is known.
    pub costs: Option<Arc<Gathered>>,
}

/// How a list of cues stands (`99-cues`).
#[derive(Clone, Debug, PartialEq)]
pub struct OnCue {
    /// The name of the list.
    pub list: String,
    /// The active cue, as it is called; none before the first `Go` (CUE-14). The program need not have it any more
    /// (CUE-54).
    pub cue: Option<String>,
    /// The one that the next `Go` makes active; none where it does nothing (CUE-15, CUE-17, CUE-55).
    pub next: Option<String>,
    /// How many seconds of the time behind `:fade` are over since the last `Go`, and how long that is, until it is over
    /// (CUE-24) or `Panic` lets everything stand (CUE-46).
    pub on_its_way: Option<[f32; 2]>,
}

/// Where a `playhead` stands in one of the contexts in which it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    /// Where its `Timeline` begins in the text of the program.
    pub at: usize,
    /// In seconds from the beginning of that one (LINE-21). It may stand before it (LINE-22).
    pub time: f64,
}

/// What a `states` holds in one of the contexts in which it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    /// Where the form begins in the text of the program.
    pub at: usize,
    /// The state: the cases, and the single values in them. Anything else that lies in it is `…`.
    pub state: Value,
    /// For how long it holds, as `state-time` says it (STATES-20).
    pub time: Duration,
    /// Where the line begins in the text that it took last, and how long ago that was; none where it has taken none yet,
    /// or none since another version of the program took it over.
    pub taken: Option<(usize, Duration)>,
}

/// A device that the program declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peripheral {
    pub name: String,
    /// Such as `OscIn`, and `Bindings` where a declaration for the desk names a control of MIDI (CUE-39).
    pub kind: &'static str,
    /// The options by which the host opens it, as they are written: a version that says the same of the device
    /// takes it over as it is, open or not (DEVICE-54).
    pub options: BTreeMap<String, String>,
    /// Whether the options say how to open it (DEVICE-58).
    pub is_set_up: bool,
    /// The names of the fields of the record that a `CsvLog` takes, in their order (FILE-81).
    pub fields: Vec<String>,
    /// Whether one of them is a `WallTime`: then the file has no column `time` (FILE-78).
    pub has_a_wall_time: bool,
    /// Whether the program reads the film without a time, so that it shows the picture of the time of the show (FILE-02).
    pub goes_by_the_clock: bool,
}

/// What the islands of a program that go on over a restart (STORE-22, STORE-24) leave to its next start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// The version of the program that has computed them.
    pub text: Arc<str>,
    /// How they stand. Only the engine that has written it can read it.
    pub state: Vec<u8>,
    /// What each tick of the island `show` since then has said of theirs, in its order ([`Host::notes`]).
    pub journal: Vec<Vec<u8>>,
}

impl Snapshot {
    /// What tells the engine that has written one from every other.
    pub const ENGINE: &str = ENGINE;
}

/// What stands around a program that plays: it has the clock, and it knows what happens outside.
pub trait Host {
    /// The mode in which the program performs.
    fn mode(&self) -> Mode {
        Mode::Develop
    }

    /// The font that a text is set in which names none (LETTER-02); without one that is the test font of the model.
    fn font(&self) -> Option<Face> {
        None
    }

    /// The program has no error, only these hints, and begins now. Where it goes on from the one that stopped, what is found
    /// between the two stands among them (STORE-29): which hint for a swap has no effect or can go, and which `Stored` may
    /// have another name now.
    fn begins(&mut self, findings: &[Finding]);

    /// What lies in the data folder of the project: what the `Stored` held after the runs before (STORE-20). This is asked
    /// once, before the first tick.
    fn kept(&mut self) -> Vec<kept::File> {
        Vec::new()
    }

    /// This `Stored` of the program that begins, or of the version that has taken the place of another one, holds what lay in
    /// this file. For a program that begins a line of a script says so, so that a rehearsal begins with the same (STORE-34):
    /// it belongs into the text of the module with this number. There is none for what no line can say.
    fn finds(&mut self, _stored: &str, _file: &str, _line: Option<(usize, &str)>) {}

    /// In this file lies something for a `Stored` of this name, and none of the program that begins reads it: perhaps it has
    /// another name now, and `:was` is missing (STORE-17).
    fn leaves(&mut self, _stored: &str, _file: &str) {}

    /// What lies in this file, or in this folder, cannot be read or taken for this reason. Where a `Stored` of the program
    /// looks there, the program does not play, and a version to come does not take the place of the one that does.
    fn cannot_take(&mut self, _file: &str, _why: &str) {}

    /// What the program left when it stopped, if there is something, or why that is of no use. This is asked before the first
    /// tick, and once more whenever what came is of no use: for what was left before that.
    fn snapshot(&mut self) -> Option<Result<Snapshot, String>> {
        None
    }

    /// Whether what its islands left may get lost where the program that begins has no place for it (STORE-30).
    fn confirms(&self) -> bool {
        false
    }

    /// These islands go on where they were when the program stopped (STORE-23), and with them the show time: it begins
    /// with this one. Every other time that the host is told is counted from the begin of the run.
    fn goes_on(&mut self, _islands: &[String], _at: Duration) {}

    /// The program with these findings does not begin, as this became of it: the version performs that has computed what is
    /// left (STORE-30).
    fn stays_with(&mut self, _text: &str, _change: Change<'_>, _findings: &[Finding]) {}

    /// The state of the island of this name is to be there again when the program begins the next time (STORE-22,
    /// STORE-24), and for this reason it is not, or will not be.
    fn forgets(&mut self, _island: &str, _why: &str) {}

    /// Whether someone keeps what the program leaves to its next start. If not, nobody gathers it.
    fn keeps_snapshots(&self) -> bool {
        false
    }

    /// The next start is to find this; none where nothing goes on over a restart any more. It is said behind the ticks that
    /// change it, for a large one only now and then, and at the end of the run.
    fn snaps(&mut self, _snapshot: Option<Snapshot>) {}

    /// With this the next start computes once more what the islands have computed in this tick of `show`. It goes behind all
    /// that was said so since the last snapshot, which is too large to be written down behind each tick.
    fn notes(&mut self, _tick: Vec<u8>) {}

    /// Now messages go out that no start is to send once more: a host that keeps what the program leaves waits, for as long
    /// as a tick has time for it, until what it was told last stands where the next start finds it. Where nothing of this run
    /// does yet, before the first messages, it waits for longer, and the show begins that much later.
    fn stands(&mut self, _is_the_first_time: bool) {}

    /// These files are to stand in the data folder from now on, so that the program finds there what was saved last. It is
    /// said behind the ticks that save something.
    fn keeps(&mut self, _files: Vec<kept::File>) {}

    /// The devices of the program that begins, or of the version that has taken the place of another one; of
    /// two with one name the first. The program takes each that is set up for open until the host says that it
    /// is gone, but for those that the version before had the same: they are as they were.
    fn opens(&mut self, _devices: &[Peripheral]) {}

    /// The names of the outputs for a picture that the program has which begins, or the version that has taken the place of
    /// another one (DEVICE-72, DEVICE-73).
    fn shows_at(&mut self, _outputs: &[String]) {}

    /// The version that is to come reads the files of these sources or, in the beginning, the program. A source that
    /// goes on from the version before is none of them. In the beginning that can be said for the version that has broken
    /// off and then for the program: a source that is there only the first time goes on as it was read for that one.
    fn loads(&mut self, _sources: &[Peripheral]) {}

    /// What stands in these files: it comes in with the first tick. None while that is still being read, unless the
    /// program waits for it, as in the beginning; until then the version before plays on (FILE-40).
    fn loaded(&mut self, _waits: bool) -> Option<Vec<Incoming>> {
        Some(Vec::new())
    }

    /// The program has read these sources, in which nothing stands yet: now is the time to load one of which it says so
    /// (FILE-40).
    fn uses(&mut self, _sources: Vec<&str>) {}

    /// A picture was not there yet when a tick read it that begins with tick `k` of `show`, or between that and the next:
    /// this line says so (MEDIA-05), and which one stood in its place. It is said once for each picture and each such
    /// `k`, behind those ticks.
    fn lacks(&mut self, _k: u64, _line: &str) {}

    /// How much later than it is to begin (see [`begins_at`]) tick `k` of `show` can begin now, before it is asked for with
    /// [`Host::comes_in`]. Where that is so late that an island leaves out ticks (LAG-02, LAG-08), none of them computes
    /// what is too old, and the run goes on with the tick of `show` that is to begin now. A host that does not say it has a
    /// computer that always keeps up, as in a rehearsal (LAG-30).
    fn is_late(&mut self, _k: u64) -> Duration {
        Duration::ZERO
    }

    /// How many pictures a second the screen shows on which this output is seen, as a line of a script says it (LAG-28);
    /// none without a screen. That can change.
    fn shows(&mut self, _output: &str) -> Option<String> {
        None
    }

    /// The time of the run at which the tick of `main` begins that is given next, where that is later than the tick of
    /// `show` with which it was computed: who shows it waits until then.
    fn waits(&mut self, _until: Duration) {}

    /// This line of a script says how the computer runs from tick `k` of `show` on, so that a rehearsal computes the same
    /// ticks: for how long it has stood still (LAG-27), or how many pictures a second a screen shows (LAG-28).
    fn runs_like(&mut self, _k: u64, _line: &str) {}

    /// This line of a script says for how long a tick of an island has computed that has begun with tick `k` of `show` or
    /// after it, before the next one: others have gone on beside it, and with the line a rehearsal does the same (LAG-34).
    /// It is known only once the tick has ended, so it comes behind lines that belong to later ticks of `show`, but each
    /// before what comes with another version.
    fn took(&mut self, _k: u64, _line: &str) {}

    /// In each of the last seconds this island has left out ticks (LAG-32).
    fn is_behind(&mut self, _of: Behind) {}

    /// For a minute the island of this name, which was behind, has left out none.
    fn is_behind_no_more(&mut self, _island: &str) {}

    /// Panic is on from the last tick of `show` on, or is off again: as long as it is on, each output for a picture shows
    /// black (CUE-49). It is said before the next tick of `main` is given, which can still compute for long, and what is said
    /// last holds for what that gives, too. In the beginning it is off.
    fn puts_out(&mut self, _is_dark: bool) {}

    /// How long it still is until tick `k` of `show` is to begin, before it is asked for with [`Host::is_late`]: for so long
    /// the run waits for a tick of `main` that goes on beside the others, and what that gives is given at once. None where it
    /// is not to wait, as in a rehearsal.
    fn has_time(&mut self, _k: u64) -> Option<Duration> {
        None
    }

    /// What has come in for tick `k` of `show`, in its order, once that tick is to begin (see
    /// [`begins_at`]); none ends the run before that tick.
    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>>;

    /// What the microphone of this name has heard for these ticks of an island in the clock of samples, a sample for each
    /// of them (DEVICE-20); none where it is not open. The island computes them next.
    fn hears(&mut self, _microphone: &str, _ticks: Stretch) -> Option<Vec<[f32; 2]>> {
        None
    }

    /// The run has taken a line in tick `k` of `show`, or it says why it goes on without it: what has come in, or
    /// what a device delivers of it.
    fn judged(&mut self, k: u64, of: &Incoming, line: &str, judged: Result<(), &'static str>);

    /// No entry of the device of this name takes a message: none has its address, or its arguments do not fit
    /// (DEVICE-12).
    fn passes_by(&mut self, _device: &str, _message: &Message) {}

    /// Cues or controls of the desk that turn, and no line of their own since, have moved the faders of these Controls to
    /// these values since the last tick of `main` (CUE-23, CUE-24, CUE-40): a desk that shows where its faders stand
    /// shows them there. Each comes with its name, before the next such tick is given.
    fn moves(&mut self, _faders: Vec<(&str, Value)>) {}

    /// These expressions have no value that a cue, a control of the desk or a `Send` could use, or one that is not finite,
    /// so what they were for did not happen since the last tick of `main` (CUE-65): each as it is written, with its line.
    fn drops(&mut self, _expressions: Vec<Place>) {}

    /// The entries of the `Serial` of this name do not take a line: it has more words than there are entries, or
    /// fewer, or one does not fit (DEVICE-07).
    fn leaves_out(&mut self, _device: &str, _line: &str) {}

    /// The program has taken what stands in the file of a source, or no one can read it, and what the program had of
    /// it still holds. The lines that say so were judged before.
    fn reads(&mut self, _source: &str, _contents: &Contents, _read: Result<(), Unreadable>) {}

    /// Whether someone looks into the program while it runs. If not, nobody gathers for [`Host::sees`] what there is to
    /// see; what the program gives is the same.
    fn looks(&self) -> bool {
        false
    }

    /// Whether someone who looks wants to see what the expressions give, too. In a show and in an installation
    /// ([`Host::mode`]) that is only what a tick computes anyway: nothing is computed or kept for a look.
    fn watches(&self) -> bool {
        false
    }

    /// Whether someone who looks wants to see what the expressions cost. Only then the run measures it, in some of its ticks.
    fn measures(&self) -> bool {
        false
    }

    /// What there is to see behind the ticks that are given next, of what runs in several contexts once for each, in an
    /// order that stays.
    fn sees(&mut self, _seen: Seen) {}

    /// When the tick begins that is given next, counted from the begin of the run, and when the one behind it does.
    fn lies(&mut self, _at: Duration, _next: Duration) {}

    /// How many ticks of `main` the run that begins now is to have, where that is known. It ends when the one behind them would
    /// begin, as in a rehearsal, and no such tick is computed: what it saves and sends nobody is to get.
    fn wants(&self) -> Option<usize> {
        None
    }

    /// What `main` gives in a tick, as soon as it is computed. The run ends where the host breaks
    /// off.
    fn gives(&mut self, tick: Tick) -> ControlFlow<()>;

    /// The lamps that show something else once nothing new comes for them (FALLBACK-01), as they are when the program
    /// begins to perform.
    fn falls_back(&mut self, _lamps: Vec<Falls>) {}

    /// Where the 512 channels of each device with lamps stand from now on, by its name (DEVICE-88), after each
    /// tick of `show`; of two with one name the first. What a lamp falls back to is not in it, and the lamps that do so
    /// stand beside it as they are now.
    fn shines(&mut self, _lamps: Vec<Falls>, _lights: &[(&str, Levels)]) {}

    /// What the output for sound of this name plays in a tick that can give something there (FILE-12): it is said after
    /// the tick of `show`, in the order of the ticks. What was heard there before goes on until then (FILE-11).
    fn sounds(&mut self, _output: &str, _tick: Played) {}

    /// The samples that an island has computed for the output of this name in a tick of `show`, in their order
    /// (DEVICE-76).
    fn samples(&mut self, _output: &str, _samples: Samples) {}

    /// What the program has sent to devices that take messages, in its order, after each tick of `show`.
    fn sends(&mut self, _sent: Vec<Sent>) {}

    /// The ticks that the islands of a program with a `MidiOut` have computed, after each tick of `show`.
    fn computes(&mut self, _ticks: Vec<Computed>) {}

    /// Another version of the program, if there is one. It is asked for behind the ticks that begin with
    /// one of `show`, and not while one is read and checked or waits for its tick.
    fn changes(&mut self) -> Option<New> {
        None
    }

    /// What is still to be done with that version once it is read and checked, beside the ticks where they go on: before
    /// [`Host::loads`] or [`Host::changed`] says more of it.
    fn looks_at_it(&mut self) -> Option<Looks> {
        None
    }

    /// Whether the ticks go on while another version is read and checked, so that it takes the place of the one that plays a
    /// little later and none of them is late for that. If not, they wait for it, and the tick from which on it plays depends
    /// on no computer.
    fn goes_on_beside(&self) -> bool {
        false
    }

    /// Whether the others go on, too, while an island computes a tick that takes long, or `main` a picture, so that they see
    /// later what that sends ([`Host::took`]). Of a show on several computers each would see it at another time, so there they
    /// wait.
    fn waits_for_no_tick(&self) -> bool {
        self.goes_on_beside()
    }

    /// For how long at most the run goes on at its end with ticks of islands that were busy until then, though they are due
    /// before that. What is left then is not computed, and only a rehearsal has it: who ends a show does not wait for an
    /// island that has much to catch up with.
    fn waits_at_the_end(&self) -> Duration {
        Duration::from_millis(100)
    }

    /// Whether that version, of which everything is read, takes its place before tick `k` of `show`, which begins with one
    /// of `main`. If not, this is asked again with the next such tick. A show on several computers waits here until all
    /// of them have it.
    fn takes_its_place(&mut self, _k: u64) -> bool {
        true
    }

    /// What became of the version it gave last. This is said before the lines of its tick are judged.
    fn changed(&mut self, _change: Change<'_>, _findings: &[Finding]) {}
}

/// How long after the begin of the run tick `k` of the island `show` begins (PORT-27).
pub fn begins_at(k: u64) -> Duration {
    lasts(Clock::SHOW.due(k))
}

/// So many units of show time from the begin of the run on.
pub(crate) fn lasts(units: i128) -> Duration {
    let nanoseconds = units * 1_000_000_000 / SECOND;
    Duration::from_nanos(nanoseconds.try_into().unwrap_or(u64::MAX))
}

/// Plays a program until the host ends the run. A line `;; @` in its text is the comment that it is
/// for Fuga: it belongs to a rehearsal. The ticks in the outcome stay empty, as the host has them.
pub fn play(
    program: &Program<'_>,
    device: Option<&mut (dyn Device + 'static)>,
    host: &mut dyn Host,
) -> Outcome {
    plays(program, By::of(device), host)
}

/// The same without a device, with blocks as they are set: they change nothing in what the run gives.
pub fn play_in_blocks(program: &Program<'_>, blocks: Blocks, host: &mut dyn Host) -> Outcome {
    plays(program, By::Cpu(blocks), host)
}

fn plays(program: &Program<'_>, by: By<'_>, host: &mut dyn Host) -> Outcome {
    let (size, mode, faces) = (program.size, host.mode(), Faces::from(host.font()));
    let (texts, pairs, modules) = (Shelf::new(), Shelf::new(), Shelf::new());
    // The program, or the version that comes after another one, with its findings.
    let mut load = |text: String, after: After<'_, '_>| -> Loaded<'_> {
        let nothing = |reason: &'static str| crate::stop(reason, Vec::new());
        let text: &str = texts.keep(text);
        if !matches!(block::versions(text), Ok(None)) {
            return Err(nothing(VERSIONS).into());
        }
        let read = match crate::read_as_far(text).map_err(nothing)? {
            Ok(read) => read,
            Err(finding) => {
                let findings = vec![finding];
                return Err(Outcome::Error { findings }.into());
            }
        };
        let pairs = pairs.keep(apart::Names::of(&read));
        let read = read.with_pairs_apart(pairs);
        let mut program = module::read(text, &read, None).map_err(nothing)?;
        let before = match after {
            After::Run(called) => {
                program.call(&read, called);
                None
            }
            After::Version(before) => {
                before.calls(&read, &mut program);
                Some(before)
            }
        };
        let program = modules.keep(program);
        let given = Given {
            program: Program { text, size },
            faces: Some(&faces),
        };
        let version = crate::version(given, &read, program, true);
        let mut version = version.map_err(|of| crate::stop(of, Vec::new()))?;
        let mut findings = version.checked.findings.clone();
        if let Some(before) = before {
            findings.extend(crate::renamed([before, &version]));
        }
        let mut findings = crate::passed(std::slice::from_ref(&version), findings)?;
        if let Some(before) = before {
            // Where it is not known what a hint names, the swap says so itself.
            findings.extend(crate::hinted_between([before, &version]).unwrap_or_default());
            crate::in_order(&mut findings);
        }
        if let Some(node) = version.checked.hanging.filter(|_| mode != Mode::Develop) {
            version.scoped.stops_at(node, UNFINISHED);
            return Err(crate::stop(version.stopped(UNFINISHED), findings).into());
        }
        Ok((version, findings))
    };
    let (version, mut findings) =
        match load(program.text.to_string(), After::Run(Called::default())) {
            Ok(loaded) => loaded,
            Err(of) => return of.into(),
        };
    let judged = |version: &Version<'_>, show: &mut Show, k: u64, line: &str| {
        let line = Input::Script {
            line: script_line(k, line).ok_or(NO_LINE)?,
            module: block::last_module(version.text),
        };
        let line = Recording { inputs: vec![line] };
        let script = Script::of((&version.tree, version.modules), &version.scoped, &line)
            .map_err(|halt| halt.reason)?;
        if !script.computer.is_empty() {
            // How the computer keeps up nobody types (LAG-27).
            return Err(NO_LINE);
        }
        let happens = script.happens(version, show.clock(), |value, of, clock| {
            crate::value_beside(version, size, value, of, clock)
        });
        let happens = happens.map_err(|halt| halt.reason)?;
        let mut happens = happens.into_iter();
        happens.try_for_each(|of| show.take(of, version))
    };
    let takes = |version: &Version<'_>, show: &mut Show, k: u64, incoming: &Incoming| {
        let mut one = |line: String| {
            let judged = judged(version, show, k, &line);
            Judged::Lines(vec![(line, judged)])
        };
        let (name, says) = match incoming {
            Incoming::Line(line) | Incoming::Clock(line) => return one(line.clone()),
            Incoming::Says(name, says) => return one(format!("{name} {says}")),
            Incoming::Turns(name, control, at) => {
                if !version
                    .binds(name)
                    .any(|of| *of == desk::Source::Turns(*control))
                {
                    return Judged::PassesBy;
                }
                let at = message::written(&Value::Float(*at));
                return one(format!("{name} (midi-cc {control}) {at}"));
            }
            Incoming::Held(name, holds) => return one(message::held(version, name, holds)),
            Incoming::Draws(name, piece) => {
                let judged = draws(version, show, k, (name, piece));
                return judged.unwrap_or(Judged::PassesBy);
            }
            Incoming::Gone(name) => return one(format!("{name} :gone")),
            Incoming::Back(name) => return one(format!("{name} :back")),
            Incoming::Message(name, message) => (name, Ok(message)),
            Incoming::Words(name, line) => (name, Err(line)),
            Incoming::File(name, contents) => {
                let judged = stands(version, size, show, k, (name, contents));
                return judged.unwrap_or(Judged::PassesBy);
            }
            Incoming::Picture(name, picture) => {
                let judged = sees(version, show, k, (name, picture));
                return judged.unwrap_or(Judged::PassesBy);
            }
            Incoming::Medium(name, medium) => {
                let judged = shows(version, show, k, (name, medium.as_ref()));
                return judged.unwrap_or(Judged::PassesBy);
            }
        };
        let scoped = &version.scoped;
        let mut devices = scoped.outside.sources.devices.iter();
        let Some(number) = devices.position(|of| of.name == *name) else {
            return Judged::PassesBy;
        };
        let device = &scoped.outside.sources.devices[number];
        let zone = show.clock().map(|clock| &*clock.zone);
        let heard = match says {
            Ok(message) => message::heard(version, device, message, zone),
            Err(line) => message::read(version, device, line, zone),
        };
        if heard.is_empty() {
            return Judged::PassesBy;
        }
        let lines = heard.into_iter().filter_map(|of| match of {
            Heard::Value { entry, value, line } => {
                let output = device.output(entry).ok_or(NO_LINE);
                let judged = output.and_then(|output| {
                    let happens = Happens::delivered(k, number, output, value);
                    show.take(happens, version)
                });
                Some((line, judged))
            }
            Heard::Refused(reason) => {
                let says = says.map_or_else(|line| line.clone(), |message| message.to_string());
                Some((format!("{name} {says}"), Err(reason)))
            }
            Heard::Nothing => None,
        });
        Judged::Lines(lines.collect())
    };
    let ended = session::play(version, &mut findings, by, host, &mut load, &takes);
    match ended {
        Ok(()) => Outcome::Values {
            findings,
            ticks: Vec::new(),
        },
        Err(of) => crate::stop(of, findings),
    }
}

/// A source of a program that reads from a file.
pub(crate) struct Source<'v> {
    /// The line of its declaration.
    pub(crate) line: u32,
    pub(crate) of: Peripheral,
    version: &'v Version<'v>,
    size: Size,
}

impl Source<'_> {
    /// Whether this can be read as what it is for the program (FILE-72), as [`stands`] judges it; none where the
    /// program does not play at all.
    pub(crate) fn takes(&self, bytes: &[u8]) -> Option<bool> {
        let (tree, scoped) = (&self.version.tree, &self.version.scoped);
        let checked = &self.version.checked;
        if checked.open.is_some() || checked.findings.iter().any(Finding::is_error) {
            return None;
        }
        let device = scoped.outside.sources.device(&self.of.name)?;
        let (path, of) = device.path(tree).zip(device.file.as_ref())?;
        // How the wall clock stands, and in which zone, makes no difference here.
        let clock = Setting {
            from: 0,
            micros: 0,
            zone: Arc::new(Zone::fixed(0)),
        };
        let clock = (Some(&clock), Some(&*clock.zone));
        let value = value_of(self.version, self.size, (&path, &of.declared), clock, bytes);
        Some(value.is_ok_and(|value| {
            let can_come = Load::can_come(carried::load(&value), source::BESIDE_CONTENT);
            let line = message::written_as(
                &value,
                (device.node, &of.declared),
                self.version,
                Some(&UTC),
            );
            can_come && line.is_ok()
        }))
    }

    /// The types that say so: as long as they are the same, the answer is.
    pub(crate) fn types(&self) -> String {
        let (tree, scoped) = (&self.version.tree, &self.version.scoped);
        let device = scoped.outside.sources.device(&self.of.name);
        let of = device.map(|device| tree.text(device.node));
        let types = scoped.types.iter().filter_map(|of| of.node);
        let types = types.map(|of| tree.text(of));
        of.into_iter().chain(types).collect()
    }
}

/// A program that is to play, or another version of one.
pub struct Comes<'v> {
    pub(crate) text: &'v str,
    pub(crate) size: Size,
    /// The same where it is read and checked already and nothing stands against it.
    pub(crate) version: Option<&'v Version<'v>>,
}

impl Comes<'_> {
    /// Says each of its sources that reads from a file; none where it is no program.
    pub(crate) fn sources(&self, hears: &mut dyn FnMut(&Source<'_>)) {
        if let Some(version) = self.version {
            return self.sources_of(version, hears);
        }
        let Ok(Ok(read)) = crate::read_as_far(self.text) else {
            return;
        };
        let program = module::read(self.text, &read, None);
        let given = Given::new(Program {
            text: self.text,
            size: self.size,
        });
        let version = program
            .as_ref()
            .ok()
            .and_then(|program| crate::version(given, &read, program, false).ok());
        if let Some(version) = &version {
            self.sources_of(version, hears);
        }
    }

    fn sources_of(&self, version: &Version<'_>, hears: &mut dyn FnMut(&Source<'_>)) {
        for (line, of) in version.sources_and_lines() {
            hears(&Source {
                line,
                of,
                version,
                size: self.size,
            });
        }
    }
}

/// The value of this type that stands in the file at this path (FILE-49, FILE-50), beside a clock that is set so, or in
/// this time zone.
fn value_of(
    version: &Version<'_>,
    size: Size,
    (path, of): (&str, &Declared),
    (clock, zone): (Option<&Setting>, Option<&Zone>),
    bytes: &[u8],
) -> Result<Value, Fails> {
    let (tree, scoped) = (&version.tree, &version.scoped);
    let mut computes = |node: usize, of: &Declared| {
        let value = Written {
            // Its module reads the names once more.
            text: tree.nodes()[node].written().into(),
            by: Readers::alone(version.modules.in_the_block(tree, node)),
        };
        let of = OfAValue::Is(of.clone());
        match crate::value_beside(version, size, &value, Some(of), clock) {
            Ok(value) if !finite::is_finite(&value) => Err(NO_ELSE),
            Err(NO_LINE) => Err(NO_ELSE),
            of => of,
        }
    };
    let text = content::text_of(bytes);
    value_in_file((path, &text), of, (tree, scoped), zone, &mut computes)
}

/// What a source takes of what stands in its file, with the lines that say the same (FILE-43, FILE-44, FILE-47);
/// none where the program has no `File` of this name.
fn stands(
    version: &Version<'_>,
    size: Size,
    show: &mut Show,
    k: u64,
    (name, contents): (&str, &Contents),
) -> Option<Judged> {
    let (tree, scoped) = (&version.tree, &version.scoped);
    let mut devices = scoped.outside.sources.devices.iter();
    let number = devices.position(|of| of.name == name)?;
    let device = &scoped.outside.sources.devices[number];
    let (content, of) = device.content.zip(device.file.as_ref())?;
    let path = device.path(tree)?;
    let clock = show.clock().cloned();
    let zone = clock.as_ref().map(|clock| &*clock.zone);
    let clock = (clock.as_ref(), zone);
    let value = |bytes: &[u8]| value_of(version, size, (&path, &of.declared), clock, bytes);
    let mut lines = Vec::new();
    let mut take = |value: Result<Option<Value>, &'static str>| {
        let line = value.and_then(|value| {
            let says = match &value {
                Some(value) => {
                    message::written_as(value, (device.node, &of.declared), version, zone)?
                }
                None => ":unreadable".to_string(),
            };
            Ok((says, value))
        });
        let (says, judged) = match line {
            Ok((says, value)) => {
                let happens = Happens::stands(k, number, content, value);
                (says, show.take(happens, version))
            }
            Err(reason) => ("what stands in its file".to_string(), Err(reason)),
        };
        lines.push((format!("{name} {says}"), judged));
        judged
    };
    // What the engine does not take of a file, such as a table that is too long, it cannot read.
    let refused = |reason: &str| Unreadable {
        line: None,
        reason: reason.to_string(),
    };
    let fails = match contents.bytes.as_ref().map(|bytes| value(bytes)) {
        Ok(Ok(value)) => take(Ok(Some(value))).err().map(refused),
        Ok(Err(Fails::Refused(reason))) => take(Err(reason)).err().map(refused),
        Ok(Err(Fails::Wrong(wrong))) => Some(Unreadable {
            line: Some(wrong.line),
            reason: wrong.why,
        }),
        Err(reason) => Some(refused(reason)),
    };
    let Some(fails) = fails else {
        return Some(Judged::File(lines, Ok(())));
    };
    if !contents.is_whole {
        return Some(Judged::Lines(lines));
    }
    let before = contents.before.as_ref();
    if let Some(value) = before.and_then(|bytes| value(bytes).ok()) {
        let _ = take(Ok(Some(value)));
    }
    let _ = take(Ok(None));
    Some(Judged::File(lines, Err(fails)))
}

/// What comes of a piece of a stroke, with the line that says the same; none where the program has no `Pen` of this name.
fn draws(
    version: &Version<'_>,
    show: &mut Show,
    k: u64,
    (name, piece): (&str, &Piece),
) -> Option<Judged> {
    let devices = &version.scoped.outside.sources.devices;
    let number = devices.iter().position(|of| of.name == name)?;
    let output = devices[number].brings(PEN)?;
    let (line, judged) = match message::drawn(version, &devices[number], piece) {
        Ok((value, line)) => {
            let happens = Happens::delivered(k, number, output, value);
            (line, show.take(happens, version))
        }
        Err(reason) => (format!("{name} {PEN}"), Err(reason)),
    };
    Some(Judged::Lines(vec![(line, judged)]))
}

/// What comes of a picture, a film, a sound or a folder that has been read, or that no one can read, with the line that
/// says the same; none where the program has no such source of this name.
fn shows(
    version: &Version<'_>,
    show: &mut Show,
    k: u64,
    (name, medium): (&str, Option<&Medium>),
) -> Option<Judged> {
    let mut devices = version.scoped.outside.sources.devices.iter();
    let number = devices.position(|of| of.name == name)?;
    let device = &version.scoped.outside.sources.devices[number];
    let content = device.content?;
    if medium.is_some_and(|medium| medium.kind() != device.kind.name) {
        return None;
    }
    let says = medium.map_or_else(|| ":unreadable".to_string(), Medium::line);
    let value = medium.map(|medium| Value::Medium(Arc::new(medium.clone())));
    let happens = Happens::stands(k, number, content, value);
    let judged = show.take(happens, version);
    Some(Judged::Lines(vec![(format!("{name} {says}"), judged)]))
}

/// What comes of a picture that a camera has delivered, with a line that lets one come there; none where the program has
/// no camera of this name. No line says what stands in the picture, so that of the recording is transparent.
fn sees(
    version: &Version<'_>,
    show: &mut Show,
    k: u64,
    (name, picture): (&str, &Arc<Placed>),
) -> Option<Judged> {
    let mut devices = version.scoped.outside.sources.devices.iter();
    let number = devices.position(|of| of.name == name)?;
    let output = version.scoped.outside.sources.devices[number].brings(PICTURE)?;
    let line = message::seen(version, name, picture.size());
    let judged = line.and_then(|line| {
        let value = Value::Medium(Arc::new(Medium::seen(Arc::clone(picture))));
        let happens = Happens::delivered(k, number, output, value);
        show.take(happens, version)?;
        Ok(line)
    });
    Some(Judged::Lines(vec![match judged {
        Ok(line) => (line, Ok(())),
        Err(reason) => (format!("{name} {PICTURE}"), Err(reason)),
    }]))
}

/// What has come in as a line of a script, for this tick of `show`; none where it is more than one
/// line.
pub fn script_line(k: u64, line: &str) -> Option<String> {
    (!line.contains('\n')).then(|| format!(";; @ {k} {line}"))
}

/// The line before a version that came after so many ticks of `main`, as in a block (ADR-0076).
pub fn swap_line(after: u64, confirm: bool) -> String {
    let confirm = if confirm { " confirm" } else { "" };
    format!(";; === swap {after}{confirm}")
}

/// The text of a program as the beginning of a recording: behind it stand the lines that a run took,
/// and its own lines `;; @`, which played no part, are other comments. None where a string has such
/// a line in it.
pub fn recorded(text: &str) -> Option<String> {
    let mut without = block::without_script(text);
    if without != text && !read::has_the_same_leaves(&without, text) {
        return None;
    }
    if !without.ends_with('\n') {
        without.push('\n');
    }
    Some(without)
}

/// The beginning of a recording with one line more of what was there when the run began, in the text of the module with this
/// number, behind what stands there.
pub fn recorded_with(text: &str, module: usize, line: &str) -> String {
    let line = script_line(0, line).unwrap_or_default();
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    let line = format!("{line}\n");
    let cuts = block::separators(text);
    let at = cuts
        .get(module)
        .map_or(lines.len(), |&cut| cut as usize - 1);
    lines.insert(at, &line);
    lines.concat()
}
