//! Rasters that a shader reads where they lie. A pass leaves all parts of a raster in one buffer, such as the four channels of
//! a picture, and the next one reads them there. What does not lie so goes into the buffer of what the shader is given, as
//! does what is too much for it.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::ptr;
use std::sync::Arc;

use fugator::kernel::{self, Raster, Refusal, Slice, Step};

use crate::brought::Pairs;
use crate::card::{OnTheCard, Words};
use crate::wgsl::IN_THE_TABLE;

/// How many buffers a shader has for them at most.
pub(crate) const MOST: usize = 16;

/// Which rasters of a kernel its shader reads in a buffer of their own. Only the kernel says so and not where they lie: that can
/// be another place in each tick, and a shader that changes with it would have to be compiled again.
#[derive(Debug, Default)]
pub(crate) struct Own {
    /// How many buffers others have before these.
    first: usize,
    /// For each buffer the numbers of the rasters in it that the shader reads.
    wholes: Vec<Vec<usize>>,
    /// Those of all rasters of the kernel that share words.
    pub(crate) pairs: Pairs,
}

/// Words that a shader reads where they lie, up to this one.
#[derive(Clone, Debug)]
pub(crate) struct Lying {
    pub(crate) words: Arc<Words>,
    pub(crate) end: usize,
}

/// Rasters for a shader: those that go behind the words that it is given, each with the first word where it goes, and what
/// each buffer of its own stands for. None has what it is given itself, where the shader finds the same words.
#[derive(Debug, Default)]
pub(crate) struct Laid<'r> {
    pub(crate) rasters: Vec<(Put<'r>, usize)>,
    pub(crate) own: Vec<Option<Lying>>,
    /// Where those begin that have come there already.
    known: HashMap<Place, usize>,
}

/// What goes behind the words that a shader is given, a word for each texel.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Put<'r> {
    /// The words where it lies, or else one for each of these.
    One(Slice<'r>),
    /// For each two numbers of binary16, of which one may be none ([`Pairs`]).
    Two([&'r [f32]; 2]),
}

/// What tells such words from others.
type Place = ([*const u8; 2], [usize; 2]);

impl Put<'_> {
    pub(crate) fn len(&self) -> usize {
        match self {
            Put::One(of) => of.len(),
            Put::Two([low, high]) => low.len().max(high.len()),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn place(&self) -> Place {
        match self {
            Put::Two(two) => (two.map(|of| of.as_ptr().cast()), two.map(<[f32]>::len)),
            Put::One(of) => match on_the_card(*of) {
                Some(there) => {
                    let words = Arc::as_ptr(&there.result).cast();
                    ([words, ptr::null()], [there.first, there.len])
                }
                None => ([memory(*of), ptr::null()], [of.len(), 0]),
            },
        }
    }
}

fn on_the_card<'r>(texels: Slice<'r>) -> Option<&'r OnTheCard> {
    match texels {
        Slice::There(there) => there.as_any().downcast_ref(),
        _ => None,
    }
}

/// For each of these rasters the words in which its numbers are, those of a pair in the same ones. They are as
/// [`Card::brought`](crate::card::Card::brought) leaves them.
pub(crate) fn words_of<'r>(parts: &[Slice<'r>], pairs: &Pairs) -> Vec<Put<'r>> {
    let words = parts.iter().enumerate().map(|(k, &of)| {
        let Some((two, _)) = pairs.with(k) else {
            return Put::One(of);
        };
        let two = two.map(|k| parts[k]);
        let is_there = |of: &&Slice<'_>| !of.is_empty() && matches!(of, Slice::There(_));
        match two.iter().find(is_there) {
            Some(&there) => Put::One(there),
            None => Put::Two(two.map(|of| match of {
                Slice::Float(of) => of,
                _ => &[],
            })),
        }
    });
    words.collect()
}

impl Own {
    /// For a kernel whose shader may have so many buffers, of which others have the first ones. Of its rasters only those count
    /// that it finds in a table, which this says.
    pub(crate) fn of(
        kernel: &kernel::Kernel,
        (first, most): (usize, usize),
        counts: impl Fn(usize) -> bool,
    ) -> Own {
        let mut is_read = Vec::new();
        for step in kernel.steps() {
            let raster = match step {
                Step::Texel(raster) => *raster,
                // Between several of them a texel chooses by their numbers.
                Step::Read(read) if read.chosen.is_none() => read.raster,
                _ => continue,
            };
            if counts(raster) {
                is_read.resize(is_read.len().max(raster + 1), false);
                is_read[raster] = true;
            }
        }
        let wholes = kernel.wholes().iter().map(|parts| {
            let parts = parts.clone();
            let parts = parts.filter(|&part| is_read.get(part) == Some(&true));
            parts.collect::<Vec<_>>()
        });
        let mut wholes: Vec<_> = wholes.filter(|parts| !parts.is_empty()).collect();
        // Where there are too many, those with more parts save more.
        wholes.sort_by_key(|parts| Reverse(parts.len()));
        wholes.truncate(most.saturating_sub(first));
        Own {
            first,
            wholes,
            pairs: Pairs::of(kernel.colors().iter().copied()),
        }
    }

