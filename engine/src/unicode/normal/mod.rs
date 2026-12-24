//! The normal form NFC of a text (Unicode Standard Annex 15): two texts that a reader cannot tell apart, such as
//! an "ä" of one character and one of an "a" and a mark, have the same characters in it.

mod table;

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;

use table::{MARKS, ONE_WAY, PAIRS};

/// Every character before it is in the normal form, whatever stands beside it.
const FIRST: char = '\u{300}';

/// The two characters that one is composed of, and the one.
static COMPOSED: LazyLock<HashMap<(char, char), char>> = LazyLock::new(|| {
    let pairs = PAIRS.iter();
    let pairs = pairs.map(|&(of, first, second)| ((of_code(first), of_code(second)), of_code(of)));
    pairs.collect()
});

/// The text in the normal form NFC.
pub(crate) fn composed(text: &str) -> Cow<'_, str> {
    if text.chars().all(|c| c < FIRST) {
        return Cow::Borrowed(text);
    }
    let mut apart = Vec::new();
    text.chars().for_each(|c| take_apart(c, &mut apart));
    // The marks of one character stand in the order of their classes.
    for marks in apart.chunk_by_mut(|(_, a), (_, b)| *a != 0 && *b != 0) {
        marks.sort_by_key(|(_, class)| *class);
    }
    let mut out: Vec<char> = Vec::with_capacity(apart.len());
    // Where the last character stands that is no mark, and the class of what stands last behind it.
    let (mut start, mut last) = (None, 0);
    for (c, class) in apart {
        // Another mark of its class, or of a later one, stands between them.
        let is_apart = last != 0 && last >= class;
        let one = start.filter(|_| !is_apart);
        if let Some((at, one)) = one.and_then(|at: usize| Some((at, compose(out[at], c)?))) {
            out[at] = one;
            continue;
        }
        if class == 0 {
            start = Some(out.len());
        }
        last = class;
        out.push(c);
    }
    Cow::Owned(out.into_iter().collect())
}

/// Adds what a character is made of in the end, each with its class: 0 for one that is no mark.
fn take_apart(c: char, out: &mut Vec<(char, u8)>) {
    if let Some(syllable) = Syllable::of(c) {
        out.extend(syllable.letters().map(|letter| (letter, 0)));
        return;
    }
    let parts = [&PAIRS[..], &ONE_WAY[..]].into_iter().find_map(|table| {
        let at = table.binary_search_by_key(&u32::from(c), |of| of.0);
        at.ok().map(|at| (table[at].1, table[at].2))
    });
    let Some((first, second)) = parts else {
        return out.push((c, class(c)));
    };
    take_apart(of_code(first), out);
    if second != 0 {
        take_apart(of_code(second), out);
    }
}

fn class(c: char) -> u8 {
    let c = u32::from(c);
    let begun = MARKS.partition_point(|&(first, ..)| first <= c);
    let last = begun.checked_sub(1).map(|k| MARKS[k]);
    let holds = last.filter(|&(first, count, _)| c - first < count);
    holds.map_or(0, |(.., class)| class)
}

fn compose(first: char, second: char) -> Option<char> {
    Syllable::composed(first, second).or_else(|| COMPOSED.get(&(first, second)).copied())
}

fn of_code(code: u32) -> char {
    char::from_u32(code).expect("the table holds characters")
}

/// A syllable of Hangul: the numbers of its first letter, of its vowel and of its last letter, 0 for none.
struct Syllable([u32; 3]);

impl Syllable {
    /// The first syllable, and the characters before the first of each sort of letter that can stand there: of
    /// the last ones the one before the first stands for none.
    const FIRST: u32 = 0xAC00;
    const LETTERS: [u32; 3] = [0x1100, 0x1161, 0x11A7];
    /// How many there are of each.
    const COUNTS: [u32; 3] = [19, 21, 28];

    fn of(c: char) -> Option<Syllable> {
        let [firsts, vowels, lasts] = Self::COUNTS;
        let number = u32::from(c).checked_sub(Self::FIRST)?;
        let numbers = [
            number / (vowels * lasts),
            number / lasts % vowels,
            number % lasts,
        ];
        (numbers[0] < firsts).then_some(Syllable(numbers))
    }

    fn letters(&self) -> impl Iterator<Item = char> {
        let is_there = |k: usize| k < 2 || self.0[2] != 0;
        let letters = (0..3).filter(move |&k| is_there(k));
        letters.map(|k| of_code(Self::LETTERS[k] + self.0[k]))
    }

    /// The syllable of a first letter and a vowel, or of one without a last letter and that.
    fn composed(first: char, second: char) -> Option<char> {
        let number = |c: char, k: usize| {
            let number = u32::from(c).checked_sub(Self::LETTERS[k])?;
            (number < Self::COUNTS[k]).then_some(number)
        };
        let numbers = match Syllable::of(first) {
            Some(Syllable([first, vowel, 0])) => {
                [first, vowel, number(second, 2).filter(|&last| last != 0)?]
            }
            Some(_) => return None,
            None => [number(first, 0)?, number(second, 1)?, 0],
        };
        let [_, vowels, lasts] = Self::COUNTS;
        let number = (numbers[0] * vowels + numbers[1]) * lasts + numbers[2];
        Some(of_code(Self::FIRST + number))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DEVICE-61: whatever a character stands beside, its normal form is one, and so is that of what it is made
    /// of.
    #[test]
    fn the_normal_form_stays() {
        for c in '\0'..=char::MAX {
            let mut apart = Vec::new();
            take_apart(c, &mut apart);
            let apart: String = apart.into_iter().map(|(c, _)| c).collect();
            let one = composed(c.encode_utf8(&mut [0; 4])).into_owned();
            assert_eq!(composed(&one), one, "{c:?}");
            assert_eq!(composed(&apart), one, "{c:?}");
        }
    }

    /// Letters that are written in one way and in another are one text.
    #[test]
    fn two_ways_to_write_a_text_are_one() {
        let ways = [
            ["Ha\u{308}nsel", "H\u{e4}nsel"],
            ["\u{212b}", "A\u{30a}"],
            // The order of marks that do not touch each other says nothing.
            ["q\u{307}\u{323}", "q\u{323}\u{307}"],
            ["s\u{307}\u{323}", "\u{1e69}"],
            ["\u{1112}\u{1161}\u{11ab}", "\u{d55c}"],
            ["\u{d558}\u{11ab}", "\u{d55c}"],
        ];
        for [one, other] in ways {
            assert_eq!(composed(one), composed(other), "{one:?}");
        }
        // Of marks that do, it does.
        assert_ne!(composed("a\u{308}\u{301}"), composed("a\u{301}\u{308}"));
    }
}
