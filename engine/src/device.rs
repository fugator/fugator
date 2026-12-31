//! The kinds of device that a program declares (`86-devices`) and the kinds of file that it reads and writes
//! (`87-files`), what a declaration says, and what the program gives something to beside the outputs of its
//! islands (PORT-45, PORT-47): the outputs for a picture and for sound, the lamps, and what takes messages.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::Value;
use crate::compute::Side;
use crate::fallback::{self, Of, Shown};
use crate::leaf::string_of;
use crate::leaf::{self, Kind as Leaf};
use crate::library::{Input, Vector};
use crate::port::{Entry, Outside, Owner};
use crate::read::Tree;
use crate::scope::{Declared, Dimensions, Role, Scoped};
use crate::time;
use crate::timecode;

/// The outputs of a device that no program reads by name, as it holds no colon: whether it is there
/// (DEVICE-51), that it delivered something, with whether that was an event (DEVICE-46), and what stands in the
/// file of a source.
pub(crate) const THERE: &str = ":there";
pub(crate) const HEARD: &str = ":heard";
pub(crate) const CONTENT: &str = ":content";

/// The outputs that have their start value again when a device goes (DEVICE-43, TRACK-11).
const FALLING: [&str; 4] = [HELD, "level", SAMPLES, "bodies"];

/// What is held at a device, and what it delivers for each of it that it lets go (DEVICE-42).
pub(crate) const HELD: &str = "held";
pub(crate) const RELEASED: &str = "released";
/// The output that brings the notes of an instrument, of which it lets go, too (DEVICE-42).
pub(crate) const NOTES: &str = "notes";
/// The output of a microphone that brings its samples (DEVICE-20).
pub(crate) const SAMPLES: &str = "audio";
/// The output of a camera or an `NdiIn` that brings its picture (DEVICE-34, NDI-01).
pub(crate) const PICTURE: &str = "image";
/// The output of a `Timecode` that says where it is (TC-01).
pub(crate) const CLOCK: &str = "clock";
/// How large that is where the declaration does not say it (DEVICE-35).
pub(crate) const OF_A_PICTURE: [u32; 2] = [1920, 1080];

/// The box of the model at the picture of a camera that is not as large as `:size` says (DEVICE-36): from which texels its
/// own come, and what it shows after a swap that changes its size.
pub(crate) const CAMERA_FILL: &str = "camera-fill";

/// The kind that sends its pictures to other programs, and the option behind which stands how those see it (NDI-10).
pub(crate) const NDI_OUT: &str = "NdiOut";
pub(crate) const NAME: &str = ":name";

/// The options that a swap may change without the host opening the device again (DEVICE-54).
const KEEPS_OPEN: [&str; 3] = [":out", ":in", ":timeout"];

/// The options behind which a path stands (FILE-73).
pub(crate) const PATHS: [&str; 2] = [":file", ":folder"];

/// What another package brings to a device or to one of its entries; the entries of a `DmxOut` know the first
/// (FALLBACK-01).
pub(crate) const ELSEWHERE: [&str; 3] = [":fallback", ":guard", ":arm"];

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

/// An output that a kind of device brings.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Brought {
    pub(crate) name: &'static str,
    carries: Carries,
    pub(crate) events: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Carries {
    /// The points of a pen, of which no text says how they stand in a script (SRC-03).
    Strokes,
    Unit,
    Bool,
    Level,
    /// The samples of a microphone: of one channel each is a `Float` (DEVICE-20).
    Samples,
    Picture,
    String,
    Strings,
    /// A value of the module `input`.
    One(Input),
    /// Where a timecode is (TC-01).
    Reading,
    /// A list of them.
    Each(Input),
}

const fn events(name: &'static str, carries: Carries) -> Brought {
    Brought {
        name,
        carries,
        events: true,
    }
}

const fn values(name: &'static str, carries: Carries) -> Brought {
    Brought {
        name,
        carries,
        events: false,
    }
}

impl Brought {
    /// Whether a pen delivers there what it wrote.
    pub(crate) fn is_of_a_pen(&self) -> bool {
        self.carries == Carries::Strokes
    }

