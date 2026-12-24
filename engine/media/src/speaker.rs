//! The outputs for sound of this computer.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, Device, ErrorKind, FromSample, I24, SampleFormat, SizedSample, Stream,
    StreamConfig, SupportedBufferSize, SupportedStreamConfig,
};
use fugator::media::{Output, Played, SECOND, Sounding, Speaker};

use crate::film::Film;
use crate::locked;
use crate::mixer::{self, Mixer, Source, Tick};
use crate::resample::Kernel;
use crate::sound::{Heard, Sound};

/// How many samples a device takes at once, if one may choose, at 48 000 of them in a second.
const AT_ONCE: u64 = 512;
/// How long a device may take to open.
const OPENS: Duration = Duration::from_secs(4);
/// How long it is until what still sounds has ended.
const ENDS: Duration = Duration::from_millis(60);

/// An output that is open. Its device belongs to a thread of its own.
pub(crate) struct Loud {
    says: String,
    begun: Instant,
    /// How many samples the device plays in a second.
    rate: u32,
    ticks: Sender<Option<Tick>>,
    /// Why it does not play any more.
    problem: Arc<Mutex<Option<String>>>,
    /// What turns the rate of a file into that of the device, for each of them.
    kernels: HashMap<u32, Arc<Kernel>>,
    /// The thread ends when this is dropped, and says so.
    closes: Option<Sender<()>>,
    closed: Receiver<()>,
}

/// Opens an output.
pub(crate) fn speaks(of: &Output<'_>) -> Result<Box<dyn Speaker>, String> {
    let (ticks, coming) = channel();
    let (opens, opened) = channel();
    let (closes, over) = channel::<()>();
    let (ended, closed) = channel();
    let problem = Arc::new(Mutex::new(None));
    let begun = Instant::now();
    let (named, channels, rate) = (of.device.map(str::to_string), of.channels, of.rate);
    let told = Arc::clone(&problem);
    std::thread::spawn(move || {
        // What a device does is up to its driver.
        let stream = crate::guarded(|| {
            let device = device(named.as_deref())?;
            let config = config(&device, channels, rate)?;
            let of = Playing {
                mixer: Mixer::new(config.sample_rate()),
                coming,
                begun,
                is_mono: channels == 1 || config.channels() == 1,
                mixed: Vec::new(),
            };
            let stream = begins(&device, &config, of, &told)?;
            let name = device.description().map_or_else(
                |_| "an output without a name".to_string(),
                |of| of.name().to_string(),
            );
            let (channels, rate) = (config.channels(), config.sample_rate());
            let says = format!("{name}, {rate} samples in a second, {channels} channels");
            Ok((stream, says, rate))
        });
        match stream {
            Err(problem) => {
                let _ = opens.send(Err(problem));
            }
            Ok((stream, says, rate)) => {
                if opens.send(Ok((says, rate))).is_ok() {
                    let _ = over.recv();
                    std::thread::sleep(ENDS);
                }
                drop(stream);
                let _ = ended.send(());
            }
        }
    });
    let opened = opened.recv_timeout(OPENS);
    let (says, rate) = opened.map_err(|_| "it does not answer")??;
    Ok(Box::new(Loud {
        says,
        begun,
        rate,
        ticks,
        problem,
        kernels: HashMap::new(),
        closes: Some(closes),
        closed,
    }))
}

/// The output of this name, or the one that the system takes.
fn device(named: Option<&str>) -> Result<Device, String> {
    let host = cpal::default_host();
    let Some(named) = named else {
        let device = host.default_output_device();
        return device.ok_or_else(|| "this computer has no output for sound".to_string());
    };
    let devices = host.output_devices();
    let devices = devices.map_err(|problem| problem.to_string())?;
    let mut names = Vec::new();
    for device in devices {
        let Ok(says) = device.description() else {
            continue;
        };
        if says.name() == named {
            return Ok(device);
        }
        names.push(format!("{:?}", says.name()));
    }
    names.dedup();
    Err(match names.is_empty() {
        true => "this computer has no output for sound".to_string(),
        false => format!("there is none of this name, but {}", names.join(", ")),
    })
}

