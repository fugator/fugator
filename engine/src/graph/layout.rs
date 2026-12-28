//! Where each node lies, and which way each wire takes.
//!
//! The graph flows from top to bottom. Each region is laid out by itself, the inner ones first, so
//! that a region is one box in the region around it. In a region the boxes lie in rows: a box lies
//! in a row below each box that gives it a value, and as close to what takes its own as it can. A
//! wire over several rows gets a place of its own in each of them, so it runs over no box. The order
//! in a row is the one that lets few wires cross; where that leaves a choice, it is that of the
//! text. A wire that leads back up, as one through `prev` does, runs beside the rows, at the right.
//!
//! Only sums, differences, products and quotients are taken here, so the same text gives the same
//! places on every machine.

use std::collections::HashMap;

use super::diagram::Diagram;
use super::face::{self, Face, Shown};
use super::places::{By, Places, Spot};
use super::room;
use super::score::Score;
use super::settle::Lot;
use super::ways::Ways;
use super::{Carries, End, Entry, Graph, Kind, Node, Wire};

/// How often the rows are put in order, and how often the boxes are moved to and fro.
const ORDERINGS: usize = 12;
const MOVES: usize = 24;
/// How many of the moves at the end go around the long wires, which stay where they are then.
const STRAIGHTENINGS: usize = 6;
/// How often what no wire joins is moved together at most.
const TOGETHER: usize = 8;
/// The weight of a place that stays.
const STAYS: f64 = 1e6;

/// Between two boxes of a row, between a box and a wire, and between two wires.
const BESIDE: f64 = 22.0;
const WIRE_BESIDE: f64 = 12.0;
/// Between two rows.
const BETWEEN: f64 = 30.0;
/// Between two wires that lead back.
const LANE: f64 = 9.0;
/// From the edge of a region to what lies in it.
const WITHIN: f64 = 12.0;
/// How high the names of the inputs of a region stand.
const CAPTIONS: f64 = 15.0;
/// From the left end of the name of an input to its point.
const PIN: f64 = 5.0;
/// Between the forms of the sheet, and how wide it gets where no form is wider.
const SHEET: f64 = 28.0;
const SHEET_WIDE: f64 = 1000.0;
/// Between two forms that are no program.
const CARDS: f64 = 10.0;

/// A place on the sheet, to the right and down from its upper left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Where a box lies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub(super) fn corner(&self) -> Point {
        let &Rect { x, y, .. } = self;
        Point { x, y }
    }

    pub(super) fn right(&self) -> f64 {
        self.x + self.width
    }

    pub(super) fn bottom(&self) -> f64 {
        self.y + self.height
    }

    pub(super) fn holds(&self, at: Point) -> bool {
        self.x <= at.x && at.x <= self.right() && self.y <= at.y && at.y <= self.bottom()
    }
}

/// The way of a wire.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    /// The points it goes through. Between two of them it runs straight down, or swings over.
    pub points: Vec<Point>,
    /// Whether it leads back up, with corners.
    pub back: bool,
}

/// Where everything of a graph lies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub width: f64,
    pub height: f64,
    /// For each node its box.
    pub boxes: Vec<Rect>,
    /// For each node its inputs on the upper edge; none for a value in the text.
    pub pins: Vec<Vec<Option<Point>>>,
    /// For each node its output on the lower edge; none where it gives nothing.
    pub outputs: Vec<Option<Point>>,
    /// For each wire its way.
    pub paths: Vec<Path>,
    /// For each node its words.
    pub(super) faces: Vec<Face>,
    /// For each region of which one node has a place the point from which their places are counted, and at last that
    /// of the sheet.
    points: Vec<Option<Point>>,
}

/// What lies in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Of {
    /// The words of the region over its inside, where wires come in at them.
    Face,
    /// An input of the region that has a name inside.
    Pin(usize),
    Child(usize),
    /// The output of the region.
    Output,
    /// A wire on its way over this row.
    Bend,
}

#[derive(Clone, Debug)]
struct Item {
    of: Of,
    width: f64,
    height: f64,
    /// Whether something comes in from the rows above.
    fed: bool,
    /// Whether it stands beside others of its kind in the order of the text, as branches do.
    in_order: bool,
}

/// A wire between two items, with the places of its ends from their left edges.
#[derive(Clone, Copy, Debug)]
struct Edge {
    wire: usize,
    from: usize,
    from_x: f64,
    to: usize,
    to_x: f64,
    back: bool,
}

/// A piece of a wire from a row to the next.
#[derive(Clone, Copy, Debug)]
struct Piece {
    from: usize,
    from_x: f64,
    to: usize,
    to_x: f64,
    weight: f64,
}

/// The inside of a region, from its own upper left corner.
#[derive(Default)]
struct Inside {
    width: f64,
    height: f64,
    children: Vec<(usize, Point)>,
    /// Each input that has a name inside, with its place from the left.
    pins: Vec<(usize, f64)>,
    output: Option<f64>,
    paths: Vec<(usize, Path)>,
    /// The point from which the places in it are counted, if it has some.
    point: Option<Point>,
}

/// What is known of a box from outside.
#[derive(Clone, Debug, Default)]
struct Box {
    width: f64,
    height: f64,
    pins: Vec<Option<f64>>,
    output: f64,
    /// Where the inside of a region begins.
    inside: Point,
}

impl Layout {
    /// Lays out a graph of which nobody has put anything anywhere.
    pub fn of(graph: &Graph) -> Layout {
        Layout::with(graph, &Places::default())
    }

    /// Lays out a graph whose nodes lie where these places say it, as far as they have one.
    pub fn with(graph: &Graph, places: &Places) -> Layout {
        Layout::by(graph, &places.spots(graph), None)
    }

    /// Lays out a graph of which some nodes are open as in this layout, in which none is: where one has grown the others
    /// make room, and so do those beside the region in which it lies.
    pub(super) fn opened(graph: &Graph, closed: &Layout) -> Layout {
        let nodes = &graph.nodes;
        let mut grows = vec![false; nodes.len()];
        for k in (0..nodes.len()).filter(|&k| nodes[k].is_open) {
            let around = std::iter::successors(nodes[k].parent, |&k| nodes[k].parent);
            around.for_each(|region| grows[region] = true);
        }
        let spots = (0..nodes.len()).map(|k| {
            let region = nodes[k].parent;
            if !region.is_none_or(|of| grows[of]) && closed.point_of(region).is_none() {
                return None;
            }
            let from = match nodes[k].with {
                Some(other) => closed.boxes[other].corner(),
                None => room::point(closed, region),
            };
            let at = closed.boxes[k].corner();
            let at = Point {
                x: at.x - from.x,
                y: at.y - from.y,
            };
            let by = By::Itself;
            Some(Spot { at, by })
        });
        Layout::by(graph, &spots.collect::<Vec<_>>(), Some(closed))
    }

