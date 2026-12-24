//! Whole ticks of programs, timed. `bench [--gpu] [--sum] [--ticks n] [--warm n] [--size WxH] FILE...`
//! With --sum it prints a sum over the bits of every value of every tick instead of times.
mod cpu;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::ControlFlow;
use std::time::Instant;

use fugator::{Outcome, Program, Recording, Size, Texels, Tick, Value, run_each};

fn sum(v: &Value, h: &mut DefaultHasher) {
    match v {
        Value::Raster { size, texels } => {
            size.hash(h);
            match texels {
                Texels::Float(f) => f.iter().for_each(|x| x.to_bits().hash(h)),
                Texels::Int(f) => f.hash(h),
                Texels::Bool(f) => f.hash(h),
                Texels::Others(o) => o.iter().for_each(|v| sum(v, h)),
            }
        }
        Value::Float(x) => x.to_bits().hash(h),
        Value::List(l) => { l.len().hash(h); l.iter().for_each(|v| sum(v, h)) }
        Value::Vector(l) => l.iter().for_each(|v| sum(v, h)),
        Value::Pool { places, .. } => places.iter().for_each(|p| match p { Some(v) => sum(v, h), None => 7u8.hash(h) }),
        Value::Record { fields, .. } => fields.iter().for_each(|(_, v)| sum(v, h)),
        other => format!("{other:?}").hash(h),
    }
}

fn main() {
    let mut how = 0u8;
    let (mut fast, mut both, mut threads, mut hoist) = (false, false, 4usize, true);
    let (mut gpu, mut sums, mut ticks, mut warm, mut size) = (false, false, 120usize, 10usize, Size::Of(640, 360));
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--gpu" => gpu = true,
            "--how" => how = args.next().unwrap().parse().unwrap(),
            "--sum" => sums = true,
            "--fast" => fast = true,
            "--both" => both = true,
            "--no-hoist" => hoist = false,
            "--threads" => threads = args.next().unwrap().parse().unwrap(),
            "--ticks" => ticks = args.next().unwrap().parse().unwrap(),
            "--warm" => warm = args.next().unwrap().parse().unwrap(),
            "--size" => size = Size::read(&args.next().unwrap()).unwrap(),
            _ => files.push(a),
        }
    }
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let name = std::path::Path::new(&file).file_stem().unwrap().to_string_lossy().to_string();
        let recording = Recording::of_block(&text, ticks + warm);
        let mut times: Vec<f64> = Vec::new();
        let mut h = DefaultHasher::new();
        let begun = Instant::now();
        let mut last = begun;
        let mut first = 0.0;
        let mut n = 0;
        #[cfg(feature = "gpu")]
        let mut phases: Vec<Vec<f64>> = vec![Vec::new(); 14];
        let mut each = |t: Tick| {
            let ms = last.elapsed().as_secs_f64() * 1e3;
            if n == 0 { first = ms }
            #[cfg(feature = "gpu")]
            { let of = fugator_gpu::phases::take(); if n >= warm { for (a, b) in phases.iter_mut().zip(of) { a.push(b) } } }
            if n >= warm { times.push(ms) }
            n += 1;
            if sums {
                if let Some(v) = &t.value { sum(v, &mut h) }
                for e in &t.effects { e.target.hash(&mut h); sum(&e.value, &mut h) }
            }
            drop(t);
            last = Instant::now();
            ControlFlow::Continue(())
        };
        #[cfg(feature = "gpu")]
        let mut card = gpu.then(|| { let mut g = fugator_gpu::Gpu::best(|_| ()).unwrap(); g.how = how; g });
        #[cfg(feature = "gpu")]
        let device = card.as_mut().map(|g| g as &mut (dyn fugator::kernel::Device + 'static));
        #[cfg(not(feature = "gpu"))]
        let device: Option<&mut (dyn fugator::kernel::Device + 'static)> = { assert!(!gpu); None };
        let mut quick = cpu::Cpu { threads, slow: 0, blocks: 0, hoist };
        let mut pair = cpu::Both(cpu::Cpu { threads, slow: 0, blocks: 0, hoist }, 0);
        let device = if fast { Some(&mut quick as &mut (dyn fugator::kernel::Device + 'static)) } else if both { Some(&mut pair as _) } else { device };
        let outcome = run_each(&Program { text: &text, size }, &recording, device, &mut each);
        if fast && quick.slow > 0 { println!("   {} of {} blocks step by step", quick.slow, quick.blocks) }
        if both { println!("   {} rasters alike, {} of {} blocks step by step", pair.1, pair.0.slow, pair.0.blocks) }
        match outcome {
            Outcome::Values { .. } => {}
            Outcome::Error { findings } => { println!("{name:28} ERROR {findings:?}"); continue }
            Outcome::Stop { reason, .. } => { println!("{name:28} STOP after {n}: {reason}"); continue }
        }
        if sums { println!("{name:28} {:016x}", h.finish()); continue }
        times.sort_by(f64::total_cmp);
        let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize];
        println!("{name:28} min {:9.3}  median {:9.3}  p95 {:9.3}  max {:9.3} ms   first {:8.2} ms", times[0], at(0.5), at(0.95), at(1.0), first);
        #[cfg(feature = "gpu")]
        if gpu {
            let mut all = 0.0;
            for (k, of) in phases.iter_mut().enumerate() {
                of.sort_by(f64::total_cmp);
                let m = of[of.len() / 2];
                if k < 9 { all += m / 1e6 }
                println!("    {:18} {:10.3}{}", fugator_gpu::phases::NAMES[k], if k < 11 { m / 1e6 } else { m }, if k < 11 { " ms" } else { "" });
            }
            println!("    {:18} {:10.3} ms", "rest (CPU)", at(0.5) - all);
        }
    }
}
