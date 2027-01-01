//! A tape with a timecode, which a show follows.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fugator::command::{State, Told};
use fugator::media::{Heard, Line, Midi};

use super::{Next, Room, heard, is_as_recorded, states, values};

/// How many samples a second has here, and how many pictures.
const RATE: u32 = 48_000;
const PICTURES: f64 = 25.0;

/// Where the tape runs: which second it is at, and since when; none where it stands.
#[derive(Clone, Debug, Default)]
pub(super) struct Tape {
    runs: Arc<Mutex<Option<(f64, Instant)>>>,
    /// Which channels were asked for, counted from 0.
    channels: Arc<Mutex<Vec<u32>>>,
}

impl Tape {
    fn runs_from(&self, second: f64) {
        *self.runs.lock().unwrap() = Some((second, Instant::now()));
    }

    fn stands(&self) {
        *self.runs.lock().unwrap() = None;
    }

    /// The second at which it is now, or which it is about to reach.
    fn is_at(&self, now: Instant) -> Option<f64> {
        let (second, since) = (*self.runs.lock().unwrap())?;
        let gone = now.checked_duration_since(since)?;
        Some(second + gone.as_secs_f64())
    }

    pub(super) fn follows(
        &self,
        channel: u32,
        problem: Arc<Mutex<Option<String>>>,
    ) -> Box<dyn Line> {
        self.channels.lock().unwrap().push(channel);
        Box::new(Playing {
            tape: self.clone(),
            since: Instant::now(),
            count: 0,
            problem,
        })
    }

    /// The level of its sound now.
    fn sounds(&self, now: Instant) -> f32 {
        let Some(second) = self.is_at(now) else {
            return 0.0;
        };
        let place = second * PICTURES * 80.0;
        let (picture, bit) = (place as u64 / 80, place as u64 % 80);
        let bits = bits(picture);
        let ones = (bits & ((1 << bit) - 1)).count_ones();
        let is_in_its_second_half = bits >> bit & 1 == 1 && place.fract() >= 0.5;
        let changes = bit as u32 + ones + u32::from(is_in_its_second_half);
        if changes.is_multiple_of(2) { 0.4 } else { -0.4 }
    }
}

/// The bits of a picture in the first minute.
fn bits(picture: u64) -> u128 {
    let (seconds, picture) = (picture / 25, picture % 25);
    let digits = |of: u64, at: u32| u128::from(of % 10) << at | u128::from(of / 10) << (at + 8);
    let bits = digits(picture, 0) | digits(seconds, 16) | 0b1011_1111_1111_1100 << 64;
    // Each picture ends at the level at which it began.
    bits | u128::from(bits.count_ones() % 2) << 27
}

/// The tape as the input for sound hears it.
struct Playing {
    tape: Tape,
    since: Instant,
    count: u32,
    problem: Arc<Mutex<Option<String>>>,
}

impl Line for Playing {
    fn says(&self) -> String {
        "the tape".to_string()
    }

    fn rate(&self) -> u32 {
        RATE
    }

    fn hears(&mut self) -> Vec<Heard> {
        let at = |count: u32| self.since + Duration::from_secs(1) * count / RATE;
        let mut heard = Vec::new();
        while at(self.count + 256) <= Instant::now() {
            let samples = self.count..self.count + 256;
            self.count = samples.end;
            heard.push(Heard {
                samples: samples.map(|k| self.tape.sounds(at(k))).collect(),
                ended: at(self.count),
            });
        }
        heard
    }

    fn problem(&mut self) -> Option<String> {
        self.problem.lock().unwrap().take()
    }
}

const FOLLOWS: &str = "(Timecode band :source :ltc :channel 3)\n(seconds (position band))";

/// What the show gave in each tick from this one on, less how many seconds had gone by: where the tape runs, that is always
/// the same.
fn ahead(told: &[Told], ticks: std::ops::Range<usize>) -> Vec<f64> {
    let places = values(told)
        .into_iter()
        .map(|of| of.parse::<f64>().unwrap());
    let ahead = places.enumerate().map(|(k, place)| place - k as f64 / 60.0);
    ahead.skip(ticks.start).take(ticks.len()).collect()
}

fn swing(of: &[f64]) -> f64 {
    let ends = [f64::max, f64::min].map(|end| of.iter().copied().reduce(end).unwrap());
    ends[0] - ends[1]
}

