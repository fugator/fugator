//! Relations between what a program shows of itself while it runs, what it gives, and the places of its graph. What a
//! program gives is not stated here (AGENTS.md rule 30).

use std::ops::ControlFlow;
use std::time::Duration;

use fugator::graph::drawing::{Mark, Piece, Step, Word, drawing};
use fugator::graph::{Graph, Inside, Layout, Rect, live, of_text};
use fugator::play::{Head, Host, Incoming, Seen, play};
use fugator::{Finding, Outcome, Program, Tick, Value};

const TICKS: u64 = 40;

const TEXT: &str = "(defenum Ampel (Aus) (Rot) (Gruen Int) (Teil Weg))
(defenum Weg (Hin) (Zurueck))
(let [ampel (states (Aus)
              ((Aus) (to (Rot) :after 0.05))
              ((Rot) (to (Gruen 1) :after 0.1))
              ((Gruen n) (to (Gruen (+ n 1)) :after 0.03 :when (< n 3)) (to (Teil (Hin)) :when (= n 3)))
              ((Teil _) (to (Teil (Zurueck)) :after 0.02) (back-to (Aus) :after 0.1)))]
  ampel)";

/// Someone who looks while it runs: what it holds behind each tick, and what that gives.
#[derive(Default)]
struct Looks(Vec<Seen>, Vec<Tick>);

impl Host for Looks {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        (k < 2 * TICKS).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn looks(&self) -> bool {
        true
    }

    fn sees(&mut self, seen: Seen) {
        self.0.push(seen);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.1.push(tick);
        ControlFlow::Continue(())
    }
}

fn plays(text: &str) -> Vec<(Seen, Value)> {
    let mut host = Looks::default();
    let outcome = play(&Program::new(text), None, &mut host);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    assert_eq!(
        (host.0.len(), host.1.len()),
        (TICKS as usize, TICKS as usize)
    );
    let values = host.1.into_iter().map(|tick| tick.value.expect("a value"));
    host.0.into_iter().zip(values).collect()
}

fn graph(text: &str, is_open: bool) -> (Graph, usize) {
    let mut graph = of_text(text).expect("a text");
    let node = graph.nodes.iter().position(|of| of.opens.is_some());
    let node = node.expect("one that opens");
    graph.nodes[node].is_open = is_open;
    (graph, node)
}

fn case(value: &Value) -> &str {
    match value {
        Value::Case { name, .. } => name,
        other => panic!("{other:?}"),
    }
}

/// The place that a word takes.
fn place(word: &Word) -> Rect {
    let width = word.text.chars().count() as f64 * word.letters.wide;
    Rect {
        x: word.at.x - if word.is_the_end { width } else { 0.0 },
        y: word.at.y - 8.0,
        width,
        height: 9.0,
    }
}

fn is_in(of: &Rect, at: &Rect) -> bool {
    let beside = at.x <= of.x && of.x + of.width <= at.x + at.width;
    beside && at.y <= of.y && of.y + of.height <= at.y + at.height
}

fn lie_on(a: &Rect, b: &Rect) -> bool {
    let beside = a.x < b.x + b.width && b.x < a.x + a.width;
    beside && a.y < b.y + b.height && b.y < a.y + a.height
}

/// What the drawing says itself.
fn words(graph: &Graph, layout: &Layout) -> Vec<(Rect, String)> {
    let steps = drawing(graph, layout).into_iter();
    let words = steps.filter_map(|step| match step {
        Step::Mark(Mark::Word(word)) => Some((place(&word), word.text)),
        _ => None,
    });
    words.collect()
}

/// A `states` that is closed says its state in its node, where nothing else stands.
#[test]
fn a_closed_one_says_its_state() {
    let (graph, node) = graph(TEXT, false);
    let layout = Layout::of(&graph);
    let others = words(&graph, &layout);
    for (held, value) in plays(TEXT) {
        let marks = live(&graph, &layout, &held);
        let [Mark::Word(word)] = &marks[..] else {
            panic!("{marks:?}");
        };
        assert!(word.text.contains(case(&value)), "{word:?} {value:?}");
        let at = place(word);
        assert!(is_in(&at, &layout.boxes[node]), "{word:?}");
        let other = others.iter().find(|(other, _)| lie_on(&at, other));
        assert!(other.is_none(), "{word:?} on {other:?}");
    }
}

