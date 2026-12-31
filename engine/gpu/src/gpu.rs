//! A device that wgpu finds, and kernels run on it.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::task::{Context, Poll, Wake};
use std::thread::{self, JoinHandle, Thread};

use fugator::Texels;
use fugator::drawing::{
    Corners, Drawing, FOR_THE_DEVICE, HOLDS_BEFORE, MOST_ENTRIES, Mixes, Sheet, TILE,
};
use fugator::kernel::{
    self, Computed, Device, Given, Kept, Meter, Outside, Refusal, Slice, There, Timed,
};

use crate::brought::Pairs;
use crate::card::{Card, OnTheCard, TELLS_TIME, Travelled};
use crate::corners;
use crate::doubts::{About, Needs};
use crate::kernel::Kernel;
use crate::known::{AllKnown, Known, OF_THE_TARGET, Sort};
use crate::lanes::{Kind, Lanes};
use crate::light::{self, Joints};
use crate::own::{Laid, Put, laid_out};
use crate::pass::{OF_EACH, Pass, Plane, Results, refused, slice_of};
use crate::trial::tried;
use crate::wgsl::{self, LARGEST_SIDE, Shader, WORKGROUP, Widens};

/// A GPU that is ready to compute.
pub struct Gpu {
    pub(crate) card: Arc<Card>,
    info: wgpu::AdapterInfo,
    /// The one that a thread compiles for a drawing, beside the work.
    begun: Option<Begun>,
    /// How its shaders read a channel of a colour.
    pub(crate) widens: Widens,
    /// Whether a drawing waits for its shader.
    waits: bool,
    /// The kernels that it has met lately, and which of them it computes together.
    known: AllKnown,
    joints: Joints,
    /// The shaders of such that someone asked for lately, each with the tick, and those that a thread compiles.
    asked: Vec<(Shader, u64)>,
    compiling: Option<Compiling>,
    /// How many ticks have ended.
    ticks: u64,
}

/// For so many ticks it knows that. Each island has ticks of its own.
const LAST: u64 = 1 << 8;

