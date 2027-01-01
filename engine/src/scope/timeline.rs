//! `Timeline` (`95-timeline`): how its declaration is written, what the forms name that read one, and what the checker
//! finds on both without types.
//!
//! The model is not determined at a `Timeline` without a name or below the top level, and at a reader with a hole in
//! place of the name (box `library`).

use std::ops::Range;

use super::{Context, Role, Scoped, Step, Walk};
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Clips, Tree};
use crate::time::LONG;
use crate::timeline::{Clip, Timeline, Track};

/// The kinds of sources that a `Clip` shows (LINE-30).
const CLIPS: [&str; 3] = ["Image", "Video", "Sound"];

/// A form that reads a `Timeline`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reader {
    /// `(track t.s k)` (LINE-09).
    Track,
    /// `(texture t.s k)` (LINE-17).
    Texture,
    /// `(audio t.s k)` (LINE-18).
    Audio,
    /// `(playhead t :run c :to x :leave c)` (LINE-21).
    Playhead,
    /// `(passed? t.m k)` (LINE-26).
    Passed,
}

impl Reader {
    /// One that reads nothing else.
    pub(super) fn of(head: &str) -> Option<Reader> {
        Some(match head {
            "track" => Reader::Track,
            "playhead" => Reader::Playhead,
            "passed?" => Reader::Passed,
            _ => return None,
        })
    }

    /// Whether it reads a track.
    pub(crate) fn reads_a_track(self) -> bool {
        matches!(self, Reader::Track | Reader::Texture | Reader::Audio)
    }

    /// Whether it reads what comes from outside, as from a source, and not only what the `Timeline` says (PURE-49).
    pub(super) fn is_like_a_source(self) -> bool {
        matches!(self, Reader::Texture | Reader::Audio)
    }

    /// Whether it holds a place until the next tick.
    pub(crate) fn has_state(self) -> bool {
        matches!(self, Reader::Playhead | Reader::Passed)
    }
}

impl Scoped {
    /// The form that reads a track, where this is the `fn` of a clip that stands beside it (LINE-41).
    pub(crate) fn reader_beside(&self, tree: &Tree<'_>, function: usize) -> Option<usize> {
        let reader = tree.parent(function)?;
        let clips = tree.clips(reader)?;
        clips.iter().any(|of| of.1 == function).then_some(reader)
    }

    /// Whether some `fn` of a clip in a `Timeline` holds this node: it computes where its track is read, beside each form
    /// that reads it, and not where it is written (LINE-41).
    pub(crate) fn is_of_a_clip(&self) -> impl Fn(usize) -> bool + use<> {
        let tracks = self.outside.timelines.iter().flat_map(|of| &of.tracks);
        let functions = tracks.flat_map(Track::functions);
        let mut inside: Vec<Range<usize>> = functions.map(|(_, of)| of..self.ends[of]).collect();
        inside.sort_unstable_by_key(|of| of.start);
        move |node| {
            let after = inside.partition_point(|of| of.start <= node);
            after.checked_sub(1).is_some_and(|k| node < inside[k].end)
        }
    }
}

/// What such a form reads, and where.
#[derive(Clone, Debug)]
pub(crate) struct TimelineRead {
    pub(crate) by: Reader,
    /// The `Timeline` among [`Outside::timelines`](crate::port::Outside), and the number of its track or its marker; none
    /// where the form names nothing that it can read.
    pub(crate) of: Option<(usize, usize)>,
    /// Whether the name is that of a track, also of one that the form cannot read.
    pub(crate) names_a_track: bool,
    /// The expressions behind the name.
    pub(crate) args: Vec<usize>,
    /// Those of them that stand behind `:run`, `:to` and `:leave` of a `playhead`.
    pub(crate) run: Option<usize>,
    pub(crate) to: Option<usize>,
    pub(crate) leave: Option<usize>,
    /// Whether they are those that it takes.
    pub(crate) fits: bool,
    /// What stands behind the `:else` of a track of Clips (LINE-45), and whether only a hole may still make it one (FIND-17).
    pub(crate) otherwise: Option<usize>,
    pub(crate) may_be_of_clips: bool,
    /// The number of each clip of the track that computes, and its `fn` as it stands beside this form (LINE-41).
    pub(crate) clips: Vec<(usize, usize)>,
}

impl Walk<'_, '_> {
    /// Notes a `Timeline` on the top level before the walk begins.
    pub(super) fn timeline(&mut self, node: usize, children: &[usize]) {
        let Some(name) = children.get(1).and_then(|&name| self.name(name)) else {
            return;
        };
        let timeline = Timeline::read(self.tree, node, name);
        self.out.outside.timelines.push(timeline);
    }

