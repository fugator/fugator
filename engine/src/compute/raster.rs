//! Rasters (`67-rasters`): the sizes that `rel` and `vox` give, and the texels that a `generate`
//! computes, in an instance of its delegate with a lane for each texel (RASTER-09), or a call that
//! lifts a `defop`, in such an instance of that (RASTER-31). Where a device computes them, it gets
//! the delegate as a kernel instead, and so do the blocks (`blocks/`), which the CPU tries first at a
//! raster that is large enough ([`Blocks`](crate::kernel::Blocks)).

use std::cmp::Reverse;
use std::sync::Arc;

use super::blocks::{How, Refused};
use super::cells::Key;
use super::function::APPLIED;
use super::instances::Callee;
use super::kernel::{Built, MOST_MADE, NO_KERNEL, OfATexel, Ready};
use super::lifted::{common_size, one_of, texels_of};
use super::{Task, Walk, alone, blocks, port};
use crate::Size;
use crate::arithmetic::whole;
use crate::column::{Column, Data, Extent, LOST, Mask, Raster, TexelPlace};
use crate::kernel::{By, Computed, Field, Kept, Outside, Refusal};
use crate::library::Vector;
use crate::part::FAULT;
use crate::scope::OUTPUT_SIZE;

/// The reason to stop at a size with a side, or a raster with texels, beyond what the engine counts.
pub(super) const LARGE: &str = "larger sizes than the engine counts";

/// The largest side of a size of reference that a `Float` holds exactly, and so does every
/// smaller one.
const MOST_IN_A_FLOAT: u32 = 1 << 24;

/// How many steps the blocks make at most for a raster with a loop that may have no end. The walk would stop long
/// before it has made as many rounds.
const MOST_IN_DOUBT: u64 = 1 << 28;

impl Walk<'_, '_, '_> {
    /// The size that `(rel k)` or `(vox x y z)` gives.
    pub(super) fn compute_size(
        &self,
        instance: usize,
        sides: &[usize],
        active: Mask,
    ) -> Result<Column, &'static str> {
        let columns = sides.iter().map(|&side| self.computed((instance, side)));
        let columns: Vec<&Data> = columns.map(|column| &column.data).collect();
        let mut sizes = vec![Extent::default(); active.len()];
        for (lane, _) in active.iter().enumerate().filter(|&(_, &a)| a) {
            sizes[lane] = size_of(self.scoped.size, &columns, lane)?;
        }
        Ok(Column::new(Data::Size(sizes), active))
    }
}

/// The size with these sides in this lane, where that of reference is this one.
pub(super) fn size_of(
    reference: Size,
    sides: &[&Data],
    lane: usize,
) -> Result<Extent, &'static str> {
    match sides {
        [Data::Float(k)] => of_reference(reference, k[lane]),
        _ => {
            // RASTER-20: a side under 1 counts as 1.
            let side = |of: &&Data| match of {
                Data::Int(of) => u32::try_from(of[lane]).map_or(1, |n| n.max(1)),
                _ => unreachable!("the checker gives a size its sides"),
            };
            Ok(Extent::of(&sides.iter().map(side).collect::<Vec<u32>>()))
        }
    }
}

/// RASTER-18: the size of reference times `k` in each direction, computed in binary32, rounded
/// down, at least 1.
fn of_reference(reference: Size, k: f32) -> Result<Extent, &'static str> {
    let (width, height) = match reference {
        Size::Of(width, height) => (width, height),
        Size::Unknown => return Err(OUTPUT_SIZE),
        Size::Without => unreachable!("without a size of reference it is an error (RASTER-17)"),
    };
    let mut sides = [0; 2];
    for (side, of) in sides.iter_mut().zip([width, height]) {
        if of > MOST_IN_A_FLOAT {
            return Err(LARGE);
        }
        // At most the largest `Int`, and for NaN 1 too (RASTER-94).
        *side = whole((of as f32 * k).floor()).max(1).cast_unsigned();
    }
    Ok(Extent::of(&sides))
}

