//! A score (`95-timeline`, SCORE-01 to SCORE-41): its clips in their order, the number that the next one gets, and how far
//! `record` has written.
//!
//! The clips lie in leaves of a few each, and whatever holds a score shares them with the ones made of it. So what changes
//! a score at one place copies one leaf, and `record` only the last one: it takes as long for a score of ten thousand
//! clips as for one of ten. Of each leaf it is known when its last clip ends, so that the clip that holds at a place is
//! found without a look at the others (SCORE-39).

use std::borrow::Cow;
use std::sync::{Arc, LazyLock, OnceLock};

use crate::Value;
use crate::column::{Data, Names, Piece};
use crate::island::SECOND;
use crate::library::{self, FIELDS_OF_A_CLIP, NONE, SOME};
use crate::time;

/// How many clips a leaf has at most; one with more becomes two.
const MOST: usize = 128;

/// The places of the fields of a clip (SCORE-03).
const NR: usize = 0;
pub(crate) const WHAT: usize = 1;
const AT: usize = 2;
const UNTIL: usize = 3;
const FROM: usize = 4;
const FADE_IN: usize = 5;
const FADE_OUT: usize = 6;

/// The number of a clip that no score holds yet (SCORE-05).
const NO_NUMBER: i32 = -1;

/// The names that the values of a clip are held with.
pub(crate) fn names_of_a_clip() -> &'static Arc<Names> {
    static NAMES: LazyLock<Arc<Names>> = LazyLock::new(|| Arc::new(library::names_of_a_clip()));
    &NAMES
}

/// Clips, one in each lane, of which each has only what the call of `clip` names (SCORE-04, SCORE-05).
pub(crate) fn clips(
    what: Data,
    at: Vec<i64>,
    until: Option<Data>,
    [from, fade_in, fade_out]: [Option<Data>; 3],
) -> Data {
    let lanes = at.len();
    let none = |of: Option<Data>| of.unwrap_or_else(|| Data::Duration(vec![0; lanes]));
    let fields = vec![
        Data::Int(vec![NO_NUMBER; lanes].into()),
        what,
        Data::Duration(at),
        until.unwrap_or_else(|| open(lanes)),
        none(from),
        none(fade_in),
        none(fade_out),
    ];
    Data::record(names_of_a_clip(), fields, lanes)
}

/// The end of so many clips that have none.
fn open(lanes: usize) -> Data {
    Data::case(names_of_an_end(), NONE, Vec::new(), lanes)
}

fn names_of_an_end() -> &'static Arc<Names> {
    static NAMES: LazyLock<Arc<Names>> = LazyLock::new(|| Arc::new(library::names_of_an_option()));
    &NAMES
}

/// The numbers of these clips.
pub(crate) fn numbers(clips: &Data) -> &[i32] {
    match &clips.fields()[NR] {
        Data::Int(numbers) => numbers,
        _ => unreachable!("the number of a clip is an Int"),
    }
}

fn times(clips: &Data, field: usize) -> &[i64] {
    match &clips.fields()[field] {
        Data::Duration(times) => times,
        _ => unreachable!("the times of a clip are of the type Duration"),
    }
}

/// When the clip in this lane ends; none for an open one (SCORE-10).
fn end(clips: &Data, lane: usize) -> Option<i64> {
    let (cases, payload) = clips.fields()[UNTIL].payload(SOME);
    match (cases[lane], payload) {
        (SOME, [Data::Duration(ends)]) => Some(ends[lane]),
        _ => None,
    }
}

/// The same clips with these numbers.
fn with_numbers(clips: &Data, numbers: Vec<i32>) -> Data {
    clips.with([(FIELDS_OF_A_CLIP[NR], Data::Int(numbers.into()))])
}

/// Some clips that lie one after the other, one at least.
#[derive(Clone, Debug)]
struct Leaf {
    /// One in each lane.
    clips: Data,
    /// When the last of them ends; none where one is open.
    end: Option<i64>,
    known: Known,
}

/// What is known of the numbers in the clips of a leaf, once someone asks for it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Known {
    pub(crate) is_finite: OnceLock<bool>,
    /// Whether one was never finite in the cell that holds it.
    pub(crate) has_never: OnceLock<bool>,
}