    /// `(Timeline name part…)` on the top level where the walk meets it: the values of its Keys are expressions there.
    pub(super) fn timeline_form(&mut self, node: usize, context: Context) {
        let timelines = &self.out.outside.timelines;
        let Some(timeline) = timelines.iter().position(|of| of.node == node) else {
            return self.hole(node, part::LIBRARY);
        };
        let of = &timelines[timeline];
        let name = of.name.clone();
        let values = of.tracks.iter().flat_map(|track| {
            let values = track.keys.iter().map(|key| key.value);
            values.chain(track.functions().map(|(_, function)| function))
        });
        let mut values: Vec<usize> = values.collect();
        values.sort_unstable();
        let (faults, twice, is_beyond) = (of.faults.clone(), of.twice.clone(), of.is_beyond);
        let clips = of.tracks.iter().flat_map(|track| &track.clips);
        let sources = clips.filter(|clip| !clip.computes);
        let sources: Vec<usize> = sources.map(|clip| clip.source).collect();
        for fault in faults {
            self.found("E-TIMELINE-01", self.line(fault));
        }
        for part in twice {
            self.found("E-NAME-02", self.line(part));
        }
        if is_beyond {
            self.unstated_at(node, LONG);
        }
        for source in sources {
            self.source_of_a_clip(source);
        }
        self.out.outside.sources.declared.push((node, name));
        self.out.roles[node] = Role::Source(None);
        self.children(node, &values, context);
    }

    /// LINE-30.
    fn source_of_a_clip(&mut self, source: usize) {
        let Some(name) = self.name(source) else {
            return;
        };
        let outside = &self.out.outside;
        let kind = outside.sources.device(name).map(|of| of.kind.name);
        if kind.is_some_and(|kind| CLIPS.contains(&kind)) {
            return;
        }
        match outside.declared.get(name) {
            // Nobody knows what it brings.
            Some(false) => self.open_at(source, part::LIBRARY),
            _ if !self.may_be_brought(source) => {
                let clip = self.tree.parent(source).expect("a clip");
                self.found("E-DATEI-03", self.line(clip));
            }
            _ => {}
        }
    }

    /// Whether `texture` or `audio` reads a `Timeline` here, and not a source (LINE-38).
    pub(super) fn is_meant_on_a_timeline(&self, name: usize) -> bool {
        let Some(text) = self.leaf(name) else {
            return false;
        };
        if !matches!(leaf::kind(text), Kind::Name | Kind::FieldPath) {
            return false;
        }
        let (name, part) = text.split_once('.').unwrap_or((text, ""));
        let mut timelines = self.out.outside.timelines.iter();
        (!part.is_empty() || timelines.any(|of| of.name == name)) && !self.has_a_binding(name)
    }

    /// A form that reads a `Timeline`.
    pub(super) fn reads_a_timeline(
        &mut self,
        node: usize,
        by: Reader,
        children: &[usize],
        context: Context,
    ) {
        let name = children.get(1).copied();
        let given = children.get(2..).unwrap_or_default();
        let hole = name.filter(|&name| self.is_a_hole(name));
        if let Some(hole) = hole {
            self.out.blanks.insert(hole);
            let place = self.place(hole);
            self.out.effects.holes.push(place);
            self.open_at(node, part::LIBRARY);
        }
        let of = name.and_then(|name| self.read_by(by, &self.tree.text(name)));
        // LINE-28.
        let may_come = || name.is_some_and(|name| self.may_come(by, &self.tree.text(name)));
        if of.is_none()
            && hole.is_none()
            && !may_come()
            && !self.may_be_brought(name.unwrap_or(node))
        {
            self.found("E-TIMELINE-02", self.line(node));
        }
        // LINE-10.
        let has_no_place = given.is_empty() && !by.has_state();
        if of.is_some() && has_no_place {
            self.found("E-FORM-03", self.line(node));
        }
        let options = match by {
            Reader::Playhead => self.options_of_a_playhead(given),
            _ => (has_no_place || given.len() == 1).then(Default::default),
        };
        let clips = of.filter(|_| by == Reader::Track);
        let is_of_clips = clips.is_some_and(|of| self.is_of_clips(of));
        let may_be_of_clips = clips.is_some_and(|of| self.may_be_of_clips(of));
        // Which of two tracks with one name is meant nothing says, and only that is to be reported (TYPE-36). The model lets the
        // first one say whether an `:else` belongs there.
        if clips.is_some() && self.has_a_twin_of_another_kind(&self.tree.text(name.unwrap_or(node)))
        {
            self.unstated_at(node, part::FAULT);
        }
        let otherwise = match *given {
            [_, word, value] if self.leaf(word) == Some(":else") => {
                (is_of_clips || may_be_of_clips).then_some(value)
            }
            _ => None,
        };
        // LINE-46.
        let options = options.filter(|_| !is_of_clips || has_no_place);
        let fits = options.is_some() || otherwise.is_some();
        let args: Vec<usize> = match (by, options) {
            // A keyword that stands where a value does is one, which has the wrong type.
            (Reader::Playhead, Some(options)) if of.is_some() => {
                let mut args: Vec<usize> = options.into_iter().flatten().collect();
                args.sort_unstable();
                args
            }
            (_, Some(_)) if of.is_some() => given.to_vec(),
            _ => {
                let args = given.iter().copied();
                args.filter(|&arg| self.keyword(arg).is_none()).collect()
            }
        };
        let [run, to, leave] = options.unwrap_or_default();
        let clips = self.functions_of(node, of.filter(|_| by.reads_a_track() && !given.is_empty()));
        let functions: Vec<usize> = clips.iter().map(|of| of.1).collect();
        self.out.roles[node] = Role::Reads(TimelineRead {
            by,
            of,
            names_a_track: name.is_some_and(|name| self.names_a_track(&self.tree.text(name))),
            args: args.clone(),
            run,
            to,
            leave,
            fits,
            otherwise,
            may_be_of_clips,
            clips,
        });
        if by.has_state() {
            self.site(node, context);
        }
        self.steps.push(Step::Leave(node));
        if !functions.is_empty() {
            self.steps.push(Step::OnTopDone);
            let functions = functions.into_iter().rev();
            self.steps
                .extend(functions.map(|function| Step::Enter(function, context)));
            self.steps.push(Step::OnTop);
        }
        let args = args.into_iter().rev();
        self.steps.extend(args.map(|arg| Step::Enter(arg, context)));
    }

