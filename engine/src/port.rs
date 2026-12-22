//! Ports (`61-ports`): the outputs of the islands of a program, who reads them and how, what the
//! checker finds on that, and what a tick reads.
//!
//! An output keeps its messages in the order they were sent. A reader finds by the clock of its
//! island which of them its tick reads (`island.rs`): with `:latest` the last one delivered to it
//! so far, before the first the start value (PORT-04, PORT-06), and events those delivered to this
//! tick (PORT-05). A message is dropped once no island can read it again.
//!
//! What a reader reads has the type of the port (PORT-17), but the model does not know that when
//! it checks a program (box `signatures` of `20-expressions`): it finds nothing where such a value
//! stands wrong, and its number literals stay as they are beside it. So the engine checks such a
//! program twice ([`check`]): once as the model does, and that gives the findings; then with the
//! types of the ports. Where the second one finds more or another type for a number, the model is
//! not determined, and the engine stops. It stops as well when a tick sends a value of another type
//! than its port has, or reads such a start value.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::calls::LARGE;
use crate::check::{self, Checked, Checker, Given, NUMBER_OF_FINDINGS, Node, Type, span};
use crate::column::{Column, Data};
use crate::effect::{self, Goal, SIGNATURES, head_of, is_declaration};
use crate::island::{Clock, Island};
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item, Tree};
use crate::scope::{Context, Declared, Role, Scoped, Step, Walk, finding};
use crate::{Finding, Value};

/// The questions of the model that stop a run: a start value that changes, an island on the sample
/// clock that reads its own output, a `prev` that carries events, `port` at a trigger, `:all` at a
/// control.
const START_CHANGES: &str = "NR-74";
const OWN_OUTPUT: &str = "NR-76";
pub(crate) const CARRIED: &str = "NR-86";
const AT_A_TRIGGER: &str = "NR-69";
const ALL_AT_A_CONTROL: &str = "NR-75";
/// The reason to stop at an `:offset` of more samples than the engine counts.
const FAR: &str = "later events than the engine counts";

/// The reason to stop where only the types of the ports, or of what stands under `:init` in the head
/// of an island, show an error: the model does not see them yet (#356).
const TYPE_AT_A_PORT: &str = "type at a port";

/// How many nodes the walks along calls visit for one program before the engine stops.
const MOST_VISITED: usize = 1 << 23;

/// The type of the values of a port, as far as the engine knows it (PORT-17).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Element {
    Int,
    Float,
    Bool,
    String,
    Unit,
    /// A type whose values the model does not carry through a port (box `signatures`).
    Other,
}

impl Element {
    fn of(name: &str) -> Element {
        match name {
            "Int" => Element::Int,
            "Float" => Element::Float,
            "Bool" => Element::Bool,
            "String" => Element::String,
            "Unit" => Element::Unit,
            _ => Element::Other,
        }
    }

    fn declared(self) -> Option<Declared> {
        Some(match self {
            Element::Int => Declared::Int,
            Element::Float => Declared::Float,
            Element::Bool => Declared::Bool,
            Element::String => Declared::String,
            Element::Unit => Declared::Unit,
            Element::Other => return None,
        })
    }

    /// Whether the column holds values of this type.
    fn holds(self, data: &Data) -> bool {
        matches!(
            (self, data),
            (Element::Int, Data::Int(_))
                | (Element::Float, Data::Float(_))
                | (Element::Bool, Data::Bool(_))
                | (Element::String, Data::String(_))
                | (Element::Unit, Data::Unit(_))
        )
    }
}

/// Who has an output, or computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Owner {
    Main,
    Show,
    /// This one of [`Outside::islands`].
    Island(usize),
}

/// An entry under `:in` or `:out` of an island (PORT-01).
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) node: usize,
    /// The leaf of its name, and the name.
    pub(crate) name: usize,
    pub(crate) word: String,
    pub(crate) element: Element,
    pub(crate) events: bool,
    /// What stands after `:from`.
    from: Option<usize>,
    pub(crate) init: Option<usize>,
    options: Options,
    /// `:on` or `:to`: the package of the devices says what they do.
    elsewhere: bool,
}

/// How a reader reads (PORT-03).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum How {
    #[default]
    Latest,
    All,
    /// `:interpolated`, or what no rule names: the box of the model.
    Else(&'static str),
}

/// The words at a reader.
#[derive(Clone, Debug, Default)]
struct Options {
    how: How,
    /// It says `:read`.
    read: bool,
    init: Option<usize>,
    offset: Option<usize>,
    /// A word twice, or one that no rule names here.
    unknown: bool,
}

/// An output: a port that messages go to.
#[derive(Clone, Debug)]
pub(crate) struct Output {
    pub(crate) owner: Owner,
    pub(crate) name: String,
    /// For an output of `main` it is what the first `send` to it gives (PORT-34).
    pub(crate) element: Element,
    pub(crate) events: bool,
    /// Its `:init`.
    init: Option<usize>,
    /// For an output of `main` what its first `send` sends.
    first: Option<usize>,
}

