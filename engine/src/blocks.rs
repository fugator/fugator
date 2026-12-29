//! Pictures in blocks of four by four texels (S3TC and RGTC), as the films of HAP hold them: a graphics card can unpack them
//! itself, each texel from the few bytes of its block. What a block says is told in whole numbers here, so that a shader
//! finds the same ones.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::medium::Picture;

/// What the blocks of a texture say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Colours (DXT1).
    Colours,
    /// Colours and an opacity (DXT5).
    WithOpacity,
    /// A brightness and two differences, which are the finer the smaller they are (DXT5).
    Differences,
    /// An opacity alone (RGTC1).
    Opacity,
}

impl Kind {
    /// How many words a block has.
    pub fn words(self) -> usize {
        match self {
            Kind::Colours | Kind::Opacity => 2,
            Kind::WithOpacity | Kind::Differences => 4,
        }
    }
}

/// The blocks of a texture, row by row, in words of four bytes each, of which the first is the least.
#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub kind: Kind,
    pub words: Vec<i32>,
}

impl Texture {
    /// Those in these bytes.
    pub fn of(kind: Kind, bytes: &[u8]) -> Texture {
        let words = bytes.as_chunks().0.iter().copied();
        let words = words.map(i32::from_le_bytes).collect();
        Texture { kind, words }
    }
}

/// A picture whose texels lie in blocks.
#[derive(Clone)]
pub struct InBlocks {
    size: [u32; 2],
    textures: Vec<Texture>,
    curve: Arc<[f32]>,
}

impl Debug for InBlocks {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let [width, height] = self.size;
        write!(f, "a picture of {width} x {height} texels in blocks")
    }
}

impl InBlocks {
    /// A picture of this size. Several textures make it one after the other, such as one of colours and one of opacities.
    /// `curve` has the linear number for each of the 256 that a colour can have. None where a block is missing.
    pub fn new(size: [u32; 2], textures: Vec<Texture>, curve: Arc<[f32]>) -> Option<InBlocks> {
        let blocks: usize = size.map(|side| side.div_ceil(4) as usize).iter().product();
        let is_whole = |of: &Texture| of.words.len() >= blocks * of.kind.words();
        let is_whole = blocks > 0 && textures.iter().all(is_whole) && curve.len() == 256;
        is_whole.then_some(InBlocks {
            size,
            textures,
            curve,
        })
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub fn textures(&self) -> &[Texture] {
        &self.textures
    }

    pub fn curve(&self) -> &[f32] {
        &self.curve
    }

    /// How much memory its blocks take.
    pub fn bytes(&self) -> usize {
        self.textures.iter().map(|of| 4 * of.words.len()).sum()
    }

    /// The share of the light that an opacity of 8 bits stands for.
    pub fn share(opacity: u8) -> f32 {
        f32::from(opacity) / 255.0
    }

    /// Its texels, unpacked by so many threads.
    pub(crate) fn unpacked(&self, threads: usize) -> impl Picture {
        let [width, height] = self.size.map(|side| side as usize);
        let mut texels = vec![[0, 0, 0, 255]; width * height];
        for Texture { kind, words } in &self.textures {
            let row = width.div_ceil(4) * kind.words();
            let rows = height.div_ceil(4).div_ceil(threads.max(1)).max(1);
            std::thread::scope(|scope| {
                let parts = words
                    .chunks(rows * row)
                    .zip(texels.chunks_mut(rows * 4 * width));
                for (words, texels) in parts {
                    scope.spawn(move || {
                        let rows = words.chunks(row).zip(texels.chunks_mut(4 * width));
                        rows.for_each(|(words, texels)| lays(*kind, words, texels, width));
                    });
                }
            });
        }
        Unpacked { of: self, texels }
    }
}

/// Such a picture as the numbers of its curve, with an opacity.
struct Unpacked<'b> {
    of: &'b InBlocks,
    texels: Vec<[u8; 4]>,
}

impl Picture for Unpacked<'_> {
    fn size(&self) -> [u32; 2] {
        self.of.size
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let width = self.of.size[0] as usize;
        let row = &self.texels[y as usize * width..][..width];
        let curve = &self.of.curve;
        for (texel, &[red, green, blue, opacity]) in texels.iter_mut().zip(row) {
            let opacity = InBlocks::share(opacity);
            let [red, green, blue] = [red, green, blue].map(|x| curve[usize::from(x)] * opacity);
            *texel = [red, green, blue, opacity];
        }
    }
}

