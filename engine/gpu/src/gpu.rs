//! A device that wgpu finds, and kernels run on it.

use std::any::Any;
use std::collections::HashMap;
use std::panic::resume_unwind;
use std::pin::pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake};
use std::thread::{self, JoinHandle, Thread};

use fugator::Texels;
use fugator::drawing::{Drawing, FOR_THE_DEVICE};
use fugator::kernel::{
    self, Channel, Computed, Device, Given, Kept, Outside, Raster, Refusal, Slice, There,
};
use wgpu::BufferUsages;

use crate::came;
use crate::card::{Card, Lent, OnTheCard, Travelled, lanes_of, texels_of};
use crate::kernel::{Kernel, bits};
use crate::lanes::{Kind, Lanes};
use crate::wgsl::{self, IN_THE_TABLE, LARGEST_SIDE, WORKGROUP};

/// How many shaders are kept, so that a kernel that comes again in the next tick is not compiled
/// again. At more, all are forgotten: whoever changes a program leaves many behind.
const MOST_PIPELINES: usize = 256;

/// A GPU that is ready to compute.
pub struct Gpu {
    card: Arc<Card>,
    info: wgpu::AdapterInfo,
    /// How the buffers of every kernel lie, and the shaders so far, each by its text.
    layout: wgpu::BindGroupLayout,
    pipelines: HashMap<String, wgpu::ComputePipeline>,
    /// The one that a thread compiles for a drawing, beside the work.
    begun: Option<Begun>,
    /// Whether a drawing waits for its shader.
    waits: bool,
    /// What makes words of a channel of a picture that came from outside, once there was one.
    unpacks: Option<wgpu::ComputePipeline>,
}

/// A shader that a thread compiles.
struct Begun {
    shader: String,
    thread: JoinHandle<Result<wgpu::ComputePipeline, Error>>,
}

/// A driver that still compiles while the program ends can break down.
impl Drop for Gpu {
    fn drop(&mut self) {
        if let Some(begun) = self.begun.take() {
            let _ = begun.thread.join();
        }
    }
}

/// What one pass computes.
struct Pass<'a> {
    shader: String,
    /// The first words that the shader is given, of which the first two are 0.
    given: &'a [u32],
    /// The rasters among the words behind them, each with the first word where it goes.
    rasters: &'a [(Slice<'a>, usize)],
    /// How many workgroups compute it.
    groups: usize,
    lanes: usize,
    /// The types of the words that it gives for each lane: the first of all lanes come first.
    results: &'a [Kind],
    /// How many words it says for all lanes together, which it finds as 0.
    together: usize,
    /// Whether the results stay on the device.
    stay: bool,
}

