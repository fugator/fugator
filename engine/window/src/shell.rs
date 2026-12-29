//! The window itself, as the system gives it: it hands on what happens there to the desk, and draws what the desk shows.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use egui::{FontDefinitions, ViewportId};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{StartCause, Touch, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use fugator::Size;
use fugator::files::Record;
use fugator::graph::beside;
use fugator::keys::Stroke;
use fugator::lighting::Lighting;
use fugator::line::aside;
use fugator::mode::Mode;
use fugator::refresh::Refresh;

use crate::areas::Areas;
use crate::desk::{Asked, Desk};
use crate::kept::{Kept, on_this_computer};
use crate::paint::{Painter, Target, is_lost};
use crate::performer::{Call, News, Parts, Performer};
use crate::start::{Start, is_program};
use crate::text::Text;
use crate::{fonts, keys, report, touch};

/// How large the window is at first, in points.
const SIZE: LogicalSize<f64> = LogicalSize::new(1280.0, 720.0);

/// How long it waits before it looks for a GPU again after one went, or for the screen after that took no frame.
const PAUSE: Duration = Duration::from_millis(500);

/// How long it waits for a GPU that still draws the last frame, before it looks what else there is to do.
const MOMENT: Duration = Duration::from_millis(50);

/// How long it goes on with what it knows of the screen on which the window is.
const LOOKS: Duration = Duration::from_secs(1);

/// How long the window waits for the GPU that it lost, before it takes any other. A driver that starts anew needs a
/// moment, and the next one may be made of software, with which the window would stay.
const PATIENCE: Duration = Duration::from_secs(5);

/// What the window begins with, and how each program performs in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wish {
    /// Without one the window begins with the page on which one is chosen.
    pub program: Option<PathBuf>,
    /// Where the modules lie that this program uses; none for its own folder.
    pub others: Vec<PathBuf>,
    pub size: Size,
    pub record: Option<PathBuf>,
    pub confirm: bool,
    pub mode: Mode,
}

impl Wish {
    fn call(&self, program: PathBuf, others: Vec<PathBuf>, record: Option<PathBuf>) -> Call {
        let own = || match program.parent() {
            Some(folder) if folder != Path::new("") => folder.to_path_buf(),
            _ => PathBuf::from("."),
        };
        Call {
            others: match others.is_empty() {
                true => vec![own()],
                false => others,
            },
            program,
            size: self.size,
            record,
            confirm: self.confirm,
            mode: self.mode,
        }
    }
}

/// Opens the window, lets each program perform with these parts of the engine, and comes back when the window is
/// closed.
pub fn show(wish: Wish, parts: Parts) -> Result<(), String> {
    let fonts = fonts::of_this_computer()?;
    let events = EventLoop::with_user_event().build();
    let events = events.map_err(|e| format!("no window opens here: {e}"))?;
    let itself = std::env::current_exe().ok();
    let beside = itself.and_then(|file| Some(file.parent()?.to_path_buf()));
    let mut start = Start::of(beside);
    start.about(version());
    let first = wish.program.clone();
    let first = first.map(|program| wish.call(program, wish.others.clone(), wish.record.clone()));
    let kept = Kept::of(on_this_computer());
    let mut shell = Shell {
        wish,
        parts,
        wakes: events.create_proxy(),
        start,
        lighting: Lighting::default(),
        refresh: Refresh::default(),
        stage: None,
        unsent: Text::default(),
        areas: kept.areas(),
        kept,
        dropped: Vec::new(),
        modifiers: ModifiersState::empty(),
        held_before: HashSet::new(),
        fonts,
        window: None,
        drawing: None,
        is_alone: false,
        next: None,
        looked: None,
        waits_until: None,
        lost: None,
        problem: None,
    };
    if let Some(problem) = first.and_then(|call| shell.begins(&call).err()) {
        // Whoever reads standard error is told there; for anyone else the window opens, and says it.
        if report::is_heard() {
            return Err(problem);
        }
        shell.start.trouble(Some(problem));
    }
    let ran = events.run_app(&mut shell);
    match shell.problem {
        Some(problem) => Err(problem),
        None => ran.map_err(|e| format!("the window: {e}")),
    }
}

