//! What stands in a picture, a film, a sound, a font or a folder of pictures (`87-files`), as far as a tick computes
//! with it: how large it is, how long it lasts, which of its pictures stands at a time, and where a picture
//! lies on a raster of another size.
//!
//! A line of a script says only that much of a file; there the picture of number `n` is one grey, `n`.
//! Whoever plays a program gives the pictures themselves ([`Inside`]).

use std::any::Any;
use std::collections::VecDeque;
use std::fmt::{self, Debug, Formatter};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use crate::Value;
use crate::blocks::InBlocks;
use crate::bytes::in_bytes;
use crate::column::{Away, Data, Extent, Raster};
use crate::figure::{Figure, Values};
use crate::half::{floats, from_bits, is_half, nearest};
use crate::island::SECOND;
use crate::kernel::Channel;
use crate::late::Named;
use crate::leaf::{self, Kind as Leaf, text_of};
use crate::library::Vector;
use crate::message::written;
use crate::part::FAULT;
use crate::planes::Planes;
use crate::read::Tree;
use crate::readers::Readers;
use crate::row::Row;
use crate::typeface::Face;
use crate::unicode::normal;

/// The reason to stop at a file that is longer or larger than the engine counts.
pub(crate) const LARGE: &str = "a larger film or picture than the engine counts";

/// What has delivered a picture that stands in no file.
const CAMERA: &str = "Camera";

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
    /// What stands in a model file (MODEL-01).
    Model,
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
            "model" => Look::Model,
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
            Look::Model => kind == "Model",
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
            Look::Duration | Look::Count | Look::File | Look::Model => (1, 1),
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

/// On which raster a picture is to lie, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Onto {
    /// How wide and how high the raster is.
    pub size: [u32; 2],
    pub fit: Fit,
}

/// A picture that someone has read from a file.
pub trait Picture: Sync {
    /// Its width and its height.
    fn size(&self) -> [u32; 2];

    /// Writes the texels of the row `y`, counted from the upper edge on, of which there are as many as it is wide:
    /// red, green, blue and the opacity, each a linear number, the colours multiplied with the opacity (LIB-42).
    fn row(&self, y: u32, texels: &mut [[f32; 4]]);
}

/// The texels of a picture on a raster, whose channels are binary16, as those of every raster of colours (RASTER-50).
pub struct Placed {
    size: [u32; 2],
    /// There from the begin on, or, of a picture that stays as it came, once someone needs them.
    channels: OnceLock<[Vec<u16>; 4]>,
    packed: Option<Packed>,
}

/// A picture as it came, whose texels a device can make itself.
#[derive(Clone, Debug)]
pub enum AsItCame {
    InBlocks(InBlocks),
    InPlanes(Planes),
}

impl From<InBlocks> for AsItCame {
    fn from(blocks: InBlocks) -> AsItCame {
        AsItCame::InBlocks(blocks)
    }
}

impl From<Planes> for AsItCame {
    fn from(planes: Planes) -> AsItCame {
        AsItCame::InPlanes(planes)
    }
}

impl AsItCame {
    pub fn size(&self) -> [u32; 2] {
        match self {
            AsItCame::InBlocks(blocks) => blocks.size(),
            AsItCame::InPlanes(planes) => planes.size(),
        }
    }

    /// How much memory it takes.
    pub fn bytes(&self) -> usize {
        match self {
            AsItCame::InBlocks(blocks) => blocks.bytes(),
            AsItCame::InPlanes(planes) => planes.bytes(),
        }
    }

    /// Its channels on a raster, by so many threads: see [`Placed::of`].
    fn laid(&self, onto: Onto, threads: usize) -> [Vec<u16>; 4] {
        match self {
            AsItCame::InBlocks(blocks) => laid(&blocks.unpacked(threads), onto, threads),
            AsItCame::InPlanes(planes) => laid(planes, onto, threads),
        }
    }
}

/// A picture as it came that is to lie on a raster.
#[derive(Debug)]
pub struct Packed {
    pub picture: AsItCame,
    /// Which columns of the picture each column of the raster shows, and which rows each row, with their shares: those that
    /// follow each other. The rows of the picture count from its upper edge on.
    pub across: Shares,
    pub down: Shares,
    onto: Onto,
    threads: usize,
    readers: Arc<Readers>,
    /// Whether it has gone to a device.
    has_gone: AtomicBool,
}

/// For each texel of a raster in one direction the texels of a picture that it shows, each with its share.
pub type Shares = Vec<Vec<(usize, f32)>>;

/// How many texels of a picture that stays as it came one of the raster shows at most: where the picture is much larger than
/// the raster, one group of a shader would take long. All groups together read each texel of a picture that is larger than the
/// raster about four times, and a film has 2^27 at most.
const MOST_SHOWN: usize = 1 << 12;

impl Debug for Placed {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let [width, height] = self.size;
        write!(f, "a picture on {width} x {height} texels")
    }
}

impl PartialEq for Placed {
    fn eq(&self, other: &Placed) -> bool {
        self.size == other.size && self.unpacked() == other.unpacked()
    }
}

impl Placed {
    fn new(size: [u32; 2], channels: [Vec<u16>; 4]) -> Placed {
        Placed {
            size,
            channels: OnceLock::from(channels),
            packed: None,
        }
    }

