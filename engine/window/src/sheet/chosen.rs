//! The nodes that are chosen, the frame with which one chooses several, and what one does with all of them at once.

use egui::{Pos2, Rect, Stroke, StrokeKind};
use fugator::graph::look::CHOSEN;
use fugator::graph::{self, Faults, Kind};

use super::{Brush, Drawn, Sheet, colour, on_the_sheet, point};

/// Nodes that stand out, with their wires.
pub(super) struct Chosen {
    /// At least one; the one that was chosen last is the last.
    pub nodes: Vec<usize>,
    pub wires: Vec<usize>,
    /// Whether one has pointed at it in the text, where it needs no mark then.
    pub is_pointed: bool,
    /// Whether one has pressed something in an open node, such as a part of a score, so that the node itself is not to go.
    pub is_inside: bool,
}

impl Chosen {
    /// The one that was chosen last.
    pub fn last(&self) -> usize {
        *self.nodes.last().expect("one is chosen")
    }
}

/// A frame that one draws around nodes.
#[derive(Clone, Copy)]
pub(super) struct Frames {
    from: Pos2,
    to: Pos2,
}

impl Frames {
    pub fn from(at: Pos2) -> Frames {
        Frames { from: at, to: at }
    }

    pub fn goes_to(&mut self, at: Pos2) {
        self.to = at;
    }

    /// The nodes that it touches, all of one region: of the one in which it begins, or of the sheet. Where it reaches
    /// nothing there but `main`, it is those in `main`.
    fn nodes(self, drawn: &Drawn) -> Vec<usize> {
        let (graph, boxes) = (&drawn.graph, &drawn.layout.seen.boxes);
        let frame = Rect::from_two_pos(self.from, self.to);
        let touched = |region: Option<usize>| -> Vec<usize> {
            let is_one = |&node: &usize| {
                graph.nodes[node].parent == region
                    && graph.is_one_to_choose(node)
                    && frame.intersects(on_the_sheet(&boxes[node]))
            };
            (0..boxes.len()).filter(is_one).collect()
        };
        // What lies in a region stands behind it in the list.
        let is_there = |&node: &usize| on_the_sheet(&boxes[node]).contains(self.from);
        let region = match (0..boxes.len()).rev().find(is_there) {
            Some(node) if graph.nodes[node].region => Some(node),
            Some(node) => graph.nodes[node].parent,
            None => None,
        };
        let nodes = touched(region);
        let mut all = graph.nodes.iter();
        let main = all.position(|of| of.kind == Kind::Main);
        match main.filter(|_| region.is_none() && nodes.is_empty()) {
            Some(main) => touched(Some(main)),
            None => nodes,
        }
    }

    pub fn draws(self, brush: &Brush) {
        let [from, to] = [self.from, self.to].map(|at| brush.at(&point(at)));
        let frame = Rect::from_two_pos(from, to);
        let line = colour(CHOSEN);
        brush.painter.rect(
            frame,
            0.0,
            line.gamma_multiply(0.1),
            Stroke::new(1.0, line),
            StrokeKind::Inside,
        );
    }
}

impl Drawn {
    pub(super) fn chosen(&self, node: usize) -> Chosen {
        Chosen {
            nodes: vec![node],
            wires: self.graph.wires_of(node),
            is_pointed: false,
            is_inside: false,
        }
    }

    /// This node, on which one has pressed at this place of the sheet.
    pub(super) fn chosen_at(&self, node: usize, at: Pos2) -> Chosen {
        let sign = self.layout.seen.opener(&self.graph, node);
        let is_below = |sign: &graph::Rect| at.y > on_the_sheet(sign).max.y;
        Chosen {
            is_inside: self.graph.nodes[node].is_open && sign.as_ref().is_some_and(is_below),
            ..self.chosen(node)
        }
    }

    /// Several nodes at once; none where there is none.
    pub(super) fn all_chosen(&self, nodes: Vec<usize>) -> Option<Chosen> {
        let wires = nodes.iter().flat_map(|&node| self.graph.wires_of(node));
        let wires = wires.collect();
        let is_one = !nodes.is_empty();
        is_one.then_some(Chosen {
            nodes,
            wires,
            is_pointed: false,
            is_inside: false,
        })
    }

