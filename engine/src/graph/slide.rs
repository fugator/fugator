//! What a hand moves in the score of a `Timeline`: a Key, a Clip, a loop or a marker along the scale, the value of a Key up
//! and down, and how a Clip comes and goes; and it changes the way to a Key. Each is a change of the text that the graph was
//! made from (`edit`), and only of the times and the value that it says.

use std::mem::discriminant;
use std::ops::{Range, RangeInclusive};

use super::drawing::Mark;
use super::put::{New, without};
use super::score::Score;
use super::snap::Sight;
use super::timeline::{Clip, Ease, Goes, Stretch, Timeline, time_of};
use super::{Graph, Inside, Layout, Point};
use crate::edit::{Change, Refusal, Splice, module_at};
use crate::play::Head;
use crate::read;

/// What one takes hold of in a score, by the number of its track and by its own among those that lie there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Key(usize, usize),
    Clip(usize, usize),
    /// The beginning of a Clip alone: what plays at a time stays the same.
    ClipBegin(usize, usize),
    /// The end of a Clip that has one of its own in the text.
    ClipEnd(usize, usize),
    /// Where a Clip has come, and where it begins to go (LINE-19).
    FadeIn(usize, usize),
    FadeOut(usize, usize),
    Loop(usize),
    LoopBegin(usize),
    LoopEnd(usize),
    Marker(usize),
    /// All of a track, which has no time.
    Track(usize),
}

/// Where such a part comes to stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    /// In seconds. That of a whole Clip or loop is the one of its beginning.
    pub time: f64,
    /// The value of a Key, where that is a number in the text.
    pub value: Option<f64>,
}

/// The steps in which a hand moves a time, in seconds.
const STEPS: [f64; 18] = [
    0.001, 0.002, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0,
    300.0, 600.0,
];

/// The smallest step that is so long at least.
pub fn step(least: f64) -> f64 {
    let step = STEPS.into_iter().find(|step| *step >= least);
    step.unwrap_or(STEPS[STEPS.len() - 1])
}

impl Timeline {
    pub(super) fn clip(&self, track: usize, k: usize) -> Option<&Clip> {
        self.tracks.get(track)?.clips.get(k)
    }

    /// When this part begins, or where the end lies that it is; none where there is none.
    pub fn time_of(&self, part: Part) -> Option<f64> {
        Some(match part {
            Part::Key(track, k) => self.tracks.get(track)?.keys.get(k)?.at,
            Part::Clip(track, k) | Part::ClipBegin(track, k) => self.clip(track, k)?.from,
            Part::ClipEnd(track, k) => self.clip(track, k)?.until?,
            Part::FadeIn(track, k) => {
                let clip = self.clip(track, k)?;
                clip.from + clip.fade_in
            }
            Part::FadeOut(track, k) => {
                let clip = self.clip(track, k)?;
                clip.until? - clip.fade_out
            }
            Part::Loop(k) | Part::LoopBegin(k) => self.loops.get(k)?.from,
            Part::LoopEnd(k) => self.loops.get(k)?.to,
            Part::Marker(k) => self.markers.get(k)?.at,
            Part::Track(_) => return None,
        })
    }

    /// How long a Clip takes to come or to go with its part at this time, and that part is one of these; else none.
    pub(super) fn fades(&self, part: Part, time: f64) -> Option<f64> {
        match part {
            Part::FadeIn(track, k) => Some(time - self.clip(track, k)?.from),
            Part::FadeOut(track, k) => Some(self.clip(track, k)?.until? - time),
            _ => None,
        }
    }

    /// Where this part stands in the text.
    pub fn stands(&self, part: Part) -> Option<Goal> {
        let value = match part {
            Part::Key(track, k) => self.tracks.get(track)?.keys.get(k)?.number,
            _ => None,
        };
        Some(Goal {
            time: self.time_of(part)?,
            value,
        })
    }

