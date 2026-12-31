//! The picture in a window of its own, on a projector or a second screen. A thread of its own draws there, at the pace of
//! that screen: neither the window with the desk nor the program waits for it, and it waits for neither.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use egui::epaint::{ClippedPrimitive, Mesh, Primitive};
use egui::{Color32, Context, FontDefinitions, Pos2, RawInput, Rect, Vec2};
use fugator::line::aside;
use fugator::picture::Format;
use fugator::touch::Place;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window, WindowId};

use crate::canvas::{Canvas, MOMENT, PAUSE, Search};
use crate::paint::{PICTURE, Painter, Target};
use crate::performer::View;
use crate::thrown::Thrown;

/// How large the window is while it does not fill a screen, in points.
const SIZE: LogicalSize<f64> = LogicalSize::new(960.0, 540.0);

/// After how long a picture that stands still is drawn once more. A GPU says that it is lost only to whoever wants
/// something of it, and a screen that shows nothing new wants nothing.
const QUIET: Duration = Duration::from_secs(1);

/// How long it waits at its end for the thread that draws. A driver can hang, and then the window goes without it.
const FAREWELL: Duration = Duration::from_secs(1);

/// Tells whoever draws the picture elsewhere that there is something new. It stays, whichever program performs and
/// whether there is such a window or not.
#[derive(Default)]
pub struct Bell {
    told: Mutex<Rung>,
    rings: Condvar,
}

#[derive(Default)]
struct Rung {
    /// How often it was rung.
    times: u64,
    /// What there is to see, and how often that was that of another program.
    view: Option<View>,
    views: u64,
    /// Where which part of its picture goes; none as long as that is not known.
    thrown: Option<Thrown>,
}

/// What there is to see just now.
struct Seen {
    /// The number of the program, which says whether it is another one.
    number: u64,
    view: Option<View>,
    thrown: Option<Thrown>,
}

impl Bell {
    /// There is something new.
    pub fn rings(&self) {
        held(&self.told).times += 1;
        self.rings.notify_all();
    }

    /// This is what there is to see from now on; without any program, black.
    pub fn has(&self, view: Option<View>) {
        let mut told = held(&self.told);
        (told.view, told.views, told.thrown) = (view, told.views + 1, None);
        drop(told);
        self.rings();
    }

    /// The picture goes onto the wall like this from now on. Before one knows it, no picture is to be seen: it would lie
    /// beside what it is meant for.
    pub fn throws(&self, thrown: Option<Thrown>) {
        let mut told = held(&self.told);
        if !is_as_before(&thrown, &told.thrown) {
            told.thrown = thrown;
            drop(told);
            self.rings();
        }
    }

    /// Waits until it has rung since the last time, at most for so long, and gives what there is to see.
    fn waits(&self, heard: &mut u64, at_most: Option<Duration>) -> Seen {
        let told = held(&self.told);
        let is_quiet = |of: &mut Rung| of.times == *heard;
        let told = match at_most {
            None => {
                let told = self.rings.wait_while(told, is_quiet);
                told.unwrap_or_else(PoisonError::into_inner)
            }
            Some(at_most) => {
                let told = self.rings.wait_timeout_while(told, at_most, is_quiet);
                told.unwrap_or_else(PoisonError::into_inner).0
            }
        };
        *heard = told.times;
        Seen {
            number: told.views,
            view: told.view.clone(),
            thrown: told.thrown.clone(),
        }
    }
}

fn is_as_before(now: &Option<Thrown>, before: &Option<Thrown>) -> bool {
    match (now, before) {
        (Some(now), Some(before)) => now.is(before),
        _ => now.is_none() && before.is_none(),
    }
}

/// A screen of this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// What the system calls it.
    name: Option<String>,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    /// Pictures in a thousand seconds.
    rate: Option<u32>,
}

impl Screen {
    pub fn of(monitor: &MonitorHandle) -> Screen {
        Screen {
            name: monitor.name(),
            position: monitor.position(),
            size: monitor.size(),
            rate: monitor.refresh_rate_millihertz(),
        }
    }

