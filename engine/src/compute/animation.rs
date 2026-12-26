//! Animations (`81-animation`): the key of one at a time (ANIM-07 to ANIM-13) and the keys of `fit-anim`
//! (ANIM-16 to ANIM-23). An animation is a curve over the time, so its keys are mixed like vertices
//! (`vertex.rs`). A finding of the run, such as ANIM-14 and ANIM-15 ask for, gives neither the model nor the engine.

use super::Walk;
use super::cells::Key;
use super::vertex::{between, by_fields, numbers, with_numbers};
use crate::check::NON_FINITE;
use crate::column::{Column, Data, Mask, Piece};
use crate::draw::{self, Steps, Watched};
use crate::time;

/// The field `t` of keys (ANIM-03).
fn times(keys: &Data) -> &[i64] {
    match keys.field("t") {
        Some(Data::Duration(times)) => times,
        _ => unreachable!("the checker gives a key its time"),
    }
}

/// The numbers of the fields that go along a piece (ANIM-10), in the order of the fields and their components.
pub(super) fn along(keys: &Data) -> Vec<&[f32]> {
    keys.fields().iter().filter_map(numbers).flatten().collect()
}

impl Walk<'_, '_, '_> {
    /// `(anim-at a x)` (ANIM-07).
    pub(super) fn compute_key_at(
        &mut self,
        anim: Key,
        time: Key,
        active: Mask,
    ) -> Result<Column, &'static str> {
        let anims = self.computed(anim).data.vertices().clone();
        let Data::Duration(at) = &self.computed(time).data else {
            unreachable!("the checker gives it the type Duration")
        };
        let at = at.clone();
        let on = (0..active.len()).filter(|&lane| active[lane] && anims.length(lane) > 0);
        let on: Vec<usize> = on.collect();
        // Of a lane whose time lies in a piece the first key of the piece and the weights of its four keys, and else the
        // key that holds.
        let looked_at = on.iter().map(|&lane| draw::pieces(anims.length(lane)));
        self.more_steps(looked_at.fold(0, usize::saturating_add))?;
        let (mut pieces, mut held) = (Vec::new(), Vec::new());
        let steps = Watched::default();
        for &lane in &on {
            let (keys, begin, count) = anims.piece(lane);
            let (of, x) = (&times(keys)[begin..begin + count], at[lane]);
            let count = draw::pieces(count);
            // ANIM-08.
            let piece = (0..count).find(|&piece| of[3 * piece] <= x && x < of[3 * piece + 3]);
            match piece {
                Some(piece) => {
                    let share = time::share_between(of[3 * piece], of[3 * piece + 3], x);
                    pieces.push((lane, (begin + 3 * piece, draw::weights(&steps, share))));
                }
                // ANIM-12, ANIM-13.
                None if x < of[0] => held.push((lane, begin)),
                None => held.push((lane, begin + 3 * count)),
            }
        }
        let rows: Vec<_> = pieces.iter().map(|&(_, row)| row).collect();
        self.more_elements(on.len())?;
        self.more_steps(rows.len().saturating_mul(anims.of.size()))?;
        let mixed = between(&anims.of, &rows, &steps);
        if !steps.sound() {
            return Err(NON_FINITE);
        }
        let held_keys: Vec<usize> = held.iter().map(|&(_, key)| key).collect();
        let held_keys = anims.of.pick(&held_keys);
        let all: [Piece<'_>; 2] = [(&mixed, 0, pieces.len()), (&held_keys, 0, held.len())];
        let lanes = pieces.iter().map(|&(lane, _)| lane);
        let lanes: Vec<usize> = lanes.chain(held.iter().map(|&(lane, _)| lane)).collect();
        // ANIM-11.
        let keys = by_fields(&Data::joined(&all), lanes.len(), |name, field| match name {
            Some("t") => Data::Duration(lanes.iter().map(|&lane| at[lane]).collect()),
            _ => field.clone(),
        });
        let mut key_of = vec![None; active.len()];
        for (key, &lane) in lanes.iter().enumerate() {
            key_of[lane] = Some(key);
        }
        Ok(self.options(&keys, key_of, active))
    }
}