    /// The `fn` of each clip of this track, as they stand beside the form that reads it; where they do not yet, that is
    /// noted.
    fn functions_of(&mut self, node: usize, of: Option<(usize, usize)>) -> Vec<(usize, usize)> {
        if let Some(clips) = self.tree.clips(node) {
            return clips.to_vec();
        }
        let track = of.map(|(k, n)| &self.out.outside.timelines[k].tracks[n]);
        let functions = track.map(|track| (track.node, track.functions().collect::<Vec<_>>()));
        if let Some((track, functions)) = functions.filter(|of| !of.1.is_empty()) {
            self.out.clips.insert(node, Clips { track, functions });
        }
        Vec::new()
    }

    /// What stands behind `:run`, `:to` and `:leave` of a `playhead`; none where it takes something of it not (DEFOP-34).
    fn options_of_a_playhead(&self, given: &[usize]) -> Option<[Option<usize>; 3]> {
        let mut options = [None; 3];
        for (word, value) in self.tree.pairs(given)? {
            let place = [":run", ":to", ":leave"]
                .iter()
                .position(|of| *of == word)?;
            if options[place].replace(value).is_some() {
                return None;
            }
        }
        Some(options)
    }

    /// Whether this track has Clips and no Keys (LINE-43).
    fn is_of_clips(&self, (timeline, track): (usize, usize)) -> bool {
        let track = &self.out.outside.timelines[timeline].tracks[track];
        track.keys.is_empty() && !track.clips.is_empty()
    }

    /// Whether a hole in this track may become a `Clip`: no `Key` and no `Clip` stands in it yet.
    fn may_be_of_clips(&self, (timeline, track): (usize, usize)) -> bool {
        let track = &self.out.outside.timelines[timeline].tracks[track];
        let entries = &self.tree.children(track.node)[2..];
        let has_a_hole = entries.iter().any(|&entry| self.is_a_hole(entry));
        !track.has_a_key && !track.has_a_clip && has_a_hole
    }

    /// Whether some of the tracks with this name have an `:else` and others none (LINE-46).
    fn has_a_twin_of_another_kind(&self, text: &str) -> bool {
        let Some((name, part)) = text.split_once('.') else {
            return false;
        };
        let timelines = self.out.outside.timelines.iter().enumerate();
        let mut kinds = timelines
            .filter(|(_, of)| of.name == name)
            .flat_map(|(k, of)| (0..of.tracks.len()).map(move |track| (k, track)))
            .filter(|&(k, track)| self.out.outside.timelines[k].tracks[track].name == part)
            .map(|of| self.is_of_clips(of) || self.may_be_of_clips(of));
        let first = kinds.next();
        kinds.any(|kind| Some(kind) != first)
    }

    /// The `Timeline` and the part of it that this form can read under this name (LINE-28).
    fn read_by(&self, by: Reader, text: &str) -> Option<(usize, usize)> {
        let (name, part) = text.split_once('.').unwrap_or((text, ""));
        let timelines = self.out.outside.timelines.iter().enumerate();
        let mut named = timelines.filter(|(_, of)| match by {
            Reader::Playhead => of.name == text,
            _ => of.name == name && text.contains('.'),
        });
        named.find_map(|(k, of)| {
            let part = match by {
                Reader::Playhead => Some(0),
                Reader::Passed => of.markers.iter().position(|marker| marker.0 == part),
                _ => {
                    let reads = |track: &Track| track.name == part && self.can_read(by, track);
                    of.tracks.iter().position(reads)
                }
            };
            Some((k, part?))
        })
    }

