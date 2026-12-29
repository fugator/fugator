//! What stands in a score at a time that others can have, too: the markers, the ends of the loops, the Keys, a Clip where it
//! begins, has come, begins to go and ends, the time 0, and the playheads that somebody names. A hand that comes near one
//! of them gets its time to the last digit.

use std::ops::Range;

use super::Graph;
use super::slide::{Goal, Part, exact};
use super::timeline::Timeline;
use crate::play::Head;

/// How near the hand has to come, in points of the window.
const NEAR: f64 = 5.0;

/// How a hand sees a score.
#[derive(Clone, Copy, Debug)]
pub struct Sight<'a> {
    /// It sees nothing on the sheet that is smaller.
    pub fine: f64,
    /// Where the playheads stand to which it snaps; none where it snaps to nothing at all.
    pub snaps: Option<&'a [f64]>,
}

/// It snaps to nothing.
impl From<f64> for Sight<'_> {
    fn from(fine: f64) -> Self {
        Sight { fine, snaps: None }
    }
}

/// Where one thing does not begin together with another one: it would hide that, or the other one would last no time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Row {
    Track(usize),
    Markers,
}

/// A time at which something stands.
#[derive(Debug)]
struct Aim<'t> {
    time: f64,
    /// The form that says it.
    form: Option<&'t Range<usize>>,
    /// What is a marker has a name to be shown.
    name: Option<&'t str>,
    /// Where it begins there.
    row: Option<Row>,
}

/// Two things that stand at the same time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Meets<'t> {
    pub time: f64,
    /// Whether it is the end of what one moves, all of which goes with the hand.
    pub is_the_end: bool,
    /// That of the marker that stands there.
    pub name: Option<&'t str>,
}

impl Timeline {
    /// All that stands in it, and these heads. Of two at the same time that comes first of which one learns more.
    fn aims(&self, heads: &[f64]) -> Vec<Aim<'_>> {
        let bare = |time| Aim {
            time,
            form: None,
            name: None,
            row: None,
        };
        let markers = self.markers.iter().map(|of| Aim {
            form: Some(&of.range),
            name: Some(&of.name),
            row: Some(Row::Markers),
            ..bare(of.at)
        });
        let mut out: Vec<Aim> = markers.collect();
        out.extend(heads.iter().copied().chain([0.0]).map(bare));
        for of in &self.loops {
            out.extend([of.from, of.to].map(|time| Aim {
                form: Some(&of.range),
                ..bare(time)
            }));
        }
        for (track, of) in self.tracks.iter().enumerate() {
            let row = Some(Row::Track(track));
            out.extend(of.keys.iter().map(|key| Aim {
                form: Some(&key.range),
                row,
                ..bare(key.at)
            }));
            for clip in &of.clips {
                let form = Some(&clip.range);
                let (from, comes) = (clip.from, clip.fade_in);
                out.push(Aim {
                    form,
                    row,
                    ..bare(from)
                });
                let has_come = (comes > 0.0).then_some(from + comes);
                // Without an end of its own it ends where the next one has come, and goes along with that.
                let ends = clip.until.filter(|_| clip.has_an_end);
                let goes = ends.filter(|_| clip.fade_out > 0.0);
                let goes = goes.map(|until| until - clip.fade_out);
                let times = [has_come, goes, ends].into_iter().flatten();
                out.extend(times.map(|time| Aim { form, ..bare(time) }));
            }
        }
        out
    }

    /// The times of a part that go with the hand, from the first one on, and where it begins there: all of a Clip or a loop
    /// has two.
    fn edges(&self, part: Part) -> Vec<(f64, Option<Row>)> {
        let (row, end) = match part {
            Part::Key(track, _) | Part::ClipBegin(track, _) => (Some(Row::Track(track)), None),
            Part::Clip(track, k) => {
                let clip = self.clip(track, k).filter(|of| of.has_an_end);
                let long = clip.and_then(|of| Some(of.until? - of.from));
                (Some(Row::Track(track)), long)
            }
            Part::Loop(k) => (None, self.loops.get(k).map(|of| of.to - of.from)),
            Part::Marker(_) => (Some(Row::Markers), None),
            _ => (None, None),
        };
        let end = end.map(|long| (long, None));
        [(0.0, row)].into_iter().chain(end).collect()
    }

    /// Where a part comes to stand that a hand moves by so many seconds, if one of its ends comes so near to something else
    /// that it can stand there, too.
    pub(super) fn snapped(&self, part: Part, by: f64, near: f64, heads: &[f64]) -> Option<f64> {
        let hand = self.time_of(part)? + by;
        let form = self.form_of(part)?;
        let room = self.finest_room(part)?;
        let edges = self.edges(part);
        let aims = self.aims(heads).into_iter();
        let aims = aims.filter(|aim| aim.form != Some(&form));
        let goals = aims.flat_map(|aim| {
            let fits = |of: &&(f64, Option<Row>)| of.1.is_none() || of.1 != aim.row;
            let goals = edges.iter().filter(fits).map(|(long, _)| {
                let far = (hand + long - aim.time).abs();
                (far, exact(aim.time - long))
            });
            goals.collect::<Vec<_>>()
        });
        let goals = goals.filter(|(far, goal)| *far <= near && room.contains(goal));
        nearest(goals)
    }

    /// The time near this one at which something stands already, for what begins there anew.
    pub(super) fn near(
        &self,
        time: f64,
        near: f64,
        row: Option<Row>,
        heads: &[f64],
    ) -> Option<f64> {
        let aims = self.aims(heads).into_iter();
        let aims = aims.filter(|aim| row.is_none() || aim.row != row);
        let goals = aims.map(|aim| ((time - aim.time).abs(), exact(aim.time)));
        nearest(goals.filter(|(far, _)| *far <= near))
    }

    /// What stands at the same time as this part does with this goal.
    pub(super) fn meets(&self, part: Part, goal: Goal) -> Vec<Meets<'_>> {
        let form = self.form_of(part);
        let aims = self.aims(&[]).into_iter();
        let aims: Vec<Aim> = aims.filter(|aim| aim.form != form.as_ref()).collect();
        let edges = self.edges(part).into_iter();
        let met = edges.filter_map(|(long, row)| {
            let time = exact(goal.time + long);
            let is_it = |aim: &&Aim| exact(aim.time) == time && (row.is_none() || aim.row != row);
            let aim = aims.iter().find(is_it)?;
            Some(Meets {
                time,
                is_the_end: long > 0.0,
                name: aim.name,
            })
        });
        met.collect()
    }
}

/// The time of the one that is the least far away.
fn nearest(goals: impl Iterator<Item = (f64, f64)>) -> Option<f64> {
    let nearest = goals.min_by(|a, b| a.0.total_cmp(&b.0));
    nearest.map(|(_, goal)| goal)
}

impl Sight<'_> {
    /// How near that is on a scale where a second is so long, in seconds.
    pub(super) fn near(&self, second: f64) -> f64 {
        NEAR * self.fine / second
    }
}

impl Graph {
    /// The times at which these heads stand on the `Timeline` at this node.
    pub(super) fn heads_on(&self, node: usize, heads: &[Head]) -> Vec<f64> {
        let begins = self.nodes[node].range.start;
        let heads = heads.iter().filter(|of| of.at == begins);
        heads.map(|of| of.time).collect()
    }
}
