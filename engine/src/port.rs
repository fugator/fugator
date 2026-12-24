//! Ports (`61-ports`): the outputs of the islands of a program, who reads them and how, and what a
//! tick reads.
//!
//! An output keeps its messages in the order they were sent. A reader finds by the clock of its
//! island which of them its tick reads (`island.rs`): with `:latest` the last one delivered to it
//! so far, before the first the start value (PORT-04, PORT-06), and events those delivered to this
//! tick (PORT-05). A message is dropped once no island can read it again.
//!
//! What a reader reads has the type of the port (PORT-17), but the model does not know that when
//! it checks a program (box `signatures` of `20-expressions`). `check/port.rs` says what the engine
//! makes of that. A tick stops where it sends a value of another type than its port has, or reads
//! such a start value.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::Value;
use crate::column::{Column, Data};
use crate::compute::{self, Side};
use crate::effect::Goal;
use crate::island::{Clock, Island};
use crate::kernel::Device;
use crate::part::FAULT;
use crate::read::{Item, Tree};
use crate::scope::{Declared, Role, Scoped};
use crate::source::Sources;
use crate::stored::{Declarations, SHAPES, Store};

/// The questions of the model that stop a run: a start value that changes, an island on the sample
/// clock that reads its own output, a `prev` that carries events, `port` at a trigger, `:all` at a
/// control.
const START_CHANGES: &str = "NR-74";
const OWN_OUTPUT: &str = "NR-76";
pub(crate) const CARRIED: &str = "NR-86";
pub(crate) const AT_A_TRIGGER: &str = "NR-69";
pub(crate) const ALL_AT_A_CONTROL: &str = "NR-75";
/// The reason to stop at an `:offset` of more samples than the engine counts.
const FAR: &str = "later events than the engine counts";
/// The reason to stop where more than [`MOST_LETTERS`] messages are on their way.
pub(crate) const MANY_LETTERS: &str = "more messages than the engine keeps";
/// The reason not to go over to a version in which a tick may read a message that a program that plays
/// has dropped, as no island of the version before could read it.
const FORGOTTEN: &str = "messages that the engine has dropped";
/// How many messages a run keeps at most (ADR-0053 sentence 5): those of the ticks that begin at one
/// time and those that some tick may still read.
pub(crate) const MOST_LETTERS: usize = 1 << 20;
/// How many of them it keeps at most only for a version that may come: those that the program sends always
/// find room.
const SPARE: usize = MOST_LETTERS / 2;

/// The reason to stop where only the types of the ports, or of what stands under `:init` in the head
/// of an island, show an error: the model does not see them yet (#356).
pub(crate) const TYPE_AT_A_PORT: &str = "type at a port";

/// Which calls of operators lead to a reader, from the inside out, and whether it stands in the body of
/// a `for-each`.
#[derive(Clone, Default)]
pub(crate) struct Route {
    pub(crate) calls: Vec<usize>,
    in_an_element: bool,
}

impl Route {
    /// It leads through the code of this node.
    pub(crate) fn passes(&mut self, code: &Role) {
        self.in_an_element |= matches!(code, Role::ForEach { .. });
    }
}

/// The type of the values of a port, as far as the engine knows it (PORT-17).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Element {
    Int,
    Float,
    Bool,
    String,
    Unit,
    /// These only a Control has: a port of an island that names one, the model does not know.
    Keyword,
    ShowTime,
    Duration,
    Id,
    /// A record or an enum of the program: this one of [`Scoped::types`].
    Defined(usize),
    /// A type whose values the model does not carry through a port (box `signatures`).
    Other,
}

impl Element {
    /// The type that an entry in the head of an island names.
    pub(crate) fn of(name: &str) -> Element {
        match name {
            "Int" => Element::Int,
            "Float" => Element::Float,
            "Bool" => Element::Bool,
            "String" => Element::String,
            "Unit" => Element::Unit,
            _ => Element::Other,
        }
    }

