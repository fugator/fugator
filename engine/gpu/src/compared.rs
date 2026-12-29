//! A GPU whose every raster is compared with the CPU, texel by texel and to the bit.

use std::any::Any;
use std::sync::Arc as Rc;

use fugator::Texels;
use fugator::drawing::{Drawing, Mixes};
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
    pub drawn: Drawn,
}

/// What a GPU has drawn (ADR-0184), beside what the CPU gives.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drawn {
    /// How many drawings, and how many it has left to the CPU.
    pub drawings: usize,
    pub refused: usize,
    /// How many texels they have.
    pub texels: usize,
    /// How many of them have another colour where a probe lies so near an edge that the GPU may see it on the other side
    /// (GPU-90), and how many another last digit anywhere (AN-03).
    pub near_an_edge: usize,
    pub rounded: usize,
    /// How many have another colour that neither explains.
    pub other: usize,
}

impl Compared {
    pub fn on(gpu: Gpu) -> Compared {
        Compared {
            gpu: gpu.that_waits(),
            rasters: 0,
            texels: 0,
            other: 0,
            subnormal: 0,
            not_finite: 0,
            only_one: 0,
            too_large: 0,
            drawn: Drawn::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn gpu_mut(&mut self) -> &mut Gpu {
        &mut self.gpu
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    /// Whether the GPU has said something else than the CPU.
    pub fn differs(&self) -> bool {
        self.other > 0 || self.only_one > 0 || self.drawn.other > 0
    }

    /// What was counted, in one line.
    pub fn counted(&self) -> String {
        let drawn = &self.drawn;
        format!(
            "{} rasters, {} texels compared, {} with other bits; set aside {} texels with a subnormal number; {} rasters not finite, {} only on one side; {} too large; {} drawings and {} left to the CPU, {} texels drawn, {} other near an edge, {} by a last digit, {} for no reason; {}",
            self.rasters,
            self.texels,
            self.other,
            self.subnormal,
            self.not_finite,
            self.only_one,
            self.too_large,
            drawn.drawings,
            drawn.refused,
            drawn.texels,
            drawn.near_an_edge,
            drawn.rounded,
            drawn.other,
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
            let texels = both(raster.texels)
                .map(|both| &both.cpu)
                .or(picture.as_ref());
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
            Err(Refusal::Lost(_) | Refusal::NotYet) => return gpu.map(|gpu| (gpu, false)),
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
            Err(_) => unreachable!("that is said already"),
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
    let rasters = rasters.map(|&raster| Raster {
        texels: there(raster.texels),
        ..raster
    });
    rasters.collect()
}

/// These texels as the GPU reads them.
fn there(texels: Slice<'_>) -> Slice<'_> {
    both(texels).map_or(texels, |both| Slice::There(&both.gpu))
}

/// The raster that lies in both places, if this is one.
fn both(texels: Slice<'_>) -> Option<&Both> {
    match texels {
        Slice::There(there) => there.as_any().downcast_ref(),
        _ => None,
    }
}

/// The texels of the pictures among these that came from outside, each at its place.
fn pictures(rasters: &[Raster<'_>]) -> Result<Vec<Option<Texels>>, Refusal> {
    let rasters = rasters.iter();
    let pictures = rasters.map(|raster| match raster.texels {
        Slice::There(there) if both(raster.texels).is_none() => there.read().map(Some),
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

    /// Goes on with the colours of the CPU, too.
    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let before = drawing.before.iter().map(|&texels| there(texels));
        let rasters = drawing.fragment.map_or(&[][..], |of| of.outside.rasters);
        let rasters = on_the_gpu(rasters);
        let gpu = match self.gpu.draw(&drawing.with(before.collect(), &rasters)) {
            Ok(gpu) => gpu,
            Err(refusal) => {
                self.drawn.refused += 1;
                return Err(refusal);
            }
        };
        let gpu = gpu.iter().map(|of| match of {
            Computed::Here(texels) => Ok(texels.clone()),
            Computed::There(there) => there.read(),
        });
        let gpu: Vec<Texels> = gpu.collect::<Result<_, _>>().map_err(Refusal::Lost)?;
        let cpu = drawing.on_the_cpu().map_err(Refusal::Lost)?;
        self.drawn.drawings += 1;
        self.drawn.compare(drawing, [&cpu, &gpu]);
        Ok(cpu.into_iter().map(Computed::Here).collect())
    }

    fn takes_channels(&self) -> bool {
        self.gpu.takes_channels()
    }
}

impl Drawn {
    /// Counts the texels of a drawing on the CPU and on the GPU.
    fn compare(&mut self, drawing: &Drawing<'_>, both: [&[Texels]; 2]) {
        let [cpu, gpu] = both.map(|parts| parts.iter().map(bits).collect::<Vec<_>>());
        let width = drawing.sides[0] as usize;
        self.texels += cpu[0].len();
        for texel in 0..cpu[0].len() {
            let parts = cpu.iter().zip(&gpu);
            let parts = parts.map(|(cpu, gpu)| [cpu[texel], gpu[texel]]);
            let parts: Vec<[u32; 2]> = parts.collect();
            if parts.iter().all(|[cpu, gpu]| cpu == gpu) {
                continue;
            }
            let mut rest = &parts[..];
            let mut fields = drawing.fields.iter().map(|&field| {
                let (of_the_field, others) = rest.split_at(field.parts());
                rest = others;
                is_the_same_but_for_rounding(field, of_the_field)
            });
            // Of the depths every step is the one of the CPU.
            let count = if fields.all(|is_near| is_near) && rest.iter().all(|[cpu, gpu]| cpu == gpu)
            {
                &mut self.rounded
            } else if drawing.is_near_an_edge([texel % width, texel / width]) {
                &mut self.near_an_edge
            } else {
                &mut self.other
            };
            *count += 1;
        }
    }
}

/// Whether a value of a texel on the CPU and on the GPU is the same up to the last digits of the steps behind it: of a colour
/// in binary16 the next number at most, and where little is left of larger ones no more than their digits in binary32.
fn is_the_same_but_for_rounding(field: Mixes, parts: &[[u32; 2]]) -> bool {
    if let Mixes::Never(..) = field {
        return parts.iter().all(|[cpu, gpu]| cpu == gpu);
    }
    // In general a value of a drawing has a number of 1 at some corner.
    let largest = parts.iter().flatten().map(|&x| f32::from_bits(x).abs());
    let largest = largest.fold(1.0, f32::max);
    parts.iter().all(|&both| {
        let [a, b] = both.map(f32::from_bits);
        // Below 2⁻¹⁴ the numbers of binary16 lie 2⁻²⁴ apart, and from there on each has eleven digits.
        let next = match field {
            Mixes::AsAColor => (a.abs().max(b.abs()) / 1024.0).max(1.0 / 16777216.0),
            _ => 0.0,
        };
        (a - b).abs() <= next.max(largest / 65536.0)
    })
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
