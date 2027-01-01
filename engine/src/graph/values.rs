//! What the expressions of a program give while it runs, at the nodes of its graph: a short word beside the output of each,
//! where the wire begins that carries it. So it never lies over a value that stands in the text. The engine says what
//! there is to see ([`Looked`]), and here are the marks for it, which lie over those of the drawing, and the lines that say
//! more of one of them.

use std::cmp::Reverse;
use std::time::Duration;

use super::drawing::{Mark, Word};
use super::face::{columns, short, small};
use super::layout::{Layout, Point, Rect};
use super::look::{self, Colour, Letters};
use super::{Graph, Kind};
use crate::Value;
use crate::civil;
use crate::glance::{Glance, Looked, Many};
use crate::island::SECOND;

/// How many characters such a word has at least and at most.
const SHORTEST: usize = 4;
const LONGEST: usize = 22;

/// From the output of a node to its word, and how high the word is.
const BESIDE: f64 = 6.0;
const BELOW: f64 = 3.0;
const HEIGHT: f64 = 13.0;
/// How large the field of a colour is.
const FIELD: f64 = 9.0;

/// For how long an expression that is not computed still shows what it gave: many are only every few ticks.
const STAYS: Duration = Duration::from_secs(1);

/// How many characters a line has that says more, and how many of them there are.
const LONGEST_LINE: usize = 56;
const LINES: usize = 20;

/// What is said of an expression, and how it is meant.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub text: String,
    pub letters: Letters,
    /// The colour that it gives, if it is one.
    pub field: Option<Colour>,
}

/// What there is to see of the expression of this node, if there is something.
pub fn looked_at<'l>(graph: &Graph, node: usize, values: &'l [Looked]) -> Option<&'l Looked> {
    let of = &graph.nodes[node];
    let is_an_expression = matches!(
        of.kind,
        Kind::Call | Kind::Source | Kind::Value | Kind::Before | Kind::Form | Kind::Text
    );
    // A `states` says in its own way what it holds.
    if !is_an_expression || !of.gives || of.opens.is_some() {
        return None;
    }
    // A stage of a `|>` has only a beginning.
    let find = |end: usize| {
        let place = (of.range.start, Reverse(end));
        let k = values.binary_search_by_key(&place, |of| (of.at.start, Reverse(of.at.end)));
        k.ok()
    };
    let looked = &values[find(of.range.end).or_else(|| find(of.range.start))?];
    let is_silent = matches!(
        &looked.gives,
        Some(Glance::Value(Value::Unit) | Glance::Other("fn"))
    );
    (!is_silent || looked.lacks.is_some()).then_some(looked)
}

/// The words beside the outputs of the nodes. What the engine says of a text that is not that of the graph has no meaning
/// here.
pub fn values(graph: &Graph, layout: &Layout, values: &[Looked]) -> Vec<Mark> {
    let mut out = Vec::new();
    if values.is_empty() {
        return out;
    }
    for node in 0..graph.nodes.len() {
        let (Some(at), Some(looked)) = (layout.outputs[node], looked_at(graph, node, values))
        else {
            continue;
        };
        out.extend(beside(graph, layout, (node, at), |longest| {
            in_a_word(looked, longest)
        }));
    }
    out
}

/// The marks of a word beside this output of a node; it is told how many characters there is room for.
pub(super) fn beside(
    graph: &Graph,
    layout: &Layout,
    (node, at): (usize, Point),
    says: impl FnOnce(usize) -> Said,
) -> Vec<Mark> {
    let mut out = Vec::new();
    let place = Rect {
        x: at.x + BESIDE,
        y: at.y + BELOW,
        width: 0.0,
        height: HEIGHT,
    };
    let room = room(graph, layout, node, &place);
    let longest = (room / look::SMALL) as usize;
    let said = says(longest.clamp(SHORTEST, LONGEST));
    let field = said.field.map_or(0.0, |_| FIELD + 3.0);
    let width = field + small(&said.text);
    let plate = Rect {
        x: place.x - 2.0,
        width: width + 4.0,
        ..place
    };
    out.push(Mark::Plate(plate, 3.0, look::of_the_place_of_a_value()));
    if let Some(colour) = said.field {
        let field = Rect {
            x: place.x,
            y: place.y + (HEIGHT - FIELD) / 2.0,
            width: FIELD,
            height: FIELD,
        };
        out.push(Mark::Plate(field, 2.0, look::of_a_field(colour)));
    }
    if !said.text.is_empty() {
        out.push(Mark::Word(Word {
            at: Point {
                x: place.x + field,
                y: place.y + HEIGHT - 3.5,
            },
            is_the_end: false,
            letters: said.letters,
            text: said.text,
        }));
    }
    out
}

