//! S3: several outputs on one GPU. One process, one `wgpu::Device`, one borderless fullscreen window per chosen
//! monitor; measures the frame intervals of every window, the effect of a pipeline compile in the background, the
//! way back after a lost device, and the present feedback that driver and OS offer (`--probe-present`).

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::thread;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::monitor::{Fullscreen, MonitorHandle};
use winit::window::{Window, WindowAttributes, WindowId, WindowLevel};

const HELP: &str = "\
s3-outputs: one process, one wgpu::Device, one borderless fullscreen window per monitor.

USAGE: s3-outputs [FLAGS]

  --list                 print the monitors (index, name, position, size, refresh rate) and exit
  --monitors all|0,2     monitors to open a window on, by the index of --list (default: all)
  --windowed             open normal windows instead of fullscreen ones (for a machine without displays)
  --windows N            with --windowed: the number of windows (default 2)
  --threads per-window|one|one-naive
                         per-window: one render thread per window (default).
                         one: one thread for all windows; it presents a window when that window is due by its
                         own refresh period, and forces the present mode to Mailbox (else Immediate) so that
                         no present blocks the thread. The summary says which mode ran.
                         one-naive: one thread that steps every window in turn, each step blocking in
                         get_current_texture/present with the chosen present mode; all windows then run at the
                         rate of the slowest one (a data point, not a fair comparison)
  --present fifo|mailbox|immediate
                         present mode (default fifo)
  --latency 1|2          desired_maximum_frame_latency (default 2)
  --backend auto|vulkan|dx12
                         graphics API (default auto: wgpu chooses)
  --duration SECS        run time (default 600)
  --compile-every SECS   a background thread builds a render pipeline from a new shader every SECS seconds
  --probe-present        report which present feedback exists; written to present-feedback.txt
  --destroy-after SECS   call Device::destroy once after SECS seconds, to stage a device loss
  --out DIR              output folder (default: a folder under the temporary folder)
  --help                 this text

Escape or closing a window ends the run early. Per window a CSV is written (window<N>.csv, times in nanoseconds
since the start of the process), and at the end a summary, the compile times (compile.csv) and the events
(events.txt: device loss, recovery, compiles).
";

// The scene: a bar that sweeps across the window once every 120 frames, and the frame number as 24 blocks
// (one per bit), so that a dropped or doubled frame can be seen. The background flips every frame.
const SCENE: &str = "
struct U { frame: u32, width: f32, height: f32, id: u32 };
@group(0) @binding(0) var<uniform> u: U;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = pos.xy / vec2<f32>(u.width, u.height);
    var c = select(vec3<f32>(0.10, 0.10, 0.14), vec3<f32>(0.18, 0.18, 0.26), (u.frame & 1u) == 1u);
    let bx = f32(u.frame % 120u) / 120.0;
    var tint = vec3<f32>(1.0, 0.9, 0.2);
    if (u.id % 3u == 1u) { tint = vec3<f32>(0.2, 0.9, 1.0); }
    if (u.id % 3u == 2u) { tint = vec3<f32>(1.0, 0.4, 0.8); }
    if (abs(uv.x - bx) < 0.015 && uv.y < 0.8) { c = tint; }
    if (uv.y > 0.84 && uv.y < 0.96) {
        let cell = uv.x * 24.0;
        let bit = u32(cell);
        let f = fract(cell);
        if (bit < 24u && f > 0.1 && f < 0.9) {
            let v = (u.frame >> (23u - bit)) & 1u;
            c = select(vec3<f32>(0.15, 0.15, 0.2), vec3<f32>(0.2, 0.9, 0.4), v == 1u);
        }
    }
    return vec4<f32>(c, 1.0);
}
";

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    frame: u32,
    width: f32,
    height: f32,
    id: u32,
}

static START: OnceLock<Instant> = OnceLock::new();

fn now_ns() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Threads {
    PerWindow,
    One,
    OneNaive,
}

#[derive(Clone)]
struct Opts {
    list: bool,
    monitors: Option<Vec<usize>>,
    windowed: bool,
    windows: usize,
    threads: Threads,
    present: wgpu::PresentMode,
    latency: u32,
    backends: wgpu::Backends,
    duration: f64,
    compile_every: Option<f64>,
    probe: bool,
    destroy_after: Option<f64>,
    out: PathBuf,
}