/// A reader: a `port`, or an input of an island.
#[derive(Clone, Debug)]
pub(crate) struct Read {
    node: usize,
    /// What it reads; none where that does not exist, and then the program does not run.
    output: Option<usize>,
    /// It gives events.
    pub(crate) events: bool,
    /// The model sees that by what is written (EVERY-11): an input says so itself.
    seen: bool,
    /// Its own `:init` (PORT-09).
    init: Option<usize>,
    offset: Option<usize>,
    /// It is an input: the type it names, and whether it names events of it. Its value goes into the
    /// cell of its name (PREV-02).
    pub(crate) input: Option<(Element, bool)>,
}

/// What a program has beside `main`, and what goes in and out there.
#[derive(Debug, Default)]
pub(crate) struct Outside {
    pub(crate) islands: Vec<Island>,
    /// The names of the islands, also of those not written as one.
    written: HashSet<String>,
    pub(crate) outputs: Vec<Output>,
    /// Each output by who has it and its name; of two the first.
    names: HashMap<(String, String), usize>,
    pub(crate) reads: Vec<Read>,
    /// What stands under `:init` in the heads of the islands, in reading order.
    heads: Vec<usize>,
}

impl Outside {
    /// The output `port` of `source`; of two islands with one name the first is meant (ISLAND-16).
    fn output(&self, source: &str, port: &str) -> Option<usize> {
        let key = (source.to_string(), port.to_string());
        self.names.get(&key).copied()
    }

    fn add(&mut self, source: &str, output: Output) {
        let key = (source.to_string(), output.name.clone());
        let hidden = match output.owner {
            Owner::Island(k) => source == "main" || self.islands[..k].iter().any(|i| i.name == source),
            Owner::Main | Owner::Show => false,
        };
        if !hidden {
            self.names.entry(key).or_insert(self.outputs.len());
        }
        self.outputs.push(output);
    }

    /// Whether the engine knows what has this name (ISLAND-16, PORT-24, PORT-32).
    fn knows(&self, source: &str) -> bool {
        matches!(source, "main" | "show") || self.written.contains(source)
    }

    /// Whether it is an island that is written as one, `main` or `show`: then what outputs it has
    /// is known (PORT-18, PORT-19).
    fn is_island(&self, source: &str) -> bool {
        matches!(source, "main" | "show") || self.islands.iter().any(|i| i.name == source)
    }

    /// Whether an island has this name, also one that is not written as one.
    pub(crate) fn is_written(&self, name: &str) -> bool {
        self.written.contains(name)
    }

    /// The first `:init` in the head of an island at or before a node.
    fn head_at(&self, node: usize) -> Option<usize> {
        let after = self.heads.partition_point(|&init| init <= node);
        after.checked_sub(1).map(|k| self.heads[k])
    }

    /// The island whose `defisland` this is.
    pub(crate) fn island_at(&self, node: usize) -> Option<usize> {
        self.islands.iter().position(|island| island.node == node)
    }

    /// The output of this name of this island itself.
    pub(crate) fn own(&self, island: usize, name: &str) -> Option<usize> {
        let mut outputs = self.outputs.iter();
        outputs.position(|o| o.owner == Owner::Island(island) && o.name == name)
    }

    pub(crate) fn of_main(&self, name: &str) -> Option<usize> {
        self.output("main", name)
    }
}

/// The name of the port under which `show` sends to an input without `:from` (SRC-08). No name of
/// a program holds a space.
fn to_input(island: &str, input: &str) -> String {
    format!("{island} {input}")
}

