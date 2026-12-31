//! The types of the Keys of a `Timeline` (`95-timeline`) and of the forms that read one.

use super::types::{ANY, BOOL, DURATION, Type};
use super::waiting::Later;
use super::{Checker, MISFIT, SIGNATURES};
use crate::scope::{Common, Reader, Role, TimelineRead};
use crate::timeline::{Clip, Track, named_as};

/// What has a type before anything reads it, which nothing that reads it changes (SRC-25, LINE-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnTop {
    /// The Control of this number.
    Control(usize),
    /// The track of this number in the `Timeline` of this one.
    Track(usize, usize),
}

impl<'t> Checker<'t, '_> {
    pub(super) fn track(&self, timeline: usize, track: usize) -> &'t Track {
        &self.scoped.outside.timelines[timeline].tracks[track]
    }

    /// All tracks, none of which has a type yet.
    pub(super) fn begin_with_the_tracks(&mut self) -> Vec<OnTop> {
        let timelines = self.scoped.outside.timelines.iter();
        self.tracks = timelines.map(|of| vec![None; of.tracks.len()]).collect();
        let timelines = self.tracks.iter().enumerate();
        let tracks = timelines.flat_map(|(k, of)| (0..of.len()).map(move |n| OnTop::Track(k, n)));
        tracks.collect()
    }

    /// The Controls and tracks that this one reads and that have no type yet.
    pub(super) fn read_on_top(&self, of: OnTop) -> Vec<OnTop> {
        if self.type_on_top(of).is_some() {
            return Vec::new();
        }
        let scoped = self.scoped;
        let nodes = match of {
            OnTop::Control(control) => vec![scoped.outside.sources.controls[control].node],
            OnTop::Track(k, n) => {
                let track = self.track(k, n);
                let values = track.keys.iter().map(|key| key.value);
                values.chain(track.functions().map(|of| of.1)).collect()
            }
        };
        let inside = nodes.into_iter().flat_map(|node| node..scoped.ends[node]);
        let read = inside.filter_map(|id| match &scoped.roles[id] {
            Role::Read(read) => {
                let output = scoped.outside.reads[*read].output?;
                self.control_of(output).map(OnTop::Control)
            }
            Role::Reads(TimelineRead {
                by: Reader::Track,
                of: Some((k, n)),
                ..
            }) => Some(OnTop::Track(*k, *n)),
            _ => None,
        });
        read.collect()
    }

    pub(super) fn type_on_top(&self, of: OnTop) -> Option<Type> {
        match of {
            OnTop::Control(control) => self.controls[control],
            OnTop::Track(k, n) => self.tracks[k][n],
        }
    }

    /// The type of a track: all its Keys have one, which nothing outside of them fixes (LINE-07), and so has what the `fn` of
    /// its Clips give (LINE-49).
    pub(super) fn type_of_a_track(&mut self, timeline: usize, track: usize) -> Type {
        let track = self.track(timeline, track);
        if track.keys.is_empty() && track.functions().next().is_none() {
            return ANY;
        }
        let before = self.met_so_far();
        let of = self.types.var(self.line(track.node));
        for key in &track.keys {
            self.walk_these([key.value]);
            self.expect(of, self.typ(key.value), key.value, MISFIT);
        }
        let computes = self.types.function(&[DURATION], of);
        for (_, function) in track.functions() {
            self.walk_these([function]);
            self.expect(computes, self.typ(function), function, MISFIT);
        }
        self.meet_since(before.names, track.node);
        if self.types.has_function(of) {
            self.leave_open_at(track.node, SIGNATURES);
            return ANY;
        }
        self.fixed_alone(of, track.node, before);
        of
    }

    /// What a form gives that reads a `Timeline` (LINE-09, LINE-17, LINE-18, LINE-21, LINE-26). Where it names nothing
    /// that it can read, nobody looks at the rest (LINE-28).
    pub(super) fn reads_a_timeline(&mut self, id: usize, reading: &TimelineRead) -> Type {
        let args = &reading.args;
        let named = reading.of;
        let gives = self.gives_of_a_timeline(id, reading);
        if named.is_none() {
            let args: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
            self.give_up(&args);
        } else if !reading.fits {
            self.miscalled(id, args);
        } else if reading.by == Reader::Playhead {
            for &arg in args {
                let want = match reading.to == Some(arg) {
                    true => self.option(DURATION),
                    false => BOOL,
                };
                self.expect(want, self.typ(arg), arg, MISFIT);
            }
        } else {
            for &arg in args {
                let want = match reading.otherwise == Some(arg) {
                    true if reading.may_be_of_clips => ANY,
                    true => gives,
                    false => DURATION,
                };
                self.expect(want, self.typ(arg), arg, MISFIT);
            }
        }
        let computes = self.types.function(&[DURATION], gives);
        for &(_, function) in &reading.clips {
            self.expect(computes, self.typ(function), function, MISFIT);
        }
        // LINE-50.
        if let (Reader::Track, Some((k, n))) = (reading.by, named) {
            let track = self.track(k, n);
            let blends = |clip: &Clip| {
                let mut times = [clip.fade_in, clip.fade_out].into_iter().flatten();
                times.any(|time| time != 0)
            };
            if track.keys.is_empty() && track.clips.iter().any(blends) {
                self.soon(Later::Lifted {
                    of: gives,
                    node: id,
                });
                self.soon(Later::Needs {
                    interface: self.scoped.common(Common::Lerp),
                    of: gives,
                    node: id,
                });
            }
        }
        gives
    }

    /// The type of what it gives.
    fn gives_of_a_timeline(&mut self, id: usize, reading: &TimelineRead) -> Type {
        match (reading.by, reading.of) {
            (Reader::Playhead, _) => DURATION,
            (Reader::Passed, _) => BOOL,
            (_, None) => ANY,
            // Of two of one name nothing says which is meant (TYPE-36).
            (Reader::Track, Some(of))
                if named_as(&self.scoped.outside.timelines, of).count() > 1 =>
            {
                ANY
            }
            (Reader::Track, Some((k, n))) => {
                let of = self.tracks[k][n].unwrap_or(ANY);
                // What a hole in it leaves open can still become anything (LINE-07): what reads the track does not say what.
                match self.types.has_open(of) {
                    true => ANY,
                    // It does not stand for the one that the walk through the track has met.
                    false => self.types.now(of),
                }
            }
            (Reader::Texture, _) => self.type_of_a_picture(),
            (Reader::Audio, _) => self.sound(id),
        }
    }
}