    /// The bytes of the form that says this part.
    pub fn form_of(&self, part: Part) -> Option<Range<usize>> {
        let of = match part {
            Part::Key(track, k) => &self.tracks.get(track)?.keys.get(k)?.range,
            Part::Clip(track, k)
            | Part::ClipBegin(track, k)
            | Part::ClipEnd(track, k)
            | Part::FadeIn(track, k)
            | Part::FadeOut(track, k) => &self.clip(track, k)?.range,
            Part::Loop(k) | Part::LoopBegin(k) | Part::LoopEnd(k) => &self.loops.get(k)?.range,
            Part::Marker(k) => &self.markers.get(k)?.range,
            Part::Track(k) => &self.tracks.get(k)?.range,
        };
        Some(of.clone())
    }

    /// What somebody has chosen who clicks on this part: a corner at which a Clip does not come or go slowly is all of it.
    pub fn chosen(&self, part: Part) -> Part {
        let takes = self.time_of(part).and_then(|time| self.fades(part, time));
        match part {
            Part::FadeIn(track, k) | Part::FadeOut(track, k) if takes == Some(0.0) => {
                Part::Clip(track, k)
            }
            _ => part,
        }
    }

    /// All parts of the score that have a time, in the order of its tracks. A Clip without an end of its own has none that one
    /// could move, and one that never ends does not go.
    pub fn parts(&self) -> Vec<Part> {
        let mut parts = Vec::new();
        for (track, of) in self.tracks.iter().enumerate() {
            parts.extend((0..of.keys.len()).map(|k| Part::Key(track, k)));
            for (k, clip) in of.clips.iter().enumerate() {
                parts.extend([Part::Clip(track, k), Part::ClipBegin(track, k)]);
                parts.extend(clip.has_an_end.then_some(Part::ClipEnd(track, k)));
                parts.push(Part::FadeIn(track, k));
                parts.extend(clip.until.map(|_| Part::FadeOut(track, k)));
            }
        }
        for k in 0..self.loops.len() {
            parts.extend([Part::Loop(k), Part::LoopBegin(k), Part::LoopEnd(k)]);
        }
        parts.extend((0..self.markers.len()).map(Part::Marker));
        parts
    }

    /// Which part of the score after a gesture this one is, if it is still there.
    pub fn follows(&self, part: Part, change: &Change, after: &Timeline) -> Option<Part> {
        let form = change.place_of(&self.form_of(part)?)?;
        let is_like = |of: &Part| discriminant(of) == discriminant(&part);
        let is_it = |of: &Part| is_like(of) && after.form_of(*of).as_ref() == Some(&form);
        let tracks = (0..after.tracks.len()).map(Part::Track);
        after.parts().into_iter().chain(tracks).find(is_it)
    }