    pub(crate) fn declared(self) -> Option<Declared> {
        Some(match self {
            Element::Int => Declared::Int,
            Element::Float => Declared::Float,
            Element::Bool => Declared::Bool,
            Element::String => Declared::String,
            Element::Unit => Declared::Unit,
            Element::Keyword => Declared::Keyword,
            Element::ShowTime => Declared::ShowTime,
            Element::Duration => Declared::Duration,
            Element::Id => Declared::Id,
            Element::Defined(of) => Declared::Named(of),
            Element::Other => return None,
        })
    }

    /// Whether a port of an island can have it, as far as the model knows.
    pub(crate) fn is_of_a_port(self) -> bool {
        !matches!(
            self,
            Element::Keyword
                | Element::ShowTime
                | Element::Duration
                | Element::Id
                | Element::Defined(_)
        )
    }

    /// Whether the column holds values of this type.
    pub(crate) fn holds(self, data: &Data, scoped: &Scoped) -> bool {
        if let Element::Defined(of) = self {
            return data.is_of(&scoped.types[of].names);
        }
        matches!(
            (self, data),
            (Element::Int, Data::Int(_))
                | (Element::Float, Data::Float(_))
                | (Element::Bool, Data::Bool(_))
                | (Element::String, Data::String(_))
                | (Element::Unit, Data::Unit(_))
                | (Element::Keyword, Data::Keyword(_))
                | (Element::ShowTime, Data::ShowTime(_))
                | (Element::Duration, Data::Duration(_))
                | (Element::Id, Data::Id(_))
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
    /// A device, which computes nothing.
    Device,
}

/// An entry under `:in` or `:out` of an island (PORT-01).
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) node: usize,
    /// The leaf of its name, and the name.
    pub(crate) name: usize,
    pub(crate) word: String,
    /// Where the type of its values stands, and that type.
    pub(crate) of: usize,
    pub(crate) element: Element,
    pub(crate) events: bool,
    /// What stands after `:from`.
    pub(crate) from: Option<usize>,
    pub(crate) init: Option<usize>,
    pub(crate) options: Options,
    /// `:on` or `:to`: the package of the devices says what they do.
    pub(crate) elsewhere: bool,
}

/// How a reader reads (PORT-03).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum How {
    #[default]
    Latest,
    All,
    /// `:interpolated`, or what no rule names: the box of the model.
    Else(&'static str),
}

/// The words at a reader.
#[derive(Clone, Debug, Default)]
pub(crate) struct Options {
    pub(crate) how: How,
    /// It says `:read`.
    pub(crate) read: bool,
    pub(crate) init: Option<usize>,
    pub(crate) offset: Option<usize>,
    /// A word twice, or one that no rule names here.
    pub(crate) unknown: bool,
}

/// An output: a port that messages go to.
#[derive(Clone, Debug)]
pub(crate) struct Output {
    pub(crate) owner: Owner,
    pub(crate) name: String,
    /// For an output of `main` it is what the first `send` to it gives (PORT-34).
    pub(crate) element: Element,
    pub(crate) events: bool,
    /// Its `:init`, at a Control its `:default` (PORT-29).
    pub(crate) init: Option<usize>,
    /// Where no one names the type, the expression that gives it: for an output of `main` what its
    /// first `send` sends, for a Control its `:default` or, without one, the `:init` of its first
    /// reader.
    pub(crate) first: Option<usize>,
}

/// A reader: a `port`, or an input of an island.
#[derive(Clone, Debug)]
pub(crate) struct Read {
    pub(crate) node: usize,
    /// What it reads; none where that does not exist, and then the program does not run.
    pub(crate) output: Option<usize>,
    /// It gives events.
    pub(crate) events: bool,
    /// The model sees that by what is written (EVERY-11): an input says so itself.
    pub(crate) seen: bool,
    /// Its own `:init` (PORT-09).
    pub(crate) init: Option<usize>,
    pub(crate) offset: Option<usize>,
    /// It is an input: the type it names, and whether it names events of it. Its value goes into the
    /// cell of its name (PREV-02).
    pub(crate) input: Option<(Element, bool)>,
}

