//! What a `Font` names (`96-lettering`): a file in the formats TrueType or OpenType, and Inter, which the engine brings
//! along (LETTER-02). Which pictures stand for a text and where harfrust says, and skrifa what they look like (ADR-0179).
//! Both compute in the units of the font here, so that nothing is rounded.

use std::collections::HashMap;
use std::fmt::{self, Debug, Formatter};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Read;
use std::ops::Range;
use std::sync::{Arc, LazyLock, Mutex};

use fugator::media::{Opened, Opening};
use fugator::medium::Medium;
use fugator::typeface::{Contour, Face, Joined, Measures, Outline, Part, Run, Typeface};
use harfrust::{Buffer, Direction, Feature, Script, ShapeOptions, ShaperFont, Tag, shape, unicode};
use skrifa::bitmap::{BitmapFormat, BitmapStrikes};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider};

use super::{guarded, locked};

/// How such a file begins: with outlines as TrueType has them, the same as Apple writes it, or with those of PostScript.
const BEGINS: [&[u8; 4]; 3] = [&[0, 1, 0, 0], b"true", b"OTTO"];

/// The most bytes that are read of one: the largest that carry every sign of Chinese have a tenth of that.
const LARGEST: u64 = 1 << 28;

/// The units that the field of a sign can have by the format.
const UNITS: Range<u16> = 16..16_385;

/// How many answers of a font are kept, and of how many parts together, such as the signs of the runs: a text on a wall
/// has far fewer.
const KEPT: [usize; 2] = [1 << 12, 1 << 20];

const NO_FONT: &str = "this is no font in the format TrueType or OpenType";

/// The number that OpenType gives the picture for a sign that a font does not have.
const MISSING: u32 = 0;

/// Reads the font in this file.
pub(crate) fn font(of: &Opening<'_>) -> Result<Opened, String> {
    let mut file = of.lies.opens(None).map_err(|problem| problem.to_string())?;
    let mut bytes = Vec::new();
    // What is something else may be large.
    for more in [BEGINS[0].len() as u64, LARGEST] {
        let read = file.by_ref().take(more).read_to_end(&mut bytes);
        read.map_err(|problem| problem.to_string())?;
        if !is_a_font(&bytes) {
            return Err(NO_FONT.to_string());
        }
    }
    let font = guarded(|| OfAFile::new(bytes).ok_or_else(|| NO_FONT.to_string()))?;
    Ok(Opened {
        medium: Medium::font(Face(Arc::new(font))),
        unreadable: Vec::new(),
    })
}

fn is_a_font(bytes: &[u8]) -> bool {
    BEGINS.iter().any(|begin| bytes.starts_with(&begin[..]))
}

/// Inter, with an empty box for a sign that it does not have (`font/make.py`).
pub(crate) fn brought_along() -> Face {
    static INTER: LazyLock<Face> = LazyLock::new(|| {
        let font = OfAFile::new(include_bytes!("../font/Inter-Regular.ttf").to_vec());
        Face(Arc::new(font.expect("the file is a font")))
    });
    INTER.clone()
}

/// The signs of a run in one, whether it goes from right to left, and whether all digits are to be equally wide.
type Named = (String, bool, bool);

/// What a font has answered, by what it was asked for.
struct Kept<K, V> {
    answers: HashMap<K, V>,
    /// Of how many parts all of them are.
    parts: usize,
}

impl<K, V> Default for Kept<K, V> {
    fn default() -> Kept<K, V> {
        Kept {
            answers: HashMap::new(),
            parts: 0,
        }
    }
}

impl<K: Eq + Hash, V: Clone> Kept<K, V> {
    /// The answer to this, or what this makes, with how many parts it has, which is kept from then on.
    fn ask(of: &Mutex<Self>, name: K, make: impl FnOnce(&K) -> (V, usize)) -> V {
        if let Some(answer) = locked(of).answers.get(&name) {
            return answer.clone();
        }
        let (answer, parts) = make(&name);
        // One that is larger than all that may be kept is made each time.
        if parts <= KEPT[1] {
            let mut of = locked(of);
            if of.answers.len() >= KEPT[0] || of.parts + parts > KEPT[1] {
                *of = Kept::default();
            }
            if of.answers.insert(name, answer.clone()).is_none() {
                of.parts += parts;
            }
        }
        answer
    }
}

/// A font out of a file.
struct OfAFile {
    number: u64,
    bytes: Vec<u8>,
    /// The same bytes, as harfrust reads them.
    shaped: harfrust::Font,
    measures: Measures,
    /// How wide the picture for a sign is that it does not have.
    wide: i32,
    /// Whether it has pictures for a sign.
    has: Mutex<Kept<String, bool>>,
    runs: Mutex<Kept<Named, Arc<[Joined]>>>,
    outlines: Mutex<Kept<u32, Arc<Outline>>>,
}

