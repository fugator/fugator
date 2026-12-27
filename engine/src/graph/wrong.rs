//! Where in the graph an error of the program stands, so that one sees it there.
//!
//! The checker names the line of a finding, and a line can hold many nodes. So it is asked about a text in
//! which each expression begins a line of its own: what a program means does not hang on its line breaks.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

use super::{Carries, End, Entry, Graph, Wire};
use crate::edit::module_at;
use crate::{Program, block, findings_of, read};

/// An error, and the bytes of the expression at which the checker finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong {
    pub code: String,
    pub range: Range<usize>,
}

/// The errors of a program, in the order of its text. There are none where the engine does not know a part of
/// the program, and in one of several versions.
pub fn wrong(program: &Program<'_>) -> Vec<Wrong> {
    judged(program).map_or(Vec::new(), |of| of.errors)
}

/// What the checker says of a program.
pub(super) struct Judged {
    pub(super) errors: Vec<Wrong>,
    /// The bytes of each expression, in no order.
    pub(super) expressions: Vec<Range<usize>>,
}

/// What the checker says of a program; none where it cannot be read or the engine does not know a part of it, and in
/// one of several versions.
pub(super) fn judged(program: &Program<'_>) -> Option<Judged> {
    let (text, begins) = a_line_for_each(program.text)?;
    let Program { size, .. } = *program;
    let found = findings_of(&Program { text: &text, size })?.into_iter();
    let errors = found.filter(|of| of.is_error()).filter_map(|of| {
        let range = begins.get(&of.line)?.clone();
        Some(Wrong {
            code: of.code,
            range,
        })
    });
    Some(Judged {
        errors: errors.collect(),
        expressions: begins.into_values().collect(),
    })
}

/// The text with a line break before each expression, and which of them begins which line; none where it cannot
/// be read.
fn a_line_for_each(text: &str) -> Option<(String, HashMap<u32, Range<usize>>)> {
    let mut written = String::new();
    let mut begins = HashMap::new();
    let mut line = 1;
    let mut at = 0;
    let mut put = |piece: &str| {
        written += piece;
        line += u32::try_from(piece.matches('\n').count()).ok()?;
        Some(line)
    };
    while at < text.len() {
        let module = module_at(text, at).ok()?;
        put(&text[at..module.start])?;
        at = module.start;
        let tree = read::read(&text[module.clone()]).ok()?;
        for node in tree.nodes() {
            let own = node.range();
            let range = own.start + module.start..own.end + module.start;
            put(&text[at..range.start])?;
            begins.insert(put("\n")?, range.clone());
            at = range.start;
        }
        put(&text[at..module.end])?;
        at = module.end;
        // The line between two modules.
        let rest = &text[at..];
        let between = rest.split_inclusive('\n').next().unwrap_or_default();
        if block::divides(between) {
            put(between)?;
            at += between.len();
        }
    }
    Some((written, begins))
}

/// What of a graph is wrong, by its numbers, with the codes of the errors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Faults {
    pub nodes: BTreeMap<usize, BTreeSet<String>>,
    pub wires: BTreeMap<usize, BTreeSet<String>>,
}

impl Graph {
    /// Where these errors stand: at the wire that comes in where the expression is wrong, at those of the circle
    /// where a name needs its own value (CYCLE-01), and else at the innermost node that holds it.
    pub fn faults(&self, errors: &[Wrong]) -> Faults {
        let mut ends: HashMap<&Range<usize>, Vec<End>> = HashMap::new();
        for (node, of) in self.nodes.iter().enumerate() {
            let inputs = of.inputs.iter().enumerate();
            let inputs = inputs.filter(|(_, input)| input.of != Entry::Through);
            // The value of a `let` can be wrong at its last expression and as a whole.
            let inputs = inputs.flat_map(|(k, input)| {
                let end = End::Input(node, k);
                [(&input.range, end), (&input.last, end)]
            });
            let result = of.result.iter().map(|range| (range, End::Output(node)));
            for (range, end) in inputs.chain(result) {
                ends.entry(range).or_default().push(end);
            }
        }
        let mut faults = Faults::default();
        for Wrong { code, range } in errors {
            let ends = ends.get(range).map_or(&[][..], Vec::as_slice);
            let into = |wire: &usize| ends.contains(&self.wires[*wire].to);
            let mut wires: Vec<usize> = (0..self.wires.len()).filter(into).collect();
            let mut node = None;
            if let Some(named) = (self.nodes.iter()).position(|of| of.named_at.contains(range)) {
                wires = self.circle(named);
                node = wires.is_empty().then_some(named);
            } else if wires.is_empty() {
                let holds = |node: &usize| {
                    let own = &self.nodes[*node].range;
                    own.start <= range.start && range.end <= own.end
                };
                // What lies in a region stands behind it in the list.
                node = (0..self.nodes.len()).rev().find(holds);
            }
            for wire in wires {
                faults.wires.entry(wire).or_default().insert(code.clone());
            }
            if let Some(node) = node {
                faults.nodes.entry(node).or_default().insert(code.clone());
            }
        }
        faults
    }

    /// The wires through which a node needs its own value in the same tick.
    fn circle(&self, node: usize) -> Vec<usize> {
        let now = |wire: &Wire| wire.carries != Carries::Before;
        let of = |end: End| match end {
            End::Input(node, _) | End::Output(node) => node,
        };
        let reached = |is_back: bool| {
            let mut met = HashSet::from([node]);
            let mut todo = vec![node];
            while let Some(at) = todo.pop() {
                for wire in self.wires.iter().filter(|wire| now(wire)) {
                    let (from, to) = (of(wire.from), of(wire.to));
                    let (near, far) = if is_back { (to, from) } else { (from, to) };
                    if near == at && met.insert(far) {
                        todo.push(far);
                    }
                }
            }
            met
        };
        let (before, behind) = (reached(true), reached(false));
        let is_on_it = |end: End| before.contains(&of(end)) && behind.contains(&of(end));
        let wires = self.wires.iter().enumerate();
        let wires = wires.filter(|(_, wire)| now(wire) && is_on_it(wire.from) && is_on_it(wire.to));
        wires.map(|(k, _)| k).collect()
    }
}
