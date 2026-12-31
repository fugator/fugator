//! What a `Video` shows. The program asks for a picture in each tick; threads unpack those that follow it before it needs
//! them, and until one is there the last one stands (FILE-06).

use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use fugator::media::{Lies, Opened, Opening, Show};
use fugator::medium::{AsItCame, Inside, Medium, Onto, Placed};

use crate::container::{Container, Track};
use crate::h264::{self, H264};
use crate::hap::{self, Hap};
use crate::places::Places;
use crate::plan::Plan;
use crate::sound::Sound;
use crate::{Read, guarded, locked, threads};

/// How much memory the pictures of a film take that are ready, in bytes, and how many there are behind the one at each
/// place at least, also where that is more, and at most.
const READY: usize = 1 << 28;
const LEAST: usize = 3;
const MOST: usize = 12;
/// In how many ticks that show a film no one has to read its texels here until the film leaves them to the device that
/// shows it: at its begin, and after someone has read some.
const UNREAD: [usize; 2] = [4, 600];
/// At how many places of one film pictures are made ready at once, each by a thread of its own: a program may show it now
/// and as it was before. One that asks at more places in turn sees the last picture stand (FILE-06).
const HEADS: usize = 4;
/// How long a place is held where the program does not ask any more, at least.
const HELD: Duration = Duration::from_millis(250);
/// After how long at one place the film is taken to stand there.
const STANDS: Duration = Duration::from_millis(100);
/// How often a film that no tick can read yet looks where the show is.
const FOLLOWS: Duration = Duration::from_millis(8);
/// After how long a film that the program does not read any more gives its memory back, at least.
const IDLE: Duration = Duration::from_secs(1);

/// Unpacks the pictures of a film.
pub(crate) trait Unpack: Send {
    /// The picture at this place among all the pictures of the file, in the order in which they are shown. It is fast for
    /// the one behind the last one it gave. On a long way there it asks before each step whether that is still wanted,
    /// with the place where it is, and gives nothing where it is not.
    fn unpack(&mut self, place: usize, is_wanted: &dyn Fn(usize) -> bool) -> Unpacked;
}

/// A picture as far as a film unpacks it: a device can do the rest itself.
pub(crate) type Unpacked = Result<Option<AsItCame>, String>;

/// It on a raster, turned clockwise by so many quarters.
fn laid(picture: AsItCame, quarters: u8, onto: Onto) -> Arc<Placed> {
    let [width, height] = onto.size;
    let lies = match quarters % 2 {
        1 => [height, width],
        _ => [width, height],
    };
    let onto = Onto { size: lies, ..onto };
    let placed = Placed::as_it_came(picture, onto, threads());
    Arc::new(placed.turned(quarters))
}

/// How the pictures of a file are packed.
enum How {
    H264(Arc<h264::Stream>),
    Hap(Arc<hap::Stream>),
    #[cfg(test)]
    Test(Arc<tests::Stage>),
}

impl How {
    fn of(track: Track, order: Vec<u32>) -> Result<How, String> {
        Ok(match &track.packed {
            b"avc1" | b"avc3" => How::H264(Arc::new(h264::Stream::of(track, order)?)),
            b"Hap1" | b"Hap5" | b"HapY" | b"HapM" => {
                How::Hap(Arc::new(hap::Stream::of(track, order)?))
            }
            packed => {
                let name = named(*packed);
                return Err(format!("its pictures are {name}, which is not read"));
            }
        })
    }

    /// Something that unpacks them, by so many threads.
    fn begins(&self, file: File, threads: usize) -> Box<dyn Unpack> {
        match self {
            How::H264(stream) => Box::new(H264::new(Arc::clone(stream), file, threads)),
            How::Hap(stream) => Box::new(Hap::new(Arc::clone(stream), file, threads)),
            #[cfg(test)]
            How::Test(stage) => Box::new(tests::Slow::new(stage)),
        }
    }
}

/// A film that is open. When it is dropped, its threads end.
pub(crate) struct Film {
    shared: Arc<Shared>,
    /// None where it has no sound, or one that is not read.
    pub(crate) sound: Option<Places>,
    /// Why that is so, as long as no one was told.
    silent: Mutex<Option<String>>,
}

struct Shared {
    lies: Arc<dyn Lies>,
    how: How,
    plan: Plan,
    /// By how many quarters its pictures are turned clockwise.
    quarters: u8,
    loops: bool,
    /// The clock by which it goes; none where the program says the time.
    show: Option<Show>,
    state: Mutex<State>,
    /// Told when a place was asked for, and when all is over.
    wakes: Condvar,
}

#[derive(Default)]
struct State {
    heads: Vec<Head>,
    ready: Vec<Ready>,
    /// The place that was shown last before this tick of `show`, and those that are shown in it: one that is not ready
    /// yet gives way to the former, also where another island is further on already (MEDIA-06).
    shown: Option<(usize, Onto)>,
    shows: Vec<(usize, Onto)>,
    /// Places whose pictures no one can unpack.
    broken: Vec<usize>,
    /// Numbers of those that no one was told of.
    untold: Vec<(usize, String)>,
    /// How many heads there were.
    count: u64,
    /// How many ticks of `show` have begun.
    tick: u64,
    /// How many bytes a picture takes beside its texels, as it came.
    beside: usize,
    /// Whether someone has read texels of the film here and not on a device, and in how many ticks that showed it no one
    /// has done so since then.
    was_read: bool,
    unread: usize,
    is_over: bool,
    /// The heads whose threads have found nothing to do since the program asked last.
    #[cfg(test)]
    resting: std::collections::HashSet<u64>,
}

