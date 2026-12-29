//! A value as a picture, and a picture as a PNG.
//!
//! A picture is a raster of `Float` or of `Color` with two axes. Of `Float` each texel is a grey: the value is
//! linear light, as a `Color` holds it (RASTER-53), 0.0 black and 1.0 white, and what lies outside is cut
//! off. The file says that it holds sRGB (its chunk `sRGB`), so the curve of sRGB makes one of 256 greys of
//! it, and whoever reads the file gets the light back. A `Color` holds its channels multiplied with its
//! opacity (LIB-42), and a PNG holds them beside it as they are without. The README names the sentences
//! this follows.

use std::any::Any;
use std::fmt;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};

use crate::medium::{self, Fit, Onto, Placed};
use crate::{Texels, Value};

/// A picture in greys or in colours, the first row on top.
#[derive(Clone, Debug)]
pub struct Picture {
    width: u32,
    height: u32,
    /// Whoever keeps the same picture for longer shares it.
    light: Arc<dyn Light>,
    /// What stands in its place where the device is gone on which it lies.
    before: Option<Arc<Picture>>,
}

/// The light of each texel, row by row, as the raster holds it: the greys, or the reds, the greens, the blues and the
/// opacities.
trait Light: fmt::Debug + Send + Sync {
    /// It, on the CPU. Where it cannot come there it is that of the other picture, or black.
    fn comes<'a>(&'a self, or: Option<&'a Picture>) -> &'a [Vec<f32>];

    /// The same where a device has computed it.
    fn there(&self) -> Option<&There> {
        None
    }
}

/// The CPU has it.
impl Light for Vec<Vec<f32>> {
    fn comes<'a>(&'a self, _: Option<&'a Picture>) -> &'a [Vec<f32>] {
        self
    }
}

/// Light that a device has computed.
#[derive(Debug)]
struct There {
    /// Until nobody needs it there any more.
    lies: Mutex<Option<Arc<dyn Lies>>>,
    texels: usize,
    /// The CPU has it too once it needs it.
    here: OnceLock<Vec<Vec<f32>>>,
    /// Whoever brings it has this.
    brings: Mutex<()>,
    black: OnceLock<Vec<Vec<f32>>>,
}

impl There {
    fn lies(&self) -> Option<Arc<dyn Lies>> {
        let lies = self.lies.lock();
        lies.unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn is_here(&self) -> bool {
        self.here.get().is_some()
    }
}

impl Light for There {
    fn comes<'a>(&'a self, or: Option<&'a Picture>) -> &'a [Vec<f32>] {
        if !self.is_here() {
            // Others wait for it, and do not bring it once more.
            let _brings = self.brings.lock().unwrap_or_else(PoisonError::into_inner);
            if !self.is_here()
                && let Some(light) = self.lies().and_then(|lies| lies.read())
            {
                let _ = self.here.set(light);
            }
        }
        let black = || self.black.get_or_init(|| vec![vec![0.0; self.texels]]);
        match (self.here.get(), or) {
            (Some(here), _) => here,
            (None, Some(or)) => or.light(),
            (None, None) => black(),
        }
    }

    fn there(&self) -> Option<&There> {
        Some(self)
    }
}

/// Where the light of a picture lies on a device that computed it, for whoever shows it there.
pub trait Lies: fmt::Debug + Send + Sync {
    /// Brings it to the CPU, on any thread, as [`Picture::light`] has it; none where the device is gone or has no memory for
    /// that.
    fn read(&self) -> Option<Vec<Vec<f32>>>;

    /// By what someone with the same device knows it.
    fn as_any(&self) -> &dyn Any;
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

    /// Its light row by row, as the raster holds it: the greys, or the reds, the greens, the blues and the
    /// opacities. Where it lies on a device it comes from there, for which this waits, and where that is gone it is that of
    /// [`Picture::behind`], or black.
    pub fn light(&self) -> &[Vec<f32>] {
        self.light.comes(self.before.as_deref())
    }

    /// Where it lies on a device; none for one that only the CPU has.
    pub fn there(&self) -> Option<Arc<dyn Lies>> {
        self.light.there()?.lies()
    }

    /// Whether the CPU has its light, so that nothing takes it away any more.
    pub(crate) fn is_here(&self) -> bool {
        self.light.there().is_none_or(There::is_here)
    }

    /// Whether it is this one, and not only one that looks the same.
    pub(crate) fn is(&self, other: &Picture) -> bool {
        Arc::ptr_eq(&self.light, &other.light)
    }

