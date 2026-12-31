//! What the text of a `Timeline` says as a score: its tracks with what lies on them, its loops and its markers, each with
//! its times in seconds (LINE-01, LINE-03, LINE-05). What is written in another way than the rules say (LINE-29) stands
//! beside them as its text.

use std::ops::Range;

use super::face::short;
use crate::island::SECOND;
use crate::leaf::{self, Kind};
use crate::read::Tree;
use crate::timeline::time_on;

/// How many columns are shown of a value, a source or a name.
const LONGEST: usize = 24;

/// The latest time that has a place, in seconds.
const LATEST: f64 = 1e9;

/// Which part of the scale is left at least for a Clip without an end, so that one sees that it goes on.
const GOES_ON: f64 = 0.15;

/// The score of a `Timeline`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    pub tracks: Vec<Track>,
    pub loops: Vec<Stretch>,
    pub markers: Vec<Marker>,
    /// What the text says beside them that is none of these.
    pub others: Vec<String>,
    /// The times that stand in a loop of which one is still missing: no other loop goes over them (LINE-25).
    pub(super) lone_times: Vec<f64>,
    /// From where to where its scale goes: from 0, or the first time where that is before, to the last one, and on where
    /// a Clip has no end.
    pub begin: f64,
    pub end: f64,
}

/// A track. It has Keys or Clips, never both (LINE-05), and none of them stands before the one that the text has before it
/// (LINE-06).
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub name: String,
    pub keys: Vec<Key>,
    pub clips: Vec<Clip>,
    pub range: Range<usize>,
    /// The time of each Key and each Clip in the order of the text, also of one that is not finished yet, such as
    /// `(Clip _ 0:10)`: no other one passes it (LINE-06).
    pub(super) times: Vec<(f64, Range<usize>)>,
    /// Whether its last Clip, finished or not, is to go out although it never ends (LINE-20).
    pub(super) goes_out_nowhere: bool,
}

/// How the value of a track comes from one Key to the next (LINE-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// In a line, or with the curve of the Key.
    Along,
    /// It stays until the next one.
    Jumps,
    /// The text alone does not say it.
    Unknown,
}

/// A value at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub at: f64,
    /// As it stands in the text.
    pub value: String,
    /// The value, where that is a number in the text, and one that a `Float` can be.
    pub number: Option<f64>,
    /// Whether it is written as a `Float`. One without a point may be one, too (NUM-10).
    is_a_float: bool,
    /// Whether one sees of its value that it is none of those between which another one lies, such as a text.
    is_alone: bool,
    /// How the value goes to it from the one before (LINE-13).
    pub ease: Ease,
    pub range: Range<usize>,
}

/// The way from a value to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ease {
    #[default]
    Straight,
    In,
    Out,
    InOut,
}

impl Ease {
    /// As the text calls it.
    pub fn word(self) -> &'static str {
        match self {
            Ease::Straight => "",
            Ease::In => ":in",
            Ease::Out => ":out",
            Ease::InOut => ":in-out",
        }
    }
}

/// A piece of a film, a sound or a picture, or a `fn` that computes a value (LINE-40).
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    /// The name of it, or the text of the `fn`.
    pub source: String,
    /// Whether that is a picture that stands still, in which no time goes on.
    pub is_still: bool,
    pub from: f64,
    /// The time in the source with which it begins (LINE-16).
    pub starts: f64,
    /// That as the text says it, where it does.
    pub starts_as: Option<String>,
    /// Where it ends; none for one without an end (LINE-15).
    pub until: Option<f64>,
    /// Whether the text says that itself.
    pub has_an_end: bool,
    /// How long it takes to come and to go (LINE-19).
    pub fade_in: f64,
    pub fade_out: f64,
    pub range: Range<usize>,
}

/// A `Loop`.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub from: f64,
    pub to: f64,
    pub range: Range<usize>,
}

/// A `Marker`.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub name: String,
    pub at: f64,
    pub range: Range<usize>,
}

/// The seconds of a time on a `Timeline` (LINE-03).
pub(super) fn time_of(text: &str) -> Option<f64> {
    let seconds = time_on(text)? as f64 / SECOND as f64;
    (seconds.abs() < LATEST).then_some(seconds)
}

