//! LTC, a timecode as sound: 80 bits for each picture, the last 16 of which are always the same. Each bit begins with a
//! change of the level, and a 1 has another one in its middle (SMPTE ST 12-1).

use std::collections::VecDeque;

use super::follow::Picture;
use super::label::{Label, Numbers};
use crate::island::SECOND;

/// How many bits a picture has.
const BITS: usize = 80;
/// Its last 16, the first one lowest.
const SYNC: u16 = 0b1011_1111_1111_1100;
/// How much of the way to the level now the loudest and the quietest that were heard last go with each sample.
const FORGETS: f32 = 0.002;
/// Between these there is nothing but noise.
const LEAST: f32 = 0.002;
/// How far beyond the middle, as a part of the whole swing, the level is another one.
const BEYOND: f32 = 0.1;

/// The bits of a picture, and between which samples they lay, counted from the first one that was heard.
struct Frame {
    label: Label,
    drops: bool,
    begins: f64,
    ends: f64,
    /// The tape runs backwards.
    is_back: bool,
}

pub(super) struct Reader {
    /// How many samples a second has.
    rate: f64,
    count: f64,
    before: f32,
    high: f32,
    low: f32,
    is_up: bool,
    /// When the level changed last.
    changed: f64,
    /// How many samples half a bit lasts, if that is known.
    half: Option<f64>,
    /// The first half of a 1 has gone by.
    is_in_one: bool,
    /// The last bits, the newest one highest.
    bits: u128,
    /// When each of them began, and when the last one ended.
    began: VecDeque<f64>,
    counts: Counts,
}

impl Reader {
    pub(super) fn of(rate: u32) -> Reader {
        Reader {
            rate: rate.max(1).into(),
            count: 0.0,
            before: 0.0,
            high: 0.0,
            low: 0.0,
            is_up: false,
            changed: 0.0,
            half: None,
            is_in_one: false,
            bits: 0,
            began: VecDeque::new(),
            counts: Counts::default(),
        }
    }

    /// The pictures that end in these samples, the last of which came at this time.
    pub(super) fn hears(&mut self, samples: &[f32], ended: i128) -> Vec<Picture> {
        let frames: Vec<Frame> = samples.iter().filter_map(|of| self.sample(*of)).collect();
        let units = |samples: f64| (samples / self.rate * SECOND as f64) as i128;
        let pictures = frames.iter().filter_map(|of| {
            let numbers = self.counts.numbers(of, (of.ends - of.begins) / self.rate);
            let came = ended - units(self.count - of.ends);
            let lasted = units(of.ends - of.begins);
            Some(Picture {
                names: of.label.time(numbers)?,
                // Backwards the tape is at the begin of a picture when that has gone by.
                began: if of.is_back { came } else { came - lasted },
                came,
                lasts: numbers.of_a_picture(),
                every: 1,
            })
        });
        pictures.collect()
    }