    /// How one chooses it, such as `DISPLAY2  1920x1080  60 Hz`.
    pub fn title(&self) -> String {
        let name = self.name.as_deref().unwrap_or("screen");
        // Windows calls it a device, as in `\\.\DISPLAY2`.
        let name = name.trim_start_matches(r"\\.\");
        let PhysicalSize { width, height } = self.size;
        let rate = self.rate.map(|of| (f64::from(of) / 10.0).round() / 100.0);
        let rate = rate.map_or_else(String::new, |of| format!("  {of} Hz"));
        format!("{name}  {width}x{height}{rate}")
    }

    /// How one chooses each of these. Some systems call two screens of one kind by the same name.
    pub fn titles<'a>(of: impl IntoIterator<Item = &'a Screen>) -> Vec<String> {
        let mut titles: Vec<String> = Vec::new();
        for title in of.into_iter().map(Screen::title) {
            let again = (2..).map(|number| format!("{title}  ({number})"));
            let title = std::iter::once(title.clone())
                .chain(again)
                .find(|title| !titles.contains(title));
            titles.extend(title);
        }
        titles
    }

    /// Where this screen is among those that are there now, though it may show another size by now. The name is all that
    /// stays when one is switched off and on again; one of these others was there beside it and is not meant.
    fn among(&self, now: &[&Screen], others: &[Screen]) -> Option<usize> {
        let is_the_same = |of: &Screen| match (&self.name, &of.name) {
            (Some(a), Some(b)) => a == b,
            _ => self.position == of.position,
        };
        let same = now.iter().position(|of| *of == self);
        same.or_else(|| {
            now.iter()
                .position(|of| is_the_same(of) && !others.contains(of))
        })
    }
}

/// How many pictures in a thousand seconds the screen shows on which this window is; none where it is minimized, and so on
/// none, or nobody knows it.
pub fn rate_of(window: &Window) -> Option<u32> {
    let is_hidden = window.is_minimized() == Some(true);
    let screen = window.current_monitor().filter(|_| !is_hidden)?;
    screen.refresh_rate_millihertz()
}

/// The window, as the thread that has the windows sees it.
pub struct Projector {
    window: Arc<Window>,
    /// The screen that it fills; none where it is a window that one moves.
    fills: Option<Screen>,
    /// Whether that screen is there. While it is not, the window is not seen either: the system would lay it over the one
    /// with the Controls.
    is_there: bool,
    /// The screens that were there beside it.
    others: Vec<Screen>,
    bell: Arc<Bell>,
    hall: Arc<Hall>,
    fonts: FontDefinitions,
    search: Search,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// Hears the end of the thread that draws; none while there is none.
    drawn: Option<Receiver<End>>,
    /// How many pictures were shown, and when it was so.
    counted: VecDeque<(Instant, usize)>,
}

/// What the two threads have in common.
struct Hall {
    size: Mutex<[u32; 2]>,
    /// Whether the window has to be drawn anew, though nothing else is to be seen.
    is_stale: AtomicBool,
    is_over: AtomicBool,
    /// How many pictures were shown.
    shown: AtomicUsize,
    /// Why one was not, until the desk says it.
    trouble: Mutex<Option<String>>,
}

/// How the thread that draws has ended.
enum End {
    /// Nobody needs it any more.
    Over,
    /// The GPU with this name is lost.
    Lost(String),
    BrokeDown,
}

