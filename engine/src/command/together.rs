//! The show of a program on several computers ([`crate::together`]): what its run asks the outside for, the leader writes
//! down for the others, and a follower reads it there. All else goes to the [`Stage`] of the computer itself.
//!
//! What comes in with a tick of `show` at the leader is for the tick [`AHEAD`] of it, there as at the followers, so that it
//! has time to reach them. What comes in before the show begins is for the first tick.
//!
//! Another version takes its place at a tick that the leader says once each follower has read it, or after
//! [`READY`] without those that have not.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::ops::ControlFlow;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{CONFIRM, Changed, Goes, Stage, State, Told};
use crate::disk::media::is_one as is_a_medium;
use crate::dmx::Levels;
use crate::kept::File;
use crate::kernel::Device;
use crate::light::Falls;
use crate::media::{Played, Samples, Stretch};
use crate::medium::{Inside, Medium, Onto, Placed};
use crate::mode::Mode;
use crate::osc::Message;
use crate::play::{
    self, Change, Computed, Contents, Host, Incoming, Looks, New, Peripheral, Seen, Sent, Snapshot,
    Unreadable,
};
use crate::together::{AHEAD, Item, Joined, Log, Next, Programme, Together};
use crate::typeface::Face;
use crate::{Finding, Outcome, Place, Program, Tick, Value};

/// How long a version waits for followers that have not read it yet.
const READY: Duration = Duration::from_secs(2);

/// After how long a follower says that nothing comes from the leader.
const MISSED: Duration = Duration::from_secs(1);

/// For how long a file may be another one than at the leader before a follower says so: one saves it at one computer after
/// the other.
const ANOTHER: Duration = Duration::from_secs(1);

/// After how long a line that has gone to the leader should have come back from there with all that comes in.
const BACK: Duration = Duration::from_secs(6);

/// How long a follower that waits looks at nothing else.
const LOOKS: Duration = Duration::from_millis(50);

/// What the followers are called where there is something to tell of them.
const FOLLOWERS: &str = "followers";

