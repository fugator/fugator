//! From the text to the graph: which nodes, inputs, regions and wires a text has.
//!
//! What a name means and which body an expression stands in says `meaning`. Here each expression
//! becomes a node of the region it is computed in, or, where the text gives its value, a value at the
//! input it goes to. No name of a wire is kept in the graph but the one the text gives: a call in a
//! call is two nodes with a wire between them, and a `let` around them is no node at all.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use super::{Carries, End, Entry, Graph, Input, Kind, Node, Wire};
use crate::block::divides;
use crate::meaning::{Meaning, Meanings, Slot, before_the_point};
use crate::read::{self, Failure, Item, Tree};
use crate::scope::TOP_LEVEL_FORMS;

/// How deep expressions may stand in one another to be drawn; what stands deeper is shown as text.
const DEEPEST: usize = 80;

/// The names that stand for something from outside (kern 3 Nr. 8).
const TIMES: [&str; 3] = ["now", "tick-dt", "tick-rate"];

/// The forms that read something from outside, or of the place where they stand.
const READERS: [&str; 7] = [
    "control", "port", "fired?", "stored", "entered?", "new-id", "random",
];

/// The forms at which a cell arises (DEFOP-19, PURE-01).
const KEEPERS: [&str; 7] = [
    "prev",
    "readback",
    "every-when",
    "every",
    "pulse-every",
    "hold-when",
    "retain",
];

/// The effects (EFFECT-01).
const EFFECTS: [&str; 4] = ["send", "output", "emit", "Save"];

/// The expression that does nothing and gives no value (EFFECT-03).
const NOTHING: &str = "(nothing)";

/// The signs, all of whose arguments stand by their number: a keyword there is a value.
const SIGNS: [&str; 13] = [
    "+", "-", "*", "/", "mod", "<", "=", "not", "and", "or", ">", ">=", "<=",
];

/// What builds a value out of values, so that the whole is one where they are.
const BUILDERS: [&str; 12] = [
    "list", "rgb", "rgba", "vec2", "vec3", "vec4", "ivec2", "ivec3", "rel", "vox", "nothing", "-",
];

