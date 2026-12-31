//! A drawing of strokes that comes out as the last one at its place. A function of it may read the time, so that the
//! drawing never stands (INCR-06), and give the same nevertheless, as `:grow` does once all strokes have grown. Then its
//! functions are asked in each tick. But where all that the picture hangs on is, bit for bit, what it was, nothing is
//! drawn: the last picture is the one that would come out. What the CPU has drawn only because a device was not ready yet is
//! not kept, so that the device draws it once it is.
//!
//! Where only some of the strokes are others, only the tiles around these are drawn, and all else stays as in the last
//! picture ([`crate::draw::Changes`]).
//!
//! To keep a picture and all points costs time, too. So where the pictures come out as others again and again, none is kept
//! for some ticks ([`Restless`]).
//!
//! What is kept is no state: without it the next tick draws the same. As everything is compared, it does not matter for
//! which element the last picture was drawn, and it needs nobody to take it away: it goes with the first tick that does
//! not ask for it.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::cells::Key;
use super::stands::Restless;
use super::strokes::{Partly, Stroked, Strokes};
use super::target::{Began, Target};
use crate::column::Data;
use crate::draw::Rays;

/// So many plain values the pictures of `main` have at most, and those of each island, with what they hang on: about eight of
/// 1920 × 1080 texels.
const MOST: usize = 1 << 26;

/// What a picture of strokes hangs on, beside what is the same for all drawings at its place.
pub(super) struct Of {
    strokes: Stroked,
    view: [u32; 15],
    target: Began,
    /// Whether a device draws it. Two that draw may give the same shapes in single texels otherwise (GPU-90, GPU-92), so of one
    /// picture no tile comes from the device and another one from the CPU.
    by_a_device: bool,
    /// How many plain values it takes, and its picture.
    holds: usize,
}

impl Of {
    /// None where the target keeps more than what is drawn into, and where there is room for fewer plain values.
    fn new(
        (strokes, rays, target): (&Strokes, &Rays, &Target),
        by_a_device: bool,
        room: usize,
    ) -> Option<Of> {
        let holds = target.values().saturating_add(strokes.size());
        if holds > room {
            return None;
        }
        Some(Of {
            target: target.began()?,
            view: rays.bits_of_the_view(),
            strokes: strokes.stroked(),
            by_a_device,
            holds,
        })
    }

    /// Which of the strokes make another picture; none where most of them do, or something else.
    fn beside(&self, strokes: &Strokes, rays: &Rays, target: &Target) -> Option<Partly> {
        let is_the_same = self.view == rays.bits_of_the_view() && self.target.is_that_of(target);
        is_the_same.then(|| self.strokes.beside(strokes)).flatten()
    }

    /// The CPU draws it, as the device does not.
    pub(super) fn is_by_the_cpu(&mut self) {
        self.by_a_device = false;
    }

    /// The strokes, once they are built.
    pub(super) fn strokes(&mut self) -> &mut Stroked {
        &mut self.strokes
    }
}

/// The last picture at its place, of which only the tiles around some strokes come out as others.
pub(super) struct Beside {
    of: Arc<Of>,
    pub(super) partly: Partly,
    pub(super) picture: Data,
}

impl Beside {
    pub(super) fn strokes(&self) -> &Stroked {
        &self.of.strokes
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
    of: Arc<Of>,
    picture: Data,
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
    /// It comes out as another one, which hangs on this, and may keep a part of the last one.
    Another(Of, Option<Box<Beside>>),
    /// Its own is not to be kept.
    Alone,
}

impl Pictures {
    pub(super) fn find(
        &mut self,
        at: (Key, usize),
        drawn: (&Strokes, &Rays, &Target),
        by_a_device: bool,
        tick: u64,
    ) -> Found {
        let last = self.last.entry(at).or_default();
        last.asked = tick;
        let mut beside = None;
        if let Some(kept) = last.kept.take() {
            let partly = kept.of.beside(drawn.0, drawn.1, drawn.2);
            let is_again = partly.as_ref().is_some_and(Partly::is_empty);
            if is_again && let Some(picture) = kept.picture.as_others() {
                last.kept = Some(kept);
                last.restless = Restless::default();
                return Found::Again(picture);
            }
            self.holds -= kept.of.holds;
            let may_stay = kept.of.by_a_device == by_a_device && drawn.2.may_keep_tiles();
            match partly.filter(|_| may_stay) {
                Some(partly) => {
                    last.restless = Restless::default();
                    beside = Some(Box::new(Beside {
                        of: kept.of,
                        partly,
                        picture: kept.picture,
                    }));
                }
                None if last.restless.has_changed(tick) => return Found::Alone,
                None => {}
            }
        }
        if last.restless.rests(tick) {
            return Found::Alone;
        }
        match Of::new(drawn, by_a_device, MOST - self.holds) {
            Some(of) => Found::Another(of, beside),
            None => Found::Alone,
        }
    }

    /// Keeps the picture of a drawing that has just been asked for, if there is still room.
    pub(super) fn keep(&mut self, at: (Key, usize), of: Of, picture: &Data) {
        let Some(last) = self.last.get_mut(&at) else {
            return;
        };
        if last.kept.is_some() || of.holds > MOST - self.holds {
            return;
        }
        self.holds += of.holds;
        last.kept = Some(Kept {
            of: Arc::new(of),
            picture: picture.clone(),
        });
    }

    /// Lets go what no drawing has asked for in this tick, at its end.
    pub(super) fn end_a_tick(&mut self, tick: u64) {
        let holds = &mut self.holds;
        self.last.retain(|_, last| {
            let stays = last.asked == tick;
            if !stays && let Some(kept) = &last.kept {
                *holds -= kept.of.holds;
            }
            stays
        });
    }
}
