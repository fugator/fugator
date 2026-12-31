//! Rasters that a shader reads where they lie. A pass leaves all parts of a raster in one buffer, such as the four channels of
//! a picture, and the next one reads them there. What does not lie so goes into the buffer of what the shader is given, as
//! does what is too much for it.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::Arc;

use fugator::kernel::{self, Raster, Refusal, Slice, Step};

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
    pub(crate) rasters: Vec<(Slice<'r>, usize)>,
    pub(crate) own: Vec<Option<Lying>>,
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
        Own { first, wholes }
    }

    /// None, behind so many buffers of others.
    pub(crate) fn behind(first: usize) -> Own {
        Own {
            first,
            wholes: Vec::new(),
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

/// Where all of these lie in one buffer, and where each of them begins there; none where they do not.
fn in_one<'r>(parts: impl Iterator<Item = Slice<'r>>) -> Option<(Lying, Vec<usize>)> {
    let mut lying: Option<Lying> = None;
    let mut begins = Vec::new();
    for part in parts {
        let Slice::There(there) = part else {
            return None;
        };
        let there = there.as_any().downcast_ref::<OnTheCard>()?;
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
        begins.push(there.first);
    }
    Some((lying?, begins))
}

impl<'r> Laid<'r> {
    /// One more buffer for these texels, which all lie on this card if they lie on a device: where each begins there, and where
    /// what the shader is given ends then. They go behind that where they do not lie in one.
    pub(crate) fn put(&mut self, parts: &[Slice<'r>], end: &mut usize) -> Vec<usize> {
        let (lying, begins) = in_one(parts.iter().copied()).unzip();
        self.own.push(lying);
        begins.unwrap_or_else(|| {
            let behind = parts.iter().map(|&of| {
                let first = *end;
                *end += of.len();
                self.rasters.push((of, first));
                first
            });
            behind.collect()
        })
    }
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
    let mut begins = vec![None; rasters.len()];
    for parts in &own.wholes {
        let found = in_one(parts.iter().map(|&part| rasters[part].texels));
        let (lying, firsts) = found.unzip();
        laid.own.push(lying);
        for (&part, first) in parts.iter().zip(firsts.into_iter().flatten()) {
            begins[part] = Some(first);
        }
    }
    let mut end = place + words.len() + IN_THE_TABLE * rasters.len();
    let mut known = HashMap::new();
    for (raster, begins) in rasters.iter().zip(begins) {
        let of = raster.texels;
        let begins = begins.unwrap_or_else(|| {
            *known.entry((memory(of), of.len())).or_insert_with(|| {
                let first = end;
                end += of.len();
                laid.rasters.push((of, first));
                first
            })
        });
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
    /// where two of its rasters are the same one now and then.
    #[test]
    fn a_kernel_keeps_its_shader() {
        let text = "(let [t (+ (prev t 0) 1) h (float t) even (= (mod t 2) 0)
            a (generate (pixels 9 7) (fn [p] (vec3 p.uv.x h p.uv.y)))
            b (generate (pixels 9 7) (fn [p] (vec3 h p.uv.x 2.0)))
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
