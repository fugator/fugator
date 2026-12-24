//! The pictures of a film in HAP, which a graphics card could take as they are: blocks of four by four texels (S3TC and
//! RGTC), packed once more with Snappy. Each stands for itself, so a program goes through such a film as it likes.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

use fugator::medium::Picture;

use crate::colours::{EIGHT, srgb};
use crate::container::{Sample, Track};
use crate::film::{Unpack, Unpacked};

/// The most texels a picture has.
const MOST: usize = 1 << 27;

/// What is broken in a picture.
const BROKEN: &str = "a picture is broken";

/// What a file says of its pictures.
pub(crate) struct Stream {
    samples: Vec<Sample>,
    order: Vec<u32>,
    size: [u32; 2],
}

impl Stream {
    pub(crate) fn of(track: Track, order: Vec<u32>) -> Result<Stream, String> {
        let [width, height] = track.size.map(|side| side as usize);
        if width == 0 || height == 0 || width * height > MOST {
            return Err(format!("no picture is {width} x {height}"));
        }
        Ok(Stream {
            samples: track.samples,
            order,
            size: track.size,
        })
    }
}

/// Unpacks the pictures of such a film.
pub(crate) struct Hap {
    stream: Arc<Stream>,
    file: File,
    threads: usize,
}

impl Hap {
    pub(crate) fn new(stream: Arc<Stream>, file: File, threads: usize) -> Hap {
        Hap {
            stream,
            file,
            threads,
        }
    }
}

impl Unpack for Hap {
    fn unpack(&mut self, place: usize, _is_wanted: &dyn Fn(usize) -> bool) -> Unpacked {
        // Each stands for itself, so there is no way to it.
        let sample = self.stream.samples[self.stream.order[place] as usize];
        let size = self.stream.size;
        // None is longer than its texels are.
        let most = 4 * (size[0] as u64 + 64) * (size[1] as u64 + 64) + 65536;
        if u64::from(sample.length) > most {
            return Err(BROKEN.to_string());
        }
        let mut packed = vec![0; sample.length as usize];
        let read = self.file.seek(SeekFrom::Start(sample.at));
        let read = read.and_then(|_| self.file.read_exact(&mut packed));
        read.map_err(|_| "the file breaks off".to_string())?;
        let texels = texels(&packed, size, self.threads)?;
        Ok(Some(Box::new(Texels { size, texels })))
    }
}

/// A picture as the numbers of sRGB, with an opacity.
struct Texels {
    size: [u32; 2],
    texels: Vec<[u8; 4]>,
}

impl Picture for Texels {
    fn size(&self) -> [u32; 2] {
        self.size
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let width = self.size[0] as usize;
        let row = &self.texels[y as usize * width..][..width];
        let curve = srgb(EIGHT);
        for (texel, &[red, green, blue, opacity]) in texels.iter_mut().zip(row) {
            let opacity = f32::from(opacity) / 255.0;
            let [red, green, blue] = [red, green, blue].map(|x| curve[usize::from(x)] * opacity);
            *texel = [red, green, blue, opacity];
        }
    }
}

/// What a block of texels says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Colours (DXT1).
    Colours,
    /// Colours and an opacity (DXT5).
    WithOpacity,
    /// A brightness and two differences, which are the finer the smaller they are (DXT5).
    Differences,
    /// An opacity alone (RGTC1).
    Opacity,
}

/// The texels of a packed picture.
fn texels(packed: &[u8], size: [u32; 2], threads: usize) -> Result<Vec<[u8; 4]>, String> {
    let (kind, content, _) = section(packed).ok_or(BROKEN)?;
    let mut texels = vec![[0, 0, 0, 255]; size[0] as usize * size[1] as usize];
    // Several textures make one picture, such as one of colours and one of opacities.
    let mut parts = vec![(kind, content)];
    if kind == 0x0d {
        parts.clear();
        let mut rest = content;
        while let Some((kind, content, behind)) = section(rest) {
            parts.push((kind, content));
            rest = behind;
        }
    }
    for (packed, content) in parts {
        let kind = match packed & 0x0f {
            0x0b => Kind::Colours,
            0x0e => Kind::WithOpacity,
            0x0f => Kind::Differences,
            0x01 => Kind::Opacity,
            _ => return Err("its blocks are of a kind that is not read".to_string()),
        };
        let blocks = unpacked(packed >> 4, content, threads)?;
        lays(&blocks, kind, size, &mut texels, threads)?;
    }
    Ok(texels)
}

