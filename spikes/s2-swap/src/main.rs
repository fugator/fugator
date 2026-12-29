//! Spike S2 (ADR-0084): swap a compute kernel while the picture runs. See README.md for the runs.

mod args;
mod clock;
mod kernels;
mod report;
mod shaders;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use clock::Clock;
use kernels::{Compiler, Swap, kernel_path, ms};
use report::{FrameRow, SwapRow, Totals, VerifyRow};
use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

const WORKGROUP: u32 = 64;

fn main() {
    let args = match args::parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };
    if args.cpu_only {
        if let Err(e) =
            kernels::cpu_only(&args.kernel_dir, args.kernels, args.particles, args.repeat)
        {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
        return;
    }
    println!("kernels: {}", args.kernel_dir.display());
    println!("output:  {}", args.out.display());
    if let Err(e) = std::fs::create_dir_all(&args.out) {
        eprintln!("error: cannot create output folder: {e}");
        std::process::exit(1);
    }
    if let Err(e) = kernels::write_all(&args.kernel_dir, args.kernels, args.particles) {
        eprintln!("error: cannot write kernels: {e}");
        std::process::exit(1);
    }
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let app = App { args, gpu: None };
    event_loop.run_app(Box::new(app)).expect("run");
}

struct App {
    args: args::Args,
    gpu: Option<Gpu>,
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        let attrs = WindowAttributes::default()
            .with_title("s2-swap")
            .with_surface_size(winit::dpi::LogicalSize::new(1280.0, 720.0));
        let window: Arc<dyn Window> = Arc::from(event_loop.create_window(attrs).expect("window"));
        match Gpu::new(&self.args, window.clone()) {
            Ok(gpu) => {
                window.request_redraw();
                self.gpu = Some(gpu);
            }
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        _id: WindowId,
        event: WindowEvent,
    ) {
        let Some(gpu) = self.gpu.as_mut() else { return };
        match event {
            WindowEvent::CloseRequested => {
                gpu.finish(&self.args);
                event_loop.exit();
            }
            WindowEvent::SurfaceResized(size) => gpu.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                if gpu.frame(&self.args) {
                    gpu.finish(&self.args);
                    event_loop.exit();
                } else {
                    gpu.window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

struct Gpu {
    window: Arc<dyn Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    compiler: Compiler,
    cache_path: Option<std::path::PathBuf>,
    buffer: wgpu::Buffer,
    params: wgpu::Buffer,
    compute_bg: wgpu::BindGroup,
    render_bg: wgpu::BindGroup,
    render_pipeline: wgpu::RenderPipeline,
    pipelines: Vec<wgpu::ComputePipeline>,
    rx: Receiver<Swap>,
    stop: Arc<AtomicBool>,
    errors: Arc<AtomicU32>,
    run_start: Instant,
    last_frame: Option<Instant>,
    clock: Clock,
    nonce: u32,
    cache_state: String,
    dx12_compiler: String,
    acquire_fails: [u32; 5],
    frames: Vec<FrameRow>,
    swaps: Vec<SwapRow>,
    verifies: Vec<VerifyRow>,
    period_ms: f64,
    startup: String,
    adapter: String,
}

impl Gpu {
    fn new(args: &args::Args, window: Arc<dyn Window>) -> Result<Gpu, String> {
        let backends = if args.dx12 {
            wgpu::Backends::DX12
        } else {
            wgpu::Backends::VULKAN
        };
        let mut desc = wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        };
        let dx12_compiler = if args.dx12 {
            // Always set explicitly: wgpu's own default (Auto) takes DXC when a dxcompiler.dll is found on the
            // search path of the machine, and the WGPU_DX12_COMPILER variable would override a default.
            desc.backend_options.dx12.shader_compiler = match &args.dx12_compiler {
                args::Dx12Compiler::Fxc => wgpu::Dx12Compiler::Fxc,
                args::Dx12Compiler::Dxc(path) => {
                    if path != "dxcompiler.dll" && !std::path::Path::new(path).is_file() {
                        return Err(format!("--dx12-compiler: {path} is not a file"));
                    }
                    wgpu::Dx12Compiler::DynamicDxc {
                        dxc_path: path.clone(),
                    }
                }
            };
            args.dx12_compiler.text()
        } else {
            "n/a (backend vulkan)".to_string()
        };
        println!("dx12 shader compiler: {dx12_compiler}");
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| format!("surface: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| {
            let hint = if args.dx12 && matches!(args.dx12_compiler, args::Dx12Compiler::Dxc(_)) {
                " (with --dx12-compiler dxc this also means dxcompiler.dll could not be loaded; it needs the version named in the README, and dxil.dll beside it)"
            } else {
                ""
            };
            format!("no adapter for {backends:?}: {e}{hint}")
        })?;
        let info = adapter.get_info();
        let adapter_text = format!(
            "{} ({:?}, driver {} {})",
            info.name, info.backend, info.driver, info.driver_info
        );
        println!("adapter: {adapter_text}");

        let mut use_cache = args.cache;
        if use_cache && !adapter.features().contains(wgpu::Features::PIPELINE_CACHE) {
            eprintln!("warning: this adapter has no PIPELINE_CACHE; running with --cache off");
            use_cache = false;
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("s2"),
            required_features: if use_cache {
                wgpu::Features::PIPELINE_CACHE
            } else {
                wgpu::Features::empty()
            },
            ..Default::default()
        }))
        .map_err(|e| format!("device: {e}"))?;

        let (cache, cache_path, cache_state) = if use_cache {
            load_cache(&device, &info, args)
        } else {
            (None, None, "off".to_string())
        };
        println!("pipeline cache: {cache_state}");
        let clock = Clock::new();
        println!(
            "clock: QueryPerformanceCounter ticks, {} per second (same clock as PresentMon --qpc_time)",
            clock.frequency
        );
        let nonce = nonce();
        println!("run nonce: {nonce} (mixed into every edited kernel source)");

        // One explicit layout for all kernels: a new pipeline fits the existing bind group.
        let compute_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("compute bgl"),
            entries: &[
                bgl_entry(
                    0,
                    wgpu::ShaderStages::COMPUTE,
                    wgpu::BufferBindingType::Storage { read_only: false },
                ),
                bgl_entry(
                    1,
                    wgpu::ShaderStages::COMPUTE,
                    wgpu::BufferBindingType::Uniform,
                ),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("compute layout"),
            bind_group_layouts: &[Some(&compute_bgl)],
            immediate_size: 0,
        });