    /// Whether it is a sound, with the channels that the device names.
    pub(crate) fn is_a_sound(&self) -> bool {
        self.carries == Carries::Samples
    }

    /// The type of its values, at a device with these options; none where the engine does not know it. `number` says
    /// which one a type of the module `input` is.
    pub(crate) fn declared(
        &self,
        channels: Option<f64>,
        number: impl Fn(Input) -> usize,
    ) -> Option<Declared> {
        let named = |of: Input| Declared::Named(number(of));
        Some(match self.carries {
            Carries::Strokes => return None,
            Carries::Unit => Declared::Unit,
            Carries::Bool => Declared::Bool,
            // DEVICE-20.
            Carries::Samples if channels == Some(2.0) => Declared::Vector(Vector::STEREO),
            Carries::Level | Carries::Samples => Declared::Float,
            Carries::Picture => {
                Declared::Raster(Dimensions::Two, Arc::new(Declared::Vector(Vector::COLOR)))
            }
            Carries::String => Declared::String,
            Carries::Strings => Declared::List(Arc::new(Declared::String)),
            Carries::One(of) => named(of),
            Carries::Reading => named(Input::ClockReading),
            Carries::Each(of) => Declared::List(Arc::new(named(of))),
        })
    }

    /// What holds there before the first message (DEVICE-37), at a device with a picture of this size and so many
    /// channels; none at events.
    pub(crate) fn start(&self, size: [u32; 2], channels: Option<f64>) -> Option<Before> {
        let start = match self.carries {
            Carries::Picture => return Some(Before::NoPicture(size)),
            Carries::Bool => Value::Bool(false),
            Carries::Samples if channels == Some(2.0) => {
                Vector::STEREO.value(vec![Value::Float(0.0); 2])
            }
            Carries::Level | Carries::Samples => Value::Float(0.0),
            // TC-08.
            Carries::Reading => timecode::reading(timecode::BEFORE_THE_SHOW, 0.0),
            Carries::Strings | Carries::Each(_) => Value::List(Vec::new()),
            Carries::Strokes | Carries::Unit | Carries::String | Carries::One(_) => return None,
        };
        (!self.events).then_some(Before::Value(start))
    }
}

/// What holds at an output of a device before the first message.
#[derive(Clone, Debug)]
pub(crate) enum Before {
    Value(Value),
    /// A transparent picture of this size.
    NoPicture([u32; 2]),
}

/// How large the picture of a camera or an `NdiIn` with these options is, and that of an `NdiOut` (DEVICE-35, NDI-02, NDI-11);
/// none where no width and height stand there.
pub(crate) fn size_of_the_picture(tree: &Tree<'_>, written: Option<usize>) -> Option<[u32; 2]> {
    let Some(written) = written else {
        return Some(OF_A_PICTURE);
    };
    in_digits(tree, tree.square(written)?)
}

/// Width and height, where both stand there in digits and neither is zero.
fn in_digits(tree: &Tree<'_>, sides: &[usize]) -> Option<[u32; 2]> {
    let side = |node: usize| {
        let text = tree.leaf(node)?;
        let is_a_number = text.bytes().all(|digit| digit.is_ascii_digit());
        // No raster is as large as one that does not fit.
        let side = is_a_number.then(|| text.parse().unwrap_or(u32::MAX))?;
        (side > 0).then_some(side)
    };
    match *sides {
        [width, height] => Some([side(width)?, side(height)?]),
        _ => None,
    }
}

