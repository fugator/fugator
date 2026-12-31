//! A run that goes on in time: before each tick of the island `show` the host says what has come in, and
//! between two it can bring another version of the program.

use std::cmp::Reverse;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashSet};
use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::apart::Apart;
use super::beside::Beside;
use super::hands::Hands;
use super::leaves::Leaves;
use super::left::{GoesOn, UNKEPT};
use super::together::{Lent, Together};
use super::trial::{HasBeenTried, Trial, Tries};
use super::{Given, Out, Running, Session, Ticked, Told, Version};
use super::{again, swap};
use crate::behind::{Says, Watch};
use crate::compute::{Ahead, Costs, Glances};
use crate::cost::{Gathered, OfAnIsland, Stands};
use crate::desk::Source;
use crate::device::{self, CAMERA_FILL, Declaration, Ports, Shows};
use crate::dmx::Levels;
use crate::glance::{Looked, Watching};
use crate::island::{Clock, SECOND};
use crate::kept::{File, Kept, Unfit};
use crate::kernel::By;
use crate::media::{Played, Samples, Stretch};
use crate::medium::Look;
use crate::message;
use crate::mode::Mode;
use crate::module::{Called, as_written, without_a_mark};
use crate::pace::{Computer, Rate, SHOWS, rate_of_a_screen};
use crate::play::{
    self, Change, Comes, Computed, Head, Held, Host, Incoming, Peripheral, Seen, Sent, Snapshot,
    Unreadable, lasts,
};
use crate::scope::{Declared, Parts, Role, declared_name};
use crate::source::{LAY, Show};
use crate::stored::{Store, Stored};
use crate::{Civil, Finding, Outcome, Place, Stopped, Tick};

/// The units of show time in a microsecond.
const MICRO: i128 = SECOND / 1_000_000;

/// How many ticks of `show` lie between two looks at what the expressions give, of 120 in a second: more often nobody
/// reads a number.
const BETWEEN_LOOKS: u64 = 12;

/// For so many places at which it looks one tick more lies between, so that a large program is not held up all the time.
const PLACES_A_TICK: usize = 1024;

/// How many ticks of `show` lie between two times at which it says what the expressions cost.
const BETWEEN_COSTS: u64 = 60;

/// How many ticks of `show` lie at least between two ticks of an island that are measured, and how many more it can be. They
/// change, so that what comes back every few ticks is not met each time or never.
const BETWEEN_MEASURED: u64 = 11;
const MORE_BETWEEN: u64 = 17;

/// After how long it measures the next tick, and says what is known, where the ticks take so long that those take longer.
const LONGEST_BETWEEN: Duration = Duration::from_secs(1);

/// An island that ticks more often in a second than this has no time for anyone who looks at its expressions.
const TOO_QUICK: i128 = 1000;

/// For how many seconds at most the host says at once what a microphone has heard.
const LONGEST: u64 = 10;

/// Reads and checks a program, with what it is to come after, and gives it with its findings; or
/// says what the engine says to it. Another thread can do so.
pub(crate) type Loads<'l, 'v> = &'l mut (dyn FnMut(String, After<'_, 'v>) -> Loaded<'v> + Send);

/// What a program comes after.
pub(crate) enum After<'a, 'v> {
    /// A run that calls what wandered in it so; it had this program before.
    Run(Called),
    Version(&'a Version<'v>),
}

/// What came of it.
pub(crate) type Loaded<'v> = Result<(Version<'v>, Vec<Finding>), NotLoaded>;

/// Why a program is not to play, as an [`Outcome`] without ticks says it, whose values stay in one thread.
pub(crate) struct NotLoaded {
    findings: Vec<Finding>,
    /// The reason to stop at it, and where it gives that; none where it has an error.
    stops: Option<(String, Option<Place>)>,
}

impl From<Outcome> for NotLoaded {
    fn from(of: Outcome) -> NotLoaded {
        let (findings, stops) = match of {
            Outcome::Stop {
                reason,
                findings,
                at,
            } => (findings, Some((reason, at))),
            Outcome::Error { findings } | Outcome::Values { findings, .. } => (findings, None),
        };
        NotLoaded { findings, stops }
    }
}

impl From<NotLoaded> for Outcome {
    fn from(of: NotLoaded) -> Outcome {
        let NotLoaded { findings, stops } = of;
        match stops {
            Some((reason, at)) => Outcome::Stop {
                reason,
                findings,
                at,
            },
            None => Outcome::Error { findings },
        }
    }
}

