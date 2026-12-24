//! A device that wgpu finds, and kernels run on it.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::pin::pin;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll, Wake};
use std::thread::{self, Thread};

use fugator::Texels;
use fugator::kernel::{self, Device, Given, Outside, Raster, Refusal, Slice};
use wgpu::util::DeviceExt;

use crate::kernel::{Kernel, bits};
use crate::lanes::Lanes;
use crate::wgsl::{self, IN_THE_TABLE, LARGEST_SIDE, WORKGROUP};

/// How many shaders are kept, so that a kernel that comes again in the next tick is not compiled
/// again. At more, all are forgotten: whoever changes a program leaves many behind.
const MOST_PIPELINES: usize = 256;

/// A GPU that is ready to compute.
pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    info: wgpu::AdapterInfo,
    /// How the buffers of every kernel lie, and the shaders so far, each by its text.
    layout: wgpu::BindGroupLayout,
    pipelines: HashMap<String, wgpu::ComputePipeline>,
    /// How many passes there were, so that each can tell its result from those before it.
    passes: u32,
    /// Why the device is gone, once it is.
    lost: Arc<OnceLock<String>>,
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
    pub fn best(mut passed_over: impl FnMut(&str)) -> Result<Gpu, String> {
        let adapters = best_first(adapters(), |adapter| adapter.get_info().device_type);
        for adapter in &adapters {
            match Gpu::on(adapter) {
                Ok(gpu) => return Ok(gpu),
                Err(Error::NoDevice(reason)) => {
                    passed_over(&format!("{}: {reason}", adapter.get_info().name));
                }
                Err(Error::TooLarge | Error::Lost(_)) => {
                    unreachable!("nothing was computed yet")
                }
            }
        }
        Err(match adapters.is_empty() {
            true => "wgpu finds no GPU on this computer".to_string(),
            false => "no GPU of this computer gives a device".to_string(),
        })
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
        let lost = Arc::new(OnceLock::new());
        let told = Arc::clone(&lost);
        device.set_device_lost_callback(move |reason, message| {
            // The first reason is the one that counts.
            let _ = told.set(format!("{reason:?} {message}").trim().to_string());
        });
        Ok(Gpu {
            device,
            queue,
            info: adapter.get_info(),
            layout,
            pipelines: HashMap::new(),
            passes: 0,
            lost,
        })
    }

    /// Lets go of the device: it computes nothing more, as where its driver breaks down.
    pub fn destroy(&self) {
        self.device.destroy();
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
        let (words, _) = self.run(wgsl::shader(kernel, 0), &given, lanes, [1, 1])?;
        Ok(Lanes::from_bits(kind, words.into_iter()))
    }

    fn is_too_large(&self, bytes: u64) -> bool {
        let limits = self.device.limits();
        bytes > limits.max_storage_buffer_binding_size || bytes > limits.max_buffer_size
    }

    /// Runs a shader for each lane over these words, of which the first two are 0, and gives as many
    /// words for each lane as the first number says, the first of all lanes first, and as many as the
    /// second one for all lanes together, which the shader finds as 0.
    fn run(
        &mut self,
        shader: String,
        given: &[u32],
        lanes: usize,
        counts: [usize; 2],
    ) -> Result<(Vec<u32>, Vec<u32>), Error> {
        if let Some(why) = self.lost.get() {
            return Err(Error::Lost(why.clone()));
        }
        // Where the device goes meanwhile, wgpu panics itself or has nothing to read.
        let passed = AssertUnwindSafe(|| self.pass(shader, given, lanes, counts));
        let passed = catch_unwind(passed);
        if passed.is_err() {
            // Not every panic says that the device is gone. Of one that let go wgpu tells only when it
            // is asked, once nothing runs there.
            let all_done = wgpu::PollType::wait_indefinitely();
            let asked = AssertUnwindSafe(|| self.device.poll(all_done));
            let _ = catch_unwind(asked);
            // Direct3D 12 takes the work of a device that is gone for done, but makes no buffer there.
            let made = AssertUnwindSafe(|| {
                self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("asked"),
                    size: 4,
                    usage: wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            });
            let _ = catch_unwind(made);
        }
        match (self.lost.get(), passed) {
            (Some(why), _) => Err(Error::Lost(why.clone())),
            (None, Ok(passed)) => passed,
            (None, Err(fault)) => resume_unwind(fault),
        }
    }

    fn pass(
        &mut self,
        shader: String,
        given: &[u32],
        lanes: usize,
        [results, together]: [usize; 2],
    ) -> Result<(Vec<u32>, Vec<u32>), Error> {
        let row = self.device.limits().max_compute_workgroups_per_dimension;
        let groups = lanes.div_ceil(WORKGROUP) as u64;
        let (across, down) = match groups <= row.into() {
            true => (groups as u32, 1),
            false => (row, groups.div_ceil(row.into())),
        };
        let bytes = 4 * (lanes as u64).saturating_mul(results as u64);
        let more = 4 * (together as u64 + 1);
        let too_large = [4 * given.len() as u64, bytes].map(|bytes| self.is_too_large(bytes));
        let read_back = bytes.saturating_add(more) > self.device.limits().max_buffer_size;
        if too_large.contains(&true) || read_back || down > row.into() {
            return Err(Error::TooLarge);
        }
        let device = &self.device;
        let given: Vec<u8> = given.iter().copied().flat_map(u32::to_le_bytes).collect();
        let given = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("given"),
            contents: &given,
            usage: wgpu::BufferUsages::STORAGE,
        });
        let buffer = |label, size, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let computed = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC;
        let result = buffer("result", bytes, computed);
        // One word more than the shader knows, the number of this pass. Not every driver that breaks
        // down says so by itself, and where it drops the work, the memory that is read back can still
        // hold a pass before. Only the pass itself brings its number there.
        self.passes = self.passes.wrapping_add(1);
        let mut said = vec![0; more as usize];
        said[4 * together..].copy_from_slice(&self.passes.to_le_bytes());
        let said = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("said"),
            contents: &said,
            usage: computed,
        });
        let back = buffer(
            "read back",
            bytes + more,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        );
        let entries = [&given, &result, &said];
        let entries = [0, 1, 2].map(|k| wgpu::BindGroupEntry {
            binding: k as u32,
            resource: entries[k].as_entire_binding(),
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kernel"),
            layout: &self.layout,
            entries: &entries,
        });
        if self.pipelines.len() >= MOST_PIPELINES && !self.pipelines.contains_key(&shader) {
            self.pipelines.clear();
        }
        let compiled = |shader: &String| compiled(device, &self.layout, shader);
        let pipeline = self.pipelines.entry(shader).or_insert_with_key(compiled);
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(across, down as u32, 1);
        }
        encoder.copy_buffer_to_buffer(&result, 0, &back, 0, bytes);
        encoder.copy_buffer_to_buffer(&said, 0, &back, bytes, more);
        self.queue.submit([encoder.finish()]);
        // Whether it can be read shows below. A panic in here would keep wgpu from telling that the
        // device is gone.
        back.map_async(wgpu::MapMode::Read, .., |_| {});
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the device answers");
        let words = back.get_mapped_range(..).expect("the result is mapped");
        let words = words.as_chunks().0.iter();
        let mut words: Vec<u32> = words.map(|&word| u32::from_le_bytes(word)).collect();
        if words.pop() != Some(self.passes) {
            let why = "the driver gave nothing back".to_string();
            return Err(Error::Lost(self.lost.get_or_init(|| why).clone()));
        }
        let said = words.split_off(words.len() - together);
        Ok((words, said))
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
        let read = outside.rasters.iter().flat_map(|raster| raster.sides);
        if sides.iter().chain(read).any(|&side| side > LARGEST_SIDE) {
            return Err(Refusal::TooLarge);
        }
        let lanes: u128 = sides.iter().map(|&side| u128::from(side)).product();
        // A word for each lane, where a buffer counts its bytes with 32 bits; all rasters from outside
        // lie in one buffer, one that is there twice only once.
        let lanes = usize::try_from(lanes).map_err(|_| Refusal::TooLarge)?;
        let (begins, words) = one_after_another(outside.rasters);
        if self.is_too_large((lanes.max(words) as u64).saturating_mul(4)) {
            return Err(Refusal::TooLarge);
        }
        let of = Kernel::of_a_raster(kernel, outside);
        let of_three = |sides: &[u32]| {
            let side = |k: usize| sides.get(k).copied().unwrap_or(1);
            [0, 1, 2].map(side)
        };
        let mut given = vec![0, 0];
        given.extend(of_three(sides));
        given.extend(outside.values.iter().map(|&value| bits(value)));
        let texels = given.len() + IN_THE_TABLE * outside.rasters.len();
        for (raster, begin) in outside.rasters.iter().zip(&begins) {
            given.push(u32::try_from(texels + begin).map_err(|_| Refusal::TooLarge)?);
            given.extend(of_three(raster.sides));
        }
        for (raster, &begin) in outside.rasters.iter().zip(&begins) {
            if texels + begin < given.len() {
                continue;
            }
            match raster.texels {
                Slice::Int(texels) => given.extend(texels.iter().map(|x| x.cast_unsigned())),
                Slice::Float(texels) => given.extend(texels.iter().map(|x| x.to_bits())),
                Slice::Bool(texels) => given.extend(texels.iter().map(|&x| u32::from(x))),
            }
        }
        let shader = wgsl::shader(&of, outside.values.len());
        let results = of.results();
        let (words, said) = self
            .run(shader, &given, lanes, [results.len(), 1 + of.asks().len()])
            .map_err(|error| match error {
                Error::Lost(why) => Refusal::Lost(why),
                Error::TooLarge => Refusal::TooLarge,
                Error::NoDevice(_) => unreachable!("there is one"),
            })?;
        let needed = said[1..].iter().map(|&said| said != 0).collect();
        if said[0] != 0 {
            return Err(Refusal::NotFinite(needed));
        }
        let words = words.chunks(lanes).zip(results);
        let texels =
            words.map(
                |(words, (_, kind))| match Lanes::from_bits(kind, words.iter().copied()) {
                    Lanes::Int(texels) => Texels::Int(texels),
                    Lanes::Float(texels) => Texels::Float(texels),
                    Lanes::Bool(texels) => Texels::Bool(texels),
                },
            );
        let texels = texels.collect();
        Ok(Given { texels, needed })
    }
}

/// Where the texels of each raster begin once they lie one after another, those of the same memory
/// only once, and how many there are together.
fn one_after_another(rasters: &[Raster<'_>]) -> (Vec<usize>, usize) {
    let place = |raster: &Raster<'_>| match raster.texels {
        Slice::Int(texels) => (texels.as_ptr().cast::<u8>(), texels.len()),
        Slice::Float(texels) => (texels.as_ptr().cast(), texels.len()),
        Slice::Bool(texels) => (texels.as_ptr().cast(), texels.len()),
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

/// The GPUs in the order in which [`Gpu::best`] tries them.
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
