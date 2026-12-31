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

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};

use crate::bytes::in_bytes;
use crate::carried;
use crate::check;
use crate::civil::Setting;
use crate::column::{Column, Data, Extent, Raster};
use crate::compute::{self, Costs, Glances, Side};
use crate::device::{self, CAMERA_FILL, CONTENT, Declaration, Sink, Sounding};
use crate::earlier::{self, Before, Mail, Offsets, Reader, Reads, Times};
use crate::finite::is_finite;
use crate::heard::Heard;
use crate::island::{Clock, Island, Lapse, Limit, Moment};
use crate::journal::{Answer, Asked, Book, Known, Told};
use crate::kernel::{Blocks, By};
use crate::late::Stands;
use crate::medium::{Medium, Pictures};
use crate::part::FAULT;
use crate::read::Tree;
use crate::scope::{Declared, Scoped, Spelling, Status};
use crate::source::Sources;
use crate::stored::{Declarations, SHAPES, Store};
use crate::time;
use crate::timeline::Timeline;
use crate::{Events, Value};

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
    /// [`Entry::is_unread`], or the `send` that brings it to `main` is not written as one.
    pub(crate) is_unread: bool,
    /// A hole stands for its type, which may still become events (FIND-17).
    pub(crate) is_of_a_hole: bool,
    /// The sound of an `AudioIn` with a hole behind `:channels`: one sample or two (FIND-17).
    pub(crate) is_mono_or_stereo: bool,
    /// Its `:init`, at a Control its `:default` (PORT-29).
    pub(crate) init: Option<usize>,
    /// What holds there before the first message, where the kind of a device says it (DEVICE-37).
    pub(crate) before: Option<device::Before>,
    /// Where no one names the type, the expression that gives it: for an output of `main` what its
    /// first `send` sends, for a Control its `:default` or, without one, the `:init` of its first
    /// reader.
    pub(crate) first: Option<usize>,
    /// An output of `main` that no `send` brings, but one that comes into a hole there still may (FIND-17).
    pub(crate) may_come: bool,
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
            is_of_a_hole: false,
            is_mono_or_stereo: false,
            init: None,
            before: None,
            first: None,
            may_come: false,
        }
    }

    /// Whether it is an output of `main` that something reads and that nothing brings, not even what comes into a hole.
    pub(crate) fn is_missing(&self) -> bool {
        let is_brought = self.first.is_some() || self.is_unread || self.may_come;
        self.owner == Owner::Main && !is_brought
    }

    /// Whether this is a picture that is not as large as those of the camera (DEVICE-35).
    pub(crate) fn has_another_size(&self, value: &Value) -> bool {
        let Some(device::Before::NoPicture(of)) = &self.before else {
            return false;
        };
        match value {
            Value::Raster { size, .. } => size[..] != of[..],
            Value::Medium(picture) => picture.size() != *of,
            _ => false,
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
    /// [`Options::no_word`].
    pub(crate) no_word: Option<usize>,
    /// It is an input: its value goes into the cell of its name (PREV-02).
    pub(crate) is_input: bool,
}

/// How islands tick whose ticks come to one place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Clocks {
    /// One computes no samples, as `main`.
    pub(crate) whole: bool,
    /// One computes a sample in each tick.
    pub(crate) samples: bool,
    /// One computes a block of them in each tick.
    pub(crate) blocks: bool,
}

impl Clocks {
    /// All of them compute one sample in each tick.
    pub(crate) const SAMPLES: Clocks = Clocks {
        whole: false,
        samples: true,
        blocks: false,
    };

    /// None of them computes samples.
    pub(crate) const WHOLE: Clocks = Clocks {
        whole: true,
        samples: false,
        blocks: false,
    };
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
    /// How the islands tick that come to an `audio`, a `(silence)` or a `pan` (FILE-19, STEREO-60); where none comes to
    /// it, it is not there.
    pub(crate) clocks: HashMap<usize, Clocks>,
    /// Each place that reads the samples of a microphone for an island that computes none (DEVICE-21).
    pub(crate) misheard: Vec<usize>,
    /// The walk has met a `Venue` that is written as one.
    pub(crate) has_a_venue: bool,
    /// The outputs that the first `Venue` names, each with its name.
    pub(crate) of_pictures: Vec<(usize, String)>,
    /// Each `defisland` that the walk has met with its name, also one that is wrong.
    pub(crate) met: Vec<(usize, String)>,
    /// The islands whose heads have a fault, each with the line of it: none of them is among the islands.
    pub(crate) faults: Vec<(usize, u32)>,
    /// The names of these islands, and each name that two islands have (ISLAND-16): what one reads of them is like a
    /// hole (TYPE-33, FIND-12).
    pub(crate) hidden: HashSet<String>,
    pub(crate) outputs: Vec<Output>,
    /// Each output by who has it and its name; of two the first.
    names: HashMap<(String, String), usize>,
    pub(crate) reads: Vec<Read>,
    /// What stands under `:init` and behind `:size` in the heads of the islands, in reading order.
    pub(crate) heads: Vec<usize>,
    pub(crate) sources: Sources,
    pub(crate) stored: Declarations,
    /// Each `Timeline` in reading order; of two with one name the first is meant.
    pub(crate) timelines: Vec<Timeline>,
}

impl Outside {
    /// Whether the program declares a `MidiOut`.
    pub(crate) fn has_instruments(&self) -> bool {
        let mut devices = self.sources.devices.iter();
        devices.any(|of| of.kind.ports == device::Ports::Midi)
    }

    /// The output `port` of `source`; none of an island that is like a hole ([`Outside::hidden`]).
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
            Owner::Island(_) => source == "main" || self.hidden.contains(source),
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

    /// Whether the program has just one island of this name, and that is written as one.
    pub(crate) fn is_an_island(&self, source: &str) -> bool {
        !self.hidden.contains(source) && self.islands.iter().any(|i| i.name == source)
    }

    /// The input of this name that an island has.
    pub(crate) fn input(&self, island: &str, port: &str) -> Option<&Entry> {
        let is_there = |_: &&Island| self.is_an_island(island);
        let of = self.islands.iter().find(|of| of.name == island);
        let mut inputs = of.filter(is_there)?.inputs.iter();
        inputs.find(|entry| entry.word == port)
    }

    /// The entry in the head of an island for one of its outputs, or for what the show sends to an input without `:from`.
    pub(crate) fn entry_of(&self, output: &Output) -> Option<&Entry> {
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
        entries.find(is_it).map(|(.., entry)| entry)
    }

    /// Whether a Control or a trigger has this name, an output of `show` (PORT-26).
    pub(crate) fn is_of_the_show(&self, port: &str) -> bool {
        let mut outputs = self.outputs.iter();
        outputs.any(|output| output.owner == Owner::Show && output.name == port)
    }

    /// The last of these expressions in the heads of islands that begins at a node or before it.
    pub(crate) fn head_at(&self, node: usize) -> Option<usize> {
        let after = self.heads.partition_point(|&init| init <= node);
        after.checked_sub(1).map(|k| self.heads[k])
    }

