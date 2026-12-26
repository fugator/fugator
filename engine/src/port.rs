//! Ports (`61-ports`): the outputs of the islands of a program, who reads them and how, and what a
//! tick reads.
//!
//! An output keeps its messages in the order they were sent. A reader finds by the clock of its
//! island which of them its tick reads (`island.rs`): with `:latest` the last one delivered to it
//! so far, before the first the start value (PORT-04, PORT-06), and events those delivered to this
//! tick (PORT-05). A message is dropped once no island can read it again.
//!
//! What a reader reads has the type of the port (PORT-17). The checker sees that of an output of an
//! island; what one of `main` carries, and a Control, it sees in a second view ([`crate::check`]). A tick
//! stops where it reads a start value or a value of a script that the port does not carry
//! ([`crate::carried`]).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use crate::carried;
use crate::check;
use crate::civil::Setting;
use crate::column::{Column, Data, Extent, Raster};
use crate::compute::{self, Side};
use crate::device::{self, Before, CONTENT, Declaration, Sink, Sounding};
use crate::effect::Goal;
use crate::island::{Clock, Island};
use crate::kernel::{Blocks, By};
use crate::late::Stands;
use crate::medium::{Medium, Pictures};
use crate::part::FAULT;
use crate::read::{Item, Tree};
use crate::scope::{Declared, Scoped, Spelled, Status};
use crate::source::Sources;
use crate::stored::{Declarations, SHAPES, Store};
use crate::time;
use crate::timeline::Timeline;
use crate::{Events, Texels, Value};

/// The reason to stop at an `:offset` of more samples than the engine counts.
const FAR: &str = "later events than the engine counts";
/// The reason to stop where more messages are on their way than [`Load`] allows.
pub(crate) const MANY_LETTERS: &str = "more messages than the engine keeps";
/// The reason not to go over to a version in which a tick may read a message that a program that plays
/// has dropped, as no island of the version before could read it.
const FORGOTTEN: &str = "messages that the engine has dropped";
/// How many messages a run keeps at most (ADR-0053 sentence 5): those of the ticks that begin at one
/// time and those that some tick may still read.
const MOST_LETTERS: usize = 1 << 20;
/// How much they hold at most, written out: a record that holds the last message twice is twice as large in
/// every tick.
pub(crate) const MOST_IN_LETTERS: usize = 1 << 22;
/// How much of that it keeps at most only for a version that may come, and how much of what comes from outside:
/// those that the program sends always find room.
const SPARE: Load = Load {
    letters: MOST_LETTERS / 2,
    written: MOST_IN_LETTERS / 2,
};

/// How much may come from outside at once: half of that.
const AT_ONCE: Load = Load {
    letters: SPARE.letters / 2,
    written: SPARE.written / 2,
};

/// The reason to stop where a value comes to a reader whose type nothing says, such as what `main` sends and no
/// signature can name (#388).
pub(crate) const TYPE_AT_A_PORT: &str = "type at a port";

/// Who has an output, or computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Owner {
    Main,
    Show,
    /// This one of [`Outside::islands`].
    Island(usize),
    /// This one of [`Sources::devices`], which computes nothing.
    Device(usize),
}

/// An entry under `:in` or `:out` of an island (PORT-01) or of a device (DEVICE-01, DEVICE-80).
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) node: usize,
    /// The leaf of its name, and the name.
    pub(crate) name: usize,
    pub(crate) word: String,
    /// Where the type of its values stands, and that type.
    pub(crate) of: usize,
    pub(crate) declared: Declared,
    pub(crate) events: bool,
    /// It gives events, but names not one type for them: what `(Events Int Int)` is, only the library knows.
    pub(crate) is_unread: bool,
    /// An input that reads what a pen delivers and names it so, of which the checker knows only that it is events
    /// (SRC-03).
    pub(crate) is_of_a_pen: bool,
    /// What stands after `:from`.
    pub(crate) from: Option<usize>,
    pub(crate) init: Option<usize>,
    pub(crate) options: Options,
    /// It says `:on`, of which no rule says what it does.
    pub(crate) on: bool,
    /// What stands after `:to` (PORT-45).
    pub(crate) to: Option<usize>,
    /// The address of the messages for it (DEVICE-02), or the first channel of its lamp (DEVICE-80).
    pub(crate) at: Option<usize>,
    /// For how many lamps it stands (DEVICE-83).
    pub(crate) count: Option<usize>,
    /// What stands after `:fallback` (FALLBACK-01).
    pub(crate) fallback: Option<usize>,
}

impl Entry {
    /// What a `File` gives, declared at this node: a value of the type at `of`, and before a content that at
    /// `start` (FILE-41, FILE-43).
    pub(crate) fn of_a_file(node: usize, of: usize, start: usize) -> Entry {
        Entry {
            node,
            name: node,
            word: CONTENT.to_string(),
            of,
            declared: Declared::Untyped,
            events: false,
            is_unread: false,
            is_of_a_pen: false,
            from: None,
            init: Some(start),
            options: Options::default(),
            on: false,
            to: None,
            at: None,
            count: None,
            fallback: None,
        }
    }
}

