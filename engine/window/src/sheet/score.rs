//! A part of an open score that one holds or has chosen: a Key, a Clip, a loop, a marker, a track; and what one puts there.

use egui::{CursorIcon, Pos2};
use fugator::graph::Graph;
use fugator::graph::put::New;
use fugator::graph::slide::{Goal, Part};
use fugator::graph::timeline::Stretch;
use fugator::play::Head;

use super::{Brush, Drawn, point};

/// How near to a part one takes it, in points of the window, and how far that is at most on the sheet.
const REACH: f32 = 4.0;
const FARTHEST: f32 = 8.0;

/// Why two clicks on a Key change nothing.
pub(super) const NO_WAY: &str =
    "no way leads to the first Key of a track, and a value that jumps has no curve";

/// Why two clicks on a Clip put none there.
pub(super) const NO_ROOM: &str = "a Clip that has an end of its own lies here";

/// A part of the score of the node with this number.
pub(super) type Of = (usize, Part);

/// The part that one takes at this place of the sheet, where it is shown so large.
pub(super) fn part_at(drawn: &Drawn, at: Pos2, scale: f32) -> Option<Of> {
    let near = (REACH / scale).min(FARTHEST);
    let seen = &drawn.layout.seen;
    drawn.graph.part_at(seen, point(at), near.into())
}

/// What is chosen with a click at this place of the sheet.
pub(super) fn chosen_at(drawn: &Drawn, at: Pos2, scale: f32) -> Option<Of> {
    let (node, part) = part_at(drawn, at, scale)?;
    Some((node, drawn.graph.timeline(node)?.chosen(part)))
}

/// Whether a Clip lies at this part that goes on until the next one comes: from there on another one can stand.
pub(super) fn goes_on(drawn: &Drawn, (node, part): Of) -> Option<bool> {
    let Part::Clip(track, k) = part else {
        return None;
    };
    let clip = drawn
        .graph
        .timeline(node)?
        .tracks
        .get(track)?
        .clips
        .get(k)?;
    Some(!clip.has_an_end)
}

/// The part that a hand can move from this place, as `part_at`.
pub(super) fn movable_at(drawn: &Drawn, at: Pos2, scale: f32) -> Option<Of> {
    let has_a_time = |(node, part): &Of| {
        let timeline = drawn.graph.timeline(*node);
        timeline.is_some_and(|of| of.stands(*part).is_some())
    };
    part_at(drawn, at, scale).filter(has_a_time)
}

/// What two clicks put into a score here, with its node.
pub(super) fn free_at(drawn: &Drawn, at: Pos2, sight: Sight) -> Option<(usize, New)> {
    let seen = &drawn.layout.seen;
    drawn.graph.free_at(seen, point(at), sight)
}

/// Whether one sees a score in which something can snap.
pub(super) fn is_open(drawn: &Drawn) -> bool {
    let is_open = |node: usize| drawn.layout.seen.score(node).is_some();
    (0..drawn.graph.nodes.len()).any(is_open)
}

/// The node in whose score a click here puts a new track.
pub(super) fn adds_at(drawn: &Drawn, at: Pos2) -> Option<usize> {
    drawn.graph.adds_at(&drawn.layout.seen, point(at))
}

/// The node on whose scale this place is, from where one draws a loop.
pub(super) fn scale_at(drawn: &Drawn, at: Pos2) -> Option<usize> {
    drawn.graph.scale_at(&drawn.layout.seen, point(at))
}

/// How much of the sheet a point of the window is, and the playheads to which a part in the hand snaps; none where it snaps
/// to nothing at all.
pub(super) type Sight<'a> = (f64, Option<&'a [Head]>);

/// How much of the sheet a point of the window is, where it is shown so large.
pub(super) fn fine(scale: f32) -> f64 {
    1.0 / f64::from(scale)
}

/// What the pointer looks like over this part, or with it in the hand.
pub(super) fn cursor(part: Part, is_held: bool) -> CursorIcon {
    match part {
        Part::ClipBegin(..) | Part::ClipEnd(..) | Part::LoopBegin(_) | Part::LoopEnd(_) => {
            CursorIcon::ResizeHorizontal
        }
        Part::FadeIn(..) => CursorIcon::ResizeNeSw,
        Part::FadeOut(..) => CursorIcon::ResizeNwSe,
        Part::Track(_) => CursorIcon::Default,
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

    /// The hand is there now.
    pub fn goes_to(&mut self, drawn: &Drawn, at: Pos2, sight: Sight) {
        let (seen, way) = (&drawn.layout.seen, (point(self.from), point(at)));
        self.goal = drawn.graph.slides_to(seen, self.of, way, sight);
    }

    /// Where it stands once one lets it go; none where that is where it stood.
    pub fn done(&self, graph: &Graph) -> Option<Goal> {
        let (node, part) = self.of;
        let was = graph.timeline(node)?.stands(part);
        self.goal.filter(|goal| Some(*goal) != was)
    }
}

/// A loop that one draws along the scale of a score.
pub(super) struct Spans {
    pub node: usize,
    /// Where on the sheet one has begun.
    from: Pos2,
    /// What it is by now; none where there is no room for it.
    pub is: Option<Stretch>,
}

impl Spans {
    pub fn from(node: usize, from: Pos2) -> Spans {
        let is = None;
        Spans { node, from, is }
    }

    /// The hand is there now.
    pub fn goes_to(&mut self, drawn: &Drawn, at: Pos2, sight: Sight) {
        let (seen, way) = (&drawn.layout.seen, (point(self.from), point(at)));
        self.is = drawn.graph.spans(seen, self.node, way, sight);
    }

    pub fn draws(&self, drawn: &Drawn, heads: &[Head], brush: &Brush) {
        let seen = &drawn.layout.seen;
        let marks = self.is.iter();
        let marks = marks.flat_map(|of| drawn.graph.span_held(seen, self.node, of.clone(), heads));
        marks.for_each(|mark| brush.draw(&mark, None));
    }
}

/// Draws the part that stands out: the one in the hand where one holds it, or else the chosen one.
/// These playheads stand still.
pub(super) fn draws(
    drawn: &Drawn,
    (held, chosen): (Option<&Slides>, Option<Of>),
    heads: &[Head],
    brush: &Brush,
) {
    let (of, goal) = match (held, chosen) {
        (Some(held), _) => (held.of, held.goal),
        (None, Some(of)) => (of, None),
        (None, None) => return,
    };
    let marks = drawn.graph.part_held(&drawn.layout.seen, of, goal, heads);
    marks.iter().for_each(|mark| brush.draw(mark, None));
}