/// How much room there is to the right of this place, up to what stands beside the node in its region.
fn room(graph: &Graph, layout: &Layout, node: usize, place: &Rect) -> f64 {
    let parent = graph.nodes[node].parent;
    let Some(parent) = parent else {
        return f64::INFINITY;
    };
    let meets = |top: f64, bottom: f64| top < place.bottom() && place.y < bottom;
    let mut ends = layout.boxes[parent].right();
    for &other in graph.nodes[parent].inner.iter().filter(|&&of| of != node) {
        let of = &layout.boxes[other];
        if of.right() > place.x && meets(of.y, of.bottom()) {
            ends = ends.min(of.x.max(place.x));
        }
        if let Some(output) = layout.outputs[other]
            && output.x > place.x
            && meets(output.y, output.y + BELOW + HEIGHT)
        {
            ends = ends.min(output.x);
        }
    }
    ends - place.x - 4.0
}

/// Whether it gives events, also where one knows no more of it than which came.
fn gives_events(of: &Looked) -> bool {
    match &of.gives {
        Some(gives) => matches!(gives, Glance::Many(Many::Events, ..)),
        None => matches!(of.came, Some((Glance::Many(..), _))),
    }
}

/// What an expression gives, in no more than so many characters.
pub fn in_a_word(of: &Looked, longest: usize) -> Said {
    let quiet = |text: &str| Said {
        text: text.to_string(),
        letters: look::of_a_quiet_word(),
        field: None,
    };
    if of.rests.is_some_and(|rests| rests >= STAYS) {
        return quiet("off");
    }
    if of.lacks.is_some() && of.places == 0 {
        let is_open = of.lacks.as_ref().is_some_and(|(text, _)| text == "_");
        return Said {
            text: if is_open { "_" } else { "none" }.to_string(),
            letters: look::of_a_missing_value(),
            field: None,
        };
    }
    if gives_events(of) {
        let Some((Glance::Many(_, _, events), ago)) = &of.came else {
            return quiet("·");
        };
        let last = events.last().map(|event| glance(event, longest));
        return Said {
            text: last.unwrap_or_default(),
            letters: look::of_an_event(*ago),
            field: None,
        };
    }
    let Some(gives) = &of.gives else {
        return quiet("off");
    };
    let times = match of.more {
        true => format!("×{}+", of.places),
        false => format!("×{}", of.places),
    };
    let is_the_only_one = of.places <= 1 && !of.more;
    let text = match of.range {
        _ if is_the_only_one => glance(gives, longest),
        Some(range) => between(&times, range, longest).unwrap_or(times),
        None if of.places == 1 => {
            let left = longest.saturating_sub(columns(&times) + 1);
            match left >= SHORTEST {
                true => format!("{times} {}", glance(gives, left)),
                false => times,
            }
        }
        None => times,
    };
    // Most of them are false most of the time.
    if is_the_only_one && *gives == Glance::Value(Value::Bool(false)) {
        // Or it was true a moment ago, between two looks.
        return match of.came {
            Some((_, ago)) if ago < STAYS => Said {
                text: "true".to_string(),
                letters: look::of_an_event(ago),
                field: None,
            },
            _ => quiet("false"),
        };
    }
    let field = match gives {
        Glance::Colour(of) => Some(on_a_screen(*of)),
        _ => None,
    };
    let field = field.filter(|_| is_the_only_one);
    Said {
        text: if field.is_some() {
            String::new()
        } else {
            short(&text, longest)
        },
        letters: look::of_a_value(),
        field,
    }
}

/// Between which numbers they lie, with how many there are where there is room for that, too: a number with a few digits says
/// more than how many there are.
fn between(times: &str, [least, most]: [f64; 2], longest: usize) -> Option<String> {
    let range = |digits: usize| {
        let [least, most] = [least, most].map(|x| number(x, digits));
        if least == most {
            least
        } else {
            format!("{least}…{most}")
        }
    };
    let digits = || (3..=longest.min(9)).rev();
    let with_times = digits().map(|k| (k, format!("{times} {}", range(k))));
    let alone = digits().map(|k| (k, range(k)));
    let fits = |of: &(usize, String)| columns(&of.1) <= longest;
    let with_times = with_times.filter(|(k, _)| *k > SHORTEST).find(fits);
    let found = with_times.or_else(|| alone.into_iter().find(fits));
    found.map(|(_, text)| text)
}

