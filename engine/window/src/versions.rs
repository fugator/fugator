//! What the program was before, each version as a picture with its time, and the way back to it. A version that has performed
//! for a while is kept once another one takes its place, so not each stop of a slider, and the last one when the window
//! lets the program go. All that is read and written for it goes on beside the window, on a thread of its own, and only at
//! the end the window waits for that, and not for long.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use egui::{
    Align2, Color32, ColorImage, Context, CursorIcon, FontId, Rect, RichText, Role, ScrollArea,
    Sense, Stroke, StrokeKind, TextStyle, TextureHandle, TextureId, TextureOptions, Ui, Vec2,
    WidgetInfo,
};
use fugator::Clocks;
use fugator::picture::Picture;
use fugator::project::{File, Project};
use fugator::versions::{Small, Version, sum_of};

use crate::desk::fitted;
use crate::paint::PICTURE;
use crate::text::{Other, called, others};

/// How long a version performs until it is kept.
pub const STANDS: Duration = Duration::from_secs(3);

/// What stands below the picture of the program as it is, and the button that leads to another one.
pub const NOW: &str = "now";
pub const GOES: &str = "go back to it";

/// What stands below that picture as long as there is no other one.
const SAYS: &str =
    "A version that has performed for a few seconds comes here once another one takes its place.";
/// And in the place of a picture that a version does not have.
const NOTHING: &str = "no picture";
/// What is said of a version that stands in the files.
const THE_SAME: &str = "This is what stands in the files.";

/// How large a picture is here, and how much room the words below it have, in points.
const PLACE: Vec2 = Vec2::new(160.0, 90.0);
const WORDS: f32 = 18.0;
/// How many lines that are other ones stand there at most.
const LINES: usize = 12;
/// How many pictures it has at hand. Of more it reads those again that one sees.
const MOST: usize = 300;
/// How long it is until it looks for what was read.
const SOON: Duration = Duration::from_millis(30);
/// How long the window waits at most until what is still to be kept is written, when it lets the program go.
const WAITS: Duration = Duration::from_secs(2);

/// What is to be done beside the window.
enum Job {
    /// This performs from now on.
    Performs(Project),
    /// What performs is to be kept: it began then, and this was seen last of it.
    Keeps(SystemTime, Option<Picture>),
    /// The picture of this one is to be seen.
    Looks(Version),
    /// The lines are to be seen that are other ones in it than in the files now.
    Compares(Version),
    /// The files are to be those of this version again. What performs began then.
    Goes(Version, SystemTime),
}

/// What has come of it.
enum Done {
    /// These are kept, the one that began first first, and today is this day.
    All(Vec<Version>, String),
    /// What performs has this sum.
    Performs(String),
    Looked(Version, Option<Small>),
    Compared(Version, Result<Vec<(String, Other)>, String>),
    Went(Result<(), String>),
    /// Why something cannot be kept; none where it can.
    Kept(Result<(), String>),
    /// One more job is done.
    Ready,
}

