//! A computer that sleeps: the show time stands meanwhile (LAG-20). The clock that a performance follows
//! ([`Instant`]) stands then, too, on Linux and on a Mac, but on Windows it goes on.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// How often a thread that does nothing else looks at the clock.
const BEAT: Duration = Duration::from_millis(100);

/// Where it has not looked for so long, nothing has computed on this computer. No load keeps a thread waiting for that.
const GAP: Duration = Duration::from_secs(2);

/// For how long the computer has slept while a program performs.
pub(crate) struct Sleeps {
    looks: Arc<Mutex<Looks>>,
}

struct Looks {
    last: Instant,
    /// For how long it has slept since that was asked the last time.
    slept: Duration,
}

impl Sleeps {
    /// Who asks that from now on; no one where the clock stands by itself.
    pub(crate) fn begins() -> Option<Sleeps> {
        cfg!(windows).then(Sleeps::watches)
    }

    fn watches() -> Sleeps {
        let (sleeps, watch) = Sleeps::and_its_watch();
        thread::spawn(watch);
        sleeps
    }

    /// And what the thread does that looks at the clock, as long as someone can ask.
    fn and_its_watch() -> (Sleeps, impl FnOnce() + Send + 'static) {
        let last = Instant::now();
        let slept = Duration::ZERO;
        let looks = Arc::new(Mutex::new(Looks { last, slept }));
        let watched = Arc::downgrade(&looks);
        let watch = move || {
            loop {
                thread::sleep(BEAT);
                let Some(looks) = watched.upgrade() else {
                    break;
                };
                locked(&looks).at(Instant::now());
            }
        };
        (Sleeps { looks }, watch)
    }

    /// For how long the computer has slept since this was asked the last time.
    pub(crate) fn since(&self) -> Duration {
        let mut looks = locked(&self.looks);
        // Who asks can be awake before the other one is.
        looks.at(Instant::now());
        std::mem::take(&mut looks.slept)
    }
}

fn locked(looks: &Mutex<Looks>) -> MutexGuard<'_, Looks> {
    // Nothing here is half done where a thread panics.
    looks.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Looks {
    fn at(&mut self, now: Instant) {
        let gap = now.saturating_duration_since(self.last);
        if gap >= GAP {
            self.slept += gap;
        }
        self.last = self.last.max(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The show time so many seconds behind the begin, where the computer has slept from one to the other, as LAG-20
    /// counts it.
    fn show_time(after: u64, sleeps: u64, wakes: u64) -> Duration {
        let begun = Instant::now();
        let mut looks = Looks {
            last: begun,
            slept: Duration::ZERO,
        };
        let (after, sleeps, wakes) = (1000 * after, 1000 * sleeps, 1000 * wakes);
        for ms in (0..=after).step_by(100) {
            if ms <= sleeps || wakes <= ms {
                looks.at(begun + Duration::from_millis(ms));
            }
        }
        Duration::from_millis(after) - looks.slept
    }

    #[test]
    fn the_show_time_stands_while_the_computer_sleeps() {
        for (after, stands) in [(900, 900), (1800, 1800), (5400, 1800), (7200, 3600)] {
            let time = show_time(after, 1800, 5400);
            assert_eq!(time, Duration::from_secs(stands), "{after}");
        }
    }

    #[test]
    fn a_computer_that_is_awake_has_not_slept() {
        let (sleeps, watch) = Sleeps::and_its_watch();
        let watch = thread::spawn(watch);
        thread::sleep(3 * BEAT);
        assert_eq!(sleeps.since(), Duration::ZERO);
        assert!(!watch.is_finished());
        // Where nobody can ask any more, nobody looks.
        drop(sleeps);
        let begun = Instant::now();
        while !watch.is_finished() {
            assert!(begun.elapsed() < 100 * BEAT, "it still looks");
            thread::sleep(BEAT);
        }
    }
}