    /// The same as [`Placed::of`] gives for this picture. A device can unpack it itself ([`Placed::packed`]), so that is done
    /// here only once someone reads its texels, or with [`Placed::unpacks`], but at once where it is too large for a device.
    pub fn as_it_came(picture: impl Into<AsItCame>, onto: Onto, threads: usize) -> Placed {
        let picture = picture.into();
        let [across, down] = shares(picture.size(), onto);
        let longest = |shares: &Shares| shares.iter().map(Vec::len).max().unwrap_or(0);
        if longest(&across) * longest(&down) > MOST_SHOWN {
            return Placed::new(onto.size, picture.laid(onto, threads));
        }
        Placed {
            size: onto.size,
            channels: OnceLock::new(),
            packed: Some(Packed {
                picture,
                across,
                down,
                onto,
                threads,
                readers: Arc::default(),
                has_gone: AtomicBool::new(false),
            }),
        }
    }

    /// The same picture, which tells these who reads it. One whose texels no device can make tells them nothing.
    pub fn among(mut self, readers: &Arc<Readers>) -> Placed {
        if let Some(packed) = &mut self.packed {
            packed.readers = Arc::clone(readers);
        }
        self
    }

    /// What came, where a device can unpack it.
    pub fn packed(&self) -> Option<&Packed> {
        self.packed.as_ref()
    }

    /// Unpacks it for whoever will read its texels here.
    pub fn unpacks(&self) {
        self.unpacked();
    }

    /// Whether its texels are here, so that no one who reads them has to wait.
    pub fn is_unpacked(&self) -> bool {
        self.channels.get().is_some()
    }

    /// Its channels as they came, for a device that reads them so.
    pub fn for_a_device(self: &Arc<Placed>) -> [Channel; 4] {
        if let Some(packed) = &self.packed
            && !packed.has_gone.swap(true, Ordering::Relaxed)
        {
            packed.readers.leave_one();
        }
        Channel::all_of(self)
    }

    fn unpacked(&self) -> &[Vec<u16>; 4] {
        self.channels.get_or_init(|| {
            let packed = self.packed.as_ref().expect("else they are there");
            let Packed { onto, threads, .. } = *packed;
            packed.picture.laid(onto, threads)
        })
    }

    fn read(&self) -> &[Vec<u16>; 4] {
        if let Some(packed) = &self.packed {
            packed.readers.read_one();
        }
        self.unpacked()
    }

    /// Each texel of the raster from those of the picture around its centre ([`parts`]), computed by so many threads.
    pub fn of(picture: &dyn Picture, onto: Onto, threads: usize) -> Placed {
        Placed::new(onto.size, laid(picture, onto, threads))
    }

    /// Transparent texels alone.
    fn transparent(size: [u32; 2]) -> Placed {
        let texels = size.map(|side| side as usize).iter().product();
        Placed::new(size, [(); 4].map(|()| vec![0; texels]))
    }

    /// The texel at this place, counted from the upper left one on.
    pub fn texel(&self, x: u32, y: u32) -> [f32; 4] {
        let at = y as usize * self.size[0] as usize + x as usize;
        self.read().each_ref().map(|channel| from_bits(channel[at]))
    }

    /// How large the raster is.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// The bits of one of its channels, row by row: the reds, the greens, the blues or the opacities. All are finite. They are
    /// for a device that cannot make them itself, or not yet.
    pub fn halves(&self, number: usize) -> &[u16] {
        if let Some(packed) = &self.packed {
            packed.readers.help_with_one();
        }
        &self.unpacked()[number]
    }

    /// The numbers of all four.
    pub(crate) fn channels(&self) -> [Row<f32>; 4] {
        floats(self.read().each_ref().map(Vec::as_slice))
    }

    /// The numbers of one of them.
    pub(crate) fn channel(&self, number: usize) -> Row<f32> {
        let [channel] = floats([self.read()[number].as_slice()]);
        channel
    }

    /// The same turned clockwise by so many quarters.
    pub fn turned(self, quarters: u8) -> Placed {
        let quarters = quarters % 4;
        if quarters == 0 {
            return self;
        }
        let [width, height] = self.size.map(|side| side as usize);
        let size = match quarters {
            2 => self.size,
            _ => [self.size[1], self.size[0]],
        };
        let [across, down] = size.map(|side| side as usize);
        let turned = |channel: Vec<u16>| {
            let place = |k: usize| {
                let (x, y) = (k % across, k / across);
                match quarters {
                    1 => (height - 1 - x) * width + y,
                    2 => (height - 1 - y) * width + (width - 1 - x),
                    _ => x * width + (width - 1 - y),
                }
            };
            (0..across * down).map(|k| channel[place(k)]).collect()
        };
        self.unpacked();
        let channels = self.channels.into_inner();
        Placed::new(size, channels.expect("they are there now").map(turned))
    }

    /// Its texels; as they came for a device that reads them so.
    pub(crate) fn data(self: &Arc<Placed>, as_it_came: bool) -> Data {
        let away = |channel| Data::Away(Arc::new(Away::new(Arc::new(channel))));
        let channels = match as_it_came {
            true => self.for_a_device().map(away),
            false => self.channels().map(Data::Float),
        };
        texels(self.size, channels)
    }
}

/// The texels of a raster of colours with these channels.
fn texels(size: [u32; 2], channels: [Data; 4]) -> Data {
    let [width, height] = size.map(|side| side as usize);
    Data::record(&Vector::COLOR.names(), channels.into(), width * height)
}