impl Debug for OfAFile {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "font {:x}", self.number)
    }
}

impl OfAFile {
    fn new(bytes: Vec<u8>) -> Option<OfAFile> {
        let mut hash = DefaultHasher::new();
        hash.write(&bytes);
        let font = FontRef::new(&bytes).ok()?;
        let of = font.metrics(Size::unscaled(), LocationRef::default());
        // Whole numbers, and so is what the font leaves free between two lines.
        let [above, below, between] = [of.ascent, -of.descent, of.leading].map(|of| of as i32);
        let measures = Measures {
            units: of.units_per_em,
            above,
            below,
            next: above + below + between,
        };
        let is_one = UNITS.contains(&measures.units) && font.charmap().has_map();
        let shaped = harfrust::Font::new(bytes.clone(), 0).filter(|_| is_one)?;
        let wide = ShaperFont::new(&shaped).glyph_h_advance(GlyphId::new(MISSING));
        Some(OfAFile {
            number: hash.finish(),
            bytes,
            shaped,
            measures,
            wide,
            has: Mutex::default(),
            runs: Mutex::default(),
            outlines: Mutex::default(),
        })
    }

    fn font(&self) -> FontRef<'_> {
        FontRef::new(&self.bytes).expect("it was read before")
    }

    /// The pictures for these signs, as they join.
    fn shape(&self, run: &Run<'_>) -> Result<Vec<Joined>, String> {
        let direction = match run.is_from_the_right {
            true => Direction::RightToLeft,
            false => Direction::LeftToRight,
        };
        let digits = [Feature::new(Tag::new(b"tnum"), 1, ..)];
        let features = &digits[..usize::from(run.has_fixed_digits)];
        let mut parts = in_scripts(run.signs);
        if run.is_from_the_right {
            parts.reverse();
        }
        let font = ShaperFont::new(&self.shaped);
        let mut joined = Vec::with_capacity(run.signs.len());
        for (part, script) in parts {
            let mut buffer = Buffer::new();
            for sign in part {
                for c in run.signs[sign].chars() {
                    buffer.push(c.into(), sign as u32);
                }
            }
            buffer.set_direction(direction);
            buffer.set_script(script);
            let options = ShapeOptions::new().features(features);
            shape(&font, &mut buffer, options).map_err(|problem| problem.to_string())?;
            let pictures = buffer.glyph_infos().iter().zip(buffer.glyph_positions());
            joined.extend(pictures.map(|(of, at)| Joined {
                picture: of.glyph_id,
                sign: of.cluster as usize,
                advance: at.x_advance,
                offset: [at.x_offset, at.y_offset],
            }));
        }
        Ok(joined)
    }

    /// Whether a picture has colours of its own (LETTER-05).
    fn is_coloured(&self, picture: GlyphId) -> bool {
        let font = self.font();
        let formats = [BitmapFormat::Sbix, BitmapFormat::Cbdt].into_iter();
        let mut strikes = formats.filter_map(|format| BitmapStrikes::with_format(&font, format));
        font.color_glyphs().get(picture).is_some()
            || font
                .svg()
                .is_ok_and(|svg| svg.glyph_data(picture).is_some())
            || strikes.any(|strikes| strikes.iter().any(|of| of.get(picture).is_some()))
    }
}

impl Typeface for OfAFile {
    fn number(&self) -> u64 {
        self.number
    }

    fn measures(&self) -> Measures {
        self.measures
    }

    fn has(&self, sign: &str) -> bool {
        Kept::ask(&self.has, sign.to_string(), |sign| {
            let run = Run {
                signs: &[sign],
                is_from_the_right: false,
                has_fixed_digits: false,
            };
            let has = guarded(|| {
                let font = self.font();
                let pictures = self.shape(&run)?;
                Ok(pictures.iter().all(|of| {
                    let picture = GlyphId::new(of.picture);
                    of.picture != MISSING
                        && font.outline_glyphs().get(picture).is_some()
                        && !self.is_coloured(picture)
                }))
            });
            (has.unwrap_or(false), sign.len())
        })
    }

    fn joined(&self, run: &Run<'_>) -> Vec<Joined> {
        // Between two signs stands what no sign has in it.
        let name = (
            run.signs.join("\n"),
            run.is_from_the_right,
            run.has_fixed_digits,
        );
        let joined = Kept::ask(&self.runs, name, |(signs, ..)| {
            let joined = guarded(|| self.shape(run)).unwrap_or_default();
            let parts = joined.len().max(signs.len());
            (joined.into(), parts)
        });
        joined.to_vec()
    }

    fn missing(&self) -> (u32, i32) {
        (MISSING, self.wide)
    }

