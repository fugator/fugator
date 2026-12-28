//! What a hand does in the score of a `Timeline`: it moves a Key, a Clip, a loop or a marker along the scale, and the value
//! of a Key up and down, puts a Key in and takes a part out. Each is a change of the text that the graph was made from
//! (`edit`), and only of the times and the value that it says.

use std::mem::discriminant;
use std::ops::{Range, RangeInclusive};

use super::drawing::Mark;
use super::score::Score;
use super::timeline::{Timeline, Track, time_of};
use super::{Graph, Inside, Layout, Point};
use crate::edit::{Change, Refusal, Splice, module_at};
use crate::lexed::{Sort, pieces};
use crate::read;

/// What one takes hold of in a score, by the number of its track and by its own among those that lie there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Key(usize, usize),
    Clip(usize, usize),
    /// The end of a Clip that has one of its own in the text.
    ClipEnd(usize, usize),
    Loop(usize),
    LoopBegin(usize),
    LoopEnd(usize),
    Marker(usize),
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
    /// When this part begins, or where the end lies that it is; none where there is none.
    pub fn time_of(&self, part: Part) -> Option<f64> {
        Some(match part {
            Part::Key(track, k) => self.tracks.get(track)?.keys.get(k)?.at,
            Part::Clip(track, k) => self.tracks.get(track)?.clips.get(k)?.from,
            Part::ClipEnd(track, k) => self.tracks.get(track)?.clips.get(k)?.until?,
            Part::Loop(k) | Part::LoopBegin(k) => self.loops.get(k)?.from,
            Part::LoopEnd(k) => self.loops.get(k)?.to,
            Part::Marker(k) => self.markers.get(k)?.at,
        })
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
            Part::Clip(track, k) | Part::ClipEnd(track, k) => {
                &self.tracks.get(track)?.clips.get(k)?.range
            }
            Part::Loop(k) | Part::LoopBegin(k) | Part::LoopEnd(k) => &self.loops.get(k)?.range,
            Part::Marker(k) => &self.markers.get(k)?.range,
        };
        Some(of.clone())
    }

    /// All parts of the score, in the order of its tracks. That of a Clip without an end of its own has none.
    pub fn parts(&self) -> Vec<Part> {
        let mut parts = Vec::new();
        for (track, of) in self.tracks.iter().enumerate() {
            parts.extend((0..of.keys.len()).map(|k| Part::Key(track, k)));
            for (k, clip) in of.clips.iter().enumerate() {
                parts.push(Part::Clip(track, k));
                parts.extend(clip.has_an_end.then_some(Part::ClipEnd(track, k)));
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
        after.parts().into_iter().find(is_it)
    }

    /// Between which times it can stand: a Key and a Clip between those beside them in the text (LINE-06), an end behind its
    /// beginning, and a loop between the others (LINE-25). None comes before the beginning, unless it stands there.
    fn reach(&self, part: Part, step: f64) -> Option<RangeInclusive<f64>> {
        let between = |times: Vec<f64>, k: usize| {
            let before = k.checked_sub(1).map(|k| times[k]);
            let last = before.unwrap_or(f64::NEG_INFINITY);
            (last, times.get(k + 1).copied().unwrap_or(f64::INFINITY))
        };
        let is_beside = |k: usize| {
            let own = &self.loops[k];
            let others = self
                .loops
                .iter()
                .enumerate()
                .filter(move |(of, _)| *of != k);
            let ends = others.clone().map(|(_, of)| of.to);
            let before = ends
                .filter(|to| *to <= own.from)
                .fold(f64::NEG_INFINITY, f64::max);
            let begins = others.map(|(_, of)| of.from);
            let behind = begins
                .filter(|from| *from >= own.to)
                .fold(f64::INFINITY, f64::min);
            (before, behind)
        };
        let time = self.time_of(part)?;
        let (least, most) = match part {
            Part::Key(track, k) => {
                let keys = self.tracks[track].keys.iter();
                between(keys.map(|of| of.at).collect(), k)
            }
            Part::Clip(track, k) => {
                let clips = self.tracks[track].clips.iter();
                between(clips.map(|of| of.from).collect(), k)
            }
            Part::ClipEnd(track, k) => {
                let from = self.tracks[track].clips[k].from;
                (time.min(from + step), f64::INFINITY)
            }
            Part::Loop(k) => {
                let (least, most) = is_beside(k);
                (
                    least,
                    written(most, f64::floor) - (self.loops[k].to - self.loops[k].from),
                )
            }
            Part::LoopBegin(k) => (is_beside(k).0, time.max(self.loops[k].to - step)),
            Part::LoopEnd(k) => (time.min(self.loops[k].from + step), is_beside(k).1),
            Part::Marker(_) => (f64::NEG_INFINITY, f64::INFINITY),
        };
        let least = least.max(time.min(0.0));
        Some(least..=most.max(least))
    }

    /// Where a part comes to stand that a hand moves by so many seconds, in whole steps on the scale.
    pub fn moved(&self, part: Part, by: f64, step: f64) -> Option<f64> {
        let time = self.time_of(part)?;
        if by.abs() < step / 2.0 {
            return Some(time);
        }
        let reach = self.reach(part, step)?;
        let goal = ((time + by) / step).round() * step;
        // A time beside it can be written more exactly than this one will be, and it is not to pass that.
        let least = written(*reach.start(), f64::ceil);
        let most = written(*reach.end(), f64::floor);
        Some(match least <= most {
            true => goal.clamp(least, most),
            false => time,
        })
    }
}

impl Track {
    /// Before which of its Keys a new one stands at this time: behind all that are not later.
    fn before(&self, time: f64) -> usize {
        self.keys.partition_point(|key| key.at <= time)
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
        let at = score.place_of(part)?;
        Some(Point {
            x: corner.x + at.x,
            y: corner.y + at.y,
        })
    }

    /// Where a part of an open score comes to stand that a hand has moved on the sheet from one place to another one, where
    /// it sees nothing that is smaller than `fine`.
    pub fn slides_to(
        &self,
        layout: &Layout,
        (node, part): (usize, Part),
        way: (Point, Point),
        fine: f64,
    ) -> Option<Goal> {
        let (_, score, timeline) = self.open_score(layout, node)?;
        score.goal(timeline, part, way, fine)
    }

    /// The node and the track in whose open score a new Key comes to stand here on the sheet, and as which.
    pub fn free_at(&self, layout: &Layout, at: Point, fine: f64) -> Option<(usize, usize, Goal)> {
        let (node, (_, score, timeline), at) = self.score_at(layout, at)?;
        let (track, goal) = score.free_at(timeline, at, fine)?;
        Some((node, track, goal))
    }

    /// How a part of an open score stands out, where it stands or where a hand holds it.
    pub fn part_held(
        &self,
        layout: &Layout,
        (node, part): (usize, Part),
        goal: Option<Goal>,
    ) -> Vec<Mark> {
        let marks = |(corner, score, timeline): Open| {
            let goal = goal.or_else(|| timeline.stands(part))?;
            let marks = score.held(timeline, part, goal).into_iter();
            Some(marks.map(|mark| mark.moved(corner)).collect())
        };
        let marks = self.open_score(layout, node).and_then(marks);
        marks.unwrap_or_default()
    }

    /// Moves a part of the `Timeline` at this node: its time is written anew, with that of its end where it goes along, and
    /// the value of a Key.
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
            Part::ClipEnd(..) => vec![until.ok_or(Refusal::Place)?],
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

    /// Puts a Key into a track of the `Timeline` at this node, with this value or else with that of the Key before it. The
    /// other one is which part of the score it is then.
    pub fn put_key(
        &self,
        text: &str,
        node: usize,
        track: usize,
        goal: Goal,
    ) -> Result<(Change, Part), Refusal> {
        let timeline = self.timeline(node).ok_or(Refusal::Place)?;
        let of = timeline.tracks.get(track).ok_or(Refusal::Place)?;
        let next = of.before(goal.time);
        let like = of.keys.get(next.saturating_sub(1)).ok_or(Refusal::Place)?;
        let form = Form::of(text, &like.range)?;
        let [time, value] = [form.piece(1)?, form.piece(2)?].map(|range| &text[range]);
        let value = match goal.value.filter(|_| like.number.is_some()) {
            Some(goal) => number_like(goal, value),
            None => value.to_string(),
        };
        let key = format!("(Key {} {value})", time_like(goal.time, time));
        // It stands apart from the others as they do from each other.
        let apart = |k: usize| {
            let (before, behind) = (of.keys.get(k.checked_sub(1)?)?, of.keys.get(k)?);
            let between = &text[before.range.end..behind.range.start];
            Some(&between[between.trim_end().len()..])
        };
        let nears = [next, next.saturating_sub(1), next + 1];
        let apart = nears.into_iter().find_map(apart).unwrap_or(" ");
        let splice = match of.keys.get(next) {
            Some(behind) => Splice {
                range: behind.range.start..behind.range.start,
                text: format!("{key}{apart}"),
            },
            None => {
                let last = &of.keys[next - 1].range;
                // A comment behind the last one stays beside it.
                let behind = pieces(&text[last.end..]).into_iter().next();
                let is_beside = |(of, sort): &(Range<usize>, Sort)| {
                    *sort == Sort::Comment && !text[last.end..last.end + of.start].contains('\n')
                };
                match behind.filter(is_beside) {
                    Some((comment, _)) => {
                        let line = text[..last.start].rfind('\n').map_or(0, |at| at + 1);
                        let column = text[line..last.start].chars().count();
                        let at = last.end + comment.end;
                        Splice {
                            range: at..at,
                            text: format!("\n{}{key}", " ".repeat(column)),
                        }
                    }
                    None => Splice {
                        range: last.end..last.end,
                        text: format!("{apart}{key}"),
                    },
                }
            }
        };
        let change = self.as_a_score(text, node, vec![splice])?;
        Ok((change, Part::Key(track, next)))
    }

    /// Takes a part out of the `Timeline` at this node. The last one of a track stays, as a track without any is none
    /// (LINE-05).
    pub fn drop_part(&self, text: &str, node: usize, part: Part) -> Result<Change, Refusal> {
        let timeline = self.timeline(node).ok_or(Refusal::Place)?;
        let mut range = timeline.form_of(part).ok_or(Refusal::Place)?;
        if let Part::Key(track, _) | Part::Clip(track, _) | Part::ClipEnd(track, _) = part {
            let of = &timeline.tracks[track];
            if of.keys.len() + of.clips.len() < 2 {
                return Err(Refusal::Last);
            }
        }
        // The space before it goes with it, but not the end of a comment where nothing else ends its line.
        let before = pieces(&text[..range.start]).pop();
        let behind = text[range.end..].trim_start_matches(' ');
        let ends_a_line = behind.starts_with(['\r', '\n']);
        match before {
            Some((before, sort)) if sort != Sort::Comment || ends_a_line => {
                range.start = before.end;
            }
            _ => range.end = text.len() - behind.len(),
        }
        let nothing = String::new();
        let splice = Splice {
            range,
            text: nothing,
        };
        self.as_a_score(text, node, vec![splice])
    }

    /// The change that replaces these pieces, if all of the `Timeline` is still what it has to be: it says no more in another
    /// way than the rules than before.
    fn as_a_score(
        &self,
        text: &str,
        node: usize,
        mut splices: Vec<Splice>,
    ) -> Result<Change, Refusal> {
        splices.sort_by_key(|of| of.range.start);
        let change = Change::replacing(text, splices);
        let begin = self.nodes[node].range.start;
        let module = module_at(&change.text, begin)?;
        let tree = read::read(&change.text[module.clone()]).map_err(|_| Refusal::Unread)?;
        let begins = |of: &read::Node| of.range().start + module.start == begin;
        let top = tree.nodes().iter().position(begins).ok_or(Refusal::Place)?;
        let others = |of: &Timeline| of.others.len();
        let before = self.timeline(node).map_or(0, others);
        let is_one = others(&Timeline::of(&tree, top)) <= before;
        is_one.then_some(change).ok_or(Refusal::Beside)
    }
}

/// A form of the text, by the places of what stands in it.
struct Form<'t> {
    text: &'t str,
    pieces: Vec<Range<usize>>,
}

impl Form<'_> {
    fn of<'t>(text: &'t str, range: &Range<usize>) -> Result<Form<'t>, Refusal> {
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
    fn piece(&self, place: usize) -> Result<Range<usize>, Refusal> {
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
}

/// How exactly a time is written, in parts of a second.
const EXACT: f64 = 1e6;

/// The time nearest to this one, on this side of it, that is written as it is.
fn written(time: f64, side: fn(f64) -> f64) -> f64 {
    let near = (time * EXACT).round() / EXACT;
    let is_it = (near - time).abs() <= 4.0 * f64::EPSILON * time.abs();
    match is_it || time.is_infinite() {
        true => time,
        false => side(time * EXACT) / EXACT,
    }
}

/// A time as the text writes another one: as one of the clock, or in seconds (LINE-03).
fn time_like(time: f64, was: &str) -> String {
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
fn number_like(value: f64, was: &str) -> String {
    let of = format!("{}", exactly(value));
    match was.contains('.') && !of.contains('.') {
        true => of + ".0",
        false => of,
    }
}
