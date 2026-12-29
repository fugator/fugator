//! Where everything of a `Timeline` lies in its node: a row for each track, one below the other, over one scale of time
//! that begins at the left with 0, or with the first time of all where that is before. A Key stands at its time, with the
//! way to the next one; a Clip is a bar. Above the tracks stand the times, the loops and the names of the markers.

use super::drawing::{Mark, Piece, Way, Word};
use super::face::{SMALL_LINE, columns, short, small};
use super::layout::{Point, Rect};
use super::look::{self, SMALL};
use super::put::New;
use super::slide::{Goal, Part, exact, exactly, step, written};
use super::snap::{Meets, Row, Sight};
use super::timeline::{Clip, Ease, Goes, Marker, Stretch, Timeline, Track};

/// How long the scale is, whatever time it takes.
const LONG: f64 = 560.0;
/// From the names of the tracks to the scale, and what is left free behind it.
const APART: f64 = 10.0;
const BEHIND: f64 = 16.0;
/// How high the row of a track is, at least, and one whose values have a height, so that a hand can move them; the lane of
/// a Clip where several lie over one another, the row of a loop, and how far apart two rows are.
const ROW: f64 = 30.0;
const HIGH: f64 = 58.0;
const LANE: f64 = 15.0;
const LOOP: f64 = 12.0;
const BETWEEN: f64 = 5.0;
/// How far a value stays from the edge of its row.
const INSET: f64 = 5.0;
/// How many points of the window a hand moves for the next step of a time, at least.
const STEP: f64 = 3.0;

/// How many points of the window a hand can shake across the way it goes, or before it goes.
const SHAKES: f64 = 4.0;
/// How large the point of a Key is.
const KEY: f64 = 2.5;
/// Which part of the height of a Clip, from above, belongs to the places where it has come and where it begins to go.
const CORNER: f64 = 1.0 / 3.0;
/// What stands where a click puts a new track.
const ADDS: &str = "+";
/// How far beside that one can click.
const BESIDE: f64 = 3.0;
/// How near two times may stand to one another on the scale, and how much room is between them at least.
const NEAR: f64 = 64.0;
const ROOM: f64 = 12.0;
/// How long the scale is at least, in seconds, where the text says any time but one; else it is a second.
const SHORTEST: f64 = 0.001;
/// How many columns the number of a value has at most that a hand holds.
const LONGEST: usize = 12;
/// How many columns of a value are shown at least, where not all of it has room.
const LEAST: usize = 3;
/// The steps between two times that are written at the scale, in seconds.
const STEPS: [f64; 16] = [
    0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 900.0, 1800.0,
    3600.0,
];

/// A `Timeline` with its places, from its own upper left corner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Score {
    pub width: f64,
    pub height: f64,
    /// For each track its row, along the scale of time.
    pub rows: Vec<Rect>,
    /// For each track the bars of its Clips and the points of its Keys.
    pub clips: Vec<Vec<Rect>>,
    pub keys: Vec<Vec<Point>>,
    pub loops: Vec<Rect>,
    /// For each marker the upper end of its line, which goes down to the last row.
    pub markers: Vec<Point>,
    /// Where the scale begins and with which time, and how far a second goes on it.
    from: f64,
    begin: f64,
    second: f64,
    /// The times that are written at it, and the line on which they stand.
    times: Vec<f64>,
    line: f64,
    /// Below what the tracks end, and the text of what has no place in time begins.
    bottom: f64,
}