fn parse_args() -> Result<Opts, String> {
    let mut o = Opts {
        list: false,
        monitors: None,
        windowed: false,
        windows: 2,
        threads: Threads::PerWindow,
        present: wgpu::PresentMode::Fifo,
        latency: 2,
        backends: wgpu::Backends::PRIMARY,
        duration: 600.0,
        compile_every: None,
        probe: false,
        destroy_after: None,
        out: std::env::temp_dir().join(format!("s3-outputs-{}", std::process::id())),
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--help" | "-h" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--list" => o.list = true,
            "--windowed" => o.windowed = true,
            "--probe-present" => o.probe = true,
            "--monitors" => {
                let v = value("--monitors")?;
                if v != "all" {
                    let mut list = Vec::new();
                    for part in v.split(',') {
                        list.push(
                            part.trim()
                                .parse::<usize>()
                                .map_err(|e| format!("--monitors {v}: {e}"))?,
                        );
                    }
                    o.monitors = Some(list);
                }
            }
            "--windows" => {
                o.windows = value("--windows")?
                    .parse()
                    .map_err(|e| format!("--windows: {e}"))?
            }
            "--threads" => {
                o.threads = match value("--threads")?.as_str() {
                    "per-window" => Threads::PerWindow,
                    "one" => Threads::One,
                    "one-naive" => Threads::OneNaive,
                    v => {
                        return Err(format!(
                            "--threads {v}: expected per-window, one or one-naive"
                        ));
                    }
                }
            }
            "--present" => {
                o.present = match value("--present")?.as_str() {
                    "fifo" => wgpu::PresentMode::Fifo,
                    "mailbox" => wgpu::PresentMode::Mailbox,
                    "immediate" => wgpu::PresentMode::Immediate,
                    v => {
                        return Err(format!(
                            "--present {v}: expected fifo, mailbox or immediate"
                        ));
                    }
                }
            }
            "--latency" => {
                o.latency = value("--latency")?
                    .parse()
                    .map_err(|e| format!("--latency: {e}"))?;
                if !(1..=2).contains(&o.latency) {
                    return Err("--latency: expected 1 or 2".into());
                }
            }
            "--backend" => {
                o.backends = match value("--backend")?.as_str() {
                    "auto" => wgpu::Backends::PRIMARY,
                    "vulkan" => wgpu::Backends::VULKAN,
                    "dx12" => wgpu::Backends::DX12,
                    v => return Err(format!("--backend {v}: expected auto, vulkan or dx12")),
                }
            }
            "--duration" => {
                o.duration = value("--duration")?
                    .parse()
                    .map_err(|e| format!("--duration: {e}"))?
            }
            "--compile-every" => {
                o.compile_every = Some(
                    value("--compile-every")?
                        .parse()
                        .map_err(|e| format!("--compile-every: {e}"))?,
                )
            }
            "--destroy-after" => {
                o.destroy_after = Some(
                    value("--destroy-after")?
                        .parse()
                        .map_err(|e| format!("--destroy-after: {e}"))?,
                )
            }
            "--out" => o.out = PathBuf::from(value("--out")?),
            other => return Err(format!("unknown flag {other}; see --help")),
        }
    }
    Ok(o)
}

// ---------------------------------------------------------------------------------------------------------------
// The GPU: instance, adapter, device and what hangs on them. Built again after a loss.

/// Set by the device-lost callback, or by a render thread that cannot get a frame any more.
struct Loss {
    lost: AtomicBool,
    at_ns: AtomicU64,
    reason: Mutex<String>,
}

impl Loss {
    fn mark(&self, reason: String) {
        let mut r = self.reason.lock().unwrap();
        if !self.lost.swap(true, Ordering::SeqCst) {
            self.at_ns.store(now_ns(), Ordering::SeqCst);
            *r = reason;
        }
    }
}

struct Gpu {
    generation: u32,
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    bgl: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    loss: Arc<Loss>,
}

