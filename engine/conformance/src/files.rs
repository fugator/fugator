//! What the engine reads from files, beside what the model reads from the same bytes.

use std::ops::ControlFlow;

use fugator::play::{Change, Contents, Host, Incoming, New, Unreadable, play};
use fugator::{Finding, Outcome, Program, Tick, Value};

/// How `model.py` says that what is in a file cannot be read, and in which line; no code of a rule.
const UNREADABLE: &str = "E-UNREADABLE";

/// The time zone of the computer on which the model reads a file; at which point its clock stands plays no part.
const CLOCK: &str = "wall-clock 2026-12-22T19:47:21+01:00";

/// A host with one file and time for one tick.
struct Reads {
    comes: Option<Vec<Incoming>>,
    ticks: Vec<Tick>,
    unreadable: Option<Unreadable>,
    refused: Option<&'static str>,
}

impl Host for Reads {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, _: u64) -> Option<Vec<Incoming>> {
        self.comes.take()
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, judged: Result<(), &'static str>) {
        self.refused = self.refused.or(judged.err());
    }

    fn reads(&mut self, _: &str, _: &Contents, read: Result<(), Unreadable>) {
        self.unreadable = read.err();
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }

    fn changes(&mut self) -> Option<New> {
        None
    }

    fn changed(&mut self, _: Change<'_>, _: &[Finding]) {}
}

/// What the engine says to a program in the first tick, while the file of its source `x` holds these bytes, each a
/// character here.
pub fn answer(program: &Program<'_>, content: &str) -> Outcome {
    let bytes = content.chars().map(|c| u8::try_from(c).unwrap_or(b'?'));
    let contents = Contents {
        bytes: Ok(bytes.collect()),
        before: None,
        is_whole: true,
    };
    // Only a program with such a type is told of a clock.
    let clock = program
        .text
        .contains("WallTime")
        .then(|| Incoming::Clock(CLOCK.to_string()));
    let file = Incoming::File("x".to_string(), contents);
    let mut host = Reads {
        comes: Some(clock.into_iter().chain([file]).collect()),
        ticks: Vec::new(),
        unreadable: None,
        refused: None,
    };
    let outcome = play(program, None, &mut host);
    let Outcome::Values { findings, .. } = outcome else {
        return outcome;
    };
    if let Some(reason) = host.refused {
        return Outcome::Stop {
            reason: reason.to_string(),
            findings,
            at: None,
        };
    }
    if let Some(Unreadable { line, .. }) = host.unreadable {
        let code = UNREADABLE.to_string();
        let line = line.unwrap_or(0);
        return Outcome::Error {
            findings: vec![Finding { code, line }],
        };
    }
    for value in host.ticks.iter_mut().filter_map(|tick| tick.value.as_mut()) {
        without_the_reasons(value);
    }
    Outcome::Values {
        findings,
        ticks: host.ticks,
    }
}

/// Leaves of the text of each `Error` in a value of a file what `model.py` leaves of it: the file and the line.
fn without_the_reasons(value: &mut Value) {
    match value {
        Value::List(values) => values.iter_mut().for_each(without_the_reasons),
        Value::Map(entries) => {
            let values = entries.iter_mut().map(|(_, value)| value);
            values.for_each(without_the_reasons);
        }
        Value::Case { payload, .. } => payload.iter_mut().for_each(without_the_reasons),
        Value::Record { name, fields } => {
            for (field, value) in fields {
                match value {
                    Value::String(text) if name == "Error" && field == "text" => {
                        let of = text.split_once(", line ");
                        let of = of.and_then(|(file, why)| Some((file, why.split_once(": ")?.0)));
                        if let Some((file, line)) = of {
                            *text = format!("{file}, {line}");
                        }
                    }
                    other => without_the_reasons(other),
                }
            }
        }
        _ => {}
    }
}
