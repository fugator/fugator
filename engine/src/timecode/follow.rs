//! From single pictures of a timecode to a time that runs evenly between them (TC-02, TC-17 to TC-24). All times count in
//! units of show time.

use std::collections::VecDeque;

use crate::island::SECOND;
use crate::time::{later, part_of};

/// How long it takes to make up for a small distance (TC-18).
const MAKES_UP: i128 = SECOND / 4;
/// Over how many pictures the speed is measured (TC-04).
const MEASURED: usize = 26;

/// A picture that was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Picture {
    /// The time that it names, when the timecode was there, and when it was read to its end.
    pub(super) names: i128,
    pub(super) began: i128,
    pub(super) came: i128,
    /// How long one lasts by its names, and of how many one is named.
    pub(super) lasts: i128,
    pub(super) every: i128,
}

/// Where the timecode is, and how many seconds it goes on in one of the show (TC-04).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reading {
    pub(super) at: i128,
    pub(super) speed: f32,
}

#[derive(Default)]
pub(super) struct Follower {
    /// The last pictures that count since the timecode jumped, stood or stayed away.
    run: VecDeque<Picture>,
    /// One that does not count yet (TC-20, TC-21).
    odd: Option<Picture>,
    /// Until when the next one has to come after the last, whether that counts or not.
    until: Option<i128>,
    /// What was delivered last, and when.
    told: Option<(i128, Reading)>,
}

/// How fast these pictures run (TC-04); a single one stands (TC-22).
fn pace(run: &VecDeque<Picture>) -> f32 {
    let (Some(first), Some(last)) = (run.front(), run.back()) else {
        return 0.0;
    };
    let (went, took) = (last.names - first.names, last.began - first.began);
    if took <= 0 {
        return 0.0;
    }
    let pace = part_of(went.abs(), took);
    if went < 0 { -pace } else { pace }
}

/// Whether a picture goes on from the one before it (TC-20).
fn goes_on(before: &Picture, after: &Picture, speed: f32) -> bool {
    let went = after.names - before.names;
    let led = moved(speed, after.began - before.began);
    went.abs().min((went - led).abs()) <= 2 * after.lasts
}

/// How far one goes at this speed in so many units.
fn moved(speed: f32, units: i128) -> i128 {
    match units < 0 {
        true => later(0, -units, -speed),
        false => later(0, units, speed),
    }
}

impl Follower {
    /// What the device delivers now for this picture, if it counts.
    pub(super) fn sees(&mut self, picture: Picture, now: i128) -> Option<Reading> {
        if self.until.is_some_and(|until| picture.came > until) {
            // TC-23: it begins anew.
            self.run.clear();
            self.odd = None;
        }
        self.until = Some(picture.came + 3 * picture.every * picture.lasts);
        let before = self.run.back();
        if before.is_none_or(|before| !goes_on(before, &picture, pace(&self.run))) {
            let odd = self.odd.replace(picture);
            let odd = odd.filter(|odd| goes_on(odd, &picture, 0.0))?;
            self.run = VecDeque::from([odd]);
        }
        self.odd = None;
        if self.run.back().map(|before| before.names) == Some(picture.names) {
            self.run.clear();
        }
        self.run.push_back(picture);
        if self.run.len() > MEASURED {
            self.run.pop_front();
        }
        Some(self.tells(now, self.corrected(&picture, now)))
    }

    /// What it delivers for a picture that counts: it goes on from where the show is, and makes up for the distance by the
    /// speed (TC-18), or it goes there at once (TC-19).
    fn corrected(&self, picture: &Picture, now: i128) -> Reading {
        let speed = pace(&self.run);
        let there = picture.names + moved(speed, now - picture.began);
        let at = self.place(now);
        let at = at.filter(|at| (there - at).abs() <= 2 * picture.lasts);
        let at = at.unwrap_or(there);
        if speed == 0.0 {
            // TC-22.
            return Reading { at, speed };
        }
        let ahead = there + moved(speed, MAKES_UP) - at;
        let amount = part_of(ahead.abs(), MAKES_UP);
        Reading {
            at,
            speed: if ahead < 0 { -amount } else { amount },
        }
    }

    /// Where the show is now if it goes on as it was told last, however long ago that is.
    fn place(&self, now: i128) -> Option<i128> {
        let (when, Reading { at, speed }) = self.told?;
        Some(at + moved(speed, now - when))
    }

    /// This is what the program was told last, before the device was opened.
    pub(super) fn goes_on_from(&mut self, when: i128, reading: Reading) {
        self.told.get_or_insert((when, reading));
    }

    fn tells(&mut self, now: i128, reading: Reading) -> Reading {
        self.told = Some((now, reading));
        reading
    }

    /// What it delivers now where three pictures have stayed away until this time (TC-23).
    pub(super) fn waits(&mut self, now: i128, until: i128) -> Option<Reading> {
        self.until.filter(|last| until > *last)?;
        self.stays_away(now)
    }

    /// Nothing comes any more: it goes on with the speed of the timecode alone.
    pub(super) fn stays_away(&mut self, now: i128) -> Option<Reading> {
        if self.run.is_empty() {
            return None;
        }
        let at = self.place(now)?;
        let speed = pace(&self.run);
        self.run.clear();
        self.odd = None;
        Some(self.tells(now, Reading { at, speed }))
    }

    /// It is there at once, and stands (TC-24).
    pub(super) fn goes_to(&mut self, names: i128, now: i128) -> Reading {
        self.run.clear();
        self.odd = None;
        self.until = None;
        let there = Reading {
            at: names,
            speed: 0.0,
        };
        self.tells(now, there)
    }
}