impl Walk<'_, '_> {
    /// What stands outside of `main`, before the walk begins: a reader may stand before what it
    /// reads.
    pub(crate) fn outside(&mut self) -> Result<(), &'static str> {
        let tree = self.tree;
        let mut mains = Vec::new();
        for &top in tree.tops() {
            let head = head_of(tree, top);
            let Item::Seq { children, .. } = &tree.nodes()[top].item else {
                mains.push(top);
                continue;
            };
            if head == Some("defisland") || is_declaration(tree, top) {
                self.out.unread.insert(top);
            } else if head != Some("defop") {
                mains.push(top);
            }
            if head != Some("defisland") {
                continue;
            }
            let name = children.get(1).and_then(|&k| self.leaf(k));
            if let Some(name) = name.filter(|name| leaf::kind(name) == Kind::Name) {
                self.out.outside.written.insert(name.to_string());
            }
            if let Some(island) = self.head_of_island(top, children)? {
                self.outputs_of(island);
            }
        }
        self.outputs_of_main(&mains);
        self.out.outside.heads.sort_unstable();
        Ok(())
    }

    fn outputs_of(&mut self, island: Island) {
        let outside = &mut self.out.outside;
        let owner = Owner::Island(outside.islands.len());
        for entry in &island.outputs {
            let output = Output {
                owner,
                name: entry.word.clone(),
                element: entry.element,
                events: entry.events,
                init: entry.init,
                first: None,
            };
            outside.add(&island.name, output);
        }
        // What the show sends to an input without `:from` (SRC-08).
        for entry in island.inputs.iter().filter(|entry| entry.from.is_none()) {
            let output = Output {
                owner: Owner::Show,
                name: to_input(&island.name, &entry.word),
                element: entry.element,
                events: entry.events,
                init: None,
                first: None,
            };
            outside.add("show", output);
        }
        let entries = island.inputs.iter().chain(&island.outputs);
        outside.heads.extend(entries.filter_map(|entry| entry.init));
        outside.islands.push(island);
    }

    /// The outputs of `main` (PORT-32): what its expressions send to, unless that is an island, a
    /// declaration, `show` or `system`.
    fn outputs_of_main(&mut self, mains: &[usize]) {
        let tree = self.tree;
        for &main in mains {
            for node in main..self.out.ends[main] {
                let Item::Seq { children, .. } = &tree.nodes()[node].item else {
                    continue;
                };
                let &[_, value, _, target] = children.as_slice() else {
                    continue;
                };
                let target = self.leaf(target).filter(|t| leaf::kind(t) == Kind::Name);
                let Some(target) = target.filter(|_| head_of(tree, node) == Some("send")) else {
                    continue;
                };
                if self.out.outside.of_main(target).is_none() && effect::is_output(tree, target) {
                    let output = Output {
                        owner: Owner::Main,
                        name: target.to_string(),
                        element: Element::Other,
                        events: false,
                        init: None,
                        first: Some(value),
                    };
                    self.out.outside.add("main", output);
                }
            }
        }
    }

    /// An island or a reader where the walk meets it.
    pub(crate) fn of_outside(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        match head {
            "defisland" => self.island_form(node),
            _ => self.port_form(node, children, context),
        }
    }

    /// Whether a `count` may count events: then it is one that does.
    pub(crate) fn counts_events(&mut self, node: usize, children: &[usize]) -> bool {
        let counts = children.len() == 2 && !self.out.outside.outputs.is_empty();
        if counts {
            self.out.roles[node] = Role::Count(children[1]);
        }
        counts
    }

    /// The entries under `:in` or `:out` (PORT-01); none where one of them is not written as one.
    pub(crate) fn entries(&self, side: Option<usize>, inputs: bool) -> Option<Vec<Entry>> {
        let Some(side) = side else {
            return Some(Vec::new());
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children,
        } = &self.tree.nodes()[side].item
        else {
            return None;
        };
        children.iter().map(|&k| self.entry(k, inputs)).collect()
    }

    fn entry(&self, node: usize, inputs: bool) -> Option<Entry> {
        let Item::Seq {
            bracket: Bracket::Round,
            children,
        } = &self.tree.nodes()[node].item
        else {
            return None;
        };
        let &[name, of, ref pairs @ ..] = children.as_slice() else {
            return None;
        };
        let word = self.leaf(name).filter(|t| leaf::kind(t) == Kind::Name)?;
        let known: &[&str] = match inputs {
            true => &[":from", ":init", ":read", ":offset", ":on"],
            false => &[":init", ":to"],
        };
        let pairs = self.pairs(pairs)?;
        if pairs.iter().any(|(word, _)| !known.contains(word)) {
            return None;
        }
        let options = self.options(&pairs, known);
        let events = head_of(self.tree, of) == Some("Events");
        // PORT-21.
        if events && (options.read || options.init.is_some()) {
            return None;
        }
        let of = match &self.tree.nodes()[of].item {
            Item::Seq { children, .. } if events && children.len() == 2 => children[1],
            _ => of,
        };
        let first = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        Some(Entry {
            node,
            name,
            word: word.to_string(),
            element: self.leaf(of).map_or(Element::Other, Element::of),
            events,
            from: first(":from"),
            init: options.init,
            elsewhere: first(":on").or(first(":to")).is_some(),
            options,
        })
    }

    /// Pairs of a keyword and a value.
    fn pairs(&self, rest: &[usize]) -> Option<Vec<(&str, usize)>> {
        rest.chunks(2)
            .map(|pair| {
                let &[word, value] = pair else {
                    return None;
                };
                let word = self.leaf(word)?;
                (leaf::kind(word) == Kind::Keyword).then_some((word, value))
            })
            .collect()
    }

    fn options(&self, pairs: &[(&str, usize)], known: &[&str]) -> Options {
        let mut out = Options::default();
        let mut words = HashSet::new();
        for &(word, value) in pairs {
            if !words.insert(word) || !known.contains(&word) {
                out.unknown = true;
                continue;
            }
            match word {
                ":init" => out.init = Some(value),
                ":offset" => out.offset = Some(value),
                ":read" => {
                    out.read = true;
                    out.how = match self.leaf(value) {
                        Some(":latest") => How::Latest,
                        Some(":all") => How::All,
                        Some(":interpolated") => How::Else(part::LIBRARY),
                        _ => How::Else(SIGNATURES),
                    };
                }
                _ => {}
            }
        }
        out
    }

    /// The boxes of the model at the words of a reader or an entry.
    fn open_options(&mut self, options: &Options) {
        if options.unknown || options.offset.is_some_and(|k| self.number(k).is_none()) {
            self.open(SIGNATURES);
        }
        if let How::Else(reason) = options.how {
            self.open(reason);
        }
    }

    fn number(&self, node: usize) -> Option<&str> {
        self.leaf(node).filter(|t| leaf::kind(t) == Kind::Number)
    }

    /// `(port q n words…)`: reads the output `n` of the island `q`.
    pub(crate) fn port_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, source, port, rest @ ..] => {
                let name = |k: usize| self.leaf(k).filter(|t| leaf::kind(t) == Kind::Name);
                name(*source).zip(name(*port)).zip(self.pairs(rest))
            }
            _ => None,
        };
        let Some(((source, port), pairs)) = parts else {
            return self.unread(node);
        };
        let options = self.options(&pairs, &[":read", ":init", ":offset"]);
        self.open_options(&options);
        if !self.out.outside.knows(source) {
            self.open(part::SOURCES);
        }
        self.reader(node, node, source, port, &options, None);
        self.start_value(node, options.init, context);
    }

    /// A read that is not written as one: nothing in it is read.
    fn unread(&mut self, node: usize) {
        self.open(SIGNATURES);
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
    }

    /// What stands under `:init` at a reader counts as the start value of a `prev` does (PORT-31).
    fn start_value(&mut self, node: usize, init: Option<usize>, context: Context) {
        self.steps.push(Step::Leave(node));
        if let Some(init) = init {
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(init, context));
            self.steps.push(Step::Start(init));
        }
    }

    /// What stands under `:out` of an island beside its names.
    pub(crate) fn output_entries(&mut self, island: usize) {
        for k in 0..self.out.outside.islands[island].outputs.len() {
            let entry = self.out.outside.islands[island].outputs[k].clone();
            self.open_options(&entry.options);
            if entry.elsewhere {
                self.open(part::SOURCES);
            }
        }
    }

    /// The input `k` of an island: it reads what `(port q n)` with the same words reads (PORT-20).
    pub(crate) fn input(&mut self, island: usize, k: usize) {
        let of = &self.out.outside.islands[island];
        let (name, entry) = (of.name.clone(), of.inputs[k].clone());
        self.open_options(&entry.options);
        let source = entry.from.map(|from| self.leaf(from).unwrap_or(""));
        let typed = Some((entry.element, entry.events));
        let known = source.is_none_or(|source| self.out.outside.knows(source));
        if entry.elsewhere || !known {
            self.open(part::SOURCES);
        }
        match source {
            Some(source) => {
                let port = entry.word.clone();
                self.reader(entry.name, entry.node, source, &port, &entry.options, typed);
            }
            // SRC-08.
            None => {
                let port = to_input(&name, &entry.word);
                self.reader(entry.name, entry.node, "show", &port, &entry.options, typed);
            }
        }
        let read = self.out.outside.reads.last_mut().expect("it was just noted");
        read.seen = entry.events || entry.options.how == How::All;
        // PORT-23.
        if let (Some(offset), Some(_)) = (entry.options.offset, source) {
            let islands = &self.out.outside.islands;
            let samples = islands[island].samples;
            // Which of two islands with one name reads, no rule says.
            if islands[..island].iter().any(|other| other.name == name) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            let read = self.out.outside.reads.len() - 1;
            if !self.offset_fits(read, offset, samples) {
                let found = finding("E-FORM-03", self.line(entry.node));
                self.out.repeated.push(found);
            }
        }
    }

    /// Notes a reader and what the checker finds on it, in the line of the node `at`.
    fn reader(
        &mut self,
        node: usize,
        at: usize,
        source: &str,
        port: &str,
        options: &Options,
        input: Option<(Element, bool)>,
    ) {
        let line = self.line(at);
        let output = self.out.outside.output(source, port);
        let mut found = Vec::new();
        if output.is_none() && self.out.outside.is_island(source) {
            // PORT-18, PORT-19.
            found.push(finding("E-PORT-03", line));
        }
        let mut unsure = false;
        let all = options.how == How::All;
        let mut events = all;
        if let Some(output) = output.map(|k| &self.out.outside.outputs[k]) {
            events |= output.events;
            // PORT-07.
            if !events && options.init.is_none() && output.init.is_none() {
                found.push(finding("E-PORT-02", line));
            }
            // PORT-21.
            if output.events && (options.read || options.init.is_some()) {
                match input {
                    None => found.push(finding("E-FORM-03", line)),
                    // At an input that names events its head is not written as one.
                    Some(_) => unsure = true,
                }
            }
        }
        self.out.repeated.append(&mut found);
        if unsure {
            self.unstated(TYPE_AT_A_PORT);
        }
        self.out.roles[node] = Role::Read(self.out.outside.reads.len());
        self.out.outside.reads.push(Read {
            node,
            output,
            events,
            seen: events && output.is_some(),
            init: options.init,
            offset: options.offset,
            input,
        });
    }

    /// PORT-23: `:offset` stands at events that an island on the sample clock reads, and is a whole
    /// number of at least 0.
    fn offset_fits(&self, read: usize, offset: usize, samples: bool) -> bool {
        let outside = &self.out.outside;
        let (Some(output), Some(text)) = (outside.reads[read].output, self.number(offset)) else {
            return true;
        };
        let whole = !text.contains('.')
            && (!text.starts_with('-') || text[1..].bytes().all(|b| b == b'0'));
        outside.outputs[output].events && samples && whole
    }

    /// What only the whole program shows: whether an island that is not on the sample clock reads
    /// with an `:offset` (PORT-23), and whether the body of an `every-when` reads events
    /// (EVERY-11).
    pub(crate) fn readers(&mut self) {
        let reads = &self.out.outside.reads;
        let mut offsets = Vec::new();
        for (k, read) in reads.iter().enumerate().filter(|(_, read)| read.input.is_none()) {
            offsets.extend(read.offset.map(|offset| (k, offset, read.node)));
        }
        let every = |role: &Role| matches!(role, Role::EveryWhen { .. });
        let slower = self.out.roles.iter().any(every);
        let slower = slower && reads.iter().any(|read| read.seen);
        if offsets.is_empty() && !slower && self.out.outside.heads.is_empty() {
            return;
        }
        let mut paths = Paths::new(self.tree, &self.out);
        let mut found = Vec::new();
        let (mut open, mut unsure) = (None, None);
        if !offsets.is_empty() {
            let mut places = self.out.main(self.tree);
            let mut names = HashSet::from(["main"]);
            for island in &self.out.outside.islands {
                if names.insert(&island.name) && !island.samples {
                    places.extend(&island.body);
                }
            }
            let reached = paths.reached(&places);
            for (read, offset, node) in offsets {
                if !self.offset_fits(read, offset, !reached[node]) {
                    found.push(finding("E-FORM-03", self.line(node)));
                }
            }
        }
        match starts_in_heads(self.tree, &self.out, &mut paths) {
            Ok(mut more) => found.append(&mut more),
            Err(reason) => unsure = Some(reason),
        }
        if slower {
            let (mut more, sure) = events_in_every_when(self.tree, &self.out, &mut paths);
            // Which of the findings the model gives beside one it is not sure of, no rule says.
            match more.is_empty() {
                true if !sure => open = Some(SIGNATURES),
                false if !sure => unsure = Some(SIGNATURES),
                _ => found.append(&mut more),
            }
        }
        if paths.visited > MOST_VISITED {
            unsure = Some(LARGE);
        }
        self.out.repeated.append(&mut found);
        if let Some(reason) = open {
            self.open(reason);
        }
        if let Some(reason) = unsure {
            self.unstated(reason);
        }
    }
}

