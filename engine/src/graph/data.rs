//! The graph as data, for a tool that draws it itself or a program that asks what a text has.

use super::layout::Point;
use super::machine::Machine;
use super::timeline::{Timeline, Track};
use super::{Carries, End, Entry, Graph, Inside, Layout, Node};
use crate::json::Json;

/// The graph with its places: the nodes in the order of the text, each named by its number in the
/// list, and the wires between them. Places are counted from the upper left corner, in the unit of
/// the picture.
pub fn json(graph: &Graph, layout: &Layout) -> Json {
    let nodes = graph.nodes.iter().enumerate();
    let wires = graph.wires.iter().zip(&layout.paths);
    Json::object([
        ("width", length(layout.width)),
        ("height", length(layout.height)),
        ("nodes", Json::list(nodes, |(k, of)| node(k, of, layout))),
        (
            "wires",
            Json::list(wires, |(wire, path)| {
                let carries = match wire.carries {
                    Carries::Value => "value",
                    Carries::Before => "before",
                    Carries::Function => "function",
                };
                Json::object([
                    ("from", end(wire.from)),
                    ("to", end(wire.to)),
                    ("carries", text(carries)),
                    ("path", Json::list(&path.points, point)),
                ])
            }),
        ),
    ])
}

fn node(number: usize, of: &Node, layout: &Layout) -> Json {
    let at = layout.boxes[number];
    let inputs = of.inputs.iter().zip(&layout.pins[number]);
    let mut entries = vec![
        ("node", count(number)),
        ("kind", text(of.kind.word())),
        ("title", text(&of.title)),
        ("names", Json::list(&of.names, |name| text(name))),
        ("in", of.parent.map_or(Json::Null, count)),
        ("region", Json::Bool(of.region)),
        (
            "inputs",
            Json::list(inputs, |(input, pin)| {
                let how = match input.of {
                    Entry::Value => "value",
                    Entry::Wire => "wire",
                    Entry::Hole => "hole",
                    Entry::Named => "named",
                    Entry::Through => "through",
                };
                Json::object([
                    ("name", input.name.as_deref().map_or(Json::Null, text)),
                    ("of", text(how)),
                    ("written", text(&input.written)),
                    ("from", count(input.range.start)),
                    ("to", count(input.range.end)),
                    ("at", pin.as_ref().map_or(Json::Null, point)),
                ])
            }),
        ),
        ("lines", Json::list(&of.lines, |line| text(line))),
        ("gives", Json::Bool(of.gives)),
        ("state", Json::Bool(of.state)),
        ("reads", Json::list(&of.reads, |name| text(name))),
    ];
    match &of.opens {
        Some(Inside::States(machine)) => entries.push(("states", states(machine))),
        Some(Inside::Timeline(timeline)) => entries.push(("timeline", score(timeline))),
        None => {}
    }
    if let Some(number) = of.effect {
        entries.push(("effect", Json::Int(number.into())));
    }
    entries.extend([
        ("line", Json::Int(of.line.into())),
        ("from", count(of.range.start)),
        ("to", count(of.range.end)),
        ("x", length(at.x)),
        ("y", length(at.y)),
        ("width", length(at.width)),
        ("height", length(at.height)),
        (
            "out",
            layout.outputs[number].as_ref().map_or(Json::Null, point),
        ),
    ]);
    Json::object(entries)
}

/// The diagram of a `states`: its boxes, each with the number of the one around it, and an arrow for each line, from and
/// to a box by its number, or `null` where it leads away from all or the text does not say where to. `says` is what the
/// box does not say of its goal.
fn states(of: &Machine) -> Json {
    let number = |of: Option<usize>| of.map_or(Json::Null, count);
    Json::object([
        (
            "boxes",
            Json::list(&of.states, |state| {
                Json::object([
                    ("title", text(&state.title)),
                    ("in", number(state.around)),
                    ("from", count(state.range.start)),
                    ("to", count(state.range.end)),
                ])
            }),
        ),
        (
            "arrows",
            Json::list(&of.lines, |line| {
                Json::object([
                    ("of", number(line.from)),
                    ("goal", number(line.to)),
                    ("back", Json::Bool(line.is_back)),
                    ("words", text(&line.words)),
                    ("says", line.goal.as_deref().map_or(Json::Null, text)),
                    ("from", count(line.range.start)),
                    ("to", count(line.range.end)),
                ])
            }),
        ),
        ("start", number(of.start)),
    ])
}

/// The score of a `Timeline`, its times in seconds, and `null` where a Clip has no end. `others` is the text of what is
/// written in another way than the rules say.
fn score(of: &Timeline) -> Json {
    let time = |of: f64| Json::Number(format!("{of:?}"));
    let track = |track: &Track| {
        Json::object([
            ("name", text(&track.name)),
            (
                "keys",
                Json::list(&track.keys, |key| {
                    Json::object([
                        ("at", time(key.at)),
                        ("value", text(&key.value)),
                        ("ease", text(key.ease.word())),
                        ("from", count(key.range.start)),
                        ("to", count(key.range.end)),
                    ])
                }),
            ),
            (
                "clips",
                Json::list(&track.clips, |clip| {
                    Json::object([
                        ("source", text(&clip.source)),
                        ("at", time(clip.from)),
                        ("until", clip.until.map_or(Json::Null, time)),
                        ("starts", time(clip.starts)),
                        ("fadeIn", time(clip.fade_in)),
                        ("fadeOut", time(clip.fade_out)),
                        ("from", count(clip.range.start)),
                        ("to", count(clip.range.end)),
                    ])
                }),
            ),
        ])
    };
    Json::object([
        ("tracks", Json::list(&of.tracks, track)),
        (
            "loops",
            Json::list(&of.loops, |of| Json::List(vec![time(of.from), time(of.to)])),
        ),
        (
            "markers",
            Json::list(&of.markers, |of| {
                Json::object([("name", text(&of.name)), ("at", time(of.at))])
            }),
        ),
        ("others", Json::list(&of.others, |of| text(of))),
    ])
}

/// An end of a wire: the node, and the number of its input or `null` for its output.
fn end(of: End) -> Json {
    let (node, input) = match of {
        End::Input(node, k) => (node, count(k)),
        End::Output(node) => (node, Json::Null),
    };
    Json::object([("node", count(node)), ("input", input)])
}

fn point(of: &Point) -> Json {
    Json::List(vec![length(of.x), length(of.y)])
}

fn text(of: &str) -> Json {
    Json::Text(of.to_string())
}

fn count(of: usize) -> Json {
    Json::Int(of as i64)
}

fn length(of: f64) -> Json {
    Json::Number(format!("{of:.1}"))
}