/// What reads and writes the versions.
struct Keeper {
    jobs: Option<Sender<Job>>,
    done: Receiver<Done>,
    /// How many jobs are not done yet.
    waits: usize,
    /// Nobody looks at anything any more: only what is to be kept is still written.
    is_let_go: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Keeper {
    fn of(program: &Path) -> Keeper {
        let (jobs, jobs_in) = channel();
        let (done_out, done) = channel();
        let versions = fugator::versions::Versions::of(program);
        let is_let_go = Arc::new(AtomicBool::new(false));
        let is_over = Arc::clone(&is_let_go);
        let thread = std::thread::spawn(move || {
            let mut works = Works {
                versions,
                clocks: Clocks::of_the_computer(),
                now: Vec::new(),
            };
            // It fails only where the window has let the program go, and then what is still to be kept is kept all the same.
            let _ = done_out.send(works.all());
            for job in jobs_in {
                let is_to_be_seen = matches!(job, Job::Looks(_) | Job::Compares(_));
                if is_to_be_seen && is_over.load(Ordering::Relaxed) {
                    continue;
                }
                for done in works.does(job).into_iter().chain([Done::Ready]) {
                    let _ = done_out.send(done);
                }
            }
        });
        Keeper {
            jobs: Some(jobs),
            done,
            waits: 0,
            is_let_go,
            thread: Some(thread),
        }
    }

    fn sends(&mut self, job: Job) {
        if let Some(jobs) = &self.jobs
            && jobs.send(job).is_ok()
        {
            self.waits += 1;
        }
    }
}

impl Drop for Keeper {
    /// What is to be kept is written before the window goes on, unless a disk does not answer.
    fn drop(&mut self) {
        self.jobs = None;
        self.is_let_go.store(true, Ordering::Relaxed);
        let ends = Instant::now() + WAITS;
        // The thread ends once all is done, and nothing comes from it then.
        let last = loop {
            let left = ends.saturating_duration_since(Instant::now());
            if let Err(last) = self.done.recv_timeout(left) {
                break last;
            }
        };
        if last == RecvTimeoutError::Disconnected
            && let Some(thread) = self.thread.take()
        {
            let _ = thread.join();
        }
    }
}

/// The thread, and the files of the program that performs.
struct Works {
    versions: fugator::versions::Versions,
    clocks: Clocks,
    now: Vec<File>,
}

impl Works {
    fn all(&self) -> Done {
        match self.versions.all() {
            Ok(all) => {
                let now = self.clocks.show(SystemTime::now());
                let today = now.split_once(' ').map_or("", |of| of.0);
                Done::All(all, today.to_string())
            }
            Err(why) => Done::Kept(Err(why)),
        }
    }

    fn does(&mut self, job: Job) -> Vec<Done> {
        match job {
            Job::Performs(project) => {
                self.now = self.versions.files_of(&project);
                vec![Done::Performs(sum_of(&self.now))]
            }
            Job::Keeps(began, picture) => {
                let when = self.clocks.show(began);
                let kept = self.versions.keeps(&self.now, &when, picture.as_ref());
                let looks = kept.as_ref().ok().map(|of| self.looks(of.clone()));
                let kept = Done::Kept(kept.map(|_| ()));
                [self.all(), kept].into_iter().chain(looks).collect()
            }
            Job::Looks(version) => vec![self.looks(version)],
            Job::Compares(version) => {
                let others = self.compares(&version);
                vec![Done::Compared(version, others)]
            }
            Job::Goes(version, began) => {
                let when = [began, SystemTime::now()].map(|of| self.clocks.show(of));
                let when = [when[0].as_str(), when[1].as_str()];
                let went = self.versions.goes_back(&version, &self.now, when);
                vec![self.all(), Done::Went(went)]
            }
        }
    }

    fn looks(&self, version: Version) -> Done {
        let picture = self.versions.picture(&version);
        Done::Looked(version, picture)
    }