/// A thread that compiles shaders that a tick can do without. Where it breaks down, the ticks go on without them.
struct Compiling {
    ends: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Compiling {
    fn begun(card: &Arc<Card>, shaders: Vec<Shader>) -> Option<Compiling> {
        if shaders.is_empty() {
            return None;
        }
        let ends = Arc::new(AtomicBool::new(false));
        let (card, asked) = (Arc::clone(card), Arc::clone(&ends));
        let work = move || {
            for shader in shaders {
                if asked.load(Relaxed) {
                    return;
                }
                let compiled = || card.ask_beside(|| Ok(card.compiled(&shader)));
                match catch_unwind(AssertUnwindSafe(compiled)) {
                    Ok(Ok(pipeline)) => card.has_compiled(shader, pipeline),
                    // A compiler that has broken down with it once does so again.
                    _ => card.has_not_compiled(shader),
                }
            }
        };
        let thread = thread::Builder::new().spawn(work).ok()?;
        let thread = Some(thread);
        Some(Compiling { ends, thread })
    }

    fn is_done(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
}

impl Drop for Compiling {
    fn drop(&mut self) {
        self.ends.store(true, Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Shaders that a thread compiles, one after the other.
struct Begun {
    shaders: Vec<Shader>,
    thread: JoinHandle<Result<Vec<wgpu::ComputePipeline>, Error>>,
}

/// A driver that still compiles while the program ends can break down.
impl Drop for Gpu {
    fn drop(&mut self) {
        if let Some(begun) = self.begun.take() {
            let _ = begun.thread.join();
        }
    }
}

/// Why the GPU did not compute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The adapter gives no device, or one that no program can compute on, for this reason.
    NoDevice(String),
    /// There are more lanes, or more inputs over them, than one pass on this device takes.
    TooLarge,
    /// The device is gone, for the reason that wgpu names: its driver broke down or was restarted,
    /// memory ran out in the middle of a pass, or the driver gave an error that wgpu does not know.
    Lost(String),
}

impl Gpu {
    /// Every GPU of this computer, by Vulkan, Direct3D 12 and Metal, in the order wgpu names them; a
    /// graphics driver made of software is one too. Nothing where there is none.
    pub fn all() -> Vec<Result<Gpu, Error>> {
        adapters().iter().map(Gpu::on).collect()
    }

    /// The GPU of this computer that a program computes on: a graphics card, else the graphics of the
    /// processor, and one made of software only where no other gives a device; or why there is none. It
    /// tells of each GPU that it passes over, as that one gives no device, by its name and the reason.
    pub fn best(passed_over: impl FnMut(&str)) -> Result<Gpu, String> {
        let adapters = adapters();
        let why = match adapters.is_empty() {
            true => "wgpu finds no GPU on this computer",
            false => "no GPU of this computer gives a device",
        };
        let on = |adapter: &wgpu::Adapter| match Gpu::on(adapter) {
            Ok(gpu) => Ok(gpu),
            Err(Error::NoDevice(reason)) => Err(reason),
            Err(Error::TooLarge | Error::Lost(_)) => unreachable!("nothing was computed yet"),
        };
        first(adapters, on, passed_over).ok_or_else(|| why.to_string())
    }

    fn on(adapter: &wgpu::Adapter) -> Result<Gpu, Error> {
        let most = adapter.limits().max_storage_buffers_per_shader_stage;
        if (most as usize) < OF_EACH + OF_THE_TARGET {
            let why = format!("a shader has only {most} buffers there");
            return Err(Error::NoDevice(why));
        }
        let (device, queue) = wait(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            // For whoever asks how long a pass takes, where there is that.
            required_features: adapter.features() & TELLS_TIME,
            ..Default::default()
        }))
        .map_err(|reason| Error::NoDevice(reason.to_string()))?;
        let mut gpu = Gpu {
            card: Card::new(device, queue),
            info: adapter.get_info(),
            begun: None,
            widens: Widens::AtOnce,
            waits: false,
            known: AllKnown::default(),
            joints: Joints::default(),
            asked: Vec::new(),
            compiling: None,
            ticks: 0,
        };
        tried(&mut gpu).map_err(Error::NoDevice)?;
        Ok(gpu)
    }

    /// The same GPU, but it draws also while its shader is not compiled yet, in place of leaving that to the CPU, and computes
    /// light passes in others from the first tick on: for one who asks what the GPU gives.
    pub fn that_waits(mut self) -> Gpu {
        self.waits = true;
        self.card.waits.store(true, Relaxed);
        self
    }

    /// Lets go of the device: it computes nothing more, as where its driver breaks down.
    pub fn destroy(&self) {
        self.card.device.destroy();
    }

    /// How many bytes went there and came back so far.
    pub fn travelled(&self) -> Travelled {
        self.card.travelled()
    }

    /// How many bytes the device copied so far, where a kernel cannot read its rasters where they lie.
    pub fn copied(&self) -> u64 {
        self.card.copied()
    }

    /// How many passes it was asked for so far.
    pub fn passes(&self) -> u64 {
        self.card.passes()
    }

    /// How many times passes were bound to buffers that were not together lately.
    pub fn bound(&self) -> u64 {
        self.card.bound().made()
    }

    /// How many ticks had to begin again so far, as they had taken a drawing for right that the CPU has to do.
    pub fn begun_again(&self) -> u64 {
        self.card.doubts().begun_again()
    }

    /// How many times it was given work so far.
    pub fn handed_over(&self) -> u64 {
        self.card.handed_over()
    }

    /// How many shaders of kernels it has written down so far, where it did not know them any more.
    pub fn written(&self) -> u64 {
        self.known.written
    }

    /// How many times it has gone over all steps of a kernel to find its shader, as it had not met this kernel before.
    pub fn gone_over(&self) -> u64 {
        self.known.gone_over
    }

    /// The name of the device and of its driver.
    pub fn name(&self) -> String {
        let info = &self.info;
        let driver = format!("{} {}", info.driver, info.driver_info);
        format!("{} ({}, {})", info.name, info.backend, driver.trim())
    }

    /// Whether it computes in software, on the CPU of this computer.
    pub fn is_software(&self) -> bool {
        self.info.device_type == wgpu::DeviceType::Cpu
    }

    /// Runs the kernel once for every lane and reads the result back. Its inputs are given in their
    /// order, with the same number of lanes each; where there is no input there is no lane.
    ///
    /// # Panics
    ///
    /// Where the inputs are not those of the kernel and where wgpu refuses the shader, which are
    /// faults of the engine. A shader that only the driver refuses can cost the device instead.
    pub fn compute(&mut self, kernel: &Kernel, inputs: &[Lanes]) -> Result<Lanes, Error> {
        let [(_, kind)] = kernel.results()[..] else {
            panic!("a kernel has a step");
        };
        let lanes = inputs.first().map_or(0, Lanes::len);
        assert!(
            inputs
                .iter()
                .map(Lanes::kind)
                .eq(kernel.inputs.iter().copied()),
            "the inputs have the types the kernel names"
        );
        assert!(
            inputs.iter().all(|input| input.len() == lanes),
            "every input has the same lanes"
        );
        if lanes == 0 {
            return Ok(Lanes::from_bits(kind, std::iter::empty()));
        }
        // Before anything is written down that no buffer takes.
        if self
            .card
            .is_too_large(4 * lanes as u64 * inputs.len() as u64)
        {
            return Err(Error::TooLarge);
        }
        let given = inputs.iter().flat_map(Lanes::bits);
        let given: Vec<u32> = [0, 0].into_iter().chain(given).collect();
        let (results, _) = self.card.run(Pass {
            shader: wgsl::shader(kernel, 0, 0, self.widens),
            given: &given,
            rasters: &[],
            own: &[],
            groups: lanes.div_ceil(WORKGROUP),
            lanes,
            results: &[Plane::Of(kind)],
            together: 1,
            asks: true,
            stay: false,
        })?;
        match results {
            Results::Here(mut results) => Ok(match results.remove(0) {
                Texels::Int(values) => Lanes::Int(values),
                Texels::Float(values) => Lanes::Float(values),
                Texels::Bool(values) => Lanes::Bool(values),
                _ => unreachable!("a pass gives numbers and bits alone"),
            }),
            Results::There(_) => unreachable!("they were not to stay there"),
        }
    }

    /// Computes with other shaders in the place of those that it has compiled.
    #[cfg(test)]
    pub(crate) fn takes_instead(&mut self, other: impl Fn(&str) -> String) {
        self.card.takes_instead(other);
    }

    /// The bits that a shader gives for so many lanes.
    pub(crate) fn words(
        &mut self,
        shader: Shader,
        given: &[u32],
        lanes: usize,
    ) -> Result<Vec<u32>, Error> {
        let (results, _) = self.card.run(Pass {
            shader,
            given,
            rasters: &[],
            own: &[],
            groups: lanes.div_ceil(WORKGROUP),
            lanes,
            results: &[Plane::Of(Kind::Int)],
            together: 1,
            asks: true,
            stay: false,
        })?;
        match &results.computed()[..] {
            [Computed::Here(Texels::Int(words))] => {
                Ok(words.iter().map(|word| word.cast_unsigned()).collect())
            }
            _ => unreachable!("they do not stay there"),
        }
    }

    /// Whether the shaders of a drawing may run now. Those that are not compiled a thread begins with, once it has none before
    /// them: the compiler of Direct3D 12 can take seconds, in which no tick may stand still. One that the CPU cannot draw
    /// meanwhile is waited for.
    fn has_ready(
        &mut self,
        shaders: &[Shader],
        is_light: impl FnOnce() -> bool,
    ) -> Result<bool, Error> {
        let are_there = |card: &Card| shaders.iter().all(|shader| card.knows(shader));
        let must = self.waits || !are_there(&self.card) && !is_light();
        // Nobody compiles the same twice.
        let is_done = |begun: &mut Begun| {
            let mut begins = begun.shaders.iter();
            begun.thread.is_finished() || must && begins.any(|shader| shaders.contains(shader))
        };
        if let Some(begun) = self.begun.take_if(is_done) {
            let pipelines = begun
                .thread
                .join()
                .unwrap_or_else(|fault| resume_unwind(fault))?;
            for (shader, pipeline) in begun.shaders.into_iter().zip(pipelines) {
                self.card.has_compiled(shader, pipeline);
            }
        }
        if must || are_there(&self.card) {
            return Ok(true);
        }
        if self.begun.is_none() {
            let card = Arc::clone(&self.card);
            let missing = shaders.iter().filter(|shader| !card.knows(shader));
            let shaders: Vec<Shader> = missing.cloned().collect();
            let texts = shaders.clone();
            let work = move || {
                let compiled = |text: &Shader| card.compiled(text);
                card.ask_beside(|| Ok(texts.iter().map(compiled).collect()))
            };
            let thread = thread::Builder::new().spawn(work);
            // Without a thread it is compiled where it is needed.
            let Ok(thread) = thread else {
                return Ok(true);
            };
            self.begun = Some(Begun { shaders, thread });
        }
        Ok(false)
    }

    /// The texels that a kernel gives, which stay there or not.
    fn raster(
        &mut self,
        kernel: &kernel::Kernel,
        sides: &[u32],
        outside: Outside<'_>,
        stay: bool,
    ) -> Result<Kept, Refusal> {
        let read = outside.rasters.iter().flat_map(|raster| raster.sides);
        if sides.iter().chain(read).any(|&side| side > LARGEST_SIDE) {
            return Err(Refusal::TooLarge);
        }
        let lanes: u128 = sides.iter().map(|&side| u128::from(side)).product();
        // A word for each lane, where a buffer counts its bytes with 32 bits.
        let lanes = usize::try_from(lanes).map_err(|_| Refusal::TooLarge)?;
        if self.card.is_too_large((lanes as u64).saturating_mul(4)) {
            return Err(Refusal::TooLarge);
        }
        let sort = Sort::of_a_raster(kernel, outside, self.widens);
        let most = self.card.most_own();
        let known = self.known.of(sort, most);
        // Light passes that it reads it computes itself, or waits with them, if it is a light one.
        let found = light::found(&self.card, &known, sides, outside);
        let joint = self.joints.of(&known, &found, &mut self.known, most);
        let found = joint.takes(found).map_err(refused)?;
        if stay {
            let all = (sides, lanes);
            if let Some(later) = light::later(&self.card, &known, &joint, all, outside, &found)? {
                let texels = Results::There(later).computed();
                let needed = Vec::new();
                return Ok(Kept { texels, needed });
            }
        }
        let run = |pass: Pass<'_>| self.card.run(pass);
        let ready = joint
            .known()
            .filter(|known| self.card.is_ready(&known.shader, true));
        let (results, said) = match ready {
            Some(joint) => {
                let (values, rasters) = light::with_them(outside, &found);
                let outside = Outside {
                    values: &values,
                    rasters: &rasters,
                };
                let shares = light::shares(&self.card, &known, &found);
                self.card.counts_for(&shares, || {
                    self.card.of_a_raster(joint, sides, outside, stay, run)
                })?
            }
            None => {
                light::alone(&found).map_err(refused)?;
                self.card.of_a_raster(&known, sides, outside, stay, run)?
            }
        };
        let needed = said.iter().skip(1).map(|&said| said != 0).collect();
        let texels = results.computed();
        Ok(Kept { texels, needed })
    }

    /// Lets a thread compile what someone has asked for in two of the last ticks: then a third one may ask for it, too.
    fn compiles(&mut self) {
        self.ticks += 1;
        let tick = self.ticks;
        let is_free = self.compiling.as_ref().is_none_or(Compiling::is_done);
        let mut again = Vec::new();
        for shader in self.card.asked() {
            let before = self.asked.iter().position(|(asked, _)| *asked == shader);
            match before {
                Some(place) if is_free => again.push(self.asked.swap_remove(place).0),
                Some(place) => self.asked[place].1 = tick,
                None => self.asked.push((shader, tick)),
            }
        }
        self.asked.retain(|(_, asked)| asked + LAST > tick);
        if is_free {
            self.compiling = Compiling::begun(&self.card, again);
        }
    }

    /// The colours of a drawing, which stay there.
    fn drawn(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let [width, height] = drawing.sides.map(|side| side as usize);
        let lanes = width.checked_mul(height).ok_or(Refusal::TooLarge)?;
        let known = Sort::of_a_drawing(drawing, self.widens);
        let known = self.known.of(known, self.card.most_own());
        // Nobody lays out what has no room there.
        if self
            .card
            .is_too_large((lanes * 4 * known.gives.len()) as u64)
        {
            return Err(Refusal::TooLarge);
        }
        let read = drawing.fragment.iter();
        let mut read =
            read.flat_map(|of| of.outside.rasters.iter().flat_map(|raster| raster.sides));
        if read.any(|&side| side > LARGEST_SIDE) {
            return Err(Refusal::TooLarge);
        }
        // What has none the CPU draws also once the shader is ready, and then it counts.
        let sheet = match drawing.corners {
            Some(_) => None,
            None => Some(drawing.sheet().ok_or(Refusal::TooLarge)?),
        };
        let mut shaders = vec![known.shader.clone()];
        if drawing.corners.is_some() {
            shaders.extend_from_slice(corners::shaders());
        }
        let is_ready = self.has_ready(&shaders, || drawing.is_light());
        if !is_ready.map_err(refused)? {
            return Err(Refusal::NotYet);
        }
        match (&drawing.corners, sheet) {
            (None, Some(sheet)) => {
                let asks = !self.card.doubts().may_wait(&known.shader);
                self.painted(drawing, &known, (sheet, None), asks)
            }
            (Some(corners), _) => self.with_corners(drawing, &known, corners),
            (None, None) => unreachable!("there is one of both"),
        }
    }

    /// The same where the corners of the triangles lie there: the device says itself in which tiles each can cover something. How
    /// much room that takes shows only then.
    fn with_corners(
        &mut self,
        drawing: &Drawing<'_>,
        known: &Known,
        corners: &Corners<'_>,
    ) -> Result<Vec<Computed>, Refusal> {
        let [width, height] = drawing.sides.map(|side| side as usize);
        let tiles = width.div_ceil(TILE) * height.div_ceil(TILE);
        let (sort, last, may_wait) = {
            let mut doubts = self.card.doubts();
            let sort = doubts.meets([corners.triangles(), width, height]);
            let may_wait = doubts.may_wait(&known.shader);
            (sort, doubts.needed(&sort), may_wait)
        };
        // Of one that moves the next picture needs a little more or less.
        let mut room = match last.flatten() {
            Some(Needs { most, .. }) => most + most / 4 + tiles,
            None => 4 * (corners.triangles() + tiles),
        };
        // Where the CPU had to draw the last time, the shader that draws waits until one knows, and so it does where so many
        // parts could be too many steps for the device.
        let mut may_be_too_much = last == Some(None);
        loop {
            let sheet = drawing
                .sheet_beside(room.min(MOST_ENTRIES))
                .ok_or(Refusal::TooLarge)?;
            let has_room_for = sheet.entries;
            may_be_too_much |= !drawing.has_steps_for(has_room_for);
            let made = corners::made(&self.card, &sheet, corners)?;
            let painted = |gpu: &mut Gpu, asks: bool| {
                let there = made.of(&gpu.card, &sheet);
                gpu.painted(drawing, known, (sheet.clone(), Some(there)), asks)
            };
            // What it needed the last time is known, and so much is not too much.
            let waits = may_wait && !may_be_too_much && last.flatten().is_some();
            if let (true, Some(Needs { last, .. })) = (waits, last.flatten()) {
                let about = About::Listed(known.shader.clone(), sort, has_room_for);
                self.card
                    .doubts()
                    .wait(made.said().map_err(refused)?, about);
                let texels = painted(self, false)?;
                drawing.makes(last);
                return Ok(texels);
            }
            let mut texels = None;
            if may_be_too_much {
                self.card.begins_with_all();
                let waited = self.card.ask(|| self.card.answer(&[], |_| ()));
                waited.map_err(refused)?;
            } else {
                texels = Some(painted(self, true));
            }
            let Some(said) = made.says() else {
                // Then why there is no picture says the reason.
                return Err(texels.and_then(Result::err).unwrap_or(Refusal::TooLarge));
            };
            let has_room = said.needs <= has_room_for;
            let is_too_much =
                said.needs > MOST_ENTRIES || has_room && !drawing.has_steps_for(said.entries);
            let is_done = !said.is_lost && !is_too_much;
            let needs = is_done.then_some(said.needs);
            self.card.doubts().needs(sort, needs);
            if !is_done || !has_room {
                self.card.doubts().asks_on(&known.shader);
            }
            if !is_done {
                return Err(match said.is_lost {
                    true => Refusal::NotFinite,
                    false => Refusal::TooLarge,
                });
            }
            if has_room {
                let texels = texels.unwrap_or_else(|| painted(self, true));
                drawing.makes(said.entries);
                return texels;
            }
            (room, may_be_too_much) = (said.needs, false);
        }
    }

    /// The parts of all fields after these shapes, and the depths, which stay there. What the device has made of the shapes comes
    /// behind the words of the sheet. Whether the shader says that the CPU has to draw it asks now, or that is heard once the CPU
    /// waits anyway.
    fn painted(
        &mut self,
        drawing: &Drawing<'_>,
        known: &Known,
        (mut sheet, made): (Sheet, Option<OnTheCard>),
        asks: bool,
    ) -> Result<Vec<Computed>, Refusal> {
        let [width, height] = drawing.sides.map(|side| side as usize);
        let lanes = width * height;
        let made = made.map(|made| -> Arc<dyn There> { Arc::new(made) });
        let mut laid = Laid::default();
        let mut end = sheet.words.len();
        laid.rasters
            .extend(made.iter().map(|made| (Put::One(Slice::There(made)), end)));
        end += sheet.made;
        // The parts of the target that do not stand in the sheet, and all of the last picture where some tiles keep it. For one
        // that stands there nothing lies here.
        let parts = drawing
            .fields
            .iter()
            .map(|field| field.parts())
            .sum::<usize>()
            + usize::from(drawing.has_depths());
        let table = sheet.words[HOLDS_BEFORE] as usize;
        let mut lies = drawing.before.iter().copied();
        let mut target = Vec::new();
        for part in 0..parts {
            let is_alike = sheet.words[table + 2 * part + 1] == 0;
            target.push(match is_alike {
                true => Slice::Float(&[]),
                false => lies.next().expect("it lies somewhere"),
            });
        }
        let mut before: Vec<Slice<'_>> = target.into_iter().chain(lies).collect();
        let mut colors = Vec::new();
        for first in (0..before.len()).step_by(parts) {
            let mut part = first;
            for field in &drawing.fields {
                if *field == Mixes::AsAColor {
                    colors.push([0, 1, 2, 3].map(|channel| part + channel));
                }
                part += field.parts();
            }
        }
        let pairs = Pairs::of(colors);
        let brought = self.card.brought(&before, &pairs)?;
        for (place, texels) in &brought {
            before[*place] = slice_of(texels);
        }
        let (target, last) = before.split_at(parts);
        for (first, texels) in [(0, target), (parts, last)] {
            // The colours of the last picture are at the same places among its parts.
            let begins = laid.put(texels, &pairs, &mut end);
            for (part, (begins, of)) in begins.into_iter().zip(texels).enumerate() {
                if !of.is_empty() {
                    let begins = u32::try_from(begins).map_err(|_| Refusal::TooLarge)?;
                    sheet.words[table + 2 * (first + part)] = begins;
                }
            }
        }
        // Behind them lies what the kernel takes from outside: its values, the table of its rasters and these.
        let outside = drawing.fragment.map(|of| of.outside);
        let (values, rasters) = outside.map_or(Default::default(), |of| (of.values, of.rasters));
        let texels: Vec<Slice<'_>> = rasters.iter().map(|raster| raster.texels).collect();
        let brought = self.card.brought(&texels, &known.own.pairs)?;
        let mut rasters = rasters.to_vec();
        for (place, texels) in &brought {
            rasters[*place].texels = slice_of(texels);
        }
        let mut table: Vec<u32> = values.iter().map(|value| value.bits()).collect();
        let places = [end, end + table.len()];
        for (word, place) in sheet.words[FOR_THE_DEVICE..].iter_mut().zip(places) {
            *word = u32::try_from(place).map_err(|_| Refusal::TooLarge)?;
        }
        let others = laid_out(&rasters, &known.own, end, &mut table)?;
        let table: Vec<i32> = table.into_iter().map(u32::cast_signed).collect();
        laid.rasters.push((Put::One(Slice::Int(&table)), end));
        laid.rasters.extend(others.rasters);
        laid.own.extend(others.own);
        let passed = self.card.run(Pass {
            shader: known.shader.clone(),
            given: &sheet.words,
            rasters: &laid.rasters,
            own: &laid.own,
            groups: sheet.tiles,
            lanes,
            results: &known.gives,
            together: 1,
            asks,
            stay: true,
        });
        let (results, said) = passed.map_err(refused)?;
        match said.first() {
            None => {
                let results = results.there();
                let first = results.first().expect("a picture has a part");
                let said = first.result.said().map_err(refused)?;
                let about = About::Drawn(known.shader.clone());
                self.card.doubts().wait(Arc::clone(said), about);
                Ok(Results::There(results).computed())
            }
            Some(0) => Ok(results.computed()),
            Some(_) => {
                self.card.doubts().asks_on(&known.shader);
                Err(Refusal::NotFinite)
            }
        }
    }
}

/// These texels as a kernel reads them.
pub(crate) fn slice(texels: &Texels) -> Slice<'_> {
    match texels {
        Texels::Int(texels) => Slice::Int(texels),
        Texels::Float(texels) => Slice::Float(texels),
        Texels::Bool(texels) => Slice::Bool(texels),
        Texels::Vector(_) | Texels::Others(_) => {
            unreachable!("a device gives numbers and bits alone")
        }
    }
}

impl Device for Gpu {
    /// Every texel is a lane of the kernel.
    fn texels(
        &mut self,
        kernel: &kernel::Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let Kept { texels, needed } = self.raster(kernel, sides, outside, false)?;
        let texels = texels.into_iter().map(|of| match of {
            Computed::Here(texels) => texels,
            Computed::There(_) => unreachable!("they were not to stay there"),
        });
        Ok(Given {
            texels: texels.collect(),
            needed,
        })
    }