impl Leaf {
    fn new(clips: Data) -> Leaf {
        let ends = (0..clips.len()).map(|lane| end(&clips, lane));
        let end = ends.reduce(|a, b| Some(a?.max(b?)));
        Leaf {
            end: end.expect("a leaf has a clip"),
            clips,
            known: Known::default(),
        }
    }

    /// Where a clip stands: by its time, and at one time by its number (SCORE-08).
    fn place(&self, lane: usize) -> (i64, i32) {
        (times(&self.clips, AT)[lane], numbers(&self.clips)[lane])
    }

    /// Whether one of its clips can hold at `k`.
    fn reaches(&self, k: i64) -> bool {
        self.place(0).0 <= k && self.end.is_none_or(|end| k < end)
    }

    /// Whether this clip holds at `k` (SCORE-10).
    fn holds(&self, lane: usize, k: i64) -> bool {
        self.place(lane).0 <= k && end(&self.clips, lane).is_none_or(|end| k < end)
    }
}

/// These clips in leaves.
fn leaves(clips: &Data) -> Vec<Leaf> {
    let firsts = (0..clips.len()).step_by(MOST);
    let leaf = |first: usize| {
        let length = MOST.min(clips.len() - first);
        Leaf::new(Data::joined(&[(clips, first, length)]))
    };
    firsts.map(leaf).collect()
}

/// A score.
#[derive(Clone, Debug, Default)]
pub(crate) struct Score {
    /// All but the last leaf. It stands apart, so that these stay shared while `record` writes behind them.
    earlier: Arc<Vec<Leaf>>,
    last: Option<Leaf>,
    /// The number that no clip of it has ever had (SCORE-34).
    free: i32,
    /// How far `record` has written; none where it never has (SCORE-17).
    reach: Option<i64>,
}

/// A clip that holds at a place: what it carries, in this lane of these clips, the time that has gone in it (SCORE-12), and
/// the shares of the blends in which it is, each as what has gone of it and how long it lasts (SCORE-15).
pub(crate) struct Holding<'s> {
    pub(crate) clips: &'s Data,
    pub(crate) lane: usize,
    pub(crate) time: i64,
    pub(crate) blends: [Option<[i128; 2]>; 2],
}

impl Holding<'_> {
    pub(crate) fn what(&self) -> &Data {
        &self.clips.fields()[WHAT]
    }
}

/// What `record` is called with (SCORE-18 to SCORE-26).
pub(crate) struct Written<'d> {
    pub(crate) at: i64,
    /// In its first lane.
    pub(crate) what: &'d Data,
    /// The time of the clip at `at`, where the call says it (SCORE-23).
    pub(crate) from: Option<i64>,
}

impl Score {
    /// A score of these clips in the order of the list, which gives them their numbers (SCORE-06).
    pub(crate) fn of(clips: &Data) -> Score {
        let many = clips.len();
        if many == 0 {
            return Score::default();
        }
        let mut order: Vec<usize> = (0..many).collect();
        let at = times(clips, AT);
        order.sort_by_key(|&k| at[k]);
        let numbers = order.iter().map(|&k| number(k)).collect();
        Score {
            free: number(many),
            ..Score::with_leaves(leaves(&with_numbers(&clips.pick(&order), numbers)))
        }
    }

    /// A score as it was once held: its clips in their order, with their numbers.
    pub(crate) fn restored(clips: &Data, free: i32, reach: Option<i64>) -> Score {
        let leaves = match clips.len() {
            0 => Vec::new(),
            _ => leaves(clips),
        };
        Score {
            free,
            reach,
            ..Score::with_leaves(leaves)
        }
    }

    fn with_leaves(mut leaves: Vec<Leaf>) -> Score {
        let last = leaves.pop();
        Score {
            earlier: Arc::new(leaves),
            last,
            ..Score::default()
        }
    }

    pub(crate) fn free(&self) -> i32 {
        self.free
    }

    pub(crate) fn reach(&self) -> Option<i64> {
        self.reach
    }

    fn leaves(&self) -> impl DoubleEndedIterator<Item = &Leaf> {
        self.earlier.iter().chain(&self.last)
    }

    /// How many clips it has.
    pub(crate) fn len(&self) -> usize {
        self.pieces().map(Data::len).sum()
    }