    /// How many buffers a shader needs so that it reads all rasters of this kernel where they lie.
    pub(crate) fn needs(kernel: &kernel::Kernel) -> usize {
        Own::of(kernel, (0, usize::MAX), |_| true).count()
    }

    /// None, behind so many buffers of others.
    pub(crate) fn behind(first: usize) -> Own {
        Own {
            first,
            ..Own::default()
        }
    }

    /// How many buffers there are with those of the others.
    pub(crate) fn count(&self) -> usize {
        self.first + self.wholes.len()
    }

    /// What the shader calls the buffer in which it reads this raster.
    pub(crate) fn buffer(&self, raster: usize) -> String {
        let place = self.wholes.iter().position(|of| of.contains(&raster));
        place.map_or("given".to_string(), |place| name(self.first + place))
    }
}

/// The name of such a buffer.
pub(crate) fn name(place: usize) -> String {
    format!("raster{place}")
}

/// Where all of these lie in one buffer; none where they do not.
fn in_one<'a>(parts: impl Iterator<Item = &'a Put<'a>>) -> Option<Lying> {
    let mut lying: Option<Lying> = None;
    for part in parts.filter(|part| !part.is_empty()) {
        let Put::One(part) = part else {
            return None;
        };
        let there = on_the_card(*part)?;
        let end = there.first + there.len;
        match &mut lying {
            Some(lying) if Arc::ptr_eq(&lying.words, &there.result) => {
                lying.end = lying.end.max(end)
            }
            Some(_) => return None,
            None => {
                let words = Arc::clone(&there.result);
                lying = Some(Lying { words, end });
            }
        }
    }
    lying
}

/// Where one that lies in such a buffer begins there. One without texels begins anywhere.
fn begins(part: &Put<'_>) -> usize {
    match part {
        Put::One(part) if !part.is_empty() => on_the_card(*part).map_or(0, |there| there.first),
        _ => 0,
    }
}

impl<'r> Laid<'r> {
    /// One more buffer for these texels, which are as a shader reads them ([`Card::brought`](crate::card::Card::brought)): where
    /// each begins there, and where what the shader is given ends then. They go behind that where they do not lie in one.
    pub(crate) fn put(
        &mut self,
        parts: &[Slice<'r>],
        pairs: &Pairs,
        end: &mut usize,
    ) -> Vec<usize> {
        let words = words_of(parts, pairs);
        let lying = in_one(words.iter());
        let is_own = lying.is_some();
        self.own.push(lying);
        let begins = words.iter().map(|of| match is_own {
            true => begins(of),
            false => self.behind(*of, end),
        });
        begins.collect()
    }

    /// Where these words begin behind those that the shader is given. The same ones come there once.
    fn behind(&mut self, words: Put<'r>, end: &mut usize) -> usize {
        *self.known.entry(words.place()).or_insert_with(|| {
            let first = *end;
            *end += words.len();
            self.rasters.push((words, first));
            first
        })
    }
}

/// The words in which each of these rasters is, and where it begins in a buffer that the shader has of its own; none where it lies in
/// none. These buffers come one after the other.
fn in_their_own<'r>(
    rasters: &[Raster<'r>],
    own: &Own,
    mut comes: impl FnMut(Option<Lying>),
) -> Vec<(Put<'r>, Option<usize>)> {
    let texels: Vec<Slice<'r>> = rasters.iter().map(|raster| raster.texels).collect();
    let lies = words_of(&texels, &own.pairs);
    let mut lies: Vec<_> = lies.into_iter().map(|of| (of, None)).collect();
    for parts in &own.wholes {
        let lying = in_one(parts.iter().map(|&part| &lies[part].0));
        if lying.is_some() {
            for &part in parts {
                lies[part].1 = Some(begins(&lies[part].0));
            }
        }
        comes(lying);
    }
    // The shader looks for both of a pair where the first one begins, also where it reads only the other one. The one that it
    // does not read lies there, too, and does not have to come.
    for &[first, second] in own.pairs.all() {
        lies[first].1 = lies[first].1.or(lies[second].1);
        lies[second].1 = lies[first].1;
    }
    lies
}

/// Whether [`laid_out`] puts nothing of these rasters behind the words that the shader is given.
pub(crate) fn have_their_own(rasters: &[Raster<'_>], own: &Own) -> bool {
    let lies = in_their_own(rasters, own, |_| ());
    lies.iter()
        .all(|(of, begins)| begins.is_some() || of.is_empty())
}

/// Adds the table of these rasters to words that begin at this place, for a shader that has these buffers of its own. What it
/// does not find there goes behind the table, one that is there twice only once.
pub(crate) fn laid_out<'r>(
    rasters: &[Raster<'r>],
    own: &Own,
    place: usize,
    words: &mut Vec<u32>,
) -> Result<Laid<'r>, Refusal> {
    let mut laid = Laid::default();
    let lies = in_their_own(rasters, own, |lying| laid.own.push(lying));
    words.reserve(IN_THE_TABLE * rasters.len());
    let mut end = place + words.len() + IN_THE_TABLE * rasters.len();
    for (raster, (of, begins)) in rasters.iter().zip(lies) {
        let begins = begins.unwrap_or_else(|| laid.behind(of, &mut end));
        words.push(u32::try_from(begins).map_err(|_| Refusal::TooLarge)?);
        words.extend(of_three(raster.sides));
    }
    Ok(laid)
}

/// What tells texels from others: as long as someone holds all of them, no two lie in one place.
pub(crate) fn memory(texels: Slice<'_>) -> *const u8 {
    match texels {
        Slice::Int(texels) => texels.as_ptr().cast(),
        Slice::Float(texels) => texels.as_ptr().cast(),
        Slice::Bool(texels) => texels.as_ptr().cast(),
        Slice::There(there) => Arc::as_ptr(there).cast(),
    }
}

/// The three sides of a raster of two directions or three.
pub(crate) fn of_three(sides: &[u32]) -> [u32; 3] {
    [0, 1, 2].map(|k| sides.get(k).copied().unwrap_or(1))
}

#[cfg(test)]
mod tests {
    use fugator::{Program, Recording, Size, run, run_on};

