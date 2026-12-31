//! Drawings of which nobody has asked yet whether the device could draw them.
//!
//! A few things only the CPU can draw: what has a number that is not finite, or one too small or too large to stay exact. Whether
//! there is such a one the shader says, and the CPU would wait for that at each drawing. The answer is almost always no. So it
//! goes on as if it were, and hears all of them together where it waits anyway, at the latest when the tick ends. Where one was
//! wrong the tick fails as if the device were gone, and whoever computes ticks begins this one again
//! ([`fugator::kernel::Device::was_wrong`]): then nothing is taken for granted.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::card::Said;
use crate::gpu::Error;
use crate::wgsl::Shader;

/// For so many ticks after a drawing the next ones count as ticks that draw.
const LATELY: u32 = 60;
/// For so many shaders it is known that the CPU had to draw, and for so many drawings how much room they need.
const MOST: usize = 256;
/// In each tick what a drawing needed at the most loses this part of it.
const FADES: usize = 512;
/// After so many ticks without another mistake one is forgotten, and for how many it asks at once at most.
const FORGOTTEN: u32 = 1 << 10;
const LONGEST: u32 = 1 << 9;

/// Why a tick fails that has taken a wrong drawing. The device is not gone.
pub(crate) const DRAWN_WRONG: &str = "the CPU has to draw";

/// A drawing whose triangles lie on the device: how many there are, the sides of its target, and how many like it came before it
/// in the tick.
pub(crate) type Corners = [usize; 4];

/// What the shaders of a drawing say.
pub(crate) enum About {
    /// Whether the CPU has to draw.
    Drawn(Shader),
    /// The same of the lists that the device makes for it, and how many entries they need: so many have room.
    Listed(Shader, Corners, usize),
}

#[derive(Default)]
pub(crate) struct Doubts {
    /// Whether this tick can be computed once more.
    goes_on: bool,
    open: Vec<(Arc<Said>, About)>,
    was_wrong: bool,
    /// How many ticks more count as ones that draw.
    lately: u32,
    /// With these the CPU had to draw: whether it has to once more is asked at once.
    asks_for: HashSet<Shader>,
    /// How many entries the lists of a drawing have needed lately; none where the CPU had to draw.
    needs: HashMap<Corners, Option<usize>>,
    /// How many drawings like these the tick has had.
    met: HashMap<[usize; 3], usize>,
    /// For how many ticks more it asks at once, for how many it did so the last time, and how long that is ago.
    pause: u32,
    paused: u32,
    since: u32,
    /// How many ticks were wrong.
    begun_again: u64,
}

impl Doubts {
    /// Whether the tick is worth to be one that can be computed once more.
    pub(crate) fn draws(&self) -> bool {
        self.lately > 0 && self.pause == 0
    }

    /// A tick begins, perhaps one that can be computed once more.
    pub(crate) fn begin(&mut self, goes_on: bool) {
        self.open.clear();
        self.met.clear();
        (self.goes_on, self.was_wrong) = (goes_on, false);
    }

    pub(crate) fn end_a_tick(&mut self) {
        self.lately = self.lately.saturating_sub(1);
        self.pause = self.pause.saturating_sub(1);
        self.since = self.since.saturating_add(1);
        if self.since > FORGOTTEN {
            self.paused = 0;
        }
    }

    /// Something is drawn with this shader. Whether the CPU goes on without asking what it says.
    pub(crate) fn may_wait(&mut self, shader: &Shader) -> bool {
        self.lately = LATELY;
        self.goes_on && !self.asks_for.contains(shader)
    }

    /// Asks that later.
    pub(crate) fn wait(&mut self, said: Arc<Said>, about: About) {
        self.open.push((said, about));
    }

    /// How a drawing of so many triangles onto a target of these sides is known, which comes now.
    pub(crate) fn meets(&mut self, of: [usize; 3]) -> Corners {
        let before = self.met.entry(of).or_default();
        *before += 1;
        let [triangles, width, height] = of;
        [triangles, width, height, *before - 1]
    }

    /// How many entries its lists needed lately; none where the CPU had to draw.
    pub(crate) fn needed(&self, of: &Corners) -> Option<Option<usize>> {
        self.needs.get(of).copied()
    }

    /// It needs so many now, or the CPU has to draw. What it needed at the most is forgotten only slowly: something that beats needs
    /// that again a moment later, and for want of room the tick would have to begin again.
    pub(crate) fn needs(&mut self, of: Corners, now: Option<usize>) {
        if self.needs.len() >= MOST {
            self.needs.clear();
        }
        let before = self.needed(&of).flatten().unwrap_or(0);
        let now = now.map(|now| now.max(before - before.div_ceil(FADES)));
        self.needs.insert(of, now);
    }

    /// Whether drawings wait to be heard.
    pub(crate) fn are_open(&self) -> bool {
        !self.open.is_empty()
    }

    /// The device has done its work.
    pub(crate) fn hear(&mut self) -> Result<(), Error> {
        for (said, about) in std::mem::take(&mut self.open) {
            let Some(words) = said.words.get() else {
                // It went with the work, and who asks for that hears it.
                continue;
            };
            let has_failed = words[0] != 0;
            let has_no_room = match &about {
                About::Drawn(_) => false,
                &About::Listed(_, of, room) => {
                    let needs = words[1] as usize;
                    self.needs(of, (!has_failed).then_some(needs));
                    needs > room
                }
            };
            let (About::Drawn(shader) | About::Listed(shader, ..)) = about;
            if has_failed {
                if self.asks_for.len() >= MOST {
                    self.asks_for.clear();
                }
                self.asks_for.insert(shader);
            }
            if has_failed || has_no_room {
                self.was_wrong = true;
            }
        }
        match self.was_wrong {
            true => Err(Error::Lost(DRAWN_WRONG.to_string())),
            false => Ok(()),
        }
    }

    /// Whether the tick has to be computed once more, now that it has ended. A show in which that comes again and again asks at
    /// once for a while, each time for longer.
    pub(crate) fn was_wrong(&mut self) -> bool {
        self.goes_on = false;
        let was_wrong = std::mem::take(&mut self.was_wrong);
        if was_wrong {
            self.pause = self.paused;
            self.paused = (2 * self.paused).clamp(1, LONGEST);
            self.since = 0;
            self.begun_again += 1;
        }
        was_wrong
    }

    pub(crate) fn begun_again(&self) -> u64 {
        self.begun_again
    }
}
