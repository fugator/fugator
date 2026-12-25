//! Where everything of a `Timeline` lies in its node: a row for each track, one below the other, over one scale of time
//! that begins at the left with 0. A Key stands at its time, with the way to the next one; a Clip is a bar. Above the
//! tracks stand the times, the loops and the names of the markers.

use super::drawing::{Mark, Piece, Way, Word};
use super::face::{SMALL_LINE, small};
use super::layout::{Point, Rect};
use super::look;
use super::timeline::{Clip, Ease, Key, Timeline, Track};

/// How long the scale is, whatever time it takes.
const LONG: f64 = 560.0;
/// From the names of the tracks to the scale, and what is left free behind it.
const APART: f64 = 10.0;
const BEHIND: f64 = 16.0;
/// How high the row of a track is, that of a loop, and how far apart two rows are.
const ROW: f64 = 30.0;
const LOOP: f64 = 12.0;
const BETWEEN: f64 = 5.0;
/// How far a value stays from the edge of its row.
const INSET: f64 = 5.0;
/// How large the point of a Key is.
const KEY: f64 = 2.5;
/// How near two times may stand to one another on the scale.
const NEAR: f64 = 64.0;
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
    /// Where the scale begins and how far a second goes on it.
    from: f64,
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
        let end = if timeline.end > 0.0 {
            timeline.end
        } else {
            1.0
        };
        let second = LONG / end;
        let step = STEPS.into_iter().find(|step| step * second >= NEAR);
        let step = step.unwrap_or((NEAR / second / 3600.0).ceil() * 3600.0);
        let times = (0..)
            .map(|k| k as f64 * step)
            .take_while(|time| *time <= end);
        let mut out = Score {
            from,
            second,
            times: times.collect(),
            line: SMALL_LINE - 4.0,
            ..Score::default()
        };
        let mut y = SMALL_LINE;
        let mut lanes: Vec<f64> = Vec::new();
        for marker in &timeline.markers {
            // The names stand in as many lines as they need so as not to lie on one another.
            let x = out.x_of(marker.at);
            let lane = lanes.iter().position(|end| *end < x).unwrap_or(lanes.len());
            if lane == lanes.len() {
                lanes.push(0.0);
            }
            lanes[lane] = x + small(&marker.name) + APART;
            out.markers.push(Point {
                x,
                y: y + lane as f64 * SMALL_LINE,
            });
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
            let row = Rect {
                x: from,
                y,
                width: LONG,
                height: ROW,
            };
            out.rows.push(row);
            out.clips.push(out.bars(track, &row, end));
            out.keys.push(out.points(track, &row));
            y += ROW + BETWEEN;
        }
        out.bottom = y;
        y += timeline.others.len() as f64 * SMALL_LINE;
        let beside = timeline.others.iter().map(|of| small(of));
        let names = timeline.markers.iter().zip(&out.markers);
        let names = names.map(|(of, at)| at.x + small(&of.name) + APART);
        out.width = beside.chain(names).fold(from + LONG + BEHIND, f64::max);
        out.height = y;
        out
    }

    /// Where a time stands on the scale. One from before its beginning stands there, and one from behind its end there.
    pub fn x_of(&self, time: f64) -> f64 {
        self.from + (time * self.second).clamp(0.0, LONG)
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

    /// The bars of the Clips of a track. Those that lie over each other in time share the height of the row, the later
    /// one below.
    fn bars(&self, track: &Track, row: &Rect, end: f64) -> Vec<Rect> {
        let until = |clip: &Clip| clip.until.unwrap_or(f64::INFINITY);
        let mut lanes: Vec<f64> = Vec::new();
        let mut places = Vec::new();
        for clip in &track.clips {
            let lane = lanes.iter().position(|end| *end <= clip.from);
            let lane = lane.unwrap_or(lanes.len());
            if lane == lanes.len() {
                lanes.push(0.0);
            }
            lanes[lane] = until(clip);
            places.push(lane);
        }
        let high = row.height / lanes.len().max(1) as f64;
        let bars = track.clips.iter().zip(places).map(|(clip, lane)| {
            let y = row.y + lane as f64 * high;
            // One without an end reaches as far as the scale and beyond.
            let mut bar = self.stretch(clip.from, until(clip).min(end), y, high);
            if clip.until.is_none() {
                bar.width = row.x + row.width + BEHIND - bar.x;
            }
            bar
        });
        bars.collect()
    }

    /// The points of the Keys of a track: a number stands the higher the larger it is.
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

    /// The line of a head at this time, over all tracks.
    pub fn head(&self, time: f64) -> Way {
        let x = self.x_of(time);
        down(x, self.line, self.bottom - BETWEEN)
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
            for (clip, bar) in track.clips.iter().zip(bars) {
                self.draws_a_clip(&mut out, clip, bar);
            }
            draws_the_keys(&mut out, &track.keys, points, row);
        }
        for (marker, at) in timeline.markers.iter().zip(&self.markers) {
            out.push(Mark::Line(down(at.x, at.y, bottom), look::of_a_marker()));
            let name = marker.name.clone();
            let letters = look::of_a_condition();
            out.push(word(at.x + 4.0, at.y + SMALL_LINE - 4.0, letters, name));
        }
        for (k, text) in timeline.others.iter().enumerate() {
            let y = self.bottom + (k + 1) as f64 * SMALL_LINE - 4.0;
            out.push(word(0.0, y, look::of_a_quiet_word(), text.clone()));
        }
        out
    }

    /// The bar of a Clip with its name, and a slope where it comes and where it goes.
    fn draws_a_clip(&self, out: &mut Vec<Mark>, clip: &Clip, bar: &Rect) {
        out.push(Mark::Plate(*bar, 3.0, look::of_a_clip()));
        let (top, bottom) = (bar.y, bar.y + bar.height);
        let slope = |from: (f64, f64), to: (f64, f64)| {
            let [from, to] = [from, to].map(|(x, y)| Point { x, y });
            let pieces = vec![Piece::To(to)];
            Mark::Line(Way { from, pieces }, look::of_a_fade())
        };
        let right = bar.x + bar.width;
        if clip.fade_in > 0.0 {
            let there = (bar.x + clip.fade_in * self.second).min(right);
            out.push(slope((bar.x, bottom), (there, top)));
        }
        if clip.fade_out > 0.0 && clip.until.is_some() {
            let there = (right - clip.fade_out * self.second).max(bar.x);
            out.push(slope((there, top), (right, bottom)));
        }
        let x = bar.x + 4.0;
        let room = right - x;
        if small(&clip.source) < room {
            out.push(Mark::Word(Word {
                at: Point {
                    x,
                    y: (top + bottom) / 2.0 + 4.0,
                },
                is_the_end: false,
                letters: look::of_a_condition(),
                text: clip.source.clone(),
            }));
        }
    }
}