        let n = args.particles as usize;
        let mut seed = 12345u32;
        let mut rnd = move || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
        };
        let initial: Vec<[f32; 4]> = (0..n)
            .map(|_| [rnd(), rnd(), rnd() * 0.1, rnd() * 0.1])
            .collect();
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("particles"),
            contents: bytemuck::cast_slice(&initial),
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("params"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let compute_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("compute bg"),
            layout: &compute_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: params.as_entire_binding(),
                },
            ],
        });

        let mut config = surface
            .get_default_config(&adapter, 1280, 720)
            .ok_or("surface not supported by the adapter")?;
        config.present_mode = match args.present.as_str() {
            "mailbox" => wgpu::PresentMode::Mailbox,
            "immediate" => wgpu::PresentMode::Immediate,
            _ => wgpu::PresentMode::Fifo,
        };
        config.desired_maximum_frame_latency = args.frame_latency;
        let size = window.surface_size();
        config.width = size.width.max(1);
        config.height = size.height.max(1);
        surface.configure(&device, &config);

        let (render_pipeline, render_bg) = shaders::render(&device, &buffer, config.format);

        // Startup: every kernel compiled once on this thread (this is the cold or warm start).
        let compiler = Compiler {
            device: device.clone(),
            layout,
            cache,
            seen: Default::default(),
        };
        let t0 = Instant::now();
        let (mut module_ms, mut pipeline_ms) = (0.0, 0.0);
        let mut pipelines = Vec::new();
        for i in 0..args.kernels {
            let (p, _, m, pl, _) = compiler.build(&kernel_path(&args.kernel_dir, i))?;
            module_ms += m;
            pipeline_ms += pl;
            pipelines.push(p);
        }
        let startup = format!(
            "startup: {} kernels, wall {:.1} ms, create_shader_module {module_ms:.1} ms, create_compute_pipeline {pipeline_ms:.1} ms, cache {}",
            args.kernels,
            ms(t0.elapsed()),
            if compiler.cache.is_some() {
                if args.cold { "on (cold)" } else { "on" }
            } else {
                "off"
            }
        );
        println!("{startup}");

        let period_ms = args.period_ms.unwrap_or_else(|| {
            let mhz = window
                .current_monitor()
                .and_then(|m| m.current_video_mode())
                .and_then(|v| v.refresh_rate_millihertz());
            match mhz {
                Some(mhz) => 1_000_000.0 / mhz.get() as f64,
                None => {
                    eprintln!(
                        "warning: no refresh rate from winit; assuming 60 Hz (use --period-ms)"
                    );
                    1000.0 / 60.0
                }
            }
        });
        println!(
            "frame period: {period_ms:.3} ms (limit for the summary: {:.3} ms)",
            period_ms * 1.5
        );

        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let errors = Arc::new(AtomicU32::new(0));
        {
            let cfg = kernels::WatchCfg {
                dir: args.kernel_dir.clone(),
                n: args.kernels,
                poll: Duration::from_millis(args.poll_ms),
                stop: stop.clone(),
                errors: errors.clone(),
            };
            let c = compiler.clone();
            std::thread::spawn(move || kernels::watcher(cfg, c, tx));
        }
        if args.auto_edit_every > 0.0 {
            let cfg = kernels::EditCfg {
                dir: args.kernel_dir.clone(),
                n: args.kernels,
                particles: args.particles,
                first: args.auto_edit_first,
                every: args.auto_edit_every,
                count: args.auto_edit_count,
                nonce,
            };
            let stop = stop.clone();
            std::thread::spawn(move || kernels::auto_edit(cfg, stop));
        }

        Ok(Gpu {
            window,
            surface,
            config,
            device,
            queue,
            compiler,
            cache_path,
            buffer,
            params,
            compute_bg,
            render_bg,
            render_pipeline,
            pipelines,
            rx,
            stop,
            errors,
            run_start: Instant::now(),
            last_frame: None,
            clock,
            nonce,
            cache_state,
            dx12_compiler,
            acquire_fails: [0; 5],
            frames: Vec::new(),
            swaps: Vec::new(),
            verifies: Vec::new(),
            period_ms,
            startup,
            adapter: adapter_text,
        })
    }

    fn resize(&mut self, w: u32, h: u32) {
        if w > 0 && h > 0 {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// One frame. Returns true when the run is over.
    fn frame(&mut self, args: &args::Args) -> bool {
        let t0 = Instant::now();
        if t0.duration_since(self.run_start).as_secs_f64() >= args.duration {
            return true;
        }

        let tex = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            fail => {
                // No frame is drawn and nothing is consumed: swaps stay in the channel for the next frame, and
                // `last_frame` stays, so the next interval shows the gap.
                let (slot, name) = match fail {
                    wgpu::CurrentSurfaceTexture::Outdated => (0, "outdated"),
                    wgpu::CurrentSurfaceTexture::Lost => (1, "lost"),
                    wgpu::CurrentSurfaceTexture::Timeout => (2, "timeout"),
                    wgpu::CurrentSurfaceTexture::Occluded => (3, "occluded"),
                    _ => (4, "validation"),
                };
                self.acquire_fails[slot] += 1;
                let n = self.acquire_fails[slot];
                if n == 1 || n.is_multiple_of(100) {
                    eprintln!("get_current_texture gave no image ({name}), {n} time(s) so far");
                }
                if slot <= 1 {
                    self.surface.configure(&self.device, &self.config);
                }
                return false;
            }
        };
        let t_acquired = Instant::now();
        let interval = self.last_frame.map_or(0.0, |l| ms(t0 - l));
        self.last_frame = Some(t0);

        // The frame boundary: an image is in hand, nothing of the frame is encoded yet. All batches that are ready
        // are swapped now; buffer and bind groups stay.
        let index = self.frames.len() as u64;
        let mut applied: Vec<(Swap, Instant)> = Vec::new();
        while let Ok(swap) = self.rx.try_recv() {
            if args.verify_state {
                let before = self.checksum();
                if args.verify_control {
                    // Control: one value changes between the two copies; the check must see it.
                    self.queue
                        .write_buffer(&self.buffer, 0, &7.0f32.to_le_bytes());
                }
                for (i, p) in &swap.pipelines {
                    self.pipelines[*i as usize] = p.clone();
                }
                let after = self.checksum();
                let row = VerifyRow {
                    frame: index,
                    before,
                    after,
                };
                println!(
                    "verify-state at frame {index}: before {before:016x} after {after:016x} {}",
                    if row.equal() { "equal" } else { "DIFFERENT" }
                );
                self.verifies.push(row);
            } else {
                for (i, p) in &swap.pipelines {
                    self.pipelines[*i as usize] = p.clone();
                }
            }
            applied.push((swap, Instant::now()));
        }
        let t_ready = Instant::now();

        let time = t0.duration_since(self.run_start).as_secs_f32();
        self.queue.write_buffer(
            &self.params,
            0,
            bytemuck::cast_slice(&[1.0f32 / 60.0, time, 0.0, 0.0]),
        );
        let view = tex.texture.create_view(&Default::default());
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_bind_group(0, &self.compute_bg, &[]);
            let per = args.particles / args.kernels;
            for (i, p) in self.pipelines.iter().enumerate() {
                let count = if i as u32 + 1 == args.kernels {
                    args.particles - per * i as u32
                } else {
                    per
                };
                pass.set_pipeline(p);
                pass.dispatch_workgroups(count.div_ceil(WORKGROUP).max(1), 1, 1);
            }
        }
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.render_pipeline);
            pass.set_bind_group(0, &self.render_bg, &[]);
            pass.draw(0..args.particles, 0..1);
        }
        self.queue.submit([enc.finish()]);
        let t_submitted = Instant::now();
        self.window.pre_present_notify();
        self.queue.present(tex);
        let t_end = Instant::now();

        let q = |i: Instant| self.clock.ticks(i);
        let r = |i: Instant| i.saturating_duration_since(self.run_start).as_secs_f64();
        for (swap, applied_at) in applied {
            self.swaps.push(SwapRow {
                files: swap
                    .files
                    .iter()
                    .map(|f| format!("k{f:03}"))
                    .collect::<Vec<_>>()
                    .join("+"),
                count: swap.files.len(),
                seen_before: swap.seen_before,
                save_qpc: q(swap.save),
                detected_qpc: q(swap.detected),
                applied_qpc: q(applied_at),
                present_end_qpc: q(t_end),
                save_to_detect_ms: ms(swap.detected.saturating_duration_since(swap.save)),
                batch_wait_ms: ms(swap.closed - swap.detected),
                times: swap.times,
                module_ms: swap.module_ms,
                pipeline_ms: swap.pipeline_ms,
                compile_wall_ms: ms(swap.sent - swap.closed),
                wait_for_frame_ms: ms(applied_at.saturating_duration_since(swap.sent)),
                frame: index,
                save_to_present_end_ms: ms(t_end.saturating_duration_since(swap.save)),
                detected_s: r(swap.detected),
                presented_s: r(t_end),
            });
        }
        self.frames.push(FrameRow {
            start_qpc: q(t0),
            submitted_qpc: q(t_submitted),
            present_end_qpc: q(t_end),
            start_s: r(t0),
            interval_ms: interval,
            cpu_ms: ms(t_end - t0),
            acquire_ms: ms(t_acquired - t0),
            encode_submit_ms: ms(t_submitted - t_ready),
            present_ms: ms(t_end - t_submitted),
        });
        false
    }

    /// Copies the buffer to a staging buffer and hashes it (stalls; only with --verify-state).
    fn checksum(&self) -> u64 {
        let size = self.buffer.size();
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("staging"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_buffer_to_buffer(&self.buffer, 0, &staging, 0, size);
        self.queue.submit([enc.finish()]);
        let (tx, rx) = channel();
        staging.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = tx.send(r);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        rx.recv().expect("map callback").expect("map");
        let hash = {
            let data = staging.get_mapped_range(..).expect("mapped range");
            let mut h = 0xcbf29ce484222325u64;
            for chunk in data.chunks_exact(8) {
                h = (h ^ u64::from_le_bytes(chunk.try_into().expect("8 bytes")))
                    .wrapping_mul(0x100000001b3);
            }
            h
        };
        staging.unmap();
        hash
    }

    /// Stops the threads, writes the CSV files and the summary, saves the cache.
    fn finish(&mut self, args: &args::Args) {
        self.stop.store(true, Ordering::Relaxed);
        if let (Some(cache), Some(path)) = (&self.compiler.cache, &self.cache_path) {
            match cache.get_data() {
                Some(data) => match kernels::write_file(path, &data) {
                    Ok(()) => println!(
                        "pipeline cache saved: {} ({} bytes)",
                        path.display(),
                        data.len()
                    ),
                    Err(e) => eprintln!("cannot save the pipeline cache: {e}"),
                },
                None => eprintln!("the pipeline cache gave no data"),
            }
        }
        let header = format!(
            "adapter: {}\n{}\nparticles {}, kernels {}, present {}, backend {}, dx12 shader compiler {}, pipeline cache: {}, verify-state {}, auto-edit every {} s x {}, run nonce {} (the driver's own shader cache is not switched off by this program)",
            self.adapter,
            self.startup,
            args.particles,
            args.kernels,
            args.present,
            if args.dx12 { "dx12" } else { "vulkan" },
            self.dx12_compiler,
            self.cache_state,
            args.verify_state,
            args.auto_edit_every,
            args.auto_edit_count,
            self.nonce
        );
        let totals = Totals {
            header,
            period_ms: self.period_ms,
            compile_errors: self.errors.load(Ordering::Relaxed),
            unapplied: self.rx.try_iter().count(),
            acquire_fails: self.acquire_fails,
            qpc_frequency: self.clock.frequency,
        };
        report::write(args, &totals, &self.frames, &self.swaps, &self.verifies);
    }
}

