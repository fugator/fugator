//! The picture of a graph as SVG.

use std::fmt::Write;

use super::drawing::{Mark, Piece, Step, Way, Word, drawing};
use super::layout::{Point, Rect};
use super::look::{Colour, GROUND, Ink};
use super::{Graph, Kind, Layout};

/// The letters of the picture. In these fonts each is as wide as six tenths of its height, and in none is
/// it wider.
const FONT: &str = "ui-monospace,'Cascadia Mono',Consolas,Menlo,'DejaVu Sans Mono',monospace";
const HIGH: f64 = 1.0 / 0.6;

/// The picture of a graph, which any browser shows.
pub fn svg(graph: &Graph, layout: &Layout) -> String {
    let mut out = String::new();
    let (width, height) = (layout.width.max(1.0), layout.height.max(1.0));
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\" \
         viewBox=\"0 0 {0} {1}\" style=\"background:{2};white-space:pre\" font-family=\"{FONT}\" \
         fill=\"none\">",
        round(width),
        round(height),
        code(GROUND),
    );
    for step in drawing(graph, layout) {
        match step {
            Step::Into(node) => {
                let of = &graph.nodes[node];
                let class = match of.kind {
                    Kind::Main => "n main",
                    _ => "n",
                };
                let _ = write!(
                    out,
                    "<g class=\"{class}\" id=\"n{node}\" data-from=\"{}\" data-to=\"{}\">",
                    of.range.start, of.range.end,
                );
            }
            Step::Mark(mark) => draw(&mut out, &mark),
            Step::Out => out.push_str("</g>"),
        }
    }
    out.push_str("</svg>\n");
    out
}

fn draw(out: &mut String, mark: &Mark) {
    let _ = match mark {
        Mark::Box(at, corner, ink) => {
            let class = " class=\"box\"";
            write!(
                out,
                "<rect{class}{} rx=\"{corner}\"{}/>",
                place(at),
                inked(ink)
            )
        }
        Mark::Plate(at, corner, ink) => {
            write!(out, "<rect{} rx=\"{corner}\"{}/>", place(at), inked(ink))
        }
        Mark::Dot(at, radius, ink) => {
            let (x, y) = (round(at.x), round(at.y));
            let ink = inked(ink);
            write!(out, "<circle cx=\"{x}\" cy=\"{y}\" r=\"{radius}\"{ink}/>")
        }
        Mark::Wire(k, way, ink) => {
            let ink = inked(ink);
            write!(
                out,
                "<path class=\"w\" id=\"w{k}\" d=\"{}\"{ink}/>",
                along(way)
            )
        }
        // In a picture nothing opens.
        Mark::Opener(..) => Ok(()),
        Mark::Line(way, ink) => write!(out, "<path d=\"{}\"{}/>", along(way), inked(ink)),
        Mark::Word(Word {
            at,
            is_the_end,
            letters,
            text,
        }) => {
            let (x, y) = (round(at.x), round(at.y));
            let (size, fill) = (round(letters.wide * HIGH), code(letters.colour));
            let _ = write!(
                out,
                "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" fill=\"{fill}\""
            );
            for (is_so, how) in [
                (letters.bold, " font-weight=\"600\""),
                (letters.slanted, " font-style=\"italic\""),
                (*is_the_end, " text-anchor=\"end\""),
            ] {
                if is_so {
                    out.push_str(how);
                }
            }
            write!(out, ">{}</text>", escaped(text))
        }
    };
}

fn place(at: &Rect) -> String {
    let [x, y, width, height] = [at.x, at.y, at.width, at.height].map(round);
    format!(" x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\"")
}

/// What a shape has of its own: around it all stands that nothing is filled.
fn inked(ink: &Ink) -> String {
    let mut out = String::new();
    if let Some(fill) = ink.fill {
        let _ = write!(out, " fill=\"{}\"", code(fill));
    }
    if let Some(line) = ink.line {
        let _ = write!(out, " stroke=\"{}\"", code(line.colour));
        let _ = write!(out, " stroke-width=\"{}\"", line.width);
        if let Some([long, apart]) = line.dash {
            let _ = write!(out, " stroke-dasharray=\"{long} {apart}\"");
        }
    }
    out
}

/// A colour as SVG and CSS write it.
pub(super) fn code(Colour(red, green, blue): Colour) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn along(way: &Way) -> String {
    let at = |of: &Point| format!("{} {}", round(of.x), round(of.y));
    let mut out = format!("M{}", at(&way.from));
    for piece in &way.pieces {
        let _ = match piece {
            Piece::To(to) => write!(out, "L{}", at(to)),
            Piece::Around(corner, to) => write!(out, "Q{} {}", at(corner), at(to)),
            Piece::Curve(a, b, to) => write!(out, "C{} {} {}", at(a), at(b), at(to)),
        };
    }
    out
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
