//! The outputs for sound of this computer.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{Device, FromSample, I24, SampleFormat, SizedSample, Stream, SupportedStreamConfig};
use fugator::media::{Output, Played, SECOND, Samples, Sounding, Speaker};

use crate::device::{Held, OPENS, Way, config, device, fails, says, with_at_once};
use crate::film::Film;
use crate::locked;
use crate::mixer::{self, Mixer, Source, Tick};
use crate::resample::Kernel;
use crate::sound::{Heard, Sound};
use crate::stream;

/// How many samples a device takes at once, if one may choose, at 48 000 of them in a second.
const AT_ONCE: u64 = 512;
/// How long it is until what still sounds has ended.
const ENDS: Duration = Duration::from_millis(60);
/// For how many ticks of `show` samples wait for the device at most. That is about a second; where it takes none for
/// longer, those behind them are lost, and do not fill the memory.
const WAIT: usize = 128;

/// An output that is open.
pub(crate) struct Loud {
    says: String,
    begun: Instant,
    /// How many samples the device plays in a second.
    rate: u32,
    ticks: Sender<Option<Tick>>,
    samples: SyncSender<stream::Samples>,
    /// Why it does not play any more.
    problem: Arc<Mutex<Option<String>>>,
    /// What turns the rate of a file into that of the device, for each of them.
    kernels: HashMap<u32, Arc<Kernel>>,
    stream: Held,
}

/// Opens an output.
pub(crate) fn speaks(of: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
    let (ticks, coming) = channel();
    let (samples, computed) = sync_channel(WAIT);
    let problem = Arc::new(Mutex::new(None));
    let begun = Instant::now();
    let (named, channels, rate) = (of.device.map(str::to_string), of.channels, of.rate);
    let told = Arc::clone(&problem);
    let (stream, (says, rate)) = Held::opens(ENDS, move || {
        let device = device(Way::Out, named.as_deref())?;
        let config = config(Way::Out, &device, channels, rate)?;
        let of = Playing {
            mixer: Mixer::new(config.sample_rate()),
            coming,
            computed,
            begun,
            is_mono: channels == 1 || config.channels() == 1,
            mixed: Vec::new(),
        };
        let stream = begins(&device, &config, of, &told)?;
        Ok((stream, (says(&device, &config), config.sample_rate())))
    })?;
    Ok(Box::new(Loud {
        says,
        begun,
        rate,
        ticks,
        samples,
        problem,
        kernels: HashMap::new(),
        stream,
    }))
}

/// What the thread of the device needs.
struct Playing {
    mixer: Mixer,
    coming: Receiver<Option<Tick>>,
    computed: Receiver<stream::Samples>,
    begun: Instant,
    /// The program has one channel for it, or it has only one itself.
    is_mono: bool,
    mixed: Vec<[f32; 2]>,
}

fn begins(
    device: &Device,
    config: &SupportedStreamConfig,
    of: Playing,
    told: &Arc<Mutex<Option<String>>>,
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
    begins(device, config, of, Arc::clone(told))
}

fn begins_with<T: SizedSample + FromSample<f32> + Send + 'static>(
    device: &Device,
    config: &SupportedStreamConfig,
    mut of: Playing,
    told: Arc<Mutex<Option<String>>>,
) -> Result<Stream, String> {
    let channels = usize::from(config.channels());
    let wanted = with_at_once(config, AT_ONCE);
    let plays = move |samples: &mut [T], _: &cpal::OutputCallbackInfo| {
        let mixed = of.mixes(samples.len() / channels);
        for (sample, both) in samples.chunks_exact_mut(channels).zip(mixed) {
            for (k, sample) in sample.iter_mut().enumerate() {
                let is_heard = k < 2;
                *sample = T::from_sample(if is_heard { both[k % 2] } else { 0.0 });
            }
        }
    };
    let stream = device.build_output_stream(wanted, plays, fails(told), Some(OPENS));
    let stream = stream.map_err(|problem| problem.to_string())?;
    stream.play().map_err(|problem| problem.to_string())?;
    Ok(stream)
}

impl Playing {
    /// The next samples of the device, for the left and the right.
    fn mixes(&mut self, count: usize) -> &[[f32; 2]] {
        for samples in self.computed.try_iter() {
            self.mixer.takes_samples(match self.is_mono {
                true => samples.in_one(),
                false => samples,
            });
        }
        for tick in self.coming.try_iter() {
            match tick {
                Some(tick) => self.mixer.takes(tick),
                None => self.mixer.ends(),
            }
        }
        self.mixed.resize(count, [0.0; 2]);
        let now = self.begun.elapsed().as_secs_f64();
        self.mixer.mixes(now, &mut self.mixed);
        for sample in &mut self.mixed {
            *sample = heard(*sample, self.is_mono);
        }
        &self.mixed
    }
}

/// What a device plays of a sample: with one channel the middle of both (DEVICE-78), and nothing beyond what it can
/// (DEVICE-79).
fn heard(sample: [f32; 2], is_mono: bool) -> [f32; 2] {
    let [left, right] = sample;
    let sample = match is_mono {
        true => [left.midpoint(right); 2],
        false => sample,
    };
    // DEVICE-98.
    sample.map(|of| match of.is_finite() {
        true => of.clamp(-1.0, 1.0),
        false => 0.0,
    })
}

