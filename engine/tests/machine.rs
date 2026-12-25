//! Relations between the text of a `states` and its diagram, and between the diagram and its places. Nowhere stands here
//! what a program gives: a diagram is what the text says, whether or not it runs.

use fugator::graph::diagram::Diagram;
use fugator::graph::drawing::{Piece, Way};
use fugator::graph::machine::Machine;
use fugator::graph::{Entry, Graph, Inside, Layout, Node, Point, Rect, of_text};

/// How many diagrams the tests are held against.
const MACHINES: usize = 600;

/// The states there are, each written out.
const WHOLE: [&str; 13] = [
    "(A)",
    "(B)",
    "(C (D))",
    "(C (E))",
    "(F 1)",
    "(F 2)",
    "(P (A) (D))",
    "(P (A) (E))",
    "(P (B) (D))",
    "(P (B) (E))",
    "(Q (C (D)) 1)",
    "(Q (C (E)) 2)",
    "(Q (A) 1)",
];

/// Patterns, some of which stand for several of them, and of these some that say the same.
const PATTERNS: [&str; 16] = [
    "_",
    "alles",
    "(A)",
    "(B)",
    "(C _)",
    "(C art)",
    "(C (D))",
    "(C (E))",
    "(F _)",
    "(F 1)",
    "(P _ _)",
    "(P (A) _)",
    "(P _ (D))",
    "(P (A) (D))",
    "(Q (C _) _)",
    "(Q _ _)",
];

/// Goals, some of which only show while the program runs.
const GOALS: [&str; 9] = [
    "(A)",
    "(B)",
    "(C (D))",
    "(C art)",
    "(F (+ n 1))",
    "(P (B) (E))",
    "(Q (C (D)) 1)",
    "ziel",
    "(if n (A) (B))",
];

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % n
    }

    fn of<'s>(&mut self, list: &[&'s str]) -> &'s str {
        list[self.below(list.len())]
    }
}

/// A line as it is written, with the pattern of its group.
struct Written {
    group: &'static str,
    goal: &'static str,
    is_back: bool,
}

/// A `states` by chance: its text, its start, and its lines as they follow.
fn machine(chance: &mut Chance) -> (String, &'static str, Vec<Written>) {
    let start = chance.of(&GOALS);
    let mut text = format!("(states {start} :events op");
    let mut lines = Vec::new();
    for _ in 0..chance.below(7) {
        let group = chance.of(&PATTERNS);
        text += &format!("\n  ({group}");
        for _ in 0..=chance.below(3) {
            let is_back = chance.below(4) == 0;
            let goal = chance.of(if is_back { &PATTERNS } else { &GOALS });
            let head = if is_back { "back-to" } else { "to" };
            let behind = chance.of(&[":on (Go)", ":after 2.0", ":when (< n 3)"]);
            text += &format!(" ({head} {goal} {behind})");
            lines.push(Written {
                group,
                goal,
                is_back,
            });
        }
        text += ")";
    }
    (text + ")", start, lines)
}

fn machine_of(node: &Node) -> Option<&Machine> {
    match &node.opens {
        Some(Inside::States(machine)) => Some(machine),
        _ => None,
    }
}

fn with_each(mut test: impl FnMut(&str, &str, &[Written], &Graph, &Machine)) {
    let mut chance = Chance(7);
    for _ in 0..MACHINES {
        let (text, start, lines) = machine(&mut chance);
        let graph = of_text(&text).expect("a text");
        let mut machines = graph.nodes.iter().filter_map(machine_of);
        let machine = machines.next().expect("a diagram");
        assert!(machines.next().is_none(), "{text}");
        test(&text, start, &lines, &graph, machine);
    }
}

/// The states that a pattern or a goal stands for: a name and what is computed stand for every value.
fn stands_for(text: &str) -> Vec<usize> {
    let is_one = |whole: &&str| matches(&words(text), &words(whole)).is_some_and(|at| at.0 == 0);
    let states = WHOLE.iter().enumerate();
    let states = states.filter(|(_, whole)| is_one(whole));
    states.map(|(k, _)| k).collect()
}

/// Brackets and what stands between them.
fn words(text: &str) -> Vec<String> {
    let text = text.replace('(', " ( ").replace(')', " ) ");
    text.split_whitespace().map(String::from).collect()
}