    fn by(graph: &Graph, spots: &[Option<Spot>], closed: Option<&Layout>) -> Layout {
        let count = graph.nodes.len();
        let faces: Vec<Face> = graph.nodes.iter().map(face::of).collect();
        let mut wires: Vec<Vec<usize>> = vec![Vec::new(); count];
        for (k, wire) in graph.wires.iter().enumerate() {
            // A wire on the sheet there is none: `main` holds what stands there.
            if let Some(region) = graph.region_of(wire) {
                wires[region].push(k);
            }
        }
        let mut boxes: Vec<Box> = vec![Box::default(); count];
        let mut insides: Vec<Option<Inside>> = (0..count).map(|_| None).collect();
        // What lies in a region has a higher number than the region.
        for node in (0..count).rev() {
            let face = &faces[node];
            if !graph.nodes[node].region {
                let pins: Vec<f64> = face.pins.iter().flatten().copied().collect();
                boxes[node] = Box {
                    width: face.width,
                    height: face.height,
                    output: match pins.as_slice() {
                        &[pin] => pin,
                        _ => face.width / 2.0,
                    },
                    pins: face.pins.clone(),
                    inside: Point::default(),
                };
                continue;
            }
            let inside =
                Inside::arranged(graph, node, &wires[node], (&boxes, face), (spots, closed));
            let inside =
                inside.unwrap_or_else(|| Inside::of(graph, node, &wires[node], &boxes, face));
            let width = face.width.max(inside.width + 2.0 * WITHIN);
            // Where wires come in at the words, the inside keeps to the left as they do, and so do places.
            let x = match face.pinned > 0.0 || inside.point.is_some() {
                true => WITHIN,
                false => (width - inside.width) / 2.0,
            };
            let mut pins = face.pins.clone();
            for &(k, at) in &inside.pins {
                pins[k] = Some(x + at);
            }
            boxes[node] = Box {
                width,
                height: face.height + inside.height,
                pins,
                output: inside.output.map_or(width / 2.0, |at| x + at),
                inside: Point { x, y: face.height },
            };
            insides[node] = Some(inside);
        }
        let mut out = Layout {
            boxes: vec![Rect::default(); count],
            pins: vec![Vec::new(); count],
            outputs: vec![None; count],
            paths: vec![Path::default(); graph.wires.len()],
            points: vec![None; count + 1],
            ..Layout::default()
        };
        out.on_the_sheet(graph, &boxes);
        out.arrange_the_sheet(graph, spots, closed);
        for node in 0..count {
            let (of, at) = (&boxes[node], out.boxes[node]);
            let pins = of.pins.iter();
            let on_the_edge = |x: &f64| Point {
                x: at.x + x,
                y: at.y,
            };
            out.pins[node] = pins.map(|x| x.as_ref().map(on_the_edge)).collect();
            out.outputs[node] = graph.nodes[node].gives.then_some(Point {
                x: at.x + of.output,
                y: at.y + of.height,
            });
            let Some(inside) = insides[node].take() else {
                continue;
            };
            let (x, y) = (at.x + of.inside.x, at.y + of.inside.y);
            out.points[node] = inside.point.map(|point| Point {
                x: x + point.x,
                y: y + point.y,
            });
            for (child, place) in inside.children {
                out.boxes[child] = Rect {
                    x: x + place.x,
                    y: y + place.y,
                    width: boxes[child].width,
                    height: boxes[child].height,
                };
            }
            for (wire, mut path) in inside.paths {
                for point in &mut path.points {
                    point.x += x;
                    point.y += y;
                }
                out.paths[wire] = path;
            }
        }
        out.faces = faces;
        out
    }

    /// Puts the forms of the sheet beside one another in the order of the text, and below where they
    /// find no room.
    fn on_the_sheet(&mut self, graph: &Graph, boxes: &[Box]) {
        let tops = (0..boxes.len()).filter(|&k| graph.nodes[k].parent.is_none());
        let widest = tops.clone().map(|k| boxes[k].width).fold(0.0, f64::max);
        let room = widest.max(SHEET_WIDE);
        let (mut x, mut y, mut high): (f64, f64, f64) = (0.0, 0.0, 0.0);
        let mut last = Kind::Card;
        for k in tops {
            let Box { width, height, .. } = boxes[k];
            let kind = graph.nodes[k].kind;
            let is_a_card = kind == Kind::Card;
            let before = std::mem::replace(&mut last, kind);
            let changes =
                [kind, before].contains(&Kind::Divider) || is_a_card != (before == Kind::Card);
            if x > 0.0 && (changes || x + width > room) {
                let below = if is_a_card && !changes { CARDS } else { SHEET };
                (x, y, high) = (0.0, y + high + below, 0.0);
            }
            self.boxes[k] = Rect {
                x: SHEET + x,
                y: SHEET + y,
                width,
                height,
            };
            x += width + if is_a_card { CARDS } else { SHEET };
            high = high.max(height);
            self.width = self.width.max(x + SHEET);
            self.height = y + high + 2.0 * SHEET;
        }
    }

    /// Puts the forms of the sheet where they have their places, if one of them has one.
    fn arrange_the_sheet(
        &mut self,
        graph: &Graph,
        spots: &[Option<Spot>],
        closed: Option<&Layout>,
    ) {
        let tops = (0..self.boxes.len()).filter(|&k| graph.nodes[k].parent.is_none());
        let tops: Vec<usize> = tops.collect();
        let corners: Vec<Point> = tops.iter().map(|&k| self.boxes[k].corner()).collect();
        let lot = Lot {
            nodes: tops
                .iter()
                .map(|&k| (k, [self.boxes[k].width, self.boxes[k].height]))
                .collect(),
            closed: closed.map(|of| of.sizes(&tops)),
            with: vec![None; tops.len()],
            spots: tops.iter().map(|&k| spots[k]).collect(),
            links: Vec::new(),
            apart: [SHEET; 2],
            by_itself: &|| corners.clone(),
        };
        if !lot.is_arranged() {
            return;
        }
        let mut boxes = lot.settled();
        let first = to_the_corner(&mut boxes);
        for (k, at) in tops.into_iter().zip(boxes) {
            self.boxes[k] = Rect {
                x: SHEET + at.x,
                y: SHEET + at.y,
                ..at
            };
        }
        let rights = self.boxes.iter().map(Rect::right);
        let bottoms = self.boxes.iter().map(Rect::bottom);
        self.width = rights.fold(0.0, f64::max) + SHEET;
        self.height = bottoms.fold(0.0, f64::max) + SHEET;
        *self.points.last_mut().expect("that of the sheet") = Some(Point {
            x: SHEET - first.x,
            y: SHEET - first.y,
        });
    }

    /// How wide and high each of these nodes is.
    fn sizes(&self, nodes: &[usize]) -> Vec<[f64; 2]> {
        let boxes = nodes.iter().map(|&k| self.boxes[k]);
        boxes.map(|of| [of.width, of.height]).collect()
    }

