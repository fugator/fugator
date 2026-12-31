//! Pictures as the films of H.264 hold them: a brightness for each texel, and two differences of colour for each two or four of
//! them. A graphics card can make their colours itself. Each step is told here one by one, so that a shader takes the same ones
//! and finds the same bits.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::medium::Picture;

/// How many numbers a curve has.
pub const CURVE: usize = 1 << 16;

/// How a brightness and two differences become a linear colour.
#[derive(Clone)]
pub struct Differences {
    /// What each number loses, and what the rest is multiplied with, so that a brightness lies from 0 to 1 and a difference on
    /// both sides of 0.
    pub brightness: [f32; 2],
    pub difference: [f32; 2],
    /// How much of the red difference goes into the red, of the blue and of the red one into the green, and of the blue one
    /// into the blue.
    pub parts: [f32; 4],
    /// The linear number for each of so many ([`CURVE`]) from 0 to 1.
    pub curve: Arc<[f32]>,
    /// The way from these colours to those of sRGB, one row for each, where they have other primaries.
    pub matrix: Option<[[f32; 3]; 3]>,
}

impl Differences {
    /// The linear colour of a brightness and two differences, which are numbers of the file.
    #[inline]
    pub fn linear(&self, brightness: f32, blue: f32, red: f32) -> [f32; 4] {
        let y = (brightness - self.brightness[0]) * self.brightness[1];
        let [b, r] = [blue, red].map(|x| (x - self.difference[0]) * self.difference[1]);
        let [of_red, first, second, of_blue] = self.parts;
        let colour = [y + of_red * r, y + first * b + second * r, y + of_blue * b];
        let [red, green, blue] = colour.map(|x| self.through(x));
        let [red, green, blue] = match &self.matrix {
            None => [red, green, blue],
            // A colour that the space of `Color` does not hold becomes one at its edge.
            Some(rows) => rows.map(|[r, g, b]| (r * red + g * green + b * blue).clamp(0.0, 1.0)),
        };
        [red, green, blue, 1.0]
    }

    /// A number from 0 to 1 through the curve.
    #[inline]
    fn through(&self, x: f32) -> f32 {
        // What is no number does not come here, and what lies outside becomes the nearest one.
        const LAST: f32 = (CURVE - 1) as f32;
        self.curve[(x * LAST + 0.5).clamp(0.0, LAST) as usize]
    }
}

/// How the numbers of a picture lie in its planes, row by row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lie {
    /// Whether two rows of texels share one of differences (4:2:0), or each has its own (4:2:2). In a row two texels share one.
    pub shares_rows: bool,
    /// Whether a number takes two bytes, of which the first is the lower one, or one.
    pub is_wide: bool,
}

/// A picture as a brightness for each texel, and two differences of colour for each two or four of them.
#[derive(Clone)]
pub struct Planes {
    size: [u32; 2],
    lie: Lie,
    /// The brightnesses, and the blue and the red differences.
    planes: [Vec<u8>; 3],
    of: Differences,
}

impl Debug for Planes {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let [width, height] = self.size;
        write!(f, "a picture of {width} x {height} texels in planes")
    }
}

