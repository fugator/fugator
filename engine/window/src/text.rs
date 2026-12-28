//! The text of the program, as an area of the window. One types in it as in any editor. What one types performs once one
//! sends it: it is written into its file, and goes on from there like what any other editor writes. A gesture in the graph
//! is seen here at once, and so is the node on which one clicks there.

mod lines;
mod page;

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::{
    Align, Align2, Color32, Context, Event, FontId, Frame, Galley, Id, Key, KeyboardShortcut,
    Margin, Modifiers, Pos2, Rect, Stroke, StrokeKind, TextBuffer, TextEdit, TextStyle, Ui, Vec2,
};
use fugator::command::{At, Placed};
use fugator::lexed::{Sort, partner, pieces};
use fugator::project::Project;

pub use page::{BOTH, TORN};
/// What the window says when it is to close with something in it that is not sent, behind the names of the files.
pub const UNSENT: &str = "What is typed here is not sent. Close the window once more to let it go.";
use lines::{Counts, hunks, moved};
use page::Page;

/// The buttons with which one says what counts in the same place, beside [`TORN`].
pub const TAKES: &str = "take the file there";
pub const KEEPS: &str = "keep what is typed there";

/// Send what is typed.
pub const SENDS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);
/// The same, as other editors have it.
const SAVES: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);

/// How far a form stands behind the bracket in which it lies, when a line begins with it.
const WITHIN: usize = 2;

/// What the engine says about a line, and whether there is an error in it.
#[derive(Default)]
struct Note {
    says: Vec<String>,
    is_error: bool,
}

/// The text that was seen last, in its colours.
struct Painted {
    job: LayoutJob,
    pieces: Vec<(Range<usize>, Sort)>,
    font: FontId,
    is_dark: bool,
}

/// The text of the program.
#[derive(Default)]
pub struct Text {
    /// Its files, that of the program first.
    pages: Vec<Page>,
    /// The one that is seen.
    open: usize,
    /// The node that is chosen in the graph: its file as the program has it, and its place there.
    marked: Option<Marked>,
    /// Whether it still has to come into sight.
    goes_there: bool,
    painted: Option<Painted>,
    /// Where it stands; none where it is not seen.
    place: Option<Rect>,
}

/// A piece of a file of the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    pub file: String,
    /// The text of the file as the program has it.
    pub text: String,
    pub piece: Range<usize>,
}

impl Text {
    /// This is the program from now on. What is typed and not sent stays, whatever becomes of the program.
    pub fn has(&mut self, project: &Project) {
        let open = self.pages.get(self.open).map(|of| of.name.clone());
        let mut before = std::mem::take(&mut self.pages);
        for file in project.files() {
            let there = before.iter().position(|of| of.name == file.name);
            let page = there.map(|k| before.remove(k));
            self.pages.push(page.unwrap_or_else(|| Page::of(file)));
        }
        self.pages.extend(before.into_iter().filter(Page::is_typed));
        let is_open = |of: &Page| Some(&of.name) == open.as_ref();
        let open = self.pages.iter().position(is_open);
        self.open = open.unwrap_or_default();
    }

    /// What is typed and not sent, for the area of another program.
    pub fn unsent(mut self) -> Text {
        self.pages.retain(Page::is_typed);
        Text {
            // None of them is open then, so the program that comes is seen.
            open: self.pages.len(),
            pages: self.pages,
            ..Text::default()
        }
    }

    /// Whether the window can close. Where something is typed and not sent it says so first, and lets that go when one wants to
    /// close it once more.
    pub fn lets_go(&mut self) -> bool {
        let typed = self.pages.iter_mut().filter(|of| of.is_typed());
        // Each of them is told now, also behind the first one that was not.
        typed.fold(true, |all, of| {
            all & std::mem::replace(&mut of.is_told, true)
        })
    }

