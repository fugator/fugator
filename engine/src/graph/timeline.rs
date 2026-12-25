//! What the text of a `Timeline` says as a score: its tracks with what lies on them, its loops and its markers, each with
//! its times in seconds (LINE-01, LINE-03, LINE-05). What is written in another way than the rules say has no place on a
//! scale of time, and stands beside it as its text.

use std::ops::Range;

use super::face::short;
use crate::read::Tree;

/// How many characters are shown of a value, a source or a name.
const LONGEST: usize = 24;

/// The latest time that has a place, in seconds.
const LATEST: f64 = 1e9;

/// The score of a `Timeline`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    pub tracks: Vec<Track>,
    pub loops: Vec<Stretch>,
    pub markers: Vec<Marker>,
    /// What the text says beside them that is none of these.
    pub others: Vec<String>,
    /// The latest time that stands in it.
    pub end: f64,
}

/// A track. It has Keys or Clips, and a text with an error may have both.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub name: String,
    pub keys: Vec<Key>,
    pub clips: Vec<Clip>,
    pub range: Range<usize>,
}

/// A value at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub at: f64,
    /// As it stands in the text.
    pub value: String,
    /// The value, where that is a `Float` in the text.
    pub number: Option<f64>,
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

/// A piece of a film, a sound or a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub source: String,
    pub from: f64,
    /// Where it ends; none for one without an end (LINE-15).
    pub until: Option<f64>,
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

/// The seconds of a time on a `Timeline`: `m:ss`, `h:mm:ss`, or a number (LINE-03).
pub(super) fn time_of(text: &str) -> Option<f64> {
    let is_a_number = |of: &str| {
        let (whole, part) = of.split_once('.').unwrap_or((of, "0"));
        let is_one = |of: &str| !of.is_empty() && of.bytes().all(|b| b.is_ascii_digit());
        is_one(whole) && is_one(part)
    };
    let (sign, rest) = text
        .strip_prefix('-')
        .map_or((1.0, text), |rest| (-1.0, rest));
    let parts: Vec<&str> = rest.split(':').collect();
    let (&seconds, before) = parts.split_last()?;
    if !is_a_number(seconds) || before.iter().any(|of| !is_a_number(of) || of.contains('.')) {
        return None;
    }
    let fits = |time: f64| (time.abs() < LATEST).then_some(time);
    if before.is_empty() {
        return fits(sign * seconds.parse::<f64>().ok()?);
    }
    // Two digits stand between the points and behind the last one.
    let is_of_two = |of: &str| of.split('.').next().is_some_and(|of| of.len() == 2);
    if before.len() > 2
        || sign < 0.0
        || !before[1..].iter().chain([&seconds]).all(|of| is_of_two(of))
    {
        return None;
    }
    let below = |of: &str| of.parse::<f64>().ok().filter(|&of| of < 60.0);
    let mut minutes = 0.0;
    for (k, of) in before.iter().enumerate() {
        let of = if k == 0 { of.parse().ok() } else { below(of) };
        minutes = 60.0 * minutes + of?;
    }
    fits(60.0 * minutes + below(seconds)?)
}

impl Timeline {
    /// The score of the `Timeline` at this node of the tree.
    pub(super) fn of(tree: &Tree, node: usize) -> Timeline {
        let mut out = Timeline::default();
        for &part in tree.children(node).get(2..).unwrap_or(&[]) {
            if out.takes(tree, part).is_none() {
                out.others.push(short(&tree.text(part), 2 * LONGEST));
            }
        }
        for track in &mut out.tracks {
            track.ends();
        }
        let keys = out.tracks.iter().flat_map(|track| &track.keys);
        let clips = out.tracks.iter().flat_map(|track| &track.clips);
        // One without an end goes on for a while.
        let clips = clips.map(|of| of.until.unwrap_or(of.from + of.fade_in));
        let times = keys.map(|key| key.at).chain(clips);
        let times = times.chain(out.loops.iter().map(|of| of.to));
        let times = times.chain(out.markers.iter().map(|of| of.at));
        out.end = times.fold(0.0, f64::max);
        out
    }

    fn takes(&mut self, tree: &Tree, part: usize) -> Option<()> {
        let &[head, ref rest @ ..] = tree.call_of(part)? else {
            return None;
        };
        let range = tree.nodes()[part].range();
        let time = |k: usize| time_of(tree.leaf(*rest.get(k)?)?);
        let name = || Some(short(tree.leaf(*rest.first()?)?, LONGEST));
        match (tree.leaf(head)?, rest.len()) {
            ("Loop", 2) => {
                let (from, to) = (time(0)?, time(1)?);
                self.loops.push(Stretch { from, to, range });
            }
            ("Marker", 2) => {
                let (name, at) = (name()?, time(1)?);
                self.markers.push(Marker { name, at, range });
            }
            ("Track", _) => {
                let mut track = Track {
                    name: name()?,
                    keys: Vec::new(),
                    clips: Vec::new(),
                    range,
                };
                for &piece in &rest[1..] {
                    if track.takes(tree, piece).is_none() {
                        let text = tree.text(piece);
                        let text = format!("{}: {text}", track.name);
                        self.others.push(short(&text, 2 * LONGEST));
                    }
                }
                self.tracks.push(track);
            }
            _ => return None,
        }
        Some(())
    }
}

impl Track {
    fn takes(&mut self, tree: &Tree, piece: usize) -> Option<()> {
        let &[head, a, b, ref options @ ..] = tree.call_of(piece)? else {
            return None;
        };
        let range = tree.nodes()[piece].range();
        let options = tree.pairs(options)?;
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
        match tree.leaf(head)? {
            "Key" => {
                let ease = match option(":ease") {
                    None => Ease::Straight,
                    Some(of) => match tree.leaf(of)? {
                        ":in" => Ease::In,
                        ":out" => Ease::Out,
                        ":in-out" => Ease::InOut,
                        _ => return None,
                    },
                };
                let value = tree.text(b);
                self.keys.push(Key {
                    at: time_of(tree.leaf(a)?)?,
                    // An `Int` stays what it is until the next one (LINE-12), which only the checker tells apart where
                    // a `Float` is written like one.
                    number: value.parse().ok().filter(|_| value.contains('.')),
                    value: short(&value, LONGEST),
                    ease,
                    range,
                });
            }
            "Clip" => {
                self.clips.push(Clip {
                    source: short(tree.leaf(a)?, LONGEST),
                    from: time_of(tree.leaf(b)?)?,
                    until: time(":until")?,
                    fade_in: time(":fade-in")?.unwrap_or_default().max(0.0),
                    fade_out: time(":fade-out")?.unwrap_or_default().max(0.0),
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
}
