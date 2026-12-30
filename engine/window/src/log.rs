//! What the engine has told of a program since that was opened, in the order it came, so that one can still read it when
//! it holds no more. What comes with nearly every tick becomes one row after a while, and of each kind only the last
//! ones stay, so a show can run for weeks.

mod view;

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

use fugator::Clocks;
use fugator::command::{ENDED, Placed, Reason, State, Told};

use crate::desk::in_words;
use crate::text::called;
use crate::texts::{self, Words, plain};
use view::Filter;

/// So many rows of a kind stay at least, and at most a quarter more.
const MOST: usize = 1000;

/// When what comes from the same source shares a row.
#[derive(Clone, Copy)]
struct Shares {
    /// It goes on as long as no more ticks than these lie between.
    apart: usize,
    /// So many of what goes on have a row of their own each, before all that follow share one.
    singly: usize,
}

/// Two notes that follow each other closely are to be read, but not each value of a lamp.
const VALUES: Shares = Shares {
    apart: 15,
    singly: 10,
};

/// A computer that is too slow is so for a while, and one row says that.
const LATENESS: Shares = Shares {
    apart: 300,
    singly: 0,
};

/// The most letters of a row.
const LETTERS: usize = 500;

/// Of what kind a row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind {
    /// Something is wrong, or what was asked for did not happen.
    Error,
    Hint,
    /// How it goes with the program and its versions.
    Program,
    /// How it is with the devices, and what they have delivered.
    Device,
    /// The lines that were taken, and what else moves a Control.
    Line,
    /// What the program sends.
    Effect,
}

impl Kind {
    const ALL: [Kind; 6] = [
        Kind::Error,
        Kind::Hint,
        Kind::Program,
        Kind::Device,
        Kind::Line,
        Kind::Effect,
    ];

    /// What stands on its button.
    fn title(self) -> &'static str {
        match self {
            Kind::Error => "errors",
            Kind::Hint => "hints",
            Kind::Program => "program",
            Kind::Device => "devices",
            Kind::Line => "lines",
            Kind::Effect => "effects",
        }
    }
}

/// A line of a file.
pub type Place = (String, u32);

/// What there is to say in a row.
struct Said {
    kind: Kind,
    /// Where it comes from or goes to: a file, a device, a Control or an output.
    source: String,
    says: String,
    /// Where in the program it is.
    at: Option<Place>,
}

impl Said {
    fn of(kind: Kind, source: &str, says: impl Into<String>) -> Said {
        Said {
            kind,
            source: cut(source.to_string()),
            says: cut(says.into()),
            at: None,
        }
    }

    fn at(self, at: Option<Place>) -> Said {
        Said { at, ..self }
    }
}

struct Row {
    /// Counted from the first one that ever was.
    number: u64,
    said: Said,
    /// The last tick before it; 0 where there was none.
    tick: usize,
    moment: SystemTime,
    /// How many share the row, of which it shows the last one, and when that came.
    times: usize,
    until: SystemTime,
}

/// What comes again and again.
struct Run {
    /// The tick of the last one, and how it shares its row.
    tick: usize,
    shares: Shares,
    length: usize,
    /// The row of the last one.
    row: u64,
}

/// The rows, and which of them one wants to see.
#[derive(Default)]
pub struct Log {
    rows: VecDeque<Row>,
    /// How many there are of each kind.
    counts: [usize; Kind::ALL.len()],
    /// The number of the next row.
    next: u64,
    /// By what it is that comes again and again.
    runs: HashMap<(Kind, String), Run>,
    /// What the checker has found last.
    found: Vec<Placed>,
    /// The last tick that it knows of.
    tick: usize,
    /// The clocks of the computer, once it has said them.
    clocks: Arc<OnceLock<Clocks>>,
    filter: Filter,
}

impl Log {
    pub fn new() -> Log {
        let log = Log::default();
        let clocks = Arc::clone(&log.clocks);
        std::thread::spawn(move || clocks.set(Clocks::of_the_computer()));
        log
    }

    /// The program that is called so begins, perhaps once more, and so do its ticks.
    pub fn begins(&mut self, program: &str) {
        self.tick = 0;
        self.runs.clear();
        self.adds(Said::of(Kind::Program, program, "begins"));
    }

    /// The program that is called so has ended.
    pub fn ends(&mut self, program: &str) {
        self.runs.clear();
        self.adds(Said::of(Kind::Program, program, "has ended"));
    }

    /// Something is wrong that the engine did not tell by itself.
    pub fn trouble(&mut self, source: &str, problem: &str) {
        self.goes_on(Said::of(Kind::Error, source, problem), None, VALUES);
    }

