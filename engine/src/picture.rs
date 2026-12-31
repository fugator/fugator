//! A value as a picture, and a picture as a PNG.
//!
//! A picture is a raster of `Float` or of `Color` with two axes. Of `Float` each texel is a grey: the value is
//! linear light, as a `Color` holds it (RASTER-53), 0.0 black and 1.0 white, and what lies outside is cut
//! off. The file says that it holds sRGB (its chunk `sRGB`), so the curve of sRGB makes one of 256 greys of
//! it, and whoever reads the file gets the light back. A `Color` holds its channels multiplied with its
//! opacity (LIB-42), and a PNG holds them beside it as they are without. The README names the sentences
//! this follows.

use std::sync::{Arc, LazyLock};
use std::thread::available_parallelism;

use crate::medium::{self, Fit, Onto, Placed};
use crate::{Texels, Value};

/// A picture in greys or in colours, the first row on top.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    width: u32,
    height: u32,
    /// The light of each texel, row by row, as the raster holds it: the greys, or the reds, the greens, the
    /// blues and the opacities. Whoever keeps the same picture for longer shares it.
    channels: Arc<Vec<Vec<f32>>>,
    /// How it lies on an output of another size.
    fit: Fit,
}

/// How large a picture is, in texels, and how it lies on an output of another size (RASTER-27, DEVICE-71).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub size: [u32; 2],
    pub fit: Fit,
}

impl Format {
    /// Whether a picture lies at every place where one of this other format does.
    pub(crate) fn lies_as(self, other: Format) -> bool {
        let [[width, height], [other_width, other_height]] =
            [self.size, other.size].map(|of| of.map(u64::from));
        let is_as_wide = width * other_height == other_width * height;
        self.fit == other.fit && (is_as_wide || self.fit == Fit::Stretch)
    }
}

/// How many texels it can have at least, at a place that is larger, while a picture fades into one that lies otherwise.
const AT_LEAST: u64 = 1280 * 720;

/// A place with so many texels at most, whose sides are in the same proportion.
fn with_at_most(place: [u32; 2], most: u64) -> [u32; 2] {
    let [width, height] = place.map(f64::from);
    let share = (most as f64 / (width * height)).sqrt().min(1.0);
    place.map(|side| ((f64::from(side) * share) as u32).max(1))
}

/// Why a value is no picture that is no raster, which the value shows by itself.
pub(crate) const NO_RASTER: &str = "the value is no raster";
/// The same where there is no value, as the program has none or it is lacking in this tick.
pub(crate) const NO_VALUE: &str = "the program has no value";

impl Picture {
    /// The picture that a value is, which stays as it is. [`Picture::try_from`] copies nothing.
    pub fn of(value: &Value) -> Result<Picture, String> {
        Picture::try_from(value.clone())
    }

    /// How wide and how high it is.
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn format(&self) -> Format {
        Format {
            size: self.size().into(),
            fit: self.fit,
        }
    }

    /// The same picture, which lies so on an output of another size.
    pub fn lying(self, fit: Fit) -> Picture {
        Picture { fit, ..self }
    }

    /// Its light row by row, as the raster holds it: the greys, or the reds, the greens, the blues and the
    /// opacities.
    pub fn light(&self) -> &[Vec<f32>] {
        &self.channels
    }

    /// One without any light.
    pub(crate) fn black((width, height): (u32, u32)) -> Picture {
        let texels = width as usize * height as usize;
        Picture {
            width,
            height,
            channels: Arc::new(vec![vec![0.0; texels]]),
            fit: Fit::default(),
        }
    }

