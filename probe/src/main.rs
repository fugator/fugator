// Scratch, never to be merged: the operators on 2^20 pairs, on every device wgpu finds, against the CPU.
use wgpu::util::DeviceExt;

const N: usize = 1 << 20;

/// Waits for a future with the standard library alone.
fn block_on<F: Future>(future: F) -> F::Output {
    struct Unpark(std::thread::Thread);
    impl std::task::Wake for Unpark { fn wake(self: std::sync::Arc<Self>) { self.0.unpark() } }
    let waker = std::sync::Arc::new(Unpark(std::thread::current())).into();
    let mut context = std::task::Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) { return value }
        std::thread::park();
    }
}

type Zero = fn(f32) -> f32;     // what becomes of a number on the way in, between and out: itself, or zero when it is subnormal
fn keep(x: f32) -> f32 { x }
fn flush(x: f32) -> f32 { if x.is_subnormal() { 0f32.copysign(x) } else { x } }

fn main() {
    let instance = wgpu::Instance::default();
    let adapters = block_on(instance.enumerate_adapters(wgpu::Backends::PRIMARY));
    println!("{} adapters", adapters.len());
    for adapter in &adapters { on(adapter); }
}

fn on(adapter: &wgpu::Adapter) {
    let info = adapter.get_info();
    println!("\n## {} ({:?}, {:?}, {} {})", info.name, info.backend, info.device_type, info.driver, info.driver_info);
    let (device, queue) = match block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())) { Ok(both) => both, Err(e) => { println!("no device: {e}"); return } };

    let mut s: u64 = 0x9E3779B97F4A7C15;
    let mut next = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 16) as u32 };
    let edge_i: [i32; 13] = [i32::MIN, i32::MIN + 1, -46341, -7, -2, -1, 0, 1, 2, 7, 65536, i32::MAX - 1, i32::MAX];
    let edge_f: [f32; 14] = [0.0, -0.0, 1.0, -1.0, 0.1, 0.3, 0.5, 5.0, 1e-38, 1e-45, f32::MAX, f32::MIN, f32::MIN_POSITIVE, 16777217.0];
    let ints: Vec<[u32; 3]> = (0..N).map(|i| {
        if i < 13 * 13 { [edge_i[i / 13] as u32, edge_i[i % 13] as u32, 3] }
        else if i % 2 == 0 { [next(), next(), next()] } else { [next(), next() >> 20, next()] }
    }).collect();
    // Floats of three kinds: edges, any finite bits, and numbers between -10 and 10.
    let floats: Vec<[u32; 3]> = (0..N).map(|i| {
        let mut any = || loop { let b = next(); if f32::from_bits(b).is_finite() { break b } };
        if i < 196 { [edge_f[i / 14].to_bits(), edge_f[i % 14].to_bits(), 0.1f32.to_bits()] }
        else if i % 2 == 0 { [any(), any(), any()] }
        else { [0; 3].map(|_| ((any() >> 8) as f32 / (1 << 24) as f32 * 20.0 - 10.0).to_bits()) }
    }).collect();

    let f = f32::from_bits;
    type Cpu = Box<dyn Fn([u32; 3], Zero) -> u32>;
    let cases: Vec<(&str, bool, &str, Cpu)> = vec![
        ("Int +", false, "bitcast<u32>(bitcast<i32>(a) + bitcast<i32>(b))", Box::new(|[a, b, _], _| a.wrapping_add(b))),
        ("Int -", false, "bitcast<u32>(bitcast<i32>(a) - bitcast<i32>(b))", Box::new(|[a, b, _], _| a.wrapping_sub(b))),
        ("Int *", false, "bitcast<u32>(bitcast<i32>(a) * bitcast<i32>(b))", Box::new(|[a, b, _], _| a.wrapping_mul(b))),
        ("Int / plain", false, "bitcast<u32>(bitcast<i32>(a) / bitcast<i32>(b))", Box::new(|[a, b, _], _| if b == 0 { 0 } else { (a as i32).wrapping_div(b as i32) as u32 })),
        ("Int / guarded", false, "select(bitcast<u32>(bitcast<i32>(a) / bitcast<i32>(b)), 0u, b == 0u)", Box::new(|[a, b, _], _| if b == 0 { 0 } else { (a as i32).wrapping_div(b as i32) as u32 })),
        ("Int mod guarded", false, "select(bitcast<u32>(bitcast<i32>(a) % bitcast<i32>(b)), 0u, b == 0u)", Box::new(|[a, b, _], _| if b == 0 { 0 } else { (a as i32).wrapping_rem(b as i32) as u32 })),
        ("Int <", false, "u32(bitcast<i32>(a) < bitcast<i32>(b))", Box::new(|[a, b, _], _| ((a as i32) < (b as i32)) as u32)),
        ("Float +", true, "bitcast<u32>(bitcast<f32>(a) + bitcast<f32>(b))", Box::new(move |[a, b, _], z| z(z(f(a)) + z(f(b))).to_bits())),
        ("Float -", true, "bitcast<u32>(bitcast<f32>(a) - bitcast<f32>(b))", Box::new(move |[a, b, _], z| z(z(f(a)) - z(f(b))).to_bits())),
        ("Float *", true, "bitcast<u32>(bitcast<f32>(a) * bitcast<f32>(b))", Box::new(move |[a, b, _], z| z(z(f(a)) * z(f(b))).to_bits())),
        ("Float /", true, "bitcast<u32>(bitcast<f32>(a) / bitcast<f32>(b))", Box::new(move |[a, b, _], z| z(z(f(a)) / z(f(b))).to_bits())),
        ("Float mod %", true, "bitcast<u32>(bitcast<f32>(a) % bitcast<f32>(b))", Box::new(move |[a, b, _], z| z(z(f(a)) % z(f(b))).to_bits())),
        ("Float <", true, "u32(bitcast<f32>(a) < bitcast<f32>(b))", Box::new(move |[a, b, _], z| (z(f(a)) < z(f(b))) as u32)),
        ("Float =", true, "u32(bitcast<f32>(a) == bitcast<f32>(b))", Box::new(move |[a, b, _], z| (z(f(a)) == z(f(b))) as u32)),
        ("a*b+c two steps", true, "bitcast<u32>(bitcast<f32>(a) * bitcast<f32>(b) + bitcast<f32>(c))", Box::new(move |[a, b, c], z| z(z(z(f(a)) * z(f(b))) + z(f(c))).to_bits())),
        ("sqrt", true, "bitcast<u32>(sqrt(abs(bitcast<f32>(a))))", Box::new(move |[a, _, _], z| z(z(f(a)).abs().sqrt()).to_bits())),
        ("floor", true, "bitcast<u32>(floor(bitcast<f32>(a)))", Box::new(move |[a, _, _], z| z(z(f(a)).floor()).to_bits())),
    ];
    for (name, float, expression, cpu) in &cases {
        let input = if *float { &floats } else { &ints };
        let began = std::time::Instant::now();
        let given = run(&device, &queue, expression, input);
        let took = began.elapsed();
        let (mut off, mut subnormal, mut beyond, mut flushed, mut worst, mut first) = (0, 0, 0, 0, 0u32, None);
        for (x, &g) in input.iter().zip(&given) {
            let want = cpu(*x, keep);
            if *float && cpu(*x, flush) != g { flushed += 1; }
            if want == g { continue; }
            if *float && !name.ends_with('<') && !name.ends_with('=') {
                let (w, v) = (f(want), f(g));
                if !w.is_finite() { beyond += 1; continue; }
                if w.is_subnormal() || w == 0.0 || x.iter().any(|&b| f(b).is_subnormal()) { subnormal += 1; continue; }
                let order = |b: u32| if b >> 31 == 1 { -((b & 0x7fff_ffff) as i64) } else { b as i64 };
                worst = worst.max((order(want) - order(g)).unsigned_abs().min(u32::MAX as u64) as u32);
                if first.is_none() { first = Some(format!("{:?} -> cpu {w:?} gpu {v:?}", x.map(f))); }
            } else if first.is_none() { first = Some(format!("{x:?} -> cpu {want} gpu {g}")); }
            off += 1;
        }
        println!("{name:16} other bits {off:7} (worst {worst} ulp), subnormal or zero {subnormal:6}, cpu not finite {beyond:6}, other than a cpu that flushes {flushed:6}, {took:?} {}", first.unwrap_or_default());
    }
}

