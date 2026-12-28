//! What stands in a `Sound`, and beside the pictures of a film: samples, unpacked in blocks beside the ticks, a little
//! ahead of what is heard.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use fugator::media::{Lies, Opened, Opening, SECOND};
use fugator::medium::{Inside, Medium};
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions, well_known};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::packet::Packet;
use symphonia::core::units::{TimeBase, Timestamp};

use crate::container::{Container, Cut};
use crate::places::Places;
use crate::{guarded, locked};

/// How many samples of each channel are unpacked at once.
pub(crate) const BLOCK: usize = 1 << 14;
/// How many blocks of a sound are kept: about half a minute. The first ones always are, so that it begins at once.
const KEPT: usize = 96;
const FIRST: u64 = 2;
/// At how many places of a sound it is unpacked at once without looking for them anew.
const HEADS: usize = 4;
/// From how far before a place on it is unpacked, as what comes before has a part in what stands there.
const BEFORE: i64 = 20_000;
/// How far behind the end of what was unpacked last one goes on without looking for the place.
const NEAR: i64 = 1 << 17;
/// How many packets may lack something that stood before the place where it begins.
const FEW: u32 = 10;
/// After how long without work the thread that unpacks ends.
const IDLE: Duration = Duration::from_secs(1);

/// Samples that follow each other, for the left and the right.
pub(crate) type Block = Box<[[f32; 2]]>;

/// A sound that is open.
pub(crate) struct Sound {
    file: Arc<dyn Lies>,
    pub(crate) shape: Shape,
    state: Mutex<State>,
    wakes: Condvar,
}

/// What does not change while it is open.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    /// How many samples it has in a second.
    pub(crate) rate: u32,
    /// How many it has in all.
    pub(crate) count: u64,
    /// Whether it has one channel, not two.
    pub(crate) is_mono: bool,
    /// Which one of the file is the first.
    from: i64,
}

#[derive(Default)]
struct State {
    /// Each with a number that says when it was needed last.
    blocks: HashMap<u64, (Arc<Block>, u64)>,
    needed: u64,
    /// Those that are to be unpacked next.
    wanted: VecDeque<u64>,
    /// What unpacks it, as long as no thread does.
    heads: Vec<Unpacks>,
    is_at_work: bool,
    /// Blocks that no one can unpack, and those of them that no one was told of.
    broken: Vec<u64>,
    untold: Vec<(u64, String)>,
}

impl fmt::Debug for Sound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut f = f.debug_struct("Sound");
        let f = f.field("file", &self.file).field("shape", &self.shape);
        f.finish_non_exhaustive()
    }
}

/// Reads a `Sound`.
pub(crate) fn sound(of: &Opening<'_>) -> Result<Opened, String> {
    let cut = match is_boxes(&**of.lies)? {
        true => Container::of(&mut opened(&**of.lies)?)?
            .sound
            .ok_or("it has no sound")?,
        false => Cut::default(),
    };
    let sound = Sound::of(of.lies, cut)?;
    let Shape { rate, count, .. } = sound.shape;
    let lasts = i128::from(count) * SECOND / i128::from(rate);
    let lasts = i64::try_from(lasts).map_err(|_| "it is too long")?;
    Ok(Opened {
        medium: Medium::sound(lasts, Arc::new(Heard(Places::of(sound, count as f64)))),
        unreadable: Vec::new(),
    })
}

fn opened(lies: &dyn Lies) -> Result<File, String> {
    lies.opens(None).map_err(|problem| problem.to_string())
}

/// Whether a file is made of boxes, as an MP4 is.
fn is_boxes(lies: &dyn Lies) -> Result<bool, String> {
    let mut file = opened(lies)?;
    let mut head = [0; 8];
    if file.read_exact(&mut head).is_err() {
        return Err("it is no sound".to_string());
    }
    let first = [b"ftyp", b"moov", b"mdat", b"wide", b"free", b"skip"];
    Ok(first.iter().any(|name| head[4..] == **name))
}

/// What a `Sound` has inside.
#[derive(Debug)]
pub(crate) struct Heard(pub(crate) Places);

impl Inside for Heard {
    fn sample(&self, number: u64, rate: u32, loops: bool) -> Option<[f32; 2]> {
        self.0.sample(number, rate, loops)
    }

    fn ticks(&self) {
        self.0.ticks();
    }