    /// The point from which the places in a region are counted, or on the sheet; none where nothing in it has one.
    pub(super) fn point_of(&self, region: Option<usize>) -> Option<Point> {
        match region {
            Some(region) => self.points[region],
            None => *self.points.last()?,
        }
    }

    /// The places in a region, or on the sheet, are counted from this point.
    pub(super) fn counts_from(&mut self, region: Option<usize>, point: Point) {
        let k = region.unwrap_or(self.boxes.len());
        self.points[k] = Some(point);
    }

    /// What is seen in a node that is open, with the place of its upper left corner.
    pub(super) fn shown(&self, node: usize) -> Option<(Point, &Shown)> {
        let (Point { x, y }, shown) = self.faces[node].shown.as_ref()?;
        let at = self.boxes[node];
        let (x, y) = (at.x + x, at.y + y);
        Some((Point { x, y }, shown))
    }

    /// The row in which a `states` says what it holds, and how many characters that has.
    pub(super) fn row_for_a_state(&self, node: usize) -> Option<(Point, usize)> {
        let (Point { x, y }, longest) = self.faces[node].row_for_a_state()?;
        let at = self.boxes[node];
        let (x, y) = (at.x + x, at.y + y);
        Some((Point { x, y }, longest))
    }

    /// The diagram of a `states` that is open.
    pub fn diagram(&self, node: usize) -> Option<(Point, &Diagram)> {
        match self.shown(node)? {
            (at, Shown::States(diagram)) => Some((at, diagram)),
            _ => None,
        }
    }

    /// The score of a `Timeline` that is open.
    pub fn score(&self, node: usize) -> Option<(Point, &Score)> {
        match self.shown(node)? {
            (at, Shown::Timeline(score)) => Some((at, score)),
            _ => None,
        }
    }

    /// Where one opens a node that has a diagram in it, and closes it again.
    pub fn opener(&self, graph: &Graph, node: usize) -> Option<Rect> {
        let at = self.boxes[node];
        graph.nodes[node].opens.is_some().then_some(Rect {
            x: at.right() - face::OPENER - 4.0,
            y: at.y + 4.0,
            width: face::OPENER,
            height: face::OPENER,
        })
    }

    /// Where one takes a node to move it: all of it, but of a region only its words above what lies in it.
    pub fn head(&self, graph: &Graph, node: usize) -> Rect {
        let at = self.boxes[node];
        match graph.nodes[node].region {
            true => Rect {
                height: self.faces[node].height,
                ..at
            },
            false => at,
        }
    }

    /// The same, but this node lies that far away from where it lay, with what lies with it and all that is in it.
    /// Its wires follow; everything else stays, also the edge of the region around it.
    pub fn moved(&self, graph: &Graph, node: usize, by: Point) -> Layout {
        let mut out = self.clone();
        let mut goes = vec![false; graph.nodes.len()];
        goes[node] = true;
        // What lies with another one may stand before it.
        for k in 0..goes.len() {
            let mut at = k;
            while let Some(with) = graph.nodes[at].with.filter(|_| !goes[at]) {
                at = with;
            }
            goes[k] = goes[at];
        }
        let region = graph.nodes[node].parent;
        let beside: Vec<usize> = (0..goes.len())
            .filter(|&k| graph.nodes[k].parent == region)
            .collect();
        // What lies in a region stands behind it.
        for k in 0..goes.len() {
            goes[k] |= graph.nodes[k].parent.is_some_and(|parent| goes[parent]);
        }
        let go = |at: &mut Point| (at.x, at.y) = (at.x + by.x, at.y + by.y);
        for k in (0..goes.len()).filter(|&k| goes[k]) {
            (out.boxes[k].x, out.boxes[k].y) = (out.boxes[k].x + by.x, out.boxes[k].y + by.y);
            out.pins[k].iter_mut().flatten().for_each(go);
            out.outputs[k].iter_mut().for_each(go);
            // What lies in it stays where it is in it, and so do the places there.
            out.points[k].iter_mut().for_each(go);
        }
        let mut ways = Ways::new(
            beside.iter().map(|&k| out.boxes[k]).collect(),
            f64::NEG_INFINITY,
        );
        for (k, wire) in graph.wires.iter().enumerate() {
            let Some(around) = graph.region_of(wire) else {
                continue;
            };
            if goes[around] {
                out.paths[k].points.iter_mut().for_each(go);
                continue;
            }
            let is_moved = |end: End| match end {
                End::Input(node, _) | End::Output(node) => goes[node],
            };
            let points = &self.paths[k].points;
            let (true, Some(&first), Some(&last)) = (
                is_moved(wire.from) || is_moved(wire.to),
                points.first(),
                points.last(),
            ) else {
                continue;
            };
            let from = match wire.from {
                End::Output(node) => out.outputs[node].unwrap_or(first),
                // It comes in at the edge of the region.
                End::Input(..) => first,
            };
            let to = match wire.to {
                End::Input(node, input) => out.pins[node][input].unwrap_or(last),
                End::Output(_) => last,
            };
            out.paths[k] = ways.way(from, to);
        }
        out
    }
}

/// Moves boxes together so that the first of them lie at the left and the upper edge, and gives how far away that was.
fn to_the_corner(boxes: &mut [Rect]) -> Point {
    let first = Point {
        x: boxes.iter().map(|of| of.x).fold(f64::INFINITY, f64::min),
        y: boxes.iter().map(|of| of.y).fold(f64::INFINITY, f64::min),
    };
    for of in boxes {
        (of.x, of.y) = (of.x - first.x, of.y - first.y);
    }
    first
}

/// The inputs of a region that stand at its upper edge inside, each with how wide and high its words are: first those
/// that have a name inside, in the order of the text, and then those through which something from outside goes in.
fn captions(node: &Node) -> Vec<(usize, [f64; 2])> {
    let mut out = Vec::new();
    for named in [true, false] {
        for (k, input) in node.inputs.iter().enumerate() {
            let is_it = match input.of {
                Entry::Named => named,
                Entry::Through => !named,
                _ => false,
            };
            if is_it {
                let name = input.name.as_deref().unwrap_or_default();
                let lines = [name, &input.written].map(face::small);
                let wide = lines[0].max(lines[1]);
                let lines = 1.0 + f64::from(u8::from(!input.written.is_empty()));
                out.push((k, [wide.max(2.0 * PIN), CAPTIONS * lines]));
            }
        }
    }
    out
}

impl Inside {
    fn of(graph: &Graph, region: usize, wires: &[usize], boxes: &[Box], face: &Face) -> Inside {
        let ends = wires
            .iter()
            .any(|&w| graph.wires[w].to == End::Output(region));
        let mut rows = Rows::new(graph, region, ends, boxes, face);
        rows.wire(graph, region, wires, (boxes, face));
        rows.lead_back(graph);
        rows.put_in_rows(ends);
        rows.bend();
        rows.order();
        rows.place();
        rows.finished()
    }

