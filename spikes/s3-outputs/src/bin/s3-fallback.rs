//! S3 fallback picture: one borderless fullscreen window per chosen monitor with a still picture (a calm pattern
//! and the word FALLBACK drawn with quads). It redraws only when the system asks for it. Start it before s3-outputs,
//! then kill s3-outputs: the picture must show where the desktop would otherwise be.

use std::collections::HashMap;
use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::monitor::{Fullscreen, MonitorHandle};
use winit::window::{Window, WindowAttributes, WindowId};

const HELP: &str = "\
s3-fallback: a still fallback picture on every chosen monitor.

USAGE: s3-fallback [FLAGS]

  --list                 print the monitors and exit
  --monitors all|0,2     monitors to open a window on, by the index of --list (default: all)
  --windowed             open normal windows instead of fullscreen ones
  --windows N            with --windowed: the number of windows (default 1)
  --help                 this text

Escape in a window ends the program.
";

const SHADER: &str = "
struct V { @location(0) pos: vec2<f32>, @location(1) color: vec3<f32> };
struct O { @builtin(position) pos: vec4<f32>, @location(0) color: vec3<f32> };
@vertex fn vs(v: V) -> O { var o: O; o.pos = vec4<f32>(v.pos, 0.0, 1.0); o.color = v.color; return o; }
@fragment fn fs(o: O) -> @location(0) vec4<f32> { return vec4<f32>(o.color, 1.0); }
";

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 2],
    color: [f32; 3],
}

// 5x7 glyphs of F A L B C K, one row per entry, the left column is bit 4.
const GLYPHS: [[u8; 7]; 6] = [
    [
        0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
    ],
    [
        0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
    ],
    [
        0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
    ],
    [
        0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
    ],
    [
        0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
    ],
    [
        0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
    ],
];
const WORD: [usize; 8] = [0, 1, 2, 2, 3, 1, 4, 5];

/// A rectangle in pixels, as two triangles in clip space.
fn quad(v: &mut Vec<Vertex>, (w, h): (f32, f32), [x, y, qw, qh]: [f32; 4], color: [f32; 3]) {
    let (x0, x1) = (x / w * 2.0 - 1.0, (x + qw) / w * 2.0 - 1.0);
    let (y0, y1) = (1.0 - y / h * 2.0, 1.0 - (y + qh) / h * 2.0);
    for p in [[x0, y0], [x1, y0], [x0, y1], [x0, y1], [x1, y0], [x1, y1]] {
        v.push(Vertex { pos: p, color });
    }
}

fn picture(w: f32, h: f32) -> Vec<Vertex> {
    let mut v = Vec::new();
    // Calm background: horizontal bands from dark blue to a little lighter.
    let bands = 12;
    for i in 0..bands {
        let t = i as f32 / bands as f32;
        let color = [0.04 + 0.04 * t, 0.06 + 0.05 * t, 0.16 + 0.10 * t];
        quad(
            &mut v,
            (w, h),
            [0.0, h * t, w, h / bands as f32 + 1.0],
            color,
        );
    }
    // The word: 8 letters of 5x7 cells, one cell of space between letters.
    let cell = (w / (8.0 * 6.0 + 4.0)).min(h / 14.0);
    let total = 8.0 * 6.0 * cell - cell;
    let (x0, y0) = ((w - total) / 2.0, (h - 7.0 * cell) / 2.0);
    for (n, &g) in WORD.iter().enumerate() {
        for (row, bits) in GLYPHS[g].iter().enumerate() {
            for col in 0..5 {
                if bits >> (4 - col) & 1 == 1 {
                    let x = x0 + (n as f32 * 6.0 + col as f32) * cell;
                    let y = y0 + row as f32 * cell;
                    quad(
                        &mut v,
                        (w, h),
                        [x, y, cell * 0.92, cell * 0.92],
                        [0.92, 0.92, 0.85],
                    );
                }
            }
        }
    }
    v
}

struct Win {
    window: Arc<dyn Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
}

struct App {
    list: bool,
    windowed: bool,
    windows: usize,
    monitors: Option<Vec<usize>>,
    wins: HashMap<WindowId, Win>,
    gpu: Option<Gpu>,
    started: bool,
    error: Arc<std::sync::Mutex<Option<String>>>,
}

