//! What stands in a picture, a film, a sound or a folder of pictures (`87-files`), as far as a tick computes
//! with it: how large it is, how long it lasts, which of its pictures stands at a time, and where a picture
//! lies on a raster of another size.
//!
//! A line of a script says only that much of a file; there the picture of number `n` is one grey, `n`.
//! Whoever plays a program gives the pictures themselves ([`Frames`]).

use std::collections::VecDeque;
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::Arc;

use crate::column::{Data, Extent, Raster};
use crate::compute::string_of;
use crate::island::SECOND;
use crate::leaf::{self, Kind as Leaf};
use crate::library::Vector;
use crate::part::FAULT;
use crate::read::Tree;

/// The reason to stop at a file that is longer or larger than the engine counts.
const LARGE: &str = "a larger film or picture than the engine counts";

/// What a program reads of a source from a file (FILE-76).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    Texture,
    Audio,
    Ended,
    Duration,
    Count,
    /// What a `File` gives (FILE-41).
    File,
}

impl Look {
    pub(crate) fn of(head: &str) -> Option<Look> {
        Some(match head {
            "texture" => Look::Texture,
            "audio" => Look::Audio,
            "ended?" => Look::Ended,
            "duration" => Look::Duration,
            "count" => Look::Count,
            "file" => Look::File,
            _ => return None,
        })
    }

    /// Whether a source of this kind gives it.
    pub(crate) fn is_given_by(self, kind: &str) -> bool {
        match self {
            Look::Texture => matches!(kind, "Image" | "Images" | "Video"),
            Look::Audio | Look::Ended | Look::Duration => matches!(kind, "Video" | "Sound"),
            Look::Count => kind == "Images",
            Look::File => kind == "File",
        }
    }

    /// Whether a read of a source of this kind is written as the chapter knows it, with so many arguments and
    /// these options: a place in the folder or a name behind an `Images`, no time behind an `Image`, a time or
    /// `:on` behind a film or a sound, and `:else` at a picture.
    pub(crate) fn reads_well<'a>(
        self,
        kind: Option<&str>,
        args: usize,
        options: impl Iterator<Item = &'a str>,
    ) -> bool {
        let (least, most) = match self {
            Look::Duration | Look::Count | Look::File => (1, 1),
            Look::Texture if kind == Some("Image") => (1, 1),
            Look::Texture if kind == Some("Images") => (2, 2),
            Look::Texture | Look::Audio | Look::Ended => (1, 2),
        };
        let is_a_film = !matches!(kind, Some("Image" | "Images"));
        let mut has_events = false;
        let mut is_known = |word: &str| match word {
            ":else" => self == Look::Texture,
            ":on" => {
                has_events = true;
                self == Look::Audio || self == Look::Texture && is_a_film
            }
            _ => false,
        };
        let mut options = options;
        (least..=most).contains(&args) && options.all(&mut is_known) && !(has_events && args == 2)
    }
}

/// How a picture lies on a raster of another size (DEVICE-36, FILE-28).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fit {
    /// All of it is there, with a transparent edge.
    #[default]
    Contain,
    /// It fills the raster, and what stands over is cut off.
    Cover,
    /// It fills the raster in both directions.
    Stretch,
}

impl Fit {
    pub(crate) fn of(word: &str) -> Option<Fit> {
        Some(match word {
            ":contain" => Fit::Contain,
            ":cover" => Fit::Cover,
            ":stretch" => Fit::Stretch,
            _ => return None,
        })
    }

    /// Where a picture of this size lies on a raster: its left and its upper edge, its width and its height, in
    /// texels of the raster.
    pub fn lies(self, size: [u32; 2], target: [u32; 2]) -> [f64; 4] {
        let ([w, h], [tw, th]) = (size.map(f64::from), target.map(f64::from));
        if self == Fit::Stretch {
            return [0.0, 0.0, tw, th];
        }
        let is_wider =
            u64::from(target[0]) * u64::from(size[1]) > u64::from(target[1]) * u64::from(size[0]);
        // The picture is as wide as the raster, else as high.
        let by_width = is_wider == (self == Fit::Cover);
        let (width, height) = match by_width {
            true => (tw, tw * h / w),
            false => (th * w / h, th),
        };
        [(tw - width) / 2.0, (th - height) / 2.0, width, height]
    }
}