    /// The inside of a region of which one node has a place; none where none has one.
    fn arranged(
        graph: &Graph,
        region: usize,
        wires: &[usize],
        (boxes, face): (&[Box], &Face),
        (spots, closed): (&[Option<Spot>], Option<&Layout>),
    ) -> Option<Inside> {
        let node = &graph.nodes[region];
        let mut number = HashMap::new();
        for (k, &child) in node.inner.iter().enumerate() {
            number.insert(child, k);
        }
        let ends = |wire: &Wire| match (wire.from, wire.to) {
            (End::Output(from), End::Input(to, _)) if wire.carries != Carries::Before => {
                Some([*number.get(&from)?, *number.get(&to)?])
            }
            _ => None,
        };
        let lot = Lot {
            nodes: node
                .inner
                .iter()
                .map(|&k| (k, [boxes[k].width, boxes[k].height]))
                .collect(),
            closed: closed.map(|of| of.sizes(&node.inner)),
            with: node
                .inner
                .iter()
                .map(|&k| number.get(&graph.nodes[k].with?).copied())
                .collect(),
            spots: node.inner.iter().map(|&k| spots[k]).collect(),
            links: wires
                .iter()
                .filter_map(|&k| ends(&graph.wires[k]))
                .collect(),
            apart: [BESIDE, BETWEEN],
            by_itself: &|| {
                let inside = Inside::of(graph, region, wires, boxes, face);
                let mut out = vec![Point::default(); node.inner.len()];
                for (child, at) in inside.children {
                    out[number[&child]] = at;
                }
                out
            },
        };
        if !lot.is_arranged() {
            return None;
        }
        let mut places = lot.settled();
        let first = to_the_corner(&mut places);
        let place = |child: usize| places[number[&child]];
        let right = places.iter().map(Rect::right).fold(0.0, f64::max);

        // What comes in stands above, each as near to what it goes to as it can.
        let captions = captions(node);
        let high = captions.iter().map(|(_, [_, high])| *high);
        let high = high.fold(0.0, f64::max);
        let goes_to = |input: usize| {
            let mut wires = wires.iter().map(|&k| graph.wires[k]);
            wires.find_map(|wire| match wire.to {
                End::Input(to, k) if wire.from == End::Input(region, input) => {
                    Some(place(to).x + boxes[to].pins.get(k).copied().flatten()? - PIN)
                }
                _ => None,
            })
        };
        let mut captions: Vec<(usize, [f64; 2], f64)> = captions
            .into_iter()
            .map(|(k, size)| (k, size, goes_to(k).unwrap_or(0.0)))
            .collect();
        let is_free = |(k, ..): &(usize, [f64; 2], f64)| node.inputs[*k].of == Entry::Through;
        let named = captions.iter().filter(|of| !is_free(of)).count();
        captions[named..].sort_by(|a, b| a.2.total_cmp(&b.2));
        let mut end = match face.pinned > 0.0 {
            true => face.pinned - WITHIN + BESIDE,
            false => 0.0,
        };
        let mut pins = HashMap::new();
        for (k, [width, height], at) in captions {
            let x = at.max(end);
            pins.insert(k, (x, height));
            end = x + width + BESIDE;
        }

        // Down from here the nodes lie; what comes in ends above that.
        let is_open = face.pinned > 0.0 || !pins.is_empty();
        let ends = |wire: &Wire| {
            let (mut before, mut from) = (None, Point::default());
            match wire.from {
                End::Output(k) => {
                    let at = *number.get(&k).map(|&k| &places[k])?;
                    (from.x, from.y) = (at.x + boxes[k].output, at.bottom());
                }
                End::Input(k, input) if k == region => {
                    let (x, height) = match pins.get(&input) {
                        Some((x, height)) => (x + PIN, *height),
                        // It goes on under the words at which it comes in.
                        None => (face.pins.get(input).copied().flatten()? - WITHIN, 0.0),
                    };
                    let y = -BETWEEN;
                    before = Some(Point {
                        x,
                        y: y - high + height,
                    });
                    from = Point { x, y };
                }
                End::Input(..) => return None,
            }
            let to = match wire.to {
                End::Input(k, input) => {
                    let at = *number.get(&k).map(|&k| &places[k])?;
                    Some(Point {
                        x: at.x + boxes[k].pins.get(input).copied().flatten()?,
                        y: at.y,
                    })
                }
                End::Output(_) => None,
            };
            Some((before, from, to))
        };
        let mut ways = Ways::new(places.clone(), 0.0);
        let mut out = Inside::default();
        let mut put = |ways: &mut Ways, wire, before: Option<Point>, from, to| {
            let mut path = ways.way(from, to);
            if let Some(before) = before.filter(|of| of.y < from.y) {
                path.points.insert(0, before);
            }
            out.paths.push((wire, path));
        };
        let all: Vec<_> = wires
            .iter()
            .filter_map(|&k| Some((k, ends(&graph.wires[k])?)))
            .collect();
        for &(k, (before, from, to)) in &all {
            if let Some(to) = to {
                put(&mut ways, k, before, from, to);
            }
        }
        let bottom = places.iter().map(Rect::bottom).fold(0.0, f64::max);
        let [upper, lower] = ways.reach().unwrap_or([0.0, bottom]);
        let mut bottom = bottom.max(lower);
        let mut output = None;
        for &(k, (before, from, to)) in &all {
            if to.is_none() {
                bottom = if output.is_none() {
                    bottom + BETWEEN
                } else {
                    bottom
                };
                let to = Point {
                    x: output.unwrap_or(from.x),
                    y: bottom,
                };
                output = Some(to.x);
                put(&mut ways, k, before, from, to);
            }
        }
        let top = match is_open {
            true => high + BETWEEN,
            false => WITHIN.max(LANE - upper),
        };
        for point in out.paths.iter_mut().flat_map(|(_, path)| &mut path.points) {
            point.y += top;
        }
        let reached = out.paths.iter().flat_map(|(_, path)| &path.points);
        let reached = reached.map(|point| point.x).fold(right, f64::max);
        out.width = reached.max(end - BESIDE);
        out.height = top + bottom + if output.is_some() { 0.0 } else { WITHIN };
        out.children = node
            .inner
            .iter()
            .zip(&places)
            .map(|(&k, at)| {
                let y = at.y + top;
                (k, Point { x: at.x, y })
            })
            .collect();
        out.pins = pins.into_iter().map(|(k, (x, _))| (k, x + PIN)).collect();
        out.output = output;
        out.point = Some(Point {
            x: -first.x,
            y: top - first.y,
        });
        Some(out)
    }
}

/// The items of a region on their way into rows.
struct Rows {
    items: Vec<Item>,
    edges: Vec<Edge>,
    /// How many items lie in the first row by themselves: the words and the inputs of the region.
    first: usize,
    /// How many of them keep their order, from the first on.
    fixed: usize,
    row: Vec<usize>,
    rows: Vec<Vec<usize>>,
    pieces: Vec<Piece>,
    /// For each item the places its wire takes on the way down, one for each row between.
    bends: HashMap<usize, Vec<usize>>,
    /// The left edge of each item.
    x: Vec<f64>,
}