fn pipeline_for(
    device: &wgpu::Device,
    bgl: &wgpu::BindGroupLayout,
    wgsl: &str,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("scene"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("scene"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Gpu {
    /// Instance, adapter and device, using `window` to pick an adapter that can present to it.
    fn new(opts: &Opts, window: &Arc<dyn Window>, generation: u32) -> Result<Gpu, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = opts.backends;
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| format!("create_surface: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .map_err(|e| format!("request_adapter: {e}"))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|e| format!("request_device: {e}"))?;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.remove_srgb_suffix() == *f)
            .or(caps.formats.first().copied())
            .ok_or("no surface format")?;
        drop(surface);

        let loss = Arc::new(Loss {
            lost: AtomicBool::new(false),
            at_ns: AtomicU64::new(0),
            reason: Mutex::new(String::new()),
        });
        let l = loss.clone();
        device.set_device_lost_callback(move |reason, message| {
            l.mark(format!("{reason:?}: {message}"));
        });
        device.on_uncaptured_error(Arc::new(|e| {
            eprintln!("[{} ms] uncaptured wgpu error: {e}", now_ns() / 1_000_000)
        }));

        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline = pipeline_for(&device, &bgl, SCENE, format);
        Ok(Gpu {
            generation,
            instance,
            adapter,
            device,
            queue,
            format,
            bgl,
            pipeline,
            loss,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Shared state, outputs, one renderer per output

struct Output {
    index: usize,
    window: Arc<dyn Window>,
    label: String,
    refresh_mhz: u32,
    /// Surface size as (width << 32) | height, written by the event loop on resize.
    size: AtomicU64,
}

struct Shared {
    opts: Opts,
    gpu: RwLock<Arc<Gpu>>,
    recover: Mutex<()>,
    events: Mutex<Vec<String>>,
    compiles: Mutex<Vec<(u64, u64)>>,
    stop: AtomicBool,
    /// Time of the `Device::destroy` call of `--destroy-after`, 0 if none was made.
    destroyed_at: AtomicU64,
    probe_lines: Mutex<String>,
}

impl Shared {
    fn event(&self, text: String) {
        let line = format!("{:>10.3} s  {text}", now_ns() as f64 / 1e9);
        println!("{line}");
        self.events.lock().unwrap().push(line);
    }
}

#[derive(Clone, Copy)]
struct Rec {
    index: u32,
    before_acquire: u64,
    after_acquire: u64,
    after_submit: u64,
    after_present: u64,
}

struct Renderer {
    out: Arc<Output>,
    gpu: Arc<Gpu>,
    surface: Option<wgpu::Surface<'static>>,
    config: wgpu::SurfaceConfiguration,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    frame: u32,
    recs: Vec<Rec>,
    failures: u32,
    /// Set after a rebuild, until the first frame is presented.
    recovering_from: Option<Recovery>,
    /// The time between presents this window is paced by in `--threads one`.
    period: Duration,
}

#[derive(Clone, Copy)]
struct Recovery {
    /// When the loss was noticed.
    noticed_at: u64,
    /// When the rebuild began.
    rebuilt_at: u64,
    /// The last present of this window before the loss, if there was one.
    last_before: Option<u64>,
}

impl Renderer {
    fn new(
        shared: &Shared,
        out: Arc<Output>,
        gpu: Arc<Gpu>,
        frame: u32,
    ) -> Result<Renderer, String> {
        let surface = gpu
            .instance
            .create_surface(out.window.clone())
            .map_err(|e| format!("create_surface: {e}"))?;
        let caps = surface.get_capabilities(&gpu.adapter);
        let wanted = if shared.opts.threads == Threads::One {
            // One thread paced by the refresh period: no present may block.
            if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
                wgpu::PresentMode::Mailbox
            } else {
                wgpu::PresentMode::Immediate
            }
        } else {
            shared.opts.present
        };
        let mode = if caps.present_modes.contains(&wanted) {
            wanted
        } else {
            shared.event(format!(
                "window {}: present mode {wanted:?} not offered ({:?}), using Fifo",
                out.index, caps.present_modes
            ));
            wgpu::PresentMode::Fifo
        };
        shared.event(format!(
            "window {}: threads {:?}, present mode {mode:?}{}",
            out.index,
            shared.opts.threads,
            swap_chain_identity(&surface, out.index)
        ));
        let period = Duration::from_secs_f64(if out.refresh_mhz > 0 {
            1000.0 / out.refresh_mhz as f64
        } else {
            1.0 / 60.0
        });
        let size = out.size.load(Ordering::Relaxed);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: gpu.format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: ((size >> 32) as u32).max(1),
            height: ((size & 0xffff_ffff) as u32).max(1),
            present_mode: mode,
            desired_maximum_frame_latency: shared.opts.latency,
            alpha_mode: caps.alpha_modes.first().copied().unwrap_or_default(),
            view_formats: vec![],
        };
        surface.configure(&gpu.device, &config);
        let ubuf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &gpu.bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        Ok(Renderer {
            out,
            gpu,
            surface: Some(surface),
            config,
            ubuf,
            bind,
            frame,
            recs: Vec::new(),
            failures: 0,
            recovering_from: None,
            period,
        })
    }

    /// One frame. Returns false if the device is lost and this renderer must be rebuilt.
    fn step(&mut self, shared: &Shared) -> bool {
        if self.gpu.loss.lost.load(Ordering::SeqCst) {
            return false;
        }
        let size = self.out.size.load(Ordering::Relaxed);
        let (w, h) = (
            ((size >> 32) as u32).max(1),
            ((size & 0xffff_ffff) as u32).max(1),
        );
        let Some(surface) = self.surface.as_ref() else {
            return false;
        };
        if (w, h) != (self.config.width, self.config.height) {
            self.config.width = w;
            self.config.height = h;
            surface.configure(&self.gpu.device, &self.config);
        }
        let t0 = now_ns();
        let tex = surface.get_current_texture();
        let t1 = now_ns();
        let (tex, suboptimal) = match tex {
            wgpu::CurrentSurfaceTexture::Success(t) => (t, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => (t, true),
            wgpu::CurrentSurfaceTexture::Occluded => {
                thread::sleep(Duration::from_millis(2));
                return true;
            }
            other => {
                // Timeout, Outdated, Lost or Validation. The device may be gone without a callback so far:
                // wgpu fires the lost callback only from a poll, so poll, and count the tries in a row.
                let what = match other {
                    wgpu::CurrentSurfaceTexture::Timeout => "Timeout",
                    wgpu::CurrentSurfaceTexture::Outdated => "Outdated",
                    wgpu::CurrentSurfaceTexture::Lost => "Lost",
                    _ => "Validation",
                };
                if what == "Outdated" {
                    surface.configure(&self.gpu.device, &self.config);
                }
                let _ = self.gpu.device.poll(wgpu::PollType::Poll);
                self.failures += 1;
                if self.failures == 30 {
                    self.gpu.loss.mark(format!(
                        "no frame for 30 tries in a row (last get_current_texture: {what})"
                    ));
                }
                thread::sleep(Duration::from_millis(10));
                return true;
            }
        };
        self.failures = 0;
        let uniform = Uniform {
            frame: self.frame,
            width: self.config.width as f32,
            height: self.config.height as f32,
            id: self.out.index as u32,
        };
        self.gpu
            .queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&uniform));
        let view = tex
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.gpu.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        self.gpu.queue.submit([enc.finish()]);
        let t2 = now_ns();
        self.out.window.pre_present_notify();
        self.gpu.queue.present(tex);
        let t3 = now_ns();
        if suboptimal {
            surface.configure(&self.gpu.device, &self.config);
        }
        self.recs.push(Rec {
            index: self.frame,
            before_acquire: t0,
            after_acquire: t1,
            after_submit: t2,
            after_present: t3,
        });
        if let Some(rec) = self.recovering_from.take() {
            let gap = rec.last_before.map_or("no frame before".to_string(), |b| {
                format!(
                    "{:.1} ms without a picture (last present before the loss to first after)",
                    (t3 - b) as f64 / 1e6
                )
            });
            let destroyed = shared.destroyed_at.load(Ordering::SeqCst);
            let since_destroy = if destroyed > 0 {
                format!(
                    ", {:.1} ms after the destroy call",
                    (t3 - destroyed) as f64 / 1e6
                )
            } else {
                String::new()
            };
            shared.event(format!(
                "window {}: first frame after the loss: {gap}{since_destroy}; {:.1} ms after the loss was noticed, {:.1} ms after the rebuild began",
                self.out.index,
                (t3 - rec.noticed_at) as f64 / 1e6,
                (t3 - rec.rebuilt_at) as f64 / 1e6
            ));
        }
        self.frame += 1;
        if shared.opts.probe && matches!(self.frame, 120 | 240 | 360) {
            probe_present(
                shared,
                &self.gpu,
                self.surface.as_ref(),
                self.frame,
                self.out.index,
            );
        }
        true
    }

    /// Rebuilds adapter, device and pipeline (once for all renderers) and this renderer's surface.
    fn rebuild(&mut self, shared: &Shared) {
        let began = now_ns();
        let lost_at = self.gpu.loss.at_ns.load(Ordering::SeqCst);
        let old_generation = self.gpu.generation;
        let last_before = self.recs.last().map(|r| r.after_present);
        // The old surface goes first: a window has one surface at a time.
        self.surface = None;
        let new_gpu = {
            let _guard = shared.recover.lock().unwrap();
            let current = shared.gpu.read().unwrap().clone();
            if current.generation != old_generation {
                current
            } else {
                shared.event(format!(
                    "device loss noticed ({}); rebuilding adapter, device and pipeline from window {}",
                    self.gpu.loss.reason.lock().unwrap(),
                    self.out.index
                ));
                loop {
                    if shared.stop.load(Ordering::SeqCst) {
                        return;
                    }
                    match Gpu::new(&shared.opts, &self.out.window, old_generation + 1) {
                        Ok(g) => {
                            let g = Arc::new(g);
                            *shared.gpu.write().unwrap() = g.clone();
                            shared.event(format!(
                                "device rebuilt in {:.1} ms (generation {})",
                                (now_ns() - began) as f64 / 1e6,
                                g.generation
                            ));
                            break g;
                        }
                        Err(e) => {
                            shared.event(format!("rebuild failed: {e}; trying again"));
                            thread::sleep(Duration::from_millis(250));
                        }
                    }
                }
            }
        };
        let recs = std::mem::take(&mut self.recs);
        loop {
            match Renderer::new(shared, self.out.clone(), new_gpu.clone(), self.frame) {
                Ok(mut r) => {
                    r.recs = recs;
                    r.recovering_from = Some(Recovery {
                        noticed_at: lost_at,
                        rebuilt_at: began,
                        last_before,
                    });
                    *self = r;
                    return;
                }
                Err(e) => {
                    shared.event(format!(
                        "window {}: surface rebuild failed: {e}",
                        self.out.index
                    ));
                    if shared.stop.load(Ordering::SeqCst) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(250));
                }
            }
        }
    }
}

/// The loop of one render thread: all its renderers in turn, until the run ends. Returns the frame records.
fn render_thread(
    shared: Arc<Shared>,
    mut renderers: Vec<Renderer>,
) -> Vec<(Arc<Output>, Vec<Rec>)> {
    if shared.opts.threads == Threads::One {
        // Paced: serve the window whose next refresh comes first, at its own period.
        let mut due: Vec<Instant> = vec![Instant::now(); renderers.len()];
        while !shared.stop.load(Ordering::SeqCst) {
            let (i, at) = due
                .iter()
                .copied()
                .enumerate()
                .min_by_key(|&(_, t)| t)
                .expect("at least one renderer");
            // Sleep to just before the due time, then wait the last millisecond in a yielding loop.
            while Instant::now() + Duration::from_millis(1) < at
                && !shared.stop.load(Ordering::SeqCst)
            {
                thread::sleep(Duration::from_micros(500));
            }
            while Instant::now() < at {
                thread::yield_now();
            }
            let r = &mut renderers[i];
            if !r.step(&shared) {
                r.rebuild(&shared);
            }
            let next = at + r.period;
            // Behind by more than a period: do not try to catch up with a burst of frames.
            due[i] = next.max(Instant::now());
        }
    } else {
        while !shared.stop.load(Ordering::SeqCst) {
            for r in renderers.iter_mut() {
                if !r.step(&shared) {
                    r.rebuild(&shared);
                }
            }
        }
    }
    renderers.into_iter().map(|r| (r.out, r.recs)).collect()
}

// ---------------------------------------------------------------------------------------------------------------
// Identity of a window's swap chain (PresentMon's SwapChainAddress), and the performance counter

#[cfg(windows)]
fn swap_chain_identity(surface: &wgpu::Surface<'static>, window: usize) -> String {
    use windows62::core::Interface as _;
    // SAFETY: as_hal hands out the hal surface of the given backend, or None for another backend; the reference is
    // only used inside this function.
    let Some(hal_surface) = (unsafe { surface.as_hal::<wgpu::hal::api::Dx12>() }) else {
        return format!(", window {window} is not a DX12 surface");
    };
    match hal_surface.swap_chain() {
        Some(sc) => format!(", swap chain address 0x{:X}", sc.as_raw() as usize),
        None => ", no swap chain yet".to_string(),
    }
}

#[cfg(not(windows))]
fn swap_chain_identity(_surface: &wgpu::Surface<'static>, _window: usize) -> String {
    String::new()
}

/// Prints the performance counter at `now_ns() == 0`, so that `compile.csv` and `window<N>.csv` can be put
/// beside PresentMon's `CPUStartQPC` (run PresentMon with `--qpc_time`).
#[cfg(windows)]
fn print_qpc_origin() {
    use windows62::Win32::System::Performance::{
        QueryPerformanceCounter, QueryPerformanceFrequency,
    };
    let (mut now, mut freq) = (0i64, 0i64);
    let before = now_ns();
    // SAFETY: both arguments are valid i64 to write to.
    let ok = unsafe {
        QueryPerformanceCounter(&mut now).is_ok() && QueryPerformanceFrequency(&mut freq).is_ok()
    };
    if ok {
        let ns = now_ns();
        // The counter was read between `before` and `ns`; take the middle.
        let mid = (before + ns) / 2;
        let origin = now - (mid as i128 * freq as i128 / 1_000_000_000) as i64;
        println!(
            "QPC at process time 0: {origin} (frequency {freq} Hz); QPC of a time t_ns in the CSVs = this + t_ns * frequency / 1e9"
        );
    } else {
        println!("QPC: query failed");
    }
}

#[cfg(not(windows))]
fn print_qpc_origin() {}

// ---------------------------------------------------------------------------------------------------------------
// Present feedback

fn probe_present(
    shared: &Shared,
    gpu: &Gpu,
    surface: Option<&wgpu::Surface<'static>>,
    frame: u32,
    window: usize,
) {
    let mut s = shared.probe_lines.lock().unwrap();
    if frame == 120 {
        let _ = writeln!(s, "window {window}:");
        let _ = writeln!(s, "adapter: {:?}", gpu.adapter.get_info());
        let _ = writeln!(
            s,
            "adapter.get_presentation_timestamp(): {:?}",
            gpu.adapter.get_presentation_timestamp()
        );
        if let Some(surface) = surface {
            let caps = surface.get_capabilities(&gpu.adapter);
            let _ = writeln!(s, "surface present modes: {:?}", caps.present_modes);
            let _ = writeln!(s, "surface formats: {:?}", caps.formats);
            let _ = writeln!(s, "surface alpha modes: {:?}", caps.alpha_modes);
        }
        // SAFETY: as_hal hands out the hal adapter of the given backend, or None for another backend; the
        // reference is only used inside this block and not stored.
        let vulkan = unsafe { gpu.adapter.as_hal::<wgpu::hal::api::Vulkan>() };
        match vulkan {
            None => {
                let _ = writeln!(s, "vulkan: the adapter is not a Vulkan adapter");
            }
            Some(a) => {
                // SAFETY: the physical device belongs to the instance that is asked, both owned by `a`.
                let props = unsafe {
                    a.shared_instance()
                        .raw_instance()
                        .enumerate_device_extension_properties(a.raw_physical_device())
                };
                match props {
                    Err(e) => {
                        let _ = writeln!(
                            s,
                            "vulkan: enumerate_device_extension_properties failed: {e:?}"
                        );
                    }
                    Ok(props) => {
                        for name in [
                            "VK_KHR_present_wait",
                            "VK_KHR_present_wait2",
                            "VK_KHR_present_id",
                            "VK_KHR_present_id2",
                            "VK_EXT_present_timing",
                            "VK_GOOGLE_display_timing",
                        ] {
                            let found = props.iter().any(|p| {
                                p.extension_name_as_c_str()
                                    .is_ok_and(|n| n.to_bytes() == name.as_bytes())
                            });
                            let _ = writeln!(
                                s,
                                "vulkan device extension {name}: {}",
                                if found { "supported" } else { "not supported" }
                            );
                        }
                        let _ = writeln!(s, "vulkan: {} device extensions in all", props.len());
                    }
                }
            }
        }
        #[cfg(not(windows))]
        let _ = writeln!(s, "dx12: not Windows");
    }
    #[cfg(windows)]
    probe_dx12(&mut s, surface, frame, window);
}

#[cfg(windows)]
fn probe_dx12(s: &mut String, surface: Option<&wgpu::Surface<'static>>, frame: u32, window: usize) {
    use windows62::Win32::Graphics::Dxgi::DXGI_FRAME_STATISTICS;
    let Some(surface) = surface else { return };
    // SAFETY: as_hal hands out the hal surface of the given backend, or None for another backend; the reference is
    // only used inside this function.
    let Some(hal_surface) = (unsafe { surface.as_hal::<wgpu::hal::api::Dx12>() }) else {
        if frame == 120 {
            let _ = writeln!(s, "window {window} dx12: the surface is not a DX12 surface");
        }
        return;
    };
    let Some(swap_chain) = hal_surface.swap_chain() else {
        let _ = writeln!(
            s,
            "window {window} dx12 frame {frame}: the surface has no swap chain"
        );
        return;
    };
    let mut stats = DXGI_FRAME_STATISTICS::default();
    // SAFETY: `stats` is a valid DXGI_FRAME_STATISTICS to write to; the swap chain is a live COM object.
    let stats_result = unsafe { swap_chain.GetFrameStatistics(&mut stats) };
    // SAFETY: a call on a live COM object without arguments.
    let count = unsafe { swap_chain.GetLastPresentCount() };
    match stats_result {
        Ok(()) => {
            let _ = writeln!(
                s,
                "window {window} dx12 frame {frame}: GetFrameStatistics ok: PresentCount {} PresentRefreshCount {} SyncRefreshCount {} SyncQPCTime {} SyncGPUTime {}",
                stats.PresentCount,
                stats.PresentRefreshCount,
                stats.SyncRefreshCount,
                stats.SyncQPCTime,
                stats.SyncGPUTime
            );
        }
        Err(e) => {
            let _ = writeln!(
                s,
                "window {window} dx12 frame {frame}: GetFrameStatistics failed: {e}"
            );
        }
    }
    match count {
        Ok(c) => {
            let _ = writeln!(
                s,
                "window {window} dx12 frame {frame}: GetLastPresentCount {c}"
            );
        }
        Err(e) => {
            let _ = writeln!(
                s,
                "window {window} dx12 frame {frame}: GetLastPresentCount failed: {e}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Background compile, staged loss

const COMPILE_BODY: &str = "
const SEED: f32 = SEED_VALUE;
@fragment
fn fs2(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var acc = pos.x * SEED;
    for (var i = 0; i < 96; i = i + 1) {
        acc = sin(acc * SEED + f32(i)) + cos(acc * 0.5 + SEED);
    }
    return vec4<f32>(acc, acc * 0.5, 0.2, 1.0);
}
";

fn compile_thread(shared: Arc<Shared>, every: f64) {
    let mut n = 0u64;
    while sleep_or_stop(&shared, every) {
        let gpu = shared.gpu.read().unwrap().clone();
        if gpu.loss.lost.load(Ordering::SeqCst) {
            continue;
        }
        n += 1;
        // A seed that differs every time, so that no cache of the driver or of wgpu helps.
        let seed = format!("{}.{:09}", n, now_ns() % 1_000_000_000);
        let wgsl = format!("{SCENE}{}", COMPILE_BODY.replace("SEED_VALUE", &seed));
        let start = now_ns();
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&gpu.bgl)],
                immediate_size: 0,
            });
        let pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs2"),
                    compilation_options: Default::default(),
                    targets: &[Some(gpu.format.into())],
                }),
                multiview_mask: None,
                cache: None,
            });
        drop(pipeline);
        let end = now_ns();
        shared.compiles.lock().unwrap().push((start, end - start));
        shared.event(format!("compile {n}: {:.2} ms", (end - start) as f64 / 1e6));
    }
}

