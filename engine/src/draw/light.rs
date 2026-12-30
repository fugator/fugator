//! About how long the CPU takes to draw some shapes. That says whether it may draw them in the place of a device that is not
//! ready yet ([`crate::drawing::Drawing::is_light`]).

use std::ops::Range;

use super::bound::Certain;
use super::edge::Polygon;
use super::letters::{Letters, Seen};
use super::outline::Region;
use super::paint::{Shape, rows_of_a_band};
use super::sheet::Drawn;
use super::stroke::Stroke;
use super::view::MIDDLE;

/// What these take, each as long as so many steps for the value of a texel: to see what is certain of a texel in the box of
/// a triangle or of a tube, whether one probe lies on them, how deep it lies there, which place of its centre line is the
/// nearest one of a stroke, to mark a texel in the box of a sign, where the contour of a sign passes a row of probes, to look
/// at a texel around all signs of a text and at one that some of them cover, to see whether a sign reaches a band of the
/// target, and to bring a texel of that from the device and back. Measured with 54 drawings: most took the CPU between half
/// and twice as long as this says.
const TEXEL_OF_A_TRIANGLE: f64 = 32.0;
const PROBE_OF_A_TRIANGLE: f64 = 32.0;
const DEPTH_OF_A_TRIANGLE: f64 = 4.0;
const TEXEL_OF_A_TUBE: f64 = 24.0;
const PROBE_OF_A_TUBE: f64 = 4.0;
const DEPTH_OF_A_TUBE: f64 = 28.0;
const NEAREST: f64 = 64.0;
const TEXEL_OF_A_PICTURE: f64 = 1.0;
const PASS_OF_A_PICTURE: f64 = 64.0;
const TEXEL_AROUND_A_TEXT: f64 = 0.25;
const TEXEL_OF_A_TEXT: f64 = 32.0;
const SIGN_OF_A_BAND: f64 = 32.0;
const TEXEL_OF_THE_TARGET: f64 = 32.0;

/// How many columns and how many rows of a box one looks at.
const SOME: usize = 5;

/// How long something takes, and how many texels it covers.
type Work = [f64; 2];

fn both([a, b]: Work, [c, d]: Work) -> Work {
    [a + c, b + d]
}

/// What all texels of a box make, as one in the middle of each of some equal parts of it says. A tube that runs across its box
/// reaches few of them.
fn all_of([columns, rows]: [Range<usize>; 2], one: impl Fn([usize; 2]) -> Work) -> Work {
    let some = |side: &Range<usize>| side.len().min(SOME);
    let middle = |side: &Range<usize>, n| side.start + (2 * n + 1) * side.len() / (2 * some(side));
    let mut sum = [0.0; 2];
    for row in 0..some(&rows) {
        for column in 0..some(&columns) {
            sum = both(sum, one([middle(&columns, column), middle(&rows, row)]));
        }
    }
    let seen = (some(&columns) * some(&rows)).max(1);
    let each = (columns.len() * rows.len()) as f64 / seen as f64;
    sum.map(|sum| sum * each)
}

impl Drawn<'_> {
    /// How long the CPU takes to draw it, where the value of a texel that a shape covers takes so many steps: about as long as
    /// so many steps for values.
    pub(crate) fn takes(&self, of_a_value: usize) -> f64 {
        let shapes = self.shapes.iter().map(|shape| match shape {
            Shape::Triangle(triangle) => {
                let [takes, covers] = self.of_a_polygon(&triangle.seen);
                takes + covers * (self.depths_on_a_plane() + of_a_value as f64)
            }
            Shape::Strokes(strokes) => {
                let strokes = strokes.iter().map(|of| self.of_a_stroke(of, of_a_value));
                strokes.sum()
            }
            Shape::Letters(letters) => self.of_a_text(letters, of_a_value),
        });
        TEXEL_OF_THE_TARGET * (self.rays.width * self.rays.height) as f64 + shapes.sum::<f64>()
    }

    fn probes(&self) -> f64 {
        self.wanted().count_ones() as f64
    }

    /// How long it takes to see how deep all probes of a texel lie on a plane, if that counts.
    fn depths_on_a_plane(&self) -> f64 {
        match self.has_depths {
            true => DEPTH_OF_A_TRIANGLE * self.probes(),
            false => 0.0,
        }
    }

    fn of_a_text(&self, letters: &Letters, of_a_value: usize) -> f64 {
        let [columns, rows] = letters.reach(self.rays, &(0..self.rays.height));
        let around = (columns.len() * rows.len()) as f64;
        let signs = letters.seen.iter().map(|seen| match seen {
            Seen::Box(seen) => self.of_a_polygon(seen),
            Seen::Picture(seen) => self.of_a_picture(seen),
        });
        let [takes, covers] = signs.fold([0.0; 2], both);
        // Where several signs cover a texel, it has one value there.
        let of_a_texel = TEXEL_OF_A_TEXT + self.depths_on_a_plane() + of_a_value as f64;
        let bands = self.rays.height.div_ceil(rows_of_a_band(self.rays.width));
        takes
            + SIGN_OF_A_BAND * (letters.seen.len() * bands) as f64
            + TEXEL_AROUND_A_TEXT * around
            + covers.min(around) * of_a_texel
    }

    fn of_a_picture(&self, seen: &Region) -> Work {
        let [columns, rows] = seen.reach(self.rays);
        let covers = (columns.len() * rows.len()) as f64;
        let passes = seen.passes(self.rays, rows.len()) as f64;
        [
            PASS_OF_A_PICTURE * passes + TEXEL_OF_A_PICTURE * covers,
            covers,
        ]
    }

    fn of_a_polygon(&self, seen: &Polygon) -> Work {
        let [columns, rows] = seen.reach(self.rays);
        let at_the_edges = 2 * (columns.len() + rows.len());
        let [takes, covers] = all_of([columns, rows], |texel| {
            let is_covered = seen.covers_all(self.rays.texel(texel)) != Some(false);
            [TEXEL_OF_A_TRIANGLE, f64::from(u8::from(is_covered))]
        });
        let of_the_edges = PROBE_OF_A_TRIANGLE * self.probes() * at_the_edges as f64;
        [takes + of_the_edges, covers]
    }

    fn of_a_stroke(&self, stroke: &Stroke, of_a_value: usize) -> f64 {
        let view = &self.rays.view;
        let tubes = stroke.tubes.iter().map(|tube| {
            all_of([tube.columns(), tube.rows()], |texel| {
                let of_a_probe = match tube.certain(view, self.rays.ray(texel, MIDDLE)) {
                    Some(Certain::Outside) => return [TEXEL_OF_A_TUBE, 0.0],
                    _ if self.has_depths => DEPTH_OF_A_TUBE,
                    Some(Certain::Inside) => 0.0,
                    None => PROBE_OF_A_TUBE,
                };
                // The nearest place asks once more how deep it lies.
                let takes = TEXEL_OF_A_TUBE + DEPTH_OF_A_TUBE + self.probes() * of_a_probe;
                [takes, 1.0]
            })
        });
        let [takes, covers] = tubes.fold([0.0; 2], both);
        // Where several tubes of a stroke cover a texel, it has one value there.
        let covers = covers.min((self.rays.width * self.rays.height) as f64);
        takes + covers * (NEAREST + of_a_value as f64)
    }
}