/// The ways from a body into what it calls.
struct Paths<'s> {
    scoped: &'s Scoped,
    /// For each leaf that is a use of a name, its binding.
    used: Vec<Option<usize>>,
    /// For each binding, the `fn` in its expression of which it is the innermost.
    named: Vec<Vec<usize>>,
    visited: usize,
}

impl<'s> Paths<'s> {
    fn new(tree: &Tree<'_>, scoped: &'s Scoped) -> Self {
        let mut used = vec![None; tree.nodes().len()];
        for of in &scoped.uses {
            used[of.node] = Some(of.binding);
        }
        // The bindings of the `let` by their expressions, the innermost around a node last.
        let mut bound: Vec<Option<usize>> = vec![None; tree.nodes().len()];
        for (binding, of) in scoped.bindings.iter().enumerate() {
            if scoped.roles[of.form()].is_let() {
                bound[of.expression] = Some(binding);
            }
        }
        let mut named = vec![Vec::new(); scoped.bindings.len()];
        let mut around: Vec<(usize, usize)> = Vec::new();
        for node in 0..tree.nodes().len() {
            while around.last().is_some_and(|&(end, _)| end <= node) {
                around.pop();
            }
            around.extend(bound[node].map(|binding| (scoped.ends[node], binding)));
            if let (Role::Fn { .. }, Some(&(_, binding))) = (&scoped.roles[node], around.last()) {
                named[binding].push(node);
            }
        }
        Paths {
            scoped,
            used,
            named,
            visited: 0,
        }
    }