/// What the device has given for all texels, or why the engine stops.
pub(super) fn given_for_all(
    ready: &Ready,
    given: Result<Kept, Refusal>,
) -> Result<Vec<Computed>, &'static str> {
    let given = given.map_err(|refusal| match refusal {
        Refusal::TooLarge => LARGE,
        Refusal::NotFinite | Refusal::NotYet => {
            unreachable!("only a drawing is left to the CPU")
        }
        Refusal::Lost(_) => LOST,
    })?;
    match port::without_a_value(&ready.readers, &given.needed) {
        Some(reason) => Err(reason),
        None => Ok(given.texels),
    }
}

/// How many texels a raster has at most: more than one of 7680 × 4320.
pub(super) const MOST_TEXELS: usize = 1 << 25;

/// How many texels the rasters of a tick have at most together: rasters computed for the texels of
/// others are held at once. One with more than the four numbers of a colour counts for as many as they
/// fill.
pub(super) const MOST_IN_A_TICK: usize = 1 << 27;

/// How many texels are computed at once. What a delegate computes on the way to them is gone before
/// the next ones, so that a large raster takes no more memory than its texels.
pub(super) const AT_ONCE: usize = 1 << 10;

/// What computes the texels of a raster, each in a lane of an instance.
#[derive(Clone, Copy)]
pub(super) enum Texelwise<'t> {
    /// The delegate of a `generate`, from their places in a raster of this size (RASTER-09).
    Places { size: usize, delegate: usize },
    /// A `defop`, from the texels of its arguments (RASTER-31).
    Lifted { defop: usize, args: &'t [usize] },
}

/// What a `generate`, or a call that lifts a `defop`, has computed so far.
#[derive(Default)]
pub(super) struct Generated {
    /// The raster of each lane, once it is computed.
    rasters: Vec<Option<Raster>>,
    /// The raster it computes.
    current: Option<Current>,
    /// What a kernel needs from outside, as far as it is not computed yet.
    outside: Vec<Task>,
}

struct Current {
    lane: usize,
    size: Extent,
    /// The texels so far, in the parts in which they were computed, and how many they are.
    parts: Vec<Data>,
    done: usize,
    /// How many it computes now.
    lanes: usize,
    /// Whether the defaults of its operator are not computed yet, which come before the body.
    owes: bool,
    /// Whether the blocks may still compute the raster.
    in_blocks: bool,
    /// How many parts the making of its kernels may still look at.
    to_look_at: usize,
}

/// What the blocks say to a raster, or to the elements of a `for-each`.
pub(super) enum InBlocks<T = Data> {
    /// The texels.
    Computed(T),
    /// Some texel needs these expressions outside the delegate, which are not computed yet.
    Needs(Vec<Task>),
    Never,
}

/// What a kernel gives that the CPU computes, or which of what it misses it needs.
fn in_blocks(ready: &Ready, given: Result<Vec<Data>, Refused>) -> InBlocks<Vec<Arc<Data>>> {
    match given {
        Ok(given) => InBlocks::Computed(given.into_iter().map(Arc::new).collect()),
        Err(Refused::Never) => InBlocks::Never,
        Err(Refused::Needs(marks)) => {
            // The marks of the readers come first. Where a texel needs what one of them does not give, the
            // walk says why the engine stops.
            let readers = marks.len() - ready.missing.len();
            if marks[..readers].iter().any(Option::is_some) {
                return InBlocks::Never;
            }
            let missing = ready.missing.iter().zip(&marks[readers..]).rev();
            let missing = missing.filter_map(|(of, first)| Some(((*first)?, &of.task)));
            let mut missing: Vec<(usize, &Task)> = missing.collect();
            // What the first texels need is computed first, as without blocks: the last task is.
            missing.sort_by_key(|&(first, _)| Reverse(first));
            InBlocks::Needs(missing.into_iter().map(|(_, task)| task.clone()).collect())
        }
    }
}