/// One that is open lights the box of its state, with a time in it where nothing else stands, and for a while the arrow
/// of the line that it took. That lies where the arrow lies.
#[test]
fn an_open_one_lights_the_box_of_its_state() {
    let (graph, node) = graph(TEXT, true);
    let layout = Layout::of(&graph);
    let others = words(&graph, &layout);
    let (at, diagram) = layout.diagram(node).expect("it is open");
    let Some(Inside::States(machine)) = &graph.nodes[node].opens else {
        panic!("a `states`");
    };
    let mut lit = Vec::new();
    let (mut arrows, mut dark) = (0, 0);
    for (held, value) in plays(TEXT) {
        let mut boxes = Vec::new();
        for mark in live(&graph, &layout, &held) {
            match mark {
                Mark::Plate(of, ..) => {
                    let is_it = |own: &&Rect| (own.x + at.x, own.y + at.y) == (of.x, of.y);
                    let own = diagram.boxes.iter().position(|own| is_it(&own));
                    boxes.push((own.expect("a box of the diagram"), of));
                }
                Mark::Word(word) => {
                    let place = place(&word);
                    let (_, of) = boxes.last().expect("its box comes before");
                    assert!(is_in(&place, of), "{word:?}");
                    let other = others.iter().find(|(other, _)| lie_on(&place, other));
                    assert!(other.is_none(), "{word:?} on {other:?}");
                }
                Mark::Line(way, _) => {
                    let is_it = |own: &fugator::graph::drawing::Way| {
                        let ([a, b], [c, d]) = ([own.from.x, own.from.y], [way.from.x, way.from.y]);
                        (a + at.x, b + at.y) == (c, d) && own.pieces.len() == way.pieces.len()
                    };
                    assert!(diagram.arrows.iter().any(is_it), "{way:?}");
                    arrows += 1;
                }
                other => panic!("{other:?}"),
            }
        }
        let [(own, of)] = boxes[..] else {
            panic!("{boxes:?} for {value:?}");
        };
        assert!(
            others.iter().any(|(at, _)| is_in(at, &of)),
            "it has a title"
        );
        let says = &TEXT[machine.states[own].range.clone()];
        assert!(says.contains(case(&value)), "{says} {value:?}");
        dark += usize::from(held.states[0].taken.is_none());
        lit.push(own);
    }
    lit.dedup();
    assert!(
        lit.len() > 5 && arrows > 20 && dark > 0,
        "{lit:?} {arrows} {dark}"
    );
}

/// Each head is a line over all tracks of its own `Timeline`, at the time where it stands, and one that stands behind the
/// scale lies at its edge. A `Timeline` that is closed shows none.
#[test]
fn a_head_stands_at_its_time() {
    let text = "(Timeline a (Track x (Key 0:00 0.0) (Key 0:10 1.0)))
(Timeline b (Track y (Key 0:00 0.0) (Key 0:20 1.0)) (Track z (Key 0:05 0.0)))
1";
    let graph = of_text(text).expect("a text");
    let layout = Layout::of(&graph);
    let nodes: Vec<usize> = (0..graph.nodes.len())
        .filter(|&k| graph.nodes[k].opens.is_some())
        .collect();
    let [a, b] = nodes[..] else {
        panic!("{nodes:?}");
    };
    let head = |node: usize, time: f64| Head {
        at: graph.nodes[node].range.start,
        time,
    };
    let lines = |graph: &Graph, heads: Vec<Head>| -> Vec<[f64; 3]> {
        let seen = Seen {
            heads,
            ..Seen::default()
        };
        let marks = live(graph, &Layout::of(graph), &seen).into_iter();
        let lines = marks.map(|mark| match mark {
            Mark::Line(way, _) => {
                let [Piece::To(end)] = way.pieces[..] else {
                    panic!("{way:?}");
                };
                assert_eq!(way.from.x, end.x);
                [end.x, way.from.y, end.y]
            }
            other => panic!("{other:?}"),
        });
        lines.collect()
    };
    for (node, time) in [(a, 0.0), (a, 7.5), (b, 7.5), (b, 20.0)] {
        let (at, score) = layout.score(node).expect("it is open");
        let [[x, top, bottom]] = lines(&graph, vec![head(node, time)])[..] else {
            panic!("one line");
        };
        assert!((x - at.x - score.x_of(time)).abs() < 1e-6);
        let rows = score.rows.iter();
        assert!(rows.clone().all(|row| top < at.y + row.y));
        assert!(rows.clone().all(|row| bottom >= at.y + row.y + row.height));
    }
    let both = lines(&graph, vec![head(b, 1.0), head(b, 4.0), head(a, 1.0)]);
    assert_eq!(both.len(), 3);
    let [end, behind] = [20.0, 900.0].map(|time| lines(&graph, vec![head(b, time)])[0]);
    assert!(end == behind);
    let mut shut = graph.clone();
    shut.nodes[a].is_open = false;
    assert_eq!(lines(&shut, vec![head(a, 1.0), head(b, 1.0)]).len(), 1);
}

/// An arrow is bright when its line was taken and looks like the others again after a while.
#[test]
fn an_arrow_goes_out() {
    let (graph, _) = graph(TEXT, true);
    let layout = Layout::of(&graph);
    let (held, _) = plays(TEXT).pop().expect("a tick");
    let count = |ago: f64| {
        let mut held = held.clone();
        let (line, _) = held.states[0].taken.expect("a line was taken");
        held.states[0].taken = Some((line, Duration::from_secs_f64(ago)));
        let marks = live(&graph, &layout, &held).into_iter();
        marks.filter(|mark| matches!(mark, Mark::Line(..))).count()
    };
    assert_eq!([count(0.0), count(0.1), count(60.0)], [1, 1, 0]);
}

/// Nothing is lit in the graph of a text in which that `states` stands somewhere else, nor where the program holds
/// nothing.
#[test]
fn another_text_stays_dark() {
    let (held, _) = plays(TEXT).pop().expect("a tick");
    let moved = format!("(defenum Neu (Hier))\n{TEXT}");
    for is_open in [false, true] {
        let [(graph, _), (other, _)] = [TEXT, &moved].map(|text| graph(text, is_open));
        assert!(!live(&graph, &Layout::of(&graph), &held).is_empty());
        assert!(live(&graph, &Layout::of(&graph), &Seen::default()).is_empty());
        assert!(live(&other, &Layout::of(&other), &held).is_empty());
    }
}