/// What there is to say of it beside the word: all fields of a record, the first elements of a list, why there is no value.
pub fn in_lines(of: &Looked) -> Vec<Said> {
    let mut out = Vec::new();
    let mut put = |text: String, letters: Letters| {
        out.push(Said {
            text: short_of(&text, LONGEST_LINE),
            letters,
            field: None,
        });
    };
    let (value, quiet) = (look::of_a_value(), look::of_a_quiet_word());
    if let Some(rests) = of.rests.filter(|rests| *rests >= STAYS) {
        put(format!("not computed for {}", spoken(rests)), quiet);
    }
    if let Some((text, places)) = &of.lacks {
        let text = if text == "_" { "a hole" } else { text };
        let places = if *places > 1 {
            format!(" ×{places}")
        } else {
            String::new()
        };
        put(
            format!("no value{places}: {text}"),
            look::of_a_missing_value(),
        );
    }
    let more = if of.more { ", there may be more" } else { "" };
    if of.places > 1 || of.places == 1 && of.more {
        put(
            match of.places {
                1 => format!("in 1 place{more}"),
                places => format!("in {places} places{more}"),
            },
            quiet,
        );
        if let Some([least, most]) = of.range {
            let [least, most] = [least, most].map(|x| number(x, 12));
            put(format!("from {least} to {most}"), value);
        }
        if of.places > 1 {
            put("in the first of them:".to_string(), quiet);
        }
    } else if of.rests.is_some_and(|rests| rests >= STAYS) && of.gives.is_some() {
        put("it gave last:".to_string(), quiet);
    }
    if let Some((Glance::Value(Value::Bool(true)), ago)) = &of.came {
        put(format!("true {} ago", spoken(*ago)), quiet);
    }
    let gives = match &of.came {
        _ if !gives_events(of) => of.gives.as_ref(),
        Some((came, ago)) => {
            put(format!("events, {} ago:", spoken(*ago)), quiet);
            Some(came)
        }
        None => {
            put("no event seen yet".to_string(), quiet);
            None
        }
    };
    for text in gives.map(lines_of).unwrap_or_default() {
        put(text, value);
    }
    if out.len() > LINES {
        let more = out.len() + 1 - LINES;
        out.truncate(LINES - 1);
        out.push(Said {
            text: format!("and {more} lines more"),
            letters: quiet,
            field: None,
        });
    }
    out
}

fn lines_of(of: &Glance) -> Vec<String> {
    let all = |of: &Glance| glance(of, LONGEST_LINE);
    match of {
        Glance::Record(name, fields, more) => {
            let widest = fields.iter().map(|(name, _)| columns(name)).max();
            let widest = widest.unwrap_or(0).min(16);
            let lines = fields.iter().map(|(name, of)| {
                let apart = " ".repeat(widest.saturating_sub(columns(name)));
                format!("{name}{apart}  {}", all(of))
            });
            let more = (*more > 0).then(|| format!("and {more} more"));
            [name.clone()]
                .into_iter()
                .chain(lines)
                .chain(more)
                .collect()
        }
        Glance::Many(kind, length, first) => {
            let what = match kind {
                Many::List => "elements",
                Many::Map => "entries",
                Many::Pool => "in the pool",
                Many::Events => "events",
                Many::Points => "points",
                Many::Clips => "clips",
            };
            let head = Some(format!("{length} {what}"));
            let more = length - first.len();
            let more = (more > 0 && !first.is_empty()).then_some(more);
            if *kind == Many::Events {
                let before = more.map(|more| format!("{more} before these"));
                return before.into_iter().chain(first.iter().map(all)).collect();
            }
            let more = more.map(|more| format!("and {more} more"));
            head.into_iter()
                .chain(first.iter().map(all))
                .chain(more)
                .collect()
        }
        Glance::Colour([red, green, blue, opacity]) => {
            let names = ["red", "green", "blue", "opacity"];
            let parts = names.into_iter().zip([red, green, blue, opacity]);
            parts
                .map(|(name, x)| format!("{name:7}  {}", number(f64::from(*x), 9)))
                .collect()
        }
        Glance::Value(Value::Float(x)) => vec![format!("{x:?}")],
        of => vec![all(of)],
    }
}