/// The Keys of a track: the way of the value from the left end of the row to its right one (LINE-11 to LINE-14), a
/// point for each, and beside it its value where there is room.
fn draws_the_keys(out: &mut Vec<Mark>, keys: &[Key], points: &[Point], row: &Rect) {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return;
    };
    let goes = keys.iter().all(|key| key.number.is_some());
    let ink = look::of_a_way(goes);
    let mut pieces = vec![Piece::To(*first)];
    for (key, pair) in keys[1..].iter().zip(points.windows(2)) {
        let (a, b) = (pair[0], pair[1]);
        let between = |x: f64, y: f64| Point {
            x: a.x + x * (b.x - a.x),
            y: a.y + y * (b.y - a.y),
        };
        // These curves are squares (STATE-36 to STATE-39), and so is a curve around a corner.
        match key.ease {
            Ease::Straight => pieces.push(Piece::To(b)),
            Ease::In => pieces.push(Piece::Around(between(0.5, 0.0), b)),
            Ease::Out => pieces.push(Piece::Around(between(0.5, 1.0), b)),
            Ease::InOut => pieces.extend([
                Piece::Around(between(0.25, 0.0), between(0.5, 0.5)),
                Piece::Around(between(0.75, 1.0), b),
            ]),
        }
    }
    let to_the_edge = |x: f64, y: f64| Point { x, y };
    pieces.push(Piece::To(to_the_edge(row.x + row.width, last.y)));
    let from = to_the_edge(row.x, first.y);
    out.push(Mark::Line(Way { from, pieces }, ink));
    let ends = points.iter().skip(1).map(|next| next.x);
    let ends = ends.chain([row.x + row.width]);
    let mut before = row.x;
    for ((key, at), end) in keys.iter().zip(points).zip(ends) {
        out.push(Mark::Dot(*at, KEY, look::of_a_key()));
        let (wide, apart) = (small(&key.value), KEY + 3.0);
        let begin = std::mem::replace(&mut before, at.x);
        // Behind its point, or before it where no other one comes behind.
        let is_behind = at.x + apart + wide < end - KEY;
        if is_behind || begin + KEY < at.x - apart - wide {
            // Above or below it, where the row has more room.
            let is_high = at.y < row.y + row.height / 2.0;
            out.push(Mark::Word(Word {
                at: Point {
                    x: if is_behind {
                        at.x + apart
                    } else {
                        at.x - apart
                    },
                    y: if is_high { at.y + 11.0 } else { at.y - 3.0 },
                },
                is_the_end: !is_behind,
                letters: look::of_a_quiet_word(),
                text: key.value.clone(),
            }));
        }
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
    let tenths = (time * 10.0).round() as i64;
    let (seconds, part) = (tenths / 10, tenths % 10);
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let mut out = match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    };
    if part != 0 {
        out += &format!(".{part}");
    }
    out
}
