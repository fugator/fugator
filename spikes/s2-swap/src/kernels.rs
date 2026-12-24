//! Kernel files: the WGSL template, writing the files, compiling one file (with timings), the watcher thread and the
//! automatic editor.

use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

pub fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

pub fn kernel_path(dir: &Path, i: u32) -> PathBuf {
    dir.join(format!("k{i:03}.wgsl"))
}

/// WGSL of kernel `i` of `n`. It updates only particles START..END of the buffer; `gain` and `salt` are the constants
/// a rewrite changes. `salt` is added to the acceleration multiplied by `params.pad0`, which the program always
/// writes as 0: it changes the SPIR-V of the kernel (naga cannot fold it away) and nothing the kernel computes.
/// The start sources use `salt` 0. All kernels use the same bindings.
pub fn source(i: u32, n: u32, particles: u32, gain: f32, salt: u32) -> String {
    let start = (i as u64 * particles as u64 / n as u64) as u32;
    let end = ((i as u64 + 1) * particles as u64 / n as u64) as u32;
    format!(
        "// kernel {i} of {n}
struct Params {{ dt: f32, time: f32, pad0: f32, pad1: f32 }}
@group(0) @binding(0) var<storage, read_write> particles: array<vec4<f32>>;
@group(0) @binding(1) var<uniform> params: Params;
const START: u32 = {start}u;
const END: u32 = {end}u;
const GAIN: f32 = {gain:.3};
const SALT: u32 = {salt}u;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {{
    let i = START + gid.x;
    if (i >= END) {{ return; }}
    let p = particles[i];
    let a = vec2<f32>(-p.y, p.x) * GAIN - p.xy * 0.1 + vec2<f32>(f32(SALT) * params.pad0);
    var v = p.zw + a * params.dt;
    var q = p.xy + v * params.dt;
    if (abs(q.x) > 1.0) {{ v.x = -v.x; q.x = clamp(q.x, -1.0, 1.0); }}
    if (abs(q.y) > 1.0) {{ v.y = -v.y; q.y = clamp(q.y, -1.0, 1.0); }}
    particles[i] = vec4<f32>(q, v);
}}
"
    )
}

/// Writes through a temporary file and a rename, so the watcher never reads half a file.
pub fn write_file(path: &Path, text: impl AsRef<[u8]>) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text.as_ref())?;
    std::fs::rename(&tmp, path)
}

pub fn write_all(dir: &Path, n: u32, particles: u32) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for i in 0..n {
        write_file(&kernel_path(dir, i), source(i, n, particles, 0.5, 0))?;
    }
    Ok(())
}

/// Times of the CPU part for one file, in milliseconds.
#[derive(Default, Clone, Copy)]
pub struct CpuTimes {
    pub read: f64,
    pub parse: f64,
    pub validate: f64,
    pub spirv: f64,
}

/// Reads, parses, validates and writes SPIR-V with naga, timing each step.
pub fn naga_steps(path: &Path) -> Result<(String, CpuTimes), String> {
    let t = Instant::now();
    let text = std::fs::read_to_string(path).map_err(|e| format!("read: {e}"))?;
    let read = ms(t.elapsed());
    let t = Instant::now();
    let module = naga::front::wgsl::parse_str(&text).map_err(|e| format!("parse: {e}"))?;
    let parse = ms(t.elapsed());
    let t = Instant::now();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| format!("validate: {e:?}"))?;
    let validate = ms(t.elapsed());
    let t = Instant::now();
    let words =
        naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
            .map_err(|e| format!("spirv: {e}"))?;
    let spirv = ms(t.elapsed());
    std::hint::black_box(words);
    Ok((
        text,
        CpuTimes {
            read,
            parse,
            validate,
            spirv,
        },
    ))
}