impl Rows {
    /// The items of a region, whose output is one of them where a wire inside ends at it.
    fn new(graph: &Graph, region: usize, ends: bool, boxes: &[Box], face: &Face) -> Rows {
        let node = &graph.nodes[region];
        let mut items = Vec::new();
        let mut put = |of, width, height, in_order| {
            items.push(Item {
                of,
                width,
                height,
                fed: false,
                in_order,
            });
        };
        if face.pinned > 0.0 {
            put(Of::Face, (face.pinned - WITHIN).max(1.0), 0.0, false);
        }
        for (k, [width, height]) in captions(node) {
            put(Of::Pin(k), width, height, false);
        }
        let first = items.len();
        let through = |k: &usize| node.inputs[*k].of == Entry::Through;
        let free = (0..node.inputs.len()).filter(through).count();
        let mut put = |of, width, height, in_order| {
            items.push(Item {
                of,
                width,
                height,
                fed: false,
                in_order,
            });
        };
        for &child in &node.inner {
            let in_order = matches!(graph.nodes[child].kind, Kind::Branch | Kind::Function);
            let of = &boxes[child];
            put(Of::Child(child), of.width, of.height, in_order);
        }
        if ends {
            put(Of::Output, 2.0 * PIN, 0.0, false);
        }
        Rows {
            items,
            edges: Vec::new(),
            first,
            fixed: first - free,
            row: Vec::new(),
            rows: Vec::new(),
            pieces: Vec::new(),
            bends: HashMap::new(),
            x: Vec::new(),
        }
    }

    /// Finds for each wire of the region the items and the places at which it ends.
    fn wire(
        &mut self,
        graph: &Graph,
        region: usize,
        wires: &[usize],
        (boxes, words): (&[Box], &Face),
    ) {
        let mut item: HashMap<Of, usize> = HashMap::new();
        for (k, of) in self.items.iter().enumerate() {
            item.insert(of.of, k);
        }
        for &wire in wires {
            let Wire { from, to, .. } = graph.wires[wire];
            let from = match from {
                End::Input(node, k) if node == region => match item.get(&Of::Pin(k)) {
                    Some(&i) => Some((i, PIN)),
                    // What comes in at the words goes on under them.
                    None => {
                        let at = words.pins.get(k).copied().flatten();
                        item.get(&Of::Face).copied().zip(at.map(|x| x - WITHIN))
                    }
                },
                End::Output(node) => item.get(&Of::Child(node)).map(|&i| (i, boxes[node].output)),
                End::Input(..) => None,
            };
            let to = match to {
                End::Input(node, k) => {
                    let at = boxes[node].pins.get(k).copied().flatten();
                    item.get(&Of::Child(node)).copied().zip(at)
                }
                End::Output(_) => item.get(&Of::Output).map(|&i| (i, PIN)),
            };
            if let (Some((from, from_x)), Some((to, to_x))) = (from, to) {
                self.edges.push(Edge {
                    wire,
                    from,
                    from_x,
                    to,
                    to_x,
                    back: false,
                });
            }
        }
    }

    /// Finds the wires that lead back: those that close a circle. A wire with the value of a tick
    /// before is taken last, so that it is the one that leads back.
    fn lead_back(&mut self, graph: &Graph) {
        let before = |e: &Edge| graph.wires[e.wire].carries == Carries::Before;
        let count = self.items.len();
        let mut next: Vec<Vec<usize>> = vec![Vec::new(); count];
        for (k, edge) in self.edges.iter().enumerate().filter(|(_, e)| !before(e)) {
            next[edge.from].push(k);
        }
        // In depth first; a wire to an item that is still open closes a circle.
        let (mut open, mut done) = (vec![false; count], vec![false; count]);
        for start in 0..count {
            let mut way = vec![(start, 0)];
            while let Some((at, k)) = way.pop() {
                if k == 0 {
                    if done[at] {
                        continue;
                    }
                    open[at] = true;
                }
                match next[at].get(k) {
                    None => (open[at], done[at]) = (false, true),
                    Some(&edge) => {
                        way.push((at, k + 1));
                        let to = self.edges[edge].to;
                        match open[to] {
                            true => self.edges[edge].back = true,
                            false if !done[to] => way.push((to, 0)),
                            false => {}
                        }
                    }
                }
            }
        }
        for list in &mut next {
            list.retain(|&k| !self.edges[k].back);
        }
        for k in 0..self.edges.len() {
            if !before(&self.edges[k]) {
                continue;
            }
            let Edge { from, to, .. } = self.edges[k];
            let (mut met, mut todo) = (vec![false; count], vec![to]);
            while let Some(at) = todo.pop() {
                if !std::mem::replace(&mut met[at], true) {
                    todo.extend(next[at].iter().map(|&k| self.edges[k].to));
                }
            }
            match met[from] {
                true => self.edges[k].back = true,
                false => next[from].push(k),
            }
        }
    }

    /// Gives each item its row: as low as what it feeds allows, and what feeds nothing right below
    /// what feeds it.
    fn put_in_rows(&mut self, ends: bool) {
        let count = self.items.len();
        let forward = || self.edges.iter().filter(|e| !e.back);
        let mut waits = vec![0_usize; count];
        let (mut above, mut below) = (vec![Vec::new(); count], vec![Vec::new(); count]);
        for edge in forward() {
            waits[edge.from] += 1;
            above[edge.to].push(edge.from);
            below[edge.from].push(edge.to);
        }
        for (to, from) in above.iter().enumerate() {
            self.items[to].fed = !from.is_empty();
        }
        // How far above the last row each lies.
        let is_output = |k: usize| self.items[k].of == Of::Output;
        let lowest = usize::from(ends && count > self.first + 1);
        let mut up: Vec<usize> = (0..count)
            .map(|k| if is_output(k) { 0 } else { lowest })
            .collect();
        let mut todo: Vec<usize> = (0..count).filter(|&k| waits[k] == 0).collect();
        let mut order = Vec::new();
        while let Some(at) = todo.pop() {
            order.push(at);
            for &from in &above[at] {
                up[from] = up[from].max(up[at] + 1);
                waits[from] -= 1;
                if waits[from] == 0 {
                    todo.push(from);
                }
            }
        }
        let under = usize::from(self.first > 0);
        let highest = (self.first..count).map(|k| up[k]).max().unwrap_or(0);
        self.row = (0..count)
            .map(|k| match k < self.first {
                true => 0,
                false => under + highest - up[k],
            })
            .collect();
        for &k in order.iter().rev() {
            if k >= self.first && below[k].is_empty() && !is_output(k) {
                let rows = above[k].iter().map(|&from| self.row[from]);
                self.row[k] = rows.max().map_or(self.row[k], |row| row + 1);
            }
        }
        let rows = self.row.iter().max().map_or(0, |row| row + 1);
        self.rows = vec![Vec::new(); rows];
        for (k, &row) in self.row.iter().enumerate() {
            self.rows[row].push(k);
        }
    }

