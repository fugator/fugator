//! The numbers of a screen for the light of a picture, made by the GPU, so that the CPU does not go through its
//! texels for them. They are those of [`Picture::rgba`], to the bit where the GPU rounds to the nearest when it
//! writes them.

use fugator::picture::{Picture, begins};
use fugator_gpu::Laid;

/// What an output shows (DEVICE-68, DEVICE-70), told in the bits of the light: they stand in the order of the light
/// itself, and no GPU takes a comparison of them for another, as it may with what is no number.
///
/// No loop is in it and one look into `parts` for each channel, as a GPU made of software takes long for more.
const SHADER: &str = "
struct Told {
    // How many texels a row has, and whether the picture is grey, so that all channels are the same.
    width: u32,
    is_grey: u32,
    // Of all light whose upper 16 bits are `first` and more, by these: the number that the least light of this part
    // has, above 17 bits that say from which lower 16 bits on it is the next number.
    first: u32,
    last: u32,
    // From which word on each channel lies in its buffer.
    begins: vec4u,
    parts: array<vec4u, PARTS>,
}

// The four channels are the only buffers of their kind, as not every GPU has room for a fifth.
@group(0) @binding(0) var<uniform> told: Told;
@group(0) @binding(1) var<storage, read> reds: array<u32>;
@group(0) @binding(2) var<storage, read> greens: array<u32>;
@group(0) @binding(3) var<storage, read> blues: array<u32>;
@group(0) @binding(4) var<storage, read> opacities: array<u32>;

// One triangle over all of the target.
@vertex
fn all_of_it(@builtin(vertex_index) corner: u32) -> @builtin(position) vec4f {
    return vec4f(select(-1.0, 3.0, corner == 1), select(-1.0, 3.0, corner == 2), 0.0, 1.0);
}

fn number(light: u32) -> f32 {
    // Below zero it is as dark as at zero.
    let bits = select(light, 0, light >= 0x80000000);
    let k = clamp(bits >> 16, told.first, told.last) - told.first;
    let part = told.parts[k / 4][k % 4];
    return f32((part >> 17) + select(0u, 1u, (bits & 0xffff) >= (part & 0x1ffff))) / 255.0;
}

@fragment
fn shows(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let k = u32(at.y) * told.width + u32(at.x);
    let red = reds[told.begins.r + k];
    if told.is_grey != 0 {
        return vec4f(vec3f(select(0.0, number(red), (red & 0x7f800000) != 0x7f800000)), 1.0);
    }
    let light = vec4u(red, greens[told.begins.g + k], blues[told.begins.b + k], opacities[told.begins.a + k]);
    let is_finite = all((light & vec4u(0x7f800000)) != vec4u(0x7f800000));
    let shown = vec3f(number(light.r), number(light.g), number(light.b));
    return vec4f(select(vec3f(0.0), shown, is_finite), 1.0);
}
";

/// The parts of all light by the upper 16 bits, from that of the first number that is not black up to white, with one
/// of what is darker before them. None is so wide that two numbers begin in it.
fn parts() -> (u32, Vec<u32>) {
    let begins = begins().map(f32::to_bits);
    let (first, last) = ((begins[0] >> 16) - 1, (begins[begins.len() - 1] >> 16) + 1);
    let part = |upper: u32| {
        let number = begins.partition_point(|&begin| begin < upper << 16) as u32;
        let next = begins.get(number as usize).copied();
        let next = next.filter(|begin| begin >> 16 == upper);
        number << 17 | next.map_or(1 << 16, |begin| begin & 0xffff)
    };
    (first, (first..=last).map(part).collect())
}

/// Makes the numbers of a screen out of light.
pub struct Light {
    pipeline: wgpu::RenderPipeline,
    /// What the shader is told.
    told: wgpu::Buffer,
    /// The channels of the last picture that came from the CPU; of one in greys the only one.
    channels: Vec<wgpu::Buffer>,
}

impl Light {
    /// What the texture holds that it writes. It does not say that this is sRGB, as [`crate::paint`] tells.
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Light {
        let label = Some("light");
        let (first, mut parts) = parts();
        let last = first + parts.len() as u32 - 1;
        parts.resize(parts.len().next_multiple_of(4), 0);
        let shader = SHADER.replace("PARTS", &(parts.len() / 4).to_string());
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(shader.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label,
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("all_of_it"),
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
        let told = [0, 0, first, last, 0, 0, 0, 0].into_iter().chain(parts);
        let told: Vec<u8> = told.flat_map(u32::to_le_bytes).collect();
        let told = filled(device, queue, &told, wgpu::BufferUsages::UNIFORM);
        Light {
            pipeline,
            told,
            channels: Vec::new(),
        }
    }

    /// How many texels a picture has at most whose light the device takes.
    pub fn most(device: &wgpu::Device) -> u64 {
        let limits = device.limits();
        let bytes = limits.max_storage_buffer_binding_size;
        bytes.min(limits.max_buffer_size) / 4
    }

    /// Writes the numbers of a picture into a texture of its size. One that lies on this device stays there.
    pub fn shows(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        picture: &Picture,
        to: &wgpu::TextureView,
    ) {
        let there = picture.there();
        let there = there
            .as_ref()
            .and_then(|there| there.as_any().downcast_ref());
        let there = there.and_then(|there: &Laid| there.on(device));
        if there.is_none() {
            self.takes(device, queue, picture.light());
        }
        let brought = || self.channels.iter().map(|channel| (channel, 0));
        let channels = there.unwrap_or_else(|| brought().collect());
        let is_grey = channels.len() == 1;
        let channels: Vec<_> = channels.into_iter().cycle().take(4).collect();
        let (width, height) = picture.size();
        let told = [width, u32::from(is_grey)].map(u32::to_le_bytes);
        queue.write_buffer(&self.told, 0, told.as_flattened());
        let begins: Vec<[u8; 4]> = channels.iter().map(|of| of.1.to_le_bytes()).collect();
        queue.write_buffer(&self.told, 16, begins.as_flattened());
        let texels = u64::from(width) * u64::from(height);
        let channels = channels.into_iter().map(|(buffer, begins)| {
            let size = wgpu::BufferSize::new(4 * (u64::from(begins) + texels));
            wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: 0,
                size,
            })
        });
        let entries = std::iter::once(self.told.as_entire_binding()).chain(channels);
        let entries = entries
            .zip(0..)
            .map(|(resource, binding)| wgpu::BindGroupEntry { binding, resource });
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

    /// Brings this light to the device.
    fn takes(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, light: &[Vec<f32>]) {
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