    /// What it says about that, until one types on or has sent it.
    pub fn warns(&self) -> Option<String> {
        let told = self.pages.iter().filter(|of| of.is_told && of.is_typed());
        let names: Vec<&str> = told.map(|of| title(&of.name)).collect();
        (!names.is_empty()).then(|| format!("{}: {UNSENT}", names.join(", ")))
    }

    /// This node is chosen in the graph, or none; one that somebody has just chosen comes into sight.
    pub fn marks(&mut self, marked: Option<Marked>, is_new: bool) {
        self.goes_there &= marked.is_some();
        self.marked = marked;
        let there = |of: &Marked| self.pages.iter().position(|page| page.name == of.file);
        if let Some(k) = self.marked.as_ref().filter(|_| is_new).and_then(there) {
            (self.open, self.goes_there) = (k, true);
        }
    }

    /// Nobody sees it, as long as it is not shown again.
    pub fn hides(&mut self) {
        self.place = None;
    }

    /// Where it stands in the window; none where it is not seen.
    pub fn place(&self) -> Option<Rect> {
        self.place
    }

    /// Shows the file that is open. The findings are those of the program that was judged last, and `kept` is where the
    /// engine says why that does not perform.
    pub fn show(&mut self, ui: &mut Ui, findings: &[Placed], kept: Option<(&At, &str)>) {
        self.place = Some(ui.available_rect_before_wrap());
        let now = ui.input(|input| input.time);
        ui.ctx().request_repaint_after_secs(page::PATIENCE as f32);
        for page in &mut self.pages {
            let id = id(page);
            if std::mem::take(&mut page.is_new) {
                stays(ui.ctx(), id, &page.text, &page.text);
            }
            if let Some(before) = page.looks(now) {
                stays(ui.ctx(), id, &before, &page.text);
            }
        }
        let Some(page) = self.pages.get(self.open) else {
            ui.weak("There is no text.");
            return;
        };
        let mut is_sent = ui.memory(|of| of.has_focus(id(page)))
            && ui
                .input_mut(|input| input.consume_shortcut(&SENDS) | input.consume_shortcut(&SAVES));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (k, page) in self.pages.iter().enumerate() {
                let sign = if page.is_typed() { " *" } else { "" };
                let title = format!("{}{sign}", title(&page.name));
                let of = ui.selectable_label(k == self.open, title);
                if of.on_hover_text(&page.name).clicked() {
                    self.open = k;
                }
            }
            let page = &self.pages[self.open];
            let is_typed = page.is_typed() && !page.is_torn;
            let send = ui.add_enabled(is_typed, egui::Button::new("send"));
            let keys = ui.ctx().format_shortcut(&SENDS);
            is_sent |= send.on_hover_text(keys).clicked();
        });
        let page = &mut self.pages[self.open];
        let mut before = is_sent.then(|| page.sends()).flatten();
        if page.is_torn {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(ui.visuals().warn_fg_color, TORN);
                for (says, counts) in [(TAKES, Counts::Theirs), (KEEPS, Counts::Mine)] {
                    if ui.button(says).clicked() {
                        before = page.comes(Some(counts));
                    }
                }
            });
        } else if let Some(says) = &page.says {
            ui.colored_label(ui.visuals().warn_fg_color, says);
        }
        if let Some(before) = before {
            stays(ui.ctx(), id(page), &before, &page.text);
        }
        let findings = findings.iter().filter(|of| of.file == page.name);
        let findings = findings.map(|of| (of.line, of.code.as_str(), of.error));
        let kept = kept.filter(|(at, _)| at.file == page.name);
        let kept = kept.map(|(at, says)| (at.line, says, true));
        let mut notes: BTreeMap<usize, Note> = BTreeMap::new();
        let places = page.places();
        for (line, says, is_error) in findings.chain(kept) {
            if let Some(line) = places.line(line) {
                let note = notes.entry(line).or_default();
                note.says.push(says.to_string());
                note.is_error |= is_error;
            }
        }
        let marked = self.marked.as_ref().filter(|of| of.file == page.name);
        let marked = marked.and_then(|of| places.piece(&of.text, of.piece.clone()));
        // As long as the program has another text than the file, its place is not known.
        let goes_there = marked.is_some() && std::mem::take(&mut self.goes_there);
        types(page, &mut self.painted, &notes, marked, goes_there, ui);
    }
}