    /// The island whose `defisland` this is.
    pub(crate) fn island_at(&self, node: usize) -> Option<usize> {
        self.islands.iter().position(|island| island.node == node)
    }

    /// The name by which others read what this one sends.
    pub(crate) fn name_of(&self, owner: Owner) -> &str {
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

in_bytes!(Position {
    sender,
    sent,
    number
});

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
    leaves: Moment,
    /// Also a tick has it that goes on beside the others ([`Post::for_a_tick`]).
    value: Arc<Value>,
    size: usize,
}

impl Letter {
    fn times(&self) -> Times {
        (self.sent, self.leaves)
    }
}

/// Whether one of them was sent earlier than another one and left later.
fn is_mixed(letters: &VecDeque<Letter>) -> bool {
    !letters.iter().map(|letter| letter.leaves).is_sorted()
}

/// What an output has sent that the program has no more.
#[derive(Clone, Debug)]
struct Gone {
    letters: VecDeque<Letter>,
    /// Its type as the head of its island writes it; none for one of `show`.
    of: Option<Spelling>,
}

/// A device in a run, beside what it delivers.
#[derive(Clone, Debug)]
struct Opened {
    /// Whether it is there before it goes or comes back for the first time (DEVICE-52).
    there: bool,
    /// Since when it stands in the program (DEVICE-48).
    since: i128,
    /// What stood in the file of a source then.
    loaded: Option<Arc<Value>>,
}

/// When a message was sent, and which one of its tick it is.
pub(crate) type Sent = (i128, u64);

/// What a run keeps of the ports: the messages of each output that may still be read, in the order
/// they were sent; what it knows of the devices, and what the `Stored` hold.
#[derive(Default)]
pub(crate) struct Post {
    letters: Vec<VecDeque<Letter>>,
    /// Of the Controls with an enum that a cue has moved, by their outputs, the messages with the weights of its
    /// cases (CUE-27): each a list of the values with their weights.
    weights: BTreeMap<usize, VecDeque<Letter>>,
    /// The outputs with a message that was sent earlier than another one and left later: a swap has shortened the block
    /// of their island.
    mixed: HashSet<usize>,
    /// How many were sent in this tick.
    sent: u64,
    /// The reads of events that have run on the sample clock, each with who computed it.
    heard: Mutex<HashSet<(Owner, usize)>>,
    /// What the microphones have heard for the ticks to come.
    pub(crate) microphones: Heard,
    /// The devices, as [`Sources::devices`] has them.
    opened: Vec<Opened>,
    /// What the `Stored` hold.
    pub(crate) store: Store,
    /// The pictures that the ticks have shown last.
    pub(crate) pictures: Mutex<Pictures>,
    /// Which of them were not there in this tick of `show`.
    pub(crate) stands: Mutex<Stands>,
    /// For each output of a camera the texels of the last picture that a tick has read there, with its message: a tick
    /// after it reads them where they lie.
    texels: Mutex<HashMap<usize, (Sent, Arc<Data>)>>,
    /// How the wall clock is set, once something has set it.
    pub(crate) clock: Option<Setting>,
    /// What an output for values of an island that goes on over a restart has sent last before that (PORT-53).
    went: HashMap<usize, Value>,
    /// The events that found no place in the program at a swap and may in one to come, as none is lost, by the
    /// names of who sent them and of the output.
    gone: HashMap<(String, String), Gone>,
    /// The sources that were asked for something while nothing stood in them: these of the devices of the program.
    pub(crate) asked: Mutex<HashSet<usize>>,
    /// What the ticks of the islands read that go on over a restart.
    pub(crate) book: Book,
    /// The latest `:offset` of the program.
    latest: u64,
    /// The latest times at which a message was sent and left that the run found every island to have
    /// behind it: those before it may be dropped.
    behind: Option<Times>,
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
            weights: BTreeMap::new(),
            mixed: HashSet::new(),
            sent: 0,
            heard: Mutex::default(),
            microphones: Heard::default(),
            opened: opened.collect(),
            store: Store::default(),
            pictures: Mutex::default(),
            texels: Mutex::default(),
            stands: Mutex::default(),
            clock: None,
            went: HashMap::new(),
            gone: HashMap::new(),
            asked: Mutex::default(),
            book: Book::default(),
            latest,
            behind: None,
            held: Load::default(),
            full: Load::default(),
        })
    }

    /// What there is to read for the next tick of this island, which goes on while others compute what comes behind it: of
    /// each output the last message that a tick of it before has read, and those behind that. It hears no microphone, as it
    /// does not compute in the clock of samples. What there is to show pictures goes with `main`, which alone does so (box
    /// `island-rasters`), until [`Post::takes_back`].
    pub(crate) fn for_a_tick(&mut self, owner: Owner, island: &Reads) -> Post {
        let to_read = |letters: &VecDeque<Letter>, is_mixed: bool| {
            let has_read = |letter: &Letter| island.has_behind(letter.times(), self.latest);
            let read = match is_mixed {
                true => 0,
                false => letters.partition_point(has_read).saturating_sub(1),
            };
            letters.range(read..).cloned().collect()
        };
        let letters = self.letters.iter().enumerate();
        let letters = letters.map(|(k, of)| to_read(of, self.mixed.contains(&k)));
        let weights = self.weights.iter();
        let weights = weights.map(|(&k, of)| (k, to_read(of, false))).collect();
        let shows = (owner == Owner::Main).then(|| {
            let pictures = std::mem::take(self.pictures.get_mut().unwrap());
            let texels = std::mem::take(self.texels.get_mut().unwrap());
            (
                pictures,
                texels,
                self.stands.get_mut().unwrap().go_with_a_tick(),
            )
        });
        let (pictures, texels, stands) = shows.unwrap_or_default();
        Post {
            letters: letters.collect(),
            weights,
            mixed: self.mixed.clone(),
            opened: self.opened.clone(),
            store: self.store.clone(),
            clock: self.clock.clone(),
            went: self.went.clone(),
            latest: self.latest,
            pictures: Mutex::new(pictures),
            texels: Mutex::new(texels),
            stands: Mutex::new(stands),
            ..Post::default()
        }
    }

    /// That tick of this island is over: the sources that it has asked for something while nothing stood in them, and what
    /// has gone with `main`.
    pub(crate) fn takes_back(&mut self, owner: Owner, of: Post) {
        let asked = of.asked.into_inner().unwrap();
        self.asked.get_mut().unwrap().extend(asked);
        if owner == Owner::Main {
            (self.pictures, self.texels) = (of.pictures, of.texels);
            let stands = of.stands.into_inner().unwrap();
            self.stands.get_mut().unwrap().come_back(stands);
        }
    }

    /// A tick of an island begins: it counts what it sends (ISLAND-08).
    pub(crate) fn next_tick(&mut self) {
        self.sent = 0;
    }

    /// A message leaves (ISLAND-04).
    pub(crate) fn send(
        &mut self,
        output: usize,
        sent: i128,
        leaves: Moment,
        value: &Value,
    ) -> Result<(), &'static str> {
        let size = carried::load(value);
        self.held.take(size)?;
        self.sent += 1;
        let letter = Letter {
            number: self.sent,
            sent,
            leaves,
            value: Arc::new(value.clone()),
            size,
        };
        let letters = &mut self.letters[output];
        // They stand in the order in which they were sent, also behind a block that a swap has shortened (PORT-04).
        match letters.back() {
            Some(last) if last.sent > sent => {
                let at = letters.partition_point(|of| of.sent <= sent);
                letters.insert(at, letter);
                self.mixed.insert(output);
            }
            _ => letters.push_back(letter),
        }
        Ok(())
    }

    /// `show` sends the weights of the cases of the Control with this output, where they are others than those it
    /// sent last (CUE-27).
    pub(crate) fn weigh(
        &mut self,
        output: usize,
        (sent, leaves): Times,
        weights: &Value,
    ) -> Result<(), &'static str> {
        let letters = self.weights.entry(output).or_default();
        if letters.back().is_some_and(|last| *last.value == *weights) {
            return Ok(());
        }
        let size = carried::load(weights);
        self.held.take(size)?;
        letters.push_back(Letter {
            number: 0,
            sent,
            leaves,
            value: Arc::new(weights.clone()),
            size,
        });
        Ok(())
    }

    /// The picture that this message has brought to an output, if it is one; as it came for a device that reads it so.
    fn picture_of(&self, output: usize, letter: &Letter, as_it_came: bool) -> Option<Raster> {
        let size = match &*letter.value {
            Value::Raster { size, .. } => Extent::of(size),
            Value::Medium(picture) if picture.is_seen() => Extent::of(&picture.size()),
            _ => return None,
        };
        let of_this = (letter.sent, letter.number);
        let mut last = self.texels.lock().unwrap();
        if let Some((of, texels)) = last.get(&output)
            && *of == of_this
        {
            return Some(Raster::new(size, Arc::clone(texels)));
        }
        let texels = match &*letter.value {
            Value::Raster { texels, .. } => Arc::new(Data::of_texels(texels, &[])),
            Value::Medium(picture) => picture.texels(as_it_came)?,
            _ => return None,
        };
        last.insert(output, (of_this, Arc::clone(&texels)));
        Some(Raster::new(size, texels))
    }

    /// Whether a device is there when the program begins.
    pub(crate) fn begins_with(&mut self, device: usize, is_there: bool) {
        self.opened[device].there = is_there;
    }

    /// What stands in the file of a source when the program begins; none where it is gone.
    pub(crate) fn begins_with_content(&mut self, device: usize, content: Option<Value>) {
        self.opened[device].loaded = content.map(Arc::new);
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
        let has_one_to_come = islands.len() > there;
        self.drop_behind(&islands);
        let has_room = self.held().is_within(SPARE);
        if has_one_to_come && !has_room {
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
        if has_one_to_come && has_room {
            self.full = Load {
                letters: self.full.letters.min(SPARE.letters + 1),
                written: self.full.written.min(SPARE.written + 1),
            };
        }
    }

    /// No tick reads what was sent, or what was saved: only what went out last at each output is left.
    pub(crate) fn keeps_the_last(&mut self) {
        for letters in &mut self.letters {
            letters.drain(..letters.len().saturating_sub(1));
        }
        let letters = self.letters.iter().flatten();
        self.held = Load::of(letters.map(|letter| letter.size));
        self.store = Store::default();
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
        let mut behind = |times: Times| {
            let is_behind = is_behind(times, islands, latest);
            if is_behind {
                is_dropped(last, times);
            }
            is_behind
        };
        let gone = self.gone.values_mut().map(|of| &mut of.letters);
        let weights = self.weights.values_mut();
        for letters in self.letters.iter_mut().chain(gone).chain(weights) {
            let read = read_by_all(letters.len(), |k| letters[k].times(), &mut behind);
            letters.drain(..read);
        }
        self.store.forget(behind);
        let letters = &self.letters;
        self.mixed.retain(|&output| is_mixed(&letters[output]));
        self.held = self.load();
    }
}