/// Plays the program on this stage, together with others where its project says so. The other versions of the program that a
/// leader has for a follower go to `versions`; `own` is what comes instead at this computer.
pub(super) fn play(
    program: &Program<'_>,
    device: Option<&mut (dyn Device + 'static)>,
    stage: &mut Stage<'_, '_, '_, '_>,
    (versions, own): (Sender<Changed>, Option<&Receiver<Changed>>),
) -> Outcome {
    match stage.project.together().cloned() {
        None => play::play(program, device, stage),
        Some(Together::Leads(leader)) => {
            let log = leader.begins();
            let begins = Programme::of(stage.project, program.size, stage.performance.confirm);
            let mut leads = Leads {
                stage,
                log: Arc::clone(&log),
                queue: BTreeMap::new(),
                now: 0,
                ends: 0,
                loaded: Vec::new(),
                versions: 0,
                swap: None,
                stale: Stale::default(),
                followers: 0,
                leaves_out: HashSet::new(),
            };
            leads.writes(&Item::Begins(begins));
            let outcome = play::play(program, device, &mut leads);
            leads.writes(&Item::Ends(leads.ends));
            log.is_over();
            outcome
        }
        Some(Together::Follows(joined)) => {
            // The clock of the leader counts, and comes from there.
            stage.clock.goes = Goes::Alone;
            let mut follows = Follows {
                stage,
                joined: joined.clone(),
                versions,
                own,
                ticks: VecDeque::new(),
                now: 0,
                is_read: false,
                resumed: Duration::ZERO,
                ends: None,
                come: VecDeque::new(),
                has: 0,
                swap: None,
                took: None,
                stale: Stale::default(),
                here: HashMap::new(),
                coming: HashMap::new(),
                there: HashMap::new(),
                others: HashMap::new(),
                handed: VecDeque::new(),
                is_gone: false,
                is_left: false,
            };
            let outcome = play::play(program, device, &mut follows);
            joined.leaves();
            outcome
        }
    }
}

/// What still comes of devices that a swap has opened anew counts no more: it is from the ones before.
#[derive(Default)]
struct Stale {
    /// The devices of the version that performs.
    devices: Vec<Peripheral>,
    /// The sources that the last version which was on its way reads anew.
    read: HashSet<String>,
    names: HashSet<String>,
    /// The last tick of `show` with which something of them can come.
    until: u64,
}

impl Stale {
    /// These sources are read for a version to come.
    fn loads(&mut self, sources: &[Peripheral]) {
        self.read = sources.iter().map(|of| of.name.clone()).collect();
    }

    /// The version with these devices performs from this tick of `show` on.
    fn opens(&mut self, devices: &[Peripheral], now: u64) {
        let is_same = |old: &Peripheral| {
            let mut now = devices.iter();
            now.any(|of| of.name == old.name && of.kind == old.kind && of.options == old.options)
        };
        let before = self.devices.iter().filter(|old| !is_same(old));
        let mut names: HashSet<String> = before.map(|old| old.name.clone()).collect();
        if !self.devices.is_empty() {
            names.extend(self.read.drain());
        }
        if now <= self.until {
            names.extend(self.names.drain());
        }
        (self.names, self.until) = (names, now + AHEAD);
        self.devices = devices.to_vec();
    }

    /// What comes in with this tick without that.
    fn without(&self, mut come: Vec<Incoming>, now: u64) -> Vec<Incoming> {
        if now <= self.until {
            come.retain(|of| device_of(of).is_none_or(|name| !self.names.contains(name)));
        }
        come
    }
}

/// The device from which something comes in.
fn device_of(of: &Incoming) -> Option<&str> {
    match of {
        Incoming::Line(_) | Incoming::Clock(_) => None,
        Incoming::Message(name, _)
        | Incoming::Words(name, _)
        | Incoming::Says(name, _)
        | Incoming::Turns(name, ..)
        | Incoming::Held(name, _)
        | Incoming::Gone(name)
        | Incoming::Back(name)
        | Incoming::Picture(name, _)
        | Incoming::File(name, _)
        | Incoming::Medium(name, _) => Some(name),
    }
}

/// These go to the stage as they are.
macro_rules! goes_to_the_stage {
    ($($name:ident($($of:ident: $kind:ty),*) $(-> $gives:ty)?;)*) => {$(
        fn $name(&mut self $(, $of: $kind)*) $(-> $gives)? {
            self.stage.$name($($of),*)
        }
    )*};
}

/// The same of what both computers tell their own stage.
macro_rules! is_told_the_stage {
    () => {
        goes_to_the_stage! {
            begins(findings: &[Finding]);
            stays_with(text: &str, change: Change<'_>, findings: &[Finding]);
            forgets(island: &str, why: &str);
            shows_at(outputs: &[String]);
            uses(sources: Vec<&str>);
            lacks(k: u64, line: &str);
            judged(k: u64, of: &Incoming, line: &str, judged: Result<(), &'static str>);
            passes_by(device: &str, message: &Message);
            moves(faders: Vec<(&str, Value)>);
            puts_out(is_dark: bool);
            drops(expressions: Vec<Place>);
            leaves_out(device: &str, line: &str);
            sees(seen: Seen);
            lies(at: Duration, next: Duration);
            waits(until: Duration);
            gives(tick: Tick) -> ControlFlow<()>;
            looks_at_it() -> Option<Looks>;
        }

        fn mode(&self) -> Mode {
            self.stage.mode()
        }

        fn font(&self) -> Option<Face> {
            self.stage.font()
        }

        fn confirms(&self) -> bool {
            self.stage.confirms()
        }

        fn wants(&self) -> Option<usize> {
            self.stage.wants()
        }

        fn looks(&self) -> bool {
            self.stage.looks()
        }

        fn watches(&self) -> bool {
            self.stage.watches()
        }

        fn measures(&self) -> bool {
            self.stage.measures()
        }
    };
}

/// The tick of `show` in which this time of the run lies; it was rounded a little.
fn of_show(time: Duration) -> u64 {
    let units = (time + Duration::from_micros(1)).as_nanos() * 120 / 1_000_000_000;
    units.try_into().unwrap_or(u64::MAX)
}

/// The first tick of `show` from this one on in which a tick of `main` begins, where two of them lie so.
fn of_main_from(k: u64, [last, next]: [Duration; 2]) -> u64 {
    let (every, mut at) = (next - last, next);
    while of_show(at) < k {
        at += every.max(Duration::from_millis(1));
    }
    of_show(at)
}

struct Leads<'l, 's, 'k, 'g, 'h> {
    stage: &'l mut Stage<'s, 'k, 'g, 'h>,
    log: Arc<Log>,
    /// What comes in with the ticks of `show` that are still to begin.
    queue: BTreeMap<u64, Vec<Incoming>>,
    /// The tick of `show` that is computed, and the first that is not.
    now: u64,
    ends: u64,
    /// What stands in the files that the next version reads.
    loaded: Vec<Incoming>,
    /// How many versions there have been after the first.
    versions: u64,
    /// Since when all is read of the one that waits, and before which tick it takes its place, once that is said.
    swap: Option<(Instant, Option<u64>)>,
    stale: Stale,
    /// How many followers there were at the last look.
    followers: usize,
    /// The cameras and microphones of which it was told that the others do not have what comes from them.
    leaves_out: HashSet<String>,
}

impl Leads<'_, '_, '_, '_, '_> {
    fn writes(&mut self, item: &Item) {
        if let Err(why) = self.log.tells(item) {
            // Without it the others would compute another show.
            self.log.is_over();
            self.tells_of_followers(State::Gone(why.to_string()));
        }
    }

    fn tells_of_followers(&mut self, state: State) {
        let name = FOLLOWERS.to_string();
        let _ = self.stage.tell(Told::Device { name, state });
    }

    /// Tells once that this does not go over the network.
    fn leaves_out_of_it(&mut self, device: &str, message: &str) {
        if self.leaves_out.insert(device.to_string()) {
            let _ = self.stage.tell(Told::Missed {
                device: device.to_string(),
                message: message.to_string(),
                reason: "the computers that follow do not get this".to_string(),
            });
        }
    }

    /// The same without what does not go over the network.
    fn sent(&mut self, come: &[Incoming]) -> Vec<Incoming> {
        let mut sent = Vec::with_capacity(come.len());
        for of in come {
            match of {
                Incoming::Picture(name, _) => self.leaves_out_of_it(name, "its pictures"),
                of => sent.push(of.clone()),
            }
        }
        sent
    }
}

impl Host for Leads<'_, '_, '_, '_, '_> {
    is_told_the_stage!();

    goes_to_the_stage! {
        finds(stored: &str, file: &str, line: Option<(usize, &str)>);
        leaves(stored: &str, file: &str);
        cannot_take(file: &str, why: &str);
        goes_on(islands: &[String], at: Duration);
        snaps(snapshot: Option<Snapshot>);
        notes(tick: Vec<u8>);
        stands(is_the_first_time: bool);
        keeps(files: Vec<File>);
        reads(source: &str, contents: &Contents, read: Result<(), Unreadable>);
        falls_back(lamps: Vec<Falls>);
        shines(lamps: Vec<Falls>, lights: &[(&str, Levels)]);
        sounds(output: &str, tick: Played);
        samples(output: &str, samples: Samples);
        sends(sent: Vec<Sent>);
        computes(ticks: Vec<Computed>);
    }

    fn keeps_snapshots(&self) -> bool {
        self.stage.keeps_snapshots()
    }

    fn goes_on_beside(&self) -> bool {
        true
    }

    fn waits_for_no_tick(&self) -> bool {
        false
    }

    fn kept(&mut self) -> Vec<File> {
        let kept = self.stage.kept();
        self.writes(&Item::Kept(kept.clone()));
        kept
    }

    fn snapshot(&mut self) -> Option<Result<Snapshot, String>> {
        let left = self.stage.snapshot();
        self.writes(&Item::Left(left.clone()));
        left
    }

    fn loads(&mut self, sources: &[Peripheral]) {
        self.stale.loads(sources);
        self.stage.loads(sources);
    }

    fn loaded(&mut self, waits: bool) -> Option<Vec<Incoming>> {
        let loaded = self.stage.loaded(waits);
        if waits {
            let loaded = loaded.clone().unwrap_or_default();
            self.writes(&Item::Loaded(loaded));
        } else if let Some(loaded) = &loaded {
            self.loaded.clone_from(loaded);
        }
        loaded
    }

    fn hears(&mut self, microphone: &str, ticks: Stretch) -> Option<Vec<[f32; 2]>> {
        self.leaves_out_of_it(microphone, "what it hears");
        self.stage.hears(microphone, ticks)
    }

    fn opens(&mut self, devices: &[Peripheral]) {
        self.stale.opens(devices, self.now);
        self.stage.opens(devices);
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.now = k;
        // The followers have it only once what the first tick still waits for is over.
        if k == 1 {
            self.log.has_begun(self.stage.begun?);
        }
        if k > 0 {
            self.stage.ahead = AHEAD;
        }
        let at = k + self.stage.ahead;
        if self.swap.is_some_and(|(_, swaps)| swaps == Some(at)) {
            // The version before may have had no use for the last line that has set the wall clock.
            self.stage.clock.says_it_again();
        }
        let mut come = self.stage.comes_in(k)?;
        self.ends = k + 1;
        come.extend(self.log.lines().into_iter().map(Incoming::Line));
        let sent = self.sent(&come);
        self.queue.insert(at, come);
        if k == 0 {
            self.writes(&Item::Tick(sent));
            for _ in 0..AHEAD {
                self.writes(&Item::Tick(Vec::new()));
            }
        } else {
            self.writes(&Item::Tick(sent));
        }
        let now = self.queue.remove(&k).unwrap_or_default();
        let followers = self.log.followers();
        if followers != self.followers {
            self.followers = followers;
            self.tells_of_followers(match followers {
                0 => State::Gone("no computer follows".to_string()),
                1 => State::Open("1 computer follows".to_string()),
                many => State::Open(format!("{many} computers follow")),
            });
        }
        Some(self.stale.without(now, k))
    }

    fn changes(&mut self) -> Option<New> {
        let new = self.stage.changes()?;
        if let Some((project, confirm, _)) = &self.stage.coming {
            let version = Programme {
                mode: self.stage.mode(),
                ..Programme::of(project, self.stage.performance.size, *confirm)
            };
            self.versions += 1;
            self.swap = None;
            self.writes(&Item::Version(version));
        }
        Some(new)
    }

    fn takes_its_place(&mut self, k: u64) -> bool {
        let (since, at) = *self.swap.get_or_insert_with(|| (Instant::now(), None));
        if let Some(at) = at {
            return k >= at;
        }
        if self.log.all_have(self.versions) || since.elapsed() > READY {
            // The followers know it before they have what comes in with the tick before.
            let at = of_main_from(k + AHEAD + 2, self.stage.lies);
            self.swap = Some((since, Some(at)));
            let loaded = std::mem::take(&mut self.loaded);
            let loaded = self.sent(&loaded);
            self.writes(&Item::Swaps(at, loaded));
        }
        false
    }

    fn changed(&mut self, change: Change<'_>, findings: &[Finding]) {
        if let Some((_, Some(_))) = self.swap.take() {
            self.writes(&Item::Took(matches!(change, Change::Swapped { .. })));
        }
        self.stage.changed(change, findings);
    }
}