    fn unreadable(&self) -> Vec<(usize, String)> {
        let untold = self.0.sound.untold();
        untold.map(|(at, why)| (at as usize, why)).collect()
    }
}

impl Sound {
    /// Reads the sound of a file, of which this part is heard. Its begin is unpacked then.
    pub(crate) fn of(lies: &Arc<dyn Lies>, cut: Cut) -> Result<Arc<Sound>, String> {
        guarded(|| {
            let mut unpacks = Unpacks::of(&**lies)?;
            let rate = f64::from(unpacks.rate);
            let whole = unpacks.count(&**lies)?;
            let from = ((cut.from - cut.waits) * rate).round() as i64;
            let to = cut.lasts.map(|lasts| (cut.waits + lasts) * rate);
            let to = to.map_or(i64::MAX, |to| to.round() as i64);
            let count = to.min(whole.saturating_sub(from));
            let count = u64::try_from(count).ok().filter(|&count| count > 0);
            let shape = Shape {
                rate: unpacks.rate,
                count: count.ok_or("it is empty")?,
                is_mono: unpacks.is_mono,
                from,
            };
            let mut state = State::default();
            for block in (0..FIRST).take_while(|&block| block < shape.blocks()) {
                let (unpacked, problem) = unpacks.block(&shape, block)?;
                state.blocks.insert(block, (Arc::new(unpacked), 0));
                state.untold.extend(problem.map(|problem| (block, problem)));
            }
            state.heads.push(unpacks);
            Ok(Arc::new(Sound {
                file: Arc::clone(lies),
                shape,
                state: Mutex::new(state),
                wakes: Condvar::new(),
            }))
        })
    }

    /// Has a block unpacked, if it is not, as it is needed soon. The one that is wanted first comes first.
    pub(crate) fn wants(self: &Arc<Sound>, block: u64) {
        if block >= self.shape.blocks() {
            return;
        }
        let mut state = locked(&self.state);
        state.needed += 1;
        let needed = state.needed;
        if let Some(of) = state.blocks.get_mut(&block) {
            of.1 = needed;
            return;
        }
        if state.wanted.contains(&block) || state.broken.contains(&block) {
            return;
        }
        state.wanted.push_back(block);
        if !std::mem::replace(&mut state.is_at_work, true) {
            let sound = Arc::clone(self);
            std::thread::spawn(move || sound.works());
        }
        drop(state);
        self.wakes.notify_one();
    }

    /// A block, if it is unpacked.
    pub(crate) fn block(&self, block: u64) -> Option<Arc<Block>> {
        let state = locked(&self.state);
        state.blocks.get(&block).map(|of| Arc::clone(&of.0))
    }

    /// At which seconds it is broken, each with the reason: once.
    pub(crate) fn untold(&self) -> impl Iterator<Item = (u64, String)> {
        let untold = std::mem::take(&mut locked(&self.state).untold);
        let rate = u64::from(self.shape.rate);
        let second = move |block: u64| block * BLOCK as u64 / rate;
        untold.into_iter().map(move |(at, why)| (second(at), why))
    }

    /// Unpacks what is wanted until nothing is.
    fn works(&self) {
        let mut state = locked(&self.state);
        let mut heads = std::mem::take(&mut state.heads);
        loop {
            let Some(&block) = state.wanted.front() else {
                let waited = self.wakes.wait_timeout(state, IDLE);
                let (now, waited) = waited.unwrap_or_else(PoisonError::into_inner);
                state = now;
                if waited.timed_out() && state.wanted.is_empty() {
                    // The place where it goes on is as good as any.
                    heads.truncate(1);
                    state.heads = heads;
                    state.is_at_work = false;
                    return;
                }
                continue;
            };
            drop(state);
            let unpacked = guarded(|| self.unpacked(&mut heads, block));
            state = locked(&self.state);
            state.wanted.pop_front();
            let problem = match unpacked {
                Ok((unpacked, problem)) => {
                    let needed = state.needed;
                    state.blocks.insert(block, (Arc::new(unpacked), needed));
                    state.forgets();
                    problem
                }
                Err(problem) => Some(problem),
            };
            if let Some(problem) = problem {
                // Those behind a broken one mostly fail with it, and it is told once.
                if !state.broken.contains(&block.wrapping_sub(1)) {
                    state.untold.push((block, problem));
                }
                state.broken.push(block);
            }
        }
    }