/// How a reader reads (PORT-03).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum How {
    #[default]
    Latest,
    All,
    /// `:interpolated`: the box of the model.
    Else(&'static str),
}

/// The words at a reader.
#[derive(Clone, Debug, Default)]
pub(crate) struct Options {
    pub(crate) how: How,
    /// What stands behind `:read` and is none of its words (DATA-47).
    pub(crate) no_word: Option<usize>,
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
    /// The type of its values, where the head of an island names it.
    pub(crate) declared: Option<Declared>,
    /// What the island gives there it gives to this one of [`Outside::sinks`], too (PORT-45).
    pub(crate) to: Option<usize>,
    /// Two outputs of its island have its name: then its type says nothing.
    pub(crate) is_double: bool,
    pub(crate) events: bool,
    /// [`Entry::is_unread`].
    pub(crate) is_unread: bool,
    /// Its `:init`, at a Control its `:default` (PORT-29).
    pub(crate) init: Option<usize>,
    /// What holds there before the first message, where the kind of a device says it (DEVICE-37).
    pub(crate) before: Option<Before>,
    /// Where no one names the type, the expression that gives it: for an output of `main` what its
    /// first `send` sends, for a Control its `:default` or, without one, the `:init` of its first
    /// reader.
    pub(crate) first: Option<usize>,
}

impl Output {
    pub(crate) fn new(owner: Owner, name: &str) -> Output {
        Output {
            owner,
            name: name.to_string(),
            declared: None,
            to: None,
            is_double: false,
            events: false,
            is_unread: false,
            init: None,
            before: None,
            first: None,
        }
    }
}

/// A reader: a `port`, or an input of an island.
#[derive(Clone, Debug)]
pub(crate) struct Read {
    pub(crate) node: usize,
    /// What it reads; none where that does not exist, and then the program does not run.
    pub(crate) output: Option<usize>,
    /// It gives events.
    pub(crate) events: bool,
    /// The checker takes what it gives for events: of an input that is what its entry says, whatever it
    /// reads (PORT-20), and no reader of what does not exist has any (EVERY-11).
    pub(crate) seen: bool,
    /// Its own `:init` (PORT-09).
    pub(crate) init: Option<usize>,
    pub(crate) offset: Option<usize>,
    /// It is an input: its value goes into the cell of its name (PREV-02).
    pub(crate) is_input: bool,
}

/// What a program has beside `main`, and what goes in and out there.
#[derive(Debug, Default)]
pub(crate) struct Outside {
    pub(crate) islands: Vec<Island>,
    /// The names of the islands, also of those that are not written as one or do not stand on the top level
    /// (FIND-11).
    pub(crate) written: HashSet<String>,
    /// The names of the declarations, and whether the first one of the name is of a kind that the language has
    /// and written as one: of any other nobody knows what it brings.
    pub(crate) declared: HashMap<String, bool>,
    /// What the program gives something to beside the outputs of its islands, each name once.
    pub(crate) sinks: Vec<Sink>,
    /// Each place that gives something to an output for sound, for each island that comes there.
    pub(crate) sounds: Vec<Sounding>,
    /// Each `audio` and `(silence)` that an island on the sample or the block clock comes to: no rule says of
    /// what type it is there (FILE-19).
    pub(crate) sampled: HashSet<usize>,
    /// Each place that reads the samples of a microphone for an island that computes none (DEVICE-21).
    pub(crate) misheard: Vec<usize>,
    /// The walk has met a `Venue` that is written as one.
    pub(crate) has_a_venue: bool,
    /// Each `defisland` that the walk has met with its name, also one that is wrong.
    pub(crate) met: Vec<(usize, String)>,
    /// The islands whose heads have a fault, each with the line of it, and their names: none of them is
    /// among the islands, and what one reads of it is like a hole.
    pub(crate) faults: Vec<(usize, u32)>,
    pub(crate) hidden: HashSet<String>,
    pub(crate) outputs: Vec<Output>,
    /// Each output by who has it and its name; of two the first.
    names: HashMap<(String, String), usize>,
    pub(crate) reads: Vec<Read>,
    /// What stands under `:init` in the heads of the islands, in reading order.
    pub(crate) heads: Vec<usize>,
    pub(crate) sources: Sources,
    pub(crate) stored: Declarations,
    /// Each `Timeline` in reading order; of two with one name the first is meant.
    pub(crate) timelines: Vec<Timeline>,
}

impl Outside {
    /// The output `port` of `source`; of two islands with one name the first is meant (ISLAND-16).
    pub(crate) fn output(&self, source: &str, port: &str) -> Option<usize> {
        let key = (source.to_string(), port.to_string());
        let device = || self.sources.device(source)?.output(port);
        let output = self.names.get(&key).copied();
        let is_taken = source == "main" || self.is_an_island(source);
        output.or_else(|| device().filter(|_| !is_taken))
    }