/// A picture that someone has read from a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// Its width and its height.
    pub size: [u32; 2],
    /// Its texels, the first row first: red, green, blue and the opacity, each a linear number, the colours
    /// multiplied with the opacity (LIB-42).
    pub texels: Vec<[f32; 4]>,
}

impl Picture {
    /// Its channels on a raster of this size, row by row, each texel from those of the picture around its centre
    /// ([`parts`]).
    fn on(&self, size: [u32; 2], fit: Fit) -> [Vec<f32>; 4] {
        let [width, height] = size.map(|side| side as usize);
        let mut channels = [(); 4].map(|()| vec![0.0; width * height]);
        let [left, top, w, h] = fit.lies(self.size, size);
        let across = parts(self.size[0], left, w, size[0]);
        let down = parts(self.size[1], top, h, size[1]);
        let row_of = |y: usize| {
            let begin = y * self.size[0] as usize;
            &self.texels[begin..begin + self.size[0] as usize]
        };
        // The rows of the picture on the columns of the raster, as far as the next rows need them.
        let mut rows: VecDeque<(usize, Vec<[f32; 4]>)> = VecDeque::new();
        for (y, down) in down.iter().enumerate() {
            let Some((first, _)) = down.first() else {
                continue;
            };
            while rows.front().is_some_and(|row| row.0 < *first) {
                rows.pop_front();
            }
            let mut sums = vec![[0.0; 4]; width];
            for &(of, share) in down {
                let held = rows.iter().position(|row| row.0 == of);
                let held = held.unwrap_or_else(|| {
                    let row = row_of(of);
                    let row = across.iter().map(|across| {
                        let mut sum = [0.0; 4];
                        for &(x, share) in across {
                            add(&mut sum, row[x], share);
                        }
                        sum
                    });
                    rows.push_back((of, row.collect()));
                    rows.len() - 1
                });
                for (sum, texel) in sums.iter_mut().zip(&rows[held].1) {
                    add(sum, *texel, share);
                }
            }
            for (x, sum) in sums.into_iter().enumerate() {
                for (channel, value) in channels.iter_mut().zip(sum) {
                    channel[y * width + x] = value;
                }
            }
        }
        channels
    }
}

fn add(sum: &mut [f32; 4], texel: [f32; 4], share: f32) {
    for (sum, channel) in sum.iter_mut().zip(texel) {
        *sum += channel * share;
    }
}

/// For each texel of a raster in one direction the texels of a picture that it shows, each with its share; none where its
/// centre does not lie in the picture. The picture has `count` texels there and lies from `begin` on over `length` texels
/// of the raster.
///
/// A share falls in a straight line with the distance from the centre: to nothing at the next texel of the picture, or,
/// where the picture is the larger one, at the centre of the next texel of the raster. How a host makes a picture larger
/// or smaller, no rule says.
fn parts(count: u32, begin: f64, length: f64, side: u32) -> Vec<Vec<(usize, f32)>> {
    let step = f64::from(count) / length;
    // How far a texel looks: at least to the next one of the picture.
    let reach = step.max(1.0);
    let of = |k: u32| {
        let centre = f64::from(k) + 0.5;
        if centre < begin || centre >= begin + length {
            return Vec::new();
        }
        let there = (centre - begin) * step - 0.5;
        let first = (there - reach).ceil().max(0.0) as usize;
        let last = ((there + reach).floor().max(0.0) as usize).min(count as usize - 1);
        let weight = |k: usize| (1.0 - (k as f64 - there).abs() / reach).max(0.0);
        let weights: Vec<(usize, f64)> = (first..=last)
            .map(|k| (k, weight(k)))
            .filter(|of| of.1 > 0.0)
            .collect();
        let sum: f64 = weights.iter().map(|of| of.1).sum();
        let shares = weights
            .into_iter()
            .map(|(k, weight)| (k, (weight / sum) as f32));
        shares.collect()
    };
    (0..side).map(of).collect()
}

