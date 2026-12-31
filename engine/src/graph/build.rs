//! From the text to the graph: which nodes, inputs, regions and wires a text has.
//!
//! What a name means and which body an expression stands in says `meaning`. Here each expression
//! becomes a node of the region it is computed in, or, where the text gives its value, a value at the
//! input it goes to. No name of a wire is kept in the graph but the one the text gives: a call in a
//! call is two nodes with a wire between them, and a `let` around them is no node at all.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use super::known::{
    SIGNS, Text, is_a_time, is_an_effect, reading, reads_outside, takes_any_number,
};
use super::machine::Machine;
use super::timeline::Timeline;
use super::{Carries, End, Entry, Graph, Input, Inside, Kind, Node, Wire, prefixes};
use crate::block::divides;
use crate::meaning::{self, Meaning, Meanings, Slot, before_the_point};
use crate::module::Brought;
use crate::read::{self, Failure, Item, Tree};

/// How many expressions may lie around one that is drawn; what stands deeper is shown as text.
const DEEPEST: usize = 80;

/// The expression that does nothing and gives no value (EFFECT-03).
const NOTHING: &str = "(nothing)";

/// What builds a value out of values, so that the whole is one where they are.
const BUILDERS: [&str; 12] = [
    "list", "rgb", "rgba", "vec2", "vec3", "vec4", "ivec2", "ivec3", "rel", "vox", "nothing", "-",
];

/// The graph of a text, or why it cannot be read. A block of several modules or versions has the
/// graph of each, one after the other, with the lines between them.
pub fn of_text(text: &str) -> Result<Graph, Failure> {
    let mut graph = Graph::default();
    let mut brought = prefixes::of(text);
    let (mut from, mut at, mut number) = (0, 0, 0);
    for line in text.split_inclusive('\n') {
        number += 1;
        if divides(line) {
            part(text, from..at, &mut brought, &mut graph)?;
            from = at + line.len();
            graph.nodes.push(Node {
                lines: vec![line.trim().to_string()],
                line: number,
                gives: false,
                ..node(Kind::Divider, "", at..at + line.trim_end().len())
            });
        }
        at += line.len();
    }
    part(text, from..at, &mut brought, &mut graph)?;
    Ok(graph)
}

/// A part of the text alone: nothing but the ends of its lines is left of what stands before, so that all keeps its place.
pub(super) fn alone(text: &str, part: Range<usize>) -> String {
    let before = text[..part.start].bytes();
    let before = before.map(|b| if b == b'\n' { '\n' } else { ' ' });
    before.collect::<String>() + &text[part]
}

/// Puts the graph of a part of the text behind what is there; its words mean at these places what a `use` brings.
fn part(
    text: &str,
    part: Range<usize>,
    brought: &mut Brought,
    all: &mut Graph,
) -> Result<(), Failure> {
    let text = alone(text, part);
    let tree = prefixes::without(&read::read(&text)?, &mut brought.of_the_library);
    let meanings = Meanings::beside(&tree, brought);
    let mut builder = Builder::new(&text, &tree, &meanings, brought);
    builder.sheet();
    builder.look_back();
    builder.lie_with_others();
    let Graph { nodes, wires } = builder.graph;
    let count = all.nodes.len();
    all.nodes.extend(nodes.into_iter().map(|mut node| {
        node.parent = node.parent.map(|parent| parent + count);
        node.with = node.with.map(|with| with + count);
        node.inner.iter_mut().for_each(|inner| *inner += count);
        node
    }));
    let moved = |end: End| match end {
        End::Input(node, k) => End::Input(node + count, k),
        End::Output(node) => End::Output(node + count),
    };
    all.wires.extend(wires.into_iter().map(|wire| Wire {
        from: moved(wire.from),
        to: moved(wire.to),
        ..wire
    }));
    Ok(())
}

/// A node with nothing in it.
fn node(kind: Kind, title: &str, range: Range<usize>) -> Node {
    Node {
        kind,
        parent: None,
        inner: Vec::new(),
        region: false,
        title: title.to_string(),
        names: Vec::new(),
        named_at: Vec::new(),
        with: None,
        inputs: Vec::new(),
        lines: Vec::new(),
        gives: true,
        state: false,
        reads: Vec::new(),
        effect: None,
        line: 0,
        last: range.clone(),
        range,
        result: None,
        takes_more: false,
        place: Vec::new(),
        opens: None,
        is_open: false,
    }
}

/// What an expression gives to what it goes to.
#[derive(Clone, Debug)]
enum Gives {
    /// A value that stands in the text.
    Text(String),
    /// What comes from there, or a field of it.
    From {
        end: End,
        carries: Carries,
        field: String,
    },
    /// The name of a binding that comes only later: the wire is drawn at last.
    Later {
        binder: usize,
        field: String,
    },
    Hole,
}

/// What a stage of a chain gives to the next one.
struct Stage {
    of: usize,
    /// How many nodes there were before it.
    count: usize,
    gives: Gives,
}

/// How a call takes its arguments: which keyword is a value, and which the name of what follows it.
#[derive(Clone, Copy)]
enum Takes {
    /// All stand by their number, and a keyword is a value (DEFOP-26, FN-01, ENUM-05).
    ByNumber,
    /// As many as have a name stand by their number, and pairs follow (DEFOP-25).
    First,
}

/// A name that an expression reads: where it is bound, the text that reads it, and whether a `prev` looks back at it.
type Read<'t> = (usize, &'t str, bool);

/// A wire whose beginning is not there yet.
struct Waiting {
    binder: usize,
    to: End,
    region: usize,
    carries: Option<Carries>,
}

struct Builder<'t, 'a> {
    text: &'t str,
    tree: &'t Tree<'a>,
    meanings: &'t Meanings<'t, 'a>,
    /// What its words mean that a `use` brings.
    brought: &'t Brought,
    graph: Graph,
    /// For each node of the tree whether the text gives its value.
    fixed: Vec<bool>,
    /// What the text says of its operators and its forms.
    known: Text<'a>,
    /// Where the value of each name comes from that is bound so far.
    bound: HashMap<usize, (End, Carries)>,
    /// The inputs through which a region takes something from outside.
    through: HashMap<(usize, End, Carries), End>,
    waiting: Vec<Waiting>,
    /// The effects so far in each island and definition.
    effects: HashMap<usize, u32>,
    depth: usize,
}