    fn unpacked(
        &self,
        heads: &mut Vec<Unpacks>,
        block: u64,
    ) -> Result<(Block, Option<String>), String> {
        let from = self.shape.first_of(block);
        let here = heads.iter().position(|head| head.goes_on_at(from));
        let mut head = match here {
            Some(here) => heads.remove(here),
            None if heads.len() < HEADS => Unpacks::of(&*self.file)?,
            None => heads.remove(HEADS - 1),
        };
        // One that fails is not used again.
        let unpacked = head.block(&self.shape, block)?;
        heads.insert(0, head);
        Ok(unpacked)
    }
}

impl State {
    /// Drops what was not needed for the longest time.
    fn forgets(&mut self) {
        while self.blocks.len() > KEPT {
            let old = self.blocks.iter().filter(|of| *of.0 >= FIRST);
            let Some(oldest) = old.min_by_key(|of| of.1.1).map(|of| *of.0) else {
                return;
            };
            self.blocks.remove(&oldest);
        }
    }
}

impl Shape {
    fn blocks(&self) -> u64 {
        self.count.div_ceil(BLOCK as u64)
    }

    /// Which sample of the file is the first of a block.
    fn first_of(&self, block: u64) -> i64 {
        self.from + (block * BLOCK as u64) as i64
    }
}

/// Unpacks samples from a place on.
struct Unpacks {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    base: TimeBase,
    rate: u32,
    is_mono: bool,
    /// Samples of the file that follow each other, and which one is the first.
    held: VecDeque<[f32; 2]>,
    first: i64,
    /// Those of one packet.
    packet: Vec<f32>,
    /// How many packets it has unpacked since it was there.
    since: u32,
}

impl Unpacks {
    fn of(lies: &dyn Lies) -> Result<Unpacks, String> {
        let file = opened(lies)?;
        let stream = MediaSourceStream::new(Box::new(file), Default::default());
        let (format, options) = (FormatOptions::default(), MetadataOptions::default());
        let probe = symphonia::default::get_probe();
        let format = probe
            .probe(&Hint::new(), stream, format, options)
            .map_err(|problem| match problem {
                Error::Unsupported(what) if !what.starts_with("core") => said(&problem),
                Error::DecodeError(_) => said(&problem),
                _ => "it is no sound that is read".to_string(),
            })?;
        let track = format.first_track(TrackType::Audio);
        let track = track.ok_or("it has no sound")?;
        let params = track.codec_params.as_ref().and_then(|of| of.audio());
        const OTHER: &str = "it is packed in a way that is not read";
        let params = params.ok_or(OTHER)?;
        let options = AudioDecoderOptions::default().gapless(false);
        let decoder = symphonia::default::get_codecs().make_audio_decoder(params, &options);
        let decoder = decoder.map_err(|problem| match problem {
            Error::Unsupported(_) => OTHER.to_string(),
            problem => said(&problem),
        })?;
        let rate = params.sample_rate.unwrap_or_default();
        let base = track.time_base;
        let base = base.or_else(|| TimeBase::try_from_recip(rate));
        let mut unpacks = Unpacks {
            track: track.id,
            base: base.ok_or("it does not say its rate")?,
            format,
            decoder,
            rate,
            is_mono: false,
            held: VecDeque::new(),
            first: 0,
            packet: Vec::new(),
            since: 0,
        };
        // Only what is unpacked says for sure how it is made.
        while unpacks.held.is_empty() {
            if !unpacks.goes_on()? {
                return Err("it is empty".to_string());
            }
        }
        Ok(unpacks)
    }

    /// How many samples the file has.
    fn count(&mut self, lies: &dyn Lies) -> Result<i64, String> {
        let tracks = self.format.tracks();
        let track = tracks.iter().find(|track| track.id == self.track);
        let track = track.ok_or("it has no sound")?;
        let params = track.codec_params.as_ref().and_then(|of| of.audio());
        let params = params.ok_or("it has no sound")?;
        // An MP3 and a bare stream of AAC only guess how long they are, unless whoever packed it left a note.
        let guesses = matches!(
            params.codec,
            well_known::CODEC_ID_MP3 | well_known::CODEC_ID_AAC
        ) && track.delay.is_none()
            && !is_boxes(lies)?;
        if let Some(count) = track.duration.filter(|_| !guesses) {
            let count = self.sample_at(i64::try_from(count.get()).unwrap_or(i64::MAX));
            // One that was written into a pipe does not know its length.
            let bits = params.bits_per_coded_sample.zip(params.channels.as_ref());
            let bits = bits.map(|(bits, channels)| u64::from(bits) * channels.count() as u64);
            let longest = match bits.filter(|&bits| bits > 0 && track.num_frames.is_some()) {
                Some(bits) if is_plain(params.codec) => {
                    let bytes = opened(lies)?.metadata().map_or(u64::MAX / 8, |of| of.len());
                    i64::try_from(bytes * 8 / bits).unwrap_or(i64::MAX)
                }
                _ => i64::MAX,
            };
            return Ok(count.min(longest));
        }
        let mut end = self.first + self.held.len() as i64;
        while let Some(packet) = self.packet()? {
            let behind = packet.pts.get() + packet.dur.get() as i64;
            end = end.max(self.sample_at(behind));
        }
        self.goes_to(0)?;
        Ok(end)
    }