impl Timeline {
    /// The score of the `Timeline` at this node of the tree.
    pub(super) fn of(tree: &Tree, node: usize) -> Timeline {
        let mut out = Timeline::default();
        for &part in tree.children(node).get(2..).unwrap_or(&[]) {
            if out.takes(tree, part).is_none() {
                out.others.push(tree.text(part));
            }
        }
        let keys = out.tracks.iter().flat_map(|track| &track.keys);
        let clips = out.tracks.iter().flat_map(|track| &track.clips);
        let loops = out.loops.iter().flat_map(|of| [of.from, of.to]);
        let markers = out.markers.iter().map(|of| of.at);
        let ends = clips
            .clone()
            .map(|of| of.until.unwrap_or(of.from + of.fade_in));
        let times = keys.map(|key| key.at).chain(loops).chain(markers);
        let times: Vec<f64> = times
            .chain(clips.clone().map(|of| of.from))
            .chain(ends)
            .collect();
        out.begin = times.iter().copied().fold(0.0, f64::min);
        out.end = times.into_iter().fold(0.0, f64::max);
        for clip in clips.filter(|of| of.until.is_none()) {
            let there = clip.from + clip.fade_in - out.begin;
            out.end = out.end.max(out.begin + there / (1.0 - GOES_ON));
        }
        out
    }

    fn takes(&mut self, tree: &Tree, part: usize) -> Option<()> {
        let &[head, ref rest @ ..] = tree.call_of(part)? else {
            return None;
        };
        let range = tree.nodes()[part].range();
        let time = |k: usize| time_of(tree.leaf(*rest.get(k)?)?);
        let name = || Some(short(name_of(tree, *rest.first()?)?, LONGEST));
        match (tree.leaf(head)?, rest.len()) {
            ("Loop", _) => {
                let (from, to) = match (time(0), time(1)) {
                    (Some(from), Some(to)) if rest.len() == 2 => (from, to),
                    (from, to) => {
                        self.lone_times.extend(from.into_iter().chain(to));
                        return None;
                    }
                };
                if from >= to {
                    return None;
                }
                self.loops.push(Stretch { from, to, range });
            }
            ("Marker", 2) => {
                let (name, at) = (name()?, time(1)?);
                self.markers.push(Marker { name, at, range });
            }
            ("Track", 2..) => {
                let mut track = Track {
                    name: name()?,
                    keys: Vec::new(),
                    clips: Vec::new(),
                    range,
                    times: Vec::new(),
                    goes_out_nowhere: false,
                };
                for (k, &piece) in rest.iter().enumerate().skip(1) {
                    if track.takes(tree, piece, k + 1 == rest.len()).is_none() {
                        let text = format!("{}: {}", track.name, tree.text(piece));
                        self.others.push(text);
                    }
                }
                track.ends();
                self.tracks.push(track);
            }
            _ => return None,
        }
        Some(())
    }
}