impl Score {
    pub(super) fn of(timeline: &Timeline) -> Score {
        let names = timeline.tracks.iter().map(|track| small(&track.name));
        let from = names.fold(0.0, f64::max) + APART;
        let begin = timeline.begin;
        let end = if timeline.end - begin > SHORTEST {
            timeline.end
        } else {
            begin + 1.0
        };
        let second = LONG / (end - begin);
        let longest = [begin, end].map(|time| small(&told(time)) + ROOM);
        let near = longest.into_iter().fold(NEAR, f64::max);
        let step = STEPS.into_iter().find(|step| step * second >= near);
        let step = step.unwrap_or((near / second / 3600.0).ceil() * 3600.0);
        let first = (begin / step).ceil();
        let times = (0..)
            .map(|k| (first + k as f64) * step)
            .take_while(|time| *time <= end);
        let mut out = Score {
            from,
            begin,
            second,
            times: times.collect(),
            line: SMALL_LINE - 4.0,
            ..Score::default()
        };
        let mut y = SMALL_LINE;
        let mut lanes: Vec<f64> = Vec::new();
        out.markers = vec![Point::default(); timeline.markers.len()];
        let mut order: Vec<usize> = (0..timeline.markers.len()).collect();
        order.sort_by(|&a, &b| {
            let [a, b] = [a, b].map(|k| timeline.markers[k].at);
            a.total_cmp(&b)
        });
        for k in order {
            // The names stand in as many lines as they need so as not to lie on one another, and each below those through
            // which the line of its marker would go.
            let marker = &timeline.markers[k];
            let x = out.x_of(marker.at);
            let lane = lanes.iter().rposition(|end| *end >= x);
            let lane = lane.map_or(0, |lane| lane + 1);
            if lane == lanes.len() {
                lanes.push(0.0);
            }
            lanes[lane] = x + small(&marker.name) + APART;
            out.markers[k] = Point {
                x,
                y: y + lane as f64 * SMALL_LINE,
            };
        }
        y += lanes.len() as f64 * SMALL_LINE;
        for of in &timeline.loops {
            out.loops
                .push(out.stretch(of.from, of.to, y + 2.0, LOOP - 2.0));
        }
        if !timeline.loops.is_empty() {
            y += LOOP;
        }
        y += BETWEEN;
        for track in &timeline.tracks {
            let (lanes, count) = lanes_of(track);
            let has_a_height = track.keys.iter().any(|key| key.number.is_some());
            let least = if has_a_height { HIGH } else { ROW };
            let row = Rect {
                x: from,
                y,
                width: LONG,
                height: least.max(count as f64 * LANE),
            };
            out.rows.push(row);
            let high = row.height / count.max(1) as f64;
            let bars = track.clips.iter().zip(lanes);
            let bars = bars.map(|(clip, lane)| out.bar(clip, y + lane as f64 * high, high));
            out.clips.push(bars.collect());
            out.keys.push(out.points(track, &row));
            y += row.height + BETWEEN;
        }
        out.bottom = y;
        y += timeline.others.len() as f64 * SMALL_LINE;
        let names = timeline.markers.iter().zip(&out.markers);
        let names = names.map(|(of, at)| at.x + small(&of.name) + APART);
        let times = out.times.iter();
        let times = times.map(|&time| out.x_of(time) + 2.0 + small(&told(time)));
        let tracks = timeline.tracks.iter().zip(&out.keys);
        let values = tracks.flat_map(|(track, points)| out.values(track, points));
        let values = values.map(|of| of.map_or(0.0, |of| of.end));
        let ends = names.chain(times).chain(values);
        out.width = ends.fold(from + LONG + BEHIND, f64::max);
        out.height = y;
        out
    }

    /// Where a time stands on the scale. One from before its beginning stands there, and one from behind its end there.
    pub fn x_of(&self, time: f64) -> f64 {
        self.from + ((time - self.begin) * self.second).clamp(0.0, LONG)
    }

    fn stretch(&self, from: f64, to: f64, y: f64, height: f64) -> Rect {
        let (x, end) = (self.x_of(from), self.x_of(to));
        Rect {
            x,
            y,
            width: (end - x).max(1.0),
            height,
        }
    }

    /// The bar of a Clip. One without an end reaches beyond the scale.
    fn bar(&self, clip: &Clip, y: f64, height: f64) -> Rect {
        let mut bar = self.stretch(clip.from, clip.until.unwrap_or(clip.from), y, height);
        if clip.until.is_none() {
            bar.width = self.from + LONG + BEHIND - bar.x;
        }
        bar
    }

    /// The points of the Keys of a track: a number stands the higher the larger it is. What is none has no height, and
    /// takes the whole one of the row.
    fn points(&self, track: &Track, row: &Rect) -> Vec<Point> {
        let numbers = track.keys.iter().filter_map(|key| key.number);
        let least = numbers.clone().fold(f64::INFINITY, f64::min);
        let most = numbers.fold(f64::NEG_INFINITY, f64::max);
        let points = track.keys.iter().map(|key| {
            let share = match key.number {
                Some(number) if most > least => (number - least) / (most - least),
                _ => 0.5,
            };
            Point {
                x: self.x_of(key.at),
                y: row.y + row.height - INSET - share * (row.height - 2.0 * INSET),
            }
        });
        points.collect()
    }

    /// Where the value of each Key of a track stands: behind its point, or before it where only there is room for it. Where
    /// it has room at neither side as much of it as fits, but the last one, behind which nothing comes, is always whole.
    fn values(&self, track: &Track, points: &[Point]) -> Vec<Option<Value>> {
        let right = self.from + LONG;
        let mut out = Vec::new();
        // Where the last word ends that stands already.
        let mut taken = self.from;
        for (k, (key, at)) in track.keys.iter().zip(points).enumerate() {
            let next = points.get(k + 1).map(|next| next.x - KEY);
            let begin = at.x + KEY + 3.0;
            let end = at.x - KEY - 3.0;
            let before = k.checked_sub(1).map_or(taken, |k| points[k].x + KEY);
            let fits = |room: f64| (room / SMALL).max(0.0) as usize;
            let behind = fits(next.unwrap_or(right) - begin);
            let before = fits(end - before.max(taken));
            let long = columns(&key.value);
            let (is_behind, room) = if long <= behind || long > before && next.is_none() {
                (true, long)
            } else {
                (long > before && behind >= before, before.max(behind))
            };
            if room < long.min(LEAST) {
                out.push(None);
                continue;
            }
            let text = short(&key.value, room);
            let x = if is_behind { begin } else { end };
            let end = if is_behind { x + small(&text) } else { x };
            taken = end;
            out.push(Some(Value {
                x,
                is_behind,
                end,
                text,
            }));
        }
        out
    }

