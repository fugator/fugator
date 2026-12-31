//! A `Timeline` as its text writes it (`docs/spec/95-timeline.md`): its tracks, loops and markers, the times in it, and
//! what in it is not written as the chapter says.

use crate::island::{Lapse, SECOND};
use crate::leaf::{self, Kind};
use crate::read::Tree;
use crate::time;

/// How many seconds the time of a leaf may have at most: beyond that the engine does not tell two of them apart.
const MOST_SECONDS: i128 = 1 << 50;

/// A declaration `(Timeline name part…)` (LINE-01).
#[derive(Debug)]
pub(crate) struct Timeline {
    pub(crate) node: usize,
    pub(crate) name: String,
    pub(crate) tracks: Vec<Track>,
    /// The beginning and the end of each `Loop`.
    pub(crate) loops: Vec<[Option<i128>; 2]>,
    /// The name of each `Marker` and its time; none where that is not written as one.
    pub(crate) markers: Vec<(String, Option<i128>)>,
    /// What is not written as it must be: the node in whose line that is.
    pub(crate) faults: Vec<usize>,
    /// The tracks and markers whose name another one before them has (LINE-02).
    pub(crate) twice: Vec<usize>,
    /// A time in it is longer than the engine counts.
    pub(crate) is_beyond: bool,
}

/// A `Track`, of Keys or of Clips (LINE-05).
#[derive(Debug)]
pub(crate) struct Track {
    /// The text of its name.
    pub(crate) name: String,
    /// Its line is where its type is.
    pub(crate) node: usize,
    /// Whether a `Key` and whether a `Clip` stands in it, also one that is not written as one.
    pub(crate) has_a_key: bool,
    pub(crate) has_a_clip: bool,
    pub(crate) keys: Vec<Key>,
    pub(crate) clips: Vec<Clip>,
}

impl Track {
    /// The number of each clip that computes, and its `fn` (LINE-40).
    pub(crate) fn functions(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let clips = self.clips.iter().enumerate();
        clips
            .filter(|of| of.1.computes)
            .map(|(k, clip)| (k, clip.source))
    }
}

/// The tracks that have the name of this one, itself among them, also those of another `Timeline` of the same name.
pub(crate) fn named_as(
    timelines: &[Timeline],
    (timeline, track): (usize, usize),
) -> impl Iterator<Item = &Track> {
    let name = &timelines[timeline].name;
    let part = &timelines[timeline].tracks[track].name;
    let of = timelines.iter().filter(move |of| of.name == *name);
    let tracks = of.flat_map(|of| &of.tracks);
    tracks.filter(move |track| track.name == *part)
}

/// `(Key time value :ease curve)`.
#[derive(Debug)]
pub(crate) struct Key {
    pub(crate) node: usize,
    pub(crate) time: Option<i128>,
    pub(crate) value: usize,
    pub(crate) ease: Option<Ease>,
}

/// The curve on the way to a `Key` (LINE-13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ease {
    In,
    Out,
    InOut,
}

impl Ease {
    fn of(word: &str) -> Option<Ease> {
        Some(match word {
            ":in" => Ease::In,
            ":out" => Ease::Out,
            ":in-out" => Ease::InOut,
            _ => return None,
        })
    }
}

/// `(Clip source time :until t :from t :fade-in t :fade-out t)`.
#[derive(Debug)]
pub(crate) struct Clip {
    pub(crate) node: usize,
    /// The leaf that names its source, or the `fn` that computes it (LINE-40).
    pub(crate) source: usize,
    pub(crate) computes: bool,
    pub(crate) time: Option<i128>,
    pub(crate) until: Option<i128>,
    pub(crate) from: Option<i128>,
    pub(crate) fade_in: Option<i128>,
    pub(crate) fade_out: Option<i128>,
}

/// A clip that holds at a place of its track (LINE-15).
#[derive(Debug, PartialEq)]
pub(crate) struct Showing {
    /// Its number in the track.
    pub(crate) clip: usize,
    /// The time in its source (LINE-16).
    pub(crate) time: i128,
    /// How much of its fades has gone or is still left, and how long they last (LINE-34).
    pub(crate) fades: Vec<[i128; 2]>,
}

/// What can stand at a place of a part of a `Timeline` (LINE-29).
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Time,
    Value,
    Name,
    /// The name of a source, or a `fn` (LINE-40).
    Source,
    Curve,
}

