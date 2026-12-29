//! What is said of the expressions of a program that performs, as data: what each gives and costs, those first for which one
//! asks.

use std::cmp::Reverse;
use std::ops::Range;
use std::time::Duration;

use crate::cost::{Cost, Costs, Takes};
use crate::glance::Looked;
use crate::graph::in_a_word;
use crate::json::Json;
use crate::project::Project;

/// How many expressions an answer has where the question says nothing of it, and at most.
const MANY: usize = 30;
const MOST: usize = 500;

/// How many characters of an expression and of its value are said.
const TEXT: usize = 100;
const VALUE: usize = 60;

/// By what the expressions stand in their order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By {
    /// By how long they take themselves, on the processor or on the graphics card.
    #[default]
    Own,
    /// By how long all takes that stands in them.
    Whole,
    /// By how many bytes they give, or have copied to the graphics card and back.
    Bytes,
    /// As they stand in the text.
    Text,
}

impl By {
    pub const NAMES: [&'static str; 4] = ["own", "whole", "bytes", "text"];

    pub fn read(name: &str) -> Option<By> {
        let place = By::NAMES.iter().position(|of| *of == name)?;
        Some([By::Own, By::Whole, By::Bytes, By::Text][place])
    }

    pub fn name(self) -> &'static str {
        By::NAMES[self as usize]
    }
}

/// What someone wants to know of the expressions of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub by: By,
    /// How many of them at most.
    pub most: usize,
    /// Only those that begin in this line of their file.
    pub line: Option<u32>,
}

impl Default for Question {
    fn default() -> Question {
        Question {
            by: By::default(),
            most: MANY,
            line: None,
        }
    }
}

impl Question {
    pub const MOST: usize = MOST;

    /// The question as it stands in the arguments of a call, or what is wrong with it.
    pub fn read(given: &Json) -> Result<Question, String> {
        let mut question = Question::default();
        if let Some(by) = given.get("by") {
            let by = by.text().and_then(By::read);
            question.by = by.ok_or_else(|| format!("\"by\" is one of {}", By::NAMES.join(", ")))?;
        }
        if let Some(most) = given.get("most") {
            let most = most.int().and_then(|n| usize::try_from(n).ok());
            let most = most.filter(|n| (1..=MOST).contains(n));
            question.most = most.ok_or_else(|| format!("\"most\" is a number from 1 to {MOST}"))?;
        }
        if let Some(line) = given.get("line") {
            let line = line.int().and_then(|n| u32::try_from(n).ok());
            let line = line.filter(|n| *n > 0);
            question.line = Some(line.ok_or("\"line\" is the number of a line, from 1 on")?);
        }
        Ok(question)
    }

    /// Its arguments, as [`Question::read`] takes them.
    pub fn json(&self) -> Json {
        let line = self.line.map(|line| ("line", Json::Int(i64::from(line))));
        let entries = [
            ("by", self.by.name().into()),
            ("most", Json::Int(self.most as i64)),
        ];
        Json::object(entries.into_iter().chain(line))
    }
}

/// What is known of an expression.
struct Node<'n> {
    at: &'n Range<usize>,
    looked: Option<&'n Looked>,
    cost: Option<&'n Cost>,
}