    /// Which sample lies at a time of the file.
    fn sample_at(&self, time: i64) -> i64 {
        let (number, of) = (self.base.numer.get(), self.base.denom.get());
        let samples = i128::from(time) * i128::from(number) * i128::from(self.rate);
        let of = i128::from(of);
        i64::try_from((2 * samples + of).div_euclid(2 * of)).unwrap_or(i64::MAX)
    }

    fn goes_on_at(&self, sample: i64) -> bool {
        let behind = self.first + self.held.len() as i64;
        (self.first..behind + NEAR).contains(&sample)
    }

    /// Looks for a place somewhat before this sample.
    fn goes_to(&mut self, sample: i64) -> Result<(), String> {
        let before = (sample - BEFORE).max(0);
        let time = i128::from(before) * i128::from(self.base.denom.get())
            / (i128::from(self.base.numer.get()) * i128::from(self.rate));
        let to = SeekTo::Timestamp {
            ts: Timestamp::new(time as i64),
            track_id: self.track,
        };
        if let Err(problem) = self.format.seek(SeekMode::Accurate, to) {
            // An MP3 that guesses its length does not go to what lies beyond that, but finds it from its begin on.
            let ts = Timestamp::new(0);
            let to = SeekTo::Timestamp {
                ts,
                track_id: self.track,
            };
            let begin = self.format.seek(SeekMode::Accurate, to);
            begin.map_err(|_| said(&problem))?;
            while let Some(packet) = self.packet()? {
                if packet.pts.get() >= time as i64 {
                    break;
                }
            }
        }
        self.decoder.reset();
        self.held.clear();
        self.first = i64::MIN;
        self.since = 0;
        Ok(())
    }

    /// The next packet; none at the end, also where the file breaks off.
    fn packet(&mut self) -> Result<Option<Packet>, String> {
        loop {
            match self.format.next_packet() {
                Ok(Some(packet)) if packet.track_id != self.track => {}
                Err(Error::IoError(problem)) if problem.kind() == ErrorKind::UnexpectedEof => {
                    return Ok(None);
                }
                packet => return packet.map_err(|problem| said(&problem)),
            }
        }
    }