impl<'t> Walk<'t, '_, '_> {
    /// A `generate` computes its rasters one after another, each in parts (RASTER-09). It has begun
    /// once all of them are there.
    pub(super) fn begin_generate(
        &mut self,
        at: Key,
        size: usize,
        delegate: usize,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        if !self.has((instance, size), active) || !self.has((instance, delegate), active) {
            return Ok(false);
        }
        let mut generated = match self.generated.remove(&at) {
            Some(generated) => generated,
            None => {
                self.enough_memory((instance, size), active)?;
                Generated::default()
            }
        };
        generated.rasters.resize(active.len(), None);
        let of = Texelwise::Places { size, delegate };
        let done = self.all_of(at, of, active, &mut generated)?;
        self.generated.insert(at, generated);
        Ok(done)
    }

    /// A call of a `defop` of which an argument is a raster, once the arguments are computed: it
    /// computes its raster as a `generate` does.
    pub(super) fn begin_lifted(
        &mut self,
        at: Key,
        defop: usize,
        args: &'t [usize],
        active: &[bool],
    ) -> Result<bool, &'static str> {
        // Lanes that come later have not been asked for their sizes yet.
        if !self.computes_a_raster(at) {
            let written = args.iter().filter(|&&k| !self.scoped.is_default(k));
            // The one of a parameter `_` needs no value.
            let given = written.filter_map(|&k| self.column((at.0, k)).cloned());
            let given: Vec<Column> = given.collect();
            if self.of_one_size(&given.iter().collect::<Vec<_>>(), active) != active {
                return Ok(false);
            }
        }
        let mut generated = self.generated.remove(&at).unwrap_or_default();
        generated.rasters.resize(active.len(), None);
        let of = Texelwise::Lifted { defop, args };
        let done = self.all_of(at, of, active, &mut generated)?;
        self.generated.insert(at, generated);
        Ok(done)
    }

    /// Goes on with the rasters of these lanes. Whether all of them are there.
    fn all_of(
        &mut self,
        at: Key,
        of: Texelwise<'_>,
        active: &[bool],
        generated: &mut Generated,
    ) -> Result<bool, &'static str> {
        match self.turn.by {
            By::Device(_) => self.on_the_device(at, of, active, generated),
            By::Cpu(_) => self.in_parts(at, of, active, generated),
        }
    }

    /// Takes over the part that is computed by now and goes on to the next one. Whether the rasters
    /// of all these lanes are there.
    fn in_parts(
        &mut self,
        at: Key,
        of: Texelwise<'_>,
        active: &[bool],
        generated: &mut Generated,
    ) -> Result<bool, &'static str> {
        if let Some(mut current) = generated.current.take() {
            if current.lanes > 0 {
                let lanes: Mask = vec![true; current.lanes].into();
                // The defaults came first, and now the body does.
                if std::mem::take(&mut current.owes) && !self.owes(self.inner(at), &lanes) {
                    generated.current = Some(current);
                    return Ok(false);
                }
                // The model does not see that something can fail in a function that the delegate gets as a value, or that
                // a hole stands there (GPU-18, GPU-20).
                if !self.has(self.result_of(self.inner(at)), &lanes) {
                    return Err(FAULT);
                }
                let part = self.compute_called(at, lanes).data;
                let held = self.leave(at);
                self.fewer_elements(held);
                self.more_texels(part.size(), current.lanes)?;
                current.parts.push(part);
                current.done += current.lanes;
            }
            generated.current = self.next_part(at, of, current, generated)?;
        }
        while generated.current.is_none() {
            let mut lanes = active.iter().zip(&generated.rasters);
            let Some(lane) = lanes.position(|(&a, raster)| a && raster.is_none()) else {
                break;
            };
            let size = self.size_in(at, of, lane)?;
            self.count(size)?;
            let without = self.without_a_kernel.get(&at.1);
            let is_new = without.is_none_or(|&texels| texels < size.texels());
            let current = Current {
                lane,
                size,
                parts: Vec::new(),
                done: 0,
                lanes: 0,
                owes: false,
                in_blocks: is_new && self.comes_in_blocks(size),
                to_look_at: self.parts_for(size),
            };
            generated.current = self.next_part(at, of, current, generated)?;
        }
        Ok(generated.current.is_none())
    }

    /// The size of the raster that this lane gets.
    fn size_in(
        &self,
        (instance, _): Key,
        of: Texelwise<'_>,
        lane: usize,
    ) -> Result<Extent, &'static str> {
        match of {
            Texelwise::Places { size, .. } => match &self.computed((instance, size)).data {
                Data::Size(sizes) => Ok(sizes[lane]),
                _ => unreachable!("the checker gives a generate its size"),
            },
            Texelwise::Lifted { args, .. } => {
                let args = args.iter().filter(|&&k| !self.scoped.is_default(k));
                let args = args.filter_map(|&k| self.column((instance, k)));
                Ok(common_size(&args.collect::<Vec<_>>(), lane))
            }
        }
    }

    /// Computes the rasters on the device, or finds out which expressions outside the delegate must
    /// be computed before.
    fn on_the_device(
        &mut self,
        at: Key,
        of: Texelwise<'_>,
        active: &[bool],
        generated: &mut Generated,
    ) -> Result<bool, &'static str> {
        generated.outside.clear();
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            if generated.rasters[lane].is_some() {
                continue;
            }
            let size = self.size_in(at, of, lane)?;
            let kernel = match self.kernel_in(at, of, (lane, size))? {
                Built::Needs(tasks) => {
                    generated.outside = tasks;
                    return Ok(false);
                }
                Built::Kernel(kernel) => kernel,
            };
            self.count(size)?;
            let raster = self.raster_of_the_device((at, lane), *kernel, size)?;
            generated.rasters[lane] = Some(raster);
        }
        Ok(true)
    }

    /// The kernel of the texels of this lane's raster, which has this size, or what must be computed
    /// before.
    fn kernel_in(
        &self,
        at: Key,
        of: Texelwise<'_>,
        (lane, size): (usize, Extent),
    ) -> Result<Built, &'static str> {
        match of {
            Texelwise::Places { delegate, .. } => {
                let Data::Function(functions) = &self.computed((at.0, delegate)).data else {
                    unreachable!("the checker gives a generate its delegate")
                };
                self.kernel(functions[lane], size.sides().len())
            }
            Texelwise::Lifted { defop, args } => self.kernel_of_a_defop(at, defop, args, lane),
        }
    }

    /// The raster of this size whose texels the device computes with this kernel.
    pub(super) fn texels_of_the_device(
        &mut self,
        of: &OfATexel,
        size: Extent,
    ) -> Result<Raster, &'static str> {
        // The CPU reads few of them, and the next kernel does so on the device.
        let texels = self.ask_the_device(&of.ready, size, true)?;
        let mut leaves = texels.into_iter().map(Data::computed).map(Arc::new);
        let texels = self.data_of(&of.value, &mut leaves, size.texels() as usize);
        // The kernel gives them in their format.
        Ok(Raster::new(size, Arc::new(texels)))
    }

    /// What the device computes with the kernel for a raster of this size: the texels, for each value
    /// that the kernel gives and then for its notes.
    pub(super) fn all_of_the_device(
        &mut self,
        ready: &Ready,
        size: Extent,
    ) -> Result<Vec<Arc<Data>>, &'static str> {
        let texels = self.ask_the_device(ready, size, false)?;
        let texels = texels.into_iter().map(|of| match of {
            Computed::Here(texels) => Arc::new(Data::of_a_kernel(texels)),
            Computed::There(_) => unreachable!("they were not to stay there"),
        });
        Ok(texels.collect())
    }

    /// The same, and the texels may stay where the device computes them.
    fn ask_the_device(
        &mut self,
        ready: &Ready,
        size: Extent,
        stay: bool,
    ) -> Result<Vec<Computed>, &'static str> {
        self.does_more_than_steps();
        // They are counted already.
        self.more_on_the_device(ready, size.texels() as usize)?;
        let given = self.of_the_device(ready, size, stay);
        given_for_all(ready, given)
    }

    /// The same, or why the device does not compute them. Nobody has counted their steps.
    pub(super) fn of_the_device(
        &self,
        ready: &Ready,
        size: Extent,
        stay: bool,
    ) -> Result<Kept, Refusal> {
        let number = self.costs_a_pass(Some(ready));
        let mut device = self.turn.by.device();
        device.times(number);
        let rasters = ready.rasters_of_a_kernel();
        let outside = Outside {
            values: &ready.values,
            rasters: &rasters,
        };
        let given = match stay {
            true => device.keep(&ready.kernel, size.sides(), outside),
            false => {
                let given = device.texels(&ready.kernel, size.sides(), outside);
                given.map(Kept::from)
            }
        };
        drop(device);
        if let Some(costs) = self.turn.costs {
            costs.goes_on_beside(&self.turn.by);
        }
        given
    }

    /// Whether the blocks may compute a raster of this size.
    pub(super) fn comes_in_blocks(&self, size: Extent) -> bool {
        match self.turn.by {
            By::Cpu(blocks) => size.texels() >= blocks.from as u128,
            By::Device(_) => false,
        }
    }

    /// How many parts the making of kernels may look at for a raster of this size, so that it does not take
    /// longer than its texels.
    pub(super) fn parts_for(&self, size: Extent) -> usize {
        match self.turn.by {
            By::Cpu(blocks) if blocks.for_a_part > 0 => {
                usize::try_from(size.texels() / blocks.for_a_part as u128).unwrap_or(usize::MAX)
            }
            _ => usize::MAX,
        }
    }

    /// The texels of a raster of this size that the CPU computes in blocks with this kernel, if they can say
    /// what each texel gives.
    pub(super) fn texels_in_blocks(
        &mut self,
        of: &OfATexel,
        size: Extent,
        traces_all: bool,
    ) -> InBlocks {
        let mut left = self.in_blocks;
        let given = self.given_in_blocks(&of.ready, size, (traces_all, None), &mut left);
        self.in_blocks = left;
        match given {
            InBlocks::Computed(given) => {
                let texels =
                    self.data_of(&of.value, &mut given.into_iter(), size.texels() as usize);
                InBlocks::Computed(texels)
            }
            InBlocks::Needs(tasks) => InBlocks::Needs(tasks),
            InBlocks::Never => InBlocks::Never,
        }
    }

    /// What the blocks compute with the kernel for a raster of this size: the texels, for each value that the
    /// kernel gives and then for its notes. The last two of [`How`], and how many steps are left, are the caller's.
    pub(super) fn given_in_blocks(
        &self,
        ready: &Ready,
        size: Extent,
        (traces_all, idle): (bool, Option<u64>),
        left: &mut u64,
    ) -> InBlocks<Vec<Arc<Data>>> {
        // Every texel needs what such a reader does not give.
        if ready.readers.iter().any(|reader| reader.always) {
            return InBlocks::Never;
        }
        let rasters = ready.rasters_here();
        let outside = Outside {
            values: &ready.values,
            rasters: &rasters,
        };
        let how = How {
            threads: self.turn.by.on_the_cpu().threads,
            made: ready.made,
            traces_all,
            idle,
        };
        // A loop that may have no end: the walk stops at it far sooner than the blocks have made all steps that are left.
        let of_all = u128::from(ready.made).saturating_mul(size.texels());
        let may_be_endless = ready.made > MOST_MADE && of_all > (*left).into();
        let most = match may_be_endless {
            true => MOST_IN_DOUBT,
            false => u64::MAX,
        };
        let had = most.min(*left);
        let mut still = had;
        self.does_more_than_steps();
        let given = self.costs_of_a_kernel(ready, || {
            blocks::texels(&ready.kernel, size.sides(), outside, how, &mut still)
        });
        *left -= had - still;
        in_blocks(ready, given)
    }

    /// The value that this kernel gives for the only texel of a raster ([`alone::one`]). It says what the texel needs,
    /// however long it takes to find that out, or not.
    pub(super) fn alone(&mut self, of: &OfATexel, traces_all: bool) -> InBlocks {
        let ready = &of.ready;
        if ready.readers.iter().any(|reader| reader.always) {
            return InBlocks::Never;
        }
        let rasters = ready.rasters_of_a_kernel();
        let outside = Outside {
            values: &ready.values,
            rasters: &rasters,
        };
        self.does_more_than_steps();
        let mut left = self.in_blocks;
        let given = self.costs_of_a_kernel(ready, || {
            alone::one(&ready.kernel, outside, traces_all, &mut left)
        });
        self.in_blocks = left;
        match in_blocks(ready, given) {
            InBlocks::Computed(given) => {
                InBlocks::Computed(self.data_of(&of.value, &mut given.into_iter(), 1))
            }
            InBlocks::Needs(tasks) => InBlocks::Needs(tasks),
            InBlocks::Never => InBlocks::Never,
        }
    }

    /// The same, and what the raster holds beyond the four numbers of a colour is counted before it arises.
    pub(super) fn counted_in_blocks(
        &mut self,
        of: &OfATexel,
        size: Extent,
    ) -> Result<InBlocks, &'static str> {
        let counted = self.texels.get();
        self.more_texels(of.value.size(), size.texels() as usize)?;
        let given = self.texels_in_blocks(of, size, true);
        if !matches!(given, InBlocks::Computed(_)) {
            self.texels.set(counted);
        }
        Ok(given)
    }

    /// Lets the blocks compute the raster that the walk is at. What they cannot do is no reason to stop:
    /// the walk goes on.
    fn in_blocks(
        &mut self,
        at: Key,
        of: Texelwise<'_>,
        current: &mut Current,
    ) -> Result<InBlocks, &'static str> {
        self.to_look_at.set(current.to_look_at);
        let kernel = self.kernel_in(at, of, (current.lane, current.size));
        current.to_look_at = self.to_look_at.get();
        match kernel {
            Ok(Built::Kernel(kernel)) => self.counted_in_blocks(&kernel, current.size),
            Ok(Built::Needs(tasks)) => Ok(InBlocks::Needs(tasks)),
            Err(_) => {
                let texels = current.size.texels();
                self.without_a_kernel.insert(at.1, texels);
                Ok(InBlocks::Never)
            }
        }
    }

    /// Counts the texels of a raster that is computed next.
    pub(super) fn count(&self, size: Extent) -> Result<(), &'static str> {
        let texels = size.texels();
        if texels > MOST_TEXELS as u128 {
            return Err(LARGE);
        }
        self.does_more_than_steps();
        self.texels.set(self.texels.get() + texels as usize);
        if self.texels.get() > MOST_IN_A_TICK {
            return Err(LARGE);
        }
        Ok(())
    }

    /// Counts what so many texels, each of so many plain values, hold beyond the four numbers of a colour.
    pub(super) fn more_texels(&self, size: usize, texels: usize) -> Result<(), &'static str> {
        let beyond = size.saturating_sub(2) / 4;
        let beyond = beyond.saturating_mul(texels);
        self.texels.set(self.texels.get().saturating_add(beyond));
        match self.texels.get() > MOST_IN_A_TICK {
            true => Err(LARGE),
            false => Ok(()),
        }
    }

    /// Whether the rasters of all lanes have room beside those before them, asked before the first
    /// of them is computed.
    fn enough_memory(&self, size: Key, active: &[bool]) -> Result<(), &'static str> {
        let Data::Size(sizes) = &self.computed(size).data else {
            unreachable!("the checker gives a generate its size")
        };
        let lanes = sizes.iter().zip(active).filter(|&(_, &active)| active);
        let texels = lanes.fold(self.texels.get() as u128, |sum, (size, _)| {
            sum.saturating_add(size.texels())
        });
        if texels > MOST_IN_A_TICK as u128 {
            return Err(LARGE);
        }
        Ok(())
    }

    /// Makes the instance for the next texels, or puts the raster to the others.
    fn next_part(
        &mut self,
        at: Key,
        of: Texelwise<'_>,
        mut current: Current,
        generated: &mut Generated,
    ) -> Result<Option<Current>, &'static str> {
        generated.outside.clear();
        if current.in_blocks {
            match self.in_blocks(at, of, &mut current)? {
                InBlocks::Computed(texels) => {
                    let raster = Raster::new(current.size, Arc::new(texels));
                    generated.rasters[current.lane] = Some(raster);
                    return Ok(None);
                }
                InBlocks::Needs(tasks) => {
                    generated.outside = tasks;
                    return Ok(Some(current));
                }
                InBlocks::Never => current.in_blocks = false,
            }
        }
        let first = current.done;
        let lanes = AT_ONCE.min(current.size.texels() as usize - first);
        if lanes == 0 {
            let raster = Raster::held(current.size, one_of(current.parts));
            generated.rasters[current.lane] = Some(raster);
            return Ok(None);
        }
        let active = vec![true; lanes];
        let (callee, given) = match of {
            Texelwise::Places { delegate, .. } => {
                let Data::Function(functions) = &self.computed((at.0, delegate)).data else {
                    unreachable!("the checker gives a generate its delegate")
                };
                let functions = vec![functions[current.lane]; lanes];
                let places = (first..first + lanes).map(|texel| place(current.size, texel));
                let places = Data::TexelPlace(places.collect());
                let given = vec![Column::new(places, active.clone())];
                (self.callee(&functions, &active)?, given)
            }
            Texelwise::Lifted { defop, args } => {
                let texels = first..first + lanes;
                let given = args.iter().map(|&arg| match self.default(arg, &active) {
                    Some(default) => default,
                    None => match self.column((at.0, arg)) {
                        Some(column) => texels_of(column, current.lane, texels.clone()),
                        None => Column::new(Data::Unit(vec![(); lanes]), active.clone()),
                    },
                });
                let given = given.collect();
                let (base, types) = self.operator_at(at, defop)?;
                // Each texel is of the lane that the raster has (RASTER-26).
                let slower = self.slower(at.0, at.1);
                let slower =
                    slower.map(|(every, of)| (every, vec![of[current.lane]; lanes].into()));
                // Without state it reads no other context (GPU-31, RASTER-14).
                let callee = Callee {
                    base,
                    types,
                    stateless: true,
                    around: None,
                    branch: None,
                    reader: None,
                    slower,
                    name: None,
                    owed: self.owed_by(base, args),
                };
                (callee, given)
            }
        };
        self.more_steps((1 + given.len()) * APPLIED * lanes)?;
        self.enter(at, callee, given, &active)?;
        self.calls_on_the_gpu(at);
        current.lanes = lanes;
        current.owes = self.owes(self.inner(at), &active);
        Ok(Some(current))
    }

    /// Goes on with a raster of which all that it needs is done, but something lacks a value: it is computed without
    /// blocks, or has no value in its lane. Whether it did.
    pub(super) fn passes_on_in_a_raster(&mut self, at: Key) -> Result<bool, &'static str> {
        let generated = &self.generated[&at];
        let lanes = generated.rasters.len();
        if !generated.outside.is_empty() {
            if self.are_all_there(&generated.outside) {
                return Ok(false);
            }
            let generated = self.generated.get_mut(&at).expect("it is there");
            let current = generated.current.as_mut().ok_or(NO_KERNEL)?;
            current.in_blocks = false;
            generated.outside.clear();
            return Ok(true);
        }
        let Some(current) = &generated.current else {
            return Ok(false);
        };
        let lane = current.lane;
        let lacks = self.lacks_of_the_call(self.inner(at), &vec![true; current.lanes]);
        let Some(first) = lacks.into_iter().flatten().next() else {
            return Ok(false);
        };
        let generated = self.generated.get_mut(&at).expect("it is there");
        generated.current = None;
        self.leave(at);
        let mut why = vec![None; lanes];
        why[lane] = Some(first);
        self.has_no_value(at, why);
        Ok(true)
    }

    /// Whether this node computes a raster now. Where it does not, it may have to begin in other lanes yet.
    pub(super) fn computes_a_raster(&self, at: Key) -> bool {
        let generated = self.generated.get(&at);
        generated.is_some_and(|of| of.current.is_some() || !of.outside.is_empty())
    }

    /// What a `generate`, or a call that lifts a `defop`, needs for the texels it computes now.
    pub(super) fn needs_of_the_texels(&self, at: Key) -> Option<Vec<Task>> {
        let generated = self.generated.get(&at)?;
        if !generated.outside.is_empty() {
            return Some(generated.outside.clone());
        }
        let current = generated.current.as_ref()?;
        Some(self.tasks_of(self.inner(at), &vec![true; current.lanes].into()))
    }

    pub(super) fn compute_generate(&self, at: Key, active: Mask) -> Column {
        let rasters = self.generated[&at].rasters.iter().cloned();
        let rasters = rasters
            .map(|raster| raster.unwrap_or_else(Raster::none))
            .collect();
        Column::new(Data::Raster(rasters), active)
    }

    /// The rasters whose texels are all this value (RASTER-89).
    pub(super) fn compute_fill(
        &mut self,
        instance: usize,
        [size, value]: [usize; 2],
        active: Mask,
    ) -> Result<Column, &'static str> {
        self.enough_memory((instance, size), &active)?;
        let Data::Size(sizes) = self.computed((instance, size)).data.clone() else {
            unreachable!("the checker gives a fill its size")
        };
        let mut rasters = vec![Raster::none(); active.len()];
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            self.count(sizes[lane])?;
            let texels = sizes[lane].texels() as usize;
            let size = self.computed((instance, value)).data.size();
            self.more_texels(size, texels)?;
            let texels = self
                .computed((instance, value))
                .data
                .pick(&vec![lane; texels]);
            rasters[lane] = Raster::held(sizes[lane], texels);
        }
        Ok(Column::new(Data::Raster(rasters), active))
    }

    pub(super) fn compute_size_of(&self, raster: Key, active: Mask) -> Column {
        let Data::Raster(rasters) = &self.computed(raster).data else {
            unreachable!("the checker gives size-of a raster")
        };
        let sizes = rasters.iter().map(|raster| raster.size).collect();
        Column::new(Data::Size(sizes), active)
    }
}