    /// The lines that are other ones, each with the name of its file.
    fn compares(&self, version: &Version) -> Result<Vec<(String, Other)>, String> {
        let mut all = Vec::new();
        for of in self.versions.files(version)? {
            let now = self.versions.stands(&of.name)?.unwrap_or_default();
            let others = others(&now, &of.text).into_iter();
            all.extend(others.map(|line| (of.name.clone(), line)));
        }
        Ok(all)
    }
}

/// What performs.
struct Now {
    project: Project,
    began: (Instant, SystemTime),
    /// What was seen last of it.
    picture: Option<Picture>,
}

/// A picture that is asked for, or there.
enum Card {
    Asked,
    There(Option<TextureHandle>),
}

/// The version that one has chosen, and the lines that are other ones in it, as soon as they are known.
struct Chosen {
    version: Version,
    others: Option<Result<Vec<(String, Other)>, String>>,
    /// Whether it was brought into sight.
    is_in_sight: bool,
}

/// The versions of a program, as one sees them in the window.
#[derive(Default)]
pub struct Versions {
    /// None where nothing is kept.
    keeper: Option<Keeper>,
    stands: Duration,
    all: Vec<Version>,
    today: String,
    now: Option<Now>,
    /// Whether another version has performed before.
    has_changed: bool,
    /// The sum of what performs.
    sum: Option<String>,
    cards: HashMap<Version, Card>,
    chosen: Option<Chosen>,
    /// Why the last one could not be kept, and why one has not gone back.
    problem: Option<String>,
    refused: Option<String>,
    /// To which window the pictures belong: another GPU has a new one.
    context: Option<Context>,
}

impl Drop for Versions {
    /// The last one is kept, too, unless nobody has ever changed the program here.
    fn drop(&mut self) {
        if self.has_changed || !self.all.is_empty() {
            self.ends();
        }
    }
}

impl Versions {
    /// Those of the program in this file, each of which is kept once it has performed for so long.
    pub fn of(program: &Path, stands: Duration) -> Versions {
        let mut versions = Versions::default();
        (versions.keeper, versions.stands) = (Some(Keeper::of(program)), stands);
        versions
    }

    /// Whether it keeps any.
    pub fn is_there(&self) -> bool {
        self.keeper.is_some()
    }

    /// Whether something of them is still to be read or written.
    pub fn is_busy(&self) -> bool {
        self.keeper.as_ref().is_some_and(|of| of.waits > 0)
    }

    fn sends(&mut self, job: Job) {
        if let Some(keeper) = &mut self.keeper {
            keeper.sends(job);
        }
    }

    /// This program performs from now on.
    pub fn performs(&mut self, project: &Project) {
        if !self.is_there() {
            return;
        }
        if let Some(now) = &self.now {
            if now.project.files().eq(project.files()) {
                // The files can have held something else meanwhile, which did not perform.
                self.compares();
                return;
            }
            self.has_changed = true;
        }
        self.ends();
        self.now = Some(Now {
            project: project.clone(),
            began: (Instant::now(), SystemTime::now()),
            picture: None,
        });
        self.sum = None;
        self.sends(Job::Performs(project.clone()));
        self.compares();
    }

    /// What performs is let go.
    fn ends(&mut self) {
        if let Some(now) = self.now.take()
            && now.began.0.elapsed() >= self.stands
        {
            self.sends(Job::Keeps(now.began.1, now.picture));
        }
    }

    /// This is to be seen of what performs.
    pub fn sees(&mut self, picture: Option<&Picture>) {
        if let (Some(now), Some(picture)) = (&mut self.now, picture) {
            now.picture = Some(picture.clone());
        }
    }

    /// The lines of the version that one has chosen are compared with the files anew, as something else stands there now.
    pub fn compares(&mut self) {
        if let Some(chosen) = &self.chosen {
            self.sends(Job::Compares(chosen.version.clone()));
        }
    }

    /// Takes what was read and written since the last frame.
    pub fn hears(&mut self, context: &Context) {
        if self.context.as_ref() != Some(context) {
            self.cards.clear();
            self.context = Some(context.clone());
        }
        let Some(keeper) = &mut self.keeper else {
            return;
        };
        let all: Vec<Done> = keeper.done.try_iter().collect();
        keeper.waits -= all.iter().filter(|of| matches!(of, Done::Ready)).count();
        if self.is_busy() {
            context.request_repaint_after(SOON);
        }
        for done in all {
            match done {
                Done::All(all, today) => (self.all, self.today) = (all, today),
                Done::Performs(sum) => self.sum = Some(sum),
                Done::Looked(version, small) => {
                    let texture = small.map(|of| {
                        let size = of.size.map(|side| side as usize);
                        let image = ColorImage::from_rgba_unmultiplied(size, &of.rgba);
                        context.load_texture("version", image, TextureOptions::LINEAR)
                    });
                    self.cards.insert(version, Card::There(texture));
                }
                Done::Compared(version, others) => {
                    if let Some(chosen) = &mut self.chosen
                        && chosen.version == version
                    {
                        chosen.others = Some(others);
                    }
                }
                Done::Went(went) => {
                    self.refused = went.err();
                    self.compares();
                }
                Done::Kept(kept) => self.problem = kept.err(),
                Done::Ready => {}
            }
        }
    }