/// Remembers that a message with these times is no longer there, beside the latest times of those before.
fn is_dropped(last: &mut Option<Times>, (sent, leaves): Times) {
    let (s, l) = last.unwrap_or((sent, leaves));
    *last = Some((sent.max(s), leaves.max(l)));
}

/// Whether a message with these times reaches a tick of each of the islands that has begun, under every
/// `:offset` up to this one.
fn is_behind(times: Times, islands: &[Reads], latest: u64) -> bool {
    islands.iter().all(|of| of.has_behind(times, latest))
}

/// How many of these messages, from the first on, no tick reads again: those with a later one, sent and gone no earlier,
/// that everybody has `behind`. After a swap that shortens a block one can leave later that was sent earlier.
pub(crate) fn read_by_all(
    count: usize,
    times: impl Fn(usize) -> Times,
    mut behind: impl FnMut(Times) -> bool,
) -> usize {
    let covers = |k: usize| {
        let (sent, leaves) = times(k);
        let mut later = (k + 1..count).map(&times);
        later.find(|of| of.0 >= sent && of.1 >= leaves)
    };
    let read = (0..count).take_while(|&k| covers(k).is_some_and(&mut behind));
    read.count()
}

/// Whether these messages may wait at an output of `main` that the new version has too: it has the type that it had, and so
/// has each message. Where a hole leaves that type open, each message says its own; where nobody reads the output, it does
/// no harm.
fn may_wait_at_main(
    sides: [Side<'_>; 2],
    (from, letters): (&Output, &VecDeque<Letter>),
    to: usize,
) -> Result<bool, &'static str> {
    let [old, new] = sides.map(|side| &side.scoped.outside);
    let is_read = |of: &Outside, k: usize| of.reads.iter().any(|read| read.output == Some(k));
    let is_read_there = is_read(new, to);
    let nodes = [from.first, new.outputs[to].first];
    let holds_anything = |side: usize| {
        let first = nodes[side]?;
        let checked = sides[side].checked;
        let held = checked.seen.as_ref().unwrap_or(&checked.held);
        Some(held.get(&first)?.holds_anything())
    };
    let is_open = [0, 1].map(|side| holds_anything(side) == Some(true));
    let types = &sides[1].scoped.types;
    if is_open == [false, false] {
        let is_the_same = match nodes {
            [Some(was), Some(is)] => compute::same_type(sides, [was, is], false)?,
            // A send that stands in a hole says no type.
            [was, is] => was == is,
        };
        let now = sides[1].checked.elements[to].as_ref();
        let Some(now) = now.filter(|_| is_the_same && is_read_there) else {
            return Ok(is_the_same);
        };
        let values = letters.iter().map(|letter| &*letter.value);
        let others: Vec<&Value> = values
            .filter(|value| !now.is_type_of_any(value, types))
            .collect();
        return match others[..] {
            [] => Ok(true),
            _ if others
                .iter()
                .any(|value| now.is_known_as_another(value, types)) =>
            {
                Ok(false)
            }
            // The model lets a value of another type pass where it does not know the type of the port.
            _ => Err(FAULT),
        };
    }
    if !is_read_there {
        return Ok(true);
    }
    let was_read = old
        .output("main", &from.name)
        .is_some_and(|k| is_read(old, k));
    if is_open[0] && !was_read {
        return Ok(false);
    }
    let mut kinds: Vec<Declared> = Vec::new();
    for letter in letters {
        let Some(kind) = Declared::of_value(&letter.value, types)? else {
            return Ok(false);
        };
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    let Side { tree, scoped, .. } = sides[1];
    for kind in &kinds {
        if !compute::define_the_same(sides, kind) || !check::takes_from_main(tree, scoped, to, kind)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// What a swap does with what goes in and out (`69-swap`).
impl Post {
    /// Whether something in the program reads a camera whose last picture is not as large as `:size` says now.
    pub(crate) fn shows_another_size(&self, outside: &Outside) -> bool {
        let mut read = outside.reads.iter().filter_map(|read| read.output);
        read.any(|output| {
            let last = self.letters[output].back();
            last.is_some_and(|last| outside.outputs[output].has_another_size(&last.value))
        })
    }

    /// A message keeps the type of its port (box `shapes`).
    pub(crate) fn fits(&self, sides: [Side<'_>; 2]) -> Result<(), &'static str> {
        let [old, new] = sides.map(|side| &side.scoped.outside);
        for (number, (from, letters)) in old.outputs.iter().zip(&self.letters).enumerate() {
            let to = new.output(old.name_of(from.owner), &from.name);
            let Some(to) = to.filter(|_| !letters.is_empty() || self.went.contains_key(&number))
            else {
                continue;
            };
            let at = to;
            let to = &new.outputs[to];
            let types = match (from.owner, to.owner) {
                // What a device has delivered does not go to an output of another type (DEVICE-55).
                (Owner::Device(_), _) | (_, Owner::Device(_)) => continue,
                (Owner::Main, Owner::Main) => match may_wait_at_main(sides, (from, letters), at)? {
                    true => continue,
                    false => return Err(SHAPES),
                },
                (Owner::Island(_), Owner::Island(_)) | (Owner::Show, Owner::Show) => {
                    if let Some((a, b)) = old.entry_of(from).zip(new.entry_of(to)) {
                        let same = from.events == to.events
                            && sides[0].spelled_at(a.of) == sides[1].spelled_at(b.of);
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
        self.store.has_come_over = true;
        self.clock.clone_from(&before.clock);
        self.gone = before.gone.clone();
        for (to, output) in there.outputs.iter().enumerate() {
            let name = (there.name_of(output.owner).to_string(), output.name.clone());
            let Some(gone) = self.gone.remove(&name) else {
                continue;
            };
            let is_one = gone.of == spelled(new, output);
            // The model does not see that they are of another type.
            if !output.events || !is_one {
                return Err(FAULT);
            }
            self.letters[to] = gone.letters;
        }
        for (device, last) in device::stay([old, new]).into_iter().enumerate() {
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
                // What a Control had is no event of a trigger that comes in its place.
                Some(to)
                    if from.owner == Owner::Show && !from.events && there.outputs[to].events => {}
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
        for (&from, letters) in &before.weights {
            if let Some(to) = there.output("show", &here.outputs[from].name) {
                self.weights.insert(to, letters.clone());
            }
        }
        for (&from, last) in &before.went {
            let of = &here.outputs[from];
            if let Some(to) = there.output(here.name_of(of.owner), &of.name) {
                self.went.insert(to, last.clone());
            }
        }
        let outputs = 0..self.letters.len();
        self.mixed = outputs.filter(|&k| is_mixed(&self.letters[k])).collect();
        self.held = self.load();
        Ok(())
    }

    fn load(&self) -> Load {
        let gone = self.gone.values().map(|of| &of.letters);
        let letters = self.letters.iter().chain(gone);
        let letters = letters.chain(self.weights.values()).flatten();
        Load::of(letters.map(|letter| letter.size))
    }

    /// What went out last at an output for values, also before a restart that its island has gone on over.
    pub(crate) fn went(&self, output: usize) -> Option<&Value> {
        self.last(output).or_else(|| self.went.get(&output))
    }

    /// What went out last at each output for values of this owner, by the number of the output.
    pub(crate) fn went_out(
        &self,
        outside: &Outside,
        by: Owner,
    ) -> impl Iterator<Item = (usize, &Value)> {
        let outputs = outside.outputs.iter().enumerate();
        let of_it = outputs.filter(move |(_, of)| !of.events && of.owner == by);
        of_it.filter_map(|(output, _)| Some((output, self.went(output)?)))
    }

    /// These outputs go on over a restart after what has gone out there last (PORT-53); its messages do not arrive
    /// (STORE-28). None where one of them is not there.
    pub(crate) fn goes_on(&mut self, went: Vec<(usize, Value)>) -> Option<()> {
        let are_there = went.iter().all(|&(output, _)| output < self.letters.len());
        self.went.extend(went);
        are_there.then_some(())
    }

    /// Whether of each output at most one message is left that left before this time, and this island has read it.
    pub(crate) fn has_read_all_before(&self, time: i128, island: &Reads) -> bool {
        let gone = self.gone.values().map(|of| &of.letters);
        self.letters.iter().chain(gone).all(|letters| {
            let mut before = letters.iter().filter(|letter| letter.leaves.due < time);
            let is_read = |letter: &Letter| island.has_behind(letter.times(), self.latest);
            before.next().is_none_or(is_read) && before.next().is_none()
        })
    }

    /// What stands behind the `:offset` of the reads of events that have run in an island, by whom they read.
    pub(crate) fn offsets(&self, tree: &Tree<'_>, outside: &Outside, by: Owner) -> Offsets {
        let mut out = Offsets::new();
        let heard = self.heard.lock().unwrap();
        for read in &outside.reads {
            if let Some(output) = read.output
                && heard.contains(&(by, read.node))
            {
                let of = &outside.outputs[output];
                let key = (outside.name_of(of.owner).to_string(), of.name.clone());
                let offset = read.offset_written(tree).to_string();
                out.entry(key).or_default().insert(offset);
            }
        }
        out
    }

    /// The latest `:offset` of the program.
    pub(crate) fn latest(&self) -> u64 {
        self.latest
    }

    /// The last message that a run holds of an output.
    pub(crate) fn last(&self, output: usize) -> Option<&Value> {
        self.letters[output].back().map(|letter| &*letter.value)
    }
}

/// The type of an output of an island as its head writes it; none for one of `show`.
fn spelled(side: Side<'_>, output: &Output) -> Option<Spelling> {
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
            Some((a, b)) => a.events == b.events && old.spelled_at(a.of) == new.spelled_at(b.of),
            // The kind brings it, with a type of the library, whose number is another one in each version.
            None => {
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
    /// What stands behind its `:offset`: nothing where it has none.
    fn offset_written<'a>(&self, tree: &Tree<'a>) -> &'a str {
        let offset = self.offset.and_then(|offset| tree.leaf(offset));
        offset.unwrap_or("")
    }

    /// How many samples later the events come, as `:offset` says.
    fn samples(&self, tree: &Tree<'_>) -> Result<Option<u64>, &'static str> {
        match self.offset_written(tree) {
            "" => Ok(None),
            text => earlier::samples(text).map(Some),
        }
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
    pub(crate) run: u64,
    pub(crate) clock: &'r Clock,
    /// The time of the tick that the island computed before, if there was one (ISLAND-27).
    pub(crate) last: Option<i128>,
    /// It computes on the sample clock.
    pub(crate) samples: bool,
    /// What the island was before the last swap.
    pub(crate) before: &'r Before,
    /// How long its `tick-dt` can be (ISLAND-28).
    pub(crate) limit: Limit,
    /// For each output of the program the type of its values; none where the engine sends none of it.
    pub(crate) elements: &'r [Option<Declared>],
    pub(crate) post: &'r Post,
    pub(crate) by: By<'r>,
    /// Who looks at what the expressions give in this tick; none where nobody does.
    pub(crate) glances: Option<&'r mut Glances>,
    /// Who gathers what the expressions of this tick cost; none where nobody does.
    pub(crate) costs: Option<&'r Costs>,
}

/// What a reader finds.
enum Found<'f> {
    Nothing,
    /// What a microphone hears.
    Sample(Value),
    /// What this message says, and the picture that it brings, if it is one.
    Message(&'f Letter, Option<Raster>),
    /// What stands there before a message has come.
    Lasting(&'f Value),
    Events(Events),
}

/// These events in all these lanes.
fn as_events(events: Events, active: &[bool]) -> Column {
    let events = Data::Events(vec![events; active.len()]);
    Column::new(events, active.to_vec())
}

impl<'r> Turn<'r> {
    /// A tick of `show` that computes an expression of a declaration or a script: it reads nothing.
    pub(crate) fn of_show(post: &'r mut Post) -> Self {
        static SHOW: Clock = Clock::SHOW;
        Turn {
            owner: Owner::Show,
            name: "show",
            k: 0,
            since: 0,
            run: 0,
            clock: &SHOW,
            last: None,
            samples: false,
            before: &Before::Nothing,
            limit: Limit::USUAL,
            elements: &[],
            post,
            by: By::Cpu(Blocks::NONE),
            glances: None,
            costs: None,
        }
    }
}

impl Turn<'_> {
    /// The time that ends with this tick of the island (ISLAND-27, ISLAND-28).
    pub(crate) fn lapse(&self) -> Lapse {
        self.clock.lapse(self.k, self.last, self.limit)
    }

    /// The island as it reads.
    pub(crate) fn reader(&self) -> Reader<'_> {
        Reader {
            clock: self.clock,
            samples: self.samples,
            before: self.before,
        }
    }

    /// The last tick up to this one that messages of an output come to, and each of those, the last one last; none where
    /// none has come yet.
    fn come(
        &self,
        output: usize,
        mail: &Mail<'_>,
    ) -> Result<Option<(i128, Vec<usize>)>, &'static str> {
        let (letters, reader) = (&self.post.letters[output], self.reader());
        let now = i128::from(self.k);
        let is_of_one_version = letters
            .front()
            .is_none_or(|letter| !reader.was_before(letter.times()));
        if is_of_one_version && !self.post.mixed.contains(&output) {
            // Then no later one comes to an earlier tick.
            let (clock, offset) = reader.counts(mail)?;
            let tick = |letter: &Letter| {
                let at = clock.arrival(letter.sent, letter.leaves, offset);
                self.clock.next_run(at)
            };
            let end = letters.partition_point(|letter| tick(letter) <= self.k);
            let Some(last) = end.checked_sub(1).map(|last| tick(&letters[last])) else {
                return Ok(None);
            };
            let begin = letters.partition_point(|letter| tick(letter) < last);
            return Ok(Some((last.into(), (begin..end).collect())));
        }
        let mut found: Option<(i128, Vec<usize>)> = None;
        let mut past: Option<Moment> = None;
        for (k, letter) in letters.iter().enumerate().rev() {
            // One leaves when it was sent, or before (ISLAND-22): so what was sent before the time at which one left that
            // an earlier tick has read left before it, too, and came no later.
            if past.is_some_and(|left| letter.sent <= left.due) {
                break;
            }
            let tick = reader.arrival(mail, letter.times())?;
            if tick < now {
                past = past.or(Some(letter.leaves));
            }
            match &mut found {
                _ if tick > now => {}
                Some((last, _)) if *last > tick => {}
                Some((last, all)) if *last == tick => all.push(k),
                _ => found = Some((tick, vec![k])),
            }
        }
        if let Some((_, all)) = &mut found {
            all.reverse();
        }
        Ok(found)
    }

    /// The last message of an output that brings values which this tick or one before it reads; of these, those for which
    /// this holds arrive like events.
    fn arrived(&self, output: usize, is_event: impl Fn(&Letter) -> bool) -> Option<&Letter> {
        let has_arrived = |letter: &&Letter| {
            // Nothing stands behind an `:offset` here, so it does not stop.
            let mail = Mail {
                offset: is_event(letter).then_some(""),
                ..Mail::VALUES
            };
            let tick = self.reader().arrival(&mail, letter.times());
            tick.is_ok_and(|tick| tick <= self.k.into())
        };
        self.post.letters[output].iter().rev().find(has_arrived)
    }

    /// Whether this device is there for the tick (DEVICE-52).
    fn is_there(&self, scoped: &Scoped, device: usize) -> bool {
        let of = scoped.outside.sources.devices[device].there;
        let last = self.arrived(of, |_| false);
        last.map_or(self.post.opened[device].there, |letter| {
            *letter.value == Value::Bool(true)
        })
    }

    /// The samples that this tick and those behind it read of a microphone, if this reader has those of one that hears
    /// (DEVICE-20). One that is gone for the program is silent (DEVICE-43), and as events there is none, as nobody sends
    /// one (PORT-03).
    pub(crate) fn hears_from_now_on(&self, scoped: &Scoped, read: &Read) -> &[[f32; 2]] {
        let output = read.output.expect("the checker saw the output");
        let Owner::Device(device) = scoped.outside.outputs[output].owner else {
            return &[];
        };
        if read.events {
            return &[];
        }
        let heard = self.post.microphones.from(self.owner, output, self.k);
        match heard.is_empty() || self.is_there(scoped, device) {
            true => heard,
            false => &[],
        }
    }

    /// That of this tick, as one number or as one for each side.
    fn hears_now(&self, scoped: &Scoped, read: &Read, output: usize) -> Option<Value> {
        let &sides = self.hears_from_now_on(scoped, read).first()?;
        let [left, right] = sides.map(Value::Float);
        Some(match self.elements[output] {
            Some(Declared::Vector(_)) => Value::Stereo(vec![left, right]),
            _ => left,
        })
    }

    /// Whether a microphone brings the samples of this reader, another one to each tick.
    pub(crate) fn is_heard(&self, scoped: &Scoped, read: &Read) -> bool {
        let is_of = |output| scoped.outside.sources.is_a_microphone(output);
        !read.events && read.output.is_some_and(is_of)
    }

    /// The first tick from this one on that reads something else from a port than the one before it, or that reads an
    /// event; this one where it is not worth a look. Of a microphone that hears each tick reads another sample: there
    /// it is the first one for which nobody has said yet what it hears.
    pub(crate) fn reads_the_same_until(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        read: &Read,
    ) -> u64 {
        let output = read.output.expect("the checker saw the output");
        let of = &scoped.outside.outputs[output];
        let mail = Mail {
            sender: scoped.outside.name_of(of.owner),
            port: &of.name,
            is_own: of.owner == self.owner,
            offset: of.events.then(|| read.offset_written(tree)),
        };
        let until = self.nothing_comes_until(output, &mail, read.events);
        let Owner::Device(device) = of.owner else {
            return until;
        };
        if !self.is_heard(scoped, read) {
            return until;
        }
        // It may go or come back.
        let there = scoped.outside.sources.devices[device].there;
        let until = until.min(self.nothing_comes_until(there, &Mail::VALUES, false));
        match self.hears_from_now_on(scoped, read).len() {
            0 => until,
            many => until.min(self.k + many as u64),
        }
    }

    /// The first tick from this one on that sees another content of this source than the one before it.
    pub(crate) fn has_the_same_content_until(&self, scoped: &Scoped, device: usize) -> u64 {
        let of = scoped.outside.sources.devices[device].content;
        self.nothing_comes_until(of.expect("a source has a content"), &Mail::VALUES, false)
    }

    /// The first tick from this one on at which another message of this output arrives than before, or an event.
    fn nothing_comes_until(&self, output: usize, mail: &Mail<'_>, events: bool) -> u64 {
        let (letters, reader) = (&self.post.letters[output], self.reader());
        let is_of_one_version = letters
            .front()
            .is_none_or(|letter| !reader.was_before(letter.times()));
        if is_of_one_version && !self.post.mixed.contains(&output) {
            let Ok((clock, offset)) = reader.counts(mail) else {
                return self.k;
            };
            let tick = |letter: &Letter| {
                let at = clock.arrival(letter.sent, letter.leaves, offset);
                self.clock.next_run(at)
            };
            let next = letters.partition_point(|letter| tick(letter) <= self.k);
            let last = next.checked_sub(1).map(|last| tick(&letters[last]));
            return match events && last == Some(self.k) {
                true => self.k,
                false => letters.get(next).map_or(u64::MAX, tick),
            };
        }
        // Behind a swap those of the version before lie there, too: as [`Turn::come`] finds them.
        let now = i128::from(self.k);
        let (mut next, mut past) = (u64::MAX, None);
        for letter in letters.iter().rev() {
            if past.is_some_and(|left: Moment| letter.sent <= left.due) {
                break;
            }
            match reader.arrival(mail, letter.times()) {
                Ok(tick) if tick > now => {
                    next = next.min(u64::try_from(tick).unwrap_or(u64::MAX));
                }
                Ok(tick) if tick < now => past = past.or(Some(letter.leaves)),
                Ok(_) if !events => {}
                _ => return self.k,
            }
        }
        next
    }

    /// That a tick has run this read of events, which a swap asks for ([`Post::offsets`]).
    pub(crate) fn has_run(&self, scoped: &Scoped, read: &Read) {
        if self.samples
            && read
                .output
                .is_some_and(|of| scoped.outside.outputs[of].events)
        {
            let mut heard = self.post.heard.lock().unwrap();
            heard.insert((self.owner, read.node));
        }
    }

    /// Whether a swap knows of this read by now, or never asks for it.
    pub(crate) fn is_known_to_run(&self, scoped: &Scoped, read: &Read) -> bool {
        let is_of_events = read
            .output
            .is_some_and(|of| scoped.outside.outputs[of].events);
        !(self.samples && is_of_events)
            || self
                .post
                .heard
                .lock()
                .unwrap()
                .contains(&(self.owner, read.node))
    }

    /// What the tick reads from a port, none where that is the start value (PORT-04, PORT-05) or the picture of a camera
    /// that has brought none yet. Whether it runs the read, it says apart ([`Turn::has_run`]).
    pub(crate) fn read(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        read: &Read,
        active: &[bool],
    ) -> Result<Option<Column>, &'static str> {
        let asked = Asked::Port(read.node);
        if let Some(told) = self.post.book.told(self.owner, asked) {
            return Ok(match &*told? {
                Told::Nothing => None,
                Told::Value(value) => Some(Column::of(value, active, &scoped.types)),
                Told::Events(events) => Some(as_events(events.clone(), active)),
            });
        }
        let found = self.finds(tree, scoped, read)?;
        let answer = match &found {
            Found::Nothing => Answer::Nothing,
            Found::Sample(value) => Answer::Value(value),
            Found::Lasting(value) => Answer::Value(value),
            Found::Message(letter, None) => Answer::Value(&letter.value),
            Found::Message(_, Some(_)) => Answer::Picture,
            Found::Events(events) => Answer::Events(events),
        };
        let known = || match &found {
            Found::Nothing => Known::Nothing,
            Found::Sample(value) => Known::Small(value.clone()),
            Found::Lasting(_) => Known::Lasting,
            Found::Message(letter, _) => Known::Message((letter.sent, letter.number)),
            Found::Events(events) if events.values.is_empty() => Known::Nothing,
            Found::Events(_) => Known::New,
        };
        self.post.book.notes(self.owner, asked, known, answer);
        Ok(match found {
            Found::Nothing => None,
            Found::Sample(sample) => Some(Column::of(&sample, active, &[])),
            Found::Message(_, Some(raster)) => {
                let rasters = Data::Raster(vec![raster; active.len()]);
                Some(Column::new(rasters, active.to_vec()))
            }
            Found::Message(letter, None) => Some(Column::of(&letter.value, active, &scoped.types)),
            Found::Lasting(value) => Some(Column::of(value, active, &scoped.types)),
            Found::Events(events) => Some(as_events(events, active)),
        })
    }

    fn finds<'f>(
        &'f self,
        tree: &Tree<'_>,
        scoped: &'f Scoped,
        read: &Read,
    ) -> Result<Found<'f>, &'static str> {
        let output = read.output.expect("the checker saw the output");
        let of = &scoped.outside.outputs[output];
        if let Some(sample) = self.hears_now(scoped, read, output) {
            return Ok(Found::Sample(sample));
        }
        let letters = &self.post.letters[output];
        let mail = Mail {
            sender: scoped.outside.name_of(of.owner),
            port: &of.name,
            is_own: of.owner == self.owner,
            offset: of.events.then(|| read.offset_written(tree)),
        };
        let come = self.come(output, &mail)?;
        if !read.events {
            // Of those of one tick the last one (PORT-04).
            let last = come.and_then(|(_, all)| all.last().copied());
            let value = match (last, of.owner) {
                (Some(last), _) if of.has_another_size(&letters[last].value) => {
                    return Err(CAMERA_FILL);
                }
                (Some(last), _) => &letters[last].value,
                (None, Owner::Device(device)) if of.name == CONTENT => {
                    match &self.post.opened[device].loaded {
                        Some(content) => content,
                        None => return Ok(Found::Nothing),
                    }
                }
                (None, _) => match &of.before {
                    Some(device::Before::Value(before)) if read.init.is_none() => before,
                    _ => return Ok(Found::Nothing),
                },
            };
            let is_seen = match &self.elements[output] {
                // What `main` sends has the type of its output, also where a hole leaves that open.
                None => of.owner == Owner::Main,
                // Which type a Control without a `:default` has, no rule says (#388), and one of a script may
                // have another.
                Some(element) => {
                    of.owner != Owner::Show || element.is_type_of(value, &scoped.types)
                }
            };
            if !is_seen {
                return Err(TYPE_AT_A_PORT);
            }
            let as_they_came = self.by.takes_channels();
            return Ok(match last {
                Some(last) => {
                    let letter = &letters[last];
                    let picture = self.post.picture_of(output, letter, as_they_came);
                    Found::Message(letter, picture)
                }
                None => Found::Lasting(value),
            });
        }
        let here = come.filter(|&(tick, _)| tick == self.k.into());
        let here: Vec<usize> = here.map_or(Vec::new(), |(_, all)| all);
        let here = here.iter().map(|&k| &letters[k]);
        // What waits at an output of `main` over a swap fits its readers, also where a hole leaves its type open now
        // (`may_wait_at_main`).
        if here.len() > 0 && self.elements[output].is_none() && of.owner != Owner::Main {
            return Err(TYPE_AT_A_PORT);
        }
        let sender = scoped.outside.place_of(of.owner);
        let position = |letter: &Letter| Position {
            sender,
            sent: letter.sent,
            number: letter.number,
        };
        Ok(Found::Events(Events {
            values: here
                .clone()
                .map(|letter| Value::clone(&letter.value))
                .collect(),
            at: here.map(position).collect(),
        }))
    }

    /// The weights of its cases that this tick reads beside the value of a Control with an enum, each a pair of a value
    /// and its weight (CUE-29); none where no cue has moved it so far.
    pub(crate) fn weights(&self, scoped: &Scoped, read: &Read) -> Option<Vec<Value>> {
        let asked = Asked::Weights(read.node);
        if let Some(told) = self.post.book.told(self.owner, asked) {
            return match &*told.ok()? {
                Told::Value(Value::List(weights)) => Some(weights.clone()),
                _ => None,
            };
        }
        let found = self.weighed(scoped, read);
        let answer = found.map_or(Answer::Nothing, |letter| Answer::Value(&letter.value));
        let known = || match found {
            Some(letter) => Known::Message((letter.sent, letter.number)),
            None => Known::Nothing,
        };
        self.post.book.notes(self.owner, asked, known, answer);
        match &*found?.value {
            Value::List(weights) => Some(weights.clone()),
            _ => None,
        }
    }

    fn weighed(&self, scoped: &Scoped, read: &Read) -> Option<&Letter> {
        let output = read.output?;
        if read.is_input || scoped.outside.outputs[output].owner != Owner::Show {
            return None;
        }
        let letters = self.post.weights.get(&output)?;
        let arrives = |letter: &Letter| {
            let at = self.clock.arrival(letter.sent, letter.leaves, 0);
            self.clock.next_run(at)
        };
        let last = letters.partition_point(|letter| arrives(letter) <= self.k);
        letters.get(last.checked_sub(1)?)
    }

    /// A start value is computed at every read (PORT-40) and has the type of its port (PORT-17). An output of
    /// `main` carries only values without parts, unless only a hole may bring it: then nothing is sent there yet, and the
    /// start value says what it is. A Control without a `:default` takes any.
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
                            of.may_come
                                || element.is_plain() && element.is_type_of(&value, &scoped.types)
                        }
                        Owner::Show if is_a_control => {
                            element.is_type_of_any(&value, &scoped.types)
                        }
                        // The model knows the picture of a camera.
                        Owner::Device(_) if matches!(element, Declared::Raster(..)) => {
                            element.is_type_of(&value, &scoped.types)
                        }
                        // Also at an input without a `:from`, which reads from `show`.
                        _ => element.is_carried(&value, &scoped.types),
                    }
                })
        };
        match &self.elements[output] {
            Some(element) if takes(element) => Ok(()),
            None if of.owner == Owner::Show && (of.first.is_none() || !holds_none) => Ok(()),
            None if of.may_come || of.is_unread => Ok(()),
            _ => Err(TYPE_AT_A_PORT),
        }
    }

    /// Whether the model takes this start value where the reader has one of its own. The port of a microphone carries a
    /// sound to it and the reader has samples (FILE-19): it takes only silence, or a value that is not finite, for which
    /// silence stands (FINITE-18).
    pub(crate) fn hears(
        &self,
        scoped: &Scoped,
        read: &Read,
        start: &Column,
    ) -> Result<(), &'static str> {
        let output = read.output.expect("the checker saw the output");
        if read.init.is_none() || !scoped.outside.sources.is_a_microphone(output) {
            return Ok(());
        }
        let is_loud = |sample: &Value| *sample != Value::Float(0.0);
        let is_heard = |value: Value| match &value {
            Value::Stereo(sides) => sides.iter().any(is_loud),
            sample => is_loud(sample),
        };
        let mut starts = (0..start.active.len()).filter(|&lane| start.active[lane]);
        let is_heard = starts.any(|lane| {
            let value = start.value(lane);
            is_finite(&value) && is_heard(value)
        });
        match is_heard {
            true => Err(FAULT),
            false => Ok(()),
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
        let asked = Asked::Status(device, status);
        if let Some(told) = self.post.book.told(self.owner, asked) {
            return match &*told? {
                Told::Value(value) => Ok(value.clone()),
                _ => Err(FAULT),
            };
        }
        let of = &scoped.outside.sources.devices[device];
        let Opened {
            since, ref loaded, ..
        } = self.post.opened[device];
        let now = self.clock.time(self.k);
        // What was there when the run began, or with the swap that brought it, the source has read then (FILE-70, FILE-71,
        // MEDIA-02).
        let is_event = |letter: &Letter| matches!(*letter.value, Value::Bool(true));
        let heard = self.arrived(of.heard, is_event);
        let heard = heard.map(|letter| now - letter.sent);
        let heard = heard.or(loaded.as_ref().map(|_| now - since));
        let value = match status {
            Status::Ok => {
                let is_there = self.is_there(scoped, device);
                let is_late = |t: i64| heard.is_none_or(|heard| heard > i128::from(t));
                Value::Bool(is_there && !of.timeout(tree).is_some_and(is_late))
            }
            Status::Ready => Value::Bool(heard.is_some()),
            // TIME-49.
            Status::Age => Value::Duration(time::bounded(heard.unwrap_or(now - since))),
        };
        let known = || Known::Small(value.clone());
        self.post
            .book
            .notes(self.owner, asked, known, Answer::Value(&value));
        Ok(value)
    }

    /// What lies in this `Stored` for the tick (STORE-03, STORE-04).
    pub(crate) fn stored(
        &self,
        scoped: &Scoped,
        of: usize,
    ) -> Result<Option<Arc<Value>>, &'static str> {
        let asked = Asked::Stored(of);
        if let Some(told) = self.post.book.told(self.owner, asked) {
            return Ok(match &*told? {
                Told::Value(value) => Some(Arc::new(value.clone())),
                _ => None,
            });
        }
        let found = self
            .post
            .store
            .content(self, &scoped.outside.stored.all[of])?;
        let answer = found.map_or(Answer::Nothing, |value| Answer::Value(value));
        let known = || found.map_or(Known::Nothing, |value| Known::Saved(Arc::clone(value)));
        self.post.book.notes(self.owner, asked, known, answer);
        Ok(found.map(Arc::clone))
    }

    /// The same as [`Turn::content`], for a tick that computes with it.
    pub(crate) fn reads_content(&self, scoped: &Scoped, device: usize) -> Option<Arc<Medium>> {
        let asked = Asked::Content(device);
        // What stands in a file goes into no journal.
        if self.post.book.told(self.owner, asked).is_some() {
            return None;
        }
        let content = self.content(scoped, device);
        let medium = content.clone().map(Value::Medium);
        let answer = medium.as_ref().map_or(Answer::Nothing, Answer::Value);
        let known = || medium.as_ref().map_or(Known::Nothing, |_| Known::New);
        self.post.book.notes(self.owner, asked, known, answer);
        content
    }

    /// What stands in the picture, the film, the sound or the folder of this source, as the tick sees it; none where it
    /// is gone or was never read.
    pub(crate) fn content(&self, scoped: &Scoped, device: usize) -> Option<Arc<Medium>> {
        match self.stands_in(scoped, device) {
            Some(Value::Medium(medium)) => Some(medium.clone()),
            _ => None,
        }
    }

    /// What stands in the file of a source, as this tick sees it, be it what someone has read or what a line of a script
    /// says.
    pub(crate) fn stands_in(&self, scoped: &Scoped, device: usize) -> Option<&Value> {
        let of = &scoped.outside.sources.devices[device];
        let letters = &self.post.letters[of.content.expect("a source has a content")];
        let reader = self.reader();
        let arrived = |letter: &Letter| {
            let tick = reader.arrival(&Mail::VALUES, letter.times());
            tick.is_ok_and(|tick| tick <= self.k.into())
        };
        match letters.partition_point(arrived).checked_sub(1) {
            Some(last) => Some(&*letters[last].value),
            None => self.post.opened[device].loaded.as_deref(),
        }
    }
}