impl App {
    fn setup(&mut self, event_loop: &dyn ActiveEventLoop) -> Result<(), String> {
        let monitors: Vec<MonitorHandle> = event_loop.available_monitors().collect();
        if self.list {
            for (i, m) in monitors.iter().enumerate() {
                let mode = m.current_video_mode();
                println!(
                    "monitor {i}: {} {}x{} {} mHz",
                    m.name()
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| "?".into()),
                    mode.map_or(0, |v| v.size().width),
                    mode.map_or(0, |v| v.size().height),
                    mode.and_then(|v| v.refresh_rate_millihertz())
                        .map_or(0, |r| r.get())
                );
            }
            return Ok(());
        }
        let mut windows: Vec<Arc<dyn Window>> = Vec::new();
        if self.windowed {
            for i in 0..self.windows {
                let attrs = WindowAttributes::default().with_title(format!("s3-fallback {i}"));
                windows.push(Arc::from(
                    event_loop.create_window(attrs).map_err(|e| e.to_string())?,
                ));
            }
        } else {
            let chosen: Vec<usize> = self
                .monitors
                .clone()
                .unwrap_or_else(|| (0..monitors.len()).collect());
            for i in chosen {
                let m = monitors.get(i).ok_or(format!("no monitor {i}"))?;
                let attrs = WindowAttributes::default()
                    .with_title(format!("s3-fallback monitor {i}"))
                    .with_decorations(false)
                    .with_fullscreen(Some(Fullscreen::Borderless(Some(m.clone()))));
                windows.push(Arc::from(
                    event_loop.create_window(attrs).map_err(|e| e.to_string())?,
                ));
            }
        }
        if windows.is_empty() {
            return Err("no window to open".into());
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let mut surfaces = Vec::new();
        for w in &windows {
            surfaces.push(
                instance
                    .create_surface(w.clone())
                    .map_err(|e| e.to_string())?,
            );
        }
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surfaces[0]),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|e| e.to_string())?;
        let caps = surfaces[0].get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.remove_srgb_suffix() == *f)
            .or(caps.formats.first().copied())
            .ok_or("no surface format")?;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        let attrs = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 8,
                shader_location: 1,
            },
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attrs,
                })],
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
        });
        for (window, surface) in windows.into_iter().zip(surfaces) {
            let size = window.surface_size();
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                color_space: wgpu::SurfaceColorSpace::Auto,
                width: size.width.max(1),
                height: size.height.max(1),
                present_mode: wgpu::PresentMode::Fifo,
                desired_maximum_frame_latency: 2,
                alpha_mode: caps.alpha_modes.first().copied().unwrap_or_default(),
                view_formats: vec![],
            };
            surface.configure(&device, &config);
            window.request_redraw();
            self.wins.insert(
                window.id(),
                Win {
                    window,
                    surface,
                    config,
                },
            );
        }
        self.gpu = Some(Gpu {
            device,
            queue,
            pipeline,
        });
        Ok(())
    }

    fn draw(&mut self, id: WindowId) {
        let (Some(gpu), Some(win)) = (self.gpu.as_ref(), self.wins.get_mut(&id)) else {
            return;
        };
        let tex = match win.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                win.surface.configure(&gpu.device, &win.config);
                win.window.request_redraw();
                return;
            }
            _ => {
                // Timeout, Occluded or Validation: try again, or a window that starts covered never draws.
                win.window.request_redraw();
                return;
            }
        };
        let vertices = picture(win.config.width as f32, win.config.height as f32);
        let vbuf = wgpu::util::DeviceExt::create_buffer_init(
            &gpu.device,
            &wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            },
        );
        let view = tex
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = gpu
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
            pass.set_pipeline(&gpu.pipeline);
            pass.set_vertex_buffer(0, vbuf.slice(..));
            pass.draw(0..vertices.len() as u32, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        win.window.pre_present_notify();
        gpu.queue.present(tex);
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.started {
            return;
        }
        self.started = true;
        event_loop.set_control_flow(ControlFlow::Wait);
        if let Err(e) = self.setup(event_loop) {
            eprintln!("error: {e}");
            *self.error.lock().unwrap() = Some(e);
            event_loop.exit();
        } else if self.list {
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, id: WindowId, event: WindowEvent) {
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
                event_loop.exit();
            }
            WindowEvent::SurfaceResized(size) => {
                if let (Some(gpu), Some(win)) = (self.gpu.as_ref(), self.wins.get_mut(&id)) {
                    win.config.width = size.width.max(1);
                    win.config.height = size.height.max(1);
                    win.surface.configure(&gpu.device, &win.config);
                    win.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.draw(id),
            _ => {}
        }
    }
}

fn main() {
    let mut app = App {
        list: false,
        windowed: false,
        windows: 1,
        monitors: None,
        wins: HashMap::new(),
        gpu: None,
        started: false,
        error: Arc::new(std::sync::Mutex::new(None)),
    };
    let error = app.error.clone();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--help" | "-h" => {
                print!("{HELP}");
                return;
            }
            "--list" => app.list = true,
            "--windowed" => app.windowed = true,
            "--windows" => match args.next().and_then(|v| v.parse().ok()) {
                Some(n) => app.windows = n,
                None => {
                    eprintln!("--windows needs a number");
                    std::process::exit(2);
                }
            },
            "--monitors" => {
                let v = args.next().unwrap_or_default();
                if v != "all" {
                    let parsed: Result<Vec<usize>, _> =
                        v.split(',').map(|p| p.trim().parse()).collect();
                    match parsed {
                        Ok(list) => app.monitors = Some(list),
                        Err(e) => {
                            eprintln!("--monitors {v:?}: {e}");
                            std::process::exit(2);
                        }
                    }
                }
            }
            other => {
                eprintln!("unknown flag {other}; see --help");
                std::process::exit(2);
            }
        }
    }
    let event_loop = match EventLoop::new() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("event loop: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = event_loop.run_app(Box::new(app)) {
        eprintln!("event loop: {e}");
        std::process::exit(1);
    }
    if error.lock().unwrap().is_some() {
        std::process::exit(1);
    }
}