    /// What one sees while it goes over into another picture, of which there is so much already, from 0 to 1: the light
    /// that a screen gives of both (DEVICE-68, DEVICE-70). It is as large as the other one, on which it lies as a whole. But
    /// where both do not lie alike and one sees them at a place of so many pixels, each stands where it lies there by itself,
    /// and what comes out fills that place.
    pub(crate) fn faded(&self, to: &Picture, share: f32, place: Option<[u32; 2]>) -> Picture {
        let is_alike = self.format().lies_as(to.format());
        let place = place.filter(|_| !is_alike);
        let texels = |of: &Picture| u64::from(of.width) * u64::from(of.height);
        let most = texels(self).max(texels(to)).max(AT_LEAST);
        let size = place.map_or(to.size().into(), |place| with_at_most(place, most));
        let on_it = |of: &Picture| {
            let is_by_itself = is_alike || place.is_some();
            let fit = if is_by_itself { of.fit } else { Fit::Contain };
            // Not all that the computer has, for the program goes on meanwhile.
            let threads = available_parallelism().map_or(1, |of| of.get().div_ceil(2));
            let laid = || Picture::from(&Placed::of(of, Onto { size, fit }, threads));
            (size != <[u32; 2]>::from(of.size())).then(laid)
        };
        let (from_there, to_there) = (on_it(self), on_it(to));
        let from = from_there.as_ref().unwrap_or(self);
        let to = to_there.as_ref().unwrap_or(to);
        let fit = place.map_or(to.fit, |_| Fit::Stretch);
        let texels = to.width as usize * to.height as usize;
        let mut channels = [(); 4].map(|()| Vec::with_capacity(texels));
        for k in 0..texels {
            let [from, to] = [from.seen(k), to.seen(k)];
            for ((channel, from), to) in channels.iter_mut().zip(from).zip(to) {
                channel.push(from + (to - from) * share);
            }
        }
        channels[3].fill(1.0);
        Picture {
            channels: Arc::new(channels.into()),
            fit,
            ..*to
        }
    }

    /// The light of a texel on a screen, where it stands on black, with an opacity of 1.
    fn seen(&self, k: usize) -> [f32; 4] {
        let texel = match self.channels.as_slice() {
            [red, green, blue, opacity] => [red[k], green[k], blue[k], opacity[k]],
            channels => [channels[0][k]; 4],
        };
        if !texel.iter().all(|of| of.is_finite()) {
            return [0.0, 0.0, 0.0, 1.0];
        }
        let [red, green, blue, _] = texel.map(|light| light.clamp(0.0, 1.0));
        [red, green, blue, 1.0]
    }

    /// What an output shows of it, row by row: red, green and blue in sRGB and an opacity of 255, each of 8
    /// bits. A grey is as bright in all three (DEVICE-68), and what is transparent stands on black (DEVICE-70).
    pub fn rgba(&self) -> Vec<u8> {
        let greys = |light| {
            let grey = grey(light);
            [grey, grey, grey, 255]
        };
        self.numbers(greys, on_screen)
    }

    /// What goes to another program that lays it over something: row by row red, green and blue in sRGB as they are without
    /// their opacity, and that, each of 8 bits (NDI-13, NDI-14). On a raster of this size it lies as its output says
    /// (NDI-11), and what it leaves free is transparent (NDI-15). So many threads compute it.
    pub fn straight(&self, size: [u32; 2], threads: usize) -> Vec<u8> {
        if size != <[u32; 2]>::from(self.size()) {
            let onto = Onto {
                size,
                fit: self.fit,
            };
            let laid = Picture::from(&Placed::of(&Whole(self), onto, threads));
            return laid.straight(size, threads);
        }
        let width = self.width as usize;
        let mut numbers = vec![0; 4 * width * self.height as usize];
        let rows = (self.height as usize).div_ceil(threads.max(1));
        std::thread::scope(|scope| {
            for (k, part) in numbers.chunks_mut(4 * width * rows).enumerate() {
                let first = k * rows * width;
                scope.spawn(move || {
                    for (k, texel) in part.as_chunks_mut().0.iter_mut().enumerate() {
                        *texel = match self.channels.as_slice() {
                            [red, green, blue, opacity] => {
                                let k = first + k;
                                colour([red[k], green[k], blue[k], opacity[k]])
                            }
                            channels => {
                                let grey = grey(channels[0][first + k]);
                                [grey, grey, grey, 255]
                            }
                        };
                    }
                });
            }
        });
        numbers
    }

