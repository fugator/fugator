//! Fonts, as far as the engine sets and draws a text with them (`96-lettering`): how wide their pictures are, how they
//! join and what one sees of them (LETTER-24). What reads a file with a font takes crates from outside (ADR-0179), so
//! that `engine/media/` brings it; the engine itself has only the test font of the model.

use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Arc;

/// A font that was read. Every length in it is a whole number of its units.
pub trait Typeface: Debug + Send + Sync {
    /// The same number for each reading of the same file, and another one for every other file: two texts are the same
    /// only where their pictures are.
    fn number(&self) -> u64;

    fn measures(&self) -> Measures;

    /// Whether it has pictures for what one sees as this one sign, and none of them brings its own colours (LETTER-04,
    /// LETTER-05).
    fn has(&self, sign: &str) -> bool;

    /// The pictures for some signs that stand side by side, from left to right, as they join (LETTER-24). A sign that is
    /// not among them stands in the picture of the one before it.
    fn joined(&self, run: &Run<'_>) -> Vec<Joined>;

    /// The picture for a sign that it does not have (LETTER-04), and how far the next one stands from it.
    fn missing(&self) -> (u32, i32);

    /// What one sees of a picture.
    fn outline(&self, picture: u32) -> Arc<Outline>;
}

/// The measures of a font for each of its lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measures {
    /// How many units the field is high in which the signs are drawn, which is `:size` (LETTER-09): from 1 to 16384.
    pub units: u16,
    /// How far a line reaches over the one on which the letters stand, and how far under it (LETTER-19).
    pub above: i32,
    pub below: i32,
    /// How far the next line stands below one (LETTER-19).
    pub next: i32,
}

/// Signs of a line that stand side by side, all in one direction and with the pictures of one font.
#[derive(Clone, Copy, Debug)]
pub struct Run<'r> {
    /// In the order in which one reads them.
    pub signs: &'r [&'r str],
    pub is_from_the_right: bool,
    /// Whether all digits are to be equally wide, if the font has such ones (LETTER-23).
    pub has_fixed_digits: bool,
}

/// A picture of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Joined {
    pub picture: u32,
    /// The number of its sign in the run, or of the first one of several.
    pub sign: usize,
    /// How far the next picture stands from this one, to the right.
    pub advance: i32,
    /// How far to the right and up it stands from its place.
    pub offset: [i32; 2],
}

/// What one sees of a picture: the places that its contours go around, in whichever direction, more often one way than
/// the other. They lie around its zero point on the line on which the letters stand, to the right and up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    contours: Vec<Contour>,
    around: [[f32; 2]; 2],
}

/// A line that ends where it begins.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contour {
    pub begin: [f32; 2],
    pub parts: Vec<Part>,
}

/// A part of a contour from the end of the one before to its own, which is the last of its points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Line([f32; 2]),
    Quadratic([[f32; 2]; 2]),
    Cubic([[f32; 2]; 3]),
}

impl Part {
    pub(crate) fn end(&self) -> [f32; 2] {
        match *self {
            Part::Line(end) | Part::Quadratic([.., end]) | Part::Cubic([.., end]) => end,
        }
    }

    /// Between its points and its begin lies all of it.
    fn points(&self) -> &[[f32; 2]] {
        match self {
            Part::Line(end) => std::slice::from_ref(end),
            Part::Quadratic(points) => points,
            Part::Cubic(points) => points,
        }
    }
}

impl Outline {
    pub fn new(contours: Vec<Contour>) -> Outline {
        let points = contours.iter().flat_map(|of| {
            let parts = of.parts.iter().flat_map(Part::points);
            [&of.begin].into_iter().chain(parts)
        });
        let ends = points.map(|point| point.map(|x| [x; 2]));
        let around =
            ends.reduce(|a, b| [0, 1].map(|n| [a[n][0].min(b[n][0]), a[n][1].max(b[n][1])]));
        Outline {
            around: around.unwrap_or_default(),
            contours,
        }
    }

    /// Each of them goes back to where it begins.
    pub fn contours(&self) -> &[Contour] {
        &self.contours
    }

    /// The field in which it lies: from left to right, and up.
    pub(crate) fn around(&self) -> [[f32; 2]; 2] {
        self.around
    }
}

/// The font of a text or of a part of it. It is the same as another one that was read from the same.
#[derive(Clone, Debug)]
pub struct Face(pub Arc<dyn Typeface>);

impl PartialEq for Face {
    fn eq(&self, other: &Face) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.number() == other.0.number()
    }
}

impl Eq for Face {}

/// The fonts that one has for a program.
#[derive(Clone, Debug, Default)]
pub struct Faces {
    /// The one that the engine brings along (LETTER-02); without it that is the test font of the model (LETTER-24).
    pub brought: Option<Face>,
    /// By the name of each source what stands in its file now: a recording says only that a font was there.
    pub read: HashMap<String, Face>,
}

impl From<Option<Face>> for Faces {
    fn from(brought: Option<Face>) -> Faces {
        Faces {
            brought,
            ..Faces::default()
        }
    }
}
