//! The pictures of a film in H.264.

use std::collections::{BTreeSet, VecDeque};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

use fugator::medium::Picture;
use rust_h264::decoder::{ChromaFormat, Frame};
use rust_h264::nal::{parse_avcc, parse_avcc_config, parse_sps_info};
use rust_h264::threading::ThreadedDecoder;

use crate::colours::{Coded, Differences};
use crate::container::{Sample, Track, boxed, number};
use crate::film::{Shot, Unpack, Unpacked};

/// How long a packed picture may be.
const LONGEST: u32 = 1 << 28;

/// How many pictures behind the one that is asked for are unpacked at most before it has to come out.
const LATEST: usize = 100;
/// How many pictures of H.264 wait at most for one that is shown before them.
const WAITS: usize = 16;

/// What a file says of its pictures.
pub(crate) struct Stream {
    samples: Vec<Sample>,
    /// The samples in the order in which their pictures are shown, and for each sample its place in it.
    order: Vec<u32>,
    places: Vec<u32>,
    /// For each sample the first place among its own and those of all behind it.
    first: Vec<u32>,
    /// By how many places a picture may stand before one that is unpacked earlier.
    depth: usize,
    /// What is needed before the first picture (ISO/IEC 14496-15, 5.3.3).
    config: Vec<u8>,
    coded: Coded,
}

impl Stream {
    pub(crate) fn of(track: Track, order: Vec<u32>) -> Result<Stream, String> {
        let config = boxed(&track.described, b"avcC");
        let config = config.ok_or("it does not say how its pictures are packed")?;
        let coded = coded(&track.described, config)?;
        let mut places = vec![0; order.len()];
        for (place, &sample) in (0..).zip(&order) {
            places[sample as usize] = place;
        }
        let mut first = places.clone();
        for k in (1..first.len()).rev() {
            first[k - 1] = first[k - 1].min(first[k]);
        }
        Ok(Stream {
            depth: depth(&places),
            config: config.to_vec(),
            samples: track.samples,
            order,
            places,
            first,
            coded,
        })
    }

    /// The sample from which on the picture at this place can be unpacked.
    fn begin(&self, place: usize) -> usize {
        let sample = self.order[place] as usize;
        let is_one = |&k: &usize| self.samples[k].is_whole && self.places[k] as usize <= place;
        (0..=sample).rev().find(is_one).unwrap_or_default()
    }
}

/// How many pictures wait at most until one is unpacked that is shown before them: never more than [`WAITS`].
fn depth(places: &[u32]) -> usize {
    let mut waits = BTreeSet::new();
    let mut next = 0;
    let mut depth = 0;
    for &place in places {
        depth = depth.max(waits.range(place..).take(WAITS).count());
        waits.insert(place);
        while waits.remove(&next) {
            next += 1;
        }
    }
    depth
}

/// What the file says of its colours: the box for it comes first, then the stream itself.
fn coded(described: &[u8], config: &[u8]) -> Result<Coded, String> {
    if let Some(of) = boxed(described, b"colr")
        && let Some(b"nclx" | b"nclc") = of.get(..4)
        && let [Some(primaries), Some(transfer), Some(matrix)] = [4, 6, 8].map(|k| number(of, k, 2))
    {
        return Ok(Coded {
            primaries: primaries as u8,
            transfer: transfer as u8,
            matrix: matrix as u8,
            is_full: of.get(10).is_some_and(|byte| byte & 0x80 != 0),
        });
    }
    let config = parse_avcc_config(config).map_err(str::to_string)?;
    let info = config.sps_nals.first().map(parse_sps_info);
    let info = info.transpose().map_err(|problem| problem.to_string())?;
    Ok(info.map_or(
        Coded {
            primaries: 2,
            transfer: 2,
            matrix: 2,
            is_full: false,
        },
        |info| Coded {
            primaries: info.primaries,
            transfer: info.transfer,
            matrix: info.matrix,
            is_full: info.full_range,
        },
    ))
}

/// Unpacks the pictures of such a film.
pub(crate) struct H264 {
    stream: Arc<Stream>,
    file: File,
    threads: usize,
    decoder: Option<ThreadedDecoder>,
    /// The sample that is unpacked next, and the place of the picture that comes out next.
    sample: usize,
    place: usize,
    /// Pictures that came out together with the last one.
    out: VecDeque<Frame>,
    /// A sample that cannot be unpacked, and the one from which on it was tried.
    broken: Option<(usize, usize, String)>,
}

impl H264 {
    pub(crate) fn new(stream: Arc<Stream>, file: File, threads: usize) -> H264 {
        H264 {
            stream,
            file,
            threads,
            decoder: None,
            sample: 0,
            place: 0,
            out: VecDeque::new(),
            broken: None,
        }
    }

    /// Goes on with the picture of this sample, before which nothing is needed.
    fn begins(&mut self, sample: usize) -> Result<(), String> {
        let mut decoder = ThreadedDecoder::with_max_depth(self.threads, self.stream.depth);
        let config = parse_avcc_config(&self.stream.config).map_err(str::to_string)?;
        for nal in config.sps_nals.iter().chain(&config.pps_nals) {
            decoder
                .decode_nal(nal)
                .map_err(|problem| problem.to_string())?;
        }
        self.decoder = Some(decoder);
        self.out.clear();
        self.sample = sample;
        self.place = self.stream.first[sample] as usize;
        Ok(())
    }

