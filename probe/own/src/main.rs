//! own gpu|cpu FILE WxH TICKS: how long the thread of the tick runs itself for a tick, from the 11th on.
use fugator::kernel::Device;
use fugator::typeface::Faces;
use fugator::{Program, Recording, Size, run_each};
use std::ops::ControlFlow;
#[cfg(feature = "mi")]
#[global_allocator]
static OF_ALL: mimalloc::MiMalloc = mimalloc::MiMalloc;
/// In nanoseconds.
#[cfg(target_os = "linux")]
fn ran() -> f64 { std::fs::read_to_string("/proc/thread-self/schedstat").unwrap().split(' ').next().unwrap().parse().unwrap() }
#[cfg(windows)]
fn ran() -> f64 {
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetCurrentThread() -> isize; fn QueryThreadCycleTime(of: isize, to: *mut u64) -> i32; }
    fn cycles() -> f64 { let mut n = 0; assert!(unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut n) } != 0); n as f64 }
    static EACH: OnceLock<f64> = OnceLock::new();
    let each = EACH.get_or_init(|| {
        (0..5).map(|_| {
            let (from, begun) = (cycles(), Instant::now());
            while begun.elapsed() < Duration::from_millis(100) {}
            begun.elapsed().as_nanos() as f64 / (cycles() - from)
        }).fold(f64::INFINITY, f64::min)
    });
    cycles() * each
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let (w, h) = args[2].split_once('x').unwrap();
    let size = Size::Of(w.parse().unwrap(), h.parse().unwrap());
    let ticks: usize = args[3].parse().unwrap();
    let mut gpu = (args[0] == "gpu").then(|| fugator_gpu::Gpu::best(|_| ()).unwrap().that_waits());
    let mut all = Vec::new();
    ran();
    run_each(&Program { text: &text, size }, &Faces::default(), &Recording::of_block(&text, ticks),
        gpu.as_mut().map(|gpu| gpu as &mut (dyn Device + 'static)), &mut |_| { all.push(ran()); ControlFlow::Continue(()) });
    let mut each: Vec<f64> = all.windows(2).skip(10).map(|w| (w[1] - w[0]) / 1e6).collect();
    each.sort_by(f64::total_cmp);
    let of = if cfg!(feature = "mi") { "mimalloc" } else { "system  " };
    let most = std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find(|l| l.starts_with("VmHWM")).map(str::to_string));
    println!("{of} {} {} {}: {} ticks, middle {:.3} ms, mean {:.3} ms {}", args[0], args[1].rsplit('/').next().unwrap(), args[2], all.len(), each[each.len() / 2],
        each.iter().sum::<f64>() / each.len() as f64, most.unwrap_or_default());
}
