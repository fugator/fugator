//! What a `Video` shows. The program asks for a picture in each tick; threads unpack those that follow it before it needs
//! them, and until one is there the last one stands (FILE-06).

use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use fugator::media::{Opened, Opening};
use fugator::medium::{Inside, Medium, Onto, Picture, Placed};

use crate::container::{Container, Track};
use crate::h264::{self, H264};
use crate::hap::{self, Hap};
use crate::plan::Plan;
use crate::sound::Sound;
use crate::{guarded, locked, threads};

/// How much memory the pictures take that are ready for one place in the film, in bytes, and how many there are at least
/// and at most.
const READY: usize = 1 << 28;
const LEAST: usize = 3;
const MOST: usize = 12;
/// At how many places of one film pictures are made ready at once: a program may show it now and as it was before.
const HEADS: usize = 4;
/// How long a place is held where the program does not ask any more.
const HELD: Duration = Duration::from_millis(250);
/// After how long a film that the program does not read any more gives its memory back.
const IDLE: Duration = Duration::from_secs(1);

/// Unpacks the pictures of a film.
pub(crate) trait Unpack: Send {
    /// The picture at this place among all the pictures of the file, in the order in which they are shown. It is fast for
    /// the one behind the last one it gave.
    fn unpack(&mut self, place: usize) -> Result<Box<dyn Picture + Send>, String>;
}

/// How the pictures of a file are packed.
enum How {
    H264(Arc<h264::Stream>),
    Hap(Arc<hap::Stream>),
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
        }
    }
}

/// A film that is open. When it is dropped, its threads end.
pub(crate) struct Film {
    shared: Arc<Shared>,
    /// None where it has no sound, or one that is not read.
    pub(crate) sound: Option<Arc<Sound>>,
    /// Why that is so, as long as no one was told.
    silent: Mutex<Option<String>>,
}

struct Shared {
    file: PathBuf,
    how: How,
    plan: Plan,
    /// By how many quarters its pictures are turned clockwise.
    quarters: u8,
    loops: bool,
    state: Mutex<State>,
    /// Told when a place was asked for, and when all is over.
    wakes: Condvar,
}

#[derive(Default)]
struct State {
    heads: Vec<Head>,
    ready: Vec<Ready>,
    /// The place that was shown last.
    shown: Option<(usize, Onto)>,
    /// Places whose pictures no one can unpack.
    broken: Vec<usize>,
    /// Numbers of those that no one was told of.
    untold: Vec<(usize, String)>,
    /// How many heads there were.
    count: u64,
    is_over: bool,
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
}

/// A place in the film from which on the program goes on.
struct Head {
    /// Its number, by which its thread knows it.
    id: u64,
    place: usize,
    onto: Onto,
    is_backwards: bool,
    /// When the program asked here last; none before it asks for the first time.
    asked: Option<Instant>,
}

struct Ready {
    place: usize,
    onto: Onto,
    placed: Arc<Placed>,
}

impl fmt::Debug for Shared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut f = f.debug_struct("Shared");
        f.field("file", &self.file).finish_non_exhaustive()
    }
}

impl fmt::Debug for Film {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.shared.fmt(f)
    }
}

/// The films that are open: when a file is replaced, the film goes on where it stands.
#[derive(Debug, Default)]
pub(crate) struct Films {
    open: Mutex<HashMap<PathBuf, Weak<Shared>>>,
}

