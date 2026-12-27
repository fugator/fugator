//! What the host does with the voices of a program and what the program shows, beside what the model says of both.

use std::collections::HashMap;
use std::ops::ControlFlow;

use fugator::media::{Does, Played};
use fugator::play::{Change, Host, Incoming, New, Peripheral, play};
use fugator::shown::shown_value;
use fugator::{Finding, Outcome, Program, Tick, Value};

/// The output of the programs in `voices.py`.
const OUTPUT: &str = "boxen";
/// What stands before another version, with how many ticks of `main` lie before it.
const SWAP: &str = ";; === swap ";
/// How many ticks of `show` begin with each one of `main`.
const OF_SHOW: u64 = 2;

/// The lines of a script by their ticks.
type Script<'t> = HashMap<u64, Vec<&'t str>>;

/// A host that takes no time and brings what the script of a program says.
struct Hears<'t> {
    script: Script<'t>,
    /// The versions to come, the next one last.
    versions: Vec<(u64, &'t str)>,
    /// What stands in the files that the next one reads anew.
    loaded: Vec<Incoming>,
    /// The tick of `show` that came last.
    k: u64,
    ticks: u64,
    refused: Option<&'static str>,
    /// The voices of the last tick, each with its name.
    before: Vec<(u64, String)>,
    heard: Vec<Tick>,
    /// What each tick shows.
    shown: Vec<String>,
}

impl Host for Hears<'_> {
    fn begins(&mut self, _: &[Finding]) {}

    fn loads(&mut self, sources: &[Peripheral]) {
        // What the first version reads comes in with the script.
        let Some((_, text)) = self.versions.last().filter(|_| self.k > 0) else {
            return;
        };
        let is_anew = |line: &&str| {
            let name = line.split(' ').next();
            sources
                .iter()
                .any(|source| Some(source.name.as_str()) == name)
        };
        // What the script says of such a source it says of the file that stood there before.
        for lines in self.script.values_mut() {
            lines.retain(|line| !is_anew(line));
        }
        let lines = script(text).remove(&0).unwrap_or_default().into_iter();
        let lines = lines.filter(is_anew);
        self.loaded = lines.map(|line| Incoming::Line(line.to_string())).collect();
    }

    fn loaded(&mut self, _: bool) -> Option<Vec<Incoming>> {
        Some(std::mem::take(&mut self.loaded))
    }

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        self.k = k;
        let lines = self.script.remove(&k).unwrap_or_default().into_iter();
        let lines = lines.map(|line| Incoming::Line(line.to_string())).collect();
        (k < OF_SHOW * self.ticks).then_some(lines)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, judged: Result<(), &'static str>) {
        self.refused = self.refused.or(judged.err());
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        let shown = tick.value.as_ref().map(shown_value);
        self.shown.push(shown.unwrap_or_else(|| "None".to_string()));
        // Where a tick gives nothing to the output, nothing is heard of it.
        self.heard.push(Tick {
            value: Some(Value::String(String::new())),
            lack: None,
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
        // It takes the place of the one before with the next tick of `main`.
        let (_, text) = self
            .versions
            .last()
            .filter(|(after, _)| self.k + 1 == OF_SHOW * after)?;
        Some(New {
            text: text.to_string(),
            confirm: false,
        })
    }

    fn changed(&mut self, change: Change<'_>, _: &[Finding]) {
        self.versions.pop();
        if let Change::Kept { .. } | Change::Wrong = change {
            self.refused = self.refused.or(Some("a version that does not play"));
        }
    }
}

/// The lines `;; @` of a version by their ticks.
fn script(text: &str) -> Script<'_> {
    let mut script = Script::new();
    let lines = text.lines().filter_map(|line| line.strip_prefix(";; @ "));
    for (k, line) in lines.filter_map(|line| line.split_once(' ')) {
        let k = k.parse().expect("a script names its ticks");
        script.entry(k).or_default().push(line);
    }
    script
}

/// What the engine says to a program of `voices.py`: the value of each tick is a text as `model.py` writes it.
pub fn answer(program: &Program<'_>, ticks: usize) -> Outcome {
    let mut versions = program.text.split(SWAP);
    let first = versions.next().unwrap_or_default();
    let versions = versions.map(|of| {
        let (after, text) = of.split_once('\n').expect("a version has a text");
        (after.parse().expect("a swap names its tick"), text)
    });
    let versions: Vec<(u64, &str)> = versions.collect();
    let mut host = Hears {
        script: script(first),
        versions: versions.into_iter().rev().collect(),
        loaded: Vec::new(),
        k: 0,
        ticks: ticks as u64,
        refused: None,
        before: Vec::new(),
        heard: Vec::new(),
        shown: Vec::new(),
    };
    let program = Program {
        text: first,
        ..*program
    };
    let outcome = play(&program, None, &mut host);
    for (tick, shown) in host.heard.iter_mut().zip(&host.shown) {
        let heard = match &tick.value {
            Some(Value::String(heard)) => heard.as_str(),
            _ => "",
        };
        tick.value = Some(Value::String(format!("{heard} | {shown}")));
    }
    match (outcome, host.refused) {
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
