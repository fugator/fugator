//! A value as a picture, and a picture as a PNG.
//!
//! A picture is a raster of `Float` with two axes, each texel a grey: the value is linear light, as a
//! `Color` holds it (RASTER-53), 0.0 black and 1.0 white, and what lies outside is cut off. The file
//! says that it holds sRGB (its chunk `sRGB`), so the curve of sRGB makes one of 256 greys of it, and
//! whoever reads the file gets the light back. The README names the sentences this follows.

use std::sync::LazyLock;

use crate::{Texels, Value};

/// A picture in greys, the first row on top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    height: u32,
    /// Row by row, as sRGB.
    greys: Vec<u8>,
}

/// Why a value is no picture that is no raster, which the value shows by itself.
pub(crate) const NO_RASTER: &str = "the value is no raster";

impl Picture {
    /// The picture that a value is: a raster of `Float` with two axes and a texel. The error says what
    /// another value lacks.
    pub fn of(value: &Value) -> Result<Picture, String> {
        let (size, texels) = match value {
            Value::Raster { size, texels } if !size.is_empty() => (size.as_slice(), texels),
            _ => return Err(NO_RASTER.to_string()),
        };
        let &[width, height] = size else {
            let axes = size.len();
            return Err(format!("the raster has {axes} axes, and a picture has two"));
        };
        let of = match texels {
            _ if width == 0 || height == 0 => return Err("the raster has no texel".to_string()),
            Texels::Float(texels) => {
                return Ok(Picture {
                    width,
                    height,
                    greys: texels.iter().map(|&light| grey(light)).collect(),
                });
            }
            Texels::Int(_) => "Int",
            Texels::Bool(_) => "Bool",
            Texels::Others(_) => "of another type",
        };
        Err(format!(
            "the texels are {of}, and those of a picture are Float"
        ))
    }

    /// How wide and how high it is.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// The file: a PNG with one channel of 8 bits.
    pub fn png(&self) -> Vec<u8> {
        let mut rows = Vec::with_capacity(self.greys.len() + self.height as usize);
        for row in self.greys.chunks(self.width as usize) {
            // Each row begins with its filter; 0 is none.
            rows.push(0);
            rows.extend_from_slice(row);
        }
        let [width, height] = [self.width, self.height].map(u32::to_be_bytes);
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        // 8 bits for each texel, colour type 0 (grey), and no other way than the only ones there are.
        chunk(
            b"IHDR",
            &[&width[..], &height, &[8, 0, 0, 0, 0]].concat(),
            &mut out,
        );
        chunk(b"sRGB", &[0], &mut out);
        chunk(b"IDAT", &stored(&rows), &mut out);
        chunk(b"IEND", &[], &mut out);
        out
    }
}

/// From how much light on each grey is the nearest, but for the first (IEC 61966-2-1).
static BEGINS: LazyLock<[f64; 255]> = LazyLock::new(|| {
    std::array::from_fn(|grey| {
        let curved = (grey as f64 + 0.5) / 255.0;
        if curved <= 0.04045 {
            curved / 12.92
        } else {
            ((curved + 0.055) / 1.055).powf(2.4)
        }
    })
});

/// The grey of sRGB for this much light; what is no number is black.
fn grey(light: f32) -> u8 {
    BEGINS.partition_point(|&begin| begin <= f64::from(light)) as u8
}

/// A part of the file: its length, its name, its data and the check sum of the last two.
fn chunk(name: &[u8; 4], data: &[u8], out: &mut Vec<u8>) {
    let length = u32::try_from(data.len()).expect("a picture is smaller than 4 GB");
    out.extend_from_slice(&length.to_be_bytes());
    let from = out.len();
    out.extend_from_slice(name);
    out.extend_from_slice(data);
    let sum = crc(&out[from..]);
    out.extend_from_slice(&sum.to_be_bytes());
}

/// The data as a stream of zlib that does not make it smaller (RFC 1950, RFC 1951 3.2.4).
fn stored(data: &[u8]) -> Vec<u8> {
    const LONGEST: usize = 65535;
    let mut out = vec![0x78, 0x01];
    let blocks = data.len().div_ceil(LONGEST);
    for (k, block) in data.chunks(LONGEST).enumerate() {
        out.push(u8::from(k + 1 == blocks));
        let length = block.len() as u16;
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler(data).to_be_bytes());
    out
}

/// The check sum of a part of a PNG (its specification, annex D).
fn crc(data: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut n = 0;
        while n < 256 {
            let mut c = n as u32;
            let mut bit = 0;
            while bit < 8 {
                c = if c & 1 == 1 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
                bit += 1;
            }
            table[n] = c;
            n += 1;
        }
        table
    };
    let sum = data.iter().fold(u32::MAX, |sum, &byte| {
        TABLE[((sum ^ u32::from(byte)) & 0xFF) as usize] ^ (sum >> 8)
    });
    !sum
}

