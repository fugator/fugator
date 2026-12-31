//! The show of a program on several computers ([`crate::together`]): what its run asks the outside for, the leader writes
//! down for the others, and a follower reads it there. All else goes to the [`Stage`] of the computer itself.
//!
//! What comes in with a tick of `show` at the leader is for the tick [`AHEAD`] of it, there as at the followers, so that it
//! has time to reach them. What comes in before the show begins is for the first tick.
//!
//! Another version takes its place at a tick that the leader says once each follower has read it, or after
//! [`READY`] without those that have not.
//!
//! A tick is left out on all of them or on none: a leader that does not keep up says as far ahead from when on and for how long
//! all of them stand still (LAG-27), and a follower never says it of itself.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::ops::ControlFlow;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::{CONFIRM, Changed, Goes, Stage, State, Told};
use crate::behind::Behind;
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
    Unreadable, begins_at,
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

/// By how much the leader has to be late for all of them to leave out ticks: with less than a picture nobody does.
const LATE: Duration = Duration::from_micros(16_666);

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
            let begins = Programme {
                wants: stage.performance.ticks,
                ..Programme::of(stage.project, program.size, stage.performance.confirm)
            };
            let mut leads = Leads {
                stage,
                log: Arc::clone(&log),
                queue: BTreeMap::new(),
                now: 0,
                ends: 0,
                last: None,
                sent: 0,
                stands: Stands::default(),
                computes: Computes::default(),
                shows: Shows::default(),
                outputs: Vec::new(),
                loaded: Vec::new(),
                versions: 0,
                swap: None,
                stale: Stale::default(),
                followers: 0,
                leaves_out: HashSet::new(),
            };
            leads.writes(&Item::Begins(begins));
            let outcome = play::play(program, device, &mut leads);
            if leads.last.is_none() {
                leads.writes(&Item::Ends(leads.ends));
            }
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
                first: 0,
                stands: Stands::default(),
                shows: Shows::default(),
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

    /// What was to come in with this tick without that.
    fn without(&self, mut come: Vec<Incoming>, k: u64) -> Vec<Incoming> {
        if k <= self.until {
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
        | Incoming::Draws(name, _)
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
            runs_like(k: u64, line: &str);
            uses(sources: Vec<&str>);
            lacks(k: u64, line: &str);
            judged(k: u64, of: &Incoming, line: &str, judged: Result<(), &'static str>);
            passes_by(device: &str, message: &Message);
            moves(faders: Vec<(&str, Value)>);
            puts_out(is_dark: bool);
            drops(expressions: Vec<Place>);
            leaves_out(device: &str, line: &str);
            sees(seen: Seen);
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

/// The tick of `show` in which this time of the run lies; it was rounded down to a nanosecond.
fn of_show(time: Duration) -> u64 {
    let units = (time + Duration::from_nanos(1)).as_nanos() * 120 / 1_000_000_000;
    units.try_into().unwrap_or(u64::MAX)
}

/// From which ticks of `show` on the computers stand still, and for how long, as far as the leader has said it ahead.
#[derive(Default)]
struct Stands(BTreeMap<u64, Duration>);

impl Stands {
    /// For how long they do from this tick on, together with what was to come with those before it that were left out.
    fn at(&mut self, k: u64) -> Duration {
        let to_come = self.0.split_off(&(k + 1));
        std::mem::replace(&mut self.0, to_come).into_values().sum()
    }

    /// The first tick of `show` that lies behind all that are to come, where this one is the next.
    fn end(&self, k: u64) -> u64 {
        self.0
            .iter()
            .fold(k, |end, (&at, &lasts)| end.max(at) + of_show(lasts) + 2)
    }
}

/// How many pictures a second the screen of each output shows, now and from later ticks of `show` on.
#[derive(Default)]
struct Shows(BTreeMap<String, VecDeque<(u64, Option<String>)>>);

impl Shows {
    fn last(&self, output: &str) -> Option<&str> {
        self.0.get(output)?.back()?.1.as_deref()
    }

    fn will(&mut self, at: u64, output: String, rate: Option<String>) {
        self.0.entry(output).or_default().push_back((at, rate));
    }

    fn at(&mut self, k: u64, output: &str) -> Option<String> {
        let of = self.0.get_mut(output)?;
        while of.get(1).is_some_and(|next| next.0 <= k) {
            of.pop_front();
        }
        of.front().filter(|of| of.0 <= k)?.1.clone()
    }
}

/// How long the leader computes at the ticks of `show`, without what it waits for the time of a picture; and which ones have a
/// tick of `main`.
#[derive(Default)]
struct Computes {
    begun: Option<Instant>,
    waited: Duration,
    /// How many ticks of `main` there have been since then.
    pictures: usize,
    /// How long the last two ticks took that had so many of `main`, the last one first.
    lasted: BTreeMap<usize, VecDeque<Duration>>,
    /// When the next tick of `main` begins, and how far apart the last ones lay. Behind a standstill one lies further.
    next: Duration,
    every: [Duration; 2],
}

impl Computes {
    fn begins(&mut self) {
        self.begun = Some(Instant::now());
    }

    fn ends(&mut self) {
        let (pictures, waited) = (
            std::mem::take(&mut self.pictures),
            std::mem::take(&mut self.waited),
        );
        if let Some(begun) = self.begun.take() {
            self.has(pictures, begun.elapsed().saturating_sub(waited));
        }
    }

    /// A tick of `show` with so many of `main` has taken so long.
    fn has(&mut self, pictures: usize, took: Duration) {
        let lasted = self.lasted.entry(pictures).or_default();
        lasted.truncate(1);
        lasted.push_front(took);
    }

    /// A tick of `main` is given that lies here, and the one behind it there.
    fn gives(&mut self, at: Duration, next: Duration) {
        self.pictures += 1;
        (self.next, self.every) = (next, [next.saturating_sub(at), self.every[0]]);
    }

    /// How long a tick of `show` with so many of `main` may compute: as long as the last such one, or as the one before that
    /// where it was quicker, for then something took long only once.
    fn of(&self, pictures: usize) -> Duration {
        let two = self.lasted.get(&pictures).filter(|of| of.len() > 1);
        let least = two.and_then(|of| of.iter().min());
        least.copied().unwrap_or_default()
    }

    /// By how much the leader, which is so late with this tick of `show`, will be late with that one, where all stand still
    /// like this until then. What it catches up with before the next tick of `main` holds nobody up.
    fn will_be_late(&self, [mut k, at]: [u64; 2], late: Duration, stands: &Stands) -> Duration {
        // Where `main` has few ticks or none, that is as far as it looks.
        const FAR: u64 = 120;
        let every = Ord::min(self.every[0], self.every[1]);
        let mut stands = stands.0.iter().peekable();
        let (mut now, mut next, mut until) = (begins_at(k) + late, self.next, begins_at(k));
        let (mut there, mut least) = (None, late);
        loop {
            let mut pictures = 0;
            if !every.is_zero() {
                // Of those that are due behind a standstill the last one counts (LAG-02, LAG-08).
                while next <= until {
                    (pictures, next) = (1, next + every);
                }
                while of_show(next) <= k {
                    (pictures, next) = (pictures + 1, next + every);
                }
            }
            if k >= at {
                let late = now.saturating_sub(begins_at(k));
                least = least.min(late);
                let there = *there.get_or_insert(late);
                if least < LATE {
                    return Duration::ZERO;
                }
                if pictures > 0 || k >= at + FAR {
                    return there;
                }
            }
            now += self.of(pictures);
            k += 1;
            let lasts: Duration = std::iter::from_fn(|| stands.next_if(|of| *of.0 <= k))
                .map(|of| of.1)
                .sum();
            if !lasts.is_zero() {
                until = begins_at(k) + lasts;
                k = of_show(until);
            }
            now = now.max(begins_at(k));
        }
    }
}

struct Leads<'l, 's, 'k, 'g, 'h> {
    stage: &'l mut Stage<'s, 'k, 'g, 'h>,
    log: Arc<Log>,
    /// What comes in with the ticks of `show` that are still to begin.
    queue: BTreeMap<u64, Vec<Incoming>>,
    /// The tick of `show` that is computed, the first that is not, and the first of which the others do not have what comes in.
    now: u64,
    ends: u64,
    /// The tick of `show` before which it ends for all of them, once someone has ended it.
    last: Option<u64>,
    sent: u64,
    stands: Stands,
    computes: Computes,
    shows: Shows,
    /// The outputs for a picture that the program has.
    outputs: Vec<String>,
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

    /// Says for all of them how this computer runs, before they have what comes in with this tick of `show` ahead: whether they
    /// stand still from it on, as far as this one will not have caught up until then, and what its screens show.
    fn says_how_it_runs(&mut self, k: u64, at: u64) {
        let late = self.stage.is_late(k);
        let late = (self.computes).will_be_late([k, at], late, &self.stands);
        // Nobody leaves out the tick with which another version comes, and none before it, once it is known when that is.
        let comes = matches!(self.swap, Some((_, Some(_))));
        if late >= LATE && k > 0 && !comes && self.stage.performance.keeps_up {
            let micros = late.as_micros() as u64;
            self.stands.0.insert(at, Duration::from_micros(micros));
            self.writes(&Item::Stands(at, micros));
        }
        for output in std::mem::take(&mut self.outputs) {
            let rate = self.stage.shows(&output);
            if rate.as_deref() != self.shows.last(&output) {
                self.shows.will(at, output.clone(), rate.clone());
                self.writes(&Item::Shows(at, output.clone(), rate));
            }
            self.outputs.push(output);
        }
    }

    /// Says to all of them what comes in with this tick of `show` ahead, or that it ends before that: until then the others
    /// have what comes in already, and so all compute the same ticks. None where this one cannot go on.
    fn says_what_comes(&mut self, k: u64, at: u64) -> Option<()> {
        self.says_how_it_runs(k, at);
        let come = self.stage.comes_in(k);
        if come.is_none() && (k == 0 || self.stage.failed.is_some()) {
            return None;
        }
        // Where this computer has stood still, nothing has come in for those between.
        for _ in self.sent..at {
            self.writes(&Item::Tick(Vec::new()));
        }
        let Some(mut come) = come else {
            self.last = Some(at);
            self.writes(&Item::Ends(at));
            return Some(());
        };
        come.extend(self.log.lines().into_iter().map(Incoming::Line));
        let sent = self.sent(&come);
        self.queue.insert(at, come);
        self.writes(&Item::Tick(sent));
        if k == 0 {
            for _ in 0..AHEAD {
                self.writes(&Item::Tick(Vec::new()));
            }
        }
        self.sent = k + AHEAD + 1;
        Some(())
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

    fn is_late(&mut self, k: u64) -> Duration {
        self.computes.ends();
        self.stands.at(k)
    }

    fn lies(&mut self, at: Duration, next: Duration) {
        self.computes.gives(at, next);
        self.stage.lies(at, next);
    }

    fn waits(&mut self, until: Duration) {
        let since = Instant::now();
        self.stage.waits(until);
        self.computes.waited += since.elapsed();
    }

    fn shows_at(&mut self, outputs: &[String]) {
        self.outputs = outputs.to_vec();
        self.stage.shows_at(outputs);
    }

    fn shows(&mut self, output: &str) -> Option<String> {
        self.shows.at(self.now, output)
    }

    fn is_behind(&mut self, of: Behind) {
        self.stage.is_behind(of);
    }

    fn is_behind_no_more(&mut self, island: &str) {
        self.stage.is_behind_no_more(island);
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
        if let Some((_, Some(swaps))) = self.swap
            && swaps <= at
        {
            // The version before may have had no use for the last line that has set the wall clock, and the next one can come
            // with each of these ticks: with the one in which `main` has its next tick.
            self.stage.clock.says_it_again();
        }
        if self.last.is_none() {
            self.says_what_comes(k, at)?;
        }
        if let Some(last) = self.last {
            // Nothing comes in any more, but up to the end each tick has its time.
            let begins = self.stage.begins_with(k).filter(|_| k < last)?;
            std::thread::sleep(begins.saturating_duration_since(Instant::now()));
        }
        self.ends = k + 1;
        // What was for a tick that is left out comes with the next one.
        let later = self.queue.split_off(&(k + 1));
        let now = std::mem::replace(&mut self.queue, later).into_iter();
        let now = now.flat_map(|(of, come)| self.stale.without(come, of));
        let now = now.collect();
        let followers = self.log.followers();
        if followers != self.followers {
            self.followers = followers;
            self.tells_of_followers(match followers {
                0 => State::Gone("no computer follows".to_string()),
                1 => State::Open("1 computer follows".to_string()),
                many => State::Open(format!("{many} computers follow")),
            });
        }
        self.computes.begins();
        Some(now)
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
            // The followers know it before they have what comes in with the tick before, and what comes in from then on comes tick
            // by tick, for nobody stands still any more. The version takes its place with the first tick of `main` from there on.
            let at = self.stands.end(k) + AHEAD + 2;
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
    /// What comes in with the next ticks of `show`, and which one is the first of them.
    ticks: VecDeque<Vec<Incoming>>,
    first: u64,
    stands: Stands,
    shows: Shows,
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

    /// Says that nothing comes from the leader, once that has been so for a while.
    fn misses_the_leader(&mut self, since: Instant) {
        if since.elapsed() > MISSED && !std::mem::replace(&mut self.is_gone, true) {
            let why = self.joined.is_gone();
            self.tells(State::Gone(why.unwrap_or("nothing comes".to_string())));
        }
    }

    fn has_the_leader(&mut self) {
        if std::mem::take(&mut self.is_gone) {
            self.tells(State::Open("the show goes on".to_string()));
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
                    self.has_the_leader();
                    return Some(item);
                }
                Next::Over(why) => {
                    self.fails(&why);
                    return None;
                }
                Next::Nothing => self.misses_the_leader(since),
            }
            if !self.goes_on_here() {
                return None;
            }
        }
    }

    /// Waits until it has all that comes in until this tick of `show`, and looks no further ahead than the leader does. None
    /// where nothing more comes.
    fn has_until(&mut self, k: u64) -> Option<()> {
        loop {
            let has = self.first + self.ticks.len() as u64;
            if self.ends.is_some() || has > k + AHEAD || self.stage.failed.is_some() {
                return Some(());
            }
            let item = match has <= k {
                true => self.next()?,
                false => match self.joined.next(Duration::ZERO) {
                    Next::Item(item) => item,
                    _ => return Some(()),
                },
            };
            match item {
                Item::Tick(come) => self.ticks.push_back(come),
                Item::Stands(at, micros) => {
                    self.stands.0.insert(at, Duration::from_micros(micros));
                }
                Item::Shows(at, output, rate) => self.shows.will(at, output, rate),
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
        self.has_until(k)?;
        if self.ends.is_some_and(|ends| k >= ends) {
            return None;
        }
        if self.is_left {
            return None;
        }
        // What was for a tick that is left out comes with the next one.
        let mut come = Vec::new();
        while self.first <= k {
            come.extend(self.stale.without(self.ticks.pop_front()?, self.first));
            self.first += 1;
        }
        for of in &come {
            if let Incoming::Line(line) = of
                && let Some(own) = self.handed.iter().position(|(_, own)| own == line)
            {
                self.handed.remove(own);
            }
        }
        // It has begun there, so its time comes once the first tick is computed, unless the leader is gone by now.
        let since = Instant::now();
        while self.stage.failed.is_none() {
            let now = Instant::now();
            if let Some(time) = self.joined.time(now) {
                (self.stage.begun, self.stage.before) = (Some(now), time);
                self.stage.disk.show.is_at(self.resumed + time, now);
                self.has_the_leader();
                break;
            }
            self.misses_the_leader(self.joined.begins_late().map_or(since, |at| at.max(since)));
            if let Next::Over(why) = self.joined.is_over() {
                self.fails(&why);
            }
            if !self.goes_on_here() {
                return None;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let here = self.stage.comes_in(k)?;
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

    fn is_late(&mut self, k: u64) -> Duration {
        // Whether nothing more comes, it says when it is asked for that.
        let _ = self.has_until(k);
        self.stands.at(k)
    }

    fn lies(&mut self, at: Duration, next: Duration) {
        self.stage.lies(at, next);
    }

    fn waits(&mut self, until: Duration) {
        self.stage.waits(until);
    }

    fn shows_at(&mut self, outputs: &[String]) {
        self.stage.shows_at(outputs);
    }

    fn shows(&mut self, output: &str) -> Option<String> {
        self.shows.at(self.now, output)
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
    use super::*;

    /// A leader whose screen shows so many pictures a second, each of which takes as long as this says, for so many ticks of
    /// `show`: how often it says that all stand still, how many pictures nobody computes, and how late the latest one begins.
    fn plays(rate: u32, ticks: u64, takes: impl Fn(u32) -> Duration) -> (usize, u32, Duration) {
        let (mut computes, mut stands) = (Computes::default(), Stands::default());
        let (mut said, mut left_out, mut latest) = (0, 0, Duration::ZERO);
        let (mut now, mut k, mut picture) = (Duration::ZERO, 0, 0);
        let begins = |picture: u32| Duration::from_secs(1) * picture / rate;
        while k < ticks {
            let lasts = stands.at(k);
            if !lasts.is_zero() {
                let until = begins_at(k) + lasts;
                k = of_show(until);
                while begins(picture + 1) <= until {
                    (picture, left_out) = (picture + 1, left_out + 1);
                }
            }
            now = now.max(begins_at(k));
            let at = k + AHEAD;
            let late = computes.will_be_late([k, at], now - begins_at(k), &stands);
            if !late.is_zero() {
                stands.0.insert(at, late);
                said += 1;
            }
            let (first, begun) = (picture, now);
            while of_show(begins(picture)) <= k {
                latest = latest.max(now.saturating_sub(begins(picture)));
                now += takes(picture);
                computes.gives(begins(picture), begins(picture + 1));
                picture += 1;
            }
            computes.has((picture - first) as usize, now - begun);
            k += 1;
        }
        (said, left_out, latest)
    }

    const RATES: [u32; 9] = [24, 25, 30, 48, 50, 60, 100, 144, 240];

    /// LAG-02: who is done with each picture before the next one is due leaves none out, and says nothing. Neither where one of
    /// them now and then takes a little longer.
    #[test]
    fn a_leader_that_keeps_up_says_nothing() {
        for rate in RATES {
            for [share, now_and_then] in [[0.1, 0.1], [0.5, 1.3], [0.8, 1.1], [0.95, 0.95]] {
                let share = |k: u32| if k % 20 == 9 { now_and_then } else { share };
                let takes = |k| Duration::from_secs(1).mul_f64(share(k)) / rate;
                let (said, left_out, _) = plays(rate, 1200, takes);
                assert_eq!((said, left_out), (0, 0), "{rate} {now_and_then}");
            }
        }
    }

    /// LAG-02, LAG-27: whose pictures take longer than they have does not get later and later, and leaves out no more of them
    /// than it has no time for.
    #[test]
    fn a_leader_that_does_not_keep_up_leaves_pictures_out() {
        for rate in RATES {
            for share in [1.05, 1.2, 1.5, 1.9, 2.5, 3.0, 10.0] {
                let takes = Duration::from_secs(1).mul_f64(share) / rate;
                let (_, left_out, latest) = plays(rate, 6000, |_| takes);
                let wants = 50 * rate;
                let can = f64::from(wants) / share;
                let shows = f64::from(wants - left_out);
                assert!(shows > 0.8 * can, "{rate} {share}: {shows} of {can}");
                // What a standstill takes off is so late: with it come the pictures that are due until then.
                let until = u32::try_from(AHEAD + 2).unwrap() * rate / 120 + 2;
                assert!(latest <= takes * until, "{rate} {share}: {latest:?}");
            }
        }
    }
}
