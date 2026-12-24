//! A value as a picture, and a picture as a PNG.
//!
//! A picture is a raster of `Float` or of `Color` with two axes. Of `Float` each texel is a grey: the value is
//! linear light, as a `Color` holds it (RASTER-53), 0.0 black and 1.0 white, and what lies outside is cut
//! off. The file says that it holds sRGB (its chunk `sRGB`), so the curve of sRGB makes one of 256 greys of
//! it, and whoever reads the file gets the light back. A `Color` holds its channels multiplied with its
//! opacity (LIB-42), and a PNG holds them beside it as they are without. The README names the sentences
//! this follows.

use std::sync::LazyLock;

use crate::{Texels, Value};

/// A picture in greys or in colours, the first row on top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    height: u32,
    /// How many numbers a texel has: one for a grey, or red, green, blue and the opacity.
    channels: usize,
    /// Row by row, light as sRGB.
    numbers: Vec<u8>,
}

/// Why a value is no picture that is no raster, which the value shows by itself.
pub(crate) const NO_RASTER: &str = "the value is no raster";

impl Picture {
    /// The picture that a value is: a raster of `Float` or `Color` with two axes and a texel. The error says
    /// what another value lacks.
    pub fn of(value: &Value) -> Result<Picture, String> {
        let (size, texels) = match value {
            Value::Raster { size, texels } if !size.is_empty() => (size.as_slice(), texels),
            _ => return Err(NO_RASTER.to_string()),
        };
        let &[width, height] = size else {
            let axes = size.len();
            return Err(format!("the raster has {axes} axes, and a picture has two"));
        };
        if width == 0 || height == 0 {
            return Err("the raster has no texel".to_string());
        }
        let numbers = match texels {
            Texels::Float(texels) => Ok((1, texels.iter().map(|&light| grey(light)).collect())),
            Texels::Int(_) => Err("Int"),
            Texels::Bool(_) => Err("Bool"),
            Texels::Vector(channels) => {
                colours(channels).map(|of| (4, of)).ok_or("of another type")
            }
            Texels::Others(_) => Err("of another type"),
        };
        let (channels, numbers) = numbers.map_err(|of| {
            format!("the texels are {of}, and those of a picture are Float or Color")
        })?;
        Ok(Picture {
            width,
            height,
            channels,
            numbers,
        })
    }

    /// How wide and how high it is.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// The file: a PNG with 8 bits for each channel.
    pub fn png(&self) -> Vec<u8> {
        let mut rows = Vec::with_capacity(self.numbers.len() + self.height as usize);
        for row in self.numbers.chunks(self.channels * self.width as usize) {
            // Each row begins with its filter; 0 is none.
            rows.push(0);
            rows.extend_from_slice(row);
        }
        let [width, height] = [self.width, self.height].map(u32::to_be_bytes);
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        // 8 bits for each channel, colour type 0 (grey) or 6 (colours with their opacity), and no other way
        // than the only ones there are.
        let kind = if self.channels == 1 { 0 } else { 6 };
        chunk(
            b"IHDR",
            &[&width[..], &height, &[8, kind, 0, 0, 0]].concat(),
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

/// The grey of sRGB for this much light; what is no finite number is black.
fn grey(light: f32) -> u8 {
    curved(f64::from(light))
}

fn curved(light: f64) -> u8 {
    match light.is_finite() {
        true => BEGINS.partition_point(|&begin| begin <= light) as u8,
        false => 0,
    }
}

/// The four numbers of each colour, one colour after the other; none where these are no channels of
/// colours.
fn colours(channels: &[Texels]) -> Option<Vec<u8>> {
    let [
        Texels::Float(red),
        Texels::Float(green),
        Texels::Float(blue),
        Texels::Float(opacity),
    ] = channels
    else {
        return None;
    };
    let mut numbers = Vec::with_capacity(4 * red.len());
    for (((&red, &green), &blue), &opacity) in red.iter().zip(green).zip(blue).zip(opacity) {
        numbers.extend_from_slice(&colour([red, green, blue, opacity]));
    }
    Some(numbers)
}

/// The four numbers of a colour: its light as it is without its opacity, and that as a share of 255.
fn colour(channels: [f32; 4]) -> [u8; 4] {
    let [red, green, blue, opacity] = channels.map(f64::from);
    let opacity = opacity.clamp(0.0, 1.0);
    let light = |channel: f64| match opacity > 0.0 {
        true => curved(channel / opacity),
        false => 0,
    };
    let share = (255.0 * opacity).round() as u8;
    [light(red), light(green), light(blue), share]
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
            [0; 3]
        );
    }

    /// LIB-42: what is seen through is as bright in the file as the same colour that covers all.
    #[test]
    fn a_colour_lies_in_the_file_without_its_opacity() {
        for opacity in [1.0, 0.5, 0.25, 0.125] {
            let lights = [0.5, 0.0, 0.75].map(|light| light * opacity);
            let [red, green, blue, share] = colour([lights[0], lights[1], lights[2], opacity]);
            assert_eq!([red, green, blue], [0.5, 0.0, 0.75].map(grey));
            assert!((f32::from(share) - 255.0 * opacity).abs() <= 0.5);
        }
        assert_eq!(colour([0.0; 4]), [0; 4]);
        assert_eq!(colour([0.5, -1.0, 2.0, 3.0]), [188, 0, 255, 255]);
        assert_eq!(colour([0.5, 0.5, 0.5, -1.0]), [0; 4]);
        let places = Texels::Vector(vec![Texels::Float(vec![0.5]); 3]);
        assert!(Picture::of(&raster(&[1, 1], places)).is_err());
        let numbers = Texels::Vector(vec![Texels::Int(vec![1]); 4]);
        assert!(Picture::of(&raster(&[1, 1], numbers)).is_err());
        let channels = [0.0, 0.5, 1.0, 1.0].map(|light| Texels::Float(vec![light; 6]));
        let file = Picture::of(&raster(&[3, 2], Texels::Vector(channels.to_vec()))).unwrap();
        assert_eq!(file.size(), (3, 2));
        assert_eq!(file.numbers, [0, 188, 255, 255].repeat(6));
        assert_eq!(file.png()[24..26], [8, 6]);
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
            assert!(greys.eq(&picture.numbers));
        }
    }
}