/// A picture, a film, a sound or a font of this computer: what the source of this name shows here. None before it is read, or
/// where it cannot be.
#[derive(Clone, Debug, Default)]
struct Here(Arc<Mutex<Option<Medium>>>);

impl Here {
    fn get(&self) -> Option<Medium> {
        let medium = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        medium.clone()
    }

    fn takes(&self, medium: Option<Medium>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = medium;
    }
}

/// What stands in a file here, of which the leader says when the show has it: it may be read here only later.
#[derive(Debug)]
struct Lies(Here);

impl Lies {
    fn is<T>(&self, asks: impl FnOnce(&dyn Inside) -> T) -> Option<T> {
        Some(asks(&**self.0.get()?.inside()?))
    }
}

impl Inside for Lies {
    fn stands(&self, number: usize, onto: Onto, every: u64) -> Option<usize> {
        self.is(|of| of.stands(number, onto, every))?
    }

    fn sample(&self, number: u64, rate: u32, loops: bool) -> Option<[f32; 2]> {
        self.is(|of| of.sample(number, rate, loops))?
    }

    fn first_number(&self, number: usize) -> usize {
        self.is(|of| of.first_number(number)).unwrap_or(number)
    }

    fn ticks(&self) {
        self.is(|of| of.ticks());
    }

