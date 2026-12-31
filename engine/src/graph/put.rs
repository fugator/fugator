//! What a hand puts into the score of a `Timeline` and takes out of it: a Key, a Clip, a loop, a marker, a track. Each is a
//! change of the text that the graph was made from (`edit`), beside which all else stays as it stands there.

use std::ops::Range;

use super::Graph;
use super::slide::{Form, Goal, Part, number_like, time_like};
use super::timeline::{Stretch, Timeline, Track};
use crate::edit::{Change, Refusal, Splice};
use crate::lexed::{Sort, pieces};

/// Something new in a score.
#[derive(Clone, Debug, PartialEq)]
pub enum New {
    /// A Key in the track with this number, with this value or else with that of the Key before it.
    Key(usize, Goal),
    /// A Clip in the track with this number that begins at this time, of the source of the Clip before it.
    Clip(usize, f64),
    /// A marker at this time, with a name that no other part has.
    Marker(f64),
    /// A loop from one time to another one.
    Loop(Stretch),
    /// A track with such a name, and one Key.
    Track,
}

/// A `Timeline` with the text in which it stands.
struct Written<'g> {
    text: &'g str,
    form: Form<'g>,
    timeline: &'g Timeline,
}

impl Written<'_> {
    /// A name with a number behind it that does not stand in the `Timeline` yet.
    fn name(&self, word: &str) -> String {
        let (first, last) = (self.form.pieces.first(), self.form.pieces.last());
        let whole = first
            .zip(last)
            .map_or("", |(a, b)| &self.text[a.start..b.end]);
        let names = (1..).map(|k| format!("{word}-{k}"));
        let mut names = names.filter(|name| !whole.contains(name.as_str()));
        names.next().unwrap_or_default()
    }

    /// A time that stands in the `Timeline`, as which one writes another one.
    fn a_time(&self) -> &str {
        let timeline = self.timeline;
        let markers = timeline.markers.iter().map(|of| (&of.range, 2));
        let loops = timeline.loops.iter().map(|of| (&of.range, 1));
        let keys = timeline.tracks.iter().flat_map(|of| &of.keys);
        let keys = keys.map(|of| (&of.range, 1));
        let clips = timeline.tracks.iter().flat_map(|of| &of.clips);
        let clips = clips.map(|of| (&of.range, 2));
        let time = |(range, place): (&Range<usize>, usize)| {
            let form = Form::of(self.text, range).ok()?;
            Some(&self.text[form.piece(place).ok()?])
        };
        let mut all = markers.chain(loops).chain(keys).chain(clips);
        all.find_map(time).unwrap_or("0:00")
    }

    /// Puts a part behind the last one of its kind, or behind all where there is none.
    fn puts(&self, last: Option<&Range<usize>>, part: &str) -> Result<Splice, Refusal> {
        // Behind the name, where nothing else stands there.
        let last = last.or(self.form.pieces.get(1..).and_then(<[_]>::last));
        let last = last.ok_or(Refusal::Place)?;
        let is_the_name = self.form.pieces.get(1) == Some(last);
        let apart = if is_the_name {
            " "
        } else {
            before(self.text, last.start)
        };
        Ok(behind(self.text, last, apart, part))
    }
}

/// The space before this place of the text.
pub(crate) fn before(text: &str, at: usize) -> &str {
    &text[text[..at].trim_end().len()..at]
}

/// Puts a form behind another one, so far apart. A comment beside that one stays there.
pub(crate) fn behind(text: &str, last: &Range<usize>, apart: &str, form: &str) -> Splice {
    let next = pieces(&text[last.end..]).into_iter().next();
    let is_beside = |(of, sort): &(Range<usize>, Sort)| {
        *sort == Sort::Comment && !text[last.end..last.end + of.start].contains('\n')
    };
    let (at, text) = match next.filter(is_beside) {
        Some((comment, _)) => {
            let line = text[..last.start].rfind('\n').map_or(0, |at| at + 1);
            let column = text[line..last.start].chars().count();
            let space = " ".repeat(column);
            (last.end + comment.end, format!("\n{space}{form}"))
        }
        None => (last.end, format!("{apart}{form}")),
    };
    Splice {
        range: at..at,
        text,
    }
}