    /// Cuts each wire into pieces from a row to the next. All wires of one output share their way
    /// down to the row above the one they leave it for.
    fn bend(&mut self) {
        let mut lowest: Vec<usize> = self.row.clone();
        let mut begins = vec![None; self.items.len()];
        for edge in self.edges.iter().rev() {
            begins[edge.from] = Some(edge.from_x);
            if !edge.back {
                lowest[edge.from] = lowest[edge.from].max(self.row[edge.to]);
            }
        }
        for from in 0..self.items.len() {
            let Some(from_x) = begins[from] else {
                continue;
            };
            let mut way = Vec::new();
            let mut last = (from, from_x);
            for row in self.row[from] + 1..lowest[from] {
                let bend = self.items.len();
                self.items.push(Item {
                    of: Of::Bend,
                    width: 0.0,
                    height: 0.0,
                    fed: true,
                    in_order: false,
                });
                self.row.push(row);
                self.rows[row].push(bend);
                self.pieces.push(Piece {
                    from: last.0,
                    from_x: last.1,
                    to: bend,
                    to_x: 0.0,
                    weight: if last.0 == from { 2.0 } else { 8.0 },
                });
                way.push(bend);
                last = (bend, 0.0);
            }
            self.bends.insert(from, way);
        }
        for edge in self.edges.iter().filter(|e| !e.back) {
            let over = self.row[edge.to] - self.row[edge.from] - 1;
            let way = &self.bends[&edge.from];
            let (from, from_x) = match over {
                0 => (edge.from, edge.from_x),
                over => (way[over - 1], 0.0),
            };
            self.pieces.push(Piece {
                from,
                from_x,
                to: edge.to,
                to_x: edge.to_x,
                weight: if over == 0 { 1.0 } else { 2.0 },
            });
        }
    }

    /// Orders the rows so that few wires cross.
    fn order(&mut self) {
        // The pieces that end in each row.
        let mut ending: Vec<Vec<Piece>> = vec![Vec::new(); self.rows.len()];
        for piece in &self.pieces {
            ending[self.row[piece.to]].push(*piece);
        }
        let mut places = self.places();
        let mut best = self.rows.clone();
        let mut fewest = self.crossings(&ending, &places);
        for turn in 0..ORDERINGS {
            if fewest == 0 && turn > 1 {
                break;
            }
            let rows = 1..self.rows.len();
            match turn % 2 {
                0 => rows.for_each(|row| self.order_by(row, true, &ending[row], &mut places)),
                _ => rows
                    .rev()
                    .for_each(|row| self.order_by(row - 1, false, &ending[row], &mut places)),
            }
            let now = self.crossings(&ending, &places);
            if now < fewest {
                (fewest, best) = (now, self.rows.clone());
            }
        }
        self.rows = best;
    }

    /// For each item its place in its row, counted from the left.
    fn places(&self) -> Vec<f64> {
        let mut places = vec![0.0; self.items.len()];
        for row in &self.rows {
            for (k, &item) in row.iter().enumerate() {
                places[item] = k as f64;
            }
        }
        places
    }

    /// Where in its row a wire ends at an item: the place of the item and how far to the right of it.
    fn end(&self, places: &[f64], item: usize, x: f64) -> f64 {
        places[item] + x / (self.items[item].width + 1.0)
    }

    /// Orders a row by where the wires from the row above, or to the row below, lead: these pieces.
    fn order_by(&mut self, row: usize, above: bool, pieces: &[Piece], places: &mut [f64]) {
        let mut means: HashMap<usize, (f64, f64)> = HashMap::new();
        means.extend(self.rows[row].iter().map(|&k| (k, (0.0, 0.0))));
        for piece in pieces {
            let (item, other, x) = match above {
                true => (piece.to, piece.from, piece.from_x),
                false => (piece.from, piece.to, piece.to_x),
            };
            let at = self.end(places, other, x);
            means
                .entry(item)
                .and_modify(|(sum, count)| (*sum, *count) = (*sum + at, *count + 1.0));
        }
        let mean = |k: usize| means[&k].0 / means[&k].1;
        let old = std::mem::take(&mut self.rows[row]);
        let keeps = |k: usize| means[&k].1 == 0.0 || row == 0 && k < self.fixed;
        let mut moved: Vec<usize> = old.iter().copied().filter(|&k| !keeps(k)).collect();
        moved.sort_by(|&a, &b| mean(a).total_cmp(&mean(b)));
        self.rows[row] = match row == 0 && self.first > 0 {
            // The named inputs keep their order, and the others go between them.
            true => {
                let mut kept = old.iter().copied().filter(|&k| keeps(k)).peekable();
                let mut moved = moved.into_iter().peekable();
                let mut row = Vec::new();
                while let Some(&k) = kept.peek() {
                    let of_the_words = self.items[k].of == Of::Face;
                    let wanted = if means[&k].1 == 0.0 { 0.0 } else { mean(k) };
                    match moved.peek() {
                        Some(&m) if !of_the_words && mean(m) < wanted => row.extend(moved.next()),
                        _ => row.extend(kept.next()),
                    }
                }
                row.extend(moved);
                row
            }
            // What no wire leads to stays where it is.
            false => {
                let mut moved = moved.into_iter();
                let next = |k: usize| if keeps(k) { Some(k) } else { moved.next() };
                old.iter().copied().filter_map(next).collect()
            }
        };
        let held = |&k: &usize| self.items[k].in_order;
        let mut held_ones: Vec<usize> = self.rows[row].iter().copied().filter(held).collect();
        held_ones.sort_unstable();
        let mut held_ones = held_ones.into_iter();
        for k in &mut self.rows[row] {
            if self.items[*k].in_order {
                *k = held_ones.next().unwrap_or(*k);
            }
        }
        for (k, &item) in self.rows[row].iter().enumerate() {
            places[item] = k as f64;
        }
    }

    /// How many pairs of wires cross.
    fn crossings(&self, ending: &[Vec<Piece>], places: &[f64]) -> usize {
        let ends = |piece: &Piece| {
            (
                self.end(places, piece.from, piece.from_x),
                self.end(places, piece.to, piece.to_x),
            )
        };
        let each = ending.iter().map(|pieces| {
            let mut ends: Vec<(f64, f64)> = pieces.iter().map(ends).collect();
            ends.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            let mut lower: Vec<f64> = ends.into_iter().map(|(_, to)| to).collect();
            inversions(&mut lower)
        });
        each.sum()
    }