impl Films {
    /// Reads a `Video`.
    pub(crate) fn film(&self, of: &Opening<'_>) -> Result<Opened, String> {
        let mut file = File::open(of.path).map_err(|problem| problem.to_string())?;
        let container = Container::of(&mut file)?;
        let track = container.pictures;
        let track = track.ok_or("it has no pictures, only sound")?;
        // A film whose sound is not read is shown all the same.
        let sound = container.sound.map(|cut| Sound::of(of.path, cut));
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
        let first = unpacks.unpack(plan.in_the_file(0))?;
        let mut size = first.size();
        if quarters % 2 == 1 {
            size.reverse();
        }
        let onto = Onto {
            size: of.size.unwrap_or(size),
            fit: of.fit,
        };
        let ready = |place: usize, picture: &dyn Picture| Ready {
            place,
            onto,
            placed: laid(picture, quarters, onto),
        };
        let mut state = State {
            ready: vec![ready(0, &*first)],
            ..State::default()
        };
        let mut place = 0;
        let before = locked(&self.open).get(of.path).and_then(Weak::upgrade);
        if let Some(seconds) = before.and_then(|before| before.stands_at()) {
            let there = plan.place(plan.number_at(seconds));
            if let Ok(picture) = unpacks.unpack(plan.in_the_file(there)) {
                place = there;
                state.ready.push(ready(place, &*picture));
                state.shown = Some((place, onto));
            }
        }
        state.heads.push(Head {
            id: 0,
            place,
            onto,
            is_backwards: false,
            asked: None,
        });
        let (rate, count) = (plan.rate, plan.count);
        let shared = Arc::new(Shared {
            file: of.path.to_path_buf(),
            how,
            plan,
            quarters,
            loops: of.loops,
            state: Mutex::new(state),
            wakes: Condvar::new(),
        });
        let mut open = locked(&self.open);
        open.retain(|_, film| film.strong_count() > 0);
        open.insert(of.path.to_path_buf(), Arc::downgrade(&shared));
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

/// Lays a picture on a raster and turns it.
fn laid(picture: &dyn Picture, quarters: u8, onto: Onto) -> Arc<Placed> {
    let [width, height] = onto.size;
    let lies = match quarters % 2 {
        1 => [height, width],
        _ => [width, height],
    };
    let placed = Placed::of(picture, Onto { size: lies, ..onto }, threads());
    Arc::new(placed.turned(quarters))
}

impl Shared {
    /// The place so many pictures behind this one, or before it; none beyond the ends of a film that does not begin again.
    fn beside(&self, place: usize, by: isize) -> Option<usize> {
        let count = self.plan.shown() as isize;
        let place = place as isize + by;
        match self.loops {
            true => Some(place.rem_euclid(count) as usize),
            false => (0..count).contains(&place).then_some(place as usize),
        }
    }

    /// Where the program shows the film, in seconds since its begin; none where it does not.
    fn stands_at(&self) -> Option<f64> {
        let state = locked(&self.state);
        let heads = state.heads.iter().filter(|head| head.asked.is_some());
        let head = heads.max_by_key(|head| head.asked)?;
        let [pictures, seconds] = self.plan.rate.map(f64::from);
        Some(self.plan.number(head.place) as f64 * seconds / pictures)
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

    /// Whether a picture is needed soon, or was just shown.
    fn is_needed(&self, state: &State, place: usize, onto: Onto) -> bool {
        let is_near = |head: &Head| {
            let by = self.between(head.place, place);
            let by = if head.is_backwards { -by } else { by };
            head.onto == onto && (-1..=ahead(onto)).contains(&by)
        };
        state.shown == Some((place, onto)) || state.heads.iter().any(is_near)
    }

    /// Makes pictures ready for a head until the program does not ask there any more.
    fn works(&self, id: u64, mut unpacks: Box<dyn Unpack>) {
        // By how many pictures it is too slow: one that is ready only when the program is past it is never shown.
        let mut late = 0;
        while let Some(wanted) = self.waits(id, late) {
            let (first, last, onto) = wanted;
            for place in first..=last {
                if locked(&self.state).is_there(place, onto) {
                    continue;
                }
                let unpacks = &mut unpacks;
                let placed = guarded(|| {
                    let picture = unpacks.unpack(self.plan.in_the_file(place))?;
                    Ok(laid(&*picture, self.quarters, onto))
                });
                let mut state = locked(&self.state);
                match placed {
                    Ok(placed) => state.ready.push(Ready {
                        place,
                        onto,
                        placed,
                    }),
                    Err(why) => {
                        // Those behind a broken one fail with it, and it is told once.
                        if !state.broken.contains(&place.wrapping_sub(1)) {
                            state.untold.push((self.plan.number(place), why));
                        }
                        state.broken.push(place);
                    }
                }
                let Some(head) = state.heads.iter().find(|head| head.id == id) else {
                    return;
                };
                let by = self.between(head.place, place);
                late = match head.is_backwards || by >= 0 {
                    true => late.saturating_sub(1),
                    false => by.unsigned_abs().min(ahead(onto) as usize - 1) + 1,
                };
                self.forgets(&mut state);
            }
        }
    }

    /// Drops the pictures that no one needs any more.
    fn forgets(&self, state: &mut State) {
        let ready = std::mem::take(&mut state.ready);
        let is_needed = |of: &Ready| self.is_needed(state, of.place, of.onto);
        state.ready = ready.into_iter().filter(is_needed).collect();
    }

    /// Waits until a picture is missing for a head: from which place on, and up to which one; none when it is over.
    fn waits(&self, id: u64, late: usize) -> Option<(usize, usize, Onto)> {
        let mut state = locked(&self.state);
        loop {
            if state.is_over {
                return None;
            }
            let head = state.heads.iter().find(|head| head.id == id)?;
            if head.asked.is_some_and(|asked| asked.elapsed() > IDLE) {
                state.heads.retain(|head| head.id != id);
                self.forgets(&mut state);
                return None;
            }
            let (place, onto) = (head.place, head.onto);
            // A film that waits for its cue takes less memory.
            let ahead = if head.asked.is_some() {
                ahead(onto)
            } else {
                LEAST as isize
            };
            let is_missing = |by: &isize| {
                let there = self.beside(place, *by);
                there.is_some_and(|place| !state.is_there(place, onto))
            };
            if head.is_backwards {
                // The one before it is unpacked from far before, and those between them on the way: so several at once.
                let missing: Vec<isize> = (0..=ahead).filter(|by| is_missing(&-by)).collect();
                if let Some(&first) = missing.first()
                    && (first <= 1 || missing.len() as isize > ahead / 2)
                {
                    let last = self.beside(place, -first)?;
                    let count = missing.len().min(last + 1);
                    return Some((last + 1 - count, last, onto));
                }
            } else {
                // The one that is asked for now comes too late.
                let from = if is_missing(&0) { late as isize } else { 0 };
                if let Some(by) = (from..=ahead).find(is_missing) {
                    let place = self.beside(place, by)?;
                    return Some((place, place, onto));
                }
            }
            let waited = self.wakes.wait_timeout(state, IDLE);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// Goes on with the head that is nearest to this place, or with a new one, whose number it gives.
    fn asks(&self, state: &mut State, place: usize, onto: Onto, now: Instant) -> Option<u64> {
        let is_held = |head: &Head| head.asked.is_none_or(|asked| now - asked <= HELD);
        state.heads.retain(is_held);
        let far = |head: &Head| self.between(head.place, place).unsigned_abs();
        let near = state.heads.iter_mut().filter(|head| head.onto == onto);
        let near = near.filter(|head| far(head) <= 2 * MOST);
        if let Some(head) = near.min_by_key(|head| far(head)) {
            match self.between(head.place, place) {
                0 => {}
                by => head.is_backwards = by < 0,
            }
            (head.place, head.asked) = (place, Some(now));
            return None;
        }
        if state.heads.len() == HEADS {
            let oldest = (0..HEADS).min_by_key(|&k| state.heads[k].asked)?;
            state.heads.remove(oldest);
        }
        state.count += 1;
        state.heads.push(Head {
            id: state.count,
            place,
            onto,
            is_backwards: false,
            asked: Some(now),
        });
        Some(state.count)
    }
}

/// How many pictures are ready behind the one that stands.
fn ahead(onto: Onto) -> isize {
    let bytes = onto
        .size
        .iter()
        .map(|&side| side as usize)
        .product::<usize>()
        * 8;
    (READY / bytes.max(1)).clamp(LEAST, MOST) as isize
}

impl Inside for Film {
    fn stands(&self, number: usize, onto: Onto) -> Option<usize> {
        let shared = &self.shared;
        let place = shared.plan.place(number);
        let mut state = locked(&shared.state);
        let new = shared.asks(&mut state, place, onto, Instant::now());
        if state.is_ready(place, onto) {
            state.shown = Some((place, onto));
        }
        let shown = state.shown.filter(|shown| shown.1 == onto);
        drop(state);
        shared.wakes.notify_all();
        if let Some(id) = new {
            let shared = Arc::clone(shared);
            std::thread::spawn(move || {
                if let Ok(file) = File::open(&shared.file) {
                    let unpacks = shared.how.begins(file, threads());
                    shared.works(id, unpacks);
                }
            });
        }
        shown.map(|shown| self.shared.plan.number(shown.0))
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
            untold.extend(sound.untold().map(problem));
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
