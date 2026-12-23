//! `port` and the entries under `:in` and `:out` of an island (`61-ports`): how they are written,
//! which outputs a program has, who reads them, and what the checker finds on that without types.

use std::collections::HashSet;

use super::effect::{is_declaration, is_output};
use super::source::is_source;
use super::{Context, Role, Scoped, Step, Walk, finding};
use crate::Finding;
use crate::calls::LARGE;
use crate::check::NUMBER_OF_FINDINGS;
use crate::effect::{SIGNATURES, head_of};
use crate::island::Island;
use crate::leaf::{self, Kind};
use crate::part;
use crate::port::{
    ALL_AT_A_CONTROL, AT_A_TRIGGER, Element, Entry, How, Options, Output, Owner, Read,
    TYPE_AT_A_PORT, to_input,
};
use crate::read::{Bracket, Item, Tree};

/// How many nodes the walks along calls visit for one program before the engine stops.
const MOST_VISITED: usize = 1 << 23;

impl Walk<'_, '_> {
    /// What stands outside of `main`, before the walk begins: a reader may stand before what it
    /// reads.
    pub(super) fn outside(&mut self) -> Result<(), &'static str> {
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
                if let Some(head) = head.filter(|head| is_source(head)) {
                    self.source(top, head, children);
                }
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
                if self.out.outside.of_main(target).is_none() && is_output(tree, target) {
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

    /// Whether a `count` may count events: then it is one that does.
    pub(super) fn counts_events(&mut self, node: usize, children: &[usize]) -> bool {
        let counts = children.len() == 2 && !self.out.outside.outputs.is_empty();
        if counts {
            self.out.roles[node] = Role::Count(children[1]);
        }
        counts
    }

    /// The entries under `:in` or `:out` (PORT-01); none where one of them is not written as one.
    pub(super) fn entries(&self, side: Option<usize>, inputs: bool) -> Option<Vec<Entry>> {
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
        let options = self.reader_options(&pairs, known);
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
            of,
            element: self.leaf(of).map_or(Element::Other, Element::of),
            events,
            from: first(":from"),
            init: options.init,
            elsewhere: first(":on").or(first(":to")).is_some(),
            options,
        })
    }

    /// Pairs of a keyword and a value.
    pub(super) fn pairs(&self, rest: &[usize]) -> Option<Vec<(&str, usize)>> {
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

    pub(super) fn reader_options(&self, pairs: &[(&str, usize)], known: &[&str]) -> Options {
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
    pub(super) fn port_form(&mut self, node: usize, children: &[usize], context: Context) {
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
        let options = self.reader_options(&pairs, &[":read", ":init", ":offset"]);
        self.open_options(&options);
        if self.out.outside.sources.triggers.contains_key(source) {
            self.open(AT_A_TRIGGER);
        } else if !self.out.outside.knows(source) {
            self.open(part::SOURCES);
        }
        self.reader(node, node, source, port, &options, None);
        self.start_value(node, options.init, context);
    }

    /// A read that is not written as one: nothing in it is read.
    pub(super) fn unread(&mut self, node: usize) {
        self.open(SIGNATURES);
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
    }

    /// What stands under `:init` at a reader counts as the start value of a `prev` does (PORT-31).
    pub(super) fn start_value(&mut self, node: usize, init: Option<usize>, context: Context) {
        self.steps.push(Step::Leave(node));
        if let Some(init) = init {
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(init, context));
            self.steps.push(Step::Start(init));
        }
    }

    /// What stands under `:out` of an island beside its names.
    pub(super) fn output_entries(&mut self, island: usize) {
        for k in 0..self.out.outside.islands[island].outputs.len() {
            let entry = self.out.outside.islands[island].outputs[k].clone();
            self.open_options(&entry.options);
            if entry.elsewhere {
                self.open(part::SOURCES);
            }
        }
    }

    /// The input `k` of an island: it reads what `(port q n)` with the same words reads (PORT-20).
    pub(super) fn input(&mut self, island: usize, k: usize) {
        let of = &self.out.outside.islands[island];
        let (name, entry) = (of.name.clone(), of.inputs[k].clone());
        self.open_options(&entry.options);
        let source = entry.from.map(|from| self.leaf(from).unwrap_or(""));
        let named = self.leaf(entry.of).and_then(|name| self.types.get(name));
        let element = match (entry.element, named) {
            (Element::Other, Some(&Ok(of))) => Element::Defined(of),
            (element, _) => element,
        };
        let typed = Some((element, entry.events));
        let triggers = &self.out.outside.sources.triggers;
        let trigger = source.filter(|&source| triggers.contains_key(source));
        let known = source.is_none_or(|source| self.out.outside.knows(source));
        if entry.elsewhere || !known && trigger.is_none() {
            self.open(part::SOURCES);
        }
        match source {
            // SRC-22.
            Some(source) => {
                let (source, port) = match trigger {
                    Some(trigger) => ("show", trigger.to_string()),
                    None => (source, entry.word.clone()),
                };
                self.reader(entry.name, entry.node, source, &port, &entry.options, typed);
            }
            // SRC-08.
            None => {
                let port = to_input(&name, &entry.word);
                self.reader(entry.name, entry.node, "show", &port, &entry.options, typed);
            }
        }
        let read = self
            .out
            .outside
            .reads
            .last_mut()
            .expect("it was just noted");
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
        let brought = source == "show" && self.may_be_brought(node);
        if output.is_none() && self.out.outside.has_outputs(source) && !brought {
            // PORT-18, PORT-19, SRC-02.
            found.push(finding("E-PORT-03", line));
        }
        let mut unsure = false;
        let all = options.how == How::All;
        // A Control read as an output of `show` (PORT-26).
        let sources = &self.out.outside.sources;
        if all && output.is_some_and(|output| sources.control(output).is_some()) {
            self.open(ALL_AT_A_CONTROL);
        }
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
        self.reads(Read {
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
        let whole =
            !text.contains('.') && (!text.starts_with('-') || text[1..].bytes().all(|b| b == b'0'));
        outside.outputs[output].events && samples && whole
    }

    /// What only the whole program shows: whether an island that is not on the sample clock reads
    /// with an `:offset` (PORT-23), and whether the body of an `every-when` reads events
    /// (EVERY-11).
    pub(super) fn readers(&mut self) {
        let reads = &self.out.outside.reads;
        let mut offsets = Vec::new();
        for (k, read) in reads
            .iter()
            .enumerate()
            .filter(|(_, read)| read.input.is_none())
        {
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
        if paths.is_large() {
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
pub(super) struct Paths<'s> {
    scoped: &'s Scoped,
    /// For each leaf that is a use of a name, its binding.
    used: Vec<Option<usize>>,
    /// For each binding, the `fn` in its expression of which it is the innermost.
    named: Vec<Vec<usize>>,
    visited: usize,
}

impl<'s> Paths<'s> {
    pub(super) fn new(tree: &Tree<'_>, scoped: &'s Scoped) -> Self {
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
    pub(super) fn reached(&mut self, places: &[usize]) -> Vec<bool> {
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

    /// Whether the walks have visited too many nodes to say more.
    pub(super) fn is_large(&self) -> bool {
        self.visited > MOST_VISITED
    }
}

/// The calls that read what is outside or act on it.
const OUTSIDE: [&str; 11] = [
    "port", "control", "stored", "fired?", "random", "random2", "random3", "new-id", "send",
    "emit", "Save",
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
            if !is_free(tree, scoped, paths, init)? {
                found.push(finding("E-FREI-01", tree.nodes()[entry.node].line));
            }
        }
    }
    Ok(found)
}

/// The reason to stop where the bare name of an operator that reads stands at a place that must not
/// read: PORT-22 wants `E-FREI-01` there, and the model of `spec-commit` does not give it (#371).
const READING_NAME: &str = "bare name that reads";

/// Whether an expression neither reads nor acts nor has state, and neither does what it calls; the
/// reason to stop where a name of the program is written like a call that does, and at
/// [`READING_NAME`].
pub(super) fn is_free(
    tree: &Tree<'_>,
    scoped: &Scoped,
    paths: &mut Paths<'_>,
    of: usize,
) -> Result<bool, &'static str> {
    let has_state = |node: usize| match scoped.roles[node] {
        Role::Prev { .. } | Role::EveryWhen { .. } | Role::Pulse(_) => true,
        Role::Call { defop, .. } => scoped.defops[defop].stateful,
        _ => false,
    };
    let mut free = !(of..scoped.ends[of]).any(has_state);
    let inside = paths.reached(&[of]);
    for node in (0..inside.len()).filter(|&node| inside[node]) {
        let role = &scoped.roles[node];
        let outside = head_of(tree, node).is_some_and(|head| OUTSIDE.contains(&head));
        let named = matches!(role, Role::Apply(_) | Role::Call { .. }) || role.is_built();
        if outside && named {
            return Err(SIGNATURES);
        }
        free &= !outside && !matches!(role, Role::Entered { .. } | Role::Moment(_));
    }
    if free && reads_behind_a_name(scoped, paths, inside) {
        return Err(READING_NAME);
    }
    Ok(free)
}

/// Whether an operator reads or acts whose bare name stands in these nodes, or in what such an
/// operator reaches.
fn reads_behind_a_name(scoped: &Scoped, paths: &mut Paths<'_>, mut inside: Vec<bool>) -> bool {
    let mut seen = vec![false; scoped.defops.len()];
    loop {
        let mut bodies = Vec::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            if let (true, &Role::Bare { defop, .. }) = (inside[node], role)
                && !std::mem::replace(&mut seen[defop], true)
            {
                bodies.push(scoped.defops[defop].node);
            }
        }
        if bodies.is_empty() {
            return false;
        }
        inside = paths.reached(&bodies);
        let reads = |role: &Role| match role {
            Role::Read(_) | Role::Fired(_) | Role::Entered { .. } | Role::Moment(_) => true,
            Role::Send { .. } | Role::Act => true,
            Role::Make(maker) => maker.reads_its_place(),
            _ => false,
        };
        if (scoped.roles.iter().zip(&inside)).any(|(role, &inside)| inside && reads(role)) {
            return true;
        }
    }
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
    // A `fired?` reads the events of its trigger, whatever it gives (SRC-20).
    let fired: Vec<usize> = (0..tree.nodes().len())
        .filter(|&node| matches!(scoped.roles[node], Role::Fired(Some(_))))
        .collect();
    // Of the name of a method, and of a record or a case that builds a value, the model does not see
    // it either.
    let hidden: Vec<usize> = (0..tree.nodes().len())
        .filter(|&node| match &scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                scoped.defops[*defop].method.is_some()
            }
            role => role.is_built(),
        })
        .collect();
    if fired.is_empty() && !looked.iter().any(|&node| events[node] == Some(true)) {
        return (Vec::new(), true);
    }
    let (mut found, mut sure) = (Vec::new(), true);
    for (node, role) in scoped.roles.iter().enumerate() {
        let Role::EveryWhen { body, .. } = role else {
            continue;
        };
        let inside = paths.reached(body);
        let mut reads = looked.iter().filter(|&&node| inside[node]);
        if fired.iter().any(|&node| inside[node])
            || reads.clone().any(|&node| events[node] == Some(true))
        {
            found.push(finding("E-TAKT-01", tree.nodes()[node].line));
        } else if reads.any(|&node| events[node].is_none())
            || hidden.iter().any(|&node| inside[node])
        {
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
                    let missing: Vec<usize> = from
                        .iter()
                        .copied()
                        .filter(|&k| !done[k] && !open[k])
                        .collect();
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