    pub(crate) fn add(&mut self, source: &str, output: Output) {
        let key = (source.to_string(), output.name.clone());
        let hidden = match output.owner {
            Owner::Island(k) => {
                let is_second = self.islands[..k].iter().any(|i| i.name == source);
                source == "main" || is_second || self.hidden.contains(source)
            }
            Owner::Main | Owner::Show | Owner::Device(_) => false,
        };
        if !hidden {
            self.names.entry(key).or_insert(self.outputs.len());
        }
        self.outputs.push(output);
    }

    /// The number of what has this name among [`Outside::sinks`].
    pub(crate) fn sink(&self, name: &str) -> Option<usize> {
        self.sinks.iter().position(|sink| sink.name == name)
    }

    /// Whether the program writes an island of this name as one.
    pub(crate) fn is_an_island(&self, source: &str) -> bool {
        !self.hidden.contains(source) && self.islands.iter().any(|i| i.name == source)
    }

    /// The type of an output of an island, or of what the show sends to an input without `:from`, as the head of the
    /// island writes it.
    fn entry_of(&self, output: &Output) -> Option<usize> {
        let mut entries = self.islands.iter().enumerate().flat_map(|(k, island)| {
            let entries = match output.owner {
                Owner::Show => &island.inputs,
                _ => &island.outputs,
            };
            entries.iter().map(move |entry| (k, island, entry))
        });
        let is_it = |&(k, island, entry): &(usize, &Island, &Entry)| match output.owner {
            Owner::Show => {
                entry.from.is_none() && to_input(&island.name, &entry.word) == output.name
            }
            of => of == Owner::Island(k) && entry.word == output.name,
        };
        entries.find(is_it).map(|(.., entry)| entry.of)
    }

    /// Whether a Control or a trigger has this name, an output of `show` (PORT-26).
    pub(crate) fn is_of_the_show(&self, port: &str) -> bool {
        let mut outputs = self.outputs.iter();
        outputs.any(|output| output.owner == Owner::Show && output.name == port)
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
            Owner::Device(k) => &self.sources.devices[k].name,
        }
    }

    /// Where its messages stand among those of the others: by the name (ISLAND-25).
    fn place_of(&self, owner: Owner) -> usize {
        let islands = (0..self.islands.len()).map(Owner::Island);
        let devices = (0..self.sources.devices.len()).map(Owner::Device);
        let all = [Owner::Main, Owner::Show].into_iter();
        let all = all.chain(islands).chain(devices);
        let name = self.name_of(owner);
        all.filter(|&of| self.name_of(of) < name).count()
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

/// How many messages a run keeps, and how much they hold.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Load {
    letters: usize,
    written: usize,
}

impl Load {
    pub(crate) fn of(sizes: impl Iterator<Item = usize>) -> Load {
        sizes.fold(Load::default(), |all, size| Load {
            letters: all.letters + 1,
            written: all.written + size,
        })
    }

    /// Takes one more message, where that is not too much.
    pub(crate) fn take(&mut self, size: usize) -> Result<(), &'static str> {
        self.letters += 1;
        self.written += size;
        match self.letters > MOST_LETTERS || self.written > MOST_IN_LETTERS {
            true => Err(MANY_LETTERS),
            false => Ok(()),
        }
    }

    /// Whether something that holds so much can come from outside, together with so many messages about it.
    pub(crate) fn can_come(size: usize, more: usize) -> bool {
        let mut room = AT_ONCE;
        room.take_from(1 + more, size + more).is_ok()
    }

    fn with(self, other: Load) -> Load {
        Load {
            letters: self.letters + other.letters,
            written: self.written + other.written,
        }
    }

    fn without(self, other: Load) -> Load {
        Load {
            letters: self.letters.saturating_sub(other.letters),
            written: self.written.saturating_sub(other.written),
        }
    }

    /// Takes this many messages, which hold so much together, out of the room that is left; or takes nothing.
    pub(crate) fn take_from(&mut self, letters: usize, written: usize) -> Result<(), &'static str> {
        let of = Load { letters, written };
        if !of.is_within(*self) {
            return Err(MANY_LETTERS);
        }
        *self = self.without(of);
        Ok(())
    }

    fn is_within(self, most: Load) -> bool {
        self.letters <= most.letters && self.written <= most.written
    }

    fn is_below(self, most: Load) -> bool {
        self.letters < most.letters && self.written < most.written
    }
}

/// Where a message stands in the order in which a tick reads the messages of all islands (ISLAND-08).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Position {
    /// Where the island that sent it stands among all by their names (ISLAND-25).
    sender: usize,
    sent: i128,
    /// The number of the message among all that were sent.
    number: u64,
}

impl Events {
    /// The events of all of these in the order of their messages, at one position that of the earlier one first
    /// (EACH-33).
    pub(crate) fn merged(all: &[&Events]) -> Events {
        let mut events: Vec<(Position, &Value)> = all
            .iter()
            .flat_map(|of| of.at.iter().copied().zip(&of.values))
            .collect();
        events.sort_by_key(|&(at, _)| at);
        Events {
            values: events.iter().map(|&(_, value)| value.clone()).collect(),
            at: events.iter().map(|&(at, _)| at).collect(),
        }
    }
}

