//! The pictures of a film in HAP, which a graphics card could take as they are: blocks of four by four texels (S3TC and
//! RGTC), packed once more with Snappy. Each stands for itself, so a program goes through such a film as it likes. The blocks
//! stay as they are here, and are unpacked where someone needs the texels.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

use fugator::blocks::{InBlocks, Kind, Texture};

use crate::colours::{EIGHT, srgb};
use crate::container::{Sample, Track};
use crate::film::{Shot, Unpack, Unpacked};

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
        Ok(Some(Shot::InBlocks(in_blocks(
            &packed,
            size,
            self.threads,
        )?)))
    }
}

/// The blocks of a packed picture.
fn in_blocks(packed: &[u8], size: [u32; 2], threads: usize) -> Result<InBlocks, String> {
    let (kind, content, _) = section(packed).ok_or(BROKEN)?;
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
    let texture = |(packed, content): (u8, &[u8])| {
        let kind = match packed & 0x0f {
            0x0b => Kind::Colours,
            0x0e => Kind::WithOpacity,
            0x0f => Kind::Differences,
            0x01 => Kind::Opacity,
            _ => return Err("its blocks are of a kind that is not read".to_string()),
        };
        Ok(Texture::of(kind, &unpacked(packed >> 4, content, threads)?))
    };
    let textures = parts.into_iter().map(texture).collect::<Result<_, _>>()?;
    Ok(InBlocks::new(size, textures, srgb(EIGHT)).ok_or(BROKEN)?)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A part of a picture of this kind.
    fn section_of(kind: u8, content: &[u8]) -> Vec<u8> {
        let length = (content.len() as u32).to_le_bytes();
        [&[length[0], length[1], length[2], kind], content].concat()
    }

    const COLOURS: [u8; 8] = [0x00, 0xf8, 0x00, 0x00, 0xe4, 0xe4, 0xe4, 0xe4];

    #[test]
    fn a_picture_ends_in_the_middle_of_a_block_and_lacks_none() {
        let packed = section_of(0xab, &COLOURS);
        for size in [[4, 4], [3, 2]] {
            let blocks = in_blocks(&packed, size, 1).unwrap();
            let [texture] = blocks.textures() else {
                panic!("{blocks:?}");
            };
            assert_eq!(texture, &Texture::of(Kind::Colours, &COLOURS));
        }
        assert!(in_blocks(&packed, [5, 4], 1).is_err());
        assert!(in_blocks(&section_of(0xaf, &COLOURS), [4, 4], 1).is_err());
        assert!(in_blocks(&section_of(0xac, &COLOURS), [4, 4], 1).is_err());
    }

    #[test]
    fn colours_and_opacities_stand_in_two_textures() {
        let both = [
            section_of(0xaf, &[COLOURS, COLOURS].concat()),
            section_of(0xa1, &COLOURS),
        ];
        let packed = section_of(0x0d, &both.concat());
        let blocks = in_blocks(&packed, [4, 4], 1).unwrap();
        let kinds = blocks.textures().iter().map(|of| of.kind);
        let kinds: Vec<Kind> = kinds.collect();
        assert_eq!(kinds, [Kind::Differences, Kind::Opacity]);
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