/// How the device is to play: with this rate, if it can, and with at least so many channels.
fn config(device: &Device, channels: u16, rate: u32) -> Result<SupportedStreamConfig, String> {
    let all = device.supported_output_configs();
    let all = all.map_err(|problem| problem.to_string())?;
    let mut best = None;
    for config in all {
        let Some(fine) = fine(config.sample_format()) else {
            continue;
        };
        let Some(with) = config.try_with_sample_rate(rate) else {
            continue;
        };
        let more = config.channels().abs_diff(channels);
        let is_less = config.channels() < channels;
        let rank = (is_less, more, fine);
        if best.as_ref().is_none_or(|(before, _)| rank < *before) {
            best = Some((rank, with));
        }
    }
    if let Some((_, best)) = best {
        return Ok(best);
    }
    // Its own rate then: the sounds are turned into that.
    let own = device.default_output_config();
    let own = own.map_err(|problem| problem.to_string())?;
    match fine(own.sample_format()) {
        Some(_) => Ok(own),
        None => Err(format!("it takes only {} samples", own.sample_format())),
    }
}

/// Which kind of samples is taken first; none for one that is not known here.
fn fine(of: SampleFormat) -> Option<u8> {
    let all = [
        SampleFormat::F32,
        SampleFormat::I32,
        SampleFormat::I24,
        SampleFormat::F64,
        SampleFormat::I16,
        SampleFormat::U16,
        SampleFormat::U8,
        SampleFormat::I8,
    ];
    let place = all.iter().position(|one| *one == of);
    place.map(|place| place as u8)
}

/// What the thread of the device needs.
struct Playing {
    mixer: Mixer,
    coming: Receiver<Option<Tick>>,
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
    let mut wanted: StreamConfig = config.config();
    if let SupportedBufferSize::Range { min, max } = *config.buffer_size() {
        let at_once = AT_ONCE * u64::from(config.sample_rate()) / 48_000;
        wanted.buffer_size = BufferSize::Fixed((at_once as u32).clamp(min, max.max(min)));
    }
    let plays = move |samples: &mut [T], _: &cpal::OutputCallbackInfo| {
        let mixed = of.mixes(samples.len() / channels);
        for (sample, both) in samples.chunks_exact_mut(channels).zip(mixed) {
            for (k, sample) in sample.iter_mut().enumerate() {
                let is_heard = k < 2;
                *sample = T::from_sample(if is_heard { both[k % 2] } else { 0.0 });
            }
        }
    };
    let fails = move |problem: cpal::Error| {
        // These it gets over by itself.
        let kind = problem.kind();
        if !matches!(
            kind,
            ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
        ) {
            *locked(&told) = Some(problem.to_string());
        }
    };
    let stream = device.build_output_stream(wanted, plays, fails, Some(OPENS));
    let stream = stream.map_err(|problem| problem.to_string())?;
    stream.play().map_err(|problem| problem.to_string())?;
    Ok(stream)
}

impl Playing {
    /// The next samples of the device, for the left and the right.
    fn mixes(&mut self, count: usize) -> &[[f32; 2]] {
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
        true => [(left + right) / 2.0; 2],
        false => sample,
    };
    // One that is no number is silent.
    sample.map(|of| {
        if of.is_nan() {
            0.0
        } else {
            of.clamp(-1.0, 1.0)
        }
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
        let (from, to) = (sound.shape.rate, self.rate);
        let kernel = self.kernels.entry(from);
        let kernel = kernel.or_insert_with(|| Arc::new(Kernel::of(from, to)));
        let (sound, kernel) = (Arc::clone(sound), Arc::clone(kernel));
        Some(Source::of(sound, kernel, lasts, of.loops))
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
            let voice = mixer::Sounding {
                voice: voice.voice,
                source: self.source(voice),
                does: voice.does,
                time: time(voice),
                behind: seconds(voice.time - voice.place),
                factor: voice.factor,
            };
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

    fn problem(&mut self) -> Option<String> {
        locked(&self.problem).take()
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        let _ = self.ticks.send(None);
        self.closes = None;
        let _ = self.closed.recv_timeout(2 * ENDS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_plays_nothing_beyond_what_it_can() {
        assert_eq!(heard([1.5, -3.0], false), [1.0, -1.0]);
        assert_eq!(heard([1.0, 0.5], true), [0.75, 0.75]);
        assert_eq!(heard([f32::NAN, f32::INFINITY], false), [0.0, 1.0]);
    }
}