impl State {
    /// Whether a picture is ready, or never will be.
    fn is_there(&self, place: usize, onto: Onto) -> bool {
        self.is_ready(place, onto) || self.broken.contains(&place)
    }

    fn is_ready(&self, place: usize, onto: Onto) -> bool {
        let mut ready = self.ready.iter();
        ready.any(|of| of.place == place && of.onto == onto)
    }

    /// A tick that has shown the film is over. No one says beforehand who reads its texels, but whoever does it here does so
    /// again.
    fn was_shown(&mut self) {
        self.unread += 1;
        // One whose texels no device can make has them anyway. That says nothing of the others.
        let mut ready = self.ready.iter().map(|of| &of.placed);
        if ready.any(|placed| placed.packed().is_some() && placed.is_read()) {
            (self.was_read, self.unread) = (true, 0);
        }
    }

    /// Whether its pictures are to be unpacked to their texels ahead of the program.
    fn is_read_here(&self) -> bool {
        self.unread < UNREAD[usize::from(self.was_read)]
    }

    /// How many pictures are to be ready behind each one that stands.
    fn ahead(&self, onto: Onto) -> isize {
        let texels: usize = onto.size.iter().map(|&side| side as usize).product();
        let each = READY / self.heads.len().max(1) / (8 * texels + self.beside).max(1);
        // One stands there, and the one before it stays.
        each.saturating_sub(2).clamp(LEAST, MOST) as isize
    }

    /// No one can unpack the picture at this place, which has this number.
    fn is_broken(&mut self, place: usize, number: usize, why: String) {
        if self.broken.contains(&place) {
            return;
        }
        // Those behind a broken one fail with it, and it is told once.
        if !self.broken.contains(&place.wrapping_sub(1)) {
            self.untold.push((number, why));
        }
        self.broken.push(place);
    }
}

/// A place in the film from which on the program goes on.
struct Head {
    /// Its number, by which its thread knows it, and how often it went elsewhere or turned back.
    id: u64,
    jumps: u64,
    place: usize,
    onto: Onto,
    is_backwards: bool,
    /// Since when it is at this place.
    since: Instant,
    /// When the program asked here last; none before it asks for the first time.
    asked: Option<Read>,
}

impl Head {
    fn asked_at(&self) -> Option<Instant> {
        self.asked.map(|asked| asked.at)
    }

    /// Whether the film rests here.
    fn stands(&self) -> bool {
        self.asked
            .is_some_and(|asked| asked.at.duration_since(self.since) >= STANDS)
    }
}

/// Pictures that a head lacks.
struct Lacks {
    /// From which place on, and up to which one.
    first: usize,
    last: usize,
    onto: Onto,
    /// How often the head had gone elsewhere.
    jumps: u64,
}

/// How the thread of a head keeps up with the program.
#[derive(Default)]
struct Work {
    /// By how many pictures it is too slow: one that is ready only when the program is past it is never shown.
    late: usize,
    /// The place of the picture that it made ready last, and how often the head had gone elsewhere by then.
    made: Option<(usize, u64)>,
}

struct Ready {
    place: usize,
    onto: Onto,
    placed: Arc<Placed>,
}

impl fmt::Debug for Shared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut f = f.debug_struct("Shared");
        f.field("lies", &self.lies).finish_non_exhaustive()
    }
}

impl fmt::Debug for Film {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.shared.fmt(f)
    }
}

/// The films that are open, by their sources and files: when a file is replaced, the film goes on where it stands.
#[derive(Debug, Default)]
pub(crate) struct Films {
    open: Mutex<HashMap<(String, PathBuf), Weak<Shared>>>,
}