/// TC-02, TC-05, TC-07, TC-08, TC-12, TC-19: a show waits before its begin until the tape runs, runs with it, goes where
/// it goes, and stands two seconds after it has stopped. What came in is in the recording, and gives the same again.
#[test]
fn a_show_follows_a_tape() {
    let room = Room::default();
    let told = room.performed(FOLLOWS, |ticks, _| {
        match ticks {
            20 => room.tape.runs_from(10.0),
            110 => room.tape.runs_from(40.0),
            200 => room.tape.stands(),
            360 => return Next::Ends,
            _ => {}
        }
        Next::Plays
    });
    assert_eq!(*room.tape.channels.lock().unwrap(), [2]);
    assert!(matches!(states(&told, "band")[..], [State::Open(says)] if says == "the tape"));
    let values = values(&told);
    assert!(values[..20].iter().all(|of| *of == values[0]));
    // Where the show was when it had seen two pictures, and where it is then, to two milliseconds.
    let [first, second] = [35..108, 130..300].map(|ticks| ahead(&told, ticks));
    assert!(swing(&first[20..]) < 0.002, "{first:?}");
    assert!(swing(&second[20..]) < 0.002, "{second:?}");
    assert!(second[20] - first[20] > 28.0);
    assert!(values[340..].iter().all(|of| *of == values[340]));
    is_as_recorded(FOLLOWS, &told);
}

/// TC-23, DEVICE-52: where the input is pulled out, the show goes on as long as without a signal, and is with the tape again
/// once it is back.
#[test]
fn a_show_goes_on_without_its_input() {
    let room = Room::default();
    let mut back = None;
    let told = room.performed(FOLLOWS, |ticks, told| {
        match ticks {
            5 => room.tape.runs_from(10.0),
            90 => *room.problem.lock().unwrap() = Some("pulled out".to_string()),
            _ => {}
        }
        if ticks > 100 && back.is_none() && states(told, "band").len() == 3 {
            back = Some(ticks);
        }
        match back {
            Some(back) if ticks > back + 90 => Next::Ends,
            _ => Next::Plays,
        }
    });
    let back = back.unwrap();
    let all = ahead(&told, 60..back + 90);
    assert!(swing(&all) < 0.003, "{all:?}");
    is_as_recorded(FOLLOWS, &told);
}

/// TC-02, TC-24: over MIDI the messages of a tape give the place, beside what is played on the same instrument.
#[test]
fn a_show_follows_messages() {
    let text = FOLLOWS.replace(":ltc :channel 3", ":mtc");
    let room = Room::default();
    let told = room.performed(&text, |ticks, _| {
        let hears = |midi: Midi| room.played.lock().unwrap().push(midi);
        let at = Instant::now();
        if ticks == 10 {
            // A whole time: 12 seconds with 25 pictures in each.
            let says = [1 << 5, 0, 12, 0];
            hears(Midi::Whole { from: 0, says, at });
        }
        if ticks == 40 {
            room.plays(0, [0x90, 60, 1]);
            // From second 14 on, as it came in the time before.
            for quarter in 0..100_u32 {
                let ahead = Duration::from_millis(10) * (100 - quarter);
                let (number, seconds) = (quarter % 8, 14 * 25 + quarter / 8 * 2);
                let (picture, seconds) = (seconds % 25, seconds / 25);
                let part = match number {
                    0 => picture & 15,
                    1 => picture >> 4,
                    2 => seconds & 15,
                    3 => seconds >> 4,
                    7 => 1 << 1,
                    _ => 0,
                };
                let says = (number << 4 | part) as u8;
                let at = at.checked_sub(ahead).unwrap();
                hears(Midi::Quarter { from: 0, says, at });
            }
        }
        if ticks == 60 { Next::Ends } else { Next::Plays }
    });
    let values = values(&told);
    // It stands there at once.
    assert_ne!(values[5], values[20]);
    assert!(values[20..38].iter().all(|of| *of == values[20]));
    let runs = ahead(&told, 42..60);
    assert!(swing(&runs) < 0.002, "{runs:?}");
    assert!(heard(&told).iter().all(|of| of.starts_with("band clock")));
    is_as_recorded(&text, &told);
}
