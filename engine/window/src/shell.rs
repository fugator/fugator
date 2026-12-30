//! The window itself, as the system gives it: it hands on what happens there to the desk, and draws what the desk shows.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{FontDefinitions, ViewportId};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{StartCause, Touch, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window, WindowId};

use fugator::Size;
use fugator::files::Record;
use fugator::graph::beside;
use fugator::keys::Stroke;
use fugator::lighting::Lighting;
use fugator::line::aside;
use fugator::mapping;
use fugator::mode::Mode;

use crate::areas::Areas;
use crate::canvas::{Canvas, MOMENT, PAUSE, Search};
use crate::desk::{Asked, Desk, Elsewhere, Onto};
use crate::kept::{Kept, on_this_computer};
use crate::paint::Target;
use crate::performer::{Call, News, Parts, Performer};
use crate::projector::{Bell, Projector, Screen};
use crate::start::{Start, is_program};
use crate::text::Text;
use crate::{fonts, keys, report, texts, touch};

/// How large the window is at first, in points.
const SIZE: LogicalSize<f64> = LogicalSize::new(1280.0, 720.0);

/// How often it looks which screens there are.
const LOOK: Duration = Duration::from_secs(1);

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
    texts::read();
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
        search: Search::default(),
        bell: Arc::default(),
        projector: None,
        screens: Vec::new(),
        looks_again: None,
        moves: None,
        keeps_keys: None,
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
    search: Search,
    /// Rings when there is something new to see.
    bell: Arc<Bell>,
    /// The picture in a window of its own.
    projector: Option<Projector>,
    /// The screens of this computer, and when it is to look again.
    screens: Vec<(Screen, MonitorHandle)>,
    looks_again: Option<Instant>,
    /// Where the picture is to be seen from now on, too, or only here.
    moves: Option<Option<Onto>>,
    /// Until then the keys come back to the desk if the system gives them to the window with the picture, as it does with
    /// one that has just opened.
    keeps_keys: Option<Instant>,
    /// Why it had to close.
    problem: Option<String>,
}

/// A program that performs, and its desk.
struct Stage {
    desk: Desk,
    performer: Performer,
}

/// What draws the desk into the window. When its GPU is lost, another one takes its place.
struct Drawing {
    canvas: Canvas,
    context: egui::Context,
    input: egui_winit::State,
}

impl Drawing {
    fn new(canvas: Canvas, window: &Window, fonts: &FontDefinitions) -> Drawing {
        let side = canvas.side() as usize;
        let (context, root) = (egui::Context::default(), ViewportId::ROOT);
        context.set_fonts(fonts.clone());
        let input = egui_winit::State::new(context.clone(), root, window, None, None, Some(side));
        Drawing {
            canvas,
            context,
            input,
        }
    }
}

impl Shell {
    /// Lets this program perform in the place of the one before, or says why it cannot.
    fn begins(&mut self, call: &Call) -> Result<(), String> {
        // That one ends first, so that its recording is whole and its device is free.
        self.ends();
        let (wakes, bell) = (self.wakes.clone(), Arc::clone(&self.bell));
        let performer = Performer::of(call, self.parts, &self.lighting, move || {
            bell.rings();
            // It fails only where the window is gone.
            let _ = wakes.send_event(());
        });
        // What its device has told is to stand on the page, above all where nothing performs.
        self.hears();
        let performer = performer?;
        let name = call.program.file_name().unwrap_or_default();
        let mut desk = Desk::new(name.to_string_lossy().into_owned(), call.size);
        desk.keeps_places_in(beside(&call.program));
        desk.keeps_mapping_in(mapping::beside(&call.program));
        desk.takes_over(std::mem::take(&mut self.unsent));
        self.bell.has(Some(performer.view()));
        self.stage = Some(Stage { desk, performer });
        self.start.trouble(None);
        self.is_named();
        Ok(())
    }

