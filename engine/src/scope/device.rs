//! Devices, the outputs for a picture and the lamps (`86-devices`): how their declarations are written, what
//! `ok?`, `ready?` and `age` read, and what the checker finds on that without types.
//!
//! The model is not determined at a declaration that is not written as its chapter says or that does not
//! stand on the top level, and at a `Venue` that names more than its outputs (box `library`); at an option
//! or a word that stands twice or has another thing behind it than the chapter reads ([`SIGNATURES`]); where
//! the entries are missing ([`ENTRIES`]); and at what another package brings ([`FALLBACK`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::RangeInclusive;

use super::definitions::Sort;
use super::defop::Declared;
use super::events::Paths;
use super::timeline::{Reader, TimelineRead};
use super::{Context, Role, Step, Walk};
use crate::calls::LARGE;
use crate::desk::is_of_the_desk;
use crate::device::{
    self, CONTENT, Declaration, ELSEWHERE, HEARD, Kind, NAME, PICTURE, Ports, SAMPLES, Shows, Sink,
    Sounding, THERE,
};
use crate::dmx::Protocol;
use crate::effect::{Goal, SIGNATURES, head_of};
use crate::fallback::{self, Of};
use crate::leaf::{self, Kind as Leaf};
use crate::library::{Head, Input, Vector};
use crate::medium::Look;
use crate::op::Op;
use crate::part;
use crate::port::{Clocks, Entry, Output, Owner};

/// The box of the model at a device that does not say what it delivers or takes.
const ENTRIES: &str = "device-entries";
/// The box of the model at what a device does when something fails.
const FALLBACK: &str = "fallback";
/// The box of the model at sound that an island computes in blocks, and at one that is samples for one island and none
/// for another.
pub(crate) const SOUND_TYPES: &str = "sound-types";
/// The box of the model at whether an output for a picture is there.
const OUTPUT_STATUS: &str = "output-status";

/// The types that one argument of a message fills (DEVICE-08).
const OF_ONE_ARGUMENT: [&str; 4] = ["Float", "Int", "Bool", "String"];
/// The types of the calendar, which one argument fills, too, and which stand in a cell of a table.
pub(super) const CALENDAR: [&str; 3] = ["WallTime", "Date", "TimeOfDay"];
/// The enums of the library.
const ENUMS: [&str; 2] = ["NoteEvent", "Weekday"];
/// The other types with a name of their own, none of which a message fills.
const OTHERS: [&str; 18] = [
    "Keyword",
    "Unit",
    "Id",
    "StrokeId",
    "PenStroke",
    "PenEvent",
    "ShowTime",
    "Duration",
    "Camera",
    "Quat",
    "Pose",
    "Hit",
    "Audio",
    "Stereo",
    "Layout",
    "OscMessage",
    "WriteText",
    "WriteImage",
];

/// A status of a device (DEVICE-44, DEVICE-46, DEVICE-47), or where the timecode is that it follows (TC-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Status {
    Ok,
    Ready,
    Age,
    Position,
}

impl Status {
    fn of(head: &str) -> Status {
        match head {
            "ok?" => Status::Ok,
            "ready?" => Status::Ready,
            "position" => Status::Position,
            _ => Status::Age,
        }
    }
}