    /// Unpacks the next packet; false at the end.
    fn goes_on(&mut self) -> Result<bool, String> {
        let Some(packet) = self.packet()? else {
            return Ok(false);
        };
        self.since += 1;
        let decoded = match self.decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(_) if self.since <= FEW => return Ok(true),
            Err(problem) => return Err(said(&problem)),
        };
        if decoded.frames() == 0 {
            return Ok(true);
        }
        let (rate, channels) = (decoded.spec().rate(), decoded.spec().channels().count());
        if !(1..=2).contains(&channels) {
            return Err(format!("it has {channels} channels, not one or two"));
        }
        if self.held.is_empty() && self.first == 0 {
            (self.rate, self.is_mono) = (rate, channels == 1);
        }
        if rate != self.rate || rate == 0 {
            return Err("its rate changes".to_string());
        }
        self.packet.clear();
        decoded.copy_to_vec_interleaved(&mut self.packet);
        let place = self.sample_at(packet.pts.get());
        let behind = self.first.saturating_add(self.held.len() as i64);
        // The times of a file may be rounded.
        let gap = place.saturating_sub(behind);
        if self.held.is_empty() || gap < -2 {
            self.held.clear();
            self.first = place;
        } else if gap > 2 {
            let gap = usize::try_from(gap.min(NEAR)).unwrap_or_default();
            self.held.extend(std::iter::repeat_n([0.0; 2], gap));
        }
        let clean = |sample: f32| if sample.is_finite() { sample } else { 0.0 };
        let both = |of: &[f32]| [clean(of[0]), clean(of[of.len() - 1])];
        self.held
            .extend(self.packet.chunks_exact(channels).map(both));
        Ok(true)
    }

    /// A block, and what is wrong with it where only a part of it is there.
    fn block(&mut self, shape: &Shape, block: u64) -> Result<(Block, Option<String>), String> {
        let from = shape.first_of(block);
        let left = shape.count - block * BLOCK as u64;
        let count = left.min(BLOCK as u64) as i64;
        // Before the first sample of the file it is silent.
        let needed = from.max(0);
        if !self.goes_on_at(needed) {
            self.goes_to(needed)?;
        }
        let mut is_whole = true;
        while self.held.is_empty() || self.first + (self.held.len() as i64) < from + count {
            let past = needed.saturating_sub(self.first).max(0) as usize;
            let past = past.min(self.held.len());
            self.held.drain(..past);
            self.first = self.first.saturating_add(past as i64);
            if !self.goes_on()? {
                // How long a file says it is may be rounded.
                let end = self.first.max(from) + self.held.len() as i64;
                is_whole = from + count - end < i64::from(self.rate / 10);
                break;
            }
        }
        let sample = |k: i64| {
            let at = usize::try_from(from + k - self.first).ok();
            at.and_then(|at| self.held.get(at)).copied()
        };
        let samples = (0..count).map(|k| sample(k).unwrap_or_default());
        let problem = (!is_whole).then(|| "the file breaks off".to_string());
        Ok((samples.collect(), problem))
    }
}

/// Whether the samples stand in the file as they are.
fn is_plain(codec: symphonia::core::codecs::audio::AudioCodecId) -> bool {
    symphonia::default::get_codecs()
        .get_audio_decoder(codec)
        .is_some_and(|of| of.codec.info.short_name.starts_with("pcm_"))
}