impl Projector {
    /// Opens the window on this screen, or one that one moves oneself. It wakes the thread that has the windows when it
    /// needs something.
    pub fn new(
        events: &ActiveEventLoop,
        title: &str,
        fills: Option<&MonitorHandle>,
        fonts: &FontDefinitions,
        bell: Arc<Bell>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Projector, String> {
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(SIZE)
            // One goes on at the desk.
            .with_active(false);
        let attributes = match fills {
            Some(screen) => attributes
                .with_position(screen.position())
                .with_decorations(false)
                .with_fullscreen(Some(Fullscreen::Borderless(Some(screen.clone())))),
            None => attributes,
        };
        let window = events.create_window(attributes);
        let window = window.map_err(|e| format!("no window opens for the picture: {e}"))?;
        window.set_cursor_visible(fills.is_none());
        let size = window.inner_size().into();
        let mut projector = Projector {
            window: Arc::new(window),
            fills: fills.map(Screen::of),
            is_there: true,
            others: Vec::new(),
            bell,
            hall: Arc::new(Hall {
                size: Mutex::new(size),
                is_stale: AtomicBool::new(true),
                is_over: AtomicBool::new(false),
                shown: AtomicUsize::new(0),
                trouble: Mutex::new(None),
            }),
            fonts: fonts.clone(),
            search: Search::default(),
            wake: Arc::new(wake),
            drawn: None,
            counted: VecDeque::new(),
        };
        projector.draws()?;
        Ok(projector)
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn is_named(&self, title: &str) {
        self.window.set_title(title);
    }

    /// The screen that it fills.
    pub fn fills(&self) -> Option<&Screen> {
        self.fills.as_ref()
    }

    /// Whether its screen is not there just now.
    pub fn is_gone(&self) -> bool {
        !self.is_there
    }

    /// How many pictures in a thousand seconds the screen shows on which it is seen; none where it is on none (LAG-25), or
    /// nobody knows it.
    pub fn refreshes(&self) -> Option<u32> {
        match &self.fills {
            Some(screen) => screen.rate.filter(|_| self.is_there),
            None => rate_of(&self.window),
        }
    }

    /// Fills this screen from now on, or none.
    pub fn moves(&mut self, to: Option<&MonitorHandle>) {
        let filled = self.fills.is_some() && self.is_there;
        let on = self.window.current_monitor().filter(|_| filled);
        self.fills = to.map(Screen::of);
        self.is_there = true;
        self.window.set_visible(true);
        // Else a system that knows the screen already does not ask how large it is now.
        self.window.set_fullscreen(None);
        self.window.set_decorations(to.is_none());
        self.window.set_cursor_visible(to.is_none());
        match to {
            Some(screen) => {
                let screen = Fullscreen::Borderless(Some(screen.clone()));
                self.window.set_fullscreen(Some(screen));
            }
            None => {
                let _ = self.window.request_inner_size(SIZE);
                // It stays on the screen that it has filled. Else it would lie where it once was, maybe over the desk.
                if let Some(on) = on {
                    let (at, size) = (on.position(), on.size());
                    let at = [(at.x, size.width), (at.y, size.height)];
                    let [x, y] = at.map(|(at, side)| at.saturating_add_unsigned(side / 8));
                    self.window.set_outer_position(PhysicalPosition::new(x, y));
                }
            }
        }
    }

    /// Fills the screen on which it is, or none if it fills one.
    pub fn turns(&mut self) {
        let to = match self.fills {
            Some(_) => None,
            None => self.window.current_monitor(),
        };
        self.moves(to.as_ref());
    }

    /// These screens are there now. Where its own has gone, it is not seen until that comes again, and gets what is to be
    /// seen then (DEVICE-74).
    pub fn has_screens(&mut self, screens: &[(Screen, MonitorHandle)]) {
        let Some(fills) = &self.fills else {
            return;
        };
        let now: Vec<&Screen> = screens.iter().map(|(of, _)| of).collect();
        let at = fills.among(&now, &self.others);
        if let Some(at) = at {
            let others = now.iter().enumerate().filter(|(of, _)| *of != at);
            self.others = others.map(|(_, of)| (*of).clone()).collect();
        }
        match at.map(|at| &screens[at]) {
            Some((screen, _)) if self.is_there && screen == fills => {}
            Some((_, monitor)) => self.moves(Some(monitor)),
            None if self.is_there => {
                self.is_there = false;
                // In this order, as a window that is not seen does not change under X, and would not fill the screen then.
                self.window.set_fullscreen(None);
                self.window.set_visible(false);
            }
            None => {}
        }
    }

    /// The window has this size now.
    pub fn is_sized(&self, size: PhysicalSize<u32>) {
        *held(&self.hall.size) = size.into();
        self.bell.rings();
    }

    /// The system has lost what stood in the window.
    pub fn is_stale(&self) {
        self.hall.is_stale.store(true, Ordering::Relaxed);
        self.bell.rings();
    }

    /// How large it is, in pixels.
    pub fn size(&self) -> [u32; 2] {
        *held(&self.hall.size)
    }

    /// Whether what one types goes to it.
    pub fn has_keys(&self) -> bool {
        self.window.has_focus()
    }

    /// Why a picture could not be shown, once for each reason.
    pub fn trouble(&self) -> Option<String> {
        held(&self.hall.trouble).take()
    }

    /// Where a place of the window lies on such a picture, and whether that is on it; none where the wall shows nothing of
    /// it.
    pub fn on_the_picture(&self, at: Pos2, picture: Format) -> Option<(Place, bool)> {
        let thrown = held(&self.bell.told).thrown.clone()?;
        let stands = stands(&thrown, picture, self.window.inner_size().into());
        let place = thrown.place_on(stands, picture.size, at)?;
        // A surface can reach beyond the picture.
        Some((place, !thrown.is_plain() || stands.contains(at)))
    }

    /// How many pictures it has shown within the last second.
    pub fn rate(&mut self) -> usize {
        let now = Instant::now();
        let shown = self.hall.shown.load(Ordering::Relaxed);
        self.counted.push_back((now, shown));
        rate(&mut self.counted, now)
    }

    /// Looks after the thread that draws: where a GPU was lost, it looks for one from time to time. The error says why
    /// the window cannot stay.
    pub fn tends(&mut self) -> Result<(), String> {
        let end = self.drawn.as_ref().and_then(|of| of.try_recv().ok());
        match end {
            Some(End::BrokeDown) => {
                let why = crate::report::last_panic();
                return Err(format!("the window for the picture broke down: {why}"));
            }
            Some(End::Lost(name)) => {
                self.drawn = None;
                self.search.has_lost(name);
            }
            Some(End::Over) | None => {}
        }
        if self.drawn.is_none()
            && self.search.waits_until().is_none()
            && let Err(problem) = self.draws()
        {
            aside(&format!("{problem}\n"));
        }
        Ok(())
    }

    /// When it is to be looked after though nothing happens.
    pub fn next(&self) -> Option<Instant> {
        self.search.waits_until().filter(|_| self.drawn.is_none())
    }

    /// Takes a GPU, and lets a thread draw with it.
    fn draws(&mut self) -> Result<(), String> {
        let tell = |line: String| aside(&format!("{line}, for the picture\n"));
        let canvas = self.search.opens(&self.window, tell)?;
        self.hall.is_stale.store(true, Ordering::Relaxed);
        let (ends, drawn) = channel();
        let (bell, hall) = (Arc::clone(&self.bell), Arc::clone(&self.hall));
        let (wake, slate) = (Arc::clone(&self.wake), Slate::new(self.fonts.clone()));
        std::thread::spawn(move || {
            let mut farewell = Farewell {
                end: End::BrokeDown,
                ends,
                wake,
            };
            farewell.end = draws(canvas, &slate, &bell, &hall, &*farewell.wake);
        });
        self.drawn = Some(drawn);
        Ok(())
    }
}

impl Drop for Projector {
    fn drop(&mut self) {
        self.hall.is_over.store(true, Ordering::Relaxed);
        self.bell.rings();
        if let Some(drawn) = &self.drawn {
            let _ = drawn.recv_timeout(FAREWELL);
        }
        // A thread that hangs keeps the window. Only now, as a GPU can wait for one that is not seen.
        self.window.set_visible(false);
    }
}

/// Says how the thread has ended, also where it broke down.
struct Farewell {
    end: End,
    ends: Sender<End>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl Drop for Farewell {
    fn drop(&mut self) {
        let end = std::mem::replace(&mut self.end, End::Over);
        let _ = self.ends.send(end);
        (self.wake)();
    }
}

/// Draws until the window is closed or the GPU is lost.
fn draws(mut canvas: Canvas, slate: &Slate, bell: &Bell, hall: &Hall, wake: &dyn Fn()) -> End {
    let mut size = [0; 2];
    let (mut heard, mut views, mut seen) = (0, 0, 0);
    // How large the picture is that stands there, and how it lies.
    let mut picture = None;
    let mut lies = None;
    // The place for the next picture. It is asked for as soon as the last picture is on the screen, and that is what the
    // thread waits for the screen with. What it draws there afterwards is the newest that is ready.
    let mut frame: Option<wgpu::SurfaceTexture> = None;
    let mut again = Some(Duration::ZERO);
    let mut drawn = Instant::now();
    let mut trouble = None;
    loop {
        if frame.is_none() && !canvas.is_lost() && !canvas.painter.is_busy(MOMENT) {
            frame = canvas.frame();
            // It is not seen, or the GPU still draws.
            if frame.is_none() {
                again = Some(PAUSE);
            }
        }
        if canvas.is_lost() {
            return End::Lost(canvas.name().to_string());
        }
        let at_most = again.map_or(QUIET, |again| again.min(QUIET));
        let Seen {
            number,
            view,
            thrown,
        } = bell.waits(&mut heard, Some(at_most));
        if hall.is_over.load(Ordering::Relaxed) {
            return End::Over;
        }
        let is_now = *held(&hall.size);
        if size != is_now {
            // A surface is set up anew only while nobody holds a part of it.
            drop(frame.take());
            size = is_now;
            canvas.is_sized(size[0], size[1]);
            hall.is_stale.store(true, Ordering::Relaxed);
        }
        let Some(ready) = frame.take() else {
            again = Some(Duration::ZERO);
            continue;
        };
        if views != number {
            (views, seen, picture) = (number, 0, None);
            hall.is_stale.store(true, Ordering::Relaxed);
        }
        let is_plain = thrown.as_ref().is_some_and(Thrown::is_plain);
        let place = is_plain.then_some(size);
        if let Some(new) = view.as_ref().and_then(|of| of.shows(&mut seen, place)) {
            hall.is_stale.store(true, Ordering::Relaxed);
            picture = match canvas.painter.picture(&new) {
                Ok(()) => Some(new.format()),
                Err(problem) => {
                    if trouble.as_ref() != Some(&problem) {
                        aside(&format!("{problem}, for the picture\n"));
                        *held(&hall.trouble) = Some(problem.clone());
                        trouble = Some(problem);
                        wake();
                    }
                    None
                }
            };
        }
        if !is_as_before(&thrown, &lies) {
            lies = thrown;
            hall.is_stale.store(true, Ordering::Relaxed);
        }
        again = view.as_ref().and_then(View::shows_again);
        let is_stale = hall.is_stale.swap(false, Ordering::Relaxed);
        if !is_stale && drawn.elapsed() < QUIET {
            frame = Some(ready);
            continue;
        }
        let texture = ready.texture.create_view(&Default::default());
        let target = Target {
            view: &texture,
            size: [ready.texture.width(), ready.texture.height()],
            pixels_per_point: 1.0,
        };
        match &lies {
            Some(thrown) => slate.draws(&mut canvas.painter, target, picture, thrown),
            None => canvas.painter.paint(target, &[]),
        }
        canvas.painter.present(ready);
        drawn = Instant::now();
        if is_stale {
            hall.shown.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Where such a picture stands by itself in a window of this size, in pixels.
fn stands(thrown: &Thrown, picture: Format, window: [u32; 2]) -> Rect {
    let sides = Vec2::from(window.map(|side| side as f32));
    thrown.stands(picture, Rect::from_min_size(Pos2::ZERO, sides), 1.0)
}

/// What [`crate::paint::Painter`] is to draw into a window of that size, so that the picture stands there as its output
/// says, over black, and nothing else does.
pub fn on_the_wall(picture: Option<Format>, window: [u32; 2]) -> Vec<ClippedPrimitive> {
    let drawn = picture.map(|picture| {
        let whole = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        let mut mesh = Mesh::with_texture(PICTURE);
        let stands = stands(&Thrown::default(), picture, window);
        mesh.add_rect_with_uv(stands, whole, Color32::WHITE);
        ClippedPrimitive {
            clip_rect: Rect::EVERYTHING,
            primitive: Primitive::Mesh(mesh),
        }
    });
    drawn.into_iter().collect()
}

/// What draws the surfaces of a mapping, and the lines and letters of its test grid.
pub struct Slate {
    context: Context,
}

impl Slate {
    pub fn new(fonts: FontDefinitions) -> Slate {
        let context = Context::default();
        context.set_fonts(fonts);
        Slate { context }
    }

    /// Draws the picture that the painter holds, which is such a one, as it is thrown, over black.
    pub fn draws(
        &self,
        painter: &mut Painter,
        target: Target<'_>,
        picture: Option<Format>,
        thrown: &Thrown,
    ) {
        let Some(picture) = picture.filter(|_| !thrown.is_plain()) else {
            return painter.paint(target, &on_the_wall(picture, target.size));
        };
        let sides = Vec2::from(target.size.map(|side| side as f32));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, sides)),
            ..RawInput::default()
        };
        let mut output = self.context.run_ui(input, |ui| {
            thrown.paint(ui.painter(), stands(thrown, picture, target.size));
        });
        let primitives = self.context.tessellate(output.shapes, 1.0);
        painter.take(&mut output.textures_delta);
        painter.paint(target, &primitives);
        painter.let_go(&mut output.textures_delta);
    }
}

/// How many were counted within the last second before now.
fn rate(counted: &mut VecDeque<(Instant, usize)>, now: Instant) -> usize {
    let second = Duration::from_secs(1);
    let is_old = |of: &(Instant, usize)| now.saturating_duration_since(of.0) >= second;
    // One from before stays, to count from.
    while counted.get(1).is_some_and(is_old) {
        counted.pop_front();
    }
    let (Some(first), Some(last)) = (counted.front(), counted.back()) else {
        return 0;
    };
    let lasts = last.0.saturating_duration_since(first.0).max(second);
    ((last.1 - first.1) as f64 / lasts.as_secs_f64()).round() as usize
}

/// What a lock holds, also where the other thread broke down holding it.
fn held<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rate_is_that_of_the_last_second() {
        let begun = Instant::now();
        let mut counted = VecDeque::new();
        let mut at = |tenths: u64, shown| {
            let now = begun + Duration::from_millis(100 * tenths);
            counted.push_back((now, shown));
            rate(&mut counted, now)
        };
        assert_eq!(at(0, 7), 0);
        assert_eq!(at(5, 37), 30);
        for tenth in 6..=20 {
            at(tenth, 7 + 6 * tenth as usize);
        }
        assert_eq!(at(21, 7 + 6 * 21), 60);
        // It stands still.
        assert_eq!(at(26, 7 + 6 * 21), 30);
        assert_eq!(at(31, 7 + 6 * 21), 0);
        assert_eq!(at(60, 7 + 6 * 21), 0);
    }

    #[test]
    fn a_screen_is_known_again_by_its_name() {
        let screen = |name: Option<&str>, x, width| Screen {
            name: name.map(str::to_string),
            position: PhysicalPosition::new(x, 0),
            size: PhysicalSize::new(width, 1080),
            rate: Some(59_940),
        };
        let projector = screen(Some(r"\\.\DISPLAY2"), 1920, 1920);
        assert_eq!(projector.title(), "DISPLAY2  1920x1080  59.94 Hz");
        let desk = screen(Some(r"\\.\DISPLAY1"), 0, 1920);
        let larger = screen(Some(r"\\.\DISPLAY2"), 0, 3840);
        assert_eq!(projector.among(&[&desk, &larger], &[]), Some(1));
        assert_eq!(projector.among(&[&desk], &[]), None);
        let nameless = screen(None, 1920, 1920);
        assert_eq!(nameless.among(&[&screen(None, 1920, 1280)], &[]), Some(0));
    }

    /// The picture never comes to lie over the desk because its screen is of the same kind.
    #[test]
    fn two_screens_with_one_name_are_told_apart() {
        let screen = |x| Screen {
            name: Some("Monitor #1".to_string()),
            position: PhysicalPosition::new(x, 0),
            size: PhysicalSize::new(1920, 1080),
            rate: None,
        };
        let (desk, projector) = (screen(0), screen(1920));
        assert_eq!(
            Screen::titles([&desk, &projector]),
            ["Monitor #1  1920x1080", "Monitor #1  1920x1080  (2)"]
        );
        let others = [desk.clone()];
        assert_eq!(projector.among(&[&desk, &projector], &others), Some(1));
        assert_eq!(projector.among(&[&desk], &others), None);
        assert_eq!(projector.among(&[&desk, &screen(-1920)], &others), Some(1));
    }

    #[test]
    fn a_bell_that_has_rung_before_is_heard() {
        let bell = Bell::default();
        bell.rings();
        let mut heard = 0;
        assert_eq!(bell.waits(&mut heard, None).number, 0);
        // It has not rung since.
        assert_eq!(bell.waits(&mut heard, Some(Duration::ZERO)).number, 0);
        bell.has(None);
        assert_eq!(bell.waits(&mut heard, None).number, 1);
    }

    /// The mapping of one program is never that of the next.
    #[test]
    fn another_program_has_no_mapping_yet() {
        let (bell, mut heard) = (Bell::default(), 0);
        let thrown = Thrown::default();
        bell.throws(Some(thrown.clone()));
        assert!(bell.waits(&mut heard, None).thrown.is_some());
        // The same again is nothing new.
        let before = heard;
        bell.throws(Some(thrown));
        bell.waits(&mut heard, Some(Duration::ZERO));
        assert_eq!(heard, before);
        bell.has(None);
        assert!(bell.waits(&mut heard, None).thrown.is_none());
    }
}