    /// The nodes in these places and in what they reach: the operators they call and the `fn` whose
    /// names they read, also through those.
    fn reached(&mut self, places: &[usize]) -> Vec<bool> {
        let mut inside = vec![false; self.used.len()];
        let mut todo = places.to_vec();
        while let Some(root) = todo.pop() {
            let mut node = root;
            while node < self.scoped.ends[root] && self.visited <= MOST_VISITED {
                if inside[node] {
                    node = self.scoped.ends[node];
                    continue;
                }
                inside[node] = true;
                self.visited += 1;
                if let Role::Call { defop, .. } = self.scoped.roles[node] {
                    todo.push(self.scoped.defops[defop].node);
                }
                if let Some(binding) = self.used[node] {
                    todo.extend(&self.named[binding]);
                }
                node += 1;
            }
        }
        inside
    }
}

/// The calls that read what is outside or act on it.
const OUTSIDE: [&str; 11] = [
    "port", "control", "stored", "fired?", "random", "random2", "random3", "new-id", "send", "emit",
    "Save",
];

/// PORT-22: what stands under `:init` in the head of an island neither reads nor acts nor has
/// state, and neither does what it calls.
fn starts_in_heads(
    tree: &Tree<'_>,
    scoped: &Scoped,
    paths: &mut Paths<'_>,
) -> Result<Vec<Finding>, &'static str> {
    let mut found = Vec::new();
    for island in &scoped.outside.islands {
        for entry in island.inputs.iter().chain(&island.outputs) {
            let Some(init) = entry.init else {
                continue;
            };
            let has_state = |node: usize| match scoped.roles[node] {
                Role::Prev { .. } | Role::EveryWhen { .. } | Role::Pulse(_) => true,
                Role::Call { defop, .. } => scoped.defops[defop].stateful,
                _ => false,
            };
            let mut free = !(init..scoped.ends[init]).any(has_state);
            let inside = paths.reached(&[init]);
            for node in (0..inside.len()).filter(|&node| inside[node]) {
                let role = &scoped.roles[node];
                let outside = head_of(tree, node).is_some_and(|head| OUTSIDE.contains(&head));
                if outside && matches!(role, Role::Apply(_) | Role::Call { .. }) {
                    // A name of the program that is written like such a call.
                    return Err(SIGNATURES);
                }
                free &= !outside && !matches!(role, Role::Entered { .. });
            }
            if !free {
                found.push(finding("E-FREI-01", tree.nodes()[entry.node].line));
            }
        }
    }
    Ok(found)
}