    /// Between which times it can stand: a Key and a Clip between those beside them in the text (LINE-06), an end behind its
    /// beginning, and a loop between the others (LINE-25). None comes before the beginning, unless it stands there, and no Clip
    /// begins before its source does (LINE-16).
    fn reach(&self, part: Part, step: f64) -> Option<RangeInclusive<f64>> {
        let form = self.form_of(part)?;
        let between = |track: usize| {
            let times = &self.tracks[track].times;
            let k = times.iter().position(|(_, of)| *of == form);
            let beside = |k: Option<usize>| Some(times.get(k?)?.0);
            let before = beside(k.and_then(|k| k.checked_sub(1)));
            let behind = beside(k.map(|k| k + 1));
            (
                before.unwrap_or(f64::NEG_INFINITY),
                behind.unwrap_or(f64::INFINITY),
            )
        };
        let is_beside = |k: usize| {
            let own = &self.loops[k];
            let others = self
                .loops
                .iter()
                .enumerate()
                .filter(move |(of, _)| *of != k);
            let lone = || self.lone_times.iter().copied();
            let ends = others.clone().map(|(_, of)| of.to).chain(lone());
            let before = ends
                .filter(|to| *to <= own.from)
                .fold(f64::NEG_INFINITY, f64::max);
            let begins = others.map(|(_, of)| of.from).chain(lone());
            let behind = begins
                .filter(|from| *from >= own.to)
                .fold(f64::INFINITY, f64::min);
            (before, behind)
        };
        let time = self.time_of(part)?;
        let (least, most) = match part {
            Part::Key(track, _) | Part::Clip(track, _) => between(track),
            Part::ClipBegin(track, k) => {
                let (least, most) = between(track);
                let clip = &self.tracks[track].clips[k];
                let until = clip.until.unwrap_or(f64::INFINITY);
                let begins = match clip.is_still {
                    true => f64::NEG_INFINITY,
                    false => time - clip.starts.max(0.0),
                };
                (least.max(begins), most.min(time.max(until - step)))
            }
            Part::ClipEnd(track, k) => {
                let from = self.tracks[track].clips[k].from;
                (time.min(from + step), f64::INFINITY)
            }
            // How long these take has its own bounds.
            Part::FadeIn(..) | Part::FadeOut(..) | Part::Track(_) => return None,
            Part::Loop(k) => {
                let (least, most) = is_beside(k);
                let own = &self.loops[k];
                let most = written(most, f64::floor);
                (
                    least,
                    written_from(most, most - (own.to - own.from), f64::floor),
                )
            }
            Part::LoopBegin(k) => (is_beside(k).0, time.max(self.loops[k].to - step)),
            Part::LoopEnd(k) => (time.min(self.loops[k].from + step), is_beside(k).1),
            Part::Marker(_) => (f64::NEG_INFINITY, f64::INFINITY),
        };
        // Beside what is out of order already it can stay where it stands.
        let least = least.max(0.0).min(time);
        Some(least..=most.max(time))
    }

    /// The same for a time as it is written, and for how a Clip comes and goes, which takes no longer than that; none where
    /// there is no time between them.
    fn room(&self, part: Part, step: f64) -> Option<RangeInclusive<f64>> {
        if let Part::FadeIn(track, k) | Part::FadeOut(track, k) = part {
            let clip = self.clip(track, k)?;
            let until = clip.until.unwrap_or(f64::INFINITY);
            let most = written_from(until, until - clip.from, f64::floor);
            return Some(match part {
                Part::FadeIn(..) => clip.from..=clip.from + most,
                _ => until - most..=until,
            });
        }
        let reach = self.reach(part, step)?;
        // A time beside it can be written more exactly than this one will be, and it is not to pass that.
        let least = written(*reach.start(), f64::ceil);
        let most = written(*reach.end(), f64::floor);
        (least <= most).then_some(least..=most)
    }

    /// The same where a hand needs no steps, as it gets the time of something else.
    pub(super) fn finest_room(&self, part: Part) -> Option<RangeInclusive<f64>> {
        let room = self.room(part, STEPS[0])?;
        Some(exact(*room.start())..=exact(*room.end()))
    }

    /// Where a part comes to stand that a hand moves by so many seconds, in whole steps on the scale.
    pub fn moved(&self, part: Part, by: f64, step: f64) -> Option<f64> {
        let time = self.time_of(part)?;
        if by.abs() < step / 2.0 {
            return Some(time);
        }
        if let Part::FadeIn(track, k) | Part::FadeOut(track, k) = part {
            // It takes whole steps, and no longer than the Clip, unless it does already.
            let was = self.fades(part, time)?;
            let is_in = matches!(part, Part::FadeIn(..));
            let sign = if is_in { 1.0 } else { -1.0 };
            let clip = self.clip(track, k)?;
            let until = clip.until.unwrap_or(f64::INFINITY);
            let long = written_from(until, until - clip.from, f64::floor);
            let most = long.max(was).max(0.0);
            let takes = ((was + sign * by) / step).round() * step;
            return Some(time + sign * (takes.clamp(0.0, most) - was));
        }
        let goal = ((time + by) / step).round() * step;
        let room = self.room(part, step);
        Some(room.map_or(time, |room| goal.clamp(*room.start(), *room.end())))
    }