/// `--cpu-only`: naga on every kernel, `repeat` times.
pub fn cpu_only(dir: &Path, n: u32, particles: u32, repeat: u32) -> Result<(), String> {
    write_all(dir, n, particles).map_err(|e| format!("cannot write kernels: {e}"))?;
    println!(
        "cpu-only: {n} kernels in {}, {repeat} repetitions (steps summed over all kernels per repetition)",
        dir.display()
    );
    println!("rep, read_ms, parse_ms, validate_ms, spirv_ms, total_ms");
    let mut totals = Vec::new();
    for rep in 0..repeat {
        let mut sum = CpuTimes::default();
        for i in 0..n {
            let (_, t) = naga_steps(&kernel_path(dir, i))?;
            sum.read += t.read;
            sum.parse += t.parse;
            sum.validate += t.validate;
            sum.spirv += t.spirv;
        }
        let total = sum.read + sum.parse + sum.validate + sum.spirv;
        println!(
            "{rep}, {:.3}, {:.3}, {:.3}, {:.3}, {total:.3}",
            sum.read, sum.parse, sum.validate, sum.spirv
        );
        totals.push(total);
    }
    totals.sort_by(f64::total_cmp);
    if !totals.is_empty() {
        let mean = totals.iter().sum::<f64>() / totals.len() as f64;
        println!(
            "total per repetition: min {:.3} ms, median {:.3} ms, mean {mean:.3} ms, max {:.3} ms; per kernel at the median: {:.4} ms",
            totals[0],
            totals[totals.len() / 2],
            totals[totals.len() - 1],
            totals[totals.len() / 2] / n as f64
        );
    }
    Ok(())
}

/// One batch of compiled kernels, on its way from the watcher to the render loop.
pub struct Swap {
    pub files: Vec<u32>,
    pub pipelines: Vec<(u32, wgpu::ComputePipeline)>,
    pub save: Instant,
    pub detected: Instant,
    /// The batch is complete: one scan found nothing new. `closed - detected` is the wait of the program.
    pub closed: Instant,
    pub sent: Instant,
    pub times: CpuTimes,
    pub module_ms: f64,
    pub pipeline_ms: f64,
    /// Files of the batch whose source text this run had compiled before (at start or in an earlier swap).
    pub seen_before: u32,
}

/// The pieces of the GPU the compile step needs (all cheap to clone).
#[derive(Clone)]
pub struct Compiler {
    pub device: wgpu::Device,
    pub layout: wgpu::PipelineLayout,
    pub cache: Option<wgpu::PipelineCache>,
    /// Hashes of every source text compiled in this run.
    pub seen: Arc<Mutex<HashSet<u64>>>,
}

impl Compiler {
    /// Reads the file, then `create_shader_module` and `create_compute_pipeline` on this thread.
    pub fn build(
        &self,
        path: &Path,
    ) -> Result<(wgpu::ComputePipeline, CpuTimes, f64, f64, bool), String> {
        // Only the read is timed here: parse, validate and SPIR-V happen inside the two wgpu calls below, and a
        // second pass by naga would count them twice (naga alone is timed by --cpu-only).
        let t = Instant::now();
        let text = std::fs::read_to_string(path).map_err(|e| format!("read: {e}"))?;
        let times = CpuTimes {
            read: ms(t.elapsed()),
            ..CpuTimes::default()
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        let seen_before = !self
            .seen
            .lock()
            .map_err(|_| "seen set poisoned".to_string())?
            .insert(hasher.finish());
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let t = Instant::now();
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: path.file_name().and_then(|s| s.to_str()),
                source: wgpu::ShaderSource::Wgsl(text.into()),
            });
        let module_ms = ms(t.elapsed());
        let t = Instant::now();
        let pipeline = self
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: path.file_name().and_then(|s| s.to_str()),
                layout: Some(&self.layout),
                module: &module,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: self.cache.as_ref(),
            });
        let pipeline_ms = ms(t.elapsed());
        match pollster::block_on(scope.pop()) {
            Some(e) => Err(format!("wgpu: {e}")),
            None => Ok((pipeline, times, module_ms, pipeline_ms, seen_before)),
        }
    }
}

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// What the watcher thread needs besides the compiler.
pub struct WatchCfg {
    pub dir: PathBuf,
    pub n: u32,
    pub poll: Duration,
    pub stop: Arc<AtomicBool>,
    pub errors: Arc<std::sync::atomic::AtomicU32>,
}