    fn placed(&self, number: usize, onto: Onto) -> Option<Arc<Placed>> {
        self.is(|of| of.placed(number, onto))?
    }

    fn size_of(&self, number: usize) -> Option<[u32; 2]> {
        self.is(|of| of.size_of(number))?
    }

    fn unreadable(&self) -> Vec<(usize, String)> {
        self.is(|of| of.unreadable()).unwrap_or_default()
    }

    fn now(&self) -> Option<Arc<dyn Inside>> {
        self.0.get()?.inside().cloned()
    }
}

/// A version that takes its place.
struct Swap {
    /// Its number, counted as `has`.
    version: u64,
    /// The tick of `show` before which it does.
    at: u64,
    /// What stands in its files.
    loaded: Vec<Incoming>,
}

struct Follows<'l, 's, 'k, 'g, 'h> {
    stage: &'l mut Stage<'s, 'k, 'g, 'h>,
    joined: Joined,
    /// Where the stage finds the versions of the program.
    versions: Sender<Changed>,
    /// What someone at this computer wants of the versions.
    own: Option<&'l Receiver<Changed>>,
    /// What comes in with the next ticks of `show`.
    ticks: VecDeque<Vec<Incoming>>,
    now: u64,
    /// Whether the files of the version that is on its way are read here.
    is_read: bool,
    /// The show time with which the run began.
    resumed: Duration,
    /// The tick of `show` before which the show ends.
    ends: Option<u64>,
    /// The versions that have come and that nobody has read yet, and how many came before them.
    come: VecDeque<Programme>,
    has: u64,
    /// The one that is about to take its place, and whether the last such one did.
    swap: Option<Swap>,
    took: Option<bool>,
    stale: Stale,
    /// What lies here, by the names of the sources, and what the version on its way reads anew.
    here: HashMap<String, Here>,
    coming: HashMap<String, Here>,
    /// What the leader has of them.
    there: HashMap<String, Medium>,
    /// Those of them that are other ones here, since when, and whether that was told.
    others: HashMap<String, (Instant, bool)>,
    /// The lines that have gone to the leader and have not come back yet, each with when it went.
    handed: VecDeque<(Instant, String)>,
    /// Whether it was told that nothing comes from the leader.
    is_gone: bool,
    /// Whether whoever sits here has ended it.
    is_left: bool,
}