    /// Shows them, with the picture of this size that the program gives.
    pub fn show(&mut self, picture: Option<[u32; 2]>, ui: &mut Ui) {
        egui::Frame::central_panel(ui.style()).show(ui, |ui| {
            let warns = ui.visuals().warn_fg_color;
            if let Some(why) = &self.problem {
                ui.colored_label(warns, format!("not kept: {why}"));
            }
            if let Some(why) = &self.refused {
                ui.colored_label(ui.visuals().error_fg_color, format!("not gone back: {why}"));
            }
            let mut goes = false;
            if let Some(chosen) = &self.chosen {
                let below = egui::Panel::bottom("version").resizable(false);
                goes = below.show(ui, |ui| chosen.show(ui)).inner;
            }
            let all = ScrollArea::vertical().auto_shrink(false);
            all.show(ui, |ui| self.shows_all(picture, ui));
            if goes {
                self.goes();
            }
        });
    }

    fn shows_all(&mut self, picture: Option<[u32; 2]>, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        let is_now = |of: &Version| self.sum.as_deref() == Some(of.sum());
        let is_kept = self.all.iter().any(is_now);
        let (mut clicked, mut wants) = (None, Vec::new());
        ui.horizontal_wrapped(|ui| {
            if !is_kept && self.now.is_some() {
                let picture = picture.map(|size| (PICTURE, size));
                shows(picture, NOTHING, NOW, [false, true], ui);
            }
            for version in self.all.iter().rev() {
                let card = self.cards.get(version);
                let (picture, says) = match card {
                    Some(Card::There(Some(of))) => {
                        let size = of.resolution().map(|side| side as u32);
                        (Some((of.id(), size)), "")
                    }
                    Some(Card::There(None)) => (None, NOTHING),
                    Some(Card::Asked) | None => (None, ""),
                };
                let (day, mut words) = version.when();
                if day != self.today {
                    words = format!("{day} {words}");
                }
                if is_now(version) {
                    words = format!("{words} {NOW}");
                }
                let chosen = self.chosen.as_mut().filter(|of| of.version == *version);
                let of = [chosen.is_some(), is_now(version)];
                let hand = shows(picture, says, &words, of, ui);
                if let Some(chosen) = chosen.filter(|of| of.others.is_some() && !of.is_in_sight) {
                    // What stands below them takes a part of their room.
                    hand.scroll_to_me(None);
                    chosen.is_in_sight = true;
                }
                if ui.is_rect_visible(hand.rect) && card.is_none() {
                    wants.push(version.clone());
                }
                if hand.clicked() {
                    clicked = Some(version.clone());
                }
            }
        });
        if self.all.is_empty() {
            ui.add(egui::Label::new(RichText::new(SAYS).weak()).wrap());
        }
        if self.cards.len() > MOST {
            self.cards.clear();
        }
        for version in wants {
            self.cards.insert(version.clone(), Card::Asked);
            self.sends(Job::Looks(version));
        }
        if let Some(version) = clicked {
            let is_it = |of: &Chosen| of.version == version;
            // A second click lets it go. Only the button goes back: what stands below moves the pictures, so that a click can
            // come to another one than the click before.
            if self.chosen.as_ref().is_some_and(is_it) {
                self.chosen = None;
            } else {
                self.chosen = Some(Chosen {
                    version,
                    others: None,
                    is_in_sight: false,
                });
                self.refused = None;
                self.compares();
            }
            ui.ctx().request_repaint();
        }
    }