    /// This is what the checker finds now: only what it did not find the last time is worth a row.
    fn finds(&mut self, findings: &[Placed]) {
        let before = std::mem::replace(&mut self.found, findings.to_vec());
        for of in findings.iter().filter(|of| !before.contains(of)) {
            let kind = if of.error { Kind::Error } else { Kind::Hint };
            let says = format!("{} line {}", of.code, of.line);
            let says = explained(says, texts::of_a_finding(&of.code));
            let at = Some((of.file.clone(), of.line));
            // However many a file has, each has a row.
            self.adds(Said::of(kind, called(&of.file), says).at(at));
        }
    }

    /// Hears what is told of the program that is called so.
    pub fn hears(&mut self, told: &Told, program: &str) {
        // Of what this gives a new value, where it does.
        let mut value_of = None;
        let said = match told {
            Told::Findings(findings) => return self.finds(findings),
            Told::Swapped { from, findings, .. } => {
                let says = format!("a new version performs from tick {from} on");
                self.adds(Said::of(Kind::Program, program, says));
                return self.finds(findings);
            }
            Told::Kept { reason, .. } if reason.says == ENDED => {
                Said::of(Kind::Program, program, ENDED)
            }
            Told::Kept { reason, findings } => {
                let says = format!("the program before plays on: {}", in_words(reason));
                let says = explained(says, texts::of_a_reason(reason));
                self.adds(Said::of(Kind::Error, program, says).at(place(reason)));
                return self.finds(findings);
            }
            Told::Stops(reason) => {
                let says = format!("the engine stops: {}", in_words(reason));
                let says = explained(says, texts::of_a_reason(reason));
                Said::of(Kind::Error, program, says).at(place(reason))
            }
            Told::Found { stored, file, .. } => Said::of(
                Kind::Program,
                stored,
                format!("begins with what {file} holds"),
            ),
            Told::Resumed { island } => Said::of(Kind::Program, island, "goes on where it was"),
            Told::Left { stored, file } => {
                let says = format!("{file} holds something for it, and nothing reads that");
                Said::of(Kind::Hint, stored, says)
            }
            Told::Took { after, line, .. } => {
                self.tick = *after;
                // A slider gives one after the other; what stands in brackets is no value of that.
                let name = line.rsplit_once(' ').filter(|_| !line.contains('('));
                value_of = name.map(|(name, _)| name.to_string());
                Said::of(Kind::Line, source_of(line), line)
            }
            Told::Moved { control, value } => {
                value_of = Some(format!("{control} goes"));
                Said::of(Kind::Line, control, format!("{control} goes to {value}"))
            }
            Told::Refused { line, reason } => {
                value_of = Some(format!("{} {reason}", source_of(line)));
                let says = format!("refused  {line}: {reason}");
                Said::of(Kind::Error, source_of(line), says)
            }
            Told::Device { name, state } => match state {
                State::Open(how) => Said::of(Kind::Device, name, format!("is open: {how}")),
                State::Gone(why) => Said::of(Kind::Error, name, format!("is gone: {why}")),
                State::Closed => Said::of(Kind::Device, name, "is closed"),
            },
            Told::Heard { after, line, .. } => {
                self.tick = *after;
                // The device and its port.
                let port = line.match_indices(' ').nth(1);
                value_of = port.map(|(end, _)| line[..end].to_string());
                Said::of(Kind::Device, source_of(line), line)
            }
            Told::Missed {
                device,
                message,
                reason,
            } => Said::of(Kind::Error, device, format!("missed  {message}: {reason}")),
            Told::Lost {
                name,
                after,
                reason,
            } => {
                let says = format!("ends behind tick {after}: {reason}");
                Said::of(Kind::Error, name, says)
            }
            Told::Dropped {
                expression,
                file,
                line,
            } => {
                let says = format!("dropped  line {line}: {expression}");
                Said::of(Kind::Error, called(file), says).at(Some((file.clone(), *line)))
            }
            Told::Behind(of) => {
                let longest = of.dearest.as_ref().map(|(at, time)| {
                    let word = at.word.as_deref().unwrap_or("what stands");
                    let time = time.as_secs_f64() * 1000.0;
                    format!(", {word} in line {} longest: {time:.1} ms", at.line)
                });
                let says = format!("behind: {}{}", of.says(), longest.unwrap_or_default());
                let at = of.dearest.as_ref();
                let at = at.map(|(at, _)| (at.file.clone(), at.line));
                Said::of(Kind::Hint, &of.island, says).at(at)
            }
            Told::KeepsUp { island } => Said::of(Kind::Hint, island, "keeps up again"),
            // The one is what [`Log::begins`] says, and of the other [`Log::ticks`] hears. An island whose ticks last too long
            // is behind, and that is told. What has pressed Panic stands there already.
            Told::Begins | Told::Tick { .. } | Told::Lasted { .. } | Told::PutOut { .. } => return,
        };
        self.goes_on(said, value_of.as_deref(), VALUES);
    }

