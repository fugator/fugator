//! Text that is set (`96-lettering`): in which lines its signs stand, where each of them lies around the zero point of
//! the text (LETTER-10 to LETTER-29), and which of them stand from right to left (LETTER-25, `lettering/order.rs`).
//!
//! What the signs look like, how wide they are and how high a line is a font says (LETTER-19, LETTER-24,
//! `typeface.rs`): one that the program names, and behind it the one that this engine brings along, if it does
//! (`lettering/fonts.rs`). Otherwise that is the test font of the model, in which each sign is a filled square. Their
//! measures are whole numbers, so that each place in a text is a sum of parts of `:size` and of the way from one line to
//! the next, which are both exact, and is rounded once (LETTER-63, `lettering/exact.rs`).

mod exact;
mod fonts;
mod order;

use crate::text::clusters;
use crate::typeface::Face;
use exact::Exact;
pub(crate) use fonts::Fonts;
use fonts::Whose;

/// A sign one sees, or several that have one picture together, and its box around the zero point of its text.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    /// The code points of it.
    pub text: String,
    /// Where the box begins and ends from left to right.
    pub across: [f32; 2],
    /// Its lower and its upper edge.
    pub up: [f32; 2],
    /// Whether one sees the whole box, as in the test font; else what one sees of it stands among the pictures.
    pub is_filled: bool,
}

/// A picture of a font in a text.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub of: Face,
    pub number: u32,
    /// Where its zero point lies around that of the text, to the right and up.
    pub at: [f32; 2],
}

/// A text that is set (LETTER-08).
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// The size of the font (LETTER-09).
    pub size: f32,
    /// What one sees of it, line by line from left to right.
    pub signs: Vec<Sign>,
    pub pictures: Vec<Picture>,
    /// The width of the widest line, and the way from the upper edge of the first to the lower edge of the last
    /// (LETTER-27).
    pub extent: [f32; 2],
}

impl Layout {
    /// A text without a sign.
    pub(crate) fn empty() -> Layout {
        Layout::without_signs(0.0)
    }

    fn without_signs(size: f32) -> Layout {
        Layout {
            size,
            signs: Vec::new(),
            pictures: Vec::new(),
            extent: [0.0; 2],
        }
    }

    /// For how many of the elements of a tick it counts.
    pub(crate) fn elements(&self) -> usize {
        1 + self.signs.len() + self.pictures.len()
    }

    /// Whether both are one value, to the bit.
    pub(crate) fn is_the_same(&self, other: &Layout) -> bool {
        let bits = |of: [f32; 2]| of.map(f32::to_bits);
        let mut signs = self.signs.iter().zip(&other.signs);
        let mut pictures = self.pictures.iter().zip(&other.pictures);
        self.size.to_bits() == other.size.to_bits()
            && bits(self.extent) == bits(other.extent)
            && self.signs.len() == other.signs.len()
            && self.pictures.len() == other.pictures.len()
            && signs.all(|(a, b)| {
                let boxes = |of: &Sign| (bits(of.across), bits(of.up), of.is_filled);
                a.text == b.text && boxes(a) == boxes(b)
            })
            && pictures
                .all(|(a, b)| a.number == b.number && bits(a.at) == bits(b.at) && a.of == b.of)
    }
}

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
}

/// How a text is set in these fonts.
struct Setter<'f> {
    setting: Setting,
    fonts: &'f Fonts,
    exact: Exact,
}

/// A picture as it stands in a line.
struct Standing {
    whose: Whose,
    picture: u32,
    /// The number of its sign in the line, or of the first one of several, and of the first one behind them.
    signs: [usize; 2],
    /// How far from the begin of the line its place and the next one lie, in parts of the size (`Fonts::parts`).
    across: [i64; 2],
    /// How far from its place the picture stands, to the right and up, in the same parts.
    offset: [i64; 2],
}

