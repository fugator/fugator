//! A part of an open score that one holds or has chosen: a Key, a Clip, a loop, a marker.

use egui::{CursorIcon, Pos2};
use fugator::graph::Graph;
use fugator::graph::slide::{Goal, Part};

use super::{Brush, Drawn, point};

/// How near to a part one takes it, in points of the window, and how far that is at most on the sheet.
const REACH: f32 = 4.0;
const FARTHEST: f32 = 8.0;

/// A part of the score of the node with this number.
pub(super) type Of = (usize, Part);

/// The part that one takes at this place of the sheet, where it is shown so large.
pub(super) fn part_at(drawn: &Drawn, at: Pos2, scale: f32) -> Option<Of> {
    let near = (REACH / scale).min(FARTHEST);
    let seen = &drawn.layout.seen;
    drawn.graph.part_at(seen, point(at), near.into())
}

/// The track in whose score a new Key comes to stand here, with its node, and as which.
pub(super) fn free_at(drawn: &Drawn, at: Pos2, scale: f32) -> Option<(usize, usize, Goal)> {
    let seen = &drawn.layout.seen;
    drawn.graph.free_at(seen, point(at), fine(scale))
}

/// How much of the sheet a point of the window is, where it is shown so large.
fn fine(scale: f32) -> f64 {
    1.0 / f64::from(scale)
}

/// What the pointer looks like over this part, or with it in the hand.
pub(super) fn cursor(part: Part, is_held: bool) -> CursorIcon {
    match part {
        Part::ClipEnd(..) | Part::LoopBegin(_) | Part::LoopEnd(_) => CursorIcon::ResizeHorizontal,
        _ if is_held => CursorIcon::Grabbing,
        _ => CursorIcon::Grab,
    }
}

/// A part in the hand.
pub(super) struct Slides {
    pub of: Of,
    /// Where on the sheet one has taken it.
    pub from: Pos2,
    /// Where it stands for the hand; none where it has not moved.
    goal: Option<Goal>,
    /// One has let it go, and the graph does not have it there yet.
    pub is_let_go: bool,
}

impl Slides {
    pub fn from(of: Of, from: Pos2) -> Slides {
        let (goal, is_let_go) = (None, false);
        Slides {
            of,
            from,
            goal,
            is_let_go,
        }
    }

    /// The hand is there now, on a sheet that is shown so large.
    pub fn goes_to(&mut self, drawn: &Drawn, at: Pos2, scale: f32) {
        let (seen, way) = (&drawn.layout.seen, (point(self.from), point(at)));
        self.goal = drawn.graph.slides_to(seen, self.of, way, fine(scale));
    }

    /// Where it stands once one lets it go; none where that is where it stood.
    pub fn done(&self, graph: &Graph) -> Option<Goal> {
        let (node, part) = self.of;
        let was = graph.timeline(node)?.stands(part);
        self.goal.filter(|goal| Some(*goal) != was)
    }
}

/// Draws the part that stands out: the one in the hand where one holds it, or else the chosen one.
pub(super) fn draws(drawn: &Drawn, held: Option<&Slides>, chosen: Option<Of>, brush: &Brush) {
    let (of, goal) = match (held, chosen) {
        (Some(held), _) => (held.of, held.goal),
        (None, Some(of)) => (of, None),
        (None, None) => return,
    };
    let marks = drawn.graph.part_held(&drawn.layout.seen, of, goal);
    marks.iter().for_each(|mark| brush.draw(mark, None));
}