    fn sample(&mut self, sample: f32) -> Option<Frame> {
        let at = self.count;
        self.count += 1.0;
        // What counts is the middle between the loudest and the quietest of the last time, so no offset disturbs it.
        self.high = sample.max(self.high + (sample - self.high) * FORGETS);
        self.low = sample.min(self.low + (sample - self.low) * FORGETS);
        let (middle, swing) = (self.high.midpoint(self.low), self.high - self.low);
        let before = std::mem::replace(&mut self.before, sample);
        let edge = middle + if self.is_up { -BEYOND } else { BEYOND } * swing;
        let is_beyond = if self.is_up {
            sample < edge
        } else {
            sample > edge
        };
        if swing < LEAST || !is_beyond {
            return None;
        }
        self.is_up = !self.is_up;
        let part = (edge - before) / (sample - before);
        let part = if part.is_finite() {
            part.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.changes(at - 1.0 + f64::from(part))
    }

    /// The level changes.
    fn changes(&mut self, at: f64) -> Option<Frame> {
        let lasted = at - std::mem::replace(&mut self.changed, at);
        let half = self
            .half
            .filter(|half| (0.7 * half..3.2 * half).contains(&lasted));
        let Some(half) = half else {
            // It was silent before, or what was taken for half a bit is a whole one.
            self.half = Some(lasted);
            self.begins_anew(at);
            return None;
        };
        let is_half = lasted < 1.5 * half;
        let now = if is_half { lasted } else { lasted / 2.0 };
        self.half = Some(half + (now - half) / 16.0);
        match (is_half, self.is_in_one) {
            (true, false) => {
                self.is_in_one = true;
                None
            }
            (true, true) => {
                self.is_in_one = false;
                self.bit(true, at)
            }
            (false, false) => self.bit(false, at),
            (false, true) => {
                // What was taken for the first half of a 1 was the second.
                self.begins_anew(at);
                None
            }
        }
    }

    fn begins_anew(&mut self, at: f64) {
        self.is_in_one = false;
        self.bits = 0;
        self.began.clear();
        self.began.push_back(at);
    }

    fn bit(&mut self, is_one: bool, ends: f64) -> Option<Frame> {
        self.bits = self.bits >> 1 | u128::from(is_one) << (BITS - 1);
        self.began.push_back(ends);
        if self.began.len() <= BITS {
            return None;
        }
        if self.began.len() > BITS + 1 {
            self.began.pop_front();
        }
        let is_whole = |bits: &u128| (bits >> 64) as u16 == SYNC;
        let turned = self.bits.reverse_bits() >> (128 - BITS);
        let bits = Some(self.bits).filter(is_whole);
        let is_back = bits.is_none();
        let bits = bits.or(Some(turned).filter(is_whole))?;
        let (label, drops) = label(bits)?;
        Some(Frame {
            label,
            drops,
            begins: self.began[0],
            ends,
            is_back,
        })
    }
}

/// What the bits of a picture name, and whether numbers are missing; none where a digit is none.
fn label(bits: u128) -> Option<(Label, bool)> {
    let part = |from: u32, count: u32| (bits >> from) as u8 & ((1 << count) - 1);
    let digits = |ones: u32, tens: u32, count: u32| {
        (part(ones, 4) < 10).then(|| part(ones, 4) + 10 * part(tens, count))
    };
    let label = Label {
        picture: digits(0, 8, 2)?,
        seconds: digits(16, 24, 3)?,
        minutes: digits(32, 40, 3)?,
        hours: digits(48, 56, 2)?,
    };
    Some((label, part(10, 1) == 1))
}

/// How many numbers a second has: LTC itself does not say it.
#[derive(Default)]
struct Counts {
    /// The last picture, and at which sample it ended.
    last: Option<(Label, f64)>,
    /// So many, as the last one of a second has shown.
    shown: Option<u8>,
}

impl Counts {
    /// Which ones this picture has, which lasted for so many seconds.
    fn numbers(&mut self, of: &Frame, lasted: f64) -> Numbers {
        if of.drops {
            return Numbers::Dropped;
        }
        let label = of.label;
        // Only one right behind it shows it: another one may have been lost.
        let last = self.last.replace((label, of.ends));
        let half = (of.ends - of.begins) / 2.0;
        if let Some((last, _)) = last.filter(|(_, ended)| of.begins - ended < half) {
            // One that runs backwards shows it, too.
            for (before, after) in [(last, label), (label, last)] {
                let is_next = after.picture == 0 && (before.seconds + 1) % 60 == after.seconds;
                if is_next && matches!(before.picture, 23 | 24 | 29) {
                    self.shown = Some(before.picture + 1);
                }
            }
        }
        self.shown = self.shown.filter(|shown| label.picture < *shown);
        // Until then the speed says it, as if the tape ran as fast as it was recorded.
        Numbers::All(self.shown.unwrap_or(match 1.0 / lasted {
            ..24.5 => 24,
            24.5..27.5 => 25,
            _ => 30,
        }))
    }
}
