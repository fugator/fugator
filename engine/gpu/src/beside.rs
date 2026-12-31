//! What other threads do for the thread of a tick while that goes on: a few of them stay for as long as the program runs, and
//! sleep as long as there is nothing to do.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;

/// Something that another thread does, or whoever waits for it. Where that is nobody any more and no thread has begun it, it is
/// not done.
pub(crate) struct Beside<T>(Arc<Task<T>>);

struct Task<T> {
    is_at: Mutex<At<T>>,
    is_done: Condvar,
}

/// How far a task has come.
enum At<T> {
    Waits(Box<dyn FnOnce() -> T + Send>),
    Runs,
    Done(thread::Result<T>),
    /// Someone has what it gave, or nobody wants it.
    Gone,
}

impl<T: Send + 'static> Beside<T> {
    pub(crate) fn new(work: impl FnOnce() -> T + Send + 'static) -> Beside<T> {
        let task = Arc::new(Task {
            is_at: At::Waits(Box::new(work)).into(),
            is_done: Condvar::new(),
        });
        if let Some(threads) = Threads::all() {
            threads.gives(Arc::clone(&task) as Arc<dyn Runs>);
        }
        Beside(task)
    }

    /// Waits for what it gives, or does it here if nobody has begun with it. A panic goes on in this thread.
    pub(crate) fn ends(self) -> T {
        self.0.runs();
        let mut is_at = self.0.is_at();
        loop {
            match std::mem::replace(&mut *is_at, At::Gone) {
                At::Done(done) => {
                    drop(is_at);
                    return done.unwrap_or_else(|fault| resume_unwind(fault));
                }
                still => *is_at = still,
            }
            let waits = self.0.is_done.wait(is_at);
            is_at = waits.unwrap_or_else(PoisonError::into_inner);
        }
    }
}

impl<T> Drop for Beside<T> {
    fn drop(&mut self) {
        let mut is_at = self.0.is_at();
        if !matches!(*is_at, At::Runs) {
            let gone = std::mem::replace(&mut *is_at, At::Gone);
            drop(is_at);
            drop(gone);
        }
    }
}

impl<T> Task<T> {
    fn is_at(&self) -> MutexGuard<'_, At<T>> {
        self.is_at.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

trait Runs: Send + Sync {
    /// Does it unless someone has begun with it.
    fn runs(&self);
}

impl<T: Send> Runs for Task<T> {
    fn runs(&self) {
        let work = {
            let mut is_at = self.is_at();
            match std::mem::replace(&mut *is_at, At::Runs) {
                At::Waits(work) => work,
                other => {
                    *is_at = other;
                    return;
                }
            }
        };
        let done = catch_unwind(AssertUnwindSafe(work));
        *self.is_at() = At::Done(done);
        self.is_done.notify_all();
    }
}

/// The threads, and what they are to do next.
struct Threads {
    tasks: Mutex<VecDeque<Arc<dyn Runs>>>,
    comes: Condvar,
}

/// So many of them there are at most: what they do goes through memory, and more of them do not get more out of that.
const MOST: usize = 4;

impl Threads {
    /// None where the computer has a single processor or the system gives no thread: then whoever waits does it all.
    fn all() -> Option<&'static Threads> {
        static ALL: Threads = Threads {
            tasks: Mutex::new(VecDeque::new()),
            comes: Condvar::new(),
        };
        static ARE_THERE: OnceLock<bool> = OnceLock::new();
        let are_there = ARE_THERE.get_or_init(|| {
            // One processor is left for the ticks.
            let others = thread::available_parallelism().map_or(1, usize::from) - 1;
            let begun = (0..others.min(MOST)).map(|_| {
                let thread = thread::Builder::new().name("beside a tick".to_string());
                thread.spawn(|| ALL.works()).is_ok()
            });
            begun.fold(false, |any, is_there| any | is_there)
        });
        are_there.then_some(&ALL)
    }

    fn gives(&self, task: Arc<dyn Runs>) {
        self.tasks().push_back(task);
        self.comes.notify_one();
    }

    fn works(&self) {
        loop {
            let mut tasks = self.tasks();
            let task = loop {
                match tasks.pop_front() {
                    Some(task) => break task,
                    None => {
                        let waits = self.comes.wait(tasks);
                        tasks = waits.unwrap_or_else(PoisonError::into_inner);
                    }
                }
            };
            drop(tasks);
            // Where nobody waits any more, what it gave goes here.
            let _ = catch_unwind(AssertUnwindSafe(|| {
                task.runs();
                drop(task);
            }));
        }
    }

    fn tasks(&self) -> MutexGuard<'_, VecDeque<Arc<dyn Runs>>> {
        self.tasks.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::sync::mpsc::channel;

    use super::*;

    /// Whoever waits gets what belongs to it, in whichever order it asks, also for far more than there are threads.
    #[test]
    fn each_gives_its_own() {
        let mut all: Vec<_> = (0..500).map(|k| (k, Beside::new(move || k * k))).collect();
        while !all.is_empty() {
            let (k, of) = all.swap_remove(all.len() / 2);
            assert_eq!(of.ends(), k * k);
        }
    }

    /// Those that all threads are busy with take nobody the time to do the next one itself.
    #[test]
    fn whoever_waits_does_what_nobody_has_begun() {
        let (sender, ends) = channel::<()>();
        let ends = Arc::new(Mutex::new(ends));
        let busy = (0..=MOST).map(|_| {
            let ends = Arc::clone(&ends);
            Beside::new(move || ends.lock().unwrap().recv().is_err())
        });
        let busy: Vec<_> = busy.collect();
        assert_eq!(Beside::new(|| 7).ends(), 7);
        drop(sender);
        assert!(busy.into_iter().all(Beside::ends));
    }

    /// A panic comes to whoever waits, and the thread in which it was goes on with others.
    #[test]
    fn a_panic_ends_no_thread() {
        for k in 0..20 {
            let of = Beside::new(move || assert!(k > 100, "{k}"));
            let fault = catch_unwind(AssertUnwindSafe(|| of.ends())).unwrap_err();
            assert_eq!(fault.downcast_ref::<String>(), Some(&k.to_string()));
        }
        assert_eq!(Beside::new(|| 7).ends(), 7);
    }

    /// What nobody waits for any more goes, whether it was done or not.
    #[test]
    fn nothing_stays_of_what_nobody_wants() {
        struct Counts(Arc<AtomicUsize>);
        impl Drop for Counts {
            fn drop(&mut self) {
                self.0.fetch_add(1, Relaxed);
            }
        }
        let gone = Arc::new(AtomicUsize::new(0));
        for _ in 0..200 {
            let of = Counts(Arc::clone(&gone));
            drop(Beside::new(move || of));
        }
        let begun = std::time::Instant::now();
        while gone.load(Relaxed) < 200 {
            assert!(begun.elapsed().as_secs() < 60, "{}", gone.load(Relaxed));
            thread::yield_now();
        }
    }
}