/// What is kept for a version to come takes no room from what the program sends: it sends far more than there
/// is room for, and still an island to come finds what was sent last.
#[test]
fn a_message_for_a_version_to_come_takes_no_room() {
    let mut post = Post {
        letters: vec![VecDeque::new(); 2],
        weights: BTreeMap::new(),
        mixed: HashSet::new(),
        sent: 0,
        heard: Mutex::default(),
        microphones: Heard::default(),
        opened: Vec::new(),
        store: Store::default(),
        pictures: Mutex::default(),
        texels: Mutex::default(),
        stands: Mutex::default(),
        gone: HashMap::new(),
        went: HashMap::new(),
        asked: Mutex::default(),
        book: Book::default(),
        latest: 0,
        behind: None,
        clock: None,
        held: Load::default(),
        full: Load::default(),
    };
    let reads = |clock: Clock, begun: u64| Reads {
        clock,
        samples: false,
        before: Before::Nothing,
        begun,
    };
    let to_come = Clock::raster(1);
    for k in 0..50 {
        let (now, then) = (Clock::DISPLAY.begins(k), Clock::DISPLAY.begins(k + 1));
        for _ in 0..MOST_LETTERS / 32 {
            for output in 0..2 {
                let sent = post.send(output, now, Moment::at(then), &Value::Int(k as i32));
                assert_eq!(sent, Ok(()), "in tick {k}");
            }
        }
        let there = || vec![reads(Clock::DISPLAY, k + 1)];
        post.forget(there, Some(reads(to_come.clone(), 0)));
        for letters in &post.letters {
            assert_eq!(letters.back().map(|of| of.sent), Some(now));
        }
    }
    // And what it dropped it knows.
    let behind = post.behind.expect("it dropped some");
    assert!(!is_behind(behind, &[reads(to_come, 0)], 0));
}