/// What a program has beside `main`, and what goes in and out there.
#[derive(Debug, Default)]
pub(crate) struct Outside {
    pub(crate) islands: Vec<Island>,
    /// The names of the islands, also of those not written as one.
    pub(crate) written: HashSet<String>,
    pub(crate) outputs: Vec<Output>,
    /// Each output by who has it and its name; of two the first.
    names: HashMap<(String, String), usize>,
    pub(crate) reads: Vec<Read>,
    /// What stands under `:init` in the heads of the islands, in reading order.
    pub(crate) heads: Vec<usize>,
    pub(crate) sources: Sources,
    pub(crate) stored: Declarations,
}

impl Outside {
    /// The output `port` of `source`; of two islands with one name the first is meant (ISLAND-16).
    pub(crate) fn output(&self, source: &str, port: &str) -> Option<usize> {
        let key = (source.to_string(), port.to_string());
        let device = || self.sources.device(source, port);
        let output = self.names.get(&key).copied();
        output.or_else(|| device().filter(|_| !self.is_island(source)))
    }

    pub(crate) fn add(&mut self, source: &str, output: Output) {
        let key = (source.to_string(), output.name.clone());
        let hidden = match output.owner {
            Owner::Island(k) => {
                source == "main" || self.islands[..k].iter().any(|i| i.name == source)
            }
            Owner::Main | Owner::Show | Owner::Device => false,
        };
        if !hidden {
            self.names.entry(key).or_insert(self.outputs.len());
        }
        self.outputs.push(output);
    }

    /// Whether the engine knows what has this name (ISLAND-16, PORT-24, PORT-32, SRC-01).
    pub(crate) fn knows(&self, source: &str) -> bool {
        let island = matches!(source, "main" | "show") || self.written.contains(source);
        island || self.sources.is_device(source)
    }

    /// Whether it is known which outputs it has (PORT-18, PORT-19, SRC-02).
    pub(crate) fn has_outputs(&self, source: &str) -> bool {
        self.is_island(source) || self.sources.is_device(source)
    }

    /// Whether it is an island that is written as one, `main` or `show`.
    fn is_island(&self, source: &str) -> bool {
        matches!(source, "main" | "show") || self.islands.iter().any(|i| i.name == source)
    }

    /// Whether a Control or a trigger has this name, an output of `show` (PORT-26).
    pub(crate) fn is_of_the_show(&self, port: &str) -> bool {
        let mut outputs = self.outputs.iter();
        outputs.any(|output| output.owner == Owner::Show && output.name == port)
    }

    /// Whether an island has this name, also one that is not written as one.
    pub(crate) fn is_written(&self, name: &str) -> bool {
        self.written.contains(name)
    }

    /// The first `:init` in the head of an island at or before a node.
    pub(crate) fn head_at(&self, node: usize) -> Option<usize> {
        let after = self.heads.partition_point(|&init| init <= node);
        after.checked_sub(1).map(|k| self.heads[k])
    }

    /// The island whose `defisland` this is.
    pub(crate) fn island_at(&self, node: usize) -> Option<usize> {
        self.islands.iter().position(|island| island.node == node)
    }

    /// The name by which others read what this one sends.
    fn name_of(&self, owner: Owner) -> &str {
        match owner {
            Owner::Main => "main",
            Owner::Show => "show",
            Owner::Island(k) => &self.islands[k].name,
            // Its name is that of the declaration, but nothing it sends is a message of the run.
            Owner::Device => "",
        }
    }

