//! The graph of the program, on a sheet that one moves and enlarges with the mouse. What it shows is what the text says,
//! and how it looks says `fugator::graph::look`. One takes a node by its head and puts it somewhere else; where it lies a
//! file beside the program keeps (ADR-0158), and the program stays as it is. One takes a wire by its end, or a new one at
//! a pin, and lets it go over an input; that changes the text (`written`), and so does what one moves in an open score.

mod chosen;
mod copied;
mod grouped;
mod list;
mod looks;
mod score;
mod typed;
mod wire;
mod written;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::panic::catch_unwind;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use egui::epaint::{CubicBezierShape, QuadraticBezierShape};
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Color32, CornerRadius, CursorIcon, Event, FontFamily, FontId, Frame, Key, Modifiers,
    MouseWheelUnit, Painter, PointerButton, Pos2, Rect, Response, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};
use fugator::cost::{Costs, Gathered};
use fugator::edit::{Change, Refusal, turned_by};
use fugator::graph::costs_in_a_line;
use fugator::graph::drawing::{Mark, Piece, Step, Way, Word, drawing};
use fugator::graph::look::{CHOSEN, Colour, GROUND, Ink, KEY, Letters, THICK, WRONG};
use fugator::graph::offers::Spot;
use fugator::graph::put::New;
use fugator::graph::slide::Part;
use fugator::graph::{
    self, End, Faults, Field, Graph, Kind, Layout, Opened, Places, Point, live, of_text, same,
    wrong,
};
use fugator::play::{Head, Seen};
use fugator::project::{File, Project};
use fugator::read::in_a_line;
use fugator::{Program, Size};

use crate::fonts::bold_code;
use crate::text::{self, Marked};
use crate::texts;
use chosen::{Chosen, Frames};
use copied::{Clipped, Copied};
use list::{List, Picked};
use score::{Slides, Spans};
use typed::{Typed, Typing};
use wire::{Done, Drags, reach};
use written::{Before, Comes, Written};

/// How small and how large one makes it with the wheel, and how small it is at first: below that nobody reads its words.
const LEAST: f32 = 0.05;
const MOST: f32 = 4.0;
const READABLE: f32 = 0.5;

/// How small the whole of it can get. Where that is not enough, it is longer than a program can be.
const TINY: f32 = 1e-4;

/// How much one notch of the wheel enlarges it.
const NOTCH: f32 = 1.2;

/// How much of it stays in sight at least, in points.
const IN_SIGHT: f32 = 40.0;

/// How many letters of the text of a node are shown.
const LONGEST: usize = 200;

/// Why a wire in the hand is gone.
const ANOTHER_END: &str = "the gesture before has changed what this wire would join";

/// Why two clicks on a wire open no list.
const THROUGH: &str = "a node goes into no wire that leads through an edge, to a prev or to the function that a call calls";

/// What the buttons for the nodes that are chosen do.
const DELETES: &str = "the nodes that are chosen go, and a hole stays where one was read";
const TAKES_OUT: &str =
    "the nodes that are chosen go, and what comes into one goes on to where that was read";

const COPIES: &str = "copies the nodes that are chosen";
const GROUPS: &str = "puts the nodes that are chosen into a definition of their own";
const DISSOLVES: &str = "puts what the definition does in place of its call";
const PASTES: &str = "puts in the nodes that one has copied, in the middle of what one sees";

/// What the button for it does.
const VALUES: &str =
    "beside each node what it gives just now; rest the mouse on a node to see more of it";
const TIMES: &str = "beside each node how long it takes in a tick, itself and what it calls, and how much data it hands on \
    where that is much; a region says what all in it takes. Rest the mouse on a node to see more of it. The program measures \
    only while this is on";
const TICK: &str = "how long a tick takes on the processor, of the time until the next one, and beside it on the graphics card";
const SNAPS: &str = "what one moves in a score snaps to what stands beside it: markers, loops, Keys, Clips, \
    a playhead that stands still; Shift does the other one of the two";

/// How wide a letter is at least that is drawn at all, in points.
const LEGIBLE: f32 = 2.0;

/// How much room the words that say what the colours mean need, in points.
const ROOM: f32 = 30.0;

/// How often it looks whether a graph has been laid out, while nothing else asks for a frame.
const PATIENCE: Duration = Duration::from_millis(20);

/// How often one can take back what one has done.
const TAKEN_BACK: usize = 100;

/// How long after it could not write the places it tries again, in seconds.
const AGAIN: f64 = 2.0;

/// The sheet with the graph of a program.
#[derive(Default)]
pub struct Sheet {
    /// The program that it shows, and the one that performs.
    written: Written,
    /// What there is to see of the one that performs.
    seen: Arc<Seen>,
    /// The graph of the last program that was laid out, or why it has none.
    drawn: Option<Result<Drawn, &'static str>>,
    /// Where the graph of the program comes from that it shows, as long as that is not laid out.
    coming: Option<Receiver<Result<Drawn, &'static str>>>,
    /// How large the picture of the program is, without which nobody can say what is wrong with it.
    size: Option<Size>,
    /// What is wrong with the program of this number.
    faults: (usize, Faults),
    /// Where that comes from, as long as it is not known, and for which program.
    judged: Option<(usize, Receiver<Faults>)>,
    fits: Fits,
    /// The view of the last frame; none before the graph is seen for the first time.
    view: Option<View>,
    chosen: Option<Chosen>,
    /// Whether nobody has heard yet which node is chosen, and whether one has just chosen it.
    is_unheard: Option<bool>,
    /// The nodes that one has copied.
    copied: Option<Copied>,
    /// The nodes that one holds.
    held: Option<InHand>,
    /// The frame that one draws around nodes.
    frames: Option<Frames>,
    /// The wire on whose end one has pressed, until one drags it.
    pressed: Option<Drags>,
    /// The wire whose end one holds.
    drags: Option<Drags>,
    /// The part of an open score that is chosen.
    part: Option<score::Of>,
    /// The part on which one has pressed, until one drags it, in the text of this version.
    taken: Option<(usize, score::Of)>,
    /// The part that one holds.
    slides: Option<Slides>,
    /// The loop that one draws on the scale of a score.
    spans: Option<Spans>,
    /// Whether parts go past what stands beside them, and snap to it only with Shift.
    is_loose: bool,
    /// What the nodes say while the program runs.
    over: Over,
    /// What the expressions cost, summed up from what the run has said last.
    costs: Option<(Arc<Gathered>, Costs)>,
    /// The playheads that stand still.
    still: Vec<Head>,
    /// The part that the last gesture has put in, by the node before that gesture.
    put_in: Option<score::Of>,
    /// The gesture behind which the graph is not laid out yet.
    gesture: Option<Arc<Gesture>>,
    /// What one types anew, such as the name of a node that has just got one.
    typing: Option<Typing>,
    /// The list from which one takes a new node.
    list: Option<List>,
    /// Why the last gesture is none, until one presses something.
    refused: Option<String>,
    /// What stays where one sees it when the next graph comes; none where that is what one looks at.
    stays: Option<Stays>,
    /// The place of a file at which one has pointed, until the graph is seen.
    pointed: Option<Marked>,
    /// Whether the node that is chosen still has to come into sight.
    comes: bool,
    /// The nodes that are open, by their names.
    open: HashSet<String>,
    /// Where the nodes lie that one has put somewhere.
    places: Places,
    /// What one can have back, the latest last.
    before: Vec<Back>,
    kept: Kept,
    /// Where it stands; none where it is not seen.
    place: Option<Rect>,
}

/// What one can have back.
struct Back {
    /// Where the nodes lay before.
    places: Places,
    /// What stays where one sees it when one has it back; none where that is what one looks at.
    stays: Option<Stays>,
    /// The text before, and the nodes that were open, if it was a gesture that has changed the text.
    text: Option<(Before, HashSet<String>)>,
}

/// A gesture, as the graph has to know it to find each node again behind it.
struct Gesture {
    graph: Graph,
    layout: Opened,
    change: Change,
    /// Where its new nodes come to lie, each with the middle of its upper edge so far from the corner of this other one, by
    /// the number that they have in what was copied; none where they lie as the graph lays them out.
    puts: Option<(usize, Vec<(usize, Vec2)>)>,
}

/// The file that keeps the places.
#[derive(Default)]
struct Kept {
    /// None where the program has none.
    file: Option<PathBuf>,
    /// What stands in it.
    places: Places,
    /// Why nobody can read it, or write it.
    problem: Option<String>,
    /// When it is written again, where it could not be; none where it could.
    again: Option<f64>,
}

/// What stays where one sees it, by the name of a node.
#[derive(Clone)]
enum Stays {
    /// The node.
    Node(String),
    /// The ground on which the node lies, with all there that lies where it lay.
    Ground(String),
}

/// How the graph fits into its area.
#[derive(Clone, Copy, Default)]
enum Fits {
    #[default]
    AsAtFirst,
    /// All of it is seen, however small it gets.
    Whole,
    /// It stands where someone has moved it, however large the graph and the area get.
    Moved(View),
}

/// A graph, laid out and ready to be drawn.
struct Drawn {
    project: Project,
    version: usize,
    graph: Graph,
    /// What its nodes are called.
    names: Vec<String>,
    layout: Opened,
    steps: Vec<Step>,
    /// The places by which it is laid out, those of the nodes among them that had to find one.
    places: Places,
    /// The nodes that are open, by their names.
    open: HashSet<String>,
    /// For each node which one it was before the gesture behind which it was laid out, if it was one.
    same: Option<Vec<Option<usize>>>,
    /// The nodes that the gesture has put into the text.
    new: Vec<usize>,
}

/// The nodes that one holds, as they are seen until one lets them go.
struct InHand {
    /// At least one; the last is the one that one has taken.
    nodes: Vec<usize>,
    /// Where on the sheet one has taken it.
    from: Pos2,
    /// How far it has gone from there.
    by: Vec2,
    layout: Layout,
    steps: Vec<Step>,
}

/// How large the graph is shown, and where its upper left corner stands, from that of the area.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    scale: f32,
    at: Vec2,
}

/// What stands beside the nodes while the program runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Over {
    Nothing,
    /// What each of them gives.
    #[default]
    Values,
    /// How long each of them takes.
    Times,
}

/// What one asks for with a button.
enum Asked {
    Whole,
    /// As large as it is meant to be read.
    OwnSize,
    /// The graph is to lay itself out, as if nobody had put anything anywhere.
    ByItself,
    /// The places are to be as they were before.
    Before,
    /// The part of a score that is chosen is to go, or the nodes that are.
    Gone,
    /// The nodes that are chosen are to go, and what comes into them goes on.
    TakenOut,
    /// What is chosen is to be copied.
    Copied,
    /// What one has copied is to come in.
    Pasted,
    /// What is chosen is to become a definition.
    Grouped,
    /// The call that is chosen is to become what its definition does.
    Dissolved,
    /// Parts of a score are to snap, or no longer.
    Snap,
    /// The nodes are to say this.
    Over(Over),
}

