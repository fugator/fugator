//! Tapes that run, jump and stop, as sound and as MIDI, held against where they really are. What each has to give is a
//! relation to the tape, not a value (AGENTS.md rule 30).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::label::{Label, Numbers};
use super::*;
use crate::media::Heard;

/// How many samples a second has here.
const RATE: u32 = 48_000;
/// How many come at once.
const BLOCK: usize = 256;

/// Which numbers a second of the tape has, and how many pictures one has at normal speed.
#[derive(Clone, Copy, Debug)]
struct Kind {
    numbers: Numbers,
    real: f64,
}

const KINDS: [Kind; 6] = [
    Kind {
        numbers: Numbers::All(24),
        real: 24_000.0 / 1001.0,
    },
    Kind {
        numbers: Numbers::All(24),
        real: 24.0,
    },
    Kind {
        numbers: Numbers::All(25),
        real: 25.0,
    },
    Kind {
        numbers: Numbers::All(30),
        real: 30_000.0 / 1001.0,
    },
    Kind {
        numbers: Numbers::Dropped,
        real: 30_000.0 / 1001.0,
    },
    Kind {
        numbers: Numbers::All(30),
        real: 30.0,
    },
];
const FILM: Kind = KINDS[2];

impl Kind {
    fn count(self) -> i64 {
        match self.numbers {
            Numbers::All(count) => count.into(),
            Numbers::Dropped => 30,
        }
    }

    /// The name of the picture that has so many before it.
    fn label(self, picture: i64) -> Label {
        let mut picture = picture;
        if let Numbers::Dropped = self.numbers {
            // Ten minutes have 17982 pictures, and each minute of them but the first lacks two numbers.
            let (tens, rest) = (picture / 17_982, picture % 17_982);
            picture += 18 * tens + if rest > 1 { 2 * ((rest - 2) / 1798) } else { 0 };
        }
        let seconds = picture / self.count();
        Label {
            hours: (seconds / 3600 % 24) as u8,
            minutes: (seconds / 60 % 60) as u8,
            seconds: (seconds % 60) as u8,
            picture: (picture % self.count()) as u8,
        }
    }

    /// The time at which the tape is there, in seconds.
    fn time(self, place: f64) -> f64 {
        match self.numbers {
            Numbers::All(count) => place / f64::from(count),
            Numbers::Dropped => place * 1001.0 / 30_000.0,
        }
    }

    /// The bits of a picture as sound.
    fn bits(self, picture: i64) -> u128 {
        let Label {
            hours,
            minutes,
            seconds,
            picture,
        } = self.label(picture);
        let digits = [(picture, 0), (seconds, 16), (minutes, 32), (hours, 48)];
        let digits =
            digits.map(|(of, at)| u128::from(of % 10) << at | u128::from(of / 10) << (at + 8));
        let drops = u128::from(matches!(self.numbers, Numbers::Dropped)) << 10;
        let bits = digits.into_iter().fold(drops, |all, of| all | of) | 0b1011_1111_1111_1100 << 64;
        // Each picture ends at the level at which it began.
        bits | u128::from(bits.count_ones() % 2) << 27
    }
}

/// At which picture the tape is after so many seconds, with the part of it that has gone by; none where it is silent.
type Tape<'t> = &'t dyn Fn(f64) -> Option<f64>;

/// The sound of the tape at this moment.
fn sounds(tape: Tape, kind: Kind, seconds: f64) -> f32 {
    let Some(place) = tape(seconds) else {
        return 0.0;
    };
    let bits = kind.bits(place.floor() as i64);
    let within = place.fract() * 80.0;
    let bit = (within as u32).min(79);
    let ones = (bits & ((1 << bit) - 1)).count_ones();
    let is_in_its_second_half = bits >> bit & 1 == 1 && within.fract() >= 0.5;
    match (bit + ones + u32::from(is_in_its_second_half)) % 2 {
        0 => 1.0,
        _ => -1.0,
    }
}

/// The samples and messages that have come and that nobody has asked for yet.
#[derive(Clone)]
struct Came<T>(Arc<Mutex<Vec<T>>>);