/// The field in which one types.
fn types(
    page: &mut Page,
    painted: &mut Option<Painted>,
    notes: &BTreeMap<usize, Note>,
    marked: Option<Range<usize>>,
    goes_there: bool,
    ui: &mut Ui,
) {
    let id = id(page);
    if ui.memory(|of| of.has_focus(id)) {
        indents(&page.text, id, ui);
    }
    let font = TextStyle::Monospace.resolve(ui.style());
    let lines = page.text.matches('\n').count() + 1;
    let digits = lines.to_string().len().max(3);
    let wide = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
    // The numbers, with a sign of space on each side.
    let beside = ((digits + 2) as f32 * wide).ceil().min(f32::from(i8::MAX));
    let size = ui.available_size();
    let area = egui::ScrollArea::both().id_salt(id);
    area.auto_shrink([false, false]).show(ui, |ui| {
        let mut layout = |ui: &Ui, text: &dyn TextBuffer, _: f32| -> Arc<Galley> {
            let text = text.as_str();
            let there = painted.take().filter(|of| of.is(text, &font, ui));
            let job = painted.insert(there.unwrap_or_else(|| Painted::of(text, &font, ui)));
            ui.fonts_mut(|fonts| fonts.layout_job(job.job.clone()))
        };
        let field = TextEdit::multiline(&mut page.text)
            .id(id)
            .code_editor()
            .frame(Frame::NONE.inner_margin(Margin {
                left: beside as i8,
                right: 0,
                top: 2,
                bottom: 2,
            }))
            .desired_width(size.x)
            .min_size(size)
            .layouter(&mut layout);
        let shown = field.show(ui);
        page.is_told &= !shown.response.changed();
        let seen = Seen {
            text: &page.text,
            galley: &shown.galley,
            corner: shown.galley_pos.to_vec2(),
            clip: ui.clip_rect(),
            wide,
            font: &font,
        };
        seen.says(notes, ui);
        if let Some(marked) = marked {
            let first = seen.marks(&marked, ui);
            if goes_there && !seen.clip.shrink(beside).contains_rect(first) {
                ui.scroll_to_rect(first, Some(Align::Center));
            }
        }
        let cursor = shown.cursor_range.filter(|_| shown.response.has_focus());
        let pair = cursor.zip(painted.as_ref()).and_then(|(of, painted)| {
            let at = byte(&page.text, of.primary.index.0);
            painted.pair(&page.text, at)
        });
        for at in pair.into_iter().flatten() {
            let place = seen.place(at);
            let of = Rect::from_min_size(place.min, Vec2::new(wide, place.height()));
            let line = Stroke::new(1.0, ui.visuals().text_color());
            ui.painter().rect_stroke(of, 1.0, line, StrokeKind::Outside);
        }
        seen.counts(notes, beside, ui);
    });
}

/// The text of a file as it is seen just now.
struct Seen<'s> {
    text: &'s str,
    galley: &'s Galley,
    /// Where it begins in the window, which can lie above what is to be seen.
    corner: Vec2,
    clip: Rect,
    /// How wide a sign is.
    wide: f32,
    font: &'s FontId,
}

