//! The kinds of device that a program declares (`86-devices`), what a declaration says, and what the
//! program gives something to beside the outputs of its islands (PORT-45, PORT-47): the outputs for a
//! picture and the lamps.

use std::collections::BTreeMap;

use crate::collection::Operation;
use crate::leaf::{self, Kind as Leaf};
use crate::port::{Entry, Outside};
use crate::read::Tree;
use crate::time;

/// The two outputs of a device that no program reads by name, as it holds no colon: whether it is there
/// (DEVICE-51), and that it delivered something, with whether that was an event (DEVICE-46).
pub(crate) const THERE: &str = ":there";
pub(crate) const HEARD: &str = ":heard";

/// The outputs that have their start value again when a device goes (DEVICE-43).
const FALLING: [&str; 3] = ["held", "level", "audio"];

/// The options that a swap may change without the host opening the device again (DEVICE-54).
const KEEPS_OPEN: [&str; 3] = [":out", ":in", ":timeout"];

/// What another package brings to a device.
pub(crate) const FALLBACK: [&str; 3] = [":fallback", ":guard", ":arm"];

/// A kind of device.
#[derive(Debug)]
pub(crate) struct Kind {
    pub(crate) name: &'static str,
    /// The options it knows (DEVICE-57).
    pub(crate) options: &'static [&'static str],
    /// Those without which the host cannot open it (DEVICE-58).
    needed: &'static [&'static str],
    /// Those by which the host tells two of them apart (DEVICE-59).
    known_by: &'static [&'static str],
    /// What holds for an option that is not there, beside a `:device`, which is that of the computer.
    left_out: &'static [(&'static str, &'static str)],
    pub(crate) ports: Ports,
}

/// What goes in or out of a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ports {
    /// An output of this name with events, which the kind brings (SRC-03).
    Events(&'static str),
    /// The declaration names its outputs itself, under `:out` (DEVICE-01).
    Outputs,
    /// The declaration names its lamps itself, under `:in` (DEVICE-80).
    Lamps,
}

impl Ports {
    /// The option under which a declaration names its entries, and what such an entry may say.
    pub(crate) fn entries(self) -> Option<(&'static str, &'static [&'static str])> {
        match self {
            Ports::Events(_) => None,
            Ports::Outputs => Some((":out", &[":at", ":init"])),
            Ports::Lamps => Some((":in", &[":at", ":count"])),
        }
    }
}

static KINDS: [Kind; 3] = [
    Kind {
        name: "Pen",
        options: &[":device", ":api", ":filter", ":fit", ":timeout"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[],
        ports: Ports::Events("pen"),
    },
    Kind {
        name: "OscIn",
        options: &[":port", ":out", ":timeout"],
        needed: &[":port"],
        known_by: &[":port"],
        left_out: &[],
        ports: Ports::Outputs,
    },
    Kind {
        name: "DmxOut",
        options: &[":universe", ":protocol", ":address", ":in"],
        needed: &[":universe"],
        known_by: &[":universe", ":address"],
        left_out: &[(":protocol", ":sacn")],
        ports: Ports::Lamps,
    },
];

impl Kind {
    /// The kind of this name, if the engine has it.
    pub(crate) fn of(name: &str) -> Option<&'static Kind> {
        KINDS.iter().find(|kind| kind.name == name)
    }

    /// Whether a program reads something of it: only then there is a `ready?` and an `age` (DEVICE-49).
    pub(crate) fn delivers(&self) -> bool {
        self.ports != Ports::Lamps
    }
}

/// A declaration of a device that is written as one, on the top level.
#[derive(Debug)]
pub(crate) struct Declaration {
    pub(crate) node: usize,
    pub(crate) name: String,
    pub(crate) kind: &'static Kind,
    /// Its options in their order, each with the node behind it.
    pub(crate) options: Vec<(String, usize)>,
    /// The entries it names itself; none where they are missing or one of them is not written as an entry.
    pub(crate) entries: Option<Vec<Entry>>,
    /// The entries whose start value has the type of the entry (DEVICE-17): those with a type that it delivers.
    pub(crate) starts: Vec<usize>,
    /// Its outputs by their names, of two with one name the first (DEVICE-95), each with its number among
    /// those of the program.
    pub(crate) outputs: Vec<(String, usize)>,
    /// The numbers of [`THERE`] and [`HEARD`].
    pub(crate) there: usize,
    pub(crate) heard: usize,
}

impl Declaration {
    /// Whether it says itself of which types its outputs are.
    pub(crate) fn names_its_outputs(&self) -> bool {
        self.kind.ports == Ports::Outputs
    }

    /// What stands behind an option.
    pub(crate) fn option(&self, word: &str) -> Option<usize> {
        let mut options = self.options.iter();
        options.find(|of| of.0 == word).map(|of| of.1)
    }

    pub(crate) fn output(&self, name: &str) -> Option<usize> {
        let mut outputs = self.outputs.iter();
        outputs.find(|of| of.0 == name).map(|of| of.1)
    }

    /// The entry of this name; of two the first (DEVICE-95).
    pub(crate) fn entry(&self, name: &str) -> Option<&Entry> {
        let mut entries = self.entries.iter().flatten();
        entries.find(|entry| entry.word == name)
    }

    /// What it delivers last when it goes (DEVICE-43): its outputs that then have their start value again.
    pub(crate) fn outputs_that_fall(&self) -> Vec<usize> {
        let names = FALLING.iter();
        names.filter_map(|name| self.output(name)).collect()
    }