/// A message on its way.
#[derive(Clone, Debug)]
struct Letter {
    number: u64,
    sent: i128,
    leaves: i128,
    value: Value,
    size: usize,
}

impl Letter {
    /// When it was sent, and when it left.
    fn times(&self) -> (i128, i128) {
        (self.sent, self.leaves)
    }
}

/// What an output has sent that the program has no more.
#[derive(Clone, Debug)]
struct Gone {
    letters: VecDeque<Letter>,
    /// Its type as the head of its island writes it; none for one of `show`.
    of: Option<Spelled>,
}

/// A device in a run, beside what it delivers.
#[derive(Clone, Debug)]
struct Opened {
    /// Whether it is there before it goes or comes back for the first time (DEVICE-52).
    there: bool,
    /// Since when it stands in the program (DEVICE-48).
    since: i128,
    /// What stood in the file of a source then.
    loaded: Option<Value>,
}

/// What a run keeps of the ports: the messages of each output that may still be read, in the order
/// they were sent; what it knows of the devices, and what the `Stored` hold.
pub(crate) struct Post {
    letters: Vec<VecDeque<Letter>>,
    /// How many were sent.
    sent: u64,
    /// The devices, as [`Sources::devices`] has them.
    opened: Vec<Opened>,
    /// What the `Stored` hold.
    pub(crate) store: Store,
    /// The pictures that the ticks have shown last.
    pub(crate) pictures: RefCell<Pictures>,
    /// Which of them were not there in this tick of `show`.
    pub(crate) stands: RefCell<Stands>,
    /// For each output of a camera the texels of the last picture that a tick has read there, with the number of its
    /// message: a tick after it reads them where they lie.
    texels: RefCell<HashMap<usize, (u64, Rc<Data>)>>,
    /// How the wall clock is set, once something has set it.
    pub(crate) clock: Option<Setting>,
    /// What an output for values of an island that goes on over a restart has sent last before that (PORT-53).
    went: HashMap<usize, Value>,
    /// The events that found no place in the program at a swap and may in one to come, as none is lost, by the
    /// names of who sent them and of the output.
    gone: HashMap<(String, String), Gone>,
    /// The sources that were asked for something while nothing stood in them: these of the devices of the program.
    pub(crate) asked: RefCell<HashSet<usize>>,
    /// The latest `:offset` of the program.
    latest: u64,
    /// The latest times at which a message was sent and left that the run found every island to have
    /// behind it: those before it may be dropped.
    behind: Option<(i128, i128)>,
    /// What it holds, and at how much it looks next for messages to drop.
    held: Load,
    full: Load,
}