    /// Lets nothing perform any more. What is typed and not sent stays.
    fn ends(&mut self) {
        if let Some(Stage { desk, .. }) = self.stage.take() {
            self.bell.has(None);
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
        if let Some(projector) = &self.projector {
            projector.is_named(self.name());
        }
    }

    fn name(&self) -> &str {
        self.stage.as_ref().map_or("Fugator", |of| of.desk.name())
    }

    /// Shows the desk as it is now, or the page without one, and does what is asked for there.
    fn draws(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 || !self.has_a_gpu(&window) {
            return;
        }
        let elsewhere = self.elsewhere();
        if let Some(Stage { desk, .. }) = &mut self.stage {
            desk.is_elsewhere(elsewhere);
        }
        let Some(drawing) = &mut self.drawing else {
            return;
        };
        // A GPU that is slow, as one made of software, gets no more to do than it can show. What one does with the mouse
        // and the keys does not wait for it, so the desk goes on also where it takes no frame yet.
        let is_busy = drawing.canvas.painter.is_busy(MOMENT);
        let frame = match is_busy {
            true => None,
            false => drawing.canvas.frame(),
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
                if let Err(problem) = drawing.canvas.painter.picture(&picture) {
                    desk.trouble(problem);
                }
            }
            desk.is_of(performer.output());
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
        if let Some(Stage { desk, performer }) = &mut self.stage {
            // One sees on the projector what one drags here.
            self.bell.throws(desk.throws());
            for of in asked {
                match of {
                    Asked::Line(line) => performer.send(line),
                    Asked::Confirm => performer.confirm(),
                    Asked::Again => performer.again(),
                    Asked::Programs => leaves = true,
                    Asked::On(on) => self.moves = Some(on),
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
        drawing.canvas.painter.take(&mut output.textures_delta);
        if let Some(frame) = frame {
            let view = frame.texture.create_view(&Default::default());
            let target = Target {
                view: &view,
                size: [frame.texture.width(), frame.texture.height()],
                pixels_per_point,
            };
            drawing.canvas.painter.paint(target, &primitives);
            window.pre_present_notify();
            drawing.canvas.painter.present(frame);
        } else {
            let pause = if is_busy { Duration::ZERO } else { PAUSE };
            self.next = Instant::now().checked_add(pause);
        }
        drawing.canvas.painter.let_go(&mut output.textures_delta);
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
        self.says(problem);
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
        self.throws();
        let Some(Stage { desk, .. }) = &mut self.stage else {
            return;
        };
        // The performance says only that the GPU is lost, not why.
        if let Some(lost) = lost {
            desk.trouble(lost);
        }
    }

    /// Tells a projector where which part of the picture goes. The window with the desk need not be seen for that.
    fn throws(&mut self) {
        if let Some(Stage { desk, performer }) = &mut self.stage {
            desk.is_of(performer.output());
            if desk.throws().is_none() {
                desk.is_of(performer.first());
            }
            self.bell.throws(desk.throws());
        }
    }

    /// Whether a GPU draws into the window. Where it was lost, as when its driver starts anew, it looks from time to
    /// time whether that one is there again, and after a while takes any other; the program performs on meanwhile.
    fn has_a_gpu(&mut self, window: &Arc<Window>) -> bool {
        // The surface goes with it: a window has only one at a time.
        if let Some(Drawing { canvas, .. }) = self.drawing.take_if(|of| of.canvas.is_lost()) {
            self.search.has_lost(canvas.name().to_string());
        }
        if self.drawing.is_some() {
            return true;
        }
        if self.search.waits_until().is_some() {
            return false;
        }
        let opened = self.opens_a_gpu(window);
        if let Err(problem) = &opened {
            aside(&format!("{problem}\n"));
            self.next = self.search.waits_until();
        }
        opened.is_ok()
    }

    /// Lets the program hear what happens to a key, and says whether that is for the program alone: else a space would
    /// also press a button that has the focus. The window in which it happens is on the `whole` screen, or one types there.
    fn strikes(&mut self, event: &WindowEvent, is_whole: bool, is_typed: bool) -> bool {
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
                    Key::Named(NamedKey::Escape) => is_whole && word.is_none(),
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
        let tell = |line: String| {
            aside(&format!("{line}\n"));
            self.start.about(line);
        };
        let canvas = self.search.opens(window, tell)?;
        self.drawing = Some(Drawing::new(canvas, window, &self.fonts));
        Ok(())
    }

    /// The screens on which the picture can be, and where it is.
    fn elsewhere(&mut self) -> Elsewhere {
        let here = self.window.as_ref().and_then(|of| of.current_monitor());
        let titles = Screen::titles(self.screens.iter().map(|(of, _)| of));
        let all = self.screens.iter().zip(&titles);
        let others = all.clone().filter(|((_, of), _)| here.as_ref() != Some(of));
        let screens = others.map(|(_, title)| title.clone()).collect();
        let title = |screen: &Screen| {
            let there = all.clone().find(|((of, _), _)| of == screen);
            there.map_or_else(|| screen.title(), |(_, title)| title.clone())
        };
        let Some(projector) = &mut self.projector else {
            return Elsewhere {
                screens,
                ..Elsewhere::default()
            };
        };
        Elsewhere {
            screens,
            on: Some(match projector.fills() {
                Some(screen) => Onto::Screen(title(screen)),
                None => Onto::Window,
            }),
            rate: projector.rate(),
            is_gone: projector.is_gone(),
        }
    }

    /// Shows the picture in a window of its own, at the place that was chosen, or closes that window.
    fn moves(&mut self, on: Option<Onto>, events: &ActiveEventLoop) {
        let screen = match on {
            None => return self.closes_the_projector(),
            Some(Onto::Window) => None,
            Some(Onto::Screen(title)) => {
                let titles = Screen::titles(self.screens.iter().map(|(of, _)| of));
                let mut screens = self.screens.iter().zip(titles);
                match screens.find(|(_, of)| *of == title) {
                    Some(((_, monitor), _)) => Some(monitor.clone()),
                    // It has gone meanwhile.
                    None => return,
                }
            }
        };
        self.keeps_keys();
        if let Some(projector) = &mut self.projector {
            return projector.moves(screen.as_ref());
        }
        let (wakes, bell) = (self.wakes.clone(), Arc::clone(&self.bell));
        let wake = move || {
            let _ = wakes.send_event(());
        };
        let screen = screen.as_ref();
        match Projector::new(events, self.name(), screen, &self.fonts, bell, wake) {
            Ok(projector) => self.projector = Some(projector),
            Err(problem) => self.says(problem),
        }
    }

    /// The window with the picture goes. The system tells nobody any more that the keys have left it, so the program hears
    /// it from here (PLUG-12).
    fn closes_the_projector(&mut self) {
        let projector = self.projector.take();
        if projector.is_some_and(|of| of.has_keys())
            && let Some(Stage { performer, .. }) = &self.stage
        {
            performer.is_struck(Stroke::Away);
        }
    }

    /// The window with the picture opens or comes back now: whoever types at the desk goes on there.
    fn keeps_keys(&mut self) {
        let has_keys = self.window.as_ref().is_some_and(|of| of.has_focus());
        let until = Instant::now().checked_add(LOOK);
        self.keeps_keys = until.filter(|_| has_keys);
    }

    /// Says what went wrong, where one sees it.
    fn says(&mut self, problem: String) {
        match &mut self.stage {
            Some(stage) => stage.desk.trouble(problem),
            None => self.start.trouble(Some(problem)),
        }
        self.asks_for_a_frame();
    }

    /// Looks after the window with the picture, and from time to time which screens there are.
    fn tends(&mut self, events: &ActiveEventLoop) {
        if let Some(on) = self.moves.take() {
            self.moves(on, events);
            self.asks_for_a_frame();
        }
        let now = Instant::now();
        if self.looks_again.is_none_or(|at| at <= now) {
            // Not with each frame, as the system can take a while for it.
            let monitors = events.available_monitors();
            self.screens = monitors.map(|of| (Screen::of(&of), of)).collect();
            self.looks_again = now.checked_add(LOOK);
            let is_gone = |of: &Option<Projector>| of.as_ref().is_some_and(Projector::is_gone);
            let was_gone = is_gone(&self.projector);
            if was_gone {
                self.keeps_keys();
            }
            if let Some(projector) = &mut self.projector {
                projector.has_screens(&self.screens);
            }
            // The desk says how many pictures it shows, also while nothing else happens there.
            if self.projector.is_some() {
                self.asks_for_a_frame();
            }
        }
        if let Some(projector) = &mut self.projector
            && let Err(problem) = projector.tends()
        {
            self.closes_the_projector();
            self.says(problem);
        }
        if let Some(problem) = self.projector.as_ref().and_then(Projector::trouble) {
            self.says(problem);
        }
    }

    /// What happens to the window with the picture.
    fn is_at_the_projector(&mut self, event: &WindowEvent) {
        let Some(projector) = &self.projector else {
            return;
        };
        let is_whole = projector.fills().is_some();
        let is_for_the_program = self.strikes(event, is_whole, false);
        let Some(projector) = &mut self.projector else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => self.closes_the_projector(),
            WindowEvent::Resized(size) => {
                projector.is_sized(*size);
                self.looks_again = None;
            }
            WindowEvent::Focused(true) => {
                if let Some(window) = self.window.as_ref()
                    && self.keeps_keys.is_some_and(|until| Instant::now() < until)
                {
                    window.focus_window();
                }
            }
            // Where its screen has gone, the system has just laid it over another one.
            WindowEvent::Moved(_) => self.looks_again = None,
            WindowEvent::RedrawRequested => projector.is_stale(),
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat && !is_for_the_program =>
            {
                match event.logical_key {
                    Key::Named(NamedKey::F11) => projector.turns(),
                    Key::Named(NamedKey::Escape) if is_whole => projector.turns(),
                    _ => {}
                }
            }
            WindowEvent::Touch(touch) => {
                if let Some(Stage { performer, .. }) = &self.stage
                    && let Some((output, picture)) = performer.output().zip(performer.view().size())
                    && let Some(touched) =
                        touch::on(touch, &output, |at| projector.on_the_picture(at, picture))
                {
                    performer.is_touched(touched);
                }
            }
            _ => {}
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
            .with_title(self.name())
            .with_inner_size(SIZE);
        let window = events.create_window(attributes);
        let window = window.map_err(|e| format!("no window opens here: {e}"));
        let opened = window.map(Arc::new).and_then(|window| {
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

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else {
            return;
        };
        if let WindowEvent::DroppedFile(file) = event {
            // One event for each file; when all are there, about_to_wait looks at them.
            return self.dropped.push(file);
        }
        if id != window.id() {
            // One that was closed can still have something to say.
            if self.projector.as_ref().is_some_and(|of| of.id() == id) {
                self.is_at_the_projector(&event);
            }
            return;
        }
        let is_alone = self.stage.as_ref().is_some_and(|of| of.desk.is_alone());
        let drawing = self.drawing.as_ref();
        let is_typed = drawing.is_some_and(|of| of.context.text_edit_focused());
        if self.strikes(&event, is_alone, is_typed) {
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
                    drawing.canvas.is_sized(size.width, size.height);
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
            let now = Instant::now();
            if self.next.take_if(|at| *at <= now).is_some() {
                self.asks_for_a_frame();
            }
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        self.takes_dropped();
        self.tends(events);
        let projector = self.projector.as_ref();
        let looks = projector.and(self.looks_again);
        let tends = projector.and_then(Projector::next);
        let next = self.next.into_iter().chain(looks).chain(tends).min();
        events.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}