    /// Its clips in their order, in rows of some each (SCORE-08).
    pub(crate) fn pieces(&self) -> impl Iterator<Item = &Data> {
        self.leaves().map(|leaf| &leaf.clips)
    }

    /// The same, each with what is known of it.
    pub(crate) fn known(&self) -> impl Iterator<Item = (&Data, &Known)> {
        self.leaves().map(|leaf| (&leaf.clips, &leaf.known))
    }

    /// How many entries these rows have: all of them, or those of the rows that nothing else holds.
    pub(crate) fn entries(&self, all: bool) -> usize {
        let of = |clips: &Data| {
            let entries = clips.len().saturating_mul(clips.size());
            entries.saturating_add(clips.entries(all))
        };
        let earlier = self.earlier.iter().map(|leaf| of(&leaf.clips));
        let earlier = match all || Arc::strong_count(&self.earlier) == 1 {
            true => earlier.fold(0, usize::saturating_add),
            false => 0,
        };
        let last = self.last.as_ref().map_or(0, |leaf| of(&leaf.clips));
        earlier.saturating_add(last)
    }

    /// It as a value. The walk is as deep as what the clips hold.
    pub(crate) fn value(&self) -> Value {
        let mut clips = Vec::with_capacity(self.len());
        for piece in self.pieces() {
            for lane in 0..piece.len() {
                clips.push(piece.value(lane));
            }
        }
        Value::Score {
            clips,
            free: self.free,
            reach: self.reach,
        }
    }

    /// The same in one row.
    pub(crate) fn clips(&self) -> Data {
        let pieces: Vec<Piece<'_>> = self.pieces().map(|of| (of, 0, of.len())).collect();
        match pieces[..] {
            [(one, ..)] => one.clone(),
            _ => Data::joined(&pieces),
        }
    }

