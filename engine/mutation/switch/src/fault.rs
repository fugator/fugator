//! The switch of the faults. `main.rs` puts this file as the module `__fault` into the crate whose faults a
//! run turns on; it is no part of the engine.
//!
//! `on(n)` stands wherever fault `n` would change something, and says whether it is on. A thread asks the
//! variable `FAULT` for it, or gets it from `turn`.

use std::cell::{Cell, RefCell};
use std::sync::Mutex;

/// Faults that the run brings itself, to show that it tells them apart (`probe`); all others come after them.
const SILENT: u32 = 0;
const TELLS: u32 = 1;
const SLOW: u32 = 2;
const ENDS: u32 = 3;

/// No fault is on.
pub const NONE: u32 = u32::MAX;
/// No fault is on, and `reached` tells which could have been.
pub const LOOK: u32 = u32::MAX - 1;
/// As `LOOK`, but each goes into the file that the variable `REACHED` names.
const WRITE: u32 = u32::MAX - 2;
/// The thread has not asked yet.
const NEW: u32 = u32::MAX - 3;

/// What `on` panics with once a fault has taken more steps than `turn` gave it.
pub const TOO_LONG: &str = "the fault takes too long";

thread_local! {
    static ON: Cell<u32> = const { Cell::new(NEW) };
    /// How often `on` may still be asked.
    static STEPS: Cell<u64> = const { Cell::new(u64::MAX) };
    /// The faults reached, one bit for each.
    static REACHED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// The faults this process has written into the file.
static WRITTEN: Mutex<Vec<u64>> = Mutex::new(Vec::new());

#[inline(always)]
pub fn on(n: u32) -> bool {
    let now = ON.get();
    if now >= NEW {
        return looked(n, now);
    }
    let left = STEPS.get().wrapping_sub(1);
    STEPS.set(left);
    if left == 0 {
        too_long();
    }
    now == n
}

#[cold]
#[inline(never)]
fn too_long() {
    // What unwinds may ask again.
    STEPS.set(u64::MAX);
    std::panic::panic_any(TOO_LONG);
}

#[inline(never)]
fn looked(n: u32, now: u32) -> bool {
    match now {
        NONE => false,
        LOOK => {
            STEPS.set(STEPS.get().wrapping_add(1));
            REACHED.with_borrow_mut(|reached| first(reached, n));
            false
        }
        WRITE => {
            // What this thread has written needs no look at what the others have; a thread that ends no longer knows.
            let new = REACHED.try_with(|reached| first(&mut reached.borrow_mut(), n));
            if new.unwrap_or(true) {
                written(n);
            }
            false
        }
        _ => {
            ON.set(match std::env::var("FAULT") {
                Ok(fault) => fault.parse().expect("FAULT is the number of a fault"),
                Err(_) if std::env::var_os("REACHED").is_some() => WRITE,
                Err(_) => NONE,
            });
            on(n)
        }
    }
}

/// Whether this is the first time that `n` comes to these bits.
fn first(bits: &mut Vec<u64>, n: u32) -> bool {
    let (word, bit) = (n as usize / 64, 1 << (n % 64));
    if bits.len() <= word {
        bits.resize(word + 1, 0);
    }
    let new = bits[word] & bit == 0;
    bits[word] |= bit;
    new
}

/// Another process, or a thread that ends in the middle, may write into the same file: so one line at a time.
fn written(n: u32) {
    use std::io::Write;
    let mut before = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    if first(&mut before, n) {
        let path = std::env::var_os("REACHED").expect("REACHED names a file");
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        file.and_then(|mut file| file.write_all(format!("{n}\n").as_bytes()))
            .expect("the file of REACHED can be written");
    }
}

/// What a function gives that says no more of it than `impl Iterator`: with a fault it is of another type.
#[derive(Clone)]
pub enum Either<A, B> {
    This(A),
    That(B),
}

impl<A: Iterator, B: Iterator<Item = A::Item>> Iterator for Either<A, B> {
    type Item = A::Item;

    fn next(&mut self) -> Option<A::Item> {
        match self {
            Either::This(all) => all.next(),
            Either::That(all) => all.next(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Either::This(all) => all.size_hint(),
            Either::That(all) => all.size_hint(),
        }
    }
}

impl<A: DoubleEndedIterator, B: DoubleEndedIterator<Item = A::Item>> DoubleEndedIterator
    for Either<A, B>
{
    fn next_back(&mut self) -> Option<A::Item> {
        match self {
            Either::This(all) => all.next_back(),
            Either::That(all) => all.next_back(),
        }
    }
}

impl<A: ExactSizeIterator, B: ExactSizeIterator<Item = A::Item>> ExactSizeIterator
    for Either<A, B>
{
}

/// Stands in the program that judges the others, which must say something else where this is true. It is with `TELLS`
/// on; `SLOW` takes steps without an end, `ENDS` ends the process, and `SILENT` does nothing.
pub fn probe() -> bool {
    on(SILENT);
    while on(SLOW) {}
    if on(ENDS) {
        std::process::abort();
    }
    on(TELLS)
}

/// Turns a fault, `LOOK` or `NONE` on in this thread, for so many steps.
pub fn turn(fault: u32, steps: u64) {
    ON.set(fault);
    STEPS.set(steps);
}

/// The steps since `turn(LOOK, 0)`, and the faults that they reached, in order.
pub fn reached() -> (u64, Vec<u32>) {
    let bits = REACHED.take();
    let faults = bits.iter().enumerate().flat_map(|(word, &bits)| {
        (0..64)
            .filter(move |bit| bits & (1 << bit) != 0)
            .map(move |bit| word as u32 * 64 + bit)
    });
    (STEPS.get(), faults.collect())
}
