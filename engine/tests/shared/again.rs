//! Tests of programs that play in real time, once more where the computer has stood still meanwhile: a show leaves out ticks
//! for that (LAG-08), and what a test says of one tick after another holds for a show that has them all.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::time::{Duration, Instant};

use fugator::command::Told;

thread_local! {
    /// Whether a tick has taken long since the test has begun, so that others were left out.
    static IS_LATE: Cell<bool> = const { Cell::new(false) };
}

/// Every test that may be tried again shows this what is told.
pub fn hears(of: &Told) {
    if matches!(of, Told::Lasted { .. }) {
        IS_LATE.set(true);
    }
}

/// Does what this test does. Where that fails, and the computer has not kept up meanwhile, it does it again, for at most a
/// minute. On one that keeps up the first time counts.
pub fn again_if_late(test: fn()) {
    let begun = Instant::now();
    loop {
        IS_LATE.set(false);
        match catch_unwind(AssertUnwindSafe(test)) {
            Ok(()) => return,
            Err(_) if IS_LATE.get() && begun.elapsed() < Duration::from_secs(60) => {
                eprintln!("the computer has not kept up: once more");
            }
            Err(why) => resume_unwind(why),
        }
    }
}