/// Of one output each message, sent and gone in these ticks, and who reads with the first ticks of a display.
#[cfg(test)]
fn post_with(sent: &[[u64; 2]]) -> (Post, impl Fn(u64) -> Reads) {
    let mut post = Post {
        letters: vec![VecDeque::new()],
        ..Post::default()
    };
    for &times in sent {
        let [sent, leaves] = times.map(|k| Clock::DISPLAY.begins(k));
        let done = post.send(0, sent, Moment::at(leaves), &Value::Int(0));
        assert_eq!(done, Ok(()));
    }
    let reads = |begun| Reads {
        clock: Clock::DISPLAY,
        samples: false,
        before: Before::Nothing,
        begun,
    };
    (post, reads)
}

/// The tick of an island that goes on beside the others takes along what it has yet to read (PORT-04), also behind a swap
/// that has shortened a block, where a message left later that was sent earlier. Of what it has read it takes only the last.
#[test]
fn a_tick_beside_the_others_takes_what_is_left_to_read() {
    // The last of all is behind the island, the first one is not.
    let (mut post, reads) = post_with(&[[1, 2], [0, 6]]);
    let last = Moment::at(Clock::DISPLAY.begins(6));
    post.drop_behind(&[reads(0)]);
    let there = post.for_a_tick(Owner::Island(0), &reads(4));
    assert!(there.letters[0].iter().any(|of| of.leaves == last));
    // Once those two are gone, each leaves behind the one that was sent before it, as anywhere else.
    for k in 8..40 {
        let [sent, leaves] = [k, k + 1].map(|k| Clock::DISPLAY.begins(k));
        assert_eq!(
            post.send(0, sent, Moment::at(leaves), &Value::Int(0)),
            Ok(())
        );
    }
    post.drop_behind(&[reads(12)]);
    let there = post.for_a_tick(Owner::Island(0), &reads(30));
    let has_read = |of: &&Letter| reads(30).has_behind(of.times(), 0);
    assert_eq!(there.letters[0].iter().filter(has_read).count(), 1);
}

/// A swap says whether an island has read all that was sent before the one before it: then it need not remember that one,
/// however many come.
#[test]
fn an_island_has_read_all_once_its_ticks_are_behind_it() {
    let before = Clock::DISPLAY.begins(3);
    let (post, reads) = post_with(&[[0, 1]]);
    assert!(!post.has_read_all_before(before, &reads(0)));
    assert!(post.has_read_all_before(before, &reads(4)));
    // Of two, somebody can still want the first.
    let (post, reads) = post_with(&[[0, 1], [1, 2]]);
    assert!(!post.has_read_all_before(before, &reads(4)));
}