/// What stands at the places of a part with this head, and behind each of its words.
type Shape = (&'static [Place], &'static [(&'static str, Place)]);

fn shape(head: &str) -> Shape {
    const TIMES: [(&str, Place); 4] = [
        (":until", Place::Time),
        (":from", Place::Time),
        (":fade-in", Place::Time),
        (":fade-out", Place::Time),
    ];
    match head {
        "Key" => (&[Place::Time, Place::Value], &[(":ease", Place::Curve)]),
        "Clip" => (&[Place::Source, Place::Time], &TIMES),
        "Loop" => (&[Place::Time, Place::Time], &[]),
        _ => (&[Place::Name, Place::Time], &[]),
    }
}

/// A part that is written as its shape says: what stands at its places, and what behind its words.
struct Piece {
    node: usize,
    args: [usize; 2],
    options: Vec<(&'static str, usize)>,
}

/// The number that a row of the digits 0 to 9 stands for, up to [`MOST_SECONDS`]; none for anything else.
fn digits(text: &str) -> Option<i128> {
    if text.is_empty() || !text.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let digits = text.bytes().map(|digit| i128::from(digit - b'0'));
    Some(digits.fold(0, |number, digit| (10 * number + digit).min(MOST_SECONDS)))
}

/// The time that a leaf writes in a `Timeline`, in units of show time from its beginning: `m:ss`, `h:mm:ss`, each also
/// with fractions of a second, or a number of seconds (LINE-03). It is exact, but for what lies below one unit (LINE-35).
pub(crate) fn time_on(text: &str) -> Option<i128> {
    let is_a_number = leaf::kind(text) == Kind::Number;
    let is_negative = is_a_number && text.starts_with('-');
    let (clock, fraction) = match text.split_once('.') {
        Some((clock, fraction)) => (clock, Some(fraction)),
        None => (text, None),
    };
    let whole = match is_a_number {
        true => digits(clock.trim_start_matches('-'))?,
        false => {
            let mut parts = clock.split(':');
            let mut whole = digits(parts.next()?)?;
            let others: Vec<&str> = parts.collect();
            if !matches!(others.len(), 1 | 2) {
                return None;
            }
            for part in others {
                let part = digits(part).filter(|&of| part.len() == 2 && of < 60)?;
                whole = 60 * whole + part;
            }
            whole
        }
    };
    let below = match fraction {
        Some(fraction) => {
            digits(fraction)?;
            // A row of digits times the units of a second, from its last digit on: what goes over its first one is whole.
            let digits = fraction.bytes().rev();
            digits.fold(0, |over, digit| {
                (i128::from(digit - b'0') * SECOND + over) / 10
            })
        }
        None => 0,
    };
    let units = whole * SECOND + below;
    Some(if is_negative { -units } else { units })
}

/// Reads the parts of a `Timeline`.
struct Reader<'r, 'a> {
    tree: &'r Tree<'a>,
    faults: Vec<usize>,
    is_beyond: bool,
}

impl Reader<'_, '_> {
    fn is_blank(&self, node: usize) -> bool {
        self.tree.is_blank(node)
    }

    fn fits(&self, node: usize, place: Place) -> bool {
        let tree = self.tree;
        self.is_blank(node)
            || match place {
                Place::Time => tree.leaf(node).is_some() && tree.keyword(node).is_none(),
                Place::Value => tree.keyword(node).is_none(),
                Place::Name => tree.name(node).is_some(),
                Place::Source => tree.name(node).is_some() || tree.head(node) == Some("fn"),
                Place::Curve => tree.leaf(node).is_some_and(|word| Ease::of(word).is_some()),
            }
    }

    /// The piece of a form with one of these heads; none where it is written otherwise (LINE-29).
    fn piece(&self, node: usize, head: &str) -> Option<Piece> {
        let (places, words) = shape(head);
        let children = self.tree.children(node);
        let (args, rest) = children.get(1..)?.split_at_checked(places.len())?;
        let mut options: Vec<(&'static str, usize)> = Vec::new();
        for pair in rest.chunks(2) {
            let &[word, value] = pair else {
                return None;
            };
            let word = self.tree.leaf(word)?;
            let &(word, place) = words.iter().find(|of| of.0 == word)?;
            if options.iter().any(|of| of.0 == word) || !self.fits(value, place) {
                return None;
            }
            options.push((word, value));
        }
        let fits = args.iter().zip(places);
        let fits = fits.map(|(&node, &place)| self.fits(node, place));
        fits.min().unwrap_or(true).then(|| Piece {
            node,
            args: [args[0], args[1]],
            options,
        })
    }

    /// The same, and what is wrong with it: a leaf that writes no time (LINE-04), and any other form of it, unless a
    /// hole leaves that open (HOLE-02).
    fn piece_or_fault(&mut self, node: usize, head: Option<&str>) -> Option<Piece> {
        let piece = head.and_then(|head| Some((head, self.piece(node, head)?)));
        let Some((head, piece)) = piece else {
            let mut inside = self.tree.children(node).iter();
            if !inside.any(|&of| self.is_blank(of)) {
                self.faults.push(node);
            }
            return None;
        };
        let (places, words) = shape(head);
        let args = places.iter().zip(piece.args);
        let options = piece.options.iter().map(|&(word, value)| {
            let place = words.iter().find(|of| of.0 == word);
            (
                &place.expect("the piece has only words of its shape").1,
                value,
            )
        });
        for (&place, node) in args.chain(options) {
            if place == Place::Time && !self.is_blank(node) && self.time(node).is_none() {
                self.faults.push(node);
            }
        }
        Some(piece)
    }

    fn time(&mut self, node: usize) -> Option<i128> {
        let time = time_on(self.tree.leaf(node)?);
        self.is_beyond |= time.is_some_and(|time| time.abs() >= MOST_SECONDS * SECOND);
        time
    }

    fn track(&mut self, node: usize) -> Option<Track> {
        let tree = self.tree;
        let &[_, name, ref entries @ ..] = tree.children(node) else {
            self.faults.push(node);
            return None;
        };
        let head = |entry: usize| {
            tree.head(entry)
                .filter(|head| matches!(*head, "Key" | "Clip"))
        };
        let there: Vec<usize> = entries
            .iter()
            .copied()
            .filter(|&of| !self.is_blank(of))
            .collect();
        let has = |kind: &str| there.iter().any(|&entry| head(entry) == Some(kind));
        let mut track = Track {
            name: tree.text(name),
            node,
            has_a_key: has("Key"),
            has_a_clip: has("Clip"),
            keys: Vec::new(),
            clips: Vec::new(),
        };
        let is_of_neither = there.iter().any(|&entry| head(entry).is_none());
        let is_sound = match () {
            () if tree.name(name).is_none() && !self.is_blank(name) => false,
            () => !(is_of_neither || track.has_a_key && track.has_a_clip || entries.is_empty()),
        };
        if !is_sound {
            // What is wrong in one that is none has no fault of its own.
            self.faults.push(node);
        }
        let known = self.faults.len();
        for entry in there {
            let Some(piece) = head(entry).and_then(|kind| self.piece_or_fault(entry, Some(kind)))
            else {
                continue;
            };
            let option = |word: &str| piece.options.iter().find(|of| of.0 == word).map(|of| of.1);
            if head(entry) == Some("Key") {
                let ease = option(":ease").and_then(|word| tree.leaf(word));
                track.keys.push(Key {
                    node: piece.node,
                    time: self.time(piece.args[0]),
                    value: piece.args[1],
                    ease: ease.and_then(Ease::of),
                });
                continue;
            }
            let times = [":until", ":from", ":fade-in", ":fade-out"].map(option);
            let [until, from, fade_in, fade_out] = times.map(|of| self.time(of?));
            track.clips.push(Clip {
                node: piece.node,
                source: piece.args[0],
                computes: tree.head(piece.args[0]) == Some("fn"),
                time: self.time(piece.args[1]),
                until,
                from,
                fade_in,
                fade_out,
            });
            // LINE-39.
            for fade in [fade_in, fade_out].into_iter().flatten() {
                if fade < 0 {
                    self.faults.push(entry);
                }
            }
        }
        // LINE-20. Another clip may still come behind the last one (FIND-17).
        let may_go_on = entries.last().is_some_and(|&last| self.is_blank(last));
        let last = track.clips.last().filter(|_| !may_go_on);
        let last = last.map(|clip| tree.children(clip.node));
        let says =
            |word: &str| last.is_some_and(|of| of.iter().any(|&k| tree.leaf(k) == Some(word)));
        if says(":fade-out") && !says(":until") {
            self.faults.extend(track.clips.last().map(|clip| clip.node));
        }
        // LINE-06.
        let keys = track.keys.iter().map(|key| (key.node, key.time));
        let keys: Vec<_> = keys.collect();
        let clips = track.clips.iter().map(|clip| (clip.node, clip.time));
        let clips: Vec<_> = clips.collect();
        for entries in [keys, clips] {
            let timed = entries
                .into_iter()
                .filter_map(|(node, time)| Some((node, time?)));
            let timed: Vec<(usize, i128)> = timed.collect();
            let early = timed.windows(2).filter(|two| two[1].1 < two[0].1);
            self.faults.extend(early.map(|two| two[1].0));
        }
        if !is_sound {
            self.faults.truncate(known);
        }
        Some(track)
    }
}

impl Timeline {
    /// The `Timeline` of this name whose form this is.
    pub(crate) fn read(tree: &Tree<'_>, node: usize, name: &str) -> Timeline {
        let mut reader = Reader {
            tree,
            faults: Vec::new(),
            is_beyond: false,
        };
        let (mut tracks, mut loops, mut markers) = (Vec::new(), Vec::new(), Vec::new());
        let (mut named, mut twice, mut spans) = (Vec::new(), Vec::new(), Vec::new());
        for &part in &tree.children(node)[2..] {
            if reader.is_blank(part) {
                continue;
            }
            let head = tree.head(part);
            let head = head.filter(|head| matches!(*head, "Track" | "Loop" | "Marker"));
            // A head alone names nothing.
            let name = tree.children(part).get(1).map(|&name| tree.text(name));
            if let Some(name) = name
                .as_ref()
                .filter(|_| matches!(head, Some("Track" | "Marker")))
            {
                // Two that have no name yet may get two of them (FIND-17).
                if name != "_" && named.contains(name) {
                    twice.push(part);
                }
                named.push(name.clone());
            }
            if head == Some("Track") {
                tracks.extend(reader.track(part));
                continue;
            }
            let piece = reader.piece_or_fault(part, head);
            if let Some(name) = name.filter(|_| head == Some("Marker")) {
                let time = piece.and_then(|piece| reader.time(piece.args[1]));
                markers.push((name, time));
                continue;
            }
            let Some([first, second]) = piece.map(|piece| piece.args) else {
                continue;
            };
            let span = [reader.time(first), reader.time(second)];
            loops.push(span);
            // LINE-25.
            if let [Some(begins), Some(ends)] = span {
                let mut others = spans.iter();
                if ends <= begins || others.any(|&[b, e]: &[i128; 2]| b < ends && begins < e) {
                    reader.faults.push(part);
                }
                spans.push([begins, ends]);
            }
        }
        Timeline {
            node,
            name: name.to_string(),
            tracks,
            loops,
            markers,
            faults: reader.faults,
            twice,
            is_beyond: reader.is_beyond,
        }
    }

    /// The time of the marker of this number.
    pub(crate) fn marker(&self, marker: usize) -> i128 {
        sound(self.markers[marker].1)
    }

    /// The `Loop` in which a place lies.
    fn around(&self, place: i128) -> Option<[i128; 2]> {
        let loops = self.loops.iter().map(|&times| times.map(sound));
        let mut loops = loops.filter(|&[begins, ends]| begins <= place && place < ends);
        loops.next()
    }

    /// The head of a `playhead` at this place; where that lies in no `Loop`, there is nothing yet that `:leave` could
    /// lead out of (LINE-24).
    pub(crate) fn head_at(&self, at: i128, leaves: bool) -> Head {
        Head {
            at,
            leaves: leaves && self.around(at).is_some(),
            ..Head::default()
        }
    }

    /// Where a head that ran before a gap and runs in this tick, with these values of `:leave`, stands at the end of the
    /// gap: each `Loop` held it as often as the time brought it round (LAG-18), but where `:leave` was true on both sides,
    /// it was so all the time, and one that is shorter than a period holds nothing here, as in any tick (LINE-23).
    pub(crate) fn through(&self, head: Head, lapse: Lapse, leave: bool) -> Head {
        let (
            Head {
                mut at, mut leaves, ..
            },
            end,
        ) = (head, head.at + lapse.gap());
        let loops = self.loops.iter().map(|&times| times.map(sound));
        let holds = |[begins, ends]: &[i128; 2]| ends - begins >= lapse.beat;
        let mut loops: Vec<_> = loops.filter(holds).collect();
        if leave && head.leave {
            loops.clear();
        }
        loops.sort_unstable();
        for &[begins, ends] in &loops {
            if at < ends && ends <= end {
                if !(leaves && begins <= at) {
                    return Head {
                        at: begins + (end - begins) % (ends - begins),
                        leaves: false,
                        ..head
                    };
                }
                // Out at its end (LINE-24).
                (at, leaves) = (ends, false);
            }
        }
        let around = |place| {
            loops
                .iter()
                .find(|[begins, ends]| (*begins..*ends).contains(&place))
        };
        Head {
            at: end,
            leaves: leaves && around(end).is_some() && around(end) == around(at),
            ..head
        }
    }

    /// Where a head goes from here in a tick of this length (LINE-21): out of a `Loop` over its end only where `:leave`
    /// was true (LINE-24), else as far behind its beginning (LINE-23).
    pub(crate) fn moved(&self, before: Head, length: i128, leave: bool) -> Head {
        let (around, now) = (self.around(before.at), before.at + length);
        if let Some([begins, ends]) = around
            && now >= ends
            && !(before.leaves || leave)
        {
            return Head {
                at: begins + now - ends,
                leaves: false,
                ..before
            };
        }
        self.head_at(now, leave || before.leaves && self.around(now) == around)
    }
}

/// A time of a program without an error.
fn sound(time: Option<i128>) -> i128 {
    time.expect("the checker saw a time")
}

/// Where a `playhead` stands, whether its `:leave` was true since it is in the `Loop` in which it stands, and whether its
/// `:run` and its `:leave` were true in the last tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Head {
    pub(crate) at: i128,
    pub(crate) leaves: bool,
    pub(crate) runs: bool,
    pub(crate) leave: bool,
}

/// The place from which a tick that took this long came to another one: that of the tick before, unless a jump lies between
/// them (LINE-27). Behind a gap every step back is a jump (LAG-19).
pub(crate) fn came_from(before: Option<i128>, now: i128, lapse: Lapse) -> i128 {
    let is_near = |&before: &i128| match now - before {
        back if back < 0 => lapse.gap() == 0 && -back <= 4 * lapse.beat,
        on => on <= 4 * lapse.whole,
    };
    before.filter(is_near).unwrap_or(now - lapse.beat)
}

impl Showing {
    /// The shares of its picture or its sound, each rounded once (LINE-34).
    pub(crate) fn shares(&self) -> impl Iterator<Item = f32> {
        let fades = self.fades.iter();
        fades.map(|&[part, whole]| time::part_of(part, whole))
    }
}

impl Track {
    /// The Keys around a place: that which holds, and where a way leads to the next, also that (LINE-11, LINE-14).
    pub(crate) fn keys_at(&self, place: i128) -> (usize, Option<usize>) {
        // None stands earlier than one before it in the text (LINE-06).
        match self.keys.partition_point(|key| sound(key.time) <= place) {
            0 => (0, None),
            begun if begun < self.keys.len() => (begun - 1, Some(begun)),
            begun => (begun - 1, None),
        }
    }

    /// The share of the way from this Key to the next at which a place lies (LINE-33).
    pub(crate) fn share(&self, key: usize, place: i128) -> f32 {
        let [from, to] = [key, key + 1].map(|key| sound(self.keys[key].time));
        time::part_of(place - from, to - from)
    }

    /// The time before which a clip holds: that of its `:until`, else that at which the next one is there as a whole;
    /// none for the last one (LINE-15).
    fn end_of(&self, clip: usize) -> Option<i128> {
        self.clips[clip].until.or_else(|| {
            let next = self.clips.get(clip + 1)?;
            Some(sound(next.time) + next.fade_in.unwrap_or(0))
        })
    }

    /// The clips that hold at a place, in the order of the text (LINE-15 to LINE-19).
    pub(crate) fn clips_at(&self, place: i128) -> Vec<Showing> {
        let showing = self.clips.iter().enumerate().filter_map(|(k, clip)| {
            let (begins, ends) = (sound(clip.time), self.end_of(k));
            if place < begins || ends.is_some_and(|ends| ends <= place) {
                return None;
            }
            let (gone, left) = (place - begins, ends.map(|ends| ends - place));
            let fades = [(clip.fade_in, Some(gone)), (clip.fade_out, left)];
            let fades = fades.into_iter().filter_map(|(whole, part)| {
                let fade = [part?, whole?];
                (fade[0] < fade[1]).then_some(fade)
            });
            Some(Showing {
                clip: k,
                time: gone + clip.from.unwrap_or(0),
                fades: fades.collect(),
            })
        });
        showing.collect()
    }
}