    /// The file: a PNG with 8 bits for each channel.
    pub fn png(&self) -> Vec<u8> {
        let numbers = in_file(self);
        let mut rows = Vec::with_capacity(numbers.len() + self.height as usize);
        for row in numbers.chunks(numbers.len() / self.height as usize) {
            // Each row begins with its filter; 0 is none.
            rows.push(0);
            rows.extend_from_slice(row);
        }
        let [width, height] = [self.width, self.height].map(u32::to_be_bytes);
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        // 8 bits for each channel, colour type 0 (grey) or 6 (colours with their opacity), and no other way
        // than the only ones there are.
        let kind = if self.channels.len() == 1 { 0 } else { 6 };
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

    /// Texel by texel the numbers that `greys` makes of a grey or `colours` of a colour.
    fn numbers<const N: usize>(
        &self,
        greys: impl Fn(f32) -> [u8; N],
        colours: impl Fn([f32; 4]) -> [u8; 4],
    ) -> Vec<u8> {
        let mut numbers = Vec::new();
        match self.channels.as_slice() {
            [red, green, blue, opacity] => {
                numbers.reserve_exact(4 * red.len());
                let texels = red.iter().zip(green).zip(blue).zip(opacity);
                for (((&red, &green), &blue), &opacity) in texels {
                    numbers.extend_from_slice(&colours([red, green, blue, opacity]));
                }
            }
            channels => {
                let texels = channels.iter().flatten();
                numbers.extend(texels.flat_map(|&light| greys(light)));
            }
        }
        numbers
    }
}

impl medium::Picture for Picture {
    fn size(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let from = y as usize * self.width as usize;
        for (k, texel) in texels.iter_mut().enumerate() {
            *texel = self.seen(from + k);
        }
    }
}

/// A picture with its opacity. Each of its texels is as bright as it can be shown at most, before it is mixed with others.
struct Whole<'p>(&'p Picture);

impl medium::Picture for Whole<'_> {
    fn size(&self) -> [u32; 2] {
        self.0.size().into()
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let from = y as usize * self.0.width as usize;
        for (k, texel) in texels.iter_mut().enumerate() {
            let [red, green, blue, opacity] = match self.0.channels.as_slice() {
                [red, green, blue, opacity] => [red, green, blue, opacity].map(|of| of[from + k]),
                _ => {
                    *texel = self.0.seen(from + k);
                    continue;
                }
            };
            *texel = match [red, green, blue, opacity].iter().all(|of| of.is_finite()) {
                true => {
                    let opacity = opacity.clamp(0.0, 1.0);
                    let [red, green, blue] = [red, green, blue].map(|of| of.clamp(0.0, opacity));
                    [red, green, blue, opacity]
                }
                false => [0.0, 0.0, 0.0, 1.0],
            };
        }
    }
}

impl From<&Placed> for Picture {
    fn from(placed: &Placed) -> Picture {
        let [width, height] = placed.size();
        let channels = placed.channels().map(Vec::from);
        Picture {
            width,
            height,
            channels: Arc::new(channels.into()),
            fit: Fit::default(),
        }
    }
}

impl TryFrom<Value> for Picture {
    type Error = String;