/// The pictures of a file, for one that plays a program.
pub trait Frames: Debug + Send + Sync {
    /// The picture of this number, counted from 0, or the one that was shown last while this one is not unpacked
    /// yet (FILE-06); none before the first.
    fn picture(&self, number: usize) -> Option<Arc<Picture>>;
}

/// What a tick shows of a source.
#[derive(Clone, Debug)]
pub(crate) enum Shown {
    /// A picture of this size of which only its number is known.
    Grey(usize, [u32; 2]),
    Picture(Arc<Picture>),
}

/// A picture on a raster of a size; none is transparent.
#[derive(Clone, Debug)]
pub(crate) struct OnARaster {
    pub(crate) of: Option<Shown>,
    pub(crate) size: [u32; 2],
    pub(crate) fit: Fit,
}

impl PartialEq for OnARaster {
    fn eq(&self, other: &OnARaster) -> bool {
        let is_one = match (&self.of, &other.of) {
            (None, None) => true,
            (Some(Shown::Grey(a, size)), Some(Shown::Grey(b, other))) => (a, size) == (b, other),
            (Some(Shown::Picture(a)), Some(Shown::Picture(b))) => Arc::ptr_eq(a, b),
            _ => false,
        };
        is_one && (self.size, self.fit) == (other.size, other.fit)
    }
}

impl OnARaster {
    /// Its texels: those of the picture where their centres lie in it, and transparent ones elsewhere (FILE-28). None
    /// where a channel is beyond what a raster holds.
    pub(crate) fn raster(&self) -> Option<Raster> {
        let [width, height] = self.size.map(|side| side as usize);
        let extent = Extent::of(&self.size);
        let raster = |channels: [Vec<f32>; 4]| {
            let channels = channels.map(Data::Float).into();
            Data::record(&Vector::COLOR.names(), channels, width * height)
        };
        let clear = || [(); 4].map(|()| vec![0.0; width * height]);
        match &self.of {
            None => Some(Raster::new(extent, Rc::new(raster(clear())))),
            &Some(Shown::Grey(number, size)) => {
                let [left, top, w, h] = self.fit.lies(size, self.size);
                let is_in = |k: usize, begin: f64, length: f64| {
                    let centre = k as f64 + 0.5;
                    begin <= centre && centre < begin + length
                };
                let columns: Vec<bool> = (0..width).map(|x| is_in(x, left, w)).collect();
                let mut channels = clear();
                for y in (0..height).filter(|&y| is_in(y, top, h)) {
                    for x in (0..width).filter(|&x| columns[x]) {
                        for (channel, value) in channels.iter_mut().zip([number as f32; 3]) {
                            channel[y * width + x] = value;
                        }
                        channels[3][y * width + x] = 1.0;
                    }
                }
                // Its number stays whole, which no picture holds.
                Some(Raster::new(extent, Rc::new(raster(channels))))
            }
            Some(Shown::Picture(picture)) => {
                Raster::held(extent, raster(picture.on(self.size, self.fit)))
            }
        }
    }
}

/// The pictures that the last ticks have shown.
#[derive(Default)]
pub(crate) struct Pictures {
    /// Each with its source, and when a tick showed it last.
    last: Vec<(usize, OnARaster, i128, Raster)>,
}

impl Pictures {
    /// Drops those that no tick of the last second has shown: a film that is over, or whose branch does not run, needs
    /// no memory.
    pub(crate) fn forget(&mut self, now: i128) {
        self.last.retain(|there| now - there.2 <= SECOND);
    }