/// A part of a picture: its kind, its content, and what stands behind it.
fn section(of: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let &[a, b, c, kind, ..] = of else {
        return None;
    };
    let (length, begins) = match u32::from_le_bytes([a, b, c, 0]) {
        0 => (little(of, 4)?, 8usize),
        length => (length, 4),
    };
    let end = begins.checked_add(length as usize)?;
    Some((kind, of.get(begins..end)?, &of[end..]))
}

/// The number of four bytes at this place, the least first.
fn little(of: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        of.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// The blocks of a texture, which are packed in this way.
fn unpacked(way: u8, content: &[u8], threads: usize) -> Result<Vec<u8>, String> {
    match way {
        0xa => Ok(content.to_vec()),
        0xb => Ok(snappy(content).ok_or(BROKEN)?),
        0xc => {
            let chunks = chunks(content).ok_or(BROKEN)?;
            let part = chunks.len().div_ceil(threads).max(1);
            let unpack = |of: &[(u8, &[u8])]| -> Option<Vec<Vec<u8>>> {
                let of = of.iter().map(|&(way, chunk)| match way {
                    0xa => Some(chunk.to_vec()),
                    0xb => snappy(chunk),
                    _ => None,
                });
                of.collect()
            };
            let parts: Vec<Option<Vec<Vec<u8>>>> = std::thread::scope(|scope| {
                let parts = chunks.chunks(part);
                let parts: Vec<_> = parts.map(|of| scope.spawn(move || unpack(of))).collect();
                parts
                    .into_iter()
                    .map(|part| part.join().ok().flatten())
                    .collect()
            });
            let parts: Option<Vec<Vec<Vec<u8>>>> = parts.into_iter().collect();
            Ok(parts.ok_or(BROKEN)?.concat().concat())
        }
        _ => Err(BROKEN.to_string()),
    }
}

/// The chunks of a texture, each with the way in which it is packed.
fn chunks(content: &[u8]) -> Option<Vec<(u8, &[u8])>> {
    let (1, instructions, behind) = section(content)? else {
        return None;
    };
    let [mut ways, mut lengths, mut places] = [&[][..]; 3];
    let mut rest = instructions;
    while let Some((kind, content, next)) = section(rest) {
        match kind {
            2 => ways = content,
            3 => lengths = content,
            4 => places = content,
            _ => {}
        }
        rest = next;
    }
    let mut at = 0;
    let chunk = |(k, &way): (usize, &u8)| {
        let begin = match places.is_empty() {
            true => at,
            false => little(places, 4 * k)? as usize,
        };
        let end = begin.checked_add(little(lengths, 4 * k)? as usize)?;
        at = end;
        Some((way & 0x0f, behind.get(begin..end)?))
    };
    ways.iter().enumerate().map(chunk).collect()
}

/// Unpacks what Snappy has packed: pieces that stand there, and pieces that stood there before.
fn snappy(packed: &[u8]) -> Option<Vec<u8>> {
    let mut at = 0usize;
    let mut next = |count: usize| {
        let of = packed.get(at..at.checked_add(count)?)?;
        at += count;
        Some(of)
    };
    let mut whole = 0;
    for shift in (0..35).step_by(7) {
        let byte = next(1)?[0];
        whole |= usize::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            break;
        }
    }
    // Nothing is packed as small as a hundredth.
    if whole > MOST || whole / 100 > packed.len() {
        return None;
    }
    let mut out: Vec<u8> = Vec::with_capacity(whole);
    while out.len() < whole {
        let tag = next(1)?[0];
        let long = usize::from(tag >> 2);
        let number = |of: &[u8]| {
            of.iter()
                .rev()
                .fold(0, |sum, &byte| sum << 8 | usize::from(byte))
        };
        let (length, back) = match tag & 3 {
            0 => {
                let length = match long {
                    0..60 => long,
                    long => number(next(long - 59)?),
                };
                out.extend_from_slice(next(length.checked_add(1)?)?);
                continue;
            }
            1 => ((long & 7) + 4, (long >> 3) << 8 | number(next(1)?)),
            2 => (long + 1, number(next(2)?)),
            _ => (long + 1, number(next(4)?)),
        };
        let from = out.len().checked_sub(back).filter(|_| back > 0)?;
        if back >= length {
            out.extend_from_within(from..from + length);
        } else {
            // It goes on into what it writes itself.
            for k in from..from + length {
                out.push(out[k]);
            }
        }
    }
    (out.len() == whole).then_some(out)
}