/// What goes in or out of a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ports {
    /// The kind brings these outputs.
    Brings(&'static [Brought]),
    /// The declaration names its outputs itself, under `:out`, each for the messages with an address (DEVICE-01,
    /// DEVICE-02).
    Outputs,
    /// It names them itself, each for a word of a line (DEVICE-06), and it takes a line for each message
    /// (DEVICE-94).
    Words,
    /// The declaration names its lamps itself, under `:in` (DEVICE-80).
    Lamps,
    /// It takes sound, which `output` gives it (DEVICE-76).
    Sound,
    /// It takes pictures, which `output` gives it, and sends them to other programs (NDI-09).
    Pictures,
    /// What stands in a file or a folder: a program reads it by the name of the source.
    Content,
    /// It takes messages, one line of a file for each (FILE-77).
    Lines,
    /// It takes messages, one file for each (FILE-88), and says at this output what became of them.
    Files(&'static str),
    /// It takes messages for the network (DEVICE-90).
    Osc,
    /// It takes notes and controllers (DEVICE-92).
    Midi,
}

impl Ports {
    /// The option under which a declaration names its entries, and what such an entry may say.
    pub(crate) fn entries(self) -> Option<(&'static str, &'static [&'static str])> {
        match self {
            Ports::Outputs => Some((":out", &[":at", ":init"])),
            Ports::Words => Some((":out", &[":init"])),
            Ports::Lamps => Some((":in", &[":at", ":count", ":fallback"])),
            _ => None,
        }
    }

    /// Whether it follows a timecode, whose place `position` reads (TC-10).
    pub(crate) fn has_a_place(self) -> bool {
        matches!(self, Ports::Brings(outputs) if outputs.iter().any(|of| of.carries == Carries::Reading))
    }

    /// Whether it takes messages (PORT-45).
    pub(crate) fn takes_messages(self) -> bool {
        matches!(
            self,
            Ports::Words | Ports::Lines | Ports::Files(_) | Ports::Osc | Ports::Midi
        )
    }
}

static KINDS: [Kind; 26] = [
    Kind {
        name: "Pen",
        options: &[":device", ":api", ":filter", ":fit", ":timeout"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[],
        ports: Ports::Brings(&[events("pen", Carries::Strokes)]),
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
        name: "Serial",
        options: &[":device", ":baud", ":out", ":timeout"],
        needed: &[":device"],
        known_by: &[":device"],
        left_out: &[(":baud", "9600")],
        ports: Ports::Words,
    },
    Kind {
        name: "AudioIn",
        options: &[":device", ":channels", ":rate", ":timeout"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[(":channels", "1"), (":rate", "48000")],
        ports: Ports::Brings(&[
            values("level", Carries::Level),
            values(SAMPLES, Carries::Samples),
        ]),
    },
    Kind {
        name: "MidiIn",
        options: &[":device", ":channel", ":timeout"],
        needed: &[],
        known_by: &[":device", ":channel"],
        left_out: &[],
        ports: Ports::Brings(&[
            events(NOTES, Carries::One(Input::NoteEvent)),
            events("controls", Carries::One(Input::ControlChange)),
        ]),
    },
    Kind {
        name: "Timecode",
        options: &[":source", ":device", ":channel", ":freewheel", ":timeout"],
        needed: &[":source"],
        known_by: &[":source", ":device", ":channel"],
        left_out: &[(":channel", "1"), (":freewheel", "2")],
        ports: Ports::Brings(&[values(CLOCK, Carries::Reading)]),
    },
    Kind {
        name: "Gpio",
        options: &[":pin", ":invert", ":timeout"],
        needed: &[":pin"],
        known_by: &[":pin"],
        left_out: &[],
        ports: Ports::Brings(&[
            events("pressed", Carries::Unit),
            events(RELEASED, Carries::Unit),
            values(HELD, Carries::Bool),
        ]),
    },
    Kind {
        name: "Keyboard",
        options: &[":device", ":timeout"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[],
        ports: Ports::Brings(&[
            events("pressed", Carries::String),
            events(RELEASED, Carries::String),
            events("text", Carries::String),
            values(HELD, Carries::Strings),
        ]),
    },
    Kind {
        name: "Touch",
        options: &[":device", ":output", ":timeout"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[],
        ports: Ports::Brings(&[
            events("pressed", Carries::One(Input::TouchPoint)),
            events(RELEASED, Carries::One(Input::TouchPoint)),
            values(HELD, Carries::Each(Input::TouchPoint)),
        ]),
    },
    Kind {
        name: "Camera",
        options: &[":device", ":size", ":fps", ":timeout"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[(":size", "[1920 1080]")],
        ports: Ports::Brings(&[values(PICTURE, Carries::Picture)]),
    },
    Kind {
        name: "NdiIn",
        options: &[":device", ":size", ":timeout"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[(":size", "[1920 1080]")],
        ports: Ports::Brings(&[values(PICTURE, Carries::Picture)]),
    },
    Kind {
        name: "Tracker",
        options: &[":api", ":device", ":filter", ":timeout"],
        needed: &[],
        known_by: &[":api", ":device"],
        left_out: &[],
        ports: Ports::Brings(&[values("bodies", Carries::Each(Input::Body))]),
    },
    Kind {
        name: "DmxOut",
        options: &[":universe", ":protocol", ":address", ":in"],
        needed: &[":universe"],
        known_by: &[":universe", ":address"],
        left_out: &[(":protocol", ":sacn")],
        ports: Ports::Lamps,
    },
    Kind {
        name: "AudioOut",
        options: &[":device", ":channels", ":rate"],
        needed: &[],
        known_by: &[":device"],
        left_out: &[(":channels", "2"), (":rate", "48000")],
        ports: Ports::Sound,
    },
    Kind {
        name: NDI_OUT,
        options: &[NAME, ":size", ":fps"],
        needed: &[],
        known_by: &[NAME],
        left_out: &[(":size", "[1920 1080]"), (":fps", "60")],
        ports: Ports::Pictures,
    },
    Kind {
        name: "OscOut",
        options: &[":address", ":port"],
        needed: &[":address", ":port"],
        known_by: &[":address", ":port"],
        left_out: &[],
        ports: Ports::Osc,
    },
    Kind {
        name: "MidiOut",
        options: &[":device", ":channel"],
        needed: &[":device"],
        known_by: &[":device", ":channel"],
        left_out: &[(":channel", "1")],
        ports: Ports::Midi,
    },
    Kind::of_a_file(
        "Image",
        &[":file", ":size", ":fit", ":watch", ":preload"],
        &[":file"],
    ),
    Kind::of_a_file(
        "Images",
        &[":folder", ":size", ":fit", ":watch"],
        &[":folder"],
    ),
    Kind::of_a_file(
        "Video",
        &[":file", ":loop", ":size", ":fit", ":watch", ":preload"],
        &[":file"],
    ),
    Kind::of_a_file(
        "Sound",
        &[":file", ":loop", ":watch", ":preload"],
        &[":file"],
    ),
    Kind::of_a_file("Font", &[":file", ":watch", ":preload"], &[":file"]),
    Kind::of_a_file("Model", &[":file", ":watch", ":preload"], &[":file"]),
    Kind::of_a_file("File", &[":file", ":type", ":else", ":watch"], &[":file"]),
    Kind {
        left_out: &[(":separator", "\",\""), (":time", "true")],
        ports: Ports::Lines,
        ..Kind::of_a_file(
            "CsvLog",
            &[":file", ":type", ":separator", ":time"],
            &[":file"],
        )
    },
    Kind {
        ports: Ports::Files("results"),
        ..Kind::of_a_file("Folder", &[":folder"], &[":folder"])
    },
];

impl Kind {
    /// The kind of this name, if the engine has it.
    pub(crate) fn of(name: &str) -> Option<&'static Kind> {
        KINDS.iter().find(|kind| kind.name == name)
    }

    /// A source from a file or a folder.
    const fn of_a_file(
        name: &'static str,
        options: &'static [&'static str],
        needed: &'static [&'static str],
    ) -> Kind {
        Kind {
            name,
            options,
            needed,
            known_by: &[],
            left_out: &[],
            ports: Ports::Content,
        }
    }

    /// Whether a program reads something of it: only then there is a `ready?` and an `age` (DEVICE-49).
    pub(crate) fn delivers(&self) -> bool {
        !matches!(
            self.ports,
            Ports::Lamps | Ports::Sound | Ports::Pictures | Ports::Lines | Ports::Osc | Ports::Midi
        )
    }

    /// The outputs that it brings.
    pub(crate) fn brings(&self) -> &'static [Brought] {
        match self.ports {
            Ports::Brings(outputs) => outputs,
            _ => &[],
        }
    }

    /// Whether it is one of `87-files`: the program names a path.
    pub(crate) fn has_a_path(&self) -> bool {
        PATHS.iter().any(|word| self.needed.contains(word))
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
    /// The numbers of [`THERE`], [`HEARD`] and, of a source from a file, [`CONTENT`].
    pub(crate) there: usize,
    pub(crate) heard: usize,
    pub(crate) content: Option<usize>,
    /// What a `File` gives, with its type and with what stands behind `:else` as its start value (FILE-41); none
    /// where one of the two is missing.
    pub(crate) file: Option<Entry>,
}

impl Declaration {
    /// The number behind `:channels`, where one stands there.
    pub(crate) fn channels(&self, tree: &Tree<'_>) -> Option<f64> {
        let node = self.option(":channels")?;
        let text = tree.leaf(node)?;
        (leaf::kind(text) == Leaf::Number)
            .then(|| text.parse().ok())
            .flatten()
    }

    /// What stands behind an option.
    pub(crate) fn option(&self, word: &str) -> Option<usize> {
        let mut options = self.options.iter();
        options.find(|of| of.0 == word).map(|of| of.1)
    }

    /// The expression of each `(value x)` in the chains of its lamps (FALLBACK-02).
    pub(crate) fn values_of_chains(
        &self,
        tree: &Tree<'_>,
    ) -> impl Iterator<Item = (&Entry, usize)> {
        let lamps = self.entries.iter().flatten();
        let lamps = lamps.filter(|_| self.kind.ports == Ports::Lamps);
        lamps.flat_map(|lamp| {
            let chain = lamp
                .fallback
                .and_then(|of| fallback::chain(tree, of, Of::Lamp));
            let steps = chain.into_iter().flatten();
            steps.filter_map(move |step| match step.shows {
                Shown::Value(value) => Some((lamp, value)),
                Shown::Last | Shown::Still(_) | Shown::Black => None,
            })
        })
    }

    pub(crate) fn output(&self, name: &str) -> Option<usize> {
        let mut outputs = self.outputs.iter();
        outputs.find(|of| of.0 == name).map(|of| of.1)
    }

    /// The output of this name, where the kind brings it.
    pub(crate) fn brings(&self, name: &str) -> Option<usize> {
        let mut brought = self.kind.brings().iter();
        let is_one = brought.any(|output| output.name == name);
        self.output(name).filter(|_| is_one)
    }

    /// The entry of this name; of two the first (DEVICE-95).
    pub(crate) fn entry(&self, name: &str) -> Option<&Entry> {
        let mut entries = self.entries.iter().flatten();
        entries.find(|entry| entry.word == name)
    }

    /// The type of what the kind brings at the output of this name; `number` says which one a type of the module `input`
    /// is.
    pub(crate) fn type_brought(
        &self,
        tree: &Tree<'_>,
        name: &str,
        number: impl Fn(Input) -> usize,
    ) -> Option<Declared> {
        let mut brought = self.kind.brings().iter();
        let brought = brought.find(|output| output.name == name)?;
        brought.declared(self.channels(tree), number)
    }

    /// What it delivers last when it goes (DEVICE-43): the outputs that its kind brings and that then have their start
    /// value again.
    pub(crate) fn outputs_that_fall(&self) -> Vec<usize> {
        let names = FALLING.iter();
        names.filter_map(|name| self.brings(name)).collect()
    }

    /// The path of the file or the folder that it names (FILE-73); none where no string stands there.
    pub(crate) fn path(&self, tree: &Tree<'_>) -> Option<String> {
        let written = PATHS
            .iter()
            .filter_map(|word| tree.leaf(self.option(word)?));
        let mut strings = written.filter(|text| leaf::kind(text) == Leaf::String);
        strings.next().map(string_of)
    }

    /// Whether this word stands behind the option.
    pub(crate) fn says(&self, tree: &Tree<'_>, option: &str, word: &str) -> bool {
        let written = self.option(option);
        written.is_some_and(|node| tree.leaf(node) == Some(word))
    }

    /// Whether this source from a file reads the same as the other one (DEVICE-53): the same path, written so that it
    /// means the same, and as the same type.
    fn reads_the_same(&self, side: Side<'_>, (before, old): (&Declaration, Side<'_>)) -> bool {
        let plain = |of: &Declaration, side: Side<'_>| of.path(side.tree).map(|path| plain(&path));
        if plain(self, side) != plain(before, old) {
            return false;
        }
        match (self.option(":type"), before.option(":type")) {
            (Some(of), Some(last)) => side.spelled_at(of) == old.spelled_at(last),
            (of, last) => of.is_none() && last.is_none(),
        }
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
        if self.kind.name == NDI_OUT {
            opening.insert(NAME.to_string(), self.is_seen_as());
        }
        opening.extend(options.filter(|(word, _)| !KEEPS_OPEN.contains(&word.as_str())));
        opening
    }

    /// Whether the host must open it again when this declaration takes the place of another one.
    pub(crate) fn is_opened_again(
        &self,
        tree: &Tree<'_>,
        (before, old): (&Declaration, &Tree<'_>),
    ) -> bool {
        // A source from a file is the same only where it reads the same.
        !self.is_a_source() && self.opening(tree) != before.opening(old)
    }

    /// Whether what stands in a file or a folder is read by its name.
    pub(crate) fn is_a_source(&self) -> bool {
        self.kind.ports == Ports::Content
    }

    /// What the host tells it apart by from the others of its kind; an option left out counts as what holds
    /// without it (DEVICE-59).
    pub(crate) fn identity(&self, tree: &Tree<'_>) -> Vec<Option<String>> {
        let words = self.kind.known_by.iter();
        let identity = words.map(|&word| {
            let mut options = self.options.iter().rev();
            let written = options.find(|of| of.0 == word).map(|of| tree.text(of.1));
            let mut left_out = [(":device", ":default")].iter().chain(self.kind.left_out);
            let left_out = left_out.find(|of| of.0 == word).map(|of| of.1.to_string());
            let is_seen_as = || (word == NAME).then(|| self.is_seen_as());
            written.or(left_out).or_else(is_seen_as)
        });
        identity.collect()
    }

    /// How others see an `NdiOut` that says no name (NDI-10), as that would be written.
    fn is_seen_as(&self) -> String {
        format!("\"{}\"", self.name)
    }

    /// How long a message may be old while it is `ok?` (DEVICE-45), in units of time.
    pub(crate) fn timeout(&self, tree: &Tree<'_>) -> Option<i64> {
        self.seconds(tree, ":timeout")
    }

    /// How long a `Timecode` goes on without a new reading (TC-05, TC-07), in units of time.
    pub(crate) fn freewheel(&self, tree: &Tree<'_>) -> i64 {
        let written = self.seconds(tree, ":freewheel");
        written.unwrap_or_else(|| time::of_int(timecode::FREEWHEEL))
    }

    /// The seconds behind this option, in units of time.
    fn seconds(&self, tree: &Tree<'_>, option: &str) -> Option<i64> {
        self.option(option).map(|node| {
            let text = tree.leaf(node).unwrap_or_default();
            match text.contains('.') {
                true => time::of_float(text.parse().unwrap_or(f32::MAX)),
                false => time::of_int(whole(text)),
            }
        })
    }
}

/// A path without what changes nothing in it.
pub(crate) fn plain(path: &str) -> String {
    let path = path.replace('\\', "/");
    let parts = path.split('/').filter(|part| !matches!(*part, "" | "."));
    parts.collect::<Vec<&str>>().join("/")
}

/// Whether a path is absolute or goes up with `..` (FILE-74). Both signs that part a path count on every system.
pub(crate) fn leaves_the_project(path: &str) -> bool {
    let plain = path.replace('\\', "/");
    let of_a_drive = {
        let mut signs = path.chars();
        signs.next().is_some_and(char::is_alphabetic) && signs.next() == Some(':')
    };
    plain.starts_with('/') || of_a_drive || plain.split('/').any(|part| part == "..")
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

/// Whether the entry has a type that a lamp can have (DEVICE-82).
pub(crate) fn is_a_lamp(tree: &Tree<'_>, entry: &Entry) -> bool {
    !entry.events && matches!(tree.leaf(entry.of), Some("Float" | "Color" | "Int"))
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
    /// What stands behind `:fallback` at a picture or a lamp.
    pub(crate) fallback: Option<usize>,
    /// What stands behind `:rate` at a picture (LAG-22).
    pub(crate) rate: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shows {
    /// A picture (DEVICE-67).
    Picture,
    /// This device sends a picture to other programs (NDI-09).
    Sent(usize),
    /// This entry of this one of [`Sources::devices`](crate::source::Sources) shines (DEVICE-82).
    Light { device: usize, entry: usize },
    /// This device plays a sound (DEVICE-76).
    Sound(usize),
    /// This device takes messages: what `send` gives it, and no `output` (PORT-48, PORT-49).
    Messages(usize),
}

/// A place that gives something to an output for sound: an `output`, or an entry with `:to`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sounding {
    pub(crate) node: usize,
    pub(crate) sink: usize,
    /// Which island gives something there.
    pub(crate) by: Owner,
    /// The island gives an `Audio` there, not one sample after another (DEVICE-76).
    pub(crate) is_whole: bool,
    /// It computes a block of them at once, of which nobody says how they are given.
    pub(crate) is_a_block: bool,
}

impl Shows {
    /// Whether it is an output for a picture, on a screen or to other programs (DEVICE-67, NDI-09).
    pub(crate) fn is_a_picture(self) -> bool {
        matches!(self, Shows::Picture | Shows::Sent(_))
    }

    /// Whether `output` gives something there, a picture, sound or light.
    pub(crate) fn is_an_output(self) -> bool {
        !matches!(self, Shows::Messages(_))
    }
}

/// For each device of the new version the one of the version before a swap that goes on in it: that of its name and
/// kind, and a source from a file only where it reads the same (DEVICE-53).
pub(crate) fn stay([old, new]: [Side<'_>; 2]) -> Vec<Option<usize>> {
    let [before, now] = [old, new].map(|side| &side.scoped.outside.sources.devices);
    let last = now.iter().map(|of| {
        let place = before.iter().position(|last| last.name == of.name)?;
        let last = &before[place];
        let is_one = last.kind.name == of.kind.name;
        let is_one = is_one && (!of.is_a_source() || of.reads_the_same(new, (last, old)));
        is_one.then_some(place)
    });
    last.collect()
}

impl Scoped {
    /// How large the picture of the camera is that this place reads (DEVICE-35), if it reads one. A picture behind `:init`
    /// stands there until the first one comes (DEVICE-37): where the text does not show that it is as large, there is none.
    pub(crate) fn picture_read(&self, tree: &Tree<'_>, node: usize) -> Option<[u32; 2]> {
        let Role::Read(read) = self.roles[node] else {
            return None;
        };
        let read = &self.outside.reads[read];
        let Some(Before::NoPicture(size)) = self.outside.outputs[read.output?].before else {
            return None;
        };
        let is_as_large = |init| self.size_in_the_text(tree, init) == Some(size);
        read.init.is_none_or(is_as_large).then_some(size)
    }

    /// The width and height of the raster that this expression gives, where a `generate` or a `fill` has both in digits.
    fn size_in_the_text(&self, tree: &Tree<'_>, node: usize) -> Option<[u32; 2]> {
        let (Role::Generate { size, .. } | Role::Fill { size, .. }) =
            self.roles[self.behind_names(node)]
        else {
            return None;
        };
        match self.roles[self.behind_names(size)] {
            Role::Sides(ref sides) => in_digits(tree, sides),
            _ => None,
        }
    }
}

impl Outside {
    /// The entry of a lamp.
    pub(crate) fn lamp(&self, device: usize, entry: usize) -> &Entry {
        let entries = self.sources.devices[device].entries.as_ref();
        &entries.expect("only entries that are written as such are lamps")[entry]
    }
}