/// The node that a gesture has put into the text. What a wire comes from can get its first name with this gesture, too. A
/// node that stands in the one that reads it has none, and what lies in a region stands behind that.
fn new_in(graph: &Graph, same: &[Option<usize>], change: &Change) -> Option<usize> {
    let is_named = |node: &usize| {
        let of = &graph.nodes[*node];
        change.named.iter().any(|at| of.named_at.contains(at))
    };
    let mut nodes = (0..graph.nodes.len()).filter(|&node| same[node].is_none());
    nodes.clone().find(is_named).or(nodes.next())
}

impl Drawn {
    fn of(
        (project, version): (Project, usize),
        mut places: Places,
        mut open: HashSet<String>,
        gesture: Option<&Gesture>,
    ) -> Result<Drawn, &'static str> {
        let none = "The text cannot be read, so it has no graph.";
        let mut graph = of_text(project.written()).map_err(|_| none)?;
        let names = graph::names(&graph);
        // The new nodes, and where the middle of the upper edge of each is to be, from the ground on which they lie.
        let (mut put, mut copies) = (Vec::new(), Vec::new());
        let same = gesture.map(|gesture| {
            let before = &gesture.graph;
            let same = same(before, &graph, &gesture.change);
            // With a new node every one of the region has its place, also one that gets its first name now.
            let all = (gesture.puts.is_some()).then(|| Opened::of(before, &places));
            let layout = all.as_ref().unwrap_or(&gesture.layout);
            copies = graph.copies(&gesture.change);
            let new = |number: usize| match gesture.change.put.is_empty() {
                true => new_in(&graph, &same, &gesture.change),
                false => {
                    let copy = copies.iter().find(|(of, _)| *of == number);
                    copy.map(|(_, node)| *node)
                }
            };
            let mut points = Vec::new();
            if let Some((other, all)) = &gesture.puts {
                for (number, from) in all {
                    let Some(new) = new(*number) else { continue };
                    let in_the = |layout: &Layout| {
                        let of = &layout.boxes[*other];
                        let [x, y] = [of.x + f64::from(from.x), of.y + f64::from(from.y)];
                        Point { x, y }
                    };
                    let (seen, ground) = (in_the(&layout.seen), layout.ground(before, *other));
                    put.push((new, [seen.x - ground.x, seen.y - ground.y]));
                    points.push((new, in_the(layout.closed())));
                }
            }
            places = places.follow((before, layout), &graph, &same, &points);
            let was = graph::names(before);
            let stays = names.iter().zip(&same);
            let stays = stays.filter(|(_, old)| old.is_some_and(|old| open.contains(&was[old])));
            open = stays.map(|(name, _)| name.clone()).collect();
            same
        });
        for (node, name) in graph.nodes.iter_mut().zip(&names) {
            node.is_open = open.contains(name);
        }
        // The line between two files says which one begins there.
        for file in project.files().skip(1) {
            let begins = project.written_at(&file.name, 0);
            let mut nodes = graph.nodes.iter_mut();
            let line =
                nodes.find(|of| of.kind == Kind::Divider && Some(of.range.end + 1) == begins);
            if let Some(line) = line {
                line.lines = vec![text::called(&file.name).to_string()];
            }
        }
        let mut layout = Opened::of(&graph, &places);
        // Beside a node that is open it may have to lie elsewhere so that one sees it there.
        for &(node, [x, y]) in &put {
            let (at, ground) = (&layout.seen.boxes[node], layout.ground(&graph, node));
            let by = Point {
                x: ground.x + x - at.x - at.width / 2.0,
                y: ground.y + y - at.y,
            };
            if by.x.abs().max(by.y.abs()) > 1.0 {
                let held = layout.seen.moved(&graph, node, by);
                places = layout.put(&graph, &places, held, node);
                layout = Opened::of(&graph, &places);
            }
        }
        Ok(Drawn {
            project,
            version,
            names,
            steps: drawing(&graph, &layout.seen),
            places: layout.after(&graph, &places),
            open,
            same,
            new: match copies.is_empty() {
                true => put.into_iter().map(|(node, _)| node).collect(),
                false => copies.into_iter().map(|(_, node)| node).collect(),
            },
            graph,
            layout,
        })
    }

    fn size(&self) -> Vec2 {
        // One without a node still has a side to divide by.
        let sides = [self.layout.seen.width, self.layout.seen.height];
        Vec2::from(sides.map(|side| (side as f32).max(1.0)))
    }

    /// The innermost node whose text or name stands at this place of a file, if there is one; nothing where the graph is not
    /// that of this text.
    fn written_at(&self, at: &Marked) -> Option<Option<usize>> {
        let file = self.project.files().find(|of| of.name == at.file)?;
        let place = self.project.written_at(&at.file, at.piece.start)?;
        if !text::is_the_same(&file.text, &at.text) {
            return None;
        }
        let nodes = self.graph.nodes.iter().enumerate();
        let nodes = nodes.filter(|(_, of)| !matches!(of.kind, Kind::Main | Kind::Divider));
        let is_there = |of: &Range<usize>| of.start <= place && place <= of.end;
        let there = nodes.filter_map(|(node, of)| {
            let ranges = of.named_at.iter().chain([&of.range]);
            let wide = ranges.filter(|of| is_there(of)).map(|of| of.len()).min()?;
            Some((wide, Reverse(node)))
        });
        Some(there.min().map(|(_, Reverse(node))| node))
    }

    /// The innermost node at this place of the sheet. What lies in a region stands behind it in the list. `main` is
    /// only where the others stand.
    fn at(&self, at: Pos2) -> Option<usize> {
        let is_there = |&node: &usize| on_the_sheet(&self.layout.seen.boxes[node]).contains(at);
        let is_one = |node: &usize| {
            let kind = self.graph.nodes[*node].kind;
            !matches!(kind, Kind::Main | Kind::Divider)
        };
        let mut nodes = (0..self.graph.nodes.len()).rev();
        nodes.find(|node| is_there(node) && is_one(node))
    }

    /// The node whose head is at this place of the sheet, so that one can take it.
    fn head_at(&self, at: Pos2) -> Option<usize> {
        let nodes = &self.graph.nodes;
        let is_there = |&node: &usize| on_the_sheet(&self.layout.seen.boxes[node]).contains(at);
        let node = (0..nodes.len()).rev().find(is_there)?;
        let head = on_the_sheet(&self.layout.seen.head(&self.graph, node));
        // A line that divides the text is no node, and what lies alone on the sheet has nowhere to go.
        let is_alone = nodes[node].parent.is_none()
            && nodes.iter().filter(|of| of.parent.is_none()).count() == 1;
        let is_one = nodes[node].kind != Kind::Divider && !is_alone;
        (is_one && head.contains(at)).then_some(node)
    }

    /// The node that opens or closes at this place of the sheet.
    fn opener_at(&self, at: Pos2) -> Option<usize> {
        let is_there = |&node: &usize| {
            let opener = self.layout.seen.opener(&self.graph, node);
            opener.is_some_and(|of| on_the_sheet(&of).contains(at))
        };
        (0..self.graph.nodes.len()).rev().find(is_there)
    }

    /// The name of the node in whose middle this place of the sheet nearly is.
    fn nearest(&self, at: Pos2) -> Option<&String> {
        let far = |(_, of): &(&String, &graph::Rect)| on_the_sheet(of).center().distance_sq(at);
        let nodes = self.names.iter().zip(&self.layout.seen.boxes);
        let nearest = nodes.min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.map(|(name, _)| name)
    }

    /// Whether something of the graph is at this place of the sheet, if only the ground of `main`.
    fn reaches(&self, at: Pos2) -> bool {
        let mut boxes = self.layout.seen.boxes.iter();
        boxes.any(|of| on_the_sheet(of).contains(at))
    }

    /// The node in this region that lies nearest to this place of the sheet.
    fn near(&self, region: usize, at: Pos2) -> Option<usize> {
        let far =
            |node: &usize| on_the_sheet(&self.layout.seen.boxes[*node]).distance_sq_to_pos(at);
        let nodes = 0..self.graph.nodes.len();
        let nodes = nodes.filter(|&node| self.graph.nodes[node].parent == Some(region));
        nodes.min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// The wire that passes nearest to this place of the sheet, if it is so near.
    fn wire_at(&self, at: Pos2, near: f64) -> Option<usize> {
        let ways = self.steps.iter().filter_map(|step| match step {
            Step::Mark(Mark::Wire(k, way, _)) => Some((way.distance(point(at)), *k)),
            _ => None,
        });
        let nearest = ways.min_by(|a, b| a.0.total_cmp(&b.0));
        nearest.filter(|(far, _)| *far <= near).map(|(_, k)| k)
    }

    /// The node that is called so.
    fn called(&self, of: &Stays) -> Option<usize> {
        let (Stays::Node(name) | Stays::Ground(name)) = of;
        self.names.iter().position(|of| of == name)
    }

    /// Where on the sheet it stands, for this node.
    fn stands(&self, of: &Stays, node: usize) -> Pos2 {
        match of {
            Stays::Node(_) => on_the_sheet(&self.layout.seen.boxes[node]).min,
            Stays::Ground(_) => {
                let Point { x, y } = self.layout.ground(&self.graph, node);
                Pos2::new(x as f32, y as f32)
            }
        }
    }

    /// The bytes of the form that says a part of a score.
    fn form_of(&self, (node, part): score::Of) -> Option<Range<usize>> {
        self.graph.timeline(node)?.form_of(part)
    }

    /// The line where a part of a score stands, and what stands there.
    fn says_part(&self, of: score::Of) -> Option<String> {
        let form = self.form_of(of)?;
        let text = self.project.written();
        let lines = text[..form.start].matches('\n').count();
        let line = self.line(u32::try_from(lines).ok()? + 1);
        Some(format!("{line}  {}", in_a_line(&text[form])))
    }

    /// What a line of the text is called: the name of its file, where there are several, and its number there.
    fn line(&self, line: u32) -> String {
        let (file, line) = self.project.place(line);
        match self.project.files().count() {
            1 => format!("line {line}:"),
            _ => format!("{} line {line}:", file.name),
        }
    }

    /// What there is to say about a node: first the line in its file where it begins, then what is wrong with it and what
    /// comes in, and last what stands there.
    fn says(&self, node: usize, faults: &Faults) -> String {
        let of = &self.graph.nodes[node];
        let mut words = in_a_line(&self.project.written()[of.range.clone()]);
        if let Some((longest, _)) = words.char_indices().nth(LONGEST) {
            words.truncate(longest);
            words.push('…');
        }
        let says = self.graph.says(node).join(", ");
        let comes_in = |k: &usize| {
            let (End::Input(of, _) | End::Output(of)) = self.graph.wires[*k].to;
            of == node
        };
        let wires = faults.wires.iter().filter(|(k, _)| comes_in(k));
        let codes = wires.map(|(_, codes)| codes);
        let codes = codes.chain(faults.nodes.get(&node)).flatten();
        let codes: BTreeSet<&str> = codes.map(String::as_str).collect();
        let codes = texts::in_a_line(&codes.into_iter().collect::<Vec<_>>());
        let says = [self.line(of.line), codes, says, words];
        let says = says.into_iter().filter(|says| !says.is_empty());
        says.collect::<Vec<_>>().join("  ")
    }
}