    /// Unpacks the next sample, or gives out what is left behind the last one.
    fn goes_on(&mut self) -> Result<(), String> {
        let decoder = self.decoder.as_mut().ok_or("nothing is unpacked")?;
        let Some(sample) = self.stream.samples.get(self.sample) else {
            self.out.extend(decoder.flush());
            self.decoder = None;
            return Ok(());
        };
        if sample.length > LONGEST {
            return Err("a picture is too long".to_string());
        }
        let mut packed = vec![0; sample.length as usize];
        let read = self.file.seek(SeekFrom::Start(sample.at));
        let read = read.and_then(|_| self.file.read_exact(&mut packed));
        read.map_err(|_| "the file breaks off".to_string())?;
        // It says how many bytes each of its lengths has.
        let length = self
            .stream
            .config
            .get(4)
            .map_or(4, |byte| usize::from(byte & 3) + 1);
        for nal in parse_avcc(&packed, length) {
            let frames = decoder
                .decode_nal(&nal)
                .map_err(|problem| problem.to_string())?;
            self.out.extend(frames);
        }
        self.sample += 1;
        Ok(())
    }
}

impl Unpack for H264 {
    fn unpack(&mut self, place: usize, is_wanted: &dyn Fn(usize) -> bool) -> Unpacked {
        let begin = self.stream.begin(place);
        let sample = self.stream.order[place] as usize;
        if let Some((from, broken, why)) = &self.broken
            && *from == begin
            && *broken <= sample
        {
            return Err(why.clone());
        }
        // It comes out of what is unpacked already, or a picture before it does.
        let comes = self.place <= place && begin < self.sample;
        if !comes || self.decoder.is_none() && place >= self.place + self.out.len() {
            self.begins(begin)?;
        }
        loop {
            while let Some(frame) = self.out.pop_front() {
                self.place += 1;
                if self.place == place + 1 {
                    return Ok(Some(Shot::Whole(Box::new(Planes::of(
                        frame,
                        self.stream.coded,
                    )?))));
                }
            }
            if !is_wanted(self.place) {
                return Ok(None);
            }
            let is_late = self.sample > sample + LATEST;
            let went = match is_late || self.decoder.is_none() {
                true => Err("the film has fewer pictures than it says".to_string()),
                false => self.goes_on(),
            };
            if let Err(why) = went {
                self.broken = Some((begin, self.sample.min(sample), why.clone()));
                self.decoder = None;
                self.out.clear();
                return Err(why);
            }
        }
    }
}

/// A picture as a brightness for each texel, and two differences of colour for each two or four of them.
pub(crate) struct Planes {
    frame: Frame,
    of: Differences,
}

impl Planes {
    pub(crate) fn of(frame: Frame, coded: Coded) -> Result<Planes, String> {
        let of = Differences::of(coded, frame.bit_depth, frame.height)?;
        Ok(Planes { frame, of })
    }

    /// The numbers of a row of a plane that is so wide.
    fn numbers(&self, plane: &[u8], y: usize, width: usize, out: &mut Vec<f32>) {
        out.clear();
        match self.frame.bytes_per_sample() {
            1 => out.extend(plane[y * width..][..width].iter().map(|&x| f32::from(x))),
            _ => {
                let row = &plane[2 * y * width..][..2 * width];
                let row = row.as_chunks::<2>().0;
                out.extend(row.iter().map(|&x| f32::from(u16::from_le_bytes(x))));
            }
        }
    }
}

impl Picture for Planes {
    fn size(&self) -> [u32; 2] {
        [self.frame.width, self.frame.height]
    }

    fn row(&self, y: u32, texels: &mut [[f32; 4]]) {
        let frame = &self.frame;
        let y = y as usize;
        let mut brightness = Vec::new();
        self.numbers(&frame.y, y, frame.width as usize, &mut brightness);
        let [width, height] = [frame.chroma_width(), frame.chroma_height()].map(|x| x as usize);
        // A row of differences stands between two rows of texels, and what lies between two of them is mixed.
        let (near, far) = match frame.chroma_format {
            ChromaFormat::Yuv420 if y.is_multiple_of(2) => (y / 2, (y / 2).saturating_sub(1)),
            ChromaFormat::Yuv420 => (y / 2, y / 2 + 1),
            _ => (y, y),
        };
        let [near, far] = [near, far].map(|row| row.min(height - 1));
        let mut other = Vec::new();
        let [blue, red] = [&frame.u, &frame.v].map(|plane| {
            let mut row = Vec::new();
            self.numbers(plane, near, width, &mut row);
            self.numbers(plane, far, width, &mut other);
            for (x, other) in row.iter_mut().zip(&other) {
                *x = 0.75 * *x + 0.25 * other;
            }
            // The last one stands for the texels behind it.
            row.extend_from_within(width - 1..);
            row.extend_from_within(width - 1..);
            row
        });
        // Each stands at every second texel, and what lies between two of them is their mean.
        for (x, (texel, brightness)) in texels.iter_mut().zip(brightness).enumerate() {
            let k = x / 2;
            let [blue, red] = match x % 2 {
                0 => [blue[k], red[k]],
                _ => [&blue, &red].map(|row| 0.5 * (row[k] + row[k + 1])),
            };
            *texel = self.of.linear(brightness, blue, red);
        }
    }
}
