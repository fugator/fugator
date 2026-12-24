//! What an MP4 and a QuickTime file (MOV) say of what stands in them: boxes in boxes (ISO/IEC 14496-12, and the
//! QuickTime File Format). Of the pictures it says where each lies and when it is shown; of the sound, only when it
//! begins, as whoever unpacks it reads the rest.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

/// How long the part may be that says where everything lies.
const LONGEST: u64 = 1 << 28;
/// How many pictures a film has at most: some 40 hours with 120 of them in a second.
const MOST: usize = 1 << 24;

/// What a file says of itself.
#[derive(Debug, Default)]
pub(crate) struct Container {
    pub(crate) pictures: Option<Track>,
    /// When its sound begins.
    pub(crate) sound: Option<Cut>,
}

/// The pictures of a film.
#[derive(Debug)]
pub(crate) struct Track {
    /// How they are packed: four letters.
    pub(crate) packed: [u8; 4],
    /// How wide and how high they are.
    pub(crate) size: [u32; 2],
    /// What the file says of how they are packed: boxes.
    pub(crate) described: Vec<u8>,
    /// How many units of its time a second has.
    pub(crate) scale: u32,
    /// By how many quarters they are to be turned clockwise.
    pub(crate) quarters: u8,
    /// In the order in which they are unpacked.
    pub(crate) samples: Vec<Sample>,
    pub(crate) cut: Cut,
}

/// A picture as it lies in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sample {
    pub(crate) at: u64,
    pub(crate) length: u32,
    /// When it is shown, in units of its time, and how long.
    pub(crate) shown: i64,
    pub(crate) lasts: u32,
    /// Whether it is unpacked without one before it.
    pub(crate) is_whole: bool,
}

/// Which part of a track is played, in seconds: nothing for so long, and then what stands there from `from` on, for so
/// long, or to its end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Cut {
    pub(crate) waits: f64,
    pub(crate) from: f64,
    pub(crate) lasts: Option<f64>,
}

/// What is broken in a file.
const BROKEN: &str = "what the file says of itself is broken";

impl Container {
    /// Reads what a file says of itself.
    pub(crate) fn of(file: &mut File) -> Result<Container, String> {
        let movie = movie(file)?;
        let whole = file
            .metadata()
            .map_err(|problem| problem.to_string())?
            .len();
        let mut container = Container::default();
        let scale = boxed(&movie, b"mvhd")
            .and_then(|header| scale_of(header, 12, 20))
            .ok_or(BROKEN)?;
        for (name, track) in boxes(&movie) {
            if name != *b"trak" {
                continue;
            }
            let of = |path: &[&[u8; 4]]| path.iter().try_fold(track, |of, name| boxed(of, name));
            let kind = of(&[b"mdia", b"hdlr"]).and_then(|handler| handler.get(8..12));
            let media = of(&[b"mdia", b"mdhd"]).and_then(|header| scale_of(header, 12, 20));
            match kind {
                Some(b"vide") if container.pictures.is_none() => {
                    let cut = cut(of(&[b"edts", b"elst"]), scale, media.ok_or(BROKEN)?)?;
                    let table = of(&[b"mdia", b"minf", b"stbl"]).ok_or(BROKEN)?;
                    let header = of(&[b"tkhd"]).ok_or(BROKEN)?;
                    container.pictures = Some(Track {
                        cut,
                        ..track_of(table, media.ok_or(BROKEN)?, header, whole)?
                    });
                }
                Some(b"soun") if container.sound.is_none() => {
                    let cut = cut(of(&[b"edts", b"elst"]), scale, media.ok_or(BROKEN)?)?;
                    container.sound = Some(cut);
                }
                _ => {}
            }
        }
        let is_in_parts = boxed(&movie, b"mvex").is_some();
        let has_none = |track: &Track| track.samples.is_empty();
        if is_in_parts && container.pictures.as_ref().is_none_or(has_none) {
            return Err("it is written in fragments, which is not read".to_string());
        }
        Ok(container)
    }
}

/// The box that says where everything lies, which stands at the begin or at the end of a file.
fn movie(file: &mut File) -> Result<Vec<u8>, String> {
    let says = |problem: std::io::Error| problem.to_string();
    let end = file.seek(SeekFrom::End(0)).map_err(says)?;
    let mut at = 0;
    while at + 8 <= end {
        file.seek(SeekFrom::Start(at)).map_err(says)?;
        let mut head = [0; 16];
        let count = 16.min((end - at) as usize);
        file.read_exact(&mut head[..count]).map_err(says)?;
        let name = &head[4..8];
        if at == 0
            && !matches!(
                name,
                b"ftyp" | b"moov" | b"mdat" | b"wide" | b"free" | b"skip"
            )
        {
            break;
        }
        let (length, begins) = match number(&head, 0, 4) {
            Some(1) => (number(&head, 8, 8).unwrap_or_default(), 16),
            Some(0) => (end - at, 8),
            length => (length.unwrap_or_default(), 8),
        };
        if length < begins || length > end - at {
            return Err("the file breaks off".to_string());
        }
        if name == b"moov" {
            if length > LONGEST {
                return Err(BROKEN.to_string());
            }
            file.seek(SeekFrom::Start(at + begins)).map_err(says)?;
            let mut movie = vec![0; (length - begins) as usize];
            file.read_exact(&mut movie).map_err(says)?;
            return Ok(movie);
        }
        at += length;
    }
    match at {
        0 => Err("it is no MP4 and no MOV".to_string()),
        // Whoever records writes this part at the end.
        _ => Err("the file breaks off".to_string()),
    }
}