    /// Who computes under this name.
    fn owner_of(&self, name: &str) -> Option<Owner> {
        match name {
            "main" => Some(Owner::Main),
            "show" => Some(Owner::Show),
            _ => {
                let island = self.islands.iter().position(|island| island.name == name);
                island.map(Owner::Island)
            }
        }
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
pub(crate) fn to_input(island: &str, input: &str) -> String {
    format!("{island} {input}")
}

/// A message on its way.
#[derive(Clone, Debug)]
struct Letter {
    sent: i128,
    leaves: i128,
    value: Value,
}

/// The reader of a start value in every version: the name of its island and the places that lead to it.
type Reader = (String, Vec<Vec<usize>>);

/// The outputs whose messages found no place, by the names of the island and the output, and the start
/// value that each reader without a place read first.
#[derive(Clone, Debug, Default)]
struct Gone {
    outputs: HashSet<(String, String)>,
    starts: HashMap<Reader, Value>,
}

/// What a run keeps of the ports: the messages of each output that may still be read, in the order
/// they were sent, and the start value each reader read first; and what the `Stored` hold.
pub(crate) struct Post {
    letters: Vec<VecDeque<Letter>>,
    starts: HashMap<(Owner, Vec<usize>, usize), Value>,
    /// What the `Stored` hold.
    pub(crate) store: Store,
    /// What found no place in the program at a swap, and may in one to come.
    gone: Gone,
    /// The latest `:offset` of the program.
    latest: u64,
    /// The latest times at which a message was sent and left that the run found every island to have
    /// behind it: those before it may be dropped.
    behind: Option<(i128, i128)>,
    /// How many messages it holds, and at how many it looks next for some to drop.
    held: usize,
    full: usize,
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
            store: Store::default(),
            gone: Gone::default(),
            latest,
            behind: None,
            held: 0,
            full: 0,
        })
    }

    /// A message leaves (ISLAND-04).
    pub(crate) fn send(
        &mut self,
        output: usize,
        sent: i128,
        leaves: i128,
        value: &Value,
    ) -> Result<(), &'static str> {
        if self.held >= MOST_LETTERS {
            return Err(MANY_LETTERS);
        }
        self.held += 1;
        self.letters[output].push_back(Letter {
            sent,
            leaves,
            value: value.clone(),
        });
        Ok(())
    }

    /// Drops what no tick reads again: a message before one that every island has behind it,
    /// whether it reads it or not; one that a version to come may bring counts as far as there is room.
    /// It looks only once there are twice as many as it left, so that a run looks at each message a few
    /// times.
    pub(crate) fn forget(&mut self, islands: impl Fn() -> Vec<Reads>, to_come: Option<Reads>) {
        if self.held() < self.full {
            return;
        }
        let mut islands = islands();
        let there = islands.len();
        islands.extend(to_come);
        self.drop_behind(&islands);
        let has_room = self.held() <= SPARE;
        if to_come.is_some() && !has_room {
            self.drop_behind(&islands[..there]);
        }
        self.full = 2 * self.held() + self.letters.len() + 1;
        if to_come.is_some() && has_room {
            self.full = self.full.min(SPARE + 1);
        }
    }

    /// How many messages it holds, each `Save` among them.
    fn held(&self) -> usize {
        self.held + self.store.len()
    }

    fn drop_behind(&mut self, islands: &[Reads]) {
        let (latest, last) = (self.latest, &mut self.behind);
        let mut behind = |sent: i128, leaves: i128| {
            let is_behind = is_behind((sent, leaves), islands, latest);
            if is_behind {
                let (s, l) = last.unwrap_or((sent, leaves));
                *last = Some((sent.max(s), leaves.max(l)));
            }
            is_behind
        };
        for letters in &mut self.letters {
            while (letters.get(1)).is_some_and(|letter| behind(letter.sent, letter.leaves)) {
                letters.pop_front();
            }
        }
        self.store.forget(behind);
        self.held = self.letters.iter().map(VecDeque::len).sum();
    }
}

/// An island as far as it says which messages it may still read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reads {
    pub(crate) clock: Clock,
    /// It computes on the sample clock: only there events have an `:offset` (PORT-23).
    pub(crate) samples: bool,
    /// How many of its ticks have begun.
    pub(crate) begun: u64,
}

/// Whether a message with these times reaches a tick of each of the islands that has begun, under every
/// `:offset` up to this one.
fn is_behind((sent, leaves): (i128, i128), islands: &[Reads], latest: u64) -> bool {
    islands.iter().all(|of| {
        let offset = match of.samples {
            true => latest.max(of.clock.block()),
            false => 0,
        };
        of.clock.arrival(sent, leaves, offset) < of.begun
    })
}