    fn keep(
        &mut self,
        kernel: &kernel::Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.raster(kernel, sides, outside, true)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.drawn(drawing)
    }

    fn takes_channels(&self) -> bool {
        true
    }

    fn draws(&self) -> bool {
        self.card.doubts().draws()
    }

    fn begins_a_tick(&mut self, can_begin_again: bool) {
        self.card.doubts().begin(can_begin_again);
    }

    fn was_wrong(&mut self) -> bool {
        if self.card.doubts().are_open() {
            // Where it is gone, whoever asked before has heard that.
            let _ = self.card.catch_up();
        }
        self.card.doubts().was_wrong()
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.card.doubts().end_a_tick();
        self.known.end_a_tick();
        self.joints.end_a_tick();
        self.compiles();
        self.card.end_a_tick()
    }

    fn times(&mut self, number: Option<u64>) {
        self.card.times(number);
    }

    fn timed(&mut self) -> Vec<Timed> {
        self.card.timed()
    }

    fn tells_time(&self) -> bool {
        self.card.tells_time()
    }

    fn meter(&self) -> Meter {
        self.card.meter()
    }
}

fn adapters() -> Vec<wgpu::Adapter> {
    let instance = wgpu::Instance::default();
    wait(instance.enumerate_adapters(wgpu::Backends::PRIMARY))
}

/// What the first of these GPUs gives that gives something: a graphics card is tried before the graphics of the
/// processor, and one made of software last. It tells of each that it passes over, by its name and the reason; the
/// backend stands with the name, as one card can be there for each.
pub fn first<T>(
    gpus: Vec<wgpu::Adapter>,
    mut on: impl FnMut(&wgpu::Adapter) -> Result<T, String>,
    mut passed_over: impl FnMut(&str),
) -> Option<T> {
    let gpus = best_first(gpus, |gpu| gpu.get_info().device_type);
    gpus.iter().find_map(|gpu| match on(gpu) {
        Ok(of) => Some(of),
        Err(reason) => {
            let wgpu::AdapterInfo { name, backend, .. } = gpu.get_info();
            passed_over(&format!("{name} ({backend}): {reason}"));
            None
        }
    })
}

/// The GPUs in the order in which [`first`] tries them.
fn best_first<T>(mut gpus: Vec<T>, kind: impl Fn(&T) -> wgpu::DeviceType) -> Vec<T> {
    gpus.sort_by_key(|gpu| match kind(gpu) {
        wgpu::DeviceType::DiscreteGpu => 0,
        wgpu::DeviceType::IntegratedGpu => 1,
        wgpu::DeviceType::VirtualGpu => 2,
        wgpu::DeviceType::Other => 3,
        wgpu::DeviceType::Cpu => 4,
    });
    gpus
}

/// The value of a future, waited for on this thread.
pub fn wait<F: Future>(future: F) -> F::Output {
    struct Unpark(Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Arc::new(Unpark(thread::current())).into();
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        thread::park();
    }
}

#[test]
fn software_is_tried_last() {
    use wgpu::DeviceType::{Cpu, DiscreteGpu, IntegratedGpu, Other, VirtualGpu};
    let kinds = vec![Cpu, Other, VirtualGpu, IntegratedGpu, DiscreteGpu];
    let kinds = best_first(kinds, |&kind| kind);
    assert_eq!((kinds[0], kinds[4]), (DiscreteGpu, Cpu));
}

/// A GPU that gives nothing is told and passed over, and after one that gives something none is tried.
#[test]
fn the_next_gpu_takes_the_place_of_one_that_gives_nothing() {
    let gpu = adapters()
        .pop()
        .expect("this computer has a GPU, if only one made of software");
    let gpus = vec![gpu.clone(), gpu.clone(), gpu.clone()];
    let (mut tried, mut passed_over) = (0, Vec::new());
    let on = |_: &wgpu::Adapter| {
        tried += 1;
        match tried {
            2 => Ok(tried),
            _ => Err("no".to_string()),
        }
    };
    let given = first(gpus, on, |of| passed_over.push(of.to_string()));
    let told = format!("{} ({}): no", gpu.get_info().name, gpu.get_info().backend);
    assert_eq!((given, tried, passed_over), (Some(2), 2, vec![told]));
    let none = |_: &wgpu::Adapter| Err::<(), _>("no".to_string());
    assert_eq!(first(vec![gpu], none, |_| {}), None);
}

/// GPU-09: where the card has no more memory for the rasters that a program keeps, it stops with a reason.
/// After that a smaller program computes on the same card, or stops too: where wgpu found no memory for its
/// own copy of what it writes, it gives the device up.
#[test]
fn a_program_that_finds_no_memory_stops() {
    use fugator::{Outcome, Program, Recording, Size, run, run_on};
    let on_a_part_of_its_memory = |percent| {
        let mut of = wgpu::InstanceDescriptor::new_without_display_handle();
        of.memory_budget_thresholds.for_resource_creation = Some(percent);
        let adapters = wgpu::Instance::new(of).enumerate_adapters(wgpu::Backends::PRIMARY);
        wait(adapters).iter().map(Gpu::on).collect::<Vec<_>>()
    };
    // Each tick keeps one raster more, of 16 MiB. With a loop none is a light one that would wait ([`light`]).
    let kept = (1..64).map(|k| format!("a{k} (prev a{} r)", k - 1));
    let kept: Vec<String> = kept.collect();
    let large = format!(
        "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (fold t (range 2) (fn [s i] (+ s p.px.x))))) a0 r {}] (size-of a63))",
        kept.join(" ")
    );
    let small =
        "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (+ p.px.x t)))] (+ (prev r r) r))";
    let small = Program {
        size: Size::Of(5, 3),
        ..Program::new(small)
    };
    let three = Recording::ticks(3);
    let computed = run(&small, &three);
    for (at, without) in on_a_part_of_its_memory(0).into_iter().enumerate() {
        if let Ok(gpu) = without {
            println!("{} does not say how much memory it has", gpu.name());
            continue;
        }
        let program = Program {
            size: Size::Of(2048, 2048),
            ..Program::new(&large)
        };
        // Where a driver shares the memory of the computer, another program can take it meanwhile, and the smaller
        // one then loses a card that was whole. So once does not count, if a later one computes. A card that says
        // itself that it is lost tells nothing of that.
        let mut broken = 0;
        for _ in 0..8 {
            // The least part on which the smaller one computes: a driver takes memory in large pieces, so one
            // that is enough to open the card can be too little for any program.
            let mut parts = (1..=100).map(|percent| on_a_part_of_its_memory(percent).remove(at));
            let mut gpu = parts
                .find_map(|gpu| {
                    let mut gpu = gpu.ok()?;
                    (run_on(&small, &three, &mut gpu) == computed).then_some(gpu)
                })
                .expect("all of its memory is enough");
            match run_on(&program, &Recording::ticks(64), &mut gpu) {
                Outcome::Stop { reason, .. } => assert_eq!(reason, "lost GPU"),
                other => panic!("{}: {other:?}", gpu.name()),
            }
            let was_lost = gpu.card.ask(|| Ok(())).is_err();
            match run_on(&small, &three, &mut gpu) {
                Outcome::Stop { reason, .. } => {
                    assert_eq!(reason, "lost GPU");
                    broken += usize::from(!was_lost);
                }
                after => {
                    assert_eq!(after, computed, "{}", gpu.name());
                    broken = 0;
                }
            }
            assert!(broken < 2, "{} is left broken", gpu.name());
            if broken == 0 {
                break;
            }
        }
        assert_eq!(broken, 0, "after it no card computes");
    }
}

/// A GPU that does this with what each kernel gives.
#[cfg(test)]
pub(crate) struct Then<D, F>(pub(crate) D, pub(crate) F);

#[cfg(test)]
impl<D: Device, F: FnMut(&mut D, Kept) -> Option<Kept> + Send> Device for Then<D, F> {
    fn texels(
        &mut self,
        kernel: &kernel::Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.0.texels(kernel, sides, outside)
    }

