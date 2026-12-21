//! CSV files and the summary at exit.

use crate::args::Args;
use crate::kernels::CpuTimes;
use std::fmt::Write as _;

pub struct FrameRow {
    pub start_s: f64,
    pub interval_ms: f64,
    pub cpu_ms: f64,
    pub acquire_ms: f64,
    pub encode_submit_ms: f64,
    pub present_ms: f64,
}

pub struct SwapRow {
    pub files: String,
    pub count: usize,
    pub save_to_detect_ms: f64,
    pub times: CpuTimes,
    pub module_ms: f64,
    pub pipeline_ms: f64,
    pub compile_wall_ms: f64,
    pub wait_for_frame_ms: f64,
    pub frame: u64,
    pub save_to_present_end_ms: f64,
    pub detected_s: f64,
    pub presented_s: f64,
}

pub struct VerifyRow {
    pub frame: u64,
    pub before: u64,
    pub after: u64,
}

impl VerifyRow {
    pub fn equal(&self) -> bool {
        self.before == self.after
    }
}

pub fn write(
    args: &Args,
    header: &str,
    period_ms: f64,
    errors: u32,
    frames: &[FrameRow],
    swaps: &[SwapRow],
    verifies: &[VerifyRow],
) {
    let mut f =
        String::from("frame,start_s,interval_ms,cpu_ms,acquire_ms,encode_submit_ms,present_ms\n");
    for (i, r) in frames.iter().enumerate() {
        let _ = writeln!(
            f,
            "{i},{:.6},{:.4},{:.4},{:.4},{:.4},{:.4}",
            r.start_s, r.interval_ms, r.cpu_ms, r.acquire_ms, r.encode_submit_ms, r.present_ms
        );
    }
    let mut s = String::from(
        "swap,files,n_files,save_to_detect_ms,read_ms,parse_ms,validate_ms,spirv_ms,create_shader_module_ms,create_compute_pipeline_ms,detect_to_sent_ms,sent_to_swap_ms,swap_frame,save_to_present_end_ms\n",
    );
    for (i, r) in swaps.iter().enumerate() {
        let _ = writeln!(
            s,
            "{i},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{:.3}",
            r.files,
            r.count,
            r.save_to_detect_ms,
            r.times.read,
            r.times.parse,
            r.times.validate,
            r.times.spirv,
            r.module_ms,
            r.pipeline_ms,
            r.compile_wall_ms,
            r.wait_for_frame_ms,
            r.frame,
            r.save_to_present_end_ms
        );
    }
    let mut v = String::from("swap_frame,checksum_before,checksum_after,equal\n");
    for r in verifies {
        let _ = writeln!(
            v,
            "{},{:016x},{:016x},{}",
            r.frame,
            r.before,
            r.after,
            r.equal()
        );
    }

    // Summary: frames after the first --skip-frames, by the interval from one frame start to the next.
    let limit = period_ms * 1.5;
    let counted: Vec<&FrameRow> = frames.iter().skip(args.skip_frames.max(1)).collect();
    let in_window = |t: f64| {
        swaps
            .iter()
            .any(|w| t >= w.detected_s && t <= w.presented_s + args.window_ms / 1000.0)
    };
    let above: Vec<&&FrameRow> = counted.iter().filter(|r| r.interval_ms > limit).collect();
    let above_in = above.iter().filter(|r| in_window(r.start_s)).count();
    let max_all = counted.iter().map(|r| r.interval_ms).fold(0.0, f64::max);
    let max_in = counted
        .iter()
        .filter(|r| in_window(r.start_s))
        .map(|r| r.interval_ms)
        .fold(0.0, f64::max);
    let mut sum = String::new();
    let _ = writeln!(sum, "{header}");
    let _ = writeln!(
        sum,
        "frame period {period_ms:.3} ms, limit 1.5 x period {limit:.3} ms"
    );
    let _ = writeln!(
        sum,
        "frames {} (counted {}, first {} skipped), largest frame time {max_all:.3} ms",
        frames.len(),
        counted.len(),
        args.skip_frames.max(1).min(frames.len())
    );
    let _ = writeln!(
        sum,
        "frames above the limit: {} overall, {above_in} within swap windows, {} outside",
        above.len(),
        above.len() - above_in
    );
    let _ = writeln!(
        sum,
        "swaps: {} (compile errors: {errors}), largest frame time within swap windows {max_in:.3} ms",
        swaps.len()
    );
    for (i, w) in swaps.iter().enumerate() {
        let (mut n, mut mx) = (0, 0.0f64);
        for r in &counted {
            if r.start_s >= w.detected_s && r.start_s <= w.presented_s + args.window_ms / 1000.0 {
                mx = mx.max(r.interval_ms);
                n += (r.interval_ms > limit) as u32;
            }
        }
        let _ = writeln!(
            sum,
            "  swap {i} [{}]: save to present end {:.1} ms, frame {}, frames above in window {n}, largest {mx:.2} ms",
            w.files, w.save_to_present_end_ms, w.frame
        );
    }
    if !verifies.is_empty() {
        let bad = verifies.iter().filter(|r| !r.equal()).count();
        let _ = writeln!(
            sum,
            "verify-state: {} swaps checked, {bad} with different checksums",
            verifies.len()
        );
    }
    print!("{sum}");

    for (name, text) in [
        ("frames.csv", f),
        ("swaps.csv", s),
        ("verify.csv", v),
        ("summary.txt", sum),
    ] {
        if name == "verify.csv" && verifies.is_empty() {
            continue;
        }
        if let Err(e) = std::fs::write(args.out.join(name), text) {
            eprintln!("cannot write {name}: {e}");
        }
    }
    println!("written to {}", args.out.display());
}