/// What a swap does with what goes in and out (`69-swap`).
impl Post {
    /// A message keeps the type of its port (box `shapes`).
    pub(crate) fn fits(&self, sides: [Side<'_>; 2]) -> Result<(), &'static str> {
        let [old, new] = sides.map(|side| &side.scoped.outside);
        for (from, letters) in old.outputs.iter().zip(&self.letters) {
            let to = new.output(old.name_of(from.owner), &from.name);
            let Some(to) = to.filter(|_| !letters.is_empty()) else {
                continue;
            };
            let to = &new.outputs[to];
            let types = match (from.owner, to.owner) {
                (Owner::Show, Owner::Show) => continue,
                (Owner::Main, Owner::Main) => from.first.zip(to.first).map(|(a, b)| [a, b]),
                (Owner::Island(a), Owner::Island(b)) => {
                    let entry = |of: &Outside, island: usize| {
                        let mut entries = of.islands[island].outputs.iter();
                        entries.find(|entry| entry.word == from.name).map(|e| e.of)
                    };
                    let nodes = entry(old, a).zip(entry(new, b)).map(|(a, b)| [a, b]);
                    if let Some([a, b]) = nodes {
                        let same = sides[0].tree.text(a) == sides[1].tree.text(b);
                        if !same || from.events != to.events {
                            return Err(SHAPES);
                        }
                        if is_defined_alike(sides, [from.element, to.element]) {
                            continue;
                        }
                    }
                    None
                }
                _ => None,
            };
            // Here the model does not say what the type is, or not that it is another one.
            match types.map(|types| compute::same_type(sides, types, false)) {
                Some(same) if from.events == to.events => match same? {
                    true => {}
                    false => return Err(SHAPES),
                },
                _ => return Err(FAULT),
            }
        }
        Ok(())
    }

    /// The messages on their way still arrive, the start values stay what they were at first, and
    /// what the `Stored` hold stays there. The islands begin with these ticks.
    pub(crate) fn take_over(
        &mut self,
        before: &Post,
        [old, new]: [Side<'_>; 2],
        islands: &[Reads],
    ) -> Result<(), &'static str> {
        self.behind = before.behind;
        if before
            .behind
            .is_some_and(|of| !is_behind(of, islands, self.latest))
        {
            return Err(FORGOTTEN);
        }
        let [here, there] = [old, new].map(|side| &side.scoped.outside);
        self.store = before.store.clone();
        self.gone.outputs = before.gone.outputs.clone();
        let is_back = |(island, name): &(String, String)| there.output(island, name).is_some();
        if self.gone.outputs.iter().any(is_back) {
            return Err(FAULT);
        }
        for (from, letters) in here.outputs.iter().zip(&before.letters) {
            let island = here.name_of(from.owner);
            match there.output(island, &from.name) {
                _ if letters.is_empty() => {}
                Some(to) => self.letters[to] = letters.clone(),
                None => {
                    let name = (island.to_string(), from.name.clone());
                    self.gone.outputs.insert(name);
                }
            }
        }
        self.held = self.letters.iter().map(VecDeque::len).sum();
        let reader = |island: &str, places: &[Vec<usize>]| {
            let owner = there.owner_of(island)?;
            let nodes = places.iter().map(|place| new.tree.at(place));
            let mut calls = nodes.collect::<Option<Vec<usize>>>()?;
            let read = calls.pop()?;
            let roles = &new.scoped.roles;
            let is_way = calls.iter().all(|&k| matches!(roles[k], Role::Call { .. }))
                && there.reads.iter().any(|of| of.node == read);
            is_way.then_some((owner, calls, read))
        };
        let starts = before.starts.iter().map(|((owner, calls, read), value)| {
            let nodes = calls.iter().chain([read]);
            let places = nodes.map(|&node| old.tree.place(node)).collect();
            ((here.name_of(*owner).to_string(), places), value.clone())
        });
        // Where a reader comes back, what it reads is what it read first, as with one that stayed.
        for (of, value) in before.gone.starts.clone().into_iter().chain(starts) {
            match reader(&of.0, &of.1) {
                Some(key) => self.starts.insert(key, value),
                None => self.gone.starts.insert(of, value),
            };
        }
        Ok(())
    }

    /// The last message that a run holds of an output.
    pub(crate) fn last(&self, output: usize) -> Option<&Value> {
        self.letters[output].back().map(|letter| &letter.value)
    }
}

/// Whether two types of ports with one name are defined alike.
fn is_defined_alike(sides: [Side<'_>; 2], [old, new]: [Element; 2]) -> bool {
    match (old, new) {
        (Element::Defined(a), Element::Defined(b)) => {
            sides[0].definitions(&[a]) == sides[1].definitions(&[b])
        }
        (Element::Other | Element::Defined(_), _) | (_, Element::Other | Element::Defined(_)) => {
            false
        }
        _ => true,
    }
}

impl Read {
    /// Whether it is an input that names another type than what it reads has: no rule says what that
    /// gives (#388).
    pub(crate) fn differs(&self, outside: &Outside, elements: &[(Element, bool)]) -> bool {
        let Some((output, named)) = self.output.zip(self.input) else {
            return false;
        };
        let of = match (named.0, elements[output].0) {
            // The output names a record or an enum, too, which the model does not carry.
            (named @ Element::Defined(_), Element::Other) => named,
            (_, of) => of,
        };
        named != (of, outside.outputs[output].events)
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
    /// The name of the island.
    pub(crate) name: &'r str,
    pub(crate) k: u64,
    /// How many ticks of the island in this run come before it (RAND-03).
    pub(crate) since: u64,
    /// The number of the run among those of the block (ID-03).
    pub(crate) run: u32,
    pub(crate) clock: Clock,
    /// It computes on the sample clock.
    pub(crate) samples: bool,
    /// It has `:replicate :exact` (ISLAND-28).
    pub(crate) exact: bool,
    pub(crate) elements: &'r [(Element, bool)],
    pub(crate) post: &'r mut Post,
    /// What computes the texels of rasters, where the CPU does not.
    pub(crate) device: Option<&'r mut (dyn Device + 'static)>,
}

impl<'r> Turn<'r> {
    /// A tick of `show` that computes an expression of a declaration or a script: it reads nothing.
    pub(crate) fn of_show(post: &'r mut Post) -> Self {
        Turn {
            owner: Owner::Show,
            name: "show",
            k: 0,
            since: 0,
            run: 0,
            clock: Clock::SHOW,
            samples: false,
            exact: false,
            elements: &[],
            post,
            device: None,
        }
    }
}

impl Turn<'_> {
    /// `tick-dt` of the island (ISLAND-27, ISLAND-28).
    pub(crate) fn tick_dt(&self) -> i128 {
        self.clock.tick_dt(self.k, self.exact)
    }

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
        let letters = &self.post.letters[output];
        // A later message never arrives at an earlier tick.
        let arrived = |by: u64, offset: u64| {
            letters.partition_point(|l| self.clock.arrival(l.sent, l.leaves, offset) <= by)
        };
        if !read.events {
            let last = arrived(self.k, 0).checked_sub(1);
            let last = last.map(|last| Column::of(&letters[last].value, active, &scoped.types));
            // Which type a Control without a `:default` has, no rule says (#388).
            if last
                .as_ref()
                .is_some_and(|last| !self.elements[output].0.holds(&last.data, scoped))
            {
                return Err(TYPE_AT_A_PORT);
            }
            return Ok(last);
        }
        // ISLAND-33: on the sample clock the events of a port come a block later, or as many
        // samples as `:offset` says.
        let offset = match of.events && self.samples {
            true => read.samples(tree)?.unwrap_or(self.clock.block()),
            false => 0,
        };
        let before = self.k.checked_sub(1).map_or(0, |k| arrived(k, offset));
        let here = letters.range(before..arrived(self.k, offset));
        let here: Vec<Value> = here.map(|letter| letter.value.clone()).collect();
        if !here.is_empty() && self.elements[output].0 == Element::Other {
            return Err(TYPE_AT_A_PORT);
        }
        let events = Data::Events(vec![here; active.len()]);
        Ok(Some(Column::new(events, active.to_vec())))
    }

    /// The type of the port that this reader reads.
    pub(crate) fn element_of(&self, read: &Read) -> Element {
        let output = read.output.expect("the checker saw the output");
        self.elements[output].0
    }

    /// A start value has the type of its port (PORT-17).
    pub(crate) fn starts_with(
        &self,
        scoped: &Scoped,
        read: &Read,
        start: &Column,
    ) -> Result<(), &'static str> {
        let output = read.output.expect("the checker saw the output");
        debug_assert!(output < scoped.outside.outputs.len());
        let (element, seen) = self.elements[output];
        match seen && element.holds(&start.data, scoped) {
            true => Ok(()),
            false => Err(TYPE_AT_A_PORT),
        }
    }

