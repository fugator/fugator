//! What of a graph lies under a hand: the ends of the wires, so that one can take one there, and where
//! one can let go of it.
//!
//! A pin at the edge of a region is the end of a wire outside and the beginning of one inside, or the other
//! way round. Which of the two one takes follows from the side of the edge at which one takes it.

use super::layout::Rect;
use super::offers::Spot;
use super::{End, Graph, Layout, Point};

/// The loose end of a wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loose {
    /// The other end, which stays where it is.
    pub at: End,
    /// The wire that one has taken off, by its number; none for a new one.
    pub off: Option<usize>,
}

impl Layout {
    /// Where the pin of an end lies; none for a value in the text, and for the input that a node would get where it
    /// takes more.
    pub fn pin(&self, end: End) -> Option<Point> {
        match end {
            End::Input(node, k) => self.pins[node].get(k).copied().flatten(),
            End::Output(node) => self.outputs[node],
        }
    }

    /// Where what stands at an input lies, with its pin.
    pub fn slot(&self, node: usize, k: usize) -> Option<Rect> {
        let slot = (*self.faces[node].slots.get(k)?)?;
        let at = self.boxes[node];
        let (x, y) = (at.x + slot.x, at.y + slot.y);
        Some(Rect { x, y, ..slot })
    }

    /// The ends whose pins lie this near to a point, the nearest first.
    fn pins_at(&self, at: Point, near: f64) -> Vec<End> {
        let far = |pin: &Point| (pin.x - at.x).hypot(pin.y - at.y);
        let inputs = self.pins.iter().enumerate().flat_map(|(node, pins)| {
            let pins = pins.iter().enumerate();
            pins.filter_map(move |(k, pin)| Some((End::Input(node, k), (*pin)?)))
        });
        let outputs = self.outputs.iter().enumerate();
        let outputs = outputs.filter_map(|(node, pin)| Some((End::Output(node), (*pin)?)));
        let pins = inputs.chain(outputs).map(|(end, pin)| (far(&pin), end));
        let mut pins: Vec<(f64, End)> = pins.filter(|(far, _)| *far <= near).collect();
        pins.sort_by(|a, b| a.0.total_cmp(&b.0));
        pins.into_iter().map(|(_, end)| end).collect()
    }
}

impl Graph {
    /// What one takes at a point of the sheet where the pins reach this far: the wire that comes in there, or else
    /// the loose end of a new one.
    pub fn loose_at(&self, layout: &Layout, at: Point, near: f64) -> Option<Loose> {
        let pins = layout.pins_at(at, near).into_iter();
        let mut loose = pins.filter_map(|end| {
            let edge = layout.pin(end)?.y;
            let (End::Input(node, _) | End::Output(node)) = end;
            // Above the edge of a region lies the end that a pin is there for what comes from above.
            let comes_in = !self.nodes[node].region || at.y <= edge || !self.begins(end);
            if let Some(off) = self.wire_into(end).filter(|_| comes_in) {
                let at = self.wires[off].from;
                let off = Some(off);
                return Some(Loose { at, off });
            }
            let off = None;
            self.takes_a_wire(end).then_some(Loose { at: end, off })
        });
        loose.next()
    }

    /// The wire that there is once one lets go of a loose end at a point of the sheet, by where it begins and where it
    /// ends; none where it can go in nowhere there. It goes in at a pin that lies near, at what stands under the hand,
    /// or anywhere on a node where that is open.
    pub fn wire_at(
        &self,
        layout: &Layout,
        loose: &Loose,
        at: Point,
        near: f64,
    ) -> Option<(End, End)> {
        let fits = |end: End| {
            let wire = self.wired(loose.at, end)?;
            // What one has taken off goes on to come from where it came.
            (loose.off.is_none() || wire.0 == loose.at).then_some(wire)
        };
        let mut pins = layout.pins_at(at, near).into_iter();
        if let Some(wire) = pins.find_map(fits) {
            return Some(wire);
        }
        // What lies in a region stands behind it in the list, and of a region only its words count.
        let is_there = |&node: &usize| layout.head(self, node).holds(at);
        let node = (0..self.nodes.len()).rev().find(is_there)?;
        let holds = |k: &usize| layout.slot(node, *k).is_some_and(|slot| slot.holds(at));
        let slot = (0..self.nodes[node].inputs.len()).find(holds);
        let slot = slot.map(|k| End::Input(node, k));
        let ends = [slot, self.open_input(node), Some(End::Output(node))];
        ends.into_iter().flatten().find_map(fits)
    }

    /// The region on whose ground a point of the sheet lies, beside all nodes in it.
    pub fn ground_at(&self, layout: &Layout, at: Point) -> Option<usize> {
        // What lies in a region stands behind it in the list.
        let is_there = |&node: &usize| layout.boxes[node].holds(at);
        let node = (0..self.nodes.len()).rev().find(is_there)?;
        let is_its_ground = self.nodes[node].region && !layout.head(self, node).holds(at);
        is_its_ground.then_some(node)
    }

    /// Where the new node goes to which a loose end leads that is let go of on this ground: it gets what comes from
    /// there, or gives what is wanted there.
    pub fn spot_for(&self, layout: &Layout, end: End, at: Point) -> Option<Spot> {
        let region = self.ground_at(layout, at)?;
        // The pin of a region begins a wire inside, and one outside ends there; its output the other way round.
        let begins = match end {
            End::Input(node, _) => self.begins(end) && self.is_in(region, node),
            End::Output(node) => !self.nodes[node].region || !self.is_in(region, node),
        };
        Some(match begins {
            true => Spot::Behind(end, region),
            false => Spot::Before(end),
        })
    }

    /// Whether this region is that one, or lies in it.
    fn is_in(&self, region: usize, other: usize) -> bool {
        std::iter::successors(Some(region), |&of| self.nodes[of].parent).any(|of| of == other)
    }
}
