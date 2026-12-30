//! Timecode over MIDI: eight messages, one for each quarter of a picture, name a time together, or one names it at once
//! (MIDI Time Code, RP-004/008).

use super::follow::Picture;
use super::label::{Label, Numbers};

/// How many messages name a time.
const PARTS: u8 = 8;

#[derive(Default)]
pub(super) struct Reader {
    parts: [u8; PARTS as usize],
    /// The number of the last one, and how many have come in a row, forwards or backwards.
    last: Option<u8>,
    row: u8,
    is_back: bool,
    /// When the one with number 0 came: the time is that of this one.
    began: i128,
}

impl Reader {
    /// What stands behind the first byte of a message for a quarter, and when it came. The picture is whole with the
    /// last one of eight.
    pub(super) fn quarter(&mut self, says: u8, came: i128) -> Option<Picture> {
        let (number, part) = (says >> 4 & 7, says & 15);
        let last = self.last.replace(number);
        let step = last.map(|last| number.wrapping_sub(last) % PARTS);
        self.row = match step {
            Some(1) if !self.is_back => self.row + 1,
            Some(7) if self.is_back => self.row + 1,
            // The tape turns: this one and the one before it go the other way.
            Some(1 | 7) => {
                self.is_back = !self.is_back;
                2
            }
            _ => 1,
        }
        .min(PARTS);
        self.parts[usize::from(number)] = part;
        if number == 0 {
            self.began = came;
        }
        let ends = if self.is_back { 0 } else { PARTS - 1 };
        if self.row < PARTS || number != ends {
            return None;
        }
        let two = |low: usize, mask: u8| self.parts[low] | (self.parts[low + 1] & mask) << 4;
        let numbers = numbers(self.parts[7] >> 1);
        let label = Label {
            picture: two(0, 1),
            seconds: two(2, 3),
            minutes: two(4, 3),
            hours: two(6, 1),
        };
        Some(Picture {
            names: label.time(numbers)?,
            began: self.began,
            came,
            lasts: numbers.of_a_picture(),
            every: 2,
        })
    }
}

/// The time that a message names at once by its hours, minutes, seconds and picture (TC-24).
pub(super) fn whole([hours, minutes, seconds, picture]: [u8; 4]) -> Option<i128> {
    let label = Label {
        hours: hours & 31,
        minutes,
        seconds,
        picture,
    };
    label.time(numbers(hours >> 5))
}

/// Which numbers a second has, by the two bits that say it.
fn numbers(says: u8) -> Numbers {
    match says & 3 {
        0 => Numbers::All(24),
        1 => Numbers::All(25),
        2 => Numbers::Dropped,
        _ => Numbers::All(30),
    }
}