    /// What a start value is when a reader reads it later than at first, no rule says. The reader is
    /// found by the calls of operators that lead to it and then by its place in the program
    /// (DEFOP-03). Whether each element of a `for-each` has one of its own, no rule says either, and
    /// the model takes it so (#471).
    pub(crate) fn begin(
        &mut self,
        scoped: &Scoped,
        (route, read): (Route, &Read),
        start: &Column,
    ) -> Result<(), &'static str> {
        self.starts_with(scoped, read, start)?;
        let first = self.post.starts.entry((self.owner, route.calls, read.node));
        let lanes = (0..start.active.len()).filter(|&lane| start.active[lane]);
        let mut values = lanes.map(|lane| start.value(lane));
        let one = values.next().expect("a lane reads it");
        let first = first.or_insert(one.clone());
        match one == *first && values.all(|value| value == *first) {
            true => Ok(()),
            false if route.in_an_element => Err(FAULT),
            false => Err(START_CHANGES),
        }
    }

    /// A message of an island has the type of the port (PORT-17); an output of `main` has the type
    /// of its messages (PORT-34).
    pub(crate) fn fits(
        &self,
        scoped: &Scoped,
        goal: Goal,
        value: &Column,
    ) -> Result<(), &'static str> {
        match goal {
            Goal::Own(output) if !self.elements[output].0.holds(&value.data, scoped) => {
                Err(TYPE_AT_A_PORT)
            }
            _ => Ok(()),
        }
    }
}