/// Which state of the engine this is, if whoever built it has said so.
fn version() -> String {
    let commit = option_env!("FUGATOR_COMMIT").unwrap_or("built from a folder of its code");
    format!("fugator-window {} ({commit})", env!("CARGO_PKG_VERSION"))
}

struct Shell {
    wish: Wish,
    parts: Parts,
    wakes: EventLoopProxy<()>,
    start: Start,
    /// The light of what performs or has performed last. It goes on also where one sees the page again.
    lighting: Lighting,
    /// How many pictures a second the screen shows on which the window is.
    refresh: Refresh,
    /// What performs; without it one sees the page on which a program is chosen.
    stage: Option<Stage>,
    /// What was typed there and not sent, until another program performs.
    unsent: Text,
    areas: Areas,
    kept: Kept,
    /// The files that were dropped on the window just now.
    dropped: Vec<PathBuf>,
    /// Which of Control, Alt and their like are held.
    modifiers: ModifiersState,
    /// The keys that were held already when the window came to the front, and are still.
    held_before: HashSet<PhysicalKey>,
    fonts: FontDefinitions,
    /// None before the system has given one.
    window: Option<Arc<Window>>,
    /// None as long as no GPU draws into it.
    drawing: Option<Drawing>,
    /// Whether the picture fills the screen.
    is_alone: bool,
    /// When egui wants the next frame, if nothing happens before.
    next: Option<Instant>,
    /// When it has looked last on which screen the window is.
    looked: Option<Instant>,
    /// Before that it looks for no other GPU.
    waits_until: Option<Instant>,
    /// The GPU that drew into the window and is gone, by its name, and since when, until one draws again.
    lost: Option<(String, Instant)>,
    /// Why it had to close.
    problem: Option<String>,
}