/// The graph of a text, or why it cannot be read. A block of several modules or versions has the
/// graph of each, one after the other, with the lines between them.
pub fn of_text(text: &str) -> Result<Graph, Failure> {
    let mut graph = Graph::default();
    let (mut from, mut at, mut number) = (0, 0, 0);
    for line in text.split_inclusive('\n') {
        number += 1;
        if divides(line) {
            part(text, from..at, &mut graph)?;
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
    part(text, from..at, &mut graph)?;
    Ok(graph)
}

/// Puts the graph of a part of the text behind what is there.
fn part(text: &str, part: Range<usize>, all: &mut Graph) -> Result<(), Failure> {
    // Nothing but the ends of its lines is left of what stands before, so that all keeps its place.
    let before = text[..part.start].bytes();
    let before = before.map(|b| if b == b'\n' { '\n' } else { ' ' });
    let text = before.collect::<String>() + &text[part];
    let tree = read::read(&text)?;
    let meanings = Meanings::of(&tree);
    let mut builder = Builder::new(&text, &tree, &meanings);
    builder.sheet();
    builder.look_back();
    let Graph { nodes, wires } = builder.graph;
    let count = all.nodes.len();
    all.nodes.extend(nodes.into_iter().map(|mut node| {
        node.parent = node.parent.map(|parent| parent + count);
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
        inputs: Vec::new(),
        lines: Vec::new(),
        gives: true,
        state: false,
        reads: Vec::new(),
        effect: None,
        line: 0,
        range,
        place: Vec::new(),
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

/// A wire whose beginning is not there yet.
struct Waiting {
    binder: usize,
    to: End,
    region: usize,
    carries: Option<Carries>,
}

/// What is known of a `defop` without computing anything.
#[derive(Clone, Debug, Default)]
struct Known {
    /// The names of its parameters that are given by their number.
    parameters: Vec<String>,
    /// What it reads from outside, in the order of the text, itself or in what it calls.
    reads: Vec<String>,
    /// Whether a cell arises in it, itself or in what it calls.
    state: bool,
    /// Whether an effect stands in it, itself or in what it calls.
    effect: bool,
    /// Whether it gives `Unit`.
    unit: bool,
}

struct Builder<'t, 'a> {
    text: &'t str,
    tree: &'t Tree<'a>,
    meanings: &'t Meanings<'t, 'a>,
    graph: Graph,
    /// For each node of the tree whether the text gives its value.
    fixed: Vec<bool>,
    known: HashMap<&'a str, Known>,
    /// The fields of the records and of the cases that the text defines.
    fields: HashMap<&'a str, Vec<String>>,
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
    fn new(text: &'t str, tree: &'t Tree<'a>, meanings: &'t Meanings<'t, 'a>) -> Self {
        let mut out = Builder {
            text,
            tree,
            meanings,
            graph: Graph::default(),
            fixed: Vec::new(),
            known: HashMap::new(),
            fields: HashMap::new(),
            bound: HashMap::new(),
            through: HashMap::new(),
            waiting: Vec::new(),
            effects: HashMap::new(),
            depth: 0,
        };
        out.fixed = out.fixed_values();
        out.know_the_definitions();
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
                    Meaning::Bound(binder) => self.is_a_definition(binder),
                    Meaning::Free => !TIMES.contains(text),
                    Meaning::Doubt => false,
                },
                Item::Seq { children, .. } => {
                    let builds = |head: &str| {
                        BUILDERS.contains(&head) && (head != "-" || children.len() == 2)
                            || head.starts_with(char::is_uppercase) && !EFFECTS.contains(&head)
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

    /// Whether a name is that of a `defop`.
    fn is_a_definition(&self, binder: usize) -> bool {
        let around = self.tree.parent(binder);
        around.is_some_and(|form| {
            self.tree.head(form) == Some("defop") && self.tree.number(binder) == 1
        })
    }

    /// The `defop` that a name means.
    fn definition(&self, leaf: usize) -> Option<&Known> {
        match self.meanings.means(leaf) {
            Meaning::Bound(binder) if self.is_a_definition(binder) => {
                self.known.get(self.tree.leaf(binder)?)
            }
            _ => None,
        }
    }

    fn know_the_definitions(&mut self) {
        let tree = self.tree;
        let mut calls: Vec<(&'a str, Vec<&'a str>)> = Vec::new();
        for &top in tree.tops() {
            let children = tree.children(top);
            let Some(name) = children.get(1).and_then(|&k| tree.leaf(k)) else {
                continue;
            };
            match tree.head(top) {
                Some("defop") => {
                    let (known, called) = self.of_a_definition(top, children);
                    calls.push((name, called));
                    self.known.entry(name).or_insert(known);
                }
                Some("defrecord") => {
                    let fields = self.names_of(&children[2..]);
                    self.fields.insert(name, fields);
                }
                Some("defenum") => {
                    for &case in &children[2..] {
                        if let Some(head) = tree.head(case) {
                            let fields = self.names_of(&tree.children(case)[1..]);
                            self.fields.insert(head, fields);
                        }
                    }
                }
                _ => {}
            }
        }
        // What an operator reads, keeps and does, those read, keep and do that call it.
        loop {
            let mut changed = false;
            for (name, called) in &calls {
                for other in called {
                    let Some(called) = self.known.get(other).cloned() else {
                        continue;
                    };
                    let known = self.known.get_mut(name).expect("a definition");
                    changed |= called.state && !known.state || called.effect && !known.effect;
                    known.state |= called.state;
                    known.effect |= called.effect;
                    for read in called.reads {
                        if !known.reads.contains(&read) {
                            known.reads.push(read);
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// The names of the entries `(name T)`.
    fn names_of(&self, entries: &[usize]) -> Vec<String> {
        let names = entries.iter().filter_map(|&entry| self.tree.head(entry));
        names.map(str::to_string).collect()
    }

    /// What a `defop` says of itself, and which others it names.
    fn of_a_definition(&self, form: usize, children: &[usize]) -> (Known, Vec<&'a str>) {
        let tree = self.tree;
        let entries = children.get(2).and_then(|&k| tree.square(k)).unwrap_or(&[]);
        let by_number = |k: &usize| match k.checked_sub(1) {
            Some(before) => tree.keyword(entries[before]).is_none(),
            None => true,
        };
        let numbered: Vec<usize> = (0..entries.len()).filter(by_number).collect();
        let numbered: Vec<usize> = numbered.into_iter().map(|k| entries[k]).collect();
        let arrow = children.iter().position(|&k| tree.leaf(k) == Some("->"));
        let gives = arrow.and_then(|k| children.get(k + 1));
        let mut known = Known {
            parameters: self.names_of(&numbered),
            unit: gives.is_some_and(|&k| tree.leaf(k) == Some("Unit")),
            ..Known::default()
        };
        let mut called = Vec::new();
        for node in form..tree.end(form) {
            if let Some(head) = self.meanings.form(node) {
                let timed = || {
                    let parts = tree.children(node).iter();
                    parts.filter_map(|&k| tree.keyword(k)).any(|k| k == ":time")
                };
                known.state |= KEEPERS.contains(&head) || head == "xfade" && timed();
                known.effect |= EFFECTS.contains(&head);
            }
            if let Some(read) = self.reading(node)
                && !known.reads.contains(&read)
            {
                known.reads.push(read);
            }
            if tree.leaf(node).is_some()
                && let Meaning::Bound(binder) = self.meanings.means(node)
                && self.is_a_definition(binder)
                && let Some(name) = tree.leaf(binder)
                && !called.contains(&name)
            {
                called.push(name);
            }
        }
        (known, called)
    }

    /// What this node of the tree reads from outside, as one says it at a call: the name of the
    /// Control, the port, the time.
    fn reading(&self, node: usize) -> Option<String> {
        let tree = self.tree;
        if let Some(text) = tree.leaf(node) {
            let is_free = || self.meanings.means(node) == Meaning::Free;
            let is_read = self.meanings.is_an_expression(node) && TIMES.contains(&text);
            return (is_read && is_free()).then(|| text.to_string());
        }
        let head = self.meanings.form(node)?;
        let words = tree.children(node)[1..].iter();
        let words: Vec<&str> = words.map_while(|&k| tree.name(k)).collect();
        match head {
            "control" | "fired?" | "stored" => words.first().map(|name| name.to_string()),
            "port" => (words.len() > 1).then(|| words[..2].join(".")),
            _ => None,
        }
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
        self.put(Node {
            parent,
            line: self.tree.nodes()[of].line,
            place: self.tree.place(of),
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

    /// An effect has its number in the definition or the island it stands in.
    fn number_the_effect(&mut self, node: usize) {
        let is_whole = |kind| matches!(kind, Kind::Main | Kind::Definition | Kind::Island);
        let mut around = node;
        while !is_whole(self.graph.nodes[around].kind) {
            let Some(parent) = self.graph.nodes[around].parent else {
                break;
            };
            around = parent;
        }
        let count = self.effects.entry(around).or_insert(0);
        *count += 1;
        self.graph.nodes[node].effect = Some(*count);
    }

    /// An input of a node, with a wire where one comes in.
    fn give(&mut self, node: usize, name: Option<String>, of: usize, gives: Gives) {
        let range = self.span(of);
        self.give_at(node, name, range, gives);
    }

    fn give_at(&mut self, node: usize, name: Option<String>, range: Range<usize>, gives: Gives) {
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
                range,
            });
            let pin = End::Input(inner, self.graph.nodes[inner].inputs.len() - 1);
            self.wire(end, pin, carries);
            self.through.insert(key, pin);
            end = pin;
        }
        Some(end)
    }

    /// Draws the wires at last that look back at a name, and those to a name that comes only later.
    fn look_back(&mut self) {
        for waiting in std::mem::take(&mut self.waiting) {
            let name = self.tree.leaf(waiting.binder).unwrap_or_default();
            let Some(&(end, carries)) = self.bound.get(&waiting.binder) else {
                // Nothing gives the name a value, as in `(let [a] a)`: it stands as its text.
                if let End::Input(node, k) = waiting.to {
                    let node = &mut self.graph.nodes[node];
                    let input = &mut node.inputs[k];
                    input.of = Entry::Value;
                    if node.kind != Kind::Before {
                        input.written.insert_str(0, name);
                    }
                }
                continue;
            };
            let carries = waiting.carries.unwrap_or(carries);
            if let Some(end) = self.into(end, carries, name, waiting.region) {
                self.wire(end, waiting.to, carries);
            }
        }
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
    }

    fn defop(&mut self, top: usize) {
        let tree = self.tree;
        let children = tree.children(top);
        let name = children.get(1).map_or("", |&k| self.written(k));
        let node = self.add(top, Kind::Definition, &format!("defop {name}"), None);
        self.graph.nodes[node].region = true;
        if let Some(known) = self.known.get(name).cloned() {
            self.graph.nodes[node].state = known.state;
            self.graph.nodes[node].reads = known.reads;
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
        let range = self.span(of);
        let called = self.written(name).to_string();
        self.graph.nodes[node].inputs.push(Input {
            name: Some(called),
            of: Entry::Named,
            written,
            range,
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
        let mut last = None;
        for &node in nodes {
            last = Some(self.expression(node, region));
        }
        let gives = match last {
            Some(Gives::From { end, .. }) if self.is_no_value(end) => None,
            Some(Gives::Text(text)) if text == NOTHING => None,
            Some(Gives::Text(text)) => {
                let of = nodes[nodes.len() - 1];
                let value = self.add(of, Kind::Value, &text, Some(region));
                Some(from(End::Output(value)))
            }
            Some(Gives::From {
                end,
                carries,
                field,
            }) if !field.is_empty() => {
                let of = nodes[nodes.len() - 1];
                let node = self.add(of, Kind::Value, "", Some(region));
                let gives = Gives::From {
                    end,
                    carries,
                    field,
                };
                self.give(node, None, of, gives);
                Some(from(End::Output(node)))
            }
            Some(Gives::Hole) => {
                let of = nodes[nodes.len() - 1];
                let node = self.add(of, Kind::Value, "", Some(region));
                self.give(node, None, of, Gives::Hole);
                Some(from(End::Output(node)))
            }
            gives => gives,
        };
        self.graph.nodes[region].gives = gives.is_some();
        if let Some(gives) = gives {
            self.lead(gives, End::Output(region), region);
        }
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
                let gives = self.bracket(node, region, None);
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
            Meaning::Free if TIMES.contains(&text) => from(End::Output(self.add(
                node,
                Kind::Source,
                text,
                Some(region),
            ))),
            Meaning::Free | Meaning::Doubt => Gives::Text(text.to_string()),
        }
    }

    /// An expression that stands too deep to be drawn: its text, with a wire for each name that it
    /// takes from outside of it.
    fn as_text(&mut self, node: usize, region: usize) -> Gives {
        let out = self.add(node, Kind::Text, "", Some(region));
        self.graph.nodes[out].lines = vec![super::face::short(self.written(node), 200)];
        let within = node..self.tree.end(node);
        let mut met = Vec::new();
        for leaf in within.clone() {
            if let Meaning::Bound(binder) = self.meanings.means(leaf)
                && !within.contains(&binder)
                && !self.is_a_definition(binder)
                && !met.contains(&binder)
            {
                met.push(binder);
                let name = self.tree.leaf(binder).unwrap_or_default();
                let gives = self.leaf(leaf, name, region);
                self.give(out, Some(name.to_string()), leaf, gives);
            }
        }
        from(End::Output(out))
    }

    /// A call, a form, a list or a map; in a chain with what the stage before gives.
    fn bracket(&mut self, node: usize, region: usize, before: Option<Gives>) -> Gives {
        let tree = self.tree;
        let children = tree.children(node);
        if tree.call_of(node).is_none() {
            let title = if self.written(node).starts_with('{') {
                "{ }"
            } else {
                "[ ]"
            };
            let out = self.add(node, Kind::Call, title, Some(region));
            self.arguments(out, children, 0, &[], region);
            return from(End::Output(out));
        }
        let is_part =
            |k: usize| children.get(k).map(|&k| self.meanings.slot(k)) == Some(Slot::Part);
        match self.meanings.form(node) {
            // A definition that stands where an expression does is nothing that is computed.
            Some(form) if TOP_LEVEL_FORMS.contains(&form) => self.as_text(node, region),
            Some("let") if is_part(1) => self.bindings(children, region),
            Some("do") if children.len() > 1 => {
                let (&last, effects) = children[1..].split_last().expect("an expression");
                for &effect in effects {
                    self.expression(effect, region);
                }
                self.expression(last, region)
            }
            Some("|>") if children.len() > 2 && before.is_none() => {
                let mut gives = self.expression(children[1], region);
                for &stage in &children[2..] {
                    gives = match tree.call_of(stage) {
                        Some(_) => self.bracket(stage, region, Some(gives)),
                        None => self.expression(stage, region),
                    };
                }
                gives
            }
            Some("prev" | "readback") if children.len() > 1 => {
                self.looks_back(node, children, region)
            }
            Some("if") if children.len() == 4 => self.choice(node, children, region),
            Some("match" | "xfade") if children.len() > 1 => {
                self.matching(node, children, region, before)
            }
            Some("for-each") if is_part(1) => self.each(node, children, region, before),
            Some("fn") if is_part(1) => self.function(node, "fn", region),
            Some(
                head @ ("reset-when" | "every-when" | "when" | "hold-when" | "every" | "frame"
                | "catch" | "try" | "if"),
            ) => self.around(node, head, children, region),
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
            let written = self.written(name).to_string();
            let (end, carries) = match gives {
                // The node this binding made, which gets the name.
                Gives::From {
                    end: end @ End::Output(node),
                    carries,
                    field,
                } if node >= count && field.is_empty() => {
                    self.graph.nodes[node].names.push(written);
                    (end, carries)
                }
                Gives::Text(text) => {
                    let node = self.add(value, Kind::Value, &text, Some(region));
                    self.graph.nodes[node].names.push(written);
                    (End::Output(node), Carries::Value)
                }
                gives => {
                    let carries = match gives {
                        Gives::From { carries, .. } => carries,
                        _ => Carries::Value,
                    };
                    let node = self.add(value, Kind::Value, "", Some(region));
                    self.give(node, None, value, gives);
                    self.graph.nodes[node].names.push(written);
                    (End::Output(node), carries)
                }
            };
            if is_a_name {
                self.bound.entry(name).or_insert((end, carries));
            }
        }
        let mut last = Gives::Hole;
        for &node in children.get(2..).unwrap_or(&[]) {
            last = self.expression(node, region);
        }
        last
    }

    /// `prev` and `readback`: what the name had a tick ago, and before that a start value.
    fn looks_back(&mut self, node: usize, children: &[usize], region: usize) -> Gives {
        let out = self.add(node, Kind::Before, self.written(children[0]), Some(region));
        self.graph.nodes[out].state = true;
        let back = children[1];
        if self.meanings.slot(back) == Slot::Back {
            let range = self.span(back);
            let written = self.written(back).to_string();
            self.graph.nodes[out].inputs.push(Input {
                name: None,
                of: Entry::Wire,
                written,
                range,
            });
            match self.meanings.means(back) {
                Meaning::Bound(binder) => self.waiting.push(Waiting {
                    binder,
                    to: End::Input(out, 0),
                    region,
                    carries: Some(Carries::Before),
                }),
                Meaning::Free | Meaning::Doubt => {
                    self.graph.nodes[out].inputs[0].of = Entry::Value;
                }
            }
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
        self.arguments(out, &children[2..], 0, &[], region);
        from(End::Output(out))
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
            self.branch(branch, name, &[branch], out);
        }
        from(End::Output(out))
    }

    /// A branch of a form: a node where its value stands in the text or has a name, else a region.
    fn branch(&mut self, of: usize, title: &str, body: &[usize], form: usize) -> usize {
        let node = self.add(of, Kind::Branch, title, Some(form));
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
        before: Option<Gives>,
    ) -> Gives {
        let tree = self.tree;
        let out = self.add(node, Kind::Form, self.written(children[0]), Some(region));
        self.graph.nodes[out].region = true;
        self.graph.nodes[out].gives = false;
        let mut k = 1;
        let subject = match before {
            Some(gives) => (children[0], gives),
            None => {
                k += 1;
                (children[1], self.expression(children[1], region))
            }
        };
        let is_a_wire = matches!(subject.1, Gives::From { .. } | Gives::Later { .. });
        self.give(out, None, subject.0, subject.1);
        self.graph.nodes[out].state = false;
        while k < children.len() {
            let child = children[k];
            k += 1;
            if tree.keyword(child).is_some() {
                let word = self.written(child).to_string();
                if let Some(&value) = children.get(k) {
                    self.graph.nodes[out].state |= word == ":time";
                    let gives = self.expression(value, region);
                    self.give(out, Some(word), value, gives);
                    k += 1;
                }
                continue;
            }
            let &[pattern, ref body @ ..] = tree.children(child) else {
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
        before: Option<Gives>,
    ) -> Gives {
        let tree = self.tree;
        let out = self.add(node, Kind::Form, "for-each", Some(region));
        self.graph.nodes[out].region = true;
        let items = tree.children(children[1]);
        let mut before = before;
        let mut k = 0;
        while k < items.len() {
            let item = items[k];
            let next = items.get(k + 1).copied();
            if let Some(word) = tree.keyword(item) {
                if let Some(next) = next {
                    match word == ":index" && self.meanings.slot(next) == Slot::Binder {
                        true => {
                            self.named(out, next, word.to_string(), next, Carries::Value);
                        }
                        false => {
                            let line = format!("{word} {}", self.written(next));
                            self.graph.nodes[out].lines.push(line);
                        }
                    }
                }
                k += 2;
                continue;
            }
            let collection = next.filter(|&next| tree.keyword(next).is_none());
            let gives = match collection {
                Some(of) => Some(self.expression(of, region)),
                None => before.take(),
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
        self.graph.nodes[out].state = KEEPERS.contains(&head);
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
            self.branch(body[0], &title, &body, out);
        }
        from(End::Output(out))
    }

    /// Any other call.
    fn call(
        &mut self,
        node: usize,
        children: &[usize],
        region: usize,
        before: Option<Gives>,
    ) -> Gives {
        let tree = self.tree;
        let head = children[0];
        let title = tree.leaf(head).unwrap_or("");
        let is_free = self.meanings.means(head) == Meaning::Free;
        let known = self.definition(head).cloned();
        let kind = match title {
            _ if known.as_ref().is_some_and(|known| known.effect) => Kind::Effect,
            _ if !is_free => Kind::Call,
            title if EFFECTS.contains(&title) => Kind::Effect,
            title if READERS.contains(&title) => Kind::Source,
            _ => Kind::Call,
        };
        let out = self.add(node, kind, title, Some(region));
        let is_function = |&k: &usize| self.meanings.form(k) == Some("fn") && !self.fixed[k];
        self.graph.nodes[out].region = children[1..].iter().any(is_function);
        self.graph.nodes[out].state = is_free && KEEPERS.contains(&title);
        if kind == Kind::Effect {
            self.number_the_effect(out);
            self.graph.nodes[out].gives = false;
        }
        let mut names = Vec::new();
        if let Some(known) = known {
            let new = &mut self.graph.nodes[out];
            (new.state, new.reads) = (known.state, known.reads);
            new.gives = !known.unit;
            names = known.parameters;
        } else if let Some(fields) = self.fields.get(title)
            && is_free
        {
            names.clone_from(fields);
        } else if !is_free || tree.leaf(head).is_none() {
            // What is called is itself a value: a function that comes in at the head.
            let gives = self.expression(head, region);
            self.give(out, None, head, gives);
        }
        let mut given = 0;
        if let Some(gives) = before {
            // The bracket of a chain says what goes in only by the stage before it.
            let start = self.span(node).start;
            self.give_at(out, names.first().cloned(), start..start, gives);
            given = 1;
        }
        self.arguments(out, &children[1..], given, &names, region);
        from(End::Output(out))
    }

    /// The arguments of a call: some by their number, and pairs of a keyword and a value.
    fn arguments(
        &mut self,
        out: usize,
        children: &[usize],
        given: usize,
        names: &[String],
        region: usize,
    ) {
        let tree = self.tree;
        let by_number = SIGNS.contains(&self.graph.nodes[out].title.as_str());
        let (mut k, mut number) = (0, given);
        while k < children.len() {
            let child = children[k];
            k += 1;
            let mut name = None;
            let mut value = child;
            let child_is =
                |name: &str| tree.leaf(child).and_then(|t| t.strip_prefix(':')) == Some(name);
            if tree.keyword(child).is_some()
                && !by_number
                && (number >= names.len() || names.iter().any(|n| child_is(n)))
                && let Some(&next) = children.get(k)
            {
                name = Some(self.written(child).to_string());
                value = next;
                k += 1;
            } else {
                name = name.or_else(|| names.get(number).cloned());
                number += 1;
            }
            if self.meanings.form(value) == Some("fn")
                && self.graph.nodes[out].region
                && !self.fixed[value]
                && self.meanings.slot(tree.children(value)[1]) == Slot::Part
            {
                // A function stands in the node that gets it.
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