    use crate::gpu::Gpu;

    /// A kernel keeps its shader, also where what it reads comes from the CPU in some ticks and lies on the card in others, or
    /// where two of its rasters are the same one now and then. With a loop none of these is a light one ([`crate::light`]).
    #[test]
    fn a_kernel_keeps_its_shader() {
        let text = "(let [t (+ (prev t 0) 1) h (float t) even (= (mod t 2) 0)
            a (generate (pixels 9 7) (fn [p] (vec3 p.uv.x h (fold p.uv.y (range 2) (fn [s i] s)))))
            b (generate (pixels 9 7) (fn [p] (vec3 h (fold p.uv.x (range 2) (fn [s i] s)) 2.0)))
            c (if (< t 4) (fill (pixels 9 7) (vec3 h 1.0 2.0)) (if even a b))
            r (generate (pixels 9 7) (fn [p] (+ (* 0.5 (texel (prev r a) p.px)) (texel c p.px) (texel b p.px))))]
            r)";
        for gpu in Gpu::all() {
            let mut gpu = gpu.unwrap();
            let program = Program {
                size: Size::Of(5, 3),
                ..Program::new(text)
            };
            let shaders = [3, 12].map(|ticks| {
                let ticks = Recording::ticks(ticks);
                assert_eq!(run_on(&program, &ticks, &mut gpu), run(&program, &ticks));
                gpu.card.shaders()
            });
            assert_eq!(shaders[0], shaders[1]);
        }
    }

    /// Where a kernel reads more rasters than its shader has buffers, the card copies the one that has the fewest numbers.
    #[test]
    fn those_with_more_parts_come_first() {
        for gpu in Gpu::all() {
            let mut gpu = gpu.unwrap();
            let all = 1..=gpu.card.most_own();
            let made: String = all.clone().map(|k| format!(" r{k} (* {k}.0 a)")).collect();
            let read: String = all.map(|k| format!(" (texel r{k} p.px)")).collect();
            let text = format!(
                "(let [h (+ (prev h 0.0) 1.0) a (generate (pixels 32 32) (fn [p] (+ h p.uv.x)))
                       v (generate (pixels 32 32) (fn [p] (vec3 h p.uv.x p.uv.y))){made}]
                  (generate (pixels 5 3) (fn [p] (+{read} (let [q (texel v p.px)] (+ q.x q.y q.z))))))"
            );
            let program = Program::new(&text);
            let mut copied = |ticks| {
                let begun = gpu.copied();
                let ticks = Recording::ticks(ticks);
                assert_eq!(run_on(&program, &ticks, &mut gpu), run(&program, &ticks));
                gpu.copied() - begun
            };
            assert_eq!(copied(4) - copied(3), 4 * 32 * 32);
        }
    }
}
