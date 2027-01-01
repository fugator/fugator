//! What stands in the window and what one does there: the picture, beside it the graph and the Controls and triggers, or
//! where one has put them (ADR-0155, ADR-0163), below what the engine has to say. It knows neither the window nor the GPU: it takes
//! what was told, and gives what was asked for.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::containers::menu::{MenuButton, MenuConfig};
use egui::emath::GuiRounding as _;
use egui::{
    Align, Color32, Context, CursorIcon, Event, Frame, Key, LayerId, Layout, PopupCloseBehavior,
    Pos2, Rect, RichText, Sense, Ui, Vec2,
};
use fugator::behind::Behind;
use fugator::command::{At, LOSS, Placed, Reason, Shown, State, Told};
use fugator::mapping::Beam;
use fugator::medium::Fit;
use fugator::mode::Mode;
use fugator::movable::{Control, Movable};
use fugator::picture::{Format, Picture};
use fugator::project::Project;
use fugator::shown::shown_value;
use fugator::touch::Place;
use fugator::typeface::Faces;
use fugator::{Program, Size, Value};

use crate::areas::{Area, Areas};
use crate::cues::{Cues, Runs};
use crate::learning::{Learned, Learning};
use crate::log::Log;
use crate::mapping::{MEASURES, Mapper, Wall};
use crate::paint::PICTURE;
use crate::performer::{Latest, News};
use crate::press::Hold;
use crate::sheet::{Over, Sheet};
use crate::text::{Text, called};
use crate::texts::{self, Words, plain, written};
use crate::thrown::Thrown;
use crate::versions::Versions;

/// The key that makes the picture fill the screen, and brings everything back.
pub const ALONE: Key = Key::F11;

/// What stands there as long as the picture is black by `Panic` (CUE-49).
pub const DARK: &str = "Panic is on: the picture is black, and the program goes on";

/// What stands on the buttons that lead to the view for the show and back.
pub const SHOW: &str = "lock for a show";
pub const UNLOCK: &str = "hold to unlock";

/// What stands before that which a locked desk does not let happen.
pub const LOCKED: &str = "locked";

/// What a locked desk says when the window is to close.
const CLOSES: &str = "closing the window, which ends the show. Close it once more to do so";

/// How long the desk says that something is locked.
const SAID: Duration = Duration::from_secs(6);

/// Who wants to close the window twice within this time is in a hurry, or holds a key, and has not read it yet.
const HURRY: Duration = Duration::from_secs(1);

/// How wide the cues are at first in the view for the show, in points.
const CUES: f32 = 400.0;

/// The part of the height that a long list of findings and effects takes at most.
const LIST: f32 = 0.25;

/// What is asked for at the desk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// A line is to come in, as `fugator play` takes it on standard input.
    Line(String),
    /// The version that waits is to come, although something gets lost.
    Confirm,
    /// Another program is to be chosen.
    Programs,
    /// The program is to begin anew, as its files are now.
    Again,
    /// A picture is to be seen there, too.
    On(Onto),
    /// The projector with this number is to throw this.
    Throws(usize, Beam),
    /// The projector with this number is to go, or all of them.
    Back(Option<usize>),
}

/// Where else the picture can be seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Onto {
    /// In a window that one moves oneself.
    Window,
    /// On the whole of the screen that is called so.
    Screen(String),
}

/// The screens beside the one with the desk, and the pictures there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Elsewhere {
    /// Those on which no picture is to be seen yet.
    pub screens: Vec<String>,
    pub projectors: Vec<Projected>,
}

/// A window with a picture on a projector or another screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projected {
    /// Its number, by which one speaks of it.
    pub id: usize,
    pub on: Onto,
    /// What it throws; none as long as that is not known.
    pub beam: Option<Beam>,
    /// How large it is, in pixels.
    pub size: [u32; 2],
    /// How many pictures were shown there within the last second.
    pub rate: usize,
    /// Whether that screen is not there just now.
    pub is_gone: bool,
}

impl Elsewhere {
    /// What stands on the button that leads there.
    fn says(&self) -> String {
        let rates = self.projectors.iter().map(|of| of.rate.to_string());
        let rates = rates.collect::<Vec<_>>().join(", ");
        match self.projectors.len() {
            0 => "projector".to_string(),
            1 => format!("projector: {rates} pictures a second"),
            count => format!("{count} projectors: {rates} pictures a second"),
        }
    }

    /// What this projector can throw of these outputs: each of them, what others throw, and of each output one part more
    /// that no other one throws yet.
    fn beams(&self, of: &Projected, outputs: &[String]) -> Vec<Beam> {
        let others = self.projectors.iter().filter(|other| other.id != of.id);
        let thrown: Vec<&Beam> = others.filter_map(|other| other.beam.as_ref()).collect();
        let mut all = Vec::new();
        for output in outputs {
            let mut numbered = (1..).map(|number| Beam {
                output: output.clone(),
                number,
            });
            all.push(Beam::of(output));
            all.extend(numbered.find(|of| !thrown.contains(&of)));
        }
        let own = of.beam.iter().chain(thrown);
        all.extend(own.filter(|of| outputs.contains(&of.output)).cloned());
        let place = |of: &Beam| outputs.iter().position(|output| *output == of.output);
        all.sort_by_key(|of| (place(of), of.number));
        all.dedup();
        all
    }
}

