//! The devices for sound of this computer.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait};
use cpal::{
    BufferSize, Device, ErrorKind, SampleFormat, Stream, StreamConfig, SupportedBufferSize,
    SupportedStreamConfig, SupportedStreamConfigRange,
};

use fugator::media::NO_ANSWER;
use fugator::named::Named;

use crate::{first, locked};

/// How long a device may take to open.
pub(crate) const OPENS: Duration = Duration::from_secs(4);
/// How long one waits at most until it is closed.
const CLOSES: Duration = Duration::from_millis(200);

/// Which way the sound goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Out,
    In,
}

/// A stream of a device, which belongs to a thread of its own.
pub(crate) struct Held {
    /// The thread ends when this is dropped, and says so.
    closes: Option<Sender<()>>,
    closed: Receiver<()>,
    /// How long the stream goes on then.
    ends: Duration,
}

impl Held {
    /// Opens a stream in a thread of its own, and gives what else there is to say of it.
    pub(crate) fn opens<T: Send + 'static>(
        ends: Duration,
        stream: impl FnOnce() -> Result<(Stream, T), String> + Send + 'static,
    ) -> Result<(Held, T), String> {
        let (opens, opened) = channel();
        let (closes, over) = channel::<()>();
        let (ended, closed) = channel();
        std::thread::spawn(move || {
            // What a device does is up to its driver.
            match crate::guarded(stream) {
                Err(problem) => {
                    let _ = opens.send(Err(problem));
                }
                Ok((stream, of)) => {
                    if opens.send(Ok(of)).is_ok() {
                        let _ = over.recv();
                        std::thread::sleep(ends);
                    }
                    drop(stream);
                    let _ = ended.send(());
                }
            }
        });
        let opened = opened.recv_timeout(OPENS);
        let of = opened.map_err(|_| NO_ANSWER)??;
        let held = Held {
            closes: Some(closes),
            closed,
            ends,
        };
        Ok((held, of))
    }

    /// Closes it, and waits for that, but not for ever.
    pub(crate) fn closes(&mut self) {
        self.closes = None;
        let _ = self.closed.recv_timeout(self.ends + CLOSES);
    }
}

/// Opens the first of the devices that a program means and that can be opened, or the one that the system takes.
pub(crate) fn opened<T>(
    way: Way,
    named: Option<&Named>,
    opens: impl FnMut(&Device) -> Result<T, String>,
) -> Result<T, String> {
    first(&meant(way, named)?, opens)
}

fn meant(way: Way, named: Option<&Named>) -> Result<Vec<Device>, String> {
    let host = cpal::default_host();
    let none = || match way {
        Way::Out => "this computer has no output for sound".to_string(),
        Way::In => "this computer has no microphone".to_string(),
    };
    let Some(named) = named else {
        let device = match way {
            Way::Out => host.default_output_device(),
            Way::In => host.default_input_device(),
        };
        return device.map(|device| vec![device]).ok_or_else(none);
    };
    let devices = match way {
        Way::Out => host.output_devices(),
        Way::In => host.input_devices(),
    };
    let devices = devices.map_err(|problem| problem.to_string())?;
    let there = devices.filter_map(|device| {
        let name = device.description().ok()?.name().to_string();
        Some((name, device))
    });
    let (names, there): (Vec<String>, Vec<Device>) = there.unzip();
    let meant = named.among(&names);
    match (names.is_empty(), meant.is_empty()) {
        (true, _) => Err(none()),
        (false, true) => Err(named.is_none_of(names)),
        (false, false) => Ok(meant.into_iter().map(|k| there[k].clone()).collect()),
    }
}

/// What a device is, for a person.
pub(crate) fn says(device: &Device, config: &SupportedStreamConfig) -> String {
    let name = device.description().map_or_else(
        |_| "a device without a name".to_string(),
        |of| of.name().to_string(),
    );
    let (channels, rate) = (config.channels(), config.sample_rate());
    let channels = match channels {
        1 => "one channel".to_string(),
        _ => format!("{channels} channels"),
    };
    format!("{name}, {rate} samples in a second, {channels}")
}

/// How a device is to go: with this rate, if it can, or with its own, and with at least so many channels.
pub(crate) fn config(
    way: Way,
    device: &Device,
    channels: u16,
    rate: Option<u32>,
) -> Result<SupportedStreamConfig, String> {
    let own = || match way {
        Way::Out => device.default_output_config(),
        Way::In => device.default_input_config(),
    };
    let own = || own().map_err(|problem| problem.to_string());
    let rate = rate.map_or_else(|| own().map(|own| own.sample_rate()), Ok)?;
    let all: Result<Vec<SupportedStreamConfigRange>, _> = match way {
        Way::Out => device.supported_output_configs().map(Iterator::collect),
        Way::In => device.supported_input_configs().map(Iterator::collect),
    };
    let mut best = None;
    for config in all.map_err(|problem| problem.to_string())? {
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
    // Its own rate then.
    let own = own()?;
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

/// The device takes or gives so many samples at once, if one may choose, counted at 48 000 of them in a second.
pub(crate) fn with_at_once(config: &SupportedStreamConfig, at_once: u64) -> StreamConfig {
    let mut wanted = config.config();
    if let SupportedBufferSize::Range { min, max } = *config.buffer_size() {
        let at_once = at_once * u64::from(config.sample_rate()) / 48_000;
        wanted.buffer_size = BufferSize::Fixed((at_once as u32).clamp(min, max.max(min)));
    }
    wanted
}

/// What is done when a device says that something is wrong.
pub(crate) fn fails(told: Arc<Mutex<Option<String>>>) -> impl FnMut(cpal::Error) + Send + 'static {
    move |problem| {
        // These it gets over by itself.
        if !matches!(
            problem.kind(),
            ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
        ) {
            *locked(&told) = Some(problem.to_string());
        }
    }
}
