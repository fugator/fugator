//! What the host does with the voices of a program, beside what the model says of it.

use std::collections::HashMap;
use std::ops::ControlFlow;

use fugator::media::{Does, Played};
use fugator::play::{Change, Host, Incoming, New, play};
use fugator::{Finding, Outcome, Program, Tick, Value};

/// The output of the programs in `voices.py`.
const OUTPUT: &str = "boxen";
/// How many ticks of `show` begin with each one of `main`.
const OF_SHOW: u64 = 2;

/// A host that takes no time and brings what the script of a program says.
struct Hears<'t> {
    script: HashMap<u64, Vec<&'t str>>,
    ticks: u64,
    refused: Option<&'static str>,
    /// The voices of the last tick, each with its name.
    before: Vec<(u64, String)>,
    heard: Vec<Tick>,
}

impl Host for Hears<'_> {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        let lines = self.script.remove(&k).unwrap_or_default().into_iter();
        let lines = lines.map(|line| Incoming::Line(line.to_string())).collect();
        (k < OF_SHOW * self.ticks).then_some(lines)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, judged: Result<(), &'static str>) {
        self.refused = self.refused.or(judged.err());
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        // Where a tick gives nothing to the output, nothing is heard of it.
        self.heard.push(Tick {
            value: Some(Value::String(String::new())),
            effects: Vec::new(),
            is_dark: false,
        });
        ControlFlow::Continue(())
    }

    fn sounds(&mut self, output: &str, tick: Played) {
        if output != OUTPUT {
            return;
        }
        let now: Vec<(u64, String)> = tick
            .voices
            .iter()
            .map(|of| (of.voice, of.name.clone()))
            .collect();
        let ended = self.before.iter().filter(|of| !now.contains(of));
        let ended = ended.map(|(_, name)| format!("{name} endet"));
        let voices = tick.voices.iter().map(|of| {
            let does = match of.does {
                Does::Waits => "wartet",
                Does::Plays => "spielt",
                Does::Jumps => "springt",
            };
            format!("{} {does} {}", of.name, of.place)
        });
        let said: Vec<String> = ended.chain(voices).collect();
        let last = self.heard.last_mut().expect("a tick of `main` gives it");
        last.value = Some(Value::String(said.join(", ")));
        self.before = now;
    }

    fn changes(&mut self) -> Option<New> {
        None
    }

    fn changed(&mut self, _: Change<'_>, _: &[Finding]) {}
}

/// What the engine says to a program of `voices.py`: the value of each tick is a text as `model.py` writes it.
pub fn answer(program: &Program<'_>, ticks: usize) -> Outcome {
    let mut script: HashMap<u64, Vec<&str>> = HashMap::new();
    for line in program.text.lines() {
        if let Some((k, line)) = line
            .strip_prefix(";; @ ")
            .and_then(|line| line.split_once(' '))
        {
            let k = k.parse().expect("a script names its ticks");
            script.entry(k).or_default().push(line);
        }
    }
    let mut host = Hears {
        script,
        ticks: ticks as u64,
        refused: None,
        before: Vec::new(),
        heard: Vec::new(),
    };
    match (play(program, None, &mut host), host.refused) {
        (Outcome::Values { findings, .. }, Some(reason)) => Outcome::Stop {
            reason: reason.to_string(),
            findings,
            at: None,
        },
        (Outcome::Values { findings, .. }, None) => Outcome::Values {
            findings,
            ticks: host.heard,
        },
        (outcome, _) => outcome,
    }
}