/// Lays a row of blocks on up to four rows of texels.
fn lays(kind: Kind, words: &[i32], texels: &mut [[u8; 4]], width: usize) {
    for (k, block) in words.chunks(kind.words()).enumerate() {
        let of = of_block(block, kind);
        for (y, row) in texels.chunks_mut(width).enumerate() {
            let there = row[4 * k..].iter_mut().zip(&of[4 * y..4 * y + 4]);
            for (texel, new) in there {
                match kind {
                    Kind::Opacity => texel[3] = new[3],
                    _ => *texel = *new,
                }
            }
        }
    }
}

/// The sixteen texels of a block, row by row.
fn of_block(block: &[i32], kind: Kind) -> [[u8; 4]; 16] {
    let word = |k: usize| block[k].cast_unsigned();
    let mut texels = [[0, 0, 0, 255]; 16];
    if kind != Kind::Opacity {
        let is_alone = kind == Kind::Colours;
        let begin = kind.words() - 2;
        colours([word(begin), word(begin + 1)], is_alone, &mut texels);
    }
    if kind != Kind::Colours {
        opacities([word(0), word(1)], &mut texels);
    }
    if kind == Kind::Differences {
        texels = texels.map(of_differences);
    }
    texels
}

/// The colours of a block (S3TC): two of them, and two between them. `is_alone`: no opacities stand beside them, and then
/// one of the four may be black.
fn colours([ends, which]: [u32; 2], is_alone: bool, texels: &mut [[u8; 4]; 16]) {
    let ends = [ends & 0xffff, ends >> 16];
    let [first, second] = ends.map(|of| {
        let [red, green, blue] = [of >> 11, of >> 5 & 0x3f, of & 0x1f];
        [
            red << 3 | red >> 2,
            green << 2 | green >> 4,
            blue << 3 | blue >> 2,
        ]
    });
    let mixed = |a: u32, b: u32, whole: u32| {
        [0, 1, 2].map(|k| (a * first[k] + b * second[k] + whole / 2) / whole)
    };
    let four = match is_alone && ends[0] <= ends[1] {
        true => [first, second, mixed(1, 1, 2), [0; 3]],
        false => [first, second, mixed(2, 1, 3), mixed(1, 2, 3)],
    };
    let four = four.map(|colour| colour.map(|x| x as u8));
    for (k, texel) in texels.iter_mut().enumerate() {
        let [red, green, blue] = four[(which >> (2 * k) & 3) as usize];
        [texel[0], texel[1], texel[2]] = [red, green, blue];
    }
}

/// The opacities of a block (RGTC1, and the first half of DXT5): two of them, and those between them.
fn opacities([low, high]: [u32; 2], texels: &mut [[u8; 4]; 16]) {
    let [first, second] = [low & 0xff, low >> 8 & 0xff];
    let eight: [u32; 8] = std::array::from_fn(|k| match (k as u32, first > second) {
        (0, _) => first,
        (1, _) => second,
        (k, true) => ((8 - k) * first + (k - 1) * second + 3) / 7,
        (6, false) => 0,
        (7, false) => 255,
        (k, false) => ((6 - k) * first + (k - 1) * second + 2) / 5,
    });
    let which = (u64::from(high) << 32 | u64::from(low)) >> 16;
    for (k, texel) in texels.iter_mut().enumerate() {
        texel[3] = eight[(which >> (3 * k) & 7) as usize] as u8;
    }
}