    /// Rows of as many clips each, which are the same where both scores are; none where they are not. Rows that both
    /// share are left out.
    pub(crate) fn beside<'s>(&'s self, other: &'s Score) -> Option<Vec<[Cow<'s, Data>; 2]>> {
        let is_one = (self.free, self.reach) == (other.free, other.reach);
        if !is_one || self.len() != other.len() {
            return None;
        }
        let rows = || self.pieces().zip(other.pieces());
        if !rows().all(|(a, b)| a.len() == b.len()) {
            return Some(vec![[self, other].map(|of| Cow::Owned(of.clips()))]);
        }
        let differing = rows().filter(|(a, b)| !a.is_one_with(b));
        Some(differing.map(|(a, b)| [a, b].map(Cow::Borrowed)).collect())
    }

    /// The clips that hold at `k`, the latest first (SCORE-09, SCORE-10).
    pub(crate) fn holding(&self, k: i64) -> impl Iterator<Item = Holding<'_>> {
        let leaves = self.leaves().rev().filter(move |leaf| leaf.reaches(k));
        leaves.flat_map(move |leaf| {
            let lanes = (0..leaf.clips.len()).rev();
            let lanes = lanes.filter(move |&lane| leaf.holds(lane, k));
            lanes.map(move |lane| {
                let of = |field: usize| i128::from(times(&leaf.clips, field)[lane]);
                let gone = i128::from(k) - of(AT);
                let left = end(&leaf.clips, lane).map(|end| i128::from(end) - i128::from(k));
                // SCORE-15: one that is over, or that lasts no time, is none.
                let blend = |gone: i128, whole: i128| (gone < whole).then_some([gone, whole]);
                Holding {
                    clips: &leaf.clips,
                    lane,
                    time: time::bounded(gone + of(FROM)),
                    blends: [
                        blend(gone, of(FADE_IN)),
                        left.and_then(|left| blend(left, of(FADE_OUT))),
                    ],
                }
            })
        })
    }

    /// The latest clip: the row it lies in, and its lane there.
    fn latest(&self) -> Option<(&Data, usize)> {
        let clips = &self.last.as_ref()?.clips;
        Some((clips, clips.len() - 1))
    }

    /// `(record s k x)` (SCORE-18 to SCORE-25), for an `x` that is finite. `holds` says whether what a lane of these values
    /// has is `x` (SCORE-27).
    pub(crate) fn recorded(
        &self,
        new: &Written<'_>,
        holds: impl FnOnce(&Data, usize) -> bool,
    ) -> Score {
        let k = new.at;
        let latest = self.latest();
        let begins = latest.map(|(clips, lane)| times(clips, AT)[lane]);
        // SCORE-18.
        if self.reach.is_some_and(|reach| k < reach) || begins.is_some_and(|at| k < at) {
            return self.clone();
        }
        let open = latest.filter(|&(clips, lane)| end(clips, lane).is_none());
        if let Some((clips, lane)) = open {
            let of = |field: usize| i128::from(times(clips, field)[lane]);
            let time = i128::from(k) - of(AT) + of(FROM);
            // SCORE-24.
            let goes_on = new
                .from
                .is_none_or(|from| is_the_same_time(time, from.into()));
            if goes_on && holds(&clips.fields()[WHAT], lane) {
                // SCORE-19, SCORE-20.
                return Score {
                    reach: Some(k),
                    ..self.clone()
                };
            }
        }
        // SCORE-21, SCORE-23.
        let from = Data::Duration(vec![new.from.unwrap_or(0)]);
        let clip = self::clips(new.what.pick(&[0]), vec![k], None, [Some(from), None, None]);
        let clip = with_numbers(&clip, vec![self.free]);
        let mut score = Score {
            free: self.free.wrapping_add(1),
            reach: Some(k),
            ..self.clone()
        };
        let Some(Leaf { clips, .. }) = score.last.take() else {
            score.last = Some(Leaf::new(clip));
            return score;
        };
        let lane = clips.len() - 1;
        let ended = open.is_some().then(|| {
            let end = Data::case(names_of_an_end(), SOME, vec![Data::Duration(vec![k])], 1);
            clips.pick(&[lane]).with([(FIELDS_OF_A_CLIP[UNTIL], end)])
        });
        let mut pieces: Vec<Piece<'_>> = vec![(&clips, 0, lane)];
        match &ended {
            // SCORE-25.
            Some(_) if begins == Some(k) => {}
            // SCORE-22.
            Some(ended) => pieces.push((ended, 0, 1)),
            None => pieces.push((&clips, lane, 1)),
        }
        pieces.push((&clip, 0, 1));
        let clips = Data::joined(&pieces);
        // As the next ones come behind it, the leaf in front of it stays as it is.
        let first = clips.len() - 1;
        score.put(clips, first);
        score
    }

    /// The last leaf has these clips, or where they are too many the last two, of which the first has so many.
    fn put(&mut self, clips: Data, first: usize) {
        let mut leaves = in_two(clips, first);
        self.last = leaves.pop();
        if !leaves.is_empty() {
            Arc::make_mut(&mut self.earlier).append(&mut leaves);
        }
    }

    /// In place of this leaf these clips lie there.
    fn replace(&mut self, leaf: usize, clips: Data) {
        let half = clips.len() / 2;
        if leaf == self.earlier.len() {
            self.last = None;
            match clips.len() {
                // The one before it is the last now.
                0 if !self.earlier.is_empty() => {
                    self.last = Arc::make_mut(&mut self.earlier).pop();
                }
                0 => {}
                _ => self.put(clips, half),
            }
            return;
        }
        let new = match clips.len() {
            0 => Vec::new(),
            _ => in_two(clips, half),
        };
        Arc::make_mut(&mut self.earlier).splice(leaf..=leaf, new);
    }

    /// Puts a clip, the only one here, under this number where it belongs (SCORE-08).
    fn insert(&mut self, clip: &Data, number: i32) {
        let clip = with_numbers(clip, vec![number]);
        let place = (times(&clip, AT)[0], number);
        // The last leaf that begins before it, else the first one.
        let before = self.earlier.partition_point(|leaf| leaf.place(0) < place);
        let of_the_last = match &self.last {
            None => {
                self.last = Some(Leaf::new(clip));
                return;
            }
            Some(last) => before == self.earlier.len() && last.place(0) < place,
        };
        let leaf = match of_the_last || self.earlier.is_empty() {
            true => self.earlier.len(),
            false => before.saturating_sub(1),
        };
        let there = self.leaf(leaf);
        let many = there.clips.len();
        let lanes: Vec<usize> = (0..many).collect();
        let lane = lanes.partition_point(|&lane| there.place(lane) < place);
        let clips = Data::joined(&[
            (&there.clips, 0, lane),
            (&clip, 0, 1),
            (&there.clips, lane, many - lane),
        ]);
        self.replace(leaf, clips);
    }

    fn leaf(&self, leaf: usize) -> &Leaf {
        let last = || self.last.as_ref().expect("the last leaf is there");
        self.earlier.get(leaf).unwrap_or_else(last)
    }

    /// Takes the clip with this number away, and says whether there was one.
    fn take(&mut self, number: i32) -> bool {
        let found = self.leaves().enumerate().find_map(|(leaf, of)| {
            let lane = numbers(&of.clips).iter().position(|&of| of == number)?;
            Some((leaf, lane))
        });
        let Some((leaf, lane)) = found else {
            return false;
        };
        let clips = &self.leaf(leaf).clips;
        let rest = clips.len() - lane - 1;
        let rest = Data::joined(&[(clips, 0, lane), (clips, lane + 1, rest)]);
        self.replace(leaf, rest);
        true
    }

    /// `(Insert c)` with this one clip (SCORE-30).
    pub(crate) fn with_one_more(&mut self, clip: &Data) {
        self.insert(clip, self.free);
        self.free = self.free.wrapping_add(1);
    }

    /// `(Remove n)` (SCORE-31, SCORE-33).
    pub(crate) fn without(&mut self, number: i32) {
        self.take(number);
    }

    /// `(Replace n c)` (SCORE-32, SCORE-33).
    pub(crate) fn with_another(&mut self, number: i32, clip: &Data) {
        if self.take(number) {
            self.insert(clip, number);
        }
    }

    /// The same score with what this gives for the clips of a leaf, the same ones with other things in them; none where
    /// it gives something for no leaf.
    pub(crate) fn each(&self, mut new: impl FnMut(&Data) -> Option<Data>) -> Option<Score> {
        let mut is_new = false;
        let mut leaf = |of: &Leaf| match new(&of.clips) {
            Some(clips) => {
                is_new = true;
                Leaf {
                    clips,
                    end: of.end,
                    known: Known::default(),
                }
            }
            None => of.clone(),
        };
        let score = Score {
            earlier: Arc::new(self.earlier.iter().map(&mut leaf).collect()),
            last: self.last.as_ref().map(&mut leaf),
            ..*self
        };
        is_new.then_some(score)
    }
}