fn bgl_entry(
    binding: u32,
    vis: wgpu::ShaderStages,
    ty: wgpu::BufferBindingType,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// A number that differs from run to run: the clock, mixed.
fn nonce() -> u32 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let x = (nanos as u64) ^ ((nanos >> 64) as u64) ^ u64::from(std::process::id()) << 32;
    let x = (x ^ (x >> 33)).wrapping_mul(0xff51afd7ed558ccd);
    ((x ^ (x >> 29)) >> 16) as u32
}

type CacheLoad = (
    Option<wgpu::PipelineCache>,
    Option<std::path::PathBuf>,
    String,
);

/// Creates the pipeline cache, with the data of the file in the kernel folder unless `--cold`. The third value says
/// what happened: no file, accepted, or rejected by wgpu (then the cache starts empty).
fn load_cache(device: &wgpu::Device, info: &wgpu::AdapterInfo, args: &args::Args) -> CacheLoad {
    let Some(key) = wgpu::util::pipeline_cache_key(info) else {
        eprintln!("warning: no pipeline cache key for this backend; running with --cache off");
        return (None, None, "off (no cache key for this backend)".into());
    };
    let path = args.kernel_dir.join(key);
    if args.cold {
        let _ = std::fs::remove_file(&path);
    }
    let data = std::fs::read(&path).ok().filter(|d| !d.is_empty());
    let create = |data: Option<&[u8]>| {
        // SAFETY: the data is either None or the bytes `PipelineCache::get_data` returned in an earlier run of this
        // program for the same adapter and driver (the file name carries the key, the file is written through a
        // rename). `fallback: false` makes wgpu report data it does not accept instead of using it; the caller
        // then starts an empty cache.
        unsafe {
            device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
                label: Some("s2 cache"),
                data,
                fallback: false,
            })
        }
    };
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let cache = create(data.as_deref());
    let rejected = pollster::block_on(scope.pop());
    let file = path.display();
    let (cache, state) = match (&data, rejected) {
        (None, _) => (create(None), format!("on, no file, started empty ({file})")),
        (Some(d), None) => (cache, format!("on, accepted {} bytes ({file})", d.len())),
        (Some(d), Some(e)) => (
            create(None),
            format!(
                "on, REJECTED {} bytes ({}), started empty ({file})",
                d.len(),
                e.to_string()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        ),
    };
    (Some(cache), Some(path), state)
}
