//! The graph of a program, made from its text: which nodes a text has, what goes into each, the wires
//! between them and the regions around them, where they lie, by themselves or where someone has put
//! them, and all of it as a picture, as a page beside the text, and as data.
//!
//! The text is the truth and the graph shows it, so each node and each input knows the bytes of the
//! text it stands for. Every text that can be read has a graph, also one with errors, with holes and
//! with names nobody knows: the graph gives no finding and no value, it only says what is written.
//!
//! A call is a node, and what it computes leaves it at its one output. What stands in the text as a
//! value stands in the node; where a name or another call stands, a wire comes in. A `let` gives a
//! node its name. What holds expressions of its own is a region, a node with nodes inside: a
//! definition, an island, `for-each`, `fn`, a branch. What such a region takes from outside comes in
//! through its upper edge, one input for each source, and its value leaves at its lower one. So each
//! wire lies in one region, and a region can be laid out by itself (`layout`).

mod build;
mod chosen;
mod command;
mod costs;
mod data;
pub mod diagram;
pub mod drawing;
mod face;
mod grouped;
mod hand;
mod known;
mod layout;
mod live;
pub mod look;
pub mod machine;
pub mod offers;
mod page;
mod places;
mod prefixes;
pub mod put;
mod room;
mod same;
pub mod score;
mod settle;
pub mod slide;
pub mod snap;
mod svg;
pub mod timeline;
mod touch;
mod typed;
mod values;
mod ways;
mod wrong;

use std::ops::Range;

use machine::Machine;
use timeline::Timeline;

pub use build::of_text;
pub use command::draw;
pub use costs::{cost_at, cost_in_a_word, cost_in_lines, costs, costs_in_a_line};
pub use data::json;
pub use grouped::Grouped;
pub use layout::{Layout, Point, Rect};
pub use live::live;
pub use page::page;
pub use places::{Places, beside, names};
pub use room::Opened;
pub use same::same;
pub use svg::svg;
pub use touch::Loose;
pub use typed::Field;
pub use values::{Said, in_a_word, in_lines, looked_at, values};
pub use wrong::{Faults, Wrong, wrong};

/// The graph of a text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    /// The nodes as the text is gone through, a region before what lies in it.
    pub nodes: Vec<Node>,
    /// The wires, those last that look back or lead to a name that is bound only later.
    pub wires: Vec<Wire>,
}

/// What a node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A line that divides a block, into modules (`;; ---`) or versions (`;; ===`).
    Divider,
    /// The expressions of a text on its top level: the island `main` (TICK-03).
    Main,
    /// A `defop`, or a method in an `instance`.
    Definition,
    /// A `defisland`, or an `instance` around its methods.
    Island,
    /// Any other form on the top level: a type, a declaration, `module`, `use`.
    Card,
    /// A call of an operator.
    Call,
    /// A call with an effect: `send` or `output`, or an operator with one in it (EFFECT-01).
    Effect,
    /// What reads something from outside: a Control, a port, the time.
    Source,
    /// A value that stands in the text, or a name for another one.
    Value,
    /// What a tick before gave: `prev`, `readback`.
    Before,
    /// A form around expressions of its own, such as `for-each`, `if` or `reset-when`.
    Form,
    /// One branch of a form.
    Branch,
    /// A `fn`.
    Function,
    /// An expression that stands too deep in others to be drawn, as its text.
    Text,
}

impl Kind {
    /// What it is called.
    pub fn word(self) -> &'static str {
        match self {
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
}

/// A node, or a region with nodes inside.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// What it is.
    pub kind: Kind,
    /// The region it lies in; none on the sheet.
    pub parent: Option<usize>,
    /// The nodes that lie in it, in the order of the list.
    pub inner: Vec<usize>,
    /// Whether it is a region: it has an inside, also where nothing lies in it.
    pub region: bool,
    /// The word at its head.
    pub title: String,
    /// The names that the text gives its value.
    pub names: Vec<String>,
    /// The bytes of each of them where it is bound.
    pub named_at: Vec<Range<usize>>,
    /// The node of its region with which it lies, if it has no name itself: the one in whose text it stands
    /// (ADR-0158).
    pub with: Option<usize>,
    /// What goes in, in the order of the text; at last what a region takes from outside.
    pub inputs: Vec<Input>,
    /// What else is said of it, a line each, such as its options.
    pub lines: Vec<String>,
    /// Whether it gives a value.
    pub gives: bool,
    /// Whether it keeps state from tick to tick, itself or in what it calls (PURE-01, DEFOP-19).
    pub state: bool,
    /// What it reads from outside through the operators that it calls (PURE-51). As state and effects,
    /// this is known where the operator is called by its own name, not by one that a `let` or a
    /// parameter gives it.
    pub reads: Vec<String>,
    /// The number of an effect among those of its island or definition, from 1, in the order in
    /// which they follow one another (EFFECT-14, EFFECT-15).
    pub effect: Option<u32>,
    /// The line it begins in, from 1.
    pub line: u32,
    /// The bytes of the text it stands for.
    pub range: Range<usize>,
    /// The bytes of the expression in it that gives the value: `0.5` where a `(let […] 0.5)` stands there.
    pub last: Range<usize>,
    /// The bytes of the expression whose value leaves a region at its lower edge; none where it has no such.
    pub result: Option<Range<usize>>,
    /// Whether it takes one more input behind those that it has, as `+` does.
    pub takes_more: bool,
    /// Its place in the tree of its part of the text (`read::Tree::place`); empty where it has none,
    /// as `main`.
    pub place: Vec<usize>,
    /// What stands in it when one opens it.
    pub opens: Option<Inside>,
    /// Whether it is open, so that one sees that.
    pub is_open: bool,
}

