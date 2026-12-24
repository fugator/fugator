//! `verify FILE...`: programs (`WxH@TICKS`, text, `----`) and those of the tests of the engine, each
//! computed by the walk and by the fast kernels, which are compared with `trace` step by step.
#[path = "../cpu.rs"] #[allow(dead_code)] mod cpu;
#[path = "/home/user/perf/engine/tests/shared/rasters.rs"] #[allow(dead_code)] mod rasters;
#[path = "/home/user/perf/engine/tests/shared/pools.rs"] #[allow(dead_code)] mod pools;
use fugator::{Outcome, Program, Recording, Size, run, run_on};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

fn main() {
    let mut all: Vec<(String, Size, usize)> = Vec::new();
    let of = Size::Of(7, 5);
    all.extend(rasters::all_programs().map(|p| (p, of, 6)));
    for side in ["", ":domain :gpu"] { all.extend(pools::programs(side).chain(pools::swapped(side)).chain(pools::heard(side)).map(|p| (p, of, 9))) }
    all.extend(pools::in_a_raster().map(|p| (p, of, 6)));
    println!("{} programs of the tests", all.len());
    for file in std::env::args().skip(1) {
        for block in std::fs::read_to_string(&file).unwrap().split("\n----\n") {
            let Some((head, text)) = block.trim_start().split_once('\n') else { continue };
            let (size, ticks) = head.split_once('@').unwrap_or((head, "4"));
            let size = Size::read(size).unwrap_or(Size::Unknown);
            all.push((text.to_string(), size, ticks.trim().parse().unwrap()));
        }
    }
    println!("{} programs", all.len());
    std::panic::set_hook(Box::new(|_| ()));
    let next = AtomicUsize::new(0);
    let c: [AtomicUsize; 8] = Default::default();
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let k = next.fetch_add(1, Relaxed);
        let Some((text, size, ticks)) = all.get(k) else { return };
        let program = Program { text, size: *size };
        let recording = Recording::of_block(text, *ticks);
        let walk = run(&program, &recording);
        let mut both = cpu::Both(cpu::Cpu { threads: 2, slow: 0, blocks: 0, hoist: k % 3 != 0 }, 0);
        let fast = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_on(&program, &recording, &mut both)));
        c[5].fetch_add(both.1, Relaxed); c[6].fetch_add(both.0.slow, Relaxed); c[7].fetch_add(both.0.blocks, Relaxed);
        match (walk, fast) {
            (_, Err(p)) => { c[0].fetch_add(1, Relaxed); let m = p.downcast_ref::<String>().cloned().unwrap_or_default(); println!("PANIC {}\n{text}\n", &m[..m.len().min(300)]) }
            (Outcome::Values { ticks: a, .. }, Ok(Outcome::Values { ticks: b, .. })) => {
                if format!("{a:?}") == format!("{b:?}") { c[1].fetch_add(1, Relaxed); } else { c[2].fetch_add(1, Relaxed); println!("DIFFERS\n{text}\n") }
            }
            (Outcome::Values { .. }, Ok(o)) => { c[3].fetch_add(1, Relaxed); if let Outcome::Stop { reason, .. } = o { println!("STOPS {reason}") } }
            _ => { c[4].fetch_add(1, Relaxed); }
        }
    }); });
    let c = c.map(|c| c.load(Relaxed));
    println!("same values {} | differ {} | panics {} | only the walk goes on {} | walk stops or error {}", c[1], c[2], c[0], c[3], c[4]);
    println!("{} rasters compared step by step, {} of {} blocks slow", c[5], c[6], c[7]);
}