/// The desk of a program.
pub struct Desk {
    /// What the program is called.
    name: String,
    size: Size,
    /// Its graph.
    sheet: Sheet,
    /// Its text.
    text: Text,
    /// What it was before.
    before: Versions,
    /// Where its picture goes on the wall.
    mapper: Mapper,
    /// What was told of it until now.
    log: Log,
    /// How many versions of a program it has heard of.
    versions: usize,
    faders: Vec<Fader>,
    triggers: Vec<String>,
    learning: Learning,
    cues: Cues,
    /// The keys that the program takes, each with the line it stands for.
    keys: BTreeMap<String, String>,
    /// The lines that are not judged yet, in their order.
    sent: VecDeque<String>,
    findings: Vec<Placed>,
    /// What concerns the program that performs, or the window: why it stops, or what cannot be shown.
    problem: Option<String>,
    /// Why the version that was saved last does not perform.
    kept: Option<Reason>,
    /// The last line that was refused or message that was missed, until a line is taken.
    refused: Option<String>,
    /// The islands that go on where they were when the program stopped.
    resumed: Vec<String>,
    /// The islands that leave out ticks, and what there is to say of each.
    behind: BTreeMap<String, Behind<At>>,
    /// The devices of the program that performs, and how it is with each.
    devices: Vec<(String, State)>,
    has_ended: bool,
    /// Whether the program comes from another computer.
    follows: bool,
    latest: Option<Seen>,
    /// The outputs for a picture that the program has.
    outputs: Vec<String>,
    /// The one whose picture one sees; none before the program gave one.
    output: Option<String>,
    /// What one has chosen to see in the place of what the program gives first.
    beam: Option<Beam>,
    /// How large the picture is that is to be seen, in texels.
    picture: Option<Format>,
    /// The same of what the painter holds; it is another one only while a picture fades into one that lies otherwise.
    drawn: Option<Format>,
    /// Where it stands in the window; none while another area lies over it.
    stands: Option<Stands>,
    /// Whether the area of the mapping or that of the versions shows it, too, where it counts by its own size.
    is_laid: bool,
    /// Whether nothing is seen but the picture.
    is_alone: bool,
    mode: Mode,
    /// Whether one plays the show and nothing can be changed.
    is_locked: bool,
    unlocks: Hold,
    /// What is locked, and when someone wanted it last.
    refuses: Option<(&'static str, Instant)>,
    elsewhere: Elsewhere,
    rate: Rate,
}

/// The last tick, without its picture.
struct Seen {
    number: usize,
    late: usize,
    shown: Shown,
}

/// Where the picture stands in the window.
#[derive(Clone, Copy, Debug)]
struct Stands {
    whole: Rect,
    /// What one sees of it lies in this place.
    place: Rect,
    /// So many pixels are there; none where a mapping says what goes where.
    pixels: Option<[u32; 2]>,
    layer: LayerId,
}

/// A Control at the desk. Where its fader stands is not kept here a second time: it is what is on its way to the engine,
/// or else where the engine last took it to (SRC-16).
struct Fader {
    control: Control,
    /// Where the engine last took it to; none where nothing has moved it, so that it stands on its `:default`.
    taken: Option<Value>,
    /// The same in words for a Control that has neither a slider nor a box.
    words: Option<String>,
    /// What is typed at a Control that has neither a slider nor a box nor choices: an expression of Fuga.
    typed: String,
}

impl Fader {
    fn of(control: Control) -> Fader {
        Fader {
            control,
            taken: None,
            words: None,
            typed: String::new(),
        }
    }

    /// The value that this line moves the fader to; none where it moves another one or has an expression.
    fn moved(&self, line: &str) -> Option<Value> {
        let (name, value) = line.split_once(' ')?;
        if name != self.control.name {
            return None;
        }
        match self.control.default.as_ref()? {
            Value::Float(_) => value.parse().ok().map(Value::Float),
            Value::Int(_) => value.parse().ok().map(Value::Int),
            Value::Bool(_) => value.parse().ok().map(Value::Bool),
            _ => {
                let mut choices = self.control.choices.iter();
                // Where a cue has moved it the engine says the value, and not how a line names that.
                let said = choices.find(|of| of.text == value || shown_value(&of.value) == value);
                Some(said?.value.clone())
            }
        }
    }

    /// The engine has taken it where this line says.
    fn is_taken(&mut self, line: &str) {
        let Some(value) = line.strip_prefix(&self.control.name) else {
            return;
        };
        let moved = self.moved(line);
        if value.starts_with(' ') && !self.has_a_slider_or_a_box() {
            self.words = Some(value.trim().to_string());
        }
        self.taken = moved.or(self.taken.take());
    }

    fn has_a_slider_or_a_box(&self) -> bool {
        matches!(
            self.control.default,
            Some(Value::Float(_) | Value::Int(_) | Value::Bool(_))
        )
    }

    /// The same fader in another version, which can have its Control in another way: with choices where one has typed, or
    /// the other way round.
    fn goes_on(self, control: Control) -> Fader {
        let mut fader = Fader { control, ..self };
        if fader.has_a_slider_or_a_box() {
            fader.words = None;
        } else if !fader.control.choices.is_empty() {
            let line = fader.words.as_ref();
            let line = line.map(|words| format!("{} {words}", fader.control.name));
            fader.taken = line.and_then(|line| fader.moved(&line));
            if fader.taken.is_none() {
                fader.words = None;
            }
        }
        fader
    }

    /// Shows the fader where it stands, below its name, and gives the line where someone moves it.
    fn show(&mut self, stands: Option<Value>, ui: &mut Ui) -> Option<String> {
        // The number beside a slider needs its place.
        ui.spacing_mut().slider_width = (ui.available_width() - 70.0).max(40.0);
        let range = self.control.range.as_ref();
        // What one types counts once it is whole, not digit by digit.
        let value = match stands {
            Some(Value::Float(stands)) => {
                let mut x = stands;
                let is_moved = match range {
                    // It may stand outside, where the range has become smaller since; the engine keeps that, too.
                    Some(&[Value::Float(lo), Value::Float(hi)]) => {
                        x = x.max(lo).min(hi);
                        let slider = egui::Slider::new(&mut x, lo..=hi);
                        ui.add(slider.update_while_editing(false)).changed()
                    }
                    _ => {
                        // The larger it is, the larger the steps.
                        let speed = (0.01 * x.abs()).max(0.001);
                        let number = egui::DragValue::new(&mut x).speed(speed);
                        ui.add(number.update_while_editing(false)).changed()
                    }
                };
                // `Display` never writes an exponent, and leaves out the point that makes it a Float (NUM-02).
                let text = x.to_string();
                let point = if text.contains('.') { "" } else { ".0" };
                (is_moved && x.is_finite()).then(|| text + point)
            }
            Some(Value::Int(stands)) => {
                let mut n = stands;
                let is_moved = match range {
                    Some(&[Value::Int(lo), Value::Int(hi)]) => {
                        n = n.max(lo).min(hi);
                        let slider = egui::Slider::new(&mut n, lo..=hi);
                        ui.add(slider.update_while_editing(false)).changed()
                    }
                    _ => {
                        let number = egui::DragValue::new(&mut n).speed(0.1);
                        ui.add(number.update_while_editing(false)).changed()
                    }
                };
                is_moved.then(|| n.to_string())
            }
            Some(Value::Bool(stands)) => {
                let mut is_on = stands;
                let is_moved = ui.checkbox(&mut is_on, "").changed();
                is_moved.then(|| is_on.to_string())
            }
            Some(stands) if !self.control.choices.is_empty() => {
                let mut pressed = None;
                ui.horizontal_wrapped(|ui| {
                    for of in &self.control.choices {
                        let (is_it, name) = (of.value == stands, shown_value(&of.value));
                        // The word alone, without the brackets around it.
                        let name = name.trim_matches(['(', ')']);
                        if ui.selectable_label(is_it, name).clicked() && !is_it {
                            pressed = Some(of.text.clone());
                        }
                    }
                });
                pressed
            }
            _ => {
                if let Some(stands) = &self.words {
                    ui.weak(stands);
                }
                let default = self.control.default.as_ref().map(shown_value);
                let field = egui::TextEdit::singleline(&mut self.typed)
                    .hint_text(default.unwrap_or_else(|| "a value, then Enter".to_string()))
                    .desired_width(f32::INFINITY);
                let is_left = ui.add(field).lost_focus();
                let is_sent = is_left && ui.input(|of| of.key_pressed(Key::Enter));
                let typed = self.typed.trim();
                (is_sent && !typed.is_empty()).then(|| typed.to_string())
            }
        };
        value.map(|value| format!("{} {value}", self.control.name))
    }
}

impl Desk {
    /// The desk of a program that is called so, before anything was told of it. Its picture has this size.
    pub fn new(name: String, size: Size) -> Desk {
        let mut sheet = Sheet::default();
        sheet.judges(size);
        Desk {
            name,
            size,
            sheet,
            text: Text::default(),
            before: Versions::default(),
            mapper: Mapper::default(),
            log: Log::new(),
            versions: 0,
            faders: Vec::new(),
            triggers: Vec::new(),
            learning: Learning::default(),
            cues: Cues::default(),
            keys: BTreeMap::new(),
            sent: VecDeque::new(),
            findings: Vec::new(),
            problem: None,
            kept: None,
            refused: None,
            resumed: Vec::new(),
            behind: BTreeMap::new(),
            devices: Vec::new(),
            has_ended: false,
            follows: false,
            latest: None,
            outputs: Vec::new(),
            output: None,
            beam: None,
            picture: None,
            drawn: None,
            stands: None,
            is_laid: false,
            is_alone: false,
            mode: Mode::default(),
            is_locked: false,
            unlocks: Hold::default(),
            refuses: None,
            elsewhere: Elsewhere::default(),
            rate: Rate::default(),
        }
    }