    /// The next way to this Key, behind the last the first; none where no way leads to it, as to the first one of a track, or
    /// none that a curve changes, as between values that jump (LINE-12, LINE-13).
    pub fn next_ease(&self, part: Part) -> Option<Ease> {
        let Part::Key(track, k) = part else {
            return None;
        };
        let track = self.tracks.get(track)?;
        let key = track.keys.get(k).filter(|_| k > 0)?;
        (track.goes() != Goes::Jumps).then_some(match key.ease {
            Ease::Straight => Ease::In,
            Ease::In => Ease::Out,
            Ease::Out => Ease::InOut,
            Ease::InOut => Ease::Straight,
        })
    }
}

/// An open score: where it stands on the sheet, how it is laid out, and what it says.
type Open<'g> = (Point, &'g Score, &'g Timeline);

impl Graph {
    /// The score of a node that is a `Timeline`.
    pub fn timeline(&self, node: usize) -> Option<&Timeline> {
        match self.nodes.get(node)?.opens.as_ref()? {
            Inside::Timeline(timeline) => Some(timeline),
            Inside::States(_) => None,
        }
    }

    /// The open score of a node, and where it stands.
    fn open_score<'g>(&'g self, layout: &'g Layout, node: usize) -> Option<Open<'g>> {
        let (corner, score) = layout.score(node)?;
        Some((corner, score, self.timeline(node)?))
    }