    /// The raster of this picture of this source, where it is there still.
    pub(crate) fn shown(&mut self, of: usize, picture: &OnARaster, now: i128) -> Option<Raster> {
        let mut last = self.last.iter_mut();
        let there = last.find(|there| there.0 == of && there.1 == *picture)?;
        there.2 = now;
        Some(there.3.clone())
    }

    /// Keeps one that a tick shows for the first time, and drops those of the source that this tick does not show.
    pub(crate) fn shows(&mut self, of: usize, picture: OnARaster, now: i128, raster: &Raster) {
        self.last.retain(|there| there.0 != of || there.2 == now);
        self.last.push((of, picture, now, raster.clone()));
    }
}

/// What stands in a file.
#[derive(Clone, Debug)]
pub struct Medium {
    kind: &'static str,
    size: [u32; 2],
    /// The pictures of a film in a second, as a fraction.
    rate: [i64; 2],
    /// In units of show time.
    duration: i64,
    /// The pictures of a folder in their order, each with its name and its number (FILE-33).
    pictures: Vec<(String, usize)>,
    frames: Option<Arc<dyn Frames>>,
}

impl PartialEq for Medium {
    fn eq(&self, other: &Medium) -> bool {
        let whole = |of: &Medium| (of.kind, of.size, of.rate, of.duration);
        let is_one = match (&self.frames, &other.frames) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        is_one && whole(self) == whole(other) && self.pictures == other.pictures
    }
}

impl Medium {
    fn new(kind: &'static str) -> Medium {
        Medium {
            kind,
            size: [0; 2],
            rate: [0, 1],
            duration: 0,
            pictures: Vec::new(),
            frames: None,
        }
    }