    /// The program comes from another computer, whatever performs there.
    pub fn follows(&mut self) {
        self.follows = true;
    }

    /// What the program is called.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The program performs in this mode. In a show and in an installation nobody works on it, so the desk begins locked.
    pub fn is_in(&mut self, mode: Mode) {
        self.mode = mode;
        self.is_locked = matches!(mode, Mode::Show | Mode::Installation);
    }

    /// Whether one sees the view for the show, in which nothing can be changed.
    pub fn is_locked(&self) -> bool {
        self.is_locked
    }

    /// Whether this may happen, which would change or end the show. Where it is locked, the desk says so.
    pub fn allows(&mut self, what: &'static str) -> bool {
        if self.is_locked {
            self.refuses = Some((what, Instant::now()));
        }
        !self.is_locked
    }

    /// Where one puts the nodes of its graph is kept in this file.
    pub fn keeps_places_in(&mut self, file: PathBuf) {
        self.sheet.keeps_in(file);
    }

    /// Which part of its picture goes where on the wall is kept in this file.
    pub fn keeps_mapping_in(&mut self, file: PathBuf) {
        self.mapper.keeps_in(file);
    }

    /// Versions of this program are kept beside it, each of which has performed for so long.
    pub fn keeps_versions(&mut self, program: &Path, stands: Duration) {
        self.before = Versions::of(program, stands);
    }

    /// Whether something of these versions is still to be read or written.
    pub fn reads_versions(&self) -> bool {
        self.before.is_busy()
    }

    /// The picture is that of this output; none before the program gave one.
    pub fn is_of(&mut self, output: Option<String>) {
        let (name, output) = match &self.beam {
            Some(beam) => (Some(beam.to_string()), Some(beam.output.clone())),
            None => (output.clone(), output),
        };
        self.mapper.is_of(name);
        self.output = output.or(self.output.take());
    }

    /// The output whose picture one sees; none before the program gave one.
    pub fn output(&self) -> Option<&str> {
        self.output.as_deref()
    }

    /// The output that one has chosen to see here; none for the one that the program gives something first.
    pub fn turned_to(&self) -> Option<&str> {
        self.beam.as_ref().map(|of| of.output.as_str())
    }

    /// Shows this from now on.
    fn turns_to(&mut self, beam: Beam) {
        if self.output.as_ref() != Some(&beam.output) {
            // What stands there is that of the other one.
            (self.picture, self.drawn) = (None, None);
        }
        self.beam = Some(beam);
        self.is_of(None);
    }

    /// The names of the outputs for a picture that the program has; none as long as nobody knows them.
    pub fn outputs(&self) -> &[String] {
        &self.outputs
    }

    /// What there is beside the mapping that one sees.
    fn wall(&self) -> Wall {
        let thrown = self.elsewhere.projectors.iter();
        let mut thrown: Vec<(Beam, [u32; 2])> = thrown
            .filter_map(|of| Some((of.beam.clone()?, of.size)))
            .collect();
        thrown.sort_by(|a, b| a.0.cmp(&b.0));
        thrown.dedup_by(|a, b| a.0 == b.0);
        let mut beams: Vec<Beam> = Vec::new();
        for output in &self.outputs {
            beams.push(Beam::of(output));
            let of_it = thrown.iter().filter(|(of, _)| of.output == *output);
            beams.extend(of_it.map(|(of, _)| of.clone()).filter(|of| of.number > 1));
        }
        let is_seen = |of: &Beam| Some(&of.output) == self.output.as_ref();
        thrown.retain(|(of, _)| is_seen(of));
        Wall {
            beams,
            shared: thrown,
        }
    }

    /// What a projector throws of the picture that one sees.
    pub fn thrown(&self) -> Thrown {
        self.in_the_light(self.mapper.thrown().clone())
    }

    /// What this projector throws.
    pub fn throws(&self, beam: &Beam) -> Thrown {
        self.in_the_light(self.mapper.throws(beam))
    }

    /// While `Panic` is on nobody sees a test grid either (CUE-49).
    fn in_the_light(&self, thrown: Thrown) -> Thrown {
        match self.is_dark() {
            true => thrown.without_a_grid(),
            false => thrown,
        }
    }

    fn is_dark(&self) -> bool {
        self.latest.as_ref().is_some_and(|of| of.shown.is_dark)
    }

    /// Where which part of its picture goes, as it stands there.
    pub fn mapper(&self) -> &Mapper {
        &self.mapper
    }

    /// Its graph, as it stands there.
    pub fn sheet(&self) -> &Sheet {
        &self.sheet
    }