/// The colour that a brightness, the last of these four, and two differences make. Each difference counts from 128 on, and
/// the third number says how fine they are: of 8 more they are so many times as large as they stand there. What lies
/// between two numbers becomes the nearer one, and what lies outside the last one there.
fn of_differences([orange, green, fine, brightness]: [u8; 4]) -> [u8; 4] {
    let [orange, green, brightness] = [orange, green, brightness].map(i32::from);
    let [orange, green] = [orange, green].map(|x| x - 128);
    let whole = i32::from(fine) + 8;
    let colour = [orange - green, green, -orange - green].map(|difference| {
        let sum = brightness * whole + 8 * difference;
        ((2 * sum.max(0) + whole) / (2 * whole)).min(255) as u8
    });
    [colour[0], colour[1], colour[2], 255]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texels(textures: &[(Kind, &[u8])], size: [u32; 2]) -> Vec<[u8; 4]> {
        let of = textures
            .iter()
            .map(|&(kind, bytes)| Texture::of(kind, bytes));
        let curve = (0..256).map(|k| k as f32 / 255.0).collect();
        let blocks = InBlocks::new(size, of.collect(), curve).expect("all blocks are there");
        let picture = blocks.unpacked(2);
        let row = |y| {
            let mut row = vec![[0.0; 4]; size[0] as usize];
            picture.row(y, &mut row);
            row
        };
        // Where the opacity is whole the curve gives the numbers themselves.
        let numbers = |texel: [f32; 4]| texel.map(|x| (x * 255.0).round() as u8);
        (0..size[1]).flat_map(row).map(numbers).collect()
    }

    fn reds(block: &[u8; 8]) -> [u8; 4] {
        let texels = texels(&[(Kind::Colours, block)], [4, 4]);
        [0, 1, 2, 3].map(|k| texels[k][0])
    }

    /// The two ends of a block and those between them, in the columns.
    const COLOURS: [u8; 8] = [0x00, 0xf8, 0x00, 0x00, 0xe4, 0xe4, 0xe4, 0xe4];

    #[test]
    fn a_block_says_sixteen_colours() {
        // Red, black, and a third of the way between them on either side.
        assert_eq!(reds(&COLOURS), [255, 0, 170, 85]);
        // The other way round there is one between them, and black.
        let turned = [0x00, 0x00, 0x00, 0xf8, 0xe4, 0xe4, 0xe4, 0xe4];
        assert_eq!(reds(&turned), [0, 255, 128, 0]);
    }

    #[test]
    fn a_picture_ends_in_the_middle_of_a_block() {
        let row = [COLOURS, COLOURS].concat();
        let whole = texels(&[(Kind::Colours, &[&row[..], &row].concat())], [8, 8]);
        let part = texels(&[(Kind::Colours, &[&row[..], &row].concat())], [7, 5]);
        for (k, texel) in part.iter().enumerate() {
            assert_eq!(*texel, whole[k / 7 * 8 + k % 7]);
        }
        let curve: Arc<[f32]> = vec![0.0; 256].into();
        let one = || vec![Texture::of(Kind::Colours, &COLOURS)];
        assert!(InBlocks::new([4, 4], one(), Arc::clone(&curve)).is_some());
        assert!(InBlocks::new([5, 4], one(), Arc::clone(&curve)).is_none());
        assert!(InBlocks::new([0, 4], one(), curve).is_none());
    }

    #[test]
    fn colours_and_opacities_stand_in_two_textures() {
        // Differences of nothing, and a brightness that is all there.
        let differences = [
            255, 255, 0, 0, 0, 0, 0, 0, 0x10, 0x84, 0x10, 0x84, 0, 0, 0, 0,
        ];
        let opacities = [200, 100, 0x88, 0xc6, 0xfa, 0x88, 0xc6, 0xfa];
        let both: [(Kind, &[u8]); 2] = [
            (Kind::Differences, &differences),
            (Kind::Opacity, &opacities),
        ];
        let texels = texels(&both, [4, 4]);
        let opacity = |k: usize| texels[k][3];
        // The numbers 0 to 7 in the order of a block, twice.
        assert_eq!([0, 1, 2, 7, 8].map(opacity), [200, 100, 186, 114, 200]);
        let is_white = |texel: &[u8; 4]| texel[..3].iter().all(|&x| x + 10 > texel[3]);
        assert!(texels.iter().all(is_white), "{texels:?}");
    }

    /// The fractions of the format, computed as they are written: what lies between two numbers goes to the nearer one.
    #[test]
    fn differences_make_the_nearest_colour() {
        for orange in (0..=255).step_by(5) {
            for green in (0..=255).step_by(3) {
                for fine in [0, 8, 16, 66, 132, 255] {
                    for brightness in [0, 1, 77, 128, 254, 255] {
                        let [o, g, scale, y] = [orange, green, fine, brightness].map(f64::from);
                        let scale = scale / 8.0 + 1.0;
                        let [o, g] = [o, g].map(|x| (x - 128.0) / scale);
                        let due = [y + o - g, y + g, y - o - g];
                        let due = due.map(|x| (x + 1e-9).round().clamp(0.0, 255.0) as u8);
                        let colour = of_differences([orange, green, fine, brightness]);
                        assert_eq!(colour[..3], due);
                    }
                }
            }
        }
    }
}