/// The check sum of a stream of zlib (RFC 1950).
fn adler(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1, 0);
    // Within so many bytes neither goes beyond 32 bits.
    for part in data.chunks(5552) {
        for &byte in part {
            a += u32::from(byte);
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    b << 16 | a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raster(size: &[u32], texels: Texels) -> Value {
        Value::Raster {
            size: size.to_vec(),
            texels,
        }
    }

    /// The check sums of "123456789" that RFC 1952's CRC-32 and RFC 1950's Adler-32 are known by, and
    /// one that would go beyond 32 bits without the parts.
    #[test]
    fn check_sums_are_those_of_the_formats() {
        assert_eq!(crc(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler(b"123456789"), 0x091E_01DE);
        let (mut a, mut b) = (1u64, 0u64);
        for _ in 0..1_000_000 {
            a = (a + 255) % 65521;
            b = (b + a) % 65521;
        }
        assert_eq!(u64::from(adler(&vec![255; 1_000_000])), b << 16 | a);
    }

    #[test]
    fn greys_grow_with_the_light_and_are_cut_off() {
        let greys: Vec<u8> = (-10..=1034).map(|n| grey(n as f32 / 1024.0)).collect();
        assert!(greys.is_sorted());
        assert_eq!((greys[0], greys[10], greys[1034]), (0, 0, 255));
        assert_eq!(greys.last(), Some(&255));
        // Half the light is lighter than the grey in the middle.
        assert_eq!(grey(0.5), 188);
        assert_eq!(grey(0.002), 7);
        assert_eq!(
            [f32::NAN, f32::INFINITY, f32::NEG_INFINITY].map(grey),
            [0, 255, 0]
        );
    }

    #[test]
    fn only_a_raster_of_floats_with_two_axes_is_a_picture() {
        let floats = |count| Texels::Float(vec![0.5; count]);
        assert!(Picture::of(&raster(&[3, 2], floats(6))).is_ok());
        for (value, why) in [
            (Value::Float(0.5), "no raster"),
            (raster(&[], floats(1)), "no raster"),
            (raster(&[3, 2, 1], floats(6)), "3 axes"),
            (raster(&[0, 2], floats(0)), "no texel"),
            (raster(&[2, 0], floats(0)), "no texel"),
            (raster(&[3, 2], Texels::Int(vec![1; 6])), "Int"),
            (raster(&[3, 2], Texels::Bool(vec![true; 6])), "Bool"),
        ] {
            let said = Picture::of(&value).unwrap_err();
            assert!(said.contains(why), "{value:?}: {said}");
        }
    }

    /// The parts of a file, read as the format says: their lengths and check sums agree, and the rows
    /// come back out of the stream, also where one block does not hold them.
    #[test]
    fn a_file_holds_the_rows_of_its_picture() {
        for (width, height) in [(1, 1), (3, 2), (300, 500)] {
            let count = (width * height) as usize;
            let lights = (0..count).map(|n| (n % 7) as f32 / 6.0).collect();
            let picture = Picture::of(&raster(&[width, height], Texels::Float(lights))).unwrap();
            let file = picture.png();
            let mut rest = file.strip_prefix(b"\x89PNG\r\n\x1a\n").unwrap();
            let mut parts = Vec::new();
            while !rest.is_empty() {
                let length = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
                let (named, after) = rest[4..].split_at(4 + length);
                assert_eq!(after[..4], crc(named).to_be_bytes());
                parts.push(named.split_at(4));
                rest = &after[4..];
            }
            let names: Vec<&[u8]> = parts.iter().map(|part| part.0).collect();
            assert_eq!(names, [b"IHDR", b"sRGB", b"IDAT", b"IEND"]);
            assert_eq!(parts[0].1[..4], width.to_be_bytes());
            assert_eq!(parts[0].1[4..8], height.to_be_bytes());
            let mut stream = &parts[2].1[2..];
            let mut rows = Vec::new();
            loop {
                let length = u16::from_le_bytes([stream[1], stream[2]]);
                assert_eq!(!length, u16::from_le_bytes([stream[3], stream[4]]));
                let (block, after) = stream[5..].split_at(length.into());
                rows.extend_from_slice(block);
                let last = stream[0] == 1;
                stream = after;
                if last {
                    break;
                }
            }
            assert_eq!(stream, adler(&rows).to_be_bytes());
            let greys = rows.chunks(width as usize + 1).flat_map(|row| {
                assert_eq!(row[0], 0);
                &row[1..]
            });
            assert!(greys.eq(&picture.greys));
        }
    }
}
