//! A device that wgpu finds, and one kernel run on it.

use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake};
use std::thread::{self, Thread};

use wgpu::util::DeviceExt;

use crate::kernel::Kernel;
use crate::lanes::Lanes;
use crate::wgsl::{self, WORKGROUP};

/// A GPU that is ready to compute.
pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    info: wgpu::AdapterInfo,
}

/// Why the GPU did not compute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The adapter gives no device, for the reason it names.
    NoDevice(String),
    /// There are more lanes, or more inputs over them, than one pass on this device takes.
    TooLarge,
}

impl Gpu {
    /// Every GPU of this computer, by Vulkan, Direct3D 12 and Metal, in the order wgpu names them; a
    /// graphics driver made of software is one too. Nothing where there is none.
    pub fn all() -> Vec<Result<Gpu, Error>> {
        let instance = wgpu::Instance::default();
        wait(instance.enumerate_adapters(wgpu::Backends::PRIMARY))
            .iter()
            .map(Gpu::on)
            .collect()
    }

    fn on(adapter: &wgpu::Adapter) -> Result<Gpu, Error> {
        let (device, queue) = wait(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .map_err(|reason| Error::NoDevice(reason.to_string()))?;
        Ok(Gpu {
            device,
            queue,
            info: adapter.get_info(),
        })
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
    /// faults of the engine; and where the device is lost while it computes.
    pub fn compute(&self, kernel: &Kernel, inputs: &[Lanes]) -> Result<Lanes, Error> {
        let kind = kernel.result().expect("a kernel has a step");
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
        let limits = self.device.limits();
        let bytes = 4 * lanes as u64;
        let groups = lanes.div_ceil(WORKGROUP) as u64;
        let largest = limits
            .max_storage_buffer_binding_size
            .min(limits.max_buffer_size);
        if bytes * inputs.len() as u64 > largest
            || groups > limits.max_compute_workgroups_per_dimension.into()
        {
            return Err(Error::TooLarge);
        }
        let given: Vec<u8> = inputs
            .iter()
            .flat_map(Lanes::bits)
            .flat_map(u32::to_le_bytes)
            .collect();
        let read_back = self.run(&wgsl::shader(kernel), &given, bytes, groups as u32);
        Ok(Lanes::from_bits(kind, read_back.into_iter()))
    }

    /// Runs a shader over these bytes and gives the words it leaves in its result.
    fn run(&self, shader: &str, given: &[u8], bytes: u64, groups: u32) -> Vec<u32> {
        let device = &self.device;
        let inputs = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("inputs"),
            contents: given,
            usage: wgpu::BufferUsages::STORAGE,
        });
        let buffer = |label, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: bytes,
                usage,
                mapped_at_creation: false,
            })
        };
        let result = buffer(
            "result",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        );
        let back = buffer(
            "read back",
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        );
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kernel"),
            source: wgpu::ShaderSource::Wgsl(shader.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("kernel"),
            layout: None,
            module: &module,
            entry_point: Some("compute"),
            compilation_options: Default::default(),
            cache: None,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kernel"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: inputs.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: result.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            // One row only: `rounded` in wgsl.rs rests on it.
            pass.dispatch_workgroups(groups, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&result, 0, &back, 0, bytes);
        self.queue.submit([encoder.finish()]);
        back.map_async(wgpu::MapMode::Read, .., |mapped| {
            mapped.expect("the result can be read back");
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the device answers");
        let words = back.get_mapped_range(..).expect("the result is mapped");
        words
            .as_chunks()
            .0
            .iter()
            .map(|&word| u32::from_le_bytes(word))
            .collect()
    }
}

/// The value of a future, waited for on this thread.
fn wait<F: Future>(future: F) -> F::Output {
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