/// The channels of a picture on a raster: see [`Placed::of`].
fn laid(picture: &dyn Picture, onto: Onto, threads: usize) -> [Vec<u16>; 4] {
    let [width, height] = onto.size.map(|side| side as usize);
    let mut channels = [(); 4].map(|()| vec![0; width * height]);
    let [across, down] = shares(picture.size(), onto);
    let across = Across::of(across);
    let rows = height.div_ceil(threads.max(1)).max(1);
    std::thread::scope(|scope| {
        let mut left = channels.each_mut().map(|channel| channel.as_mut_slice());
        let mut parts = down.chunks(rows).peekable();
        while let Some(down) = parts.next() {
            let count = down.len() * width;
            let here = left.each_mut().map(|channel| {
                let (here, rest) = std::mem::take(channel).split_at_mut(count);
                *channel = rest;
                here
            });
            let across = &across;
            match parts.peek() {
                Some(_) => {
                    scope.spawn(move || lays(picture, across, down, here));
                }
                // The last ones this thread computes itself.
                None => lays(picture, across, down, here),
            }
        }
    });
    channels
}

/// Which columns of a picture of this size each column of a raster shows, and which rows each row.
fn shares(size: [u32; 2], onto: Onto) -> [Shares; 2] {
    let [left, top, width, height] = onto.fit.lies(size, onto.size);
    [
        parts(size[0], left, width, onto.size[0]),
        parts(size[1], top, height, onto.size[1]),
    ]
}

/// Which texels of a row of a picture each column of a raster shows.
enum Across {
    /// The first column shows this one, and each the next one.
    One(usize),
    Parts(Shares),
}

impl Across {
    fn of(parts: Shares) -> Across {
        let first = parts.first().and_then(|parts| parts.first()).map(|of| of.0);
        let is_the_next = |(x, parts): (usize, &Vec<(usize, f32)>)| {
            first.is_some_and(|first| parts[..] == [(first + x, 1.0)])
        };
        match first {
            Some(first) if parts.iter().enumerate().all(is_the_next) => Across::One(first),
            _ => Across::Parts(parts),
        }
    }

    /// A row of the picture on the columns of the raster.
    fn row(&self, row: &[[f32; 4]], out: &mut Vec<[f32; 4]>, width: usize) {
        out.clear();
        match self {
            Across::One(first) => out.extend_from_slice(&row[*first..first + width]),
            Across::Parts(columns) => out.extend(columns.iter().map(|parts| {
                let mut sum = [0.0; 4];
                for &(x, share) in parts {
                    add(&mut sum, row[x], share);
                }
                sum
            })),
        }
    }
}

/// Lays a picture on some rows of a raster, whose channels these are.
fn lays(
    picture: &dyn Picture,
    across: &Across,
    down: &[Vec<(usize, f32)>],
    mut channels: [&mut [u16]; 4],
) {
    let width = channels[0].len() / down.len();
    let mut texels = vec![[0.0; 4]; picture.size()[0] as usize];
    // The rows of the picture on the columns of the raster, as far as the next rows need them, and those that no one
    // needs any more.
    let mut rows: VecDeque<(usize, Vec<[f32; 4]>)> = VecDeque::new();
    let mut spare = Vec::new();
    let mut sums = vec![[0.0; 4]; width];
    for (y, down) in down.iter().enumerate() {
        let Some((first, _)) = down.first() else {
            continue;
        };
        while let Some((_, row)) = rows.pop_front_if(|row| row.0 < *first) {
            spare.push(row);
        }
        if let (&[(of, 1.0)], Across::One(first)) = (&down[..], across) {
            // Texel for texel.
            picture.row(of as u32, &mut texels);
            holds(&texels[*first..*first + width], y, &mut channels);
            continue;
        }
        sums.fill([0.0; 4]);
        for &(of, share) in down {
            let held = rows.iter().position(|row| row.0 == of);
            let held = held.unwrap_or_else(|| {
                picture.row(of as u32, &mut texels);
                let mut row = spare.pop().unwrap_or_default();
                across.row(&texels, &mut row, width);
                rows.push_back((of, row));
                rows.len() - 1
            });
            for (sum, texel) in sums.iter_mut().zip(&rows[held].1) {
                add(sum, *texel, share);
            }
        }
        holds(&sums, y, &mut channels);
    }
}

