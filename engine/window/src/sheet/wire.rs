//! A wire whose loose end one holds.

use egui::{Pos2, Stroke, StrokeKind};
use fugator::graph::look::{CHOSEN, Colour, THICK};
use fugator::graph::offers::Spot;
use fugator::graph::{End, Graph, Loose};

use super::{Brush, Drawn, colour, on_the_sheet, point};

/// How near to a pin one takes it, in points of the window, and how near at least and at most, on the sheet.
const REACH: f32 = 8.0;
const NEAREST: f32 = 5.0;
const FARTHEST: f32 = 10.0;

/// The colour of a wire that would go in nowhere where one holds it.
const NOWHERE: Colour = Colour(0xc4, 0xc9, 0xd1);

/// How near a pin has to be on the sheet, where it is shown so large.
pub(super) fn reach(scale: f32) -> f64 {
    (REACH / scale).clamp(NEAREST, FARTHEST).into()
}

/// A wire in the hand.
pub(super) struct Drags {
    pub loose: Loose,
    /// Where on the sheet the hand is.
    pub at: Pos2,
    /// The wire there is once one lets it go here; none where it goes in nowhere.
    goes: Option<(End, End)>,
    /// The hand has left the area of the graph, where nobody sees what lies there.
    is_outside: bool,
    /// One has let it go, and it waits for the graph of the gesture before.
    pub is_let_go: bool,
}

/// What one has done with a wire once one has let it go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Done {
    /// It goes from here to there from now on.
    New(End, End),
    /// It goes in there, and not here any more.
    Moved(End, End),
    /// It does not go in here any more.
    Off(End),
}

impl Drags {
    /// The wire that one takes at this place of the sheet.
    pub fn from(drawn: &Drawn, at: Pos2, near: f64) -> Option<Drags> {
        let seen = &drawn.layout.seen;
        let loose = drawn.graph.loose_at(seen, point(at), near)?;
        Some(Drags {
            loose,
            at,
            goes: None,
            is_outside: false,
            is_let_go: false,
        })
    }

    /// The same wire in the graph after a gesture, in which the nodes have these numbers; none where one of its ends is
    /// gone, or could be another one: a node that has got or lost an input counts them in another way.
    pub fn follows(
        self,
        before: &Graph,
        after: &Graph,
        same: impl Fn(usize) -> Option<usize>,
    ) -> Option<Drags> {
        fn names(graph: &Graph, node: usize) -> Vec<Option<&str>> {
            let inputs = graph.nodes[node].inputs.iter();
            inputs.map(|input| input.name.as_deref()).collect()
        }
        let end = |end| match end {
            End::Input(old, k) => {
                let node = same(old)?;
                let is_the_same = names(before, old) == names(after, node);
                is_the_same.then_some(End::Input(node, k))
            }
            End::Output(node) => same(node).map(End::Output),
        };
        let off = match self.loose.off {
            Some(k) => {
                let to = end(before.wires[k].to)?;
                Some(after.wires.iter().position(|of| of.to == to)?)
            }
            None => None,
        };
        let goes = match self.goes {
            Some((from, to)) => Some((end(from)?, end(to)?)),
            None => None,
        };
        let at = end(self.loose.at)?;
        let loose = Loose { at, off };
        Some(Drags {
            loose,
            goes,
            ..self
        })
    }

    pub fn goes_to(&mut self, drawn: &Drawn, at: Pos2, near: f64) {
        (self.at, self.is_outside) = (at, false);
        let seen = &drawn.layout.seen;
        self.goes = drawn.graph.wire_at(seen, &self.loose, point(at), near);
    }

    /// The hand is there, outside of the area of the graph: whoever lets go there leaves all as it was.
    pub fn leaves(&mut self, at: Pos2) {
        (self.at, self.goes, self.is_outside) = (at, None, true);
    }

    /// Whether it goes in where one holds it.
    pub fn fits(&self) -> bool {
        self.goes.is_some()
    }

    /// What there is to do when one lets it go; nothing where it goes back in, or was none.
    pub fn done(&self, drawn: &Drawn) -> Option<Done> {
        let off = self.loose.off.map(|k| drawn.graph.wires[k].to);
        match (off, self.goes) {
            _ if self.is_outside => None,
            (None, goes) => goes.map(|(from, to)| Done::New(from, to)),
            (Some(off), Some((_, to))) => (off != to).then_some(Done::Moved(off, to)),
            (Some(off), None) => Some(Done::Off(off)),
        }
    }

    /// Where a new node goes that one takes for a new wire, where the hand is over free ground.
    pub fn spot(&self, drawn: &Drawn) -> Option<Spot> {
        let seen = &drawn.layout.seen;
        let is_new = self.loose.off.is_none() && !self.is_outside;
        let spot = || drawn.graph.spot_for(seen, self.loose.at, point(self.at));
        is_new.then(spot)?
    }

    pub(super) fn draws(&self, drawn: &Drawn, brush: &Brush) {
        let seen = &drawn.layout.seen;
        let Some(from) = seen.pin(self.loose.at) else {
            return;
        };
        let colour = colour(match self.fits() {
            true => CHOSEN,
            false => NOWHERE,
        });
        let stroke = Stroke::new((brush.view.scale * THICK as f32).max(1.5), colour);
        let mut to = self.at;
        if let Some((a, b)) = self.goes {
            let end = if a == self.loose.at { b } else { a };
            let (End::Input(node, _) | End::Output(node)) = end;
            let slot = match end {
                End::Input(node, k) => seen.slot(node, k),
                End::Output(_) => None,
            };
            if let Some(pin) = seen.pin(end) {
                to = Pos2::new(pin.x as f32, pin.y as f32);
                let radius = brush.view.scale.max(0.5) * 6.0;
                brush.painter.circle_stroke(brush.at(&pin), radius, stroke);
            } else {
                // What goes in where no pin is lies over what stands there now, or over the whole node.
                let at = slot.unwrap_or(seen.boxes[node]);
                to = on_the_sheet(&at).center_top();
                let kind = StrokeKind::Outside;
                (brush.painter).rect_stroke(brush.rect(&at), 3.0, stroke, kind);
            }
        }
        let (from, to) = (brush.at(&from), brush.at(&point(to)));
        let middle = (from.y + to.y) / 2.0;
        let curve = egui::epaint::CubicBezierShape::from_points_stroke(
            [from, Pos2::new(from.x, middle), Pos2::new(to.x, middle), to],
            false,
            egui::Color32::TRANSPARENT,
            stroke,
        );
        brush.painter.add(curve);
    }
}