    /// The text of its program, as it stands there.
    pub fn text(&self) -> &Text {
        &self.text
    }

    /// What was typed in the window before this program began, and is not sent, stays.
    pub fn takes_over(&mut self, unsent: Text) {
        self.text = unsent;
    }

    /// What is typed and not sent, when another program takes the place of this one.
    pub fn unsent(self) -> Text {
        self.text.unsent()
    }

    /// Whether the window can close, as someone wants it now. Where something is typed and not sent, or the desk is locked, it
    /// says so where one sees it, and closes when one wants that once more.
    pub fn lets_go(&mut self, now: Instant) -> bool {
        if !self.is_locked {
            let lets_go = self.text.lets_go();
            self.is_alone &= lets_go;
            return lets_go;
        }
        let before = self.refuses.filter(|of| of.0 == CLOSES);
        let before = before.map(|of| now.saturating_duration_since(of.1));
        let lets_go = before.is_some_and(|of| (HURRY..SAID).contains(&of));
        if !lets_go {
            // The picture stays alone where it is so: whoever sees it is not to see the desk.
            self.refuses = Some((CLOSES, now));
        }
        // What is typed and not sent is said with it.
        self.text.lets_go() && lets_go
    }

    /// Whether nothing is to be seen but the picture, on the whole screen (ADR-0155 sentence 2).
    pub fn is_alone(&self) -> bool {
        self.is_alone
    }

    /// Shows this problem until the program begins anew.
    pub fn trouble(&mut self, problem: String) {
        self.log.trouble(&self.name, &problem);
        self.problem = Some(problem);
    }

    /// Takes a tick. What is to be seen with it is not its concern, only how large that is.
    pub fn takes(&mut self, latest: &Latest) {
        // That of a version of which it has not heard yet says nothing of the graph that one sees.
        if latest.version == self.versions {
            self.sheet.runs(latest.seen.clone());
            self.cues.stand(&latest.seen.cues);
            self.before.sees(latest.picture.as_ref());
        }
        self.cues.sees(latest.number);
        self.latest = Some(Seen {
            number: latest.number,
            late: latest.late,
            shown: latest.shown.clone(),
        });
        (self.picture, self.drawn) = (latest.sees, None);
    }

    /// What one sees of the expressions of the program while it runs, so that the engine is to say it.
    pub fn watches(&self) -> Over {
        match self.is_alone {
            true => Over::Nothing,
            false => self.sheet.watches(),
        }
    }

    /// The output for the picture shows this, which need not be from the last tick, and goes over into one that is so large
    /// and lies so.
    pub fn shows(&mut self, picture: &Picture, into: Format) {
        (self.picture, self.drawn) = (Some(into), Some(picture.format()));
    }

    /// How many pixels the place of the picture has, if it lies there by itself and nowhere else in this window; none also
    /// before it was seen.
    pub fn place(&self) -> Option<[u32; 2]> {
        self.stands?.pixels.filter(|_| !self.is_laid)
    }

    /// Where else the picture can be seen, and is.
    pub fn is_elsewhere(&mut self, elsewhere: Elsewhere) {
        self.elsewhere = elsewhere;
        // Nobody sees any more where a further part of the picture goes once its projector is closed.
        let thrown = |of: &Beam| {
            let mut projectors = self.elsewhere.projectors.iter();
            projectors.any(|projector| projector.beam.as_ref() == Some(of))
        };
        let first = self.beam.as_ref().filter(|of| of.number > 1 && !thrown(of));
        if let Some(first) = first.map(|of| Beam::of(&of.output)) {
            self.turns_to(first);
        }
    }

    /// Where a place of the window lies on the picture, or beside it; none while no picture is to be seen, or where the
    /// wall shows nothing of it.
    pub fn on_the_picture(&self, at: Pos2) -> Option<Place> {
        let (stands, size) = (self.stands?.whole, self.picture?.size);
        match self.is_alone {
            true => self.thrown().place_on(stands, size, at),
            false => Some(place_on(stands, size, at)),
        }
    }

    /// Whether the picture is what one sees at this place of the window.
    pub fn is_picture(&self, at: Pos2, context: &Context) -> bool {
        let is_there = |stands: Stands| {
            // Nothing lies over the panels where no layer has the place.
            let is_there = match self.is_alone && !self.thrown().is_plain() {
                // A surface reaches beyond the picture where the screen does.
                true => self.on_the_picture(at).is_some(),
                false => stands.whole.intersect(stands.place).contains(at),
            };
            let layer = context.layer_id_at(at);
            is_there && layer.is_none_or(|top| top == stands.layer)
        };
        self.stands.is_some_and(is_there)
    }

    /// Hears what the performance tells.
    pub fn hears(&mut self, news: News) {
        self.versions += usize::from(news.is_another_version());
        match news {
            News::Begins(project) => {
                self.faders.clear();
                self.sent.clear();
                self.findings.clear();
                self.devices.clear();
                self.resumed.clear();
                self.behind.clear();
                (self.problem, self.kept, self.refused) = (None, None, None);
                self.has_ended = false;
                self.log.begins(&self.name);
                self.sheet.begins(project.clone());
                self.cues.begins();
                self.mapper.begins();
                self.has(&project);
            }
            News::Follows(size, mode) => {
                self.is_in(mode);
                self.size = size;
                self.sheet.judges(size);
            }
            News::Ended(problem) => {
                // Nobody judges what was still on its way, and no other version plays on.
                self.sent.clear();
                self.devices.clear();
                (self.has_ended, self.kept) = (true, None);
                match problem {
                    Some(problem) => self.trouble(problem),
                    None => self.log.ends(&self.name),
                }
            }
            News::Ticked {
                number,
                effects,
                late,
            } => self.log.ticks(number, effects, late),
            News::Learns(heard) => {
                if let Some(learned) = self.learning.hears(heard) {
                    self.learns(learned);
                }
            }
            News::Told(told) => {
                self.log.hears(&told, &self.name);
                self.is_told(told);
            }
        }
    }

    /// The Control for which it waits that someone turns a control of a MIDI device.
    pub fn is_learning(&self) -> Option<&str> {
        self.learning.waits()
    }

    /// Someone has pressed Escape, which only the program hears.
    pub fn waits_no_more(&mut self) {
        self.learning.ceases();
    }