/// The boxes that stand one behind the other, each with its name and its content. What is broken ends them.
pub(crate) fn boxes(of: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    let mut rest = of;
    std::iter::from_fn(move || {
        let name = rest.get(4..8)?.try_into().ok()?;
        let (length, begins) = match number(rest, 0, 4)? {
            1 => (number(rest, 8, 8)?, 16),
            0 => (rest.len() as u64, 8),
            length => (length, 8),
        };
        let length = usize::try_from(length).ok()?;
        let content = rest.get(begins..length)?;
        rest = &rest[length..];
        Some((name, content))
    })
}

/// The content of the first box of this name.
pub(crate) fn boxed<'b>(of: &'b [u8], name: &[u8; 4]) -> Option<&'b [u8]> {
    boxes(of).find(|of| of.0 == *name).map(|of| of.1)
}

/// The number of so many bytes at this place, the largest first.
pub(crate) fn number(of: &[u8], at: usize, bytes: usize) -> Option<u64> {
    let of = of.get(at..at.checked_add(bytes)?)?;
    Some(of.iter().fold(0, |sum, &byte| sum << 8 | u64::from(byte)))
}

/// The same as a number that may be negative.
fn signed(of: &[u8], at: usize, bytes: usize) -> Option<i64> {
    let empty = 64 - 8 * bytes as u32;
    Some((number(of, at, bytes)? << empty).cast_signed() >> empty)
}

/// How many units a second has: at the first place in a box of version 0, at the other in one of version 1.
fn scale_of(header: &[u8], short: usize, long: usize) -> Option<u32> {
    let at = if header.first() == Some(&1) {
        long
    } else {
        short
    };
    let scale = number(header, at, 4)?;
    u32::try_from(scale).ok().filter(|&scale| scale > 0)
}

/// The rows of a table, each of so many numbers of four bytes.
fn rows<const N: usize>(table: &[u8]) -> Option<impl Iterator<Item = [u32; N]>> {
    let count = usize::try_from(number(table, 4, 4)?).ok()?;
    let rows = table.get(8..)?.get(..count.checked_mul(4 * N)?)?;
    let row = |row: &[u8]| {
        let number = |k: usize| number(row, 4 * k, 4).unwrap_or_default() as u32;
        std::array::from_fn(number)
    };
    Some(rows.chunks_exact(4 * N).map(row))
}

/// Which part of a track is played, as its list of edits says it.
fn cut(edits: Option<&[u8]>, movie: u32, media: u32) -> Result<Cut, String> {
    let Some(edits) = edits else {
        return Ok(Cut::default());
    };
    let is_long = edits.first() == Some(&1);
    let (width, row) = if is_long { (8, 20) } else { (4, 12) };
    let count = number(edits, 4, 4).ok_or(BROKEN)?;
    let mut cut: Option<Cut> = None;
    let mut waits = 0.0;
    for k in 0..count as usize {
        let at = k.checked_mul(row).ok_or(BROKEN)? + 8;
        let lasts = number(edits, at, width).ok_or(BROKEN)? as f64 / f64::from(movie);
        let from = signed(edits, at + width, width).ok_or(BROKEN)?;
        match &mut cut {
            // Nothing is shown.
            None if from < 0 => waits += lasts,
            None => {
                cut = Some(Cut {
                    waits,
                    from: from as f64 / f64::from(media),
                    // One that lasts for no time goes on to the end.
                    lasts: Some(lasts).filter(|&lasts| lasts > 0.0),
                });
            }
            Some(before) => {
                let from = from as f64 / f64::from(media);
                let end = before.lasts.map(|lasts| before.from + lasts);
                // A part that goes on where the one before it ends makes one part with it.
                match (&mut before.lasts, end) {
                    (Some(whole), Some(end)) if (from - end).abs() < 0.002 => *whole += lasts,
                    _ => {
                        let problem = "it is put together from several parts of a film";
                        return Err(format!("{problem}, which is not read"));
                    }
                }
            }
        }
    }
    Ok(cut.unwrap_or_default())
}