    /// What it does not give back is computed anew.
    fn keep(
        &mut self,
        kernel: &kernel::Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        let kept = self.0.keep(kernel, sides, outside)?;
        match self.1(&mut self.0, kept) {
            Some(kept) => Ok(kept),
            None => self.0.keep(kernel, sides, outside),
        }
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.0.end_a_tick()
    }
}

/// Runs a program on 5 by 3 texels for so many ticks, as the CPU runs it too.
#[cfg(test)]
pub(crate) fn ticks(
    count: usize,
    body: &str,
    device: &mut (dyn Device + 'static),
) -> [fugator::Outcome; 2] {
    use fugator::{Program, Recording, Size, run, run_on};
    let program = Program {
        size: Size::Of(5, 3),
        ..Program::new(body)
    };
    let ticks = Recording::ticks(count);
    [run_on(&program, &ticks, device), run(&program, &ticks)]
}

/// In each tick two kernels whose texels stay there: they divide by 0, then by 1 and 2. With a loop the first one is computed
/// at once ([`light`]).
#[cfg(test)]
const DIVIDES: &str = "(let [t (+ (prev t 0) 1)
                             r (generate (rel 1.0) (fn [p] (/ (float (fold 1 (range 2) (fn [s i] (+ s p.px.x)))) (- (float t) 1.0))))]
                         (+ (prev r r) r))";

