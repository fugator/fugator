//! What the engine reads from files, beside what the model reads from the same bytes.

use std::ops::ControlFlow;

use fugator::play::{Change, Contents, Host, Incoming, New, Unreadable, play};
use fugator::{Finding, Outcome, Program, Tick};

/// How `model.py` says that what is in a file cannot be read, and in which line; no code of a rule.
const UNREADABLE: &str = "E-UNREADABLE";

/// A host with one file and time for one tick.
struct Reads {
    file: Option<Incoming>,
    ticks: Vec<Tick>,
    unreadable: Option<Unreadable>,
    refused: Option<&'static str>,
}

impl Host for Reads {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, _: u64) -> Option<Vec<Incoming>> {
        Some(vec![self.file.take()?])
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
    let mut host = Reads {
        file: Some(Incoming::File("x".to_string(), contents)),
        ticks: Vec::new(),
        unreadable: None,
        refused: None,
    };
    let outcome = play(program, None, &mut host);
    let Outcome::Values { findings, .. } = outcome else {
        return outcome;
    };
    if let Some(Unreadable { line, .. }) = host.unreadable {
        let code = UNREADABLE.to_string();
        let line = line.unwrap_or(0);
        return Outcome::Error {
            findings: vec![Finding { code, line }],
        };
    }
    match host.refused {
        Some(reason) => Outcome::Stop {
            reason: reason.to_string(),
            findings,
            at: None,
        },
        None => Outcome::Values {
            findings,
            ticks: host.ticks,
        },
    }
}