/// Judges what has come in for this tick of `show` and lets the island take it.
pub(crate) type Takes<'t> = &'t (dyn Fn(&Version<'_>, &mut Show, u64, &Incoming) -> Judged + Sync);

/// What became of something that has come in.
pub(crate) enum Judged {
    /// It says these lines, and each was taken or not, for this reason.
    Lines(Vec<(String, Result<(), &'static str>)>),
    /// The same for what stands in the file of a source, and why it cannot be read, if it cannot.
    File(
        Vec<(String, Result<(), &'static str>)>,
        Result<(), Unreadable>,
    ),
    /// A message that no entry of its device takes.
    PassesBy,
}

/// The clock of the slowest island for which the run keeps what it could read if a version to come
/// brought it, also with an `:offset` of one of its ticks. For any other one, and where there is no room
/// for that, a swap looks whether something is missing.
const SLOWEST: Clock = Clock::raster(1);

/// A version that has passed the checker and waits for the next tick of `main` after its files have been read.
struct Waiting<'v> {
    version: Arc<Version<'v>>,
    findings: Vec<Finding>,
    confirm: bool,
    /// What the swap to it finds in the texts.
    ahead: Ahead<'v>,
    /// The sources that it reads anew, and what stands in their files, once that has been read.
    sources: Vec<Peripheral>,
    loaded: Option<Arc<Vec<Incoming>>>,
    /// The last line since then that says how the wall clock stands: to the version before that name can mean something else.
    clock: Option<Incoming>,
    /// How far it is with its trial, and the islands that have had one.
    tries: Tries,
    tried: Vec<HasBeenTried>,
}

impl Waiting<'_> {
    /// Whether everything is there that it reads from files.
    fn is_loaded(&mut self, host: &mut dyn Host) -> bool {
        if self.loaded.is_none() {
            self.loaded = host.loaded(false).map(Arc::new);
        }
        self.loaded.is_some()
    }
}

/// Who looks into the program while it plays, and what they were told last of what is gathered only now and then.
#[derive(Default)]
pub(super) struct Onlooker {
    /// Whether there is someone, and whether they ask what the expressions cost.
    pub(super) is_there: bool,
    measures: bool,
    /// The tick of `show`.
    k: u64,
    /// What the expressions give, and from which tick on that is taken anew.
    values: Arc<[Looked]>,
    anew_from: u64,
    /// What they cost, from which tick on that is told anew, and when it was told.
    costs: Option<Arc<Gathered>>,
    told_from: u64,
    told_at: Option<Instant>,
    /// Where they stand in the text.
    stands: Option<Arc<Stands>>,
    /// Whether the device says how long it takes, which is away with a tick of `main` that goes on beside the others.
    is_known_there: bool,
}

impl Onlooker {
    /// The same one looks into a version that comes with this tick, and has seen nothing of it yet.
    fn of_another_version(&self) -> Onlooker {
        Onlooker {
            is_there: self.is_there,
            measures: self.measures,
            k: self.k,
            anew_from: self.k + 1,
            told_from: self.k + BETWEEN_COSTS,
            told_at: self.told_at,
            ..Onlooker::default()
        }
    }
}

/// What goes out to the devices of the host.
#[derive(Default)]
struct GoesOut {
    heard: Vec<(String, Played)>,
    sampled: Vec<(String, Samples)>,
    sent: Vec<Sent>,
    computed: Vec<Computed>,
}

impl GoesOut {
    /// This goes out behind it, each message in its place (ISLAND-04).
    fn joins(&mut self, later: GoesOut) {
        let are_two = !self.sent.is_empty();
        self.heard.extend(later.heard);
        self.sampled.extend(later.sampled);
        self.sent.extend(later.sent);
        self.computed.extend(later.computed);
        if are_two {
            self.sent.sort_by_key(|of| of.at);
        }
    }

    /// Tells the host all of it, for the first time or not, and nothing is left.
    fn leaves(&mut self, is_the_first_time: bool, host: &mut dyn Host) {
        self.leaves_before(Duration::MAX, is_the_first_time, host);
    }

    /// Tells the host all of it but the messages that leave from this time on. An island that has not kept up can have
    /// computed one for later, and what the others send until then comes before it (ISLAND-04).
    fn leaves_before(&mut self, time: Duration, is_the_first_time: bool, host: &mut dyn Host) {
        let mut all = std::mem::take(self);
        let before = all.sent.partition_point(|of| of.at < time);
        self.sent = all.sent.split_off(before);
        if is_the_first_time || !all.sent.is_empty() {
            host.stands(is_the_first_time);
        }
        all.tell(host);
    }

    /// Tells the host of the messages to these devices.
    fn leaves_to(&mut self, devices: &[String], host: &mut dyn Host) {
        let all = std::mem::take(&mut self.sent).into_iter();
        let (sent, rest) = all.partition::<Vec<_>, _>(|of| devices.contains(&of.device));
        self.sent = rest;
        if !sent.is_empty() {
            host.stands(false);
            host.sends(sent);
        }
    }

    fn tell(self, host: &mut dyn Host) {
        for (output, tick) in self.heard {
            host.sounds(&output, tick);
        }
        for (output, samples) in self.sampled {
            host.samples(&output, samples);
        }
        host.sends(self.sent);
        host.computes(self.computed);
    }
}

/// A `Stored` in which a run before has left something, the file where that lies, and the line of a script that says so in
/// the text of the module with this number, where one can.
type Lies = (String, String, Option<(usize, String)>);

/// What lies there for each `Stored` of the program that begins; to be asked before its first tick, which can save something.
fn what_lies(kept: &Kept, store: &Store, version: &Version<'_>) -> Vec<Lies> {
    let lies = |of: &Stored| {
        let names = &mut [&of.name].into_iter().chain(&of.was);
        let (name, held) = names.find_map(|name| Some((name, store.held(name)?)))?;
        let line = message::stored(&held.value, of, version).map(|value| {
            let module = version.modules.in_the_block(&version.tree, of.node);
            (module, format!("{name} {LAY} {value}"))
        });
        Some((of.name.clone(), kept.file_of(name, of), line))
    };
    let all = &version.scoped.outside.stored.all;
    all.iter().filter_map(lies).collect()
}

fn finds(lies: &[Lies], host: &mut dyn Host) {
    for (stored, file, line) in lies {
        let line = line.as_ref().map(|(module, line)| (*module, line.as_str()));
        host.finds(stored, file, line);
    }
}

/// How a program begins after it has left something.
struct Again<'v> {
    session: Session,
    /// The program that begins, where the run calls something in it otherwise than its text.
    version: Option<Version<'v>>,
    /// Those that go on, and those that should and were not kept.
    islands: Vec<String>,
    unkept: Vec<String>,
    /// What they had still to compute before the others can begin: what goes out then, and what was saved.
    ahead: GoesOut,
    files: Vec<File>,
    /// What stood in the files of the sources that they could read, where that was read for it.
    early: Option<Early>,
    /// What is found between the version that has left it and the program that begins.
    findings: Vec<Finding>,
    /// The version that has left it, where the program that begins is another one and cannot take its place.
    stays: Option<(Version<'v>, Refused)>,
}

/// What the ticks before all others have read from files.
struct Early {
    come: Vec<Incoming>,
    judged: Vec<Judged>,
    /// The sources that the version that plays reads anew. Those that it has beside them go on.
    anew: Vec<Peripheral>,
}

impl Early {
    /// Whether it comes from a source that goes on in this version.
    fn goes_on(&self, version: &Version<'_>, of: &Incoming) -> bool {
        let (Incoming::File(name, _) | Incoming::Medium(name, _)) = of else {
            return false;
        };
        let is_in = |of: &[Peripheral]| of.iter().any(|of| of.name == *name);
        is_in(&version.sources(None)) && !is_in(&self.anew)
    }
}

/// Why a program cannot take the place of the version that goes on.
enum Refused {
    /// Something would be lost, and that is not confirmed (STORE-30).
    Loses,
    /// The engine cannot go over to it.
    For(&'static str),
}

/// Lets a program begin after what it has left (STORE-22 to STORE-24): where it was another version, that goes on and is
/// swapped (STORE-29). Else it says why it begins anew.
fn begins_again<'v>(
    version: &Version<'v>,
    left: &Snapshot,
    kept: &mut Kept,
    mut by: By<'_>,
    host: &mut dyn Host,
    loads: &dyn Fn(String, After<'_, 'v>) -> Loaded<'v>,
    takes: Takes<'_>,
) -> Result<Again<'v>, String> {
    let loads = |text: &str, after: After<'_, 'v>| {
        let loaded = loads(text.to_string(), after);
        loaded.map(|(version, _)| version).map_err(|_| BEFORE)
    };
    let called = Session::called(&left.state)?;
    let is_the_same = *left.text == *version.text;
    let before = match is_the_same && called.is_empty() {
        true => None,
        false => Some(loads(&left.text, After::Run(called))?),
    };
    let of = before.as_ref().unwrap_or(version);
    let outputs = [of, version].map(|version| version.checked.display.as_ref());
    let screens = outputs.into_iter().flatten().map(|of| {
        let shows = host.shows(&of.output);
        let shows = shows.and_then(|number| rate_of_a_screen(&number));
        (of.output.clone(), shows)
    });
    let after = Session::after(of, left, |run| kept.run_after(run), screens, by.again())?;
    let GoesOn {
        mut session,
        islands,
        unkept,
    } = after;
    let found = kept.fills(&mut session.post.store, of);
    found.map_err(|unfit| format!("{}: {}", unfit.reason, unfit.why))?;
    let (from, now) = (session.show.is_due(), session.now());
    let mut early = (from < now).then(|| {
        host.loads(&of.sources(None));
        let come = host.loaded(true).unwrap_or_default();
        let from = Clock::SHOW.first_from(from);
        let judged = session.takes_in(of, from, &come, takes);
        Early {
            come,
            judged,
            anew: Vec::new(),
        }
    });
    let ahead = session.computed(of, Until::Due(now), &mut by, None);
    let ahead = ahead.map_err(|of| of.reason)?;
    let ahead = of.goes_out(ahead.out.unwrap_or_default(), now, now);
    let files = kept.takes(&of.scoped.outside.stored, &mut session.post.store);
    let mut findings = crate::renamed([of, version]);
    findings.extend(crate::hinted_between([of, version]).unwrap_or_default());
    let (mut now, mut stays) = (None, None);
    if let Some(before) = before {
        if is_the_same {
            now = Some(before);
        } else {
            if before.has_what_wanders_to(version) {
                now = Some(loads(version.text, After::Version(&before))?);
            }
            let version = now.as_ref().unwrap_or(version);
            match session.swapped([&before, version], host.confirms(), &mut Ahead::default()) {
                Ok(Some(after)) => {
                    session = after;
                    if let Some(early) = &mut early {
                        early.anew = version.sources(Some(&before));
                    }
                }
                Ok(None) => stays = Some((before, Refused::Loses)),
                Err(reason) => stays = Some((before, Refused::For(reason))),
            }
        }
    }
    Ok(Again {
        version: now,
        session,
        islands,
        unkept,
        ahead,
        files,
        early,
        findings,
        stays,
    })
}

/// Why nothing goes on.
const BEFORE: &str = "the version of the program that left it cannot be performed";

/// Computes a program without an error until the host ends the run: with each tick of `show` every
/// tick that begins before the next one. A version that the host brings then takes the place of the one
/// that plays before the next tick of `main` after it has been read; what comes in with that tick is for the new one.
/// What is found between the version that begins and the one that is left goes to these findings of it.
pub(crate) fn play<'v>(
    version: Version<'v>,
    findings: &mut Vec<Finding>,
    by: By<'_>,
    host: &mut dyn Host,
    loads: Loads<'_, 'v>,
    takes: Takes<'_>,
) -> Result<(), Stopped> {
    let loads = Mutex::new(loads);
    thread::scope(|scope| {
        let loads = Beside::new(scope, &loads);
        let around = (loads, Hands::new(scope), Apart::new(scope));
        plays(
            (Box::new(version), findings),
            by.shorter(),
            host,
            around,
            takes,
        )
    })
}

/// Why the program stops, and what its ticks have given before that.
pub(super) struct Halts {
    pub(super) reason: &'static str,
    given: Box<Given>,
}

impl Halts {
    fn new(reason: &'static str, given: Given) -> Halts {
        let given = Box::new(given);
        Halts { reason, given }
    }
}

/// Gives what is to be tried, once there is something.
type ToTry<'h, 's> = &'h mut (dyn FnMut(&Session) -> Option<Trial<'s>> + 'h);

/// What computes the islands of this version beside each other, and what goes on with their ticks beside the others where
/// one may take long.
pub(super) struct Around<'h, 's, 'e> {
    version: &'h Arc<Version<'s>>,
    hands: &'h mut Hands<'s, 'e>,
    apart: Option<&'h mut Apart<'s, 'e>>,
    /// What is to be tried with the next tick of `main` that goes on beside the others.
    tries: Option<ToTry<'h, 's>>,
}

/// Which ticks are computed before anything else happens.
#[derive(Clone, Copy)]
pub(super) enum Until {
    /// Those that are due before this time, whenever they begin: they belong to the version that runs until then (LAG-12).
    Due(i128),
    /// Those that begin before this time. One that is due before it can wait until behind it for the one before to end, and
    /// then it sees what others have sent by then.
    Begins(i128),
}

/// Whoever goes beside the others with a tick of `main` can try the version that waits.
fn to_try<'v: 's, 's>(
    session: &Session,
    version: &Version<'v>,
    waiting: &mut Option<Box<Waiting<'v>>>,
    whom: (&Kept, Takes<'s>),
) -> Option<Trial<'s>> {
    let new = waiting.as_mut()?;
    // What only this version needs, such as the time of day, has come in with the first tick of `show` behind that.
    if new.loaded.is_none() || !matches!(new.tries, Tries::NotYet(1..)) {
        return None;
    }
    let trial = session.trial(version, new, whom);
    // Where there is none, it says why when it is to come.
    new.tries = trial.as_ref().map_or(Tries::IsNotSure, |_| Tries::Runs);
    trial
}

/// Another thread that reads and checks a version.
type Loader<'s, 'e, 'l, 'v> = Beside<'s, 'e, Loads<'l, 'v>, Result<Box<Waiting<'v>>, NotLoaded>>;

