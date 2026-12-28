//! A GPU whose every raster is compared with the CPU, texel by texel and to the bit.

use std::any::Any;
use std::rc::Rc;

use fugator::Texels;
use fugator::kernel::{
    Computed, Device, Given, Kept, Kernel, Kind, Near, Outside, Raster, Refusal, Slice, There,
};

use crate::gpu::{Gpu, slice};
use crate::near::near;

/// How many texels the CPU computes at once.
const AT_ONCE: usize = 1 << 12;

/// Computes every raster on the GPU and step by step on the CPU, and counts what they say. A run
/// goes on with what the CPU gives, so that no raster is judged by one before it. Of one that stays on the
/// GPU the next kernels read there what lies there, as long as every bit of it is the same. The functions
/// whose exact result only the CPU rounds (NUM-20) are compared with the same steps on the CPU ([`near`]).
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

    /// What the CPU gives for this kernel beside what the GPU has given, and whether every bit is the same.
    fn judged(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
        gpu: Result<Given, Refusal>,
    ) -> Result<(Given, bool), Refusal> {
        let pictures = pictures(outside.rasters)?;
        let rasters = outside.rasters.iter().zip(&pictures);
        let rasters = rasters.map(|(&raster, picture)| {
            let texels = both(raster).map(|both| &both.cpu).or(picture.as_ref());
            Raster {
                texels: texels.map_or(raster.texels, slice),
                ..raster
            }
        });
        let rasters: Vec<Raster<'_>> = rasters.collect();
        let here = Outside {
            rasters: &rasters,
            ..outside
        };
        match gpu {
            Err(Refusal::TooLarge) => {
                self.too_large += 1;
                return gpu.map(|gpu| (gpu, false));
            }
            Err(Refusal::Lost(_)) => return gpu.map(|gpu| (gpu, false)),
            Ok(_) | Err(Refusal::NotFinite(_)) => {}
        }
        self.rasters += 1;
        let cpu = OnTheCpu::of(kernel, sides, here, None);
        // What the GPU has to give: the same, but for the functions to which it only comes near.
        let near = (kernel.calls_near()).then(|| OnTheCpu::of(kernel, sides, here, Some(near)));
        let due = near.as_ref().unwrap_or(&cpu);
        let given: Option<Vec<Vec<u32>>> =
            (gpu.as_ref().ok()).map(|gpu| gpu.texels.iter().map(bits).collect());
        let given = given.as_deref().unwrap_or(&[]);
        let small = &due.subnormal;
        let subnormal = small.iter().filter(|&&small| small).count();
        // Whether a texel has other bits in one of the values that the kernel gives for it.
        let mut differs = vec![false; small.len()];
        for (due, gpu) in due.given.texels.iter().zip(given) {
            let pairs = bits(due).into_iter().zip(gpu);
            for (differs, (due, &gpu)) in differs.iter_mut().zip(pairs) {
                *differs |= due != gpu;
            }
        }
        let judged = differs.iter().zip(small);
        let judged = judged.filter(|&(&differs, &small)| differs && !small);
        let needed = match &gpu {
            Ok(Given { needed, .. }) | Err(Refusal::NotFinite(needed)) => needed,
            Err(Refusal::TooLarge | Refusal::Lost(_)) => unreachable!("that is said already"),
        };
        if *needed != due.given.needed && subnormal == 0 {
            self.other += 1;
        }
        match (due.finite, gpu.is_ok()) {
            (true, true) => {
                self.subnormal += subnormal;
                self.texels += small.len() - subnormal;
                self.other += judged.count();
            }
            (false, false) => self.not_finite += 1,
            _ if subnormal == 0 => self.only_one += 1,
            _ => self.subnormal += subnormal,
        }
        let same = || {
            let mut both = cpu.given.texels.iter().zip(given);
            both.all(|(cpu, gpu)| bits(cpu) == *gpu)
        };
        match cpu.finite {
            true => {
                let same = same();
                Ok((cpu.given, same))
            }
            false => Err(Refusal::NotFinite(cpu.given.needed)),
        }
    }
}

/// What the CPU gives for all texels of a raster.
struct OnTheCpu {
    given: Given,
    /// Whether every number that a texel needs is finite.
    finite: bool,
    /// For each texel whether a number that it needs is subnormal.
    subnormal: Vec<bool>,
}