    /// Moves the items of each row to where their wires run straight, as far as the others in the row
    /// let them.
    fn place(&mut self) {
        self.x = vec![0.0; self.items.len()];
        for row in &self.rows {
            let mut x = 0.0;
            for (k, &item) in row.iter().enumerate() {
                if k > 0 {
                    x += self.apart(row[k - 1], item);
                }
                self.x[item] = x;
            }
        }
        let mut near: Vec<Vec<usize>> = vec![Vec::new(); self.items.len()];
        for (k, piece) in self.pieces.iter().enumerate() {
            near[piece.from].push(k);
            near[piece.to].push(k);
        }
        let count = self.rows.len();
        for turn in 0..MOVES {
            // To and fro, and at the end by the wires of both sides, around the wires that are straight.
            let both = turn + STRAIGHTENINGS >= MOVES;
            if both {
                self.straighten(&near);
            }
            for k in 0..count {
                let down = turn % 2 == 0;
                let row = if down { k } else { count - 1 - k };
                self.move_row(row, &near, (both || down, both || !down), both);
            }
        }
        self.draw_together();
    }

    /// Lets each wire over several rows run straight down as far as the items beside it let it, below
    /// where it begins if it can.
    fn straighten(&mut self, near: &[Vec<usize>]) {
        let mut beside = vec![(None, None); self.items.len()];
        for row in &self.rows {
            for pair in row.windows(2) {
                beside[pair[0]].1 = Some(pair[1]);
                beside[pair[1]].0 = Some(pair[0]);
            }
        }
        for from in 0..self.items.len() {
            let Some(way) = self.bends.get(&from).filter(|way| !way.is_empty()) else {
                continue;
            };
            let mut of_it = near[from].iter().map(|&k| &self.pieces[k]);
            let begins = of_it.find(|p| p.from == from && p.to == way[0]);
            let wanted = self.x[from] + begins.map_or(0.0, |piece| piece.from_x);
            let room = |bend: usize| {
                let (left, right) = beside[bend];
                let left = left.map(|k| self.x[k] + self.apart(k, bend));
                let right = right.map(|k| self.x[k] - self.apart(bend, k));
                (
                    left.unwrap_or(f64::NEG_INFINITY),
                    right.unwrap_or(f64::INFINITY),
                )
            };
            // Runs of rows in which one place is free in all.
            let mut runs: Vec<(f64, f64, usize)> = Vec::new();
            for &bend in way {
                let (left, right) = room(bend);
                if let Some((l, r, count)) = runs.last_mut()
                    && l.max(left) <= r.min(right)
                {
                    (*l, *r, *count) = (l.max(left), r.min(right), *count + 1);
                } else {
                    runs.push((left, right, 1));
                }
            }
            let mut places = Vec::new();
            for (left, right, count) in runs {
                places.extend(std::iter::repeat_n(wanted.min(right).max(left), count));
            }
            for (bend, x) in self.bends[&from].clone().into_iter().zip(places) {
                self.x[bend] = x;
            }
        }
    }

