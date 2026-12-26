//! The GPUs of this computer, and what a texture of theirs holds.

use std::sync::mpsc::channel;

use fugator_gpu::wait;

pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    /// Every GPU of this computer; without one nothing was drawn, so the tests fail.
    pub fn all() -> Vec<Gpu> {
        Gpu::with(wgpu::Limits::default())
    }

    /// The same, each opened with these limits.
    pub fn with(limits: wgpu::Limits) -> Vec<Gpu> {
        let adapters = wgpu::Instance::default().enumerate_adapters(wgpu::Backends::PRIMARY);
        let gpus = wait(adapters).into_iter().map(|adapter| {
            let (device, queue) = wait(adapter.request_device(&wgpu::DeviceDescriptor {
                required_limits: limits.clone(),
                ..Default::default()
            }))
            .unwrap();
            Gpu { device, queue }
        });
        let gpus: Vec<Gpu> = gpus.collect();
        assert!(!gpus.is_empty(), "wgpu finds no GPU, so nothing was drawn");
        gpus
    }

    /// The bytes of a texture whose rows are a multiple of 256 bytes long, as wgpu wants them.
    pub fn read(&self, texture: &wgpu::Texture) -> Vec<u8> {
        let size = texture.size();
        let row = 4 * size.width;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * size.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            size,
        );
        self.queue.submit([encoder.finish()]);
        let (send, mapped) = channel();
        let tell = move |result| send.send(result).unwrap();
        buffer.slice(..).map_async(wgpu::MapMode::Read, tell);
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        mapped.recv().unwrap().unwrap();
        buffer.slice(..).get_mapped_range().unwrap().to_vec()
    }
}

pub fn extent([width, height]: [u32; 2]) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    }
}
