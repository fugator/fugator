//! What a leader tells its followers, as bytes. Both are the same engine, which they make sure of first.

use std::sync::Arc;

use crate::Size;
use crate::bytes::{In, InBytes, Out, Puts, in_bytes};
use crate::kept::File;
use crate::medium::Outline;
use crate::mode::Mode;
use crate::osc::{Argument, Message};
use crate::pen::{Piece, Sample};
use crate::play::{Contents, Holds, Incoming, Snapshot};
use crate::project::{self, Project};

/// The program that a leader performs, and how.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Programme {
    pub(crate) text: String,
    /// Its files, each with its name.
    pub(crate) files: Vec<(String, String)>,
    pub(crate) size: Size,
    pub(crate) mode: Mode,
    /// Whether what it has no place for may get lost.
    pub(crate) confirm: bool,
    /// How many ticks the show is to have, where it begins with this program and that is known.
    pub(crate) wants: Option<usize>,
}

impl Programme {
    pub(crate) fn of(project: &Project, size: Size, confirm: bool) -> Programme {
        let files = project.files();
        Programme {
            text: project.text().to_string(),
            files: files.map(|of| (of.name.clone(), of.text.clone())).collect(),
            size,
            mode: project.mode(),
            confirm,
            wants: None,
        }
    }

    /// The project as the leader has it, in the place of this one; none where its files do not make its text.
    pub(crate) fn project(self, here: &Project) -> Option<Project> {
        let files = self.files.into_iter();
        let files = files.map(|(name, text)| project::File { name, text });
        let project = here.with_files(files.collect())?.with_mode(self.mode);
        (project.text() == self.text).then_some(project)
    }
}

impl InBytes for Programme {
    fn puts(&self, out: &mut Out) -> Puts {
        self.text.puts(out)?;
        self.files.puts(out)?;
        let size = match self.size {
            Size::Of(width, height) => Some(Some([width, height])),
            Size::Without => Some(None),
            Size::Unknown => None,
        };
        size.puts(out)?;
        let is_it = |of: &(&str, Mode)| of.1 == self.mode;
        let mode = Mode::WORDS.iter().position(is_it);
        mode.unwrap_or(0).puts(out)?;
        self.confirm.puts(out)?;
        self.wants.puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<Programme> {
        Some(Programme {
            text: InBytes::takes(from)?,
            files: InBytes::takes(from)?,
            size: match <Option<Option<[u32; 2]>>>::takes(from)? {
                Some(Some([width, height])) => Size::Of(width, height),
                Some(None) => Size::Without,
                None => Size::Unknown,
            },
            mode: Mode::WORDS.get(usize::takes(from)?)?.1,
            confirm: InBytes::takes(from)?,
            wants: InBytes::takes(from)?,
        })
    }
}

/// What a leader writes down, in the order in which its run asks for it: a follower's run asks for the same.
#[derive(Clone, Debug)]
pub(crate) enum Item {
    Begins(Programme),
    /// What the `Stored` held.
    Kept(Vec<File>),
    /// What the islands left.
    Left(Option<Result<Snapshot, String>>),
    /// What stands in the files with which the program begins.
    Loaded(Vec<Incoming>),
    /// What comes in with the next tick of `show`.
    Tick(Vec<Incoming>),
    /// Another version is on its way.
    Version(Programme),
    /// It takes its place before this tick of `show`, and this stands in the files that it reads.
    Swaps(u64, Vec<Incoming>),
    /// Whether it has done so: something that only its ticks say can keep the version before.
    Took(bool),
    /// The show ends before this tick of `show`.
    Ends(u64),
    /// From this tick of `show` on the computers stand still for so many microseconds.
    Stands(u64, u64),
    /// From this tick of `show` on the screen of this output shows so many pictures a second, as a line of a script says it.
    Shows(u64, String, Option<String>),
}
in_bytes!(Item:
    1 Begins(of),
    2 Kept(of),
    3 Left(of),
    4 Loaded(of),
    5 Tick(of),
    6 Version(of),
    7 Swaps(at, loaded),
    8 Ends(at),
    9 Took(it),
    10 Stands(at, micros),
    11 Shows(at, output, rate));

/// The byte that stands for a tick with which nothing comes in, as most are.
const NOTHING: u8 = 0;
/// The byte before the length of any other item.
const SOMETHING: u8 = 1;

impl Item {
    /// Its bytes; or why it has none.
    pub(crate) fn bytes(&self) -> Result<Vec<u8>, &'static str> {
        if matches!(self, Item::Tick(come) if come.is_empty()) {
            return Ok(vec![NOTHING]);
        }
        let mut out = Out::default();
        self.puts(&mut out)?;
        let mut bytes = Vec::with_capacity(out.bytes.len() + 9);
        bytes.push(SOMETHING);
        bytes.extend((out.bytes.len() as u64).to_le_bytes());
        bytes.extend(out.bytes);
        Ok(bytes)
    }