/// Before which of the Keys or Clips of a track, finished or not, a new one stands with this time: behind all that are not
/// later (LINE-06).
fn place(track: &Track, time: f64) -> usize {
    let last = track.times.iter().rposition(|(at, _)| *at <= time);
    last.map_or(0, |last| last + 1)
}

/// How many of these forms stand before that place.
fn count<'f>(track: &Track, place: usize, forms: impl Iterator<Item = &'f Range<usize>>) -> usize {
    let begin = place
        .checked_sub(1)
        .map_or(0, |last| track.times[last].1.end);
    forms.take_while(|of| of.start < begin).count()
}

/// Puts a form at that place. It stands apart from the others as they do from each other.
fn among(text: &str, track: &Track, place: usize, form: &str) -> Option<Splice> {
    let forms: Vec<&Range<usize>> = track.times.iter().map(|(_, of)| of).collect();
    let is_inside = |k: &usize| (1..forms.len()).contains(k);
    let mut nears = [place, place.saturating_sub(1), place + 1].into_iter();
    let apart = nears.find(is_inside).map(|k| before(text, forms[k].start));
    let apart = apart.unwrap_or(" ");
    Some(match forms.get(place) {
        Some(of) => Splice {
            range: of.start..of.start,
            text: format!("{form}{apart}"),
        },
        None => behind(text, forms.last()?, apart, form),
    })
}

/// Takes these bytes out of the text, with the space before them: but not the end of a comment where nothing else ends its
/// line, and no space that holds two words apart.
pub(crate) fn without(text: &str, range: Range<usize>) -> Splice {
    let before = pieces(&text[..range.start]).pop();
    let behind = text[range.end..].trim_start_matches(' ');
    let ends_a_line = behind.starts_with(['\r', '\n']);
    let is_close = |of: char| !of.is_whitespace() && !")]};".contains(of);
    let is_between = text[range.end..].starts_with(is_close);
    let is_apart = |of: char| of.is_whitespace() || "([{".contains(of);
    let holds = is_between && !text[..range.start].ends_with(is_apart);
    let range = match before {
        _ if is_between => range,
        Some((before, sort)) if sort != Sort::Comment || ends_a_line => before.end..range.end,
        _ => range.start..text.len() - behind.len(),
    };
    Splice {
        range,
        text: if holds { " " } else { "" }.to_string(),
    }
}

