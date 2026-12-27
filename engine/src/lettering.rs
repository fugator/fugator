//! Text that is set (`96-lettering`): in which lines its signs stand, where each of them lies around the zero point of
//! the text (LETTER-10 to LETTER-29), and which of them stand from right to left (LETTER-25, `lettering/order.rs`).
//!
//! The font is the test font of the model (LETTER-24): each sign is a filled square as large as `:size`, and with
//! `:digits :natural` the 1 is half as wide. So each place in a text is a sum of parts of `:size` and of the way from
//! one line to the next, which are both exact, and is rounded once (LETTER-63).

mod order;

use crate::draw::exact_sum;
use crate::text::clusters;

/// A sign one sees, and its box around the zero point of its text.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    /// The code points of it.
    pub text: String,
    /// Where the box begins and ends from left to right.
    pub across: [f32; 2],
    /// Its lower and its upper edge.
    pub up: [f32; 2],
}

/// A text that is set (LETTER-08).
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// The size of the font (LETTER-09).
    pub size: f32,
    /// What one sees of it, line by line from left to right.
    pub signs: Vec<Sign>,
    /// The width of the widest line, and the way from the upper edge of the first to the lower edge of the last
    /// (LETTER-27).
    pub extent: [f32; 2],
}

impl Layout {
    /// A text without a sign.
    pub(crate) fn empty() -> Layout {
        Layout {
            size: 0.0,
            signs: Vec::new(),
            extent: [0.0; 2],
        }
    }

    /// Whether both are one value, to the bit.
    pub(crate) fn is_the_same(&self, other: &Layout) -> bool {
        let bits = |of: [f32; 2]| of.map(f32::to_bits);
        let mut signs = self.signs.iter().zip(&other.signs);
        self.size.to_bits() == other.size.to_bits()
            && bits(self.extent) == bits(other.extent)
            && self.signs.len() == other.signs.len()
            && signs.all(|(a, b)| {
                a.text == b.text && bits(a.across) == bits(b.across) && bits(a.up) == bits(b.up)
            })
    }
}

/// The reason to stop where no rule says how a text is set whose size or whose way from line to line is infinite, or
/// whose way from line to line is NaN (NR-227).
pub(crate) const ENDLESS: &str = "infinite text";

/// The keywords behind an option of `layout`; the first holds where the option does not stand.
pub(crate) type Choice = [&'static str];

/// LETTER-17, LETTER-18, LETTER-23.
pub(crate) const ALIGN: &Choice = &[":center", ":left", ":right"];
pub(crate) const ANCHOR: &Choice = &[":middle", ":top", ":bottom"];
pub(crate) const DIGITS: &Choice = &[":fixed", ":natural"];

/// How a text is set.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Setting {
    pub(crate) size: f32,
    /// How wide a line may be (LETTER-12).
    pub(crate) width: Option<f32>,
    /// How many times as far as the font says the next line stands below one (LETTER-20).
    pub(crate) line: f32,
    /// Which share of a line lies left of the zero point, in halves, and which of the whole above it.
    left: u8,
    above: u8,
    /// Whether each digit has its own width.
    is_natural: bool,
}

impl Default for Setting {
    fn default() -> Setting {
        Setting {
            size: 0.1,
            width: None,
            line: 1.0,
            left: 1,
            above: 1,
            is_natural: false,
        }
    }
}

impl Setting {
    /// With this keyword behind `:align`, `:anchor` or `:digits`; none where the option knows no such one (LETTER-22).
    pub(crate) fn with(self, of: &'static Choice, keyword: &str) -> Option<Setting> {
        let number = of.iter().position(|word| *word == keyword)?;
        // In the middle, at the first edge, at the second.
        let halves = [1, 0, 2][number];
        Some(match of {
            _ if of == ALIGN => Setting {
                left: halves,
                ..self
            },
            _ if of == ANCHOR => Setting {
                above: halves,
                ..self
            },
            _ => Setting {
                is_natural: number == 1,
                ..self
            },
        })
    }

    /// How wide a sign is, in halves of the size.
    fn halves(self, sign: &str) -> i32 {
        match self.is_natural && sign.starts_with('1') {
            true => 1,
            false => 2,
        }
    }

    /// The width of these signs, in halves of the size, without the space at their end (LETTER-15).
    fn wide(self, signs: &[Placed<'_>]) -> i32 {
        let signs = without_end(signs).iter();
        signs.map(|sign| self.halves(sign.text)).sum()
    }

    /// The lines that a part of the text without a line feed makes (LETTER-12 to LETTER-14).
    fn broken<'p, 's>(self, mut signs: &'p [Placed<'s>]) -> Vec<&'p [Placed<'s>]> {
        let mut lines = Vec::new();
        while let Some(width) = self.width {
            let fitting = self.fitting(signs, width);
            if fitting == signs.len() {
                break;
            }
            let gap = (1..=fitting).rfind(|&k| is_a_gap(signs, k));
            let mut end = gap.unwrap_or(fitting.max(1));
            while signs.get(end).is_some_and(|sign| is_space(sign.text)) {
                end += 1;
            }
            let (line, rest) = signs.split_at(end);
            lines.push(line);
            signs = rest;
        }
        if !signs.is_empty() || lines.is_empty() {
            lines.push(signs);
        }
        lines
    }

    /// How many of the signs, from the first on, fit into a line of this width.
    fn fitting(self, signs: &[Placed<'_>], width: f32) -> usize {
        let mut halves = 0;
        // Nothing fits into a width that is NaN.
        let holds = |wide: f32| wide <= width;
        let goes_out = |sign: &Placed<'_>| {
            halves += self.halves(sign.text);
            // Space at the end adds nothing.
            !is_space(sign.text) && !holds(rounded(self.size, 2 * halves, 0, 0.0))
        };
        let first = signs.iter().position(goes_out);
        // Without any width not even space fits.
        match !holds(0.0) && !signs.is_empty() {
            true => 0,
            false => first.unwrap_or(signs.len()),
        }
    }
}

