//! What stands on a node: its words, each at its place from the upper left corner, and where its
//! inputs lie on the upper edge.
//!
//! The words stand as in the text, the head first and then what goes in: a value as itself, a wire
//! as the point under which it comes in. So `(- a 1.0)` and `(- 1.0 a)` look different. A keyword
//! with a value has a line of its own.
//!
//! The width of a word follows from its number of characters, as in a font whose characters are all
//! as wide. No font is read for it, so the same text gives the same graph everywhere.

use super::diagram::Diagram;
use super::drawing::Mark;
use super::layout::{Point, Rect};
use super::look::{SMALL, WIDE};
use super::score::Score;
use super::{Entry, Inside, Kind, Node};

/// How high a line of the head and one of the small words is.
pub(super) const LINE: f64 = 18.0;
pub(super) const SMALL_LINE: f64 = 14.0;
/// How far down the first line of a node reaches.
pub(super) const FIRST: f64 = 4.0 + LINE;

/// From the edge of a node to its words, and between two of them.
pub(super) const EDGE: f64 = 10.0;
const APART: f64 = 12.0;
/// From the words to the diagram below them.
const BEFORE: f64 = 6.0;
/// The room for what opens a node, at the right end of its head.
pub(super) const OPENER: f64 = 18.0;
/// The room of the point that stands for a wire.
const POINT: f64 = 14.0;

/// How many characters are shown of a value, of a line and of a head.
const LONGEST_VALUE: usize = 28;
const LONGEST_LINE: usize = 64;
/// How many characters there is room for in the row of a `states`: of a state that holds, and of for how long it does.
const LONGEST_STATE: usize = 24;
const LONGEST_TIME: usize = 9;

/// What a word on a node is, so that it looks like it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Head,
    Name,
    Value,
    /// What an input is called.
    Caption,
    /// What the operator reads from outside.
    Reads,
    Line,
    /// The point under which a wire comes in.
    Point,
    /// An open input.
    Hole,
}

/// A word on a node.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Word {
    /// Its left end and the line its characters stand on.
    pub x: f64,
    pub y: f64,
    pub role: Role,
    pub text: String,
}

/// The face of a node, or of a region above its inside.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Face {
    pub width: f64,
    pub height: f64,
    pub words: Vec<Word>,
    /// Where each input lies on the upper edge; none where its value stands in the text, and for
    /// the inputs that have a name inside a region, whose place the inside gives.
    pub pins: Vec<Option<f64>>,
    /// How far to the right the inputs with a pin reach.
    pub pinned: f64,
    /// Where what stands at each input lies, so that one can let go of a wire over it; none for the inputs that have
    /// a name inside a region.
    pub slots: Vec<Option<Rect>>,
    /// The row of its names, from the first letter on.
    pub named: Option<Rect>,
    /// What is seen in it, if it is open, with its place.
    pub shown: Option<(Point, Shown)>,
    /// The row in which a `states` says what it holds, below everything else of its node.
    pub state: Option<Point>,
}

/// What one sees in a node that is open.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Shown {
    States(Diagram),
    Timeline(Score),
}

impl Shown {
    fn of(inside: &Inside) -> Shown {
        match inside {
            Inside::States(machine) => Shown::States(Diagram::of(machine)),
            Inside::Timeline(timeline) => Shown::Timeline(Score::of(timeline)),
        }
    }

    fn size(&self) -> [f64; 2] {
        match self {
            Shown::States(of) => [of.width, of.height],
            Shown::Timeline(of) => [of.width, of.height],
        }
    }

    /// What is drawn of it.
    pub fn marks(&self, inside: &Inside) -> Vec<Mark> {
        match (self, inside) {
            (Shown::States(of), Inside::States(machine)) => of.marks(machine),
            (Shown::Timeline(of), Inside::Timeline(timeline)) => of.marks(timeline),
            _ => Vec::new(),
        }
    }
}

/// How many columns a text takes: a character of the wide scripts of East Asia takes two.
pub(super) fn columns(text: &str) -> usize {
    let wide = |c: char| matches!(c, '\u{1100}'..='\u{115F}' | '\u{2E80}'..='\u{A4CF}' | '\u{AC00}'..='\u{D7A3}' | '\u{F900}'..='\u{FAFF}' | '\u{FE30}'..='\u{FE6F}' | '\u{FF00}'..='\u{FF60}' | '\u{1F300}'..='\u{1FAFF}');
    text.chars().map(|c| 1 + usize::from(wide(c))).sum()
}

/// How wide a word of the head is.
pub(super) fn headline(text: &str) -> f64 {
    columns(text) as f64 * WIDE
}

/// How wide a small word is.
pub(super) fn small(text: &str) -> f64 {
    columns(text) as f64 * SMALL
}

/// The text in one line and no longer than this in columns.
pub(super) fn short(text: &str, longest: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    cut(&words.join(" "), longest)
}

/// The text, no longer than this in columns.
fn cut(text: &str, longest: usize) -> String {
    if columns(text) <= longest {
        return text.to_string();
    }
    let mut left = longest.saturating_sub(1);
    let fits = |c: &char| {
        let takes = columns(c.encode_utf8(&mut [0; 4]));
        let fits = takes <= left;
        left -= if fits { takes } else { left };
        fits
    };
    let kept: String = text.chars().take_while(fits).collect();
    format!("{kept}…")
}

