//! What the expressions of a program cost while it runs, at the nodes of its graph: how long each takes beside its output,
//! the more it stands out the more of a tick that is, and how many bytes go on from there where they are many. The engine
//! says what it is ([`Costs`]), and here are the marks for it, which lie over those of the drawing, and the lines that say
//! more of one of them.

use std::time::Duration;

use super::drawing::Mark;
use super::face::columns;
use super::layout::{Layout, Point};
use super::look;
use super::values::{Said, beside};
use super::{Graph, Kind};
use crate::cost::{Cost, Costs, Takes};

/// What takes less has no word, and beyond how many bytes a node says how many it hands on.
const LEAST: Duration = Duration::from_nanos(100);
const MANY: u64 = 100_000;

/// What the expression of this node costs, or all that stands in this region: in what a definition computes, for all of its
/// calls. With it stands which of the two it is.
pub fn cost_at<'c>(graph: &Graph, node: usize, costs: &'c Costs) -> Option<(&'c Cost, Takes)> {
    let of = &graph.nodes[node];
    if matches!(of.kind, Kind::Divider | Kind::Main | Kind::Card) {
        return None;
    }
    let cost = costs.at(&of.range)?;
    let is_all = of.region || of.opens.is_some();
    let takes = if is_all { cost.whole } else { cost.own };
    let is_seen = longest(&takes).0 >= LEAST || cost.gives >= MANY;
    is_seen.then_some((cost, takes))
}

/// The words beside the outputs of the nodes. What the engine says of a text that is not that of the graph has no meaning
/// here.
pub fn costs(graph: &Graph, layout: &Layout, costs: &Costs) -> Vec<Mark> {
    let mut out = Vec::new();
    for node in 0..graph.nodes.len() {
        let Some((cost, takes)) = cost_at(graph, node, costs) else {
            continue;
        };
        // What gives nothing says it where an output would be.
        let below = || Point {
            x: layout.boxes[node].x,
            y: layout.boxes[node].bottom(),
        };
        let at = layout.outputs[node].unwrap_or_else(below);
        let says = |longest| cost_in_a_word(cost, &takes, costs.tick, longest);
        out.extend(beside(graph, layout, (node, at), says));
    }
    out
}

/// How long it takes, with a `~` where that is an estimate, in no more than so many characters where that goes: the longest
/// of what the processor and the graphics card take and of how long the one waits for the other. Behind it stand the bytes
/// that it hands on, where there is room.
pub fn cost_in_a_word(cost: &Cost, takes: &Takes, tick: Duration, longest: usize) -> Said {
    let (time, of) = self::longest(takes);
    let mut text = format!("{}{}", about(takes, of == WAITS), spoken(time));
    let with = format!("{of}{text}");
    if columns(&with) <= longest {
        text = with;
    }
    if cost.gives >= MANY {
        let with = format!("{text} · {}", bytes(cost.gives));
        if columns(&with) <= longest {
            text = with;
        }
    }
    Said {
        text,
        letters: look::of_a_time_it_takes(part(time, tick)),
        field: None,
    }
}

/// What there is to say of it beside the word.
pub fn cost_in_lines(cost: &Cost, tick: Duration) -> Vec<Said> {
    let mut out = Vec::new();
    let mut put = |text: String, letters| {
        out.push(Said {
            text,
            letters,
            field: None,
        });
    };
    let quiet = look::of_a_quiet_word();
    let mut takes = |what: &str, of: &Takes| {
        put(what.to_string(), quiet);
        let times = [
            ("processor", of.cpu),
            ("graphics card", of.gpu),
            ("waits for it", of.waits),
        ];
        for (name, time) in times {
            if time >= LEAST || name == "processor" {
                let part = part(time, tick);
                let time = format!("{}{}", about(of, name == "waits for it"), spoken(time));
                let text = format!("  {name:<14}{time:>9}  {:>5.1} %", 100.0 * part);
                put(text, look::of_a_time_it_takes(part));
            }
        }
    };
    takes("in each tick, itself and what it calls:", &cost.own);
    if cost.whole != cost.own {
        takes("with all that stands in it:", &cost.whole);
    }
    if cost.own.is_an_estimate || cost.whole.is_an_estimate {
        let text = "~ an estimate: its part of what is computed at once";
        put(text.to_string(), quiet);
    }
    let moves = [
        ("it hands on", cost.gives),
        ("to the graphics card", cost.whole.up),
        ("back from it", cost.whole.down),
    ];
    for (name, count) in moves.into_iter().filter(|(_, count)| *count >= 1000) {
        let in_a_second = count as f64 / tick.as_secs_f64().max(1e-9);
        let text = format!(
            "{name} {}, {} a second",
            bytes(count),
            bytes(in_a_second as u64)
        );
        put(text, look::of_a_value());
    }
    out
}

/// What a tick takes altogether.
pub fn costs_in_a_line(costs: &Costs) -> String {
    let beside = |of: Duration| match of >= LEAST {
        true => format!(" ({} in no node)", spoken(of)),
        false => String::new(),
    };
    let mut text = format!(
        "processor {}{}",
        spoken(costs.cpu),
        beside(costs.cpu_beside)
    );
    if let Some(gpu) = costs.gpu.filter(|of| !of.is_zero()) {
        let beside = beside(costs.gpu_beside.unwrap_or_default());
        text += &format!(" · graphics card {}{beside}", spoken(gpu));
    }
    if costs.waits >= LEAST {
        text += &format!(" · waits {}", spoken(costs.waits));
    }
    if costs.down >= MANY {
        text += &format!(" · {} back", bytes(costs.down));
    }
    text + &format!(" · of {}", spoken(costs.tick))
}

const WAITS: &str = "waits ";

/// The longest of the times that it takes, with the word that says which one it is.
fn longest(of: &Takes) -> (Duration, &'static str) {
    let of = [(of.cpu, ""), (of.gpu, "gpu "), (of.waits, WAITS)];
    // Of two that are as long the first.
    let longest = of.into_iter().rev().max_by_key(|(time, _)| *time);
    longest.unwrap_or_default()
}

/// The sign before a time that is an estimate, which that of waiting never is.
fn about(of: &Takes, waits: bool) -> &'static str {
    if of.is_an_estimate && !waits { "~" } else { "" }
}

fn part(of: Duration, tick: Duration) -> f64 {
    of.as_secs_f64() / tick.as_secs_f64().max(1e-9)
}

/// A time with up to three digits.
fn spoken(of: Duration) -> String {
    let ms = of.as_secs_f64() * 1000.0;
    let (number, unit) = if ms < 1.0 {
        (ms * 1000.0, "µs")
    } else {
        (ms, "ms")
    };
    format!("{} {unit}", digits(number))
}

/// So many bytes, as disks and networks count them.
fn bytes(of: u64) -> String {
    let units = ["B", "kB", "MB", "GB", "TB"];
    let mut number = of as f64;
    let mut unit = 0;
    while number >= 999.5 && unit + 1 < units.len() {
        (number, unit) = (number / 1000.0, unit + 1);
    }
    match unit {
        0 => format!("{of} B"),
        _ => format!("{} {}", digits(number), units[unit]),
    }
}

fn digits(number: f64) -> String {
    let behind = match number {
        ..99.95 => 1,
        _ => 0,
    };
    format!("{number:.behind$}")
}