impl<T> Came<T> {
    fn new() -> Came<T> {
        Came(Arc::default())
    }

    fn comes(&self, of: T) {
        self.0.lock().unwrap().push(of);
    }

    fn all(&self) -> Vec<T> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

impl Line for Came<Heard> {
    fn says(&self) -> String {
        String::new()
    }

    fn rate(&self) -> u32 {
        RATE
    }

    fn hears(&mut self) -> Vec<Heard> {
        self.all()
    }

    fn problem(&mut self) -> Option<String> {
        None
    }
}

impl Instruments for Came<Midi> {
    fn says(&self) -> String {
        String::new()
    }

    fn hears(&mut self) -> Vec<Midi> {
        self.all()
    }

    fn problem(&mut self) -> Option<String> {
        None
    }
}

fn followed(from: From, since: Instant) -> Followed {
    Followed {
        from,
        follower: Follower::default(),
        since,
        heard: None,
    }
}

fn after(since: Instant, seconds: f64) -> Instant {
    since + Duration::from_secs_f64(seconds)
}

/// Numbers that look like chance.
fn chance(count: usize) -> f64 {
    (count as f64 * 12.9898)
        .sin()
        .mul_add(43_758.545, 0.0)
        .rem_euclid(1.0)
}

/// Where the show is 60 times a second, each with when that was: with how many seconds, and at which place.
struct Shown {
    places: Vec<(f64, f64)>,
    /// What the device delivered, and when.
    readings: Vec<(f64, Reading)>,
}

/// Plays the tape for so many seconds, and asks the device in each tick of a show.
fn shown(mut of: Followed, seconds: f64, mut plays: impl FnMut(f64)) -> Shown {
    let since = of.since;
    let mut shown = Shown {
        places: Vec::new(),
        readings: Vec::new(),
    };
    for tick in 1..(seconds * 60.0) as u32 {
        let now = f64::from(tick) / 60.0;
        plays(now);
        let new = of.reads(after(since, now)).into_iter();
        shown.readings.extend(new.map(|of| (now, of)));
        if let Some((sent, Reading { at, speed })) = shown.readings.last() {
            let value = reading(i64::try_from(*at).unwrap(), *speed);
            let gone = ((now - sent) * SECOND as f64) as i128;
            let place = place(&value, gone.min(SILENT));
            shown.places.push((now, place as f64 / SECOND as f64));
        }
    }
    shown
}

/// Hears the tape as sound, this loud, beside noise and from this offset.
fn through_sound(tape: Tape, kind: Kind, seconds: f64, sound: [f32; 3]) -> Shown {
    through_input(tape, kind, seconds, sound, &|_| true)
}

/// The same with an input of which only those blocks come that end at such a time.
fn through_input(
    tape: Tape,
    kind: Kind,
    seconds: f64,
    [level, noise, offset]: [f32; 3],
    comes: &dyn Fn(f64) -> bool,
) -> Shown {
    let (came, since) = (Came::new(), Instant::now());
    let reader = ltc::Reader::of(RATE);
    let device = followed(From::Sound(Box::new(came.clone()), reader), since);
    let mut count = 0;
    shown(device, seconds, |now| {
        let at = |count: usize| count as f64 / f64::from(RATE);
        while at(count + BLOCK) <= now {
            let samples = (count..count + BLOCK).map(|k| {
                let noise = noise * (chance(k) as f32 * 2.0 - 1.0);
                level * sounds(tape, kind, at(k)) + noise + offset
            });
            let samples = samples.collect();
            count += BLOCK;
            let ended = after(since, at(count));
            if comes(at(count)) {
                came.comes(Heard { samples, ended });
            }
        }
    })
}

const CLEAN: [f32; 3] = [0.5, 0.0, 0.0];

/// Hears the tape over MIDI, each message up to a millisecond late.
fn through_midi(tape: Tape, kind: Kind, seconds: f64) -> Shown {
    through_cable(tape, kind, seconds, 0.001)
}

/// The same, each message up to so many seconds late.
fn through_cable(tape: Tape, kind: Kind, seconds: f64, latest: f64) -> Shown {
    let (came, since) = (Came::new(), Instant::now());
    let on = Box::new(came.clone());
    let device = followed(From::Midi(on, Senders::of(None)), since);
    let (mut count, mut last) = (0_u32, None);
    shown(device, seconds, |now| {
        // The begin of a quarter to the tenth of a millisecond.
        while f64::from(count) / 10_000.0 <= now {
            let at = f64::from(count) / 10_000.0;
            count += 1;
            let quarter = tape(at).map(|place| (place * 4.0).floor() as i64);
            let before = std::mem::replace(&mut last, quarter);
            let (Some(quarter), Some(before)) = (quarter, before) else {
                continue;
            };
            if quarter != before {
                // Backwards one begins at its other end.
                let quarter = quarter + i64::from(quarter < before);
                let late = chance(count as usize) * latest;
                came.comes(Midi::Quarter {
                    from: 0,
                    says: says(kind, quarter),
                    at: after(since, at + late),
                });
            }
        }
    })
}

/// What the message for a quarter says: eight of them name the time of the picture at which the first one stands.
fn says(kind: Kind, quarter: i64) -> u8 {
    let Label {
        hours,
        minutes,
        seconds,
        picture,
    } = kind.label(quarter.div_euclid(8) * 2);
    let numbers = match kind.numbers {
        Numbers::All(24) => 0,
        Numbers::All(25) => 1,
        Numbers::Dropped => 2,
        Numbers::All(_) => 3,
    };
    let number = quarter.rem_euclid(8) as u8;
    let parts = [picture, seconds, minutes, hours | numbers << 5].map(|of| [of & 15, of >> 4]);
    number << 4 | parts[usize::from(number / 2)][usize::from(number % 2)]
}

impl Shown {
    /// How far the show was from the tape at most, from this second on.
    fn off(&self, tape: Tape, kind: Kind, from: f64) -> f64 {
        let places = self.places.iter().filter(|(now, _)| *now >= from);
        assert!(!self.readings.is_empty());
        let off = places.filter_map(|(now, place)| Some((kind.time(tape(*now)?) - place).abs()));
        off.fold(0.0, f64::max)
    }