/// Sleeps for `secs` in small steps. False if the run ended meanwhile.
fn sleep_or_stop(shared: &Shared, secs: f64) -> bool {
    let until = Instant::now() + Duration::from_secs_f64(secs);
    while Instant::now() < until {
        if shared.stop.load(Ordering::SeqCst) {
            return false;
        }
        thread::sleep(Duration::from_millis(20));
    }
    !shared.stop.load(Ordering::SeqCst)
}

fn destroy_thread(shared: Arc<Shared>, after: f64) {
    if sleep_or_stop(&shared, after) {
        let gpu = shared.gpu.read().unwrap().clone();
        shared.destroyed_at.store(now_ns(), Ordering::SeqCst);
        shared.event("--destroy-after: calling Device::destroy".into());
        gpu.device.destroy();
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Summary

fn percentile(sorted: &[u64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let i = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[i] as f64 / 1e6
}

fn finish(shared: &Shared, results: Vec<(Arc<Output>, Vec<Rec>)>) {
    let out_dir = &shared.opts.out;
    let compiles = shared.compiles.lock().unwrap().clone();
    let mut text = String::new();
    let _ = writeln!(
        text,
        "mode: --threads {:?}, --present {:?}{}, --latency {}, --backend {:?}",
        shared.opts.threads,
        shared.opts.present,
        if shared.opts.threads == Threads::One {
            " (overridden per window: Mailbox, else Immediate)"
        } else {
            ""
        },
        shared.opts.latency,
        shared.opts.backends
    );
    for (out, recs) in &results {
        let path = out_dir.join(format!("window{}.csv", out.index));
        let mut csv = String::from(
            "frame,before_acquire_ns,after_acquire_ns,after_submit_ns,after_present_ns\n",
        );
        for r in recs {
            let _ = writeln!(
                csv,
                "{},{},{},{},{}",
                r.index, r.before_acquire, r.after_acquire, r.after_submit, r.after_present
            );
        }
        if let Err(e) = std::fs::write(&path, csv) {
            let _ = writeln!(text, "cannot write {}: {e}", path.display());
        }
        let mut intervals: Vec<u64> = recs
            .windows(2)
            .map(|w| w[1].after_present - w[0].after_present)
            .collect();
        let by_time = intervals.clone();
        intervals.sort_unstable();
        let mean = if intervals.is_empty() {
            0.0
        } else {
            intervals.iter().sum::<u64>() as f64 / intervals.len() as f64 / 1e6
        };
        let (period_ms, period_note) = if out.refresh_mhz > 0 {
            (1e6 / out.refresh_mhz as f64, "from winit")
        } else {
            (
                percentile(&intervals, 0.5),
                "monitor rate unknown, median interval used",
            )
        };
        let late_limit = (period_ms * 1.5 * 1e6) as u64;
        let late = intervals.iter().filter(|&&i| i > late_limit).count();
        let late_in_compile = recs
            .windows(2)
            .zip(&by_time)
            .filter(|(w, i)| {
                **i > late_limit
                    && compiles.iter().any(|&(s, d)| {
                        w[1].after_present >= s && w[1].after_present <= s + d + 50_000_000
                    })
            })
            .count();
        // Rate and missed refreshes: the late rule above cannot see a window that runs steadily at another rate.
        let span_s = match (recs.first(), recs.last()) {
            (Some(a), Some(b)) if recs.len() > 1 => {
                (b.after_present - a.after_present) as f64 / 1e9
            }
            _ => 0.0,
        };
        let achieved_hz = if span_s > 0.0 {
            (recs.len() - 1) as f64 / span_s
        } else {
            0.0
        };
        let winit_hz = out.refresh_mhz as f64 / 1000.0;
        let median_ms = percentile(&intervals, 0.5);
        // winit gives whole hertz on Windows (59.94 comes out as 59): the median interval is the better period
        // when it lies within 2 % of winit's.
        let (rate_period_ms, rate_note) = if winit_hz <= 0.0 {
            (median_ms, "median interval, monitor rate unknown")
        } else if (median_ms - period_ms).abs() <= period_ms * 0.02 {
            (median_ms, "median interval, within 2 % of winit's")
        } else {
            (period_ms, "winit's rate")
        };
        let expected = if span_s > 0.0 {
            (span_s * 1000.0 / rate_period_ms).round() as i64 + 1
        } else {
            0
        };
        let missed = expected - recs.len() as i64;
        let flagged =
            winit_hz > 0.0 && achieved_hz > 0.0 && (achieved_hz - winit_hz).abs() > winit_hz * 0.02;
        let _ = writeln!(text, "window {} ({})", out.index, out.label);
        let _ = writeln!(
            text,
            "  present rate {achieved_hz:.3} Hz beside monitor rate {winit_hz:.3} Hz (winit){}",
            if flagged {
                "  <-- differs by more than 2 %"
            } else {
                ""
            }
        );
        let _ = writeln!(
            text,
            "  refreshes without a new frame: {missed} of {expected} (period from {rate_note}: {rate_period_ms:.3} ms)"
        );
        let mut acq: Vec<u64> = recs
            .iter()
            .map(|r| r.after_acquire - r.before_acquire)
            .collect();
        let mut pres: Vec<u64> = recs
            .iter()
            .map(|r| r.after_present - r.after_submit)
            .collect();
        acq.sort_unstable();
        pres.sort_unstable();
        let _ = writeln!(
            text,
            "  acquire ms: p50 {:.3} p99 {:.3} max {:.3}; present call ms: p50 {:.3} p99 {:.3} max {:.3}",
            percentile(&acq, 0.5),
            percentile(&acq, 0.99),
            percentile(&acq, 1.0),
            percentile(&pres, 0.5),
            percentile(&pres, 0.99),
            percentile(&pres, 1.0)
        );
        let _ = writeln!(
            text,
            "  monitor refresh rate: {} mHz ({period_note}), period {period_ms:.3} ms",
            out.refresh_mhz
        );
        let _ = writeln!(
            text,
            "  frames presented: {}, intervals between presents: {}",
            recs.len(),
            intervals.len()
        );
        let _ = writeln!(
            text,
            "  interval ms: mean {mean:.3} p50 {:.3} p90 {:.3} p99 {:.3} p99.9 {:.3} max {:.3}",
            percentile(&intervals, 0.5),
            percentile(&intervals, 0.9),
            percentile(&intervals, 0.99),
            percentile(&intervals, 0.999),
            percentile(&intervals, 1.0)
        );
        let per_thousand = if intervals.is_empty() {
            0.0
        } else {
            late as f64 * 1000.0 / intervals.len() as f64
        };
        let _ = writeln!(
            text,
            "  late by the CPU clock (interval above 1.5 x period = {:.3} ms): {late} ({per_thousand:.3} per thousand), of them within a compile and 50 ms after: {late_in_compile}",
            late_limit as f64 / 1e6
        );
    }
    if !compiles.is_empty() {
        let mut csv = String::from("start_ns,duration_ns\n");
        let mut durations: Vec<u64> = Vec::new();
        for (s, d) in &compiles {
            let _ = writeln!(csv, "{s},{d}");
            durations.push(*d);
        }
        durations.sort_unstable();
        let _ = std::fs::write(out_dir.join("compile.csv"), csv);
        let _ = writeln!(
            text,
            "compiles: {}, ms: min {:.2} p50 {:.2} max {:.2}",
            compiles.len(),
            percentile(&durations, 0.0),
            percentile(&durations, 0.5),
            percentile(&durations, 1.0)
        );
    }
    let probe = shared.probe_lines.lock().unwrap().clone();
    if !probe.is_empty() {
        let path = out_dir.join("present-feedback.txt");
        match std::fs::write(&path, &probe) {
            Ok(()) => println!("present feedback written to {}", path.display()),
            Err(e) => println!("cannot write {}: {e}", path.display()),
        }
        println!("---- present feedback ----\n{probe}--------------------------");
    }
    println!("---- summary ----\n{text}-----------------");
    let _ = std::fs::write(out_dir.join("summary.txt"), &text);
    let events = shared.events.lock().unwrap().join("\n");
    let _ = std::fs::write(out_dir.join("events.txt"), events);
    println!("written to {}", out_dir.display());
}

// ---------------------------------------------------------------------------------------------------------------
// Windows and the event loop

fn describe(m: &MonitorHandle) -> (String, u32, String) {
    let name = m
        .name()
        .map(|n| n.to_string())
        .unwrap_or_else(|| "?".into());
    let (rate, size) = match m.current_video_mode() {
        Some(v) => (
            v.refresh_rate_millihertz().map_or(0, |r| r.get()),
            format!("{}x{}", v.size().width, v.size().height),
        ),
        None => (0, "?".into()),
    };
    let pos = m
        .position()
        .map_or("?".into(), |p| format!("{},{}", p.x, p.y));
    (
        name.clone(),
        rate,
        format!(
            "{name} at {pos}, {size}, {} mHz, scale {}",
            rate,
            m.scale_factor()
        ),
    )
}

struct App {
    opts: Opts,
    proxy: EventLoopProxy,
    shared: Option<Arc<Shared>>,
    outputs: Vec<Arc<Output>>,
    done: Arc<AtomicBool>,
    failed: Option<String>,
    error: Arc<Mutex<Option<String>>>,
}

impl App {
    fn setup(&mut self, event_loop: &dyn ActiveEventLoop) -> Result<(), String> {
        let monitors: Vec<MonitorHandle> = event_loop.available_monitors().collect();
        if self.opts.list {
            for (i, m) in monitors.iter().enumerate() {
                println!("monitor {i}: {}", describe(m).2);
            }
            return Ok(());
        }
        std::fs::create_dir_all(&self.opts.out)
            .map_err(|e| format!("{}: {e}", self.opts.out.display()))?;
        println!("output folder: {}", self.opts.out.display());
        let mut windows: Vec<(Box<dyn Window>, String, u32)> = Vec::new();
        if self.opts.windowed {
            let rate = monitors.first().map_or(0, |m| describe(m).1);
            for i in 0..self.opts.windows {
                let attrs = WindowAttributes::default()
                    .with_title(format!("s3-outputs window {i}"))
                    .with_window_level(WindowLevel::AlwaysOnTop)
                    .with_surface_size(winit::dpi::PhysicalSize::new(640u32, 360u32));
                let w = event_loop
                    .create_window(attrs)
                    .map_err(|e| format!("create_window: {e}"))?;
                windows.push((w, format!("windowed {i}"), rate));
            }
        } else {
            let chosen: Vec<usize> = match &self.opts.monitors {
                Some(list) => list.clone(),
                None => (0..monitors.len()).collect(),
            };
            for i in chosen {
                let m = monitors.get(i).ok_or(format!(
                    "no monitor {i}; --list shows {} monitors",
                    monitors.len()
                ))?;
                let (_, rate, label) = describe(m);
                let attrs = WindowAttributes::default()
                    .with_title(format!("s3-outputs monitor {i}"))
                    .with_decorations(false)
                    .with_window_level(WindowLevel::AlwaysOnTop)
                    .with_fullscreen(Some(Fullscreen::Borderless(Some(m.clone()))));
                let w = event_loop
                    .create_window(attrs)
                    .map_err(|e| format!("create_window: {e}"))?;
                windows.push((w, format!("monitor {i}: {label}"), rate));
            }
        }
        if windows.is_empty() {
            return Err("no window to open".into());
        }
        for (i, (w, label, rate)) in windows.into_iter().enumerate() {
            let size = w.surface_size();
            self.outputs.push(Arc::new(Output {
                index: i,
                window: Arc::from(w),
                label,
                refresh_mhz: rate,
                size: AtomicU64::new(((size.width as u64) << 32) | size.height as u64),
            }));
        }
        let gpu = Gpu::new(&self.opts, &self.outputs[0].window, 0)?;
        println!("adapter: {:?}", gpu.adapter.get_info());
        let shared = Arc::new(Shared {
            opts: self.opts.clone(),
            gpu: RwLock::new(Arc::new(gpu)),
            recover: Mutex::new(()),
            events: Mutex::new(Vec::new()),
            compiles: Mutex::new(Vec::new()),
            stop: AtomicBool::new(false),
            destroyed_at: AtomicU64::new(0),
            probe_lines: Mutex::new(String::new()),
        });
        let mut renderers = Vec::new();
        for out in &self.outputs {
            let gpu = shared.gpu.read().unwrap().clone();
            renderers.push(Renderer::new(&shared, out.clone(), gpu, 0)?);
        }
        let mut threads = Vec::new();
        if self.opts.threads != Threads::PerWindow {
            let s = shared.clone();
            threads.push(thread::spawn(move || render_thread(s, renderers)));
        } else {
            for r in renderers {
                let s = shared.clone();
                threads.push(thread::spawn(move || render_thread(s, vec![r])));
            }
        }
        let mut helpers = Vec::new();
        if let Some(every) = self.opts.compile_every {
            let s = shared.clone();
            helpers.push(thread::spawn(move || compile_thread(s, every)));
        }
        if let Some(after) = self.opts.destroy_after {
            let s = shared.clone();
            helpers.push(thread::spawn(move || destroy_thread(s, after)));
        }
        // The supervisor ends the run, collects the frame records and writes the summary.
        let s = shared.clone();
        let proxy = self.proxy.clone();
        let done = self.done.clone();
        let duration = self.opts.duration;
        thread::spawn(move || {
            sleep_or_stop(&s, duration);
            s.stop.store(true, Ordering::SeqCst);
            let mut results = Vec::new();
            for t in threads {
                match t.join() {
                    Ok(mut r) => results.append(&mut r),
                    Err(_) => eprintln!("a render thread panicked"),
                }
            }
            for h in helpers {
                let _ = h.join();
            }
            results.sort_by_key(|(o, _)| o.index);
            finish(&s, results);
            done.store(true, Ordering::SeqCst);
            proxy.wake_up();
        });
        self.shared = Some(shared);
        Ok(())
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.shared.is_some() || self.failed.is_some() {
            return;
        }
        let listed = self.opts.list;
        if let Err(e) = self.setup(event_loop) {
            eprintln!("error: {e}");
            *self.error.lock().unwrap() = Some(e.clone());
            self.failed = Some(e);
            event_loop.exit();
        } else if listed {
            event_loop.exit();
        }
    }

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.done.load(Ordering::SeqCst) {
            event_loop.exit();
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &dyn ActiveEventLoop,
        id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested
            | WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(KeyCode::Escape),
                        state: ElementState::Pressed,
                        ..
                    },
                ..
            } => {
                if let Some(s) = &self.shared {
                    s.stop.store(true, Ordering::SeqCst);
                }
            }
            WindowEvent::SurfaceResized(size) => {
                if let Some(o) = self.outputs.iter().find(|o| o.window.id() == id) {
                    o.size.store(
                        ((size.width as u64) << 32) | size.height as u64,
                        Ordering::Relaxed,
                    );
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let _ = now_ns();
    print_qpc_origin();
    let event_loop = match EventLoop::new() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("event loop: {e}");
            std::process::exit(1);
        }
    };
    let error = Arc::new(Mutex::new(None));
    let app = App {
        error: error.clone(),
        opts,
        proxy: event_loop.create_proxy(),
        shared: None,
        outputs: Vec::new(),
        done: Arc::new(AtomicBool::new(false)),
        failed: None,
    };
    let result = event_loop.run_app(Box::new(app));
    let _ = std::io::stdout().flush();
    if let Err(e) = result {
        eprintln!("event loop: {e}");
        std::process::exit(1);
    }
    // A failure in setup was printed where it happened; it ends the process with 1.
    if error.lock().unwrap().is_some() {
        std::process::exit(1);
    }
}
