//! Work that several threads share.

use std::ops::Range;
use std::panic::resume_unwind;
use std::sync::{Mutex, PoisonError};
use std::thread;

/// What this gives for each of them, in their order. So many threads take them one after the other. Once it gives none for
/// one of them, there is nothing at all, and nobody begins another one.
pub(crate) fn each<T: Send, R: Send>(
    of: Vec<T>,
    threads: usize,
    give: impl Fn(T) -> Option<R> + Sync,
) -> Option<Vec<R>> {
    let threads = threads.min(of.len());
    if threads < 2 {
        return of.into_iter().map(give).collect();
    }
    let waiting = Mutex::new(of.into_iter().enumerate());
    let lock = || waiting.lock().unwrap_or_else(PoisonError::into_inner);
    let next = || lock().next();
    let work = || {
        let mut given = Vec::new();
        while let Some((number, one)) = next() {
            match give(one) {
                Some(of) => given.push((number, of)),
                None => {
                    lock().by_ref().for_each(drop);
                    return None;
                }
            }
        }
        Some(given)
    };
    let mut given = thread::scope(|scope| {
        let others = (1..threads).map(|_| thread::Builder::new().spawn_scoped(scope, work));
        let others: Vec<_> = others.collect();
        let mut given = work();
        // Without one of these threads the others do its work.
        for other in others.into_iter().flatten() {
            let of_it = other.join().unwrap_or_else(|panic| resume_unwind(panic));
            given = given.zip(of_it).map(|(mut given, of_it)| {
                given.extend(of_it);
                given
            });
        }
        given
    })?;
    given.sort_unstable_by_key(|&(number, _)| number);
    Some(given.into_iter().map(|(_, of)| of).collect())
}

/// So many of them in parts of at most so many.
pub(crate) fn parts(count: usize, of_a_part: usize) -> impl Iterator<Item = Range<usize>> {
    let begins = (0..count).step_by(of_a_part);
    begins.map(move |begin| begin..count.min(begin + of_a_part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_give_what_one_gives() {
        for threads in [1, 2, 7] {
            for count in [0, 1, 5, 1000] {
                let twice = each((0..count).collect(), threads, |n: usize| Some(2 * n));
                assert_eq!(twice, Some((0..count).map(|n| 2 * n).collect()));
            }
            let without = each((0..1000).collect(), threads, |n: usize| {
                (n != 400).then_some(n)
            });
            assert_eq!(without, None);
        }
        let of = parts(10, 4).collect::<Vec<_>>();
        assert_eq!(of, [0..4, 4..8, 8..10]);
        assert_eq!(parts(0, 4).count(), 0);
    }
}