impl<'t, 'a> Builder<'t, 'a> {
    fn new(
        text: &'t str,
        tree: &'t Tree<'a>,
        meanings: &'t Meanings<'t, 'a>,
        brought: &'t Brought,
    ) -> Self {
        let mut out = Builder {
            text,
            tree,
            meanings,
            brought,
            graph: Graph::default(),
            fixed: Vec::new(),
            known: Text::of(tree, meanings),
            bound: HashMap::new(),
            through: HashMap::new(),
            waiting: Vec::new(),
            effects: HashMap::new(),
            depth: 0,
        };
        out.fixed = out.fixed_values();
        out
    }

    // What the text says before anything is drawn.

    /// For each node of the tree whether the text gives its value: no name that is bound, no hole and
    /// no operator stands in it.
    fn fixed_values(&self) -> Vec<bool> {
        let count = self.tree.size();
        let mut fixed = vec![true; count];
        // What stands in a bracket has a higher number than the bracket.
        for node in (0..count).rev() {
            fixed[node] = match &self.tree.nodes()[node].item {
                Item::Leaf("_") => self.meanings.slot(node) == Slot::Word,
                Item::Leaf(text) => match self.meanings.means(node) {
                    Meaning::Bound(binder) => self.known.is_a_definition(binder),
                    Meaning::Free => !is_a_time(self.meanings, node, text),
                    Meaning::Doubt => false,
                },
                Item::Seq { children, .. } => {
                    let builds = |head: &str| {
                        BUILDERS.contains(&head) && (head != "-" || children.len() == 2)
                            || head.starts_with(char::is_uppercase) && !is_an_effect(head)
                    };
                    let is_a_value = match self.tree.call_of(node) {
                        Some(_) => self.meanings.form(node).is_some_and(builds),
                        None => true,
                    };
                    is_a_value && children.iter().all(|&k| fixed[k])
                }
            };
        }
        fixed
    }

    // The nodes.

    fn span(&self, node: usize) -> Range<usize> {
        self.tree.nodes()[node].range()
    }