    /// Writes into the text of the program which control of a MIDI device moves this Control from now on.
    fn learns(&mut self, Learned { control, number }: Learned) {
        let has_it = |of: &&Fader| {
            let numbers = of.control.turned_by.iter().flatten();
            of.control.name != control && numbers.into_iter().any(|of| Some(*of) == number)
        };
        let others = self.faders.iter().filter(has_it);
        let others: Vec<&str> = others.map(|of| of.control.name.as_str()).collect();
        match (self.sheet.is_turned_by(&control, number), number) {
            (Ok(()), Some(number)) if !others.is_empty() => {
                let says = format!("control {number} moved {} before", others.join(", "));
                self.learning.says(control, number, says);
            }
            (Ok(()), _) => {}
            (Err(why), _) => self.refused = Some(format!("not written  {control}: {why}")),
        }
    }

    fn is_told(&mut self, told: Told) {
        match told {
            Told::Findings(findings) => self.findings = findings,
            Told::Took { line, after, .. } => {
                self.is_judged(&line);
                self.cues.took(&line, after);
                self.refused = None;
                // What the engine has counts, also where the line was sent before the program was another one.
                for fader in &mut self.faders {
                    fader.is_taken(&line);
                }
            }
            Told::Moved { control, value } => {
                let line = format!("{control} {value}");
                for fader in &mut self.faders {
                    fader.is_taken(&line);
                }
            }
            // Each tick that comes later says it, too.
            Told::PutOut { is_dark } => {
                if let Some(latest) = &mut self.latest {
                    latest.shown.is_dark = is_dark;
                }
            }
            Told::Refused { line, reason } => {
                self.is_judged(&line);
                self.cues.refused(&line);
                self.refused = Some(format!("refused  {line}: {reason}"));
            }
            Told::Swapped {
                findings, project, ..
            } => {
                (self.findings, self.kept, self.refused) = (findings, None, None);
                self.has(&project);
                self.sheet.has(project);
            }
            Told::Kept { reason, findings } => {
                (self.findings, self.kept) = (findings, Some(reason));
                // Its files stand there though it does not perform.
                self.before.compares();
            }
            Told::Stops(reason) => {
                let mut says = format!("the engine stops: {}", in_words(&reason));
                if let Some(of) = texts::of_a_reason(&reason) {
                    says += &plain(&format!("\n{} {}", of.says, of.more));
                }
                // The log has heard it already.
                self.problem = Some(says);
            }
            Told::Resumed { island } => self.resumed.push(island),
            Told::Behind(of) => drop(self.behind.insert(of.island.clone(), of)),
            Told::KeepsUp { island } => drop(self.behind.remove(&island)),
            Told::Device { name, state } => {
                self.devices.retain(|(of, _)| *of != name);
                if state != State::Closed {
                    self.devices.push((name, state));
                }
            }
            Told::Missed {
                device,
                message,
                reason,
            } => self.refused = Some(format!("missed   {device} {message}: {reason}")),
            Told::Lost {
                name,
                after,
                reason,
            } => self.problem = Some(format!("{name} ends behind tick {after}: {reason}")),
            Told::Dropped {
                expression, line, ..
            } => self.refused = Some(format!("dropped  line {line}: {expression}")),
            // The ticks come another way, and what a device delivers the program shows.
            Told::Begins
            | Told::Found { .. }
            | Told::Left { .. }
            | Told::Tick { .. }
            | Told::Lasted { .. }
            | Told::Heard { .. } => {}
        }
    }

    /// The engine judges the lines in their order. What it judges besides is no line of the desk, such as the word that
    /// lets something get lost.
    fn is_judged(&mut self, line: &str) {
        self.sent.pop_front_if(|sent| sent == line);
    }

    /// This program performs from now on. Where the engine took a fader to, it stands on, if a Control of its name
    /// is still there (SRC-16, ZS-26), and what is half typed stays, too.
    fn has(&mut self, project: &Project) {
        self.text.has(project);
        self.before.performs(project);
        let (text, size) = (project.text(), self.size);
        let faces = Faces::from(project.font());
        // What breaks down in here breaks down in the performance, too, which says so.
        let movable = AssertUnwindSafe(|| Movable::of(&Program { text, size }, &faces));
        let movable = catch_unwind(movable).ok().flatten().unwrap_or_default();
        if !movable.outputs.is_empty() {
            self.outputs = movable.outputs;
            // It shows again what the program gives, where that has no such output any more.
            let outputs = &self.outputs;
            let is_there = |of: &Beam| outputs.contains(&of.output);
            self.beam = self.beam.take().filter(is_there);
        }
        let mut before = std::mem::take(&mut self.faders);
        let faders = movable.controls.into_iter().map(|control| {
            let stood = before.iter().position(|of| of.control.name == control.name);
            match stood.map(|k| before.swap_remove(k)) {
                Some(stood) => stood.goes_on(control),
                None => Fader::of(control),
            }
        });
        self.faders = faders.collect();
        self.triggers = movable.triggers;
        self.cues.has(movable.lists);
        self.keys = movable.keys;
    }

    /// Whether the program that performs takes this key, by its name as in [`Movable::keys`]. The window then does
    /// nothing else with it.
    pub fn takes_the_key(&self, name: &str) -> bool {
        !self.has_ended && self.keys.contains_key(name)
    }

    /// Such a key was pressed: gives what is asked for with it, once for each press (CUE-41).
    pub fn presses(&mut self, name: &str) -> Option<Asked> {
        let line = self.keys.get(name).filter(|_| !self.has_ended)?.clone();
        self.sent.push_back(line.clone());
        Some(Asked::Line(line))
    }

    /// Shows the desk with its areas where they are, and gives what is asked for at it.
    pub fn show(&mut self, areas: &mut Areas, ui: &mut Ui) -> Vec<Asked> {
        // Whoever plays a show gets back with the one key only.
        let is_left = self.is_alone && is_pressed(Key::Escape, ui) && !self.is_locked;
        if is_pressed(ALONE, ui) || is_left {
            self.is_alone = !self.is_alone;
        }
        self.learning.begins();
        self.before.hears(ui.ctx());
        let asked = self.shows_all(areas, ui);
        self.learning.ends();
        asked
    }