fn plays<'s, 'e, 'v: 's, 'l: 's>(
    (mut version, findings): (Box<Version<'v>>, &mut Vec<Finding>),
    mut by: By<'s>,
    host: &mut dyn Host,
    (mut loads, mut hands, mut apart): (Loader<'s, 'e, 'l, 'v>, Hands<'s, 'e>, Apart<'s, 'e>),
    takes: Takes<'s>,
) -> Result<(), Stopped> {
    let at_once = |text: String, after: After<'_, 'v>| loads.here(|loads| loads(text, after));
    let mut kept = Kept::of(host.kept());
    let mut why = None;
    let mut again = loop {
        let Some(left) = host.snapshot() else {
            break None;
        };
        // What was saved last may not have come into its file; what was set aside is older than what lies there.
        if let Ok(left) = &left
            && why.is_none()
        {
            kept.comes_back(again::saved(left));
        }
        let mut goes_on = |left: &Snapshot| {
            let kept = &mut kept;
            begins_again(&version, left, kept, by.again(), host, &at_once, takes)
        };
        match left.and_then(|left| goes_on(&left)) {
            Ok(goes_on) => break Some(goes_on),
            Err(problem) => why = why.or(Some(problem)),
        }
    };
    if let Some(again) = &mut again {
        findings.append(&mut again.findings);
        crate::in_order(findings);
    }
    host.begins(findings);
    let (mut ahead, mut early, mut stays) = (None, None, None);
    let mut session = match again {
        Some(again) => {
            host.goes_on(&again.islands, lasts(again.session.now()));
            for island in again.unkept {
                host.forgets(&island, UNKEPT);
            }
            if !again.files.is_empty() {
                host.keeps(again.files);
            }
            if let Some(now) = again.version {
                *version = now;
            }
            if let Some((before, refused)) = again.stays {
                stays = Some((std::mem::replace(&mut version, Box::new(before)), refused));
            }
            (ahead, early) = (Some(again.ahead), again.early);
            again.session
        }
        None => {
            if let Some(why) = why {
                version.begins_anew(&why, host);
            }
            let session = Session::begin(&version, kept.run(), 0, true, &Computer::default());
            session.map_err(|reason| version.stopped(reason))?
        }
    };
    let found = begins_with(&kept, &mut session, &mut version, host);
    found.map_err(|reason| version.stopped(reason))?;
    let falls = session.lights.fall_as(&mut version);
    falls.map_err(|reason| version.stopped(reason))?;
    match &early {
        Some(early) => host.loads(&early.anew),
        None => host.loads(&version.sources(None)),
    }
    let mut loaded = host.loaded(true).unwrap_or_default();
    if let Some(early) = &early {
        // The program has read the others.
        loaded.retain(|of| !early.goes_on(&version, of));
    }
    host.opens(&version.peripherals());
    host.shows_at(&version.picture_outputs());
    host.falls_back(session.lights.falls());
    for (file, why) in kept.unreadable() {
        host.cannot_take(file, why);
    }
    for (stored, file) in kept.unread(&version) {
        host.leaves(&stored, &file);
    }
    if let Some((new, refused)) = stays {
        let at = match refused {
            Refused::Loses => None,
            Refused::For(reason) => new.stopped(reason).at,
        };
        let change = match refused {
            Refused::Loses => Change::Loses,
            Refused::For(reason) => Change::Kept {
                reason,
                at: at.as_ref(),
            },
        };
        host.stays_with(version.text, change, findings);
    }
    finds(&what_lies(&kept, &session.post.store, &version), host);
    if let Some(early) = &mut early {
        let judged = std::mem::take(&mut early.judged);
        for (of, judged) in early.come.iter().zip(judged) {
            if early.goes_on(&version, of) {
                tells_of_what_came(0, std::slice::from_ref(of), vec![judged], host);
            }
        }
    }
    if host.waits_for_no_tick() {
        session.waits_for_none(&version);
    }
    let mut leaves = Leaves::of(version.text);
    let went_on = ahead.is_some();
    if let Some(ahead) = ahead {
        // Nothing of the ticks before that is computed once more from now on.
        if host.keeps_snapshots() {
            let from = Clock::SHOW.first_from(session.now());
            leaves.begins(host, (&mut session, &version), &kept, from);
            host.stands(true);
        }
        ahead.tell(host);
    }
    let mut version: Arc<Version<'v>> = Arc::from(version);
    let mut waiting: Option<Box<Waiting<'v>>> = None;
    // The version before, once another one has taken its place: to give back what it takes up is no work for a tick.
    let mut gone = None;
    // The show time goes on where it stood, and the host counts from the begin of the run.
    let begins = session.now();
    session.is_to_have(host.wants());
    let (from, first) = (Clock::SHOW.first_from(begins), session.ticks_of_main());
    let mut done = from;
    let mut k = 0;
    // The tick of `main` with which the last version has come.
    let mut came_with = None;
    // When the tick of `main` has begun that nobody wants any more: the run ends before it.
    let mut refused = None;
    let mut is_over = false;
    let (mut watch, mut screens) = (Watch::default(), Screens::default());
    // What those have sent that others have waited for before a change. An island that has not kept up beside them can still
    // send something that leaves before that.
    let mut held = GoesOut::default();
    loop {
        // Another version comes with a tick of `main` behind which nobody has begun one yet. Where a picture takes long this is
        // not true of the next one, so the picture ends with one of which it is ([`Session::welcomes`]). Where it cannot, all
        // wait for the next one, and then it is true of the one after it. They wait for the first tick of the new version, too.
        let is_ready = waiting.as_mut().is_some_and(|new| new.is_loaded(host));
        let is_done = |waiting: &Option<Box<Waiting<'v>>>| {
            let tries = waiting.as_ref().map(|new| new.tries);
            is_ready && tries.is_some_and(Tries::is_done)
        };
        session.lets_main_go(host.waits_for_no_tick(), is_done(&waiting));
        // The next tick of `show` does not wait for a picture that still computes, but until it begins there is time for that:
        // so a picture is seen as soon as it is there, and the one behind it begins.
        let mut goes_on = ControlFlow::Continue(());
        while goes_on.is_continue()
            && session.is_main_away()
            && host
                .has_time(k)
                .is_some_and(|left| apart.has_main_within(left))
        {
            let mut tries = |of: &Session| to_try(of, &version, &mut waiting, (&kept, takes));
            let together = Around {
                version: &version,
                hands: &mut hands,
                apart: Some(&mut apart),
                tries: Some(&mut tries),
            };
            let until = Until::Begins(Clock::SHOW.due(from + k));
            let given = session.computed(&version, until, &mut by, Some(together));
            let whom = (from, begins, &mut *host);
            let given =
                given.map_err(|of| session.stops(&version, (&mut apart, &mut by), of, whom))?;
            let times = [begins, Clock::SHOW.time(from + k)];
            let whom = (&mut *host, &mut kept, &mut watch, &mut held);
            goes_on = session.tells_between(&version, given, (from, times), whom);
            held.leaves_before(lasts(times[1] - begins), false, host);
        }
        if let ControlFlow::Break(at) = goes_on {
            refused = Some(at);
            break;
        }
        // Where the engine cannot go on with it, it does not come, and nobody has waited for that.
        if let Some(tried) = apart.tried()
            && let Some(mut new) = waiting.take()
        {
            match tried.unwrap_or_else(|fault| std::panic::resume_unwind(fault)) {
                Ok(islands) => {
                    (new.tries, new.tried) = (Tries::IsSure, islands);
                    waiting = Some(new);
                }
                Err(reason) => {
                    let at = new.version.stopped(reason).at;
                    let at = at.as_ref();
                    host.changed(Change::Kept { reason, at }, &new.findings);
                }
            }
        }
        let is_waiting = is_done(&waiting);
        // Another version comes with a tick of `main`, and on a display of its own rate that lies where it lies.
        //
        // The clock of another screen can put it before what the others have computed already: then the next one it is. And
        // where the last version shows so few pictures a second that its first one is still to come, that comes first, for no
        // recording can say that two versions come with one tick (ADR-0076). While a picture computes it is none, for all would
        // wait for that: it makes way, as said above.
        let is_free = |session: &Session, apart: &mut Apart<'_, '_>, k: u64| {
            let has_begun_none = session.has_begun_none_from(session.now());
            is_waiting
                && k > 0
                && has_begun_none
                && came_with != Some(session.ticks_of_main())
                && (!session.is_main_away() || apart.has_main_within(Duration::ZERO))
        };
        // A tick that goes on beside the others belongs to the version before, too. Until when an island is busy with one says
        // which of its ticks are still to compute. For how long all wait for that shows in how late it is then.
        let comes = is_free(&session, &mut apart, k) && host.takes_its_place(k);
        if comes {
            let times = [begins, Clock::SHOW.time(from + k)];
            let whom = (&mut *host, &mut kept, &mut watch, &mut held);
            let beside = (&mut apart, &mut by);
            let goes_on = session.takes_all_back(&version, beside, (from, times), whom)?;
            if let ControlFlow::Break(at) = goes_on {
                refused = Some(at);
                break;
            }
        }
        let late = host.is_late(k);
        if let Some((who, times)) = session.falls_behind(&version, from + k, late, comes) {
            for name in who {
                host.runs_like(k, &standstill(name.as_deref(), times));
            }
            leaves.stood = Some(times);
            k = Clock::SHOW.first_from(times[1] + 1) - 1 - from;
        }
        for says in watch.goes_to(second_of(Clock::SHOW.due(from + k) - begins)) {
            match says {
                Says::Behind(of) => host.is_behind(of),
                Says::KeepsUp(island) => host.is_behind_no_more(&island),
            }
        }
        session.lag(&watch);
        let [start, end] = [from + k, from + k + 1].map(|k| Clock::SHOW.due(k));
        // The last tick of `main` ends as in a rehearsal: when the next one would begin.
        is_over = session.ends_before().is_some_and(|of| of.begins <= start);
        if is_over {
            break;
        }
        let Some(come) = host.comes_in(k) else {
            break;
        };
        session.is_looked_into(k, host, by.again());
        let is_clock = |of: &&Incoming| matches!(of, Incoming::Clock(_));
        if let Some(new) = &mut waiting
            && let Some(clock) = come.iter().rfind(is_clock)
        {
            new.clock = Some(clock.clone());
        }
        let mut incoming = with_loaded(&std::mem::take(&mut loaded), come);
        if let Some(display) = &version.checked.display
            && let Some((rate, line)) = screens.asks(&display.output, host)
        {
            let shows = (Clock::SHOW.time(from + k), rate);
            session.is_shown(&version, &display.output, shows);
            leaves.shows = Some(shows);
            line.into_iter().for_each(|line| host.runs_like(k, &line));
        }
        let times = [begins, Clock::SHOW.time(from + k)];
        let mut given = None;
        // A screen that shows more or fewer pictures from now on puts it elsewhere. With a tick that nobody wants nothing comes.
        let is_due = |session: &Session| session.now() < end && session.ends_before().is_none();
        let comes = is_due(&session) && is_free(&session, &mut apart, k) && host.takes_its_place(k);
        if comes {
            let whom = (&mut *host, &mut kept, &mut watch, &mut held);
            let beside = (&mut apart, &mut by);
            let goes_on = session.takes_all_back(&version, beside, (from, times), whom)?;
            if let ControlFlow::Break(at) = goes_on {
                refused = Some(at);
                break;
            }
        }
        // So does a picture that has made way only now: what was due until then is left out.
        let now = session.now();
        let comes = comes && is_due(&session);
        let mut waits = |new: &mut Waiting<'v>| {
            let versions = [&*version, &*new.version];
            session.ends_in_a_gap(versions, new.confirm, &mut new.ahead, now)
        };
        // What the engine cannot do with it is said below.
        let comes = |new: &mut Box<Waiting<'v>>| comes && !waits(new).unwrap_or(false);
        if let Some(mut new) = waiting.take_if(comes) {
            // What was due before that belongs to the version before, and with it what has come in (LAG-12). The swap waits
            // for that, so it does not go on beside anything.
            if now > start || session.next_before(Some(now)).is_some() {
                let come = match now > start {
                    true => std::mem::take(&mut incoming),
                    false => Vec::new(),
                };
                let judged = session.takes_in(&version, from + k, &come, takes);
                tells_of_what_came(k, &come, judged, host);
                session.listens(&version, [begins, now], &HashSet::new(), host);
                let together = Around {
                    version: &version,
                    hands: &mut hands,
                    apart: None,
                    tries: None,
                };
                let computed = session.computed(&version, Until::Due(now), &mut by, Some(together));
                // Without a tick of `main` there is nothing to look at.
                let given = computed.map_err(|of| {
                    held.leaves(false, host);
                    let whom = (from, begins, &mut *host);
                    session.stops(&version, (&mut apart, &mut by), of, whom)
                })?;
                let dropped = session.show.dropped(&version);
                if !dropped.is_empty() {
                    host.drops(dropped);
                }
                let whom = (&mut *host, &mut kept, &mut watch, &mut held);
                let _ = session.tells_between(&version, given, (from, times), whom);
                held.leaves_before(lasts(now - begins), false, host);
            }
            session.leaves_out(now);
            // What still came of the file that a source of this name read before is none of its content, and what still
            // came from a device or that it is gone says nothing of the one that is opened anew in its place
            // (DEVICE-54).
            let is_read_anew = |name: &str| new.sources.iter().any(|source| source.name == name);
            let is_opened_anew = |name: &str| {
                let [old, now] = [&*version, &*new.version].map(|version| {
                    let mut all = version.peripherals().into_iter();
                    all.find(|of| of.name == name)
                });
                let is_same = |old: &Peripheral, now: &Peripheral| {
                    old.kind == now.kind && old.options == now.options
                };
                !old.zip(now).is_some_and(|(old, now)| is_same(&old, &now))
            };
            let is_of_the_one_before = |of: &Incoming| match of {
                Incoming::File(name, _) | Incoming::Medium(name, _) => is_read_anew(name),
                Incoming::Gone(name) | Incoming::Back(name) => {
                    is_read_anew(name) || is_opened_anew(name)
                }
                Incoming::Message(name, _)
                | Incoming::Words(name, _)
                | Incoming::Says(name, _)
                | Incoming::Turns(name, ..)
                | Incoming::Picture(name, _)
                | Incoming::Held(name, _)
                | Incoming::Draws(name, _) => is_opened_anew(name),
                Incoming::Line(_) | Incoming::Clock(_) => false,
            };
            let come = incoming
                .iter()
                .filter(|of| !is_of_the_one_before(of))
                .cloned();
            let come: Vec<Incoming> = come.collect();
            let loaded = new.loaded.as_deref().map_or(&[][..], Vec::as_slice);
            // It begins with the first tick of `show` that is its own, and what stands in its files is there from then on, also
            // where the computer has stood still since. What else has come in comes later then.
            let first_of_show = Clock::SHOW.first_from(now);
            let come = match first_of_show < from + k && !loaded.is_empty() {
                true => {
                    let clock = |of: &&Incoming| matches!(of, Incoming::Clock(_));
                    let clock = come.iter().filter(clock).cloned().collect();
                    vec![
                        (first_of_show, with_loaded(loaded, clock)),
                        (from + k, come),
                    ]
                }
                false => vec![(first_of_show.max(from + k), with_loaded(loaded, come))],
            };
            // It can write to another output first, which is seen on another screen. What the host says of this one holds from
            // the next tick of `show` on.
            let [before, display] =
                [&*version, &*new.version].map(|version| version.checked.display.as_ref());
            let display = display.filter(|of| before.is_none_or(|old| old.output != of.output));
            let seen_on = display.and_then(|of| Some((of, screens.asks(&of.output, host)?)));
            if let Some((of, (rate, _))) = &seen_on {
                let at = Clock::SHOW.time(from + k);
                session.computer.shows(&of.output, *rate, at);
            }
            let line = seen_on.and_then(|(_, (_, line))| line);
            let microphones = new.version.microphones().map(|(_, of)| of.name.as_str());
            let anew = microphones.filter(|name| is_opened_anew(name));
            let anew: HashSet<String> = anew.map(str::to_string).collect();
            let of_before = version.peripherals().into_iter().map(|of| of.name);
            let closed: Vec<String> = of_before.filter(|name| is_opened_anew(name)).collect();
            let swapped = session.swapped([&version, &new.version], new.confirm, &mut new.ahead);
            // Whether the engine can compute it, only its ticks say, and until then the old one could
            // go on.
            let swapped = swapped.and_then(|swapped| {
                let Some(mut after) = swapped else {
                    return Ok(None);
                };
                let of_its_own = "its trial is over";
                after
                    .lights
                    .fall_as(Arc::get_mut(&mut new.version).expect(of_its_own))?;
                // A run stops only where something reads that picture; a show would do so at any time.
                if after.post.shows_another_size(&new.version.scoped.outside) {
                    return Err(CAMERA_FILL);
                }
                let its = Arc::get_mut(&mut new.version).expect(of_its_own);
                let found = begins_with(&kept, &mut after, its, host)?;
                let found = match session.ticks_of_main() == first {
                    // As if the show had begun with it.
                    true => what_lies(&kept, &after.post.store, &new.version),
                    false => found
                        .into_iter()
                        .map(|(stored, file)| (stored, file, None))
                        .collect(),
                };
                let judged = come
                    .into_iter()
                    .map(|(tick, come)| {
                        let judged = after.takes_in(&new.version, tick, &come, takes);
                        // A tick of `show` behind this one has not begun yet.
                        ((tick - from).min(k), come, judged)
                    })
                    .collect::<Vec<_>>();
                if now > start {
                    after.show.has_loaded();
                }
                after.listens(&new.version, [begins, end], &anew, host);
                after.onlooker = session.onlooker.of_another_version();
                // In a gap a line of a recording for one of its first ticks would mean one of the version before, too, and leave
                // open for whom the others wait (LAG-11).
                let is_sure = new.tries == Tries::IsSure && !after.computer.has_stood_since(now);
                let around = is_sure.then(|| {
                    after.has_been_tried(&new.version, &new.tried);
                    Around {
                        version: &new.version,
                        hands: &mut hands,
                        apart: Some(&mut apart),
                        tries: None,
                    }
                });
                let given = after.computed(&new.version, Until::Begins(end), &mut by, around);
                let given = given.map_err(|of| {
                    apart.lets_go(&after, &mut by);
                    of.reason
                })?;
                Ok(Some((after, judged, given, found)))
            });
            match swapped {
                Ok(Some((after, judged, computed, found))) => {
                    // Nothing waits for a device that is no longer there.
                    held.leaves_to(&closed, host);
                    let with = session.ticks_of_main();
                    came_with = Some(with);
                    let change = Change::Swapped {
                        after: with - first,
                    };
                    host.changed(change, &new.findings);
                    line.into_iter().for_each(|line| host.runs_like(k, &line));
                    host.opens(&new.version.peripherals());
                    host.shows_at(&new.version.picture_outputs());
                    finds(&found, host);
                    for (k, come, judged) in judged {
                        tells_of_what_came(k, &come, judged, host);
                    }
                    (session, given) = (after, Some(computed));
                    let before = std::mem::replace(&mut version, new.version);
                    gone = Some((before, new.ahead));
                    if host.waits_for_no_tick() {
                        session.waits_for_none(&version);
                    }
                    watch.is_swapped(|island| session.running.iter().any(|of| of.name == island));
                    leaves.is_of(version.text);
                }
                Ok(None) => {
                    session.plays_on(&version);
                    screens.forgets(&new.version, &version);
                    host.changed(Change::Loses, &new.findings);
                }
                Err(reason) => {
                    session.plays_on(&version);
                    screens.forgets(&new.version, &version);
                    let at = new.version.stopped(reason).at;
                    let at = at.as_ref();
                    host.changed(Change::Kept { reason, at }, &new.findings);
                }
            }
        }
        let Given { ticks, lie, out } = match given {
            Some(given) => given,
            None => {
                let judged = session.takes_in(&version, from + k, &incoming, takes);
                tells_of_what_came(k, &incoming, judged, host);
                session.listens(&version, [begins, end], &HashSet::new(), host);
                let mut tries = |of: &Session| to_try(of, &version, &mut waiting, (&kept, takes));
                let together = Around {
                    version: &version,
                    hands: &mut hands,
                    apart: Some(&mut apart),
                    tries: Some(&mut tries),
                };
                let computed =
                    session.computed(&version, Until::Begins(end), &mut by, Some(together));
                computed.map_err(|of| {
                    held.leaves(false, host);
                    let whom = (from, begins, &mut *host);
                    session.stops(&version, (&mut apart, &mut by), of, whom)
                })?
            }
        };
        session.tells_how_long(from, host);
        let files = kept.takes(&version.scoped.outside.stored, &mut session.post.store);
        if !files.is_empty() {
            host.keeps(files);
        }
        done = from + k + 1;
        if host.keeps_snapshots() {
            leaves.tell(host, (&mut session, &version), &kept, done);
        }
        session.gathers_costs(&version);
        if !ticks.is_empty() {
            session.tells_with_main(&version, host);
        }
        session.puts_out(session.show.is_dark(), host);
        // Those that lie behind the begin of this tick of `show` are to be seen later.
        let is_now = lie.partition_point(|&[at, _]| at <= start);
        let mut ticks = ticks.into_iter().zip(lie);
        let mut now = ticks.by_ref().take(is_now);
        if let ControlFlow::Break(at) = now.try_for_each(|of| gives(of, begins, host)) {
            refused = Some(at);
            break;
        }
        session.tells_of_media(&version, from, host);
        let lights = session.lights(&version, end - 1);
        host.shines(session.lights.falls(), &lights);
        let mut out = out.unwrap_or_default();
        session.took(&version, &mut out, &mut watch);
        let at = Clock::SHOW.time(from + k);
        held.joins(version.goes_out(out, begins, at));
        // What a run says at first the next one says, too, until something of it stands there.
        held.leaves_before(lasts(end - begins), k == 0 && !went_on, host);
        let goes_on = ticks.try_for_each(|of| {
            host.waits(lasts(of.1[0] - begins));
            gives(of, begins, host)
        });
        if let ControlFlow::Break(at) = goes_on {
            refused = Some(at);
            break;
        }
        if let Some(new) = waiting.as_mut().filter(|_| is_ready) {
            new.tries = new.tries.goes_on();
        }
        if waiting.is_none()
            && !loads.is_busy()
            && let Some(new) = host.changes()
        {
            let (before, gone, looks) = (Arc::clone(&version), gone.take(), host.looks_at_it());
            loads.begins(move |loads| {
                drop(gone);
                let next = loads(new.text.clone(), After::Version(&before));
                if let Some(looks) = looks {
                    looks(&Comes {
                        text: &new.text,
                        size: before.size,
                        version: next.as_ref().ok().map(|(next, _)| next),
                    });
                }
                let (next, findings) = next?;
                Ok(Box::new(Waiting {
                    sources: next.sources(Some(&before)),
                    ahead: swap::ahead([&before, &next]),
                    version: Arc::new(next),
                    findings,
                    confirm: new.confirm,
                    loaded: None,
                    clock: None,
                    tries: Tries::IsNotSure,
                    tried: Vec::new(),
                }))
            });
        }
        match loads.done(!host.goes_on_beside()) {
            None => {}
            Some(Ok(Ok(mut next))) => {
                // With one processor nothing goes on beside the others, and with a microphone only its own ticks say what they
                // hear.
                let has_one = by.on_the_cpu().threads < 2;
                let hears = next.version.microphones().next().is_some();
                if host.waits_for_no_tick() && !has_one && !hears {
                    next.tries = Tries::NotYet(0);
                }
                host.loads(&next.sources);
                waiting = Some(next);
            }
            Some(Ok(Err(NotLoaded { findings, stops }))) => {
                let change = match &stops {
                    Some((reason, at)) => Change::Kept {
                        reason,
                        at: at.as_ref(),
                    },
                    None => Change::Wrong,
                };
                host.changed(change, &findings);
            }
            Some(Err(reason)) => host.changed(Change::Kept { reason, at: None }, &[]),
        }
        k += 1;
    }
    // What goes on beside the others has begun before the end, and with it what it saves.
    let whom = (&mut *host, &mut kept, &mut watch, &mut held);
    let times = [begins, Clock::SHOW.time(done)];
    let goes_on = session.takes_all_back(&version, (&mut apart, &mut by), (from, times), whom)?;
    // An island that was busy until now has not begun yet what is due before the end behind that; a rehearsal has it. It ends
    // with the first tick of `main` that nobody wants any more, which may have begun here. For an island that has much to catch
    // up with nobody waits.
    session.is_to_have(Some(0));
    let refused = refused.or(goes_on.break_value()).unwrap_or(i128::MAX);
    let end = match is_over {
        // Where the computer has stood still until that one would begin, one of an island that has waited for longer comes before
        // it (LAG-11).
        true => i128::MAX,
        false => refused.min(Clock::SHOW.due(done)),
    };
    let (over, longest) = (Instant::now(), host.waits_at_the_end());
    let next = |session: &Session| {
        let next = session.next_before(None).map(|next| next.begins);
        next.filter(|&begins| begins < end && over.elapsed() < longest)
    };
    if next(&session).is_some() {
        let end = end.min(session.main().moment().begins);
        session.listens(&version, [begins, end], &HashSet::new(), host);
    }
    while let Some(first) = next(&session) {
        let together = Around {
            version: &version,
            hands: &mut hands,
            apart: None,
            tries: None,
        };
        let until = Until::Begins(first + 1);
        let computed = session.computed(&version, until, &mut by, Some(together));
        let given = computed.map_err(|of| {
            held.leaves(false, host);
            let whom = (from, begins, &mut *host);
            session.stops(&version, (&mut apart, &mut by), of, whom)
        })?;
        let whom = (&mut *host, &mut kept, &mut watch, &mut held);
        let _ = session.tells_between(&version, given, (from, times), whom);
    }
    held.leaves(false, host);
    if host.keeps_snapshots() && done > from {
        leaves.ends(host, (&mut session, &version), &kept, done);
    }
    Ok(())
}

