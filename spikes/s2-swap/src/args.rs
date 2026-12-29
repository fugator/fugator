//! Command line of the spike: a plain hand-written parser, std only.

use std::path::PathBuf;

pub const HELP: &str = "\
s2-swap: swap a compute kernel while the picture runs (spike S2)

USAGE: s2-swap [FLAGS]

  --particles N          particles in the storage buffer            [1048576]
  --kernels N            kernels (1, 10 or 100); kernel i owns slice i  [10]
  --kernel-dir DIR       folder of the kernel files          [<temp>/s2-swap/kernels]
  --out DIR              folder for the CSV files and the summary  [<temp>/s2-swap/out]
  --backend vulkan|dx12  graphics backend                          [vulkan]
  --dx12-compiler fxc|dxc[=PATH]
                         shader compiler of the DX12 backend: fxc, or dxc with
                         dxcompiler.dll from PATH (default name: dxcompiler.dll,
                         found like any DLL). The run stops if dxc cannot be
                         loaded. Printed at start and in the summary   [fxc]
  --present fifo|mailbox|immediate                                  [fifo]
  --frame-latency N      desired_maximum_frame_latency              [2]
  --cache on|off         pipeline cache (Vulkan only)               [off]
  --cold                 delete the cache file first (cold start)
  --duration SECS        end the run after SECS seconds              [30]
  --auto-edit-every SECS rewrite kernel files every SECS seconds (0 = never)  [0]
  --auto-edit-count K    files rewritten each time (1 or 10)        [1]
  --auto-edit-first SECS wait before the first rewrite              [5]
  --verify-state         compare buffer checksums right before and after each
                         swap (stalls frames: a run of its own)
  --verify-state-control like --verify-state, but writes one value into the
                         buffer between the two copies: every swap must print
                         DIFFERENT, or the check cannot see a change
  --period-ms MS         frame period; default: from the monitor's refresh rate
  --poll-ms MS           polling interval of the watcher; a batch ends when one
                         scan finds no new file                     [5]
  --window-ms MS         margin after a swap that counts as 'around the swap' [250]
  --skip-frames N        frames at the start left out of the summary  [120]
  --cpu-only             no window, no GPU: time naga on the kernels
  --repeat M             repetitions of --cpu-only                  [20]
  --help                 this text
";

/// The shader compiler of the DX12 backend.
#[derive(Clone)]
pub enum Dx12Compiler {
    Fxc,
    /// Path of `dxcompiler.dll`.
    Dxc(String),
}

impl Dx12Compiler {
    pub fn text(&self) -> String {
        match self {
            Dx12Compiler::Fxc => "fxc".into(),
            Dx12Compiler::Dxc(p) => format!("dxc ({p})"),
        }
    }
}

pub struct Args {
    pub particles: u32,
    pub kernels: u32,
    pub kernel_dir: PathBuf,
    pub out: PathBuf,
    pub dx12: bool,
    pub dx12_compiler: Dx12Compiler,
    pub present: String,
    pub frame_latency: u32,
    pub cache: bool,
    pub cold: bool,
    pub duration: f64,
    pub auto_edit_every: f64,
    pub auto_edit_count: u32,
    pub auto_edit_first: f64,
    pub verify_state: bool,
    pub verify_control: bool,
    pub period_ms: Option<f64>,
    pub poll_ms: u64,
    pub window_ms: f64,
    pub skip_frames: usize,
    pub cpu_only: bool,
    pub repeat: u32,
}

pub fn parse() -> Result<Args, String> {
    let base = std::env::temp_dir().join("s2-swap");
    let mut a = Args {
        particles: 1_048_576,
        kernels: 10,
        kernel_dir: base.join("kernels"),
        out: base.join("out"),
        dx12: false,
        dx12_compiler: Dx12Compiler::Fxc,
        present: "fifo".into(),
        frame_latency: 2,
        cache: false,
        cold: false,
        duration: 30.0,
        auto_edit_every: 0.0,
        auto_edit_count: 1,
        auto_edit_first: 5.0,
        verify_state: false,
        verify_control: false,
        period_ms: None,
        poll_ms: 5,
        window_ms: 250.0,
        skip_frames: 120,
        cpu_only: false,
        repeat: 20,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = |name: &str| it.next().ok_or(format!("{name} needs a value"));
        match flag.as_str() {
            "--help" | "-h" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--particles" => a.particles = num(&value(&flag)?, &flag)?,
            "--kernels" => a.kernels = num(&value(&flag)?, &flag)?,
            "--kernel-dir" => a.kernel_dir = value(&flag)?.into(),
            "--out" => a.out = value(&flag)?.into(),
            "--backend" => match value(&flag)?.as_str() {
                "vulkan" => a.dx12 = false,
                "dx12" => a.dx12 = true,
                v => return Err(format!("--backend: unknown value {v}")),
            },
            "--dx12-compiler" => {
                a.dx12_compiler = match value(&flag)?.as_str() {
                    "fxc" => Dx12Compiler::Fxc,
                    "dxc" => Dx12Compiler::Dxc("dxcompiler.dll".into()),
                    v => match v.strip_prefix("dxc=") {
                        Some(path) if !path.is_empty() => Dx12Compiler::Dxc(path.into()),
                        _ => return Err(format!("--dx12-compiler: unknown value {v}")),
                    },
                }
            }
            "--present" => {
                a.present = value(&flag)?;
                if !["fifo", "mailbox", "immediate"].contains(&a.present.as_str()) {
                    return Err(format!("--present: unknown value {}", a.present));
                }
            }
            "--frame-latency" => a.frame_latency = num(&value(&flag)?, &flag)?,
            "--cache" => match value(&flag)?.as_str() {
                "on" => a.cache = true,
                "off" => a.cache = false,
                v => return Err(format!("--cache: unknown value {v}")),
            },
            "--cold" => a.cold = true,
            "--duration" => a.duration = num(&value(&flag)?, &flag)?,
            "--auto-edit-every" => a.auto_edit_every = num(&value(&flag)?, &flag)?,
            "--auto-edit-count" => a.auto_edit_count = num(&value(&flag)?, &flag)?,
            "--auto-edit-first" => a.auto_edit_first = num(&value(&flag)?, &flag)?,
            "--verify-state" => a.verify_state = true,
            "--verify-state-control" => {
                a.verify_state = true;
                a.verify_control = true;
            }
            "--period-ms" => a.period_ms = Some(num(&value(&flag)?, &flag)?),
            "--poll-ms" => a.poll_ms = num(&value(&flag)?, &flag)?,
            "--window-ms" => a.window_ms = num(&value(&flag)?, &flag)?,
            "--skip-frames" => a.skip_frames = num(&value(&flag)?, &flag)?,
            "--cpu-only" => a.cpu_only = true,
            "--repeat" => a.repeat = num(&value(&flag)?, &flag)?,
            _ => return Err(format!("unknown flag {flag}; see --help")),
        }
    }
    if a.kernels == 0 || a.particles / a.kernels == 0 {
        return Err("--kernels must be at least 1 and at most --particles".into());
    }
    if a.particles / a.kernels / 64 + 1 > 65535 {
        return Err(
            "too many particles per kernel for one dispatch (limit 65535 groups of 64)".into(),
        );
    }
    if a.auto_edit_count == 0 || a.auto_edit_count > a.kernels {
        return Err("--auto-edit-count must be between 1 and --kernels".into());
    }
    Ok(a)
}

fn num<T: std::str::FromStr>(s: &str, flag: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("{flag}: cannot read '{s}' as a number"))
}