    /// Whoever shows it takes it from the CPU from now on, if that has it, so that its device has room for others.
    pub(crate) fn leaves_its_device(&self) {
        if let Some(there) = self.light.there().filter(|of| of.is_here()) {
            *there.lies.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
    }

    /// The same, but where the device is gone before the CPU has it, this one is to be seen, if it is as large.
    pub(crate) fn behind(self, before: Option<&Picture>) -> Picture {
        let before = before.filter(|of| of.size() == self.size());
        let alone = before.map(|of| Picture {
            before: None,
            ..of.clone()
        });
        Picture {
            before: alone.map(Arc::new),
            ..self
        }
    }

    /// One of this size whose light lies on a device.
    pub(crate) fn lying(lies: Arc<dyn Lies>, (width, height): (u32, u32)) -> Picture {
        Picture {
            width,
            height,
            light: Arc::new(There {
                lies: Mutex::new(Some(lies)),
                texels: width as usize * height as usize,
                here: OnceLock::new(),
                brings: Mutex::default(),
                black: OnceLock::new(),
            }),
            before: None,
        }
    }

    fn of_light(light: Vec<Vec<f32>>, (width, height): (u32, u32)) -> Picture {
        Picture {
            width,
            height,
            light: Arc::new(light),
            before: None,
        }
    }

    /// One without any light.
    pub(crate) fn black((width, height): (u32, u32)) -> Picture {
        let texels = width as usize * height as usize;
        Picture::of_light(vec![vec![0.0; texels]], (width, height))
    }

    fn texels(&self) -> usize {
        self.width as usize * self.height as usize
    }

    /// What one sees while it goes over into another picture, of which there is so much already, from 0 to 1: the light
    /// that a screen gives of both (DEVICE-68, DEVICE-70). It is as large as the other one, and lies there as a whole.
    pub(crate) fn faded(&self, to: &Picture, share: f32) -> Picture {
        let onto = Onto {
            size: to.size().into(),
            fit: Fit::Contain,
        };
        let laid = (self.size() != to.size()).then(|| Picture::from(&Placed::of(self, onto, 1)));
        let lights = [laid.as_ref().unwrap_or(self), to].map(Picture::light);
        let texels = to.texels();
        let mut channels = [(); 4].map(|()| Vec::with_capacity(texels));
        for k in 0..texels {
            let [from, to] = lights.map(|light| seen(light, k));
            for ((channel, from), to) in channels.iter_mut().zip(from).zip(to) {
                channel.push(from + (to - from) * share);
            }
        }
        channels[3].fill(1.0);
        Picture::of_light(channels.into(), to.size())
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
        let kind = if self.light().len() == 1 { 0 } else { 6 };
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
        match self.light() {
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

/// As long as its light is the same, or lies at the same place.
impl PartialEq for Picture {
    fn eq(&self, other: &Picture) -> bool {
        self.size() == other.size() && (self.is(other) || self.light() == other.light())
    }
}

/// The light on a screen of a texel of these channels, where it stands on black, with an opacity of 1.
fn seen(light: &[Vec<f32>], k: usize) -> [f32; 4] {
    let texel = match light {
        [red, green, blue, opacity] => [red[k], green[k], blue[k], opacity[k]],
        channels => [channels[0][k]; 4],
    };
    if !texel.iter().all(|of| of.is_finite()) {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let [red, green, blue, _] = texel.map(|light| light.clamp(0.0, 1.0));
    [red, green, blue, 1.0]
}

impl medium::Picture for Picture {
    fn size(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let from = y as usize * self.width as usize;
        let light = self.light();
        for (k, texel) in texels.iter_mut().enumerate() {
            *texel = seen(light, from + k);
        }
    }
}

impl From<&Placed> for Picture {
    fn from(placed: &Placed) -> Picture {
        let light = placed.channels().map(Vec::from);
        Picture::of_light(light.into(), placed.size().into())
    }
}

impl TryFrom<Value> for Picture {
    type Error = String;

    /// The picture that a value is: a raster of `Float` or `Color` with two axes and a texel. The error says
    /// what another value lacks.
    fn try_from(value: Value) -> Result<Picture, String> {
        let (size, texels) = match value {
            Value::Raster { size, texels } if !size.is_empty() => (size, texels),
            Value::Picture(picture) => return Ok(picture),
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
        Ok(Picture::of_light(channels, (width, height)))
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

fn curved(light: f64) -> u8 {
    match light.is_finite() {
        true => BEGINS.partition_point(|&begin| begin <= light) as u8,
        false => 0,
    }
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

    /// Where a device is gone, each picture that lay there shows the one behind it. It keeps no more than that one, as a wall
    /// puts one behind the other as long as the show goes on.
    #[test]
    fn a_picture_keeps_one_behind_it() {
        #[derive(Debug)]
        struct Gone;
        impl Lies for Gone {
            fn read(&self) -> Option<Vec<Vec<f32>>> {
                None
            }
            fn as_any(&self) -> &dyn Any {
                self
            }
        }
        let first = Picture::of_light(vec![vec![0.5; 2]], (2, 1));
        let second = Picture::lying(Arc::new(Gone), (2, 1)).behind(Some(&first));
        let third = Picture::lying(Arc::new(Gone), (2, 1)).behind(Some(&second));
        // The CPU has it not yet, so it stays there.
        second.leaves_its_device();
        assert!(second.there().is_some());
        assert_eq!(
            (second.light(), third.light()),
            (first.light(), &[vec![0.0; 2]][..])
        );
        assert!(third.before.is_some_and(|of| of.before.is_none()));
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
            assert_eq!(from.faded(to, 0.0).rgba(), from.rgba());
            assert_eq!(from.faded(to, 1.0).rgba(), to.rgba());
            let half = from.faded(to, 0.5);
            assert_eq!(half.rgba(), to.faded(from, 0.5).rgba());
        }
        let wide = Picture::black((6, 2));
        let laid = colour.faded(&wide, 0.0).rgba();
        assert_eq!((wide.size(), laid.len()), ((6, 2), 48));
        assert_eq!(
            (&laid[..4], &laid[8..12]),
            (&[0, 0, 0, 255][..], &colour.rgba()[..4])
        );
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