    /// The line of a head at this time, over all tracks.
    pub fn head(&self, time: f64) -> Way {
        let x = self.x_of(time);
        down(x, self.line, self.bottom - BETWEEN)
    }

    /// Where a Clip has come and where it begins to go, at the upper edge of its bar. One that never ends does not go.
    fn corners(&self, clip: &Clip, bar: &Rect) -> (Point, Option<Point>) {
        let there = |x: f64| Point {
            x: x.clamp(bar.x, bar.right()),
            y: bar.y,
        };
        let goes = |until: f64| there(self.x_of(until - clip.fade_out));
        (
            there(self.x_of(clip.from + clip.fade_in)),
            clip.until.map(goes),
        )
    }

    /// What a hand takes hold of at this place, where it can miss it by so much: a Key before the Clip under it, an end before
    /// the whole, and on the left of the scale the name of a track.
    pub fn part_at(&self, timeline: &Timeline, at: Point, near: f64) -> Option<Part> {
        let is_near = |x: f64| (at.x - x).abs() <= near;
        let is_at = |bar: &Rect| {
            let is_beside = at.x >= bar.x - near && at.x <= bar.right() + near;
            is_beside && at.y >= bar.y && at.y <= bar.bottom()
        };
        let is_in = |bar: &Rect| is_at(bar) && at.x > bar.x && at.x < bar.right();
        let far = |key: &Point| (key.x - at.x).hypot(key.y - at.y);
        for (track, (row, of)) in self.rows.iter().zip(&timeline.tracks).enumerate() {
            if at.y < row.y || at.y > row.bottom() {
                continue;
            }
            if at.x < self.from - APART {
                let is_on_it = at.x >= 0.0 && at.x <= small(&of.name);
                return is_on_it.then_some(Part::Track(track));
            }
            let points = self.keys[track].iter().zip(&of.keys).enumerate();
            // One without a height is a line from the upper edge of its row to the lower one.
            let points = points.map(|(k, (point, key))| match key.number {
                Some(_) => (k, far(point)),
                None => (k, (point.x - at.x).abs()),
            });
            let nearest = points.min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((k, _)) = nearest.filter(|(_, far)| *far <= near + KEY) {
                return Some(Part::Key(track, k));
            }
            let bars = self.clips[track].iter().zip(&of.clips).enumerate().rev();
            // Where one ends and the next one begins, each has its own side.
            let within = bars.clone().find(|(_, (bar, _))| is_in(bar));
            let mut nears = bars.filter(|(_, (bar, _))| is_at(bar));
            let (k, (bar, clip)) = within.or_else(|| nears.next())?;
            let (comes, goes) = self.corners(clip, bar);
            let is_high = at.y <= bar.y + bar.height * CORNER;
            let is_corner = |of: Option<Point>| is_high && of.is_some_and(|of| is_near(of.x));
            // Where a bar is so narrow that its edges are all there is of it, one can still move all of it.
            let is_wide = bar.width > 4.0 * near;
            return Some(match (is_near(bar.x), is_near(bar.right())) {
                _ if is_wide && is_corner(Some(comes)) => Part::FadeIn(track, k),
                _ if is_wide && is_corner(goes) => Part::FadeOut(track, k),
                (_, true) if clip.has_an_end => Part::ClipEnd(track, k),
                (true, _) if is_wide => Part::ClipBegin(track, k),
                _ => Part::Clip(track, k),
            });
        }
        let loops = self.loops.iter().enumerate();
        let within = loops.clone().find(|(_, bar)| is_in(bar));
        let mut nears = loops.filter(|(_, bar)| is_at(bar));
        if let Some((k, bar)) = within.or_else(|| nears.next()) {
            return Some(match (is_near(bar.x), is_near(bar.right())) {
                (_, true) => Part::LoopEnd(k),
                (true, _) => Part::LoopBegin(k),
                _ => Part::Loop(k),
            });
        }
        let markers = timeline.markers.iter().zip(&self.markers).enumerate();
        let is_there = |(of, line): &(&Marker, &Point)| {
            let right = line.x + 4.0 + small(&of.name);
            let is_beside = at.x >= line.x - near && at.x <= right;
            is_beside && at.y >= line.y && at.y <= line.y + SMALL_LINE
        };
        let mut markers = markers.filter(|(_, of)| is_there(of));
        markers.next().map(|(k, _)| Part::Marker(k))
    }

