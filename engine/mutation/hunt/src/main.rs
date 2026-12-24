//! `hunt FAULTS SAID NOW ANSWERS`: which faults change what the comparison with the model says to a program?
//!
//! Every program of ANSWERS (`../../conformance/model.py`) runs once as the engine is, which also tells the faults
//! it reaches, and once more with each of these that no program before has noticed. FAULTS holds the numbers to
//! look for, one in a line. To SAID the hunt adds a line for each fault it finds: `noticed N`, or `time N` where
//! the program takes much longer with it, and at the end `end`. Every so often it turns on a fault that is nowhere:
//! if that changes anything, the hunt says nothing about any other and ends with 1.
//!
//! A fault can end this whole process, as with too much memory. Then NOW still holds the faults that were on, eight
//! digits for each thread, and a hunt begun anew goes on at the line of `from`, the last one of its kind in SAID.

#[path = "../../../conformance/src/compare.rs"]
mod compare;
#[path = "../../../conformance/src/device.rs"]
mod device;
#[path = "../../../conformance/src/json.rs"]
mod json;
#[path = "../../../conformance/src/lists.rs"]
mod lists;
#[path = "../../../conformance/src/tally.rs"]
mod tally;

use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::FileExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread;
use std::time::{Duration, Instant};

use fugator::__fault as fault;
use lists::Lists;
use tally::Tally;

/// The lines that a thread takes at once.
const BATCH: usize = 32;
/// The number of no fault.
const NOWHERE: u32 = 1 << 30;
/// How long one program may take with a fault that never asks whether it is on.
const HANG: Duration = Duration::from_secs(20);
/// The steps a program may take with a fault: so many times those without it, and so many more. Enough for a fault
/// that only makes a program slower, and too few for an endless recursion to end the process, but for a rare one.
const SLOWER: u64 = 40;
const MORE: u64 = 300_000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [faults, said, now, answers] = args.as_slice() else {
        eprintln!("usage: hunt FAULTS SAID NOW ANSWERS");
        std::process::exit(2);
    };
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance");
    let list = |name: &str| Some(format!("{folder}/{name}.txt"));
    let lists = Lists::read(list("stops"), list("crashes"), list("device")).unwrap();
    let before = std::fs::read_to_string(said).unwrap_or_default();
    let from = before
        .lines()
        .filter_map(|line| line.strip_prefix("from "))
        .next_back()
        .map_or(0, |line| line.parse().unwrap());
    let numbers: Vec<u32> = std::fs::read_to_string(faults)
        .unwrap()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();
    let mut left = Vec::new();
    left.resize_with(numbers.iter().max().map_or(0, |&n| n as usize + 1), || {
        AtomicBool::new(false)
    });
    for &number in &numbers {
        left[number as usize] = AtomicBool::new(true);
    }
    for line in before.lines() {
        if let Some((_, number)) = line.split_once(' ').filter(|(kind, _)| *kind != "from") {
            left[number.parse::<usize>().unwrap()] = AtomicBool::new(false);
        }
    }
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let hunt = Hunt {
        lists,
        left,
        said: Mutex::new(
            OpenOptions::new()
                .append(true)
                .create(true)
                .open(said)
                .unwrap(),
        ),
        now: File::create(now).unwrap(),
        at: (0..threads).map(|_| Mutex::new(None)).collect(),
        lines: Mutex::new(Lines {
            file: BufReader::with_capacity(1 << 20, File::open(answers).unwrap()),
            read: 0,
        }),
        done: AtomicBool::new(false),
    };
    hunt.skip(from);
    // The engine catches some of the panics that faults make, and the hunt the others.
    std::panic::set_hook(Box::new(|_| ()));
    let end = thread::scope(|scope| {
        scope.spawn(|| hunt.watch());
        let workers: Vec<_> = (0..threads)
            .map(|k| {
                let hunt = &hunt;
                thread::Builder::new()
                    // A fault may let the engine call itself without an end: its steps give out first.
                    .stack_size(1 << 30)
                    .spawn_scoped(scope, move || hunt.work(k))
                    .unwrap()
            })
            .collect();
        let end: Result<Vec<()>, _> = workers.into_iter().map(|w| w.join()).collect();
        hunt.done.store(true, Relaxed);
        end
    });
    if end.is_err() {
        eprintln!("the hunt itself failed");
        std::process::exit(1);
    }
    hunt.say("end");
}

struct Lines {
    file: BufReader<File>,
    read: usize,
}