impl Setter<'_> {
    /// The pictures of some signs that make a line, from left to right (LETTER-24, LETTER-25).
    fn standing(&self, signs: &[Placed<'_>]) -> Vec<Standing> {
        let is_one = |a: &Placed<'_>, b: &Placed<'_>| (a.level, a.whose) == (b.level, b.whose);
        let runs = signs.chunk_by(is_one).scan(0, |end, run| {
            *end += run.len();
            Some((*end - run.len(), run))
        });
        let runs: Vec<_> = runs.collect();
        let levels: Vec<u8> = runs.iter().map(|(_, run)| run[0].level).collect();
        let (mut standing, mut x) = (Vec::with_capacity(signs.len()), 0);
        for (from, run) in order::from_left(&levels).into_iter().map(|k| runs[k]) {
            let Placed { level, whose, .. } = run[0];
            let texts: Vec<&str> = run.iter().map(|sign| sign.text).collect();
            let joined = self
                .fonts
                .joined(whose, &texts, level % 2 == 1, !self.setting.is_natural);
            let parts = self.fonts.parts_of_a_unit(whose);
            let mut begins = vec![false; run.len()];
            for of in &joined {
                begins[of.sign] = true;
            }
            for of in joined {
                let end = (of.sign + 1..run.len()).find(|&sign| begins[sign]);
                let next = x + i64::from(of.advance) * parts;
                standing.push(Standing {
                    whose,
                    picture: of.picture,
                    signs: [from + of.sign, from + end.unwrap_or(run.len())],
                    across: [x, next],
                    offset: of.offset.map(|units| i64::from(units) * parts),
                });
                x = next;
            }
        }
        standing
    }

    /// How wide a line of these signs is, without the space at its end (LETTER-15).
    fn wide(&self, signs: &[Placed<'_>]) -> i64 {
        let standing = self.standing(without_end(signs));
        standing.last().map_or(0, |last| last.across[1])
    }

    /// Whether a line of these signs, one at least, is no wider than that; nothing fits into a width that is NaN, and
    /// without any not even space.
    fn fits(&self, signs: &[Placed<'_>], width: f32) -> bool {
        0.0 <= width && self.exact.at(2 * self.wide(signs), 0) <= width
    }

    /// The lines that a part of the text without a line feed makes (LETTER-12 to LETTER-14).
    fn broken<'p, 's>(&self, signs: &'p [Placed<'s>]) -> Vec<&'p [Placed<'s>]> {
        let Some(width) = self.setting.width.filter(|_| !signs.is_empty()) else {
            return vec![signs];
        };
        // How far each sign leads in a line of all of them. In a shorter one its pictures may join otherwise.
        let mut ways = vec![0; signs.len()];
        for of in self.standing(signs) {
            ways[of.signs[0]] += of.across[1] - of.across[0];
        }
        let (mut lines, mut begin) = (Vec::new(), 0);
        while begin < signs.len() {
            let rest = &signs[begin..];
            let mut end = self.end(rest, &ways[begin..], width);
            while rest.get(end).is_some_and(|sign| is_space(sign.text)) {
                end += 1;
            }
            lines.push(&rest[..end]);
            begin += end;
        }
        lines
    }

    /// Behind how many of these signs the first line ends, without the space there.
    fn end(&self, signs: &[Placed<'_>], ways: &[i64], width: f32) -> usize {
        let fits = |end: usize| self.fits(&signs[..end], width);
        // As far as the ways say; and beyond that only a little can differ: by a size, by how near the last sign stands to
        // the next one, which is gone at the end, and by a picture that several signs share, as they have others where the
        // line ends between them.
        let near = self.fitting(signs, ways, width);
        let mut more = ways[near..].iter().scan(0, |way, of| {
            *way += of;
            Some(*way)
        });
        let far = more.position(|way| way > self.fonts.parts());
        let far = far.map_or(signs.len(), |far| {
            let shares = ways[near + far + 1..].iter();
            near + far + 1 + shares.take_while(|&&way| way == 0).count()
        });
        let is_a_stop = |&end: &usize| end == signs.len() || is_a_gap(signs, end);
        let last = (1..=far).rfind(|end| is_a_stop(end) && fits(*end));
        last.unwrap_or_else(|| {
            let mut end = near.max(1);
            while end > 1 && !fits(end) {
                end -= 1;
            }
            while end < far && fits(end + 1) {
                end += 1;
            }
            end
        })
    }

    /// How many of the signs, from the first on, fit into a line of this width if each leads as far as this.
    fn fitting(&self, signs: &[Placed<'_>], ways: &[i64], width: f32) -> usize {
        let mut wide = 0;
        let goes_out = |(sign, way): (&Placed<'_>, &i64)| {
            wide += way;
            // Space at the end adds nothing.
            !is_space(sign.text) && self.exact.at(2 * wide, 0) > width
        };
        let first = signs.iter().zip(ways).position(goes_out);
        match 0.0 <= width {
            true => first.unwrap_or(signs.len()),
            false => 0,
        }
    }
}

/// A sign with its level: from left to right on an even one, from right to left on an odd one (LETTER-25).
#[derive(Clone, Copy, Debug)]
struct Placed<'s> {
    text: &'s str,
    level: u8,
    /// Which font has its picture.
    whose: Whose,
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

/// The text as `layout` sets it in these fonts, or the reason to stop.
pub(crate) fn set(text: &str, setting: Setting, fonts: &Fonts) -> Result<Layout, &'static str> {
    let size = setting.size;
    // LETTER-64.
    let line = if setting.line < 0.0 {
        0.0
    } else {
        setting.line
    };
    // LETTER-28, LETTER-29, LETTER-66; NaN is not greater than 0 either (NUM-18).
    if !size.is_finite() || size <= 0.0 || !line.is_finite() {
        return Ok(Layout::without_signs(size));
    }
    // A place in the middle of a line has halves of the parts.
    let exact = Exact::new(size, line, 2 * fonts.parts());
    let setter = Setter {
        setting,
        fonts,
        exact,
    };
    let text = without_controls(text);
    let mut parts = Vec::new();
    for part in text.split('\n') {
        let signs = clusters(part)?;
        let levels = order::levels(&signs)?;
        let placed = signs.into_iter().zip(levels).map(|(text, level)| Placed {
            text,
            level,
            whose: fonts.whose(text),
        });
        parts.push(placed.collect::<Vec<_>>());
    }
    let lines: Vec<&[Placed<'_>]> = parts.iter().flat_map(|part| setter.broken(part)).collect();
    // LETTER-19, LETTER-20.
    let [above, below, next] = fonts.measures();
    let high = above + below;
    let steps = i64::try_from(lines.len() - 1).expect("a text has fewer lines");
    let standing = lines.iter().map(|&line| {
        let line = without_end(line);
        (line, setter.standing(line))
    });
    let standing: Vec<_> = standing.collect();
    let wide = |of: &[Standing]| of.last().map_or(0, |last| last.across[1]);
    let widest = standing.iter().map(|(_, of)| wide(of)).max();
    let widest = widest.expect("a text has a line");
    let mut set = Layout {
        extent: [
            exact.at(2 * widest, 0),
            exact.at(2 * high, 2 * steps * next),
        ],
        ..Layout::without_signs(size)
    };
    let [left, share] = [setting.left, setting.above].map(i64::from);
    for ((line, standing), n) in standing.iter().zip(0i64..) {
        // So far below its upper edge. That of the whole lies half of `share` times its height over the zero point.
        let up = |down: i64| exact.at(share * high - 2 * down, (share * steps - 2 * n) * next);
        let edges = [up(high), up(0)];
        let begin = -left * wide(standing);
        for of in standing.chunk_by(|a, b| a.signs == b.signs) {
            let [first, end] = of[0].signs;
            let text: String = line[first..end].iter().map(|sign| sign.text).collect();
            if is_unseen(&text) {
                continue;
            }
            let last = &of[of.len() - 1];
            let across = [of[0].across[0], last.across[1]];
            let face = fonts.face(of[0].whose);
            set.signs.push(Sign {
                text,
                across: across.map(|x| exact.at(begin + 2 * x, 0)),
                up: edges,
                is_filled: face.is_none(),
            });
            let Some(face) = face else { continue };
            set.pictures.extend(of.iter().map(|picture| {
                let [x, y] = picture.offset;
                Picture {
                    of: face.clone(),
                    number: picture.picture,
                    at: [
                        exact.at(begin + 2 * (picture.across[0] + x), 0),
                        up(above - y),
                    ],
                }
            }));
        }
    }
    Ok(set)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::typeface::{Joined, Measures, Outline, Run, Typeface};

    /// A font that has nothing but its number.
    #[derive(Debug)]
    struct Numbered(u64);

    impl Typeface for Numbered {
        fn number(&self) -> u64 {
            self.0
        }

        fn measures(&self) -> Measures {
            Measures {
                units: 1,
                above: 1,
                below: 0,
                next: 1,
            }
        }

        fn has(&self, _: &str) -> bool {
            false
        }

        fn joined(&self, _: &Run<'_>) -> Vec<Joined> {
            Vec::new()
        }

        fn missing(&self) -> (u32, i32) {
            (0, 1)
        }

        fn outline(&self, _: u32) -> Arc<Outline> {
            Arc::default()
        }
    }

    /// INCR-10: two texts that are set are one value where every number of them is, to the bit.
    #[test]
    fn a_text_is_the_same_only_to_the_bit() {
        let sign = |text: &str| Sign {
            text: text.to_string(),
            across: [0.0, 1.0],
            up: [0.0, 1.0],
            is_filled: true,
        };
        let picture = Picture {
            of: Face(Arc::new(Numbered(1))),
            number: 1,
            at: [0.0, 0.0],
        };
        let layout = Layout {
            size: 0.0,
            signs: vec![sign("a"), sign("b")],
            pictures: vec![picture.clone(), picture],
            extent: [2.0, 0.0],
        };
        let changed = |change: fn(&mut Layout)| {
            let mut other = layout.clone();
            change(&mut other);
            other
        };
        let others = [
            changed(|of| of.size = -0.0),
            changed(|of| of.extent[1] = -0.0),
            changed(|of| of.signs.truncate(1)),
            changed(|of| of.pictures.truncate(1)),
            changed(|of| of.signs[1].text.push('c')),
            changed(|of| of.signs[1].across[0] = -0.0),
            changed(|of| of.signs[1].up[0] = -0.0),
            changed(|of| of.signs[1].is_filled = false),
            changed(|of| of.pictures[1].of = Face(Arc::new(Numbered(2)))),
            changed(|of| of.pictures[1].number = 2),
            changed(|of| of.pictures[1].at[1] = -0.0),
        ];
        assert!(layout.is_the_same(&layout.clone()));
        for other in &others {
            assert!(!layout.is_the_same(other) && !other.is_the_same(&layout));
            assert!(other.is_the_same(other), "{other:?}");
        }
    }
}