/// Gives the host a tick of `main` that lies between these times, in a run that has begun at that one. Where it does not want
/// it any more, this says when that tick has begun.
fn gives((tick, lies): (Tick, [i128; 2]), begins: i128, host: &mut dyn Host) -> ControlFlow<i128> {
    let [at, next] = lies.map(|time| lasts(time - begins));
    host.lies(at, next);
    host.gives(crate::as_written(tick)).map_break(|()| lies[0])
}

/// What the host has said last of the screen on which each output is seen.
#[derive(Default)]
struct Screens {
    show: BTreeMap<String, Option<String>>,
}

impl Screens {
    /// How many pictures a second the screen of this output shows from now on, none where there is no screen, and the line
    /// that says so in a recording; nothing where that is as before.
    fn asks(
        &mut self,
        output: &str,
        host: &mut dyn Host,
    ) -> Option<(Option<Rate>, Option<String>)> {
        let shows = host.shows(output);
        let shows = shows.and_then(|number| Some((rate_of_a_screen(&number)?, number)));
        let (rate, number) = shows.unzip();
        let before = self.show.insert(output.to_string(), number.clone());
        if before.as_ref() == Some(&number) {
            return None;
        }
        // Nobody has to be told that there is no screen where none was.
        let number = number.or_else(|| Some(before??).map(|_| "0".to_string()));
        let output = without_a_mark(output);
        Some((
            rate,
            number.map(|number| format!("{output} {SHOWS} {number}")),
        ))
    }