    /// The picture that a value is: a raster of `Float` or `Color` with two axes and a texel. The error says
    /// what another value lacks.
    fn try_from(value: Value) -> Result<Picture, String> {
        let (size, texels) = match value {
            Value::Raster { size, texels } if !size.is_empty() => (size, texels),
            _ => return Err(NO_RASTER.to_string()),
        };
        let &[width, height] = size.as_slice() else {
            let axes = size.len();
            return Err(format!("the raster has {axes} axes, and a picture has two"));
        };
        if width == 0 || height == 0 {
            return Err("the raster has no texel".to_string());
        }
        let channels = match texels {
            Texels::Float(greys) => Ok(vec![greys]),
            Texels::Int(_) => Err("Int"),
            Texels::Bool(_) => Err("Bool"),
            Texels::Vector(channels) => colours(channels).ok_or("of another type"),
            Texels::Others(_) => Err("of another type"),
        };
        let channels = channels.map_err(|of| {
            format!("the texels are {of}, and those of a picture are Float or Color")
        })?;
        Ok(Picture {
            width,
            height,
            channels: Arc::new(channels),
            fit: Fit::default(),
        })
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

/// The least light of each grey, but for the first: what makes [`Picture::rgba`] somewhere else finds the same
/// greys with it.
pub fn begins() -> [f32; 255] {
    BEGINS.map(|begin| {
        let near = begin as f32;
        match f64::from(near) < begin {
            true => near.next_up(),
            false => near,
        }
    })
}

/// What stands for a colour that is not finite.
const BLACK: [u8; 4] = [0, 0, 0, 255];

/// The grey of sRGB for this much light; what is no finite number is black.
fn grey(light: f32) -> u8 {
    curved(f64::from(light))
}

/// The first grey of each part into which the light from [`DARK`] to 1 is cut, 256 of them each time that it doubles, and
/// where the next grey begins. That is never twice in a part.
static NEAR: LazyLock<Vec<(u8, f64)>> = LazyLock::new(|| {
    let near = |part: u64| {
        let begin = f64::from_bits(part << PART);
        let grey = BEGINS.partition_point(|&of| of <= begin);
        let next = BEGINS.get(grey).copied();
        (grey as u8, next.unwrap_or(f64::INFINITY))
    };
    let parts = (DARK.to_bits() >> PART)..(1f64.to_bits() >> PART);
    parts.map(near).collect()
});
/// All light below this is black.
const DARK: f64 = 1.0 / 8192.0;
/// How many bits of a number do not say in which part it lies.
const PART: u32 = 44;

/// How many greys begin with at most this much light. That is asked for each texel of a picture, so nothing is
/// searched.
fn curved(light: f64) -> u8 {
    if !light.is_finite() || light < DARK {
        return 0;
    }
    if light >= 1.0 {
        return u8::MAX;
    }
    let part = (light.to_bits() - DARK.to_bits()) >> PART;
    let (grey, next) = NEAR[part as usize];
    // Without a branch, as nobody can foresee which way it takes.
    grey + u8::from(next <= light)
}

/// The numbers of the texels of a picture in its file, one for a grey and four for a colour.
fn in_file(picture: &Picture) -> Vec<u8> {
    picture.numbers(|light| [grey(light)], colour)
}

/// The channels of colours; none where these are no such channels.
fn colours(channels: Vec<Texels>) -> Option<Vec<Vec<f32>>> {
    let float = |channel| match channel {
        Texels::Float(of) => Some(of),
        _ => None,
    };
    match channels.len() {
        4 => channels.into_iter().map(float).collect(),
        _ => None,
    }
}

/// The four numbers of a colour: its light as it is without its opacity, and that as a share of 255. One that is not finite
/// is black, as on a screen (FILE-92).
fn colour(channels: [f32; 4]) -> [u8; 4] {
    if !channels.iter().all(|of| of.is_finite()) {
        return BLACK;
    }
    let [red, green, blue, opacity] = channels.map(f64::from);
    let opacity = opacity.clamp(0.0, 1.0);
    let light = |channel: f64| match opacity > 0.0 {
        true => curved(channel / opacity),
        false => 0,
    };
    let share = (255.0 * opacity).round() as u8;
    [light(red), light(green), light(blue), share]
}

/// The four numbers of a colour on a screen: a raster holds its light multiplied with the opacity already
/// (RASTER-53), so it stands on black as it is. One that is not finite is black.
fn on_screen(channels: [f32; 4]) -> [u8; 4] {
    match channels.iter().all(|of| of.is_finite()) {
        true => {
            let [red, green, blue, _] = channels.map(grey);
            [red, green, blue, 255]
        }
        false => BLACK,
    }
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

/// The width and the height of a picture in a file that [`Picture::png`] has written, and row by row red, green, blue and the
/// opacity of each texel, as they stand there. None where another program has written it, or it is not whole.
pub(crate) fn read(file: &[u8]) -> Option<([u32; 2], Vec<u8>)> {
    let mut rest = file.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let (mut head, mut data, mut has_ended) = (None, None, false);
    while let Some((length, behind)) = rest.split_first_chunk() {
        let length = usize::try_from(u32::from_be_bytes(*length)).ok()?;
        let (named, behind) = behind.split_at_checked(length.checked_add(4)?)?;
        let (its_sum, behind) = behind.split_first_chunk()?;
        if crc(named) != u32::from_be_bytes(*its_sum) {
            return None;
        }
        match named.split_first_chunk()? {
            (b"IHDR", of) => head = Some(of),
            // Whoever writes more than one of them has not been this engine.
            (b"IDAT", of) if data.is_none() => data = Some(of),
            (b"IDAT", _) => return None,
            (b"IEND", _) => has_ended = true,
            _ => {}
        }
        rest = behind;
    }
    if !has_ended || !rest.is_empty() {
        return None;
    }
    let (width, head) = head?.split_first_chunk()?;
    let (height, kind) = head.split_first_chunk()?;
    let texel = match kind {
        [8, 0, 0, 0, 0] => 1,
        [8, 6, 0, 0, 0] => 4,
        _ => return None,
    };
    let size = [*width, *height].map(u32::from_be_bytes);
    let [width, height] = size.map(|of| usize::try_from(of).ok());
    let row = width?.checked_mul(texel)?.checked_add(1)?;
    let mut rows = data?.strip_prefix(&[0x78, 0x01])?;
    let mut numbers = Vec::new();
    loop {
        let (&is_last, block) = rows.split_first()?;
        let (length, block) = block.split_first_chunk()?;
        let (_, block) = block.split_first_chunk::<2>()?;
        let length = usize::from(u16::from_le_bytes(*length));
        let (block, behind) = block.split_at_checked(length)?;
        numbers.extend_from_slice(block);
        rows = behind;
        match is_last {
            0 => {}
            1 => break,
            _ => return None,
        }
    }
    if numbers.is_empty() || numbers.len() != row.checked_mul(height?)? {
        return None;
    }
    let mut rgba = Vec::with_capacity(numbers.len() / texel * 4);
    for row in numbers.chunks_exact(row) {
        // The first number of a row says how it is filtered, and here none is.
        let (0, texels) = row.split_first()? else {
            return None;
        };
        match texel {
            1 => rgba.extend(texels.iter().flat_map(|&grey| [grey, grey, grey, 255])),
            _ => rgba.extend_from_slice(texels),
        }
    }
    Some((size, rgba))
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

    /// The table of [`curved`] changes nothing: at each border of a grey and beside it, and in between.
    #[test]
    fn a_grey_is_the_nearest_one() {
        let searched = |light: f64| BEGINS.partition_point(|&begin| begin <= light) as u8;
        let borders = BEGINS
            .iter()
            .flat_map(|&at| [at.next_down(), at, at.next_up()]);
        let between = (0..200_000).map(|k| f64::from(k) / 190_000.0);
        let dark = [-1.0, -0.0, DARK.next_down(), DARK, 1f64.next_down(), 1e300];
        for light in borders.chain(between).chain(dark) {
            assert_eq!(curved(light), searched(light), "{light}");
        }
    }

    /// NDI-13 to NDI-15: what goes out is what stands in a file, however many threads compute it, and on a raster of another
    /// size it is transparent beside the picture.
    #[test]
    fn what_goes_to_another_program_keeps_its_opacity() {
        let light = [0.0, 0.25, 0.1, f32::NAN, 0.5, 0.2];
        let channels = [light, [0.1; 6], [0.0; 6], [0.5, 0.25, 0.0, 1.0, 0.5, 1.0]];
        let channels = channels.map(|of| Texels::Float(of.to_vec()));
        let picture = Picture::of(&raster(&[2, 3], Texels::Vector(channels.to_vec()))).unwrap();
        let grey = Picture::of(&raster(&[2, 3], Texels::Float(light.to_vec()))).unwrap();
        for threads in [0, 1, 2, 3, 8] {
            assert_eq!(picture.straight([2, 3], threads), in_file(&picture));
            assert_eq!(grey.straight([2, 3], threads), grey.rgba());
            let wide = picture.straight([4, 3], threads);
            for (wide, narrow) in wide.chunks(16).zip(in_file(&picture).chunks(8)) {
                assert_eq!([&wide[..4], &wide[12..]], [[0; 4]; 2]);
                assert_eq!(&wide[4..12], narrow);
            }
        }
        // As large as can be, a grey covers what lies below it, and the rest of the raster stays free.
        let high = grey.straight([2, 5], 2);
        assert_eq!([&high[..8], &high[32..]], [[0; 8]; 2]);
        assert_eq!(high[8..32], grey.rgba());
        // NDI-11: where the output says that it covers the raster or fills it, nothing stays free.
        for fit in [Fit::Cover, Fit::Stretch] {
            let full = grey.clone().lying(fit).straight([2, 5], 2);
            assert!(full.chunks(4).all(|texel| texel[3] == 255));
        }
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
        // FILE-92, DEVICE-97: it is what a screen shows.
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for channel in 0..4 {
                let mut channels = [0.5; 4];
                channels[channel] = bad;
                assert_eq!(colour(channels), on_screen(channels));
            }
        }
        let places = Texels::Vector(vec![Texels::Float(vec![0.5]); 3]);
        assert!(Picture::of(&raster(&[1, 1], places)).is_err());
        let numbers = Texels::Vector(vec![Texels::Int(vec![1]); 4]);
        assert!(Picture::of(&raster(&[1, 1], numbers)).is_err());
        let channels = [0.0, 0.5, 1.0, 1.0].map(|light| Texels::Float(vec![light; 6]));
        let file = Picture::of(&raster(&[3, 2], Texels::Vector(channels.to_vec()))).unwrap();
        assert_eq!(file.size(), (3, 2));
        assert_eq!(in_file(&file), [0, 188, 255, 255].repeat(6));
        assert_eq!(file.png()[24..26], [8, 6]);
    }

    /// What a screen shows of two pictures is what goes over from one into the other, texel by texel, and so is a smaller
    /// one with its black edge.
    #[test]
    fn a_picture_goes_over_into_another() {
        let light = [0.0, 0.25, 2.0, f32::NAN, 0.5, -1.0];
        let grey = Picture::of(&raster(&[3, 2], Texels::Float(light.to_vec()))).unwrap();
        let channels = [0.5, 0.0, 1.0, 0.25].map(|light| Texels::Float(vec![light; 6]));
        let colour = Picture::of(&raster(&[3, 2], Texels::Vector(channels.to_vec()))).unwrap();
        for (from, to) in [(&grey, &colour), (&colour, &grey), (&grey, &grey)] {
            assert_eq!(from.faded(to, 0.0, None).rgba(), from.rgba());
            assert_eq!(from.faded(to, 1.0, None).rgba(), to.rgba());
            let half = from.faded(to, 0.5, None);
            assert_eq!(half.rgba(), to.faded(from, 0.5, None).rgba());
        }
        let wide = Picture::black((6, 2));
        let laid = colour.faded(&wide, 0.0, None).rgba();
        assert_eq!((wide.size(), laid.len()), ((6, 2), 48));
        assert_eq!(
            (&laid[..4], &laid[8..12]),
            (&[0, 0, 0, 255][..], &colour.rgba()[..4])
        );
    }

    /// Where two pictures do not lie alike, each stands during the whole fade where it lies by itself (RASTER-27), so that
    /// neither jumps when the fade begins or ends. On a place that is larger than a screen the texels are fewer.
    #[test]
    fn a_picture_stays_where_it_lies_while_it_fades() {
        let of = |size: [u32; 2], fit| {
            let light = (0..size[0] * size[1]).map(|k| k as f32 / 16.0).collect();
            let picture = Picture::of(&raster(&size, Texels::Float(light))).unwrap();
            picture.lying(fit)
        };
        let fits = [Fit::Contain, Fit::Cover, Fit::Stretch];
        let all = fits.map(|fit| [of([3, 2], fit), of([2, 4], fit)]).concat();
        for place in [[7, 5], [4, 9], [2, 4]] {
            let there = |of: &Picture| {
                let onto = Onto {
                    size: place,
                    fit: of.fit,
                };
                Picture::from(&Placed::of(of, onto, 1)).rgba()
            };
            for (from, to) in all
                .iter()
                .flat_map(|from| all.iter().map(move |to| (from, to)))
            {
                let [begin, end] = [0.0, 1.0].map(|share| from.faded(to, share, Some(place)));
                if from.format().lies_as(to.format()) {
                    assert_eq!((begin.format(), end.format()), (to.format(), to.format()));
                    continue;
                }
                let fills = Format {
                    size: place,
                    fit: Fit::Stretch,
                };
                assert_eq!((begin.format(), end.format()), (fills, fills));
                assert_eq!((begin.rgba(), end.rgba()), (there(from), there(to)));
            }
        }
        assert_eq!(with_at_most([1280, 720], AT_LEAST), [1280, 720]);
        assert_eq!(with_at_most([3840, 2160], AT_LEAST), [1280, 720]);
    }

    /// What stands in the file is read back, also over several blocks, and a file that is not whole or not from here is none.
    #[test]
    fn a_file_is_read_back() {
        for size in [[1, 1], [3, 2], [190, 100]] {
            let count = size.iter().product::<u32>() as usize;
            let light = |of: usize| (0..count).map(|k| ((k * of) % 97) as f32 / 96.0).collect();
            let grey = Texels::Float(light(1));
            let colour = [light(1), light(2), light(3), vec![1.0; count]].map(Texels::Float);
            for texels in [grey, Texels::Vector(colour.to_vec())] {
                let picture = Picture::of(&raster(&size, texels)).unwrap();
                let file = picture.png();
                let read_back = (size, picture.rgba());
                assert_eq!(read(&file), Some(read_back));
                for at in 0..file.len().min(300) {
                    assert_eq!(read(&file[..at]), None, "{at}");
                    let mut other = file.clone();
                    other[at] ^= 1;
                    assert_eq!(read(&other), None, "{at}");
                }
            }
        }
    }

    /// DEVICE-68, DEVICE-70: a grey is like a colour with that light in all channels, and a colour that is
    /// transparent stands on black, so its opacity changes nothing any more.
    #[test]
    fn a_screen_shows_light_on_black() {
        let light = [0.0, 0.2, 0.5, 1.0, 2.0, -1.0, f32::NAN, f32::INFINITY];
        let of = |texels| Picture::of(&raster(&[4, 2], texels)).unwrap().rgba();
        let colour = |[red, green, blue, opacity]: [[f32; 8]; 4]| {
            let channels = [red, green, blue, opacity].map(|of| Texels::Float(of.to_vec()));
            of(Texels::Vector(channels.to_vec()))
        };
        let greys = of(Texels::Float(light.to_vec()));
        for opacity in [0.0, 0.5, 1.0] {
            assert_eq!(colour([light, light, light, [opacity; 8]]), greys);
        }
        assert_eq!(greys[8..12], [188, 188, 188, 255]);
        let dark = [[0.0; 8], light, [0.2; 8], [0.5; 8]];
        assert_eq!(colour(dark)[8..12], [0, 188, 124, 255]);
        // Where one number is not finite, nothing of the texel is seen.
        assert_eq!(colour(dark)[24..], [0, 0, 0, 255].repeat(2));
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
            assert!(greys.eq(&in_file(&picture)));
        }
    }
}
