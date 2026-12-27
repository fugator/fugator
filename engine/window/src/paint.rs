//! The piece between egui and wgpu (ADR-0154 sentence 2): egui says which triangles, textures and clippings make up
//! the window, and this draws them.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use egui::epaint::{ClippedPrimitive, ImageData, ImageDelta, Mesh, Primitive};
use egui::{TextureFilter, TextureId, TexturesDelta};
use fugator::line::aside;
use fugator::picture::Picture;

use crate::light::{Light, filled};

/// The texture that holds the picture of the program. It is set with [`Painter::picture`] and not through egui, for
/// which the CPU would have to make a colour of each of its texels.
pub const PICTURE: TextureId = TextureId::User(0);

/// How many bytes a vertex has: two `Float` for its place, two for its place in the texture, four bytes of colour.
const VERTEX: usize = 20;

/// egui gives colours in sRGB that are multiplied with their opacity, and wants them blended just so. That is why the
/// target holds sRGB without saying so: with a format that ends in `Srgb` the GPU would blend light.
const SHADER: &str = "
struct Corner {
    @builtin(position) place: vec4f,
    @location(0) uv: vec2f,
    @location(1) colour: vec4f,
}

@group(0) @binding(0) var<uniform> points: vec4f;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var reads: sampler;

@vertex
fn corner(@location(0) place: vec2f, @location(1) uv: vec2f, @location(2) colour: vec4f) -> Corner {
    let across = 2.0 * place / points.xy - 1.0;
    return Corner(vec4f(across.x, -across.y, 0.0, 1.0), uv, colour);
}

@fragment
fn texel(corner: Corner) -> @location(0) vec4f {
    return corner.colour * textureSample(image, reads, corner.uv);
}
";

/// Whether this device is lost, from now on. What one asks of it then is not made, and wgpu takes each use of that for
/// a fault of the program and ends it. So an error counts only as long as the device is there: after that the window
/// draws into nothing until it looks here and takes another one.
pub fn is_lost(device: &wgpu::Device) -> Arc<AtomicBool> {
    let is_lost = Arc::new(AtomicBool::new(false));
    let lost = Arc::clone(&is_lost);
    device.set_device_lost_callback(move |reason, why| {
        if reason != wgpu::DeviceLostReason::Destroyed {
            aside(&format!("lost     the GPU for the window: {why}\n"));
        }
        lost.store(true, Ordering::Relaxed);
    });
    let lost = Arc::clone(&is_lost);
    device.on_uncaptured_error(Arc::new(move |error| {
        if !lost.load(Ordering::Relaxed) {
            panic!("the GPU for the window: {error}");
        }
    }));
    is_lost
}

/// Draws the window on a device.
pub struct Painter {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    /// How large the window is, in points.
    points: wgpu::Buffer,
    of_the_window: wgpu::BindGroup,
    for_a_texture: wgpu::BindGroupLayout,
    textures: HashMap<TextureId, Texture>,
    light: Light,
    /// The work of the last frame.
    drawn: Option<wgpu::SubmissionIndex>,
}

struct Texture {
    texture: wgpu::Texture,
    bound: wgpu::BindGroup,
}

/// What a frame is drawn into.
#[derive(Clone, Copy, Debug)]
pub struct Target<'t> {
    pub view: &'t wgpu::TextureView,
    /// In pixels.
    pub size: [u32; 2],
    pub pixels_per_point: f32,
}

impl Painter {
    /// The formats it can draw into.
    pub const FORMATS: [wgpu::TextureFormat; 2] = [
        wgpu::TextureFormat::Bgra8Unorm,
        wgpu::TextureFormat::Rgba8Unorm,
    ];