    /// This one is chosen as well, or no longer if it was. Beside a node nothing changes.
    pub(super) fn with(&self, chosen: Chosen, node: Option<usize>) -> Option<Chosen> {
        let Some(node) = node else {
            return Some(chosen);
        };
        let mut nodes = chosen.nodes;
        if chosen.is_pointed {
            // Only the cursor in the text stands there, and nobody has chosen it.
            nodes.clear();
        }
        let before = nodes.len();
        nodes.retain(|&of| of != node);
        if nodes.len() == before {
            nodes.push(node);
        }
        self.all_chosen(nodes)
    }

    /// Those of these nodes that one moves by the head of this one: not what goes along with another one anyway, as it lies
    /// in it or stands in its text. The last is the one that one has taken, or with which that goes along.
    pub(super) fn together(&self, nodes: &[usize], taken: usize) -> Vec<usize> {
        let along = |node: usize| {
            let of = &self.graph.nodes[node];
            of.with.or(of.parent)
        };
        let first = |node: usize| {
            let all = std::iter::successors(Some(node), |&of| along(of));
            all.filter(|of| nodes.contains(of)).last()
        };
        let taken = first(taken).unwrap_or(taken);
        let is_free = |&node: &usize| node != taken && first(node) == Some(node);
        let mut out: Vec<usize> = nodes.iter().copied().filter(is_free).collect();
        out.push(taken);
        out
    }

    /// What there is to say about what is chosen.
    pub(super) fn says_all(&self, of: &Chosen, faults: &Faults) -> String {
        if let [node] = of.nodes[..] {
            return self.says(node, faults);
        }
        let names = of.nodes.iter().map(|&node| {
            let of = &self.graph.nodes[node];
            of.names.first().unwrap_or(&of.title).as_str()
        });
        let names: Vec<&str> = names.filter(|name| !name.is_empty()).collect();
        format!("{} nodes: {}", of.nodes.len(), names.join(", "))
    }
}

impl Sheet {
    /// The nodes that are chosen, if they are to go with the key for it: not where one has chosen something in one of them, or
    /// only pointed at one in the text.
    pub(super) fn goes(&self) -> Option<&[usize]> {
        let Some(Ok(drawn)) = &self.drawn else {
            return None;
        };
        let chosen = self.chosen.as_ref()?;
        let is_one = |&node: &usize| drawn.graph.is_one_to_choose(node);
        let is_ready = drawn.version == self.written.version();
        let is_whole = self.part.is_none() && !chosen.is_inside && !chosen.is_pointed;
        let goes = is_ready && is_whole;
        (goes && chosen.nodes.iter().all(is_one)).then_some(&chosen.nodes)
    }

    /// One has let the frame go: what it touches is chosen with what was before.
    pub(super) fn is_framed(&mut self, frames: Frames) {
        let Some(Ok(drawn)) = &self.drawn else { return };
        let before = self.chosen.take().filter(|of| !of.is_pointed);
        let mut nodes = before.map_or(Vec::new(), |of| of.nodes);
        nodes.retain(|&node| drawn.graph.is_one_to_choose(node));
        for node in frames.nodes(drawn) {
            if !nodes.contains(&node) {
                nodes.push(node);
            }
        }
        (self.chosen, self.part) = (drawn.all_chosen(nodes), None);
        self.is_unheard = Some(true);
    }

    /// Takes what is chosen out of the text: the part of a score, or else the nodes, through which goes on what comes in
    /// where one wants it.
    pub(super) fn deletes(&mut self, goes_on: bool) {
        if self.part.is_some() {
            return self.takes_out();
        }
        let (Some(nodes), Some(Ok(drawn))) = (self.goes(), &self.drawn) else {
            return;
        };
        let change = drawn.graph.delete(drawn.project.written(), nodes, goes_on);
        let stays = self.beside(drawn, nodes);
        self.changes(change, stays);
    }

    /// The node that stays, and of those the one that one sees nearest to the middle.
    pub(super) fn beside(&self, drawn: &Drawn, gone: &[usize]) -> Option<usize> {
        let (view, place) = (self.view?, self.place?);
        let middle = ((place.size() / 2.0 - view.at) / view.scale).to_pos2();
        let nodes = &drawn.graph.nodes;
        let goes = |node: usize| {
            let mut around = std::iter::successors(Some(node), |&of| nodes[of].parent);
            around.any(|of| gone.contains(&of))
        };
        let stay = (0..nodes.len()).filter(|&node| !goes(node) && !nodes[node].region);
        let far = |node: usize| {
            on_the_sheet(&drawn.layout.seen.boxes[node])
                .center()
                .distance_sq(middle)
        };
        stay.min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }
}
