//! The numbers of a screen for the light of a picture, made by the GPU, so that the CPU does not go through its
//! texels for them. They are those of [`Picture::rgba`], to the bit where the GPU rounds to the nearest when it
//! writes them.

use fugator::picture::{Picture, begins};

/// What an output shows (DEVICE-68, DEVICE-70), told in the bits of the light: they stand in the order of the light
/// itself, and no GPU takes a comparison of them for another, as it may with what is no number.
///
/// The four channels are the only buffers of its kind, as not every GPU has room for a fifth. So `begins` has the
/// light with which each number but the first begins, and behind these how wide the picture is.
const SHADER: &str = "
@group(0) @binding(0) var<uniform> begins: array<vec4u, 64>;
@group(0) @binding(1) var<storage, read> reds: array<u32>;
@group(0) @binding(2) var<storage, read> greens: array<u32>;
@group(0) @binding(3) var<storage, read> blues: array<u32>;
@group(0) @binding(4) var<storage, read> opacities: array<u32>;

// One triangle over all of the target.
@vertex
fn all(@builtin(vertex_index) corner: u32) -> @builtin(position) vec4f {
    return vec4f(select(-1.0, 3.0, corner == 1), select(-1.0, 3.0, corner == 2), 0.0, 1.0);
}

fn is_finite(light: u32) -> bool {
    return (light & 0x7f800000) != 0x7f800000;
}

fn begin(k: u32) -> u32 {
    return begins[k / 4][k % 4];
}

// How many numbers but the first begin at this light or before; none do below zero.
fn number(light: u32) -> f32 {
    var before = 0u;
    if light < 0x80000000 {
        for (var step = 128u; step > 0; step /= 2) {
            before += select(0u, step, begin(before + step - 1) <= light);
        }
    }
    return f32(before) / 255.0;
}

@fragment
fn shows(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let k = u32(at.y) * begin(255) + u32(at.x);
    let light = vec4u(reds[k], greens[k], blues[k], opacities[k]);
    if !(is_finite(light.r) && is_finite(light.g) && is_finite(light.b) && is_finite(light.a)) {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }
    return vec4f(number(light.r), number(light.g), number(light.b), 1.0);
}
";

/// Behind how many bytes of `begins` the width stands.
const WIDTH: u64 = 4 * 255;

/// Makes the numbers of a screen out of light.
pub struct Light {
    pipeline: wgpu::RenderPipeline,
    begins: wgpu::Buffer,
    /// The channels of the last picture; of one in greys the only one.
    channels: Vec<wgpu::Buffer>,
}

impl Light {
    /// What the texture holds that it writes. It does not say that this is sRGB, as [`crate::paint`] tells.
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Light {
        let label = Some("light");
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label,
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("all"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("shows"),
                compilation_options: Default::default(),
                targets: &[Some(Light::FORMAT.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let begins = begins().map(f32::to_le_bytes).concat();
        let begins = filled(
            device,
            queue,
            &[&begins[..], &[0; 4]].concat(),
            wgpu::BufferUsages::UNIFORM,
        );
        Light {
            pipeline,
            begins,
            channels: Vec::new(),
        }
    }

    /// How many texels a picture has at most whose light the device takes.
    pub fn most(device: &wgpu::Device) -> u64 {
        let limits = device.limits();
        let bytes = limits.max_storage_buffer_binding_size;
        bytes.min(limits.max_buffer_size) / 4
    }

    /// Writes the numbers of a picture into a texture of its size.
    pub fn shows(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        picture: &Picture,
        to: &wgpu::TextureView,
    ) {
        let light = picture.light();
        let size = 4 * light[0].len() as u64;
        if self.channels.len() != light.len() || self.channels[0].size() != size {
            let channel = |_: &Vec<f32>| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("light"),
                    size,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            };
            self.channels = light.iter().map(channel).collect();
        }
        for (channel, light) in self.channels.iter().zip(light) {
            write(queue, channel, light);
        }
        queue.write_buffer(&self.begins, WIDTH, &picture.size().0.to_le_bytes());
        // A grey is as bright in all three, and where it is no number, neither is its opacity.
        let channels = self.channels.iter().cycle().take(4);
        let entries = std::iter::once(&self.begins).chain(channels).enumerate();
        let entries = entries.map(|(binding, buffer)| wgpu::BindGroupEntry {
            binding: binding as u32,
            resource: buffer.as_entire_binding(),
        });
        let bound = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("light"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &entries.collect::<Vec<_>>(),
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("light"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: to,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bound, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        queue.submit([encoder.finish()]);
    }
}

/// A buffer that holds these. It is not made with them in it, as that stops where the device is gone.
pub(crate) fn filled(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    contents: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("window"),
        size: contents.len() as u64,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buffer, 0, contents);
    buffer
}

/// Writes these there before the next work begins, but for a device that is gone: it says that by itself.
fn write(queue: &wgpu::Queue, to: &wgpu::Buffer, light: &[f32]) {
    const AT_ONCE: usize = 1 << 10;
    let size = wgpu::BufferSize::new(to.size()).expect("a picture has a texel");
    let Some(mut there) = queue.write_buffer_with(to, 0, size) else {
        return;
    };
    let mut bytes = [[0; 4]; AT_ONCE];
    for (k, some) in light.chunks(AT_ONCE).enumerate() {
        for (there, of) in bytes.iter_mut().zip(some) {
            *there = of.to_le_bytes();
        }
        let first = 4 * AT_ONCE * k;
        let some = bytes[..some.len()].as_flattened();
        there.slice(first..first + some.len()).copy_from_slice(some);
    }
}