    /// Whether the model lets go of notes or of what is held there when the device goes (DEVICE-42), by the names
    /// of its outputs alone: no rule says that of a kind that names its outputs itself.
    pub(crate) fn lets_go(&self, tree: &Tree<'_>) -> bool {
        let is_a_state = |held: &Entry| {
            !held.events && (tree.text(held.of) == "Bool" || tree.head(held.of) == Some("List"))
        };
        self.entry("notes").is_some()
            || self
                .entry("held")
                .is_some_and(|held| !is_a_state(held) || self.entry("released").is_some())
    }

    /// Whether the model computes what it delivers last without the types that the start value needs: there `[x]` is
    /// an empty list, and an operation over a collection fails.
    pub(crate) fn falls_without_types(&self, tree: &Tree<'_>) -> bool {
        let entries = FALLING.iter().filter_map(|name| self.entry(name));
        let mut nodes: Vec<usize> = entries.filter_map(|entry| entry.init).collect();
        while let Some(node) = nodes.pop() {
            let is_one = tree.square(node).is_some_and(|items| items.len() == 1);
            if is_one || tree.head(node).and_then(Operation::of).is_some() {
                return true;
            }
            nodes.extend(tree.children(node));
        }
        false
    }

    /// Whether the host can open it (DEVICE-58).
    pub(crate) fn is_set_up(&self) -> bool {
        let mut needed = self.kind.needed.iter();
        needed.all(|word| self.option(word).is_some())
    }

    /// Its options with what the host opens it with: all but those that a swap may change while it stays open
    /// (DEVICE-54). One left out and what holds without it are the same.
    pub(crate) fn opening(&self, tree: &Tree<'_>) -> BTreeMap<String, String> {
        let options = self.options.iter();
        let options = options.map(|(word, node)| (word.clone(), tree.text(*node)));
        let left_out = [(":device", ":default")].iter().chain(self.kind.left_out);
        let left_out = left_out.map(|(word, holds)| (word.to_string(), holds.to_string()));
        let mut opening: BTreeMap<_, _> = left_out.collect();
        opening.extend(options.filter(|(word, _)| !KEEPS_OPEN.contains(&word.as_str())));
        opening
    }

    /// Whether the host must open it again when this declaration takes the place of another one.
    pub(crate) fn is_opened_again(
        &self,
        tree: &Tree<'_>,
        (before, old): (&Declaration, &Tree<'_>),
    ) -> bool {
        self.opening(tree) != before.opening(old)
    }

    /// What the host tells it apart by from the others of its kind; without a `:device` it is that of the
    /// computer (DEVICE-59).
    pub(crate) fn identity(&self, tree: &Tree<'_>) -> Vec<Option<String>> {
        let words = self.kind.known_by.iter();
        let identity = words.map(|&word| {
            let mut options = self.options.iter().rev();
            let written = options.find(|of| of.0 == word).map(|of| tree.text(of.1));
            let left_out = (word == ":device").then(|| ":default".to_string());
            written.or(left_out)
        });
        identity.collect()
    }

    /// How long a message may be old while it is `ok?` (DEVICE-45), in units of time.
    pub(crate) fn timeout(&self, tree: &Tree<'_>) -> Option<i64> {
        self.option(":timeout").map(|node| {
            let text = tree.leaf(node).unwrap_or_default();
            match text.contains('.') {
                true => time::of_float(text.parse().unwrap_or(f32::MAX)),
                false => time::of_int(whole(text)),
            }
        })
    }
}

/// A whole number as it is written, or the nearest one that an `Int` holds.
pub(crate) fn whole(text: &str) -> i32 {
    let far = if text.starts_with('-') {
        i32::MIN
    } else {
        i32::MAX
    };
    text.parse().unwrap_or(far)
}

/// Whether a number without a point stands there.
pub(crate) fn is_whole(tree: &Tree<'_>, node: usize) -> bool {
    let text = tree.leaf(node);
    text.is_some_and(|text| leaf::kind(text) == Leaf::Number && !text.contains('.'))
}

/// The channels of the lamps that an entry stands for (DEVICE-83, DEVICE-86): the first one and how many
/// there are, both as whole numbers of any size are held.
pub(crate) fn channels(tree: &Tree<'_>, entry: &Entry) -> (i32, i32) {
    let number = |node: Option<usize>| {
        let text = node.and_then(|node| tree.leaf(node));
        text.map_or(1, whole)
    };
    let each = if tree.text(entry.of) == "Color" { 3 } else { 1 };
    (number(entry.at), number(entry.count).saturating_mul(each))
}

/// What a program gives something to with `output` or `:to`.
#[derive(Clone, Debug)]
pub(crate) struct Sink {
    /// As the program names it: a name, or the device, a point and the entry (PORT-47).
    pub(crate) name: String,
    pub(crate) shows: Shows,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shows {
    /// A picture (DEVICE-67).
    Picture,
    /// This entry of this one of [`Sources::devices`](crate::source::Sources) shines (DEVICE-82).
    Light { device: usize, entry: usize },
}

impl Outside {
    /// For each device the one of the version before a swap that goes on in it: that of its name and kind
    /// (DEVICE-53).
    pub(crate) fn stay(&self, before: &Outside) -> Vec<Option<usize>> {
        let devices = self.sources.devices.iter();
        let last = devices.map(|of| {
            let mut devices = before.sources.devices.iter();
            let last = devices.position(|last| last.name == of.name)?;
            let is_of_its_kind = before.sources.devices[last].kind.name == of.kind.name;
            is_of_its_kind.then_some(last)
        });
        last.collect()
    }

    /// The entry of a lamp.
    pub(crate) fn lamp(&self, device: usize, entry: usize) -> &Entry {
        let entries = self.sources.devices[device].entries.as_ref();
        &entries.expect("only entries that are written as such are lamps")[entry]
    }
}