/// EVERY-11: an `every-when` in whose body the tick reads events. The model does not always see
/// whether a value is events; where it does not in such a body, it is not determined. The findings,
/// and whether the model sees it everywhere.
fn events_in_every_when(
    tree: &Tree<'_>,
    scoped: &Scoped,
    paths: &mut Paths<'_>,
) -> (Vec<Finding>, bool) {
    let events = events(tree, scoped, &paths.used);
    // The model looks at each `port` and at each use of a name.
    let looked: Vec<usize> = (0..tree.nodes().len())
        .filter(|&node| {
            let read = matches!(scoped.roles[node], Role::Read(r) if scoped.outside.reads[r].input.is_none());
            read || paths.used[node].is_some()
        })
        .collect();
    if !looked.iter().any(|&node| events[node] == Some(true)) {
        return (Vec::new(), true);
    }
    let (mut found, mut sure) = (Vec::new(), true);
    for (node, role) in scoped.roles.iter().enumerate() {
        let Role::EveryWhen { body, .. } = role else {
            continue;
        };
        let inside = paths.reached(body);
        let mut reads = looked.iter().filter(|&&node| inside[node]);
        if reads.clone().any(|&node| events[node] == Some(true)) {
            found.push(finding("E-TAKT-01", tree.nodes()[node].line));
        } else if reads.any(|&node| events[node].is_none()) {
            sure = false;
        }
    }
    (found, sure)
}

/// For each node whether its value is events, as far as the model sees it: through names, `let` and
/// `if`; none where it does not.
fn events(tree: &Tree<'_>, scoped: &Scoped, used: &[Option<usize>]) -> Vec<Option<bool>> {
    let nodes = tree.nodes();
    // What the value of a node comes from, and whether each of it can be the value.
    let sources = |node: usize| -> Result<(Vec<usize>, bool), Option<bool>> {
        if let Role::Read(read) = scoped.roles[node] {
            return Err(Some(scoped.outside.reads[read].seen));
        }
        let children = match &nodes[node].item {
            Item::Leaf(text) => {
                let binding = used[node].filter(|_| leaf::kind(text) == Kind::Name);
                let Some(binding) = binding.map(|b| &scoped.bindings[b]) else {
                    return Err(Some(false));
                };
                return match scoped.roles[binding.form()] {
                    Role::Body { .. } => Ok((vec![binding.expression], true)),
                    Role::Island(_) => Ok((vec![binding.expression], true)),
                    // A parameter.
                    _ => Err(None),
                };
            }
            Item::Seq {
                bracket: Bracket::Round,
                children,
            } => children,
            Item::Seq { .. } => return Err(Some(false)),
        };
        match head_of(tree, node) {
            Some("if") => Ok((children[2..].to_vec(), true)),
            Some("let") => Ok((children[children.len() - 1..].to_vec(), true)),
            Some("count" | "control") | None => Err(Some(false)),
            Some(_) => Ok((children[1..].to_vec(), false)),
        }
    };
    let mut known: Vec<Option<bool>> = vec![None; nodes.len()];
    let (mut done, mut open) = (vec![false; nodes.len()], vec![false; nodes.len()]);
    for start in 0..nodes.len() {
        let mut todo = vec![start];
        while let Some(&node) = todo.last() {
            if done[node] {
                todo.pop();
                continue;
            }
            known[node] = match sources(node) {
                Err(value) => value,
                Ok((from, passes)) => {
                    // What is open already comes from itself: a counter.
                    let first = !std::mem::replace(&mut open[node], true);
                    let missing: Vec<usize> =
                        from.iter().copied().filter(|&k| !done[k] && !open[k]).collect();
                    if first && !missing.is_empty() {
                        todo.extend(missing);
                        continue;
                    }
                    let mut values = from.iter().map(|&k| known[k].filter(|_| done[k]));
                    if passes && values.clone().any(|v| v == Some(true)) {
                        Some(true)
                    } else {
                        values.all(|v| v == Some(false)).then_some(false)
                    }
                }
            };
            done[node] = true;
            todo.pop();
        }
    }
    known
}

/// How often the checker looks for the types of the outputs of `main`: one of them can have the type
/// of what `main` reads from another.
const ROUNDS: usize = 4;