/// Lays the blocks of a texture on the texels of a picture.
fn lays(
    blocks: &[u8],
    kind: Kind,
    size: [u32; 2],
    texels: &mut [[u8; 4]],
    threads: usize,
) -> Result<(), String> {
    let [width, height] = size.map(|side| side as usize);
    let long = if matches!(kind, Kind::Colours | Kind::Opacity) {
        8
    } else {
        16
    };
    let row = width.div_ceil(4) * long;
    let rows = height.div_ceil(4);
    let blocks = blocks.get(..row * rows).ok_or(BROKEN)?;
    let part = rows.div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let parts = blocks
            .chunks(part * row)
            .zip(texels.chunks_mut(part * 4 * width));
        for (blocks, texels) in parts {
            scope.spawn(move || {
                let rows = blocks.chunks(row).zip(texels.chunks_mut(4 * width));
                for (blocks, texels) in rows {
                    for (k, block) in blocks.chunks(long).enumerate() {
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
            });
        }
    });
    Ok(())
}

/// The sixteen texels of a block, row by row.
fn of_block(block: &[u8], kind: Kind) -> [[u8; 4]; 16] {
    let mut texels = [[0, 0, 0, 255]; 16];
    if kind != Kind::Opacity {
        let is_alone = kind == Kind::Colours;
        colours(&block[block.len() - 8..], is_alone, &mut texels);
    }
    if kind != Kind::Colours {
        opacities(&block[..8], &mut texels);
    }
    if kind == Kind::Differences {
        for texel in &mut texels {
            let [first, second, scale, brightness] = texel.map(|x| f32::from(x) / 255.0);
            let scale = scale * (255.0 / 8.0) + 1.0;
            let [orange, green] = [first, second].map(|x| (x - 128.0 / 255.0) / scale);
            let colour = [
                brightness + orange - green,
                brightness + green,
                brightness - orange - green,
                1.0,
            ];
            // What lies outside becomes the nearest one.
            *texel = colour.map(|x| (x * 255.0).round() as u8);
        }
    }
    texels
}

/// The colours of a block (S3TC): two of them, and two between them. `is_alone`: no opacities stand beside them, and then
/// one of the four may be black.
fn colours(block: &[u8], is_alone: bool, texels: &mut [[u8; 4]; 16]) {
    let ends = [0, 2].map(|k| u16::from_le_bytes([block[k], block[k + 1]]));
    let [first, second] = ends.map(|of| {
        let [red, green, blue] = [of >> 11, of >> 5 & 0x3f, of & 0x1f];
        [
            red << 3 | red >> 2,
            green << 2 | green >> 4,
            blue << 3 | blue >> 2,
        ]
    });
    let mixed = |a: u16, b: u16, whole: u16| {
        let mix = |k: usize| (a * first[k] + b * second[k] + whole / 2) / whole;
        [mix(0), mix(1), mix(2)]
    };
    let four = match is_alone && ends[0] <= ends[1] {
        true => [first, second, mixed(1, 1, 2), [0; 3]],
        false => [first, second, mixed(2, 1, 3), mixed(1, 2, 3)],
    };
    for (k, texel) in texels.iter_mut().enumerate() {
        let which = block[4 + k / 4] >> (2 * (k % 4)) & 3;
        let [red, green, blue] = four[usize::from(which)].map(|x| x as u8);
        [texel[0], texel[1], texel[2]] = [red, green, blue];
    }
}