    /// What a line of a script says stands in a source of this kind, such as `(Image :size 4 2)`; none where it is
    /// not written so.
    pub(crate) fn written(
        kind: &'static str,
        tree: &Tree<'_>,
        node: usize,
    ) -> Result<Option<Medium>, &'static str> {
        let Some(&[head, ref items @ ..]) = tree.call_of(node) else {
            return Ok(None);
        };
        if tree.leaf(head) != Some(kind) {
            return Ok(None);
        }
        let mut medium = Medium::new(kind);
        let is_a_word = |&k: &usize| tree.keyword(items[k]).is_some();
        let places: Vec<usize> = (0..items.len()).filter(is_a_word).collect();
        let (mut names, mut unreadable) = (None, Vec::new());
        let [mut has_a_size, mut has_a_rate, mut has_a_duration] = [false; 3];
        for (n, &place) in places.iter().enumerate() {
            let end = places.get(n + 1).copied().unwrap_or(items.len());
            let values = &items[place + 1..end];
            match tree.leaf(items[place]).unwrap_or_default() {
                ":size" => {
                    let &[width, height] = values else {
                        return Ok(None);
                    };
                    for (side, node) in medium.size.iter_mut().zip([width, height]) {
                        let text = tree.leaf(node).unwrap_or_default();
                        match fraction(text) {
                            Some(of) if !text.contains('.') => {
                                *side = u32::try_from(of?[0]).map_err(|_| LARGE)?;
                            }
                            _ => return Ok(None),
                        }
                    }
                    has_a_size = true;
                }
                word @ (":fps" | ":duration") => {
                    let &[value] = values else {
                        return Ok(None);
                    };
                    let Some(of) = fraction(tree.leaf(value).unwrap_or_default()) else {
                        return Ok(None);
                    };
                    let of = of?;
                    if word == ":fps" {
                        (medium.rate, has_a_rate) = (of, true);
                    } else {
                        let units = i128::from(of[0]) * SECOND / i128::from(of[1]);
                        medium.duration = i64::try_from(units).map_err(|_| LARGE)?;
                        has_a_duration = true;
                    }
                }
                word @ (":names" | ":unreadable") => {
                    let texts = values.iter().map(|&value| {
                        let text = tree.leaf(value)?;
                        (leaf::kind(text) == Leaf::String).then(|| string_of(text))
                    });
                    let Some(texts) = texts.collect::<Option<Vec<String>>>() else {
                        return Ok(None);
                    };
                    match word {
                        ":names" => names = Some(texts),
                        _ => unreadable = texts,
                    }
                }
                _ => return Ok(None),
            }
        }
        let has = [has_a_size, has_a_rate, has_a_duration, names.is_some()];
        let is_whole = match kind {
            "Image" => has == [true, false, false, false],
            "Images" => has == [true, false, false, true],
            "Video" => has == [true, true, true, false],
            _ => has == [false, false, true, false],
        };
        if !is_whole {
            return Ok(None);
        }
        medium.pictures = in_their_order(names.unwrap_or_default(), &unreadable);
        Ok(Some(medium))
    }

    /// The kind of source in which it stands.
    pub(crate) fn kind(&self) -> &'static str {
        self.kind
    }

    /// Its width and its height.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// How long it lasts, in units of show time (FILE-15).
    pub fn duration(&self) -> i64 {
        self.duration
    }

    /// How many pictures a folder holds (FILE-30).
    pub fn count(&self) -> usize {
        self.pictures.len()
    }

    /// The picture of this number, or a grey of this number where nobody has read the file; none before the first one
    /// is unpacked.
    pub(crate) fn picture(&self, number: usize) -> Option<Shown> {
        match &self.frames {
            Some(frames) => frames.picture(number).map(Shown::Picture),
            None => Some(Shown::Grey(number, self.size)),
        }
    }

    /// The number of the picture of a film that stands at this time since its beginning: before that the first
    /// (FILE-03), after the end the last (FILE-04), and in a loop from the beginning again (FILE-05).
    pub(crate) fn picture_at(&self, time: i128, loops: bool) -> Result<usize, &'static str> {
        let [number, seconds] = self.rate.map(i128::from);
        let whole = i128::from(self.duration);
        let second = seconds.checked_mul(SECOND).ok_or(LARGE)?;
        let begun = |time: i128| time.checked_mul(number).ok_or(LARGE);
        // How many pictures have begun before the end.
        let count = -(-begun(whole)?).div_euclid(second);
        if count == 0 {
            return Err(FAULT);
        }
        let time = match loops {
            true => time.rem_euclid(whole),
            false => time.clamp(0, whole),
        };
        let picture = begun(time)?.div_euclid(second).min(count - 1);
        usize::try_from(picture).map_err(|_| LARGE)
    }

    /// Whether it is over at this time since its beginning (FILE-14).
    pub(crate) fn is_over(&self, time: i128, loops: bool) -> bool {
        !loops && time >= i128::from(self.duration)
    }

    /// The number of the picture of a folder at this place, counted from 0 in a circle (FILE-34); none where the
    /// folder holds none (FILE-36).
    pub(crate) fn at_the_place(&self, place: i32) -> Option<usize> {
        let count = i64::try_from(self.pictures.len()).ok().filter(|&n| n > 0)?;
        let place = i64::from(place).rem_euclid(count);
        self.pictures.get(place as usize).map(|of| of.1)
    }

    /// The number of the picture of a folder with this name (FILE-35).
    pub(crate) fn of_the_name(&self, name: &str) -> Option<usize> {
        let mut pictures = self.pictures.iter().rev();
        pictures.find(|of| of.0 == name).map(|of| of.1)
    }
}

