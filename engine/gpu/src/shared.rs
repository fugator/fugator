//! A GPU that several have open together, as a program and the windows that show it: what one computes there another one
//! shows from where it lies.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use fugator::line::aside;
use fugator::picture::Lies;
use wgpu::BufferUsages;

use crate::card::Words;
use crate::gpu::wait;

/// Why a device is gone, once it is.
pub type Lost = Arc<OnceLock<String>>;

/// Hears of it from now on where this device goes. What one asks of it then is not made, and wgpu takes each use of that for
/// a fault of the program and ends it. So an error counts only as long as the device is there.
pub fn watched(device: &wgpu::Device, tell: impl Fn(&str) + Send + 'static) -> Lost {
    let lost = Lost::default();
    let told = Arc::clone(&lost);
    device.set_device_lost_callback(move |reason, message| {
        // The first reason is the one that counts.
        let _ = told.set(format!("{reason:?} {message}").trim().to_string());
        if reason != wgpu::DeviceLostReason::Destroyed {
            tell(&message);
        }
    });
    let told = Arc::clone(&lost);
    device.on_uncaptured_error(Arc::new(move |error| {
        if told.get().is_none() {
            panic!("the GPU: {error}");
        }
    }));
    lost
}

/// How long someone waits for a device at a time. As long as one does, wgpu lets nobody bring a frame to a screen. Below two
/// milliseconds Direct3D 12 would not wait at all, as wgpu takes only whole ones of what is left, and there it can be up to the
/// next beat of the clock of Windows, about 16.
const AT_A_TIME: Duration = Duration::from_millis(2);

/// Waits until the device has done this work and all before it, at most so long; or why that is not so. Where the device took
/// no work, as one that is gone, it is asked for the last that it took. Others that have the device go on meanwhile.
pub fn wait_for(
    device: &wgpu::Device,
    work: Option<&wgpu::SubmissionIndex>,
    at_most: Duration,
) -> Result<(), wgpu::PollError> {
    let begun = Instant::now();
    loop {
        let left = at_most.saturating_sub(begun.elapsed());
        let done = device.poll(wgpu::PollType::Wait {
            submission_index: work.cloned(),
            timeout: Some(left.min(AT_A_TIME)),
        });
        match done {
            Err(wgpu::PollError::Timeout) if !left.is_zero() => {}
            done => return done.map(|_| ()),
        }
    }
}

/// wgpu, and the devices that it gave to several.
#[derive(Debug)]
pub struct Host {
    pub instance: wgpu::Instance,
    opened: Mutex<Vec<Opened>>,
}

/// A device of this GPU.
#[derive(Debug)]
struct Opened {
    on: wgpu::AdapterInfo,
    lost: Lost,
    device: Weak<Shared>,
}

impl Opened {
    /// Whether the device is gone. Of one that went meanwhile wgpu tells only when it is asked.
    fn is_gone(&self) -> bool {
        if let Some(shared) = self.device.upgrade() {
            let asked = AssertUnwindSafe(|| shared.device.poll(wgpu::PollType::Poll));
            let _ = catch_unwind(asked);
        }
        is_lost(&self.lost)
    }
}

/// The one that all have, as long as someone has it.
static HOST: Mutex<Weak<Host>> = Mutex::new(Weak::new());

impl Host {
    /// The one that all have. After a device of it went it is a new one: the driver may have begun anew.
    pub fn now() -> Arc<Host> {
        let mut host = held(&HOST);
        let is_whole = |host: &Arc<Host>| !held(&host.opened).iter().any(Opened::is_gone);
        host.upgrade().filter(is_whole).unwrap_or_else(|| {
            let new = Arc::new(Host {
                instance: wgpu::Instance::default(),
                opened: Mutex::default(),
            });
            *host = Arc::downgrade(&new);
            new
        })
    }

    /// The GPUs of this computer.
    pub fn adapters(&self) -> Vec<wgpu::Adapter> {
        wait(self.instance.enumerate_adapters(wgpu::Backends::PRIMARY))
    }