/// How many words are left of both when the first value of one stands for the first of the other.
fn matches(pattern: &[String], whole: &[String]) -> Option<(usize, usize)> {
    let is_a_case = |of: &[String]| {
        of[0] == "("
            && of
                .get(1)
                .is_some_and(|of| of.starts_with(char::is_uppercase))
    };
    let behind = |of: &[String]| {
        let mut open = 0;
        let end = of.iter().position(|word| {
            open += i32::from(word == "(") - i32::from(word == ")");
            open == 0
        });
        of.len() - end.expect("its bracket closes") - 1
    };
    let (after, rest) = (behind(pattern), behind(whole));
    if !is_a_case(pattern) {
        let is_a_number = pattern[0].starts_with(|c: char| c.is_ascii_digit());
        return (!is_a_number || pattern[0] == whole[0]).then_some((after, rest));
    }
    if !is_a_case(whole) || pattern[1] != whole[1] {
        return None;
    }
    let (mut these, mut those) = (&pattern[2..], &whole[2..]);
    while these[0] != ")" && those[0] != ")" {
        let (a, b) = matches(these, those)?;
        (these, those) = (&these[these.len() - a..], &those[those.len() - b..]);
    }
    (these[0] == those[0]).then_some((after, rest))
}

/// Whether a pattern or a goal says nothing of the state.
fn says_nothing(text: &str) -> bool {
    stands_for(text).len() == WHOLE.len()
}

/// Each line is an arrow, in the order of the text, and leads from the state of its group to its goal (STATES-02,
/// STATES-19); where one of them is every state, it has none.
#[test]
fn each_line_is_an_arrow() {
    with_each(|text, start, lines, _, machine| {
        assert_eq!(machine.lines.len(), lines.len(), "{text}");
        let is = |state: Option<usize>, written: &str| match state {
            Some(state) => {
                let of = &text[machine.states[state].range.clone()];
                stands_for(of) == stands_for(written)
            }
            None => says_nothing(written),
        };
        for (line, of) in machine.lines.iter().zip(lines) {
            assert!(is(line.from, of.group), "{} in {text}", of.group);
            assert!(is(line.to, of.goal), "{} in {text}", of.goal);
            assert_eq!(line.is_back, of.is_back);
            let written = &text[line.range.clone()];
            assert!(written.contains(of.goal) && written.starts_with('('));
            assert!(!line.words.is_empty());
        }
        assert!(is(machine.start, start), "{start} in {text}");
    });
}

/// Nothing that stands in a line is lost: a value is seen in the diagram, to a name from outside leads a wire, and what
/// is read there the node says.
#[test]
fn nothing_of_a_line_is_lost() {
    let lines = [
        "(to (B) :when IT)",
        "(to (B) :after IT)",
        "(to (B) :on (Go) :when IT)",
        "(to (B) :when (< 2 IT))",
        "(back-to _ :after IT)",
        "(to IT :when true)",
        "(to (B IT) :when true)",
        "(to)",
        "(away IT)",
        "IT",
    ];
    for line in lines {
        let with = |it: &str| {
            let text = format!("(let [q (g 1)] (states (A) ((A) {line} (to (B) :after 1.0))))");
            let text = text.replace("IT", it);
            (of_text(&text).expect("a text"), text)
        };
        let states = |graph: &Graph| {
            let node = graph.nodes.iter().find(|node| node.opens.is_some());
            node.expect("it has a diagram").clone()
        };
        if !line.contains("IT") {
            let node = states(&with("").0);
            assert_eq!(machine_of(&node).unwrap().lines.len(), 2, "{line}");
            continue;
        }
        let (graph, text) = with("\"lost\"");
        let node = states(&graph);
        let machine = machine_of(&node).expect("a diagram");
        let mut words = machine.lines.iter().map(|line| &line.words);
        let mut titles = machine.states.iter().map(|state| &state.title);
        let is_seen = |of: &String| of.contains("lost");
        assert!(words.any(is_seen) || titles.any(is_seen), "{text}");
        let (graph, text) = with("q.x");
        let inputs = states(&graph).inputs;
        let is_it =
            |of: &fugator::graph::Input| of.written == ".x" && text[of.range.clone()] == *"q.x";
        assert!(
            inputs.iter().any(|of| of.of == Entry::Wire && is_it(of)),
            "{text}"
        );
        let (graph, text) = with("wall-clock");
        assert_eq!(states(&graph).reads, ["wall-clock"], "{text}");
    }
}

/// Each state that the text says has one box, and it lies in the smallest that stands for more: no other lies between
/// them. What stands for the same has the same box.
#[test]
fn each_state_has_one_box() {
    let mut nested = 0;
    with_each(|text, start, lines, _, machine| {
        let states = &machine.states;
        let stand: Vec<Vec<usize>> = states
            .iter()
            .map(|state| stands_for(&text[state.range.clone()]))
            .collect();
        let written = lines.iter().flat_map(|line| [line.group, line.goal]);
        for of in written.chain([start]).filter(|of| !says_nothing(of)) {
            let same = stand.iter().filter(|states| **states == stands_for(of));
            assert_eq!(same.count(), 1, "{of} in {text}");
        }
        let holds = |a: usize, b: usize| {
            stand[a].len() > stand[b].len() && stand[b].iter().all(|k| stand[a].contains(k))
        };
        for (k, state) in states.iter().enumerate() {
            let mut others = 0..states.len();
            match state.around {
                None => assert!(!others.any(|of| holds(of, k)), "{} in {text}", state.title),
                Some(around) => {
                    nested += 1;
                    assert!(around < k && holds(around, k));
                    let between = others.any(|of| holds(around, of) && holds(of, k));
                    assert!(!between, "{} in {text}", state.title);
                }
            }
        }
    });
    assert!(nested > MACHINES / 2, "{nested}");
}