    /// Draws into targets of this format, which is one of [`Painter::FORMATS`].
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Painter {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("window"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let layout = |entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("window"),
                entries,
            })
        };
        let uniform = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let for_the_window = layout(&[entry(0, wgpu::ShaderStages::VERTEX, uniform)]);
        let texture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let sampler = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let for_a_texture = layout(&[
            entry(0, wgpu::ShaderStages::FRAGMENT, texture),
            entry(1, wgpu::ShaderStages::FRAGMENT, sampler),
        ]);
        let points = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("window"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let of_the_window = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("window"),
            layout: &for_the_window,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: points.as_entire_binding(),
            }],
        });
        let over = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("window"),
            layout: Some(
                &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("window"),
                    bind_group_layouts: &[Some(&for_the_window), Some(&for_a_texture)],
                    immediate_size: 0,
                }),
            ),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("corner"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: VERTEX as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4],
                })],
            },
            // egui does not say which way round its triangles go, so both are drawn.
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("texel"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState {
                        color: over,
                        alpha: over,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let light = Light::new(&device, &queue);
        Painter {
            device,
            queue,
            pipeline,
            points,
            of_the_window,
            for_a_texture,
            textures: HashMap::new(),
            light,
            drawn: None,
        }
    }

    /// Takes a picture, or says why it cannot.
    pub fn picture(&mut self, picture: &Picture) -> Result<(), String> {
        let side = self.device.limits().max_texture_dimension_2d;
        let all = Light::most(&self.device);
        let (width, height) = picture.size();
        let texels = u64::from(width) * u64::from(height);
        if width > side || height > side || texels > all {
            return Err(format!(
                "a picture of {width}x{height} is larger than this GPU shows: {side} texels a side, and {all} in all"
            ));
        }
        let extent = extent([width, height]);
        self.has_room(PICTURE, extent, TextureFilter::Linear);
        let texture = &self.textures[&PICTURE].texture;
        let view = texture.create_view(&Default::default());
        self.light.shows(&self.device, &self.queue, picture, &view);
        Ok(())
    }

    /// Takes the textures of egui that are new or have changed.
    pub fn take(&mut self, changed: &mut TexturesDelta) {
        for (id, deltas) in changed.set.drain() {
            for delta in deltas {
                let ImageDelta {
                    image: ImageData::Color(image),
                    options,
                    pos,
                } = delta;
                let size = image.resolution().map(|side| side as u32);
                let at = pos.unwrap_or_default().map(|side| side as u32);
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|of| of.to_array()).collect();
                self.set(id, size, at, pos.is_none(), options.magnification, &bytes);
            }
        }
    }

    /// Forgets the textures that egui does not need any more, once the frame is drawn.
    pub fn let_go(&mut self, changed: &mut TexturesDelta) {
        for id in changed.free.drain() {
            self.textures.remove(&id);
        }
    }

    /// Writes these texels into a texture from this place on; they are the `whole` of it, or a part.
    fn set(
        &mut self,
        id: TextureId,
        size: [u32; 2],
        at: [u32; 2],
        whole: bool,
        filter: TextureFilter,
        rgba: &[u8],
    ) {
        let extent = extent(size);
        if whole || !self.textures.contains_key(&id) {
            self.has_room(id, extent, filter);
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.textures[&id].texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: at[0],
                    y: at[1],
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * size[0]),
                rows_per_image: None,
            },
            extent,
        );
    }

    /// Has a texture of this size under this name: the one that is there, or a new one.
    fn has_room(&mut self, id: TextureId, size: wgpu::Extent3d, filter: TextureFilter) {
        let is_there = self.textures.get(&id);
        if is_there.is_none_or(|of| of.texture.size() != size) {
            let texture = self.texture(id, size, filter);
            self.textures.insert(id, texture);
        }
    }

    fn texture(&self, id: TextureId, size: wgpu::Extent3d, filter: TextureFilter) -> Texture {
        // Into that of the picture the GPU draws, and into the others the CPU writes.
        let filled = match id {
            PICTURE => wgpu::TextureUsages::RENDER_ATTACHMENT,
            _ => wgpu::TextureUsages::COPY_DST,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("window"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Light::FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | filled,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let filter = match filter {
            TextureFilter::Nearest => wgpu::FilterMode::Nearest,
            TextureFilter::Linear => wgpu::FilterMode::Linear,
        };
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("window"),
            mag_filter: filter,
            min_filter: filter,
            ..Default::default()
        });
        let view = texture.create_view(&Default::default());
        let bound = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("window"),
            layout: &self.for_a_texture,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Texture { texture, bound }
    }

    /// Shows a frame that is drawn.
    pub fn present(&self, frame: wgpu::SurfaceTexture) {
        self.queue.present(frame);
    }

    /// Draws a frame over black. What egui can also give, a part that the caller draws and a part that is cleared,
    /// the window of the engine does not use.
    pub fn paint(&mut self, target: Target<'_>, primitives: &[ClippedPrimitive]) {
        let [width, height] = target
            .size
            .map(|side| side as f32 / target.pixels_per_point);
        let points = [width, height, 0.0, 0.0].map(f32::to_le_bytes);
        self.queue
            .write_buffer(&self.points, 0, points.as_flattened());
        let meshes = primitives.iter().filter_map(|of| match &of.primitive {
            Primitive::Mesh(mesh) => Some((mesh, scissor(of.clip_rect, &target)?)),
            Primitive::Callback(_) | Primitive::Clear(_) => None,
        });
        let meshes: Vec<(&Mesh, [u32; 4])> = meshes.collect();
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        let mut parts = Vec::new();
        for (mesh, clip) in meshes {
            let (from, base) = (indices.len() as u32 / 4, vertices.len() / VERTEX);
            for of in &mesh.vertices {
                for x in [of.pos.x, of.pos.y, of.uv.x, of.uv.y] {
                    vertices.extend(x.to_le_bytes());
                }
                vertices.extend(of.color.to_array());
            }
            indices.extend(mesh.indices.iter().flat_map(|index| index.to_le_bytes()));
            let to = indices.len() as u32 / 4;
            parts.push((mesh.texture_id, clip, from..to, base as i32));
        }
        let buffer = |contents: &[u8], usage| filled(&self.device, &self.queue, contents, usage);
        let vertices = buffer(&vertices, wgpu::BufferUsages::VERTEX);
        let indices = buffer(&indices, wgpu::BufferUsages::INDEX);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("window"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target.view,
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
        pass.set_bind_group(0, &self.of_the_window, &[]);
        pass.set_vertex_buffer(0, vertices.slice(..));
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        for (texture, [x, y, width, height], indices, base) in parts {
            // A mesh whose texture went is not there any more either.
            let Some(texture) = self.textures.get(&texture) else {
                continue;
            };
            pass.set_scissor_rect(x, y, width, height);
            pass.set_bind_group(1, &texture.bound, &[]);
            pass.draw_indexed(indices, base, 0..1);
        }
        drop(pass);
        self.drawn = self.queue.submit([encoder.finish()]);
    }

    /// Whether the GPU still draws the last frame after this time.
    pub fn is_busy(&self, after: Duration) -> bool {
        let drawn = self.drawn.clone().map(|drawn| wgpu::PollType::Wait {
            submission_index: Some(drawn),
            timeout: Some(after),
        });
        let polled = drawn.map(|drawn| self.device.poll(drawn));
        matches!(polled, Some(Err(wgpu::PollError::Timeout)))
    }
}

fn extent([width, height]: [u32; 2]) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    }
}

/// The pixels of the target that lie in this part of the window, as their first column and row, width and height;
/// none where that is empty.
fn scissor(clip: egui::Rect, target: &Target<'_>) -> Option<[u32; 4]> {
    let side = |from: f32, to: f32, most: u32| {
        let pixel = |of: f32| ((of * target.pixels_per_point).round().max(0.0) as u32).min(most);
        let (from, to) = (pixel(from), pixel(to));
        (from < to).then(|| (from, to - from))
    };
    let (x, width) = side(clip.min.x, clip.max.x, target.size[0])?;
    let (y, height) = side(clip.min.y, clip.max.y, target.size[1])?;
    Some([x, y, width, height])
}