impl Films {
    /// Reads a `Video`.
    pub(crate) fn film(&self, of: &Opening<'_>) -> Result<Opened, String> {
        let mut file = opened(&**of.lies)?;
        let container = Container::of(&mut file)?;
        let track = container.pictures;
        let track = track.ok_or("it has no pictures, only sound")?;
        // A film whose sound is not read is shown all the same.
        let sound = container.sound.map(|cut| Sound::of(of.lies, cut));
        let (sound, silent) = match sound {
            Some(Ok(sound)) => (Some(sound), None),
            Some(Err(problem)) => (None, Some(format!("its sound is not read: {problem}"))),
            None => (None, None),
        };
        let mut order: Vec<u32> = (0..track.samples.len() as u32).collect();
        order.sort_by_key(|&k| track.samples[k as usize].shown);
        let plan = Plan::of(&track, &order)?;
        let quarters = track.quarters;
        let how = How::of(track, order)?;
        let mut unpacks = how.begins(file, threads());
        let mut unpack = |place: usize| {
            let picture = unpacks.unpack(plan.in_the_file(place), &|_| true)?;
            picture.ok_or_else(|| "it shows no picture".to_string())
        };
        let first = unpack(0)?;
        let mut size = first.size();
        if quarters % 2 == 1 {
            size.reverse();
        }
        let onto = Onto {
            size: of.size.unwrap_or(size),
            fit: of.fit,
        };
        let ready = |place: usize, picture: AsItCame| {
            let placed = laid(picture, quarters, onto);
            // Who reads it is not known yet.
            placed.unpacks();
            Ready {
                place,
                onto,
                placed,
            }
        };
        // It does not stay as it came where it is turned.
        let beside = if quarters == 0 { first.bytes() } else { 0 };
        let mut state = State {
            beside,
            ready: vec![ready(0, first)],
            ..State::default()
        };
        // Where the program shows it as soon as it is open: the first picture, but for one that goes by the clock of a show
        // that has begun long ago, and one whose source has shown another file there.
        let name = (of.source.to_string(), of.path.to_path_buf());
        let before = locked(&self.open).get(&name).and_then(Weak::upgrade);
        let stood = before.as_ref().and_then(|before| before.stands_at());
        // A program can read a film both ways. The new file goes on as the one before it was read last.
        let shown = before.as_ref().filter(|_| of.is_again);
        let went_by = |show: &&Show| shown.and_then(|shown| shown.goes_by(show));
        let show = of.show.filter(|show| went_by(show).unwrap_or(true));
        let now = || Some(show?.time(Instant::now())?.as_secs_f64());
        let mut place = 0;
        // On the way there the show goes on, and each way behind it is shorter. Who unpacks too slowly for that is late.
        for _ in 0..MOST {
            let Some(seconds) = now().or(stood) else {
                break;
            };
            let there = plan.place(plan.number_in(seconds, of.loops));
            let is_there = there <= place;
            if !is_there {
                let Ok(shot) = unpack(there) else { break };
                place = there;
                state.ready.push(ready(place, shot));
            }
            state.shown = Some((place, onto));
            if is_there {
                break;
            }
        }
        state.heads.push(Head {
            id: 0,
            jumps: 0,
            place,
            onto,
            is_backwards: false,
            since: Instant::now(),
            asked: None,
        });
        let (rate, count) = (plan.rate, plan.count);
        // Its sound ends with its pictures.
        let lasts = f64::from(count) * f64::from(rate[1]) / f64::from(rate[0]);
        let sound = sound.map(|sound| {
            let lasts = lasts * f64::from(sound.shape.rate);
            Places::of(sound, lasts)
        });
        let shared = Arc::new(Shared {
            lies: Arc::clone(of.lies),
            how,
            plan,
            quarters,
            loops: of.loops,
            show: show.cloned(),
            state: Mutex::new(state),
            wakes: Condvar::new(),
        });
        let mut open = locked(&self.open);
        open.retain(|_, film| film.strong_count() > 0);
        open.insert(name, Arc::downgrade(&shared));
        drop(open);
        let works = Arc::clone(&shared);
        std::thread::spawn(move || works.works(0, unpacks));
        let inside = Arc::new(Film {
            shared,
            sound,
            silent: Mutex::new(silent),
        });
        let medium = Medium::film(size, rate, count, inside).ok_or("it is too long")?;
        Ok(Opened {
            medium,
            unreadable: Vec::new(),
        })
    }
}

fn opened(lies: &dyn Lies) -> Result<File, String> {
    lies.opens(None).map_err(|problem| problem.to_string())
}

/// What such pictures are called.
fn named(packed: [u8; 4]) -> String {
    let name = match &packed {
        b"hvc1" | b"hev1" | b"dvh1" | b"dvhe" => "HEVC (H.265)",
        b"av01" => "AV1",
        b"vp08" | b"vp09" => "VP8 or VP9",
        b"apch" | b"apcn" | b"apcs" | b"apco" | b"ap4h" | b"ap4x" => "ProRes",
        b"AVdn" | b"AVdh" => "DNxHD",
        b"mp4v" => "MPEG-4 Part 2",
        b"jpeg" | b"mjpa" | b"mjpb" => "Motion JPEG",
        b"Hap7" | b"HapH" => "HAP R or HAP HDR",
        b"HapA" => "HAP Alpha without colours",
        _ => return format!("of the kind {:?}", String::from_utf8_lossy(&packed)),
    };
    name.to_string()
}

impl Shared {
    fn now(&self) -> Instant {
        #[cfg(test)]
        if let How::Test(stage) = &self.how {
            return stage.now();
        }
        Instant::now()
    }

    /// The place so many pictures behind this one, or before it; none beyond the ends of a film that does not begin again.
    fn beside(&self, place: usize, by: isize) -> Option<usize> {
        let count = self.plan.shown() as isize;
        let place = place as isize + by;
        match self.loops {
            true => Some(place.rem_euclid(count) as usize),
            false => (0..count).contains(&place).then_some(place as usize),
        }
    }

    /// The place that the program asked for last, and when; none where it does not show the film.
    fn asked_last(&self) -> Option<(usize, Instant)> {
        let state = locked(&self.state);
        let asked = state.heads.iter();
        let asked = asked.filter_map(|head| Some((head.place, head.asked_at()?)));
        asked.max_by_key(|asked| asked.1)
    }

    /// Where that is, in seconds since the begin of the film.
    fn stands_at(&self) -> Option<f64> {
        let (place, _) = self.asked_last()?;
        let [pictures, seconds] = self.plan.rate.map(f64::from);
        Some(self.plan.number(place) as f64 * seconds / pictures)
    }

    /// Whether the program went by the clock of the show there; none where it does not show the film.
    fn goes_by(&self, show: &Show) -> Option<bool> {
        let (place, at) = self.asked_last()?;
        let time = show.time(at)?.as_secs_f64();
        let there = self.plan.place(self.plan.number_in(time, self.loops));
        Some(self.between(there, place).unsigned_abs() <= LEAST)
    }