/// Checks a program of which the engine lacks no part: as the model does, which does not know what
/// a reader reads, and then with the types of the ports.
pub(crate) fn check(tree: &Tree<'_>, scoped: &Scoped) -> Checked {
    let outside = &scoped.outside;
    let mut first = check::check(tree, scoped, None);
    let mut elements: Vec<(Element, bool)> =
        outside.outputs.iter().map(|output| (output.element, true)).collect();
    let of_main = |checked: &Checked, elements: &mut Vec<(Element, bool)>| {
        let mut changed = false;
        for (element, output) in elements.iter_mut().zip(&outside.outputs) {
            if let Some(value) = output.first.filter(|_| element.0 == Element::Other) {
                let of = checked.sent.get(&value).copied();
                let (of, seen) = of.unwrap_or((Element::Other, false));
                changed |= of != Element::Other;
                *element = (of, element.1 && seen);
            }
        }
        changed
    };
    of_main(&first, &mut elements);
    // Beside a message whose type the model does not know it sees only what a literal says by itself.
    for role in &scoped.roles {
        let &Role::Send {
            value,
            goal: Goal::Main(output),
        } = role
        else {
            continue;
        };
        let known = first.sent.get(&value).is_none_or(|of| of.0 != Element::Other);
        let of = outside.outputs[output].first.expect("an output of main");
        let literal = matches!(scoped.roles[of], Role::Literal);
        elements[output].1 &= known || literal && elements[output].0 != Element::Int;
    }
    let stops = first.unstated.is_some()
        || first.open.is_some()
        || first.findings.iter().any(Finding::is_error);
    if outside.reads.is_empty() || stops {
        first.elements = elements;
        return first;
    }
    let mut second = check::check(tree, scoped, Some(&elements));
    for _ in 0..ROUNDS {
        if !of_main(&second, &mut elements) {
            break;
        }
        second = check::check(tree, scoped, Some(&elements));
    }
    first.open = if second.unstated.is_some()
        || second.findings != first.findings
        || second.floats != first.floats
        || outside.reads.iter().any(|read| read.differs(outside, &elements))
    {
        Some(TYPE_AT_A_PORT)
    } else {
        second.open
    };
    first.elements = elements;
    first
}

impl Checker {
    /// What a reader is: with the types of the ports it has that of its port, or events of it
    /// (PORT-17), and without them none that is known.
    pub(crate) fn read(
        &mut self,
        id: usize,
        line: u32,
        read: &Read,
        elements: Option<&[(Element, bool)]>,
        known: &[Node],
    ) -> Node {
        let element = elements.zip(read.output).map(|(of, output)| of[output].0);
        let mut node = match element {
            Some(of) if read.events => Node::typed(Type::Events(of)),
            Some(of) => match of.declared() {
                Some(declared) => self.declared(&declared),
                None => Node::UNKNOWN,
            },
            None => Node::UNKNOWN,
        };
        if let Some(init) = read.init.filter(|_| read.input.is_none()) {
            let of = known[init];
            node.names = of.names;
            node.outer = of.outer;
            node.flawed = of.flawed;
        }
        if read.input.is_some() {
            node.name_of(id, line);
        }
        node
    }

    /// `(count e)` over events is how many there are (LIB-31); over anything else it is of the
    /// part that brings the collections.
    pub(crate) fn counted(&mut self, of: Node, typed: bool) -> Node {
        match self.now(of.given) {
            Given::Typed(Type::Events(_)) => {}
            Given::Spoiled(None) if !typed => {}
            _ => self.unstated(part::COLLECTIONS),
        }
        let mut node = self.declared(&Declared::Int);
        node.names = span(node.names, of.names);
        node.outer = of.outer;
        node.flawed = of.flawed;
        node.deep = of.deep;
        node.chained = of.chained;
        node
    }

    /// The type of a message, as a port has one, and whether the model sees it: of a number written
    /// without a point it does not where that meets a type it does not know (NUM-08).
    pub(crate) fn element(&mut self, of: Node, beside: &HashSet<usize>) -> (Element, bool) {
        let element = match self.now(of.given) {
            Given::Typed(Type::Number(group)) => {
                let float = self.is_float(group);
                let seen = float && of.pointed || !self.is_among(group, beside);
                return (if float { Element::Float } else { Element::Int }, seen);
            }
            Given::Typed(Type::Bool) => Element::Bool,
            Given::Typed(Type::String) => Element::String,
            Given::Typed(Type::Unit) => Element::Unit,
            _ => Element::Other,
        };
        (element, element != Element::Other)
    }

    /// What stands under `:init` in the head of an island the model does not type: it gives no
    /// finding of a type in it, and what it computes there is not determined. Takes such findings
    /// away again.
    pub(crate) fn in_a_head(&mut self, scoped: &Scoped, id: usize, before: usize) {
        if is_in_a_head(scoped, id) && self.count().0 > before {
            self.take_back(before);
            self.open_at(TYPE_AT_A_PORT);
        }
    }
}

/// Whether the node stands under `:init` in the head of an island.
pub(crate) fn is_in_a_head(scoped: &Scoped, node: usize) -> bool {
    let init = scoped.outside.head_at(node);
    init.is_some_and(|init| node < scoped.ends[init])
}

/// A message on its way.
#[derive(Clone, Debug)]
struct Letter {
    sent: i128,
    leaves: i128,
    value: Value,
}

/// What a run keeps of the ports: the messages of each output that may still be read, in the order
/// they were sent, and the start value each reader read first.
pub(crate) struct Post {
    letters: Vec<VecDeque<Letter>>,
    starts: HashMap<(Owner, usize), Value>,
    /// The latest `:offset` of the program.
    latest: u64,
}

