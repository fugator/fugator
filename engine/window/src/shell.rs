//! The window itself, as the system gives it: it hands on what happens there to the desk, and draws what the desk shows.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use egui::{FontDefinitions, ViewportId};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowId};

use fugator::command::Opens;

use crate::desk::{Asked, Desk};
use crate::fonts;
use crate::paint::{Painter, Target};
use crate::performer::{Call, Performer};

/// How large the window is at first, in points.
const SIZE: LogicalSize<f64> = LogicalSize::new(1280.0, 720.0);

/// How long it waits before it looks for a GPU again after one went.
const PAUSE: Duration = Duration::from_millis(500);

/// Opens the window, lets the program perform on a device that is opened so, and comes back when the window is closed.
pub fn show(call: &Call, opens: Option<Opens>) -> Result<(), String> {
    let fonts = fonts::of_this_computer()?;
    let events = EventLoop::with_user_event().build();
    let events = events.map_err(|e| format!("no window opens here: {e}"))?;
    let wakes = events.create_proxy();
    let performer = Performer::of(call, opens, move || {
        // It fails only where the window is gone.
        let _ = wakes.send_event(());
    })?;
    let name = call.program.file_name().unwrap_or_default();
    let name = name.to_string_lossy().into_owned();
    let mut shell = Shell {
        desk: Desk::new(name, call.size),
        performer,
        fonts,
        window: None,
        drawing: None,
        is_alone: false,
        next: None,
        waits_until: None,
        problem: None,
    };
    let ran = events.run_app(&mut shell);
    match shell.problem {
        Some(problem) => Err(problem),
        None => ran.map_err(|e| format!("the window: {e}")),
    }
}

struct Shell {
    desk: Desk,
    performer: Performer,
    fonts: FontDefinitions,
    /// None before the system has given one.
    window: Option<Arc<Window>>,
    /// None as long as no GPU draws into it.
    drawing: Option<Drawing>,
    /// Whether the picture fills the screen.
    is_alone: bool,
    /// When egui wants the next frame, if nothing happens before.
    next: Option<Instant>,
    /// Before that it looks for no other GPU.
    waits_until: Option<Instant>,
    /// Why it had to close.
    problem: Option<String>,
}

/// What draws into the window. When its GPU is lost, another one takes its place.
struct Drawing {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    configuration: wgpu::SurfaceConfiguration,
    painter: Painter,
    context: egui::Context,
    input: egui_winit::State,
    is_lost: Arc<AtomicBool>,
}

impl Drawing {
    fn new(window: &Arc<Window>, fonts: &FontDefinitions) -> Result<Drawing, String> {
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(Arc::clone(window));
        let surface = surface.map_err(|e| format!("nothing can be drawn into the window: {e}"))?;
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        });
        let adapter = fugator_gpu::wait(adapter);
        let adapter = adapter.map_err(|e| format!("no GPU draws into the window: {e}"))?;
        let (device, queue) = fugator_gpu::wait(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|e| format!("the GPU for the window gives no device: {e}"))?;
        let is_lost = Arc::new(AtomicBool::new(false));
        let lost = Arc::clone(&is_lost);
        device.set_device_lost_callback(move |reason, why| {
            if reason != wgpu::DeviceLostReason::Destroyed {
                eprintln!("lost     the GPU for the window: {why}");
            }
            lost.store(true, Ordering::Relaxed);
        });
        let offered = surface.get_capabilities(&adapter).formats;
        let format = Painter::FORMATS.into_iter().find(|of| offered.contains(of));
        let format = format.ok_or("the window takes no colours of 8 bits")?;
        let size = window.inner_size();
        let configuration =
            surface.get_default_config(&adapter, size.width.max(1), size.height.max(1));
        let configuration = wgpu::SurfaceConfiguration {
            format,
            // Each frame waits for the screen, so that none is torn.
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 1,
            ..configuration.ok_or("the GPU for the window cannot draw into it")?
        };
        surface.configure(&device, &configuration);
        let side = device.limits().max_texture_dimension_2d as usize;
        let (context, root) = (egui::Context::default(), ViewportId::ROOT);
        context.set_fonts(fonts.clone());
        let input = egui_winit::State::new(context.clone(), root, window, None, None, Some(side));
        Ok(Drawing {
            surface,
            painter: Painter::new(device.clone(), queue, format),
            device,
            configuration,
            context,
            input,
            is_lost,
        })
    }

    /// The next frame to draw into; none where the window shows nothing just now.
    fn frame(&self) -> Option<wgpu::SurfaceTexture> {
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
    fn is_sized(&mut self, width: u32, height: u32) {
        let most = self.device.limits().max_texture_dimension_2d;
        if width > 0 && height > 0 {
            (self.configuration.width, self.configuration.height) =
                (width.min(most), height.min(most));
            self.surface.configure(&self.device, &self.configuration);
        }
    }
}