impl Post {
    /// The post of a run that begins at this time.
    pub(crate) fn new(tree: &Tree<'_>, scoped: &Scoped, now: i128) -> Result<Self, &'static str> {
        let mut latest = 0;
        for read in &scoped.outside.reads {
            latest = latest.max(read.samples(tree)?.unwrap_or(0));
        }
        let devices = scoped.outside.sources.devices.iter();
        let opened = devices.map(|of| Opened {
            there: of.is_set_up() && !of.is_a_source(),
            since: now,
            loaded: None,
        });
        Ok(Post {
            letters: vec![VecDeque::new(); scoped.outside.outputs.len()],
            sent: 0,
            opened: opened.collect(),
            store: Store::default(),
            pictures: RefCell::default(),
            texels: RefCell::default(),
            stands: RefCell::default(),
            clock: None,
            went: HashMap::new(),
            gone: HashMap::new(),
            asked: RefCell::default(),
            latest,
            behind: None,
            held: Load::default(),
            full: Load::default(),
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
        let size = carried::load(value);
        self.held.take(size)?;
        self.sent += 1;
        self.letters[output].push_back(Letter {
            number: self.sent,
            sent,
            leaves,
            value: value.clone(),
            size,
        });
        Ok(())
    }

    /// The texels of the picture that this message has brought to an output.
    fn texels_of(&self, output: usize, number: u64, texels: &Texels) -> Rc<Data> {
        let mut last = self.texels.borrow_mut();
        match last.get(&output) {
            Some((of, texels)) if *of == number => Rc::clone(texels),
            _ => {
                let texels = Rc::new(Data::of_texels(texels, &[]));
                last.insert(output, (number, Rc::clone(&texels)));
                texels
            }
        }
    }

    /// Whether a device is there when the program begins.
    pub(crate) fn begins_with(&mut self, device: usize, is_there: bool) {
        self.opened[device].there = is_there;
    }

    /// What stands in the file of a source when the program begins; none where it is gone.
    pub(crate) fn begins_with_content(&mut self, device: usize, content: Option<Value>) {
        self.opened[device].loaded = content;
    }

    /// Drops what no tick reads again: a message before one that every island has behind it,
    /// whether it reads it or not; one that a version to come may bring counts as far as there is room.
    /// It looks only once there are twice as many as it left, so that a run looks at each message a few
    /// times.
    pub(crate) fn forget(&mut self, islands: impl Fn() -> Vec<Reads>, to_come: Option<Reads>) {
        if self.held().is_below(self.full) {
            return;
        }
        let mut islands = islands();
        let there = islands.len();
        islands.extend(to_come);
        self.drop_behind(&islands);
        let has_room = self.held().is_within(SPARE);
        if to_come.is_some() && !has_room {
            self.drop_behind(&islands[..there]);
        }
        let left = self.held();
        let more = self.letters.len() + 1;
        // Before it is too much, it looks again whether all of it is still needed.
        let next = |left: usize, most: usize| (2 * left + more).min((left + most) / 2 + 1);
        self.full = Load {
            letters: next(left.letters, MOST_LETTERS),
            written: next(left.written, MOST_IN_LETTERS),
        };
        if to_come.is_some() && has_room {
            self.full = Load {
                letters: self.full.letters.min(SPARE.letters + 1),
                written: self.full.written.min(SPARE.written + 1),
            };
        }
    }

    /// How much may come from outside before the next tick: what is held of that never takes more than its share,
    /// so that no sender can bring a run to its end that would go on without it.
    pub(crate) fn room(&mut self, outside: &Outside, islands: &[Reads]) -> Load {
        let held = self.held();
        // Most runs hold little, and to look at each message of a full one takes time.
        if held.is_within(AT_ONCE) {
            return AT_ONCE;
        }
        self.drop_behind(islands);
        let outputs = outside.outputs.iter().zip(&self.letters);
        let from_outside =
            outputs.filter(|(of, _)| matches!(of.owner, Owner::Show | Owner::Device(_)));
        let letters = from_outside.flat_map(|(_, letters)| letters);
        SPARE.without(Load::of(letters.map(|letter| letter.size)))
    }

    /// What it holds, each `Save` among it.
    fn held(&self) -> Load {
        self.held.with(self.store.load())
    }

    fn drop_behind(&mut self, islands: &[Reads]) {
        let (latest, last) = (self.latest, &mut self.behind);
        let mut behind = |sent: i128, leaves: i128| {
            let is_behind = is_behind((sent, leaves), islands, latest);
            if is_behind {
                is_dropped(last, (sent, leaves));
            }
            is_behind
        };
        let gone = self.gone.values_mut().map(|of| &mut of.letters);
        for letters in self.letters.iter_mut().chain(gone) {
            while (letters.get(1)).is_some_and(|letter| behind(letter.sent, letter.leaves)) {
                letters.pop_front();
            }
        }
        self.store.forget(behind);
        self.held = self.load();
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

/// Remembers that a message with these times is no longer there, beside the latest times of those before.
fn is_dropped(last: &mut Option<(i128, i128)>, (sent, leaves): (i128, i128)) {
    let (s, l) = last.unwrap_or((sent, leaves));
    *last = Some((sent.max(s), leaves.max(l)));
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
        for (number, (from, letters)) in old.outputs.iter().zip(&self.letters).enumerate() {
            let to = new.output(old.name_of(from.owner), &from.name);
            let Some(to) = to.filter(|_| !letters.is_empty() || self.went.contains_key(&number))
            else {
                continue;
            };
            let is_read = new.reads.iter().any(|read| read.output == Some(to));
            let to = &new.outputs[to];
            let types = match (from.owner, to.owner) {
                // What a device has delivered does not go to an output of another type (DEVICE-55).
                (Owner::Device(_), _) | (_, Owner::Device(_)) => continue,
                (Owner::Main, Owner::Main) => from.first.zip(to.first).map(|(a, b)| [a, b]),
                (Owner::Island(_), Owner::Island(_)) | (Owner::Show, Owner::Show) => {
                    if let Some((a, b)) = old.entry_of(from).zip(new.entry_of(to)) {
                        let same = from.events == to.events
                            && sides[0].spelled_at(a).is(&sides[1].spelled_at(b))?;
                        match same {
                            true => continue,
                            false => return Err(SHAPES),
                        }
                    }
                    match (from.owner, from.first, to.first) {
                        (Owner::Island(_), ..) => None,
                        // A trigger has no type, and a Control none that nobody reads and that has no `:default`.
                        (_, None, None) => continue,
                        _ if from.events || to.events => continue,
                        (_, Some(a), Some(b)) => Some([a, b]),
                        _ => return Err(SHAPES),
                    }
                }
                _ => None,
            };
            // Where a hole leaves the type of an output of `main` open, that does no harm as long as nobody reads it
            // (SWAP-11).
            let is_open = |side: usize, node: &usize| {
                let held = sides[side].checked.held.get(node);
                held.is_some_and(check::Written::is_unknown)
            };
            if types.is_some_and(|[old, new]| is_open(0, &old) || is_open(1, &new))
                && !is_read
                && from.owner == Owner::Main
            {
                continue;
            }
            // Here the model does not say what the type is, or not that it is another one.
            let types = types.filter(|&types| !compute::is_one_open(sides, types));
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

    /// The messages on their way still arrive, what the `Stored` hold stays there, and the wall clock goes on. The
    /// islands begin with these ticks.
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
        self.clock.clone_from(&before.clock);
        self.gone = before.gone.clone();
        for (to, output) in there.outputs.iter().enumerate() {
            let name = (there.name_of(output.owner).to_string(), output.name.clone());
            let Some(gone) = self.gone.remove(&name) else {
                continue;
            };
            let is_one = match (&gone.of, &spelled(new, output)) {
                (Some(was), Some(is)) => was.is(is)?,
                (was, is) => was.is_none() && is.is_none(),
            };
            // The model does not see that they are of another type.
            if !output.events || !is_one {
                return Err(FAULT);
            }
            self.letters[to] = gone.letters;
        }
        for (device, last) in device::stay([old, new])?.into_iter().enumerate() {
            let Some(last) = last else {
                continue;
            };
            self.opened[device] = before.opened[last].clone();
            let [was, is] = [(here, last), (there, device)].map(|(of, k)| &of.sources.devices[k]);
            let kept = kept(was, is, [old, new], |output| {
                let mut letters = before.letters[output].iter();
                match letters.len() {
                    0 => Holds::Nothing,
                    _ if letters.all(|of| is_behind(of.times(), islands, self.latest)) => {
                        Holds::WhatAllHaveSeen
                    }
                    _ => Holds::More,
                }
            })?;
            for (from, to) in kept.goes_on {
                self.letters[to] = before.letters[from].clone();
            }
            for letter in kept.is_over.iter().flat_map(|&from| &before.letters[from]) {
                is_dropped(&mut self.behind, letter.times());
            }
        }
        for (from, letters) in here.outputs.iter().zip(&before.letters) {
            if let Owner::Device(_) = from.owner {
                continue;
            }
            let island = here.name_of(from.owner);
            match there.output(island, &from.name) {
                _ if letters.is_empty() => {}
                // A device begins with what stands under its `:init` (DEVICE-55).
                Some(to) if matches!(there.outputs[to].owner, Owner::Device(_)) => {}
                Some(to) => self.letters[to] = letters.clone(),
                // No event is lost (ZS-25); a value begins with what stands under `:init` (SWAP-03).
                None if from.events => {
                    let gone = Gone {
                        letters: letters.clone(),
                        of: spelled(old, from),
                    };
                    self.gone
                        .insert((island.to_string(), from.name.clone()), gone);
                }
                None => {}
            }
        }
        for (&from, last) in &before.went {
            let of = &here.outputs[from];
            if let Some(to) = there.output(here.name_of(of.owner), &of.name) {
                self.went.insert(to, last.clone());
            }
        }
        self.held = self.load();
        Ok(())
    }

    fn load(&self) -> Load {
        let gone = self.gone.values().map(|of| &of.letters);
        let letters = self.letters.iter().chain(gone).flatten();
        Load::of(letters.map(|letter| letter.size))
    }

    /// What went out last at an output for values, also before a restart that its island has gone on over.
    pub(crate) fn went(&self, output: usize) -> Option<&Value> {
        self.last(output).or_else(|| self.went.get(&output))
    }

    /// The outputs of these islands go on over a restart after what has gone out there last (PORT-53); its messages do not
    /// arrive (STORE-28).
    pub(crate) fn goes_on(&mut self, before: &Post, outside: &Outside, islands: &[Owner]) {
        for (output, of) in outside.outputs.iter().enumerate() {
            let is_one = !of.events && islands.contains(&of.owner);
            if let Some(last) = before.went(output).filter(|_| is_one) {
                self.went.insert(output, last.clone());
            }
        }
    }

    /// The last message that a run holds of an output.
    pub(crate) fn last(&self, output: usize) -> Option<&Value> {
        self.letters[output].back().map(|letter| &letter.value)
    }
}

/// The type of an output of an island as its head writes it; none for one of `show`.
fn spelled(side: Side<'_>, output: &Output) -> Option<Spelled> {
    let Owner::Island(island) = output.owner else {
        return None;
    };
    let entries = &side.scoped.outside.islands[island].outputs;
    let entry = entries.iter().find(|entry| entry.word == output.name)?;
    Some(side.spelled_at(entry.of))
}

/// What a device has delivered at an output.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holds {
    Nothing,
    /// A tick of each island that has begun has it behind it.
    WhatAllHaveSeen,
    More,
}

/// What a swap does with what a device has delivered.
struct Kept {
    /// The outputs that keep it, each with its number before and after the swap.
    goes_on: Vec<(usize, usize)>,
    /// The outputs before the swap whose events are over.
    is_over: Vec<usize>,
}

/// The outputs of a device that keep over a swap what it has delivered there: those with one name and one type
/// (DEVICE-53, DEVICE-55), and what tells of the device itself. Events that all have seen are over, whatever their
/// type is.
fn kept(
    was: &Declaration,
    is: &Declaration,
    [old, new]: [Side<'_>; 2],
    holds: impl Fn(usize) -> Holds,
) -> Result<Kept, &'static str> {
    let mut out = Kept {
        goes_on: vec![(was.there, is.there), (was.heard, is.heard)],
        is_over: Vec::new(),
    };
    out.goes_on.extend(was.content.zip(is.content));
    for (name, to) in &is.outputs {
        let from = was.output(name);
        let Some(from) = from.filter(|&from| holds(from) != Holds::Nothing) else {
            continue;
        };
        let events = [(old, from), (new, *to)].map(|(of, k)| of.scoped.outside.outputs[k].events);
        if events == [true; 2] && holds(from) == Holds::WhatAllHaveSeen {
            out.is_over.push(from);
            continue;
        }
        let has_its_type = match was.entry(name).zip(is.entry(name)) {
            Some((a, b)) => {
                a.events == b.events && old.spelled_at(a.of).is(&new.spelled_at(b.of))?
            }
            // The kind brings it, with a type of the library, whose number is another one in each version.
            None => {
                let outputs =
                    [(old, from), (new, *to)].map(|(of, k)| &of.scoped.outside.outputs[k]);
                // The model keeps the last picture of a camera as large as it was, against DEVICE-35.
                if let [
                    Some(Before::NoPicture(before)),
                    Some(Before::NoPicture(now)),
                ] = outputs.map(|of| &of.before)
                    && before != now
                {
                    return Err(FAULT);
                }
                let [was, is] = [(was, old), (is, new)]
                    .map(|(of, side)| of.type_brought(side.tree, name, |of| of as usize));
                was == is
            }
        };
        if has_its_type {
            out.goes_on.push((from, *to));
        }
    }
    Ok(out)
}

impl Read {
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

    /// Whether its start value counts like that of a cell with a guard (FINITE-18). No rule says so of what stands behind
    /// the `:else` of a `File`.
    pub(crate) fn has_a_guard(&self, scoped: &Scoped) -> bool {
        let outputs = &scoped.outside.outputs;
        self.output.is_none_or(|of| outputs[of].name != CONTENT)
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
    /// The longest its `tick-dt` can be, if there is one (ISLAND-28).
    pub(crate) longest: Option<i128>,
    /// For each output of the program the type of its values; none where the engine sends none of it.
    pub(crate) elements: &'r [Option<Declared>],
    pub(crate) post: &'r mut Post,
    pub(crate) by: By<'r>,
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
            longest: None,
            elements: &[],
            post,
            by: By::Cpu(Blocks::NONE),
        }
    }
}

impl Turn<'_> {
    /// `tick-dt` of the island (ISLAND-27, ISLAND-28).
    pub(crate) fn tick_dt(&self) -> i128 {
        self.clock.tick_dt(self.k, self.longest)
    }

    /// What the tick reads from a port, none where that is the start value (PORT-04, PORT-05) or the picture of a camera
    /// that has brought none yet.
    pub(crate) fn read(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        read: &Read,
        active: &[bool],
    ) -> Result<Option<Column>, &'static str> {
        let output = read.output.expect("the checker saw the output");
        let of = &scoped.outside.outputs[output];
        let letters = &self.post.letters[output];
        // What an island sent itself it reads as with blocks of one sample (ISLAND-36).
        let is_own = of.owner == self.owner;
        let clock = match is_own {
            true => Clock {
                block: 1,
                ..self.clock
            },
            false => self.clock,
        };
        // A later message never arrives at an earlier tick.
        let arrived = |by: u64, offset: u64| {
            letters.partition_point(|l| clock.arrival(l.sent, l.leaves, offset) <= by)
        };
        if !read.events {
            let last = arrived(self.k, 0).checked_sub(1);
            let value = match (last, of.owner) {
                (Some(last), _) => &letters[last].value,
                (None, Owner::Device(device)) if of.name == CONTENT => {
                    match &self.post.opened[device].loaded {
                        Some(content) => content,
                        None => return Ok(None),
                    }
                }
                (None, _) => match &of.before {
                    Some(Before::Value(before)) if read.init.is_none() => before,
                    _ => return Ok(None),
                },
            };
            let is_seen = match &self.elements[output] {
                None => false,
                // Which type a Control without a `:default` has, no rule says (#388), and one of a script may
                // have another.
                Some(element) => {
                    of.owner != Owner::Show || element.is_type_of(value, &scoped.types)
                }
            };
            if !is_seen {
                return Err(TYPE_AT_A_PORT);
            }
            return Ok(Some(match (last, value) {
                (Some(last), Value::Raster { size, texels }) => {
                    let texels = self.post.texels_of(output, letters[last].number, texels);
                    let raster = Raster::new(Extent::of(size), texels);
                    let rasters = Data::Raster(vec![raster; active.len()]);
                    Column::new(rasters, active.to_vec())
                }
                _ => Column::of(value, active, &scoped.types),
            }));
        }
        // ISLAND-33: on the sample clock the events of a port come a block later, or as many
        // samples as `:offset` says.
        let offset = match of.events && self.samples {
            true => read.samples(tree)?.unwrap_or(clock.block()),
            false => 0,
        };
        let before = self.k.checked_sub(1).map_or(0, |k| arrived(k, offset));
        let here = letters.range(before..arrived(self.k, offset));
        if here.len() > 0 && self.elements[output].is_none() {
            return Err(TYPE_AT_A_PORT);
        }
        let sender = scoped.outside.place_of(of.owner);
        let position = |letter: &Letter| Position {
            sender,
            sent: letter.sent,
            number: letter.number,
        };
        let here = Events {
            values: here.clone().map(|letter| letter.value.clone()).collect(),
            at: here.map(position).collect(),
        };
        let events = Data::Events(vec![here; active.len()]);
        Ok(Some(Column::new(events, active.to_vec())))
    }

    /// A start value is computed at every read (PORT-40) and has the type of its port (PORT-17). An output of
    /// `main` carries only values without parts, and a Control without a `:default` any.
    pub(crate) fn begins_with(
        &self,
        scoped: &Scoped,
        read: &Read,
        start: &Column,
    ) -> Result<(), &'static str> {
        let output = read.output.expect("the checker saw the output");
        let of = &scoped.outside.outputs[output];
        let is_a_control = scoped.outside.sources.control(output).is_some();
        let lanes: Vec<usize> = (0..start.active.len())
            .filter(|&lane| start.active[lane])
            .collect();
        // The place of a texel holds in its delegate alone, and no port carries it, nor a function (FN-27).
        let is_none = |data: &Data, _: &[usize], _: Option<&_>| {
            matches!(data, Data::TexelPlace(_) | Data::Function(_))
        };
        let holds_none = start.data.any_within(&lanes, None, &scoped.types, &is_none);
        let takes = |element: &Declared| {
            !holds_none
                && lanes.iter().all(|&lane| {
                    let value = start.value(lane);
                    match of.owner {
                        Owner::Main => {
                            element.is_plain() && element.is_type_of(&value, &scoped.types)
                        }
                        Owner::Show if is_a_control => element.is_type_of(&value, &scoped.types),
                        // Also at an input without a `:from`, which reads from `show`.
                        _ => element.is_carried(&value, &scoped.types),
                    }
                })
        };
        match &self.elements[output] {
            Some(element) if takes(element) => Ok(()),
            None if of.owner == Owner::Show && of.first.is_none() => Ok(()),
            _ => Err(TYPE_AT_A_PORT),
        }
    }