    /// The node whose open score is at this place of the sheet, and the place in that.
    fn score_at<'g>(&'g self, layout: &'g Layout, at: Point) -> Option<(usize, Open<'g>, Point)> {
        // What lies in a region stands behind it in the list.
        let is_there = |&node: &usize| layout.boxes[node].holds(at);
        let node = (0..self.nodes.len()).rev().find(is_there)?;
        let open = self.open_score(layout, node)?;
        let at = Point {
            x: at.x - open.0.x,
            y: at.y - open.0.y,
        };
        Some((node, open, at))
    }

    /// The part of an open score that a hand takes at this place of the sheet, where it can miss it by so much, and the node
    /// that it is in.
    pub fn part_at(&self, layout: &Layout, at: Point, near: f64) -> Option<(usize, Part)> {
        let (node, (_, score, timeline), at) = self.score_at(layout, at)?;
        Some((node, score.part_at(timeline, at, near)?))
    }

    /// Where on the sheet a hand takes hold of this part of an open score.
    pub fn place_of_part(&self, layout: &Layout, (node, part): (usize, Part)) -> Option<Point> {
        let (corner, score) = layout.score(node)?;
        let at = score.place_of(self.timeline(node)?, part)?;
        Some(Point {
            x: corner.x + at.x,
            y: corner.y + at.y,
        })
    }

    /// Where a part of an open score comes to stand that a hand has moved on the sheet from one place to another one, where
    /// it sees nothing that is smaller than `fine`. It snaps to what stands near it, and to those of these heads that are on
    /// this score; where there are none, it does not snap at all.
    pub fn slides_to(
        &self,
        layout: &Layout,
        (node, part): (usize, Part),
        way: (Point, Point),
        (fine, heads): (f64, Option<&[Head]>),
    ) -> Option<Goal> {
        let (_, score, timeline) = self.open_score(layout, node)?;
        let snaps = heads.map(|of| self.heads_on(node, of));
        let snaps = snaps.as_deref();
        score.goal(timeline, part, way, Sight { fine, snaps })
    }

    /// What two clicks put into an open score at this place of the sheet, with the node that has it. It snaps as a part in
    /// the hand does.
    pub fn free_at(
        &self,
        layout: &Layout,
        at: Point,
        (fine, heads): (f64, Option<&[Head]>),
    ) -> Option<(usize, New)> {
        let (node, (_, score, timeline), at) = self.score_at(layout, at)?;
        let snaps = heads.map(|of| self.heads_on(node, of));
        let snaps = snaps.as_deref();
        Some((node, score.free_at(timeline, at, Sight { fine, snaps })?))
    }

    /// The node in whose open score a click here on the sheet puts a new track.
    pub fn adds_at(&self, layout: &Layout, at: Point) -> Option<usize> {
        let (node, (_, score, _), at) = self.score_at(layout, at)?;
        score.adds_at(at).then_some(node)
    }

    /// The node on whose scale of time this place of the sheet is, from which a hand draws a loop.
    pub fn scale_at(&self, layout: &Layout, at: Point) -> Option<usize> {
        let (node, (_, score, _), at) = self.score_at(layout, at)?;
        score.is_on_the_scale(at).then_some(node)
    }

    /// The loop that a hand draws from one place on the scale of this node to another place; none where there is no room. Both
    /// its ends snap as a part in the hand does.
    pub fn spans(
        &self,
        layout: &Layout,
        node: usize,
        (from, to): (Point, Point),
        (fine, heads): (f64, Option<&[Head]>),
    ) -> Option<Stretch> {
        let (corner, score, timeline) = self.open_score(layout, node)?;
        let there = |at: Point| Point {
            x: at.x - corner.x,
            y: at.y - corner.y,
        };
        let snaps = heads.map(|of| self.heads_on(node, of));
        let snaps = snaps.as_deref();
        let way = (there(from), there(to));
        score.spans(timeline, way, Sight { fine, snaps })
    }

    /// How that loop looks while a hand draws it, and with what it begins and ends, these heads among that.
    pub fn span_held(
        &self,
        layout: &Layout,
        node: usize,
        of: Stretch,
        heads: &[Head],
    ) -> Vec<Mark> {
        let Some((corner, score, timeline)) = self.open_score(layout, node) else {
            return Vec::new();
        };
        let heads = self.heads_on(node, heads);
        let marks = score.span_held(timeline, of, &heads).into_iter();
        marks.map(|mark| mark.moved(corner)).collect()
    }

    /// How a part of an open score stands out, where it stands or where a hand holds it, and what stands at the same time,
    /// these heads among that.
    pub fn part_held(
        &self,
        layout: &Layout,
        (node, part): (usize, Part),
        goal: Option<Goal>,
        heads: &[Head],
    ) -> Vec<Mark> {
        let heads = self.heads_on(node, heads);
        let marks = |(corner, score, timeline): Open| {
            let marks = match (part, goal.or_else(|| timeline.stands(part))) {
                (Part::Track(track), _) => score.track_held(track),
                (_, goal) => score.held(timeline, part, goal?, &heads),
            };
            let marks = marks.into_iter().map(|mark| mark.moved(corner));
            Some(marks.collect())
        };
        let marks = self.open_score(layout, node).and_then(marks);
        marks.unwrap_or_default()
    }

    /// Moves a part of the `Timeline` at this node: its time is written anew, with that of its end where it goes along, that in
    /// its source where only its beginning goes, how long it comes or goes, and the value of a Key.
    pub fn slide(
        &self,
        text: &str,
        node: usize,
        part: Part,
        goal: Goal,
    ) -> Result<Change, Refusal> {
        let timeline = self.timeline(node).ok_or(Refusal::Place)?;
        let time = timeline.time_of(part).ok_or(Refusal::Place)?;
        let form = Form::of(text, &timeline.form_of(part).ok_or(Refusal::Place)?)?;
        let until = form.option(":until");
        let times = match part {
            Part::Key(..) | Part::LoopBegin(_) => vec![form.piece(1)?],
            Part::Clip(..) => [Some(form.piece(2)?), until]
                .into_iter()
                .flatten()
                .collect(),
            Part::ClipBegin(..) => vec![form.piece(2)?],
            Part::ClipEnd(..) => vec![until.ok_or(Refusal::Place)?],
            Part::FadeIn(..) | Part::FadeOut(..) | Part::Track(_) => Vec::new(),
            Part::Loop(_) => vec![form.piece(1)?, form.piece(2)?],
            Part::LoopEnd(_) | Part::Marker(_) => vec![form.piece(2)?],
        };
        let by = goal.time - time;
        let mut splices = Vec::new();
        for range in times.into_iter().filter(|_| by != 0.0) {
            let was = &text[range.clone()];
            let time = time_of(was).ok_or(Refusal::Place)?;
            let text = time_like(time + by, was);
            splices.push(Splice { range, text });
        }
        if let Part::ClipBegin(track, k) = part
            && by != 0.0
        {
            let clip = &timeline.tracks[track].clips[k];
            let like = &text[form.piece(2)?];
            if !clip.is_still {
                splices.extend(form.takes(":from", clip.starts + by, like));
            }
        }
        let fades = |time: f64| timeline.fades(part, time);
        if let Some((was, takes)) = fades(time).zip(fades(goal.time))
            && was != takes
        {
            let word = match part {
                Part::FadeIn(..) => ":fade-in",
                _ => ":fade-out",
            };
            splices.extend(form.takes(word, takes, "0.0"));
        }
        if let (Part::Key(track, k), Some(value)) = (part, goal.value) {
            let was = timeline.tracks[track].keys[k].number;
            if was.is_some_and(|was| was != value) {
                let range = form.piece(2)?;
                let text = number_like(value, &text[range.clone()]);
                splices.push(Splice { range, text });
            }
        }
        self.as_a_score(text, node, splices)
    }

    /// Gives the way to a Key of the `Timeline` at this node its next curve.
    pub fn turn(&self, text: &str, node: usize, part: Part) -> Result<Change, Refusal> {
        let timeline = self.timeline(node).ok_or(Refusal::Place)?;
        let ease = timeline.next_ease(part).ok_or(Refusal::Place)?;
        let form = Form::of(text, &timeline.form_of(part).ok_or(Refusal::Place)?)?;
        let word = Some(ease.word()).filter(|word| !word.is_empty());
        let splices = form.says(":ease", word.map(str::to_string));
        self.as_a_score(text, node, splices)
    }

    /// The change that replaces these pieces, if all of the `Timeline` is still what it has to be: it says no more in another
    /// way than the rules than before, also of what is not finished yet.
    pub(super) fn as_a_score(
        &self,
        text: &str,
        node: usize,
        mut splices: Vec<Splice>,
    ) -> Result<Change, Refusal> {
        splices.sort_by_key(|of| of.range.start);
        let change = Change::replacing(text, splices);
        let begin = self.nodes[node].range.start;
        let module = module_at(&change.text, begin)?;
        // It could be read before, and only a comment that stands alone now can have changed that.
        let tree = read::read(&change.text[module.clone()]).map_err(|_| Refusal::Divides)?;
        let begins = |of: &read::Node| of.range().start + module.start == begin;
        let top = tree.nodes().iter().position(begins).ok_or(Refusal::Place)?;
        let others = |of: &Timeline| {
            let nowhere = of.tracks.iter().filter(|track| track.goes_out_nowhere);
            of.others.len() + nowhere.count()
        };
        let before = self.timeline(node).map_or(0, others);
        let is_one = others(&Timeline::of(&tree, top)) <= before;
        is_one.then_some(change).ok_or(Refusal::Beside)
    }
}