/// A value in no more than about so many characters.
fn glance(of: &Glance, longest: usize) -> String {
    match of {
        Glance::Value(of) => value(of, longest),
        Glance::Numbers(parts) => {
            let each = (longest / parts.len().max(1)).saturating_sub(1).max(3);
            spaced(parts.iter().map(|of| value(of, each)))
        }
        Glance::Colour(parts) => {
            let each = (longest / 4).saturating_sub(1).max(3);
            spaced(parts.iter().map(|&x| number(f64::from(x), each)))
        }
        Glance::Record(name, fields, _) if name == "Pair" => {
            spaced(fields.iter().map(|(_, of)| glance(of, longest / 2)))
        }
        Glance::Record(name, ..) => name.clone(),
        Glance::Case(name, payload) => {
            let left = longest.saturating_sub(columns(name) + 1);
            let payload = payload.iter().map(|of| glance(of, left));
            spaced([name.clone()].into_iter().chain(payload))
        }
        Glance::Many(_, length, first) => {
            let mut text = format!("[{length}]");
            for (k, of) in first.iter().enumerate() {
                let next = glance(of, 5);
                let rest = if k + 1 < *length { 1 } else { 0 };
                if columns(&text) + 1 + columns(&next) + rest > longest {
                    return match k {
                        0 => text,
                        _ => text + "…",
                    };
                }
                text = format!("{text} {next}");
            }
            match first.len() < *length && !first.is_empty() {
                true => text + "…",
                false => text,
            }
        }
        Glance::Picture(size) => sides(size),
        Glance::Other("Audio") => "sound".to_string(),
        Glance::Other("Layout") => "letters".to_string(),
        Glance::Other(name) => (*name).to_string(),
        Glance::Deeper => "…".to_string(),
    }
}

fn spaced(parts: impl Iterator<Item = String>) -> String {
    parts.collect::<Vec<_>>().join(" ")
}

fn sides(size: &[u32]) -> String {
    let sides: Vec<String> = size.iter().map(u32::to_string).collect();
    sides.join("×")
}

fn value(of: &Value, longest: usize) -> String {
    match of {
        Value::Int(n) => number(f64::from(*n), longest),
        Value::Float(x) => number(f64::from(*x), longest),
        Value::Bool(is_so) => is_so.to_string(),
        Value::String(text) => format!("\"{}\"", short(text, longest.saturating_sub(2).max(1))),
        Value::Keyword(text) => text.clone(),
        Value::Size(size) => sides(size),
        Value::ShowTime(units) => seconds(*units),
        Value::Duration(units) => seconds(i128::from(*units)),
        Value::Civil(of, count) => civil::shown(*of, *count),
        Value::Id(_) => "id".to_string(),
        _ => "…".to_string(),
    }
}

/// A time of the show, or how long one lasts.
fn seconds(units: i128) -> String {
    format!("{} s", number(units as f64 / SECOND as f64, 7))
}

/// A number with four digits that count, and in no more than so many characters where that goes. A whole number has all of
/// its digits, as long as there is room.
fn number(x: f64, longest: usize) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN"
        } else if x > 0.0 {
            "∞"
        } else {
            "-∞"
        }
        .to_string();
    }
    let longest = longest.max(3);
    if x == x.trunc() && x.abs() < 1e10 {
        let whole = format!("{x:.0}");
        if whole.len() <= longest {
            return whole;
        }
    }
    let size = x.abs();
    let digits = if x == 0.0 {
        0
    } else {
        size.log10().floor() as i32
    };
    if (-4..7).contains(&digits) {
        let before = digits.max(0) as usize + 1 + usize::from(x < 0.0);
        let behind = (3 - digits).max(0) as usize;
        let behind = behind.min(longest.saturating_sub(before + 1));
        // What would be left of a small one is no more than zeros.
        if before <= longest && (digits >= 0 || behind as i32 >= -digits) {
            let text = format!("{x:.behind$}");
            return match behind {
                0 => text,
                _ => text.trim_end_matches('0').trim_end_matches('.').to_string(),
            };
        }
    }
    let behind = longest.saturating_sub(5).min(3);
    format!("{x:.behind$e}")
}

/// A line no longer than this; what stands apart in it stays apart.
fn short_of(text: &str, longest: usize) -> String {
    match columns(text) <= longest {
        true => text.to_string(),
        false => short(text, longest),
    }
}

/// A time as one says it.
fn spoken(time: Duration) -> String {
    match time.as_secs() {
        0..60 => format!("{}.{} s", time.as_secs(), time.subsec_millis() / 100),
        60..3600 => format!("{} min", time.as_secs() / 60),
        _ => format!("{} h", time.as_secs() / 3600),
    }
}

/// How a screen shows a colour that is counted in light: without its opacity.
fn on_a_screen([red, green, blue, opacity]: [f32; 4]) -> Colour {
    let part = |x: f32| {
        let x = if opacity > 0.0 { x / opacity } else { x };
        let x = x.clamp(0.0, 1.0);
        let x = match x <= 0.003_130_8 {
            true => 12.92 * x,
            false => 1.055 * x.powf(1.0 / 2.4) - 0.055,
        };
        (255.0 * x).round() as u8
    };
    Colour(part(red), part(green), part(blue))
}