/// The keys that `fit-anim` gives for these (ANIM-17 to ANIM-23), of which there is at least one.
pub(super) fn fitted(keys: &Data, tolerance: f32, steps: &Watched) -> Data {
    let mut counted: Vec<usize> = Vec::new();
    for (key, &at) in times(keys).iter().enumerate() {
        if counted.last().is_none_or(|&last| at > times(keys)[last]) {
            counted.push(key);
        }
    }
    let keys = keys.pick(&counted);
    if counted.len() < 2 {
        return keys;
    }
    let sections = Sections::new(times(&keys), along(&keys), steps);
    let pieces = sections.pieces(tolerance);
    let firsts: Vec<usize> = pieces.iter().flat_map(|&[first, _]| [first; 2]).collect();
    // ANIM-19, ANIM-23.
    let handles = by_fields(&keys, firsts.len(), |_, field| match numbers(field) {
        Some(of) => {
            let handles = of.into_iter().map(|of| {
                let handles = |&piece: &[usize; 2]| {
                    let slopes = piece.map(|key| sections.slope(of, key));
                    sections.handles(of, slopes, piece)
                };
                pieces.iter().flat_map(handles).collect()
            });
            with_numbers(field, handles, firsts.len())
        }
        None => field.pick(&firsts),
    });
    let mut out: Vec<Piece<'_>> = vec![(&keys, 0, 1)];
    for (n, &[_, last]) in pieces.iter().enumerate() {
        out.extend([(&handles, 2 * n, 2), (&keys, last, 1)]);
    }
    Data::joined(&out)
}

/// Counted keys, of which sections become pieces: each names its first and its last key.
struct Sections<'k> {
    times: &'k [i64],
    of: Vec<&'k [f32]>,
    /// Of each of these numbers the slope at each key (ANIM-20).
    slopes: Vec<Vec<f32>>,
    steps: &'k Watched,
}

impl<'k> Sections<'k> {
    fn new(times: &'k [i64], of: Vec<&'k [f32]>, steps: &'k Watched) -> Sections<'k> {
        let mut sections = Sections {
            times,
            of,
            slopes: Vec::new(),
            steps,
        };
        let slopes = |of: &&[f32]| {
            (0..times.len())
                .map(|key| sections.slope(of, key))
                .collect()
        };
        sections.slopes = sections.of.iter().map(slopes).collect();
        sections
    }

    /// The seconds between two keys: a difference of times wraps around (TIME-07).
    fn seconds(&self, [first, last]: [usize; 2]) -> f32 {
        time::in_seconds(self.times[last].wrapping_sub(self.times[first]).into())
    }

    fn slope(&self, of: &[f32], key: usize) -> f32 {
        let around = [key.saturating_sub(1), (key + 1).min(of.len() - 1)];
        let rise = self.steps.sub(of[around[1]], of[around[0]]);
        self.steps.div(rise, self.seconds(around))
    }

    /// The two handles of a piece for a number with these slopes at its ends (ANIM-19).
    fn handles(&self, of: &[f32], slopes: [f32; 2], piece: [usize; 2]) -> [f32; 2] {
        let third = self.steps.div(self.seconds(piece), 3.0);
        let [a, d] = slopes.map(|slope| self.steps.mul(slope, third));
        [
            self.steps.add(of[piece[0]], a),
            self.steps.sub(of[piece[1]], d),
        ]
    }

    /// The pieces from the first key to the last one: a section is split at the first of the keys that lie farthest
    /// from its piece, while one lies farther than the tolerance (ANIM-21).
    fn pieces(&self, tolerance: f32) -> Vec<[usize; 2]> {
        let (mut pieces, mut todo) = (Vec::new(), vec![[0, self.times.len() - 1]]);
        while let Some([first, last]) = todo.pop() {
            match self.farthest([first, last], tolerance) {
                Some(key) => todo.extend([[key, last], [first, key]]),
                None => pieces.push([first, last]),
            }
        }
        pieces
    }

    fn farthest(&self, piece: [usize; 2], tolerance: f32) -> Option<usize> {
        let [first, last] = piece;
        let of = self.of.iter().zip(&self.slopes);
        let of = of.map(|(of, slopes)| {
            let [b, c] = self.handles(of, piece.map(|key| slopes[key]), piece);
            (*of, [of[first], b, c, of[last]])
        });
        let of: Vec<(&[f32], [f32; 4])> = of.collect();
        let mut farthest: Option<(f32, usize)> = None;
        for key in first + 1..last {
            let [from, to, at] = [first, last, key].map(|key| self.times[key]);
            let weights = draw::weights(self.steps, time::share_between(from, to, at));
            // ANIM-22.
            let squares = of.iter().fold(0.0, |squares, (of, values)| {
                let there = draw::mixed(self.steps, weights, *values);
                let apart = self.steps.sub(of[key], there);
                self.steps.add(squares, self.steps.mul(apart, apart))
            });
            let distance = self.steps.root(squares);
            if distance > tolerance && farthest.is_none_or(|(most, _)| distance > most) {
                farthest = Some((distance, key));
            }
        }
        farthest.map(|(_, key)| key)
    }
}