fn is_in(of: &Rect, at: &Rect) -> bool {
    let is_beside = at.x < of.x && of.x + of.width < at.x + at.width;
    is_beside && at.y < of.y && of.y + of.height < at.y + at.height
}

fn lie_on(a: &Rect, b: &Rect) -> bool {
    let beside = a.x < b.x + b.width && b.x < a.x + a.width;
    beside && a.y < b.y + b.height && b.y < a.y + a.height
}

fn end(way: &Way) -> Point {
    match way.pieces.last() {
        Some(Piece::To(end)) => *end,
        _ => panic!("no arrow ends in a corner"),
    }
}

/// The boxes lie in one another as the states do, and else none lies on another. An arrow leaves the box of its group
/// beside no other, ends at that of its goal, and between them runs over none.
#[test]
fn no_arrow_runs_over_a_box() {
    with_each(|text, _, _, graph, machine| {
        let layout = Layout::of(graph);
        let node = graph.nodes.iter().position(|node| node.opens.is_some());
        let node = node.expect("it has a diagram");
        let (at, diagram) = layout.diagram(node).expect("it is open");
        let Diagram { boxes, arrows, .. } = diagram;
        let box_ = Rect {
            x: at.x - layout.boxes[node].x,
            y: at.y - layout.boxes[node].y,
            width: diagram.width,
            height: diagram.height,
        };
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            ..layout.boxes[node]
        };
        assert!(is_in(&box_, &whole), "{text}");
        let around = |mut of: usize, outer: usize| loop {
            match machine.states[of].around {
                Some(next) if next == outer => return true,
                Some(next) => of = next,
                None => return false,
            }
        };
        for a in 0..boxes.len() {
            for b in 0..boxes.len() {
                match (a == b, around(a, b), around(b, a)) {
                    (false, true, _) => assert!(is_in(&boxes[a], &boxes[b]), "{text}"),
                    (false, false, false) => assert!(!lie_on(&boxes[a], &boxes[b]), "{text}"),
                    _ => {}
                }
            }
        }
        let rights = boxes.iter().map(|of| of.x + of.width);
        let right = rights.fold(0.0, f64::max);
        // Which boxes a piece meets that runs from here to the right.
        let meets = |from: Point| {
            let boxes = boxes.iter().enumerate();
            let meets = boxes.filter(move |(_, of)| {
                of.y < from.y && from.y < of.y + of.height && from.x + 1.5 < of.x + of.width
            });
            meets.map(|(k, _)| k).collect::<Vec<_>>()
        };
        assert_eq!(arrows.len(), machine.lines.len());
        for (line, way) in machine.lines.iter().zip(arrows) {
            let end = end(way);
            if let Some(from) = line.from {
                let of = boxes[from];
                assert!((way.from.x - of.x - of.width).abs() < 0.001, "{text}");
                assert!(of.y < way.from.y && way.from.y < of.y + of.height, "{text}");
                assert!(meets(way.from).iter().all(|&k| around(from, k)), "{text}");
            }
            let Some(to) = line.to else {
                assert!(end.x > right, "{text}");
                continue;
            };
            let of = boxes[to];
            assert!((end.x - of.x - of.width).abs() < 2.0, "{text}");
            assert!(of.y < end.y && end.y < of.y + of.height, "{text}");
            assert!(meets(end).iter().all(|&k| around(to, k)), "{text}");
            let between = way.pieces.iter().filter_map(|piece| match piece {
                Piece::Around(corner, to) => Some([corner.x, to.x]),
                _ => None,
            });
            assert!(between.flatten().all(|x| x > right), "{text}");
        }
    });
}

/// A closed node shows nothing of its diagram and is no larger.
#[test]
fn a_node_opens_and_closes() {
    with_each(|_, _, _, graph, _| {
        let node = graph.nodes.iter().position(|node| node.opens.is_some());
        let node = node.expect("it has a diagram");
        let mut closed = graph.clone();
        closed.nodes[node].is_open = false;
        let [open, shut] = [graph, &closed].map(Layout::of);
        assert!(shut.diagram(node).is_none() && shut.opener(&closed, node).is_some());
        let [open, shut] = [open, shut].map(|of| of.boxes[node]);
        assert!(shut.height <= open.height && shut.width <= open.width);
    });
}