impl View {
    /// The whole graph in the middle of an area, but no larger than it is.
    fn whole(graph: Vec2, area: Vec2) -> View {
        let sides = area / graph;
        View::in_the_middle(sides.min_elem().clamp(TINY, 1.0), graph, area)
    }

    /// As one sees it at first: the whole of it, or where its words would be too small, its beginning.
    fn at_first(graph: Vec2, area: Vec2) -> View {
        let whole = View::whole(graph, area);
        if whole.scale >= READABLE {
            return whole;
        }
        let scale = (area.x / graph.x).clamp(READABLE, 1.0);
        let View { at, .. } = View::in_the_middle(scale, graph, area);
        View {
            scale,
            at: at.max(Vec2::ZERO),
        }
    }

    fn in_the_middle(scale: f32, graph: Vec2, area: Vec2) -> View {
        View {
            scale,
            at: (area - scale * graph) / 2.0,
        }
    }

    /// Enlarged by this factor; what is at this point of the area stays there.
    fn enlarged(self, by: f32, around: Vec2) -> View {
        // The whole of a long program may be smaller than that.
        let scale = (self.scale * by).clamp(LEAST.min(self.scale), MOST);
        View {
            scale,
            at: around - (around - self.at) * (scale / self.scale),
        }
    }

    /// Whether this point of the graph is seen in the area, and so far from its edge.
    fn shows(self, at: Vec2, area: Vec2, edge: f32) -> bool {
        let edge = Vec2::splat(edge).min(area / 2.0);
        let inside = Rect::from_min_max(edge.to_pos2(), (area - edge).to_pos2());
        inside.contains((self.at + self.scale * at).to_pos2())
    }

    /// Moved back as far as it needs for a piece of the graph to stay in sight.
    fn in_sight(self, graph: Vec2, area: Vec2) -> View {
        let least = Vec2::splat(IN_SIGHT) - self.scale * graph;
        let most = (area - Vec2::splat(IN_SIGHT)).max(least);
        View {
            at: self.at.clamp(least, most),
            ..self
        }
    }
}

impl Sheet {
    /// The places of the program that performs from now on are kept in this file.
    pub fn keeps_in(&mut self, file: PathBuf) {
        self.kept.file = Some(file);
    }

    /// The picture of the program has this size: from now on one sees where something is wrong.
    pub fn judges(&mut self, size: Size) {
        self.size = Some(size);
    }

    /// This program begins. Its nodes lie where its file says it.
    pub fn begins(&mut self, project: Project) {
        if self.written.is_ahead() && self.written.comes(&project) != Comes::Another {
            // It ended before it had taken a gesture, and that is what begins.
            return self.has(project);
        }
        let read = self.kept.file.as_deref().map(Places::of);
        let (places, problem) = match read {
            Some(Ok(places)) => (places, None),
            Some(Err(problem)) => (Places::default(), Some(problem)),
            None => (Places::default(), None),
        };
        self.places.clone_from(&places);
        (self.kept.places, self.kept.problem) = (places, problem);
        self.before.clear();
        self.open.clear();
        self.runs(Seen::default());
        self.written.begins(project);
        self.is_another();
    }

    /// This program performs from now on, another version of the one before. It is shown, unless it is a gesture that is
    /// shown already, or one on whose heels another one follows. As long as its graph is not laid out, one sees the one
    /// before.
    pub fn has(&mut self, project: Project) {
        self.runs(Seen::default());
        if self.written.performs(project) == Comes::Another {
            // Nothing in the text is as those gestures have left it.
            self.before.retain(|of| of.text.is_none());
            self.is_another();
        }
    }

    /// The text of the graph has become another one than that of the last gesture.
    fn is_another(&mut self) {
        (self.gesture, self.typing, self.drags) = (None, None, None);
        (self.slides, self.spans, self.put_in) = (None, None, None);
        self.lays_out();
    }

    /// This is to be seen now of the program that performs.
    pub fn runs(&mut self, seen: impl Into<Arc<Seen>>) {
        let seen = seen.into();
        let heads = seen.heads.iter();
        let is_still = |of: &&Head| self.seen.heads.contains(of);
        self.still = heads.filter(is_still).cloned().collect();
        let is_known = |costs: &Arc<Gathered>| {
            let known = self.costs.as_ref();
            known.is_some_and(|(of, _)| Arc::ptr_eq(of, costs))
        };
        match &seen.costs {
            Some(costs) if is_known(costs) => {}
            costs => self.costs = costs.clone().map(|of| (Arc::clone(&of), Costs::of(&of))),
        }
        self.seen = seen;
    }

    fn lays_out(&mut self) {
        // What fits was said of the graph before.
        self.list = None;
        let Some((project, version)) = self.written.shown() else {
            return;
        };
        let program = (project.clone(), version);
        let (places, open) = (self.places.clone(), self.open.clone());
        let gesture = self.gesture.clone();
        let (out, coming) = channel();
        let is_judged =
            self.faults.0 == version || matches!(self.judged, Some((of, _)) if of == version);
        let size = self.size.filter(|_| !is_judged);
        let judges = size.map(|size| {
            let (judges, judged) = channel();
            self.judged = Some((version, judged));
            (size, judges)
        });
        // That of a long program takes longer than a frame.
        std::thread::spawn(move || {
            let text = program.0.text().to_string();
            // Nobody waits for it any more where another program is shown meanwhile.
            let drawn = Drawn::of(program, places, open, gesture.as_deref());
            let graph = drawn.as_ref().ok().map(|drawn| drawn.graph.clone());
            let _ = out.send(drawn);
            if let (Some(graph), Some((size, judges))) = (graph, judges) {
                // What breaks down in here breaks down in the performance, too, which says so.
                let wrong = catch_unwind(|| wrong(&Program { text: &text, size }));
                let _ = judges.send(graph.faults(&wrong.unwrap_or_default()));
            }
        });
        self.coming = Some(coming);
    }

    /// Whether it is known what is wrong with the program that it shows.
    pub fn is_judged(&self) -> bool {
        self.judged.is_none()
    }

    /// Whether the graph is that of the program that it shows.
    pub fn is_ready(&self) -> bool {
        self.coming.is_none()
    }

    /// Nobody sees it, as long as it is not shown again.
    pub fn hides(&mut self) {
        self.place = None;
    }

    /// What one sees in it of the expressions of the program.
    pub fn watches(&self) -> Over {
        match self.place {
            Some(_) => self.over,
            None => Over::Nothing,
        }
    }

    /// Where it stands in the window; none where it is not seen.
    pub fn place(&self) -> Option<Rect> {
        self.place
    }

    /// Where the node stands in the window that is the first with this title; none where there is none.
    pub fn place_of(&self, title: &str) -> Option<Rect> {
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        let (view, place) = (self.view?, self.place?);
        let node = drawn.graph.nodes.iter().position(|of| of.title == title)?;
        let layout = self
            .held
            .as_ref()
            .map_or(&drawn.layout.seen, |of| &of.layout);
        let at = layout.boxes[node];
        let corner = Point { x: at.x, y: at.y };
        let size = view.scale * Vec2::new(at.width as f32, at.height as f32);
        Some(Rect::from_min_size(view.of(place, corner), size))
    }

    /// Where one takes a wire at the node that is the first with this title, or lets it go: at its input of this number,
    /// or else at its output.
    pub fn end_of(&self, title: &str, input: Option<usize>) -> Option<Pos2> {
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        let (view, place) = (self.view?, self.place?);
        let node = drawn.graph.nodes.iter().position(|of| of.title == title)?;
        let end = input.map_or(End::Output(node), |k| End::Input(node, k));
        let seen = &drawn.layout.seen;
        let middle = |of: graph::Rect| Point {
            x: of.x + of.width / 2.0,
            y: of.y + of.height / 2.0,
        };
        let slot = || seen.slot(node, input?).map(middle);
        Some(view.of(place, seen.pin(end).or_else(slot)?))
    }

    /// Where one opens the node that is the first with this title, or closes it.
    pub fn opener_of(&self, title: &str) -> Option<Pos2> {
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        let (view, place) = (self.view?, self.place?);
        let node = drawn.graph.nodes.iter().position(|of| of.title == title)?;
        let at = drawn.layout.seen.opener(&drawn.graph, node)?;
        let x = at.x + at.width / 2.0;
        let y = at.y + at.height / 2.0;
        Some(view.of(place, Point { x, y }))
    }

    /// Where one takes a part of the open score of the node that is the first with this title.
    pub fn part_of(&self, title: &str, part: Part) -> Option<Pos2> {
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        let (view, place) = (self.view?, self.place?);
        let node = drawn.graph.nodes.iter().position(|of| of.title == title)?;
        let at = (drawn.graph).place_of_part(&drawn.layout.seen, (node, part))?;
        Some(view.of(place, at))
    }

    /// The names of the nodes in the list, as far as what is typed leaves them there; none where it is not open, or not known
    /// yet what fits.
    pub fn offers(&self) -> Option<Vec<&str>> {
        self.list.as_ref()?.names()
    }

    /// Where one takes this node in the window from the list, if one sees it there.
    pub fn offer_of(&self, name: &str) -> Option<Rect> {
        self.list.as_ref()?.place_of(name)
    }

    /// Whether the list is open from which one takes a node.
    pub fn is_offering(&self) -> bool {
        self.list.is_some()
    }

    /// The middle of the wire that goes into this input of the node that is the first with this title.
    pub fn wire_of(&self, title: &str, input: usize) -> Option<Pos2> {
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        let (view, place) = (self.view?, self.place?);
        let node = drawn.graph.nodes.iter().position(|of| of.title == title)?;
        let ends = |wire: &graph::Wire| wire.to == End::Input(node, input);
        let wire = drawn.graph.wires.iter().position(ends)?;
        let mut ways = drawn.steps.iter().filter_map(|step| match step {
            Step::Mark(Mark::Wire(k, way, _)) if *k == wire => Some(way.middle()),
            _ => None,
        });
        Some(view.of(place, ways.next()?))
    }

    /// Takes what is known by now of what is wrong.
    fn hears(&mut self, ui: &Ui) {
        let Some((version, judged)) = &self.judged else {
            return;
        };
        let faults = match judged.try_recv() {
            Ok(faults) => faults,
            Err(TryRecvError::Empty) => return ui.ctx().request_repaint_after(PATIENCE),
            Err(TryRecvError::Disconnected) => Faults::default(),
        };
        self.faults = (*version, faults);
        self.judged = None;
    }

