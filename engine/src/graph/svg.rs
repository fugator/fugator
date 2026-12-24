//! The picture of a graph as SVG.

use std::fmt::Write;

use super::face::Role;
use super::layout::{Path, Point};
use super::{Carries, Entry, Graph, Kind, Layout, Node};

/// What everything looks like. The colours are names, so that a page around it can give others.
const STYLE: &str = include_str!("graph.css");

/// How far a corner of a wire that leads back is rounded.
const CORNER: f64 = 6.0;

/// The picture of a graph, which any browser shows.
pub fn svg(graph: &Graph, layout: &Layout) -> String {
    let mut out = String::new();
    let (width, height) = (layout.width.max(1.0), layout.height.max(1.0));
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"fuga-graph\" width=\"{0}\" height=\"{1}\" \
         viewBox=\"0 0 {0} {1}\"><style>{STYLE}</style>",
        round(width),
        round(height)
    );
    for (node, of) in graph.nodes.iter().enumerate() {
        if of.parent.is_none() {
            draw(&mut out, graph, layout, node);
        }
    }
    out.push_str("</svg>\n");
    out
}

/// Draws a node, and of a region first what lies in it, so that its words lie over the wires.
fn draw(out: &mut String, graph: &Graph, layout: &Layout, top: usize) {
    // The node still to draw, or to close.
    let mut todo = vec![(top, false)];
    while let Some((node, is_open)) = todo.pop() {
        let of = &graph.nodes[node];
        if is_open {
            words(out, layout, of, node);
            out.push_str("</g>");
            continue;
        }
        let at = layout.boxes[node];
        let mut class = format!("n {}", word(of.kind));
        for (is_it, name) in [(of.region, "region"), (of.state, "keeps")] {
            if is_it {
                class.push(' ');
                class.push_str(name);
            }
        }
        let _ = write!(
            out,
            "<g class=\"{class}\" id=\"n{node}\" data-from=\"{}\" data-to=\"{}\">\
             <rect class=\"box\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"7\"/>",
            of.range.start,
            of.range.end,
            round(at.x),
            round(at.y),
            round(at.width),
            round(at.height),
        );
        for (k, (wire, path)) in graph.wires.iter().zip(&layout.paths).enumerate() {
            if graph.region_of(wire) == Some(node) && !path.points.is_empty() {
                let class = match wire.carries {
                    Carries::Value => "w",
                    Carries::Before => "w before",
                    Carries::Function => "w function",
                };
                let _ = write!(
                    out,
                    "<path class=\"{class}\" id=\"w{k}\" d=\"{}\"/>",
                    way(path)
                );
            }
        }
        todo.push((node, true));
        todo.extend(of.inner.iter().rev().map(|&inner| (inner, false)));
    }
}