/// What stands in a node that one opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Inside {
    /// The diagram of a `states`.
    States(Machine),
    /// The score of a `Timeline`.
    Timeline(Timeline),
}

/// What goes into a node, at its upper edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    /// What the input is called: the parameter, the keyword, the name it binds inside.
    pub name: Option<String>,
    /// How it gets its value.
    pub of: Entry,
    /// What stands in the text there: the value, or what of a wire is taken, such as `.x`.
    pub written: String,
    /// The bytes of the text it stands for.
    pub range: Range<usize>,
    /// The bytes of the expression in it that gives the value: `x` where a `(let […] x)` stands there.
    pub last: Range<usize>,
    /// The bytes of the name that it binds inside, if it does.
    pub binds: Option<Range<usize>>,
    /// Whether a wire can neither be drawn to it nor be taken off it. It stands for several places of the text, which read
    /// the same name in a node that shows its text or a diagram, for the whole node, such as for a chain, or for the function
    /// that a call calls, where no gesture writes anything.
    pub fixed: bool,
}

/// How an input gets its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// The value stands in the text.
    Value,
    /// A wire comes in.
    Wire,
    /// It is open: `_`, or nothing where something is missing.
    Hole,
    /// It has a name inside the region, such as a parameter; what comes in may be a wire as well.
    Named,
    /// A wire goes through it into the region, as something inside takes a value from outside.
    Through,
}

/// An end of a wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum End {
    /// An input of a node: from outside a wire ends there, inside a region one begins.
    Input(usize, usize),
    /// The output of a node: outside a wire begins there, inside a region one ends.
    Output(usize),
}

/// What a wire carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Carries {
    /// The value of this tick.
    Value,
    /// The value that a tick before gave.
    Before,
    /// A function.
    Function,
}

/// A wire, from where a value comes to where it goes. Both ends lie in one region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wire {
    pub from: End,
    pub to: End,
    pub carries: Carries,
}

impl Graph {
    /// The region a wire lies in; none on the sheet.
    pub fn region_of(&self, wire: &Wire) -> Option<usize> {
        match wire.to {
            End::Input(node, _) => self.nodes[node].parent,
            End::Output(node) => Some(node),
        }
    }

    /// The wires that lead to a node and away from it, by their numbers. One that goes through the edge of
    /// a region goes on beyond it, and so do these.
    pub fn wires_of(&self, node: usize) -> Vec<usize> {
        let goes_on = |end: End| match end {
            End::Input(node, k) => self.nodes[node].inputs[k].of == Entry::Through,
            End::Output(_) => false,
        };
        let mut out = Vec::new();
        // The ends from which it goes on, and whether back to where a value comes from.
        let inputs = 0..self.nodes[node].inputs.len();
        let mut todo: Vec<(End, bool)> = inputs.map(|k| (End::Input(node, k), true)).collect();
        todo.push((End::Output(node), false));
        while let Some((end, is_back)) = todo.pop() {
            for (k, &Wire { from, to, .. }) in self.wires.iter().enumerate() {
                let (near, far) = if is_back { (to, from) } else { (from, to) };
                if near == end {
                    out.push(k);
                    todo.extend(goes_on(far).then_some((far, is_back)));
                }
            }
        }
        out.sort_unstable();
        // Two inputs may get theirs through one edge.
        out.dedup();
        out
    }

    /// What there is to say about a node besides what it is: the names of its value, and what it keeps, reads
    /// and does.
    pub fn says(&self, node: usize) -> Vec<String> {
        let of = &self.nodes[node];
        let mut out = Vec::new();
        if !of.names.is_empty() {
            out.push(format!("named {}", of.names.join(", ")));
        }
        if of.state {
            out.push("keeps state".to_string());
        }
        if !of.reads.is_empty() {
            out.push(format!("reads {}", of.reads.join(", ")));
        }
        out.extend(of.effect.map(|number| format!("effect {number}")));
        out
    }
}