impl Loud {
    fn source(&mut self, of: &Sounding) -> Option<Source> {
        let medium = of.of.as_ref()?;
        let inside: &dyn std::any::Any = &**medium.inside()?;
        let (sound, lasts): (&Arc<Sound>, _) = match inside.downcast_ref::<Heard>() {
            Some(Heard(sound)) => (sound, sound.shape.count as f64),
            // The sound of a film ends with its pictures.
            None => {
                let sound = inside.downcast_ref::<Film>()?.sound.as_ref()?;
                let lasts = seconds(i128::from(medium.duration()));
                (sound, lasts * f64::from(sound.shape.rate))
            }
        };
        let kernel = self.kernel(sound.shape.rate);
        Some(Source::of(Arc::clone(sound), kernel, lasts, of.loops))
    }

    fn kernel(&mut self, from: u32) -> Arc<Kernel> {
        let kernel = self.kernels.entry(from);
        Arc::clone(kernel.or_insert_with(|| Arc::new(Kernel::of(from, self.rate))))
    }
}

/// What the mixer hears of a voice that plays this.
fn mixed(of: &Sounding, source: Option<Source>) -> mixer::Sounding {
    let is_mono = source.as_ref().is_some_and(|of| of.sound.shape.is_mono);
    mixer::Sounding {
        voice: of.voice,
        source,
        does: of.does,
        time: time(of),
        behind: seconds(of.time - of.place),
        factor: of.factor,
        sides: of.sides(is_mono),
    }
}

/// Which time the program names for a voice, in seconds; of a sound that begins again one of its first turn. That turn
/// may be no whole number of samples, so it is counted here, where nothing is rounded.
fn time(of: &Sounding) -> f64 {
    let lasts = of.of.as_ref().map(|medium| i128::from(medium.duration()));
    let turn = lasts.filter(|&lasts| of.loops && lasts > 0);
    seconds(turn.map_or(of.time, |turn| of.time.rem_euclid(turn)))
}

fn seconds(units: i128) -> f64 {
    let whole = units.div_euclid(SECOND);
    whole as f64 + units.rem_euclid(SECOND) as f64 / SECOND as f64
}

impl Speaker for Loud {
    fn says(&self) -> String {
        self.says.clone()
    }

    fn plays(&mut self, tick: Played) {
        let came = self.begun.elapsed().as_secs_f64();
        let mut voices = Vec::with_capacity(tick.voices.len());
        for voice in &tick.voices {
            let voice = mixed(voice, self.source(voice));
            voice.wants();
            voices.push(voice);
        }
        let _ = self.ticks.send(Some(Tick {
            came,
            at: seconds(tick.at),
            lasts: seconds(tick.lasts),
            voices,
        }));
    }

    fn samples(&mut self, of: Samples) {
        let samples = stream::Samples {
            came: self.begun.elapsed().as_secs_f64(),
            given: seconds(of.given),
            at: seconds(of.at),
            rate: f64::from(of.rate),
            block: f64::from(of.block),
            kernel: self.kernel(of.rate),
            is_silent: of.is_silent,
            samples: of.samples,
        };
        let _ = self.samples.try_send(samples);
    }

    fn problem(&mut self) -> Option<String> {
        locked(&self.problem).take()
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        let _ = self.ticks.send(None);
        self.stream.closes();
    }
}

#[cfg(test)]
mod tests {
    use fugator::media::Does;

    use super::*;
    use crate::mixer::tests::sound;

    /// STEREO-48, STEREO-49: beside a file with two channels one with a single one is quieter in the middle.
    #[test]
    fn a_pan_hears_how_many_channels_a_file_has() {
        let sides = |channels: u16| {
            let sound = sound(channels, 48_000, &[0.5; 96]);
            let kernel = Arc::new(Kernel::of(48_000, 48_000));
            let voice = Sounding {
                voice: 1,
                name: String::new(),
                of: None,
                loops: false,
                does: Does::Plays,
                place: 0,
                time: 0,
                factor: [1.0; 2],
                places: [vec![0.0], vec![-1.0]],
            };
            mixed(&voice, Some(Source::of(sound, kernel, 48.0, false))).sides
        };
        // What a file with a sample on each side gives there.
        let hears = |[left, right]: [[f32; 2]; 2]| [0, 1].map(|side| left[side] + right[side]);
        let [middle, left] = sides(1).map(hears);
        assert!((middle[0] - 0.5_f32.sqrt()).abs() < 1e-6 && middle[0] == middle[1]);
        assert_eq!(left, [1.0, 0.0]);
        assert_eq!(sides(2).map(hears), [[1.0, 1.0], [2.0, 0.0]]);
    }

    #[test]
    fn a_device_plays_nothing_beyond_what_it_can() {
        assert_eq!(heard([1.5, -3.0], false), [1.0, -1.0]);
        assert_eq!(heard([1.0, 0.5], true), [0.75, 0.75]);
        assert_eq!(heard([f32::NAN, f32::INFINITY], false), [0.0, 0.0]);
    }
}
