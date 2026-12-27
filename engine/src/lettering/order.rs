//! In which order the signs of a line stand from left to right (LETTER-25): Unicode Standard Annex 9, for text without
//! signs that embed or isolate a part of it.
//!
//! Beside a letter that is written from right to left the model knows only of some characters what they are (box
//! `unicode` of `10-reading`): there the engine stops at each other one, too (ADR-0054 sentence 4).

use std::ops::RangeInclusive;

use super::Placed;
use crate::UNICODE;

/// What a sign is for the order, by its first character (Bidi_Class).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// A letter from left to right, one from right to left, and an Arabic one.
    Left,
    Right,
    Arabic,
    /// A European digit, what stands between two of them or beside one, and an Arabic digit.
    Digit,
    Separator,
    Terminator,
    ArabicDigit,
    /// What stands between two digits of either kind.
    Common,
    /// White space, and each other sign.
    Other,
}

/// Where each letter lies that is written from right to left.
const FROM_THE_RIGHT: [RangeInclusive<char>; 5] = [
    '\u{590}'..='\u{8FF}',
    '\u{FB1D}'..='\u{FDFF}',
    '\u{FE70}'..='\u{FEFF}',
    '\u{10800}'..='\u{10FFF}',
    '\u{1E800}'..='\u{1EFFF}',
];

/// Two brackets that belong together.
const PAIRS: [(&str, &str); 3] = [("(", ")"), ("[", "]"), ("{", "}")];

fn first(sign: &str) -> char {
    sign.chars().next().expect("a sign has a character")
}

/// None for one of which the model does not know it.
fn class(sign: &str) -> Option<Class> {
    Some(match first(sign) {
        'A'..='Z'
        | 'a'..='z'
        | '\u{AA}'
        | '\u{B5}'
        | '\u{BA}'
        | '\u{C0}'..='\u{D6}'
        | '\u{D8}'..='\u{F6}'
        | '\u{F8}'..='\u{2B8}' => Class::Left,
        '\u{5D0}'..='\u{5EA}' => Class::Right,
        '\u{620}'..='\u{64A}' | '\u{671}'..='\u{6D3}' => Class::Arabic,
        '0'..='9' | '\u{6F0}'..='\u{6F9}' => Class::Digit,
        '\u{660}'..='\u{669}' => Class::ArabicDigit,
        '+' | '-' => Class::Separator,
        '#'..='%' | '\u{A2}'..='\u{A5}' | '\u{B0}'..='\u{B1}' | '\u{20A0}'..='\u{20BF}' => {
            Class::Terminator
        }
        ',' | '.'..='/' | ':' | '\u{A0}' | '\u{202F}' => Class::Common,
        ' '
        | '\u{1680}'
        | '\u{2000}'..='\u{200A}'
        | '\u{2028}'
        | '\u{205F}'
        | '\u{3000}'
        | '!'..='"'
        | '&'..='*'
        | ';'..='@'
        | '['..='`'
        | '{'..='~'
        | '\u{A1}'
        | '\u{A6}'..='\u{A9}'
        | '\u{AB}'
        | '\u{AE}'..='\u{AF}'
        | '\u{B4}'
        | '\u{B6}'..='\u{B8}'
        | '\u{BB}'
        | '\u{BF}'
        | '\u{D7}'
        | '\u{F7}'
        | '\u{2010}'..='\u{2027}' => Class::Other,
        _ => return None,
    })
}