fn said(problem: &Error) -> String {
    match problem {
        Error::IoError(problem) if problem.kind() == ErrorKind::UnexpectedEof => {
            "the file breaks off".to_string()
        }
        problem => problem.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::f64::consts::TAU;
    use std::time::Instant;

    use std::path::{Path, PathBuf};

    use fugator::medium::Fit;

    use super::*;

    fn file(name: &str) -> PathBuf {
        let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files");
        files.join(name)
    }

    fn opened(path: &Path) -> Result<Arc<Sound>, String> {
        let opened = sound(&Opening {
            kind: "Sound",
            source: "a",
            path,
            lies: &(Arc::new(path.to_path_buf()) as _),
            files: &[],
            size: None,
            fit: Fit::Contain,
            loops: false,
            show: None,
            is_again: false,
        })?;
        let inside: Arc<dyn Any + Send + Sync> = Arc::clone(opened.medium.inside().unwrap()) as _;
        Ok(Arc::clone(&inside.downcast::<Heard>().unwrap().0.sound))
    }

    /// A block as soon as it is unpacked.
    fn block(of: &Arc<Sound>, block: u64) -> Arc<Block> {
        let begin = Instant::now();
        loop {
            of.wants(block);
            if let Some(block) = of.block(block) {
                return block;
            }
            assert!(begin.elapsed() < Duration::from_secs(20), "it never comes");
            std::thread::yield_now();
        }
    }

    fn all(of: &Arc<Sound>) -> Vec<[f32; 2]> {
        let blocks = (0..of.shape.blocks()).map(|k| block(of, k));
        blocks.flat_map(|block| block.to_vec()).collect()
    }

    /// `tests/files/README.md` says what sounds in these files.
    fn is_the_tone(name: &str, far: f64) {
        let sound = opened(&file(name)).unwrap();
        assert_eq!(sound.shape.rate, 32_000, "{name}");
        let samples = all(&sound);
        assert_eq!(samples.len() as u64, sound.shape.count, "{name}");
        // Where it begins and ends all of a sudden, one that is packed smaller is not exact.
        for (k, sample) in samples[..16_000].iter().enumerate().skip(600).take(14_600) {
            let time = k as f64 / 32_000.0;
            let tone =
                [(0.4, 440.0), (0.2, 1000.0)].map(|(loud, of)| loud * (TAU * of * time).sin());
            for (is, was) in sample.iter().zip(tone) {
                assert!(
                    (f64::from(*is) - was).abs() < far,
                    "{name} at {k}: {is}, not {was}"
                );
            }
        }
    }

    #[test]
    fn the_same_tone_stands_in_every_kind_of_file() {
        is_the_tone("tone.flac", 1e-4);
        for name in ["tone.mp3", "tone.ogg", "tone.m4a", "sounding.mp4"] {
            is_the_tone(name, 0.02);
        }
        for name in ["tone.flac", "tone.mp3", "tone.ogg", "tone.m4a"] {
            assert_eq!(opened(&file(name)).unwrap().shape.count, 16_000, "{name}");
        }
    }

    #[test]
    fn an_mp3_that_does_not_say_its_length_is_counted() {
        // It begins later by what whoever packed it put before it, and no one says how much that is.
        let shape = opened(&file("bare.mp3")).unwrap().shape;
        assert_eq!(shape.count % 1152, 0);
        assert!((16_000..20_000).contains(&shape.count), "{shape:?}");
    }

    /// A WAV of plain samples of 16 bits.
    fn wav(name: &str, channels: u16, samples: &[i16]) -> PathBuf {
        let mut file = b"RIFF\xff\xff\xff\x7fWAVEfmt \x10\0\0\0\x01\0".to_vec();
        file.extend(channels.to_le_bytes());
        file.extend(48_000u32.to_le_bytes());
        file.extend((96_000 * u32::from(channels)).to_le_bytes());
        file.extend((2 * channels).to_le_bytes());
        file.extend(b"\x10\0data");
        file.extend((2 * samples.len() as u32).to_le_bytes());
        file.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
        let path = std::env::temp_dir().join(format!("fugator-{}-{name}", std::process::id()));
        std::fs::write(&path, file).unwrap();
        path
    }

    #[test]
    fn any_block_can_be_asked_for_at_any_time() {
        let samples: Vec<i16> = (0..2_000_000u32)
            .map(|k| (k.wrapping_mul(7919) >> 7) as i16)
            .collect();
        let path = wav("long.wav", 1, &samples);
        let sound = opened(&path).unwrap();
        assert_eq!(sound.shape.count, 2_000_000);
        for k in [100, 3, 122, 0, 57, 58, 1] {
            let block = block(&sound, k);
            let first = k as usize * BLOCK;
            let is = |(place, sample): (usize, &[f32; 2])| {
                let sample = sample.map(|of| of * 32_768.0);
                sample == [f32::from(samples[first + place]); 2]
            };
            assert!(block.iter().enumerate().all(is), "{k}");
        }
        // What was not needed for long is given back.
        for k in 0..sound.shape.blocks() {
            block(&sound, k);
        }
        assert!(locked(&sound.state).blocks.len() <= KEPT);
        assert!(sound.block(0).is_some());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_file_says_whether_it_has_one_channel() {
        for (name, channels) in [("one.wav", 1), ("both.wav", 2)] {
            let path = wav(name, channels, &[100; 960]);
            assert_eq!(opened(&path).unwrap().shape.is_mono, channels == 1);
            let _ = std::fs::remove_file(path);
        }
    }

    #[test]
    fn a_file_that_breaks_off_says_so_once_and_sounds_until_there() {
        let whole = std::fs::read(file("tone.flac")).unwrap();
        let path = std::env::temp_dir().join(format!("fugator-{}-off.flac", std::process::id()));
        std::fs::write(&path, &whole[..whole.len() / 2]).unwrap();
        let sound = opened(&path).unwrap();
        let _ = std::fs::remove_file(path);
        let samples = all(&sound);
        assert!(samples[4_003] != [0.0; 2] && samples[15_003] == [0.0; 2]);
        let told: Vec<_> = sound.untold().collect();
        assert_eq!(told, [(0, "the file breaks off".to_string())]);
        assert_eq!(sound.untold().count(), 0);
    }

    #[test]
    fn what_is_no_sound_that_is_read_says_why() {
        let path = wav("six.wav", 6, &[0; 600]);
        let problem = |path: &Path| opened(path).unwrap_err();
        assert_eq!(problem(&path), "it has 6 channels, not one or two");
        let _ = std::fs::remove_file(path);
        let path = wav("empty.wav", 2, &[]);
        assert_eq!(problem(&path), "it is empty");
        let _ = std::fs::remove_file(path);
        assert_eq!(problem(&file("steady.mp4")), "it has no sound");
        assert_eq!(problem(&file("README.md")), "it is no sound that is read");
        let other = "it is packed in a way that is not read";
        assert_eq!(problem(&file("opus.mp4")), other);
    }
}
