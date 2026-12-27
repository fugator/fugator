//! What happens at the window of a program waits here until the program that performs takes it: strokes of keys
//! ([`keys`](crate::keys)) and fingers on the picture ([`touch`](crate::touch)).

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How much waits at most for a program that takes nothing; behind that only what lets go gets through.
const WAITING: usize = 1000;

/// Where whoever has the window says what happens, and the program that performs hears it.
pub(crate) struct Inlet<T>(Arc<Mutex<Waiting<T>>>);

struct Waiting<T> {
    all: Vec<T>,
    /// Whether the program that performs has a device open that hears it.
    is_heard: bool,
}

impl<T> Inlet<T> {
    /// This happens. Says whether the program hears it. What lets go always gets through, so that nothing hangs.
    pub(crate) fn takes(&self, what: T, lets_go: bool) -> bool {
        let mut waiting = self.waiting();
        if waiting.is_heard && (lets_go || waiting.all.len() < WAITING) {
            waiting.all.push(what);
        }
        waiting.is_heard
    }

    /// What has happened since the last time. From now on it waits only if someone hears it.
    fn gives(&self, is_heard: bool) -> Vec<T> {
        let mut waiting = self.waiting();
        waiting.is_heard = is_heard;
        std::mem::take(&mut waiting.all)
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting<T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T> Default for Inlet<T> {
    fn default() -> Inlet<T> {
        Inlet(Arc::new(Mutex::new(Waiting {
            all: Vec::new(),
            is_heard: false,
        })))
    }
}

impl<T> Clone for Inlet<T> {
    fn clone(&self) -> Inlet<T> {
        Inlet(Arc::clone(&self.0))
    }
}

impl<T> PartialEq for Inlet<T> {
    fn eq(&self, other: &Inlet<T>) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Eq for Inlet<T> {}

impl<T> fmt::Debug for Inlet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Inlet")
    }
}

/// What a performance hears of its window, if it has one. When it is over, nobody hears that.
pub(crate) struct Ears<T>(Option<Inlet<T>>);

impl<T> Ears<T> {
    pub(crate) fn of(window: Option<Inlet<T>>) -> Ears<T> {
        Ears(window)
    }

    pub(crate) fn are_there(&self) -> bool {
        self.0.is_some()
    }

    /// What has happened since the last time, if a device was open then to hear it.
    pub(crate) fn hear(&self, is_open: bool) -> Vec<T> {
        let inlet = self.0.as_ref();
        inlet.map(|of| of.gives(is_open)).unwrap_or_default()
    }
}

impl<T> Default for Ears<T> {
    fn default() -> Ears<T> {
        Ears(None)
    }
}

impl<T> Drop for Ears<T> {
    fn drop(&mut self) {
        self.hear(false);
    }
}