    fn takes(&mut self, ui: &Ui) {
        self.hears(ui);
        let Some(coming) = &self.coming else {
            return self.keeps_again(ui);
        };
        let drawn = match coming.try_recv() {
            Ok(drawn) => drawn,
            Err(TryRecvError::Empty) => return ui.ctx().request_repaint_after(PATIENCE),
            Err(TryRecvError::Disconnected) => Err("The graph of this program cannot be drawn."),
        };
        self.coming = None;
        let gesture = self.gesture.take();
        let before = self.drawn.replace(drawn);
        let (slides, part) = (self.slides.take(), self.part.take());
        // Its node can have another number now.
        self.spans = None;
        let put_in = self.put_in.take();
        let (Some(Ok(before)), Some(Ok(drawn))) = (before, &self.drawn) else {
            (self.chosen, self.held, self.stays) = (None, None, None);
            self.frames = None;
            (self.drags, self.is_unheard) = (None, Some(false));
            return self.keeps(ui);
        };
        self.open.clone_from(&drawn.open);
        // Its nodes have other numbers. A gesture says which is which, and else one that is called the same is the same.
        let numbers = drawn.names.iter().zip(0..);
        let numbers: HashMap<&String, usize> = numbers.collect();
        let same = |node: usize| {
            if let Some(same) = &drawn.same {
                return same.iter().position(|of| *of == Some(node));
            }
            let now = *numbers.get(&before.names[node])?;
            let title = |of: &Drawn, node: usize| of.graph.nodes[node].title.clone();
            (title(&before, node) == title(drawn, now)).then_some(now)
        };
        if before.version != drawn.version {
            // It goes on where a gesture says which end is which.
            let same = |node: usize| drawn.same.as_ref().and_then(|_| same(node));
            let was_held = self.drags.is_some() && drawn.same.is_some();
            for wire in [&mut self.pressed, &mut self.drags] {
                let of = wire.take();
                *wire = of.and_then(|of| of.follows(&before.graph, &drawn.graph, same));
            }
            if was_held && self.drags.is_none() {
                self.refused = Some(ANOTHER_END.to_string());
            }
        }
        self.chosen = self.chosen.take().and_then(|of| {
            let nodes = of.nodes.iter().filter_map(|&node| same(node));
            Some(Chosen {
                is_pointed: of.is_pointed,
                is_inside: of.is_inside,
                ..drawn.all_chosen(nodes.collect())?
            })
        });
        let follows = |(node, part): score::Of| {
            let now = same(node)?;
            drawn.layout.seen.score(now)?;
            if before.version == drawn.version {
                return Some((now, part));
            }
            let (was, is) = (before.graph.timeline(node)?, drawn.graph.timeline(now)?);
            Some((now, was.follows(part, &gesture.as_ref()?.change, is)?))
        };
        let new = put_in.and_then(|(node, part)| Some((same(node)?, part)));
        self.part = new.or_else(|| follows(part?));
        // The one that one has let go stands now where one has seen it since.
        let slides = slides.filter(|of| !of.is_let_go);
        self.slides = slides.and_then(|mut slides| {
            slides.of = follows(slides.of)?;
            Some(slides)
        });
        let held = self.held.take();
        self.held = held.and_then(|of| {
            let nodes = of.nodes.iter().map(|&node| same(node));
            Some(drawn.held(nodes.collect::<Option<_>>()?, of.from, of.by))
        });
        // Where one has put nodes somewhere, what one looks at stays where one sees it.
        if let Some(chosen) = drawn.all_chosen(drawn.new.clone()) {
            (self.chosen, self.part) = (Some(chosen), None);
        }
        let is_new = !drawn.new.is_empty() || new.is_some();
        self.is_unheard = Some(is_new || self.is_unheard == Some(true));
        let stays = self.stays.take().or_else(|| {
            let is_arranged = !(before.places.is_empty() && drawn.places.is_empty());
            self.in_the_middle(&before).filter(|_| is_arranged)
        });
        if let Fits::Moved(view) = &mut self.fits
            && let Some(stays) = stays
            && let Some(old) = before.called(&stays)
            && let Some(new) = (drawn.same.as_ref()).map_or(drawn.called(&stays), |_| same(old))
        {
            let (was, is) = (before.stands(&stays, old), drawn.stands(&stays, new));
            view.at -= view.scale * (is - was);
            if let Some(held) = &mut self.held {
                held.from += is - was;
            }
            if let Some(slides) = &mut self.slides {
                slides.from += is - was;
            }
        }
        self.keeps(ui);
    }

    /// Writes the places into their file, if they are others than those that stand in it.
    fn keeps(&mut self, ui: &Ui) {
        if let Some(Ok(drawn)) = &self.drawn {
            self.places.clone_from(&drawn.places);
        }
        let Some(file) = &self.kept.file else { return };
        let is_new = self.kept.again.take().is_none();
        if self.places == self.kept.places {
            // They have become those again that it could not replace.
            if !is_new {
                self.kept.problem = None;
            }
            return;
        }
        self.kept.problem = self.places.keep(file).err();
        if self.kept.problem.is_none() {
            self.kept.places.clone_from(&self.places);
            return;
        }
        self.kept.again = Some(ui.input(|input| input.time) + AGAIN);
        if is_new {
            // The line below the graph is to say this now, and not what there is to say about a node.
            (self.chosen, self.part) = (None, None);
        }
    }

    /// Writes the places when it is time to try that again: another program may have had their file open.
    fn keeps_again(&mut self, ui: &Ui) {
        let Some(again) = self.kept.again else { return };
        let rest = again - ui.input(|input| input.time);
        if rest <= 0.0 {
            self.keeps(ui);
        }
        if self.kept.again.is_some() {
            let rest = Duration::from_secs_f64(rest.clamp(0.0, AGAIN));
            ui.ctx().request_repaint_after(rest);
        }
    }

    /// The node that one sees nearest to the middle.
    fn in_the_middle(&self, drawn: &Drawn) -> Option<Stays> {
        let (view, place) = (self.view?, self.place?);
        let middle = (place.size() / 2.0 - view.at) / view.scale;
        let name = drawn.nearest(middle.to_pos2())?;
        Some(Stays::Node(name.clone()))
    }

    /// The nodes lie by these places from now on, and one can have those before back. The name is that of the node that
    /// one has put somewhere, if it was one.
    fn puts(&mut self, places: Places, name: Option<String>) {
        let places = std::mem::replace(&mut self.places, places);
        let (stays, text) = (name.clone().map(Stays::Ground), None);
        self.can_have_back(Back {
            places,
            stays,
            text,
        });
        self.stays = name.map(Stays::Node);
        self.lays_out();
    }

    fn can_have_back(&mut self, of: Back) {
        self.before.push(of);
        if self.before.len() > TAKEN_BACK {
            self.before.remove(0);
        }
    }

    /// Writes a gesture into the text, or says why there is none. This node of the graph stays where one sees it.
    fn changes(&mut self, change: Result<Change, Refusal>, node: Option<usize>) {
        self.changes_with(change, node, None, None);
    }

    /// The same, for a gesture whose new nodes are to lie at these places of the sheet, on the ground of this region.
    /// These files come into the program with it.
    fn changes_with(
        &mut self,
        change: Result<Change, Refusal>,
        node: Option<usize>,
        puts: Option<(usize, Vec<(usize, Pos2)>)>,
        files: Option<&[File]>,
    ) {
        let Some(Ok(drawn)) = &mut self.drawn else {
            return;
        };
        let change = match change {
            Ok(change) if change.splices.is_empty() => return,
            Ok(change) => change,
            Err(refusal) => {
                self.refused = Some(refusal.to_string());
                return;
            }
        };
        let mut change = change;
        let text = match self.written.changes(&mut change, files) {
            Ok(text) => text,
            Err(why) => {
                self.refused = Some(why);
                return;
            }
        };
        let node = node.map(|node| drawn.names[node].clone());
        // Of two names the last is that of the new node, if there is one. A copy keeps the one it got.
        let is_one = change.put.is_empty() && (puts.is_some() || change.named.len() == 1);
        let named = change.named.last().filter(|_| is_one);
        self.typing = named.map(|at| Typing::of(&change.text, Field::Name(at.clone())));
        let places = self.places.clone();
        // All that lies in the region stays where one sees it, and the new one lies beside that.
        let puts = puts.and_then(|(region, all)| {
            let other = drawn.near(region, all.first()?.1)?;
            self.places = drawn.layout.held(&drawn.graph, &places, other);
            let corner = on_the_sheet(&drawn.layout.seen.boxes[other]).min;
            let all = all.into_iter().map(|(number, at)| (number, at - corner));
            Some((other, all.collect()))
        });
        // The other one may make room for the new one, but the ground stays.
        let beside = puts.as_ref().map(|(other, _): &(usize, Vec<_>)| *other);
        let ground = || beside.map(|other| Stays::Ground(drawn.names[other].clone()));
        let stays = node.map(Stays::Node).or_else(ground);
        self.gesture = Some(Arc::new(Gesture {
            graph: drawn.graph.clone(),
            layout: drawn.layout.clone(),
            change,
            puts,
        }));
        self.can_have_back(Back {
            places,
            stays: stays.clone(),
            text: Some((text, self.open.clone())),
        });
        self.stays_for(stays);
        self.lays_out();
    }

    /// Writes into the text which control of a MIDI device moves a Control, or that none does. One can have that back like
    /// any other gesture, and the error says why it is none.
    pub fn is_turned_by(&mut self, control: &str, number: Option<u8>) -> Result<(), String> {
        let (project, version) = self.written.shown().ok_or("there is no program")?;
        let change = turned_by(project.text(), control, number);
        let mut change = change.map_err(|why| why.to_string())?;
        let is_drawn = matches!(&self.drawn, Some(Ok(drawn)) if drawn.version == version);
        if is_drawn && self.coming.is_none() {
            self.refused = None;
            self.changes(Ok(change), None);
            return self.refused.take().map_or(Ok(()), Err);
        }
        if change.splices.is_empty() {
            return Ok(());
        }
        // Nobody sees the graph, or it is about to be that of this text: it is laid out as that of a program from elsewhere.
        let text = self.written.changes(&mut change, None)?;
        self.can_have_back(Back {
            places: self.places.clone(),
            stays: None,
            text: Some((text, self.open.clone())),
        });
        self.is_another();
        Ok(())
    }

    /// What one looks at stays where it is when the text becomes another one: this, or the node in the middle.
    fn stays_for(&mut self, stays: Option<Stays>) {
        if let Some(view) = self.view {
            self.fits = Fits::Moved(view);
        }
        let middle = || match &self.drawn {
            Some(Ok(drawn)) => self.in_the_middle(drawn),
            _ => None,
        };
        self.stays = stays.or_else(middle);
    }

    /// Opens a node, so that one sees the diagram in it, or closes it. It stays where one sees it, and the places stay as
    /// they are: the others make room only as long as it is open.
    fn opens(&mut self, name: String, view: View) {
        if !self.open.remove(&name) {
            self.open.insert(name.clone());
        }
        self.fits = Fits::Moved(view);
        self.stays = Some(Stays::Node(name));
        self.lays_out();
    }

