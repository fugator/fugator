//! The window itself, as the system gives it: it hands on what happens there to the desk, and draws what the desk shows.

use std::sync::Arc;
use std::time::Instant;

use egui::ViewportId;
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

/// Opens the window, lets the program perform on a device that is opened so, and comes back when the window is closed.
pub fn show(call: &Call, opens: Option<Opens>) -> Result<(), String> {
    let fonts = fonts::of_this_computer()?;
    let events = EventLoop::with_user_event().build();
    let events = events.map_err(|e| format!("no window opens here: {e}"))?;
    let device = opens.map(|opens| opens()).transpose()?;
    let wakes = events.create_proxy();
    let performer = Performer::of(call, device, move || {
        // It fails only where the window is gone.
        let _ = wakes.send_event(());
    })?;
    let name = call.program.file_name().unwrap_or_default();
    let name = name.to_string_lossy().into_owned();
    let context = egui::Context::default();
    context.set_fonts(fonts);
    let mut shell = Shell {
        desk: Desk::new(name, call.size),
        performer,
        context,
        opened: None,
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
    context: egui::Context,
    opened: Option<Opened>,
    /// Why it had to close.
    problem: Option<String>,
}

/// The window, once it is there.
struct Opened {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    configuration: wgpu::SurfaceConfiguration,
    painter: Painter,
    input: egui_winit::State,
    is_alone: bool,
    /// When egui wants the next frame, if nothing happens before.
    next: Option<Instant>,
}

impl Opened {
    fn new(
        events: &ActiveEventLoop,
        title: &str,
        context: &egui::Context,
    ) -> Result<Opened, String> {
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(SIZE);
        let window = events.create_window(attributes);
        let window = Arc::new(window.map_err(|e| format!("no window opens here: {e}"))?);
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(Arc::clone(&window));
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
        let root = ViewportId::ROOT;
        let input = egui_winit::State::new(context.clone(), root, &window, None, None, Some(side));
        Ok(Opened {
            window,
            surface,
            painter: Painter::new(device.clone(), queue, format),
            device,
            configuration,
            input,
            is_alone: false,
            next: None,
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
        let Some(opened) = &mut self.opened else {
            return;
        };
        let size = opened.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        if let Some(latest) = self.performer.latest() {
            self.desk.takes(&latest);
            if let Some(picture) = &latest.picture
                && let Err(problem) = opened
                    .painter
                    .picture(picture.size().into(), &picture.rgba())
            {
                self.desk.trouble(problem);
            }
        }
        let input = opened.input.take_egui_input(&opened.window);
        let mut asked = Vec::new();
        let output = self
            .context
            .run_ui(input, |ui| asked.extend(self.desk.show(ui)));
        for of in asked {
            match of {
                Asked::Line(line) => self.performer.send(line),
                Asked::Confirm => self.performer.confirm(),
            }
        }
        if opened.is_alone != self.desk.is_alone() {
            opened.is_alone = self.desk.is_alone();
            let whole = opened.is_alone.then_some(Fullscreen::Borderless(None));
            opened.window.set_fullscreen(whole);
        }
        opened
            .input
            .handle_platform_output(&opened.window, output.platform_output);
        let root = output.viewport_output.get(&ViewportId::ROOT);
        opened.next = root.and_then(|of| Instant::now().checked_add(of.repaint_delay));
        let pixels_per_point = output.pixels_per_point;
        let primitives = self.context.tessellate(output.shapes, pixels_per_point);
        opened.painter.take(&output.textures_delta);
        if let Some(frame) = opened.frame() {
            let view = frame.texture.create_view(&Default::default());
            let target = Target {
                view: &view,
                size: [frame.texture.width(), frame.texture.height()],
                pixels_per_point,
            };
            opened.painter.paint(target, &primitives);
            opened.window.pre_present_notify();
            opened.painter.present(frame);
        }
        opened.painter.let_go(&output.textures_delta);
    }

    fn asks_for_a_frame(&self) {
        if let Some(opened) = &self.opened {
            opened.window.request_redraw();
        }
    }
}

impl ApplicationHandler<()> for Shell {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.opened.is_some() {
            return;
        }
        match Opened::new(events, self.desk.name(), &self.context) {
            Ok(opened) => self.opened = Some(opened),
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
        let Some(opened) = &mut self.opened else {
            return;
        };
        let answer = opened.input.on_window_event(&opened.window, &event);
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) => {
                opened.is_sized(size.width, size.height);
                opened.window.request_redraw();
            }
            WindowEvent::RedrawRequested => self.draws(),
            _ if answer.repaint => opened.window.request_redraw(),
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
        let next = self.opened.as_mut().and_then(|of| of.next.take());
        if let Some(next) = next {
            events.set_control_flow(ControlFlow::WaitUntil(next));
        }
    }
}
