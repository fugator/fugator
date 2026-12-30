//! The microphones of this computer, and what else gives sound to it.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{Device, FromSample, I24, SampleFormat, SizedSample, Stream, SupportedStreamConfig};
use fugator::media::{Input, Microphone, Stretch};

use crate::device::{Held, OPENS, Way, config, fails, opened, says, with_at_once};
use crate::later::Later;
use crate::{locked, seconds};

/// How many samples a device gives at once, if one may choose, at 48 000 of them in a second: fewer than one plays at
/// once, as the level is to follow the beat.
const AT_ONCE: u64 = 256;
/// A microphone from which nothing has come for so long is gone, also where the system does not say so: one that hears
/// nothing gives silence.
const SILENT: Duration = Duration::from_secs(3);

/// A microphone that is open.
struct Open {
    says: String,
    rate: u32,
    heard: Receiver<Vec<[f32; 2]>>,
    /// What the islands hear of it that compute with its samples.
    later: Later,
    /// How many samples it gives at once.
    at_once: Arc<AtomicUsize>,
    /// When something came from it last.
    last: Arc<Mutex<Instant>>,
    /// Why it hears nothing any more.
    problem: Arc<Mutex<Option<String>>>,
    stream: Held,
}

/// Opens a microphone.
pub(crate) fn listens(of: &Input<'_>) -> Result<Box<dyn Microphone>, String> {
    let (named, channels, rate) = (of.device.cloned(), of.channels, of.rate);
    let opens = move |device: &Device| {
        let (hears, heard) = channel();
        let problem = Arc::new(Mutex::new(None));
        let at_once = Arc::new(AtomicUsize::new(0));
        let last = Arc::new(Mutex::new(Instant::now()));
        let of = Hearing {
            hears,
            at_once: Arc::clone(&at_once),
            last: Arc::clone(&last),
            is_mono: channels == 1,
        };
        // Of a device that has two channels the program is to hear the first, not what the system makes of both.
        let config = config(Way::In, device, channels.max(2), rate)?;
        let stream = begins(device, &config, of, Arc::clone(&problem))?;
        let (says, rate) = (says(device, &config), config.sample_rate());
        Ok((stream, (says, rate, heard, at_once, last, problem)))
    };
    let opens = move || opened(Way::In, named.as_ref(), opens);
    let (stream, (says, rate, heard, at_once, last, problem)) = Held::opens(Duration::ZERO, opens)?;
    Ok(Box::new(Open {
        says,
        rate,
        heard,
        later: Later::of(rate),
        at_once,
        last,
        problem,
        stream,
    }))
}

/// What the thread of the device needs.
struct Hearing {
    hears: Sender<Vec<[f32; 2]>>,
    at_once: Arc<AtomicUsize>,
    last: Arc<Mutex<Instant>>,
    /// The program has one channel for it.
    is_mono: bool,
}

fn begins(
    device: &Device,
    config: &SupportedStreamConfig,
    of: Hearing,
    told: Arc<Mutex<Option<String>>>,
) -> Result<Stream, String> {
    let begins = match config.sample_format() {
        SampleFormat::F32 => begins_with::<f32>,
        SampleFormat::I32 => begins_with::<i32>,
        SampleFormat::I24 => begins_with::<I24>,
        SampleFormat::F64 => begins_with::<f64>,
        SampleFormat::I16 => begins_with::<i16>,
        SampleFormat::U16 => begins_with::<u16>,
        SampleFormat::U8 => begins_with::<u8>,
        _ => begins_with::<i8>,
    };
    begins(device, config, of, told)
}

fn begins_with<T: SizedSample + Send + 'static>(
    device: &Device,
    config: &SupportedStreamConfig,
    of: Hearing,
    told: Arc<Mutex<Option<String>>>,
) -> Result<Stream, String>
where
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels());
    let wanted = with_at_once(config, AT_ONCE);
    let hears = move |samples: &[T], _: &cpal::InputCallbackInfo| of.hears(samples, channels);
    let stream = device.build_input_stream(wanted, hears, fails(told), Some(OPENS));
    let stream = stream.map_err(|problem| problem.to_string())?;
    stream.play().map_err(|problem| problem.to_string())?;
    Ok(stream)
}

impl Hearing {
    /// These samples of the device have come, one behind the other for each of its channels.
    fn hears<T: Copy>(&self, samples: &[T], channels: usize)
    where
        f32: FromSample<T>,
    {
        let second = usize::from(!self.is_mono && channels > 1);
        let samples = samples.chunks_exact(channels);
        // A device can also give what is no number.
        let finite = |sample: f32| if sample.is_finite() { sample } else { 0.0 };
        let samples = samples.map(|of| [0, second].map(|k| finite(f32::from_sample_(of[k]))));
        let samples: Vec<[f32; 2]> = samples.collect();
        // One that gives more just once is taken for one that does so always, and for less and less of that.
        let before = self.at_once.load(Ordering::Relaxed);
        let now = samples.len().max(before - before / 128);
        self.at_once.store(now, Ordering::Relaxed);
        *locked(&self.last) = Instant::now();
        // Who does not listen any more is about to close it.
        let _ = self.hears.send(samples);
    }
}

impl Microphone for Open {
    fn says(&self) -> String {
        self.says.clone()
    }

    fn rate(&self) -> u32 {
        self.rate
    }

    fn at_once(&self) -> usize {
        self.at_once.load(Ordering::Relaxed)
    }

    fn hears(&mut self) -> Vec<[f32; 2]> {
        let heard: Vec<[f32; 2]> = self.heard.try_iter().flatten().collect();
        self.later.hears(&heard);
        heard
    }

    fn samples(&mut self, of: Stretch) -> Vec<[f32; 2]> {
        let at_once = self.at_once();
        let island = (of.rate, of.block);
        self.later
            .samples(seconds(of.at), of.count, island, at_once)
    }

    fn problem(&mut self) -> Option<String> {
        let says = locked(&self.problem).take();
        let is_silent = locked(&self.last).elapsed() > SILENT;
        says.or_else(|| is_silent.then(|| "nothing comes from it any more".to_string()))
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.stream.closes();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a program with one channel or with two hears of these samples.
    fn heard(is_mono: bool, samples: &[i16], channels: usize) -> Vec<[f32; 2]> {
        let (hears, heard) = channel();
        let at_once = Arc::new(AtomicUsize::new(0));
        let of = Hearing {
            hears,
            at_once: Arc::clone(&at_once),
            last: Arc::new(Mutex::new(Instant::now())),
            is_mono,
        };
        of.hears(samples, channels);
        assert_eq!(at_once.load(Ordering::Relaxed), samples.len() / channels);
        heard.recv().unwrap()
    }

    #[test]
    fn a_program_hears_the_first_channels() {
        let samples = [i16::MIN, 0, 16384, 0, 8192, -16384];
        assert_eq!(heard(true, &samples, 2), [[-1.0; 2], [0.5; 2], [0.25; 2]]);
        assert_eq!(
            heard(false, &samples, 2),
            [[-1.0, 0.0], [0.5, 0.0], [0.25, -0.5]]
        );
        assert_eq!(heard(false, &samples, 3), [[-1.0, 0.0], [0.0, 0.25]]);
        assert_eq!(heard(false, &samples[..2], 1), [[-1.0; 2], [0.0; 2]]);
    }
}