/// The place of a texel, counted along the rows and then the layers (RASTER-10).
pub(super) fn place(size: Extent, texel: usize) -> TexelPlace {
    let mut left = texel as u32;
    let mut of = [0; 3];
    for (of, &side) in of.iter_mut().zip(size.sides()) {
        *of = left % side;
        left /= side;
    }
    TexelPlace { size, texel: of }
}

/// What a field of the place gives on these places, in all directions of their raster.
pub(super) fn vector_of_a_place(places: &[TexelPlace], field: Field) -> Data {
    let count = places.first().map_or(2, |p| p.size.sides().len());
    let components = (0..count).map(|k| field_of_a_place(places, field, k));
    let of_int = field != Field::Uv;
    let vector = Vector::new(of_int, count);
    Data::record(&vector.names(), components.collect(), places.len())
}

/// What a field of the place gives on these places, in this direction (RASTER-10, RASTER-11).
pub(super) fn field_of_a_place(places: &[TexelPlace], field: Field, k: usize) -> Data {
    let of_place = places.iter().map(|p| (p.texel[k], p.size.sides()[k]));
    match field {
        // No raster has more texels than an `Int` counts.
        Field::Px => Data::Int(of_place.map(|(texel, _)| texel as i32).collect()),
        Field::Size => Data::Int(of_place.map(|(_, side)| side as i32).collect()),
        Field::Uv => Data::Float(
            of_place
                .map(|(texel, side)| blocks::middle(texel, side))
                .collect(),
        ),
    }
}
