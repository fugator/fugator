//! A GPU that a program and windows have together.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use fugator_gpu::{Gpu, Host, first, wait, wait_for};

/// Numbers that a GPU cannot know without computing them one after the other.
const LONG: &str = "
    @group(0) @binding(0) var<storage, read_write> numbers: array<u32>;

    @compute @workgroup_size(64)
    fn main(@builtin(local_invocation_index) at: u32) {
        var number = numbers[at] + at;
        for (var k = 0u; k < 4096u; k++) {
            number = (number ^ (number >> 7u)) * 1664525u + 1013904223u;
        }
        numbers[at] = number;
    }";

/// As long as someone waits for the work of a tick, others use the device: wgpu lets nobody bring a frame to a screen, nor
/// destroy a buffer, while one waits. Whoever has no time to wait gets to know that the work is not done.
#[test]
fn others_use_a_device_that_someone_waits_for() {
    let host = Host::now();
    let open = |gpu: &wgpu::Adapter| wait(gpu.request_device(&wgpu::DeviceDescriptor::default()));
    let open = |gpu: &wgpu::Adapter| open(gpu).map_err(|reason| reason.to_string());
    let (device, queue) = first(host.adapters(), open, |_| {}).expect("this computer has a GPU");
    let buffer = |size, usage| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(LONG.into()),
    });
    let long = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: None,
        compilation_options: Default::default(),
        cache: None,
    });
    let numbers = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &long.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer(256, wgpu::BufferUsages::STORAGE).as_entire_binding(),
        }],
    });

    let is_over = AtomicBool::new(false);
    let used = AtomicUsize::new(0);
    thread::scope(|scope| {
        scope.spawn(|| {
            while !is_over.load(Ordering::Relaxed) {
                buffer(4, wgpu::BufferUsages::COPY_DST).destroy();
                used.fetch_add(1, Ordering::Relaxed);
                // Not so often that it comes a few times before the wait has begun.
                thread::sleep(Duration::from_millis(1));
            }
        });
        // How long work lasts nobody knows before: so it is more and more until the other one came between.
        let mut passes = 1;
        let came_between = loop {
            let mut work = device.create_command_encoder(&Default::default());
            let mut pass = work.begin_compute_pass(&Default::default());
            pass.set_pipeline(&long);
            pass.set_bind_group(0, &numbers, &[]);
            for _ in 0..passes {
                pass.dispatch_workgroups(1, 1, 1);
            }
            drop(pass);
            let work = queue.submit([work.finish()]);
            let (begun, before) = (Instant::now(), used.load(Ordering::Relaxed));
            let is_done = wait_for(&device, work.as_ref(), Duration::ZERO).is_ok();
            wait_for(&device, work.as_ref(), Duration::MAX).expect("it comes to its end");
            let came_between = used.load(Ordering::Relaxed) - before > 3 && !is_done;
            if came_between || begun.elapsed() > Duration::from_secs(1) {
                break came_between;
            }
            passes *= 2;
        };
        is_over.store(true, Ordering::Relaxed);
        assert!(came_between);
    });
}

/// A device can go while nobody asks it for anything. The next program finds that out and gets a new one, from a new
/// instance of wgpu.
#[test]
fn a_program_gets_no_device_that_is_gone() {
    let opened = || {
        let host = Host::now();
        first(host.adapters(), |gpu| host.opens(gpu), |_| {}).expect("this computer has a GPU")
    };
    let window = opened();
    let host = Host::now();
    assert!(window.device == opened().device);
    window.device.destroy();
    let mut passed_over = Vec::new();
    let gpu = Gpu::best_to_show(|of| passed_over.push(of.to_string()));
    assert_eq!((gpu.err(), passed_over), (None, vec![]));
    assert!(window.is_lost() && window.device != opened().device);
    assert!(!Arc::ptr_eq(&host, &Host::now()));
}