    /// This version has not taken the place of that one: what was said for it stands in no recording.
    fn forgets(&mut self, version: &Version<'_>, stays: &Version<'_>) {
        let [output, other] = [version, stays].map(|of| of.checked.display.as_ref());
        let [output, other] = [output, other].map(|of| of.map(|of| &of.output));
        if let Some(output) = output.filter(|_| output != other) {
            self.show.remove(output);
        }
    }
}

/// The number of the second of a performance in which this lies.
fn second_of(time: i128) -> u64 {
    u64::try_from(time / SECOND).unwrap_or_default()
}

/// What comes in with a tick in the order in which it is judged: a file can show times that the zone of the wall clock
/// makes points of, so that the line that says how this stands goes ahead of what has been loaded.
pub(super) fn with_loaded(loaded: &[Incoming], come: Vec<Incoming>) -> Vec<Incoming> {
    let (clock, come): (Vec<_>, Vec<_>) = come
        .into_iter()
        .partition(|of| matches!(of, Incoming::Clock(_)));
    [&clock, loaded, &come].concat()
}

/// Tells the host what became of what has come in with this tick of `show`.
fn tells_of_what_came(k: u64, incoming: &[Incoming], judged: Vec<Judged>, host: &mut dyn Host) {
    for (of, judged) in incoming.iter().zip(judged) {
        match (judged, of) {
            (Judged::Lines(lines), of) => {
                for (line, judged) in lines {
                    host.judged(k, of, &line, judged);
                }
            }
            (Judged::File(lines, read), of) => {
                for (line, judged) in lines {
                    host.judged(k, of, &line, judged);
                }
                if let Incoming::File(source, contents) = of {
                    host.reads(source, contents, read);
                }
            }
            (Judged::PassesBy, Incoming::Message(device, message)) => {
                host.passes_by(device, message);
            }
            (Judged::PassesBy, Incoming::Words(device, line)) => {
                host.leaves_out(device, line);
            }
            (Judged::PassesBy, _) => {}
        }
    }
}

/// Lets the `Stored` of a version begin with what lies in the data folder (STORE-20), and says in which file each has found
/// something, or why the version cannot play with what lies there: another value would be a silent loss (STORE-16).
fn begins_with(
    kept: &Kept,
    session: &mut Session,
    version: &mut Version<'_>,
    host: &mut dyn Host,
) -> Result<Vec<(String, String)>, &'static str> {
    let found = kept.fills(&mut session.post.store, version);
    found.map_err(|unfit| {
        let Unfit {
            node,
            reason,
            file,
            why,
        } = unfit;
        version.scoped.stops_at(node, reason);
        host.cannot_take(&file, &why);
        reason
    })
}