/// A sign with its level: from left to right on an even one, from right to left on an odd one (LETTER-25).
#[derive(Clone, Copy, Debug)]
struct Placed<'s> {
    text: &'s str,
    level: u8,
}

/// The White_Space of Unicode without the two that hold a number at its unit (LETTER-16).
fn is_space(sign: &str) -> bool {
    let mut signs = sign.chars();
    let one = signs.next().filter(|_| signs.next().is_none());
    one.is_some_and(|c| c.is_whitespace() && !matches!(c, '\u{A0}' | '\u{202F}'))
}

/// Whether a sign is one that nobody sees: any white space.
fn is_unseen(sign: &str) -> bool {
    sign.chars().all(char::is_whitespace)
}

/// Whether there is a gap before the sign with this number (LETTER-12).
fn is_a_gap(signs: &[Placed<'_>], k: usize) -> bool {
    let is_space = |k: usize| is_space(signs[k].text);
    is_space(k) && !is_space(k - 1) || signs[k - 1].text == "-" && k > 1 && !is_space(k - 2)
}

fn without_end<'p, 's>(signs: &'p [Placed<'s>]) -> &'p [Placed<'s>] {
    let end = signs.iter().rposition(|sign| !is_space(sign.text));
    &signs[..end.map_or(0, |end| end + 1)]
}

/// The text with a space for each tabulator, and without the other control characters but the line feed (LETTER-11).
fn without_controls(text: &str) -> String {
    let signs = text.chars().map(|c| if c == '\t' { ' ' } else { c });
    signs.filter(|&c| c == '\n' || !c.is_control()).collect()
}

/// The text as `layout` sets it, or the reason to stop.
pub(crate) fn set(text: &str, setting: Setting) -> Result<Layout, &'static str> {
    let size = setting.size;
    // LETTER-28, LETTER-29; NaN is not greater than 0 either (NUM-18).
    if size.is_nan() || size <= 0.0 {
        return Ok(Layout {
            size,
            signs: Vec::new(),
            extent: [0.0; 2],
        });
    }
    // LETTER-64.
    let line = if setting.line < 0.0 {
        0.0
    } else {
        setting.line
    };
    if !size.is_finite() || !line.is_finite() {
        return Err(ENDLESS);
    }
    let text = without_controls(text);
    let mut parts = Vec::new();
    for part in text.split('\n') {
        parts.push(order::with_levels(&clusters(part)?)?);
    }
    let lines: Vec<&[Placed<'_>]> = parts.iter().flat_map(|part| setting.broken(part)).collect();
    // From one line to the next (LETTER-19, LETTER-20): binary64 holds the product of two `Float`.
    let step = f64::from(size) * f64::from(line);
    let steps = i32::try_from(lines.len() - 1).expect("a text has fewer lines");
    let widest = lines.iter().map(|line| setting.wide(line)).max();
    let widest = widest.expect("a text has a line");
    let extent = [
        rounded(size, 2 * widest, 0, 0.0),
        rounded(size, 4, 2 * steps, step),
    ];
    let above = i32::from(setting.above);
    let mut signs = Vec::new();
    for (line, n) in lines.iter().zip(0i32..) {
        // The upper edge of the whole lies half of `above` times its height over the zero point.
        let up = |quarters: i32| rounded(size, quarters, steps * above - 2 * n, step);
        let up = [up(2 * above - 4), up(2 * above)];
        let mut x = -setting.wide(line) * i32::from(setting.left);
        for sign in order::from_left(without_end(line)) {
            let end = x + 2 * setting.halves(sign.text);
            if !is_unseen(sign.text) {
                signs.push(Sign {
                    text: sign.text.to_string(),
                    across: [x, end].map(|quarters| rounded(size, quarters, 0, 0.0)),
                    up,
                });
            }
            x = end;
        }
    }
    Ok(Layout {
        size,
        signs,
        extent,
    })
}

/// So many quarters of the size and so many halves of the way from one line to the next, exactly, and then rounded to the
/// nearest `Float` (LETTER-63).
fn rounded(size: f32, quarters: i32, halves: i32, step: f64) -> f32 {
    // Binary64 holds a `Float` times a whole number below 2 ** 29, and what the product of `step` lacks.
    let of_the_size = f64::from(size) * f64::from(quarters) / 4.0;
    let halves = f64::from(halves) / 2.0;
    let of_the_steps = step * halves;
    let lost = step.mul_add(halves, -of_the_steps);
    let (sum, rest) = exact_sum(of_the_size, of_the_steps);
    let (rest, last) = exact_sum(rest, lost);
    let (sum, rest) = exact_sum(sum, rest);
    // What is left is less than half of the last digit of the sum. That digit set to one stands for it, so that the
    // second rounding sees that the sum is no `Float` and no middle between two (rounding to odd).
    let rest = if rest == 0.0 { last } else { rest };
    let is_even = sum.to_bits() & 1 == 0;
    let odd = match rest == 0.0 || !is_even {
        true => sum,
        false if (rest > 0.0) == (sum > 0.0) => f64::from_bits(sum.to_bits() + 1),
        false => f64::from_bits(sum.to_bits() - 1),
    };
    // Only an exact zero has no sign: a place below it that rounds to zero keeps its own.
    if odd == 0.0 { 0.0 } else { odd as f32 }
}