pub(super) fn told(
    project: &Project,
    values: &[Looked],
    costs: &Costs,
    question: &Question,
) -> Json {
    let tick = costs.tick;
    let mut nodes: Vec<(Node<'_>, &str, u32, &str)> = Vec::new();
    for node in both(values, costs) {
        // The parts of the program that stand in none of its files are not for whoever reads these.
        let Some((file, at)) = project.placed(node.at.clone()) else {
            continue;
        };
        let line = 1 + file.text[..at.start].matches('\n').count() as u32;
        if question.line.is_none_or(|of| of == line) {
            let text = match at.is_empty() {
                // A stage of a `|>` has only a beginning.
                true => file.text[at.start..].lines().next().unwrap_or_default(),
                false => &file.text[at],
            };
            nodes.push((node, &file.name, line, text));
        }
    }
    let cost = |of: &Node<'_>| of.cost.map(|of| (of.own, of.whole, of.gives));
    nodes.sort_by_key(|(of, ..)| {
        let (own, whole, gives) = cost(of).unwrap_or_default();
        Reverse(match question.by {
            By::Own => (most(&own).as_nanos(), most(&whole).as_nanos()),
            By::Whole => (most(&whole).as_nanos(), 0),
            By::Bytes => (u128::from(gives.max(own.up).max(own.down)), 0),
            By::Text => (0, 0),
        })
    });
    let left_out = nodes.len().saturating_sub(question.most);
    nodes.truncate(question.most);
    let nodes = Json::list(nodes, |(node, file, line, text)| {
        let mut entries = vec![
            ("file", file.into()),
            ("line", Json::Int(i64::from(line))),
            ("text", Json::Text(short(text, TEXT))),
        ];
        entries.extend(node.looked.into_iter().flat_map(gives));
        entries.extend(node.cost.into_iter().flat_map(|of| cost_of(of, tick)));
        Json::object(entries)
    });
    let islands = Json::list(&costs.islands, |of| {
        Json::object([
            ("name", of.name.as_str().into()),
            ("every_ms", ms(of.every)),
            ("takes_ms", ms(of.takes)),
            ("longest_ms", ms(of.longest)),
        ])
    });
    let mut all = vec![("may_take_ms", ms(tick)), ("cpu_ms", ms(costs.cpu))];
    all.extend(costs.gpu.map(|gpu| ("gpu_ms", ms(gpu))));
    all.extend((!costs.waits.is_zero()).then_some(("waits_ms", ms(costs.waits))));
    all.push(("cpu_beside_ms", ms(costs.cpu_beside)));
    let beside = costs.gpu_beside.filter(|of| !of.is_zero());
    all.extend(beside.map(|gpu| ("gpu_beside_ms", ms(gpu))));
    all.extend(moved(costs.up, costs.down));
    let mut entries = vec![
        ("program", project.program().name.as_str().into()),
        ("tick", Json::object(all)),
        ("islands", islands),
        ("nodes", nodes),
    ];
    entries.extend((left_out > 0).then_some(("left_out", Json::Int(left_out as i64))));
    Json::object(entries)
}

/// The expressions of which something is known, in the order of the text.
fn both<'n>(values: &'n [Looked], costs: &'n Costs) -> Vec<Node<'n>> {
    let key = |at: &Range<usize>| (at.start, Reverse(at.end));
    let mut nodes: Vec<Node<'_>> = Vec::with_capacity(values.len().max(costs.of.len()));
    let (mut values, mut costs) = (values.iter().peekable(), costs.of.iter().peekable());
    loop {
        let of = [
            values.peek().map(|of| &of.at),
            costs.peek().map(|of| &of.at),
        ];
        let Some(at) = of.into_iter().flatten().min_by_key(|at| key(at)) else {
            return nodes;
        };
        nodes.push(Node {
            at,
            looked: values.next_if(|of| of.at == *at),
            cost: costs.next_if(|of| of.at == *at),
        });
    }
}

/// What it gives, in a word.
fn gives(of: &Looked) -> impl Iterator<Item = (&'static str, Json)> {
    let gives = in_a_word(of, VALUE).text;
    let gives = (!gives.is_empty()).then_some(("gives", Json::Text(gives)));
    let lacks = of.lacks.as_ref();
    let lacks = lacks.map(|(why, _)| ("lacks", Json::Text(short(why, VALUE))));
    let places = (of.places > 1).then_some(("places", Json::Int(of.places as i64)));
    gives.into_iter().chain(lacks).chain(places)
}

/// What it costs; what would be nothing is left out.
fn cost_of(of: &Cost, tick: Duration) -> impl Iterator<Item = (&'static str, Json)> {
    let time = |name, of: Duration| (of.as_nanos() >= 100).then_some((name, ms(of)));
    let part = most(&of.own).as_secs_f64() / tick.as_secs_f64().max(1e-9);
    let part = (part >= 0.001).then_some(("percent", number(100.0 * part, 1)));
    let estimate = |name, of: &Takes| of.is_an_estimate.then_some((name, Json::Bool(true)));
    let is_more = of.whole != of.own;
    let whole = |of: Duration| if is_more { of } else { Duration::ZERO };
    let times = [
        time("cpu_ms", of.own.cpu),
        time("gpu_ms", of.own.gpu),
        time("waits_ms", of.own.waits),
        part,
        estimate("estimate", &of.own),
        time("whole_cpu_ms", whole(of.whole.cpu)),
        time("whole_gpu_ms", whole(of.whole.gpu)),
        estimate("whole_estimate", &of.whole).filter(|_| is_more),
    ];
    let bytes = (of.gives > 0).then_some(("bytes", Json::Int(of.gives as i64)));
    let moved = moved(of.own.up, of.own.down);
    times.into_iter().flatten().chain(bytes).chain(moved)
}

fn moved(up: u64, down: u64) -> impl Iterator<Item = (&'static str, Json)> {
    let of = [("bytes_to_gpu", up), ("bytes_from_gpu", down)];
    let of = of.into_iter().filter(|(_, bytes)| *bytes > 0);
    of.map(|(name, bytes)| (name, Json::Int(bytes as i64)))
}

/// The longest of the times that it takes.
fn most(of: &Takes) -> Duration {
    of.longest().max(of.waits)
}

fn ms(of: Duration) -> Json {
    number(of.as_secs_f64() * 1000.0, 4)
}

fn number(of: f64, digits: usize) -> Json {
    Json::Number(format!("{of:.digits$}"))
}

/// The text in one line, and of a long one only how it begins.
fn short(text: &str, longest: usize) -> String {
    let mut out = String::new();
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
        if let Some((end, _)) = out.char_indices().nth(longest) {
            out.truncate(end);
            out.push('…');
            break;
        }
    }
    out
}