    fn shows_all(&mut self, areas: &mut Areas, ui: &mut Ui) -> Vec<Asked> {
        self.sheet.hides();
        self.text.hides();
        (self.stands, self.is_laid) = (None, false);
        let mut asked = Vec::new();
        if self.is_alone {
            let central = egui::CentralPanel::default().frame(Frame::NONE);
            central.show(ui, |ui| self.sees(ui));
            self.mapper.keep(ui);
            // Nothing but the picture, so no pointer either.
            ui.ctx().set_cursor_icon(CursorIcon::None);
            return asked;
        }
        if self.is_locked {
            // It takes the whole height, so that nothing that is said below moves a button away under the finger.
            let of_cues = egui::Panel::right("cues").default_size(CUES);
            of_cues.show(ui, |ui| self.goes(ui, &mut asked));
        }
        egui::Panel::bottom("says").show(ui, |ui| self.says(areas, ui, &mut asked));
        if self.is_locked {
            self.plays(ui, &mut asked);
            self.mapper.keep(ui);
            return asked;
        }
        let presses_nothing = self.triggers.is_empty() && self.cues.is_empty();
        let moves_nothing = self.faders.is_empty() && presses_nothing;
        let mut seen = Area::ALL.to_vec();
        seen.retain(|area| *area != Area::Controls || !moves_nothing);
        seen.retain(|area| *area != Area::Versions || self.before.is_there());
        seen.retain(|area| *area != Area::Cues || !self.cues.is_empty());
        let filled = Frame::NONE.fill(ui.visuals().panel_fill);
        let mut goes = None;
        let central = egui::CentralPanel::default().frame(filled);
        central.show(ui, |ui| {
            areas.show(ui, &seen, |area, ui| match area {
                Area::Graph => {
                    self.sheet.show(ui);
                    if let Some((marked, is_new)) = self.sheet.choice() {
                        self.text.marks(marked, is_new);
                        ui.ctx().request_repaint();
                    }
                }
                Area::Text => {
                    let kept = self.kept.as_ref();
                    let kept = kept.and_then(|of| {
                        let words = texts::of_a_reason(of);
                        let says = words.map_or(of.says.clone(), |words| plain(&words.says));
                        Some((of.at.as_ref()?, says))
                    });
                    self.text.show(ui, &self.findings, kept);
                    if let Some(at) = self.text.points() {
                        self.sheet.points_at(at);
                        ui.ctx().request_repaint();
                    }
                }
                Area::Versions => {
                    self.is_laid = true;
                    self.before.show(self.picture.map(|of| of.size), ui);
                }
                Area::Picture => self.sees(ui),
                Area::Mapping => {
                    self.is_laid = true;
                    let wall = self.wall();
                    let size = self.picture.map(|of| of.size);
                    if let Some(beam) = self.mapper.show(size, &wall, ui) {
                        self.turns_to(beam);
                        ui.ctx().request_repaint();
                    }
                }
                Area::Controls => self.moves(ui, &mut asked),
                Area::Cues => self.goes(ui, &mut asked),
                Area::Log => goes = self.log.show(ui),
            });
        });
        self.mapper.keep(ui);
        if let Some((file, line)) = goes {
            self.text.goes_to(&file, line);
            areas.brings(Area::Text);
            ui.ctx().request_repaint();
        }
        asked
    }

    /// The picture, as its output says that it lies there, over black, or the value of a program that has none.
    fn sees(&mut self, ui: &mut Ui) {
        if self.outputs.len() > 1 && !self.is_alone {
            let mut chosen = None;
            ui.horizontal_wrapped(|ui| {
                for output in &self.outputs {
                    let is_seen = self.output.as_ref() == Some(output);
                    if ui.selectable_label(is_seen, output).clicked() && !is_seen {
                        chosen = Some(Beam::of(output));
                    }
                }
            });
            if let Some(beam) = chosen {
                self.turns_to(beam);
                ui.ctx().request_repaint();
            }
        }
        let place = ui.available_rect_before_wrap();
        ui.painter().rect_filled(place, 0.0, Color32::BLACK);
        let place = place.round_to_pixels(ui.pixels_per_point());
        if let Some(picture) = self.picture {
            let drawn = self.drawn.unwrap_or(picture);
            let pixels_per_point = ui.pixels_per_point();
            let (whole, is_plain) = if self.is_alone {
                // That is what stands before the public.
                let thrown = self.thrown();
                let stands = |of| thrown.stands(of, place, pixels_per_point);
                thrown.paint(ui.painter(), stands(drawn));
                (stands(picture), thrown.is_plain())
            } else {
                let stands = |of| laid(of, place, pixels_per_point);
                let all = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                let painter = ui.painter_at(place);
                painter.image(PICTURE, stands(drawn), all, Color32::WHITE);
                (stands(picture), true)
            };
            let pixels = (place.size() * pixels_per_point).round();
            self.stands = Some(Stands {
                whole,
                place,
                pixels: is_plain.then_some([pixels.x as u32, pixels.y as u32]),
                layer: ui.layer_id(),
            });
        } else if let Some(shown) = self.latest.as_ref().map(|of| &of.shown)
            && self.beam.is_none()
            && let Some(value) = shown.value.as_ref().filter(|_| !shown.is_dark)
        {
            let value = RichText::new(value).monospace().size(24.0);
            ui.centered_and_justified(|ui| ui.label(value));
        }
    }

    /// The view for the show beside the cues and `Panic`: the picture with the Controls below it. There is nothing in it with
    /// which one changes the program.
    fn plays(&mut self, ui: &mut Ui, asked: &mut Vec<Asked>) {
        if !(self.faders.is_empty() && self.triggers.is_empty()) {
            let height = 0.35 * ui.available_height();
            let of_controls = egui::Panel::bottom("controls").default_size(height);
            let of_controls = of_controls.resizable(true).frame(Frame::NONE);
            of_controls.show(ui, |ui| self.moves(ui, asked));
        }
        let central = egui::CentralPanel::default().frame(Frame::NONE);
        central.show(ui, |ui| self.sees(ui));
    }

    /// The lists of cues, and `Panic`.
    fn goes(&mut self, ui: &mut Ui, asked: &mut Vec<Asked>) {
        let runs = Runs {
            is_dark: self.is_dark(),
            has_ended: self.has_ended,
        };
        let lines = self.cues.show(runs, ui);
        self.sends(lines, asked);
    }