impl Seen<'_> {
    /// The lines that are to be seen, with their numbers from 0.
    fn lines(&self) -> impl Iterator<Item = (usize, Rect)> {
        let lines = self.galley.rows.iter().enumerate();
        let lines = lines.map(|(k, of)| (k, of.rect().translate(self.corner)));
        lines.filter(|(_, of)| of.bottom() >= self.clip.top() && of.top() <= self.clip.bottom())
    }

    /// Where a sign of the text stands, without its width.
    fn place(&self, at: usize) -> Rect {
        let before = self.text[..at].chars().count();
        let place = self.galley.pos_from_cursor(CCursor::new(before));
        place.translate(self.corner)
    }

    /// Writes behind each line what the engine says about it.
    fn says(&self, notes: &BTreeMap<usize, Note>, ui: &Ui) {
        for (k, line) in self.lines() {
            if let Some(note) = notes.get(&k) {
                let at = Pos2::new(line.right() + 2.0 * self.wide, line.top());
                let (says, font) = (note.says.join("  "), self.font.clone());
                let painter = ui.painter();
                painter.text(at, Align2::LEFT_TOP, says, font, note.colour(ui));
            }
        }
    }

    /// Marks a piece of the text, and gives the place where it begins.
    fn marks(&self, piece: &Range<usize>, ui: &Ui) -> Rect {
        let [first, last] = [piece.start, piece.end].map(|at| self.place(at));
        let colour = ui.visuals().selection.bg_fill.gamma_multiply(0.4);
        for (_, line) in self.lines() {
            let middle = line.center().y;
            if middle < first.top() || middle > last.bottom() {
                continue;
            }
            let has = |end: &Rect| end.y_range().contains(middle);
            let left = if has(&first) { first } else { line }.left();
            let right = if has(&last) {
                last.left()
            } else {
                line.right()
            };
            let of = Rect::from_x_y_ranges(left..=right, line.y_range());
            ui.painter().rect_filled(of, 0.0, colour);
        }
        first
    }

    /// Writes its number beside each line. They stay where they are when the text goes to the side.
    fn counts(&self, notes: &BTreeMap<usize, Note>, beside: f32, ui: &Ui) {
        let left = self.clip.left();
        let ground = left..=left + beside - 0.5 * self.wide;
        let ground = Rect::from_x_y_ranges(ground, self.clip.y_range());
        let painter = ui.painter();
        painter.rect_filled(ground, 0.0, ui.visuals().panel_fill);
        for (k, line) in self.lines() {
            let at = Pos2::new(ground.right() - 0.5 * self.wide, line.top());
            let note = notes.get(&k);
            let colour = note.map_or(ui.visuals().weak_text_color(), |of| of.colour(ui));
            let number = (k + 1).to_string();
            painter.text(at, Align2::RIGHT_TOP, number, self.font.clone(), colour);
        }
    }
}

impl Note {
    fn colour(&self, ui: &Ui) -> Color32 {
        match self.is_error {
            true => ui.visuals().error_fg_color,
            false => ui.visuals().warn_fg_color,
        }
    }
}

impl Painted {
    fn of(text: &str, font: &FontId, ui: &Ui) -> Painted {
        let is_dark = ui.visuals().dark_mode;
        let pieces = pieces(text);
        let mut job = LayoutJob::default();
        // Each piece goes up to the next one, and what has the same colour is one.
        let colours = pieces.iter();
        let colours = colours.map(|(of, sort)| (of.start, colour(*sort, is_dark)));
        let first = [(0, ui.visuals().text_color())].into_iter();
        let mut parts: Vec<(usize, Color32)> = first.chain(colours).collect();
        parts.dedup_by_key(|(_, colour)| *colour);
        let ends = parts.iter().skip(1).map(|(at, _)| *at).chain([text.len()]);
        for ((start, colour), end) in parts.iter().zip(ends) {
            let format = TextFormat::simple(font.clone(), *colour);
            job.append(&text[*start..end], 0.0, format);
        }
        Painted {
            job,
            pieces,
            font: font.clone(),
            is_dark,
        }
    }

    fn is(&self, text: &str, font: &FontId, ui: &Ui) -> bool {
        self.job.text == text && self.font == *font && self.is_dark == ui.visuals().dark_mode
    }

    /// The bracket behind this place of the text, or else the one before it, with the other one that belongs to it.
    fn pair(&self, text: &str, at: usize) -> Option<[usize; 2]> {
        let mut places = [Some(at), at.checked_sub(1)].into_iter().flatten();
        places.find_map(|at| Some([at, partner(text, &self.pieces, at)?]))
    }
}