impl Graph {
    /// Puts something new into the `Timeline` at this node. The other one is which part of the score it is then.
    pub fn put_in(&self, text: &str, node: usize, new: &New) -> Result<(Change, Part), Refusal> {
        let timeline = self.timeline(node).ok_or(Refusal::Place)?;
        let form = Form::of(text, &self.nodes[node].range)?;
        let whole = Written {
            text,
            form,
            timeline,
        };
        let time = |time: f64| time_like(time, whole.a_time());
        let track = |track: usize| timeline.tracks.get(track).ok_or(Refusal::Place);
        let (splice, part) = match new {
            New::Key(number, goal) => {
                let track = track(*number)?;
                let (keys, place) = (&track.keys, place(track, goal.time));
                let next = count(track, place, keys.iter().map(|key| &key.range));
                let like = keys.get(next.saturating_sub(1)).ok_or(Refusal::Place)?;
                let form = Form::of(text, &like.range)?;
                let [time, value] = [form.piece(1)?, form.piece(2)?].map(|range| &text[range]);
                let value = match goal.value.filter(|_| like.number.is_some()) {
                    Some(goal) => number_like(goal, value),
                    None => value.to_string(),
                };
                let key = format!("(Key {} {value})", time_like(goal.time, time));
                (among(text, track, place, &key), Part::Key(*number, next))
            }
            New::Clip(number, from) => {
                let track = track(*number)?;
                let (clips, place) = (&track.clips, place(track, *from));
                let next = count(track, place, clips.iter().map(|clip| &clip.range));
                let like = clips.get(next.saturating_sub(1)).ok_or(Refusal::Place)?;
                let form = Form::of(text, &like.range)?;
                let [source, time] = [form.piece(1)?, form.piece(2)?].map(|range| &text[range]);
                let clip = format!("(Clip {source} {})", time_like(*from, time));
                (among(text, track, place, &clip), Part::Clip(*number, next))
            }
            New::Marker(at) => {
                let marker = format!("(Marker {} {})", whole.name("marker"), time(*at));
                let last = timeline.markers.last().map(|of| &of.range);
                let part = Part::Marker(timeline.markers.len());
                (Some(whole.puts(last, &marker)?), part)
            }
            New::Loop(of) => {
                let stretch = format!("(Loop {} {})", time(of.from), time(of.to));
                let last = timeline.loops.last().map(|of| &of.range);
                let part = Part::Loop(timeline.loops.len());
                (Some(whole.puts(last, &stretch)?), part)
            }
            New::Track => {
                let track = format!("(Track {} (Key {} 0.0))", whole.name("track"), time(0.0));
                let last = timeline.tracks.last().map(|of| &of.range);
                let part = Part::Track(timeline.tracks.len());
                (Some(whole.puts(last, &track)?), part)
            }
        };
        let splice = splice.ok_or(Refusal::Place)?;
        Ok((self.as_a_score(text, node, vec![splice])?, part))
    }

    /// Takes a part out of the `Timeline` at this node, or how a Clip comes or goes. The last one of a track stays, as a track
    /// without any is none (LINE-05), and so does the last one of all, as in a `Timeline` without any there is no score into
    /// which one could put another. What the program reads stays as well (LINE-28).
    pub fn drop_part(&self, text: &str, node: usize, part: Part) -> Result<Change, Refusal> {
        let timeline = self.timeline(node).ok_or(Refusal::Place)?;
        let range = timeline.form_of(part).ok_or(Refusal::Place)?;
        let whole = Form::of(text, &self.nodes[node].range)?;
        // Its head and its name stand before what a form has in it.
        let count = |form: &Form| form.pieces.len().saturating_sub(2);
        let count = match part {
            Part::FadeIn(..) | Part::FadeOut(..) => {
                let time = timeline.time_of(part).ok_or(Refusal::Place)?;
                let takes = timeline.fades(part, time).filter(|takes| *takes > 0.0);
                let by = takes.ok_or(Refusal::Place)?;
                let time = match part {
                    Part::FadeIn(..) => time - by,
                    _ => time + by,
                };
                return self.slide(text, node, part, Goal { time, value: None });
            }
            Part::Key(track, _)
            | Part::Clip(track, _)
            | Part::ClipBegin(track, _)
            | Part::ClipEnd(track, _) => count(&Form::of(text, &timeline.tracks[track].range)?),
            Part::Track(_)
            | Part::Loop(_)
            | Part::LoopBegin(_)
            | Part::LoopEnd(_)
            | Part::Marker(_) => count(&whole),
        };
        if count < 2 {
            return Err(Refusal::Last);
        }
        if let Part::Track(_) | Part::Marker(_) = part {
            let form = Form::of(text, &range)?;
            let [timeline, name] = [whole.piece(1)?, form.piece(1)?].map(|of| &text[of]);
            let name = format!("{timeline}.{name}");
            let reads = |(of, sort): (Range<usize>, Sort)| {
                let is_said = matches!(sort, Sort::Comment | Sort::String);
                !is_said && text[of].rsplit('/').next() == Some(&name)
            };
            if pieces(text).into_iter().any(reads) {
                return Err(Refusal::Read(name));
            }
        }
        self.as_a_score(text, node, vec![without(text, range)])
    }
}