    /// Where a hand takes hold of this part.
    pub fn place_of(&self, timeline: &Timeline, part: Part) -> Option<Point> {
        let at = |bar: &Rect, x: f64| {
            let y = bar.y + bar.height / 2.0;
            Some(Point { x, y })
        };
        let middle = |bar: &Rect| at(bar, bar.x + bar.width / 2.0);
        // On its own side of the edge, on whose other one the next bar may lie.
        let edge = |bar: &Rect| (bar.width / 2.0).min(1.0);
        let left = |bar: &Rect| at(bar, bar.x + edge(bar));
        let right = |bar: &Rect| at(bar, bar.right() - edge(bar));
        match part {
            Part::Key(track, k) => self.keys.get(track)?.get(k).copied(),
            Part::Clip(track, k) => middle(self.clips.get(track)?.get(k)?),
            Part::ClipBegin(track, k) => left(self.clips.get(track)?.get(k)?),
            Part::ClipEnd(track, k) => right(self.clips.get(track)?.get(k)?),
            Part::FadeIn(track, k) | Part::FadeOut(track, k) => {
                let bar = self.clips.get(track)?.get(k)?;
                let (comes, goes) = self.corners(timeline.clip(track, k)?, bar);
                let of = match part {
                    Part::FadeIn(..) => Some(comes),
                    _ => goes,
                };
                of.map(|Point { x, y }| Point {
                    x: x.clamp(bar.x + edge(bar), bar.right() - edge(bar)),
                    y: y + 1.0,
                })
            }
            Part::Track(track) => {
                let row = self.rows.get(track)?;
                let y = row.y + row.height / 2.0;
                Some(Point { x: SMALL, y })
            }
            Part::Loop(k) => middle(self.loops.get(k)?),
            Part::LoopBegin(k) => left(self.loops.get(k)?),
            Part::LoopEnd(k) => right(self.loops.get(k)?),
            Part::Marker(k) => {
                let Point { x, y } = *self.markers.get(k)?;
                let y = y + SMALL_LINE / 2.0;
                Some(Point { x, y })
            }
        }
    }