    /// Takes back what one has done last: a node that one has put somewhere, or a gesture that has changed the text.
    fn takes_back(&mut self) {
        // The graph is laid out by what one has done before, and not by what comes back meanwhile.
        if self.coming.is_some() {
            return;
        }
        let Some(Back {
            places,
            stays,
            text,
        }) = self.before.pop()
        else {
            return;
        };
        self.typing = None;
        let Some((before, open)) = text else {
            // One sees the node go back, and not all others go away from it.
            self.stays = stays;
            self.places = places;
            return self.lays_out();
        };
        if let Err(why) = self.written.has_back(&before) {
            self.refused = Some(why);
            let text = Some((before, open));
            return self.before.push(Back {
                places,
                stays,
                text,
            });
        }
        self.stays_for(stays);
        (self.places, self.open) = (places, open);
        self.lays_out();
    }

    /// The node that is chosen in the graph, or none, as its piece of a file, and whether somebody has just chosen it;
    /// nothing where that is as it was when this was asked before.
    pub fn choice(&mut self) -> Option<(Option<Marked>, bool)> {
        let is_new = self.is_unheard.take()?;
        let drawn = self.drawn.as_ref().and_then(|of| of.as_ref().ok());
        let chosen = self.chosen.as_ref().filter(|of| !of.is_pointed);
        let marked = drawn.zip(chosen).and_then(|(drawn, of)| {
            let form = self.part.and_then(|of| drawn.form_of(of));
            let range = form.unwrap_or_else(|| drawn.graph.nodes[of.last()].range.clone());
            let (file, piece) = drawn.project.placed(range)?;
            Some(Marked {
                file: file.name.clone(),
                text: file.text.clone(),
                piece,
            })
        });
        Some((marked, is_new))
    }

    /// Somebody points at this place of a file: once the graph is seen, its node is chosen, and comes into sight if it is
    /// not there. Where the graph is that of another text, what is chosen stays.
    pub fn points_at(&mut self, at: Marked) {
        self.pointed = Some(at);
    }

    fn lights(&mut self) {
        if self.coming.is_some() {
            return;
        }
        let (Some(at), Some(Ok(drawn))) = (self.pointed.take(), &self.drawn) else {
            return;
        };
        let Some(node) = drawn.written_at(&at) else {
            return;
        };
        self.chosen = node.map(|node| Chosen {
            is_pointed: true,
            ..drawn.chosen(node)
        });
        self.part = None;
        self.comes = self.chosen.is_some();
        self.is_unheard = Some(false);
    }

    /// Shows it, and below it what there is to say about the node that is chosen, or else what the colours mean.
    pub fn show(&mut self, ui: &mut Ui) {
        self.takes(ui);
        self.lights();
        let ground = Frame::NONE.fill(colour(GROUND));
        let below = egui::Panel::bottom("graph says");
        let asked = below.show(ui, |ui| self.says(ui)).inner;
        let central = egui::CentralPanel::default().frame(ground);
        central.show(ui, |ui| self.shows(ui, asked));
    }

    /// The line below the graph. It gives the view that one asks for there.
    fn says(&self, ui: &mut Ui) -> Option<Asked> {
        let mut asked = None;
        let drawn = self.drawn.as_ref()?.as_ref().ok();
        ui.horizontal(|ui| {
            let right = egui::Layout::right_to_left(egui::Align::Center);
            ui.with_layout(right, |ui| {
                if drawn.is_some() {
                    if ui.small_button("whole").clicked() {
                        asked = Some(Asked::Whole);
                    }
                    if ui.small_button("100%").clicked() {
                        asked = Some(Asked::OwnSize);
                    }
                    if !self.places.is_empty() && ui.small_button("tidy").clicked() {
                        asked = Some(Asked::ByItself);
                    }
                }
                if !self.before.is_empty() && ui.small_button("undo").clicked() {
                    asked = Some(Asked::Before);
                }
                if drawn.is_some() {
                    let of = [
                        (Over::Times, "times", TIMES),
                        (Over::Values, "values", VALUES),
                    ];
                    for (over, name, says) in of {
                        let is_on = self.over == over;
                        let button = egui::Button::selectable(is_on, name).small();
                        if ui.add(button).on_hover_text(says).clicked() {
                            asked = Some(Asked::Over(if is_on { Over::Nothing } else { over }));
                        }
                    }
                    if let Some((_, costs)) =
                        self.costs.as_ref().filter(|_| self.over == Over::Times)
                    {
                        let all = RichText::new(costs_in_a_line(costs)).small();
                        ui.label(all).on_hover_text(TICK);
                    }
                }
                if drawn.is_some_and(score::is_open) {
                    let snap = egui::Button::selectable(!self.is_loose, "snap").small();
                    let snap = ui.add(snap).on_hover_text(SNAPS);
                    if snap.clicked() {
                        asked = Some(Asked::Snap);
                    }
                }
                // The keys for all these are those of the program where this has a `Keyboard`.
                let is_node = self.goes().is_some();
                if is_node && ui.small_button("copy").on_hover_text(COPIES).clicked() {
                    asked = Some(Asked::Copied);
                }
                if self.can_group() && ui.small_button("group").on_hover_text(GROUPS).clicked() {
                    asked = Some(Asked::Grouped);
                }
                if self.called().is_some() {
                    let dissolve = ui.small_button("dissolve").on_hover_text(DISSOLVES);
                    if dissolve.clicked() {
                        asked = Some(Asked::Dissolved);
                    }
                }
                if is_node {
                    let take_out = ui.small_button("take out").on_hover_text(TAKES_OUT);
                    if take_out.clicked() {
                        asked = Some(Asked::TakenOut);
                    }
                }
                if self.part.is_some() || is_node {
                    let delete = ui.small_button("delete");
                    let delete = match is_node {
                        true => delete.on_hover_text(DELETES),
                        false => delete,
                    };
                    if delete.clicked() {
                        asked = Some(Asked::Gone);
                    }
                }
                // It comes in front of the others, so that these stay where they are.
                if self.has_copied() && ui.small_button("paste").on_hover_text(PASTES).clicked() {
                    asked = Some(Asked::Pasted);
                }
                let left = egui::Layout::left_to_right(egui::Align::Center);
                let problem = self.refused.as_ref();
                let chosen = self.chosen.as_ref().filter(|_| problem.is_none());
                ui.with_layout(left, |ui| {
                    match (drawn.zip(chosen), problem.or(self.kept.problem.as_ref())) {
                        (Some((drawn, of)), _) => {
                            let part = self.part.filter(|(node, _)| *node == of.last());
                            let says = part.and_then(|part| drawn.says_part(part));
                            let says = says.unwrap_or_else(|| drawn.says_all(of, self.faults()));
                            ui.add(egui::Label::new(says).truncate());
                        }
                        (None, Some(problem)) => {
                            let problem = RichText::new(problem).color(ui.visuals().warn_fg_color);
                            ui.add(egui::Label::new(problem).truncate());
                        }
                        (None, None) if drawn.is_none() => {}
                        (None, None) => {
                            for (is, what) in KEY {
                                // Beyond the room there is they would lie over the buttons.
                                if ui.available_width() > ROOM {
                                    let what = RichText::new(what).small().color(colour(is));
                                    ui.add(egui::Label::new(what).truncate());
                                }
                            }
                        }
                    }
                });
            });
        });
        asked
    }

    /// What is wrong with the program whose graph one sees, as far as that is known.
    fn faults(&self) -> &Faults {
        static NONE: Faults = Faults {
            nodes: BTreeMap::new(),
            wires: BTreeMap::new(),
        };
        let version = match &self.drawn {
            Some(Ok(drawn)) => drawn.version,
            _ => return &NONE,
        };
        let (of, faults) = &self.faults;
        if *of == version { faults } else { &NONE }
    }