    fn never_goes_back(&self) -> bool {
        self.places.is_sorted_by(|(_, a), (_, b)| a <= b)
    }
}

/// TC-04, TC-15 to TC-18: a show is where the tape is, to two milliseconds, and it never goes back; an hour begins on the
/// way, as there the numbers jump that are missing.
#[test]
fn a_show_is_where_the_tape_is() {
    for kind in KINDS {
        let begins = (3595.0 / kind.time(1.0)).floor() + 0.37;
        let tape = |now: f64| Some(begins + now * kind.real);
        for sound in [CLEAN, [-0.02, 0.001, 0.3], [0.8, 0.06, 0.0]] {
            let shown = through_sound(&tape, kind, 8.0, sound);
            assert!(shown.never_goes_back(), "{kind:?} {sound:?}");
            let off = shown.off(&tape, kind, 1.2);
            assert!(off < 0.002, "{kind:?} {sound:?}: {off}");
        }
        let shown = through_midi(&tape, kind, 8.0);
        assert!(shown.never_goes_back(), "{kind:?}");
        let off = shown.off(&tape, kind, 1.2);
        assert!(off < 0.002, "{kind:?}: {off}");
    }
}

/// TC-04, TC-17: so it is with a tape that runs too fast, too slowly or backwards.
#[test]
fn a_tape_may_run_as_it_likes() {
    for speed in [1.06, 0.9, 0.5, -1.0] {
        let tape = |now: f64| Some(3000.2 + now * 25.0 * speed);
        for shown in [
            through_sound(&tape, FILM, 6.0, CLEAN),
            through_midi(&tape, FILM, 6.0),
        ] {
            // How many pictures a second has shows only at the end of the first one.
            let off = shown.off(&tape, FILM, 3.0);
            assert!(off < 0.002, "{speed}: {off}");
            let (_, last) = shown.readings.last().unwrap();
            assert!((f64::from(last.speed) - speed).abs() < 0.02, "{last:?}");
        }
    }
}

/// TC-19, TC-20: where it goes on elsewhere, the show is there within a quarter of a second.
#[test]
fn a_show_jumps_with_the_tape() {
    let tape = |now: f64| Some(if now < 3.0 { 3250.1 } else { 700.3 } + now * 25.0);
    for shown in [
        through_sound(&tape, FILM, 5.0, CLEAN),
        through_midi(&tape, FILM, 5.0),
    ] {
        assert!(shown.off(&tape, FILM, 3.25) < 0.002);
        // And on the way it is at no third place.
        for (now, place) in &shown.places {
            let is_at = |before: f64| (FILM.time(before + now * 25.0) - place).abs() < 0.1;
            assert!(is_at(3250.1) || is_at(700.3), "{now}: {place}");
        }
    }
}

/// TC-07, TC-23: where it stops, the show goes on as fast as the tape did, and stands two seconds later. Where it comes
/// back, the show is there again.
#[test]
fn a_show_goes_on_for_a_while() {
    let tape = |now: f64| (!(3.0..7.0).contains(&now)).then_some(1000.2 + now * 25.0);
    let goes_on = |now: f64| Some(1000.2 + now * 25.0);
    for shown in [
        through_sound(&tape, FILM, 9.0, CLEAN),
        through_midi(&tape, FILM, 9.0),
    ] {
        let until = |from: f64, to: f64| Shown {
            places: shown
                .places
                .iter()
                .filter(|(now, _)| (from..to).contains(now))
                .copied()
                .collect(),
            readings: shown.readings.clone(),
        };
        assert!(until(1.2, 5.0).off(&goes_on, FILM, 0.0) < 0.002);
        let stands = until(5.3, 7.0).places;
        assert!(stands.iter().all(|(_, place)| *place == stands[0].1));
        assert!(shown.off(&tape, FILM, 7.3) < 0.002);
    }
}

/// TC-07, TC-23: an input that says nothing of it, but gives nothing more, is like one that is silent. When it is known to
/// be gone, the show does not go on once more.
#[test]
fn a_show_stands_where_an_input_stalls() {
    let tape = |now: f64| Some(1000.2 + now * 25.0);
    let mut stalls = through_input(&tape, FILM, 7.0, CLEAN, &|at| at < 3.0);
    let stands = |of: &(f64, f64)| of.0 > 5.3;
    let last = stalls.places.pop().unwrap();
    assert!(
        stalls
            .places
            .iter()
            .filter(|of| stands(of))
            .all(|of| of.1 == last.1)
    );
    stalls.places.retain(|(now, _)| *now < 5.0);
    assert!(stalls.off(&tape, FILM, 1.2) < 0.002);
    let after = stalls.readings.iter().filter(|(now, _)| *now > 3.0);
    assert_eq!(after.count(), 1);
}

/// TC-15, TC-20: a picture that a click takes away changes nothing, also the last one of a second, after which one could
/// take the tape for one with fewer pictures.
#[test]
fn a_lost_picture_changes_nothing() {
    for lost in [1080.0, 1099.0, 1100.0] {
        let tape = |now: f64| Some(1000.2 + now * 25.0);
        let clicks = |now: f64| tape(now).filter(|at| !(lost + 0.4..lost + 0.5).contains(at));
        let shown = through_sound(&clicks, FILM, 7.0, CLEAN);
        assert!(shown.off(&tape, FILM, 1.2) < 0.002, "{lost}");
        assert!(shown.never_goes_back());
    }
}

/// TC-17: over a slow cable the show is as far off as the messages are late, but never goes back.
#[test]
fn a_slow_cable_moves_no_show_back() {
    for kind in KINDS {
        let tape = |now: f64| Some(1000.2 + now * kind.real);
        let shown = through_cable(&tape, kind, 8.0, 0.009);
        assert!(shown.never_goes_back(), "{kind:?}");
        assert!(shown.off(&tape, kind, 1.2) < 0.012, "{kind:?}");
    }
}

/// Neither silence nor music is a timecode, nor is one whose bits do not fit.
#[test]
fn a_sound_is_no_timecode() {
    let mut reader = ltc::Reader::of(RATE);
    let music = (0..RATE * 20).map(|k| {
        let now = f64::from(k) / f64::from(RATE);
        let swept = (now * 2764.6 * (1.0 + (now * 0.3).sin() * 0.3)).sin();
        let beat = if (now * 4.0).fract() < 0.1 {
            chance(k as usize)
        } else {
            0.0
        };
        let quiet = if (5.0..6.0).contains(&now) { 0.0 } else { 0.3 };
        (quiet * (swept + beat)) as f32
    });
    let music: Vec<f32> = music.collect();
    assert_eq!(reader.hears(&music, 0), []);
}

/// TC-15, TC-16: over a day the times of the pictures go on evenly, each once, and a day with missing numbers is as long
/// as one of the clock but for a few pictures.
#[test]
fn a_day_has_each_picture_once() {
    for kind in KINDS {
        let pictures = (0..).map(|picture| (picture, kind.label(picture)));
        let mut day = 0;
        for (picture, label) in pictures {
            if picture > 0 && label == kind.label(0) {
                day = picture;
                break;
            }
            let time = label.time(kind.numbers).unwrap();
            let is = kind.time(picture as f64) * SECOND as f64;
            assert!((time as f64 - is).abs() < SECOND as f64 / 1e6, "{label:?}");
        }
        assert!((kind.time(day as f64) - 86_400.0).abs() < 0.1, "{kind:?}");
    }
    let none = Label {
        hours: 24,
        ..FILM.label(0)
    };
    assert_eq!(none.time(FILM.numbers), None);
    let none = Label {
        picture: 25,
        ..FILM.label(0)
    };
    assert_eq!(none.time(FILM.numbers), None);
}

fn sends(senders: &mut Senders, midi: Midi, since: Instant) -> Option<Read> {
    senders.hears(midi, |at| units_between(since, at))
}

/// TC-24: a message can name a whole time at once, and the show is there and stands.
#[test]
fn a_whole_time_is_there_at_once() {
    for kind in KINDS {
        let (came, since) = (Came::new(), Instant::now());
        let on = Box::new(came.clone());
        let mut device = followed(From::Midi(on, Senders::of(None)), since);
        let label = kind.label(123_456);
        let first = says(kind, 7) << 4 & 0x60;
        came.comes(Midi::Whole {
            from: 4,
            says: [
                label.hours | first,
                label.minutes,
                label.seconds,
                label.picture,
            ],
            at: since,
        });
        let readings = device.reads(after(since, 0.01));
        let at = label.time(kind.numbers).unwrap();
        assert_eq!(readings, [Reading { at, speed: 0.0 }], "{kind:?}");
    }
}

/// TC-25: without a name the one counts that has sent first, until it is silent for two seconds. One that the program
/// names is the same when it is back.
#[test]
fn one_sender_counts() {
    let since = Instant::now();
    let quarter = |from: u32, seconds: f64| Midi::Quarter {
        from,
        says: 0,
        at: after(since, seconds),
    };
    let named = Named::By("pult".to_string());
    for (named, counts) in [(None, false), (Some(&named), true)] {
        let mut senders = Senders::of(named);
        let mut follows = |midi: Midi| {
            sends(&mut senders, midi, since);
            senders.followed.map(|(from, _)| from)
        };
        assert_eq!(follows(quarter(7, 0.0)), Some(7));
        assert_eq!(follows(quarter(8, 1.9)), Some(7));
        assert_eq!(follows(quarter(7, 1.95)), Some(7));
        assert_eq!(follows(quarter(8, 3.9)), Some(7));
        assert_eq!(follows(quarter(8, 3.95)), Some(8));
        follows(Midi::Gone { from: 7 });
        assert_eq!(follows(quarter(9, 4.0)), Some(8));
        follows(Midi::Gone { from: 8 });
        assert_eq!(follows(quarter(9, 4.1)) == Some(9), counts);
    }
}
