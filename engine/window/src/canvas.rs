//! What draws into a window of the system: its surface, and the GPU that draws there. When that is lost, another canvas
//! takes its place.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::paint::{Painter, is_lost};

/// How long a window waits before it looks for a GPU again after one went, or for the screen after that took no frame.
pub const PAUSE: Duration = Duration::from_millis(500);

/// How long it waits for a GPU that still draws the last frame, before it looks what else there is to do.
pub const MOMENT: Duration = Duration::from_millis(50);

/// How long a window waits for the GPU that it lost, before it takes any other. A driver that starts anew needs a
/// moment, and the next one may be made of software, with which the window would stay.
const PATIENCE: Duration = Duration::from_secs(5);

/// The surface of a window, and what draws into it.
pub struct Canvas {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    configuration: wgpu::SurfaceConfiguration,
    pub painter: Painter,
    is_lost: Arc<AtomicBool>,
    /// The name of its GPU.
    name: String,
}

/// A GPU that can draw into the window, opened for that.
struct OnAGpu {
    device: wgpu::Device,
    configuration: wgpu::SurfaceConfiguration,
    painter: Painter,
    is_lost: Arc<AtomicBool>,
    name: String,
}

impl Canvas {
    /// Takes the first GPU that draws into the window, in the order in which the engine takes one to compute, or only
    /// the one with this name. It tells of each that it passes over. Only the thread that has the windows can ask for
    /// one, as macOS gives a window to no other.
    fn new(
        window: &Arc<Window>,
        only: Option<&str>,
        mut tell: impl FnMut(String),
    ) -> Result<Canvas, String> {
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(Arc::clone(window));
        let surface = surface.map_err(|e| format!("nothing can be drawn into the window: {e}"))?;
        let mut gpus = fugator_gpu::wait(instance.enumerate_adapters(wgpu::Backends::PRIMARY));
        gpus.retain(|gpu| only.is_none_or(|name| name == name_of(gpu)));
        let mut no_use = Vec::new();
        let on = |gpu: &wgpu::Adapter| OnAGpu::of(gpu, &surface, window.inner_size());
        let opened = fugator_gpu::first(gpus, on, |of| no_use.push(of.to_string()));
        let opened = opened.ok_or_else(|| match only {
            _ if !no_use.is_empty() => {
                format!("no GPU draws into the window: {}", no_use.join("; "))
            }
            Some(name) => format!("no GPU draws into the window: {name} is not there any more"),
            None => "no GPU draws into the window: wgpu finds none on this computer".to_string(),
        })?;
        for of in no_use {
            tell(format!("window   no use of {of}"));
        }
        let OnAGpu {
            device,
            configuration,
            painter,
            is_lost,
            name,
        } = opened;
        tell(format!("window   {name}"));
        Ok(Canvas {
            surface,
            device,
            configuration,
            painter,
            is_lost,
            name,
        })
    }

    /// The next frame to draw into; none where the window shows nothing just now.
    pub fn frame(&self) -> Option<wgpu::SurfaceTexture> {
        use wgpu::CurrentSurfaceTexture as Frame;
        // After it was set up anew there is one, unless the window changes just then once more.
        for _ in 0..2 {
            match self.surface.get_current_texture() {
                Frame::Success(frame) | Frame::Suboptimal(frame) => return Some(frame),
                Frame::Timeout | Frame::Occluded => return None,
                Frame::Outdated | Frame::Lost | Frame::Validation => {
                    self.surface.configure(&self.device, &self.configuration);
                }
            }
        }
        None
    }

    /// The window has another size now. One without any pixel, as a minimized one has, keeps the last.
    pub fn is_sized(&mut self, width: u32, height: u32) {
        let most = self.side();
        if width > 0 && height > 0 {
            (self.configuration.width, self.configuration.height) =
                (width.min(most), height.min(most));
            self.surface.configure(&self.device, &self.configuration);
        }
    }

    /// The longest side that a texture can have.
    pub fn side(&self) -> u32 {
        self.device.limits().max_texture_dimension_2d
    }

    /// Whether its GPU is lost.
    pub fn is_lost(&self) -> bool {
        self.is_lost.load(Ordering::Relaxed)
    }

    /// The name of its GPU.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl OnAGpu {
    /// This GPU opened for a window of this size, or why it does not draw into it.
    fn of(
        gpu: &wgpu::Adapter,
        surface: &wgpu::Surface<'_>,
        size: PhysicalSize<u32>,
    ) -> Result<OnAGpu, String> {
        let configuration = surface.get_default_config(gpu, size.width.max(1), size.height.max(1));
        let configuration = configuration.ok_or("it cannot draw into the window")?;
        let offered = surface.get_capabilities(gpu).formats;
        let format = Painter::FORMATS.into_iter().find(|of| offered.contains(of));
        let configuration = wgpu::SurfaceConfiguration {
            format: format.ok_or("the window takes no colours of 8 bits from it")?,
            // Each frame waits for the screen, so that none is torn.
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 1,
            ..configuration
        };
        let device = gpu.request_device(&wgpu::DeviceDescriptor {
            required_limits: gpu.limits(),
            ..Default::default()
        });
        let (device, queue) = fugator_gpu::wait(device).map_err(|e| e.to_string())?;
        let is_lost = is_lost(&device);
        // One that has a device can still lack something that the window needs of it.
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&device, &configuration);
        let painter = Painter::new(device.clone(), queue, configuration.format);
        match fugator_gpu::wait(scope.pop()) {
            // In one line, as wgpu takes several for it.
            Some(lacks) => {
                let lacks = lacks.to_string();
                Err(lacks.split_whitespace().collect::<Vec<_>>().join(" "))
            }
            None => Ok(OnAGpu {
                device,
                configuration,
                painter,
                is_lost,
                name: name_of(gpu),
            }),
        }
    }
}

fn name_of(gpu: &wgpu::Adapter) -> String {
    let wgpu::AdapterInfo { name, backend, .. } = gpu.get_info();
    format!("{name} ({backend})")
}

/// How a window comes to its canvas. Where a GPU was lost, as when its driver starts anew, it looks from time to time
/// whether that one is there again, and after a while takes any other.
#[derive(Default)]
pub struct Search {
    /// Before that it looks for no other GPU.
    waits_until: Option<Instant>,
    /// The GPU that drew into the window and is gone, by its name, and since when, until one draws again.
    lost: Option<(String, Instant)>,
}

impl Search {
    /// The GPU with this name drew into the window and is gone. The surface has to go with it: a window has only one at a
    /// time.
    pub fn has_lost(&mut self, name: String) {
        self.lost = Some((name, Instant::now()));
    }

    /// When it is to look again; none where it can do so now.
    pub fn waits_until(&self) -> Option<Instant> {
        self.waits_until.filter(|until| Instant::now() < *until)
    }

    /// Looks for a GPU that draws into this window, or says why there is none. Then it waits before it looks again.
    pub fn opens(
        &mut self,
        window: &Arc<Window>,
        tell: impl FnMut(String),
    ) -> Result<Canvas, String> {
        let lost = self.lost.as_ref();
        let lost = lost.filter(|(_, since)| since.elapsed() < PATIENCE);
        let only = lost.map(|(name, _)| name.as_str());
        let opened = Canvas::new(window, only, tell);
        match opened {
            Ok(_) => *self = Search::default(),
            Err(_) => self.waits_until = Instant::now().checked_add(PAUSE),
        }
        opened
    }
}
