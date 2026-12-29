//! `cargo bench --locked --bench ticks [-- FILE...]`: how long the engine takes for a tick on the CPU, for
//! each program in `programs/` or for these files. A report and no check: nothing passes or fails by a time.
//!
//! Reading and checking a program do not count, nor its first ticks, which take longer. The programs take
//! turns, so that a slow moment of the computer meets all of them.

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::{env, fs, io, thread};

use fugator::typeface::Faces;
use fugator::{Outcome, Program, Recording, Size, run_each};

/// How often each program runs.
const RUNS: usize = 9;

/// The ticks at the start of a run that do not count, and those behind them that do.
const FIRST: usize = 10;
const COUNTED: usize = 50;

/// The size of reference of `main`, for a program that asks for one.
const SIZE: Size = Size::Of(640, 360);

/// A program and what each of its runs took for a tick, in milliseconds.
struct Timed {
    name: String,
    text: String,
    runs: Vec<f64>,
}

fn main() -> io::Result<()> {
    // Cargo itself adds `--bench`.
    let asked = env::args().skip(1).filter(|word| word != "--bench");
    let mut files: Vec<PathBuf> = asked.map(PathBuf::from).collect();
    if files.is_empty() {
        files = programs()?;
    }
    let mut programs = Vec::new();
    for file in &files {
        let named = |error: io::Error| io::Error::other(format!("{}: {error}", file.display()));
        programs.push(Timed {
            name: file.file_stem().unwrap_or_default().display().to_string(),
            text: fs::read_to_string(file).map_err(named)?,
            runs: Vec::new(),
        });
    }

    // rustup says which Rust it chose, for the build too.
    let rust = option_env!("RUSTUP_TOOLCHAIN").unwrap_or("that rustup did not choose");
    let build = match cfg!(debug_assertions) {
        true => "without optimization",
        false => "optimized",
    };
    let threads = thread::available_parallelism()?;
    println!("Rust {rust}, {build}, {threads} threads");
    println!("{RUNS} runs of {COUNTED} ticks each, behind {FIRST} that do not count\n");

    let head = "ms for a tick";
    let names = programs.iter().map(|of| of.name.len());
    let width = names.fold(head.len(), usize::max);
    println!("{head:width$}  {:>9}  {:>9}", "best", "middle");
    let mut stopped = Vec::new();
    for _ in 0..RUNS {
        programs.retain_mut(|of| match a_tick(&of.text) {
            Ok(time) => {
                of.runs.push(time);
                true
            }
            Err(why) => {
                stopped.push(format!("{:width$}  {why}", of.name));
                false
            }
        });
    }
    for Timed { name, mut runs, .. } in programs {
        runs.sort_by(f64::total_cmp);
        println!("{name:width$}  {:9.3}  {:9.3}", runs[0], runs[RUNS / 2]);
    }
    for line in stopped {
        println!("{line}");
    }
    Ok(())
}

/// The programs that lie beside this file, by their names. What else lies there, such as a file that a
/// computer keeps for itself, is none.
fn programs() -> io::Result<Vec<PathBuf>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("benches/programs");
    let files = fs::read_dir(folder)?.map(|entry| Ok(entry?.path()));
    let mut files = files.collect::<io::Result<Vec<_>>>()?;
    files.retain(|file: &PathBuf| file.extension().is_some_and(|of| of == "fuga"));
    files.sort();
    Ok(files)
}

/// What one run takes for a tick, in milliseconds and on average; or why the engine does not compute it.
fn a_tick(text: &str) -> Result<f64, String> {
    let program = Program { text, size: SIZE };
    let recording = Recording::of_block(text, FIRST + COUNTED);
    let mut ends = Vec::with_capacity(FIRST + COUNTED);
    let outcome = run_each(&program, &Faces::default(), &recording, None, &mut |tick| {
        // To give back what a tick holds belongs to its time.
        drop(tick);
        ends.push(Instant::now());
        ControlFlow::Continue(())
    });
    match outcome {
        Outcome::Values { .. } => {
            let took = ends[FIRST + COUNTED - 1] - ends[FIRST - 1];
            Ok(took.as_secs_f64() * 1e3 / COUNTED as f64)
        }
        Outcome::Error { findings } => {
            let error = findings.iter().find(|finding| finding.is_error());
            Err(error.map_or("an error".into(), |of| {
                format!("{} in line {}", of.code, of.line)
            }))
        }
        Outcome::Stop { reason, .. } => Err(format!("the engine stops: {reason}")),
    }
}