    /// Moves what no wire joins to the left until it meets what lies beside it.
    fn draw_together(&mut self) {
        let count = self.items.len();
        let mut group: Vec<usize> = (0..count).collect();
        for piece in &self.pieces {
            let (a, b) = (leader(&mut group, piece.from), leader(&mut group, piece.to));
            group[a.max(b)] = a.min(b);
        }
        self.shift_left();
        // The items of each group, and those of its items that lie to the right of another's.
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); count];
        for k in 0..count {
            members[leader(&mut group, k)].push(k);
        }
        let mut beside: Vec<Vec<(usize, usize)>> = vec![Vec::new(); count];
        for row in &self.rows {
            for pair in row.windows(2) {
                let [left, right] = [pair[0], pair[1]].map(|k| leader(&mut group, k));
                if left != right {
                    beside[right].push((pair[0], pair[1]));
                }
            }
        }
        let far = |x: &[f64], g: usize| {
            let places = members[g].iter().map(|&k| x[k]);
            places.fold(f64::INFINITY, f64::min)
        };
        let groups = (0..count).filter(|&g| !members[g].is_empty());
        let mut groups: Vec<(f64, usize)> = groups.map(|g| (far(&self.x, g), g)).collect();
        groups.sort_by(|a, b| a.0.total_cmp(&b.0));
        for _ in 0..groups.len().min(TOGETHER) {
            let mut moved = false;
            for &(_, g) in &groups {
                let free = beside[g].iter().map(|&(left, right)| {
                    let ends = self.x[left] + self.apart(left, right);
                    self.x[right] - ends
                });
                let free = free.fold(far(&self.x, g), f64::min);
                if free > 0.01 {
                    moved = true;
                    for &k in &members[g] {
                        self.x[k] -= free;
                    }
                }
            }
            if !moved {
                break;
            }
        }
    }

    /// Moves all so far that the leftmost lies at the left edge.
    fn shift_left(&mut self) {
        let least = self.x.iter().copied().fold(f64::INFINITY, f64::min);
        for x in &mut self.x {
            *x -= least;
        }
    }

    /// From the left edge of an item to that of the next one in the row, at least.
    fn apart(&self, left: usize, right: usize) -> f64 {
        let is_wire = |k: usize| self.items[k].of == Of::Bend;
        let gap = match is_wire(left) || is_wire(right) {
            true => WIRE_BESIDE,
            false if self.row[left] == 0 && self.first > 0 => WIRE_BESIDE,
            false => BESIDE,
        };
        self.items[left].width + gap
    }

    /// Moves the items of a row by their wires from above and below to the places with the least sum of
    /// the squares of what is still missing, in the order they have.
    fn move_row(
        &mut self,
        row: usize,
        near: &[Vec<usize>],
        (above, below): (bool, bool),
        wires_stay: bool,
    ) {
        // A run of items that touch one another moves as one: its weight, the sum of where its items
        // want to be by their weights, and how many they are.
        let mut runs: Vec<(f64, f64, usize)> = Vec::new();
        let mut offset = 0.0;
        let mut offsets = Vec::new();
        for (k, &item) in self.rows[row].iter().enumerate() {
            if k > 0 {
                offset += self.apart(self.rows[row][k - 1], item);
            }
            offsets.push(offset);
            let (mut weight, mut sum) = (0.0, 0.0);
            for piece in near[item].iter().map(|&k| &self.pieces[k]) {
                let wanted = match piece.to == item {
                    true if above => self.x[piece.from] + piece.from_x - piece.to_x,
                    false if below => self.x[piece.to] + piece.to_x - piece.from_x,
                    _ => continue,
                };
                weight += piece.weight;
                sum += piece.weight * wanted;
            }
            if wires_stay && self.items[item].of == Of::Bend {
                (weight, sum) = (STAYS, STAYS * self.x[item]);
            }
            if weight == 0.0 {
                (weight, sum) = (0.01, 0.01 * self.x[item]);
            }
            let mut run = (weight, sum - weight * offset, 1);
            while let Some(&(w, s, n)) = runs.last()
                && s / w > run.1 / run.0
            {
                run = (w + run.0, s + run.1, n + run.2);
                runs.pop();
            }
            runs.push(run);
        }
        let mut k = 0;
        for (weight, sum, count) in runs {
            for _ in 0..count {
                self.x[self.rows[row][k]] = sum / weight + offsets[k];
                k += 1;
            }
        }
    }

    /// The inside of the region, with the ways of its wires.
    fn finished(self) -> Inside {
        let count = self.rows.len();
        let back: Vec<&Edge> = self.edges.iter().filter(|e| e.back).collect();
        // How many wires that lead back run over each row and, at last, under all of them.
        let mut lanes = vec![0_usize; count + 1];
        let mut lane = |row: usize| {
            lanes[row] += 1;
            lanes[row] as f64 * LANE
        };
        let back: Vec<(&Edge, f64, f64)> = back
            .into_iter()
            .map(|e| (e, lane(self.row[e.from] + 1), lane(self.row[e.to])))
            .collect();
        let (mut top, mut bottom) = (vec![0.0; count], vec![0.0; count]);
        let mut y = 0.0;
        for row in 0..count {
            let first = row == 0;
            y += match first {
                true if self.first > 0 => 0.0,
                true => WITHIN,
                false => BETWEEN,
            };
            y += lanes[row] as f64 * LANE;
            let heights = self.rows[row].iter().map(|&k| self.items[k].height);
            (top[row], bottom[row]) = (y, y + heights.fold(0.0, f64::max));
            y = bottom[row];
        }
        let ends_open = self.items.iter().any(|i| i.of == Of::Output);
        let under = lanes[count] as f64 * LANE;
        let last = if ends_open { 0.0 } else { WITHIN };
        let mut out = Inside {
            height: y + under + last,
            ..Inside::default()
        };
        let widths = self.items.iter().zip(&self.x).map(|(i, x)| x + i.width);
        let right = widths.fold(0.0, f64::max);
        // The words lie at the left edge, wherever the row has moved.
        let begins = |e: &Edge| match self.items[e.from].of {
            Of::Face => e.from_x,
            _ => self.x[e.from] + e.from_x,
        };
        // A wire that leads back runs at the nearer side. At the left it needs a place there, which
        // there is none where the words keep the inside at the edge.
        let ends = |e: &Edge| begins(e) + self.x[e.to] + e.to_x;
        let held = self.items.first().is_some_and(|i| i.of == Of::Face);
        let at_the_left = |e: &Edge| !held && ends(e) < right;
        let lefts = back.iter().filter(|(e, ..)| at_the_left(e)).count();
        let room = |wires: usize| {
            if wires > 0 {
                (wires + 1) as f64 * LANE
            } else {
                0.0
            }
        };
        let shift = room(lefts);
        out.width = shift + right + room(back.len() - lefts);
        // What nothing feeds lies at the lower edge of its row, near to what it feeds.
        let upper = |k: usize| match self.items[k].fed || self.row[k] == 0 && self.first > 0 {
            true => top[self.row[k]],
            false => bottom[self.row[k]] - self.items[k].height,
        };
        let lower = |k: usize| upper(k) + self.items[k].height;
        for (k, item) in self.items.iter().enumerate() {
            let x = self.x[k];
            match item.of {
                Of::Child(node) => out.children.push((node, Point { x, y: upper(k) })),
                Of::Pin(input) => out.pins.push((input, x + PIN)),
                Of::Output => out.output = Some(x + PIN),
                Of::Face | Of::Bend => {}
            }
        }
        for edge in self.edges.iter().filter(|e| !e.back) {
            let mut points = Vec::new();
            let mut go = |x: f64, y: f64| {
                let point = Point { x, y };
                if points.last() != Some(&point) {
                    points.push(point);
                }
            };
            let from = begins(edge);
            go(from, lower(edge.from));
            go(from, bottom[self.row[edge.from]]);
            let over = self.row[edge.to] - self.row[edge.from] - 1;
            for &bend in &self.bends[&edge.from][..over] {
                go(self.x[bend], top[self.row[bend]]);
                go(self.x[bend], bottom[self.row[bend]]);
            }
            let to = self.x[edge.to] + edge.to_x;
            go(to, top[self.row[edge.to]]);
            go(to, upper(edge.to));
            out.paths.push((
                edge.wire,
                Path {
                    points,
                    back: false,
                },
            ));
        }
        let (mut at_left, mut at_right) = (0.0, right);
        let spans = &|k: usize| (self.x[k], self.x[k] + self.items[k].width);
        for (edge, down, up) in back {
            let from = begins(edge);
            let to = self.x[edge.to] + edge.to_x;
            let beside = if at_the_left(edge) {
                &mut at_left
            } else {
                &mut at_right
            };
            *beside += if at_the_left(edge) { -LANE } else { LANE };
            let beside = *beside;
            // It goes around what lies in the row between its end and that side.
            let on_the_way = |item: usize, x: f64| {
                let (left, right) = (beside.min(x), beside.max(x));
                let row = self.rows[self.row[item]].iter().copied();
                row.filter(move |&k| spans(k).0 < right && spans(k).1 > left)
            };
            let low = on_the_way(edge.from, from).map(lower);
            let low = low.fold(lower(edge.from), f64::max) + down;
            let high = on_the_way(edge.to, to).map(upper);
            let high = high.fold(upper(edge.to), f64::min) - up;
            let points = [
                (from, lower(edge.from)),
                (from, low),
                (beside, low),
                (beside, high),
                (to, high),
                (to, upper(edge.to)),
            ];
            let points = points.map(|(x, y)| Point { x, y }).to_vec();
            out.paths.push((edge.wire, Path { points, back: true }));
        }
        for (_, place) in &mut out.children {
            place.x += shift;
        }
        for (_, x) in &mut out.pins {
            *x += shift;
        }
        out.output = out.output.map(|x| x + shift);
        for point in out.paths.iter_mut().flat_map(|(_, path)| &mut path.points) {
            point.x += shift;
        }
        out
    }
}

/// The first of a group: each names one before it, until one names itself. The way there gets shorter.
fn leader(group: &mut [usize], of: usize) -> usize {
    let mut at = of;
    while group[at] != at {
        group[at] = group[group[at]];
        at = group[at];
    }
    at
}

/// How many pairs of a list stand in the wrong order. It sorts the list.
fn inversions(list: &mut [f64]) -> usize {
    let mut from = list.to_vec();
    let (mut size, mut found) = (1, 0);
    while size < list.len() {
        for (start, out) in (0..).step_by(2 * size).zip(list.chunks_mut(2 * size)) {
            let part = &from[start..start + out.len()];
            let (left, right) = part.split_at(size.min(part.len()));
            let (mut l, mut r) = (0, 0);
            for out in out {
                let takes_right = match (left.get(l), right.get(r)) {
                    (Some(a), Some(b)) => a > b,
                    (left, _) => left.is_none(),
                };
                if takes_right {
                    found += left.len() - l;
                    *out = right[r];
                    r += 1;
                } else {
                    *out = left[l];
                    l += 1;
                }
            }
        }
        from.copy_from_slice(list);
        size *= 2;
    }
    found
}
