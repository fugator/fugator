//! `fugator run PROGRAM [--ticks N]`: what the engine says to one program, read from a file or
//! from standard input (`-`), computed for N ticks (four where none are named).

use std::io::Read;
use std::process::ExitCode;

use fugator::{Outcome, Program, Recording, run};

const USAGE: &str =
    "usage: fugator run PROGRAM [--ticks N]   (PROGRAM: a file, or - for standard input)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match command(&args) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(2)
        }
    }
}

/// The lines the command prints, or what is wrong with how it was called.
fn command(args: &[String]) -> Result<Vec<String>, String> {
    let (ticks, rest) = match args.iter().position(|a| a == "--ticks") {
        Some(k) => {
            let n = args.get(k + 1).ok_or(USAGE)?;
            let n: usize = n
                .parse()
                .map_err(|_| format!("--ticks takes a number, not {n}"))?;
            let rest: Vec<&String> = args
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != k && *i != k + 1)
                .map(|(_, a)| a)
                .collect();
            (n, rest)
        }
        None => (4, args.iter().collect()),
    };
    let [verb, given] = rest.as_slice() else {
        return Err(USAGE.to_string());
    };
    if verb.as_str() != "run" {
        return Err(USAGE.to_string());
    }
    let text = if given.as_str() == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("standard input: {e}"))?;
        text
    } else {
        std::fs::read_to_string(given.as_str()).map_err(|e| format!("{given}: {e}"))?
    };
    Ok(shown(&run(
        &Program::new(&text),
        &Recording::of_block(&text, ticks),
    )))
}

/// What the engine says, one line for each finding, then one for the value and the effects of each
/// tick or one for the stop.
fn shown(outcome: &Outcome) -> Vec<String> {
    let (findings, rest) = match outcome {
        Outcome::Error { findings } => (findings, Vec::new()),
        Outcome::Values { findings, ticks } => (
            findings,
            ticks
                .iter()
                .enumerate()
                .map(|(k, tick)| {
                    let value = match &tick.value {
                        Some(value) => format!("{value:?}"),
                        None => "no value".to_string(),
                    };
                    let effects = tick.effects.iter();
                    let effects = effects.map(|e| format!("   {:?} -> {}", e.value, e.target));
                    format!("tick {}   {value}{}", k + 1, effects.collect::<String>())
                })
                .collect(),
        ),
        Outcome::Stop { reason, findings } => (findings, vec![format!("stops    {reason}")]),
    };
    findings
        .iter()
        .map(|f| format!("finding  {} line {}", f.code, f.line))
        .chain(rest)
        .collect()
}