/// Why the GPU did not compute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The adapter gives no device, for the reason it names.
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
        let (device, queue) = wait(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|reason| Error::NoDevice(reason.to_string()))?;
        let buffer = |binding, read_only| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kernel"),
            entries: &[buffer(0, true), buffer(1, false), buffer(2, false)],
        });
        Ok(Gpu {
            card: Card::new(device, queue),
            info: adapter.get_info(),
            layout,
            pipelines: HashMap::new(),
            begun: None,
            waits: false,
            unpacks: None,
        })
    }

    /// The same GPU, but it draws also while its shader is not compiled yet, in place of leaving that to the CPU: for one who
    /// asks what the GPU gives.
    pub fn that_waits(mut self) -> Gpu {
        self.waits = true;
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
    /// What comes out where a `Float` leaves the finite numbers, WGSL does not say.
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
        if self.is_too_large(4 * lanes as u64 * inputs.len() as u64) {
            return Err(Error::TooLarge);
        }
        let given = inputs.iter().flat_map(Lanes::bits);
        let given: Vec<u32> = [0, 0].into_iter().chain(given).collect();
        let (results, _) = self.run(Pass {
            shader: wgsl::shader(kernel, 0),
            given: &given,
            rasters: &[],
            groups: lanes.div_ceil(WORKGROUP),
            lanes,
            results: &[kind],
            together: 1,
            stay: false,
        })?;
        match results {
            Results::Here(mut results) => Ok(results.remove(0)),
            Results::There(_) => unreachable!("they were not to stay there"),
        }
    }

    fn is_too_large(&self, bytes: u64) -> bool {
        let limits = self.card.device.limits();
        bytes > limits.max_storage_buffer_binding_size || bytes > limits.max_buffer_size
    }

    fn run(&mut self, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        let card = Arc::clone(&self.card);
        card.ask(|| self.pass(pass))
    }

    /// The results of a pass, and what it says for all lanes together.
    fn pass(&mut self, pass: Pass<'_>) -> Result<(Results, Vec<u32>), Error> {
        let Pass { lanes, results, .. } = pass;
        let device = &self.card.device;
        let ends = pass.rasters.iter().map(|(of, first)| first + of.len());
        let given = 4 * ends.fold(pass.given.len(), usize::max) as u64;
        let bytes = 4 * (lanes as u64).saturating_mul(results.len() as u64);
        let more = 4 * (pass.together as u64 + 1);
        let too_large = [given, bytes].map(|bytes| self.is_too_large(bytes));
        let read_back = bytes.saturating_add(more) > device.limits().max_buffer_size;
        let groups =
            groups(device, pass.groups).filter(|_| !read_back && !too_large.contains(&true));
        let (across, down) = groups.ok_or(Error::TooLarge)?;
        let mut work = device.create_command_encoder(&Default::default());
        let to_read = BufferUsages::STORAGE | BufferUsages::COPY_DST;
        let there = self.card.lend(to_read, given)?;
        self.card.write_words(&there, pass.given);
        for &(of, first) in pass.rasters {
            let Slice::There(of) = of else {
                self.card.write(&there, first, of);
                continue;
            };
            let of = of.as_any().downcast_ref::<OnTheCard>();
            let of = of.expect("others were read before");
            let (from, to) = (4 * of.first as u64, 4 * first as u64);
            work.copy_buffer_to_buffer(&of.result, from, &there, to, 4 * of.len as u64);
        }
        let computed = BufferUsages::STORAGE | BufferUsages::COPY_SRC;
        let result = self.card.lend(computed, bytes)?;
        let said = self.card.lend(computed | BufferUsages::COPY_DST, more)?;
        self.card.write_words(&said, &vec![0; pass.together]);
        // The shader counts its lanes by how much it gets.
        let sizes = [given, bytes, more - 4];
        let entries = [&there, &result, &said];
        let entries = [0, 1, 2].map(|k| wgpu::BindGroupEntry {
            binding: k as u32,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: entries[k],
                offset: 0,
                size: wgpu::BufferSize::new(sizes[k]),
            }),
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kernel"),
            layout: &self.layout,
            entries: &entries,
        });
        if !self.pipelines.contains_key(&pass.shader) {
            let pipeline = compiled(device, &self.layout, &pass.shader);
            self.has_compiled(pass.shader.clone(), pipeline);
        }
        let pipeline = &self.pipelines[&pass.shader];
        {
            let mut pass = work.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(across, down, 1);
        }
        let of_all =
            |words: &[[u8; 4]]| words.iter().map(|&word| u32::from_le_bytes(word)).collect();
        if pass.stay {
            let said = self
                .card
                .answer(work, &[(&said, 0, pass.together)], of_all)?;
            let result = Rc::new(result);
            let results = results.iter().enumerate().map(|(k, &kind)| OnTheCard {
                result: Rc::clone(&result),
                first: k * lanes,
                len: lanes,
                kind,
            });
            return Ok((Results::There(results.collect()), said));
        }
        let words = lanes * results.len();
        let from = [(&*result, 0, words), (&*said, 0, pass.together)];
        self.card.answer(work, &from, |all| {
            let (words, said) = all.split_at(words);
            let results = results.iter().zip(words.chunks(lanes));
            let results = results.map(|(&kind, words)| lanes_of(kind, words));
            (Results::Here(results.collect()), of_all(said))
        })
    }

    /// Computes with other shaders in the place of those that it has compiled.
    #[cfg(test)]
    pub(crate) fn takes_instead(&mut self, other: impl Fn(&str) -> String) {
        for (shader, pipeline) in &mut self.pipelines {
            *pipeline = compiled(&self.card.device, &self.layout, &other(shader));
        }
    }

    /// The words that a shader gives for so many lanes, each a `Float`.
    #[cfg(test)]
    pub(crate) fn numbers(&mut self, shader: String, given: &[u32], lanes: usize) -> Vec<f32> {
        let passed = self.run(Pass {
            shader,
            given,
            rasters: &[],
            groups: lanes.div_ceil(WORKGROUP),
            lanes,
            results: &[Kind::Float],
            together: 1,
            stay: false,
        });
        let (results, _) = passed.expect("the GPU computes them");
        match &results.computed()[..] {
            [Computed::Here(Texels::Float(numbers))] => numbers.clone(),
            _ => unreachable!("they do not stay there"),
        }
    }

    fn has_compiled(&mut self, shader: String, pipeline: wgpu::ComputePipeline) {
        if self.pipelines.len() >= MOST_PIPELINES {
            self.pipelines.clear();
        }
        self.pipelines.insert(shader, pipeline);
    }

    /// Whether the shader of a drawing may run now. If it is not compiled, a thread begins with it, once it has none before
    /// it: the compiler of Direct3D 12 can take seconds, in which no tick may stand still. One that the CPU cannot draw
    /// meanwhile is waited for.
    fn has_ready(&mut self, shader: &str, is_light: impl FnOnce() -> bool) -> Result<bool, Error> {
        let is_there = self.pipelines.contains_key(shader);
        let must = self.waits || !is_there && !is_light();
        // Nobody compiles the same twice.
        let is_done =
            |begun: &mut Begun| begun.thread.is_finished() || must && begun.shader == shader;
        if let Some(begun) = self.begun.take_if(is_done) {
            let pipeline = begun
                .thread
                .join()
                .unwrap_or_else(|fault| resume_unwind(fault))?;
            self.has_compiled(begun.shader, pipeline);
        }
        if must || self.pipelines.contains_key(shader) {
            return Ok(true);
        }
        if self.begun.is_none() {
            let (card, layout) = (Arc::clone(&self.card), self.layout.clone());
            let shader = shader.to_string();
            let text = shader.clone();
            let work = move || card.ask(|| Ok(compiled(&card.device, &layout, &text)));
            let thread = thread::Builder::new().spawn(work);
            // Without a thread it is compiled where it is needed.
            let Ok(thread) = thread else {
                return Ok(true);
            };
            self.begun = Some(Begun { shader, thread });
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
        // A word for each lane, where a buffer counts its bytes with 32 bits; all rasters from outside
        // lie in one buffer, one that is there twice only once.
        let lanes = usize::try_from(lanes).map_err(|_| Refusal::TooLarge)?;
        let (_, words) = one_after_another(outside.rasters);
        if self.is_too_large((lanes.max(words) as u64).saturating_mul(4)) {
            return Err(Refusal::TooLarge);
        }
        let of = Kernel::of_a_raster(kernel, outside);
        let mut given = vec![0, 0];
        given.extend(of_three(sides));
        given.extend(outside.values.iter().map(|&value| bits(value)));
        let mut rasters = laid_out(outside.rasters, 0, &mut given)?;
        let brought = self.brought(&rasters)?;
        for (place, texels) in &brought {
            rasters[*place].0 = slice_of(texels);
        }
        let shader = wgsl::shader(&of, outside.values.len());
        let results = of.results().into_iter().map(|(_, kind)| kind);
        let passed = self.run(Pass {
            shader,
            given: &given,
            rasters: &rasters,
            groups: lanes.div_ceil(WORKGROUP),
            lanes,
            results: &results.collect::<Vec<_>>(),
            together: 1 + of.asks().len(),
            stay,
        });
        let (results, said) = passed.map_err(refused)?;
        let needed = said[1..].iter().map(|&said| said != 0).collect();
        if said[0] != 0 {
            return Err(Refusal::NotFinite(needed));
        }
        let texels = results.computed();
        Ok(Kept { texels, needed })
    }

    /// The colours of a drawing, which stay there.
    fn drawn(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        let [width, height] = drawing.sides.map(|side| side as usize);
        let lanes = width.checked_mul(height).ok_or(Refusal::TooLarge)?;
        // Nobody lays out what has no room there.
        let kinds = drawing.fields.iter();
        let kinds = kinds.flat_map(|field| vec![field.kind(); field.parts()]);
        let depths = drawing.has_depths().then_some(Kind::Float);
        let kinds: Vec<Kind> = kinds.chain(depths).collect();
        if self.is_too_large((lanes * 4 * kinds.len()) as u64) {
            return Err(Refusal::TooLarge);
        }
        let read = drawing.fragment.iter();
        let mut read =
            read.flat_map(|of| of.outside.rasters.iter().flat_map(|raster| raster.sides));
        if read.any(|&side| side > LARGEST_SIDE) {
            return Err(Refusal::TooLarge);
        }
        let kernel = drawing.fragment.as_ref();
        let kernel = kernel.map(|of| (Kernel::of_a_fragment(of), of.takes));
        let kernel = kernel.as_ref().map(|(kernel, takes)| (kernel, *takes));
        // What has none the CPU draws also once the shader is ready, and then it counts.
        let mut sheet = drawing.sheet().ok_or(Refusal::TooLarge)?;
        let shader = wgsl::drawing(drawing, kernel);
        let is_ready = self.has_ready(&shader, || drawing.is_light());
        if !is_ready.map_err(refused)? {
            return Err(Refusal::NotYet);
        }
        let before = drawing.before.iter().enumerate();
        let before = before.map(|(part, &texels)| (texels, sheet.words.len() + part * lanes));
        let mut rasters: Vec<_> = before.collect();
        // Behind them lies what the kernel takes from outside: its values, the table of its rasters and these.
        let outside = drawing.fragment.map(|of| of.outside);
        let (table, others) = match outside {
            Some(outside) => {
                let first = sheet.words.len() + rasters.len() * lanes;
                let values = outside.values.iter().map(|&value| bits(value));
                let mut table: Vec<u32> = values.collect();
                let places = [first, first + table.len()];
                for (word, place) in sheet.words[FOR_THE_DEVICE..].iter_mut().zip(places) {
                    *word = u32::try_from(place).map_err(|_| Refusal::TooLarge)?;
                }
                let others = laid_out(outside.rasters, first, &mut table)?;
                (table, others)
            }
            None => (Vec::new(), Vec::new()),
        };
        let table: Vec<i32> = table.into_iter().map(u32::cast_signed).collect();
        rasters.push((
            Slice::Int(&table),
            sheet.words.len() + rasters.len() * lanes,
        ));
        rasters.extend(others);
        let brought = self.brought(&rasters)?;
        for (place, texels) in &brought {
            rasters[*place].0 = slice_of(texels);
        }
        let passed = self.run(Pass {
            shader,
            given: &sheet.words,
            rasters: &rasters,
            groups: sheet.tiles,
            lanes,
            results: &kinds,
            together: 1,
            stay: true,
        });
        let (results, said) = passed.map_err(refused)?;
        match said[0] {
            0 => Ok(results.computed()),
            _ => Err(Refusal::NotFinite(Vec::new())),
        }
    }

    /// The texels of those rasters that lie on another device or have come from outside, each with its place among these.
    fn brought(
        &mut self,
        rasters: &[(Slice<'_>, usize)],
    ) -> Result<Vec<(usize, Computed)>, Refusal> {
        let mut brought = Vec::new();
        for (place, (of, _)) in rasters.iter().enumerate() {
            let Slice::There(of) = of else {
                continue;
            };
            let known = of.as_any().downcast_ref::<OnTheCard>();
            if known.is_some_and(|known| known.is_on(&self.card)) {
                continue;
            }
            let texels = match of.as_any().downcast_ref::<Channel>() {
                Some(channel) => Computed::There(Rc::new(self.of_a_picture(channel)?)),
                None => Computed::Here(of.read().map_err(Refusal::Lost)?),
            };
            brought.push((place, texels));
        }
        Ok(brought)
    }

    /// A channel of a picture that came from outside, on this card. It goes there once, as it came, for all kernels that
    /// read it.
    fn of_a_picture(&mut self, channel: &Channel) -> Result<OnTheCard, Refusal> {
        let kept = channel.kept().and_then(|kept| kept.downcast::<Lent>().ok());
        let result = match kept.filter(|kept| kept.is_on(&self.card)) {
            Some(kept) => kept,
            None => {
                let card = Arc::clone(&self.card);
                let made = card.ask(|| came::unpacked(&card, &mut self.unpacks, channel.halves()));
                let made = Rc::new(made.map_err(refused)?);
                channel.keep(Rc::clone(&made) as Rc<dyn Any>);
                made
            }
        };
        Ok(OnTheCard {
            result,
            first: 0,
            len: channel.len(),
            kind: Kind::Float,
        })
    }
}

/// Why a kernel is not computed.
fn refused(error: Error) -> Refusal {
    match error {
        Error::Lost(why) => Refusal::Lost(why),
        Error::TooLarge => Refusal::TooLarge,
        Error::NoDevice(_) => unreachable!("there is one"),
    }
}

/// How many groups of lanes are computed beside each other in each of two directions, so that there are so many groups;
/// none where the device does not take as many.
pub(crate) fn groups(device: &wgpu::Device, groups: usize) -> Option<(u32, u32)> {
    let row = device.limits().max_compute_workgroups_per_dimension;
    let groups = groups as u64;
    let (across, down) = match groups <= row.into() {
        true => (groups as u32, 1),
        false => (row, groups.div_ceil(row.into())),
    };
    let down = u32::try_from(down).ok()?;
    (down <= row).then_some((across, down))
}

/// What a pass gives, for each result the values of all lanes.
enum Results {
    Here(Vec<Lanes>),
    There(Vec<OnTheCard>),
}

impl Results {
    fn computed(self) -> Vec<Computed> {
        match self {
            Results::Here(results) => {
                let results = results.into_iter().map(texels_of);
                results.map(Computed::Here).collect()
            }
            Results::There(results) => {
                let results = results.into_iter();
                results.map(|of| Computed::There(Rc::new(of))).collect()
            }
        }
    }
}

/// What was brought here, as a pass reads it.
fn slice_of(texels: &Computed) -> Slice<'_> {
    match texels {
        Computed::Here(texels) => slice(texels),
        Computed::There(there) => Slice::There(there),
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

/// The pipeline of a shader.
fn compiled(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    shader: &str,
) -> wgpu::ComputePipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("kernel"),
        source: wgpu::ShaderSource::Wgsl(shader.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("kernel"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("kernel"),
        layout: Some(&layout),
        module: &module,
        entry_point: Some("compute"),
        compilation_options: Default::default(),
        cache: None,
    })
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
}

/// The three sides of a raster of two directions or three.
fn of_three(sides: &[u32]) -> [u32; 3] {
    [0, 1, 2].map(|k| sides.get(k).copied().unwrap_or(1))
}

/// Adds the table of these rasters to words that begin at this place, and gives the rasters with the places of their
/// texels, which come behind it. One that is there twice goes there once.
fn laid_out<'r>(
    rasters: &[Raster<'r>],
    place: usize,
    words: &mut Vec<u32>,
) -> Result<Vec<(Slice<'r>, usize)>, Refusal> {
    let texels = place + words.len() + IN_THE_TABLE * rasters.len();
    let (begins, _) = one_after_another(rasters);
    let (mut there, mut end) = (Vec::new(), texels);
    for (raster, begin) in rasters.iter().zip(begins) {
        let first = texels + begin;
        words.push(u32::try_from(first).map_err(|_| Refusal::TooLarge)?);
        words.extend(of_three(raster.sides));
        if first >= end {
            end = first + raster.texels.len();
            there.push((raster.texels, first));
        }
    }
    Ok(there)
}

/// Where the texels of each raster begin once they lie one after another, those that are the same ones
/// only once, and how many there are together.
fn one_after_another(rasters: &[Raster<'_>]) -> (Vec<usize>, usize) {
    // As long as someone holds all of them, no two lie in one place.
    let place = |raster: &Raster<'_>| {
        let memory: *const u8 = match raster.texels {
            Slice::Int(texels) => texels.as_ptr().cast(),
            Slice::Float(texels) => texels.as_ptr().cast(),
            Slice::Bool(texels) => texels.as_ptr().cast(),
            Slice::There(there) => Rc::as_ptr(there).cast(),
        };
        (memory, raster.texels.len())
    };
    let mut begins: HashMap<(*const u8, usize), usize> = HashMap::new();
    let mut words = 0;
    let begin = |raster| {
        let (memory, length) = place(raster);
        *begins.entry((memory, length)).or_insert_with(|| {
            let begin = words;
            words += length;
            begin
        })
    };
    (rasters.iter().map(begin).collect(), words)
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
    // Each tick keeps one raster more, of 16 MiB.
    let kept = (1..64).map(|k| format!("a{k} (prev a{} r)", k - 1));
    let kept: Vec<String> = kept.collect();
    let large = format!(
        "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (+ p.px.x t))) a0 r {}] (size-of a63))",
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