    /// The triggers, the lists of cues and the Controls of the program, one below the other.
    fn moves(&mut self, ui: &mut Ui, asked: &mut Vec<Asked>) {
        let (mut lines, mut learned) = (Vec::new(), None);
        let (faders, sent, learning) = (&mut self.faders, &self.sent, &mut self.learning);
        // What stands in the text nobody changes in the view for the show, or where it is that of another computer.
        let can_learn = !self.is_locked && !self.follows;
        let triggers = self.triggers.iter().cloned();
        // In the view for the show they stand beside this.
        let lists = self.cues.lines().filter(|_| !self.is_locked);
        let buttons = triggers.chain(lists);
        Frame::central_panel(ui.style()).show(ui, |ui| {
            let all = egui::ScrollArea::vertical().auto_shrink(false);
            all.show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for line in buttons {
                        if ui.button(&line).clicked() {
                            lines.push(line);
                        }
                    }
                });
                for fader in faders {
                    ui.add_space(6.0);
                    let on_its_way = sent.iter().rev().find_map(|line| fader.moved(line));
                    let taken = || fader.taken.clone();
                    let stands = on_its_way.or_else(taken).or(fader.control.default.clone());
                    let name = fader.control.name.clone();
                    let moved = ui.push_id(name, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(&fader.control.name);
                            if can_learn {
                                learned = learning.shows(&fader.control, ui).or(learned.take());
                            }
                        });
                        if can_learn {
                            learning.explains(&fader.control, ui);
                        }
                        fader.show(stands, ui)
                    });
                    lines.extend(moved.inner);
                }
            });
        });
        if let Some(learned) = learned {
            self.learns(learned);
        }
        self.sends(lines, asked);
    }

    fn sends(&mut self, lines: Vec<String>, asked: &mut Vec<Asked>) {
        // Where nothing performs, nobody would judge a line.
        if self.has_ended {
            return;
        }
        asked.extend(lines.iter().cloned().map(Asked::Line));
        self.sent.extend(lines);
    }

    /// What the engine has to say: what is wrong, and how the performance goes. However long the list is, the picture and
    /// what one can do about it keep their place.
    fn says(&mut self, areas: &mut Areas, ui: &mut Ui, asked: &mut Vec<Asked>) {
        ui.add_space(4.0);
        let (red, yellow) = (ui.visuals().error_fg_color, ui.visuals().warn_fg_color);
        let unsent = self.text.warns();
        for problem in self.problem.iter().chain(&self.refused).chain(&unsent) {
            ui.colored_label(red, problem);
        }
        if let Some(problem) = self.mapper.problem() {
            ui.colored_label(red, format!("the mapping is not kept yet: {problem}"));
        }
        // In the view for the show the button for it says so, and that is not to move away under the finger.
        if self.is_dark() && !self.is_locked {
            ui.colored_label(red, DARK);
        }
        if let Some((what, at)) = self.refuses {
            match SAID.checked_sub(at.elapsed()).filter(|_| self.is_locked) {
                Some(left) => {
                    ui.colored_label(yellow, format!("{LOCKED}: {what}"));
                    let unsent = self.text.warns().filter(|_| what == CLOSES);
                    unsent.map(|of| ui.colored_label(yellow, of));
                    ui.ctx().request_repaint_after(left);
                }
                None => self.refuses = None,
            }
        }
        if self.thrown().has_a_grid() {
            ui.colored_label(yellow, MEASURES);
        }
        let mut goes = None;
        if let Some(reason) = &self.kept {
            ui.horizontal_wrapped(|ui| {
                let says = format!("the program before plays on: {}", in_words(reason));
                if let Some(at) = &reason.at {
                    if leads(says, yellow, &at.file, ui) {
                        goes = Some((&at.file, at.line));
                    }
                } else {
                    ui.colored_label(yellow, says);
                }
                let is_a_loss = reason.says == LOSS && !self.is_locked;
                if is_a_loss && ui.button("take the new one all the same").clicked() {
                    asked.push(Asked::Confirm);
                }
            });
            if let Some(of) = texts::of_a_reason(reason) {
                explains(&format!("{} {}", of.says, of.more), ui);
            }
        }
        for of in self.elsewhere.projectors.iter().filter(|of| of.is_gone) {
            if let Onto::Screen(screen) = &of.on {
                let says = "is gone: the picture is there again when it comes back";
                ui.colored_label(yellow, format!("{screen} {says}"));
            }
        }
        if self.has_ended && !self.follows {
            ui.horizontal_wrapped(|ui| {
                ui.label("It has ended. When its file changes, it begins anew.");
                if ui.button("begin anew now").clicked() {
                    asked.push(Asked::Again);
                }
            });
        }
        let most = LIST * ui.ctx().content_rect().height();
        let list = egui::ScrollArea::vertical().max_height(most);
        list.auto_shrink([false, true]).show(ui, |ui| {
            let mut before = BTreeSet::new();
            // Whoever plays needs to know what is broken or gone, but no hint and not all that is as it should be.
            let is_seen = |of: &&Placed| of.error || !self.is_locked;
            for of in self.findings.iter().filter(is_seen) {
                let colour = if of.error { red } else { yellow };
                let words = texts::of_a_finding(&of.code);
                if finding(of, words, colour, ui) {
                    goes = Some((&of.file, of.line));
                }
                // What one can do about it is said once, however often it is found.
                let is_new = before.insert(&of.code);
                if let Some(words) = words.filter(|of| is_new && !of.more.is_empty()) {
                    explains(&words.more, ui);
                }
            }
            for of in self.behind.values() {
                ui.colored_label(yellow, format!("behind  {}", of.says()));
                if let Some((at, time)) = &of.dearest {
                    let word = at.word.as_deref().unwrap_or("what stands");
                    let time = time.as_secs_f64() * 1000.0;
                    let says = format!("{word} in line {} takes longest: {time:.1} ms", at.line);
                    if leads(says, yellow, &at.file, ui) {
                        goes = Some((&at.file, at.line));
                    }
                }
            }
            if !self.resumed.is_empty() && !self.is_locked {
                let islands = self.resumed.join(", ");
                ui.weak(format!("on from the run before: {islands}"));
            }
            for (name, state) in &self.devices {
                match state {
                    State::Gone(why) => ui.colored_label(yellow, format!("{name} is gone: {why}")),
                    State::Open(how) if !self.is_locked => ui.weak(format!("{name}: {how}")),
                    State::Open(_) | State::Closed => continue,
                };
            }
            if let Some(latest) = self.latest.as_ref().filter(|_| !self.is_locked) {
                for (value, target) in &latest.shown.effects {
                    ui.monospace(format!("{value} -> {target}"));
                }
            }
        });
        // The areas stay as they are while nobody sees them.
        if let Some((file, line)) = goes.filter(|_| !self.is_locked) {
            self.text.goes_to(file, line);
            areas.brings(Area::Text);
        }
        let now = ui.input(|of| of.time);
        let per_second = self.rate.at(now, self.latest.as_ref().map(|of| of.number));
        ui.horizontal(|ui| {
            ui.strong(&self.name);
            ui.weak(self.mode.word());
            if let Some(latest) = &self.latest {
                ui.weak(format!(
                    "tick {}   {per_second} pictures a second   {} late",
                    latest.number, latest.late
                ));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.is_locked {
                    if self.unlocks.show(egui::Button::new(UNLOCK), ui) {
                        self.is_locked = false;
                        ui.ctx().request_repaint();
                    }
                    if !self.elsewhere.projectors.is_empty() {
                        ui.weak(self.elsewhere.says());
                    }
                    ui.weak(format!("{}: only the picture", ALONE.name()));
                    return;
                }
                if ui.button(SHOW).clicked() {
                    self.is_locked = true;
                    ui.ctx().request_repaint();
                }
                if ui.button("programs").clicked() {
                    asked.push(Asked::Programs);
                }
                // One can say of several projectors what they throw before one goes on.
                let stays = MenuConfig::new();
                let stays = stays.close_behavior(PopupCloseBehavior::CloseOnClickOutside);
                let button = MenuButton::new(self.elsewhere.says()).config(stays);
                button.ui(ui, |ui| self.projects(ui, asked));
                if areas.text().is_some() && ui.button("areas as at first").clicked() {
                    areas.reset();
                }
                ui.weak(format!("{}: only the picture", ALONE.name()));
            });
        });
        ui.add_space(2.0);
    }
}