/// Polls the modification times; compiles changed files as one batch and sends it. Compile time is counted from
/// `closed`, the wait for more files is its own number.
pub fn watcher(cfg: WatchCfg, compiler: Compiler, tx: Sender<Swap>) {
    let WatchCfg {
        dir,
        n,
        poll,
        stop,
        errors,
    } = cfg;
    let mut seen: Vec<Option<SystemTime>> = (0..n).map(|i| mtime(&kernel_path(&dir, i))).collect();
    let scan = |seen: &mut Vec<Option<SystemTime>>| -> Vec<(u32, SystemTime)> {
        let mut changed = Vec::new();
        for i in 0..n {
            let m = mtime(&kernel_path(&dir, i));
            if m != seen[i as usize] {
                seen[i as usize] = m;
                if let Some(m) = m {
                    changed.push((i, m));
                }
            }
        }
        changed
    };
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(poll);
        let mut changed = scan(&mut seen);
        if changed.is_empty() {
            continue;
        }
        let detected = Instant::now();
        // The batch ends when one scan finds nothing new, so the program waits one poll after the last file.
        loop {
            std::thread::sleep(poll);
            let more = scan(&mut seen);
            if more.is_empty() {
                break;
            }
            changed.extend(more);
        }
        let closed = Instant::now();
        changed.sort_by_key(|c| c.0);
        changed.dedup_by_key(|c| c.0);
        let now_sys = SystemTime::now();
        let save = changed
            .iter()
            .filter_map(|(_, m)| now_sys.duration_since(*m).ok())
            .max()
            .map_or(detected, |age| {
                Instant::now().checked_sub(age).unwrap_or(detected)
            });
        let mut swap = Swap {
            files: Vec::new(),
            pipelines: Vec::new(),
            save,
            detected,
            closed,
            sent: closed,
            times: CpuTimes::default(),
            module_ms: 0.0,
            pipeline_ms: 0.0,
            seen_before: 0,
        };
        for (i, _) in changed {
            match compiler.build(&kernel_path(&dir, i)) {
                Ok((p, t, module_ms, pipeline_ms, seen)) => {
                    swap.seen_before += seen as u32;
                    swap.files.push(i);
                    swap.pipelines.push((i, p));
                    swap.times.read += t.read;
                    swap.module_ms += module_ms;
                    swap.pipeline_ms += pipeline_ms;
                }
                Err(e) => {
                    errors.fetch_add(1, Ordering::Relaxed);
                    eprintln!("kernel {i} does not compile, the old one keeps running: {e}");
                }
            }
        }
        if !swap.pipelines.is_empty() {
            swap.sent = Instant::now();
            if tx.send(swap).is_err() {
                return;
            }
        }
    }
}

pub struct EditCfg {
    pub dir: PathBuf,
    pub n: u32,
    pub particles: u32,
    pub first: f64,
    pub every: f64,
    pub count: u32,
    pub nonce: u32,
}

/// `--auto-edit-every`: rewrites `count` files with a changed constant, so nobody needs the keyboard.
pub fn auto_edit(cfg: EditCfg, stop: Arc<AtomicBool>) {
    let EditCfg {
        dir,
        n,
        particles,
        first,
        every,
        count,
        nonce,
    } = cfg;
    let sleep_until = |secs: f64| {
        let end = Instant::now() + Duration::from_secs_f64(secs);
        while Instant::now() < end && !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    sleep_until(first);
    let mut round = 0u32;
    while !stop.load(Ordering::Relaxed) {
        let gain = 0.3 + 0.05 * ((round % 8) as f32 + 1.0);
        for k in 0..count {
            let i = (round * count + k) % n;
            // A salt that differs in every run (nonce) and in every file written (counter), never 0.
            let salt = nonce.wrapping_add(round * count + k + 1).max(1);
            let text = source(i, n, particles, gain, salt);
            if let Err(e) = write_file(&kernel_path(&dir, i), &text) {
                eprintln!("auto-edit: {e}");
            }
        }
        println!("auto-edit round {round}: {count} file(s), gain {gain:.2}, nonce {nonce}");
        round += 1;
        sleep_until(every);
    }
}