    /// How far a place lies behind another one, or before it, where that is less.
    fn between(&self, from: usize, to: usize) -> isize {
        let count = self.plan.shown() as isize;
        let by = to as isize - from as isize;
        match self.loops {
            true if by > count / 2 => by - count,
            true if by < -count / 2 => by + count,
            _ => by,
        }
    }

    /// Whether a picture is needed soon, or was just shown: what a tick was told that it stands is there until the next.
    fn is_needed(&self, state: &State, place: usize, onto: Onto) -> bool {
        let ahead = state.ahead(onto);
        let is_near = |head: &Head| {
            let by = self.between(head.place, place);
            let by = if head.is_backwards { -by } else { by };
            head.onto == onto && (-1..=ahead).contains(&by)
        };
        let mut shown = state.shown.iter().chain(&state.shows);
        // Whoever begins a film finds its first picture, wherever the show is.
        let is_the_first = || place == 0 && state.heads.iter().all(|head| head.asked.is_none());
        shown.any(|shown| *shown == (place, onto))
            || state.heads.iter().any(is_near)
            || is_the_first()
    }

    /// Makes pictures ready for a head until the program does not ask there any more.
    fn works(&self, id: u64, mut unpacks: Box<dyn Unpack>) {
        let mut work = Work::default();
        while let Some(lacks) = self.waits(id, &work) {
            let onto = lacks.onto;
            for place in lacks.first..=lacks.last {
                if locked(&self.state).is_there(place, onto) {
                    continue;
                }
                let is_wanted = |at: usize| self.is_wanted(id, &lacks, place, at);
                let unpacks = &mut unpacks;
                let before: Option<Vec<Arc<Placed>>> = {
                    let state = locked(&self.state);
                    let ready = state.ready.iter().map(|of| Arc::clone(&of.placed));
                    state.is_read_here().then(|| ready.collect())
                };
                let placed = guarded(|| {
                    let picture = unpacks.unpack(self.plan.in_the_file(place), &is_wanted)?;
                    let placed = picture.map(|picture| laid(picture, self.quarters, onto));
                    if let Some(before) = before {
                        // Those before it are, too, but where no one has read the film for long.
                        let all = before.iter().chain(&placed);
                        all.for_each(|placed| placed.unpacks());
                    }
                    Ok(placed)
                });
                let mut state = locked(&self.state);
                let was_wanted = !matches!(placed, Ok(None));
                match placed {
                    Ok(Some(placed)) => {
                        let ready = Ready {
                            place,
                            onto,
                            placed,
                        };
                        state.ready.push(ready);
                        work.made = Some((place, lacks.jumps));
                    }
                    Ok(None) => {}
                    Err(why) => state.is_broken(place, self.plan.number(place), why),
                }
                let ahead = state.ahead(onto);
                let Some(head) = state.heads.iter().find(|head| head.id == id) else {
                    return;
                };
                let by = self.between(head.place, place);
                work.late = match head.is_backwards || by >= 0 || head.jumps != lacks.jumps {
                    true => work.late.saturating_sub(1),
                    false => by.unsigned_abs().min(ahead as usize - 1) + 1,
                };
                self.forgets(&mut state);
                if !was_wanted {
                    break;
                }
            }
        }
    }

    /// Whether the picture at this place is still to be unpacked for a head, where what unpacks it has come so far.
    fn is_wanted(&self, id: u64, lacks: &Lacks, place: usize, at: usize) -> bool {
        let state = locked(&self.state);
        let head = state.heads.iter().find(|head| head.id == id);
        let Some(head) = head.filter(|head| head.jumps == lacks.jumps && !state.is_over) else {
            return false;
        };
        if head.is_backwards {
            return true;
        }
        // The film stands before that place now, and what it shows still lies ahead.
        let here = self.plan.in_the_file(head.place);
        let is_on_the_way = at <= here && here < self.plan.in_the_file(place);
        let is_before = head.stands() && is_on_the_way && !state.is_there(head.place, lacks.onto);
        self.between(head.place, place) >= -1 && !is_before
    }

    /// Drops the pictures that no one needs any more.
    fn forgets(&self, state: &mut State) {
        let ready = std::mem::take(&mut state.ready);
        let is_needed = |of: &Ready| self.is_needed(state, of.place, of.onto);
        state.ready = ready.into_iter().filter(is_needed).collect();
    }

    /// Keeps a film that goes by the clock where the show is until the first tick can read it: other files that come with
    /// the same version may take long. Gives whether it still does.
    fn follows(&self, state: &mut State) -> bool {
        let show = self.show.as_ref().filter(|_| state.tick == 0);
        let Some(time) = show.and_then(|show| show.time(self.now())) else {
            return false;
        };
        let [head] = &mut state.heads[..] else {
            return false;
        };
        let number = self.plan.number_in(time.as_secs_f64(), self.loops);
        let (there, onto) = (self.plan.place(number), head.onto);
        if there != head.place {
            (head.place, head.since) = (there, self.now());
            let by = |of: &&Ready| self.between(of.place, there);
            let ready = state.ready.iter().filter(|of| of.onto == onto);
            if let Some(last) = ready.filter(|of| by(of) >= 0).min_by_key(by) {
                state.shown = Some((last.place, onto));
            }
            self.forgets(state);
        }
        true
    }