    /// Goes back to the version that one has chosen.
    fn goes(&mut self) {
        if let (Some(chosen), Some(now)) = (&self.chosen, &self.now) {
            let job = Job::Goes(chosen.version.clone(), now.began.1);
            self.sends(job);
        }
    }
}

impl Chosen {
    /// What would be another one, and the button that goes back. Gives whether one has pressed it.
    fn show(&self, ui: &mut Ui) -> bool {
        ui.add_space(4.0);
        let is_ready = matches!(&self.others, Some(Ok(others)) if !others.is_empty());
        let goes = ui.horizontal(|ui| {
            let (day, time) = self.version.when();
            ui.label(format!("{day} {time}"));
            ui.add_enabled(is_ready, egui::Button::new(GOES)).clicked()
        });
        let others = match &self.others {
            None => return false,
            Some(Err(why)) => {
                ui.colored_label(ui.visuals().warn_fg_color, why);
                return false;
            }
            Some(Ok(others)) if others.is_empty() => {
                ui.weak(THE_SAME);
                return false;
            }
            Some(Ok(others)) => others,
        };
        let has_several = others.iter().any(|(file, _)| *file != others[0].0);
        for (file, line) in others.iter().take(LINES) {
            let file = match has_several {
                true => format!("{}: ", called(file)),
                false => String::new(),
            };
            let says = match line {
                Other::Gone(line) => RichText::new(format!("- {file}{line}")).weak(),
                Other::New(line) => RichText::new(format!("+ {file}{line}")),
            };
            ui.add(egui::Label::new(says.monospace()).truncate());
        }
        if let Some(more) = others.len().checked_sub(LINES + 1) {
            ui.weak(format!("and {} lines more", more + 1));
        }
        ui.add_space(4.0);
        goes.inner
    }
}

/// Shows a picture with words below it, or these words in its place. One can click on it. It is framed where it is chosen,
/// and otherwise where it is what performs.
fn shows(
    picture: Option<(TextureId, [u32; 2])>,
    says: &str,
    words: &str,
    [is_chosen, is_now]: [bool; 2],
    ui: &mut Ui,
) -> egui::Response {
    let (place, hand) = ui.allocate_exact_size(PLACE + Vec2::new(0.0, WORDS), Sense::click());
    hand.widget_info(|| WidgetInfo::selected(Role::Button, true, is_chosen, words));
    if !ui.is_rect_visible(place) {
        return hand;
    }
    let (lies, painter, visuals) = (
        Rect::from_min_size(place.min, PLACE),
        ui.painter(),
        ui.visuals(),
    );
    painter.rect_filled(lies, 2.0, Color32::BLACK);
    let font = TextStyle::Body.resolve(ui.style());
    match picture {
        Some((texture, size)) => {
            let place = fitted(size, lies, ui.pixels_per_point());
            let whole = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(texture, place, whole, Color32::WHITE);
        }
        None => {
            let small = FontId::new(0.85 * font.size, font.family.clone());
            painter.text(
                lies.center(),
                Align2::CENTER_CENTER,
                says,
                small,
                Color32::GRAY,
            );
        }
    }
    let frame = match (is_chosen, is_now, hand.hovered()) {
        (true, _, _) => Stroke::new(2.0, visuals.selection.bg_fill),
        (_, true, _) => Stroke::new(2.0, visuals.weak_text_color()),
        (_, _, true) => visuals.widgets.hovered.bg_stroke,
        _ => Stroke::NONE,
    };
    painter.rect_stroke(lies, 2.0, frame, StrokeKind::Outside);
    let below = lies.center_bottom() + Vec2::new(0.0, WORDS / 2.0 + 1.0);
    painter.text(
        below,
        Align2::CENTER_CENTER,
        words,
        font,
        visuals.text_color(),
    );
    hand.on_hover_cursor(CursorIcon::PointingHand)
}