/// The face of a node.
pub(super) fn of(node: &Node) -> Face {
    let mut face = Face {
        pins: vec![None; node.inputs.len()],
        slots: vec![None; node.inputs.len()],
        ..Face::default()
    };
    let inline = |k: &usize| {
        let input = &node.inputs[*k];
        let is_keyword = input.name.as_deref().is_some_and(|n| n.starts_with(':'));
        match input.of {
            Entry::Value => !is_keyword,
            Entry::Wire | Entry::Hole => true,
            Entry::Named | Entry::Through => false,
        }
    };
    let slots: Vec<usize> = (0..node.inputs.len()).filter(inline).collect();
    let captions = slots.iter().any(|&k| node.inputs[k].name.is_some());
    let mut y = 4.0;
    if captions {
        y += SMALL_LINE - 2.0;
    }
    let caption = y - 2.0;
    let mut right: f64 = 0.0;
    if !node.title.is_empty() || !slots.is_empty() {
        y += LINE;
        let base = y - 5.0;
        let head = short(&node.title, LONGEST_VALUE + 12);
        let mut x = EDGE;
        let wide = headline(&head);
        if !head.is_empty() {
            face.put(x, base, Role::Head, head);
            x += wide + APART;
        }
        for k in slots {
            let input = &node.inputs[k];
            let mut wide: f64 = 0.0;
            if let Some(name) = &input.name {
                let name = short(name, LONGEST_VALUE);
                wide = small(&name);
                face.put(x, caption, Role::Caption, name);
            }
            let written = short(&input.written, LONGEST_VALUE);
            let mut at = x;
            if input.of != Entry::Value {
                let role = match input.of {
                    Entry::Hole => Role::Hole,
                    _ => Role::Point,
                };
                face.put(x + POINT / 2.0, base - 4.0, role, String::new());
                face.pins[k] = Some(x + POINT / 2.0);
                at += POINT;
            }
            let reaches = at + headline(&written);
            if !written.is_empty() {
                face.put(at, base, Role::Value, written);
            }
            let from = x - APART / 2.0;
            x = reaches.max(x + wide) + APART;
            face.slots[k] = Some(Rect {
                x: from,
                y: 0.0,
                width: x - APART / 2.0 - from,
                height: y + 5.0,
            });
            if input.of != Entry::Value {
                face.pinned = x;
            }
        }
        right = x - APART;
    }
    let mut line = |face: &mut Face, role: Role, text: String| {
        y += SMALL_LINE;
        right = right.max(EDGE + small(&text));
        face.put(EDGE, y - 4.0, role, text);
        y
    };
    for (k, input) in node.inputs.iter().enumerate() {
        if input.of == Entry::Value && !inline(&k) {
            let name = input.name.as_deref().unwrap_or_default();
            let written = short(&input.written, LONGEST_LINE);
            let y = line(&mut face, Role::Line, format!("{name} {written}"));
            face.slots[k] = Some(Rect {
                x: 0.0,
                y: y - SMALL_LINE,
                width: 2.0 * EDGE + small(&format!("{name} {written}")),
                height: SMALL_LINE,
            });
        }
    }
    // The score of a declaration stands in the place of its text.
    let is_a_score = node.is_open && node.kind == Kind::Card;
    for text in node.lines.iter().filter(|_| !is_a_score) {
        let kept = match node.kind {
            // The lines of a text keep their distance from the edge.
            Kind::Divider | Kind::Card | Kind::Text => cut(text.trim_end(), LONGEST_LINE),
            _ => short(text, LONGEST_LINE),
        };
        line(&mut face, Role::Line, kept);
    }
    if !node.reads.is_empty() {
        let reads = short(&node.reads.join(", "), LONGEST_LINE);
        line(&mut face, Role::Reads, format!("reads {reads}"));
    }
    if !node.names.is_empty() {
        let names = short(&node.names.join(", "), LONGEST_LINE);
        let width = small(&names);
        let y = line(&mut face, Role::Name, names) - SMALL_LINE;
        let (x, height) = (EDGE, SMALL_LINE);
        face.named = Some(Rect {
            x,
            y,
            width,
            height,
        });
    }
    if let Some(inside) = node.opens.as_ref().filter(|_| node.is_open) {
        let shown = Shown::of(inside);
        let [width, height] = shown.size();
        y += BEFORE;
        let at = Point { x: EDGE, y };
        y += height;
        right = right.max(EDGE + width);
        face.shown = Some((at, shown));
    }
    // One that holds nothing of which the text says something has nothing to say.
    if let Some(Inside::States(machine)) = &node.opens
        && !(machine.states.is_empty() && machine.lines.is_empty())
    {
        let longest = machine.longest_state().min(LONGEST_STATE) + LONGEST_TIME;
        right = right.max(EDGE + longest as f64 * SMALL);
        y += SMALL_LINE;
        let x = EDGE;
        face.state = Some(Point { x, y: y - 4.0 });
    }
    if node.opens.is_some() {
        right += OPENER;
    }
    face.width = (right + EDGE).max(34.0);
    face.height = y + 5.0;
    face
}

/// A state, for how long it holds, and in how many contexts, no longer than the row for that: the time has its room first,
/// then the state.
pub(super) fn in_its_row(state: &str, time: &str, contexts: &str, longest: usize) -> String {
    let left = longest.saturating_sub(columns(time) + 2).max(1);
    let row = format!("{}  {time}{contexts}", short(state, left));
    cut(&row, longest)
}

impl Face {
    /// How many characters the row has in which it says what it holds, and where that begins.
    pub(super) fn row_for_a_state(&self) -> Option<(Point, usize)> {
        let letters = (self.width - 2.0 * EDGE) / SMALL;
        self.state.map(|at| (at, letters as usize))
    }

    fn put(&mut self, x: f64, y: f64, role: Role, text: String) {
        self.words.push(Word { x, y, role, text });
    }
}