impl Planes {
    /// A picture of this size: its brightnesses, and its blue and red differences. None where a number is missing.
    pub fn new(size: [u32; 2], lie: Lie, planes: [Vec<u8>; 3], of: Differences) -> Option<Planes> {
        let new = Planes {
            size,
            lie,
            planes,
            of,
        };
        let numbers = |size: [u32; 2]| size.map(|side| side as usize).iter().product::<usize>();
        let of_colours = numbers(new.of_differences());
        let bytes = if lie.is_wide { 2 } else { 1 };
        let are_there = |plane: &Vec<u8>, numbers: usize| plane.len() >= bytes * numbers;
        let [brightness, blue, red] = &new.planes;
        let is_whole = of_colours > 0
            && are_there(brightness, numbers(size))
            && are_there(blue, of_colours)
            && are_there(red, of_colours)
            && new.of.curve.len() == CURVE;
        is_whole.then_some(new)
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub fn lie(&self) -> Lie {
        self.lie
    }

    /// The bytes of the brightnesses, and of the blue and the red differences.
    pub fn planes(&self) -> &[Vec<u8>; 3] {
        &self.planes
    }

    /// How its numbers become colours.
    pub fn of(&self) -> &Differences {
        &self.of
    }

    /// How many differences stand in a row, and in how many rows.
    pub fn of_differences(&self) -> [u32; 2] {
        let [width, height] = self.size;
        [
            width / 2,
            if self.lie.shares_rows {
                height / 2
            } else {
                height
            },
        ]
    }

    /// How much memory its planes take.
    pub fn bytes(&self) -> usize {
        self.planes.iter().map(Vec::len).sum()
    }

    /// The numbers of a row of a plane that is so wide.
    fn numbers(&self, plane: &[u8], y: usize, width: usize, out: &mut Vec<f32>) {
        out.clear();
        match self.lie.is_wide {
            false => out.extend(plane[y * width..][..width].iter().map(|&x| f32::from(x))),
            true => {
                let row = &plane[2 * y * width..][..2 * width];
                let row = row.as_chunks::<2>().0;
                out.extend(row.iter().map(|&x| f32::from(u16::from_le_bytes(x))));
            }
        }
    }
}

impl Picture for Planes {
    fn size(&self) -> [u32; 2] {
        self.size
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let [of_brightness, blue, red] = &self.planes;
        let y = y as usize;
        let mut brightness = Vec::new();
        self.numbers(of_brightness, y, self.size[0] as usize, &mut brightness);
        let [width, height] = self.of_differences().map(|side| side as usize);
        // A row of differences stands between two rows of texels, and what lies between two of them is mixed.
        let (near, far) = match self.lie.shares_rows {
            true if y.is_multiple_of(2) => (y / 2, (y / 2).saturating_sub(1)),
            true => (y / 2, y / 2 + 1),
            false => (y, y),
        };
        let [near, far] = [near, far].map(|row| row.min(height - 1));
        let mut other = Vec::new();
        // Of whole numbers of 16 bits all that is mixed here comes out exactly.
        let [blue, red] = [blue, red].map(|plane| {
            let mut row = Vec::new();
            self.numbers(plane, near, width, &mut row);
            self.numbers(plane, far, width, &mut other);
            for (x, other) in row.iter_mut().zip(&other) {
                *x = 0.75 * *x + 0.25 * other;
            }
            // The last one stands for the texels behind it.
            row.extend_from_within(width - 1..);
            row.extend_from_within(width - 1..);
            row
        });
        // Each stands at every second texel, and what lies between two of them is their mean.
        for (x, (texel, brightness)) in texels.iter_mut().zip(brightness).enumerate() {
            let k = x / 2;
            let [blue, red] = match x % 2 {
                0 => [blue[k], red[k]],
                _ => [&blue, &red].map(|row| 0.5 * (row[k] + row[k + 1])),
            };
            *texel = self.of.linear(brightness, blue, red);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Colours whose red is the red difference and whose blue is the blue one, each a part of `whole`.
    fn differences(whole: f32) -> Differences {
        Differences {
            brightness: [0.0; 2],
            difference: [0.0, 1.0 / whole],
            parts: [1.0, 0.0, 0.0, 1.0],
            curve: (0..CURVE).map(|k| k as f32).collect(),
            matrix: None,
        }
    }

    /// A picture whose differences are all other ones, and that number of eighths of each that a texel has of them, computed in
    /// whole numbers.
    #[test]
    fn differences_lie_between_the_texels() {
        let [width, height] = [10, 8];
        for shares_rows in [false, true] {
            for is_wide in [false, true] {
                let lie = Lie {
                    shares_rows,
                    is_wide,
                };
                let rows = if shares_rows { height / 2 } else { height };
                // As large as numbers of one byte or of ten bits get.
                let of = |k: u32, factor: u32| match is_wide {
                    true => k * factor * 97 % 1024,
                    false => k * factor * 97 % 256,
                };
                let plane = |count: u32, factor: u32| {
                    let numbers = (0..count).map(|k| of(k, factor));
                    let bytes = numbers.flat_map(|x| x.to_le_bytes().into_iter().take(2));
                    match is_wide {
                        true => bytes.collect(),
                        false => bytes.step_by(2).collect::<Vec<u8>>(),
                    }
                };
                let planes = [
                    plane(width * height, 1),
                    plane(width / 2 * rows, 3),
                    plane(width / 2 * rows, 5),
                ];
                // So that an eighth is a whole number of the curve.
                let whole = 65535.0 / 8.0;
                let picture = Planes::new([width, height], lie, planes, differences(whole));
                let picture = picture.expect("no number is missing");
                for y in 0..height {
                    let mut row = vec![[0.0; 4]; width as usize];
                    picture.row(y, &mut row);
                    let (near, far) = match (shares_rows, y % 2) {
                        (false, _) => (y, y),
                        (true, 0) => (y / 2, (y / 2).max(1) - 1),
                        (true, _) => (y / 2, (y / 2 + 1).min(rows - 1)),
                    };
                    for (x, texel) in (0..).zip(row) {
                        let due = [5, 3].map(|factor| {
                            let at = |x: u32| {
                                let x = x.min(width / 2 - 1);
                                let of = |row: u32| of(row * (width / 2) + x, factor);
                                3 * of(near) + of(far)
                            };
                            at(x / 2) + at(x.div_ceil(2))
                        });
                        assert_eq!([texel[0], texel[2]], due.map(|x| x as f32), "{x} {y}");
                        assert_eq!(texel[3], 1.0);
                    }
                }
            }
        }
    }

    #[test]
    fn a_picture_has_all_its_numbers() {
        let lie = Lie {
            shares_rows: true,
            is_wide: false,
        };
        let picture = |size, sizes: [usize; 3], lie| {
            Planes::new(size, lie, sizes.map(|size| vec![0; size]), differences(1.0))
        };
        assert!(picture([6, 4], [24, 6, 6], lie).is_some());
        for missing in [[23, 6, 6], [24, 5, 6], [24, 6, 5]] {
            assert!(picture([6, 4], missing, lie).is_none(), "{missing:?}");
        }
        let wide = Lie {
            is_wide: true,
            ..lie
        };
        assert!(picture([6, 4], [48, 12, 12], wide).is_some());
        assert!(picture([6, 4], [48, 12, 11], wide).is_none());
        let of_each_row = Lie {
            shares_rows: false,
            ..lie
        };
        assert!(picture([6, 4], [24, 12, 12], of_each_row).is_some());
        assert!(picture([6, 4], [24, 6, 6], of_each_row).is_none());
        assert!(picture([0, 4], [24, 6, 6], lie).is_none());
        assert!(picture([1, 4], [24, 6, 6], lie).is_none());
    }
}