/// Where memory runs out, the work that waits goes. Whoever asks for what it was to give hears that, and what comes after
/// it is computed.
#[test]
fn work_that_finds_no_memory_gives_nothing() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    for gpu in Gpu::all() {
        let kernels = Arc::new(AtomicUsize::new(0));
        let asked = Arc::clone(&kernels);
        let forgets = move |gpu: &mut Gpu, kept: Kept| {
            // The second one reads what the first one gives.
            if asked.fetch_add(1, Ordering::Relaxed) % 2 == 1 {
                return Some(kept);
            }
            finds_no_memory(gpu);
            for of in &kept.texels {
                assert_eq!(there(of).beyond(), kernel::Beyond::Never);
                assert!(there(of).read().is_err());
            }
            None
        };
        let [given, expected] = ticks(3, DIVIDES, &mut Then(gpu.unwrap(), forgets));
        assert_eq!((given, kernels.load(Ordering::Relaxed)), (expected, 6));
    }
}

#[cfg(test)]
pub(crate) fn finds_no_memory(gpu: &Gpu) {
    let no_memory = || Err::<(), _>(Error::Lost("no memory".to_string()));
    assert!(gpu.card.ask(no_memory).is_err());
}

#[cfg(test)]
fn there(texels: &Computed) -> &Arc<dyn kernel::There> {
    match texels {
        Computed::There(there) => there,
        Computed::Here(_) => panic!("they did not stay there"),
    }
}

