//! What one sees in the graph of a program while it runs: which state each `states` holds and for how long, the arrow of
//! the line that it took last, and where on its `Timeline` each `playhead` stands. The engine says it ([`Seen`]), and here
//! are the marks for it, which lie over those of the drawing. A `states` says its state in the row that its face keeps free
//! for it, but not where a box of its diagram does.

use std::collections::BTreeMap;
use std::time::Duration;

use super::diagram::Diagram;
use super::drawing::{Mark, Word};
use super::face::{Shown, in_its_row};
use super::layout::Layout;
use super::look;
use super::machine::{Machine, title_of};
use super::{Graph, Inside};
use crate::play::{Held, Seen};

/// What the program shows of itself, over the graph where it lies so. What the engine says of a text that is not that of
/// the graph has no meaning here.
pub fn live(graph: &Graph, layout: &Layout, seen: &Seen) -> Vec<Mark> {
    let mut of_each: BTreeMap<usize, Vec<&Held>> = BTreeMap::new();
    for of in &seen.states {
        of_each.entry(of.at).or_default().push(of);
    }
    let mut out = Vec::new();
    for (k, node) in graph.nodes.iter().enumerate() {
        if let Some((place, Shown::Timeline(score))) = layout.shown(k) {
            let heads = seen.heads.iter().filter(|of| of.at == node.range.start);
            let heads = heads.map(|of| Mark::Line(score.head(of.time), look::of_a_head_of_time()));
            out.extend(heads.map(|mark| mark.moved(place)));
        }
        let (Some(Inside::States(machine)), Some(held)) =
            (&node.opens, of_each.get(&node.range.start))
        else {
            continue;
        };
        let held = match layout.shown(k) {
            Some((place, Shown::States(diagram))) => {
                let (marks, others) = lights(machine, diagram, held);
                out.extend(marks.into_iter().map(|mark| mark.moved(place)));
                others
            }
            _ => held.clone(),
        };
        if let (Some(first), Some((at, longest))) = (held.first(), layout.row_for_a_state(k)) {
            // It says what the first context holds, and in how many the state is the same.
            let alike = held.iter().filter(|of| of.state == first.state).count();
            let contexts = in_all(alike, held.len());
            let (state, time) = (title_of(&first.state), spoken(first.time));
            out.push(Mark::Word(Word {
                at,
                is_the_end: false,
                letters: look::of_what_holds(),
                text: in_its_row(&state, &time, &contexts, longest),
            }));
        }
    }
    out
}

/// The boxes of the states that hold, each with its time, and the arrows of the lines that were taken a moment ago; and what
/// else is held, for which the text says no box.
fn lights<'h>(
    machine: &Machine,
    diagram: &Diagram,
    held: &[&'h Held],
) -> (Vec<Mark>, Vec<&'h Held>) {
    let mut out = Vec::new();
    for (line, way) in machine.lines.iter().zip(&diagram.arrows) {
        let taken = held.iter().filter_map(|of| of.taken);
        let taken = taken.filter(|(at, _)| *at == line.range.start);
        let ink = taken
            .map(|(_, ago)| ago)
            .min()
            .and_then(|ago| look::of_a_taken_arrow(ago, line.is_back));
        out.extend(ink.map(|ink| Mark::Line(way.clone(), ink)));
    }
    let mut lit: BTreeMap<usize, Vec<&Held>> = BTreeMap::new();
    let mut others = Vec::new();
    for &of in held {
        let states = machine.holding(&of.state);
        if states.is_empty() {
            others.push(of);
        }
        for state in states {
            lit.entry(state).or_default().push(of);
        }
    }
    for (state, held) in lit {
        let time = spoken(held[0].time) + &in_all(held.len(), held.len());
        out.extend(diagram.lit(state, &time));
    }
    (out, others)
}

/// In how many contexts something is so, of all in which the form runs; nothing where that is one.
fn in_all(so: usize, all: usize) -> String {
    match all {
        1 => String::new(),
        _ if so == all => format!(" ×{all}"),
        _ => format!(" {so} of {all}"),
    }
}

/// A time in seconds, or from a minute on as a clock says it.
fn spoken(time: Duration) -> String {
    let seconds = time.as_secs();
    match (seconds / 3600, seconds / 60 % 60, seconds % 60) {
        (0, 0, _) => format!("{}.{} s", seconds, time.subsec_millis() / 100),
        (0, minutes, seconds) => format!("{minutes}:{seconds:02}"),
        (hours, minutes, seconds) => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}