/// A form of the text, by the places of what stands in it.
pub(super) struct Form<'t> {
    text: &'t str,
    pub pieces: Vec<Range<usize>>,
}

impl Form<'_> {
    pub fn of<'t>(text: &'t str, range: &Range<usize>) -> Result<Form<'t>, Refusal> {
        let module = module_at(text, range.start)?;
        let tree = read::read(&text[module.clone()]).map_err(|_| Refusal::Unread)?;
        let whole = |of: &read::Node| {
            let of = of.range();
            of.start + module.start..of.end + module.start
        };
        let node = tree.nodes().iter().position(|of| whole(of) == *range);
        let pieces = tree.children(node.ok_or(Refusal::Place)?).iter();
        let pieces = pieces.map(|&of| whole(&tree.nodes()[of])).collect();
        Ok(Form { text, pieces })
    }

    /// What stands at this place, where the head has the number 0.
    pub fn piece(&self, place: usize) -> Result<Range<usize>, Refusal> {
        self.pieces.get(place).cloned().ok_or(Refusal::Place)
    }

    /// What stands behind a keyword.
    fn option(&self, word: &str) -> Option<Range<usize>> {
        let at = self
            .pieces
            .iter()
            .position(|of| self.text[of.clone()] == *word)?;
        self.pieces.get(at + 1).cloned()
    }

    /// Writes this behind the keyword, which comes to the end of the form where it does not stand there yet, or takes both
    /// out, but no comment between them.
    fn says(&self, word: &str, value: Option<String>) -> Vec<Splice> {
        let is_it = |of: &Range<usize>| self.text[of.clone()] == *word;
        let of = self.pieces.iter().position(is_it);
        let of = of.and_then(|at| Some((&self.pieces[at], self.pieces.get(at + 1)?)));
        let gone = |range: Range<usize>| without(self.text, range);
        match (of, value) {
            (Some((_, is)), Some(text)) => vec![Splice {
                range: is.clone(),
                text,
            }],
            (Some((word, is)), None) => {
                let is_beside = self.text[word.end..is.start].trim().is_empty();
                match is_beside {
                    true => vec![gone(word.start..is.end)],
                    false => vec![gone(word.clone()), gone(is.clone())],
                }
            }
            (None, Some(value)) => {
                let end = self.pieces.last().map(|of| of.end..of.end);
                let puts = |range| Splice {
                    range,
                    text: format!(" {word} {value}"),
                };
                end.map(puts).into_iter().collect()
            }
            (None, None) => Vec::new(),
        }
    }

    /// The same with a time, which is written as the one that stands there, or else as `like`; none at all is not written.
    fn takes(&self, word: &str, time: f64, like: &str) -> Vec<Splice> {
        let was = self.option(word);
        let like = was.map_or(like, |of| &self.text[of]);
        let is_none = (time * EXACT).round() == 0.0;
        self.says(word, (!is_none).then(|| time_like(time, like)))
    }
}