/// What is kept for a version to come takes no room from what the program sends: it sends far more than there
/// is room for, and still an island to come finds what was sent last.
#[test]
fn a_message_for_a_version_to_come_takes_no_room() {
    let mut post = Post {
        letters: vec![VecDeque::new(); 2],
        starts: HashMap::new(),
        store: Store::default(),
        gone: Gone::default(),
        latest: 0,
        behind: None,
        held: 0,
        full: 0,
    };
    let reads = |clock: Clock, begun: u64| Reads {
        clock,
        samples: false,
        begun,
    };
    let to_come = Clock::raster(1);
    for k in 0..50 {
        let (now, then) = (Clock::DISPLAY.begins(k), Clock::DISPLAY.begins(k + 1));
        for _ in 0..MOST_LETTERS / 32 {
            for output in 0..2 {
                let sent = post.send(output, now, then, &Value::Int(k as i32));
                assert_eq!(sent, Ok(()), "in tick {k}");
            }
        }
        let there = || vec![reads(Clock::DISPLAY, k + 1)];
        post.forget(there, Some(reads(to_come, 0)));
        for letters in &post.letters {
            assert_eq!(letters.back().map(|of| of.sent), Some(now));
        }
    }
    // And what it dropped it knows.
    let behind = post.behind.expect("it dropped some");
    assert!(!is_behind(behind, &[reads(to_come, 0)], 0));
}