/// The line of a script that says so long a standstill of this island, or of all (LAG-27).
fn standstill(name: Option<&str>, [from, to]: [i128; 2]) -> String {
    let micros = (to - from) / MICRO;
    let name = name.map(|name| format!("{} ", without_a_mark(name)));
    let name = name.unwrap_or_default();
    format!(
        "{name}:stands {}.{:06}",
        micros / 1_000_000,
        micros % 1_000_000
    )
}

/// Tells the host for how long ticks have computed that others did not wait for, in a run that has begun with this tick of
/// `show`.
impl Session {
    fn tells_how_long(&mut self, from: u64, host: &mut dyn Host) {
        for (k, line) in std::mem::take(&mut self.lines) {
            host.took(k - from, &line);
        }
    }

    /// Whoever shows the pictures hears that Panic is on or off before there is another one, also where that still computes.
    fn puts_out(&mut self, is_dark: bool, host: &mut dyn Host) {
        if std::mem::replace(&mut self.is_put_out, is_dark) != is_dark {
            host.puts_out(is_dark);
        }
    }

    /// How it would go on with this version now, for the trial of that; none where it would not. What an island holds of which
    /// a tick still computes nobody knows, so that has none.
    fn trial<'v: 's, 's>(
        &self,
        version: &Version<'v>,
        new: &mut Waiting<'v>,
        (kept, takes): (&Kept, Takes<'s>),
    ) -> Option<Trial<'s>> {
        let swapped = self.swapped([version, &new.version], new.confirm, &mut new.ahead);
        let mut session = swapped.ok().flatten()?;
        if (session.post).shows_another_size(&new.version.scoped.outside) {
            return None;
        }
        let store = &mut session.post.store;
        kept.fills(store, &new.version).ok()?;
        let is_away = |name: &str| {
            let mut islands = self.running.iter();
            islands.any(|of| of.name == name && of.away.is_some())
        };
        session.running.retain(|of| !is_away(&of.name));
        Some(Trial {
            session,
            version: Arc::clone(&new.version),
            clock: new.clock.clone(),
            loaded: new.loaded.clone().unwrap_or_default(),
            takes,
        })
    }

    /// The program stops here for this reason. What goes on beside the others has begun before that and nobody has seen what
    /// it sends, so a rehearsal is told of that, too, before it comes to where it stops.
    fn stops<'s>(
        &mut self,
        version: &Version<'_>,
        (apart, by): (&mut Apart<'s, '_>, &mut By<'s>),
        Halts { reason, given }: Halts,
        (from, begins, host): (u64, i128, &mut (dyn Host + '_)),
    ) -> Stopped {
        let stopped = version.stopped(reason);
        while self.is_any_away() {
            // Where one more stops, that is not the first one.
            let _ = self.welcomes(version, apart, &mut Given::default(), None, by);
        }
        self.tells_how_long(from, host);
        // Whoever has pressed it for the tick of `show` before which that is, is not left with the last picture either.
        let is_dark = self.show.is_dark_at(self.show.moment().begins, version);
        self.puts_out(is_dark, host);
        let _ = self.gives(version, *given, begins, host);
        stopped
    }

    /// The computer begins this tick of `show` so much later than it was due. Where an island leaves out ticks for that, the
    /// computer has stood still from the one of these times to the other one, or these islands have. `comes` says whether
    /// another version comes with the next tick of `main`.
    fn falls_behind(
        &mut self,
        version: &Version<'_>,
        k: u64,
        late: Duration,
        comes: bool,
    ) -> Option<(Vec<Option<String>>, [i128; 2])> {
        let from = Clock::SHOW.due(k);
        // `show` has computed its tick right before.
        let running = &self.running;
        let needs = |who: Option<&str>, times: [i128; 2]| {
            let mut its = running
                .iter()
                .filter(|of| who.is_none_or(|who| who == of.name));
            its.any(|of| of.pulse.needs(times, of.last))
        };
        if self.computer.forgets(from, needs) {
            self.keeps_up(version);
        }
        let late = i128::try_from(late.as_micros()).ok()? * MICRO;
        if late == 0 {
            return None;
        }
        let times = [from, from + late];
        Some((self.stands_still(version, times, comes)?, times))
    }

    /// Judges what has come in for this tick of `show` and lets the island take it.
    pub(super) fn takes_in(
        &mut self,
        version: &Version<'_>,
        k: u64,
        incoming: &[Incoming],
        takes: Takes<'_>,
    ) -> Vec<Judged> {
        if !incoming.is_empty() {
            let islands: Vec<_> = self.running.iter().map(Running::reads).collect();
            let room = self.post.room(&version.scoped.outside, &islands);
            self.show.has_room(room);
        }
        let show = &mut self.show;
        let judged = incoming.iter().map(|of| takes(version, show, k, of));
        judged.collect()
    }

    /// Tells who looks into the program what there is to see behind the ticks that are given next.
    fn tells_who_looks(&mut self, version: &Version<'_>, host: &mut dyn Host) {
        if !self.onlooker.is_there {
            return;
        }
        if self.onlooker.k >= self.onlooker.anew_from {
            let values = self.glances(version);
            let places = self.running.iter().filter_map(|of| of.glances.as_ref());
            let places: usize = places.map(Glances::places).sum();
            let of = &mut self.onlooker;
            of.values = values;
            of.anew_from = of.k + BETWEEN_LOOKS + (places / PLACES_A_TICK) as u64;
        }
        host.sees(self.seen(version));
    }

    /// What there is to see in the cells of all islands; where a tick of one goes on beside the others, that before it. And
    /// what the expressions give and cost as it is known by now.
    fn seen(&self, version: &Version<'_>) -> Seen {
        let mut all = Seen {
            cues: self.show.on_cues(version),
            values: Arc::clone(&self.onlooker.values),
            costs: self.onlooker.costs.clone(),
            ..Seen::default()
        };
        for island in &self.running {
            let Seen { states, heads, .. } = match &island.seen {
                Some(seen) => seen.clone(),
                None => island.is_seen(version),
            };
            all.states.extend(states);
            all.heads.extend(heads);
        }
        all
    }
}

impl Running {
    /// What there is to see in its cells.
    pub(super) fn is_seen(&self, version: &Version<'_>) -> Seen {
        let place = |node: usize| version.tree.nodes()[node].range().start;
        let states = self.cells.states().map(|mut of| {
            as_written(&mut of.state);
            let taken = of.taken.map(|(line, ticks)| {
                let (clock, begun) = (self.pulse.clock(), self.pulse.begun());
                let ago = clock.time(begun) - clock.time(begun.saturating_sub(ticks));
                (place(line), lasts(ago))
            });
            Held {
                at: place(of.node),
                state: of.state,
                time: lasts(of.time.max(0)),
                taken,
            }
        });
        let mut seen = Seen {
            states: states.collect(),
            ..Seen::default()
        };
        // Most programs have none, and those cells lie among all others.
        let timelines = &version.scoped.outside.timelines;
        if !timelines.is_empty() {
            let heads = self.cells.heads(&version.scoped);
            let heads = heads.map(|(timeline, time)| Head {
                at: place(timelines[timeline].node),
                time: time as f64 / SECOND as f64,
            });
            seen.heads.extend(heads);
        }
        seen
    }
}

impl Session {
    /// Tick `k` of `show` begins, and someone looks into the program, or nobody does.
    fn is_looked_into(&mut self, k: u64, host: &dyn Host, by: By<'_>) {
        let is_there = host.looks();
        let of = &mut self.onlooker;
        (of.k, of.is_there, of.measures) = (k, is_there, is_there && host.measures());
        if !of.measures {
            (of.costs, of.told_from) = (None, k + BETWEEN_COSTS);
            of.told_at = Some(Instant::now());
        }
        let is_due = k >= of.anew_from;
        let watching = match (is_there && host.watches(), host.mode()) {
            (false, _) => Watching::Not,
            (true, Mode::Develop | Mode::Rehearsal) => Watching::Keeps,
            (true, Mode::Show | Mode::Installation) => Watching::Reads,
        };
        self.is_watched(watching, is_due);
        self.is_measured(by);
    }

    /// From now on someone looks in this way at what the expressions give, and in this tick, if that `is_due`.
    fn is_watched(&mut self, watching: Watching, is_due: bool) {
        for island in &mut self.running {
            let lasts = island.pulse.clock().lasts(island.pulse.begun());
            let is_too_quick = island.samples || lasts * TOO_QUICK < SECOND;
            let watching = if is_too_quick {
                Watching::Not
            } else {
                watching
            };
            if !island
                .glances
                .as_ref()
                .is_some_and(|of| of.are_for(watching))
            {
                island.glances = Glances::new(watching);
            }
            island.is_looked_at = island.glances.is_some() && (island.is_looked_at || is_due);
        }
    }

    /// Someone asks what the expressions cost, or nobody does. Of each island some ticks are measured, never one that is
    /// looked at: that is computed in another way than the rest ([`super::turn`]). Of one whose tick goes on beside the others
    /// this is asked again once that has ended.
    pub(super) fn is_measured(&mut self, mut by: By<'_>) {
        let (k, is_so) = (self.onlooker.k, self.onlooker.measures);
        if !is_so {
            self.running.iter_mut().for_each(|of| of.costs = None);
            return;
        }
        if !self.is_main_away() {
            self.onlooker.is_known_there = by.tells_time();
        }
        let (timed, now) = (by.timed(), Instant::now());
        for (number, island) in (0..).zip(&mut self.running) {
            if island.away.is_some() {
                island.timed.extend(&timed);
                continue;
            }
            let costs = island.costs.get_or_insert_with(|| {
                island.is_measured_from = (k + BETWEEN_MEASURED, now + LONGEST_BETWEEN);
                Costs::new()
            });
            if !timed.is_empty() {
                costs.hears(&timed);
            }
            if costs.is_on() && costs.has_measured() {
                let any = (k + number).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
                let next = k + BETWEEN_MEASURED + any % MORE_BETWEEN;
                island.is_measured_from = (next, now + LONGEST_BETWEEN);
                costs.measures(false);
            } else if !costs.is_on() {
                let (from, at) = island.is_measured_from;
                costs.measures(k >= from || now >= at);
            }
        }
    }

    /// What the expressions cost is told anew now and then, if someone asks.
    fn gathers_costs(&mut self, version: &Version<'_>) {
        let of = &mut self.onlooker;
        let is_long_ago = of.told_at.is_none_or(|at| at.elapsed() >= LONGEST_BETWEEN);
        if !of.measures || of.k < of.told_from && !is_long_ago {
            return;
        }
        let stands = Arc::clone(of.stands.get_or_insert_with(|| version.stands()));
        let is_known_there = of.is_known_there;
        if let Some(told) = self.costs(&stands, is_known_there) {
            let of = &mut self.onlooker;
            (of.costs, of.told_from) = (Some(Arc::new(told)), of.k + BETWEEN_COSTS);
            of.told_at = Some(Instant::now());
        }
    }

    /// What all islands have cost of late; none where nothing is known yet.
    fn costs(&mut self, stands: &Arc<Stands>, is_known_there: bool) -> Option<Gathered> {
        let islands = self.running.iter_mut().filter_map(|island| {
            if island.away.is_some() {
                return island.told.clone();
            }
            let told = island.costs();
            if island.can_leave {
                island.told.clone_from(&told);
            }
            told
        });
        let islands: Vec<_> = islands.collect();
        let tick = self.main().of_a_tick() as f64;
        (!islands.is_empty()).then(|| Gathered {
            stands: Arc::clone(stands),
            tick,
            islands,
            is_known_there,
        })
    }

    /// What there is to see of the expressions of all islands.
    fn glances(&mut self, version: &Version<'_>) -> Arc<[Looked]> {
        let mut out = Vec::new();
        for (number, island) in self.running.iter_mut().enumerate() {
            let looked = match island.away {
                Some(_) => island.looked.clone(),
                None => island.looks_like(version),
            };
            if island.can_leave && island.away.is_none() {
                island.looked.clone_from(&looked);
            }
            out.extend(looked.into_iter().map(|of| (number, of)));
        }
        out.sort_by_key(|(_, of)| (of.at.start, Reverse(of.at.end)));
        // Several islands can call one operator. What an island has twice at one place of the text is a form that is
        // written out: the outer one of its parts is the one that stands there.
        out.dedup_by(|(there, more), (here, of)| {
            let is_the_same = more.at == of.at;
            if is_the_same && there != here {
                *here = *there;
                of.joins(more);
            }
            is_the_same
        });
        // Where one knows no place, but there may be some, there is nothing to say but which events came.
        out.retain(|(_, of)| of.places > 0 || !of.more || of.lacks.is_some() || of.came.is_some());
        out.into_iter().map(|(_, of)| of).collect()
    }
}

impl Running {
    /// What there is to see of its expressions, those of one node one behind the other.
    pub(super) fn looks_like(&mut self, version: &Version<'_>) -> Vec<Looked> {
        let Some(glances) = &mut self.glances else {
            return Vec::new();
        };
        let (tree, stays) = (&version.tree, &version.checked.typed.stays.of);
        let (clock, now) = (self.pulse.clock(), self.pulse.begun());
        let ago = |ticks: u64| lasts(clock.time(now) - clock.time(now.saturating_sub(ticks)));
        let given = glances.given(tree, &version.scoped, stays).into_iter();
        let looked = given.filter_map(|of| {
            let node = &tree.nodes()[of.node];
            // What stands only for something else, such as the halves of a pair that is taken apart, is nowhere in the text.
            if version.text.get(node.range()) != Some(node.written()) {
                return None;
            }
            let looked = Looked {
                at: node.range(),
                places: of.places,
                more: of.more,
                gives: of.gives,
                range: of.range,
                lacks: of.lacks.map(|(text, places)| (text.to_string(), places)),
                rests: of.rests.map(ago),
                came: of.came.map(|(came, ticks)| (came, ago(ticks))),
            };
            Some((of.node, looked))
        });
        // What a clip computes stands once in the text, however many forms read its track.
        let mut out: BTreeMap<usize, Looked> = BTreeMap::new();
        for (node, looked) in looked {
            match out.entry(*version.same.get(&node).unwrap_or(&node)) {
                Entry::Vacant(place) => _ = place.insert(looked),
                Entry::Occupied(mut of) => of.get_mut().joins(&looked),
            }
        }
        out.into_values().collect()
    }

    /// What it has cost of late; none where nothing is known yet.
    pub(super) fn costs(&self) -> Option<OfAnIsland> {
        let costs = self.costs.as_ref()?;
        costs.told(&self.name, self.of_a_tick())
    }

    /// How long the show takes from the last tick that has begun to the next one, as [`Clock::lasts`] says it.
    fn of_a_tick(&self) -> i128 {
        self.pulse.clock().lasts(self.pulse.begun())
    }
}

impl Version<'_> {
    /// Where its expressions stand in the text.
    fn stands(&self) -> Arc<Stands> {
        let nodes = self.tree.nodes();
        let at = nodes.iter().map(|node| {
            let is_there = self.text.get(node.range()) == Some(node.written());
            is_there.then(|| node.range())
        });
        let around = (0..nodes.len()).map(|node| self.tree.parent(node).map(|of| of as u32));
        let same = self
            .same
            .iter()
            .map(|(&of, &first)| (of as u32, first as u32));
        Arc::new(Stands {
            at: at.collect(),
            around: around.collect(),
            same: same.collect(),
        })
    }

    /// Tells the host that no island goes on over this restart, though some should.
    fn begins_anew(&self, why: &str, host: &mut dyn Host) {
        self.to_resume()
            .for_each(|island| host.forgets(island, why));
    }

    fn picture_outputs(&self) -> Vec<String> {
        let sinks = self.scoped.outside.sinks.iter();
        let pictures = sinks.filter(|of| of.shows.is_a_picture());
        pictures.map(|of| of.name.clone()).collect()
    }

    /// The devices of the program, of two with one name the first, and each `Bindings` with a control of MIDI.
    fn peripherals(&self) -> Vec<Peripheral> {
        let devices = self.devices().map(|(_, of)| self.peripheral(of));
        let tops = self.tree.tops().iter();
        let desks = tops.filter_map(|&top| {
            let ("Bindings", name) = declared_name(&self.tree, top)? else {
                return None;
            };
            let turns = |of: &Source| matches!(of, Source::Turns(_));
            self.binds(name).any(turns).then(|| Peripheral {
                name: name.to_string(),
                kind: "Bindings",
                options: BTreeMap::new(),
                is_set_up: true,
                fields: Vec::new(),
                goes_by_the_clock: false,
                has_a_wall_time: false,
            })
        });
        devices.chain(desks).collect()
    }

    /// What the entries of the `Bindings` of this name listen to.
    pub(crate) fn binds(&self, name: &str) -> impl Iterator<Item = &Source> {
        let is_it = |&&top: &&usize| declared_name(&self.tree, top) == Some(("Bindings", name));
        let entries = self.tree.tops().iter().find(is_it);
        let entries = entries.map_or(&[][..], |&top| self.tree.children(top));
        let binds = self.scoped.outside.sources.board.binds.iter();
        let here = binds.filter(|bind| entries.contains(&bind.node));
        here.map(|bind| &bind.source)
    }

    fn peripheral(&self, of: &Declaration) -> Peripheral {
        let takes = of.file.as_ref().filter(|_| of.kind.ports == Ports::Lines);
        let record = takes.and_then(|entry| match entry.declared {
            Declared::Named(record) => Some(&self.scoped.types[record]),
            _ => None,
        });
        let is_a_wall_time = |of: &Declared| *of == Declared::Civil(Civil::WallTime);
        let is_without_a_time = |role: &Role| match role {
            Role::Look {
                look: Look::Texture,
                of: Some(source),
                args,
                on: None,
                ..
            } => args.is_empty() && self.scoped.outside.sources.devices[*source].node == of.node,
            _ => false,
        };
        Peripheral {
            goes_by_the_clock: self.scoped.roles.iter().any(is_without_a_time),
            name: of.name.clone(),
            kind: of.kind.name,
            options: of.opening(&self.tree),
            is_set_up: of.is_set_up(),
            fields: record.map_or_else(Vec::new, |of| of.names.parts.clone()),
            has_a_wall_time: record.is_some_and(|of| match &of.parts {
                Parts::Record(types) => types.iter().any(is_a_wall_time),
                _ => false,
            }),
        }
    }

    /// The sources from files, but for those that go on from the version before (DEVICE-53).
    fn sources(&self, before: Option<&Version<'_>>) -> Vec<Peripheral> {
        let stay = before.map(|before| device::stay([before.side(), self.side()]));
        let goes_on = |number: usize| stay.as_ref().is_some_and(|stay| stay[number].is_some());
        let sources = self
            .devices()
            .filter(|&(number, of)| of.is_a_source() && !goes_on(number));
        sources.map(|(_, of)| self.peripheral(of)).collect()
    }

    /// The sources from files, each with the line of its declaration.
    pub(crate) fn sources_and_lines(&self) -> Vec<(u32, Peripheral)> {
        let sources = self.devices().filter(|(_, of)| of.is_a_source());
        let line = |of: &Declaration| self.tree.nodes()[of.node].line;
        sources
            .map(|(_, of)| (line(of), self.peripheral(of)))
            .collect()
    }

    /// What goes out to devices with a tick of `show` at a time, in a run that has begun at another one.
    fn goes_out(&self, out: Out, begins: i128, at: i128) -> GoesOut {
        let Out {
            told,
            ticked,
            mut heard,
            sampled,
            took: _,
        } = out;
        let sampled = sampled.into_iter().filter_map(|of| of.told(begins, at));
        heard.iter_mut().for_each(|(_, tick)| tick.at -= begins);
        GoesOut {
            heard,
            sampled: sampled.collect(),
            sent: self.sent(told, begins),
            computed: self.computed(ticked),
        }
    }

    /// What was sent to devices that take messages, each with the name of its device.
    fn sent(&self, told: Vec<Told>, begins: i128) -> Vec<Sent> {
        let sent = told.into_iter().filter_map(|mut of| {
            as_written(&mut of.message);
            Some(Sent {
                device: self.takes_messages(of.sink)?.to_string(),
                island: of.island,
                // What was still to compute from before the begin goes with it.
                begins: play::lasts((of.begins - begins).max(0)),
                at: play::lasts((of.leaves - begins).max(0)),
                wall_clock: of.wall_clock,
                message: of.message,
            })
        });
        sent.collect()
    }

    /// The ticks of the islands, each with the names of the devices for which a value was missing.
    fn computed(&self, ticked: Vec<Ticked>) -> Vec<Computed> {
        let computed = ticked.into_iter().map(|of| {
            let lacks = of
                .lacks
                .iter()
                .filter_map(|&sink| self.takes_messages(sink));
            Computed {
                lacks: lacks.map(str::to_string).collect(),
                island: of.island,
            }
        });
        computed.collect()
    }

    /// The name of the device that takes the messages of this one of [`Outside::sinks`](crate::port::Outside); none
    /// where it takes something else.
    fn takes_messages(&self, sink: usize) -> Option<&str> {
        let outside = &self.scoped.outside;
        match outside.sinks[sink].shows {
            Shows::Messages(device) => Some(&outside.sources.devices[device].name),
            _ => None,
        }
    }

    /// The microphones whose samples the program reads, each with the output that brings them.
    fn microphones(&self) -> impl Iterator<Item = (usize, &Declaration)> {
        let reads = &self.scoped.outside.reads;
        self.devices().filter_map(move |(_, of)| {
            let output = of.brings(device::SAMPLES)?;
            let is_read = reads.iter().any(|read| read.output == Some(output));
            is_read.then_some((output, of))
        })
    }

    /// The devices, each with its number, of two with one name the first.
    fn devices(&self) -> impl Iterator<Item = (usize, &Declaration)> {
        let sources = &self.scoped.outside.sources;
        let is_first =
            |of: &Declaration| sources.device(&of.name).is_some_and(|d| d.node == of.node);
        let devices = sources.devices.iter().enumerate();
        devices.filter(move |(_, of)| is_first(of))
    }
}