impl Track {
    fn takes(&mut self, tree: &Tree, piece: usize, is_last: bool) -> Option<()> {
        let range = tree.nodes()[piece].range();
        let place = match tree.head(piece)? {
            "Key" => 1,
            _ => 2,
        };
        let time = tree.children(piece).get(place);
        let time = time.and_then(|of| time_of(tree.leaf(*of)?));
        self.times.extend(time.map(|at| (at, range.clone())));
        let says = |word: &str| {
            let mut all = tree.children(piece).iter();
            all.any(|of| tree.leaf(*of) == Some(word))
        };
        self.goes_out_nowhere = is_last && says(":fade-out") && !says(":until");
        let &[head, a, b, ref options @ ..] = tree.call_of(piece)? else {
            return None;
        };
        let options = tree.pairs(options)?;
        let head = tree.leaf(head)?;
        let known: &[&str] = match head {
            "Key" => &[":ease"],
            _ => &[":until", ":from", ":fade-in", ":fade-out"],
        };
        for (k, (word, _)) in options.iter().enumerate() {
            if !known.contains(word) || options[..k].iter().any(|(before, _)| before == word) {
                return None;
            }
        }
        let option = |name: &str| {
            options
                .iter()
                .find(|(word, _)| *word == name)
                .map(|of| of.1)
        };
        // An option that is there and has no time is a mistake that one is to see.
        let time = |name: &str| match option(name) {
            Some(of) => Some(Some(time_of(tree.leaf(of)?)?)),
            None => Some(None),
        };
        // LINE-39: none takes less than no time.
        let fade = |name: &str| {
            let of = time(name)?.unwrap_or_default();
            (of >= 0.0).then_some(of)
        };
        let last = self.keys.last().map(|key| key.at);
        let last = last.or(self.clips.last().map(|clip| clip.from));
        let is_behind = |at: &f64| last.is_none_or(|last| last <= *at);
        match head {
            "Key" if self.clips.is_empty() => {
                let ease = match option(":ease") {
                    None => Ease::Straight,
                    Some(of) => {
                        let word = tree.leaf(of)?;
                        let all = [Ease::In, Ease::Out, Ease::InOut];
                        all.into_iter().find(|of| of.word() == word)?
                    }
                };
                let number = tree.leaf(b).filter(|of| leaf::kind(of) == Kind::Number);
                let is_alone = match (tree.leaf(b), tree.head(b)) {
                    (Some(of), _) => matches!(leaf::kind(of), Kind::String | Kind::Bool),
                    // A case of an enum or a record.
                    (_, head) => head.is_some_and(|of| of.starts_with(char::is_uppercase)),
                };
                self.keys.push(Key {
                    at: time_of(tree.leaf(a)?).filter(is_behind)?,
                    number: number
                        .and_then(|of| of.parse().ok())
                        .filter(|of: &f64| of.abs() <= f64::from(f32::MAX)),
                    is_a_float: number.is_some_and(|of| of.contains('.')),
                    is_alone,
                    value: short(&tree.text(b), LONGEST),
                    ease,
                    range,
                });
            }
            "Clip" if self.keys.is_empty() => {
                let until = time(":until")?;
                // LINE-20: one without an end goes out nowhere.
                if is_last && until.is_none() && option(":fade-out").is_some() {
                    return None;
                }
                let starts_as = option(":from").and_then(|of| tree.leaf(of));
                let (source, is_still) = match name_of(tree, a) {
                    Some(name) => (name.into(), is_a_still(tree, name)),
                    None if tree.head(a) == Some("fn") => (tree.text(a), false),
                    None => return None,
                };
                self.clips.push(Clip {
                    source: short(&source, LONGEST),
                    is_still,
                    from: time_of(tree.leaf(b)?).filter(is_behind)?,
                    starts: time(":from")?.unwrap_or_default(),
                    starts_as: starts_as.map(|of| short(of, LONGEST)),
                    until,
                    has_an_end: until.is_some(),
                    fade_in: fade(":fade-in")?,
                    fade_out: fade(":fade-out")?,
                    range,
                });
            }
            _ => return None,
        }
        Some(())
    }

    /// LINE-15: a Clip without `:until` ends where the next one has come.
    fn ends(&mut self) {
        let nexts = self.clips.iter().skip(1);
        let nexts: Vec<f64> = nexts.map(|next| next.from + next.fade_in).collect();
        for (clip, next) in self.clips.iter_mut().zip(nexts) {
            clip.until.get_or_insert(next);
        }
    }

    /// How its value comes from one Key to the next. All its values are of one type (LINE-07), so that one `Float` among
    /// them says it for all.
    pub fn goes(&self) -> Goes {
        if self.keys.iter().any(|key| key.is_a_float) {
            Goes::Along
        } else if self.keys.iter().all(|key| key.number.is_some())
            || self.keys.iter().any(|key| key.is_alone)
        {
            Goes::Jumps
        } else {
            Goes::Unknown
        }
    }
}

/// Whether the text declares a picture of this name.
fn is_a_still(tree: &Tree, name: &str) -> bool {
    let is_it = |&&top: &&usize| {
        let head = tree.head(top).and_then(|of| of.rsplit('/').next());
        let of = tree.children(top).get(1).and_then(|of| tree.leaf(*of));
        head == Some("Image") && of == Some(name)
    };
    tree.tops().iter().any(|top| is_it(&top))
}

/// The name that stands at this node of the tree.
fn name_of<'t>(tree: &Tree<'t>, node: usize) -> Option<&'t str> {
    tree.leaf(node).filter(|of| leaf::kind(of) == Kind::Name)
}