/// The pictures of a track in a file that is so long.
fn track_of(table: &[u8], scale: u32, header: &[u8], whole: u64) -> Result<Track, String> {
    let of = |name: &[u8; 4]| boxed(table, name);
    let (packed, described) = of(b"stsd")
        .and_then(|table| boxes(table.get(8..)?).next())
        .ok_or(BROKEN)?;
    let samples = samples(table, whole)?;
    let side = |at| number(described, at, 2).unwrap_or_default() as u32;
    Ok(Track {
        packed,
        size: [side(24), side(26)],
        // Behind what every kind of picture says stand the boxes of this one.
        described: described.get(78..).unwrap_or_default().to_vec(),
        scale,
        quarters: quarters(header).unwrap_or_default(),
        samples,
        cut: Cut::default(),
    })
}

/// By how many quarters a track is turned clockwise: its matrix says where the right and the lower edge go.
fn quarters(header: &[u8]) -> Option<u8> {
    let at = if header.first() == Some(&1) { 52 } else { 40 };
    let part = |k: usize| signed(header, at + 4 * k, 4).map(i64::signum);
    Some(match [part(0)?, part(1)?, part(3)?, part(4)?] {
        [0, 1, -1, 0] => 1,
        [-1, 0, 0, -1] => 2,
        [0, -1, 1, 0] => 3,
        _ => 0,
    })
}

/// Where each picture lies and when it is shown.
fn samples(table: &[u8], whole: u64) -> Result<Vec<Sample>, String> {
    let of = |name: &[u8; 4]| boxed(table, name).ok_or(BROKEN);
    let places = places(table).ok_or(BROKEN)?;
    let mut samples = lying(of(b"stsz")?, whole, places, of(b"stsc")?)?;
    // When each is unpacked, which is also when it is shown, but for those that say how much later.
    let mut all = samples.iter_mut();
    let mut now = 0i64;
    for [count, lasts] in rows::<2>(of(b"stts")?).ok_or(BROKEN)? {
        for sample in all.by_ref().take(count as usize) {
            (sample.shown, sample.lasts) = (now, lasts);
            now += i64::from(lasts);
        }
    }
    if let Some(later) = boxed(table, b"ctts").and_then(rows::<2>) {
        let mut all = samples.iter_mut();
        for [count, later] in later {
            for sample in all.by_ref().take(count as usize) {
                sample.shown += i64::from(later.cast_signed());
            }
        }
    }
    match boxed(table, b"stss").and_then(rows::<1>) {
        // Without a list of them, each stands for itself.
        None => samples.iter_mut().for_each(|sample| sample.is_whole = true),
        Some(whole) => {
            // The first one always does.
            for number in std::iter::once(1).chain(whole.map(|[number]| number as usize)) {
                if let Some(sample) = samples.get_mut(number.wrapping_sub(1)) {
                    sample.is_whole = true;
                }
            }
        }
    }
    Ok(samples)
}

/// Where the chunks lie in which the pictures stand.
fn places(table: &[u8]) -> Option<Vec<u64>> {
    if let Some(places) = boxed(table, b"stco") {
        return Some(rows::<1>(places)?.map(|[at]| u64::from(at)).collect());
    }
    let long = |[high, low]: [u32; 2]| u64::from(high) << 32 | u64::from(low);
    Some(rows::<2>(boxed(table, b"co64")?)?.map(long).collect())
}

/// Where each picture lies: in each chunk one behind the other. `lengths` says how long each is, `runs` how many stand in
/// a chunk, from which one on.
fn lying(lengths: &[u8], whole: u64, places: Vec<u64>, runs: &[u8]) -> Result<Vec<Sample>, String> {
    let same = number(lengths, 4, 4).ok_or(BROKEN)? as u32;
    let count = number(lengths, 8, 4).ok_or(BROKEN)? as usize;
    if count > MOST {
        return Err("it has more pictures than are counted".to_string());
    }
    if u64::from(same) * count as u64 > whole {
        return Err(BROKEN.to_string());
    }
    let mut samples = Vec::new();
    let runs: Vec<[u32; 3]> = rows::<3>(runs).ok_or(BROKEN)?.collect();
    for (k, &[first, in_each, described]) in runs.iter().enumerate() {
        if described != 1 {
            return Err("its pictures are packed in several ways, which is not read".to_string());
        }
        let end = runs
            .get(k + 1)
            .map_or(places.len(), |next| next[0].saturating_sub(1) as usize);
        let first = (first as usize).checked_sub(1).ok_or(BROKEN)?;
        for &place in places.get(first..end).ok_or(BROKEN)? {
            let mut at = place;
            let left = count - samples.len();
            for _ in 0..left.min(in_each as usize) {
                let length = match same {
                    0 => number(lengths, 12 + 4 * samples.len(), 4).ok_or(BROKEN)? as u32,
                    same => same,
                };
                samples.push(Sample {
                    at,
                    length,
                    shown: 0,
                    lasts: 0,
                    is_whole: false,
                });
                at = at.saturating_add(u64::from(length));
            }
        }
    }
    match samples.len() == count {
        true => Ok(samples),
        false => Err(BROKEN.to_string()),
    }
}
