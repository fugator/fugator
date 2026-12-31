//! What a timecode writes beside a picture, and which time that is.

use crate::island::SECOND;

/// Which numbers the pictures of a second have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Numbers {
    /// So many, all of them.
    All(u8),
    /// 30, but 0 and 1 are missing in each minute except the tenth (drop-frame).
    Dropped,
}

impl Numbers {
    /// How long a picture lasts by its names, in units of time.
    pub(super) fn of_a_picture(self) -> i128 {
        match self {
            Numbers::All(count) => SECOND / i128::from(count),
            Numbers::Dropped => 1001 * SECOND / 30_000,
        }
    }

    /// How many there are at most.
    fn most(self) -> u8 {
        match self {
            Numbers::All(count) => count,
            Numbers::Dropped => 30,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Label {
    pub(super) hours: u8,
    pub(super) minutes: u8,
    pub(super) seconds: u8,
    pub(super) picture: u8,
}

impl Label {
    /// The time that it names, in units (TC-15, TC-16); none where a day has none of this name.
    pub(super) fn time(self, numbers: Numbers) -> Option<i128> {
        let is_one = self.hours < 24
            && self.minutes < 60
            && self.seconds < 60
            && self.picture < numbers.most();
        let [hours, minutes, seconds, picture] =
            [self.hours, self.minutes, self.seconds, self.picture].map(i128::from);
        let minutes = hours * 60 + minutes;
        let seconds = minutes * 60 + seconds;
        is_one.then(|| match numbers {
            Numbers::All(count) => seconds * SECOND + picture * SECOND / i128::from(count),
            Numbers::Dropped => {
                let count = seconds * 30 + picture - 2 * (minutes - minutes / 10);
                count * 1001 * SECOND / 30_000
            }
        })
    }
}