impl OnTheCpu {
    fn of(kernel: &Kernel, sides: &[u32], outside: Outside<'_>, near: Option<Near>) -> OnTheCpu {
        let all = sides.iter().map(|&side| side as usize).product();
        let mut parts = (0..all).step_by(AT_ONCE).map(|first| {
            let texels = first..all.min(first + AT_ONCE);
            let traced = match near {
                None => kernel.trace(sides, outside, texels),
                Some(near) => kernel.trace_near(sides, outside, texels, near),
            };
            OnTheCpu {
                given: traced.given,
                finite: !traced.not_finite.contains(&true),
                subnormal: traced.subnormal,
            }
        });
        let mut whole = parts.next().expect("a raster has a texel");
        for part in parts {
            let all = whole.given.texels.iter_mut().zip(&part.given.texels);
            all.for_each(|(whole, texels)| append(whole, texels));
            let all = whole.given.needed.iter_mut().zip(part.given.needed);
            all.for_each(|(whole, needed)| *whole |= needed);
            whole.finite &= part.finite;
            whole.subnormal.extend(part.subnormal);
        }
        whole
    }
}

/// A raster that lies on the GPU and has the same bits on the CPU.
#[derive(Debug)]
struct Both {
    gpu: Rc<dyn There>,
    cpu: Texels,
}

impl There for Both {
    fn kind(&self) -> Kind {
        self.gpu.kind()
    }

    fn len(&self) -> usize {
        self.gpu.len()
    }

    fn read(&self) -> Result<Texels, String> {
        Ok(self.cpu.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// These rasters as the GPU reads them.
fn on_the_gpu<'a>(rasters: &[Raster<'a>]) -> Vec<Raster<'a>> {
    let rasters = rasters.iter();
    let rasters = rasters.map(|&raster| match both(raster) {
        Some(both) => Raster {
            texels: Slice::There(&both.gpu),
            ..raster
        },
        None => raster,
    });
    rasters.collect()
}

/// The raster that lies in both places, if this is one.
fn both(raster: Raster<'_>) -> Option<&Both> {
    match raster.texels {
        Slice::There(there) => there.as_any().downcast_ref(),
        _ => None,
    }
}

/// The texels of the pictures among these that came from outside, each at its place.
fn pictures(rasters: &[Raster<'_>]) -> Result<Vec<Option<Texels>>, Refusal> {
    let rasters = rasters.iter();
    let pictures = rasters.map(|raster| match raster.texels {
        Slice::There(there) if both(*raster).is_none() => there.read().map(Some),
        _ => Ok(None),
    });
    pictures.collect::<Result<_, _>>().map_err(Refusal::Lost)
}

impl Device for Compared {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let rasters = on_the_gpu(outside.rasters);
        let there = Outside {
            rasters: &rasters,
            ..outside
        };
        let gpu = self.gpu.texels(kernel, sides, there);
        let (given, _) = self.judged(kernel, sides, outside, gpu)?;
        Ok(given)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        let rasters = on_the_gpu(outside.rasters);
        let there = Outside {
            rasters: &rasters,
            ..outside
        };
        let kept = self.gpu.keep(kernel, sides, there);
        let gpu = kept.as_ref().map_err(Clone::clone).and_then(|kept| {
            let texels = kept.texels.iter().map(|of| match of {
                Computed::Here(texels) => Ok(texels.clone()),
                Computed::There(there) => there.read().map_err(Refusal::Lost),
            });
            Ok(Given {
                texels: texels.collect::<Result<_, _>>()?,
                needed: kept.needed.clone(),
            })
        });
        let (given, same) = self.judged(kernel, sides, outside, gpu)?;
        let kept = match kept {
            Ok(kept) if same => kept,
            _ => return Ok(given.into()),
        };
        let both = kept.texels.iter().zip(given.texels);
        let both = both.map(|(of, cpu)| match of {
            Computed::Here(_) => Computed::Here(cpu),
            Computed::There(gpu) => Computed::There(Rc::new(Both {
                gpu: Rc::clone(gpu),
                cpu,
            })),
        });
        Ok(Kept {
            texels: both.collect(),
            needed: given.needed,
        })
    }

    fn takes_channels(&self) -> bool {
        self.gpu.takes_channels()
    }
}

fn bits(texels: &Texels) -> Vec<u32> {
    match texels {
        Texels::Int(texels) => texels.iter().map(|x| x.cast_unsigned()).collect(),
        Texels::Float(texels) => texels.iter().map(|x| x.to_bits()).collect(),
        Texels::Bool(texels) => texels.iter().map(|&x| u32::from(x)).collect(),
        Texels::Vector(_) | Texels::Others(_) => {
            unreachable!("a kernel gives numbers and bits alone")
        }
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