    fn outline(&self, picture: u32) -> Arc<Outline> {
        Kept::ask(&self.outlines, picture, |&picture| {
            let outline = guarded(|| {
                let mut lines = Lines::default();
                if let Some(of) = self.font().outline_glyphs().get(GlyphId::new(picture)) {
                    let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
                    let drawn = of.draw(settings, &mut lines);
                    drawn.map_err(|problem| problem.to_string())?;
                }
                Ok(lines.outline())
            });
            let outline = outline.unwrap_or_default();
            let parts = outline.contours.iter().map(|of| of.parts.len()).sum();
            (Arc::new(outline), parts)
        })
    }
}

/// The signs in parts of one script each, as a font has its rules for each on its own. What belongs to none, such as a
/// digit or a point, stands with those before it, or behind it where there are none.
fn in_scripts(signs: &[&str]) -> Vec<(Range<usize>, Option<Script>)> {
    let none = [Script::COMMON, Script::INHERITED, Script::UNKNOWN];
    let mut parts: Vec<(Range<usize>, Option<Script>)> = Vec::new();
    for (k, sign) in signs.iter().enumerate() {
        let mut scripts = sign.chars().map(|c| unicode::script(c.into()));
        let script = scripts.find(|script| !none.contains(script));
        match parts.last_mut() {
            Some((part, of)) if of.is_none() || script.is_none() || *of == script => {
                part.end = k + 1;
                *of = of.or(script);
            }
            _ => parts.push((k..k + 1, script)),
        }
    }
    parts
}

/// The contours of a picture, as skrifa draws them.
#[derive(Default)]
struct Lines {
    contours: Vec<Contour>,
    end: [f32; 2],
}

impl Lines {
    fn adds(&mut self, part: Part, end: [f32; 2]) {
        if let Some(contour) = self.contours.last_mut() {
            contour.parts.push(part);
        }
        self.end = end;
    }

    /// The last contour goes back to where it began.
    fn closes(&mut self) {
        if let Some(contour) = self.contours.last()
            && contour.begin != self.end
        {
            let begin = contour.begin;
            self.adds(Part::Line(begin), begin);
        }
    }

    fn outline(mut self) -> Outline {
        self.closes();
        self.contours.retain(|contour| !contour.parts.is_empty());
        Outline {
            contours: self.contours,
        }
    }
}

impl OutlinePen for Lines {
    fn move_to(&mut self, x: f32, y: f32) {
        self.closes();
        self.contours.push(Contour {
            begin: [x, y],
            parts: Vec::new(),
        });
        self.end = [x, y];
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.adds(Part::Line([x, y]), [x, y]);
    }

    fn quad_to(&mut self, ax: f32, ay: f32, x: f32, y: f32) {
        self.adds(Part::Quadratic([[ax, ay], [x, y]]), [x, y]);
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.adds(Part::Cubic([[ax, ay], [bx, by], [x, y]]), [x, y]);
    }

    fn close(&mut self) {
        self.closes();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_is_known_by_how_it_begins() {
        for begin in BEGINS {
            let file = [&begin[..], b" and more"].concat();
            assert!(is_a_font(&file[..]));
            // One that breaks off there is none.
            assert!(!is_a_font(&file[..3]));
        }
        assert!(!is_a_font(&b"wOFF and more"[..]));
        assert!(!is_a_font(&b""[..]));
    }

    #[test]
    fn a_sign_of_no_script_stands_with_those_before_it() {
        let parts = |text: &str| -> Vec<Range<usize>> {
            let signs: Vec<String> = text.chars().map(String::from).collect();
            let signs: Vec<&str> = signs.iter().map(String::as_str).collect();
            let parts = in_scripts(&signs).into_iter();
            parts.map(|(part, _)| part).collect()
        };
        assert_eq!(parts("1. ab, \u{416}\u{416} 2c"), [0..7, 7..11, 11..12]);
        assert_eq!(parts("1 2").len(), 1);
        assert!(parts("").is_empty());
    }

    #[test]
    fn a_font_keeps_only_so_many_answers() {
        let kept = Mutex::new(Kept::default());
        let mut made = 0;
        let mut ask = |name: usize, parts: usize| {
            let answer = Kept::ask(&kept, name, |&name| {
                made += 1;
                (name * 2, parts)
            });
            assert_eq!(answer, name * 2);
            made
        };
        assert_eq!([ask(1, 1), ask(1, 1)], [1; 2]);
        // One that is too large is made each time, and those before it stay.
        assert_eq!([ask(2, KEPT[1] + 1), ask(2, KEPT[1] + 1)], [2, 3]);
        assert_eq!(ask(1, 1), 3);
        for name in 3..3 + 3 * KEPT[0] {
            ask(name, KEPT[1] / 1000);
            assert!(locked(&kept).parts <= KEPT[1]);
        }
        for name in 0..3 * KEPT[0] {
            ask(name, 0);
            assert!(locked(&kept).answers.len() <= KEPT[0]);
        }
    }
}