    /// Where a part comes to stand that a hand has moved from one place to another: where something else stands that is near,
    /// if it snaps, or else in whole steps.
    pub fn goal<'s>(
        &self,
        timeline: &Timeline,
        part: Part,
        (from, to): (Point, Point),
        sight: impl Into<Sight<'s>>,
    ) -> Option<Goal> {
        let sight = sight.into();
        let fine = sight.fine;
        let still = |by: f64| if by.abs() < SHAKES * fine { 0.0 } else { by };
        let (along, up) = (still(to.x - from.x), still(from.y - to.y));
        let by = along / self.second;
        let near = sight.near(self.second);
        let snaps = sight.snaps.filter(|_| by != 0.0);
        let snapped = snaps.and_then(|heads| timeline.snapped(part, by, near, heads));
        let step = step(STEP * fine / self.second);
        let time = snapped.or_else(|| timeline.moved(part, by, step))?;
        let value = match part {
            Part::Key(track, k) => timeline.tracks[track].keys[k].number.map(|was| {
                let up = up * self.a_point_is(timeline, track);
                match up.abs() < self.value_step(timeline, track, fine) / 2.0 {
                    true => was,
                    false => self.in_steps(timeline, track, was + up, fine),
                }
            }),
            _ => None,
        };
        Some(Goal { time, value })
    }

    /// Whether a place is among the times above the tracks.
    pub fn is_on_the_scale(&self, at: Point) -> bool {
        (0.0..=SMALL_LINE).contains(&at.y) && (self.from..=self.from + LONG).contains(&at.x)
    }

    /// Whether a click here puts a new track: on the sign before the times, above the names of the tracks.
    pub fn adds_at(&self, at: Point) -> bool {
        let right = (small(ADDS) + BESIDE).min(self.from);
        (0.0..=SMALL_LINE).contains(&at.y) && (-BESIDE..right).contains(&at.x)
    }

    /// The time at this place of the scale for what begins there anew in this row: that of something else that is near, if it
    /// snaps, or else one in whole steps.
    fn time_at(&self, timeline: &Timeline, x: f64, row: Option<Row>, sight: Sight) -> f64 {
        let time = self.begin + (x - self.from).clamp(0.0, LONG) / self.second;
        let near = sight.near(self.second);
        let snapped = sight
            .snaps
            .and_then(|heads| timeline.near(time, near, row, heads));
        let step = step(STEP * sight.fine / self.second);
        snapped.unwrap_or_else(|| exact((time / step).round() * step))
    }

    /// What two clicks put here: a Key or a Clip into the track on whose row the place lies, or a marker on the scale.
    pub fn free_at<'s>(
        &self,
        timeline: &Timeline,
        at: Point,
        sight: impl Into<Sight<'s>>,
    ) -> Option<New> {
        let sight = sight.into();
        let time = |row: Row| self.time_at(timeline, at.x, Some(row), sight);
        if self.is_on_the_scale(at) {
            return Some(New::Marker(time(Row::Markers)));
        }
        let is_there = |row: &Rect| {
            let is_in_it = at.y >= row.y && at.y <= row.bottom();
            is_in_it && at.x >= row.x && at.x <= row.right()
        };
        let track = self.rows.iter().position(is_there)?;
        let of = &timeline.tracks[track];
        let time = time(Row::Track(track));
        if !of.clips.is_empty() {
            return Some(New::Clip(track, time));
        }
        let mut keys = of.keys.iter().zip(&self.keys[track]);
        let like = keys.find_map(|(key, at)| Some((key.number?, at)));
        let value = like.map(|(number, of)| {
            let value = number + (of.y - at.y) * self.a_point_is(timeline, track);
            self.in_steps(timeline, track, value, sight.fine)
        });
        (!of.keys.is_empty()).then_some(New::Key(track, Goal { time, value }))
    }

    /// The loop that a hand draws from one place on the scale to another one. It ends where another one stands (LINE-25).
    pub fn spans<'s>(
        &self,
        timeline: &Timeline,
        (from, to): (Point, Point),
        sight: impl Into<Sight<'s>>,
    ) -> Option<Stretch> {
        let sight = sight.into();
        let [a, b] = [from, to].map(|at| self.time_at(timeline, at.x, None, sight));
        let others = || timeline.loops.iter();
        // Another one can end more exactly than this one can begin.
        let is_in = |of: &Stretch| exact(of.from) < a && a < exact(of.to);
        if a == b || others().any(is_in) {
            return None;
        }
        let lone = || timeline.lone_times.iter().copied();
        let ends = others().map(|of| of.to).chain(lone());
        let ends = ends.filter(|to| exact(*to) <= a);
        let begins = others().map(|of| of.from).chain(lone());
        let begins = begins.filter(|from| exact(*from) >= a);
        let least = written(ends.fold(f64::NEG_INFINITY, f64::max), f64::ceil);
        let most = written(begins.fold(f64::INFINITY, f64::min), f64::floor);
        let (from, to) = (a.min(b).max(least), a.max(b).min(most));
        let range = 0..0;
        (from < to).then_some(Stretch { from, to, range })
    }

    /// By how much a value grows over a point of the height of its track.
    fn a_point_is(&self, timeline: &Timeline, track: usize) -> f64 {
        let numbers = timeline.tracks[track].keys.iter();
        let numbers = numbers.filter_map(|key| key.number);
        let least = numbers.clone().fold(f64::INFINITY, f64::min);
        let most = numbers.clone().fold(f64::NEG_INFINITY, f64::max);
        let whole = match most > least {
            true => most - least,
            // Where all are the same, the row is as high as that, but not as nothing.
            false => numbers.fold(0.0, |high, of| of.abs().max(high)).max(1.0),
        };
        whole / (self.rows[track].height - 2.0 * INSET)
    }

    /// In which steps a hand moves a value: 1, 2 or 5 of the digit that it can still see, and whole ones where no value of
    /// the track is a `Float`.
    fn value_step(&self, timeline: &Timeline, track: usize, fine: f64) -> f64 {
        let least = self.a_point_is(timeline, track) * fine;
        let digit = 10_f64.powf(least.log10().floor());
        let steps = [digit, 2.0 * digit, 5.0 * digit, 10.0 * digit];
        let step = steps.into_iter().find(|step| *step >= least);
        let step = step.unwrap_or(least);
        match timeline.tracks[track].goes() {
            Goes::Along => step,
            Goes::Jumps | Goes::Unknown => step.max(1.0).round(),
        }
    }

    /// A value in whole steps, as far as the numbers of its type go (NUM-12).
    fn in_steps(&self, timeline: &Timeline, track: usize, value: f64, fine: f64) -> f64 {
        let step = self.value_step(timeline, track, fine);
        let (least, most) = match timeline.tracks[track].goes() {
            Goes::Along => (-3.4e38, 3.4e38),
            Goes::Jumps | Goes::Unknown => (i32::MIN.into(), i32::MAX.into()),
        };
        ((value / step).round() * step).clamp(least, most)
    }

    /// A track that one has chosen.
    pub(super) fn track_held(&self, track: usize) -> Vec<Mark> {
        let rows = self.rows.get(track).into_iter();
        let marks = rows.map(|row| {
            let whole = Rect {
                x: -2.0,
                width: row.right() + 2.0,
                ..*row
            };
            Mark::Plate(whole, 2.0, look::of_what_is_held())
        });
        marks.collect()
    }

    /// The loop that a hand draws, with its times and what stands there, too, these heads among that.
    pub(super) fn span_held(&self, timeline: &Timeline, of: Stretch, heads: &[f64]) -> Vec<Mark> {
        let ink = look::of_what_is_held();
        let bar = self.stretch(of.from, of.to, 1.0, SMALL_LINE - 2.0);
        let bottom = self.bottom - BETWEEN;
        let mut out = vec![Mark::Plate(bar, 3.0, ink)];
        let times = [of.from, of.to];
        let met = times.map(|time| timeline.stands_at(time, None, heads));
        self.meets(&mut out, met.iter().flatten());
        for x in [bar.x, bar.right()] {
            out.push(Mark::Line(down(x, self.line, bottom), ink));
        }
        let [begin, end] = times.map(told_exactly);
        let [first, last] = met.map(with_its_name);
        let text = format!("{begin}{first} to {end}{last}");
        self.tells(&mut out, bar.right(), text);
        out
    }

    /// A line that is wider where something else stands at the same time.
    fn meets<'m>(&self, out: &mut Vec<Mark>, met: impl Iterator<Item = &'m Meets<'m>>) {
        let bottom = self.bottom - BETWEEN;
        let lines = met.map(|of| down(self.x_of(of.time), self.line, bottom));
        out.extend(lines.map(|line| Mark::Line(line, look::of_what_it_meets())));
    }

    /// Words beside a place of the scale, over what stands there.
    fn tells(&self, out: &mut Vec<Mark>, x: f64, text: String) {
        let is_the_end = x > self.from + LONG / 2.0;
        let width = small(&text) + 6.0;
        let ground = Rect {
            x: if is_the_end { x - 2.0 - width } else { x + 2.0 },
            y: self.line - 1.0,
            width,
            height: SMALL_LINE,
        };
        out.push(Mark::Plate(ground, 2.0, look::of_the_ground()));
        out.push(Mark::Word(Word {
            at: Point {
                x: if is_the_end { x - 5.0 } else { x + 5.0 },
                y: self.line,
            },
            is_the_end,
            letters: look::of_a_condition(),
            text,
        }));
    }

    /// A part where a hand holds it, over the score as the text has it, and what stands at the same time, these heads among
    /// that.
    pub fn held(&self, timeline: &Timeline, part: Part, goal: Goal, heads: &[f64]) -> Vec<Mark> {
        let x = self.x_of(goal.time);
        let bottom = self.bottom - BETWEEN;
        let ink = look::of_what_is_held();
        let mut out = Vec::new();
        // As long as it was, but no further than the scale goes.
        let bar = |bar: &Rect, x: f64, width: f64| {
            let width = width.min(self.from + LONG + BEHIND - x).max(1.0);
            Mark::Plate(Rect { x, width, ..*bar }, 3.0, ink)
        };
        let until = |bar: &Rect| (x - bar.x).max(1.0);
        match part {
            Part::Key(track, k) => {
                let row = &self.rows[track];
                let was = self.keys[track][k];
                let number = timeline.tracks[track].keys[k].number;
                let up = goal.value.zip(number).map_or(0.0, |(goal, was)| goal - was);
                let y = was.y - up / self.a_point_is(timeline, track);
                let y = y.clamp(row.y, row.bottom());
                out.push(Mark::Line(down(x, row.y, row.bottom()), ink));
                out.push(Mark::Dot(Point { x, y }, 2.0 * KEY, ink));
            }
            Part::Clip(track, k) => {
                let of = &self.clips[track][k];
                out.push(bar(of, x, of.width));
                // Where one takes hold of how it comes and goes, as long as it stands where it is.
                if x == of.x {
                    let (comes, goes) = self.corners(&timeline.tracks[track].clips[k], of);
                    let corners = [Some(comes), goes].into_iter().flatten();
                    out.extend(corners.map(|at| Mark::Dot(at, KEY, ink)));
                }
            }
            Part::ClipBegin(track, k) => {
                let of = &self.clips[track][k];
                out.push(bar(of, x, of.right() - x));
            }
            Part::FadeIn(track, k) | Part::FadeOut(track, k) => {
                let of = &self.clips[track][k];
                let edge = match part {
                    Part::FadeIn(..) => of.x,
                    _ => of.right(),
                };
                let at = Point { x, y: of.y };
                let from = Point {
                    x: edge,
                    y: of.bottom(),
                };
                let pieces = vec![Piece::To(at)];
                out.push(Mark::Line(Way { from, pieces }, ink));
                out.push(Mark::Dot(at, 1.5 * KEY, ink));
            }
            Part::ClipEnd(track, k) => {
                let of = &self.clips[track][k];
                out.push(bar(of, of.x, until(of)));
            }
            Part::Loop(k) => out.push(bar(&self.loops[k], x, self.loops[k].width)),
            Part::LoopBegin(k) => {
                let of = &self.loops[k];
                out.push(bar(of, x, of.right() - x));
            }
            Part::LoopEnd(k) => {
                out.push(bar(&self.loops[k], self.loops[k].x, until(&self.loops[k])))
            }
            Part::Marker(_) | Part::Track(_) => {}
        }
        let [begin, end] = timeline.meets(part, goal, heads);
        self.meets(&mut out, begin.iter().chain(&end));
        out.push(Mark::Line(down(x, self.line, bottom), ink));
        let takes = timeline.fades(part, goal.time);
        let takes = takes.map(|takes| format!("{} s", exactly(takes)));
        let mut text = takes.unwrap_or_else(|| told_exactly(goal.time)) + &with_its_name(begin);
        if let Some(end) = end {
            text += &format!(" to {}{}", told_exactly(end.time), with_its_name(Some(end)));
        }
        if let Some(value) = goal.value {
            text += &format!("  {}", short(&format!("{}", exactly(value)), LONGEST));
        }
        self.tells(&mut out, x, text);
        out
    }

    /// What is drawn of it.
    pub(super) fn marks(&self, timeline: &Timeline) -> Vec<Mark> {
        let mut out = Vec::new();
        let bottom = self.bottom - BETWEEN;
        let word = |x: f64, y: f64, letters, text: String| {
            Mark::Word(Word {
                at: Point { x, y },
                is_the_end: false,
                letters,
                text,
            })
        };
        for row in &self.rows {
            out.push(Mark::Plate(*row, 2.0, look::of_a_row()));
        }
        let letters = look::of_a_quiet_word();
        out.push(word(0.0, self.line, letters, ADDS.to_string()));
        for &time in &self.times {
            let x = self.x_of(time);
            out.push(Mark::Line(down(x, SMALL_LINE, bottom), look::of_a_time()));
            out.push(word(
                x + 2.0,
                self.line,
                look::of_a_quiet_word(),
                told(time),
            ));
        }
        for at in &self.loops {
            out.push(Mark::Plate(*at, 3.0, look::of_a_loop()));
        }
        for ((track, row), (bars, points)) in timeline
            .tracks
            .iter()
            .zip(&self.rows)
            .zip(self.clips.iter().zip(&self.keys))
        {
            let middle = row.y + row.height / 2.0 + 4.0;
            out.push(word(
                0.0,
                middle,
                look::of_a_condition(),
                track.name.clone(),
            ));
            // Where the next one in its lane begins, none lies before the one before it.
            let (lanes, count) = lanes_of(track);
            let mut nexts = vec![self.from + LONG + BEHIND; count];
            let ends = lanes.iter().zip(bars).rev();
            let ends = ends.map(|(&lane, bar)| std::mem::replace(&mut nexts[lane], bar.x));
            let ends: Vec<f64> = ends.collect();
            for ((clip, bar), end) in track.clips.iter().zip(bars).zip(ends.into_iter().rev()) {
                self.draws_a_clip(&mut out, clip, bar, end);
            }
            let values = self.values(track, points);
            draws_the_keys(&mut out, track, points, values, row);
        }
        for (marker, at) in timeline.markers.iter().zip(&self.markers) {
            out.push(Mark::Line(down(at.x, at.y, bottom), look::of_a_marker()));
            let name = marker.name.clone();
            let letters = look::of_a_condition();
            out.push(word(at.x + 4.0, at.y + SMALL_LINE - 4.0, letters, name));
        }
        for (k, text) in timeline.others.iter().enumerate() {
            let y = self.bottom + (k + 1) as f64 * SMALL_LINE - 4.0;
            let room = (self.width / SMALL) as usize;
            out.push(word(0.0, y, look::of_a_quiet_word(), short(text, room)));
        }
        out
    }

    /// The bar of a Clip with its name, and a slope where it comes and where it goes. The next bar beside it begins at
    /// `end`: until there its name may go on, or as much of it as fits.
    fn draws_a_clip(&self, out: &mut Vec<Mark>, clip: &Clip, bar: &Rect, end: f64) {
        out.push(Mark::Plate(*bar, 3.0, look::of_a_clip()));
        let (left, right, bottom) = (bar.x, bar.x + bar.width, bar.y + bar.height);
        // At this place one of its fades lets it be there with this share (LINE-19). Where both do at once it is there
        // with the one times the other (LINE-34), of which one sees both.
        let share = |x: f64, share: f64| Point {
            x,
            y: bottom - share * bar.height,
        };
        let slope = |from: Point, to: Point| {
            let pieces = vec![Piece::To(to)];
            Mark::Line(Way { from, pieces }, look::of_a_fade())
        };
        // One that takes longer than the Clip never comes to its end.
        let takes = clip.until.map_or(f64::INFINITY, |until| until - clip.from);
        let done = |fade: f64| (takes / fade).clamp(0.0, 1.0);
        if clip.fade_in > 0.0 {
            let there = (left + clip.fade_in * self.second).min(right);
            out.push(slope(share(left, 0.0), share(there, done(clip.fade_in))));
        }
        if clip.fade_out > 0.0 && clip.until.is_some() {
            let there = (right - clip.fade_out * self.second).max(left);
            out.push(slope(share(there, done(clip.fade_out)), share(right, 0.0)));
        }
        let x = left + 4.0;
        let whole = match &clip.starts_as {
            None => clip.source.clone(),
            Some(starts) => format!("{} :from {starts}", clip.source),
        };
        let room = ((end - x) / SMALL).max(0.0) as usize;
        if room < 2 {
            return;
        }
        let text = short(&whole, room);
        out.push(Mark::Word(Word {
            at: Point {
                x,
                y: bar.y + bar.height / 2.0 + 4.0,
            },
            is_the_end: false,
            letters: look::of_a_condition(),
            text,
        }));
    }
}