/// The number of the clip at this place of a list.
fn number(k: usize) -> i32 {
    i32::try_from(k).expect("a list has fewer elements")
}

/// Whether two times in a clip are less than a millisecond apart (SCORE-24).
fn is_the_same_time(a: i128, b: i128) -> bool {
    1000 * (a - b).abs() < SECOND
}

/// These clips in one leaf, or where they are too many in two, of which the first has so many.
fn in_two(clips: Data, first: usize) -> Vec<Leaf> {
    let many = clips.len();
    if many <= MOST {
        return vec![Leaf::new(clips)];
    }
    let parts = [(&clips, 0, first), (&clips, first, many - first)];
    parts.map(|part| Leaf::new(Data::joined(&[part]))).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clips that carry an Int, each with its time and its end.
    fn row(of: &[(i32, i64, Option<i64>)]) -> Data {
        let end = |&(_, _, end): &(i32, i64, Option<i64>)| match end {
            None => open(1),
            Some(end) => {
                let end = Data::Duration(vec![end]);
                Data::case(names_of_an_end(), SOME, vec![end], 1)
            }
        };
        let ends: Vec<Data> = of.iter().map(end).collect();
        let ends: Vec<Piece<'_>> = ends.iter().map(|end| (end, 0, 1)).collect();
        let what: Vec<i32> = of.iter().map(|&(what, ..)| what).collect();
        let at = of.iter().map(|&(_, at, _)| at).collect();
        clips(
            Data::Int(what.into()),
            at,
            Some(Data::joined(&ends)),
            [None, None, None],
        )
    }

    /// So many clips, each of which ends where the next one begins.
    fn long(many: i32) -> Score {
        let one = |k: i32| {
            (
                k,
                i64::from(k) * SECOND as i64,
                Some(i64::from(k + 1) * SECOND as i64),
            )
        };
        Score::of(&row(&(0..many).map(one).collect::<Vec<_>>()))
    }

    /// How many leaves the first score does not share with the second.
    fn own(of: &Score, with: &Score) -> usize {
        let shared = |a: &Leaf| with.leaves().any(|b| a.clips.is_one_with(&b.clips));
        of.leaves().filter(|leaf| !shared(leaf)).count()
    }

    /// SCORE-39: what one writes or changes copies a leaf or two, in a score of ten thousand clips as in one of ten.
    #[test]
    fn a_change_leaves_the_others_as_they_are() {
        let before = long(10_000);
        let mut score = before.clone();
        for k in 0..300 {
            let at = (20_000 + k) * SECOND as i64;
            let what = Data::Int(vec![-(k as i32)].into());
            let new = Written {
                at,
                what: &what,
                from: None,
            };
            let next = score.recorded(&new, |_, _| false);
            let is_shared = Arc::ptr_eq(&score.earlier, &next.earlier);
            assert!(
                is_shared || next.earlier.len() == score.earlier.len() + 1,
                "{k}"
            );
            assert!(own(&next, &score) <= 2, "{k}");
            score = next;
        }
        assert_eq!((score.len(), score.free()), (10_300, 10_300));
        for (number, at) in [(0, 0), (5_000, 7), (9_999, 9_999), (4_000, 30_000)] {
            let mut next = score.clone();
            let clip = row(&[(1, at * SECOND as i64, None)]);
            next.with_another(number, &clip);
            assert!(own(&next, &score) <= 3, "{number}");
            next.without(number);
            next.with_one_more(&clip);
            assert!(own(&next, &score) <= 4, "{number}");
        }
    }

    /// The clips lie as SCORE-08 says, whatever one puts in and takes away, and those that hold are found as if one asked
    /// each of them (SCORE-09, SCORE-10).
    #[test]
    fn the_leaves_are_one_row() {
        let mut seed = 7_u64;
        let mut any = |below: i64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((seed >> 33) as i64).rem_euclid(below)
        };
        let mut score = Score::default();
        // Each with its place, its end and its number.
        let mut row_of: Vec<(i64, i32, Option<i64>)> = Vec::new();
        for step in 0..4_000 {
            // First it grows, then it shrinks to nothing, and grows again.
            let grows = any(100) < if step % 2_000 < 1_100 { 85 } else { 5 };
            let at = any(500);
            let end = (any(4) > 0).then(|| at + any(9) - 1);
            let clip = row(&[(step, at, end)]);
            let place = any(row_of.len().max(1) as i64) as usize;
            let number = row_of.get(place).map(|of| of.1);
            match (grows, number) {
                (true, _) | (_, None) => {
                    row_of.push((at, score.free(), end));
                    score.with_one_more(&clip);
                }
                (_, Some(number)) if any(3) == 0 => {
                    row_of[place] = (at, number, end);
                    score.with_another(number, &clip);
                }
                (_, Some(number)) => {
                    row_of.remove(place);
                    score.without(number);
                }
            }
            row_of.sort_unstable();
            let is_full = |leaf: &Leaf| (1..=MOST).contains(&leaf.clips.len());
            assert!(score.leaves().all(is_full), "step {step}");
            let place = |leaf: &Leaf| {
                (0..leaf.clips.len())
                    .map(|k| leaf.place(k))
                    .collect::<Vec<_>>()
            };
            let there: Vec<_> = score.leaves().flat_map(place).collect();
            let expected: Vec<_> = row_of.iter().map(|&(at, number, _)| (at, number)).collect();
            assert_eq!(there, expected, "step {step}");
            for k in [any(510), at, end.unwrap_or(at)] {
                let holds = |&&(at, _, end): &&(i64, i32, Option<i64>)| {
                    at <= k && end.is_none_or(|end| k < end)
                };
                let expected: Vec<i32> = row_of.iter().rev().filter(holds).map(|of| of.1).collect();
                let held = score.holding(k).map(|of| numbers(of.clips)[of.lane]);
                assert_eq!(held.collect::<Vec<_>>(), expected, "step {step} at {k}");
            }
        }
    }
}