    fn written(&self, node: usize) -> &'t str {
        &self.text[self.span(node)]
    }

    /// Puts a node into the graph that stands for a node of the tree.
    fn add(&mut self, of: usize, kind: Kind, title: &str, parent: Option<usize>) -> usize {
        let is_a_form = matches!(
            kind,
            Kind::Call | Kind::Effect | Kind::Source | Kind::Before | Kind::Form
        );
        self.put(Node {
            state: is_a_form && self.known.keeps(of),
            parent,
            line: self.tree.nodes()[of].line,
            place: self.tree.place(of),
            last: self.span(self.last_of(of)),
            ..node(kind, title, self.span(of))
        })
    }

    fn put(&mut self, node: Node) -> usize {
        let id = self.graph.nodes.len();
        if let Some(parent) = node.parent {
            self.graph.nodes[parent].inner.push(id);
        }
        self.graph.nodes.push(node);
        id
    }

    /// An effect has its number in the definition or the island it stands in. A node that shows several
    /// as its text has that of the first.
    fn number_the_effects(&mut self, node: usize, several: u32) {
        let mut around = node;
        while self.graph.nodes[around].kind != Kind::Definition
            && let Some(parent) = self.graph.nodes[around].parent
        {
            around = parent;
        }
        let count = self.effects.entry(around).or_insert(0);
        self.graph.nodes[node].effect = Some(*count + 1);
        *count += several;
    }

    /// An input of a node, with a wire where one comes in.
    fn give(&mut self, node: usize, name: Option<String>, of: usize, gives: Gives) {
        let (range, last) = (self.span(of), self.span(self.last_of(of)));
        let (entry, written) = match &gives {
            Gives::Text(text) => (Entry::Value, text.clone()),
            Gives::From { field, .. } | Gives::Later { field, .. } => (Entry::Wire, field.clone()),
            Gives::Hole => (Entry::Hole, String::new()),
        };
        self.graph.nodes[node].inputs.push(Input {
            name,
            of: entry,
            written,
            range,
            last,
            binds: None,
            fixed: false,
        });
        let to = End::Input(node, self.graph.nodes[node].inputs.len() - 1);
        if let Some(region) = self.graph.nodes[node].parent {
            self.lead(gives, to, region);
        }
    }

    /// Leads what an expression gives to an end in this region.
    fn lead(&mut self, gives: Gives, to: End, region: usize) {
        match gives {
            Gives::From { end, carries, .. } => self.wire(end, to, carries),
            Gives::Later { binder, .. } => self.waiting.push(Waiting {
                binder,
                to,
                region,
                carries: None,
            }),
            Gives::Text(_) | Gives::Hole => {}
        }
    }

    fn wire(&mut self, from: End, to: End, carries: Carries) {
        if let End::Output(node) = from {
            self.graph.nodes[node].gives = true;
        }
        self.graph.wires.push(Wire { from, to, carries });
    }

    /// The region in which a wire begins at an end.
    fn region_of(&self, end: End) -> Option<usize> {
        match end {
            End::Input(node, _) => Some(node),
            End::Output(node) => self.graph.nodes[node].parent,
        }
    }

    /// The same value in this region: through the upper edge of each region between, which gets an
    /// input for it.
    fn into(&mut self, end: End, carries: Carries, name: &str, region: usize) -> Option<End> {
        let home = self.region_of(end);
        let mut between = Vec::new();
        let mut at = Some(region);
        while at != home {
            let inner = at?;
            between.push(inner);
            at = self.graph.nodes[inner].parent;
        }
        let mut end = end;
        for inner in between.into_iter().rev() {
            let key = (inner, end, carries);
            if let Some(&known) = self.through.get(&key) {
                end = known;
                continue;
            }
            let range = self.graph.nodes[inner].range.clone();
            self.graph.nodes[inner].inputs.push(Input {
                name: Some(name.to_string()),
                of: Entry::Through,
                written: String::new(),
                last: range.clone(),
                range,
                binds: None,
                fixed: false,
            });
            let pin = End::Input(inner, self.graph.nodes[inner].inputs.len() - 1);
            self.wire(end, pin, carries);
            self.through.insert(key, pin);
            end = pin;
        }
        Some(end)
    }

    /// Finds at last for each node without a name the innermost one of its region in whose text it stands.
    fn lie_with_others(&mut self) {
        let nodes = &self.graph.nodes;
        let mut with: Vec<Option<usize>> = nodes.iter().map(|node| node.with).collect();
        for region in nodes {
            let mut stands: HashMap<&[usize], usize> = HashMap::new();
            for &k in &region.inner {
                stands.entry(&nodes[k].place).or_insert(k);
            }
            for &k in region.inner.iter().filter(|&&k| nodes[k].names.is_empty()) {
                let place = &nodes[k].place;
                let mut around = (1..place.len()).rev();
                let around = around.find_map(|long| stands.get(&place[..long]).copied());
                // The binding it stands in may itself stand in that one.
                let is_nearer = |&around: &usize| match nodes[k].with {
                    Some(named) => !nodes[named].place.starts_with(&nodes[around].place),
                    None => true,
                };
                with[k] = around.filter(is_nearer).or(with[k]);
            }
        }
        for (node, with) in self.graph.nodes.iter_mut().zip(with) {
            node.with = with.filter(|_| node.names.is_empty());
        }
    }

    /// Draws the wires at last that look back at a name, and those to a name that comes only later.
    fn look_back(&mut self) {
        let mut without = HashSet::new();
        for waiting in std::mem::take(&mut self.waiting) {
            let name = self.tree.leaf(waiting.binder).unwrap_or_default();
            let Some(&(end, carries)) = self.bound.get(&waiting.binder) else {
                // Nothing gives the name a value, as in `(let [a] a)`: it stands as its text.
                if let End::Input(node, k) = waiting.to {
                    without.insert(waiting.to);
                    let node = &mut self.graph.nodes[node];
                    let input = &mut node.inputs[k];
                    if input.of == Entry::Named {
                        input.written = format!("in {name}{}", input.written);
                    } else {
                        input.of = Entry::Value;
                        if node.kind != Kind::Before {
                            input.written.insert_str(0, name);
                        }
                    }
                }
                continue;
            };
            let carries = waiting.carries.unwrap_or(carries);
            if let Some(end) = self.into(end, carries, name, waiting.region) {
                self.wire(end, waiting.to, carries);
            }
        }
        // A pattern takes nothing out of a value that is not there.
        let nodes = &self.graph.nodes;
        let is_there = |end: End| match end {
            End::Input(node, k) if without.contains(&end) => {
                nodes[node].inputs[k].of == Entry::Named
            }
            _ => true,
        };
        self.graph.wires.retain(|wire| is_there(wire.from));
    }

    // The forms on the top level.

    fn sheet(&mut self) {
        let tree = self.tree;
        let is_an_expression = |&k: &usize| self.meanings.slot(k) == Slot::Top;
        let expressions: Vec<usize> = tree
            .tops()
            .iter()
            .copied()
            .filter(is_an_expression)
            .collect();
        let mut main = false;
        for &top in tree.tops() {
            if self.meanings.slot(top) == Slot::Top {
                if !std::mem::replace(&mut main, true) {
                    self.main(&expressions);
                }
                continue;
            }
            match tree.head(top) {
                Some("defop") => self.defop(top),
                Some("defisland") => self.island(top),
                Some("instance") => self.instance(top),
                _ => self.card(top),
            }
        }
    }

    fn main(&mut self, expressions: &[usize]) {
        let (first, last) = (expressions[0], expressions[expressions.len() - 1]);
        let node = self.add(first, Kind::Main, "main", None);
        let main = &mut self.graph.nodes[node];
        main.region = true;
        main.range.end = self.tree.nodes()[last].range().end;
        main.place.clear();
        self.body(expressions, node);
    }

    /// A form that is no program: its text, as it is laid out.
    fn card(&mut self, top: usize) {
        let node = self.add(top, Kind::Card, "", None);
        let from = self.span(top).start;
        // How far the form stands from the left in the text, so far its other lines do.
        let before = self.text[..from].rsplit('\n').next().unwrap_or("");
        let indent = before.chars().count();
        let lines = self.written(top).lines().enumerate().map(|(k, line)| {
            let spaces = line.chars().take_while(|c| *c == ' ').count();
            let cut = if k == 0 { 0 } else { spaces.min(indent) };
            line.chars().skip(cut).collect()
        });
        let card = &mut self.graph.nodes[node];
        card.lines = lines.collect();
        card.gives = false;
        if self.tree.head(top) == Some("Timeline") && self.tree.children(top).len() > 2 {
            let (head, name) = (self.tree.children(top)[0], self.tree.children(top)[1]);
            card.title = format!(
                "{} {}",
                self.tree.nodes()[head].written(),
                self.tree.text(name)
            );
            card.opens = Some(Inside::Timeline(Timeline::of(self.tree, top)));
            card.is_open = true;
        }
    }

    fn defop(&mut self, top: usize) {
        let tree = self.tree;
        let children = tree.children(top);
        let name = children.get(1).map_or("", |&k| self.written(k));
        let node = self.add(top, Kind::Definition, &format!("defop {name}"), None);
        self.graph.nodes[node].region = true;
        if let Some(known) = self.known.definition(top) {
            self.graph.nodes[node].state = known.state;
            self.graph.nodes[node].reads.clone_from(&known.reads);
        }
        let entries = children.get(2).and_then(|&k| tree.square(k)).unwrap_or(&[]);
        self.entries(node, entries);
        let is_body = |&k: &usize| matches!(self.meanings.slot(k), Slot::Body { .. });
        let body: Vec<usize> = children.iter().copied().filter(is_body).collect();
        let head = children.get(3..).unwrap_or(&[]).iter();
        let head: Vec<&str> = head
            .take_while(|&k| !is_body(k))
            .map(|&k| self.written(k))
            .collect();
        if !head.is_empty() {
            self.graph.nodes[node].lines = vec![head.join(" ")];
        }
        self.body(&body, node);
    }

    /// The parameters `(name T …)` of a definition or the entries of an island.
    fn entries(&mut self, node: usize, entries: &[usize]) {
        for &entry in entries {
            let Some(&[name, ref rest @ ..]) = self.tree.call_of(entry) else {
                continue;
            };
            let written: Vec<&str> = rest.iter().map(|&k| self.written(k)).collect();
            let of_functions = rest
                .first()
                .is_some_and(|&k| self.tree.head(k) == Some("Fn"));
            let carries = match of_functions {
                true => Carries::Function,
                false => Carries::Value,
            };
            self.named(node, name, written.join(" "), entry, carries);
        }
    }

    /// An input of a region that has a name inside.
    fn named(&mut self, node: usize, name: usize, written: String, of: usize, carries: Carries) {
        let (range, last) = (self.span(of), self.span(self.last_of(of)));
        let called = self.written(name).to_string();
        let binds = Some(self.span(name));
        self.graph.nodes[node].inputs.push(Input {
            name: Some(called),
            of: Entry::Named,
            written,
            last,
            range,
            binds,
            fixed: false,
        });
        let end = End::Input(node, self.graph.nodes[node].inputs.len() - 1);
        self.bound.insert(name, (end, carries));
    }

    fn island(&mut self, top: usize) {
        let tree = self.tree;
        let children = tree.children(top);
        let name = children.get(1).map_or("", |&k| self.written(k));
        let node = self.add(top, Kind::Island, &format!("island {name}"), None);
        self.graph.nodes[node].region = true;
        let mut k = 2;
        while let Some(word) = children.get(k).and_then(|&k| tree.keyword(k)) {
            let given = children.get(k + 1).copied();
            match given.and_then(|given| tree.square(given)) {
                Some(entries) if word == ":in" => self.entries(node, entries),
                _ => {
                    let given = given.map_or("", |given| self.written(given));
                    self.graph.nodes[node].lines.push(format!("{word} {given}"));
                }
            }
            k += 2;
        }
        self.body(children.get(k..).unwrap_or(&[]), node);
    }

    fn instance(&mut self, top: usize) {
        let tree = self.tree;
        let children = tree.children(top);
        let words = children.iter().take(3).map(|&k| self.written(k));
        let title = words.collect::<Vec<_>>().join(" ");
        let node = self.add(top, Kind::Island, &title, None);
        self.graph.nodes[node].region = true;
        self.graph.nodes[node].gives = false;
        for &method in children.get(3..).unwrap_or(&[]) {
            let Some(&[name, vector, ref body @ ..]) = tree.call_of(method) else {
                continue;
            };
            let name = self.written(name);
            let inner = self.add(method, Kind::Definition, name, Some(node));
            self.graph.nodes[inner].region = true;
            for &entry in tree.square(vector).unwrap_or(&[]) {
                match tree.call_of(entry) {
                    Some(_) => self.entries(inner, &[entry]),
                    None => self.named(inner, entry, String::new(), entry, Carries::Value),
                }
            }
            self.body(body, inner);
        }
    }

    // The expressions.

    /// The expressions of a body: the value of the last one is that of the region.
    fn body(&mut self, nodes: &[usize], region: usize) {
        let Some((&last, before)) = nodes.split_last() else {
            self.graph.nodes[region].gives = false;
            return;
        };
        for &node in before {
            self.unused(node, region);
        }
        let gives = match self.expression(last, region) {
            Gives::From { end, .. } if self.is_no_value(end) => None,
            Gives::Text(text) if text == NOTHING => None,
            Gives::Text(text) => {
                let value = self.add(last, Kind::Value, &text, Some(region));
                Some(from(End::Output(value)))
            }
            gives => {
                if matches!(&gives, Gives::From { field, .. } if field.is_empty()) {
                    Some(gives)
                } else {
                    // A field of a value, or a hole, needs a node to stand on.
                    let node = self.passes_on(last, gives, region);
                    Some(from(End::Output(node)))
                }
            }
        };
        self.graph.nodes[region].gives = gives.is_some();
        if let Some(gives) = gives {
            self.graph.nodes[region].result = Some(self.span(self.last_of(last)));
            self.lead(gives, End::Output(region), region);
        }
    }

    /// The expression whose value a `let` or a `do` gives, through all that stand in one another.
    fn last_of(&self, mut node: usize) -> usize {
        while matches!(self.meanings.form(node), Some("let" | "do"))
            && let &[_, .., last] = self.tree.children(node)
            && self.meanings.is_an_expression(last)
        {
            node = last;
        }
        node
    }

    /// An expression whose value nothing takes: it is there all the same, also where it makes no node
    /// of its own.
    fn unused(&mut self, node: usize, region: usize) {
        let count = self.graph.nodes.len();
        let gives = self.expression(node, region);
        self.drop(
            Stage {
                of: node,
                count,
                gives,
            },
            region,
        );
    }

    /// Shows a value that nothing takes, but for one that a node made of it since there were so many.
    fn drop(&mut self, Stage { of, count, gives }: Stage, region: usize) {
        match gives {
            Gives::Text(text) if text == NOTHING => {}
            Gives::Text(text) => {
                self.add(of, Kind::Value, &text, Some(region));
            }
            Gives::From {
                end: End::Output(node),
                ref field,
                ..
            } if node >= count && field.is_empty() => {}
            gives => {
                self.passes_on(of, gives, region);
            }
        }
    }

    /// A node for an expression that only passes on what it gets.
    fn passes_on(&mut self, of: usize, gives: Gives, region: usize) -> usize {
        let node = self.add(of, Kind::Value, "", Some(region));
        self.give(node, None, of, gives);
        // What a chain gives is no input of it.
        let is_a_name = self.tree.leaf(self.last_of(of)).is_some();
        self.graph.nodes[node].inputs[0].fixed = !is_a_name;
        node
    }

    /// Whether what comes from there is no value but the end of an effect.
    fn is_no_value(&self, end: End) -> bool {
        matches!(end, End::Output(node) if !self.graph.nodes[node].gives)
    }

    /// An expression: the nodes it is, and what it gives.
    fn expression(&mut self, node: usize, region: usize) -> Gives {
        if self.fixed[node] {
            return Gives::Text(self.written(node).to_string());
        }
        match self.tree.nodes()[node].item {
            Item::Leaf(text) => self.leaf(node, text, region),
            Item::Seq { .. } if self.depth >= DEEPEST => self.as_text(node, region),
            Item::Seq { .. } => {
                self.depth += 1;
                let gives = self.bracket(node, region, &mut None);
                self.depth -= 1;
                gives
            }
        }
    }

    fn leaf(&mut self, node: usize, text: &str, region: usize) -> Gives {
        if text == "_" {
            return Gives::Hole;
        }
        match self.meanings.means(node) {
            Meaning::Bound(binder) => {
                let name = before_the_point(text);
                let field = text[name.len()..].to_string();
                match self.bound.get(&binder).copied() {
                    None => Gives::Later { binder, field },
                    Some((end, carries)) => match self.into(end, carries, name, region) {
                        Some(end) => Gives::From {
                            end,
                            carries,
                            field,
                        },
                        None => Gives::Text(text.to_string()),
                    },
                }
            }
            Meaning::Free if is_a_time(self.meanings, node, text) => {
                let name = before_the_point(text);
                Gives::From {
                    end: End::Output(self.add(node, Kind::Source, name, Some(region))),
                    carries: Carries::Value,
                    field: text[name.len()..].to_string(),
                }
            }
            Meaning::Free | Meaning::Doubt => Gives::Text(text.to_string()),
        }
    }

    /// An expression that stands too deep to be drawn: its text, with a wire for each name that it
    /// takes from outside of it.
    fn as_text(&mut self, node: usize, region: usize) -> Gives {
        let out = self.add(node, Kind::Text, "", Some(region));
        self.graph.nodes[out].lines = vec![super::face::short(self.written(node), 200)];
        self.takes_in(out, node, region, &mut Vec::new());
        let effects = self.effects_in(node);
        if effects > 0 {
            self.number_the_effects(out, effects);
        }
        from(End::Output(out))
    }

    /// How many effects stand in an expression.
    fn effects_in(&self, node: usize) -> u32 {
        let within = node..self.tree.end(node);
        within.map(|k| u32::from(self.known.does(k))).sum()
    }

    /// An expression that a node shows as text belongs to that: it says what the expression reads and keeps, and a wire
    /// comes in for each name that is bound outside, or a field of it, and for one that a `prev` looks back at. For those
    /// it has met there is the input already.
    fn takes_in(
        &mut self,
        out: usize,
        node: usize,
        region: usize,
        met: &mut Vec<(Read<'t>, usize)>,
    ) {
        let within = node..self.tree.end(node);
        for leaf in within.clone() {
            let Some(text) = self.tree.leaf(leaf) else {
                continue;
            };
            if let Meaning::Bound(binder) = self.meanings.means(leaf)
                && !within.contains(&binder)
                && !self.known.is_a_definition(binder)
            {
                let is_back = self.meanings.slot(leaf) == Slot::Back;
                let read = (binder, text, is_back);
                if let Some(&(_, input)) = met.iter().find(|(other, _)| *other == read) {
                    self.graph.nodes[out].inputs[input].fixed = true;
                    continue;
                }
                met.push((read, self.graph.nodes[out].inputs.len()));
                let name = Some(self.tree.leaf(binder).unwrap_or_default().to_string());
                if is_back {
                    self.give_from_before(out, name, leaf, region);
                } else {
                    let gives = self.leaf(leaf, text, region);
                    self.give(out, name, leaf, gives);
                }
            }
        }
        let keeps = within.clone().any(|k| self.known.keeps(k));
        let reads: Vec<String> = within.flat_map(|k| self.reads_at(k)).collect();
        let of = &mut self.graph.nodes[out];
        of.state |= keeps;
        for read in reads {
            if !of.reads.contains(&read) {
                of.reads.push(read);
            }
        }
    }

    /// What is read from outside at this node of the tree, or by the operator that it calls.
    fn reads_at(&self, node: usize) -> Vec<String> {
        let is_called =
            self.meanings.is_an_expression(node) || self.meanings.slot(node) == Slot::Head;
        let operator = self.known.operator(self.meanings.means(node));
        let operator = operator.filter(|_| is_called && self.tree.leaf(node).is_some());
        let of_it = operator.map(|of| of.reads.clone()).unwrap_or_default();
        let own = reading(self.tree, self.meanings, node);
        own.into_iter().chain(of_it).collect()
    }

    /// A call, a form, a list or a map; in a chain with the stage before, which most forms leave.
    fn bracket(&mut self, node: usize, region: usize, before: &mut Option<Stage>) -> Gives {
        let tree = self.tree;
        let children = tree.children(node);
        if tree.call_of(node).is_none() {
            let title = if self.written(node).starts_with('{') {
                "{ }"
            } else {
                "[ ]"
            };
            let out = self.add(node, Kind::Call, title, Some(region));
            let takes = match title {
                "{ }" => Takes::First,
                _ => Takes::ByNumber,
            };
            self.graph.nodes[out].takes_more = title == "[ ]";
            self.arguments(out, children, 0, takes, &[], region);
            return from(End::Output(out));
        }
        let is_part =
            |k: usize| children.get(k).map(|&k| self.meanings.slot(k)) == Some(Slot::Part);
        match self.meanings.form(node) {
            // A definition that stands where an expression does is nothing that is computed.
            Some(form) if meaning::defines(form) => self.as_text(node, region),
            Some("let") if is_part(1) => self.bindings(children, region),
            Some("do") if children.len() > 1 => {
                let (&last, effects) = children[1..].split_last().expect("an expression");
                for &effect in effects {
                    self.unused(effect, region);
                }
                self.expression(last, region)
            }
            Some("|>") if children.len() > 2 && before.is_none() => {
                let mut last = None;
                for &of in &children[1..] {
                    let count = self.graph.nodes.len();
                    let gives = match tree.call_of(of) {
                        Some(_) if last.is_some() => self.bracket(of, region, &mut last),
                        _ => self.expression(of, region),
                    };
                    // DEFOP-32: such a stage takes nothing.
                    if let Some(left) = last {
                        self.drop(left, region);
                    }
                    last = Some(Stage { of, count, gives });
                }
                last.map_or(Gives::Hole, |last| last.gives)
            }
            Some("prev" | "readback") if children.len() > 1 => {
                self.looks_back(node, children, region)
            }
            Some("if") if children.len() == 4 => self.choice(node, children, region),
            Some("cond") if children.len() > 1 => self.cases(node, region),
            Some("match" | "xfade") if children.len() > 1 => {
                self.matching(node, children, region, before)
            }
            Some("for-each") if is_part(1) => self.each(node, children, region, before),
            Some("fn") if is_part(1) => self.function(node, "fn", region),
            Some(
                head @ ("reset-when" | "every-when" | "when" | "hold-when" | "every" | "frame"
                | "catch" | "try" | "if"),
            ) => self.around(node, head, children, region),
            Some("states") if children.len() > 1 => self.states(node, region, before),
            _ => self.call(node, children, region, before),
        }
    }

    /// A `let`: its bindings give names, and it gives what its body gives.
    fn bindings(&mut self, children: &[usize], region: usize) -> Gives {
        let items = self.tree.children(children[1]);
        for pair in items.chunks(2) {
            let &[name, value] = pair else { break };
            let count = self.graph.nodes.len();
            let gives = self.expression(value, region);
            let is_a_name = self.meanings.slot(name) == Slot::Binder;
            let (end, carries) = match gives {
                // The node this binding made, which gets the name.
                Gives::From {
                    end: end @ End::Output(node),
                    carries,
                    field,
                } if node >= count && field.is_empty() => {
                    self.is_named(node, name);
                    (end, carries)
                }
                Gives::Text(text) => {
                    let node = self.add(value, Kind::Value, &text, Some(region));
                    self.is_named(node, name);
                    (End::Output(node), Carries::Value)
                }
                gives => {
                    let carries = match gives {
                        Gives::From { carries, .. } => carries,
                        _ => Carries::Value,
                    };
                    let node = self.passes_on(value, gives, region);
                    self.is_named(node, name);
                    (End::Output(node), carries)
                }
            };
            if is_a_name {
                self.bound.entry(name).or_insert((end, carries));
            }
            if let End::Output(named) = end {
                self.lies_with(named, count);
            }
        }
        let Some((&last, before)) = children.get(2..).and_then(<[usize]>::split_last) else {
            return Gives::Hole;
        };
        for &node in before {
            self.unused(node, region);
        }
        self.expression(last, region)
    }

    /// A node has the name that stands there.
    fn is_named(&mut self, node: usize, name: usize) {
        let (written, range) = (self.written(name).to_string(), self.span(name));
        let of = &mut self.graph.nodes[node];
        of.names.push(written);
        of.named_at.push(range);
    }

    /// What a binding made since there were so many nodes stands in the text of the node it names. An inner
    /// binding has said so before.
    fn lies_with(&mut self, named: usize, count: usize) {
        let region = self.graph.nodes[named].parent;
        for (k, node) in self.graph.nodes.iter_mut().enumerate().skip(count) {
            if k != named && node.parent == region && node.names.is_empty() {
                node.with.get_or_insert(named);
            }
        }
    }

    /// `prev` and `readback`: what the name had a tick ago, and before that a start value.
    fn looks_back(&mut self, node: usize, children: &[usize], region: usize) -> Gives {
        let out = self.add(node, Kind::Before, self.written(children[0]), Some(region));
        let back = children[1];
        if self.meanings.slot(back) == Slot::Back {
            self.give_from_before(out, None, back, region);
        } else {
            let gives = match self.expression(back, region) {
                Gives::From { end, field, .. } => Gives::From {
                    end,
                    carries: Carries::Before,
                    field,
                },
                gives => gives,
            };
            self.give(out, None, back, gives);
        }
        self.arguments(out, &children[2..], 0, Takes::First, &[], region);
        from(End::Output(out))
    }

    /// An input of a node for the name that a `prev` looks back at, which may be bound behind it.
    fn give_from_before(&mut self, node: usize, name: Option<String>, back: usize, region: usize) {
        let range = self.span(back);
        let written = self.written(back);
        let written = match name {
            Some(_) => &written[before_the_point(written).len()..],
            None => written,
        };
        let written = written.to_string();
        let to = End::Input(node, self.graph.nodes[node].inputs.len());
        let of = match self.meanings.means(back) {
            Meaning::Bound(binder) => {
                self.waiting.push(Waiting {
                    binder,
                    to,
                    region,
                    carries: Some(Carries::Before),
                });
                Entry::Wire
            }
            Meaning::Free | Meaning::Doubt => Entry::Value,
        };
        self.graph.nodes[node].inputs.push(Input {
            name,
            of,
            written,
            last: range.clone(),
            range,
            binds: None,
            fixed: false,
        });
    }

    /// `if`: a node where both branches stand in the text or have a name, else a region with one for
    /// each branch.
    fn choice(&mut self, node: usize, children: &[usize], region: usize) -> Gives {
        let is_small = |&k: &usize| self.fixed[k] || self.tree.leaf(k).is_some();
        let small = children[2..].iter().all(is_small);
        let out = self.add(node, Kind::Form, "if", Some(region));
        let condition = self.expression(children[1], region);
        if small {
            self.give(out, None, children[1], condition);
            for (name, &branch) in ["then", "else"].into_iter().zip(&children[2..]) {
                let gives = self.expression(branch, region);
                self.give(out, Some(name.to_string()), branch, gives);
            }
            return from(End::Output(out));
        }
        self.graph.nodes[out].region = true;
        self.graph.nodes[out].gives = false;
        self.give(out, None, children[1], condition);
        for (name, &branch) in ["then", "else"].into_iter().zip(&children[2..]) {
            self.branch(branch, name, None, &[branch], out);
        }
        from(End::Output(out))
    }

    /// `cond`: a node where all its values stand in the text or have a name, else a region with one branch for
    /// each case and beside it its condition, which is computed only where no case before it holds (COND-04).
    fn cases(&mut self, node: usize, region: usize) -> Gives {
        let tree = self.tree;
        let parts = tree.parts_of_cond(node);
        let small = parts.iter().all(|part| {
            let value = match part {
                part if tree.is_a_case(part) => tree.children(part[0])[1],
                part => part[part.len() - 1],
            };
            self.fixed[value] || tree.leaf(value).is_some()
        });
        let out = self.add(node, Kind::Form, "cond", Some(region));
        self.graph.nodes[out].region = !small;
        self.graph.nodes[out].gives = small;
        for part in parts {
            if tree.is_a_case(part) {
                let &[condition, value] = tree.children(part[0]) else {
                    continue;
                };
                if small {
                    let gives = self.expression(condition, region);
                    self.give(out, None, condition, gives);
                    let gives = self.expression(value, region);
                    self.give(out, Some("then".to_string()), value, gives);
                } else {
                    let gives = self.expression(condition, out);
                    self.branch(part[0], "then", Some((condition, gives)), &[value], out);
                }
            } else if tree.is_the_last_case(part) {
                if small {
                    let gives = self.expression(part[1], region);
                    self.give(out, Some("else".to_string()), part[1], gives);
                } else {
                    self.branch(part[1], "else", None, &part[1..], out);
                }
            } else {
                // COND-05: this is no case.
                let (&value, word) = part.split_last().expect("a part is never empty");
                let word = word.first().map(|&word| self.written(word).to_string());
                let gives = self.expression(value, region);
                self.give(out, word, value, gives);
            }
        }
        from(End::Output(out))
    }

    /// `states`: a node with its diagram. Its start, where that is computed, and its events come in as they do at a call,
    /// and so does each name that its lines take from outside.
    fn states(&mut self, node: usize, region: usize, before: &mut Option<Stage>) -> Gives {
        let stage = before.take();
        let starts = stage.is_none();
        let machine = Machine::of(self.tree, node, starts);
        let out = self.add(node, Kind::Form, "states", Some(region));
        let children = self.tree.children(node);
        let mut met = Vec::new();
        let mut effects = 0;
        let mut word = None;
        if let Some(Stage { of, gives, .. }) = stage {
            self.give(out, None, of, gives);
        }
        for (k, &of) in children.iter().enumerate().skip(1) {
            let is_the_start = k == 1 && starts;
            if let Some(name) = self.tree.keyword(of) {
                word = Some(name.to_string());
            } else if is_the_start && machine.says_its_start() {
                // The diagram has it.
            } else if is_the_start || word.is_some() {
                let gives = self.expression(of, region);
                self.give(out, word.take(), of, gives);
            } else {
                self.takes_in(out, of, region, &mut met);
                effects += self.effects_in(of);
            }
        }
        if effects > 0 {
            self.graph.nodes[out].kind = Kind::Effect;
            self.number_the_effects(out, effects);
        }
        let of = &mut self.graph.nodes[out];
        of.state = true;
        of.is_open = true;
        of.opens = Some(Inside::States(machine));
        from(End::Output(out))
    }

    /// A branch of a form: a node where its value stands in the text or has a name, else a region.
    /// A condition of its own leads to it.
    fn branch(
        &mut self,
        of: usize,
        title: &str,
        condition: Option<(usize, Gives)>,
        body: &[usize],
        form: usize,
    ) -> usize {
        let node = self.add(of, Kind::Branch, title, Some(form));
        if let Some((of, gives)) = condition {
            self.give(node, None, of, gives);
        }
        match body {
            &[only] if self.fixed[only] || self.tree.leaf(only).is_some() => {
                let gives = self.expression(only, form);
                self.graph.nodes[node].gives = !matches!(&gives, Gives::Text(t) if t == NOTHING);
                self.give(node, None, only, gives);
            }
            _ => {
                self.graph.nodes[node].region = true;
                self.body(body, node);
            }
        }
        if self.graph.nodes[node].gives {
            self.graph.nodes[form].gives = true;
            self.wire(End::Output(node), End::Output(form), Carries::Value);
        }
        node
    }

    /// `match` and `xfade`: a region with one for each branch, and in it what its pattern takes out of
    /// the value.
    fn matching(
        &mut self,
        node: usize,
        children: &[usize],
        region: usize,
        before: &mut Option<Stage>,
    ) -> Gives {
        let tree = self.tree;
        let out = self.add(node, Kind::Form, self.written(children[0]), Some(region));
        self.graph.nodes[out].region = true;
        self.graph.nodes[out].gives = false;
        let mut k = 1;
        let subject = match before.take() {
            Some(Stage { of, gives, .. }) => (of, gives),
            None => {
                k += 1;
                (children[1], self.expression(children[1], region))
            }
        };
        let is_a_wire = matches!(subject.1, Gives::From { .. } | Gives::Later { .. });
        self.give(out, None, subject.0, subject.1);
        while k < children.len() {
            let child = children[k];
            k += 1;
            if tree.keyword(child).is_some() {
                let word = self.written(child).to_string();
                if let Some(&value) = children.get(k) {
                    let gives = self.expression(value, region);
                    self.give(out, Some(word), value, gives);
                    k += 1;
                }
                continue;
            }
            let Some(&[pattern, ref body @ ..]) = tree.call_of(child) else {
                // MATCH-09: this is no branch.
                let gives = self.expression(child, region);
                self.give(out, None, child, gives);
                continue;
            };
            let title = self.written(pattern).to_string();
            let inner = self.add(child, Kind::Branch, &title, Some(out));
            let binders = pattern..tree.end(pattern);
            let binders = binders.filter(|&k| self.meanings.slot(k) == Slot::Binder);
            let binders: Vec<usize> = binders.collect();
            let small = |&k: &usize| {
                let means = self.meanings.means(k);
                let inside = binders.iter().any(|&b| means == Meaning::Bound(b));
                self.fixed[k] || tree.leaf(k).is_some() && !inside
            };
            if let &[only] = body
                && small(&only)
            {
                let gives = self.expression(only, out);
                self.graph.nodes[inner].gives = !matches!(&gives, Gives::Text(t) if t == NOTHING);
                self.give(inner, None, only, gives);
            } else {
                self.graph.nodes[inner].region = true;
                for &binder in &binders {
                    self.named(inner, binder, String::new(), binder, Carries::Value);
                    let pin = End::Input(inner, self.graph.nodes[inner].inputs.len() - 1);
                    if is_a_wire {
                        self.wire(End::Input(out, 0), pin, Carries::Value);
                    }
                }
                self.body(body, inner);
            }
            if self.graph.nodes[inner].gives {
                self.graph.nodes[out].gives = true;
                self.wire(End::Output(inner), End::Output(out), Carries::Value);
            }
        }
        from(End::Output(out))
    }

    /// `for-each`: a region that is computed for each element.
    fn each(
        &mut self,
        node: usize,
        children: &[usize],
        region: usize,
        before: &mut Option<Stage>,
    ) -> Gives {
        let tree = self.tree;
        let out = self.add(node, Kind::Form, "for-each", Some(region));
        self.graph.nodes[out].region = true;
        let items = tree.children(children[1]);
        let mut keys = Vec::new();
        let mut k = 0;
        while k < items.len() {
            let item = items[k];
            let next = items.get(k + 1).copied();
            if let Some(word) = tree.keyword(item) {
                match next {
                    Some(next) if word == ":index" && self.meanings.slot(next) == Slot::Binder => {
                        self.named(out, next, word.to_string(), next, Carries::Value);
                    }
                    Some(next) if word == ":key" && !self.fixed[next] => keys.push((item, next)),
                    Some(next) => {
                        let line = format!("{word} {}", self.written(next));
                        self.graph.nodes[out].lines.push(line);
                    }
                    None => {}
                }
                k += 2;
                continue;
            }
            let collection = next.filter(|&next| tree.keyword(next).is_none());
            let gives = match collection {
                Some(of) => Some(self.expression(of, region)),
                None => before.take().map(|stage| stage.gives),
            };
            k += 1 + usize::from(collection.is_some());
            let written = match &gives {
                Some(Gives::Text(text)) => format!("in {}", super::face::short(text, 24)),
                Some(Gives::From { field, .. } | Gives::Later { field, .. }) => field.clone(),
                Some(Gives::Hole) | None => "in _".to_string(),
            };
            self.named(
                out,
                item,
                written,
                collection.unwrap_or(item),
                Carries::Value,
            );
            let pin = End::Input(out, self.graph.nodes[out].inputs.len() - 1);
            if let Some(gives) = gives {
                self.lead(gives, pin, region);
            }
        }
        for (word, key) in keys {
            // EACH-08: it speaks of an element of the first collection.
            let gives = self.expression(key, out);
            let node = self.add(key, Kind::Value, "", Some(out));
            self.is_named(node, word);
            self.graph.nodes[node].gives = false;
            self.give(node, None, key, gives);
        }
        self.body(&children[2..], out);
        from(End::Output(out))
    }

    /// A `fn`: a region that is computed where the function is called.
    fn function(&mut self, node: usize, title: &str, region: usize) -> Gives {
        let children = self.tree.children(node);
        let out = self.add(node, Kind::Function, title, Some(region));
        self.graph.nodes[out].region = true;
        for &name in self.tree.children(children[1]) {
            self.named(out, name, String::new(), name, Carries::Value);
        }
        self.body(&children[2..], out);
        self.graph.nodes[out].gives = true;
        Gives::From {
            end: End::Output(out),
            carries: Carries::Function,
            field: String::new(),
        }
    }

    /// A form around a body: what stands before the body goes in, and a further body is a branch.
    fn around(&mut self, node: usize, head: &str, children: &[usize], region: usize) -> Gives {
        let out = self.add(node, Kind::Form, head, Some(region));
        self.graph.nodes[out].region = true;
        let mut bodies: BTreeMap<usize, (Option<usize>, Vec<usize>)> = BTreeMap::new();
        let mut word = None;
        for &child in &children[1..] {
            match self.meanings.slot(child) {
                Slot::Body { first, .. } => {
                    let entry = bodies.entry(first).or_insert((word, Vec::new()));
                    entry.1.push(child);
                    word = None;
                }
                _ if self.tree.keyword(child).is_some() => word = Some(child),
                _ => {
                    let gives = self.expression(child, region);
                    self.give(out, None, child, gives);
                }
            }
        }
        let mut bodies: Vec<(Option<usize>, Vec<usize>)> = bodies.into_values().collect();
        if bodies.len() == 1 {
            let (_, body) = bodies.remove(0);
            self.body(&body, out);
            return from(End::Output(out));
        }
        self.graph.nodes[out].gives = false;
        for (k, (word, body)) in bodies.into_iter().enumerate() {
            let title = match word {
                Some(word) => self.written(word).to_string(),
                None => format!("{}", k + 1),
            };
            self.branch(body[0], &title, None, &body, out);
        }
        from(End::Output(out))
    }

    /// Any other call.
    fn call(
        &mut self,
        node: usize,
        children: &[usize],
        region: usize,
        before: &mut Option<Stage>,
    ) -> Gives {
        let tree = self.tree;
        let head = children[0];
        // The node is called as the text writes it, also with a prefix.
        let (title, called) = match tree.leaf(head) {
            Some(word) => (word, self.written(head)),
            None => ("", ""),
        };
        let is_free = self.meanings.means(head) == Meaning::Free;
        let known = self.known.operator(self.meanings.means(head)).cloned();
        // The form or the operator of the library that is called, if nothing of the program hides it.
        let form = self.meanings.form(node);
        let kind = match form {
            _ if known.as_ref().is_some_and(|known| known.effect) => Kind::Effect,
            Some(form) if is_an_effect(form) => Kind::Effect,
            Some(form) if reads_outside(tree, self.meanings, node, form) => Kind::Source,
            _ => Kind::Call,
        };
        let out = self.add(node, kind, called, Some(region));
        self.graph.nodes[out].region = children[1..].iter().any(|&k| self.is_a_function(k));
        self.graph.nodes[out].gives = kind != Kind::Effect;
        let mut names = Vec::new();
        let mut takes = Takes::First;
        if let Some(known) = known {
            let new = &mut self.graph.nodes[out];
            new.reads = known.reads;
            new.gives = !known.unit;
            names = known.parameters;
            if SIGNS.contains(&title) {
                takes = Takes::ByNumber;
            }
        } else if form.is_some_and(takes_any_number) {
            takes = Takes::ByNumber;
            self.graph.nodes[out].takes_more = true;
        } else if form.is_none()
            && is_free
            && let Some(fields) = (self.brought.cases)
                .get(&tree.nodes()[head].range().start)
                .or(self.known.fields(title))
        {
            // ENUM-05
            names.clone_from(fields);
            takes = Takes::ByNumber;
        } else if !is_free || tree.leaf(head).is_none() {
            // What is called is itself a value: a function that comes in at the head.
            takes = Takes::ByNumber;
            let gives = self.expression(head, region);
            self.give(out, None, head, gives);
            // No gesture draws or cuts a wire there, as none writes anything at the head of a call.
            if let Some(function) = self.graph.nodes[out].inputs.last_mut() {
                function.fixed = function.of == Entry::Wire;
            }
        }
        let mut given = 0;
        if let Some(Stage { of, gives, .. }) = before.take() {
            self.give(out, names.first().cloned().flatten(), of, gives);
            given = 1;
        }
        self.arguments(out, &children[1..], given, takes, &names, region);
        if kind == Kind::Effect {
            // EFFECT-15: after those of its arguments.
            self.number_the_effects(out, 1);
        }
        from(End::Output(out))
    }

    /// Whether an expression is a `fn` with its parameters, which stands in the node that gets it.
    fn is_a_function(&self, node: usize) -> bool {
        let vector = self.tree.children(node).get(1);
        self.meanings.form(node) == Some("fn")
            && !self.fixed[node]
            && vector.is_some_and(|&vector| self.meanings.slot(vector) == Slot::Part)
    }

    /// The arguments of a call, some by their number and pairs of a keyword and a value.
    fn arguments(
        &mut self,
        out: usize,
        children: &[usize],
        given: usize,
        takes: Takes,
        names: &[Option<String>],
        region: usize,
    ) {
        let tree = self.tree;
        let (mut k, mut number) = (0, given);
        while k < children.len() {
            let child = children[k];
            k += 1;
            let name;
            let mut value = child;
            let word = tree.keyword(child).map(|word| &word[1..]);
            let is_a_name = match takes {
                Takes::ByNumber => false,
                _ if number >= names.len() => true,
                Takes::First => false,
            };
            if word.is_some()
                && is_a_name
                && let Some(&next) = children.get(k)
            {
                name = Some(self.written(child).to_string());
                value = next;
                k += 1;
            } else {
                name = names.get(number).cloned().flatten();
                number += 1;
            }
            if self.graph.nodes[out].region && self.is_a_function(value) {
                let title = name.map_or("fn".to_string(), |name| format!("{name} fn"));
                self.function(value, &title, out);
                continue;
            }
            let gives = self.expression(value, region);
            self.give(out, name, value, gives);
        }
    }
}

/// What comes from the output of a node.
fn from(end: End) -> Gives {
    Gives::From {
        end,
        carries: Carries::Value,
        field: String::new(),
    }
}