    /// The device of this GPU that others have too, or a new one for them; or why there is none.
    pub fn opens(self: &Arc<Host>, gpu: &wgpu::Adapter) -> Result<Arc<Shared>, String> {
        let on = gpu.get_info();
        // Whoever asks meanwhile gets the same one.
        let mut opened = held(&self.opened);
        let mut there = opened.iter().filter(|of| of.on == on && !is_lost(&of.lost));
        if let Some(device) = there.find_map(|of| of.device.upgrade()) {
            return Ok(device);
        }
        let device = wait(gpu.request_device(&wgpu::DeviceDescriptor {
            required_limits: gpu.limits(),
            ..Default::default()
        }));
        let (device, queue) = device.map_err(|reason| reason.to_string())?;
        let lost = watched(&device, |why| {
            aside(&format!("lost     the GPU of the windows: {why}\n"));
        });
        let device = Arc::new(Shared {
            device,
            queue,
            lost: Arc::clone(&lost),
            _host: Arc::clone(self),
        });
        opened.push(Opened {
            on,
            lost,
            device: Arc::downgrade(&device),
        });
        Ok(device)
    }
}

/// A device that several have.
#[derive(Debug)]
pub struct Shared {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub(crate) lost: Lost,
    /// Whoever comes finds this device there.
    _host: Arc<Host>,
}

impl Shared {
    pub fn is_lost(&self) -> bool {
        is_lost(&self.lost)
    }
}

/// A picture that a program has computed on such a device.
#[derive(Debug)]
pub struct Laid {
    device: Arc<Shared>,
    /// For each channel where it lies, and from which word on.
    channels: Vec<(Arc<Words>, usize)>,
    texels: usize,
}

impl Laid {
    pub(crate) fn new(
        device: &Arc<Shared>,
        channels: Vec<(Arc<Words>, usize)>,
        texels: usize,
    ) -> Laid {
        Laid {
            device: Arc::clone(device),
            channels,
            texels,
        }
    }

    /// For each channel the buffer in which it lies, a word for each texel, and from which word on; none where that is
    /// another device than this one.
    pub fn on(&self, device: &wgpu::Device) -> Option<Vec<(&wgpu::Buffer, u32)>> {
        let is_there = self.device.device == *device;
        is_there.then(|| {
            let channels = self.channels.iter();
            let channels = channels.map(|(of, first)| (&*of.there, *first as u32));
            channels.collect()
        })
    }
}

impl Lies for Laid {
    /// It asks for nothing that the program does there.
    fn read(&self) -> Option<Vec<Vec<f32>>> {
        if self.device.is_lost() {
            return None;
        }
        let Shared { device, queue, .. } = &*self.device;
        let size = 4 * self.texels as u64;
        let read = || {
            let back = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("picture"),
                size: size * self.channels.len() as u64,
                usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut work = device.create_command_encoder(&Default::default());
            for ((of, first), to) in self.channels.iter().zip(0..) {
                work.copy_buffer_to_buffer(&of.there, 4 * *first as u64, &back, to * size, size);
            }
            let done = queue.submit([work.finish()]);
            let (tell, mapped) = channel();
            back.map_async(wgpu::MapMode::Read, .., move |of| drop(tell.send(of)));
            wait_for(device, done.as_ref(), Duration::MAX).ok()?;
            done?;
            // Whoever waits for this device tells it, but where that is gone.
            mapped.recv_timeout(Duration::from_secs(1)).ok()?.ok()?;
            let there = back.get_mapped_range(..).ok()?;
            let words = there.as_chunks().0.chunks(self.texels);
            let light = words.map(|of| of.iter().map(|&word| f32::from_le_bytes(word)).collect());
            Some(light.collect())
        };
        let scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let light = catch_unwind(AssertUnwindSafe(read)).ok().flatten();
        let has_memory = wait(scope.pop()).is_none();
        light.filter(|_| has_memory && !self.device.is_lost())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn is_lost(lost: &Lost) -> bool {
    lost.get().is_some()
}

/// What a lock holds, also where someone broke down with it.
fn held<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