impl Follows<'_, '_, '_, '_, '_> {
    fn fails(&mut self, why: &str) {
        self.joined.loses(why);
        let why = format!("{}: {why}", self.joined.address());
        self.stage.failed.get_or_insert(why);
    }

    fn tells(&mut self, state: State) {
        let name = self.joined.address().to_string();
        let _ = self.stage.tell(Told::Device { name, state });
    }

    /// Whether whoever sits here still wants to see it. What they say, all computers take.
    fn goes_on_here(&mut self) -> bool {
        match self.stage.lines_until(Instant::now()) {
            Some(lines) => {
                self.takes_from_here(lines);
            }
            None => self.is_left = true,
        }
        !self.is_left && self.stage.failed.is_none()
    }

    fn refuses(&mut self, line: String, reason: &str) {
        let reason = reason.to_string();
        let _ = self.stage.tell(Told::Refused { line, reason });
    }

    /// Looks at what someone here has said and nobody has answered, and at the files that are not those of the leader.
    fn looks_around(&mut self) {
        let own = self.own.into_iter().flat_map(Receiver::try_iter);
        let confirms = own.filter(|of| matches!(of, Changed::Confirm(_)));
        for _ in 0..confirms.count() {
            self.refuses(CONFIRM.to_string(), "that is said at the leader");
        }
        while let Some((_, line)) = self.handed.pop_front_if(|(at, _)| at.elapsed() > BACK) {
            self.refuses(line, "nobody knows whether the leader has it");
        }
        let mut told = Vec::new();
        for (name, (since, is_told)) in &mut self.others {
            if !*is_told && since.elapsed() > ANOTHER {
                *is_told = true;
                told.push(name.clone());
            }
        }
        for name in told {
            let state = State::Gone("the file here is another one than at the leader".to_string());
            let _ = self.stage.tell(Told::Device { name, state });
        }
    }

    /// The next item, however long that takes; none once there is no more.
    fn next(&mut self) -> Option<Item> {
        if self.is_left {
            return None;
        }
        let since = Instant::now();
        loop {
            match self.joined.next(LOOKS) {
                Next::Item(item) => {
                    if std::mem::take(&mut self.is_gone) {
                        self.tells(State::Open("the show goes on".to_string()));
                    }
                    return Some(item);
                }
                Next::Over(why) => {
                    self.fails(&why);
                    return None;
                }
                Next::Nothing => {
                    if since.elapsed() > MISSED && !std::mem::replace(&mut self.is_gone, true) {
                        let why = self.joined.is_gone();
                        self.tells(State::Gone(why.unwrap_or("nothing comes".to_string())));
                    }
                }
            }
            if !self.goes_on_here() {
                return None;
            }
        }
    }

    /// The next answer to what the run asks for before the show begins: the leader's run has asked for the same.
    fn answer<T>(&mut self, is_it: impl FnOnce(Item) -> Option<T>) -> Option<T> {
        let answer = self.next().map(is_it)?;
        if answer.is_none() {
            self.fails("the show does not begin here as it does there");
        }
        answer
    }

    /// What has come in here: pictures and sounds go to those that the leader has. Gives the fonts and figures that the program
    /// has already and that are the same as there only now: it holds the letters and the triangles itself.
    fn takes_from_here(&mut self, come: Vec<Incoming>) -> Vec<Incoming> {
        let mut held = Vec::new();
        for of in come {
            match of {
                Incoming::Medium(name, medium) => {
                    let lies = self.here.entry(name.clone()).or_default().clone();
                    lies.takes(medium.clone());
                    let Some(there) = self.there.get(&name).cloned() else {
                        continue;
                    };
                    let is_the_same = self.is_the_same(&name, medium.as_ref(), &there);
                    let Some(here) = medium.filter(|_| is_the_same) else {
                        continue;
                    };
                    if here.face().is_some() || here.inside_a_model().is_some() {
                        let own = with_what_is_here(there, lies, Some(here), true);
                        held.push(Incoming::Medium(name, Some(own)));
                    }
                }
                // What the window of this computer says, all of them take.
                Incoming::Line(line) => match self.joined.hands_on(&line) {
                    Ok(()) => self.handed.push_back((Instant::now(), line)),
                    Err(why) => self.refuses(line, why),
                },
                _ => {}
            }
        }
        held
    }

    /// Whether a file here is the one that the leader has. Where it is another one that is told, and where it was one, too.
    fn is_the_same(&mut self, name: &str, here: Option<&Medium>, there: &Medium) -> bool {
        let is_another = here.is_some_and(|here| !here.is_like(there));
        if is_another {
            let since = (Instant::now(), false);
            self.others.entry(name.to_string()).or_insert(since);
        } else if let Some((_, true)) = self.others.remove(name)
            && here.is_some()
        {
            let (name, state) = (name.to_string(), "the same file as at the leader");
            let state = State::Open(state.to_string());
            let _ = self.stage.tell(Told::Device { name, state });
        }
        here.is_some() && !is_another
    }

    /// What the leader has sent, with the pictures and sounds of this computer: those that the program has, or the ones that
    /// its next version reads.
    fn with_what_lies_here(&mut self, mut come: Vec<Incoming>, is_next: bool) -> Vec<Incoming> {
        for of in &mut come {
            let Incoming::Medium(name, medium) = of else {
                continue;
            };
            let Some(there) = medium.take() else {
                self.there.remove(name);
                self.others.remove(name);
                continue;
            };
            let all = match is_next {
                true => &mut self.coming,
                false => &mut self.here,
            };
            let lies = all.entry(name.clone()).or_default().clone();
            let here = lies.get();
            let name = name.clone();
            self.there.insert(name.clone(), there.clone());
            let is_the_same = self.is_the_same(&name, here.as_ref(), &there);
            *medium = Some(with_what_is_here(there, lies, here, is_the_same));
        }
        come
    }
}