/// The words of a node and the points at its edges.
fn words(out: &mut String, layout: &Layout, of: &Node, node: usize) {
    let (at, face) = (layout.boxes[node], &layout.faces[node]);
    if of.region {
        let _ = write!(
            out,
            "<rect class=\"head\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\"/>",
            round(at.x + 1.0),
            round(at.y + 1.0),
            round(at.width - 2.0),
            round(face.height - 2.0),
        );
    }
    for word in &face.words {
        let (x, y) = (round(at.x + word.x), round(at.y + word.y));
        let class = match word.role {
            Role::Point => {
                let _ = write!(out, "<circle class=\"in\" cx=\"{x}\" cy=\"{y}\" r=\"3\"/>");
                continue;
            }
            Role::Hole => {
                let _ = write!(
                    out,
                    "<circle class=\"hole\" cx=\"{x}\" cy=\"{y}\" r=\"3.5\"/>"
                );
                continue;
            }
            Role::Head => "t",
            Role::Name => "name",
            Role::Value => "v",
            Role::Caption => "c",
            Role::Reads => "reads",
            Role::Line => "l",
        };
        let _ = write!(
            out,
            "<text class=\"{class}\" x=\"{x}\" y=\"{y}\">{}</text>",
            escaped(&word.text)
        );
    }
    if let Some(number) = of.effect {
        let _ = write!(
            out,
            "<text class=\"number\" x=\"{}\" y=\"{}\">{number}</text>",
            round(at.x + at.width - 4.0),
            round(at.y - 3.0),
        );
    }
    let mut pin = |point: &Point, class: &str| {
        let _ = write!(
            out,
            "<rect class=\"{class}\" x=\"{}\" y=\"{}\" width=\"7\" height=\"4\" rx=\"1\"/>",
            round(point.x - 3.5),
            round(point.y - 2.0),
        );
    };
    for (input, point) in of.inputs.iter().zip(&layout.pins[node]) {
        if let Some(point) = point {
            let class = match input.of {
                Entry::Hole => "pin open",
                Entry::Through => "pin through",
                _ => "pin",
            };
            pin(point, class);
        }
    }
    if let Some(point) = &layout.outputs[node] {
        pin(point, "pin");
    }
    if of.region {
        for (input, point) in of.inputs.iter().zip(&layout.pins[node]) {
            let is_inside = matches!(input.of, Entry::Named | Entry::Through);
            if let (true, Some(point)) = (is_inside, point) {
                let x = round(point.x - 5.0);
                let y = at.y + face.height;
                let class = match input.of {
                    Entry::Through => "c through",
                    _ => "c given",
                };
                let name = input.name.as_deref().unwrap_or_default();
                let lines = [(name, class, 11.0), (&input.written, "c", 26.0)];
                for (text, class, down) in lines {
                    if !text.is_empty() {
                        let _ = write!(
                            out,
                            "<text class=\"{class}\" x=\"{x}\" y=\"{}\">{}</text>",
                            round(y + down),
                            escaped(text)
                        );
                    }
                }
            }
        }
    }
}

/// What a kind is called in the picture and in the data.
pub(super) fn word(kind: Kind) -> &'static str {
    match kind {
        Kind::Divider => "divider",
        Kind::Main => "main",
        Kind::Definition => "definition",
        Kind::Island => "island",
        Kind::Card => "card",
        Kind::Call => "call",
        Kind::Effect => "effect",
        Kind::Source => "source",
        Kind::Value => "value",
        Kind::Before => "before",
        Kind::Form => "form",
        Kind::Branch => "branch",
        Kind::Function => "function",
        Kind::Text => "text",
    }
}

/// The way of a wire: straight down, and over to the side in a curve; back up with round corners.
fn way(path: &Path) -> String {
    let points = &path.points;
    let mut out = format!("M{} {}", round(points[0].x), round(points[0].y));
    for (k, pair) in points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        if !path.back {
            let middle = (a.y + b.y) / 2.0;
            let _ = match (a.x - b.x).abs() < 0.05 {
                true => write!(out, "V{}", round(b.y)),
                false => write!(
                    out,
                    "C{} {} {} {} {} {}",
                    round(a.x),
                    round(middle),
                    round(b.x),
                    round(middle),
                    round(b.x),
                    round(b.y)
                ),
            };
            continue;
        }
        let Some(&next) = points.get(k + 2) else {
            let _ = write!(out, "L{} {}", round(b.x), round(b.y));
            continue;
        };
        let (from, to) = (toward(b, a), toward(b, next));
        let _ = write!(
            out,
            "L{} {}Q{} {} {} {}",
            round(from.x),
            round(from.y),
            round(b.x),
            round(b.y),
            round(to.x),
            round(to.y)
        );
    }
    out
}

/// The place a corner's rounding away from a point, on the way to another; the two lie straight
/// below or beside one another.
fn toward(point: Point, other: Point) -> Point {
    let step = |from: f64, to: f64| {
        let far = (to - from).abs().min(2.0 * CORNER) / 2.0;
        if to < from { from - far } else { from + far }
    };
    Point {
        x: step(point.x, other.x),
        y: step(point.y, other.y),
    }
}

/// A number with one digit after its point, and none where that is 0.
fn round(x: f64) -> String {
    let text = format!("{x:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text);
    if text == "-0" { "0" } else { text }.to_string()
}

/// A text between the marks of SVG and HTML.
pub(super) fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // XML has no other control characters, and not these two.
            '\u{FFFE}' | '\u{FFFF}' => out.push('\u{FFFD}'),
            c if c < ' ' && !matches!(c, '\t' | '\n' | '\r') => out.push('\u{FFFD}'),
            c => out.push(c),
        }
    }
    out
}