    fn shows(&mut self, ui: &mut Ui, asked: Option<Asked>) {
        let place = ui.available_rect_before_wrap();
        self.place = Some(place);
        let hand = ui.allocate_rect(place, Sense::click_and_drag());
        if ui.input(|input| input.pointer.any_pressed()) {
            self.refused = None;
        }
        let drawn = match &self.drawn {
            Some(Ok(drawn)) => drawn,
            Some(Err(why)) => {
                let middle = Rect::from_center_size(place.center(), 0.8 * place.size());
                ui.put(middle, egui::Label::new(RichText::new(*why).weak()));
                // What one has done before comes back also from here.
                self.lets_go(&hand, ui);
                if let Some(Asked::Before) = asked {
                    self.takes_back();
                }
                return;
            }
            None => return,
        };
        let (graph, area) = (drawn.size(), place.size());
        if let Some(Asked::Whole) = asked {
            self.fits = Fits::Whole;
        }
        let before = match self.fits {
            Fits::AsAtFirst => View::at_first(graph, area),
            Fits::Whole => View::whole(graph, area),
            Fits::Moved(view) => view.in_sight(graph, area),
        };
        let chosen = self.chosen.as_ref().map(Chosen::last);
        let head = |scale: f32| Some(drawn.head_of(chosen?, scale, area));
        let mut view = match asked {
            // What is chosen stays where one sees it, or else what is in the middle.
            Some(Asked::OwnSize) => {
                let around = head(1.0).filter(|at| before.shows(*at, area, 0.0));
                let around = around.map_or(area / 2.0, |at| before.at + before.scale * at);
                before.enlarged(1.0 / before.scale, around)
            }
            _ => before,
        };
        if std::mem::take(&mut self.comes)
            && head(view.scale).is_some_and(|at| !view.shows(at, area, IN_SIGHT))
        {
            view.scale = view.scale.max(READABLE);
            let at = head(view.scale).unwrap_or_default();
            view.at = area / 2.0 - view.scale * at;
        }
        if hand.is_pointer_button_down_on() || hand.clicked() {
            // One goes on here, so nothing is chosen from the text any more.
            self.pointed = None;
        }
        // Where one has pressed the button, not where the hand is once it counts as one that drags.
        let pressed = ui.input(|input| input.pointer.press_origin());
        let on_the_sheet =
            |view: View, at: Pos2| ((at - place.min - view.at) / view.scale).to_pos2();
        let is_primary = hand.dragged_by(PointerButton::Primary);
        // A gesture begins where the graph is that of the text.
        let is_ready = drawn.version == self.written.version();
        // The bytes that the engine names are those of the text that performs.
        let performs = is_ready && self.written.plays();
        let heads = if performs { &self.still[..] } else { &[] };
        // With this key one chooses several nodes, too.
        let several = ui.input(|input| input.modifiers.shift);
        let snaps = self.is_loose == several;
        let snaps = snaps.then_some(heads);
        let near = reach(before.scale);
        // Where one lets go of something, not where the hand is when the frame comes.
        let released = ui.input(|input| {
            let mut events = input.events.iter().rev();
            events.find_map(|event| match event {
                egui::Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: false,
                    ..
                } => Some(*pos),
                _ => None,
            })
        });
        let begins = hand.drag_started_by(PointerButton::Primary);
        let from = pressed.filter(|_| begins);
        let from = from.map(|at| on_the_sheet(before, at));
        if begins && self.typing.as_ref().is_some_and(Typing::is_new) {
            // One has gone on before the tool could ask for a name.
            self.typing = None;
        }
        if ui.input(|input| input.pointer.primary_pressed()) {
            // The graph can be another one before the hand has moved far enough to drag it.
            let wire = |at| Drags::from(drawn, on_the_sheet(before, at), near);
            self.pressed = pressed.and_then(wire);
            let part = |at| score::movable_at(drawn, on_the_sheet(before, at), before.scale);
            let is_free = is_ready && self.pressed.is_none();
            let taken = pressed.filter(|_| is_free).and_then(part);
            self.taken = taken.map(|of| (drawn.version, of));
        }
        // One wire after the other: as long as one waits for the graph, there is no other one.
        let is_waiting = self.drags.as_ref().is_some_and(|of| of.is_let_go);
        if let Some(drags) = self.pressed.take_if(|_| begins && !is_waiting) {
            self.drags = Some(drags);
            (self.chosen, self.part) = (None, None);
            self.fits = Fits::Moved(before);
        } else if let Some((version, of)) = self.taken.take_if(|_| begins)
            && let Some(from) = from.filter(|_| self.slides.is_none())
            && is_ready
            && drawn.version == version
        {
            self.slides = Some(Slides::from(of, from));
            let chosen = Chosen {
                is_inside: true,
                ..drawn.chosen(of.0)
            };
            (self.chosen, self.part) = (Some(chosen), Some(of));
            self.is_unheard = Some(true);
            self.fits = Fits::Moved(before);
        } else if let Some(from) = from.filter(|_| is_ready)
            && let Some(node) = score::scale_at(drawn, from)
        {
            self.spans = Some(Spans::from(node, from));
            (self.chosen, self.part) = (Some(drawn.chosen_at(node, from)), None);
            self.is_unheard = Some(true);
            self.fits = Fits::Moved(before);
        } else if let Some(from) = from
            && let Some(node) = drawn.head_at(from)
        {
            // One takes all that are chosen by the head of one of them.
            let others = self.chosen.take().filter(|of| of.nodes.contains(&node));
            let chosen = others.unwrap_or_else(|| drawn.chosen_at(node, from));
            self.held = Some(drawn.held(drawn.together(&chosen.nodes, node), from, Vec2::ZERO));
            (self.chosen, self.part) = (Some(chosen), None);
            self.is_unheard = Some(true);
            self.fits = Fits::Moved(before);
        } else if let Some(from) = from.filter(|_| several) {
            self.frames = Some(Frames::from(from));
            self.fits = Fits::Moved(before);
        } else if self.held.is_none()
            && self.frames.is_none()
            && self.drags.is_none()
            && self.slides.is_none()
            && self.spans.is_none()
            && (is_primary || hand.dragged_by(PointerButton::Middle))
        {
            // It begins to be dragged only when the hand has moved some way.
            view.at += match hand.drag_started() {
                true => hand.total_drag_delta().unwrap_or_default(),
                false => hand.drag_delta(),
            };
        }
        if let Some(at) = hand.hover_pos() {
            view = turned(view, at - place.min, ui);
        }
        if view != before || matches!(asked, Some(Asked::OwnSize)) {
            view = view.in_sight(graph, area);
            self.fits = Fits::Moved(view);
        }
        self.view = Some(view);
        let sight = (score::fine(view.scale), snaps);
        let at = released.or(hand.interact_pointer_pos());
        let clicked = at.filter(|_| hand.clicked());
        let mut puts_in = None;
        let mut turns = None;
        let mut field = None;
        let opener = clicked.and_then(|at| drawn.opener_at(on_the_sheet(view, at)));
        let opens = opener.map(|node| drawn.names[node].clone());
        if let Some(at) = clicked.filter(|_| opens.is_none()) {
            let node = drawn.at(on_the_sheet(view, at));
            self.chosen = match self.chosen.take().filter(|_| several) {
                Some(chosen) => drawn.with(chosen, node),
                None => node.map(|node| drawn.chosen_at(node, on_the_sheet(view, at))),
            };
            self.part = score::chosen_at(drawn, on_the_sheet(view, at), view.scale);
            self.is_unheard = Some(true);
            let is_twice = hand.double_clicked() && is_ready;
            let goes_on = self.part.and_then(|of| score::goes_on(drawn, of));
            if is_twice && (self.part.is_none() || goes_on == Some(true)) {
                puts_in = score::free_at(drawn, on_the_sheet(view, at), sight);
            } else if is_twice && goes_on == Some(false) {
                self.refused = Some(score::NO_ROOM.to_string());
            }
            let is_a_key = |of: &score::Of| matches!(of.1, Part::Key(..));
            turns = self.part.filter(is_a_key).filter(|_| is_twice);
            // The second of two clicks is no other track.
            let adds = score::adds_at(drawn, on_the_sheet(view, at));
            let adds = adds.filter(|_| is_ready && !hand.double_clicked());
            puts_in = puts_in.or(adds.map(|node| (node, New::Track)));
            if hand.double_clicked() && puts_in.is_none() && self.part.is_none() {
                let at = on_the_sheet(view, at);
                let seen = &drawn.layout.seen;
                let wire = drawn.wire_at(at, near).map(|k| drawn.graph.wires[k].to);
                let ground = drawn.graph.ground_at(seen, point(at));
                let is_beside = !drawn.reaches(at);
                let spot = wire.map(Spot::Before).or(ground.map(Spot::Free));
                field = drawn.field_at(at).filter(|_| is_ready);
                let is_through =
                    matches!(spot, Some(Spot::Before(end)) if !drawn.graph.takes_a_node(end));
                if field.is_some() {
                    self.list = None;
                } else if is_through {
                    self.refused = Some(THROUGH.to_string());
                } else if let Some(spot) = spot.filter(|_| is_ready) {
                    let size = self.size.unwrap_or(Size::Unknown);
                    self.list = Some(List::of(drawn, size, spot, at, None));
                    (self.chosen, self.typing) = (None, None);
                } else if is_beside {
                    self.fits = Fits::Whole;
                }
                ui.ctx().request_repaint();
            }
        }
        if let (Some(held), Some(at)) = (&mut self.held, at) {
            held.goes_to(on_the_sheet(view, at), drawn);
        }
        if let (Some(drags), Some(at)) = (&mut self.drags, at)
            && !drags.is_let_go
        {
            match place.contains(at) {
                true => drags.goes_to(drawn, on_the_sheet(view, at), near),
                false => drags.leaves(on_the_sheet(view, at)),
            }
        }
        if let (Some(slides), Some(at)) = (&mut self.slides, at)
            && !slides.is_let_go
        {
            slides.goes_to(drawn, on_the_sheet(view, at), sight);
        }
        if let (Some(frames), Some(at)) = (&mut self.frames, at) {
            frames.goes_to(on_the_sheet(view, at));
        }
        if let (Some(spans), Some(at)) = (&mut self.spans, at) {
            spans.goes_to(drawn, on_the_sheet(view, at), sight);
        }
        let is_over_a_head = |at: Pos2| drawn.head_at(on_the_sheet(view, at)).is_some();
        let is_over_an_opener = |at: Pos2| drawn.opener_at(on_the_sheet(view, at)).is_some();
        let is_over_a_pin = |at: Pos2| Drags::from(drawn, on_the_sheet(view, at), near).is_some();
        let part_at = |at: Pos2| score::part_at(drawn, on_the_sheet(view, at), view.scale);
        let adds_at = |at: Pos2| score::adds_at(drawn, on_the_sheet(view, at)).is_some();
        let is_on_a_scale = |at: Pos2| score::scale_at(drawn, on_the_sheet(view, at)).is_some();
        if let Some(slides) = self.slides.as_ref().filter(|of| !of.is_let_go) {
            ui.ctx().set_cursor_icon(score::cursor(slides.of.1, true));
        } else if self.held.is_some() || self.drags.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if self.spans.is_some()
            || self.frames.is_some()
            || hand.hover_pos().is_some_and(is_over_a_pin)
            || hand.hover_pos().is_some_and(is_on_a_scale)
        {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        } else if hand.hover_pos().is_some_and(is_over_an_opener)
            || hand.hover_pos().is_some_and(adds_at)
        {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        } else if let Some((_, part)) = hand.hover_pos().and_then(part_at) {
            ui.ctx().set_cursor_icon(score::cursor(part, false));
        } else if hand.hover_pos().is_some_and(is_over_a_head) {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        let brush = Brush {
            painter: ui.painter_at(place),
            place,
            view,
            bold: bold_code(),
            wide: ui.fonts_mut(|of| of.glyph_width(&FontId::monospace(MEASURE), 'm')) / MEASURE,
        };
        let stands_out = StandsOut {
            chosen: self.chosen.as_ref(),
            faults: self.faults(),
            off: self.drags.as_ref().and_then(|of| of.loose.off),
        };
        brush.draws(drawn, self.held.as_ref(), &stands_out);
        if performs {
            let layout = self.held.as_ref().map(|of| &of.layout);
            let marks = live(
                &drawn.graph,
                layout.unwrap_or(&drawn.layout.seen),
                &self.seen,
            );
            marks.iter().for_each(|mark| brush.draw(mark, None));
            let shown = match (self.over, &self.costs) {
                (Over::Values, _) => Some(looks::Shown::Values(&self.seen.values)),
                (Over::Times, Some((_, costs))) => Some(looks::Shown::Costs(costs)),
                _ => None,
            };
            if let Some(shown) = shown {
                let layout = layout.unwrap_or(&drawn.layout.seen);
                looks::draws(drawn, layout, shown, &brush);
                let is_free = self.held.is_none() && self.drags.is_none() && self.list.is_none();
                let over = hand.hover_pos().filter(|_| is_free);
                if let Some(node) = over.and_then(|at| drawn.at(on_the_sheet(view, at))) {
                    looks::says_more(drawn, (node, shown), &brush, ui);
                }
            }
        }
        let parts = (self.slides.as_ref(), self.part);
        score::draws(drawn, parts, heads, &brush);
        if let Some(spans) = &self.spans {
            spans.draws(drawn, heads, &brush);
        }
        if let Some(drags) = &self.drags {
            drags.draws(drawn, &brush);
        }
        if let Some(frames) = self.frames {
            frames.draws(&brush);
        }
        let picked = match &mut self.list {
            Some(list) if is_ready => {
                if let Some(loose) = &list.loose {
                    loose.draws(drawn, &brush);
                }
                list.shows(view.of(place, point(list.at)), place, ui)
            }
            _ => Picked::Not,
        };
        let typed = match &mut self.typing {
            Some(typing) if is_ready => drawn.typed(typing, &brush, ui),
            _ => Typed::Not,
        };
        self.is_typed(typed);
        self.is_picked(picked);
        self.lets_go(&hand, ui);
        if let Some(new) = puts_in {
            self.puts_in(new);
            ui.ctx().request_repaint();
        }
        if let Some(field) = field {
            self.has_a_field(field);
            ui.ctx().request_repaint();
        }
        if let Some(key) = turns {
            self.turns(key);
            ui.ctx().request_repaint();
        }
        if let Some(name) = opens {
            self.opens(name, view);
            ui.ctx().request_repaint();
        }
        match asked {
            Some(Asked::ByItself) => self.puts(Places::default(), None),
            Some(Asked::Before) => self.takes_back(),
            Some(Asked::Snap) => self.is_loose = !self.is_loose,
            Some(Asked::Over(over)) => self.over = over,
            Some(Asked::Gone) => {
                self.deletes(false);
                ui.ctx().request_repaint();
            }
            Some(Asked::TakenOut) => {
                self.deletes(true);
                ui.ctx().request_repaint();
            }
            Some(Asked::Copied) => {
                self.copies(ui);
            }
            Some(Asked::Pasted) => {
                self.pastes(None);
                ui.ctx().request_repaint();
            }
            Some(Asked::Grouped) => {
                self.groups();
                ui.ctx().request_repaint();
            }
            Some(Asked::Dissolved) => {
                self.dissolves();
                ui.ctx().request_repaint();
            }
            _ => {}
        }
    }