    /// Waits until a picture is missing for a head; none when it is over.
    fn waits(&self, id: u64, work: &Work) -> Option<Lacks> {
        let mut state = locked(&self.state);
        loop {
            if state.is_over {
                return None;
            }
            let follows = self.follows(&mut state);
            let head = state.heads.iter().find(|head| head.id == id)?;
            if head
                .asked
                .is_some_and(|asked| asked.is_over(IDLE, self.now(), state.tick))
            {
                state.heads.retain(|head| head.id != id);
                self.forgets(&mut state);
                return None;
            }
            let (place, onto) = (head.place, head.onto);
            // A film that waits for its cue takes less memory.
            let ahead = if head.asked.is_some() {
                state.ahead(onto)
            } else {
                LEAST as isize
            };
            let is_missing = |by: &isize| {
                let there = self.beside(place, *by);
                there.is_some_and(|place| !state.is_there(place, onto))
            };
            let lacks = |first: usize, last: usize| Lacks {
                first,
                last,
                onto,
                jumps: head.jumps,
            };
            if head.is_backwards {
                // The one before it is unpacked from far before, and those between them on the way: so several at once.
                let missing: Vec<isize> = (0..=ahead).filter(|by| is_missing(&-by)).collect();
                if let Some(&first) = missing.first()
                    && (first <= 1 || missing.len() as isize > ahead / 2)
                {
                    let last = self.beside(place, -first)?;
                    let count = missing.len().min(last + 1);
                    return Some(lacks(last + 1 - count, last));
                }
            } else {
                // The one that is asked for now would come too late, but where the film stands. And whoever goes back
                // before what is ready may have to unpack all of that again, and the program is past it by then.
                let made = work.made.filter(|made| made.1 == head.jumps);
                let made = made.map(|made| self.between(place, made.0));
                let from = match made.filter(|by| (0..=ahead).contains(by)) {
                    _ if head.stands() || !is_missing(&0) => 0,
                    Some(by) => by + 1,
                    None => work.late as isize,
                };
                if let Some(by) = (from..=ahead).find(is_missing) {
                    let place = self.beside(place, by)?;
                    return Some(lacks(place, place));
                }
            }
            #[cfg(test)]
            state.resting.insert(id);
            let waits = if follows { FOLLOWS } else { IDLE };
            let waited = self.wakes.wait_timeout(state, waits);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// Goes on with the head that is nearest to this place. Where none is near, one goes there that the program does not
    /// need any more, or a new one, whose number it gives.
    fn asks(&self, state: &mut State, place: usize, onto: Onto, every: u64) -> Option<u64> {
        let (now, tick) = (self.now(), state.tick);
        let asked = Some(Read {
            at: now,
            tick,
            every,
        });
        let far = |head: &Head| self.between(head.place, place).unsigned_abs();
        let near = state.heads.iter_mut().filter(|head| head.onto == onto);
        let near = near.filter(|head| far(head) <= 2 * MOST);
        if let Some(head) = near.min_by_key(|head| far(head)) {
            let by = self.between(head.place, place);
            if by != 0 {
                // What it was about to unpack lies on the other side now.
                head.jumps += u64::from(by < 0 && !head.is_backwards);
                (head.is_backwards, head.since) = (by < 0, now);
            }
            (head.place, head.asked) = (place, asked);
            return None;
        }
        let is_full = state.heads.len() == HEADS;
        let is_free =
            |head: &Head| is_full || head.asked.is_none_or(|of| of.is_over(HELD, now, tick));
        let new = Head {
            id: state.count + 1,
            jumps: 0,
            place,
            onto,
            is_backwards: false,
            since: now,
            asked,
        };
        let oldest = state.heads.iter_mut().min_by_key(|head| head.asked_at());
        if let Some(head) = oldest.filter(|head| is_free(head)) {
            *head = Head {
                id: head.id,
                jumps: head.jumps + 1,
                ..new
            };
            self.forgets(state);
            return None;
        }
        state.count = new.id;
        state.heads.push(new);
        Some(state.count)
    }

    /// What the thread of a new head does.
    fn begins(&self, id: u64) {
        match opened(&*self.lies) {
            Ok(file) => self.works(id, self.how.begins(file, threads())),
            Err(problem) => {
                let mut state = locked(&self.state);
                let head = state.heads.iter().position(|head| head.id == id);
                if let Some(head) = head {
                    let place = state.heads.remove(head).place;
                    state.is_broken(place, self.plan.number(place), problem);
                }
            }
        }
    }
}

impl Inside for Film {
    fn stands(&self, number: usize, onto: Onto, every: u64) -> Option<usize> {
        let shared = &self.shared;
        let place = shared.plan.place(number);
        let mut state = locked(&shared.state);
        let new = shared.asks(&mut state, place, onto, every);
        #[cfg(test)]
        state.resting.clear();
        let is_ready = state.is_ready(place, onto);
        if is_ready {
            state.shows.retain(|shown| *shown != (place, onto));
            state.shows.push((place, onto));
        }
        let shown = state.shown.filter(|shown| shown.1 == onto);
        drop(state);
        shared.wakes.notify_all();
        if let Some(id) = new {
            let shared = Arc::clone(shared);
            std::thread::spawn(move || shared.begins(id));
        }
        match is_ready {
            true => Some(number),
            false => shown.map(|shown| self.shared.plan.number(shown.0)),
        }
    }

    fn first_number(&self, number: usize) -> usize {
        let plan = &self.shared.plan;
        plan.number(plan.place(number))
    }

    fn sample(&self, number: u64, rate: u32, loops: bool) -> Option<[f32; 2]> {
        self.sound.as_ref()?.sample(number, rate, loops)
    }

    fn ticks(&self) {
        if let Some(sound) = &self.sound {
            sound.ticks();
        }
        let mut state = locked(&self.shared.state);
        state.tick += 1;
        if let Some(last) = state.shows.pop() {
            state.was_shown();
            state.shown = Some(last);
            state.shows.clear();
        } else if state.tick == 3 && state.heads.iter().all(|head| head.asked.is_none()) {
            // It was only ready for the first tick of `main` that could read the film, which did not.
            state.shown = None;
        }
    }

    fn placed(&self, number: usize, onto: Onto) -> Option<Arc<Placed>> {
        let place = self.shared.plan.place(number);
        let state = locked(&self.shared.state);
        let mut ready = state.ready.iter();
        let ready = ready.find(|of| of.place == place && of.onto == onto)?;
        Some(Arc::clone(&ready.placed))
    }

    fn unreadable(&self) -> Vec<(usize, String)> {
        let mut untold = std::mem::take(&mut locked(&self.shared.state).untold);
        untold.extend(locked(&self.silent).take().map(|problem| (0, problem)));
        if let Some(sound) = &self.sound {
            // Where the sound is broken, by the picture that stands there.
            let problem = |(at, problem): (u64, String)| {
                let picture = self.shared.plan.number_at(at as f64);
                (picture, format!("its sound: {problem}"))
            };
            untold.extend(sound.sound.untold().map(problem));
        }
        untold
    }
}

impl Drop for Film {
    fn drop(&mut self) {
        locked(&self.shared.state).is_over = true;
        self.shared.wakes.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use fugator::blocks::{InBlocks, Kind, Texture};
    use fugator::medium::Fit;

    use super::*;
    use crate::container::{Cut, Sample};

    const ONTO: Onto = Onto {
        size: [4, 2],
        fit: Fit::Contain,
    };
    const COUNT: usize = 500;
    /// Every so many pictures one stands for itself.
    const WHOLE: usize = 250;
    const TICK: Duration = Duration::from_micros(16_667);

    /// A clock that only a test moves, and those who wait for it. So it does not matter to the tests how fast the
    /// computer is, nor how long it really sleeps.
    pub(super) struct Stage {
        begun: Instant,
        clock: Mutex<Clock>,
        moves: Condvar,
        /// How long it takes to unpack a picture.
        takes: Duration,
        /// How many unpack at once, and how many did at most.
        alive: Mutex<[usize; 2]>,
    }

    #[derive(Default)]
    struct Clock {
        now: Duration,
        /// When each of those who sleep wakes.
        wakes: Vec<Duration>,
        /// No one moves it any more, and no one waits for it.
        is_over: bool,
    }

    impl Stage {
        pub(super) fn now(&self) -> Instant {
            self.begun + locked(&self.clock).now
        }

        fn sleeps(&self) {
            let mut clock = locked(&self.clock);
            let wakes = clock.now + self.takes;
            clock.wakes.push(wakes);
            while clock.now < wakes && !clock.is_over {
                clock = self.moves.wait(clock).unwrap();
            }
        }
    }

    /// Unpacks pictures slowly, as those of a large film.
    pub(super) struct Slow {
        at: usize,
        stage: Arc<Stage>,
    }

    /// What each of them says.
    fn black() -> AsItCame {
        let block = Texture::of(Kind::Colours, &[0; 8]);
        let blocks = InBlocks::new([4, 2], vec![block], vec![0.0; 256].into());
        blocks.expect("no block is missing").into()
    }

    impl Slow {
        pub(super) fn new(stage: &Arc<Stage>) -> Slow {
            let mut all = locked(&stage.alive);
            all[0] += 1;
            all[1] = all[1].max(all[0]);
            let stage = Arc::clone(stage);
            Slow { at: 0, stage }
        }
    }

    impl Drop for Slow {
        fn drop(&mut self) {
            locked(&self.stage.alive)[0] -= 1;
        }
    }

    impl Unpack for Slow {
        fn unpack(&mut self, place: usize, is_wanted: &dyn Fn(usize) -> bool) -> Unpacked {
            let whole = place / WHOLE * WHOLE;
            if !(whole..=place).contains(&self.at) {
                self.at = whole;
            }
            while self.at <= place {
                if !is_wanted(self.at) {
                    return Ok(None);
                }
                self.stage.sleeps();
                self.at += 1;
            }
            Ok(Some(black()))
        }
    }

    /// A film on such a stage.
    struct Staged {
        film: Film,
        stage: Arc<Stage>,
    }

    /// A film of 20 seconds, each of whose pictures takes so many milliseconds.
    fn slow(takes: u64) -> Staged {
        let samples = (0..COUNT as i64).map(|k| Sample {
            at: 0,
            length: 0,
            shown: k,
            lasts: 1,
            is_whole: (k as usize).is_multiple_of(WHOLE),
        });
        let track = Track {
            packed: *b"none",
            size: [4, 2],
            described: Vec::new(),
            scale: 25,
            quarters: 0,
            samples: samples.collect(),
            cut: Cut::default(),
        };
        let order: Vec<u32> = (0..COUNT as u32).collect();
        let stage = Arc::new(Stage {
            begun: Instant::now(),
            clock: Mutex::default(),
            moves: Condvar::new(),
            takes: Duration::from_millis(takes),
            alive: Mutex::default(),
        });
        let shared = Shared {
            // Any file that is there.
            lies: Arc::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")),
            how: How::Test(Arc::clone(&stage)),
            plan: Plan::of(&track, &order).unwrap(),
            quarters: 0,
            loops: false,
            show: None,
            state: Mutex::default(),
            wakes: Condvar::new(),
        };
        let film = Film {
            shared: Arc::new(shared),
            sound: None,
            silent: Mutex::default(),
        };
        Staged { film, stage }
    }

    impl Staged {
        /// Waits until each thread sleeps or has nothing to do.
        fn settles(&self) {
            let begun = Instant::now();
            loop {
                let state = locked(&self.film.shared.state);
                let resting = state.heads.iter();
                let resting = resting.filter(|head| state.resting.contains(&head.id));
                if resting.count() + locked(&self.stage.clock).wakes.len() == state.heads.len() {
                    return;
                }
                drop(state);
                assert!(begun.elapsed() < Duration::from_secs(60), "it hangs");
                std::thread::yield_now();
            }
        }

        /// Moves the clock, and stops wherever someone wakes until all that comes from it is done.
        fn passes(&self, lasts: Duration) {
            let until = locked(&self.stage.clock).now + lasts;
            loop {
                self.settles();
                let mut clock = locked(&self.stage.clock);
                let next = clock.wakes.iter().min().copied();
                let Some(next) = next.filter(|&next| next <= until) else {
                    clock.now = until;
                    drop(clock);
                    self.looks_again();
                    return self.settles();
                };
                clock.now = next;
                clock.wakes.retain(|&wakes| wakes > next);
                self.stage.moves.notify_all();
                drop(clock);
                self.looks_again();
            }
        }

        /// Whoever goes by the clock has not seen yet that it was moved.
        fn looks_again(&self) {
            locked(&self.film.shared.state).resting.clear();
            self.film.shared.wakes.notify_all();
        }

        /// Asks in each tick for the picture that this says, and gives which one stood then.
        fn asked(&self, ticks: usize, of: impl Fn(usize) -> usize) -> Vec<Option<usize>> {
            let ticks = (0..ticks).map(|tick| {
                self.passes(TICK);
                self.film.ticks();
                self.film.stands(of(tick), ONTO, 1)
            });
            ticks.collect()
        }
    }

    impl Drop for Staged {
        fn drop(&mut self) {
            locked(&self.stage.clock).is_over = true;
            self.stage.moves.notify_all();
        }
    }

    /// FILE-06, MEDIA-06: what is not ready yet gives way to what was shown last before this tick of `show`, not to what
    /// is shown in it elsewhere.
    #[test]
    fn until_a_picture_is_ready_the_one_before_this_tick_stands() {
        let staged = slow(1);
        let film = &staged.film;
        assert_eq!(film.stands(5, ONTO, 1), None);
        assert_eq!(staged.asked(30, |_| 5).last(), Some(&Some(5)));
        film.ticks();
        assert_eq!(film.stands(6, ONTO, 1), Some(6));
        assert_eq!(film.stands(400, ONTO, 1), Some(5));
        assert!(film.placed(5, ONTO).is_some());
        film.ticks();
        assert_eq!(film.stands(400, ONTO, 1), Some(6));
        // A tick in which no one reads the film changes nothing.
        film.ticks();
        film.ticks();
        assert_eq!(film.stands(400, ONTO, 1), Some(6));
    }

    /// MEDIA-02: other files that come with the same version may take long.
    #[test]
    fn a_film_that_goes_by_the_clock_follows_it_until_a_tick_can_read_it() {
        for is_read in [true, false] {
            let mut staged = slow(1);
            let begun = staged.stage.now();
            let show = Show::default();
            let shared = Arc::get_mut(&mut staged.film.shared).unwrap();
            shared.show = Some(show.clone());
            locked(&shared.state).heads.push(Head {
                id: 0,
                jumps: 0,
                place: 0,
                onto: ONTO,
                is_backwards: false,
                since: begun,
                asked: None,
            });
            let works = Arc::clone(&staged.film.shared);
            std::thread::spawn(move || works.begins(0));
            // It has gone on for two seconds, and the first tick that can read the film comes half a second later. By then
            // the film has looked so many times where the show is.
            show.begins(begun - Duration::from_secs(2));
            for _ in 0..62 {
                staged.passes(FOLLOWS);
            }
            let film = &staged.film;
            film.ticks();
            if is_read {
                assert_eq!(film.stands(62, ONTO, 1), Some(62));
                // Nor has a tick to unpack it before it is known who reads it.
                assert!(film.placed(62, ONTO).unwrap().is_unpacked());
            } else {
                // Whoever reads it only later has seen nothing of it.
                film.ticks();
                film.ticks();
                assert_eq!(film.stands(400, ONTO, 1), None);
            }
        }
    }

    /// As long as someone reads its texels here, a film unpacks the pictures that follow to their texels in its own threads,
    /// and else it leaves that to the device that shows them.
    #[test]
    fn a_film_unpacks_to_texels_only_what_is_read_here() {
        let film = slow(1);
        let tick = Cell::new(0);
        // Shows it for so many ticks, and gives the picture that stands then.
        let shows = |ticks: usize| {
            let begin = tick.replace(tick.get() + ticks);
            let place = |tick: usize| (begin + tick) * 25 / 60;
            let stood = film.asked(ticks, place).last().copied().flatten();
            let placed = film.film.placed(stood.expect("one stands"), ONTO);
            placed.expect("it stays for the tick")
        };
        // It is not known yet who reads it.
        assert!(shows(UNREAD[0]).is_unpacked());
        assert!(!shows(60).is_unpacked());
        // The first one is unpacked where it is read, and those that follow before.
        let read = shows(1);
        read.texel(0, 0);
        assert!(read.is_unpacked());
        assert!(shows(20).is_unpacked());
        assert!(shows(UNREAD[1] - 20).is_unpacked());
        assert!(!shows(60).is_unpacked());
        // Where no one shows the film for a while nothing is learned.
        shows(1).texel(0, 0);
        shows(20);
        for _ in 0..UNREAD[1] {
            film.passes(TICK);
            film.film.ticks();
        }
        assert!(shows(20).is_unpacked());
    }

    /// A small raster whose texels no device makes says nothing of who reads the others.
    #[test]
    fn a_small_raster_does_not_say_who_reads_the_film() {
        for (side, is_learned) in [(64, true), (128, false)] {
            let texture = Texture::of(Kind::Colours, &vec![0; side * side / 2]);
            let size = [side as u32; 2];
            let blocks = InBlocks::new(size, vec![texture], vec![0.0; 256].into());
            let onto = Onto {
                size: [1, 1],
                ..ONTO
            };
            let placed = laid(blocks.unwrap().into(), 0, onto);
            placed.texel(0, 0);
            let place = 0;
            let mut state = State {
                ready: vec![Ready {
                    place,
                    onto,
                    placed,
                }],
                ..State::default()
            };
            state.was_shown();
            assert_eq!(state.was_read, is_learned, "{side}");
        }
    }

    /// A film takes as much memory as it may, and what stays of a picture beside its texels counts, too.
    #[test]
    fn fewer_pictures_are_ready_where_each_takes_more() {
        let onto = Onto {
            size: [1920, 1080],
            ..ONTO
        };
        let ahead = |beside: usize| {
            let state = State {
                beside,
                ..State::default()
            };
            state.ahead(onto) as usize
        };
        let texels = 8 * 1920 * 1080;
        for beside in [0, 1920 * 1080, 3840 * 2160, 7680 * 4320] {
            let all = ahead(beside) + 2;
            assert!(all * (texels + beside) <= READY, "{beside}: {all}");
        }
        assert!(ahead(7680 * 4320) < ahead(0));
        assert_eq!(ahead(READY), LEAST);
    }

    /// One that its file turns is unpacked here in any case.
    #[test]
    fn a_picture_that_is_turned_does_not_stay_in_blocks() {
        for quarters in 0..4 {
            let placed = laid(black(), quarters, ONTO);
            assert_eq!(placed.packed().is_some(), quarters == 0);
        }
    }

    #[test]
    fn a_film_stands_at_its_end_also_soon_after_a_jump() {
        // The way there takes one second, and by then the program is past the end.
        let film = slow(4);
        let stood = film.asked(150, |tick| (480 + tick * 25 / 60).min(COUNT - 1));
        assert_eq!(stood.last(), Some(&Some(COUNT - 1)));
    }

    #[test]
    fn a_film_that_is_stopped_soon_after_a_jump_shows_where() {
        let film = slow(4);
        let stood = film.asked(150, |tick| 425 + (tick * 25 / 60).min(12));
        assert_eq!(stood.last(), Some(&Some(437)));
    }

    #[test]
    fn a_film_stands_only_once_at_a_jump() {
        for (takes, by) in [(4, 390), (8, 340), (14, 290)] {
            let film = slow(takes);
            let place = |tick: usize| tick * 25 / 60 + if tick < 20 { 0 } else { by };
            let stood = film.asked(200, place);
            let is_right = |tick: &usize| stood[*tick] == Some(place(*tick));
            let first = (20..200).find(is_right).expect("it never goes on");
            let missed = (first..200).filter(|tick| !is_right(tick)).count();
            assert_eq!(missed, 0, "{takes} ms: after {first}");
        }
    }

    #[test]
    fn a_film_that_goes_back_a_little_stands_there_soon() {
        let film = slow(1);
        let place = |tick: usize| 260 + if tick < 60 { tick / 3 } else { tick / 3 - 10 };
        let stood = film.asked(90, place);
        let right: Vec<Option<usize>> = (75..90).map(|tick| Some(place(tick))).collect();
        assert_eq!(stood[75..], right);
    }

    #[test]
    fn few_unpack_a_film_that_jumps_in_each_tick() {
        let film = slow(1);
        let stage = Arc::clone(&film.stage);
        film.asked(60, |tick| tick * 197 % COUNT);
        let stood = film.asked(60, |_| 300);
        assert_eq!(stood.last(), Some(&Some(300)));
        let most = locked(&stage.alive)[1];
        assert!(most <= HEADS, "{most}");
        // And none is left when no one has the film any more.
        drop(film);
        let begun = Instant::now();
        while locked(&stage.alive)[0] > 0 {
            assert!(begun.elapsed() < Duration::from_secs(60), "it hangs");
            std::thread::yield_now();
        }
    }

    #[test]
    fn slow_ticks_find_the_pictures_of_a_film_ready() {
        let film = slow(2);
        let mut stood = Vec::new();
        for tick in 0..8 {
            film.film.ticks();
            stood.push(film.film.stands(tick * 8, ONTO, 1));
            // Longer than a place is held where no one asks.
            film.passes(HELD + TICK);
        }
        let right: Vec<Option<usize>> = (0..8).map(|tick| Some(tick * 8)).collect();
        assert_eq!(stood[2..], right[2..]);
    }
}