/// The opacities of a block (RGTC1, and the first half of DXT5): two of them, and those between them.
fn opacities(block: &[u8], texels: &mut [[u8; 4]; 16]) {
    let [first, second] = [block[0], block[1]].map(u32::from);
    let eight: [u32; 8] = std::array::from_fn(|k| match (k as u32, first > second) {
        (0, _) => first,
        (1, _) => second,
        (k, true) => ((8 - k) * first + (k - 1) * second + 3) / 7,
        (6, false) => 0,
        (7, false) => 255,
        (k, false) => ((6 - k) * first + (k - 1) * second + 2) / 5,
    });
    let which = block[2..8]
        .iter()
        .rev()
        .fold(0u64, |sum, &byte| sum << 8 | u64::from(byte));
    for (k, texel) in texels.iter_mut().enumerate() {
        texel[3] = eight[(which >> (3 * k) & 7) as usize] as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part of a picture of this kind.
    fn section_of(kind: u8, content: &[u8]) -> Vec<u8> {
        let length = (content.len() as u32).to_le_bytes();
        [&[length[0], length[1], length[2], kind], content].concat()
    }

    /// Four texels by four: the two ends of a block and those between them, in the columns.
    const COLOURS: [u8; 8] = [0x00, 0xf8, 0x00, 0x00, 0xe4, 0xe4, 0xe4, 0xe4];

    #[test]
    fn a_block_says_sixteen_colours() {
        // Red, black, and a third of the way between them on either side.
        let red = |texels: &[[u8; 4]]| texels[..4].iter().map(|of| of[0]).collect::<Vec<u8>>();
        let packed = section_of(0xab, &COLOURS);
        assert_eq!(red(&texels(&packed, [4, 4], 1).unwrap()), [255, 0, 170, 85]);
        // The other way round there is one between them, and black.
        let turned = [0x00, 0x00, 0x00, 0xf8, 0xe4, 0xe4, 0xe4, 0xe4];
        let packed = section_of(0xab, &turned);
        assert_eq!(red(&texels(&packed, [4, 4], 1).unwrap()), [0, 255, 128, 0]);
        // A picture ends in the middle of a block, and it is broken where a block is missing.
        assert_eq!(texels(&packed, [3, 2], 2).unwrap().len(), 6);
        assert!(texels(&packed, [5, 4], 1).is_err());
    }

    #[test]
    fn colours_and_opacities_stand_in_two_textures() {
        // Differences of nothing, and a brightness that is all there.
        let differences = [
            255, 255, 0, 0, 0, 0, 0, 0, 0x10, 0x84, 0x10, 0x84, 0, 0, 0, 0,
        ];
        let opacities = [200, 100, 0x88, 0xc6, 0xfa, 0x88, 0xc6, 0xfa];
        let both = [section_of(0xaf, &differences), section_of(0xa1, &opacities)];
        let packed = section_of(0x0d, &both.concat());
        let texels = texels(&packed, [4, 4], 1).unwrap();
        let opacity = |k: usize| texels[k][3];
        // The numbers 0 to 7 in the order of a block, twice.
        assert_eq!([0, 1, 2, 7, 8].map(opacity), [200, 100, 186, 114, 200]);
        let is_white = |texel: &[u8; 4]| texel[..3].iter().all(|&x| x > 245);
        assert!(texels.iter().all(is_white), "{texels:?}");
    }

    #[test]
    fn snappy_repeats_what_stood_there() {
        // "ab" as it stands, then ten bytes from two before, which reach into what they write.
        let packed = [12, 1 << 2, b'a', b'b', 9 << 2 | 2, 2, 0];
        assert_eq!(snappy(&packed).unwrap(), b"abababababab");
        // The same with the short way to say it, for four to eleven bytes.
        let packed = [12, 1 << 2, b'a', b'b', (10 - 4) << 2 | 1, 2];
        assert_eq!(snappy(&packed).unwrap(), b"abababababab");
        // From before the begin, too much, and too little.
        assert!(snappy(&[4, 0, b'a', 2 << 2 | 2, 9, 0]).is_none());
        assert!(snappy(&[1, 1 << 2, b'a', b'b']).is_none());
        assert!(snappy(&[9, 1 << 2, b'a', b'b']).is_none());
    }
}