impl<'a> Walk<'_, 'a> {
    /// Notes the names of a declaration on the top level before the walk begins: whether the model knows its kind,
    /// and what a `Venue` names beside its outputs.
    pub(super) fn declare(&mut self, top: usize, head: &str) {
        let tree = self.tree;
        let children = tree.children(top);
        let &[_, name, ref rest @ ..] = children else {
            return;
        };
        // The last ones build a value: what they declare no rule says, but nothing that a name reads or sends to.
        let is_known = super::source::is_source(head)
            || matches!(head, "Stored" | "Save" | "Moved" | "Keep")
            || matches!(head, "Some" | "None" | "Ok" | "Err" | "Error");
        if head == "Venue" {
            let is_known = self.name(name).is_some() && self.names_only_outputs(rest);
            return self.declare_as(tree.text(name), is_known);
        }
        let is_of_the_desk = is_of_the_desk(head);
        let is_written =
            head == "Timeline" || is_known && (is_of_the_desk || tree.pairs(rest).is_some());
        let is_known = is_written && (is_of_the_desk || self.name(name).is_some());
        self.declare_as(tree.text(name), is_known);
    }

    /// The same for what a `Venue` names beside its outputs: nobody knows what that is.
    pub(super) fn declare_in_a_venue(&mut self, top: usize) {
        let tree = self.tree;
        for &inner in tree.children(top).get(2..).unwrap_or_default() {
            let head = tree.head(inner).filter(|&head| head != "Output");
            if let Some(&name) = tree.children(inner).get(1)
                && head.is_some_and(is_a_declaration)
            {
                self.declare_as(tree.text(name), false);
            }
        }
    }

    fn declare_as(&mut self, name: String, is_known: bool) {
        let declared = &mut self.out.outside.declared;
        declared.entry(name).or_insert(is_known);
    }

    /// Notes a device on the top level before the walk begins: its outputs and its lamps.
    pub(super) fn device(
        &mut self,
        node: usize,
        kind: &'static Kind,
        name: &str,
        pairs: &[(&str, usize)],
    ) {
        let first = |word: &str| pairs.iter().find(|p| p.0 == word).map(|p| p.1);
        let of_a_file = first(":type").zip(first(":else"));
        let of_a_file = of_a_file.filter(|_| kind.name == "File");
        let file = of_a_file.map(|(of, start)| Entry::of_a_file(node, of, start));
        let entries = match kind.ports.entries() {
            Some((word, words)) => first(word).and_then(|vector| self.entries(vector, words)),
            None => Some(Vec::new()),
        };
        let index = self.out.outside.sources.devices.len();
        let outside = &mut self.out.outside;
        let is_first = outside.sources.device(name).is_none();
        let owner = Owner::Device(index);
        let mut outputs: Vec<(String, usize)> = Vec::new();
        let mut add = |output: Output| {
            outputs.push((output.name.clone(), outside.outputs.len()));
            outside.outputs.push(output);
        };
        if let Ports::Files(port) = kind.ports {
            add(Output {
                events: true,
                ..Output::new(owner, port)
            });
        }
        // Of another `:size` nobody knows what it says.
        let size = device::size_of_the_picture(self.tree, first(":size")).unwrap_or([1, 1]);
        let is_open = first(":channels").is_some_and(|of| self.tree.is_blank(of));
        let channels = first(":channels").and_then(|of| self.tree.leaf(of)?.parse().ok());
        for of in kind.brings() {
            add(Output {
                events: of.events,
                is_mono_or_stereo: is_open && of.is_a_sound(),
                before: of.start(size, channels),
                ..Output::new(owner, of.name)
            });
        }
        let mut named = HashSet::new();
        for (k, entry) in entries.iter().flatten().enumerate() {
            if !named.insert(&entry.word) {
                continue;
            }
            match kind.ports {
                Ports::Lamps if is_first => outside.sinks.push(Sink {
                    name: format!("{name}.{}", entry.word),
                    shows: Shows::Light {
                        device: index,
                        entry: k,
                    },
                    fallback: entry.fallback,
                    rate: None,
                }),
                Ports::Outputs | Ports::Words => add(Output {
                    events: entry.events,
                    is_unread: entry.is_unread,
                    is_of_a_hole: self.tree.is_blank(entry.of),
                    init: entry.init,
                    ..Output::new(owner, &entry.word)
                }),
                _ => {}
            }
        }
        let shows = match kind.ports {
            Ports::Sound => Some(Shows::Sound(index)),
            Ports::Pictures => Some(Shows::Sent(index)),
            ports => ports.takes_messages().then_some(Shows::Messages(index)),
        };
        if let Some(shows) = shows.filter(|_| is_first) {
            outside.sinks.push(Sink {
                name: name.to_string(),
                shows,
                fallback: None,
                rate: None,
            });
        }
        let content = (kind.ports == Ports::Content).then(|| {
            outside.outputs.push(Output::new(owner, CONTENT));
            outside.outputs.len() - 1
        });
        let [there, heard] = [THERE, HEARD].map(|word| {
            outside.outputs.push(Output {
                events: word == HEARD,
                ..Output::new(owner, word)
            });
            outside.outputs.len() - 1
        });
        outside.sources.devices.push(Declaration {
            node,
            name: name.to_string(),
            kind,
            options: pairs.iter().map(|&(w, v)| (w.to_string(), v)).collect(),
            entries,
            starts: Vec::new(),
            outputs,
            there,
            heard,
            content,
            file,
        });
    }

    /// The types of what the kinds of the devices bring.
    pub(super) fn types_of_what_is_brought(&mut self) {
        let mut types = Vec::new();
        for of in &self.out.outside.sources.devices {
            for brought in of.kind.brings() {
                let output = of.output(brought.name);
                let number = |of| self.out.input(of);
                types.push((
                    output.expect("a device has what it brings"),
                    of.type_brought(self.tree, brought.name, number),
                ));
            }
        }
        for (output, of) in types {
            self.out.outside.outputs[output].declared = of;
        }
    }

    /// Notes the outputs for a picture: those that each `Venue` with a name names, without one `main` (DEVICE-72,
    /// DEVICE-73). A device of such a name, which it may not have (ISLAND-15), is not meant by it.
    pub(super) fn pictures(&mut self) {
        let tree = self.tree;
        let mut outputs: Vec<(&str, [Option<usize>; 2])> = Vec::new();
        let mut has_a_venue = false;
        for &top in tree.tops() {
            let children = tree.children(top);
            if tree.head(top) != Some("Venue")
                || !matches!(children, [_, name, ..] if self.name(*name).is_some())
            {
                continue;
            }
            has_a_venue = true;
            let named = children[2..].iter();
            outputs.extend(named.filter_map(|&inner| {
                let (name, pairs) = self.output_of_a_venue(inner)?;
                let said = [":fallback", ":rate"].map(|word| option(&pairs, word));
                Some((name, said))
            }));
        }
        if !has_a_venue {
            outputs.push(("main", [None; 2]));
        }
        for (name, [fallback, rate]) in outputs {
            let sink = Sink {
                name: name.to_string(),
                shows: Shows::Picture,
                fallback,
                rate,
            };
            match self.out.outside.sink(name) {
                Some(place) => self.out.outside.sinks[place] = sink,
                None => self.out.outside.sinks.push(sink),
            }
        }
    }

    /// The name of an `(Output name words…)`, and what it says.
    fn output_of_a_venue(&self, node: usize) -> Option<(&'a str, Vec<(&'a str, usize)>)> {
        match *self.tree.children(node) {
            [_, name, ref rest @ ..] if self.tree.head(node) == Some("Output") => {
                self.name(name).zip(self.tree.pairs(rest))
            }
            _ => None,
        }
    }

    /// Whether what stands in a `Venue` behind its name are outputs, each with nothing but its display, how many pictures
    /// it shows in a second, and what it shows when nothing new comes (DEVICE-72, LAG-22).
    fn names_only_outputs(&self, outputs: &[usize]) -> bool {
        outputs.iter().all(|&output| {
            let output = self.output_of_a_venue(output);
            output.is_some_and(|(_, pairs)| {
                let mut words = pairs.iter().map(|(word, _)| *word);
                words.all(|word| [":display", ":fallback", ":rate"].contains(&word))
            })
        })
    }

    /// Whether an output of a `Venue` says something twice.
    fn says_something_twice(&self, output: usize) -> bool {
        let pairs = self.output_of_a_venue(output).map(|of| of.1);
        let mut said = HashSet::new();
        !pairs.iter().flatten().all(|(word, _)| said.insert(*word))
    }

    /// `(Venue name (Output n :display …) …)` where the walk meets it: of a second one no text says what its
    /// outputs are.
    pub(super) fn venue_form(&mut self, node: usize, children: &[usize]) {
        let name = children.get(1).filter(|&&name| self.name(name).is_some());
        let outputs = children.get(2..).unwrap_or_default();
        let is_first = !self.out.outside.has_a_venue;
        if name.is_none() || !self.names_only_outputs(outputs) {
            return self.hole(node, part::LIBRARY);
        }
        self.out.outside.has_a_venue = true;
        self.out.roles[node] = Role::Source(None);
        self.out.order.push(node);
        let mut named = vec![(node, children[1])];
        if is_first {
            let names = outputs.iter().map(|&o| (o, self.tree.children(o)[1]));
            named.extend(names.clone());
            let of_pictures = names.map(|(output, name)| (output, self.tree.text(name)));
            self.out.outside.of_pictures = of_pictures.collect();
            if outputs.iter().any(|&of| self.says_something_twice(of)) {
                self.open_at(node, SIGNATURES);
            }
        } else {
            self.open_at(node, part::LIBRARY);
        }
        let named = named
            .into_iter()
            .map(|(node, name)| (node, self.tree.text(name)));
        self.out.outside.sources.declared.extend(named);
    }

    /// A declaration of a device where the walk meets it: the start values of its outputs stand on the top level.
    pub(super) fn device_form(&mut self, node: usize, context: Context) {
        let tree = self.tree;
        let devices = &self.out.outside.sources.devices;
        let Some(device) = devices.iter().position(|of| of.node == node) else {
            return self.hole(node, part::LIBRARY);
        };
        let of = &devices[device];
        let starts = of.entries.iter().flatten();
        // DEVICE-08, DEVICE-09: of an entry that no message fills, nobody looks at the type of its start value.
        let unfit = starts
            .clone()
            .filter(|entry| !self.fits_an_entry_of(of, entry));
        let unfit = unfit.filter_map(|entry| entry.init);
        let unfit: Vec<_> = unfit.map(|init| init..self.out.ends[init]).collect();
        let otherwise = of.option(":else").filter(|_| of.kind.has_a_path());
        let starts = starts.filter_map(|entry| entry.init).chain(otherwise);
        let starts: Vec<usize> = starts
            .chain(of.values_of_chains(tree).map(|(_, value)| value))
            .collect();
        let has_faults = self.is_unread(of) || self.says_another_word(of);
        let named = of.kind.ports.entries();
        let vector = named.and_then(|(word, _)| of.option(word));
        let is_missing = named.is_some() && vector.is_none();
        let is_wrong = of.entries.is_none();
        let is_twice = (0..of.options.len()).any(|k| {
            of.options[..k]
                .iter()
                .any(|before| before.0 == of.options[k].0)
        });
        // What another package brings stands at the device or at one of its entries.
        let known = named.map_or(&[][..], |(_, words)| words);
        let is_elsewhere = |word: &str| ELSEWHERE.contains(&word) && !known.contains(&word);
        let entries = vector
            .map_or(&[][..], |vector| tree.children(vector))
            .iter();
        let calls = entries.filter_map(|&item| tree.call_of(item));
        let mut words = calls.flatten();
        let mut options = of.options.iter();
        let has_more = options.any(|(word, _)| ELSEWHERE.contains(&word.as_str()))
            || words.any(|&word| tree.leaf(word).is_some_and(is_elsewhere));
        let name = of.name.clone();
        self.untyped.extend(unfit);
        self.out.outside.sources.declared.push((node, name));
        self.out.roles[node] = Role::Source(None);
        if is_twice || has_faults {
            self.open_at(node, SIGNATURES);
        }
        if has_more {
            self.open_at(node, FALLBACK);
        } else if is_missing {
            self.open_at(node, ENTRIES);
        } else if is_wrong {
            let vector = vector.expect("it is not missing");
            if !self.holds_a_hole(vector) {
                self.found("E-FORM-03", self.line(vector));
            }
        }
        self.steps.push(Step::Leave(node));
        for &start in starts.iter().rev() {
            self.steps.push(Step::Enter(start, context));
        }
    }

    /// Whether something else stands behind an option or a word of an entry than the chapter reads.
    fn is_unread(&self, of: &Declaration) -> bool {
        let tree = self.tree;
        let is_a =
            |node: usize, kind: Leaf| tree.leaf(node).is_some_and(|text| leaf::kind(text) == kind);
        let sends = of.kind.ports == Ports::Pictures;
        let numbers = [":channels", ":timeout", ":freewheel"].into_iter();
        let numbers = numbers.chain(sends.then_some(":fps"));
        let mut numbers = numbers.filter_map(|word| of.option(word));
        let has_one_size = sends || of.kind.brings().iter().any(|of| of.name == PICTURE);
        let name = of.option(NAME).filter(|_| sends);
        numbers.any(|node| !is_a(node, Leaf::Number))
            || name.is_some_and(|name| !is_a(name, Leaf::String))
            || has_one_size && device::size_of_the_picture(tree, of.option(":size")).is_none()
            || of.entries.iter().flatten().any(|entry| {
                let at = entry.at.is_none_or(|at| match of.kind.ports {
                    Ports::Lamps => device::is_whole(tree, at),
                    _ => is_a(at, Leaf::String),
                });
                let count = entry.count.is_none_or(|count| {
                    device::is_whole(tree, count) && device::whole(tree.text(count).as_str()) > 0
                });
                !at || !count || entry.options.unknown
            })
    }

    /// `(ok? g)`, `(ready? g)`, `(age g)` or `(position g)`.
    pub(super) fn status_form(&mut self, node: usize, head: &str, children: &[usize]) {
        let status = Status::of(head);
        let name = match *children {
            [_, name] => self.target_name(name),
            _ => None,
        };
        self.out.order.push(node);
        let Some(name) = name else {
            self.open_at(node, SIGNATURES);
            self.out.roles[node] = Role::Status { of: None, status };
            return;
        };
        let outside = &self.out.outside;
        let devices = &outside.sources.devices;
        let device = devices.iter().position(|of| of.name == name);
        let shows_a_picture = outside
            .sink(name)
            .is_some_and(|sink| outside.sinks[sink].shows == Shows::Picture); // NDI-09: that of an `NdiOut` is known.
        let is_known = outside.declared.get(name).copied();
        self.out.roles[node] = Role::Status { of: device, status };
        // DEVICE-49, TC-10.
        let is_wrong = match device {
            Some(device) if status == Status::Position => !devices[device].kind.ports.has_a_place(),
            Some(device) => status != Status::Ok && !devices[device].kind.delivers(),
            None => {
                let is_an_output = status == Status::Ok && shows_a_picture;
                let may_come = is_known.is_none() && status == Status::Ok && self.lacks_an_output();
                is_known.unwrap_or(true)
                    && !self.may_be_brought(children[1])
                    && !is_an_output
                    && !may_come
            }
        };
        if status == Status::Ok && shows_a_picture {
            self.open_at(node, OUTPUT_STATUS);
        } else if device.is_none() && is_known == Some(false) {
            // The model fails at the name of a `Venue`.
            self.open_at(node, part::FAULT);
        }
        if is_wrong {
            self.found("E-GERAET-03", self.line(node));
        }
    }

    /// A name, or a path that begins with one: what stands there where something of a device or its place is meant.
    pub(super) fn target_name(&self, node: usize) -> Option<&'a str> {
        self.leaf(node).filter(|text| match leaf::kind(text) {
            Leaf::Name => true,
            Leaf::FieldPath => super::name_before(text).is_some(),
            _ => false,
        })
    }

    /// What only the whole program shows of the devices.
    pub(super) fn devices(&mut self) {
        let tree = self.tree;
        let devices = std::mem::take(&mut self.out.outside.sources.devices);
        let mut found = self.twice_opened(&devices);
        for of in &devices {
            for (word, value) in &of.options {
                // DEVICE-57.
                let word = word.as_str();
                if !of.kind.options.contains(&word) && !ELSEWHERE.contains(&word) {
                    // The word is the leaf before what stands behind it.
                    found.push(("E-GERAET-01", value - 1));
                }
            }
            if !of.is_set_up() {
                // DEVICE-58.
                found.push(("W-HINWEIS-23", of.node));
            }
            // DEVICE-22.
            let has_channels = of.kind.options.contains(&":channels");
            let channels = of.channels(tree).filter(|_| has_channels);
            if channels.is_some_and(|channels| ![1.0, 2.0].contains(&channels)) {
                found.push(("E-GERAET-02", of.node));
            }
            // LIGHT-07.
            let protocol = of.option(":protocol").filter(|_| of.kind.name == "DmxOut");
            let is_one = |node: usize| matches!(tree.leaf(node), Some("_" | ":sacn" | ":art-net"));
            found.extend(
                protocol
                    .filter(|&node| !is_one(node))
                    .map(|node| ("E-GERAET-02", node)),
            );
            let not_there = [
                self.no_universe(of),
                self.no_port(of),
                self.no_channel(of),
                self.no_picture(of),
                self.no_rate(of),
            ];
            found.extend(
                not_there
                    .into_iter()
                    .flatten()
                    .map(|node| ("E-GERAET-02", node)),
            );
            self.no_timecode(of, &mut found);
            self.entries_of_a_device(of, &mut found);
        }
        if self.files(&devices, &mut found) {
            self.unstated(part::FAULT);
        }
        self.out.outside.sources.devices = devices;
        self.fallbacks_of_pictures(&mut found);
        self.two_writers(&mut found);
        for (code, node) in found {
            self.found(code, self.line(node));
        }
    }

    /// LIGHT-08: what stands behind `:universe` where its protocol has no such one. What a wrong word or a hole behind
    /// `:protocol` counts from, nobody knows.
    fn no_universe(&self, of: &Declaration) -> Option<usize> {
        let written = of
            .option(":universe")
            .filter(|_| of.kind.name == "DmxOut")?;
        let protocol = match of.option(":protocol").map(|word| self.leaf(word)) {
            None | Some(Some(":sacn")) => Protocol::Sacn,
            Some(Some(":art-net")) => Protocol::ArtNet,
            Some(_) => return None,
        };
        self.is_no_number_of(written, protocol.universes())
    }

    /// PLUG-03: the same behind `:port`, of the ports of a network.
    fn no_port(&self, of: &Declaration) -> Option<usize> {
        let has_a_port = of.kind.options.contains(&":port");
        let written = of.option(":port").filter(|_| has_a_port)?;
        self.is_no_number_of(written, 1..=u16::MAX)
    }

    /// TC-11 to TC-14: what stands behind an option of a `Timecode` and is none.
    fn no_timecode(&self, of: &Declaration, found: &mut Vec<(&'static str, usize)>) {
        if !of.kind.ports.has_a_place() {
            return;
        }
        let tree = self.tree;
        let written = |word| of.option(word).filter(|&node| !tree.is_blank(node));
        let source = written(":source");
        found.extend(
            source
                .filter(|&node| !matches!(tree.leaf(node), Some(":ltc" | ":mtc")))
                .map(|node| ("E-GERAET-02", node)),
        );
        if let Some(channel) = written(":channel") {
            let is_one = device::is_whole(tree, channel) && device::whole(&tree.text(channel)) > 0;
            if !is_one {
                found.push(("E-GERAET-02", channel));
            }
            if of.says(tree, ":source", ":mtc") {
                found.push(("E-GERAET-01", channel));
            }
        }
        let is_below_zero = |node: &usize| {
            let text = tree.leaf(*node).unwrap_or_default();
            leaf::kind(text) == Leaf::Number && text.parse().is_ok_and(|number: f64| number < 0.0)
        };
        let freewheel = written(":freewheel").filter(is_below_zero);
        found.extend(freewheel.map(|node| ("E-GERAET-02", node)));
    }

    /// PLUG-18: the same behind `:channel`, of the channels of MIDI alone (ADR-0202).
    fn no_channel(&self, of: &Declaration) -> Option<usize> {
        let has_channels = of.kind.options.contains(&":channel") && !of.kind.ports.has_a_place();
        let written = of.option(":channel").filter(|_| has_channels)?;
        self.is_no_number_of(written, 1..=16)
    }

    fn is_no_number_of(&self, written: usize, there: RangeInclusive<u16>) -> Option<usize> {
        let is_there = device::is_whole(self.tree, written) && {
            let number = device::whole(self.tree.text(written).as_str());
            u16::try_from(number).is_ok_and(|number| there.contains(&number))
        };
        (!is_there && !self.tree.is_blank(written)).then_some(written)
    }

    /// NDI-12: what stands behind the `:fps` of an `NdiOut` where no picture would go out.
    fn no_rate(&self, of: &Declaration) -> Option<usize> {
        let sends = of.kind.ports == Ports::Pictures;
        let written = of.option(":fps").filter(|_| sends)?;
        let text = self.tree.leaf(written)?;
        let is_above = text.contains(|digit| matches!(digit, '1'..='9')) && !text.starts_with('-');
        (leaf::kind(text) == Leaf::Number && !is_above).then_some(written)
    }

    /// PLUG-08: what stands behind the `:output` of a `Touch` and is no picture of the program that a screen shows (NDI-19).
    fn no_picture(&self, of: &Declaration) -> Option<usize> {
        let written = of.option(":output").filter(|_| of.kind.name == "Touch")?;
        if self.tree.is_blank(written) {
            return None;
        }
        let outside = &self.out.outside;
        let sink = self.leaf(written).and_then(|name| outside.sink(name));
        let is_wrong = match sink {
            Some(sink) => outside.sinks[sink].shows != Shows::Picture,
            // A hole in a `Venue` may still become it.
            None => self.name(written).is_none() || !self.lacks_an_output(),
        };
        is_wrong.then_some(written)
    }

    /// DEVICE-59: two that the host opens as one.
    fn twice_opened(&self, devices: &[Declaration]) -> Vec<(&'static str, usize)> {
        let mut same: HashMap<_, Vec<usize>> = HashMap::new();
        let told_apart = devices.iter().filter(|of| !of.kind.has_a_path());
        for of in told_apart.filter(|of| of.is_set_up()) {
            let identity = (of.kind.name, of.identity(self.tree));
            same.entry(identity).or_default().push(of.node);
        }
        let same = same.into_values().filter(|nodes| nodes.len() > 1);
        same.flatten().map(|node| ("E-GERAET-04", node)).collect()
    }

    /// Whether what stands behind `:fallback` is no chain (FALLBACK-12).
    fn is_no_chain(&self, written: usize, of: Of) -> bool {
        fallback::chain(self.tree, written, of).is_none() && !self.holds_a_hole(written)
    }

    /// The same at the outputs that each `Venue` names, also one of which nobody knows all that it says.
    fn fallbacks_of_pictures(&self, found: &mut Vec<(&'static str, usize)>) {
        let tree = self.tree;
        let venues = tree
            .tops()
            .iter()
            .filter(|&&top| tree.head(top) == Some("Venue"));
        for outputs in venues.filter_map(|&venue| match tree.children(venue) {
            [_, name, outputs @ ..] => self.name(*name).map(|_| outputs),
            _ => None,
        }) {
            let said = outputs
                .iter()
                .filter_map(|&output| self.output_of_a_venue(output));
            let written = said.filter_map(|(_, pairs)| option(&pairs, ":fallback"));
            let wrong = written.filter(|&written| self.is_no_chain(written, Of::Picture));
            found.extend(wrong.map(|written| ("E-GERAET-02", written)));
        }
    }

    fn entries_of_a_device(&self, of: &Declaration, found: &mut Vec<(&'static str, usize)>) {
        let tree = self.tree;
        let entries = of.entries.as_deref().unwrap_or_default();
        let mut names = HashSet::new();
        for entry in entries {
            // DEVICE-95.
            if !names.insert(entry.word.as_str()) {
                found.push(("E-NAME-02", entry.node));
            }
        }
        if of.kind.ports == Ports::Lamps {
            let has_channels = !self.is_unread(of);
            let mut taken = Vec::new();
            for entry in entries {
                // DEVICE-80, DEVICE-82.
                if entry.at.is_none() {
                    found.push(("E-GERAET-02", entry.node));
                }
                if !device::is_a_lamp(tree, entry) && !self.holds_a_hole(entry.of) {
                    found.push(("E-GERAET-02", entry.node));
                }
                if entry.at.is_none() || !has_channels {
                    continue;
                }
                // DEVICE-89.
                let (first, count) = device::channels(tree, entry);
                let last = first.saturating_add(count - 1);
                let is_taken = taken.iter().any(|&(a, b)| first <= b && a <= last);
                if is_taken || first < 1 || last > 512 {
                    found.push(("E-GERAET-02", entry.node));
                }
                taken.push((first, last));
            }
            let written = entries.iter().filter_map(|entry| entry.fallback);
            let wrong = written.filter(|&written| self.is_no_chain(written, Of::Lamp));
            found.extend(wrong.map(|written| ("E-GERAET-02", written)));
            // FALLBACK-11.
            let mut values = of.values_of_chains(tree).map(|(_, value)| value).peekable();
            if values.peek().is_some() {
                let reading = self.reading_or_acting();
                let bound = values.filter(|&value| self.is_bound_outside(value, &reading));
                found.extend(bound.map(|value| ("E-FREI-01", value)));
            }
            return;
        }
        let reading = self.reading_or_acting();
        for entry in entries {
            // DEVICE-08, DEVICE-09, DEVICE-10.
            if !self.fits_an_entry_of(of, entry) && !self.holds_a_hole(entry.of) {
                found.push(("E-GERAET-02", entry.node));
            }
            if of.kind.ports != Ports::Words
                && self.has_a_list_before_a_field(entry.of, &mut Vec::new())
            {
                found.push(("E-GERAET-02", entry.node));
            }
            // DEVICE-17.
            if let Some(init) = entry
                .init
                .filter(|&init| self.is_bound_outside(init, &reading))
            {
                found.push(("E-FREI-01", init));
            }
        }
    }

    /// Whether what this device hears may have the type of the entry.
    fn fits_an_entry_of(&self, device: &Declaration, entry: &Entry) -> bool {
        match device.kind.ports {
            Ports::Words => self.is_a_word(entry),
            _ => self.fits_an_entry(entry),
        }
    }

    /// Whether a word of a line may have the type of an entry of a `Serial` (DEVICE-09).
    fn is_a_word(&self, entry: &Entry) -> bool {
        let mut names = OF_ONE_ARGUMENT.iter().chain(&CALENDAR);
        self.leaf(entry.of)
            .is_some_and(|name| names.any(|of| *of == name))
    }

    /// Whether a message may have the type of an entry of an `OscIn` (DEVICE-08); so also where nobody knows it.
    pub(super) fn fits_an_entry(&self, entry: &Entry) -> bool {
        let of = entry.of;
        if !entry.events {
            return self.fits_a_message(of, true, &mut Vec::new());
        }
        match self.leaf(of) {
            Some("Unit") => true,
            Some(name) if self.payloads(name).is_some() => {
                let payloads = self.payloads(name).unwrap_or_default();
                payloads
                    .iter()
                    .all(|&of| self.fits_a_message(of, true, &mut Vec::new()))
            }
            Some(name) if !self.definitions.types.contains_key(name) && ENUMS.contains(&name) => {
                true
            }
            _ => self.fits_a_message(of, true, &mut Vec::new()),
        }
    }

    /// What stands in a type that is made of others, such as `(List Float)`. A bracket that begins with no word is
    /// none of a kind that anyone knows.
    fn made_of(&self, of: usize) -> Option<&[usize]> {
        let call = self.tree.call_of(of)?;
        self.leaf(call[0]).map(|_| call)
    }

    /// Whether a message fills this type: one value, a vector, a colour, a record of such fields or a list of
    /// one of these, where a list may stand.
    fn fits_a_message(&self, of: usize, lists: bool, inside: &mut Vec<&'a str>) -> bool {
        if let Some(&[head, one]) = self.made_of(of)
            && self.leaf(head) == Some("List")
        {
            return lists && self.fits_a_message(one, false, inside);
        }
        let Some(name) = self.leaf(of) else {
            return self.made_of(of).is_none();
        };
        if let Some(fields) = self.fields_of(name) {
            if inside.contains(&name) {
                return true;
            }
            inside.push(name);
            let all = fields
                .iter()
                .all(|&field| self.fits_a_message(field, true, inside));
            inside.pop();
            return all;
        }
        let mut of_one = OF_ONE_ARGUMENT.iter().chain(&CALENDAR);
        let is_a_record = Input::record(name).is_some_and(|of| of != Input::PenStroke);
        if of_one.any(|one| *one == name) || is_a_record {
            return true;
        }
        let is_an_enum = self.definitions.types.contains_key(name) || ENUMS.contains(&name);
        !is_an_enum && !OTHERS.contains(&name)
    }

    /// Whether a list stands before another field in the record that this type is or holds (DEVICE-10).
    fn has_a_list_before_a_field(&self, of: usize, inside: &mut Vec<&'a str>) -> bool {
        if let Some(call) = self.made_of(of) {
            return self.has_a_list_before_a_field(call[call.len() - 1], inside);
        }
        // The curve of a stroke stands before its width (SRC-04), and a type that is made of another counts as a list.
        let is_a_stroke = |name| {
            let is_own = self.definitions.types.contains_key(name);
            Input::record(name) == Some(Input::PenStroke) && !is_own
        };
        if self.leaf(of).is_some_and(is_a_stroke) {
            return true;
        }
        let Some((name, fields)) = self.fields_beside(of, inside) else {
            return false;
        };
        let Some((_, before)) = fields.split_last() else {
            return false;
        };
        if before
            .iter()
            .any(|&field| self.ends_in_a_list(field, &mut Vec::new()))
        {
            return true;
        }
        inside.push(name);
        let held = fields
            .iter()
            .any(|&field| self.has_a_list_before_a_field(field, inside));
        inside.pop();
        held
    }

    /// Whether a list stands last in this type.
    fn ends_in_a_list(&self, of: usize, inside: &mut Vec<&'a str>) -> bool {
        if self.made_of(of).is_some() {
            return true;
        }
        let Some((name, fields)) = self.fields_beside(of, inside) else {
            return false;
        };
        inside.push(name);
        fields
            .last()
            .is_some_and(|&last| self.ends_in_a_list(last, inside))
    }

    /// The fields of the record of this name, unless it is one of these.
    fn fields_beside(&self, of: usize, inside: &[&str]) -> Option<(&'a str, Vec<usize>)> {
        let name = self.leaf(of).filter(|name| !inside.contains(name))?;
        Some((name, self.fields_of(name)?))
    }

    /// The types of the fields of a record of the program, as they are written.
    fn fields_of(&self, name: &str) -> Option<Vec<usize>> {
        self.first_of(name, Sort::Record, |node| {
            let written = self.tree.record_parts(self.tree.children(node))?;
            Some(written.parts.iter().map(|(_, of)| of[0]).collect())
        })
    }

    /// The types in the payloads of the cases of an enum of the program, as they are written, in any order.
    fn payloads(&self, name: &str) -> Option<Vec<usize>> {
        self.first_of(name, Sort::Enum, |node| {
            let written = self.tree.enum_parts(self.tree.children(node))?;
            let last = self.last_of_each_name(&written);
            let parts = last.values().flat_map(|&case| &written.parts[case].1);
            Some(parts.map(|&part| self.payload_part(part)).collect())
        })
    }

    /// The types of what a program reads or gives (PORT-17): only there the checker reads them.
    pub(super) fn types_at_devices(&mut self) {
        let outside = &self.out.outside;
        let read: HashSet<usize> = outside
            .reads
            .iter()
            .filter_map(|read| read.output)
            .collect();
        let mut given = HashSet::new();
        for role in &self.out.roles {
            if let Role::Send {
                goal: Goal::Shown(sink),
                ..
            } = role
            {
                given.insert(*sink);
            }
        }
        for island in &outside.islands {
            let to = island.outputs.iter().filter_map(|entry| entry.to);
            given.extend(to.filter_map(|to| outside.sink(&self.tree.text(to))));
        }
        let given: HashSet<(usize, usize)> = given
            .into_iter()
            .filter_map(|sink| match outside.sinks[sink].shows {
                Shows::Light { device, entry } => Some((device, entry)),
                Shows::Picture | Shows::Sent(_) | Shows::Sound(_) | Shows::Messages(_) => None,
            })
            .collect();
        let mut devices = std::mem::take(&mut self.out.outside.sources.devices);
        for (index, of) in devices.iter_mut().enumerate() {
            let outputs = of.outputs.clone();
            let entries = of.entries.iter().flatten();
            let fits: Vec<bool> = entries
                .map(|entry| of.kind.ports != Ports::Lamps && self.fits_an_entry_of(of, entry))
                .collect();
            let mut named = HashSet::new();
            for (k, entry) in of.entries.iter_mut().flatten().enumerate() {
                // Of two of one name the first has it (E-NAME-02).
                let is_first = named.insert(entry.word.clone());
                let mut outputs = outputs.iter().filter(|_| is_first);
                let output = outputs.find(|output| output.0 == entry.word);
                let is_read = output.is_some_and(|output| read.contains(&output.1));
                let has_a_start = fits[k] && entry.init.is_some();
                if has_a_start {
                    of.starts.push(k);
                }
                // What a lamp falls back to has its type (FALLBACK-11).
                let falls_back = entry.fallback.is_some() && device::is_a_lamp(self.tree, entry);
                let is_given = given.contains(&(index, k)) || falls_back;
                let is_used = is_read || has_a_start || is_given;
                // What the device delivers there has the type, too.
                let declared = match (is_used, fits[k]) {
                    (true, _) => Some(self.type_of_a_port(entry)),
                    (false, true) => self.type_of_an_idle_port(entry),
                    // It has a finding, or is a lamp that nobody lights.
                    (false, false) => None,
                };
                let Some(declared) = declared else {
                    continue;
                };
                entry.declared = declared;
                if let Some(output) = output {
                    let output = &mut self.out.outside.outputs[output.1];
                    output
                        .declared
                        .get_or_insert_with(|| entry.declared.clone());
                }
            }
            for hidden in [of.there, of.heard] {
                self.out.outside.outputs[hidden].declared = Some(Declared::Bool);
            }
            self.type_of_a_file(of);
        }
        self.out.outside.sources.devices = devices;
    }

    /// PORT-46: two islands that give something to one output for a picture, sound or light, themselves, in an operator
    /// that they call or with `:to`; a finding at each of the second one.
    fn two_writers(&mut self, found: &mut Vec<(&'static str, usize)>) {
        let tree = self.tree;
        let outside = &self.out.outside;
        let outputs: Vec<(usize, usize)> = self
            .out
            .roles
            .iter()
            .enumerate()
            .filter_map(|(node, role)| match role {
                Role::Send {
                    goal: Goal::Shown(sink),
                    ..
                } if outside.sinks[*sink].shows.is_an_output() => Some((node, *sink)),
                _ => None,
            })
            .collect();
        let mut units: Vec<(usize, Vec<usize>)> = Vec::new();
        let main = self.out.main(tree);
        if let Some(&first) = main.first() {
            units.push((first, main));
        }
        let islands = outside.islands.iter();
        units.extend(islands.map(|island| (island.node, island.body.clone())));
        units.sort_by_key(|unit| unit.0);
        // Where the type of a sound depends on the clock of the island (DEVICE-76, FILE-19).
        let voices = self.out.roles.iter().enumerate();
        let voices = voices.filter(|(_, role)| {
            matches!(
                role,
                Role::Silence
                    | Role::Operator(Op::Library(Head::Pan))
                    | Role::Look {
                        look: Look::Audio,
                        ..
                    }
                    | Role::Reads(TimelineRead {
                        by: Reader::Audio,
                        ..
                    })
            )
        });
        let voices: Vec<usize> = voices.map(|(node, _)| node).collect();
        let microphones = self.reads_of_samples();
        let mut sounds = Vec::new();
        let mut clocks: HashMap<usize, Clocks> = HashMap::new();
        let (mut misheard, mut unclear) = (Vec::new(), None);
        let mut paths = Paths::new(&self.out);
        let mut writers: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
        for (unit, (first, body)) in units.iter().enumerate() {
            let island = outside.islands.iter().find(|island| island.node == *first);
            let has_blocks = island.is_some_and(|island| island.blocks);
            let has_samples = has_blocks || island.is_some_and(|island| island.samples);
            if !(outputs.is_empty() && microphones.is_empty() && voices.is_empty()) {
                let reached = paths.reached(body);
                // An `:init` in its head belongs to the island, too, and not to whoever reads the port (FILE-21).
                let heads = island.into_iter();
                let heads = heads.flat_map(|of| of.inputs.iter().chain(&of.outputs));
                let starts: Vec<usize> = heads.filter_map(|entry| entry.init).collect();
                let in_a_start = (!starts.is_empty()).then(|| paths.reached(&starts));
                let comes_to =
                    |node: usize| reached[node] || in_a_start.as_ref().is_some_and(|of| of[node]);
                let here = |&&node: &&usize| {
                    comes_to(node)
                        || island.is_some_and(|of| of.inputs.iter().any(|entry| entry.node == node))
                };
                for &node in microphones.iter().filter(here) {
                    if !has_samples {
                        misheard.push(node);
                    } else if has_blocks {
                        unclear.get_or_insert(node);
                    }
                }
                for &(node, sink) in outputs.iter().filter(|output| reached[output.0]) {
                    writers.entry(sink).or_default().push((unit, node));
                }
                for &voice in voices.iter().filter(|&&node| comes_to(node)) {
                    let of = clocks.entry(voice).or_default();
                    of.whole |= !has_samples;
                    of.samples |= has_samples && !has_blocks;
                    of.blocks |= has_blocks;
                }
            }
            for entry in island.map_or(&[][..], |island| &island.outputs) {
                let sink = entry.to.and_then(|to| outside.sink(&tree.text(to)));
                let sink = sink.filter(|&sink| outside.sinks[sink].shows.is_an_output());
                if let Some(sink) = sink {
                    writers.entry(sink).or_default().push((unit, entry.node));
                }
            }
        }
        for (sink, given) in writers {
            if matches!(outside.sinks[sink].shows, Shows::Sound(_)) {
                for &(unit, node) in &given {
                    let mut islands = outside.islands.iter();
                    let place = islands.position(|island| island.node == units[unit].0);
                    let island = place.map(|place| &outside.islands[place]);
                    sounds.push(Sounding {
                        node,
                        sink,
                        by: place.map_or(Owner::Main, Owner::Island),
                        is_whole: !island.is_some_and(|island| island.samples || island.blocks),
                        is_a_block: island.is_some_and(|island| island.blocks),
                    });
                }
            }
            let first = given.iter().min_by_key(|(_, node)| self.line(*node));
            let first = first.expect("one gives something").0;
            let others = given.iter().filter(|of| of.0 != first);
            found.extend(others.map(|of| ("E-PORT-01", of.1)));
        }
        if paths.is_large() {
            self.unstated(LARGE);
        }
        let blocks = sounds.iter().filter(|of| of.is_a_block).map(|of| of.node);
        let blocks: Vec<usize> = blocks.collect();
        let unclear = unclear.filter(|_| blocks.is_empty());
        for node in blocks.into_iter().chain(unclear) {
            self.open_at(node, SOUND_TYPES);
        }
        self.out.outside.sounds = sounds;
        self.out.outside.misheard = misheard;
        self.out.outside.clocks = clocks;
    }

    /// The places that read the samples of a microphone (DEVICE-20): each `port` and each input of an island.
    fn reads_of_samples(&self) -> Vec<usize> {
        let (tree, outside) = (self.tree, &self.out.outside);
        let are_samples = |source: &str, port: &str| {
            let mut devices = outside.sources.devices.iter();
            port == SAMPLES && devices.any(|of| of.name == source && of.brings(SAMPLES).is_some())
        };
        let reads = outside.reads.iter().filter(|read| !read.is_input);
        let ports = reads.filter_map(|read| {
            let &[_, source, port, ..] = tree.call_of(read.node)? else {
                return None;
            };
            are_samples(self.leaf(source)?, self.leaf(port)?).then_some(read.node)
        });
        let inputs = outside.islands.iter().flat_map(|island| &island.inputs);
        let inputs = inputs.filter_map(|entry| {
            let source = self.leaf(entry.from?)?;
            are_samples(source, &entry.word).then_some(entry.node)
        });
        ports.chain(inputs).collect()
    }
}

/// Whether the head of a call is that of a declaration (TICK-05), also behind the prefix of a module.
pub(super) fn is_a_declaration(head: &str) -> bool {
    let own = head.rsplit('/').next().unwrap_or(head);
    leaf::begins_with_a_capital(own)
}

/// Whether the library gives this name a type that is no record and no enum, beside those of the calendar.
pub(super) fn is_a_type_of_the_library(name: &str) -> bool {
    OTHERS.contains(&name) || Vector::named(name).is_some()
}

/// What stands behind the first word of this name.
fn option(pairs: &[(&str, usize)], word: &str) -> Option<usize> {
    let mut pairs = pairs.iter();
    pairs.find(|pair| pair.0 == word).map(|pair| pair.1)
}

/// Whether the node is an `output`, whether or not it gives something to an output.
pub(crate) fn is_an_output(tree: &crate::read::Tree<'_>, node: usize, role: &Role) -> bool {
    matches!(role, Role::Send { .. }) && head_of(tree, node) == Some("output")
}