impl Desk {
    /// The projectors that there are, with what each throws, and the screens on which one more can be.
    fn projects(&self, ui: &mut Ui, asked: &mut Vec<Asked>) {
        let projectors = &self.elsewhere.projectors;
        for of in projectors {
            ui.horizontal(|ui| {
                ui.strong(match &of.on {
                    Onto::Screen(screen) => screen,
                    Onto::Window => "a window",
                });
                for beam in self.elsewhere.beams(of, &self.outputs) {
                    let is_it = of.beam.as_ref() == Some(&beam);
                    if ui.selectable_label(is_it, beam.to_string()).clicked() && !is_it {
                        asked.push(Asked::Throws(of.id, beam));
                    }
                }
                if ui.button("close").clicked() {
                    asked.push(Asked::Back(Some(of.id)));
                }
            });
        }
        if !projectors.is_empty() {
            ui.separator();
        }
        let screens = self.elsewhere.screens.iter().cloned();
        let screens = screens.map(|of| (of.clone(), Asked::On(Onto::Screen(of))));
        let own = ("a window of its own".to_string(), Asked::On(Onto::Window));
        let here = ("only in this window".to_string(), Asked::Back(None));
        let here = (!projectors.is_empty()).then_some(here);
        for (says, on) in screens.chain([own]).chain(here) {
            if ui.selectable_label(false, says).clicked() {
                asked.push(on);
                ui.close();
            }
        }
    }
}

/// The reason, and behind it the word and the place that give it.
pub(crate) fn in_words(reason: &Reason) -> String {
    let Some(At { word, file, line }) = &reason.at else {
        return reason.says.clone();
    };
    let word = word
        .as_ref()
        .map_or_else(String::new, |of| format!(": {of}"));
    format!("{}{word}, {} line {line}", reason.says, called(file))
}

/// Says a finding: what is wrong, and behind that its code and its place. It says whether one has clicked on it to go there.
fn finding(of: &Placed, words: Option<&Words>, colour: Color32, ui: &mut Ui) -> bool {
    let place = format!("{}  {} line {}", of.code, called(&of.file), of.line);
    let Some(words) = words else {
        return leads(place, colour, &of.file, ui);
    };
    let is_clicked = ui.horizontal_wrapped(|ui| {
        let is_sentence = leads(plain(&words.says), colour, &of.file, ui);
        let weak = ui.visuals().weak_text_color();
        leads(place, weak, &of.file, ui) || is_sentence
    });
    is_clicked.inner
}

/// Says below something else what one can do about it.
fn explains(says: &str, ui: &mut Ui) {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    let says = written(says, size, ui.visuals().text_color());
    ui.indent("explains", |ui| ui.add(egui::Label::new(says).wrap()));
}

/// Says something about a file, and whether one has clicked on it to go there.
fn leads(says: String, colour: Color32, file: &str, ui: &mut Ui) -> bool {
    let says = egui::Label::new(RichText::new(says).color(colour));
    let of = ui.add(says.selectable(false).sense(Sense::click()));
    of.on_hover_text(file)
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}

/// Whether someone has just pressed this key by itself. One that is held is pressed once.
fn is_pressed(key: Key, ui: &Ui) -> bool {
    let mut is_pressed = false;
    ui.input_mut(|of| {
        of.events.retain(|event| match event {
            Event::Key {
                key: of,
                pressed,
                repeat,
                modifiers,
                ..
            } if *of == key && modifiers.is_none() => {
                is_pressed |= *pressed && !repeat;
                false
            }
            _ => true,
        });
    });
    is_pressed
}

/// How many ticks of the program were shown within the last second.
#[derive(Default)]
struct Rate {
    /// The number of the last tick that was shown, and when each one was, in seconds.
    last: Option<usize>,
    shown: VecDeque<f64>,
}

impl Rate {
    fn at(&mut self, now: f64, tick: Option<usize>) -> usize {
        if tick.is_some() && tick != self.last {
            self.last = tick;
            self.shown.push_back(now);
        }
        while self.shown.pop_front_if(|at| *at <= now - 1.0).is_some() {}
        self.shown.len()
    }
}

/// The largest place in the middle of this one that has the sides of a picture in their proportion, on whole pixels.
pub fn fitted(size: [u32; 2], place: Rect, pixels_per_point: f32) -> Rect {
    let fit = Fit::Contain;
    laid(Format { size, fit }, place, pixels_per_point)
}

/// Where a picture lies by itself on an output that takes this place (RASTER-27), on whole pixels. One that covers the place
/// reaches beyond it.
pub fn laid(of: Format, place: Rect, pixels_per_point: f32) -> Rect {
    let place = place.round_to_pixels(pixels_per_point);
    let size = Vec2::from(of.size.map(|side| side as f32));
    let by = place.size() / size;
    let by = match of.fit {
        Fit::Contain => Vec2::splat(by.min_elem()),
        Fit::Cover => Vec2::splat(by.max_elem()),
        Fit::Stretch => by,
    };
    let sides = (size * by).round_to_pixels(pixels_per_point);
    let from = place.min + (place.size() - sides) / 2.0;
    Rect::from_min_size(from.round_to_pixels(pixels_per_point), sides)
}

/// Where this place lies on a picture of this size that stands there, or beside it.
pub fn place_on(stands: Rect, size: [u32; 2], at: Pos2) -> Place {
    let at = (at - stands.min) / stands.size() * Vec2::from(size.map(|side| side as f32));
    Place {
        at: [at.x, at.y].map(f64::from),
        size,
    }
}