    fn names_a_track(&self, text: &str) -> bool {
        let timelines = &self.out.outside.timelines;
        text.split_once('.').is_some_and(|(name, part)| {
            let mut named = timelines.iter().filter(|of| of.name == name);
            named.any(|of| of.tracks.iter().any(|track| track.name == part))
        })
    }

    /// Whether a hole in the `Timeline` of this name may become the part that this form reads: a whole entry, or the name
    /// of one (FIND-17).
    fn may_come(&self, by: Reader, text: &str) -> bool {
        let Some((name, part)) = text.split_once('.') else {
            return false;
        };
        let mut timelines = self.out.outside.timelines.iter();
        let of = timelines.find(|of| of.name == name);
        let entries = of.map(|of| &self.tree.children(of.node)[2..]);
        let mut entries = entries.filter(|_| !part.is_empty()).into_iter().flatten();
        entries.any(|&entry| self.is_a_hole(entry))
            || of.is_some() && self.read_by(by, &format!("{name}._")).is_some()
    }

    /// Whether a form reads such a track: `track` one of Keys or of clips that all compute (LINE-43), `texture` one of pictures
    /// and `audio` one of sounds. One that holds both is not written as it must be, and that is its only finding (LINE-05,
    /// LINE-28).
    fn can_read(&self, by: Reader, track: &Track) -> bool {
        let gives: &[&str] = match by {
            Reader::Texture => &["Image", "Video"],
            Reader::Audio => &["Video", "Sound"],
            _ => {
                let computes = |of: &Clip| of.computes || self.is_a_hole(of.source);
                return track.has_a_key
                    || !track.has_a_clip
                    || track.functions().next().is_some() && track.clips.iter().all(computes);
            }
        };
        let sources = &self.out.outside.sources;
        (track.has_a_clip || !track.has_a_key)
            && track.clips.iter().all(|clip| {
                let device = self.name(clip.source).and_then(|name| sources.device(name));
                let kind = device.map(|of| of.kind.name);
                kind.is_none_or(|kind| !CLIPS.contains(&kind) || gives.contains(&kind))
            })
    }

    /// LINE-53: the `fn` of a clip reads the track in which it stands, also through an operator or another track, whose `fn`
    /// stand beside the form that reads it.
    pub(super) fn clips_that_read_their_track(&mut self) {
        let timelines = &self.out.outside.timelines;
        let mut found = Vec::new();
        for of in timelines {
            for track in of
                .tracks
                .iter()
                .filter(|of| of.functions().next().is_some())
            {
                let reads_it = |role: &Role| {
                    let Role::Reads(reading) = role else {
                        return false;
                    };
                    let of_it = reading.of.filter(|_| reading.by.reads_a_track());
                    of_it.is_some_and(|(k, n)| {
                        let (there, read) = (&timelines[k], &timelines[k].tracks[n]);
                        there.name == of.name && read.name == track.name
                    })
                };
                let on_it = self.out.reaching(|_, role| reads_it(role));
                for (_, function) in track.functions() {
                    let mut inside = function..self.out.ends[function];
                    if inside.any(|k| {
                        reads_it(&self.out.roles[k]) || self.named_at(k).is_some_and(|of| on_it[of])
                    }) {
                        found.push(function);
                    }
                }
            }
        }
        for function in found {
            self.found("E-KAUSAL-01", self.line(function));
        }
    }

    /// What the whole program shows of the Keys: a value that is not free of its surroundings (LINE-08), and one that
    /// reads a track (LINE-37).
    pub(super) fn values_of_keys(&mut self) {
        let timelines = self.out.outside.timelines.iter();
        let tracks = timelines.flat_map(|of| &of.tracks);
        let keys = tracks.flat_map(|track| &track.keys);
        let keys: Vec<(usize, usize)> = keys.map(|key| (key.node, key.value)).collect();
        if keys.is_empty() {
            return;
        }
        let needing = self.needing_their_place();
        let is_a_track = |role: &Role| matches!(role, Role::Reads(of) if of.by == Reader::Track);
        let on_a_track = self.out.reaching(|_, role| is_a_track(role));
        let mut found = Vec::new();
        for (key, value) in keys {
            if self.is_bound_to_its_place(value, &needing) {
                found.push(key);
            }
            let mut inside = value..self.out.ends[value];
            if inside.any(|k| {
                is_a_track(&self.out.roles[k]) || self.named_at(k).is_some_and(|of| on_a_track[of])
            }) {
                found.push(key);
            }
        }
        for key in found {
            self.found("E-FREI-01", self.line(key));
        }
    }
}