/// Nor does a tick go on where only what a pass says is asked for.
#[test]
fn a_tick_stops_that_finds_no_memory() {
    let program = "(let [r (generate (rel 1.0) (fn [p] (fold p.uv.x (range 2) (fn [s i] (* 0.5 s))))) s (+ (prev s r) r)] (size-of s))";
    for gpu in Gpu::all() {
        let forgets = |gpu: &mut Gpu, kept: Kept| {
            finds_no_memory(gpu);
            Some(kept)
        };
        let [given, _] = ticks(1, program, &mut Then(gpu.unwrap(), forgets));
        let stops = matches!(&given, fugator::Outcome::Stop { reason, .. } if reason == "lost GPU");
        assert!(stops, "{given:?}");
    }
}

/// What a pass says of its texels is nothing that one before it has said in the same buffer, and it is heard also where the
/// work has gone to the device already.
#[test]
fn each_pass_speaks_for_itself() {
    use std::sync::Mutex;

    use fugator::kernel::Beyond;
    for gpu in Gpu::all() {
        let said = Arc::new(Mutex::new(Vec::new()));
        let hears = Arc::clone(&said);
        let listens = move |gpu: &mut Gpu, kept: Kept| {
            let mut heard = hears.lock().unwrap();
            if heard.len() % 2 == 1 {
                gpu.card.hand_over();
            }
            heard.extend(kept.texels.iter().map(|of| there(of).beyond()));
            Some(kept)
        };
        let [given, expected] = ticks(3, DIVIDES, &mut Then(gpu.unwrap(), listens));
        assert_eq!(given, expected);
        let said = said.lock().unwrap();
        let (first, others) = said.split_at(2);
        assert_eq!(first, [Beyond::Some; 2]);
        assert_eq!(others, [Beyond::Nothing; 4]);
    }
}