/// A program that performs, and its desk.
struct Stage {
    desk: Desk,
    performer: Performer,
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

impl Drawing {
    /// Takes the first GPU that draws into the window, in the order in which the engine takes one to compute, or only
    /// the one with this name. It tells of each that it passes over.
    fn new(
        window: &Arc<Window>,
        fonts: &FontDefinitions,
        only: Option<&str>,
        mut tell: impl FnMut(String),
    ) -> Result<Drawing, String> {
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
        let side = device.limits().max_texture_dimension_2d as usize;
        let (context, root) = (egui::Context::default(), ViewportId::ROOT);
        context.set_fonts(fonts.clone());
        let input = egui_winit::State::new(context.clone(), root, window, None, None, Some(side));
        Ok(Drawing {
            surface,
            device,
            configuration,
            painter,
            context,
            input,
            is_lost,
            name,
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

impl Shell {
    /// Lets this program perform in the place of the one before, or says why it cannot.
    fn begins(&mut self, call: &Call) -> Result<(), String> {
        // That one ends first, so that its recording is whole and its device is free.
        self.ends();
        let wakes = self.wakes.clone();
        let (lighting, refresh) = (&self.lighting, &self.refresh);
        let performer = Performer::of(call, self.parts, lighting, refresh, move || {
            // It fails only where the window is gone.
            let _ = wakes.send_event(());
        });
        // What its device has told is to stand on the page, above all where nothing performs.
        self.hears();
        let performer = performer?;
        let name = call.program.file_name().unwrap_or_default();
        let mut desk = Desk::new(name.to_string_lossy().into_owned(), call.size);
        desk.keeps_places_in(beside(&call.program));
        desk.takes_over(std::mem::take(&mut self.unsent));
        self.stage = Some(Stage { desk, performer });
        self.start.trouble(None);
        self.is_named();
        Ok(())
    }

    /// Lets nothing perform any more. What is typed and not sent stays.
    fn ends(&mut self) {
        if let Some(Stage { desk, .. }) = self.stage.take() {
            self.unsent = desk.unsent();
        }
    }

    /// Whether the window can close. Where something is typed and not sent, it says so, once.
    fn lets_go(&mut self) -> bool {
        if let Some(Stage { desk, .. }) = &mut self.stage {
            return desk.lets_go();
        }
        let lets_go = self.unsent.lets_go();
        self.start.trouble(self.unsent.warns());
        lets_go
    }

    /// Lets this program perform that was chosen in the window, where its reason stands if it cannot.
    fn chooses(&mut self, program: PathBuf) {
        let record = self.wish.record.as_deref().map(Record::unused);
        let call = self.wish.call(program, Vec::new(), record);
        if let Err(problem) = self.begins(&call) {
            self.start.trouble(Some(problem));
            self.is_named();
        }
        self.asks_for_a_frame();
    }

    /// The window is called as what one sees in it.
    fn is_named(&self) {
        if let Some(window) = &self.window {
            window.set_title(self.name());
        }
    }

    fn name(&self) -> &str {
        self.stage.as_ref().map_or("Fugator", |of| of.desk.name())
    }

    /// Lets the program know how many pictures a second the screen shows on which the window is. It can be moved to
    /// another one, and someone can set it anew.
    fn looks_at_the_screen(&mut self, window: &Window) {
        if self.looked.is_none_or(|at| at.elapsed() >= LOOKS) {
            let screen = window.current_monitor();
            let thousandths = screen.and_then(|of| of.refresh_rate_millihertz());
            self.refresh.is(thousandths);
            self.looked = Some(Instant::now());
        }
    }

    /// Shows the desk as it is now, or the page without one, and does what is asked for there.
    fn draws(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        self.looks_at_the_screen(&window);
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 || !self.has_a_gpu(&window) {
            return;
        }
        let Some(drawing) = &mut self.drawing else {
            return;
        };
        // A GPU that is slow, as one made of software, gets no more to do than it can show. What one does with the mouse
        // and the keys does not wait for it, so the desk goes on also where it takes no frame yet.
        let is_busy = drawing.painter.is_busy(MOMENT);
        let frame = match is_busy {
            true => None,
            false => drawing.frame(),
        };
        let mut shows_again = None;
        if frame.is_some()
            && let Some(Stage { desk, performer }) = &mut self.stage
        {
            if let Some(latest) = performer.latest() {
                desk.takes(&latest);
            }
            if let Some(picture) = performer.shows() {
                desk.shows(&picture);
                if let Err(problem) = drawing.painter.picture(&picture) {
                    desk.trouble(problem);
                }
            }
            shows_again = performer.shows_again();
        }
        let input = drawing.input.take_egui_input(&window);
        let (mut asked, mut chosen) = (Vec::new(), None);
        let mut output = drawing.context.run_ui(input, |ui| match &mut self.stage {
            Some(stage) => asked.extend(stage.desk.show(&mut self.areas, ui)),
            None => chosen = self.start.show(ui).or(chosen.take()),
        });
        // Not only when the window is closed, as it could end otherwise.
        self.kept.keep(&self.areas, &drawing.context);
        let mut leaves = false;
        if let Some(Stage { performer, .. }) = &mut self.stage {
            for of in asked {
                match of {
                    Asked::Line(line) => performer.send(line),
                    Asked::Confirm => performer.confirm(),
                    Asked::Again => performer.again(),
                    Asked::Programs => leaves = true,
                }
            }
        }
        drawing
            .input
            .handle_platform_output(&window, output.platform_output);
        let root = output.viewport_output.get(&ViewportId::ROOT);
        let next = root.map(|of| of.repaint_delay).into_iter();
        let next = next.chain(shows_again).min();
        self.next = next.and_then(|delay| Instant::now().checked_add(delay));
        let pixels_per_point = output.pixels_per_point;
        let primitives = drawing.context.tessellate(output.shapes, pixels_per_point);
        drawing.painter.take(&mut output.textures_delta);
        if let Some(frame) = frame {
            let view = frame.texture.create_view(&Default::default());
            let target = Target {
                view: &view,
                size: [frame.texture.width(), frame.texture.height()],
                pixels_per_point,
            };
            drawing.painter.paint(target, &primitives);
            window.pre_present_notify();
            drawing.painter.present(frame);
        } else {
            let pause = if is_busy { Duration::ZERO } else { PAUSE };
            self.next = Instant::now().checked_add(pause);
        }
        drawing.painter.let_go(&mut output.textures_delta);
        // The frame has the size that the window had until now.
        if let Some(Stage { desk, .. }) = &self.stage
            && self.is_alone != desk.is_alone()
        {
            self.is_alone = desk.is_alone();
            window.set_fullscreen(self.is_alone.then_some(Fullscreen::Borderless(None)));
        }
        if leaves {
            self.ends();
            self.is_named();
            self.asks_for_a_frame();
        }
        if let Some(program) = chosen {
            self.chooses(program);
        }
    }

    /// Files were dropped: the first that can be a program performs, with the others of its folder as its modules.
    fn takes_dropped(&mut self) {
        let dropped = std::mem::take(&mut self.dropped);
        let Some(first) = dropped.first() else {
            return;
        };
        if let Some(program) = dropped.iter().find(|of| is_program(of)) {
            self.leaves_whole_screen();
            return self.chooses(program.clone());
        }
        let problem = format!("{}: this is no file *.fuga", first.display());
        match &mut self.stage {
            Some(stage) => stage.desk.trouble(problem),
            None => self.start.trouble(Some(problem)),
        }
        self.asks_for_a_frame();
    }

    /// The next program begins with everything beside its picture.
    fn leaves_whole_screen(&mut self) {
        if let Some(window) = &self.window
            && std::mem::take(&mut self.is_alone)
        {
            window.set_fullscreen(None);
        }
    }

    /// Hears what the performance and its device have to say.
    fn hears(&mut self) {
        let mut lost = None;
        // What a device tells before a performance ends is there once that end is.
        let news = self.stage.as_ref().map(|of| of.performer.news().collect());
        let news: Vec<News> = news.unwrap_or_default();
        for line in report::told() {
            match line.starts_with("lost") {
                true => lost = Some(line),
                false => self.start.about(line),
            }
        }
        let Some(Stage { desk, .. }) = &mut self.stage else {
            return;
        };
        news.into_iter().for_each(|of| desk.hears(of));
        // The performance says only that the GPU is lost, not why.
        if let Some(lost) = lost {
            desk.trouble(lost);
        }
    }

    /// Whether a GPU draws into the window. Where it was lost, as when its driver starts anew, it looks from time to
    /// time whether that one is there again, and after a while takes any other; the program performs on meanwhile.
    fn has_a_gpu(&mut self, window: &Arc<Window>) -> bool {
        let is_lost = |of: &mut Drawing| of.is_lost.load(Ordering::Relaxed);
        let now = Instant::now();
        // The surface goes with it: a window has only one at a time.
        if let Some(Drawing { name, .. }) = self.drawing.take_if(is_lost) {
            self.lost = Some((name, now));
        }
        if self.drawing.is_some() {
            return true;
        }
        if self.waits_until.is_some_and(|until| now < until) {
            return false;
        }
        match self.opens_a_gpu(window) {
            Ok(()) => {
                self.waits_until = None;
                true
            }
            Err(problem) => {
                aside(&format!("{problem}\n"));
                self.waits_until = Some(now + PAUSE);
                self.next = self.waits_until;
                false
            }
        }
    }

    /// Lets the program hear what happens to a key, and says whether that is for the program alone: else a space would
    /// also press a button that has the focus.
    fn strikes(&mut self, event: &WindowEvent) -> bool {
        if let WindowEvent::ModifiersChanged(now) = event {
            self.modifiers = now.state();
        }
        // Here an X server says of the first repeat of such a key that it is pressed.
        let is_held_before = match event {
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => match (event.state.is_pressed(), is_synthetic) {
                (true, true) => {
                    self.held_before.insert(event.physical_key);
                    true
                }
                (true, false) => self.held_before.contains(&event.physical_key),
                (false, _) => self.held_before.remove(&event.physical_key),
            },
            _ => false,
        };
        let Some(Stage { desk, performer }) = &mut self.stage else {
            return false;
        };
        match event {
            // What happens to the keys now another window hears.
            WindowEvent::Focused(false) => {
                performer.is_struck(Stroke::Away);
                false
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let stroke = keys::stroke(event, self.modifiers);
                if !event.state.is_pressed() {
                    performer.is_struck(stroke);
                    return false;
                }
                let drawing = self.drawing.as_ref();
                let is_typed = drawing.is_some_and(|of| of.context.text_edit_focused());
                // One that was held before was not pressed for this window.
                if is_held_before || is_typed {
                    return false;
                }
                let word = keys::word(&event.logical_key);
                let word = word.filter(|word| desk.takes_the_key(word));
                if let Some(word) = &word
                    && !event.repeat
                    && let Some(Asked::Line(line)) = desk.presses(word)
                {
                    performer.send(line);
                }
                let is_for_the_window = match event.logical_key {
                    Key::Named(NamedKey::F11) => true,
                    Key::Named(NamedKey::Escape) => desk.is_alone() && word.is_none(),
                    _ => false,
                };
                !is_for_the_window && (performer.is_struck(stroke) || word.is_some())
            }
            _ => false,
        }
    }

    /// Lets the program hear what a finger does on its picture.
    fn is_touched(&self, touch: &Touch) {
        if let (Some(Stage { desk, performer }), Some(drawing)) = (&self.stage, &self.drawing)
            && let Some(output) = performer.output()
            && let Some(touched) = touch::touched(touch, desk, &drawing.context, &output)
        {
            performer.is_touched(touched);
        }
    }

    fn opens_a_gpu(&mut self, window: &Arc<Window>) -> Result<(), String> {
        let lost = self.lost.as_ref();
        let lost = lost.filter(|(_, since)| since.elapsed() < PATIENCE);
        let only = lost.map(|(name, _)| name.as_str());
        let tell = |line: String| {
            aside(&format!("{line}\n"));
            self.start.about(line);
        };
        self.drawing = Some(Drawing::new(window, &self.fonts, only, tell)?);
        self.lost = None;
        Ok(())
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
            .with_title(self.name())
            .with_inner_size(SIZE);
        let window = events.create_window(attributes);
        let window = window.map_err(|e| format!("no window opens here: {e}"));
        let opened = window.map(Arc::new).and_then(|window| {
            self.looks_at_the_screen(&window);
            self.opens_a_gpu(&window)?;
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
        self.hears();
        self.asks_for_a_frame();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else {
            return;
        };
        if self.strikes(&event) {
            return;
        }
        if let WindowEvent::Touch(touch) = &event {
            self.is_touched(touch);
        }
        let drawing = self.drawing.as_mut();
        let answer = drawing.map(|of| of.input.on_window_event(&window, &event));
        match event {
            WindowEvent::CloseRequested if self.lets_go() => events.exit(),
            WindowEvent::CloseRequested => window.request_redraw(),
            WindowEvent::Resized(size) => {
                if let Some(drawing) = &mut self.drawing {
                    drawing.is_sized(size.width, size.height);
                }
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => self.draws(),
            // One event for each file; when all are there, about_to_wait looks at them.
            WindowEvent::DroppedFile(file) => self.dropped.push(file),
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
        self.takes_dropped();
        if let Some(next) = self.next.take() {
            events.set_control_flow(ControlFlow::WaitUntil(next));
        }
    }
}