impl Session {
    /// Where the channels of each device with lamps stand at this time, by its name.
    fn lights<'n>(&mut self, version: &'n Version<'_>, now: i128) -> Vec<(&'n str, Levels)> {
        let outside = &version.scoped.outside;
        let with_lamps = version
            .devices()
            .filter(|(_, of)| of.kind.ports == Ports::Lamps);
        let levels = with_lamps.map(|(number, of)| {
            let levels = self.lights.levels(now, &version.tree, outside, number);
            (of.name.as_str(), levels)
        });
        levels.collect()
    }

    /// Tells the host what there is to see behind the ticks of `main` that are given next, and what has happened by itself
    /// since the ones before.
    fn tells_with_main(&mut self, version: &Version<'_>, host: &mut dyn Host) {
        self.tells_who_looks(version, host);
        let mut moved = self.show.moved_by_itself(version);
        moved.iter_mut().for_each(|(_, value)| as_written(value));
        if !moved.is_empty() {
            host.moves(moved);
        }
        let dropped = self.show.dropped(version);
        if !dropped.is_empty() {
            host.drops(dropped);
        }
    }

    /// Tells the host which sources these ticks have asked for something while nothing stood in them, and what has come too
    /// late, in a run that has begun with this tick of `show`.
    fn tells_of_media(&mut self, version: &Version<'_>, from: u64, host: &mut dyn Host) {
        let devices = &version.scoped.outside.sources.devices;
        let mut asked: Vec<_> = self.post.asked.get_mut().unwrap().drain().collect();
        asked.sort_unstable();
        host.uses(asked.iter().map(|&of| devices[of].name.as_str()).collect());
        for (k, of, late) in self.post.stands.get_mut().unwrap().told() {
            let line = format!("{} {}", devices[of].name, late.line());
            host.lacks(k.saturating_sub(from), &line);
        }
    }

    /// Asks the host what the microphones have heard for the ticks that begin before the second of these times, in a run
    /// that has begun at the first one (DEVICE-20); not those of these names, which it has yet to open.
    fn listens(
        &mut self,
        version: &Version<'_>,
        [begins, end]: [i128; 2],
        anew: &HashSet<String>,
        host: &mut dyn Host,
    ) {
        let heard = &mut self.post.microphones;
        heard.forgets();
        let microphones = version.microphones();
        for (output, of) in microphones.filter(|(_, of)| !anew.contains(&of.name)) {
            for island in self.running.iter().filter(|island| island.samples) {
                let (clock, first) = (island.pulse.clock(), island.pulse.begun());
                let Ok(rate) = u32::try_from(clock.rate) else {
                    continue;
                };
                let mut next = first;
                while clock.due(next) < end {
                    next += clock.block() - next % clock.block();
                }
                // What a block computes that is longer than all sense is no reason to fill the memory.
                let count = (next - first).min(LONGEST * u64::from(rate)) as usize;
                let ticks = Stretch {
                    at: clock.time(first) - begins,
                    rate,
                    count,
                    block: clock.block() as usize,
                };
                if count > 0
                    && let Some(samples) = host.hears(&of.name, ticks)
                {
                    heard.takes(island.owner, output, first, samples);
                }
            }
        }
    }

    /// Computes all these ticks, and gives those of `main` and what they all send to devices.
    pub(super) fn computed<'s>(
        &mut self,
        version: &Version<'_>,
        until: Until,
        by: &mut By<'s>,
        mut together: Option<Around<'_, 's, '_>>,
    ) -> Result<Given, Halts> {
        let mut given = Given::to_go_out();
        let (Until::Due(end) | Until::Begins(end)) = until;
        loop {
            let apart = together.as_mut().and_then(|around| around.apart.as_mut());
            if let Some(apart) = apart
                && let Err(reason) = self.welcomes(version, apart, &mut given, Some(end), by)
            {
                return Err(Halts::new(reason, given));
            }
            let next = match until {
                Until::Due(_) => self.next_before(Some(end)),
                Until::Begins(_) => self.next_before(None).filter(|of| of.begins < end),
            };
            let Some(now) = next else {
                return Ok(given);
            };
            if let Some(around) = together.as_mut()
                && let (Some(apart), Some(tries)) = (&mut around.apart, &mut around.tries)
                && self.could_let_main_go(now)
                && let Some(trial) = tries(self)
            {
                self.has_main_go();
                apart.tries(trial);
            }
            let together = together.as_mut().map(|around| Together {
                hands: around.hands,
                version: Lent::Shared(Arc::clone(around.version)),
                apart: around.apart.as_deref_mut(),
            });
            let computed = self.compute(version, now, &mut given, by, together);
            if let Err(halt) = computed {
                return Err(Halts::new(halt.reason, given));
            }
            self.forget(Some(SLOWEST));
        }
    }

    /// Waits for each tick that computes beside the others, takes its island back and tells what it has given
    /// (`tells_between`).
    fn takes_all_back<'s>(
        &mut self,
        version: &Version<'_>,
        (apart, by): (&mut Apart<'s, '_>, &mut By<'s>),
        (from, times): (u64, [i128; 2]),
        (host, kept, watch, held): (&mut (dyn Host + '_), &mut Kept, &mut Watch, &mut GoesOut),
    ) -> Result<ControlFlow<i128>, Stopped> {
        if !self.is_any_away() {
            return Ok(ControlFlow::Continue(()));
        }
        let mut given = Given::to_go_out();
        while self.is_any_away() {
            if let Err(reason) = self.welcomes(version, apart, &mut given, None, by) {
                let halts = Halts::new(reason, given);
                return Err(self.stops(version, (apart, by), halts, (from, times[0], host)));
            }
        }
        Ok(self.tells_between(version, given, (from, times), (host, kept, watch, held)))
    }

    /// Gives the host these ticks of `main`, in a run that has begun at this time.
    fn gives(
        &mut self,
        version: &Version<'_>,
        given: Given,
        begins: i128,
        host: &mut dyn Host,
    ) -> ControlFlow<i128> {
        if !given.ticks.is_empty() {
            self.tells_with_main(version, host);
        }
        let mut ticks = given.ticks.into_iter().zip(given.lie);
        ticks.try_for_each(|of| gives(of, begins, host))
    }

    /// Tells what ticks have given and saved that no tick of `show` waits for, before the second of these times in a run that
    /// has begun at the first one, with this tick of `show`. What they have sent is held, to go out with what comes behind it.
    fn tells_between(
        &mut self,
        version: &Version<'_>,
        mut given: Given,
        (from, [begins, at]): (u64, [i128; 2]),
        (host, kept, watch, held): (&mut (dyn Host + '_), &mut Kept, &mut Watch, &mut GoesOut),
    ) -> ControlFlow<i128> {
        self.tells_how_long(from, host);
        let files = kept.takes(&version.scoped.outside.stored, &mut self.post.store);
        if !files.is_empty() {
            host.keeps(files);
        }
        let mut out = given.out.take().unwrap_or_default();
        self.puts_out(self.show.is_dark(), host);
        let goes_on = self.gives(version, given, begins, host);
        self.tells_of_media(version, from, host);
        self.took(version, &mut out, watch);
        held.joins(version.goes_out(out, begins, at));
        goes_on
    }
}