    /// The node that one has taken from the list goes where that was opened.
    fn is_picked(&mut self, picked: Picked) {
        let offer = match picked {
            Picked::Not => return,
            Picked::Nothing(why) => {
                self.list = None;
                self.refused = why.or(self.refused.take());
                return;
            }
            Picked::Node(offer) => offer,
        };
        let (Some(list), Some(Ok(drawn))) = (self.list.take(), &self.drawn) else {
            return;
        };
        let change = drawn.graph.take(drawn.project.written(), list.spot, &offer);
        let region = match list.spot {
            Spot::Free(region) | Spot::Behind(_, region) => Some(region),
            // The lower edge of a region is a wire in it.
            Spot::Before(End::Output(region)) => Some(region),
            Spot::Before(End::Input(node, _)) => drawn.graph.nodes[node].parent,
        };
        let puts = region.map(|region| (region, vec![(0, list.at)]));
        self.changes_with(change, None, puts, offer.files());
    }

    /// Writes the time of a part of a score that one has let go, or puts a new one in, or gives the way to a Key its next
    /// curve, or takes the chosen part out.
    fn slides(&mut self) {
        let Some((Ok(drawn), slides)) = self.drawn.as_ref().zip(self.slides.as_mut()) else {
            return;
        };
        let (node, part) = slides.of;
        // A gesture is one in the graph of the text.
        let is_ready = drawn.version == self.written.version();
        let Some(goal) = slides.done(&drawn.graph).filter(|_| is_ready) else {
            self.slides = None;
            return;
        };
        // It is seen where one has let it go, until the graph has it there.
        slides.is_let_go = true;
        let change = drawn.graph.slide(drawn.project.written(), node, part, goal);
        self.changes(change, Some(node));
        if self.gesture.is_none() {
            self.slides = None;
        }
    }

    fn puts_in(&mut self, (node, new): (usize, New)) {
        let Some(Ok(drawn)) = &self.drawn else { return };
        let change = (drawn.graph).put_in(drawn.project.written(), node, &new);
        let (change, new) = match change {
            Ok((change, new)) => (Ok(change), Some((node, new))),
            Err(refusal) => (Err(refusal), None),
        };
        self.changes(change, Some(node));
        self.put_in = new.filter(|_| self.gesture.is_some());
    }

    fn turns(&mut self, (node, part): score::Of) {
        let Some(Ok(drawn)) = &self.drawn else { return };
        let timeline = drawn.graph.timeline(node);
        if timeline.and_then(|of| of.next_ease(part)).is_none() {
            self.refused = Some(score::NO_WAY.to_string());
            return;
        }
        let change = drawn.graph.turn(drawn.project.written(), node, part);
        self.changes(change, Some(node));
    }

    fn takes_out(&mut self) {
        let Some((Ok(drawn), (node, part))) = self.drawn.as_ref().zip(self.part) else {
            return;
        };
        if drawn.version == self.written.version() {
            let change = drawn.graph.drop_part(drawn.project.written(), node, part);
            self.changes(change, Some(node));
        }
    }

    /// Writes what one has done with a wire.
    fn wires(&mut self, done: Done) {
        let Some(Ok(drawn)) = &self.drawn else { return };
        let (graph, text) = (&drawn.graph, drawn.project.written());
        let (change, end) = match done {
            Done::New(from, to) => (graph.connect(text, from, to), to),
            Done::Moved(at, to) => (graph.move_wire(text, at, to), to),
            Done::Off(at) => (graph.disconnect(text, at), at),
        };
        let (End::Input(node, _) | End::Output(node)) = end;
        self.changes(change, Some(node));
    }

    /// Puts the node that one holds where it is when one lets it go, or the wire, but not with the key that takes it back.
    /// With another key it takes back what one has done before.
    fn lets_go(&mut self, hand: &Response, ui: &Ui) {
        let is_pressed = |modifiers, key| ui.input_mut(|input| input.consume_key(modifiers, key));
        if let Some(drags) = &mut self.drags {
            if is_pressed(Modifiers::NONE, Key::Escape) {
                self.drags = None;
            } else if !hand.dragged()
                && let Some(Ok(drawn)) = &self.drawn
            {
                drags.is_let_go = true;
                // A gesture is one in the graph of the text.
                if drawn.version != self.written.version() {
                    return;
                }
                let done = drags.done(drawn);
                let spot = drags.spot(drawn).filter(|_| done.is_none());
                let drags = self.drags.take();
                if let Some(done) = done {
                    self.wires(done);
                } else if let (Some(spot), Some(drags)) = (spot, drags) {
                    let size = self.size.unwrap_or(Size::Unknown);
                    let at = drags.at;
                    self.list = Some(List::of(drawn, size, spot, at, Some(drags)));
                }
                ui.ctx().request_repaint();
            }
            return;
        }
        if self.slides.as_ref().is_some_and(|of| !of.is_let_go) {
            if is_pressed(Modifiers::NONE, Key::Escape) {
                self.slides = None;
            } else if !hand.dragged() {
                self.slides();
                ui.ctx().request_repaint();
            }
            return;
        }
        if let Some(frames) = self.frames {
            if is_pressed(Modifiers::NONE, Key::Escape) {
                self.frames = None;
            } else if !hand.dragged() {
                self.frames = None;
                self.is_framed(frames);
                ui.ctx().request_repaint();
            }
            return;
        }
        if let Some(spans) = &self.spans {
            if is_pressed(Modifiers::NONE, Key::Escape) {
                self.spans = None;
            } else if !hand.dragged() {
                let (node, new) = (spans.node, spans.is.clone());
                self.spans = None;
                // A gesture is one in the graph of the text.
                let is_ready = matches!(&self.drawn, Some(Ok(drawn)) if drawn.version == self.written.version());
                if let Some(new) = new.filter(|_| is_ready) {
                    self.puts_in((node, New::Loop(new)));
                }
                ui.ctx().request_repaint();
            }
            return;
        }
        if self.held.is_none() {
            let is_free = ui.memory(|of| of.focused().is_none());
            if !hand.contains_pointer() || !is_free {
                return;
            }
            let deletes =
                |modifiers| [Key::Delete, Key::Backspace].map(|key| is_pressed(modifiers, key));
            let is_one = self.part.is_some() || self.goes().is_some();
            if is_pressed(Modifiers::COMMAND, Key::Z) {
                self.takes_back();
            } else if is_one && deletes(Modifiers::COMMAND) != [false; 2] {
                self.deletes(true);
            } else if is_one && deletes(Modifiers::NONE) != [false; 2] {
                self.deletes(false);
            } else if is_pressed(Modifiers::COMMAND | Modifiers::SHIFT, Key::G) {
                self.dissolves();
            } else if is_pressed(Modifiers::COMMAND, Key::G) {
                self.groups();
            } else if let Some(clipped) = Clipped::of(ui) {
                let hand = hand.hover_pos().zip(self.view.zip(self.place));
                let hand = hand
                    .map(|(at, (view, place))| ((at - place.min - view.at) / view.scale).to_pos2());
                self.is_clipped(clipped, hand, ui);
            } else if self.chosen.is_some() && is_pressed(Modifiers::NONE, Key::Escape) {
                (self.chosen, self.part) = (None, None);
                self.is_unheard = Some(true);
            } else {
                return;
            }
            ui.ctx().request_repaint();
            return;
        }
        if is_pressed(Modifiers::NONE, Key::Escape) {
            self.held = None;
        } else if !hand.dragged()
            && let Some(held) = self.held.take()
            && let Some(Ok(drawn)) = &mut self.drawn
            && held.by != Vec2::ZERO
        {
            // It is seen there already before the others have made room.
            let places = drawn.puts(&self.places, &held);
            let name = drawn.names[held.last()].clone();
            drawn.steps = held.steps;
            self.puts(places, Some(name));
            ui.ctx().request_repaint();
        }
    }
}

impl Drawn {
    /// The middle of the head of a node, or where that is larger than the area at this scale, a place near its beginning.
    fn head_of(&self, node: usize, scale: f32, area: Vec2) -> Vec2 {
        let head = on_the_sheet(&self.layout.seen.head(&self.graph, node));
        let near = head.min + 0.4 * area / scale;
        head.center().min(near).to_vec2()
    }

    /// The node whose name is bound at these bytes of the text.
    fn named_at(&self, at: &Range<usize>) -> Option<usize> {
        let mut nodes = self.graph.nodes.iter();
        nodes.position(|of| of.named_at.contains(at))
    }

    /// Puts what one has let go where it lies, one after the other, and gives the places then.
    fn puts(&mut self, places: &Places, held: &InHand) -> Places {
        let by = held.far();
        let mut places = places.clone();
        for &node in &held.nodes {
            let layout = self.layout.seen.moved(&self.graph, node, by);
            places = self.layout.put(&self.graph, &places, layout, node);
        }
        places
    }

    fn held(&self, nodes: Vec<usize>, from: Pos2, by: Vec2) -> InHand {
        let (layout, steps) = (self.layout.seen.clone(), self.steps.clone());
        let mut held = InHand {
            nodes,
            from,
            by: Vec2::ZERO,
            layout,
            steps,
        };
        held.goes_to(from + by, self);
        held
    }
}

impl InHand {
    /// The one that one has taken.
    fn last(&self) -> usize {
        *self.nodes.last().expect("one is held")
    }

    /// How far they have gone, as the graph counts.
    fn far(&self) -> Point {
        point(self.by.to_pos2())
    }

    /// The hand is at this place of the sheet.
    fn goes_to(&mut self, at: Pos2, drawn: &Drawn) {
        let by = at - self.from;
        if by != self.by {
            self.by = by;
            let mut layout = drawn.layout.seen.clone();
            for &node in &self.nodes {
                layout = layout.moved(&drawn.graph, node, self.far());
            }
            self.layout = layout;
            self.steps = drawing(&drawn.graph, &self.layout);
        }
    }
}