    /// The first item of these bytes and how many of them it has; none while its end is not there yet, and an error where
    /// they are none.
    pub(crate) fn first(bytes: &[u8]) -> Result<Option<(Item, usize)>, ()> {
        let Some((&kind, left)) = bytes.split_first() else {
            return Ok(None);
        };
        match kind {
            NOTHING => Ok(Some((Item::Tick(Vec::new()), 1))),
            SOMETHING => {
                let Some((many, left)) = left.split_first_chunk::<8>() else {
                    return Ok(None);
                };
                let many = usize::try_from(u64::from_le_bytes(*many)).map_err(|_| ())?;
                let Some(own) = left.get(..many) else {
                    return Ok(None);
                };
                let mut from = In::of(own, Vec::new());
                let item = Item::takes(&mut from).filter(|_| from.is_at_its_end());
                Ok(Some((item.ok_or(())?, 9 + many)))
            }
            _ => Err(()),
        }
    }
}

/// Like an `Option`, the case first.
impl<T: InBytes, E: InBytes> InBytes for Result<T, E> {
    fn puts(&self, out: &mut Out) -> Puts {
        self.is_ok().puts(out)?;
        match self {
            Ok(of) => of.puts(out),
            Err(of) => of.puts(out),
        }
    }

    fn takes(from: &mut In<'_>) -> Option<Result<T, E>> {
        Some(match bool::takes(from)? {
            true => Ok(T::takes(from)?),
            false => Err(E::takes(from)?),
        })
    }
}

impl InBytes for Snapshot {
    fn puts(&self, out: &mut Out) -> Puts {
        self.text.to_string().puts(out)?;
        self.state.puts(out)?;
        self.journal.puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<Snapshot> {
        Some(Snapshot {
            text: Arc::from(String::takes(from)?),
            state: InBytes::takes(from)?,
            journal: InBytes::takes(from)?,
        })
    }
}

in_bytes!(Contents {
    bytes,
    before,
    is_whole
});
in_bytes!(Message { address, arguments });
in_bytes!(Argument:
    0 Whole(n),
    1 Single(x),
    2 Double(x),
    3 Text(of),
    4 Truth(of),
    5 Other);
in_bytes!(Holds: 0 Keys(of), 1 Fingers(of));
in_bytes!(Piece {
    stroke,
    vertices,
    width
});
in_bytes!(Sample { at, pressure, tilt });

impl InBytes for f64 {
    fn puts(&self, out: &mut Out) -> Puts {
        self.to_bits().puts(out)
    }

    fn takes(from: &mut In<'_>) -> Option<f64> {
        u64::takes(from).map(f64::from_bits)
    }
}

/// Why the picture of a camera is not sent.
const TOO_LARGE: &str = "the picture of a camera is too large for the network";

impl InBytes for Incoming {
    fn puts(&self, out: &mut Out) -> Puts {
        let mut of = |kind: u8, name: &String| {
            kind.puts(out)?;
            name.puts(out)
        };
        match self {
            Incoming::Line(line) => of(0, line),
            Incoming::Clock(line) => of(1, line),
            Incoming::Gone(name) => of(2, name),
            Incoming::Back(name) => of(3, name),
            Incoming::Message(name, message) => of(4, name).and_then(|()| message.puts(out)),
            Incoming::Words(name, line) => of(5, name).and_then(|()| line.puts(out)),
            Incoming::Says(name, says) => of(6, name).and_then(|()| says.puts(out)),
            Incoming::Turns(name, control, at) => {
                of(7, name)?;
                (*control, *at).puts(out)
            }
            Incoming::Held(name, holds) => of(8, name).and_then(|()| holds.puts(out)),
            Incoming::File(name, contents) => of(9, name).and_then(|()| contents.puts(out)),
            Incoming::Medium(name, medium) => {
                of(10, name)?;
                medium.as_ref().map(Outline::of).puts(out)
            }
            Incoming::Draws(name, piece) => of(11, name).and_then(|()| piece.puts(out)),
            Incoming::Picture(..) => Err(TOO_LARGE),
        }
    }

    fn takes(from: &mut In<'_>) -> Option<Incoming> {
        let kind = u8::takes(from)?;
        let name = String::takes(from)?;
        Some(match kind {
            0 => Incoming::Line(name),
            1 => Incoming::Clock(name),
            2 => Incoming::Gone(name),
            3 => Incoming::Back(name),
            4 => Incoming::Message(name, InBytes::takes(from)?),
            5 => Incoming::Words(name, InBytes::takes(from)?),
            6 => Incoming::Says(name, InBytes::takes(from)?),
            7 => {
                let (control, at) = InBytes::takes(from)?;
                Incoming::Turns(name, control, at)
            }
            8 => Incoming::Held(name, InBytes::takes(from)?),
            9 => Incoming::File(name, InBytes::takes(from)?),
            10 => {
                let outline: Option<Outline> = InBytes::takes(from)?;
                let medium = match outline {
                    Some(outline) => Some(outline.medium()?),
                    None => None,
                };
                Incoming::Medium(name, medium)
            }
            11 => Incoming::Draws(name, InBytes::takes(from)?),
            _ => return None,
        })
    }
}