/// What a thread is at: the first line of its batch, and the fault that is on, since when.
#[derive(Clone, Copy)]
struct At {
    line: usize,
    fault: Option<(u32, Instant)>,
}

struct Hunt {
    lists: Lists,
    /// By number, whether nothing has noticed the fault so far.
    left: Vec<AtomicBool>,
    said: Mutex<File>,
    now: File,
    at: Vec<Mutex<Option<At>>>,
    lines: Mutex<Lines>,
    done: AtomicBool,
}

impl Hunt {
    fn say(&self, line: &str) {
        let mut said = self.said.lock().unwrap();
        said.write_all(format!("{line}\n").as_bytes()).unwrap();
    }

    fn skip(&self, from: usize) {
        let mut lines = self.lines.lock().unwrap();
        while lines.read < from {
            lines.file.skip_until(b'\n').unwrap();
            lines.read += 1;
        }
    }

    /// The next lines, and the number of the first.
    fn batch(&self, k: usize) -> Vec<String> {
        let mut lines = self.lines.lock().unwrap();
        let first = lines.read;
        let mut batch = Vec::new();
        while batch.len() < BATCH {
            let mut line = String::new();
            if lines.file.read_line(&mut line).unwrap() == 0 {
                break;
            }
            lines.read += 1;
            batch.push(line);
        }
        // Still with the lock, so that no line before `from` is without a thread that is at it.
        *self.at[k].lock().unwrap() = (!batch.is_empty()).then_some(At {
            line: first,
            fault: None,
        });
        if first % (BATCH * 256) == 0 {
            self.say(&format!("from {}", self.from()));
        }
        batch
    }

    /// The first line that a thread is still at.
    fn from(&self) -> usize {
        let at = self.at.iter().filter_map(|at| *at.lock().unwrap());
        at.map(|at| at.line).min().unwrap_or(0)
    }

    /// Ends the process where a fault neither ends nor takes steps.
    fn watch(&self) {
        while !self.done.load(Relaxed) {
            thread::sleep(Duration::from_millis(200));
            for at in &self.at {
                let at = *at.lock().unwrap();
                if let Some((number, since)) = at.and_then(|at| at.fault)
                    && since.elapsed() > HANG
                {
                    self.say(&format!("time {number}"));
                    std::process::exit(3);
                }
            }
        }
    }

    fn work(&self, k: usize) {
        loop {
            let batch = self.batch(k);
            if batch.is_empty() {
                return;
            }
            for (at, line) in batch.iter().enumerate() {
                self.program(k, line.trim_end(), at == 0);
            }
        }
    }

    fn program(&self, k: usize, line: &str, check: bool) {
        fault::turn(fault::LOOK, 0);
        let without = self.compared(line);
        let (steps, reached) = fault::reached();
        let limit = steps * SLOWER + MORE;
        if check {
            fault::turn(NOWHERE, limit);
            if self.compared(line) != without {
                eprintln!("without a fault the comparison says something else the second time");
                std::process::exit(1);
            }
        }
        for number in reached {
            let left = self.left.get(number as usize);
            if !left.is_some_and(|left| left.load(Relaxed)) {
                continue;
            }
            self.turned(k, Some(number));
            fault::turn(number, limit);
            let with = catch_unwind(AssertUnwindSafe(|| self.compared(line)));
            let (steps, _) = fault::reached();
            fault::turn(fault::NONE, 0);
            self.turned(k, None);
            if with.is_ok_and(|with| with == without) {
                continue;
            }
            // Another thread may have found it meanwhile.
            if self.left[number as usize].swap(false, Relaxed) {
                // `on` gives itself new steps once it has run out of them.
                let kind = if steps > limit { "time" } else { "noticed" };
                self.say(&format!("{kind} {number}"));
            }
        }
    }

    /// What the comparison counts at the program alone.
    fn compared(&self, line: &str) -> Result<Tally, String> {
        let mut tally = Tally::default();
        tally.count(&compare::case_of(line)?, &self.lists);
        Ok(tally)
    }

    fn turned(&self, k: usize, number: Option<u32>) {
        let digits = number.map_or(" ".repeat(8), |number| format!("{number:08}"));
        self.now
            .write_all_at(digits.as_bytes(), 8 * k as u64)
            .unwrap();
        if let Some(at) = self.at[k].lock().unwrap().as_mut() {
            at.fault = number.map(|number| (number, Instant::now()));
        }
    }
}