impl Post {
    pub(crate) fn new(tree: &Tree<'_>, scoped: &Scoped) -> Result<Self, &'static str> {
        let mut latest = 0;
        for read in &scoped.outside.reads {
            latest = latest.max(read.samples(tree)?.unwrap_or(0));
        }
        Ok(Post {
            letters: vec![VecDeque::new(); scoped.outside.outputs.len()],
            starts: HashMap::new(),
            latest,
        })
    }

    /// A message leaves (ISLAND-04).
    pub(crate) fn send(&mut self, output: usize, sent: i128, leaves: i128, value: &Value) {
        self.letters[output].push_back(Letter {
            sent,
            leaves,
            value: value.clone(),
        });
    }

    /// Drops what no tick reads again: a message before one that every island has behind it.
    pub(crate) fn forget(&mut self, islands: &[(Clock, u64)]) {
        for letters in &mut self.letters {
            let behind = |letter: &Letter| {
                islands.iter().all(|&(clock, begun)| {
                    let offset = self.latest.max(clock.block());
                    clock.arrival(letter.sent, letter.leaves, offset) < begun
                })
            };
            while letters.get(1).is_some_and(behind) {
                letters.pop_front();
            }
        }
    }
}

impl Read {
    /// Whether it is an input that names another type than what it reads has: no rule says what that
    /// gives (NR-135).
    fn differs(&self, outside: &Outside, elements: &[(Element, bool)]) -> bool {
        let Some((output, named)) = self.output.zip(self.input) else {
            return false;
        };
        named != (elements[output].0, outside.outputs[output].events)
    }

    /// How many samples later the events come, as `:offset` says.
    fn samples(&self, tree: &Tree<'_>) -> Result<Option<u64>, &'static str> {
        let Some(offset) = self.offset else {
            return Ok(None);
        };
        let Item::Leaf(text) = tree.nodes()[offset].item else {
            return Ok(None);
        };
        // -0 is 0.
        let digits = text.trim_start_matches('-');
        digits.parse().map(Some).map_err(|_| FAR)
    }

    /// Where its start value stands: at the reader, seen from its instance, or at the port, which
    /// sees nothing around it (PORT-09, PORT-22).
    pub(crate) fn start(&self, scoped: &Scoped, instance: usize) -> (usize, usize) {
        let at_port = || {
            let output = self.output.expect("the checker saw the output");
            scoped.outside.outputs[output].init
        };
        match self.init {
            Some(init) => (instance, init),
            None => (0, at_port().expect("the checker saw a start value")),
        }
    }
}

/// The tick of an island that computes.
pub(crate) struct Turn<'r> {
    pub(crate) owner: Owner,
    pub(crate) k: u64,
    pub(crate) clock: Clock,
    /// It computes on the sample clock.
    pub(crate) samples: bool,
    pub(crate) elements: &'r [(Element, bool)],
    pub(crate) post: &'r mut Post,
}

impl Turn<'_> {
    /// What the tick reads from a port, none where that is the start value (PORT-04, PORT-05).
    pub(crate) fn read(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        read: &Read,
        active: &[bool],
    ) -> Result<Option<Column>, &'static str> {
        let output = read.output.expect("the checker saw the output");
        let of = &scoped.outside.outputs[output];
        if of.owner == self.owner && self.clock.block() > 1 {
            return Err(OWN_OUTPUT);
        }
        let letters = self.post.letters[output].iter().rev();
        if !read.events {
            let mut read = letters.filter(|l| self.clock.arrival(l.sent, l.leaves, 0) <= self.k);
            let last = read.next();
            return Ok(last.map(|l| Column::of(&l.value, active)));
        }
        // ISLAND-33: on the sample clock the events of a port come a block later, or as many
        // samples as `:offset` says.
        let offset = match of.events && self.samples {
            true => read.samples(tree)?.unwrap_or(self.clock.block()),
            false => 0,
        };
        let mut here = Vec::new();
        for letter in letters {
            let tick = self.clock.arrival(letter.sent, letter.leaves, offset);
            if tick < self.k {
                break;
            }
            if tick == self.k {
                here.push(letter.value.clone());
            }
        }
        if !here.is_empty() && self.elements[output].0 == Element::Other {
            return Err(TYPE_AT_A_PORT);
        }
        here.reverse();
        let events = Data::Events(vec![here; active.len()]);
        Ok(Some(Column::new(events, active.to_vec())))
    }

    /// A start value has the type of its port (PORT-17), and what it is when a reader reads it
    /// later than at first, no rule says.
    pub(crate) fn begin(
        &mut self,
        scoped: &Scoped,
        read: &Read,
        start: &Column,
    ) -> Result<(), &'static str> {
        let output = read.output.expect("the checker saw the output");
        debug_assert!(output < scoped.outside.outputs.len());
        let (element, seen) = self.elements[output];
        if !seen || !element.holds(&start.data) {
            return Err(SIGNATURES);
        }
        let value = start.value(0);
        let first = self.post.starts.entry((self.owner, read.node));
        if *first.or_insert_with(|| value.clone()) != value {
            return Err(START_CHANGES);
        }
        Ok(())
    }

    /// A message of an island has the type of the port (PORT-17); an output of `main` has the type
    /// of its messages (PORT-34).
    pub(crate) fn fits(&self, goal: Goal, value: &Column) -> Result<(), &'static str> {
        match goal {
            Goal::Own(output) if !self.elements[output].0.holds(&value.data) => Err(SIGNATURES),
            _ => Ok(()),
        }
    }
}
