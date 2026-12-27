//! A device that belongs to a thread of its own from the moment it opens until it is closed.

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fugator::media::NO_ANSWER;

use crate::{guarded, locked};

/// How long a device may take to open, and how long one waits at most until it is closed.
const OPENS: Duration = Duration::from_secs(4);
const CLOSES: Duration = Duration::from_secs(1);

/// Why a device is open no more, once that is so.
pub(crate) type Problem = Arc<Mutex<Option<String>>>;

/// A thread that has a device.
pub(crate) struct Held {
    closed: Receiver<()>,
}

impl Held {
    /// Opens something in a thread of its own, says what it is, and goes on with it there until that ends. Where it ends
    /// with an error, or breaks off, that is the problem of the device.
    pub(crate) fn opens<T>(
        opens: impl FnOnce() -> Result<(T, String), String> + Send + 'static,
        goes_on: impl FnOnce(T) -> Result<(), String> + Send + 'static,
        problem: &Problem,
    ) -> Result<(Held, String), String> {
        let problem = Arc::clone(problem);
        let (tells, told) = channel();
        let (ended, closed) = channel();
        std::thread::spawn(move || {
            // What a device does is up to its driver.
            match guarded(opens) {
                Err(problem) => _ = tells.send(Err(problem)),
                Ok((of, says)) => {
                    if tells.send(Ok(says)).is_ok()
                        && let Err(why) = guarded(|| goes_on(of))
                    {
                        *locked(&problem) = Some(why);
                    }
                    let _ = ended.send(());
                }
            }
        });
        let says = told.recv_timeout(OPENS).map_err(|_| NO_ANSWER)??;
        Ok((Held { closed }, says))
    }

    /// Waits until it is closed, but not for ever.
    pub(crate) fn waits(&self) {
        let _ = self.closed.recv_timeout(CLOSES);
    }
}