/// A place of the sheet, as the graph counts.
fn point(at: Pos2) -> Point {
    Point {
        x: at.x.into(),
        y: at.y.into(),
    }
}

/// A rectangle of the graph, on the sheet as egui counts.
fn on_the_sheet(of: &graph::Rect) -> Rect {
    Rect::from_min_size(
        Pos2::new(of.x as f32, of.y as f32),
        Vec2::new(of.width as f32, of.height as f32),
    )
}

/// The size at which it finds out how wide a letter is.
const MEASURE: f32 = 64.0;

/// The view after what was turned at the wheel or moved on a pad: a wheel enlarges, a pad moves, and enlarges with the
/// key for that or with two fingers.
fn turned(mut view: View, at: Vec2, ui: &Ui) -> View {
    ui.input(|input| {
        for event in &input.events {
            match event {
                Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta,
                    modifiers,
                    ..
                } if !modifiers.command => view.at += *delta,
                Event::MouseWheel { unit, delta, .. } => {
                    let notches = match unit {
                        MouseWheelUnit::Point => delta.y / 50.0,
                        MouseWheelUnit::Line => delta.y,
                        MouseWheelUnit::Page => 4.0 * delta.y,
                    };
                    view = view.enlarged(NOTCH.powf(notches), at);
                }
                Event::Zoom(by) => view = view.enlarged(*by, at),
                _ => {}
            }
        }
    });
    view
}

impl View {
    /// Where a point of the sheet stands in the window.
    fn of(self, place: Rect, point: Point) -> Pos2 {
        place.min + self.at + self.scale * Vec2::new(point.x as f32, point.y as f32)
    }
}

pub(crate) fn colour(Colour(red, green, blue): Colour) -> Color32 {
    Color32::from_rgb(red, green, blue)
}

/// How a shape is drawn, as large as it is shown.
struct Inked {
    fill: Color32,
    stroke: Stroke,
    /// How long the dashes of its line are and how far apart, if it has some.
    dash: Option<[f32; 2]>,
}

/// What stands out in a graph.
struct StandsOut<'d> {
    chosen: Option<&'d Chosen>,
    faults: &'d Faults,
    /// The wire that one has taken off.
    off: Option<usize>,
}

impl StandsOut<'_> {
    /// The colour of a mark that stands out, in this node: what is wrong stays red also where one has chosen it.
    fn colour(&self, mark: &Mark, node: Option<usize>) -> Option<Colour> {
        let (is_wrong, is_chosen) = match mark {
            Mark::Box(..) => (
                node.is_some_and(|of| self.faults.nodes.contains_key(&of)),
                (self.chosen.zip(node)).is_some_and(|(of, node)| of.nodes.contains(&node)),
            ),
            Mark::Wire(k, ..) => (
                self.faults.wires.contains_key(k),
                self.chosen.is_some_and(|of| of.wires.contains(k)),
            ),
            _ => (false, false),
        };
        match (is_wrong, is_chosen) {
            (true, _) => Some(WRONG),
            (false, true) => Some(CHOSEN),
            (false, false) => None,
        }
    }
}

/// What draws the marks of a graph.
struct Brush {
    painter: Painter,
    place: Rect,
    view: View,
    /// How wide a letter is of a font of size 1.
    wide: f32,
    /// The font of the bold ones.
    bold: FontFamily,
}

impl Brush {
    fn draws(&self, drawn: &Drawn, held: Option<&InHand>, stands_out: &StandsOut) {
        let (layout, steps) = match held {
            Some(held) => (&held.layout, &held.steps),
            None => (&drawn.layout.seen, &drawn.steps),
        };
        // One holds a node also where the regions around it are not in sight.
        let mut around = Vec::new();
        let mut parent = held.and_then(|of| drawn.graph.nodes[of.last()].parent);
        while let Some(region) = parent {
            around.push(region);
            parent = drawn.graph.nodes[region].parent;
        }
        let mut steps = steps.iter();
        let mut node = None;
        while let Some(step) = steps.next() {
            match step {
                Step::Into(of) => {
                    node = Some(*of);
                    let at = &layout.boxes[*of];
                    // Pins, numbers and thick lines reach over the edge.
                    let is_seen = self.rect(at).expand(12.0).intersects(self.place);
                    if !is_seen && !around.contains(of) {
                        // Nothing of it is in sight, and nothing in it either.
                        let mut open = 1;
                        for step in steps.by_ref() {
                            match step {
                                Step::Into(_) => open += 1,
                                Step::Out => open -= 1,
                                Step::Mark(_) => {}
                            }
                            if open == 0 {
                                break;
                            }
                        }
                    }
                }
                Step::Mark(Mark::Wire(k, ..)) if Some(*k) == stands_out.off => {}
                Step::Mark(mark) => self.draw(mark, stands_out.colour(mark, node)),
                Step::Out => {}
            }
        }
    }

    fn at(&self, point: &Point) -> Pos2 {
        self.view.of(self.place, *point)
    }

    fn rect(&self, of: &fugator::graph::Rect) -> Rect {
        let size = Vec2::new(of.width as f32, of.height as f32);
        let corner = Point { x: of.x, y: of.y };
        Rect::from_min_size(self.at(&corner), self.view.scale * size)
    }

    fn draw(&self, mark: &Mark, stands_out: Option<Colour>) {
        match mark {
            Mark::Box(at, corner, ink) | Mark::Plate(at, corner, ink) => {
                let (at, corner) = (self.rect(at), self.view.scale * *corner as f32);
                let round = CornerRadius::from(corner);
                let Inked { fill, stroke, dash } = self.inked(ink, stands_out);
                let Some(dash) = dash else {
                    let kind = StrokeKind::Middle;
                    self.painter.rect(at, round, fill, stroke, kind);
                    return;
                };
                self.painter.rect_filled(at, round, fill);
                self.dashed(&around(at, corner), stroke, dash);
            }
            Mark::Dot(at, radius, ink) => {
                let radius = self.view.scale * *radius as f32;
                let Inked { fill, stroke, .. } = self.inked(ink, None);
                self.painter.circle(self.at(at), radius, fill, stroke);
            }
            Mark::Wire(_, way, ink) => {
                let (points, inked) = (self.along(way), self.inked(ink, stands_out));
                match inked.dash {
                    Some(dash) => self.dashed(&points, inked.stroke, dash),
                    None => drop(self.painter.add(Shape::line(points, inked.stroke))),
                }
            }
            Mark::Line(way, ink) | Mark::Opener(way, ink) => {
                let (points, inked) = (self.along(way), self.inked(ink, None));
                match inked.dash {
                    Some(dash) => self.dashed(&points, inked.stroke, dash),
                    None => drop(self.painter.add(Shape::line(points, inked.stroke))),
                }
            }
            Mark::Word(word) => self.write(word),
        }
    }

    fn inked(&self, ink: &Ink, stands_out: Option<Colour>) -> Inked {
        let fill = ink.fill.map_or(Color32::TRANSPARENT, colour);
        let Some(line) = ink.line else {
            let (stroke, dash) = (Stroke::NONE, None);
            return Inked { fill, stroke, dash };
        };
        // Even from far away a line stays a line, and dashes do not run into each other.
        let scale = self.view.scale;
        let (width, of) = match stands_out {
            Some(colour) => ((scale * THICK as f32).max(1.5), colour),
            None => ((scale * line.width as f32).max(0.7), line.colour),
        };
        let dash = line.dash;
        Inked {
            fill,
            stroke: Stroke::new(width, colour(of)),
            dash: dash.map(|dash| dash.map(|of| scale.max(READABLE) * of as f32)),
        }
    }

    fn dashed(&self, points: &[Pos2], stroke: Stroke, [long, apart]: [f32; 2]) {
        let dashes = Shape::dashed_line(points, stroke, long, apart);
        let is_seen = |of: &Shape| of.visual_bounding_rect().intersects(self.place);
        self.painter.extend(dashes.into_iter().filter(is_seen));
    }

    fn along(&self, way: &Way) -> Vec<Pos2> {
        let mut points = vec![self.at(&way.from)];
        for piece in &way.pieces {
            let from = points[points.len() - 1];
            let (none, no_line) = (Color32::TRANSPARENT, Stroke::NONE);
            // Within a third of a point of the true way.
            let near = Some(0.3);
            match piece {
                Piece::To(to) => points.push(self.at(to)),
                Piece::Around(corner, to) => {
                    let of = [from, self.at(corner), self.at(to)];
                    let of = QuadraticBezierShape::from_points_stroke(of, false, none, no_line);
                    points.extend(of.flatten(near).into_iter().skip(1));
                }
                Piece::Curve(a, b, to) => {
                    let of = [from, self.at(a), self.at(b), self.at(to)];
                    let of = CubicBezierShape::from_points_stroke(of, false, none, no_line);
                    points.extend(of.flatten(near).into_iter().skip(1));
                }
            }
        }
        points
    }

    fn write(&self, word: &Word) {
        let Letters {
            colour: of,
            wide,
            bold,
            slanted,
        } = word.letters;
        let wide = self.view.scale * wide as f32;
        if wide < LEGIBLE {
            return;
        }
        // Each letter is as wide as the graph was laid out for, whatever font it is. A quarter of a point is fine enough,
        // and each size of the letters takes its place on the GPU.
        let size = (4.0 * wide / self.wide).round() / 4.0;
        let at = self.at(&word.at);
        let line = Rect::from_min_size(
            at - Vec2::new(0.0, size),
            Vec2::new(self.place.width(), 2.0 * size),
        );
        if !word.is_the_end && !line.intersects(self.place) {
            return;
        }
        let family = if bold {
            &self.bold
        } else {
            &FontFamily::Monospace
        };
        let format = TextFormat {
            font_id: FontId::new(size, family.clone()),
            color: colour(of),
            italics: slanted,
            ..TextFormat::default()
        };
        let job = LayoutJob::single_section(word.text.clone(), format);
        let galley = self.painter.layout_job(job);
        let Some(glyph) = galley.rows.first().and_then(|row| row.glyphs.first()) else {
            return;
        };
        let left = if word.is_the_end {
            galley.size().x
        } else {
            0.0
        };
        let at = at - Vec2::new(left, glyph.pos.y);
        self.painter.galley(at, galley, Color32::PLACEHOLDER);
    }
}

/// The line around a rectangle with round corners, closed.
fn around(at: Rect, corner: f32) -> Vec<Pos2> {
    let corner = corner.min(at.size().min_elem() / 2.0);
    let within = at.shrink(corner);
    let mut points = Vec::new();
    let corners = [
        within.left_top(),
        within.right_top(),
        within.right_bottom(),
        within.left_bottom(),
    ];
    for (k, middle) in corners.into_iter().enumerate() {
        // From the left side over the top, and so on around.
        for step in 0..=4 {
            let quarter = std::f32::consts::FRAC_PI_2;
            let angle = quarter * (2.0 + k as f32 + step as f32 / 4.0);
            points.push(middle + corner * Vec2::angled(angle));
        }
    }
    points.push(points[0]);
    points
}