    /// Hears what this tick has sent, and how much too late it was.
    pub fn ticks(&mut self, tick: usize, effects: Vec<(String, String)>, late: Option<Duration>) {
        self.tick = tick;
        if let Some(late) = late {
            let says = format!("tick {tick} is {} ms late", late.as_millis());
            self.goes_on(Said::of(Kind::Hint, "clock", says), Some("late"), LATENESS);
        }
        // All that goes to the same place in one tick shares a row.
        let mut places: HashMap<String, usize> = HashMap::new();
        let mut sent: Vec<(String, String)> = Vec::new();
        for (value, target) in effects {
            match places.get(&target) {
                Some(&k) if sent[k].1.len() < LETTERS => sent[k].1 += &format!("   {value}"),
                Some(&k) if !sent[k].1.ends_with('…') => sent[k].1.push('…'),
                Some(_) => {}
                None => {
                    places.insert(target.clone(), sent.len());
                    sent.push((target, value));
                }
            }
        }
        for (target, values) in sent {
            self.goes_on(
                Said::of(Kind::Effect, &target, values),
                Some(&target),
                VALUES,
            );
        }
    }

    /// Gives it a row of its own.
    fn adds(&mut self, said: Said) -> u64 {
        let now = SystemTime::now();
        let kind = said.kind as usize;
        self.counts[kind] += 1;
        let number = self.next;
        self.next += 1;
        self.rows.push_back(Row {
            number,
            said,
            tick: self.tick,
            moment: now,
            times: 1,
            until: now,
        });
        if self.counts[kind] > MOST + MOST / 4 {
            let mut too_many = self.counts[kind] - MOST;
            self.counts[kind] = MOST;
            self.rows.retain(|of| {
                let goes = of.said.kind as usize == kind && too_many > 0;
                too_many -= usize::from(goes);
                !goes
            });
        }
        number
    }

    /// The same for what can come with every tick, as a new value of this, or else always the same: where it goes on for
    /// long, all of it shares the last row. Of anything else nothing gets lost so, as much of it is told only once.
    fn goes_on(&mut self, said: Said, value_of: Option<&str>, shares: Shares) {
        let key = match value_of {
            Some(of) => cut(of.to_string()),
            None => format!("{} {}", said.source, said.says),
        };
        let key = (said.kind, key);
        let run = self.runs.get(&key).filter(|run| run.lasts(self.tick));
        let length = run.map_or(0, |run| run.length) + 1;
        let shared = run
            .filter(|_| length > shares.singly + 1)
            .map(|run| run.row);
        let shared = shared.and_then(|row| self.row(row));
        let row = match shared {
            Some(row) => {
                (row.said, row.times, row.until) = (said, row.times + 1, SystemTime::now());
                row.number
            }
            None => self.adds(said),
        };
        let tick = self.tick;
        if self.runs.len() > 2 * MOST {
            self.runs.retain(|_, run| run.lasts(tick));
            if self.runs.len() > 2 * MOST {
                // So much at once is no longer to be told apart, and needs its place for what follows.
                self.runs.clear();
            }
        }
        self.runs.insert(
            key,
            Run {
                tick,
                shares,
                length,
                row,
            },
        );
    }

    fn row(&mut self, number: u64) -> Option<&mut Row> {
        let k = self.rows.binary_search_by_key(&number, |of| of.number);
        self.rows.get_mut(k.ok()?)
    }

    /// Forgets all rows.
    fn is_emptied(&mut self) {
        self.rows.clear();
        self.runs.clear();
        self.found.clear();
        self.counts = Default::default();
    }
}

impl Run {
    fn lasts(&self, tick: usize) -> bool {
        self.tick.abs_diff(tick) <= self.shares.apart
    }
}

/// What a line is for: the Control in `speed 1.5`, the trigger in `flash`, the list in `(Go show)`.
fn source_of(line: &str) -> &str {
    let mut words = line.split([' ', '(', ')']).filter(|of| !of.is_empty());
    let first = words.next().unwrap_or_default();
    match line.starts_with('(') {
        true => words.next().unwrap_or(first),
        false => first,
    }
}

/// This, and behind it what is wrong, where the vault has a sentence for that.
fn explained(says: String, of: Option<&Words>) -> String {
    match of {
        Some(of) => format!("{says}  {}", plain(&of.says)),
        None => says,
    }
}

fn place(reason: &Reason) -> Option<Place> {
    let at = reason.at.as_ref()?;
    Some((at.file.clone(), at.line))
}

/// The text in one line, as far as a row takes it.
fn cut(text: String) -> String {
    let mut text = match text.contains(char::is_control) {
        true => text.replace(char::is_control, " "),
        false => text,
    };
    if let Some((end, _)) = text.char_indices().nth(LETTERS) {
        text.truncate(end);
        text.push('…');
    }
    text
}
