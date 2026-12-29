//! A drawing of strokes that comes out as the last one at its place. A function of it may read the time, so that the
//! drawing never stands (INCR-06), and give the same nevertheless, as `:grow` does once all strokes have grown. Then its
//! functions are asked in each tick. But where all that the picture hangs on is, bit for bit, what it was, nothing is
//! drawn: the last picture has the same texels.
//!
//! To keep a picture and all points costs time, too. So where the pictures come out as others again and again, none is kept
//! for some ticks ([`Restless`]).
//!
//! What is kept is no state: without it the next tick draws the same. As everything is compared, it does not matter for
//! which element the last picture was drawn, and it needs nobody to take it away: it goes with the first tick that does
//! not ask for it.

use std::collections::BTreeMap;
use std::rc::Rc;

use super::cells::Key;
use super::stands::Restless;
use super::strokes::{Stroked, Strokes};
use super::target::{Began, Target};
use crate::column::Data;
use crate::draw::Rays;

/// So many plain values all that is kept has at most: about eight pictures of 1920 × 1080 texels.
const MOST: usize = 1 << 26;

/// What a picture of strokes hangs on, beside what is the same for all drawings at its place.
pub(super) struct Of {
    strokes: Stroked,
    view: [u32; 15],
    target: Began,
}

impl Of {
    /// None where the target keeps more than what is drawn into.
    pub(super) fn new(strokes: &Strokes, rays: &Rays, target: &Target) -> Option<Of> {
        Some(Of {
            target: target.began()?,
            view: rays.bits_of_the_view(),
            strokes: strokes.stroked(),
        })
    }

    fn is(&self, strokes: &Strokes, rays: &Rays, target: &Target) -> bool {
        self.view == rays.bits_of_the_view()
            && self.target.is_that_of(target)
            && self.strokes.is_of(strokes)
    }
}

/// The last picture at a place, in one lane.
#[derive(Clone, Default)]
struct Last {
    kept: Option<Kept>,
    /// A picture that comes out as another one each time is not kept for a while.
    restless: Restless,
    /// The tick that asked for it last.
    asked: u64,
}

#[derive(Clone)]
struct Kept {
    of: Rc<Of>,
    picture: Data,
    /// How many plain values it takes.
    holds: usize,
}

/// The last picture of each drawing of strokes, by its place and its lane.
#[derive(Clone, Default)]
pub(super) struct Pictures {
    last: BTreeMap<(Key, usize), Last>,
    holds: usize,
}

/// What a drawing of strokes finds.
pub(super) enum Found {
    /// The last picture at its place, as another one with the same texels: it comes out as that one.
    Again(Data),
    /// Its own is to be kept.
    Another,
    /// Nobody asks for its own.
    Rests,
}

impl Pictures {
    pub(super) fn find(
        &mut self,
        at: (Key, usize),
        (strokes, rays, target): (&Strokes, &Rays, &Target),
        tick: u64,
    ) -> Found {
        let last = self.last.entry(at).or_default();
        last.asked = tick;
        let Some(kept) = &last.kept else {
            return match last.restless.rests(tick) {
                true => Found::Rests,
                false => Found::Another,
            };
        };
        if kept.of.is(strokes, rays, target)
            && let Some(picture) = kept.picture.as_others()
        {
            last.restless = Restless::default();
            return Found::Again(picture);
        }
        self.holds -= kept.holds;
        last.kept = None;
        match last.restless.has_changed(tick) {
            true => Found::Rests,
            false => Found::Another,
        }
    }

    /// Keeps the picture of a drawing that has just been asked for, if there is room.
    pub(super) fn keep(&mut self, at: (Key, usize), of: Of, (picture, texels): (&Data, usize)) {
        let holds = texels.saturating_add(of.strokes.size());
        let Some(last) = self.last.get_mut(&at) else {
            return;
        };
        if last.kept.is_some() || holds > MOST - self.holds {
            return;
        }
        self.holds += holds;
        last.kept = Some(Kept {
            of: Rc::new(of),
            picture: picture.clone(),
            holds,
        });
    }

    /// Lets go what no drawing has asked for in this tick, at its end.
    pub(super) fn end_a_tick(&mut self, tick: u64) {
        let holds = &mut self.holds;
        self.last.retain(|_, last| {
            let stays = last.asked == tick;
            if !stays && let Some(kept) = &last.kept {
                *holds -= kept.holds;
            }
            stays
        });
    }
}