/// Where the value of a Key stands, and how much of it.
struct Value {
    /// Where it begins, or ends if it stands before its point.
    x: f64,
    is_behind: bool,
    end: f64,
    text: String,
}

/// For each Clip of a track the lane it lies in, and how many there are. Those that lie over each other in time lie in
/// several, the later one below.
fn lanes_of(track: &Track) -> (Vec<usize>, usize) {
    let mut lanes: Vec<f64> = Vec::new();
    let mut places = Vec::new();
    for clip in &track.clips {
        let lane = lanes.iter().position(|end| *end <= clip.from);
        let lane = lane.unwrap_or(lanes.len());
        if lane == lanes.len() {
            lanes.push(0.0);
        }
        lanes[lane] = clip.until.unwrap_or(f64::INFINITY);
        places.push(lane);
    }
    (places, lanes.len())
}

/// The Keys of a track: the way of the value from the left end of the row to its right one (LINE-11 to LINE-14), a
/// point for each, and beside it its value. Where the text says no number there is no way, and a line over the row says
/// when that value comes.
fn draws_the_keys(
    out: &mut Vec<Mark>,
    track: &Track,
    points: &[Point],
    values: Vec<Option<Value>>,
    row: &Rect,
) {
    let keys = &track.keys;
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return;
    };
    let goes = track.goes();
    let ink = look::of_a_way();
    let mut draws = |from: Point, pieces: Vec<Piece>| {
        out.push(Mark::Line(Way { from, pieces }, ink));
    };
    let has_a_height = |k: usize| keys[k].number.is_some();
    if has_a_height(0) {
        draws(Point { x: row.x, ..*first }, vec![Piece::To(*first)]);
    }
    for (k, pair) in points.windows(2).enumerate() {
        if goes == Goes::Unknown || !has_a_height(k) || !has_a_height(k + 1) {
            continue;
        }
        let (a, b) = (pair[0], pair[1]);
        let between = |x: f64, y: f64| Point {
            x: a.x + x * (b.x - a.x),
            y: a.y + y * (b.y - a.y),
        };
        // These curves are squares (STATE-36 to STATE-39), and so is a curve around a corner.
        let pieces = match keys[k + 1].ease {
            _ if goes == Goes::Jumps => vec![Piece::To(between(1.0, 0.0)), Piece::To(b)],
            Ease::Straight => vec![Piece::To(b)],
            Ease::In => vec![Piece::Around(between(0.5, 0.0), b)],
            Ease::Out => vec![Piece::Around(between(0.5, 1.0), b)],
            Ease::InOut => vec![
                Piece::Around(between(0.25, 0.0), between(0.5, 0.5)),
                Piece::Around(between(0.75, 1.0), b),
            ],
        };
        draws(a, pieces);
    }
    let right = row.x + row.width;
    if has_a_height(keys.len() - 1) {
        draws(*last, vec![Piece::To(Point { x: right, ..*last })]);
    }
    for ((key, at), value) in keys.iter().zip(points).zip(values) {
        out.push(match key.number {
            Some(_) => Mark::Dot(*at, KEY, look::of_a_key()),
            None => {
                let line = down(at.x, row.y + 2.0, row.y + row.height - 2.0);
                Mark::Line(line, look::of_a_key_without_a_height())
            }
        });
        let Some(value) = value else {
            continue;
        };
        // Above or below it, where the row has more room.
        let is_high = at.y < row.y + row.height / 2.0;
        let y = match key.number {
            None => at.y + 4.0,
            Some(_) if is_high => at.y + 11.0,
            Some(_) => at.y - 3.0,
        };
        out.push(Mark::Word(Word {
            at: Point { x: value.x, y },
            is_the_end: !value.is_behind,
            letters: look::of_a_quiet_word(),
            text: value.text,
        }));
    }
}