    /// What a tick learns of a device (DEVICE-44 to DEVICE-48). That it goes or comes back arrives like a
    /// message (DEVICE-51), and that it has delivered something with what it delivered: on the sample clock
    /// that of an event a block later (DEVICE-46).
    pub(crate) fn status(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        device: usize,
        status: Status,
    ) -> Result<Value, &'static str> {
        let of = &scoped.outside.sources.devices[device];
        let Opened {
            there,
            since,
            ref loaded,
        } = self.post.opened[device];
        let last = |output: usize| {
            let arrived = |letter: &&Letter| {
                let offset = match letter.value {
                    Value::Bool(true) if self.samples && output == of.heard => self.clock.block(),
                    _ => 0,
                };
                self.clock.arrival(letter.sent, letter.leaves, offset) <= self.k
            };
            self.post.letters[output].iter().rev().find(arrived)
        };
        let now = self.clock.time(self.k);
        // What was there when the run began, or with the swap that brought it, the source has read then (FILE-70, FILE-71,
        // MEDIA-02).
        let heard = last(of.heard).map(|letter| now - letter.sent);
        let heard = heard.or(loaded.as_ref().map(|_| now - since));
        Ok(match status {
            Status::Ok => {
                let is_there = last(of.there).map_or(there, |l| l.value == Value::Bool(true));
                let is_late = |t: i64| heard.is_none_or(|heard| heard > i128::from(t));
                Value::Bool(is_there && !of.timeout(tree).is_some_and(is_late))
            }
            Status::Ready => Value::Bool(heard.is_some()),
            Status::Age => {
                let age = i64::try_from(heard.unwrap_or(now - since));
                Value::Duration(age.map_err(|_| time::LONG)?)
            }
        })
    }

    /// What stands in the picture, the film, the sound or the folder of this source, as the tick sees it; none where it
    /// is gone or was never read.
    pub(crate) fn content(&self, scoped: &Scoped, device: usize) -> Option<Arc<Medium>> {
        let of = &scoped.outside.sources.devices[device];
        let letters = &self.post.letters[of.content.expect("a source has a content")];
        let arrived = |l: &Letter| self.clock.arrival(l.sent, l.leaves, 0) <= self.k;
        let content = match letters.partition_point(arrived).checked_sub(1) {
            Some(last) => Some(&letters[last].value),
            None => self.post.opened[device].loaded.as_ref(),
        };
        match content {
            Some(Value::Medium(medium)) => Some(medium.clone()),
            _ => None,
        }
    }

    /// Whether the engine sends what goes there.
    pub(crate) fn carries(&self, goal: Goal) -> Result<(), &'static str> {
        match goal {
            Goal::Own(output) if self.elements[output].is_none() => Err(TYPE_AT_A_PORT),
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
        sent: 0,
        opened: Vec::new(),
        store: Store::default(),
        pictures: RefCell::default(),
        texels: RefCell::default(),
        stands: RefCell::default(),
        gone: HashMap::new(),
        went: HashMap::new(),
        asked: RefCell::default(),
        latest: 0,
        behind: None,
        clock: None,
        held: Load::default(),
        full: Load::default(),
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