/// A positive number as a fraction, with its denominator a power of ten; none where none is written, the reason to
/// stop where it is too long.
fn fraction(text: &str) -> Option<Result<[i64; 2], &'static str>> {
    let is_positive = leaf::kind(text) == Leaf::Number
        && !text.starts_with('-')
        && text.bytes().any(|c| c.is_ascii_digit() && c != b'0');
    // A number with a point is one of binary32 first, and there it may be nothing.
    let is_positive =
        is_positive && (!text.contains('.') || text.parse::<f32>().is_ok_and(|x| x > 0.0));
    is_positive.then(|| {
        let (whole, part) = text.split_once('.').unwrap_or((text, ""));
        let number = format!("{whole}{part}").parse().map_err(|_| LARGE)?;
        let power = u32::try_from(part.len()).map_err(|_| LARGE)?;
        Ok([number, 10i64.checked_pow(power).ok_or(LARGE)?])
    })
}

/// The pictures among the files of a folder in their order, each with the number it has among these names: those that
/// lie in the folder itself and whose ending the host knows as a picture (FILE-31), without those that it cannot read
/// (FILE-32).
pub(crate) fn in_their_order(names: Vec<String>, unreadable: &[String]) -> Vec<(String, usize)> {
    let pictures = names.into_iter().enumerate();
    let pictures = pictures.filter(|(_, name)| is_a_picture(name) && !unreadable.contains(name));
    let mut pictures: Vec<(String, usize)> = pictures.map(|(k, name)| (name, k)).collect();
    pictures.sort_by_cached_key(|(name, _)| (parts_of(name), name.clone()));
    pictures
}

/// Whether this path, from the folder on, is a picture that lies in the folder itself.
pub(crate) fn is_a_picture(name: &str) -> bool {
    let small = name.to_lowercase();
    let endings = [".png", ".jpg", ".jpeg", ".webp"];
    !name.contains('/') && endings.iter().any(|ending| small.ends_with(ending))
}