/// Each pass that waits holds buffers. So they go to the device in parts where they are many, and once in a while the CPU
/// hears what they say. Each step of this one takes two passes.
#[test]
fn many_passes_do_not_wait_together() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let program = "(let [r (generate (rel 1.0) (fn [p] p.uv.x))]
                     (sum (fold r (range 2100) (fn [a i] (+ (* a 0.5) (float i))))))";
    for gpu in Gpu::all() {
        let most = Arc::new(AtomicUsize::new(0));
        let sees = Arc::clone(&most);
        let looks = move |gpu: &mut Gpu, kept: Kept| {
            sees.fetch_max(gpu.card.unheard(), Ordering::Relaxed);
            Some(kept)
        };
        let mut gpu = Then(gpu.unwrap(), looks);
        let before = gpu.0.handed_over();
        let [given, expected] = ticks(1, program, &mut gpu);
        assert_eq!(given, expected);
        let handed_over = gpu.0.handed_over() - before;
        assert!((16..20).contains(&handed_over), "{handed_over} times");
        let most = most.load(Ordering::Relaxed);
        assert!((4000..4100).contains(&most), "{most} are unheard");
    }
}

/// A light pass that waits has all that it reads. That does not become much, neither where a cell keeps for long what the pass
/// gives nor where each round of a loop has a raster of its own: a device that computes each pass at once needs not much less.
#[test]
fn what_waits_keeps_little() {
    use std::sync::atomic::{AtomicU64, Ordering};

    use fugator::{Program, Recording, Size, run, run_on};
    const OF_ONE: u64 = 4 * 64 * 64;
    let begins =
        "(defop heavy [(x Float)] -> Float (fold x (range 2) (fn [s i] (- (* 0.75 s) 0.5))))
                  (let [t (+ (prev t 0) 1) h (float t)";
    let layer = |k| format!("n{k} (generate (rel 1.0) (fn [p] (heavy (+ h (* {k}.0 p.uv.x)))))");
    let layers: Vec<String> = (0..6).map(layer).collect();
    let programs = [
        // Where a mask is as it was some ticks ago, which a pass takes in that reads it.
        format!(
            "{begins} {} mask (> (+ n0 n1 n2 n3 n4 n5) 3.0) late (delay mask 0.2)] (select (= mask late) n0 n1))",
            layers.join(" ")
        ),
        format!(
            "{begins} begins (generate (rel 1.0) (fn [p] (heavy (+ h p.uv.y))))]
               (fold begins (range 30) (fn [a i] (+ (* 0.5 a) (generate (rel 1.0) (fn [p] (heavy (+ h (float i) p.uv.x))))))))"
        ),
    ];
    for (at, text) in
        (0..Gpu::all().len()).flat_map(|at| programs.iter().map(move |text| (at, text)))
    {
        let program = Program {
            size: Size::Of(64, 64),
            ..Program::new(text)
        };
        let recording = Recording::ticks(20);
        let expected = run(&program, &recording);
        // At once, then with room for two rasters beside those that others have, too.
        let holds = [None, Some(2 * OF_ONE)].map(|most| {
            let gpu = Gpu::all().remove(at).unwrap().that_waits();
            gpu.card.may_keep(most.unwrap_or(0));
            let holds = Arc::new(AtomicU64::new(0));
            let sees = Arc::clone(&holds);
            let looks = move |gpu: &mut Gpu, kept: Kept| {
                if most.is_none() {
                    kept.texels.iter().for_each(|of| _ = there(of).beyond());
                }
                sees.fetch_max(gpu.card.holds(), Ordering::Relaxed);
                Some(kept)
            };
            let given = run_on(&program, &recording, &mut Then(gpu, looks));
            assert_eq!(given, expected, "{text}");
            holds.load(Ordering::Relaxed)
        });
        assert!(holds[1] < holds[0] + 4 * OF_ONE, "{holds:?}, {text}");
    }
}

/// Where names have all that light passes read, nothing is won when these are computed: then they wait however much that is.
#[test]
fn what_others_have_too_does_not_count() {
    let program = "(let [t (+ (prev t 0) 1) h (float t)
                         r (generate (rel 1.0) (fn [p] (fold h (range 2) (fn [s i] (+ s p.uv.x)))))
                         c (generate (rel 1.0) (fn [p] (rgba (fold h (range 2) (fn [s i] (+ s p.uv.x))) p.uv.y 0.5 1.0)))]
                     (+ (* 0.5 r c) (* 0.25 (- c r)) (* 0.5 (+ c (* 0.1 c)))))";
    for at in 0..Gpu::all().len() {
        let passes = [0, u64::MAX].map(|most| {
            let mut gpu = Gpu::all().remove(at).unwrap().that_waits();
            gpu.card.may_keep(most);
            let begun = gpu.passes();
            let [given, expected] = ticks(1, program, &mut gpu);
            assert_eq!(given, expected);
            gpu.passes() - begun
        });
        assert_eq!(passes[0], passes[1]);
    }
}

