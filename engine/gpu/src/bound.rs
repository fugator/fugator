//! What a pass is bound to. The passes of a tick are mostly those of the tick before, and their buffers go round: what one tick
//! writes, the next but one can write again. So each pass gets the buffers again that it had before, and where the same ones
//! come together again, what wgpu and the driver know of them is there already.

use std::collections::HashMap;

use crate::pass::{OF_EACH, Part};

/// How many groups of buffers stay for one pass: its own and those of other passes that it reads come round in different
/// numbers of ticks.
const MOST: usize = 16;
/// For how many ticks they stay where the pass does not come any more. The islands of a program have ticks of their own, which
/// count, too.
const TICKS: u64 = 60;

/// The buffers that passes were bound to lately.
#[derive(Default)]
pub(crate) struct Bound {
    passes: HashMap<wgpu::ComputePipeline, Passes>,
    tick: u64,
    /// How many passes it has seen and how many groups it has made so far.
    seen: u64,
    made: u64,
}

/// The passes with one shader, in the order in which they come in a tick.
#[derive(Default)]
struct Passes {
    /// The last tick with one, and how many came in it.
    tick: u64,
    came: usize,
    of: Vec<Pass>,
}

struct Pass {
    /// How many came before it.
    number: u64,
    /// The last tick with it. One that comes earlier in its tick comes in each tick with this one, too.
    tick: u64,
    /// The last one last.
    groups: Vec<Group>,
}

/// Buffers that were together once.
struct Group {
    /// The numbers of those that only this pass has.
    own: [u64; OF_EACH],
    parts: Vec<(wgpu::Buffer, u64, u64)>,
    group: wgpu::BindGroup,
}

/// Which pass one is: its shader, and how many with that came before it in this tick.
pub(crate) struct Turn {
    pipeline: wgpu::ComputePipeline,
    place: usize,
    number: u64,
    /// The numbers of the buffers that it had the last time that it read the same ones as now. It does not hold the buffers:
    /// where memory runs out, they go.
    had: Option<[u64; OF_EACH]>,
}

/// For whom a buffer is, and the number of the one that this had with the same others.
#[derive(Clone, Copy, Default)]
pub(crate) struct Wish {
    pub(crate) user: For,
    pub(crate) had: Option<u64>,
}

/// One of the buffers that each pass has of its own, or none of these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct For(u64);

impl Turn {
    /// The buffer of the pass with this binding.
    pub(crate) fn of(&self, binding: usize) -> Wish {
        Wish {
            user: For(1 + self.number * OF_EACH as u64 + binding as u64),
            had: self.had.map(|had| had[binding]),
        }
    }
}

impl Bound {
    /// A pass with this shader comes, which reads these buffers of others.
    pub(crate) fn comes(
        &mut self,
        pipeline: &wgpu::ComputePipeline,
        reads: &[Option<Part<'_>>],
    ) -> Turn {
        let passes = self.passes.entry(pipeline.clone()).or_default();
        if passes.tick != self.tick {
            (passes.tick, passes.came) = (self.tick, 0);
        }
        let place = passes.came;
        passes.came += 1;
        if passes.of.len() == place {
            passes.of.push(Pass {
                number: self.seen,
                tick: self.tick,
                groups: Vec::new(),
            });
            self.seen += 1;
        }
        let pass = &mut passes.of[place];
        pass.tick = self.tick;
        let had = pass.groups.iter().rev().find(|of| of.reads(reads));
        Turn {
            pipeline: pipeline.clone(),
            place,
            number: pass.number,
            had: had.map(|of| of.own),
        }
    }

    /// What this pass is bound to with these buffers, of which these are the numbers of its own ones. This makes it where they
    /// were not together lately.
    pub(crate) fn of(
        &mut self,
        turn: &Turn,
        own: [u64; OF_EACH],
        parts: &[Part<'_>],
        make: impl FnOnce() -> wgpu::BindGroup,
    ) -> wgpu::BindGroup {
        // Where memory ran out in between, all is forgotten.
        let passes = self.passes.get_mut(&turn.pipeline);
        let pass = passes.and_then(|passes| passes.of.get_mut(turn.place));
        let Some(Pass { groups, .. }) = pass else {
            return make();
        };
        let group = match groups.iter().rposition(|of| of.has(parts)) {
            Some(k) => groups.remove(k),
            None => {
                self.made += 1;
                if groups.len() >= MOST {
                    groups.remove(0);
                }
                let parts = parts.iter();
                let parts = parts.map(|&(buffer, first, bytes)| (buffer.clone(), first, bytes));
                Group {
                    own,
                    parts: parts.collect(),
                    group: make(),
                }
            }
        };
        let bound = group.group.clone();
        groups.push(group);
        bound
    }

    /// Nobody uses these buffers any more. So that their memory is free, nothing here may hold them either.
    pub(crate) fn forgets(&mut self, gone: impl Iterator<Item = wgpu::Buffer>) {
        let mut gone: Vec<wgpu::Buffer> = gone.collect();
        if gone.is_empty() {
            return;
        }
        gone.sort_unstable();
        let is_gone = |of: &wgpu::Buffer| gone.binary_search(of).is_ok();
        let is_gone = |of: &Group| of.parts.iter().any(|(of, ..)| is_gone(of));
        let passes = self.passes.values_mut().flat_map(|of| &mut of.of);
        passes.for_each(|pass| pass.groups.retain(|of| !is_gone(of)));
    }

    /// The same for all.
    pub(crate) fn forgets_all(&mut self) {
        self.passes.clear();
    }

    /// The passes that come now are those of another tick.
    pub(crate) fn end_a_tick(&mut self) {
        let tick = self.tick;
        self.passes.retain(|_, passes| {
            while passes.of.pop_if(|last| last.tick + TICKS <= tick).is_some() {}
            !passes.of.is_empty()
        });
        self.tick += 1;
    }

    #[cfg(test)]
    pub(crate) fn buffers(&self) -> Vec<wgpu::Buffer> {
        let passes = self.passes.values().flat_map(|of| &of.of);
        let groups = passes.flat_map(|pass| &pass.groups);
        let buffers = groups.flat_map(|of| of.parts.iter().map(|(of, ..)| of.clone()));
        let mut buffers: Vec<_> = buffers.collect();
        buffers.sort_unstable();
        buffers.dedup();
        buffers
    }

    pub(crate) fn made(&self) -> u64 {
        self.made
    }
}

impl Group {
    fn has(&self, parts: &[Part<'_>]) -> bool {
        self.parts.len() == parts.len() && self.parts.iter().zip(parts).all(is_one)
    }

    /// Whether these are behind the ones that each pass has of its own.
    fn reads(&self, reads: &[Option<Part<'_>>]) -> bool {
        let others = &self.parts[OF_EACH..];
        let is_like =
            |(of, part): (_, &Option<Part<'_>>)| part.is_none_or(|part| is_one((of, &part)));
        others.len() == reads.len() && others.iter().zip(reads).all(is_like)
    }
}

fn is_one(((of, first, bytes), part): (&(wgpu::Buffer, u64, u64), &Part<'_>)) -> bool {
    (of, *first, *bytes) == *part
}