/// A medium of the leader with the pictures, the sound and the letters of this computer. A figure is the one that lies here
/// only where that is the same, and else goes on as the leader has it.
fn with_what_is_here(there: Medium, lies: Here, here: Option<Medium>, is_the_same: bool) -> Medium {
    if there.inside_a_model().is_none() {
        let face = here.and_then(|here| here.face().cloned());
        return there.with_inside(Arc::new(Lies(lies)), face);
    }
    match here.filter(|_| is_the_same) {
        Some(here) => there.with_figure_of(&here),
        None => there,
    }
}

/// Why a follower cannot go on with the others.
const STAYS: &str = "this computer could not go over to the new version with the others";

/// Those of them whose files are read here, too.
fn media(devices: &[Peripheral]) -> Vec<Peripheral> {
    let media = devices.iter().filter(|of| is_a_medium(of.kind));
    media.cloned().collect()
}

/// What only one computer does, such as light, sound and what is written, a follower does not do.
impl Host for Follows<'_, '_, '_, '_, '_> {
    is_told_the_stage!();

    fn goes_on_beside(&self) -> bool {
        let waits = |at: u64| !self.come.is_empty() || self.now + 1 >= at;
        !self.swap.as_ref().is_some_and(|swap| waits(swap.at))
    }

    fn waits_for_no_tick(&self) -> bool {
        false
    }

    fn kept(&mut self) -> Vec<File> {
        let kept = self.answer(|item| match item {
            Item::Kept(kept) => Some(kept),
            _ => None,
        });
        kept.unwrap_or_default()
    }

    fn snapshot(&mut self) -> Option<Result<Snapshot, String>> {
        let left = self.answer(|item| match item {
            Item::Left(left) => Some(left),
            _ => None,
        });
        left.flatten()
    }

    fn goes_on(&mut self, islands: &[String], at: Duration) {
        self.resumed = at;
        self.stage.goes_on(islands, at);
    }

    fn loads(&mut self, sources: &[Peripheral]) {
        self.is_read = false;
        self.coming.clear();
        self.stale.loads(sources);
        self.stage.loads(&media(sources));
    }

    fn loaded(&mut self, waits: bool) -> Option<Vec<Incoming>> {
        if waits {
            let here = self.stage.loaded(true).unwrap_or_default();
            self.takes_from_here(here);
            let loaded = self.answer(|item| match item {
                Item::Loaded(loaded) => Some(loaded),
                _ => None,
            });
            return Some(self.with_what_lies_here(loaded.unwrap_or_default(), false));
        }
        // This is asked before anything comes in for the next tick, and once the others go on with that it is waited for.
        let is_now = self.takes_its_place(self.now + 1);
        if !self.is_read
            && let Some(here) = self.stage.loaded(is_now)
        {
            self.is_read = true;
            for of in here {
                if let Incoming::Medium(name, medium) = of {
                    self.coming.entry(name).or_default().takes(medium);
                }
            }
            self.joined.has(self.has);
        }
        let swap = self.swap.as_mut().filter(|_| is_now)?;
        let loaded = std::mem::take(&mut swap.loaded);
        Some(self.with_what_lies_here(loaded, true))
    }

    fn opens(&mut self, devices: &[Peripheral]) {
        self.stale.opens(devices, self.now);
        self.here.extend(self.coming.drain());
        self.stage.opens(&media(devices));
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.now = k;
        self.looks_around();
        // Else `main` has gone on there as the new version.
        if (self.swap.as_ref()).is_some_and(|swap| of_show(self.stage.lies[0]) >= swap.at) {
            self.fails(STAYS);
        }
        // It looks no further ahead than the leader does, and waits only for what it needs.
        while self.ends.is_none() && self.ticks.len() as u64 <= AHEAD && self.stage.failed.is_none()
        {
            let item = match self.ticks.is_empty() {
                true => self.next()?,
                false => match self.joined.next(Duration::ZERO) {
                    Next::Item(item) => item,
                    _ => break,
                },
            };
            match item {
                Item::Tick(come) => self.ticks.push_back(come),
                Item::Version(version) => self.come.push_back(version),
                Item::Swaps(at, loaded) => {
                    // Of those before it nothing hangs on any more, and to read them would take the time that it needs.
                    let before = self.come.len().saturating_sub(1);
                    self.come.drain(..before);
                    self.has += before as u64;
                    let version = self.has + self.come.len() as u64;
                    self.swap = Some(Swap {
                        version,
                        at,
                        loaded,
                    });
                }
                Item::Took(there) => match self.took.take() == Some(there) {
                    true => {}
                    false if there => self.fails(STAYS),
                    false => self.fails("only this computer went over to the new version"),
                },
                Item::Ends(at) => self.ends = Some(at),
                _ => self.fails("something comes that is of no use in a show"),
            }
        }
        if self.ends.is_some_and(|ends| k >= ends) {
            return None;
        }
        if self.is_left {
            return None;
        }
        let mut come = self.ticks.pop_front()?;
        for of in &come {
            if let Incoming::Line(line) = of
                && let Some(own) = self.handed.iter().position(|(_, own)| own == line)
            {
                self.handed.remove(own);
            }
        }
        // It has begun there, so its time comes at once.
        while self.stage.failed.is_none() {
            let now = Instant::now();
            if let Some(time) = self.joined.time(now) {
                (self.stage.begun, self.stage.before) = (Some(now), time);
                self.stage.disk.show.is_at(self.resumed + time, now);
                break;
            }
            if let Next::Over(why) = self.joined.is_over() {
                self.fails(&why);
            }
            if !self.goes_on_here() {
                return None;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let here = self.stage.comes_in(k)?;
        come = self.stale.without(come, k);
        come = self.with_what_lies_here(come, false);
        come.extend(self.takes_from_here(here));
        Some(come)
    }

    fn changes(&mut self) -> Option<New> {
        let version = self.come.pop_front()?;
        self.has += 1;
        let confirm = version.confirm;
        let project = self.joined.project(version, self.stage.project);
        let project = project.ok_or_else(|| "what comes from the leader is no program".to_string());
        // The stage has the other end.
        let _ = self.versions.send(Changed::Version { project, confirm });
        self.stage.changes()
    }

    fn takes_its_place(&mut self, k: u64) -> bool {
        let swap = self.swap.as_ref();
        swap.is_some_and(|swap| swap.version == self.has && k >= swap.at)
    }

    fn changed(&mut self, change: Change<'_>, findings: &[Finding]) {
        if self.takes_its_place(self.now) {
            self.swap = None;
            self.took = Some(matches!(change, Change::Swapped { .. }));
        }
        self.joined.has(self.has);
        self.stage.changed(change, findings);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::of_main_from;

    /// ISLAND-23: a tick of `main` begins in the tick of `show` that is found for it, at whatever rate the display goes.
    #[test]
    fn the_next_tick_of_main_is_found() {
        for rate in [24, 25, 50, 60, 100, 120, 144, 240] {
            let time = |n: u64| Duration::from_nanos(n * 1_000_000_000 / rate);
            for (now, k) in (0..40).flat_map(|now| (0..200).map(move |k| (now, k))) {
                let first = (now + 1..).map(|n| n * 120 / rate).find(|&at| at >= k);
                let found = of_main_from(k, [time(now), time(now + 1)]);
                assert_eq!(Some(found), first, "{rate} {now} {k}");
            }
        }
    }
}