/// What the names of files are compared by (FILE-33): their characters as small letters, and digits in a row as one
/// number, of which the longer one is the larger, in the place of the digit 0.
fn parts_of(name: &str) -> Vec<(char, usize, String)> {
    let small = name.to_lowercase();
    let mut parts = Vec::new();
    let mut rest = small.as_str();
    while let Some(first) = rest.chars().next() {
        let end = rest.find(|c: char| !c.is_ascii_digit());
        match end.unwrap_or(rest.len()) {
            0 => {
                parts.push((first, 0, String::new()));
                rest = &rest[first.len_utf8()..];
            }
            end => {
                let number = rest[..end].trim_start_matches('0');
                parts.push(('0', number.len(), number.to_string()));
                rest = &rest[end..];
            }
        }
    }
    // A name that goes on comes behind a space, as in the rule.
    parts.push((' ', 0, String::new()));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture whose texels are all different.
    fn picture(width: u32, height: u32) -> Picture {
        let texel = |k: u32| [k as f32, 1.0, 2.0 * k as f32, 1.0];
        Picture {
            size: [width, height],
            texels: (0..width * height).map(texel).collect(),
        }
    }

    /// FILE-26: on a raster as large as it is, a picture is the same.
    #[test]
    fn a_picture_stays_on_a_raster_of_its_size() {
        let of = picture(5, 3);
        for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
            let channels = of.on(of.size, fit);
            for (k, texel) in of.texels.iter().enumerate() {
                assert_eq!([0, 1, 2, 3].map(|c: usize| channels[c][k]), *texel);
            }
        }
    }

    /// FILE-28, FILE-29: one colour stays that colour wherever the picture lies, and nothing stands beside it.
    #[test]
    fn a_picture_of_one_colour_has_it_on_each_raster() {
        let colour = [0.25, 0.5, 1.0, 1.0];
        for (size, target) in [([7, 2], [3, 3]), ([2, 7], [40, 9]), ([1, 1], [5, 4])] {
            let texels = vec![colour; (size[0] * size[1]) as usize];
            let of = Picture { size, texels };
            for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
                let channels = of.on(target, fit);
                let texels =
                    (0..channels[0].len()).map(|k| [0, 1, 2, 3].map(|c: usize| channels[c][k]));
                let is_near = |texel: &[f32; 4], other: [f32; 4]| {
                    texel.iter().zip(other).all(|(a, b)| (a - b).abs() < 1e-5)
                };
                let (there, beside): (Vec<_>, Vec<_>) =
                    texels.partition(|texel| is_near(texel, colour));
                assert!(!there.is_empty());
                assert!(beside.iter().all(|texel| is_near(texel, [0.0; 4])));
                assert!(fit == Fit::Contain || beside.is_empty());
            }
        }
    }

    /// The raster of a picture is there for the next ticks, and gone a second after the last that showed it.
    #[test]
    fn a_picture_that_no_tick_shows_any_more_is_dropped() {
        let of = |number: usize| OnARaster {
            of: Some(Shown::Grey(number, [2, 1])),
            size: [2, 1],
            fit: Fit::Contain,
        };
        let mut pictures = Pictures::default();
        let raster = of(1).raster().expect("no channel is too large");
        pictures.shows(0, of(1), 0, &raster);
        pictures.forget(SECOND);
        assert!(pictures.shown(0, &of(1), SECOND).is_some());
        assert!(pictures.shown(0, &of(2), SECOND).is_none());
        pictures.forget(2 * SECOND + 1);
        assert!(pictures.shown(0, &of(1), 2 * SECOND + 1).is_none());
    }

    /// FILE-33: numbers count as numbers, and large and small letters are alike but for a tie.
    #[test]
    fn the_names_of_a_folder_are_in_one_order_however_they_come() {
        let names = ["b.png", "A10.png", "a2.png", "a02.png", "A2.png", "a.png"];
        let order = |names: Vec<String>| {
            let pictures = in_their_order(names, &[]);
            pictures.into_iter().map(|of| of.0).collect::<Vec<_>>()
        };
        let there: Vec<String> = names.map(String::from).into();
        let back: Vec<String> = there.iter().rev().cloned().collect();
        assert_eq!(order(there.clone()), order(back));
        let place = |name: &str| order(there.clone()).iter().position(|of| of == name);
        assert!(place("a2.png") < place("A10.png"));
        assert!(place("A10.png") < place("b.png"));
    }

    /// DEVICE-36: a picture that is all there lies in the raster, one that fills it lies around it, and both keep their
    /// sides.
    #[test]
    fn a_picture_keeps_its_sides_but_where_it_is_stretched() {
        for size in [[4, 3], [3, 4], [1, 1], [1920, 1080]] {
            for target in [[1, 1], [16, 9], [9, 16], [640, 480]] {
                let [left, top, width, height] = Fit::Contain.lies(size, target);
                assert!(left >= 0.0 && top >= 0.0, "{size:?} in {target:?}");
                let share = f64::from(size[0]) / f64::from(size[1]);
                assert!((width / height - share).abs() < 1e-9);
                let [left, top, width, height] = Fit::Cover.lies(size, target);
                assert!(left <= 0.0 && top <= 0.0, "{size:?} over {target:?}");
                assert!((width / height - share).abs() < 1e-9);
            }
        }
    }

    /// FILE-03 to FILE-05: a film stays at its first picture before it begins and at its last once it is over, and in a
    /// loop it begins again.
    #[test]
    fn a_film_stands_still_before_and_after_and_goes_round_in_a_loop() {
        let film = Medium {
            rate: [2997, 100],
            duration: SECOND as i64,
            ..Medium::new("Video")
        };
        let at = |time: i128, loops: bool| film.picture_at(time, loops).expect("it counts so far");
        assert_eq!(at(-SECOND, false), 0);
        let last = at(SECOND - 1, false);
        assert_eq!(at(SECOND * 1000, false), last);
        for time in [0, 1, SECOND / 3, SECOND - 1] {
            assert_eq!(at(time, false), at(time, true));
            assert_eq!(at(time, true), at(time + SECOND * 7, true));
        }
    }
}
