#![allow(dead_code)]
mod now;
use fugator::{Texels, Value, picture::Picture};
use fugator_window::light::Light;
use std::time::Instant;
fn main() {
    let i = wgpu::Instance::default();
    for a in fugator_gpu::wait(i.enumerate_adapters(wgpu::Backends::PRIMARY)) {
        println!("== {} {:?}", a.get_info().name, a.get_info().backend);
        let (d, q) = fugator_gpu::wait(a.request_device(&wgpu::DeviceDescriptor { required_limits: a.limits(), ..Default::default() })).unwrap();
        for (w, h) in [(1280u32, 720u32), (1920, 1080)] {
            let ch = |s: u32| Texels::Float((0..w * h).map(|k| ((k.wrapping_mul(2654435761).wrapping_add(s) >> 12) & 1023) as f32 / 900.0).collect());
            let grey = Picture::of(&Value::Raster { size: vec![w, h], texels: ch(3) }).unwrap();
            let colour = Picture::of(&Value::Raster { size: vec![w, h], texels: Texels::Vector(vec![ch(1), ch(7), ch(99), ch(5)]) }).unwrap();
            for (name, p) in [("grey", &grey), ("colour", &colour)] {
                let t = d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: Light::FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[], texture_binding_view_dimension: None });
                let v = t.create_view(&Default::default());
                let mut l = Light::new(&d, &q);
                let mut o = now::Light::new(&d, &q);
                let mut time = |f: &mut dyn FnMut()| { let mut all = vec![]; for _ in 0..30 { let s = Instant::now(); f(); let c = s.elapsed(); d.poll(wgpu::PollType::wait_indefinitely()).unwrap(); all.push((s.elapsed().as_micros(), c.as_micros())); } all.sort(); all[15] };
                let before = time(&mut || o.shows(&d, &q, p, &v));
                let after = time(&mut || l.shows(&d, &q, p, &v));
                let s = Instant::now(); let n = p.rgba().len(); let cpu = s.elapsed().as_micros();
                println!("{w}x{h} {name}: before {before:?} us, after {after:?} us (median, with what the CPU does of it); by the CPU alone {cpu} us {n}");
            }
        }
    }
}
