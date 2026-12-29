//! What reads and checks another version of a program beside the one that plays: that takes far longer than the ticks of
//! `show` leave free, and so another thread does it, while they go on.

use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{Builder, Scope, ScopedJoinHandle};

/// The reason to stop at a version where the engine itself has failed: a fault of the engine, which says more where its
/// errors go. The version before plays on.
pub(super) const FAILS: &str = "the engine has failed at it, by a fault of its own";

/// Does one thing after the other for this `F`, beside the thread that asks for it.
pub(super) struct Beside<'s, 'e, F, T> {
    scope: &'s Scope<'s, 'e>,
    does: &'s Mutex<F>,
    /// What is on its way.
    goes: Option<Goes<'s, T>>,
}

enum Goes<'s, T> {
    There(ScopedJoinHandle<'s, T>),
    /// The computer has given no thread for it, and so it was done here.
    Done(T),
}

impl<'s, 'e, F: Send, T: Send + 's> Beside<'s, 'e, F, T> {
    pub(super) fn new(scope: &'s Scope<'s, 'e>, does: &'s Mutex<F>) -> Self {
        Beside {
            scope,
            does,
            goes: None,
        }
    }

    /// Does this at once, as nothing is on its way.
    pub(super) fn here<O>(&self, what: impl FnOnce(&mut F) -> O) -> O {
        // Where the engine failed at one version, it can still read the next.
        what(&mut self.does.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Whether something is on its way.
    pub(super) fn is_busy(&self) -> bool {
        self.goes.is_some()
    }

    /// Begins with this, once nothing else is on its way.
    pub(super) fn begins<W>(&mut self, what: W)
    where
        W: FnOnce(&mut F) -> T + Send + 's,
    {
        let does = self.does;
        let goes = move |what: &Mutex<Option<W>>| {
            let what = what.lock().unwrap_or_else(PoisonError::into_inner).take();
            let what = what.expect("it is done once");
            what(&mut does.lock().unwrap_or_else(PoisonError::into_inner))
        };
        // Where there is no thread for it, it is still here.
        let what = Arc::new(Mutex::new(Some(what)));
        let there = Arc::clone(&what);
        let thread = Builder::new().spawn_scoped(self.scope, move || goes(&there));
        self.goes = Some(match thread {
            Ok(thread) => Goes::There(thread),
            Err(_) => Goes::Done(goes(&what)),
        });
    }

    /// What came of it, once it is done, or in any case where someone waits for it: none while it is on its way or where
    /// nothing is, and [`FAILS`] where the engine has failed.
    pub(super) fn done(&mut self, waits: bool) -> Option<Result<T, &'static str>> {
        let is_done = |goes: &mut Goes<'_, T>| match goes {
            Goes::There(thread) => waits || thread.is_finished(),
            Goes::Done(_) => true,
        };
        Some(match self.goes.take_if(is_done)? {
            Goes::There(thread) => thread.join().map_err(|_| FAILS),
            Goes::Done(of) => Ok(of),
        })
    }
}

impl<F, T> Drop for Beside<'_, '_, F, T> {
    /// Waits for what nobody has asked for any more, whose fault would else end the thread that made it.
    fn drop(&mut self) {
        if let Some(Goes::There(thread)) = self.goes.take() {
            let _ = thread.join();
        }
    }
}

#[test]
fn it_is_done_beside_and_a_fault_ends_nothing() {
    let does = Mutex::new(0);
    std::thread::scope(|scope| {
        let mut beside = Beside::new(scope, &does);
        assert!(!beside.is_busy() && beside.done(true).is_none());
        let next = |so_many: &mut i32| {
            *so_many += 1;
            assert_ne!(*so_many, 2, "a fault that this test makes");
            *so_many
        };
        for expected in [Ok(1), Err(FAILS), Ok(3)] {
            beside.begins(next);
            assert!(beside.is_busy());
            assert_eq!(beside.done(true), Some(expected));
        }
        assert_eq!(beside.here(next), 4);
        // Nor does one at the end, of which nobody hears.
        beside.begins(|_| panic!("another one"));
    });
}
