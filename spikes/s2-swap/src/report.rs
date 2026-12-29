//! CSV files and the summary at exit.

use crate::args::Args;
use crate::kernels::CpuTimes;
use std::fmt::Write as _;

pub struct FrameRow {
    pub start_qpc: i64,
    pub submitted_qpc: i64,
    pub present_end_qpc: i64,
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
    pub seen_before: u32,
    pub save_qpc: i64,
    pub detected_qpc: i64,
    pub applied_qpc: i64,
    pub present_end_qpc: i64,
    pub save_to_detect_ms: f64,
    pub batch_wait_ms: f64,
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

/// What the run counted besides rows.
pub struct Totals {
    pub header: String,
    pub period_ms: f64,
    pub compile_errors: u32,
    /// Swaps compiled but not applied when the run ended.
    pub unapplied: usize,
    /// `get_current_texture` that gave no image: outdated, lost, timeout, occluded, validation.
    pub acquire_fails: [u32; 5],
    pub qpc_frequency: i64,
}

pub fn write(
    args: &Args,
    totals: &Totals,
    frames: &[FrameRow],
    swaps: &[SwapRow],
    verifies: &[VerifyRow],
) {
    let Totals {
        header,
        period_ms,
        compile_errors: errors,
        unapplied,
        acquire_fails,
        qpc_frequency,
    } = totals;
    let period_ms = *period_ms;
    let mut f = String::from(
        "frame,start_qpc,submitted_qpc,present_end_qpc,start_s,interval_ms,cpu_ms,acquire_ms,encode_submit_ms,present_ms\n",
    );
    for (i, r) in frames.iter().enumerate() {
        let _ = writeln!(
            f,
            "{i},{},{},{},{:.6},{:.4},{:.4},{:.4},{:.4},{:.4}",
            r.start_qpc,
            r.submitted_qpc,
            r.present_end_qpc,
            r.start_s,
            r.interval_ms,
            r.cpu_ms,
            r.acquire_ms,
            r.encode_submit_ms,
            r.present_ms
        );
    }
    let mut s = String::from(
        "swap,files,n_files,source_seen_before,save_qpc,detected_qpc,applied_qpc,present_end_qpc,save_to_detect_ms,batch_wait_ms,read_ms,create_shader_module_ms,create_compute_pipeline_ms,closed_to_sent_ms,sent_to_swap_ms,swap_frame,save_to_present_end_ms\n",
    );
    for (i, r) in swaps.iter().enumerate() {
        let _ = writeln!(
            s,
            "{i},{},{},{},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{:.3}",
            r.files,
            r.count,
            r.seen_before,
            r.save_qpc,
            r.detected_qpc,
            r.applied_qpc,
            r.present_end_qpc,
            r.save_to_detect_ms,
            r.batch_wait_ms,
            r.times.read,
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
        "frame period {period_ms:.3} ms, limit 1.5 x period {limit:.3} ms (CPU-side: intervals between frame starts of this program, not what the display showed; criterion 1 is read from PresentMon)"
    );
    let _ = writeln!(
        sum,
        "clock: *_qpc columns are QueryPerformanceCounter ticks, {qpc_frequency} per second (PresentMon --qpc_time); present_end is when present() returned on the CPU, not when the picture showed; batch_wait_ms is a wait of this program inside save_to_present_end_ms"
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
        "CPU-side frame-start intervals above the limit: {} overall, {above_in} within swap windows, {} outside",
        above.len(),
        above.len() - above_in
    );
    let _ = writeln!(
        sum,
        "swaps: {} (compile errors: {errors}, compiled but not applied at the end: {unapplied}), largest frame time within swap windows {max_in:.3} ms",
        swaps.len()
    );
    let [outdated, lost, timeout, occluded, validation] = acquire_fails;
    let _ = writeln!(
        sum,
        "get_current_texture without an image (frame not drawn, swaps stay queued): outdated {outdated}, lost {lost}, timeout {timeout}, occluded {occluded}, validation {validation}"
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
            "verify-state{}: {} swaps checked, {bad} with different checksums",
            if args.verify_control {
                " (control: every swap must be different)"
            } else {
                ""
            },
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