/// Writes a row of texels.
fn holds(texels: &[[f32; 4]], y: usize, channels: &mut [&mut [u16]; 4]) {
    for (k, channel) in channels.iter_mut().enumerate() {
        let row = &mut channel[y * texels.len()..][..texels.len()];
        for (held, texel) in row.iter_mut().zip(texels) {
            *held = nearest(texel[k]);
        }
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
fn parts(count: u32, begin: f64, length: f64, side: u32) -> Shares {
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

/// What stands in a file, for one that plays a program: its pictures, or its sound, which only what plays it knows.
pub trait Inside: Any + Debug + Send + Sync {
    /// The number of the picture that stands where this one is asked for: this one, as soon as it is ready, and until
    /// then the one of a film that was shown last before this tick of `show` (FILE-06, MEDIA-06); none before the first.
    /// What it gives stays there until the next tick of `show` begins. Whoever asks for a picture is about to show it, so
    /// what follows it can be made ready for this raster. `every`: how many ticks of `show` begin from one tick of the
    /// island that asks to its next, at least one.
    fn stands(&self, _number: usize, _onto: Onto, _every: u64) -> Option<usize> {
        None
    }

    /// The sample of a sound or of a film with this number from its beginning on, as if so many lay in a second, on the
    /// left and on the right; none where it is not unpacked yet. In a loop the first follows the last. Whoever asks for
    /// one is about to ask for those beside it.
    fn sample(&self, _number: u64, _rate: u32, _loops: bool) -> Option<[f32; 2]> {
        None
    }

    /// The first number of the picture of this number: a film whose pictures stand for different times has more numbers
    /// than pictures.
    fn first_number(&self, number: usize) -> usize {
        number
    }

    /// A tick of `show` begins, whether the program reads something here in it or not. So it can be told how long no one
    /// has read here: by the clock alone, a slow program would look like one that reads no more. The tick in which a file
    /// comes in while the program plays does not count: none reads it before the next one (FILE-65).
    fn ticks(&self) {}

    /// The picture that stands so on this raster; none where it is not there any more.
    fn placed(&self, _number: usize, _onto: Onto) -> Option<Arc<Placed>> {
        None
    }

    /// How large the picture of this number is, where not all are of one size.
    fn size_of(&self, _number: usize) -> Option<[u32; 2]> {
        None
    }

    /// The numbers of the pictures of which only now is known that no one can read them, each with the reason: once.
    fn unreadable(&self) -> Vec<(usize, String)> {
        Vec::new()
    }

    /// What stands there now, where this only says where to look: another one after another file has come there.
    fn now(&self) -> Option<Arc<dyn Inside>> {
        None
    }
}

/// What stands in a model file is there as a whole.
impl Inside for Figure {}

/// What has come from a camera: one picture, which lies on its raster already.
#[derive(Debug)]
struct Seen(Arc<Placed>);

impl Inside for Seen {
    fn placed(&self, _number: usize, _onto: Onto) -> Option<Arc<Placed>> {
        Some(Arc::clone(&self.0))
    }
}

/// What a tick shows of a source.
#[derive(Clone, Debug)]
pub(crate) enum Shown {
    /// A picture of this size of which only its number is known.
    Grey(usize, [u32; 2]),
    /// This picture of a file.
    Picture(usize, Arc<dyn Inside>),
}

/// A picture on a raster of a size; none is transparent.
#[derive(Clone, Debug)]
pub(crate) struct OnARaster {
    pub(crate) of: Option<Shown>,
    pub(crate) onto: Onto,
}

impl PartialEq for OnARaster {
    fn eq(&self, other: &OnARaster) -> bool {
        let is_one = match (&self.of, &other.of) {
            (None, None) => true,
            (Some(Shown::Grey(a, size)), Some(Shown::Grey(b, other))) => (a, size) == (b, other),
            (Some(Shown::Picture(a, inside)), Some(Shown::Picture(b, other))) => {
                a == b && Arc::ptr_eq(inside, other)
            }
            _ => false,
        };
        is_one && self.onto == other.onto
    }
}

impl OnARaster {
    /// Its texels: those of the picture where their centres lie in it, and transparent ones elsewhere (FILE-28); as
    /// they came for a device that reads them so.
    pub(crate) fn raster(&self, as_it_came: bool) -> Raster {
        let Onto { size, fit } = self.onto;
        let placed = match &self.of {
            None => None,
            Some(Shown::Picture(number, inside)) => inside.placed(*number, self.onto),
            Some(Shown::Grey(number, of)) => {
                let texels = texels(size, grey(*number, *of, size, fit).map(Data::Float));
                let raster = Raster::new(Extent::of(&size), Arc::new(texels));
                if !is_half(*number as f32) {
                    let _ = raster.known().is_finer.set(());
                }
                return raster;
            }
        };
        let placed = placed.unwrap_or_else(|| Arc::new(Placed::transparent(size)));
        Raster::new(Extent::of(&size), Arc::new(placed.data(as_it_came)))
    }
}

/// The channels of the grey with this number, which is so large, on a raster. The number stays whole, which no picture
/// holds.
fn grey(number: usize, size: [u32; 2], target: [u32; 2], fit: Fit) -> [Row<f32>; 4] {
    let [width, height] = target.map(|side| side as usize);
    let [left, top, w, h] = fit.lies(size, target);
    let is_in = |k: usize, begin: f64, length: f64| {
        let centre = k as f64 + 0.5;
        begin <= centre && centre < begin + length
    };
    let columns: Vec<bool> = (0..width).map(|x| is_in(x, left, w)).collect();
    let mut channels = [(); 4].map(|()| Row::from(vec![0.0; width * height]));
    for y in (0..height).filter(|&y| is_in(y, top, h)) {
        for x in (0..width).filter(|&x| columns[x]) {
            let number = number as f32;
            for (channel, value) in channels.iter_mut().zip([number, number, number, 1.0]) {
                channel[y * width + x] = value;
            }
        }
    }
    channels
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
    /// The names of all files of a folder, in the order of their numbers, and of those among them that no one can read.
    names: [Vec<String>; 2],
    inside: Option<Arc<dyn Inside>>,
    /// What a font was read as.
    face: Option<Face>,
    /// What a line says of the figure, written when it is read, as that can take longer than a tick; none for one from
    /// another computer.
    of_the_figure: Option<Arc<str>>,
    /// What tells its file from another one, where several computers have to have the same.
    sum: Option<u64>,
}

/// What a program knows of a medium that lies on another computer, without its pictures and its sound. Of a figure that
/// are all its numbers but those of its triangles, as in a recording.
#[derive(Clone, Debug)]
pub(crate) struct Outline {
    kind: String,
    size: [u32; 2],
    rate: [i64; 2],
    duration: i64,
    names: [Vec<String>; 2],
    figure: Option<Values>,
    sum: Option<u64>,
}
in_bytes!(Outline {
    kind,
    size,
    rate,
    duration,
    names,
    figure,
    sum
});

impl Outline {
    pub(crate) fn of(medium: &Medium) -> Outline {
        Outline {
            kind: medium.kind.to_string(),
            size: medium.size,
            rate: medium.rate,
            duration: medium.duration,
            names: medium.names.clone(),
            figure: medium.inside_a_model().map(Values),
            sum: medium.sum,
        }
    }

    /// The medium, with nothing in it yet; none where it can be none.
    pub(crate) fn medium(self) -> Option<Medium> {
        let kinds = ["Image", "Images", "Video", "Sound", "Font", "Model"];
        let kind = kinds.into_iter().find(|kind| *kind == self.kind)?;
        let is_there = self.figure.is_some() == (kind == "Model");
        if !is_there || self.rate[1] <= 0 || self.rate[0] < 0 || self.duration < 0 {
            return None;
        }
        let [names, unreadable] = &self.names;
        Some(Medium {
            size: self.size,
            rate: self.rate,
            duration: self.duration,
            pictures: match kind {
                "Images" => in_their_order(names.clone(), unreadable),
                _ => Vec::new(),
            },
            names: self.names,
            inside: self.figure.map(|Values(figure)| figure as Arc<dyn Inside>),
            sum: self.sum,
            ..Medium::new(kind)
        })
    }
}

impl PartialEq for Medium {
    fn eq(&self, other: &Medium) -> bool {
        let whole = |of: &Medium| (of.kind, of.size, of.rate, of.duration);
        let is_one = match (&self.inside, &other.inside) {
            (Some(a), Some(b)) => {
                let figures = || Some(self.inside_a_model()? == other.inside_a_model()?);
                Arc::ptr_eq(a, b) || figures().unwrap_or(false)
            }
            (None, None) => true,
            _ => false,
        };
        let is_one = is_one && self.face == other.face;
        is_one && whole(self) == whole(other) && self.names == other.names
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
            names: Default::default(),
            inside: None,
            face: None,
            of_the_figure: None,
            sum: None,
        }
    }

    /// A picture of this size.
    pub fn image(size: [u32; 2], inside: Arc<dyn Inside>) -> Medium {
        Medium {
            size,
            inside: Some(inside),
            ..Medium::new("Image")
        }
    }

    /// The pictures of a folder with these files, whose places here are their numbers, and those of them that no one
    /// can read. `size` is that of one of them; it stands for all where a program is rehearsed without the files.
    pub fn images(
        files: &[String],
        unreadable: &[String],
        size: [u32; 2],
        inside: Arc<dyn Inside>,
    ) -> Medium {
        // As every string of a program is, whatever the disk makes of a name.
        let composed = |names: &[String]| -> Vec<String> {
            let names = names.iter().map(|name| normal::composed(name).into_owned());
            names.collect()
        };
        let [names, unreadable] = [files, unreadable].map(composed);
        Medium {
            size,
            pictures: in_their_order(names.clone(), &unreadable),
            names: [names, unreadable],
            inside: Some(inside),
            ..Medium::new("Images")
        }
    }

    /// A film of so many pictures, of which so many stand in a second, as a fraction; none where the engine cannot
    /// count them.
    pub fn film(
        size: [u32; 2],
        rate: [u32; 2],
        pictures: u32,
        inside: Arc<dyn Inside>,
    ) -> Option<Medium> {
        // A line of a script says the rate in decimals (ZS-10), and rounded up no picture begins later for it. A film
        // of ten hours shows its last ones a millionth of a second early.
        let [number, seconds] = rate.map(i128::from);
        let rate = [(number * DECIMALS).checked_div_euclid(seconds)?, DECIMALS];
        let rate = match (number * DECIMALS).checked_rem_euclid(seconds)? {
            0 => rate,
            _ => [rate[0] + 1, rate[1]],
        };
        let duration = (i128::from(pictures) * SECOND * rate[1]).checked_div_euclid(rate[0])?;
        Some(Medium {
            size,
            rate: [i64::try_from(rate[0]).ok()?, rate[1] as i64],
            duration: i64::try_from(duration).ok().filter(|&of| of > 0)?,
            inside: Some(inside),
            ..Medium::new("Video")
        })
    }

    /// A sound that lasts so long, in units of show time.
    pub fn sound(duration: i64, inside: Arc<dyn Inside>) -> Medium {
        Medium {
            duration,
            inside: Some(inside),
            ..Medium::new("Sound")
        }
    }

    /// A font. Where a line of a script says that one stands there, nobody has read it.
    pub fn font(face: Face) -> Medium {
        Medium {
            face: Some(face),
            ..Medium::new("Font")
        }
    }

    /// A figure out of a model file.
    pub fn figure(figure: Arc<Figure>) -> Medium {
        Medium {
            of_the_figure: Some(figure.line().into()),
            inside: Some(figure),
            ..Medium::new("Model")
        }
    }

    /// The figure in it; none where nobody has read one.
    pub fn inside_a_model(&self) -> Option<Arc<Figure>> {
        let inside: Arc<dyn Any + Send + Sync> = self.inside.clone()?;
        inside.downcast().ok()
    }

    /// The font in which its texts are set; none where nobody has read it.
    pub fn face(&self) -> Option<&Face> {
        self.face.as_ref()
    }

    /// A picture that a camera has delivered, on a raster as large as the program says (DEVICE-36). It takes the place
    /// of a raster with the same texels, and half of its room, or all of it where it also stays as it came.
    pub(crate) fn seen(picture: Arc<Placed>) -> Medium {
        Medium {
            size: picture.size,
            inside: Some(Arc::new(Seen(picture))),
            ..Medium::new(CAMERA)
        }
    }

    /// Whether a camera has delivered it, so that it stands for a raster.
    pub(crate) fn is_seen(&self) -> bool {
        self.kind == CAMERA
    }

    /// The texels of the raster for which it stands, as they came for a device that reads them so; none where nobody has
    /// delivered it.
    pub(crate) fn texels(&self, as_it_came: bool) -> Option<Arc<Data>> {
        let inside = self.inside.as_ref().filter(|_| self.is_seen())?;
        let onto = Onto {
            size: self.size,
            fit: Fit::Cover,
        };
        let picture = inside.placed(1, onto)?;
        Some(Arc::new(picture.data(as_it_came)))
    }

    /// How many numbers of 32 bits have room where the texels lie that a camera has delivered.
    pub(crate) fn numbers(&self) -> usize {
        match self.is_seen() {
            true => {
                2 * self
                    .size
                    .iter()
                    .map(|&side| side as usize)
                    .product::<usize>()
            }
            false => 0,
        }
    }

    /// The same medium, whose pictures and whose sound come from here.
    pub(crate) fn with_inside(self, inside: Arc<dyn Inside>, face: Option<Face>) -> Medium {
        Medium {
            inside: Some(inside),
            face,
            ..self
        }
    }

    /// The same medium, with a number for the bytes of its file: another file has another one.
    pub(crate) fn with_sum(self, sum: Option<u64>) -> Medium {
        Medium { sum, ..self }
    }

    /// Whether both come from the same file, as far as that is known.
    pub(crate) fn is_like(&self, other: &Medium) -> bool {
        let whole = |of: &Medium| (of.kind, of.size, of.rate, of.duration, of.sum);
        let is_the_figure = match (self.inside_a_model(), other.inside_a_model()) {
            (Some(a), Some(b)) => a.gives_the_same(&b),
            (a, b) => a.is_none() && b.is_none(),
        };
        is_the_figure && whole(self) == whole(other) && self.names == other.names
    }

    /// The same medium with the figure of this one, which gives the same and has its triangles and pictures, too.
    pub(crate) fn with_figure_of(self, here: &Medium) -> Medium {
        Medium {
            inside: here.inside.clone(),
            of_the_figure: here.of_the_figure.clone(),
            ..self
        }
    }

    /// What stands in it, for whoever has put it there.
    pub fn inside(&self) -> Option<&Arc<dyn Inside>> {
        self.inside.as_ref()
    }

    /// A folder without these pictures too, as no one can read them.
    pub(crate) fn without(&self, numbers: &[usize]) -> Medium {
        let mut medium = self.clone();
        let [names, unreadable] = &mut medium.names;
        unreadable.extend(numbers.iter().filter_map(|&k| names.get(k)).cloned());
        medium.pictures = in_their_order(names.clone(), unreadable);
        medium
    }

    /// What a line of a script says of it, such as `(Image :size 4 2)`.
    pub(crate) fn line(&self) -> String {
        if let Some(line) = &self.of_the_figure {
            return line.to_string();
        }
        if let Some(figure) = self.inside_a_model() {
            return figure.line();
        }
        let mut line = format!("({}", self.kind);
        if self.kind == "Video" {
            line += &format!(" :fps {}", in_decimals(self.rate));
        }
        if self.duration > 0 {
            // So many digits that the units come back as they are.
            let digits = 10i128.pow(12);
            let seconds = (i128::from(self.duration) * digits).div_euclid(SECOND) + 1;
            let is_exact = (i128::from(self.duration) * digits).rem_euclid(SECOND) == 0;
            let seconds = seconds - i128::from(is_exact);
            line += &format!(
                " :duration {}",
                in_decimals([seconds as i64, digits as i64])
            );
        }
        if !matches!(self.kind, "Sound" | "Font") {
            let [width, height] = self.size;
            line += &format!(" :size {width} {height}");
        }
        for (word, names) in [":names", ":unreadable"].iter().zip(&self.names) {
            if self.kind != "Images" || names.is_empty() && *word == ":unreadable" {
                continue;
            }
            line += &format!(" {word}");
            for name in names {
                line += &format!(" {}", written(&Value::String(name.clone())));
            }
        }
        line.push(')');
        line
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
                        // What is shorter than one of them lasts no time.
                        if units == 0 {
                            return Ok(None);
                        }
                        medium.duration = i64::try_from(units).map_err(|_| LARGE)?;
                        has_a_duration = true;
                    }
                }
                word @ (":names" | ":unreadable") => {
                    let texts = values.iter().map(|&value| text_of(tree.leaf(value)?));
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
            "Font" => has == [false; 4],
            _ => has == [false, false, true, false],
        };
        if !is_whole {
            return Ok(None);
        }
        medium.pictures = in_their_order(names.unwrap_or_default(), &unreadable);
        Ok(Some(medium))
    }

    /// What it is, for a person.
    pub(crate) fn says(&self) -> String {
        let [width, height] = self.size;
        let seconds = self.duration as f64 / SECOND as f64;
        match self.kind {
            "Image" => format!("{width} x {height}"),
            "Images" => match self.pictures.len() {
                1 => "1 picture".to_string(),
                count => format!("{count} pictures"),
            },
            "Video" => {
                let rate = self.rate[0] as f64 / self.rate[1] as f64;
                let rate = (rate * 1000.0).round() / 1000.0;
                format!("{width} x {height}, {rate} pictures a second, {seconds:.2} s")
            }
            "Font" => "a font".to_string(),
            "Model" => match self.inside_a_model() {
                Some(of) => of.says(),
                None => "a model".to_string(),
            },
            _ => format!("{seconds:.2} s"),
        }
    }

    /// What the picture of this number is called.
    pub(crate) fn named(&self, number: usize) -> String {
        match self.names[0].get(number) {
            Some(name) => name.clone(),
            None if self.kind == "Sound" => format!("second {number}"),
            None => format!("picture {number}"),
        }
    }

    /// The picture of an `Image` on a raster of this size, or else of its own; none where nobody has read the file.
    pub(crate) fn still(&self, size: Option<[u32; 2]>) -> Option<Arc<Placed>> {
        let onto = Onto {
            size: size.unwrap_or(self.size),
            fit: Fit::Contain,
        };
        let inside = self.inside.as_ref()?;
        inside.placed(inside.stands(0, onto, 1)?, onto)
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

    /// The number of the picture that stands where this one is asked for, as whoever has read the file says it
    /// ([`Inside::stands`]); where nobody has, each is there.
    pub(crate) fn stands(&self, number: usize, onto: Onto, every: u64) -> Option<usize> {
        match &self.inside {
            Some(inside) => inside.stands(number, onto, every),
            None => Some(number),
        }
    }

    /// The picture of this number, or a grey of this number where nobody has read the file.
    pub(crate) fn picture(&self, number: usize) -> Shown {
        match &self.inside {
            Some(inside) => {
                let now = inside.now().unwrap_or_else(|| Arc::clone(inside));
                Shown::Picture(now.first_number(number), now)
            }
            None => Shown::Grey(number, self.size),
        }
    }

    /// By what a line of a script names the picture of this number that is not there in time; none where that cannot
    /// be, as for an `Image`.
    pub(crate) fn names(&self, number: usize) -> Option<Named> {
        match self.kind {
            "Video" => Some(Named::Number(number)),
            "Images" => {
                let picture = self.pictures.iter().find(|of| of.1 == number)?;
                Some(Named::Name(picture.0.clone()))
            }
            _ => None,
        }
    }

    /// How large the picture of this number is.
    pub(crate) fn size_of(&self, number: usize) -> [u32; 2] {
        let inside = self.inside.as_ref();
        let size = inside.and_then(|inside| inside.size_of(number));
        size.unwrap_or(self.size)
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

    /// The sample at this time since its beginning, for an island with so many ticks in a second: of two samples the
    /// earlier one (FILE-07). None before the beginning and after the end (FILE-13), and where nobody has unpacked it.
    pub(crate) fn sample_at(&self, time: i128, loops: bool, rate: u32) -> Option<[f32; 2]> {
        let whole = self.duration;
        // Far fewer than 128 bits hold nearly every time, and with them this is much shorter.
        let place = match (loops, i64::try_from(time)) {
            (true, Ok(time)) => time.checked_rem_euclid(whole)?,
            (true, Err(_)) => time.checked_rem_euclid(whole.into())? as i64,
            (false, time) => time.ok().filter(|time| (0..whole).contains(time))?,
        };
        let sample = SECOND as i64 / i64::from(rate);
        let number = match sample * i64::from(rate) == SECOND as i64 {
            true => place / sample,
            false => (i128::from(place) * i128::from(rate) / SECOND) as i64,
        };
        let inside = self.inside.as_ref()?;
        let sample = inside.sample(number as u64, rate, loops)?;
        // A file can also hold what is no number.
        Some(sample.map(|side| if side.is_finite() { side } else { 0.0 }))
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

/// How finely the rate of a film is rounded.
const DECIMALS: i128 = 1_000_000_000;

/// A fraction whose denominator is a power of ten, as a number is written.
fn in_decimals([number, power]: [i64; 2]) -> String {
    let digits = power.ilog10() as usize;
    let (whole, part) = (number / power, number % power);
    let part = format!("{part:0digits$}");
    match part.trim_end_matches('0') {
        "" => format!("{whole}"),
        part => format!("{whole}.{part}"),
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

/// The files of a folder in the order of its pictures (FILE-33).
pub(crate) fn in_order(files: Vec<String>) -> Vec<String> {
    let composed: Vec<String> = files
        .iter()
        .map(|name| normal::composed(name).into())
        .collect();
    let mut files: Vec<(String, String)> = composed.into_iter().zip(files).collect();
    files.sort_by_cached_key(|(name, _)| (parts_of(name), name.clone()));
    files.into_iter().map(|(_, file)| file).collect()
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

    struct Whole {
        size: [u32; 2],
        texels: Vec<[f32; 4]>,
    }

    impl Picture for Whole {
        fn size(&self) -> [u32; 2] {
            self.size
        }

        fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
            let begin = (y * self.size[0]) as usize;
            texels.copy_from_slice(&self.texels[begin..begin + texels.len()]);
        }
    }

    /// A picture whose texels are all different.
    fn picture(width: u32, height: u32) -> Whole {
        let texel = |k: u32| [k as f32, 1.0, 2.0 * k as f32, 1.0];
        Whole {
            size: [width, height],
            texels: (0..width * height).map(texel).collect(),
        }
    }

    fn on(of: &Whole, size: [u32; 2], fit: Fit) -> [Vec<f32>; 4] {
        let channels = |threads| laid(of, Onto { size, fit }, threads);
        assert_eq!(channels(1), channels(3));
        channels(1).map(|channel| channel.into_iter().map(from_bits).collect())
    }

    /// FILE-39: a quarter turn clockwise brings the lower left texel to the upper left, and four of them change nothing.
    #[test]
    fn a_picture_is_turned_by_quarters() {
        let of = picture(3, 2);
        let onto = Onto {
            size: of.size,
            fit: Fit::Contain,
        };
        let numbers = |quarters: u8| {
            let placed = Placed::of(&of, onto, 1).turned(quarters);
            let [width, height] = placed.size;
            let row = |y| (0..width).map(|x| placed.texel(x, y)[0]).collect();
            (0..height).map(row).collect::<Vec<Vec<f32>>>()
        };
        assert_eq!(numbers(0), [[0.0, 1.0, 2.0], [3.0, 4.0, 5.0]]);
        assert_eq!(numbers(1), [[3.0, 0.0], [4.0, 1.0], [5.0, 2.0]]);
        assert_eq!(numbers(2), [[5.0, 4.0, 3.0], [2.0, 1.0, 0.0]]);
        assert_eq!(numbers(3), [[2.0, 5.0], [1.0, 4.0], [0.0, 3.0]]);
        assert_eq!(numbers(4), numbers(0));
    }

    /// The sample of this number is this number.
    #[derive(Debug)]
    struct Numbered;

    impl Inside for Numbered {
        fn sample(&self, number: u64, _rate: u32, _loops: bool) -> Option<[f32; 2]> {
            Some([number as f32; 2])
        }
    }

    /// FILE-07, FILE-13: the sample of a time is the last one that has begun by then, in a loop also for a time before
    /// the beginning and for one that 64 bits do not hold.
    #[test]
    fn a_sample_is_the_last_one_that_has_begun() {
        let of = Medium::sound(3_000_000_007, Arc::new(Numbered));
        let whole = i128::from(of.duration);
        for rate in [1, 11, 6_000, 44_100, 48_000, 7_000_001] {
            for time in [0, 1, 5_292_000, 5_291_999, whole - 1] {
                let number = time * i128::from(rate) / SECOND;
                let sample = Some([number as f32; 2]);
                for around in [0, 1, -1, 5, i128::from(i64::MAX), -(1 << 90)] {
                    let time = time + around * whole;
                    assert_eq!(of.sample_at(time, true, rate), sample);
                    let once = sample.filter(|_| around == 0);
                    assert_eq!(of.sample_at(time, false, rate), once);
                }
            }
        }
    }

    /// FILE-26: on a raster as large as it is, a picture is the same.
    #[test]
    fn a_picture_stays_on_a_raster_of_its_size() {
        let of = picture(5, 3);
        for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
            let channels = on(&of, of.size, fit);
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
            let of = Whole { size, texels };
            for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
                let channels = on(&of, target, fit);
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
            onto: Onto {
                size: [2, 1],
                fit: Fit::Contain,
            },
        };
        let mut pictures = Pictures::default();
        let raster = of(1).raster(false);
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

    /// FILE-28, FILE-29: `:fit` has three words, and each means something else.
    #[test]
    fn each_word_for_a_fit_means_another_one() {
        let of = picture(4, 2);
        let on = |word: &str| on(&of, [3, 3], Fit::of(word).expect("it is one of the three"));
        let [contain, cover, stretch] = [":contain", ":cover", ":stretch"].map(on);
        assert!(contain != cover && cover != stretch && stretch != contain);
        for word in ["", "contain", ":Contain", ":original", ":fill"] {
            assert_eq!(Fit::of(word), None, "{word}");
        }
    }

    /// FILE-06: which picture stands says whoever has read the file; in a rehearsal without the files, each stands where it
    /// is asked for.
    #[test]
    fn who_has_read_the_file_says_what_stands() {
        /// It is always so many pictures behind.
        #[derive(Debug)]
        struct Behind(usize);

        impl Inside for Behind {
            fn stands(&self, number: usize, _: Onto, _: u64) -> Option<usize> {
                number.checked_sub(self.0)
            }
        }

        let onto = Onto {
            size: [2, 2],
            fit: Fit::Contain,
        };
        let film = Medium::film([2, 2], [25, 1], 100, Arc::new(Behind(3))).expect("a film");
        let rehearsed = Medium::new("Video");
        for number in 0..9_usize {
            let behind = number.checked_sub(3);
            assert_eq!(film.stands(number, onto, 1), behind);
            assert_eq!(rehearsed.stands(number, onto, 1), Some(number));
            // Who says nothing of a size has all of them in the same.
            assert_eq!(film.size_of(number), [2, 2]);
        }
    }

    /// A picture that nobody can read is called as its file where each has one, and else by its number: each has another
    /// name, and a second of a sound is not called as a picture of a film.
    #[test]
    fn each_picture_has_a_name_of_its_own() {
        /// Everybody can read it.
        #[derive(Debug)]
        struct Read;

        impl Inside for Read {}

        let files = ["b.png", "a.png", "c.png"].map(str::to_string);
        let images = Medium::images(&files, &[], [2, 2], Arc::new(Read));
        let film = Medium::film([2, 2], [25, 1], 100, Arc::new(Read)).expect("a film");
        let sound = Medium::sound(1, Arc::new(Read));
        for (number, file) in files.iter().enumerate() {
            assert_eq!(images.named(number), *file);
        }
        for number in 0..9 {
            let names = [&film, &sound].map(|of| of.named(number));
            assert!(names.iter().all(|name| name.contains(&number.to_string())));
            assert_ne!(names[0], names[1]);
            assert_ne!(names, [&film, &sound].map(|of| of.named(number + 1)));
        }
    }
}