impl Shell {
    /// Shows the desk as it is now, and does what is asked for there.
    fn draws(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 || !self.has_a_gpu(&window) {
            return;
        }
        let Some(drawing) = &mut self.drawing else {
            return;
        };
        if let Some(latest) = self.performer.latest() {
            self.desk.takes(&latest);
            if let Some(picture) = &latest.picture
                && let Err(problem) = drawing
                    .painter
                    .picture(picture.size().into(), &picture.rgba())
            {
                self.desk.trouble(problem);
            }
        }
        let input = drawing.input.take_egui_input(&window);
        let mut asked = Vec::new();
        let mut output = drawing
            .context
            .run_ui(input, |ui| asked.extend(self.desk.show(ui)));
        for of in asked {
            match of {
                Asked::Line(line) => self.performer.send(line),
                Asked::Confirm => self.performer.confirm(),
                Asked::Again => self.performer.again(),
            }
        }
        if self.is_alone != self.desk.is_alone() {
            self.is_alone = self.desk.is_alone();
            window.set_fullscreen(self.is_alone.then_some(Fullscreen::Borderless(None)));
        }
        drawing
            .input
            .handle_platform_output(&window, output.platform_output);
        let root = output.viewport_output.get(&ViewportId::ROOT);
        self.next = root.and_then(|of| Instant::now().checked_add(of.repaint_delay));
        let pixels_per_point = output.pixels_per_point;
        let primitives = drawing.context.tessellate(output.shapes, pixels_per_point);
        drawing.painter.take(&mut output.textures_delta);
        if let Some(frame) = drawing.frame() {
            let view = frame.texture.create_view(&Default::default());
            let target = Target {
                view: &view,
                size: [frame.texture.width(), frame.texture.height()],
                pixels_per_point,
            };
            drawing.painter.paint(target, &primitives);
            window.pre_present_notify();
            drawing.painter.present(frame);
        }
        drawing.painter.let_go(&mut output.textures_delta);
    }

    /// Whether a GPU draws into the window. Where it was lost, as when its driver starts anew, it looks for one again
    /// from time to time; the program performs on meanwhile.
    fn has_a_gpu(&mut self, window: &Arc<Window>) -> bool {
        let is_lost = |of: &mut Drawing| of.is_lost.load(Ordering::Relaxed);
        // The surface goes with it: a window has only one at a time.
        self.drawing.take_if(is_lost);
        if self.drawing.is_some() {
            return true;
        }
        let now = Instant::now();
        if self.waits_until.is_some_and(|until| now < until) {
            return false;
        }
        match Drawing::new(window, &self.fonts) {
            Ok(drawing) => {
                self.drawing = Some(drawing);
                self.waits_until = None;
                true
            }
            Err(problem) => {
                eprintln!("{problem}");
                self.waits_until = Some(now + PAUSE);
                self.next = self.waits_until;
                false
            }
        }
    }

    fn asks_for_a_frame(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

impl ApplicationHandler<()> for Shell {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(self.desk.name())
            .with_inner_size(SIZE);
        let window = events.create_window(attributes);
        let window = window.map_err(|e| format!("no window opens here: {e}"));
        let opened = window.map(Arc::new).and_then(|window| {
            self.drawing = Some(Drawing::new(&window, &self.fonts)?);
            Ok(window)
        });
        match opened {
            Ok(window) => self.window = Some(window),
            Err(problem) => {
                self.problem = Some(problem);
                events.exit();
            }
        }
    }

    /// The performance has something new.
    fn user_event(&mut self, _: &ActiveEventLoop, (): ()) {
        for news in self.performer.news() {
            self.desk.hears(news);
        }
        self.asks_for_a_frame();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let drawing = self.drawing.as_mut();
        let answer = drawing.map(|of| of.input.on_window_event(&window, &event));
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                if let Some(drawing) = &mut self.drawing {
                    drawing.is_sized(size.width, size.height);
                }
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => self.draws(),
            _ if answer.is_some_and(|of| of.repaint) => window.request_redraw(),
            _ => {}
        }
    }

    fn new_events(&mut self, events: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::ResumeTimeReached { .. } = cause {
            // Else the time that is over would wake it again and again.
            events.set_control_flow(ControlFlow::Wait);
            self.asks_for_a_frame();
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if let Some(next) = self.next.take() {
            events.set_control_flow(ControlFlow::WaitUntil(next));
        }
    }
}
