#![allow(dead_code)]
#[path = "../../plight/src/now.rs"]
mod now;
use fugator::{Texels, Value, picture::Picture};
use fugator_window::light::Light;
use std::time::Instant;
use wgpu::*;
const N: usize = 9;
struct T<'a> { d: &'a Device, q: &'a Queue }
impl T<'_> {
    fn time(&self, name: &str, mut f: impl FnMut()) {
        let mut all = vec![];
        let begin = Instant::now();
        for _ in 0..N {
            let s = Instant::now(); f(); let c = s.elapsed(); self.d.poll(PollType::wait_indefinitely()).unwrap();
            all.push((s.elapsed().as_micros(), c.as_micros()));
            if begin.elapsed().as_secs() > 12 { break; }
        }
        all.sort(); println!("  {name:58} {:>9} us, cpu {:>7}, least {:>9}", all[all.len() / 2].0, all[all.len() / 2].1, all[0].0);
    }
    fn pass(&self, v: &TextureView, p: &RenderPipeline, b: Option<&BindGroup>, corners: u32) {
        let mut e = self.d.create_command_encoder(&Default::default());
        { let mut r = e.begin_render_pass(&RenderPassDescriptor { color_attachments: &[Some(RenderPassColorAttachment { view: v, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } })], ..Default::default() });
          r.set_pipeline(p); if let Some(b) = b { r.set_bind_group(0, b, &[]); } r.draw(0..corners, 0..1); }
        self.q.submit([e.finish()]);
    }
    fn pipe(&self, code: &str) -> RenderPipeline {
        let m = self.d.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(code.into()) });
        self.d.create_render_pipeline(&RenderPipelineDescriptor { label: None, layout: None, vertex: VertexState { module: &m, entry_point: Some("v"), compilation_options: Default::default(), buffers: &[] }, primitive: Default::default(), depth_stencil: None, multisample: Default::default(), fragment: Some(FragmentState { module: &m, entry_point: Some("f"), compilation_options: Default::default(), targets: &[Some(TextureFormat::Rgba8Unorm.into())] }), multiview_mask: None, cache: None })
    }
    fn bind(&self, p: &RenderPipeline, r: &[BindingResource]) -> BindGroup {
        let e: Vec<_> = r.iter().enumerate().map(|(k, r)| BindGroupEntry { binding: k as u32, resource: r.clone() }).collect();
        self.d.create_bind_group(&BindGroupDescriptor { label: None, layout: &p.get_bind_group_layout(0), entries: &e })
    }
}
const ALL: &str = "@vertex fn v(@builtin(vertex_index) c: u32) -> @builtin(position) vec4f { return vec4f(select(-1.0, 3.0, c == 1), select(-1.0, 3.0, c == 2), 0.0, 1.0); }\n";
fn main() {
    println!("cores {}", std::thread::available_parallelism().unwrap());
    let mut a = vec![1.0f32; 4 << 20]; let s = Instant::now(); for r in 0..10 { for x in a.iter_mut() { *x = *x * 0.99 + r as f32; } } println!("the CPU over 16 MB ten times: {} us {}", s.elapsed().as_micros(), a[5]);
    let i = Instance::default();
    for ad in fugator_gpu::wait(i.enumerate_adapters(Backends::PRIMARY)) {
        println!("== {:?}", ad.get_info());
        let (d, q) = fugator_gpu::wait(ad.request_device(&DeviceDescriptor { required_limits: ad.limits(), ..Default::default() })).unwrap();
        let t = T { d: &d, q: &q };
        let (w, h) = (1280u32, 720u32);
        let tex = |f: TextureFormat, u: TextureUsages| d.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: f, usage: u, view_formats: &[], texture_binding_view_dimension: None });
        let target = tex(TextureFormat::Rgba8Unorm, TextureUsages::RENDER_ATTACHMENT);
        let v = target.create_view(&Default::default());
        let bytes = (w * h * 4) as usize;
        let data: Vec<u8> = (0..bytes).map(|k| (k * 7) as u8).collect();
        let buf = |u: BufferUsages| d.create_buffer(&BufferDescriptor { label: None, size: bytes as u64, usage: u, mapped_at_creation: false });
        let store = buf(BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC);
        t.time("nothing submitted", || { q.submit([]); });
        t.time("write_buffer 3.6 MB", || { q.write_buffer(&store, 0, &data); q.submit([]); });
        t.time("write_buffer 0.36 MB", || { q.write_buffer(&store, 0, &data[..bytes / 10 / 4 * 4]); q.submit([]); });
        let up = buf(BufferUsages::MAP_WRITE | BufferUsages::COPY_SRC);
        t.time("copy 3.6 MB from a mapped buffer, unwritten", || { let mut e = d.create_command_encoder(&Default::default()); e.copy_buffer_to_buffer(&up, 0, &store, 0, bytes as u64); q.submit([e.finish()]); });
        let other = buf(BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC);
        t.time("copy 3.6 MB from buffer to buffer", || { let mut e = d.create_command_encoder(&Default::default()); e.copy_buffer_to_buffer(&store, 0, &other, 0, bytes as u64); q.submit([e.finish()]); });
        let image = tex(TextureFormat::Rgba8Unorm, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        let write = |data: &[u8]| q.write_texture(image.as_image_copy(), data, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None }, Extent3d { width: w, height: h, depth_or_array_layers: 1 });
        t.time("write_texture rgba8 3.6 MB", || { write(&data); q.submit([]); });
        let flat = t.pipe(&format!("{ALL}@fragment fn f() -> @location(0) vec4f {{ return vec4f(0.5); }}"));
        t.time("clear only", || t.pass(&v, &flat, None, 0));
        t.time("all pixels, one colour", || t.pass(&v, &flat, None, 3));
        let load = t.pipe(&format!("@group(0) @binding(0) var t: texture_2d<f32>;\n{ALL}@fragment fn f(@builtin(position) p: vec4f) -> @location(0) vec4f {{ return textureLoad(t, vec2i(p.xy), 0); }}"));
        let b = t.bind(&load, &[BindingResource::TextureView(&image.create_view(&Default::default()))]);
        t.time("all pixels, textureLoad", || t.pass(&v, &load, Some(&b), 3));
        let read = t.pipe(&format!("@group(0) @binding(0) var<storage, read> a: array<u32>;\n{ALL}@fragment fn f(@builtin(position) p: vec4f) -> @location(0) vec4f {{ let k = u32(p.y) * 1280 + u32(p.x); return vec4f(f32(a[k] >> 24) / 255.0); }}"));
        let b = t.bind(&read, &[store.as_entire_binding()]);
        t.time("all pixels, a storage buffer of 3.6 MB", || t.pass(&v, &read, Some(&b), 3));
        let few = t.pipe(&format!("@group(0) @binding(0) var<storage, read> a: array<u32>;\n{ALL}@fragment fn f(@builtin(position) p: vec4f) -> @location(0) vec4f {{ let k = u32(p.x) & 255; return vec4f(f32(a[k] >> 24) / 255.0); }}"));
        let b = t.bind(&few, &[store.as_entire_binding()]);
        t.time("all pixels, always the same 1 KB of it", || t.pass(&v, &few, Some(&b), 3));
        let made = t.pipe("struct O { @builtin(position) p: vec4f, @location(0) c: vec4f }\n@vertex fn v(@builtin(vertex_index) i: u32) -> O { let k = i / 3; let c = i % 3; let x = f32(k % 128) / 64.0 - 1.0; let y = f32(k / 128) / 48.0 - 1.0; return O(vec4f(x + select(0.0, 0.01, c == 1), y + select(0.0, 0.01, c == 2), 0.0, 1.0), vec4f(0.3)); }\n@fragment fn f(o: O) -> @location(0) vec4f { return o.c; }");
        t.time("12 000 small triangles", || t.pass(&v, &made, None, 36000));
        let shown = tex(Light::FORMAT, TextureUsages::RENDER_ATTACHMENT); let sv = shown.create_view(&Default::default());
        let ch = |s: u32| Texels::Float((0..w * h).map(|k| ((k.wrapping_mul(2654435761).wrapping_add(s) >> 12) & 1023) as f32 / 900.0).collect());
        let grey = Picture::of(&Value::Raster { size: vec![w, h], texels: ch(3) }).unwrap();
        let colour = Picture::of(&Value::Raster { size: vec![w, h], texels: Texels::Vector(vec![ch(1), ch(7), ch(99), ch(5)]) }).unwrap();
        for (name, p) in [("grey", &grey), ("colour", &colour)] {
            let mut l = Light::new(&d, &q); let mut o = now::Light::new(&d, &q);
            t.time(&format!("light {name} before"), || o.shows(&d, &q, p, &sv));
            t.time(&format!("light {name} after"), || l.shows(&d, &q, p, &sv));
            let s = Instant::now(); let n = p.rgba().len(); println!("  by the CPU {} us {n}", s.elapsed().as_micros());
        }
    }
}
