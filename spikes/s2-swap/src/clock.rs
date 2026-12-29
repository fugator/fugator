//! Absolute time stamps for the CSV files. On Windows they are QueryPerformanceCounter ticks, the clock of
//! PresentMon's `--qpc_time` column, so a row of PresentMon can be matched to a frame or a swap of this program.
//! All other times of the program stay `Instant` differences; only the files carry ticks.

use std::time::Instant;

/// One reading of the counter next to one `Instant`; every other instant is converted from there.
#[derive(Clone, Copy)]
pub struct Clock {
    anchor: Instant,
    anchor_ticks: i64,
    pub frequency: i64,
}

#[cfg(windows)]
fn read() -> (i64, i64) {
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let (mut ticks, mut frequency) = (0i64, 1i64);
    // SAFETY: both calls only write one i64 through the pointer, which points to a local that lives past the call.
    // Rust has no way to read the counter without this OS call. They cannot fail on Windows XP or later, and a
    // failure would leave the values at their start, which the summary would show as frequency 1.
    unsafe {
        let _ = QueryPerformanceCounter(&mut ticks);
        let _ = QueryPerformanceFrequency(&mut frequency);
    }
    (ticks, frequency.max(1))
}

#[cfg(not(windows))]
fn read() -> (i64, i64) {
    // Not Windows: nanoseconds since this call. Not comparable with PresentMon (there is none).
    (0, 1_000_000_000)
}

impl Clock {
    pub fn new() -> Clock {
        let (anchor_ticks, frequency) = read();
        Clock {
            anchor: Instant::now(),
            anchor_ticks,
            frequency,
        }
    }

    /// The counter value of an instant.
    pub fn ticks(&self, at: Instant) -> i64 {
        let per_sec = self.frequency as f64;
        let delta = if at >= self.anchor {
            (at - self.anchor).as_secs_f64() * per_sec
        } else {
            -((self.anchor - at).as_secs_f64() * per_sec)
        };
        self.anchor_ticks + delta.round() as i64
    }
}
