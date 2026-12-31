//! Drawings of which nobody has asked yet whether the device could draw them.
//!
//! A few things only the CPU can draw: what has a number that is not finite, or one too small or too large to stay exact. Whether
//! there is such a one the shader says, and the CPU would wait for that at each drawing. The answer is almost always no. So it
//! goes on as if it were, and hears all of them together where it waits anyway, at the latest when the tick ends. Where one was
//! wrong the tick fails as if the device were gone, and whoever computes ticks begins this one again
//! ([`fugator::kernel::Device::was_wrong`]): then nothing is taken for granted.

use std::collections::HashMap;
use std::sync::Arc;

use crate::card::Said;
use crate::gpu::Error;
use crate::wgsl::Shader;

/// For so many ticks after a drawing the next ones count as ticks that draw.
const LATELY: u32 = 60;
/// For so many shaders it is known that one was wrong, and for so many drawings how much room they need.
const MOST: usize = 256;
/// In each tick what a drawing needed at the most loses this part of it.
const FADES: usize = 512;
/// For so many ticks a shader is asked at once after it was wrong for the first time, and at most.
const AT_FIRST: u64 = 1 << 6;
const AT_MOST: u64 = 1 << 14;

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

/// How long a shader is asked at once.
struct Asks {
    until: u64,
    /// After it was wrong the last time it was so for so many ticks.
    lasts: u64,
}

#[derive(Default)]
pub(crate) struct Doubts {
    /// How many ticks have ended.
    ticks: u64,
    /// Whether this tick can be computed once more.
    goes_on: bool,
    open: Vec<(Arc<Said>, About)>,
    was_wrong: bool,
    /// How many ticks more count as ones that draw.
    lately: u32,
    asks_for: HashMap<Shader, Asks>,
    /// How many entries the lists of a drawing have needed lately; none where the CPU had to draw.
    needs: HashMap<Corners, Option<usize>>,
    /// How many drawings like these the tick has had.
    met: HashMap<[usize; 3], usize>,
    /// How many ticks were wrong.
    begun_again: u64,
}

impl Doubts {
    /// Whether the tick is worth to be one that can be computed once more.
    pub(crate) fn draws(&self) -> bool {
        self.lately > 0
    }

    /// A tick begins, perhaps one that can be computed once more.
    pub(crate) fn begin(&mut self, goes_on: bool) {
        self.open.clear();
        self.met.clear();
        (self.goes_on, self.was_wrong) = (goes_on, false);
    }

    pub(crate) fn end_a_tick(&mut self) {
        self.ticks += 1;
        self.lately = self.lately.saturating_sub(1);
    }

    /// Something is drawn with this shader. Whether the CPU goes on without asking what it says.
    pub(crate) fn may_wait(&mut self, shader: &Shader) -> bool {
        self.lately = LATELY;
        let asks = self.asks_for.get(shader);
        self.goes_on && asks.is_none_or(|asks| asks.until <= self.ticks)
    }

    /// The CPU has to draw what this shader was to draw, or its lists had no room, and somebody has asked for that at once: so it
    /// goes on for a while.
    pub(crate) fn asks_on(&mut self, shader: &Shader) {
        let ticks = self.ticks;
        let asks = self.asks(shader);
        asks.until = ticks + asks.lasts;
    }

    fn asks(&mut self, shader: &Shader) -> &mut Asks {
        if self.asks_for.len() >= MOST && !self.asks_for.contains_key(shader) {
            self.asks_for.clear();
        }
        let (until, lasts) = (0, AT_FIRST);
        let asks = self.asks_for.entry(shader.clone());
        asks.or_insert(Asks { until, lasts })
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
            if has_failed || has_no_room {
                // Where that comes again and again it asks each time for longer.
                let is_known = self.asks_for.contains_key(&shader);
                let asks = self.asks(&shader);
                asks.lasts = (asks.lasts << u32::from(is_known)).min(AT_MOST);
                self.asks_on(&shader);
                self.was_wrong = true;
            }
        }
        match self.was_wrong {
            true => Err(Error::Lost(DRAWN_WRONG.to_string())),
            false => Ok(()),
        }
    }

    /// Whether the tick has to be computed once more, now that it has ended.
    pub(crate) fn was_wrong(&mut self) -> bool {
        self.goes_on = false;
        let was_wrong = std::mem::take(&mut self.was_wrong);
        self.begun_again += u64::from(was_wrong);
        was_wrong
    }

    pub(crate) fn begun_again(&self) -> u64 {
        self.begun_again
    }
}