/// A shader that would save a pass and with which the compiler breaks down is compiled once, and the others in spite of it.
#[test]
fn what_does_not_compile_is_left_alone() {
    let ends = |gpu: &mut Gpu| {
        gpu.end_a_tick().unwrap();
        while gpu.compiling.as_ref().is_some_and(|of| !of.is_done()) {
            thread::yield_now();
        }
    };
    let shader = |text: &str| Shader::new(text.to_string(), 0);
    let (none, one) = (
        shader("no shader"),
        shader("@compute @workgroup_size(1) fn compute() {}"),
    );
    for gpu in Gpu::all() {
        let mut gpu = gpu.unwrap();
        for _ in 0..2 {
            assert!([&none, &one].iter().all(|of| !gpu.card.is_ready(of, true)));
            ends(&mut gpu);
        }
        assert!(gpu.card.is_ready(&one, true) && !gpu.card.is_ready(&none, true));
        assert_eq!(gpu.card.asked(), []);
    }
}

/// A pass that would give more than a buffer takes is refused at once, also where it is a light one that could wait.
#[test]
fn a_light_pass_that_is_too_large_is_refused() {
    /// Asks for each raster also with these sides.
    struct Larger([u32; 2], Gpu);
    impl Device for Larger {
        fn texels(
            &mut self,
            kernel: &kernel::Kernel,
            sides: &[u32],
            outside: Outside<'_>,
        ) -> Result<Given, Refusal> {
            self.1.texels(kernel, sides, outside)
        }

        fn keep(
            &mut self,
            kernel: &kernel::Kernel,
            sides: &[u32],
            outside: Outside<'_>,
        ) -> Result<Kept, Refusal> {
            let larger = self.1.keep(kernel, &self.0, outside);
            assert_eq!(larger.err(), Some(Refusal::TooLarge));
            self.1.keep(kernel, sides, outside)
        }
    }
    // Two words for a texel.
    let program = "(size-of (generate (rel 1.0) (fn [p] (rgba p.uv.x p.uv.y 0.5 1.0))))";
    for gpu in Gpu::all() {
        let gpu = gpu.unwrap();
        let limits = gpu.card.device.limits();
        let most = limits
            .max_storage_buffer_binding_size
            .min(limits.max_buffer_size);
        let down = most / 4 / u64::from(LARGEST_SIDE);
        let Some(down) = u32::try_from(down)
            .ok()
            .filter(|&down| down <= LARGEST_SIDE)
        else {
            println!("{} takes as much as a raster has", gpu.name());
            continue;
        };
        let [given, expected] = ticks(1, program, &mut Larger([LARGEST_SIDE, down], gpu));
        assert_eq!(given, expected);
    }
}