/// How exactly a time is written, in parts of a second.
const EXACT: f64 = 1e6;

/// The time as it stands in the text once it is written there, so that it is the same as one that stands there already.
pub(super) fn exact(time: f64) -> f64 {
    (time * EXACT).round() / EXACT
}

/// The time nearest to this one, on this side of it, that is written as it is.
pub(super) fn written(time: f64, side: fn(f64) -> f64) -> f64 {
    written_from(time, time, side)
}

/// The same for one that lies between two others, of which the later one is this: where both of them are written as they are
/// it is, too, but it is computed only as exactly as they can be told apart.
fn written_from(later: f64, time: f64, side: fn(f64) -> f64) -> f64 {
    if time.is_infinite() {
        return time;
    }
    let near = exact(time);
    match (near - time).abs() <= 4.0 * f64::EPSILON * later.abs() {
        true => near,
        false => side(time * EXACT) / EXACT,
    }
}

/// A time as the text writes another one: as one of the clock, or in seconds (LINE-03).
pub(super) fn time_like(time: f64, was: &str) -> String {
    let parts = (time * EXACT).round();
    let colons = was.matches(':').count();
    if colons == 0 || parts < 0.0 {
        let of = format!("{}", parts / EXACT + 0.0);
        let is_whole = was.contains('.') && !of.contains('.');
        return if is_whole { of + ".0" } else { of };
    }
    let parts = parts as u64;
    let (seconds, below) = (parts / EXACT as u64, parts % EXACT as u64);
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    let clock = match colons {
        1 => format!("{minutes}:{seconds:02}"),
        _ => format!("{}:{:02}:{seconds:02}", minutes / 60, minutes % 60),
    };
    match below {
        0 => clock,
        _ => format!("{clock}.{below:06}")
            .trim_end_matches('0')
            .to_string(),
    }
}

/// A value as exactly as it is written, with twelve digits.
pub(super) fn exactly(value: f64) -> f64 {
    format!("{value:.11e}").parse().unwrap_or(value) + 0.0
}

/// A number as the text writes another one: with a point where that has one, or where it needs one.
pub(super) fn number_like(value: f64, was: &str) -> String {
    let of = format!("{}", exactly(value));
    match was.contains('.') && !of.contains('.') {
        true => of + ".0",
        false => of,
    }
}