/// Each sign of a part of the text without a line feed with its level.
pub(super) fn with_levels<'s>(signs: &[&'s str]) -> Result<Vec<Placed<'s>>, &'static str> {
    let is_from_the_right = |sign: &&str| FROM_THE_RIGHT.iter().any(|of| of.contains(&first(sign)));
    let placed = |(&text, level): (&&'s str, u8)| Placed { text, level };
    if !signs.iter().any(is_from_the_right) {
        return Ok(signs.iter().map(|sign| placed((sign, 0))).collect());
    }
    let classes: Option<Vec<Class>> = signs.iter().map(|sign| class(sign)).collect();
    let classes = classes.ok_or(UNICODE)?;
    // P2, P3: the first letter says how the whole runs.
    let letters = [Class::Left, Class::Right, Class::Arabic];
    let letter = classes.iter().find(|class| letters.contains(class));
    let is_turned = letter.is_some_and(|&class| class != Class::Left);
    let around = if is_turned { Class::Right } else { Class::Left };
    let classes = directions(signs, classes, around);
    // I1, I2.
    let levels = classes.into_iter().map(|class| match class {
        Class::Left => 2 * u8::from(is_turned),
        Class::Right => 1,
        _ => 2,
    });
    Ok(signs.iter().zip(levels).map(placed).collect())
}

/// What each sign becomes: `Left`, `Right`, or a digit of one of the two kinds.
fn directions(signs: &[&str], mut classes: Vec<Class>, around: Class) -> Vec<Class> {
    let count = classes.len();
    let letters = [Class::Left, Class::Right, Class::Arabic];
    // W2, W3.
    let mut last = around;
    for class in &mut classes {
        match *class {
            Class::Digit if last == Class::Arabic => *class = Class::ArabicDigit,
            of if letters.contains(&of) => last = of,
            _ => {}
        }
        if *class == Class::Arabic {
            *class = Class::Right;
        }
    }
    // W4: a single sign between two digits.
    let before = classes.clone();
    for k in 1..count.saturating_sub(1) {
        let joins = match before[k - 1] {
            Class::Digit => matches!(before[k], Class::Separator | Class::Common),
            Class::ArabicDigit => before[k] == Class::Common,
            _ => false,
        };
        if joins && before[k - 1] == before[k + 1] {
            classes[k] = before[k - 1];
        }
    }
    // W5: all of them beside a digit. W6.
    let mut k = 0;
    while k < count {
        let end = (k..count).find(|&end| classes[end] != Class::Terminator);
        let end = end.unwrap_or(count);
        let is_a_digit = |at: Option<&Class>| at == Some(&Class::Digit);
        let is_beside = is_a_digit(classes[..k].last()) || is_a_digit(classes.get(end));
        let run = if is_beside {
            Class::Digit
        } else {
            Class::Other
        };
        classes[k..end].fill(run);
        if let Some(class @ (Class::Separator | Class::Common)) = classes.get_mut(end) {
            *class = Class::Other;
        }
        k = end + 1;
    }
    // W7.
    let mut last = around;
    for class in &mut classes {
        match *class {
            Class::Digit if last == Class::Left => *class = Class::Left,
            of @ (Class::Left | Class::Right) => last = of,
            _ => {}
        }
    }
    // N0: two brackets stand like what stands in them. A bracket between them has no direction yet, so that how many signs
    // of each one stand before a place says it all.
    let pairs = brackets(signs);
    let count_of = |of: Class| -> Vec<usize> {
        let counts = classes.iter().scan(0, |before, &class| {
            Some(std::mem::replace(
                before,
                *before + usize::from(side(class) == Some(of)),
            ))
        });
        counts.collect()
    };
    let counts = [Class::Left, Class::Right].map(count_of);
    // The direction of the last sign before that has one, also of a bracket.
    let mut last = around;
    for open in 0..count {
        if let Some(close) = pairs[open] {
            let [left, right] = counts.each_ref().map(|before| before[open] < before[close]);
            let is_around = if around == Class::Left { left } else { right };
            if left || right {
                let of = if is_around { around } else { last };
                (classes[open], classes[close]) = (of, of);
            }
        }
        last = side(classes[open]).unwrap_or(last);
    }
    // N1, N2: what has no direction stands like both its neighbours, and where they differ like the whole.
    let mut k = 0;
    while k < count {
        let end = (k..count).find(|&end| side(classes[end]).is_some());
        let end = end.unwrap_or(count);
        let before = beside(classes[..k].iter().rev(), around);
        let of = match before == beside(classes[end..].iter(), around) {
            true => before,
            false => around,
        };
        classes[k..end].fill(of);
        k = end + 1;
    }
    classes
}

/// The direction that a sign has for what stands beside it and has none: a digit that of a letter from right to left.
fn side(class: Class) -> Option<Class> {
    match class {
        Class::Left => Some(Class::Left),
        Class::Right | Class::Digit | Class::ArabicDigit => Some(Class::Right),
        _ => None,
    }
}

/// The direction of the first of these that has one, else that of the whole.
fn beside<'c>(mut classes: impl Iterator<Item = &'c Class>, around: Class) -> Class {
    classes.find_map(|&class| side(class)).unwrap_or(around)
}

/// For each sign that opens a pair of brackets the place of the one that closes it (BD16).
fn brackets(signs: &[&str]) -> Vec<Option<usize>> {
    let mut pairs = vec![None; signs.len()];
    // Those that are open, each with its kind, and how many there are of each kind: where none is open of the kind that
    // closes, nobody looks through the others.
    let mut opened: Vec<(usize, usize)> = Vec::new();
    let mut open = [0; PAIRS.len()];
    for (k, sign) in signs.iter().enumerate() {
        let sign = &sign[..first(sign).len_utf8()];
        if let Some(kind) = PAIRS.iter().position(|(open, _)| *open == sign) {
            opened.push((k, kind));
            open[kind] += 1;
        }
        let closes = PAIRS.iter().position(|(_, close)| *close == sign);
        if let Some(kind) = closes.filter(|&kind| open[kind] > 0) {
            while let Some((from, of)) = opened.pop() {
                open[of] -= 1;
                if of == kind {
                    pairs[from] = Some(k);
                    break;
                }
            }
        }
    }
    pairs
}

/// The signs of a line from left to right (L2): from the highest level down each run of signs of at least that level is
/// turned.
pub(super) fn from_left<'s>(line: &[Placed<'s>]) -> Vec<Placed<'s>> {
    let mut line = line.to_vec();
    let highest = line.iter().map(|sign| sign.level).max().unwrap_or(0);
    for least in (1..=highest).rev() {
        for run in line.chunk_by_mut(|a, b| (a.level >= least) == (b.level >= least)) {
            if run[0].level >= least {
                run.reverse();
            }
        }
    }
    line
}