/// In which colour a piece of the text stands.
fn colour(sort: Sort, is_dark: bool) -> Color32 {
    let (dark, light) = match sort {
        Sort::Comment => (0x7a8a78, 0x5f7a5c),
        Sort::String => (0xd9a06a, 0x9a4f10),
        Sort::Value => (0x9fc7e8, 0x1f5f9a),
        Sort::Keyword => (0xc3a3e6, 0x7a3fb0),
        Sort::Head => (0xe8dfa8, 0x6a5a00),
        Sort::Capital => (0x8fd0b8, 0x146b52),
        Sort::Name => (0xd4d4d4, 0x202020),
        Sort::Bracket => (0x9a9a9a, 0x606060),
    };
    let [_, r, g, b] = u32::to_be_bytes(if is_dark { dark } else { light });
    Color32::from_rgb(r, g, b)
}

/// Enter begins the next line where the text of the form goes on, and Tab moves on by the same.
fn indents(text: &str, id: Id, ui: &Ui) {
    let state = TextEdit::load_state(ui.ctx(), id);
    let Some(cursor) = state.and_then(|of| of.cursor.char_range()) else {
        return;
    };
    let at = byte(text, cursor.primary.index.0.min(cursor.secondary.index.0));
    ui.input_mut(|input| {
        for event in &mut input.events {
            let typed = match event {
                Event::Key {
                    key: key @ (Key::Enter | Key::Tab),
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.is_none() => match key {
                    Key::Tab => " ".repeat(WITHIN),
                    _ => format!("\n{}", " ".repeat(indentation(text, at))),
                },
                _ => continue,
            };
            // The field takes no line that is empty this way.
            if typed != "\n" {
                *event = Event::Text(typed);
            }
        }
    });
}

/// How far a line stands from the left that begins at this place of the text: in the form that is open there.
fn indentation(text: &str, at: usize) -> usize {
    let pieces = pieces(text);
    let is_within =
        |(of, sort): &(Range<usize>, Sort)| *sort == Sort::String && of.start < at && at < of.end;
    if pieces.iter().any(is_within) {
        return 0;
    }
    let mut open = Vec::new();
    for (of, sort) in pieces.iter().take_while(|(of, _)| of.start < at) {
        match &text[of.clone()] {
            _ if *sort != Sort::Bracket => {}
            "(" => open.push((of.start, WITHIN)),
            "[" | "{" => open.push((of.start, 1)),
            _ => drop(open.pop()),
        }
    }
    let Some((bracket, by)) = open.pop() else {
        return 0;
    };
    let line = text[..bracket].rfind('\n').map_or(0, |at| at + 1);
    text[line..bracket].chars().count() + by
}

/// Where the sign of this number begins in a text.
fn byte(text: &str, sign: usize) -> usize {
    text.char_indices()
        .nth(sign)
        .map_or(text.len(), |(at, _)| at)
}

/// Leaves the cursor where it is in what stands there, when the text around it is another one by now. What the field knows of
/// before goes: with one step back it would bring back the whole text of then, and not only what one has typed.
fn stays(context: &Context, id: Id, before: &str, after: &str) {
    let Some(mut state) = TextEdit::load_state(context, id) else {
        return;
    };
    state.clear_undoer();
    if let Some(cursor) = state.cursor.char_range() {
        let hunks = hunks(before, after);
        let there = |of: CCursor| {
            let at = moved(&hunks, byte(before, of.index.0));
            CCursor::new(after[..at].chars().count())
        };
        let cursor = CCursorRange::two(there(cursor.secondary), there(cursor.primary));
        state.cursor.set_char_range(Some(cursor));
    }
    TextEdit::store_state(context, id, state);
}

/// What a file is called in here.
fn title(name: &str) -> &str {
    let title = std::path::Path::new(name).file_stem();
    title.and_then(|of| of.to_str()).unwrap_or(name)
}

fn id(page: &Page) -> Id {
    Id::unique(("text", &page.name))
}