fn run(device: &wgpu::Device, queue: &wgpu::Queue, expression: &str, input: &[[u32; 3]]) -> Vec<u32> {
    let shader = format!("@group(0) @binding(0) var<storage, read> x: array<u32>;
@group(0) @binding(1) var<storage, read_write> y: array<u32>;
@compute @workgroup_size(256) fn main(@builtin(global_invocation_id) id: vec3u) {{
  let a = x[3u * id.x]; let b = x[3u * id.x + 1u]; let c = x[3u * id.x + 2u];
  y[id.x] = {expression};
}}");
    let bytes: Vec<u8> = input.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
    let size = (input.len() * 4) as u64;
    let x = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: &bytes, usage: wgpu::BufferUsages::STORAGE });
    let y = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(shader.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &[
        wgpu::BindGroupEntry { binding: 0, resource: x.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: y.as_entire_binding() }] });
    let mut encoder = device.create_command_encoder(&Default::default());
    { let mut pass = encoder.begin_compute_pass(&Default::default()); pass.set_pipeline(&pipeline); pass.set_bind_group(0, &group, &[]); pass.dispatch_workgroups((input.len() / 256) as u32, 1, 1); }
    encoder.copy_buffer_to_buffer(&y, 0, &back, 0, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("polled");
    back.slice(..).get_mapped_range().expect("a range").chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect()
}
