//! A GPU whose every raster is compared with the CPU, texel by texel and to the bit.

use fugator::Texels;
use fugator::kernel::{Device, Kernel, Outside, Refusal, Traced};

use crate::gpu::Gpu;

/// How many texels the CPU computes at once.
const AT_ONCE: usize = 1 << 12;

/// Computes every raster on the GPU and step by step on the CPU, and counts what they say. A run
/// goes on with what the CPU gives, so that no raster is judged by one before it.
///
/// Set aside is a texel for which a subnormal number occurs, also between two steps: WGSL lets a GPU
/// take it as zero, and what that means at a comparison is open (NR-100).
pub struct Compared {
    gpu: Gpu,
    /// How many rasters the GPU has computed.
    pub rasters: usize,
    /// How many of their texels were compared, and how many of these have other bits.
    pub texels: usize,
    pub other: usize,
    /// How many texels were set aside.
    pub subnormal: usize,
    /// How many rasters neither computes, because a number that a texel needs is not finite.
    pub not_finite: usize,
    /// How many rasters only one of the two gives up for that reason, though no texel was set
    /// aside.
    pub only_one: usize,
    /// How many rasters the GPU does not take, because they are too large for it.
    pub too_large: usize,
}

impl Compared {
    pub fn on(gpu: Gpu) -> Compared {
        Compared {
            gpu,
            rasters: 0,
            texels: 0,
            other: 0,
            subnormal: 0,
            not_finite: 0,
            only_one: 0,
            too_large: 0,
        }
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// Whether the GPU has said something else than the CPU.
    pub fn differs(&self) -> bool {
        self.other > 0 || self.only_one > 0
    }

    /// What was counted, in one line.
    pub fn counted(&self) -> String {
        format!(
            "{} rasters, {} texels compared, {} with other bits; set aside {} texels with a subnormal number; {} rasters not finite, {} only on one side; {} too large; {}",
            self.rasters,
            self.texels,
            self.other,
            self.subnormal,
            self.not_finite,
            self.only_one,
            self.too_large,
            self.gpu.name()
        )
    }
}

impl Device for Compared {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Texels, Refusal> {
        let gpu = self.gpu.texels(kernel, sides, outside);
        if gpu == Err(Refusal::TooLarge) {
            self.too_large += 1;
            return gpu;
        }
        self.rasters += 1;
        let given = gpu.as_ref().ok().map(bits);
        let all = sides.iter().map(|&side| side as usize).product();
        let mut cpu: Option<Texels> = None;
        let (mut finite, mut subnormal, mut other) = (true, 0, 0);
        for first in (0..all).step_by(AT_ONCE) {
            let traced = kernel.trace(sides, outside, first..all.min(first + AT_ONCE));
            finite &= !any(&traced, |x| !x.is_finite()).contains(&true);
            let small = any(&traced, f32::is_subnormal);
            subnormal += small.iter().filter(|&&small| small).count();
            let texels = traced.values.last().expect("a kernel has a step");
            if let Some(given) = &given {
                let pairs = bits(texels).into_iter().zip(&given[first..]);
                let judged = pairs.zip(&small).filter(|&(_, &small)| !small);
                other += judged.filter(|((cpu, gpu), _)| cpu != *gpu).count();
            }
            match &mut cpu {
                None => cpu = Some(texels.clone()),
                Some(cpu) => append(cpu, texels),
            }
        }
        match (finite, gpu.is_ok()) {
            (true, true) => {
                self.subnormal += subnormal;
                self.texels += all - subnormal;
                self.other += other;
            }
            (false, false) => self.not_finite += 1,
            _ if subnormal == 0 => self.only_one += 1,
            _ => self.subnormal += subnormal,
        }
        match finite {
            true => Ok(cpu.expect("a raster has a texel")),
            false => Err(Refusal::NotFinite),
        }
    }
}

/// For each of these texels whether a `Float` that it needs is of this kind.
fn any(traced: &Traced, of: impl Fn(f32) -> bool) -> Vec<bool> {
    let mut found = vec![false; traced.needed[0].len()];
    for (values, needed) in traced.values.iter().zip(&traced.needed) {
        if let Texels::Float(values) = values {
            for ((found, &x), &needed) in found.iter_mut().zip(values).zip(needed) {
                *found |= needed && of(x);
            }
        }
    }
    found
}

fn bits(texels: &Texels) -> Vec<u32> {
    match texels {
        Texels::Int(texels) => texels.iter().map(|x| x.cast_unsigned()).collect(),
        Texels::Float(texels) => texels.iter().map(|x| x.to_bits()).collect(),
        Texels::Bool(texels) => texels.iter().map(|&x| u32::from(x)).collect(),
    }
}

fn append(texels: &mut Texels, more: &Texels) {
    match (texels, more) {
        (Texels::Int(texels), Texels::Int(more)) => texels.extend(more),
        (Texels::Float(texels), Texels::Float(more)) => texels.extend(more),
        (Texels::Bool(texels), Texels::Bool(more)) => texels.extend(more),
        _ => unreachable!("a kernel gives texels of one type"),
    }
}