fn down(x: f64, from: f64, to: f64) -> Way {
    Way {
        from: Point { x, y: from },
        pieces: vec![Piece::To(Point { x, y: to })],
    }
}

/// A time as it is written at the scale: `m:ss`, from an hour on `h:mm:ss`, with a part of a second where it has one.
pub fn told(time: f64) -> String {
    told_to(time, 1)
}

/// The name of the marker there, behind a time.
fn with_its_name(met: Option<Meets>) -> String {
    let name = met.and_then(|of| of.name);
    name.map_or(String::new(), |name| format!("  {name}"))
}

/// The same with thousandths, for somebody who moves it.
pub fn told_exactly(time: f64) -> String {
    told_to(time, 3)
}

fn told_to(time: f64, digits: usize) -> String {
    let sign = if time < 0.0 { "-" } else { "" };
    let whole = 10_i64.pow(digits as u32);
    let parts = (time.abs() * whole as f64).round() as i64;
    let (seconds, part) = (parts / whole, parts % whole);
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let mut out = match hours {
        0 => format!("{sign}{minutes}:{seconds:02}"),
        _ => format!("{sign}{hours}:{minutes:02}:{seconds:02}"),
    };
    if part != 0 {
        out += format!(".{part:0digits$}").trim_end_matches('0');
    }
    out
}
