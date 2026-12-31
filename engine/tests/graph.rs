//! Relations between a text and its graph, and between a graph and its places. What a graph looks like is
//! nowhere stated here: each test holds the graph against the text it was made from, against that of
//! another text that says the same, or against its own layout.

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::PathBuf;
use std::process::{Command, Output};

use fugator::edit::{Change, Refusal};
use fugator::graph::{
    Carries, End, Entry, Field, Graph, Inside, Kind, Layout, Opened, Places, Point, Rect, beside,
    json, of_text, page, same, svg, wrong,
};
use fugator::json::Json;
use fugator::{Outcome, Program, Recording, Value, run};

/// How far two places may lie from one another that are the same: they are sums of `f64`.
const NEAR: f64 = 0.001;

/// How many texts the tests are held against; most of them can be read.
const TEXTS: usize = 400;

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

/// Every form that has a shape of its own in the graph: `E` stands for an expression, `N` for a name.
const FORMS: &[&str] = &[
    "(let [N E N E] E)",
    "(let [N E] E E)",
    "(let [N] E)",
    "(do E E)",
    "(|> E (g E) (map (fn [N] E)) f)",
    "(for-each [N E] E)",
    "(for-each [N [E] N [E] :index i :key N] E)",
    "(for-each [N E :wrap true :key E] E)",
    "(for-each [N E :key E :key E] E)",
    "(|> E (let [N E] E))",
    "(|> E (if E E E) (do E E))",
    "(|> E (for-each [N E] E) (prev N E))",
    "(match E E ((Some N) E))",
    "(match E [E E] ((Some N) E))",
    "(sequence (wait E) E)",
    "(states E :events E (_ (to (A) :on (N))) ((A) (to (B N) :when N) (back-to _ :after N)))",
    "(hash E E)",
    "(match E ((Some N) E) ((None) 1) (_ E))",
    "(xfade E :time E ((Some N) E) (_ N))",
    "(prev N E)",
    "(prev E E)",
    "(readback N 0)",
    "(+ E E E)",
    "(if E E E)",
    "(if N 1 N)",
    "(cond (E E) (E E) :else E)",
    "(cond (E N) (N 1) :else N)",
    "(cond (E E) E :then E :else E (E E))",
    "(every-when E E)",
    "(reset-when E E E)",
    "(own E :b E)",
    "(own E E)",
    "(two E E)",
    "(tell E)",
    "(hush E)",
    "(N E)",
    "(fold E [E] (fn [N N] E))",
    "(R :x E :y E)",
    "(with E :x E)",
    "(control level)",
    "(texture N)",
    "(ended? level)",
    "(entered?)",
    "(port world out)",
    "(send E -> out)",
    "[E E]",
    "{x E}",
    "((fn [N] E) E)",
    "()",
    "(nothing)",
];

/// Whether at this place of a form a letter stands for a name or an expression: `None`, `Some` and `E` in
/// a word stand for themselves.
fn is_a_place(form: &str, at: usize) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| " ()[]{}.".contains(c));
    edge(form[..at].chars().next_back()) && edge(form[at + 1..].chars().next())
}

/// An expression over the names `a`, `b` and `c`.
fn expression(chance: &mut Chance, depth: usize) -> String {
    let leaves = [
        "a",
        "b",
        "c",
        "a.x",
        "b.x.y",
        "1.0",
        "true",
        ":k",
        "\"t<&\"",
        "_",
        "now",
        "Red",
        "f",
        "wall-clock.time",
    ];
    let form = match depth {
        0 => chance.of(&leaves),
        _ => chance.of(FORMS),
    };
    let mut out = String::new();
    for (at, c) in form.char_indices() {
        match c {
            'E' if is_a_place(form, at) => {
                let depth = depth - usize::from(chance.of(&["0", "1", "1"]) == "1");
                out.push_str(&expression(chance, if depth > 4 { 0 } else { depth }));
            }
            'N' if is_a_place(form, at) => out.push_str(chance.of(&["a", "b", "c"])),
            c => out.push(c),
        }
    }
    out
}

/// A program with definitions around such expressions.
fn program(chance: &mut Chance) -> String {
    let mut part = |depth| expression(chance, depth);
    let (body, other, method) = (part(2), part(2), part(2));
    let (inside, main) = (part(2), part(3));
    format!(
        "(defrecord R (x Float) (y Float)) ; ä<\n\
         (defop own [(a Float) :b (b Float :default 1.0)] -> Float {body})\n\
         (defop two [(a Float) (c Float)] -> Float {other})\n\
         (defop tell [(b Float)] -> Float (send b -> out) (two b b))\n\
         (defop hush [(b Float)] -> Unit (send b -> out))\n\
         (instance Lerp R (lerp [a b t] {method}))\n\
         (defisland world :tick 120 :in [(a (Events Float))] :out [(out Float)] {inside})\n\
         (Control level :default 0.5)\n{main}"
    )
}

/// A text out of pieces, with its brackets closed, that is seldom a program.
fn broken(chance: &mut Chance) -> String {
    let pieces = [
        "(",
        ")",
        "[",
        "]",
        "(let [",
        "(let",
        "(fn [",
        "(fn",
        "(for-each [",
        "(for-each",
        "(match a (",
        "(match",
        "(xfade",
        "(defop f [(",
        "(defop",
        "(defisland i :in [(",
        "(defisland",
        "(instance A B (",
        "(prev",
        "(readback",
        "(send a ->",
        "(port",
        "(control",
        "(|> a",
        ":index",
        ":key",
        ":time",
        "->",
        "a",
        "b",
        "_",
        "1",
        "a.b",
        "(Control c",
        "(do",
        "{",
        "}",
        "(if",
        "(module m)",
        "(every",
        "(catch",
        "\n;; ---\n",
        "\n;; === swap 3\n",
        "\"ä\"",
        "; <\n",
    ];
    let (mut text, mut open) = (String::new(), Vec::new());
    for _ in 0..12 {
        let piece = chance.of(&pieces);
        text.push_str(piece);
        text.push(' ');
        for c in piece.chars() {
            match c {
                '(' => open.push(')'),
                '[' => open.push(']'),
                '{' => open.push('}'),
                ')' | ']' | '}' => drop(open.pop()),
                _ => {}
            }
        }
    }
    text.extend(open.into_iter().rev());
    text
}

/// A program from which something is missing, as while someone writes it: what stands in a bracket, from
/// one of its parts on.
fn unfinished(chance: &mut Chance) -> String {
    let text = program(chance);
    let is_open = |&(_, c): &(usize, char)| c == '(' || c == '[';
    let all: Vec<usize> = text
        .char_indices()
        .filter(is_open)
        .map(|(k, _)| k)
        .collect();
    let mut one = || chance.of(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]);
    let number = [one(), one(), one()].concat();
    let from = all[number.parse::<usize>().expect("a number") % all.len()];
    let kept = one().parse::<usize>().expect("a number") % 3;
    let (mut depth, mut parts, mut cut) = (0, 0, None);
    for (k, c) in text[from..].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ' ' if depth == 1 => {
                if parts == kept {
                    cut = cut.or(Some(from + k));
                }
                parts += 1;
            }
            _ => {}
        }
        if depth == 0 {
            let cut = cut.unwrap_or(from + k);
            return format!("{}{}", &text[..cut], &text[from + k..]);
        }
    }
    text
}

/// Calls the function with every text that can be read, and gives how many those were.
fn with_each(mut hold: impl FnMut(&str, &Graph)) -> usize {
    let mut chance = Chance(11);
    let mut read = 0;
    for k in 0..TEXTS {
        let text = match k % 3 {
            0 => program(&mut chance),
            1 => unfinished(&mut chance),
            _ => broken(&mut chance),
        };
        if let Ok(graph) = of_text(&text) {
            hold(&text, &graph);
            read += 1;
        }
    }
    read
}

/// What is said of a node is what it holds, each in a line of its own: the names of its value, that it keeps state, what
/// it reads and its effect; and nothing of what it has not.
#[test]
fn a_node_says_what_it_holds() {
    let mut met = [0; 4];
    with_each(|text, graph| {
        for (k, node) in graph.nodes.iter().enumerate() {
            let said = graph.says(k);
            let number = node.effect.map(|number| number.to_string());
            let held = [
                !node.names.is_empty(),
                node.state,
                !node.reads.is_empty(),
                number.is_some(),
            ];
            let count = held.iter().filter(|&&of| of).count();
            assert_eq!(said.len(), count, "{said:?} of {node:?} in\n{text}");
            for word in node.names.iter().chain(&node.reads).chain(&number) {
                let is_there = said.iter().any(|line| line.contains(word.as_str()));
                assert!(is_there, "{said:?} lacks {word} in\n{text}");
            }
            for (count, held) in met.iter_mut().zip(held) {
                *count += usize::from(held);
            }
        }
    });
    assert!(met.iter().all(|&count| count > 0), "{met:?}");
}

/// The wires that end at an end.
fn into(graph: &Graph, end: End) -> Vec<End> {
    let wires = graph.wires.iter().filter(|wire| wire.to == end);
    wires.map(|wire| wire.from).collect()
}

/// Whether a text is one leaf.
fn is_a_leaf(text: &str) -> bool {
    !text.is_empty() && !text.contains(|c: char| c.is_whitespace() || "()[]{};\"".contains(c))
}

/// Where a wire comes from that goes through the edges of regions.
fn origin(graph: &Graph, end: End) -> End {
    match end {
        End::Input(node, k) if graph.nodes[node].inputs[k].of == Entry::Through => {
            let from = into(graph, end);
            assert_eq!(from.len(), 1, "one wire goes through {node} at {k}");
            origin(graph, from[0])
        }
        end => end,
    }
}

/// Every text that can be read has a graph, a tree of nodes that names real places of the text: what lies
/// in a region stands there in the text too.
#[test]
fn every_text_has_a_graph_of_its_own_places() {
    let read = with_each(|text, graph| {
        for (number, node) in graph.nodes.iter().enumerate() {
            let within = |range: &Range<usize>| text.get(range.clone()).is_some();
            assert!(within(&node.range), "{:?} in\n{text}", node.range);
            assert!(node.inputs.iter().all(|i| within(&i.range)), "{text}");
            let line = 1 + text[..node.range.start].matches('\n').count();
            assert_eq!(node.line as usize, line, "{node:?} in\n{text}");
            assert!(node.region || node.inner.is_empty(), "{text}");
            for &inner in &node.inner {
                assert!(inner > number, "a region comes before what lies in it");
                assert_eq!(graph.nodes[inner].parent, Some(number), "{text}");
                let of = &graph.nodes[inner].range;
                let is_in = node.range.start <= of.start && of.end <= node.range.end;
                assert!(is_in, "{of:?} in {:?} of\n{text}", node.range);
            }
            let around = node.parent.map(|parent| &graph.nodes[parent].inner);
            assert!(around.is_none_or(|inner| inner.contains(&number)), "{text}");
        }
    });
    assert!(read > TEXTS / 2, "{read}");
}

/// An input has one wire where one comes in, and none where the text gives its value or nothing does. A
/// wire lies in one region.
#[test]
fn an_input_has_the_wires_it_says() {
    with_each(|text, graph| {
        for (number, node) in graph.nodes.iter().enumerate() {
            for (k, input) in node.inputs.iter().enumerate() {
                let count = into(graph, End::Input(number, k)).len();
                let fits = match input.of {
                    Entry::Wire | Entry::Through => count == 1,
                    Entry::Value | Entry::Hole => count == 0,
                    Entry::Named => count <= 1,
                };
                assert!(fits, "{count} wires at {input:?} of {node:?} in\n{text}");
                // MATCH-01: what a pattern takes out of a value comes from there.
                if node.kind == Kind::Branch && input.of == Entry::Named {
                    let form = &graph.nodes[node.parent.expect("a branch of a form")];
                    let has_one = form.inputs[0].of == Entry::Wire;
                    assert_eq!(count, usize::from(has_one), "{node:?} in\n{text}");
                }
            }
        }
        for wire in &graph.wires {
            let region = match wire.from {
                End::Input(node, _) => Some(node),
                End::Output(node) => graph.nodes[node].parent,
            };
            assert_eq!(region, graph.region_of(wire), "{wire:?} in\n{text}");
            assert!(region.is_some(), "no wire lies on the sheet: {text}");
            if let End::Input(node, k) = wire.from {
                let of = graph.nodes[node].inputs[k].of;
                let has_one = !matches!(of, Entry::Value | Entry::Hole);
                assert!(has_one, "a wire begins at {of:?} in\n{text}");
            }
        }
    });
}

/// LET-02, LET-03, FN-01, EACH-13, MATCH-01: where a name stands as an input, its wire comes from what
/// the text gives this name.
#[test]
fn a_wire_comes_from_what_has_the_name() {
    let mut names = 0;
    with_each(|text, graph| {
        for (number, node) in graph.nodes.iter().enumerate() {
            for (k, input) in node.inputs.iter().enumerate() {
                let leaf = &text[input.range.clone()];
                // A `prev` shows the whole name that it looks back at.
                let looks_back = node.kind == Kind::Before && k == 0;
                if input.of != Entry::Wire || !is_a_leaf(leaf) {
                    continue;
                }
                let name = leaf.split('.').next().unwrap_or(leaf);
                names += 1;
                let has_it = match origin(graph, into(graph, End::Input(number, k))[0]) {
                    // What stands for something from outside is a node with this name.
                    End::Output(node) if graph.nodes[node].kind == Kind::Source => {
                        let node = &graph.nodes[node];
                        node.title == name || node.names.iter().any(|n| n == name)
                    }
                    End::Output(node) => graph.nodes[node].names.iter().any(|n| n == name),
                    End::Input(node, k) => {
                        graph.nodes[node].inputs[k].name.as_deref() == Some(name)
                    }
                };
                assert!(has_it, "{leaf} of {node:?} in\n{text}");
                let field = if looks_back {
                    leaf
                } else {
                    &leaf[name.len()..]
                };
                assert_eq!(input.written, field, "{text}");
            }
        }
    });
    assert!(names > 500, "{names}");
}

/// CYCLE-01: only a wire that looks back a tick leads back up, where no program goes in a circle.
#[test]
fn only_the_past_leads_back_up() {
    let mut chance = Chance(5);
    let mut back = 0;
    for _ in 0..400 {
        // Each name has a value already where the expression reads it, so it can close no circle.
        let text = expression(&mut chance, 3);
        let text = format!("(let [a (+ (prev a 0) 1) b (g (prev c 0) a) c (h a b)] {text})");
        let Ok(graph) = of_text(&text) else { continue };
        let layout = Layout::of(&graph);
        for (wire, path) in graph.wires.iter().zip(&layout.paths) {
            let down = path.points.windows(2).all(|p| p[0].y <= p[1].y + NEAR);
            assert_eq!(down, !path.back, "{wire:?} in\n{text}");
            assert!(down || wire.carries == Carries::Before, "{text}");
            back += usize::from(path.back);
        }
    }
    assert!(back > 400, "{back}");
}

fn apart(a: &Rect, b: &Rect) -> bool {
    a.x + a.width <= b.x + NEAR
        || b.x + b.width <= a.x + NEAR
        || a.y + a.height <= b.y + NEAR
        || b.y + b.height <= a.y + NEAR
}

/// Holds a layout against its graph: no node lies on another, each lies in its region, and each wire goes from its
/// one end to its other inside the region it lies in. Only those that this names may lie on others.
fn holds_together(text: &str, graph: &Graph, layout: &Layout, may_lie_on: &[usize]) {
    let sheet = Rect {
        x: 0.0,
        y: 0.0,
        width: layout.width,
        height: layout.height,
    };
    let holds = |around: Rect, x: f64, y: f64| {
        let (right, below) = (around.x + around.width, around.y + around.height);
        (around.x - NEAR..=right + NEAR).contains(&x)
            && (around.y - NEAR..=below + NEAR).contains(&y)
    };
    let tops = |of: &Graph| -> Vec<usize> {
        let nodes = 0..of.nodes.len();
        nodes.filter(|&k| of.nodes[k].parent.is_none()).collect()
    };
    let regions = graph.nodes.iter().zip(&layout.boxes);
    let regions = regions.map(|(node, at)| (*at, node.inner.clone()));
    for (around, inner) in regions.chain([(sheet, tops(graph))]) {
        for (k, &a) in inner.iter().enumerate() {
            let at = layout.boxes[a];
            let is_in =
                holds(around, at.x, at.y) && holds(around, at.x + at.width, at.y + at.height);
            assert!(is_in, "{:?} is not in its region:\n{text}", graph.nodes[a]);
            for &b in &inner[k + 1..] {
                let (first, other) = (&graph.nodes[a], &graph.nodes[b]);
                let are = apart(&at, &layout.boxes[b])
                    || may_lie_on.contains(&a) && may_lie_on.contains(&b);
                assert!(are, "{first:?} lies on {other:?} in\n{text}");
            }
        }
    }
    let place = |end: End| match end {
        End::Input(node, k) => layout.pins[node][k],
        End::Output(node) => layout.outputs[node],
    };
    for (wire, path) in graph.wires.iter().zip(&layout.paths) {
        let (Some(from), Some(to)) = (place(wire.from), place(wire.to)) else {
            panic!("an end of {wire:?} has no place in\n{text}");
        };
        let (first, last) = (path.points[0], path.points[path.points.len() - 1]);
        assert!((first.x - from.x).abs() < NEAR, "{wire:?} in\n{text}");
        assert!((last.x - to.x).abs() < NEAR, "{wire:?} in\n{text}");
        let region = layout.boxes[graph.region_of(wire).expect("a region")];
        let is_in = path.points.iter().all(|p| holds(region, p.x, p.y));
        assert!(is_in, "{wire:?} leaves its region in\n{text}");
    }
}

/// No node lies on another, each lies in its region, and each wire goes from its one end to its other
/// inside the region it lies in.
#[test]
fn everything_has_a_place_of_its_own() {
    with_each(|text, graph| holds_together(text, graph, &Layout::of(graph), &[]));
}

/// Someone puts this node somewhere else: the places after that, and the layout they give.
fn put(graph: &Graph, places: &Places, node: usize, by: Point) -> (Places, Layout) {
    let shown = Layout::with(graph, places).moved(graph, node, by);
    put_as_shown(graph, places, node, &shown)
}

fn put_as_shown(graph: &Graph, places: &Places, node: usize, shown: &Layout) -> (Places, Layout) {
    let places = places.moved(graph, shown, node);
    let layout = Layout::with(graph, &places);
    (places, layout)
}

/// How far a node lies from another one.
fn away(layout: &Layout, from: usize, to: usize) -> [f64; 2] {
    let [from, to] = [from, to].map(|k| layout.boxes[k]);
    [to.x - from.x, to.y - from.y]
}

/// Whether two nodes lie as far from one another as they did. Places are whole numbers.
fn is_as_far(before: [f64; 2], now: [f64; 2]) -> bool {
    before.iter().zip(now).all(|(a, b)| (a - b).abs() <= 1.0)
}

/// The node with this name.
fn named(graph: &Graph, name: &str) -> usize {
    let mut nodes = graph.nodes.iter();
    let node = nodes.position(|of| of.names.iter().any(|of| of == name) || of.title == name);
    node.unwrap_or_else(|| panic!("no node is called {name}"))
}

/// Wherever one puts nodes, they stay there from one another, nothing else lies on them or on others, and the wires
/// still lead where they led. The same places give the same graph again, also out of their text (ADR-0158).
#[test]
fn what_one_puts_somewhere_stays_there() {
    let mut chance = Chance(23);
    let mut together = 0;
    with_each(|text, graph| {
        let mut places = Places::default();
        let mut layout = Layout::of(graph);
        let mut put_there: Vec<usize> = Vec::new();
        for _ in 0..4 {
            let node = chance.below(graph.nodes.len().max(1));
            if graph
                .nodes
                .get(node)
                .is_none_or(|of| of.kind == Kind::Divider)
            {
                continue;
            }
            let by = [0; 2].map(|_| chance.below(600) as f64 - 300.0);
            let by = Point { x: by[0], y: by[1] };
            let shown = layout.moved(graph, node, by);
            (places, layout) = put_as_shown(graph, &places, node, &shown);
            // One that lies with another goes with it.
            put_there.retain(|&k| k != node);
            for &other in &put_there {
                if graph.nodes[other].parent == graph.nodes[node].parent {
                    let are = [&shown, &layout].map(|of| away(of, node, other));
                    assert!(is_as_far(are[0], are[1]), "{are:?} in\n{text}");
                    together += 1;
                }
            }
            put_there.push(node);
            holds_together(text, graph, &layout, &put_there);
            let after = places.after(graph, &layout);
            let again = Layout::with(graph, &after);
            let both = layout.boxes.iter().zip(&again.boxes);
            let other = both.enumerate().find(|(_, (a, b))| a != b);
            assert!(other.is_none(), "{other:?} in\n{text}");
            assert!(layout == again, "another layout of\n{text}");
            assert!(
                after == after.after(graph, &again),
                "other places in\n{text}"
            );
            assert!(
                Places::read(&after.text()).as_ref() == Some(&after),
                "{text}"
            );
        }
    });
    assert!(together > 100, "{together}");
}

/// As long as a node is open the others make room: none lies on another, and what lay beside or below another one still
/// does. The places are those that all have once it is closed, so that nothing is left of it (ADR-0158), and what one puts
/// somewhere meanwhile lies there. Only for a few there is no place that gives this one while the node is open; those lie
/// near it.
#[test]
fn an_open_node_changes_no_place() {
    let mut chance = Chance(41);
    let (mut made, mut there, mut elsewhere) = (0, 0, 0);
    let mut farthest = 0.0_f64;
    with_each(|text, graph| {
        let nodes = &graph.nodes;
        let mut shut = graph.clone();
        shut.nodes.iter_mut().for_each(|of| of.is_open = false);
        if shut == *graph {
            return;
        }
        let mut places = Places::default();
        let mut put_there: Vec<usize> = Vec::new();
        let any = |chance: &mut Chance| {
            let node = chance.below(nodes.len());
            let by = [0; 2].map(|_| chance.below(500) as f64 - 250.0);
            let by = Point { x: by[0], y: by[1] };
            (nodes[node].kind != Kind::Divider).then_some((node, by))
        };
        for _ in 0..chance.below(3) {
            if let Some((node, by)) = any(&mut chance) {
                (places, _) = put(&shut, &places, node, by);
                put_there.push(node);
            }
        }
        let mut open = graph.clone();
        for of in &mut open.nodes {
            of.is_open &= chance.below(4) > 0;
        }
        let closed = Layout::with(&shut, &places);
        let opened = Opened::of(&open, &places);
        holds_together(text, &open, &opened.seen, &put_there);
        assert!(opened.after(&open, &places) == places.after(&shut, &closed));
        let beside = |k: usize, of: usize| k != of && nodes[k].parent == nodes[of].parent;
        for a in 0..nodes.len() {
            for b in (0..a).filter(|&b| beside(a, b)) {
                let [was, is] = [&closed, &opened.seen].map(|of| {
                    let (a, b) = (of.boxes[a], of.boxes[b]);
                    [
                        a.x + a.width <= b.x + NEAR,
                        b.x + b.width <= a.x + NEAR,
                        a.y + a.height <= b.y + NEAR,
                        b.y + b.height <= a.y + NEAR,
                    ]
                });
                let is_kept = was.iter().zip(is).any(|(was, is)| *was && is);
                assert!(is_kept || was == [false; 4], "{a} {b} in\n{text}");
            }
        }
        made += usize::from(closed.boxes != opened.seen.boxes);
        let Some((node, by)) = any(&mut chance) else {
            return;
        };
        let held = opened.seen.moved(&open, node, by);
        let is_free = |k: usize| apart(&held.boxes[k], &held.boxes[node]);
        // One that is alone in its region but for what goes with it stays at the edge of that.
        let goes = |k: usize| std::iter::successors(Some(k), |&k| nodes[k].with).any(|k| k == node);
        let others = (0..nodes.len()).filter(|&k| beside(k, node) && !goes(k));
        let others: Vec<usize> = others.collect();
        if others.is_empty() || !others.into_iter().all(is_free) {
            return;
        }
        let from = |of: &Opened| {
            let (at, ground) = (of.seen.boxes[node], of.ground(&open, node));
            [at.x - ground.x, at.y - ground.y]
        };
        let mut hand = opened.clone();
        let after = hand.put(&open, &places, held.clone(), node);
        assert!(hand.seen.boxes == held.boxes && hand.seen.paths == held.paths);
        let [lies, now] = [&hand, &Opened::of(&open, &after)].map(from);
        let is_there = is_as_far(lies, now);
        farthest = farthest.max((lies[0] - now[0]).abs() + (lies[1] - now[1]).abs());
        there += usize::from(is_there);
        elsewhere += usize::from(!is_there);
    });
    assert!(
        made > 100 && there > 100 && elsewhere * 20 < there && farthest < 150.0,
        "{made} {there} {elsewhere} {farthest}"
    );
}

/// A `states` that opens, and two others beside it.
const OPENS: &str =
    "(let [lage (states (Aus) ((Aus) (to (An) :after 2.0)) ((An) (to (Aus) :after 1.0)))
      hell (sin 0.5) dunkel (cos 0.5)]
  (list lage hell dunkel))";

/// One may put a second node somewhere before the graph is laid out again after the first: both lie there, also while a
/// node is open.
#[test]
fn two_are_put_somewhere_one_after_the_other() {
    let graph = of_text(OPENS).expect("a text");
    let mut opened = Opened::of(&graph, &Places::default());
    let mut places = Places::default();
    let by = [("hell", [40.0, 120.0]), ("dunkel", [200.0, 60.0])];
    for (name, [x, y]) in by {
        let node = named(&graph, name);
        let held = opened.seen.moved(&graph, node, Point { x, y });
        places = opened.put(&graph, &places, held, node);
    }
    let after = Opened::of(&graph, &places);
    let [first, second] = by.map(|(name, _)| named(&graph, name));
    let [were, are] = [&opened.seen, &after.seen].map(|of| away(of, first, second));
    assert!(is_as_far(were, are), "{were:?} {are:?}");
}

/// The places in a region are counted from a point that goes with it, so that they stay the same when one puts the region
/// itself somewhere.
#[test]
fn a_region_takes_its_places_with_it() {
    let graph = of_text(OPENS).expect("a text");
    let sheet = graph.nodes[named(&graph, "hell")].parent.expect("a region");
    let mut opened = Opened::of(&graph, &Places::default());
    let mut puts = |places: &Places, node: usize| {
        let held = opened.seen.moved(&graph, node, Point { x: 40.0, y: 60.0 });
        let places = opened.put(&graph, places, held, node);
        opened = Opened::of(&graph, &places);
        places
    };
    let first = puts(&Places::default(), named(&graph, "hell"));
    let then = puts(&first, sheet);
    let text = then.text();
    let lost = first.text();
    let lost = lost.lines().filter(|line| line.contains('['));
    let lost = lost.map(|line| line.trim().trim_end_matches(','));
    let lost: Vec<&str> = lost.filter(|line| !text.contains(line)).collect();
    assert!(lost.is_empty() && text != first.text(), "{lost:?}\n{text}");
}

/// Whether this wire runs through a box. It swings over from each point to the next as it is drawn.
fn runs_through(points: &[Point], of: &Rect) -> bool {
    let at = |[a, b]: [Point; 2], t: f64| {
        let s = 1.0 - t;
        let (first, last) = (s * s * s, t * t * t);
        let (second, third) = (3.0 * s * s * t, 3.0 * s * t * t);
        let y = first * a.y + (second + third) * (a.y + b.y) / 2.0 + last * b.y;
        ((first + second) * a.x + (third + last) * b.x, y)
    };
    let steps = points.windows(2);
    let mut places =
        steps.flat_map(|of| (0..=40).map(move |k| at([of[0], of[1]], k as f64 / 40.0)));
    let is_between = |at: f64, from: f64, size: f64| at > from + 1.0 && at < from + size - 1.0;
    places.any(|(x, y)| is_between(x, of.x, of.width) && is_between(y, of.y, of.height))
}

/// A wire goes around the nodes that lie on its way, also around one that is there only because it goes around
/// another one below, and around two at once that lie close above one another.
#[test]
fn a_wire_goes_around_the_nodes() {
    let text = "(let [z (+ (prev z 0.0) (* 0.01 (control speed)))
              b (if (fired? flash) 1.0 (* 0.92 (prev b 0.0)))
              n (float (control rings))
              c (rgb 0.2 0.6 (+ 0.5 (* 0.5 (sin z))))]
          (output main (k c b n z)))";
    let graph = of_text(text).expect("a text");
    for n in [[-240.0, -380.0], [-560.0, -220.0], [-200.0, -220.0]] {
        let mut places = Places::default();
        let mut layout = Layout::of(&graph);
        for (name, [x, y]) in [("n", n), ("b", [160.0, 5.0])] {
            (places, layout) = put(&graph, &places, named(&graph, name), Point { x, y });
        }
        for (wire, path) in graph.wires.iter().zip(&layout.paths) {
            let region = graph.region_of(wire);
            for (node, at) in graph.nodes.iter().zip(&layout.boxes) {
                let is_met = node.parent == region && !path.back && runs_through(&path.points, at);
                assert!(!is_met, "{wire:?} runs through {node:?}");
            }
        }
    }
}

/// While one still holds a node, its wires go with it and all else lies as it lay.
#[test]
fn what_one_holds_goes_alone() {
    let mut chance = Chance(31);
    with_each(|text, graph| {
        if graph.nodes.is_empty() {
            return;
        }
        let node = chance.below(graph.nodes.len());
        let before = Layout::of(graph);
        let (x, y) = (chance.below(300) as f64, chance.below(300) as f64);
        let shown = before.moved(graph, node, Point { x, y });
        let goes = |k: usize| {
            let mut at = Some(k);
            while let Some(of) = at.filter(|&of| of != node) {
                at = graph.nodes[of].with.or(graph.nodes[of].parent);
            }
            at.is_some()
        };
        let goes: Vec<bool> = (0..graph.nodes.len()).map(goes).collect();
        for (k, (was, is)) in before.boxes.iter().zip(&shown.boxes).enumerate() {
            let by = if goes[k] { [x, y] } else { [0.0; 2] };
            let far = [is.x - was.x - by[0], is.y - was.y - by[1]];
            assert!(far.iter().all(|of| of.abs() < NEAR), "{far:?} in\n{text}");
        }
        for (k, wire) in graph.wires.iter().enumerate() {
            let is_one = |end| match end {
                End::Input(node, _) | End::Output(node) => goes[node],
            };
            let points = [&before.paths[k].points, &shown.paths[k].points];
            if !is_one(wire.from) && !is_one(wire.to) {
                assert_eq!(points[0], points[1], "{text}");
            }
            let place = |of: &Layout, end| match end {
                End::Input(node, k) => of.pins[node][k],
                End::Output(node) => of.outputs[node],
            };
            let ends = [wire.from, wire.to].map(|end| place(&shown, end).expect("a place").x);
            let path = [points[1][0].x, points[1][points[1].len() - 1].x];
            assert!(is_as_far(ends, path), "{wire:?} in\n{text}");
        }
    });
}

/// What the places say of a region hangs on nothing outside it: where someone first puts a node in it somewhere, they say
/// the same wherever the region lies on the sheet.
#[test]
fn the_places_in_a_region_say_nothing_of_where_it_lies() {
    let text =
        "(let [a (f now) c (for-each [x a] (let [d (g x) e (h (k d) x)] e))] (output main c))";
    let graph = of_text(text).expect("a text");
    let [outside, inside] = ["a", "d"].map(|name| named(&graph, name));
    let region = graph.nodes[inside].parent.expect("a region");
    let after = |(x, y)| {
        let (places, layout) = put(&graph, &Places::default(), outside, Point { x, y });
        let (places, _) = put(&graph, &places, inside, Point { x: 40.0, y: 60.0 });
        let lines = places.text();
        let lines = lines.lines().filter(|line| line.contains(" > "));
        let of_it: Vec<String> = lines.map(String::from).collect();
        (layout.boxes[region], of_it)
    };
    let (first, places) = after((10.0, 10.0));
    assert!(places.len() > 2, "{places:?}");
    for by in [(-400.0, 0.0), (0.0, -300.0)] {
        let (lies, others) = after(by);
        assert!((lies.x - first.x).abs().max((lies.y - first.y).abs()) > 100.0);
        assert_eq!(others, places, "{by:?}");
    }
}

/// The text changes around nodes that someone has put somewhere: they stay, and so does everything of their region
/// that lies on nothing new (ADR-0158 sentence 3).
#[test]
fn a_new_line_leaves_the_others_where_they_are() {
    let before = "(let [a (f now) b (g a) c (h (k a) b)] (output main c))";
    let changes = [
        "(let [a (f now) b (g a) d (r a) c (h (k a) b)] (output main c))",
        "(let [a (f now) b (g a) c (h (k a) b)] (output main c) (output aux a))",
        "(let [x 1.0 a (f now) b (g a) c (h (k a) b)] (output main c))",
        "(let [a (f now) c (h (k a) 1.0)] (output main c))",
        "(defop q [(a Float)] (r a)) (let [a (f now) b (g a) c (h (k a) b)] (output main c))",
    ];
    let graph = of_text(before).expect("a text");
    let (a, c) = (named(&graph, "a"), named(&graph, "c"));
    let far = Point { x: 310.0, y: 40.0 };
    let (places, _) = put(&graph, &Places::default(), c, far);
    let low = Point { x: -60.0, y: 15.0 };
    let (places, layout) = put(&graph, &places, a, low);
    for text in changes {
        let changed = of_text(text).expect("a text");
        let new = Layout::with(&changed, &places);
        holds_together(text, &changed, &new, &[]);
        let (now_a, now_c) = (named(&changed, "a"), named(&changed, "c"));
        for name in ["c", "k", "f", "b"] {
            let of = |graph: &Graph| {
                graph
                    .nodes
                    .iter()
                    .any(|of| of.names == [name] || of.title == name)
            };
            if of(&changed) {
                let are = [
                    away(&layout, a, named(&graph, name)),
                    away(&new, now_a, named(&changed, name)),
                ];
                assert!(is_as_far(are[0], are[1]), "{name}: {are:?} in\n{text}");
            }
        }
        // Without its places it would lie elsewhere.
        assert!(!is_as_far(
            away(&layout, a, c),
            away(&Layout::of(&changed), now_a, now_c)
        ));
    }
}

/// A node that comes between two others gets its room between them, and what they lead to goes down as far as it needs.
#[test]
fn a_node_between_two_others_gets_room() {
    let text = |between: &str| format!("(let [a (f now) b (g {between}) c (h b)] (output main c))");
    let before = of_text(&text("a")).expect("a text");
    let to = Point { x: 40.0, y: 0.0 };
    let (places, _) = put(&before, &Places::default(), named(&before, "a"), to);
    let after = of_text(&text("(k (l a))")).expect("a text");
    let layout = Layout::with(&after, &places);
    let heights = ["a", "l", "k", "b", "c"].map(|name| layout.boxes[named(&after, name)]);
    for pair in heights.windows(2) {
        assert!(pair[0].y + pair[0].height < pair[1].y, "{heights:?}");
    }
}

/// A node without a name lies with the one in whose text it stands (ADR-0158 sentence 2), wherever one puts that. One
/// with a name lies for itself.
#[test]
fn a_node_without_a_name_goes_with_the_one_it_stands_in() {
    let text = "(let [ziel (f now) licht (* (weich ziel (g 1)) (let [k (h ziel)] k))\n\
                kette (|> (m licht) (n 2) (o 3))]\n(output main (p kette)))";
    let graph = of_text(text).expect("a text");
    let with = |name: &str| {
        let with = graph.nodes[named(&graph, name)].with;
        with.map(|k| {
            graph.nodes[k]
                .names
                .first()
                .unwrap_or(&graph.nodes[k].title)
                .as_str()
        })
    };
    let stands = [
        ("weich", Some("licht")),
        ("g", Some("weich")),
        ("k", None),
        ("ziel", None),
        ("licht", None),
        ("m", Some("kette")),
        ("n", Some("kette")),
        ("p", Some("output")),
        ("output", None),
    ];
    for (name, other) in stands {
        assert_eq!(with(name), other, "{name}");
    }
    let before = Layout::of(&graph);
    let licht = named(&graph, "licht");
    let to = Point { x: 500.0, y: -20.0 };
    let (_, after) = put(&graph, &Places::default(), licht, to);
    for name in ["weich", "g"] {
        let are = [&before, &after].map(|of| away(of, licht, named(&graph, name)));
        assert!(is_as_far(are[0], are[1]), "{name}: {are:?}");
    }
    for name in ["ziel", "k"] {
        let are = [&before, &after].map(|of| away(of, licht, named(&graph, name)));
        assert!(!is_as_far(are[0], are[1]), "{name}: {are:?}");
    }
}

/// A place belongs to a name (ADR-0158 sentence 2): the same name in another body or in another module has its own,
/// and under another name a node lies as a new one, but all others stay.
#[test]
fn a_place_belongs_to_a_name() {
    let text = |last: &str| {
        format!(
            "(defop r [(x Float)] (let [t (f x)] (g t)))\n(defop s [(x Float)] (let [t (f x)] (g t)))\n\
             (let [t (h now) {last} (k t)] (output main {last}))\n;; ---\n(module m)\n\
             (defop r [(x Float)] (let [t (f x)] (g t)))\n"
        )
    };
    let graph = of_text(&text("u")).expect("a text");
    let all: Vec<usize> = (0..graph.nodes.len())
        .filter(|&k| graph.nodes[k].names == ["t"])
        .collect();
    assert_eq!(all.len(), 4);
    let mut places = Places::default();
    let mut layout = Layout::of(&graph);
    for (k, &t) in all.iter().enumerate() {
        let to = Point {
            x: 90.0 + 50.0 * k as f64,
            y: 10.0,
        };
        (places, layout) = put(&graph, &places, t, to);
    }
    let names = ["defop r > t", "defop s > t", "t", "m: defop r > t"];
    let (moved, _) = places
        .text()
        .split_once("\"laid\"")
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .expect("both");
    for name in names {
        assert!(moved.contains(&format!("\"{name}\":")), "{name} in {moved}");
    }
    let renamed = of_text(&text("v")).expect("a text");
    let after = Layout::with(&renamed, &places);
    let main = named(&graph, "main");
    for (k, node) in graph.nodes.iter().enumerate() {
        if node.parent == Some(main) && node.names != ["u"] {
            let are = [&layout, &after].map(|of| away(of, all[2], k));
            assert!(is_as_far(are[0], are[1]), "{node:?}: {are:?}");
        }
    }
}

/// A line goes and comes back: everything lies where it lay before, what one has put somewhere and what lay there by
/// itself, also a node without a name whose line was missing.
#[test]
fn what_comes_back_lies_where_it_lay() {
    let text = |line: &str, uses: &str| {
        format!("(let [ziel (f now) {line} z (h ziel)] (output main (k {uses} z)))")
    };
    let full = of_text(&text("licht (* (weich ziel) 2.0)", "licht")).expect("a text");
    let less = of_text(&text("", "")).expect("a text");
    for (name, to) in [("weich", [300.0, -50.0]), ("z", [40.0, 60.0])] {
        let [x, y] = to;
        let node = named(&full, name);
        let (places, first) = put(&full, &Places::default(), node, Point { x, y });
        let places = places.after(&less, &Layout::with(&less, &places));
        let read = Places::read(&places.text()).expect("places");
        assert_eq!(read, places);
        let back = Layout::with(&full, &read);
        for k in 0..full.nodes.len() {
            let are = [&first, &back].map(|of| away(of, named(&full, "ziel"), k));
            assert!(is_as_far(are[0], are[1]), "{:?}: {are:?}", full.nodes[k]);
        }
    }
}

/// Where another node lies meanwhile on the place of one that comes back, that stays, and the one that comes back lies
/// near it.
#[test]
fn what_comes_back_pushes_nobody_away() {
    let text = |name: &str| format!("(let [a (f now) {name} (g a)] (output main {name}))");
    let [bild, foto] = ["bild", "foto"].map(|name| of_text(&text(name)).expect("a text"));
    let both = "(let [a (f now) foto (g a) bild (g a)] (output main foto))";
    let both = of_text(both).expect("a text");
    let a = |of: &Graph| named(of, "a");
    let (places, _) = put(
        &bild,
        &Places::default(),
        a(&bild),
        Point { x: 9.0, y: 0.0 },
    );
    let there = Layout::with(&foto, &places);
    let places = places.after(&foto, &there);
    let now = Layout::with(&both, &places);
    holds_together("both", &both, &now, &[]);
    for name in ["foto", "output"] {
        let are = [(&foto, &there), (&both, &now)].map(|(g, of)| away(of, a(g), named(g, name)));
        assert!(is_as_far(are[0], are[1]), "{name}: {are:?}");
    }
}

/// Where that is so, what stands in the one that comes back lies as far from it as before, also where one has put that
/// somewhere (ADR-0158: a call without a name belongs to the place of the node it stands in).
#[test]
fn what_comes_back_keeps_together() {
    let text = |lines: &str| format!("(let [ziel (f now) {lines} z (h ziel)] (output main z))");
    let line = |name: &str| format!("{name} (* (weich ziel) 2.0)");
    let texts = [
        line("bild"),
        line("foto"),
        line("foto") + " " + &line("bild"),
    ];
    let [bild, foto, both] = texts.map(|lines| of_text(&text(&lines)).expect("a text"));
    for (name, to) in [("z", [40.0, 60.0]), ("weich", [70.0, -20.0])] {
        let [x, y] = to;
        let node = named(&bild, name);
        let (places, was) = put(&bild, &Places::default(), node, Point { x, y });
        let places = places.after(&foto, &Layout::with(&foto, &places));
        let now = Layout::with(&both, &places);
        holds_together("both", &both, &now, &[]);
        let far = |graph: &Graph, of: &Layout| {
            let node = named(graph, "bild");
            let is_inside = |&k: &usize| graph.nodes[k].with == Some(node);
            let inside = (0..graph.nodes.len()).find(is_inside);
            away(of, node, inside.expect("a call that stands in it"))
        };
        let are = [far(&bild, &was), far(&both, &now)];
        assert!(is_as_far(are[0], are[1]), "{name}: {are:?}");
    }
}

/// Another name in an editor: only this node lies anew (the third example of ADR-0158), also where one has put another
/// so near that there is hardly any room.
#[test]
fn another_name_moves_no_other_node() {
    let text = |name: &str| format!("(let [ziel (f now) {name} (g ziel)] (output main {name}))");
    let [before, after] = ["bild", "foto"].map(|name| of_text(&text(name)).expect("a text"));
    for (x, y) in [
        (0.0, 0.0),
        (60.0, 30.0),
        (60.0, 40.0),
        (0.0, 70.0),
        (-20.0, 400.0),
    ] {
        for moved in ["ziel", "bild", "output"] {
            let node = named(&before, moved);
            let by = Point { x: x + 1.0, y };
            let (places, was) = put(&before, &Places::default(), node, by);
            let is = Layout::with(&after, &places.after(&before, &was));
            holds_together("foto", &after, &is, &[]);
            let far =
                |of: &Layout, graph: &Graph| away(of, named(graph, "ziel"), named(graph, "output"));
            let are = [far(&was, &before), far(&is, &after)];
            assert!(is_as_far(are[0], are[1]), "{moved} by {by:?}: {are:?}");
        }
    }
}

/// What says no places holds nothing up: a file that is missing says that there are none, and one that is broken that
/// nobody can read it. Where nobody has put anything anywhere, no file is left.
#[test]
fn a_broken_file_says_no_places() {
    let broken = [
        "",
        "{",
        "[]",
        "1",
        "null",
        "{\"moved\": []}",
        "{\"moved\": {\"a\": 1}}",
        "{\"moved\": {\"a\": [1]}}",
        "{\"moved\": {\"a\": [1, 2, 3]}}",
        "{\"laid\": {\"a\": [1, \"b\"]}}",
        "{\"moved\": {\"a\": [1.5, 2]}}",
        "<<<<<<< HEAD\n{\"moved\": {}}",
    ];
    for text in broken {
        assert_eq!(Places::read(text), None, "{text}");
    }
    let far = "{\"moved\": {\"a\": [9223372036854775807, -9223372036854775808], \"no\": [1, 2]}, \"more\": 1}";
    let far = Places::read(far).expect("places");
    let graph = of_text("(let [a (f 1) b (g a)] (output main b))").expect("a text");
    let layout = Layout::with(&graph, &far);
    holds_together("far", &graph, &layout, &[]);
    assert!(layout.width.is_finite() && layout.height.is_finite());

    let folder = folder("places");
    let file = beside(&folder.join("a.fuga"));
    assert_eq!(file, folder.join("a.layout.json"));
    assert_eq!(Places::of(&file), Ok(Places::default()));
    far.keep(&file).expect("a file");
    assert_eq!(Places::of(&file), Ok(far));
    Places::default().keep(&file).expect("no file");
    Places::default().keep(&file).expect("still no file");
    assert!(!file.exists());
    std::fs::write(&file, "{").expect("a file");
    let why = Places::of(&file).expect_err("it is broken");
    assert!(why.contains("a.layout.json"), "{why}");
}

/// The same text has the same graph, the same places and the same page, and its data can be read again.
#[test]
fn the_same_text_gives_the_same() {
    with_each(|text, graph| {
        let again = of_text(text).expect("it could be read before");
        assert_eq!(*graph, again);
        let (layout, other) = (Layout::of(graph), Layout::of(&again));
        assert_eq!(layout, other);
        let shown = page("a<b.fuga", text, graph, &layout);
        assert_eq!(shown, page("a<b.fuga", text, &again, &other));
        let data = json(graph, &layout).to_string();
        let data = Json::read(&data).expect("JSON");
        let count = |name| data.get(name).and_then(Json::items).map(<[Json]>::len);
        assert_eq!(count("nodes"), Some(graph.nodes.len()));
        assert_eq!(count("wires"), Some(graph.wires.len()));
    });
}

/// Holds a page of the text against the graph: its script finds each node where it stands in the text, counted as a
/// browser counts, in units of UTF-16, with its wires and what is said of it.
fn finds_each_node(shown: &str, text: &str, graph: &Graph) {
    let (_, places) = shown.split_once("id=\"places\">").expect("the places");
    let (places, _) = places.split_once("</script>").expect("their end");
    let places = Json::read(places).expect("JSON");
    let places = places.items().expect("a list");
    assert_eq!(places.len(), graph.nodes.len());
    let units = |until: usize| text[..until].encode_utf16().count();
    for (k, (place, node)) in places.iter().zip(&graph.nodes).enumerate() {
        let at = |name| usize::try_from(place.get(name)?.int()?).ok();
        let stands = [node.range.start, node.range.end].map(|byte| Some(units(byte)));
        assert_eq!([at("from"), at("to")], stands, "{node:?} in\n{text}");
        let wires = place.get("wires").and_then(Json::items).expect("a list");
        let wires: Vec<i64> = wires.iter().filter_map(Json::int).collect();
        for (number, wire) in graph.wires.iter().enumerate() {
            let is_at_it =
                matches!(wire.to, End::Input(node, _) if node == k) || wire.from == End::Output(k);
            assert!(!is_at_it || wires.contains(&(number as i64)), "{text}");
        }
        let says = place.get("says").and_then(Json::text).expect("a text");
        for line in graph.says(k) {
            assert!(says.contains(&line), "{says} lacks {line} in\n{text}");
        }
    }
}

/// What the picture holds stands in marks that close, and the page holds the text, character for character, and where
/// each node stands in it.
#[test]
fn the_page_holds_the_text_and_the_picture() {
    let plain = |text: &str| {
        let text = text.replace("&lt;", "<").replace("&gt;", ">");
        let text = text.replace("&quot;", "\"").replace("&#13;", "\r");
        text.replace("&amp;", "&")
    };
    with_each(|text, graph| {
        let layout = Layout::of(graph);
        let picture = svg(graph, &layout);
        let mut open = Vec::new();
        for part in picture.split('<').skip(1) {
            let (mark, _) = part.split_once('>').expect("a mark that ends");
            let name = mark
                .split([' ', '/'])
                .find(|n| !n.is_empty())
                .expect("a name");
            match mark.strip_prefix('/') {
                Some(_) => assert_eq!(open.pop(), Some(name), "{text}"),
                None if !mark.ends_with('/') => open.push(name),
                None => {}
            }
        }
        assert!(open.is_empty(), "{open:?} in the picture of\n{text}");
        let shown = page("a.fuga", text, graph, &layout);
        assert!(shown.contains(&picture));
        let (_, held) = shown
            .split_once("<pre class=\"text\">\n")
            .expect("the text");
        let (held, _) = held.split_once("</pre>").expect("its end");
        assert_eq!(plain(held), *text);
        finds_each_node(&shown, text, graph);
    });
    // The first of these characters is two units in a browser and four bytes here.
    let text = "(f \"\u{1F3B5}\" (g \"\u{E4}\" 1))";
    let graph = of_text(text).expect("a text");
    assert!(graph.nodes.len() > 1);
    let shown = page("a.fuga", text, &graph, &Layout::of(&graph));
    finds_each_node(&shown, text, &graph);
    let graph = of_text("(f \"\u{FFFE}\u{FFFF}\u{1}\")").expect("a text");
    let picture = svg(&graph, &Layout::of(&graph));
    assert!(
        !picture.contains(['\u{FFFE}', '\u{FFFF}', '\u{1}']),
        "no XML"
    );
    let text = "(f \"a\r\n&lt;\")\r\n(g 1)\r\n";
    let graph = of_text(text).expect("a text");
    let shown = page("a.fuga", text, &graph, &Layout::of(&graph));
    assert!(!shown.contains('\r'), "a browser reads no \\r as itself");
    let (_, held) = shown
        .split_once("<pre class=\"text\">\n")
        .expect("the text");
    assert_eq!(plain(held.split_once("</pre>").expect("its end").0), text);
}

/// What comes from an end, as the calls it is made of.
fn made_of(graph: &Graph, end: End) -> String {
    let End::Output(node) = end else {
        return "outside".to_string();
    };
    let inputs = graph.nodes[node].inputs.iter().enumerate();
    let inputs = inputs.map(|(k, input)| {
        let from = into(graph, End::Input(node, k));
        let from: String = from.iter().map(|&end| made_of(graph, end)).collect();
        let name = input.name.as_deref().unwrap_or_default();
        format!(" {name}{from}{}", input.written)
    });
    let inputs: String = inputs.collect();
    let of = &graph.nodes[node];
    let (state, reads, effect) = (of.state, &of.reads, of.effect);
    format!("({}{inputs} {state} {reads:?} {effect:?})", of.title)
}

/// What a text gives and does in its first region, which holds no other, in the order of its effects.
fn said(text: &str) -> Vec<String> {
    let graph = of_text(text).expect("a text that can be read");
    let gives = into(&graph, End::Output(0));
    let mut effects = graph.nodes[0].inner.clone();
    effects.retain(|&k| graph.nodes[k].kind == Kind::Effect);
    effects.sort_by_key(|&k| graph.nodes[k].effect);
    let effects = effects.into_iter().map(End::Output);
    let ends: Vec<End> = gives.into_iter().chain(effects).collect();
    let mut said: Vec<String> = ends.iter().map(|&end| made_of(&graph, end)).collect();
    said.push(format!("{} nodes", graph.nodes.len()));
    said
}

/// Operators that do something.
const DOERS: &str = "\n\
    (defop m [(x Int)] -> Int (send 1 -> p) x)\n\
    (defop n [(x Int)] -> Int (send 2 -> p) x)";

/// An operator that keeps something, one that reads where it is called, one that reads something from
/// outside, and one that does nothing of it.
const OPERATORS: &str = "\n\
    (defop k [(x Int)] -> Int (prev x 0))\n\
    (defop e [(x Int)] -> Int (if (entered?) x 0))\n\
    (defop o [(x Int)] -> Int (+ x (control level)))\n\
    (defop i [(x Int)] -> Int x)\n";

/// DEFOP-31: a chain is the calls it stands for. A `let` is no node and only gives names, and `do` is none.
#[test]
fn what_says_the_same_is_drawn_the_same() {
    let same = |a: &str, b: &str| assert_eq!(said(a), said(b), "{a} and {b}");
    same("(|> now (f 1) (g 2 3))", "(g (f now 1) 2 3)");
    same("(|> now (f :k 1) (g))", "(g (f now :k 1))");
    same("(let [a (f now) b (g a)] (h b))", "(h (g (f now)))");
    same("(let [a (f now)] (g a a))", "(let [b (f now)] (g b b))");
    same("(do (send now -> x) (f now))", "(send now -> x) (f now)");
    assert_ne!(said("(- now 1)"), said("(- 1 now)"));
    let same = |a: &str, b: &str| {
        let with = |text: &str| [text, DOERS, OPERATORS].concat();
        same(&with(a), &with(b))
    };
    same("(|> now (m) (k) (n))", "(n (k (m now)))");
    same("(|> now (o) (e) (m) (m))", "(m (m (e (o now))))");
    same("(do (m 1) (n 2) (k 3))", "(m 1) (n 2) (k 3)");
    same("(let [a (m 1) b (n 2)] (+ a b))", "(+ (m 1) (n 2))");
}

/// What a graph is without the names that a program binds.
fn shape(text: &str) -> Vec<String> {
    let graph = of_text(text).expect("a text that can be read");
    let nodes = graph.nodes.iter().map(|node| {
        let title = match node.kind {
            // The pattern of a branch names what it binds.
            Kind::Branch => "",
            _ => &node.title,
        };
        let inputs = node.inputs.iter().enumerate();
        let inputs = inputs.map(|(k, input)| match input.of {
            Entry::Named | Entry::Through => format!("{:?}", input.of),
            // A `prev` shows the name that it looks back at.
            _ if node.kind == Kind::Before && k == 0 => format!("{:?}", input.of),
            _ => format!("{:?} {}", input.of, input.written),
        });
        let inputs: Vec<String> = inputs.collect();
        format!("{:?} {title} {:?} {inputs:?}", node.kind, node.parent)
    });
    let wires = graph.wires.iter().map(|wire| format!("{wire:?}"));
    nodes.chain(wires).collect()
}

/// The wires of a node are those by which its value goes to where it is used and what it takes comes from where that is
/// made, also through the edges of regions; and each stands there once.
#[test]
fn the_wires_of_a_node_go_through_edges() {
    let mut through = 0;
    with_each(|text, graph| {
        let of_node: Vec<Vec<usize>> = (0..graph.nodes.len()).map(|k| graph.wires_of(k)).collect();
        for of in &of_node {
            assert!(of.is_sorted_by(|a, b| a < b), "{of:?} in\n{text}");
        }
        let into = |end: End| graph.wires.iter().position(|wire| wire.to == end);
        for (k, wire) in graph.wires.iter().enumerate() {
            let made = origin(graph, wire.from);
            if let End::Output(node) = made {
                assert!(of_node[node].contains(&k), "{wire:?} in\n{text}");
            }
            // All the way back from where it is used.
            let End::Input(node, _) = wire.to else {
                continue;
            };
            let mut end = wire.from;
            assert!(of_node[node].contains(&k), "{wire:?} in\n{text}");
            while end != made {
                let before = into(end).expect("a wire goes through it");
                assert!(of_node[node].contains(&before), "{wire:?} in\n{text}");
                end = graph.wires[before].from;
                through += 1;
            }
        }
    });
    assert!(through > 500, "{through}");
}

/// COND-04: a `cond` with one case is drawn as the `if` that it stands for: a single node where its values are names or
/// stand in the text, else a region with the same branches. And each further case is one more of them.
#[test]
fn a_cond_is_drawn_as_an_if() {
    let drawn = |text: &str, title: &str| {
        let graph = of_text(text).expect("a text that can be read");
        let form = graph.nodes.iter().position(|node| node.title == title);
        let form = &graph.nodes[form.expect("the form")];
        let inputs = form.inputs.iter().map(|of| of.name.clone());
        let branches = form.inner.iter().map(|&k| &graph.nodes[k]);
        let branches = branches.filter(|node| node.kind == Kind::Branch);
        let branches = branches.map(|node| (node.title.clone(), node.region, node.gives));
        let branches: Vec<(String, bool, bool)> = branches.collect();
        (form.region, inputs.collect::<Vec<_>>(), branches)
    };
    for (then, last) in [
        ("a", "0.5"),
        ("a", "b"),
        ("(g a)", "b"),
        ("1", "(g b)"),
        ("(g a)", "(h b)"),
    ] {
        let with = |text: &str| format!("(let [a (f now) b (g a)] {text})");
        let one = drawn(&with(&format!("(if (< a b) {then} {last})")), "if");
        let other = drawn(
            &with(&format!("(cond ((< a b) {then}) :else {last})")),
            "cond",
        );
        assert_eq!((one.0, &one.2), (other.0, &other.2), "{then} {last}");
        let more = with(&format!(
            "(cond ((< a b) {then}) ((< b a) {then}) :else {last})"
        ));
        let more = drawn(&more, "cond");
        match one.0 {
            // The condition of a case leads to its branch.
            true => {
                let twice = [&one.2[..1], &one.2[..]].concat();
                assert_eq!((more.0, more.2), (true, twice));
            }
            false => {
                assert_eq!(one.1, other.1);
                let twice = [&one.1[..2], &one.1[..]].concat();
                assert_eq!((more.0, more.1), (false, twice));
            }
        }
    }
}

/// LET-02, LET-03, EACH-13, FN-01, MATCH-01: a name means the innermost that is bound around it, so
/// another name for it changes no wire.
#[test]
fn a_name_means_the_innermost() {
    for (shadowed, apart) in [
        ("(let [a (g a)] (h a))", "(let [b (g a)] (h b))"),
        (
            "(let [a (let [a (g a)] (h a))] a)",
            "(let [b (let [c (g a)] (h c))] b)",
        ),
        (
            "(for-each [a a :key a] (g a))",
            "(for-each [b a :key b] (g b))",
        ),
        (
            "(for-each [a [now]] (g a (let [a 1] a)))",
            "(for-each [b [now]] (g b (let [c 1] c)))",
        ),
        (
            "(g a (fn [a] (h a (fn [a] (h a)))))",
            "(g a (fn [b] (h b (fn [c] (h c)))))",
        ),
        (
            "(match a ((Some a) (g a)) (_ a))",
            "(match a ((Some b) (g b)) (_ a))",
        ),
        (
            "(match a ((Some _) a) (a (g a)))",
            "(match a ((Some _) a) (b (g b)))",
        ),
        ("(+ (let [a 1] (g a)) a)", "(+ (let [b 1] (g b)) a)"),
        (
            "(for-each [b a] (prev b (h a)))",
            "(for-each [c a] (prev c (h a)))",
        ),
    ] {
        let around = |text: &str| format!("(let [a (f now)] {text})");
        assert_eq!(
            shape(&around(shadowed)),
            shape(&around(apart)),
            "{shadowed}"
        );
    }
}

/// Where a wire ends in the region it leads into, or in one inside of that.
fn ends(graph: &Graph, from: End) -> Vec<End> {
    let (mut todo, mut ends) = (vec![from], Vec::new());
    while let Some(from) = todo.pop() {
        for wire in graph.wires.iter().filter(|wire| wire.from == from) {
            match wire.to {
                to @ End::Input(node, k) if graph.nodes[node].inputs[k].of == Entry::Through => {
                    todo.push(to);
                }
                to => ends.push(to),
            }
        }
    }
    ends
}

/// The graph leaves nothing out: wherever an expression stands in a form, a value there is seen, and to a
/// name there leads a wire from what it names.
#[test]
fn nothing_of_a_form_is_lost() {
    let mut count = 0;
    for form in FORMS {
        let places = form.char_indices();
        let places = places.filter(|&(at, c)| c == 'E' && is_a_place(form, at));
        let places: Vec<usize> = places.map(|(at, _)| at).collect();
        for (&place, others) in places.iter().flat_map(|at| [(at, "(h 1)"), (at, "2")]) {
            let with = |it: &str| {
                let mut text = "(let [q (g now)] ".to_string();
                let mut range = 0..0;
                for (at, c) in form.char_indices() {
                    match c {
                        'E' if at == place => {
                            range = text.len()..text.len() + it.len();
                            text.push_str(it);
                        }
                        'E' if is_a_place(form, at) => text.push_str(others),
                        'N' if is_a_place(form, at) => text.push('a'),
                        c => text.push(c),
                    }
                }
                (text + ")", range)
            };
            let (text, range) = with("q");
            let graph = of_text(&text).expect("a text that can be read");
            let named = graph.nodes.iter().position(|node| node.names == ["q"]);
            let ends = ends(&graph, End::Output(named.expect("it has a name")));
            assert!(!ends.is_empty(), "no wire leads to q in {text}");
            for end in ends {
                let is_there = match end {
                    // A value that nothing takes is a node with the whole that gives it.
                    End::Input(node, k) if graph.nodes[node].kind == Kind::Value => {
                        let of = &graph.nodes[node].inputs[k].range;
                        of.start <= range.start && range.end <= of.end
                    }
                    End::Input(node, k) => graph.nodes[node].inputs[k].range == range,
                    End::Output(node) => graph.nodes[node].range.end >= range.end,
                };
                assert!(is_there, "{end:?} in {text}");
            }
            let (text, _) = with("\"lost\"");
            let graph = of_text(&text).expect("a text that can be read");
            let is_seen = graph.nodes.iter().any(|node| {
                let written = node.inputs.iter().map(|input| &input.written);
                let machine = node.opens.iter().filter_map(|of| match of {
                    Inside::States(machine) => Some(machine),
                    Inside::Timeline(_) => None,
                });
                let inside = machine.flat_map(|of| {
                    let words = of.lines.iter().map(|line| &line.words);
                    words.chain(of.states.iter().map(|state| &state.title))
                });
                let seen = written.chain(&node.lines).chain([&node.title]);
                seen.chain(inside).any(|text| text.contains("lost"))
            });
            assert!(is_seen, "a value is lost in {text}");
            count += 1;
        }
    }
    assert!(count > 80, "{count}");
}

/// DEFOP-25, DEFOP-26, RAND-05, FN-01, DEFOP-40: where what is given stands by its number, a keyword is a
/// value like any other. And where a word is the name of something outside, it is not the time.
#[test]
fn a_word_is_what_its_place_makes_it() {
    let same = |text: &str, word: &str, other: &str| {
        let changed: Vec<String> = said(text)
            .iter()
            .map(|said| said.replace(word, other))
            .collect();
        assert_eq!(changed, said(&text.replace(word, other)), "{text}");
    };
    for text in [
        "[:k now]",
        "(list :k now)",
        "(= :k now)",
        "(hash :k now)",
        "(random :k now)",
        "((g) :k now)",
        "(two :k now)\n(defop two [(x Keyword) (y Int)] -> Int y)",
        "(+ :k now)\n(defop + [(l K) (r V)] -> V r)",
        "(Own :k now)\n(defenum C (Own (x Keyword) (y Int)))",
    ] {
        same(text, ":k", "2");
    }
    for text in [
        "(control now)",
        "(port now out)",
        "(send 1 -> now)",
        "(fired? now)",
    ] {
        same(text, "now", "later");
    }
    let signs = "\n(defop + [(l V) (r V)] -> V l)\n(defop + [(x W) (y W)] -> W x)";
    let sum = |text: &str| said(text).swap_remove(0);
    assert_eq!(sum(&format!("(+ now 1){signs}")), sum("(+ now 1)"));
    // ENUM-01, ENUM-05: the fields of a case are given by their number, as parameters are, and may have no
    // name.
    let names = |of: &str| {
        let graph = of_text(&format!("(two now 2)\n{of}")).expect("a text that can be read");
        let call = graph.nodes.iter().find(|node| node.title == "two");
        let inputs = call.expect("it is called").inputs.iter();
        inputs.map(|input| input.name.clone()).collect::<Vec<_>>()
    };
    let parameters = names("(defop two [(x Float) (y Float)] -> Float y)");
    assert_eq!(names("(defenum C (two (x Float) (y Float)))"), parameters);
    assert_eq!(names("(defenum C (two (List Float) Float))"), names(""));
    assert_ne!(names(""), parameters);
    // DEFOP-25: once these are given, a keyword is the name of what follows.
    let graph = of_text("(two now :y 2)\n(defop two [(x Float) :y (y Float)] -> Float y)");
    let nodes = graph.expect("a text that can be read").nodes;
    let call = nodes.iter().find(|node| node.title == "two");
    let last = call.and_then(|call| call.inputs.last()).expect("an input");
    let written = (last.name.as_deref(), last.written.as_str());
    assert_eq!(written, (Some(":y"), "2"));
}

/// The definition, the island or `main` in which a node lies, or which it is.
fn whole(graph: &Graph, node: usize) -> usize {
    match graph.nodes[node].parent {
        Some(parent) if graph.nodes[node].kind != Kind::Definition => whole(graph, parent),
        _ => node,
    }
}

/// Whether a value of this tick goes from one node of a region to another, or in a circle.
fn leads_to(graph: &Graph, from: usize, to: usize) -> bool {
    let (mut todo, mut met) = (vec![from], BTreeSet::new());
    while let Some(at) = todo.pop() {
        if at == to {
            return true;
        }
        if met.insert(at) {
            let wires = graph.wires.iter().filter(|w| w.from == End::Output(at));
            todo.extend(wires.filter_map(|wire| match wire.to {
                End::Input(node, _) if wire.carries == Carries::Value => Some(node),
                _ => None,
            }));
        }
    }
    false
}

/// The one `defop` of a program with this name.
fn definition(graph: &Graph, name: &str) -> Option<usize> {
    let title = format!("defop {name}");
    let is_it = |node: &fugator::graph::Node| node.kind == Kind::Definition && node.title == title;
    graph.nodes.iter().position(is_it)
}

/// DEFOP-19, PURE-51, EFFECT-01, EFFECT-15: an operator keeps, reads and does what stands in it, and so
/// does a call of it, whose inputs are called as its parameters. The effects of a definition have the
/// numbers from 1, and an effect comes after those that feed it.
#[test]
fn a_call_says_what_the_operator_does() {
    let mut chance = Chance(7);
    let (mut calls, mut fed) = (0, 0);
    for _ in 0..TEXTS {
        let text = program(&mut chance);
        let graph = of_text(&text).expect("a text that can be read");
        let nodes = &graph.nodes;
        let entered = "entered?";
        for name in ["own", "two", "tell", "hush"] {
            let of = definition(&graph, name).expect("it is defined");
            let within = (0..nodes.len()).filter(|&k| k != of && whole(&graph, k) == of);
            let within: Vec<usize> = within.collect();
            let state = within.iter().any(|&k| nodes[k].state);
            assert_eq!(nodes[of].state, state, "{name} in\n{text}");
            let (mut reads, mut looked_back) = (BTreeSet::new(), Vec::new());
            for &k in &within {
                let node = &nodes[k];
                let input = |k: usize| node.inputs[k].written.clone();
                reads.extend(node.reads.iter().cloned());
                match node.title.as_str() {
                    // Its title is a pattern.
                    _ if node.kind == Kind::Branch => {}
                    "control" | "ended?" => drop(reads.insert(input(0))),
                    "texture" if node.kind == Kind::Source => drop(reads.insert(input(0))),
                    "port" => drop(reads.insert(format!("{}.{}", input(0), input(1)))),
                    "xfade" | "wait" => drop(reads.insert("tick-dt".to_string())),
                    "prev" | "readback" if node.inputs[0].of == Entry::Value => {
                        let name = input(0);
                        looked_back.extend(name.split('.').next().map(str::to_string));
                    }
                    title if node.kind == Kind::Source => drop(reads.insert(title.to_string())),
                    _ => {}
                }
            }
            let of_it: BTreeSet<String> = nodes[of].reads.iter().cloned().collect();
            // In a branch of its own it is a cell instead (DEFOP-18).
            assert!(
                reads.contains(entered) || !of_it.contains(entered),
                "{text}"
            );
            reads.remove(entered);
            assert!(reads.is_subset(&of_it), "{name} in\n{text}");
            // DEFOP-20: a `prev` reads a name that nothing binds.
            reads.extend(looked_back);
            let known = of_it
                .iter()
                .all(|read| read == entered || reads.contains(read));
            assert!(known, "{name} in\n{text}");
            let does = within.iter().any(|&k| nodes[k].kind == Kind::Effect);
            let parameters = nodes[of].inputs.iter().filter_map(|i| i.name.clone());
            let parameters: Vec<String> = parameters.collect();
            // A branch whose pattern is a bracket of this name is none, nor where a pattern binds the
            // name: what is called comes in there.
            let is_a_call = |node: &fugator::graph::Node| {
                let first = node.inputs.first().map(|input| input.range.start);
                let is_bound = first == Some(node.range.start + 1);
                let is_named = node.title == name && !is_bound;
                is_named && matches!(node.kind, Kind::Call | Kind::Effect)
            };
            for (k, call) in nodes.iter().enumerate().filter(|(_, n)| is_a_call(n)) {
                calls += 1;
                assert_eq!(call.reads, nodes[of].reads, "{call:?} in\n{text}");
                assert_eq!(call.kind == Kind::Effect, does, "{call:?} in\n{text}");
                // What gives nothing has a wire only where something wants its value all the same.
                let is_taken = graph.wires.iter().any(|w| w.from == End::Output(k));
                let gives = nodes[of].lines != ["-> Unit"] || is_taken;
                assert_eq!(call.gives, gives, "{call:?} in\n{text}");
                let may_enter = of_it.contains(entered);
                let fits = call.state == state || call.state && may_enter;
                assert!(fits, "{call:?} in\n{text}");
                let called = call.inputs.iter().map(|input| input.name.as_deref());
                for (called, name) in called.zip(&parameters) {
                    let by_word = called.is_some_and(|word| word == format!(":{name}"));
                    let too_many = called.is_none() && call.title == "own";
                    let fits = by_word || too_many || called == Some(name.as_str());
                    assert!(fits, "{called:?} for {name} of {call:?} in\n{text}");
                }
            }
        }
        for region in (0..nodes.len()).filter(|&k| whole(&graph, k) == k) {
            let effects = (0..nodes.len()).filter(|&k| whole(&graph, k) == region);
            let mut numbers: Vec<u32> = effects.filter_map(|k| nodes[k].effect).collect();
            numbers.sort_unstable();
            let wanted: Vec<u32> = (1..).take(numbers.len()).collect();
            assert_eq!(numbers, wanted, "{text}");
        }
        for wire in graph.wires.iter().filter(|w| w.carries == Carries::Value) {
            if let (End::Output(from), End::Input(to, _)) = (wire.from, wire.to)
                && let (Some(before), Some(after)) = (nodes[from].effect, nodes[to].effect)
                && !leads_to(&graph, to, from)
                // A name that is used where it has no value yet, before what gives it or in there.
                && !nodes[from].range.contains(&nodes[to].range.start)
                && nodes[from].range.start < nodes[to].range.end
            {
                fed += 1;
                assert!(before < after, "{wire:?} in\n{text}");
            }
        }
    }
    assert!(calls > 200 && fed > 5, "{calls} calls, {fed} fed");
}

/// EFFECT-01: a case of the program with the name of an effect is none. DEFOP-40: of a sign with several
/// definitions one call may give a value where another gives none.
#[test]
fn what_gives_nothing_is_an_effect() {
    let nodes = |text: &str| of_text(text).expect("a text that can be read").nodes;
    let is_an_effect = |of: &str| {
        let nodes = nodes(&format!("(let [q (g now)] (d (Save q)))\n{of}"));
        nodes.iter().any(|node| node.kind == Kind::Effect)
    };
    assert!(is_an_effect(""));
    assert!(!is_an_effect("(defenum Q (Save Int))"));
    assert!(!is_an_effect("(defrecord Save (x Int))"));
    let gives = |of: &[&str]| {
        let nodes = nodes(&format!("(+ now 1) (nothing)\n{}", of.join("\n")));
        let sum = nodes.iter().find(|node| node.title == "+");
        sum.expect("it is called").gives
    };
    let unit = "(defop + [(x A) (y Int)] -> Unit (send x -> p))";
    let value = "(defop + [(x B) (y Int)] -> B x)";
    assert!(gives(&[value]) && gives(&[unit, value]) && gives(&[value, unit]));
    assert!(!gives(&[unit]) && !gives(&[unit, unit]));
}

/// STATES-05, STEP-04: an operator keeps what a form of the core in it keeps from tick to tick.
#[test]
fn an_operator_with_a_machine_keeps_its_state() {
    for (body, keeps) in [
        ("(states 1 (_ (to 2 :after 1.0)))", true),
        ("(sequence 1 (wait 1.0) 2)", true),
        ("(match 1 (_ 2))", false),
    ] {
        let text = format!("(defop f [] -> Int {body})\n(f)");
        let graph = of_text(&text).expect("a text that can be read");
        let of = definition(&graph, "f").expect("it is defined");
        assert_eq!(graph.nodes[of].state, keeps, "{body}");
    }
}

/// LINE-09, LINE-21, LINE-26, LINE-38: a head and a marker keep a place from tick to tick and read how long a tick is, a
/// track reads nothing, and a clip is read by its name.
#[test]
fn an_operator_with_a_head_keeps_its_state() {
    for (result, body, keeps, reads) in [
        ("Duration", "(playhead t)", true, Some("tick-dt")),
        ("Bool", "(passed? t.m (seconds 1.0))", true, Some("tick-dt")),
        ("Float", "(track t.a (seconds 1.0))", false, None),
        ("Audio", "(audio t.b (seconds 1.0))", false, Some("t.b")),
        ("Raster", "(texture t.b (seconds 1.0))", false, Some("t.b")),
    ] {
        let line = "(Timeline t (Marker m 0:01) (Track a (Key 0:00 1.0)) (Track b (Clip f 0:00)))";
        let text = format!("{line}\n(defop f [] -> {result} {body})\n(f)");
        let graph = of_text(&text).expect("a text that can be read");
        let of = definition(&graph, "f").expect("it is defined");
        assert_eq!(graph.nodes[of].state, keeps, "{body}");
        let all: Vec<&str> = graph.nodes[of].reads.iter().map(String::as_str).collect();
        assert_eq!(all, Vec::from_iter(reads), "{body}");
    }
}

/// What stands too deep to be drawn keeps state and does effects as what is drawn.
#[test]
fn what_stands_deep_says_the_same() {
    let numbers = |depth: usize, last: &str| {
        let (open, close) = ("(do ".repeat(depth), ")".repeat(depth));
        let text =
            format!("{open}(send (prev q 0) -> p) (send 2 -> p){close} {last} (send q -> r)");
        let graph = of_text(&format!("(let [q 1] {text})")).expect("a text that can be read");
        let keeps = graph.nodes.iter().any(|node| node.state);
        let numbers = graph.nodes.iter().filter_map(|node| node.effect);
        let is_text = graph.nodes.iter().any(|node| node.kind == Kind::Text);
        (keeps, numbers.max(), is_text)
    };
    let (keeps, last, is_text) = numbers(1, "");
    assert!(keeps && !is_text);
    assert_eq!(numbers(200, ""), (keeps, last, true));
    assert_ne!(numbers(200, "(send 3 -> p)").1, last);
}

/// The codes of what the checker finds, and the numbers that `main` sends to `p` in the first tick, where
/// the engine knows all of the program.
fn answer(text: &str) -> Option<(Vec<String>, Vec<i32>)> {
    let (findings, ticks) = match run(&Program::new(text), &Recording::ticks(1)) {
        Outcome::Error { findings } => (findings, Vec::new()),
        Outcome::Values { findings, ticks } => (findings, ticks),
        Outcome::Stop { .. } => return None,
    };
    let sent = ticks.iter().flat_map(|tick| &tick.effects);
    let sent = sent.filter_map(|effect| match effect.value {
        Value::Int(x) => Some(x),
        _ => None,
    });
    let codes = findings.into_iter().map(|finding| finding.code);
    Some((codes.collect(), sent.collect()))
}

/// FN-13, DEFOP-18, DEFOP-19: the graph says of an operator that it keeps state exactly where the checker
/// lets no `fn` call it.
#[test]
fn an_operator_keeps_state_where_the_checker_says_so() {
    let bodies = [
        "x",
        "(+ x 1)",
        "(prev x 0)",
        "(+ (prev (+ x 1) 0) 1)",
        "(let [n (+ (prev n 0) 1)] n)",
        "(every-when true x)",
        "(every 2 x)",
        "(if (entered?) x 0)",
        "(if (= x 1) (if (entered?) 1 0) 0)",
        "(i x)",
        "(k x)",
        "(e x)",
        "(if (= x 1) (e x) 0)",
        "(if (= (e x) 1) 1 0)",
        "(if (= x 1) (k x) (i x))",
        "(cond ((= x 1) (e x)) :else 0)",
        "(cond ((= (e x) 1) 1) :else 0)",
        "(cond ((= x 1) 1) ((= (e x) 2) 1) :else 0)",
        "(cond ((= x 1) 1) :else (e x))",
        "(reset-when (= x 1) (i x))",
        "(let [g (fn [y] (+ y 1))] (g x))",
        "(let [l (for-each [y [1 2]] (i y))] x)",
        "(let [l (for-each [y [1 2]] (e y))] x)",
        "(let [l (for-each [y [1 2]] (k y))] x)",
        "(let [l (for-each [y [1 2]] (if (entered?) y 0))] x)",
        "(let [l (for-each [y [1 2] :key y] (prev y 0))] x)",
        "(match (A) ((A) x) ((B) 0))",
        "(match (A) ((A) (k x)) ((B) 0))",
        "(int (xfade (A) ((A) 1.0) ((B) 0.0)))",
        "(int (xfade (A) :time 1.0 ((A) 1.0) ((B) 0.0)))",
    ];
    let mut kept = [0, 0];
    for body in bodies {
        for around in [body, "(if (= x 1) (p x) 0)"] {
            let text = format!(
                "(defenum Look (A) (B))\n(Control level :default 1){OPERATORS}\
                 (defop p [(x Int)] -> Int {body})\n\
                 (defop q [(x Int)] -> Int {around})\n\
                 (let [f (fn [x] (q x))] (f 1))"
            );
            let Some((codes, _)) = answer(&text) else {
                panic!("the engine does not know all of {text}");
            };
            let other = codes
                .iter()
                .find(|c| c.starts_with("E-") && *c != "E-REIN-01");
            assert_eq!(other, None, "{text}");
            let graph = of_text(&text).expect("a text that can be read");
            let state = graph.nodes[definition(&graph, "q").expect("it")].state;
            assert_eq!(state, codes.iter().any(|c| c == "E-REIN-01"), "{text}");
            kept[usize::from(state)] += 1;
        }
    }
    assert!(kept[0] > 5 && kept[1] > 15, "{kept:?}");
}

/// NATIVE-22, NATIVE-23, NATIVE-26: a `defnative` is a definition and no expression of `main`, and a call of it is
/// drawn as that of a `defop` with its signature, which has a cell where the other says `:state :opaque`.
#[test]
fn a_native_operator_is_called_as_a_defop() {
    let signature = "f [(x Float) :gain (gain Float :default 1.0)] -> Float";
    let code = ":crate \"a\" :symbol \"f\"";
    for (options, body) in [("", "(* x gain)"), (":state :opaque", "(prev x 0.0)")] {
        let drawn = |definition: &str| {
            let text = format!("(let [a (f 1.0 :gain 0.5)] (* a a))\n{definition}");
            let graph = of_text(&text).expect("a text that can be read");
            let main = graph.nodes.iter().find(|node| node.kind == Kind::Main);
            let main = main.expect("it has expressions").range.clone();
            let call = graph.nodes.iter().find(|node| node.title == "f");
            let call = call.expect("it is called");
            (main, format!("{:?} {}", call.inputs, call.state))
        };
        let of_a_defop = drawn(&format!("(defop {signature} {body})"));
        for native in [
            format!("(defnative {signature} {code} {options})"),
            format!("(defnative {signature} {options} {code})"),
        ] {
            assert_eq!(drawn(&native), of_a_defop, "{native}");
        }
    }
}

/// The graph of an operator with this body, and the number of its node.
fn operator(body: &str) -> (Graph, usize) {
    let text = format!(
        "(defenum Look (A) (Save Int)){OPERATORS}\
         (defop p [(x Int) (l Look) (c Bool) (xs (List Int))] -> Int {body})"
    );
    let graph = of_text(&text).expect("a text that can be read");
    let of = definition(&graph, "p").expect("it is defined");
    (graph, of)
}

/// PURE-01 to PURE-03, PURE-13, DEFOP-15 to DEFOP-20, EACH-39, STEP-04, FADE-25, FADE-30, FADE-43, NATIVE-15:
/// what lays a cell counts as a `prev` on a parameter does, and what only reads or computes as the parameter.
#[test]
fn state_is_what_the_rules_call_a_cell() {
    let state = |body: &str| {
        let (graph, of) = operator(body);
        graph.nodes[of].state
    };
    for body in [
        "(prev (+ x 1) 0)",
        "(readback x 0)",
        "(readback level 0)",
        "(every-when c x)",
        "(every 2 x)",
        "(pulse-every 2)",
        "(hold-when c x)",
        "(retain xs :key i :for 1.0)",
        "(sequence (wait 1.0))",
        "(smooth x 0.1)",
        "(delay x 0.1)",
        "(port w q :read :interpolated)",
        "(try x :hold 0)",
        "(xfade l :time 1.0 ((A) 1.0) ((Save _) 2.0))",
        "(xfade l :inactive :reset ((A) 1.0) ((Save _) 2.0))",
        "(if c (entered?) false)",
        "(when c (f (entered?)))",
        "(match l ((A) (entered?)) ((Save _) c))",
        "(xfade l ((A) (e x)) ((Save _) 1.0))",
        "(for-each [y xs] (entered?))",
        "(for-each [y xs] (e y))",
        "(let [f (fn [y] (if c (e y) 0))] (f 1))",
        "(for-each [y xs] (prev y 0))",
        "(if c 0 (e x))",
        "(cond (c 0) (c (e x)) :else 1)",
        "(cond (c 0) :else (e x))",
        "(k x)",
    ] {
        assert_eq!(state(body), state("(prev x 0)"), "{body}");
    }
    for body in [
        "(prev tick-dt 0)",
        "(prev level 0)",
        "(prev i 0)",
        "(prev _ 0)",
        "(entered?)",
        "(e x)",
        "(if (entered?) x 0)",
        "(cond (c x) ((entered?) x) :else 0)",
        "(match (e x) (_ 1))",
        "(for-each [y (g (e x))] y)",
        "(port w q)",
        "(port w q :read :latest)",
        "(try x :else 0)",
        "(xfade l :inactive :freeze ((A) 1.0) ((Save _) 2.0))",
        "(let [every (g x)] (g every))",
        "(for-each [y xs] (i y))",
        "(match l ((A) 1) ((Save y) y))",
        "(random :k)",
    ] {
        assert_eq!(state(body), state("x"), "{body}");
    }
    assert_ne!(state("x"), state("(prev x 0)"));
    // Of a `for-each` its body decides, and there a `prev` on a name from outside does not.
    let each = |body: &str| {
        let (graph, _) = operator(&format!("(let [n (g x)] {body})"));
        let mut nodes = graph.nodes.iter();
        nodes
            .find(|node| node.title == "for-each")
            .is_some_and(|node| node.state)
    };
    let kept = "(for-each [y xs] (prev y 0))";
    for body in [
        "(for-each [y xs] (entered?))",
        "(for-each [y xs] (k y))",
        "(for-each [y xs] (let [m (+ (prev m 0) 1)] m))",
        "(for-each [y xs] (for-each [z xs] (prev y 0)))",
    ] {
        assert_eq!(each(body), each(kept), "{body}");
    }
    for body in [
        "(for-each [y xs] y)",
        "(for-each [y xs] (prev n 0))",
        "(for-each [y xs] (prev x 0))",
        "(for-each [y (every-when c xs)] y)",
        "(let [l (for-each [y xs] (prev m 0)) m (g x)] l)",
    ] {
        assert_ne!(each(body), each(kept), "{body}");
    }
}

/// PURE-49, PURE-51, DEFOP-17, DEFOP-18, DEFOP-20, STEP-09, STEP-37, FADE-32, FADE-44, FILE-41, FILE-76,
/// DEVICE-44, DEVICE-46: two operators that
/// read the same in other words are said to read the same.
#[test]
fn an_operator_reads_what_stands_in_it() {
    let reads = |body: &str| {
        let (graph, of) = operator(body);
        graph.nodes[of].reads.clone()
    };
    for (body, other) in [
        ("(prev level 0)", "(control level)"),
        ("(prev level.x 0)", "(control level)"),
        ("(file level)", "(control level)"),
        ("(texture level)", "(control level)"),
        ("(texture x)", "x"),
        ("(audio level now)", "(+ (control level) now)"),
        ("(ended? level)", "(control level)"),
        ("(duration level)", "(control level)"),
        ("(ok? level)", "(control level)"),
        ("(ready? level)", "(control level)"),
        ("(age level)", "(control level)"),
        ("wall-clock.time", "wall-clock"),
        ("(fired? level)", "(control level)"),
        ("(o x)", "(control level)"),
        ("(e x)", "(entered?)"),
        ("(f (fn [y] (e y)))", "(entered?)"),
        ("(prev tick-dt 0)", "tick-dt"),
        ("(xfade l :time 1.0 ((A) 1.0))", "tick-dt"),
        ("(retain xs :key i :for 1.0)", "tick-dt"),
        ("(sequence (wait 1.0))", "tick-dt"),
        ("(sequence (stay x :for 1.0))", "tick-dt"),
        ("(sequence (stay x))", "x"),
        ("(sequence (f (entered?)))", "x"),
        ("(match l ((A) (entered?)))", "x"),
        ("(hold-when c (entered?))", "x"),
        ("(if c (e x) 0)", "x"),
        ("(prev x 0)", "x"),
        ("(prev i 0)", "x"),
        ("(xfade l ((A) 1.0))", "x"),
    ] {
        assert_eq!(reads(body), reads(other), "{body}");
    }
    for body in [
        "(control level)",
        "(entered?)",
        "tick-dt",
        "now",
        "wall-clock",
        "(rel 1.0)",
        "(random)",
        "(new-id)",
    ] {
        assert_ne!(reads(body), reads("x"), "{body}");
    }
}

/// EFFECT-14, EFFECT-15: the effects of `main` have the numbers in whose order the engine does them.
#[test]
fn effects_are_numbered_as_they_follow() {
    for main in [
        "(send 1 -> p) (send 2 -> p)",
        "(let [_ (send 1 -> p)] (send 2 -> p) (send 3 -> p))",
        "(send (let [_ (send 1 -> p)] 2) -> p)",
        "(let [x (let [_ (send 1 -> p)] 2) y (let [_ (send 3 -> p)] x)] (send 4 -> p) y)",
        "(+ (let [_ (send 1 -> p)] 5) (let [_ (send 2 -> p)] 5))",
        "(if (= (let [_ (send 1 -> p)] 5) 5) (send 2 -> p) (nothing))",
        "(when (= (let [_ (send 1 -> p)] 5) 5) (send 2 -> p))",
        "(do (send 1 -> p) (do (send 2 -> p) (send 3 -> p)))",
        "(let [i (fn [x] (+ x 1))] (send (i (let [_ (send 1 -> p)] 5)) -> p))",
        "(send (reset-when true (let [_ (send 1 -> p)] 5)) -> p)",
    ] {
        let Some((_, sent)) = answer(main) else {
            panic!("the engine knows all of {main}");
        };
        let graph = of_text(main).expect("a text that can be read");
        let mut effects = graph.nodes.clone();
        effects.retain(|node| node.effect.is_some());
        effects.sort_by_key(|node| node.effect);
        assert_eq!(effects.len(), sent.len(), "{main}");
        for (node, sent) in effects.iter().zip(sent) {
            // Where a wire comes in, no number stands.
            let number = node.inputs[0].written.parse();
            assert!(number.is_err() || number == Ok(sent), "{main}");
        }
    }
}

/// MOD-01, ADR-0075, ADR-0076: of a block with several modules or versions each is drawn as if it stood
/// alone, at its own places, with the line that divides them.
#[test]
fn a_block_is_drawn_part_by_part() {
    let mut chance = Chance(23);
    for line in [";; ---", ";; === swap 3"] {
        for _ in 0..200 {
            let parts = [program(&mut chance), program(&mut chance)];
            let [Ok(first), Ok(second)] = parts.each_ref().map(|part| of_text(part)) else {
                continue;
            };
            let text = format!("{}\n{line}\n{}", parts[0], parts[1]);
            let whole = of_text(&text).expect("both can be read");
            let count = first.nodes.len();
            assert_eq!(whole.nodes[..count], first.nodes[..]);
            assert_eq!(whole.nodes[count].kind, Kind::Divider);
            assert_eq!(text[whole.nodes[count].range.clone()], *line);
            let behind = text.len() - parts[1].len();
            let of_second = &whole.nodes[count + 1..];
            assert_eq!(of_second.len(), second.nodes.len());
            for (node, alone) in of_second.iter().zip(&second.nodes) {
                let range = node.range.start - behind..node.range.end - behind;
                assert_eq!((range, &node.title), (alone.range.clone(), &alone.title));
                assert_eq!(node.parent, alone.parent.map(|parent| parent + count + 1));
            }
            assert_eq!(whole.wires.len(), first.wires.len() + second.wires.len());
        }
    }
}

/// No depth and no number makes the graph abort.
#[test]
fn no_depth_aborts() {
    let deep = 2_000;
    let texts = [
        format!("{}1{}", "(let [a ".repeat(deep), "] a)".repeat(deep)),
        format!(
            "{}xs{}",
            "(for-each [a ".repeat(deep),
            "] (+ a 1))".repeat(deep)
        ),
        format!("{}1{}", "(+ now ".repeat(deep), ")".repeat(deep)),
        format!("{}1{}", "[".repeat(deep), "]".repeat(deep)),
        format!("{}a{}", "(fn [a] ".repeat(deep), ")".repeat(deep)),
        format!("(+ {})", "(control a) ".repeat(deep)),
        format!("(|> now {})", "(f 1) ".repeat(deep / 4)),
        format!(
            "(states {0}1{1} ({0}_{1} (to {0}2{1} :when {0}3{1})))",
            "(A ".repeat(deep),
            ")".repeat(deep)
        ),
    ];
    for text in texts {
        let graph = of_text(&text).expect("a text that can be read");
        let layout = Layout::of(&graph);
        assert!(!graph.nodes.is_empty());
        assert_eq!(layout.boxes.len(), graph.nodes.len());
        assert!(!svg(&graph, &layout).is_empty());
    }
}

/// A folder of this test, which is empty.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    folder
}

fn graph(args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fugator"));
    command.arg("graph").args(args).output().expect("it runs")
}

/// `fugator graph` writes what the library gives, as the ending of the file says, and says in which line a
/// text cannot be read; what it cannot do leaves no file.
#[test]
fn the_command_writes_the_graph() {
    let folder = folder("graph");
    let at = |name: &str| folder.join(name).display().to_string();
    let text = "(let [a (f now)]\r\n  (g a \"ä<\"))\n";
    std::fs::write(at("a.fuga"), text).expect("a file");
    std::fs::write(at("b.fuga"), "(f 1)\n(g 2").expect("a file");
    let drawn = of_text(text).expect("a text");
    let layout = Layout::of(&drawn);
    let written = [
        ("a.html", page("a.fuga", text, &drawn, &layout)),
        ("a.svg", svg(&drawn, &layout)),
        ("a.json", format!("{}\n", json(&drawn, &layout))),
    ];
    for (name, wanted) in &written {
        // The second time a file is there already.
        for _ in 0..2 {
            assert!(graph(&[&at("a.fuga"), &at(name)]).status.success());
            let got = std::fs::read_to_string(at(name)).expect("it was written");
            assert!(got == *wanted, "{name}");
        }
    }
    let to_the_output = graph(&[&at("a.fuga")]);
    assert_eq!(to_the_output.stdout, written[0].1.as_bytes());
    // Where one has put its nodes says the file beside it, and one that says nothing holds nothing up.
    let (places, moved) = put(
        &drawn,
        &Places::default(),
        named(&drawn, "a"),
        Point { x: 90.0, y: 9.0 },
    );
    places
        .keep(&beside(&folder.join("a.fuga")))
        .expect("a file");
    let to_the_output = graph(&[&at("a.fuga")]);
    let wanted = page("a.fuga", text, &drawn, &moved);
    assert!(wanted != written[0].1 && to_the_output.stdout == wanted.as_bytes());
    std::fs::write(at("a.layout.json"), "{").expect("a file");
    let to_the_output = graph(&[&at("a.fuga")]);
    assert_eq!(to_the_output.stdout, written[0].1.as_bytes());
    assert!(String::from_utf8_lossy(&to_the_output.stderr).contains("a.layout.json"));
    let fails = |args: &[&str], said: &str| {
        let output = graph(args);
        let errors = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            !output.status.success() && errors.contains(said),
            "{errors}"
        );
    };
    // A `states` is open there, and what lies beside it makes room.
    std::fs::write(at("c.fuga"), OPENS).expect("a file");
    let drawn = of_text(OPENS).expect("a text");
    let hell = named(&drawn, "hell");
    let mut opened = Opened::of(&drawn, &Places::default());
    let held = opened.seen.moved(&drawn, hell, Point { x: 60.0, y: 90.0 });
    let places = opened.put(&drawn, &Places::default(), held, hell);
    places
        .keep(&beside(&folder.join("c.fuga")))
        .expect("a file");
    let to_the_output = graph(&[&at("c.fuga")]);
    let layout = Opened::of(&drawn, &places).seen;
    assert!(layout.boxes != Layout::with(&drawn, &places).boxes);
    assert!(to_the_output.stdout == page("c.fuga", OPENS, &drawn, &layout).as_bytes());
    fails(&[&at("b.fuga"), &at("b.html")], "line 2");
    fails(&[&at("a.fuga"), &at("a.txt")], "a.txt");
    fails(&[&at("a.fuga"), &at("a.fuga")], "a.fuga");
    fails(&[&at("none.fuga")], "none.fuga");
    fails(&[], "usage");
    assert!(!folder.join("b.html").exists() && !folder.join("a.txt").exists());
    let still = std::fs::read_to_string(at("a.fuga")).expect("the program");
    assert_eq!(still, text);
}

/// What a graph says but for its texts and the prefixes `m/` and `f/` in the titles of its nodes.
fn without_prefixes(text: &str) -> String {
    let graph = of_text(text).expect("a text");
    let nodes = graph.nodes.iter().map(|node| {
        let title = node.title.replace("m/", "").replace("f/", "");
        let inputs: Vec<_> = node.inputs.iter().map(|of| (&of.name, of.of)).collect();
        let opens = node.opens.as_ref().map(|of| match of {
            Inside::Timeline(of) => format!("{} {:?}", of.tracks.len(), of.others),
            Inside::States(of) => format!("{}", of.states.len()),
        });
        let (kind, inner, state) = (node.kind, &node.inner, node.state);
        let (reads, effect) = (&node.reads, node.effect);
        format!("{kind:?} {title} {state} {reads:?} {effect:?} {inner:?} {inputs:?} {opens:?}\n")
    });
    nodes.collect::<String>() + &format!("{:?}", graph.wires)
}

/// A word of the library is the same word behind the prefix that a `use` gives its module (MOD-22), but where that leaves it
/// out (MOD-53). Its node is called as the text writes it.
#[test]
fn a_prefix_changes_no_graph() {
    let program = |used: &str, [m, f]: [&str; 2]| {
        format!(
            "{used}
({m}Timeline stueck (Track wind (Key 0:00 0.0) (Key 0:10 1.0)) (Marker sturm 0:05))
({m}Video film :file \"wal.mp4\")
(defop weich [x] (smooth x 0.5))
(let [kopf ({m}playhead stueck)
      bild ({m}texture film)
      text ({f}draw-text \"wal\")
      da (states (Aus) ((Aus) (to (An) :when ({m}passed? stueck.sturm kopf))))]
  (list (weich ({m}track stueck.wind kopf)) bild text da))"
        )
    };
    let both = "(use media :as m) (use text :as f)";
    let without = without_prefixes(&program(both, ["", ""]));
    assert_eq!(without_prefixes(&program(both, ["m/", "f/"])), without);
    for other in [
        "(use media :as n) (use text :as f)",
        "(use text :as m) (use text :as f)",
        "(use technik :as m) (use text :as f)",
        "(use media :only [Video] :as m) (use text :as f)",
        "(use media :as) (use text :as f)",
    ] {
        assert_ne!(
            without_prefixes(&program(other, ["m/", "f/"])),
            without,
            "{other}"
        );
    }
    let graph = of_text(&program(both, ["m/", "f/"])).expect("a text");
    for title in ["m/Timeline stueck", "m/playhead", "m/track", "f/draw-text"] {
        assert!(
            graph.nodes.iter().any(|node| node.title == title),
            "{title}"
        );
    }
}

/// MOD-22: what stands behind the prefix of a type or a declaration says what it is. What only looks like one, as a text, is none.
#[test]
fn what_a_prefix_stands_before_on_the_top_level_is_a_card() {
    let kinds = |text: &str| -> Vec<Kind> {
        let graph = of_text(text).expect("a text");
        graph.nodes.iter().map(|node| node.kind).collect()
    };
    let used = "(use core :as m) (use licht :as f)";
    for form in [
        "(P/Ball :x (+ 1.0 2.0))",
        "(P/Blau (+ 1 2))",
        "(P/Knob knopf)",
        "(P/Some 1)",
    ] {
        let bare = kinds(&format!("{used} {}", form.replace("P/", "")));
        assert_eq!(bare, [Kind::Card; 3], "{form}");
        for prefix in ["m/", "f/"] {
            let text = format!("{used} {}", form.replace("P/", prefix));
            assert_eq!(kinds(&text), bare, "{text}");
        }
    }
    // MOD-30: also where the program has a case of that name.
    let case = "(defenum Art (Video) (Ton)) (m/Video film :file \"a.mp4\")";
    for used in ["(use media :as m)", "(use media :as n)"] {
        assert_eq!(kinds(&format!("{used} {case}")), [Kind::Card; 3], "{used}");
    }
    for form in ["(\"a/B\" (+ 1 2))", "(:a/B (+ 1 2))", "(2/X (+ 1 2))"] {
        assert!(kinds(form).contains(&Kind::Main), "{form}");
    }
}

/// A word with a prefix means the one of the module that a `use` calls so, whatever has the name alone in the program
/// (MOD-21). Where a module of the program is called as that of the library the graph says as little of the word as behind a
/// prefix that no `use` gives.
#[test]
fn a_prefix_stands_for_no_other_word_of_the_same_name() {
    let is_known = |text: &str| {
        let without = text.replacen(":as m", ":as n", 1);
        without_prefixes(text) != without_prefixes(&without)
    };
    let film = "(m/texture film)";
    let tone = "(use core :as m) (m/smooth 1.0 0.5)";
    let used = "(use media :as m)";
    // Each version has its own modules.
    let versions = format!("{used} {film}\n;; === swap 3\n(module a)\n;; ---\n(module media)");
    for text in [
        &format!("{used} {film}"),
        &format!("{used} {film}\n;; ---\n(module technik)"),
        &versions,
        &format!("{used} (Control texture 1.0) {film}"),
        &format!("{used} (list (let [texture 1] texture) {film})"),
        &format!("(use fx) {tone}\n;; ---\n(module fx) (defop hart [] 1)"),
        &format!("{used} (let [texture 1] (list texture {film}))"),
        &format!("{used} (for-each [texture [1 2]] {film})"),
        &format!("{used} (defop texture [x] x) {film}"),
        &format!("(definterface Weich [t] (smooth [(x t)] -> Float)) {tone}"),
        &format!("(use fx) {tone}\n;; ---\n(module fx) (defop smooth [x] x)"),
    ] {
        assert!(is_known(text), "{text}");
    }
    for text in [
        format!("{used} {film}\n;; ---\n(module media)"),
        format!("{tone}\n;; ---\n(module core) (defop hart [] 1)"),
    ] {
        assert!(!is_known(&text), "{text}");
    }
    // What has such a name itself stays apart from the word without it.
    let bound = "(use core :as m) (let [m/max 1] (max 1 2))";
    let wires = of_text(bound).expect("a text").wires;
    assert_eq!(
        wires.len(),
        of_text(&bound.replace("m/max", "hoch"))
            .expect("a text")
            .wires
            .len()
    );
}

/// All ends of a graph, also the input that a node would get where it takes more.
fn all_ends(graph: &Graph) -> Vec<End> {
    let nodes = graph.nodes.iter().enumerate();
    let ends = nodes.flat_map(|(node, of)| {
        let inputs = (0..=of.inputs.len()).map(move |k| End::Input(node, k));
        inputs.chain([End::Output(node)])
    });
    ends.collect()
}

/// Where a value comes from, also through nodes that only stand for its name; where they stand in a circle, one of them.
fn given(graph: &Graph, end: End) -> End {
    let mut end = origin(graph, end);
    for _ in &graph.nodes {
        let from = match end {
            End::Output(node) if graph.nodes[node].kind == Kind::Value => {
                into(graph, End::Input(node, 0))
            }
            _ => break,
        };
        let &[from] = &from[..] else {
            break;
        };
        end = origin(graph, from);
    }
    end
}

/// A text and its graph, and what a gesture made of them.
struct Gesture<'t> {
    text: &'t str,
    old: &'t Graph,
    change: Change,
    new: Graph,
    /// For each node of the graph which it is in the new one.
    now: Vec<Option<usize>>,
}

impl<'t> Gesture<'t> {
    fn of(text: &'t str, graph: &'t Graph, change: Change) -> Gesture<'t> {
        let new = of_text(&change.text);
        let new = new.unwrap_or_else(|why| panic!("{why:?} in\n{}", change.text));
        let mut now = vec![None; graph.nodes.len()];
        for (new, old) in same(graph, &new, &change).into_iter().enumerate() {
            if let Some(old) = old {
                assert_eq!(now[old], None, "{old} is two nodes in\n{}", change.text);
                now[old] = Some(new);
            }
        }
        Gesture {
            text,
            old: graph,
            change,
            new,
            now,
        }
    }

    /// Where an end of the graph is in the new one; none where its node is another one now, such as a value that has got
    /// a name, or where the form does not take what stands there as the same input, such as in a broken `cond`.
    fn end(&self, end: End) -> Option<End> {
        Some(match end {
            End::Input(node, k) => {
                let of = &self.old.nodes[node];
                // The key of a `for-each` is a node of its own, which stands for the same text as what goes in.
                let is_itself = of.inputs.get(k).map(|input| &input.last) == Some(&of.range);
                if is_itself && self.text[of.range.clone()].starts_with(['(', '[', '{']) {
                    return None;
                }
                let node = self.now[node]?;
                let k = match of.inputs.get(k) {
                    Some(input) if !self.takes_names(node) => {
                        let at = self.change.instead_of(&input.last)?.start;
                        let mut inputs = self.new.nodes[node].inputs.iter();
                        inputs.position(|input| {
                            input.of != Entry::Through && input.range.contains(&at)
                        })?
                    }
                    _ => k,
                };
                End::Input(node, k)
            }
            End::Output(node) => End::Output(self.now[node]?),
        })
    }

    /// What there is to say where these ends of the new graph are not as they are to be.
    fn says(&self, ends: &[End]) -> String {
        let nodes = ends.iter().map(|end| {
            let (End::Input(node, _) | End::Output(node)) = end;
            let node = &self.change.text[self.new.nodes[*node].range.clone()];
            format!("{end:?} of {node}\n")
        });
        let nodes: String = nodes.collect();
        format!("{nodes}in\n{}\n{}", self.text, self.change.text)
    }

    /// There is one wire into this end, and what goes through it comes from that one. Says whether both ends are there.
    fn has(&self, from: End, to: End) -> bool {
        let (Some(from), Some(to)) = (self.end(from), self.end(to)) else {
            return false;
        };
        let new = &self.new;
        // A node that shows its text or a diagram has an input for each name that it reads, and none for others.
        if let End::Input(node, _) = to
            && self.takes_names(node)
        {
            let ends = (0..new.nodes[node].inputs.len()).map(|k| End::Input(node, k));
            let mut wires = ends.flat_map(|end| into(new, end));
            let is_one = wires.any(|end| given(new, end) == given(new, from));
            let is_free = self.free(given(new, from)).is_some();
            assert!(is_one || is_free, "{}", self.says(&[from, to]));
            return true;
        }
        let says = || self.says(&[from, to]);
        let to = match to {
            // A branch with a name alone has that as its last input, behind its condition.
            End::Output(node) if !new.nodes[node].region => {
                End::Input(node, new.nodes[node].inputs.len().saturating_sub(1))
            }
            to => to,
        };
        // A name that nothing in the text binds stands there as it is.
        if let End::Input(node, k) = to
            && let Some(input) = new.nodes[node].inputs.get(k)
            && into(new, to).is_empty()
            && self.written(from) == Some(&self.change.text[input.last.clone()])
        {
            return true;
        }
        let from_there = match to {
            // What only took something of a name is what stands there now.
            End::Input(node, _) if new.nodes[node].inputs.is_empty() => End::Output(node),
            to => {
                let wires = into(new, to);
                assert_eq!(wires.len(), 1, "{}", says());
                wires[0]
            }
        };
        let [is, wanted] = [from_there, from].map(|end| given(new, end));
        let is_the_same = self.free(is).is_some() && self.free(is) == self.free(wanted);
        assert!(is == wanted || is_the_same, "{is:?} {wanted:?} {}", says());
        true
    }

    /// The name at this end of the new graph where nothing in the text binds it, or gives it a value: it is a node of its own
    /// wherever it is read, and so is what stands for something from outside.
    fn free(&self, end: End) -> Option<&str> {
        let End::Output(node) = end else {
            return None;
        };
        let of = &self.new.nodes[node];
        let text = self.written(end)?;
        let is_free = of.kind == Kind::Value
            && into(&self.new, End::Input(node, 0)).is_empty()
            && !text.starts_with(|first: char| first.is_ascii_digit() || "\":([{".contains(first));
        match of.kind {
            Kind::Source => Some(&of.title),
            _ => is_free.then_some(text),
        }
    }

    /// The expression that gives the value at the output of a node that only passes it on, or the node itself.
    fn written(&self, end: End) -> Option<&str> {
        let End::Output(node) = end else {
            return None;
        };
        let of = &self.new.nodes[node];
        Some(match (of.kind, of.inputs.first()) {
            (Kind::Value, Some(input)) => &self.change.text[input.last.clone()],
            (Kind::Value, None) => &of.title,
            _ => &self.change.text[of.range.clone()],
        })
    }

    /// Whether a node has inputs for the names that it reads.
    fn takes_names(&self, node: usize) -> bool {
        self.new.nodes[node].opens.is_some() || self.new.nodes[node].kind == Kind::Text
    }

    /// Nothing goes into this end, or at the lower edge of a region the hole, which is a node there. Says whether the end
    /// is there.
    fn is_open(&self, end: End) -> bool {
        let is_open = |from: &End| {
            let End::Output(node) = from else {
                return false;
            };
            let inputs = self.new.nodes[*node].inputs.iter();
            inputs.map(|input| input.of).eq([Entry::Hole])
        };
        let is_one = |end: &End| {
            let (End::Input(node, _) | End::Output(node)) = end;
            !self.takes_names(*node)
        };
        let there = self.end(end).filter(is_one);
        let wires = there.map(|end| into(&self.new, end));
        let wires = wires.unwrap_or_default();
        let says = || self.says(there.as_slice());
        assert!(wires.iter().all(is_open), "{}", says());
        there.is_some()
    }
}

/// Whatever two ends one joins, whatever wire one takes off and wherever one puts it in: the wire that the graph says is
/// possible is refused by the text, or it is there in the graph of the new one, between the same two nodes. None is
/// where the graph says that none can be.
#[test]
fn what_one_draws_is_in_the_graph() {
    let mut chance = Chance(23);
    let (mut drawn, mut moved, mut off, mut lost) = (0, 0, 0, 0);
    for _ in 0..TEXTS {
        let text = &program(&mut chance);
        let graph = &of_text(text).unwrap();
        let ends = all_ends(graph);
        for _ in 0..2 {
            let a = ends[chance.below(ends.len())];
            let others = ends.iter().filter(|&&b| graph.wired(a, b).is_some());
            let others: Vec<End> = others.copied().collect();
            if others.is_empty() {
                continue;
            }
            let b = others[chance.below(others.len())];
            let (from, to) = graph.wired(a, b).expect("a wire");
            assert!([(a, b), (b, a)].contains(&(from, to)));
            // Through which input of a region a value comes in can be another one afterwards.
            let there = origin(graph, from);
            if let Ok(change) = graph.connect(text, from, to) {
                match Gesture::of(text, graph, change).has(there, to) {
                    true => drawn += 1,
                    false => lost += 1,
                }
            }
            let wires = ends.iter().filter_map(|&end| graph.wire_into(end));
            let wires: Vec<usize> = wires.collect();
            let wire = graph.wires[wires[chance.below(wires.len())]];
            if let Ok(change) = graph.disconnect(text, wire.to) {
                match Gesture::of(text, graph, change).is_open(wire.to) {
                    true => off += 1,
                    false => lost += 1,
                }
            }
            let is_one =
                |&&to: &&End| to != wire.to && graph.wired(wire.from, to) == Some((wire.from, to));
            let others: Vec<&End> = ends.iter().filter(is_one).collect();
            if !others.is_empty()
                && let &to = others[chance.below(others.len())]
                && let Ok(change) = graph.move_wire(text, wire.to, to)
            {
                let gesture = Gesture::of(text, graph, change);
                // A node that only passes on a value stays, and the value leaves it.
                let there = origin(graph, wire.from);
                let place = match wire.to {
                    End::Input(node, k) => Some(&graph.nodes[node].inputs[k].last),
                    End::Output(node) => graph.nodes[node].result.as_ref(),
                };
                let place = place.expect("a place").start;
                let is_left =
                    matches!(there, End::Output(node) if graph.nodes[node].range.contains(&place));
                if !is_left && gesture.has(there, to) {
                    moved += 1;
                }
                // The lower edge of a region and the node there can be one place in the text.
                if !gesture.change.splices.is_empty() {
                    gesture.is_open(wire.to);
                }
            }
        }
    }
    assert!(
        drawn > 250 && moved > 60 && off > 350 && lost < 100,
        "{drawn} {moved} {off} {lost}"
    );
}

/// In a text that is no program, too, and between two ends between which no wire can lie: a gesture is refused, or gives a
/// text that can be read, in which no node is two.
#[test]
fn no_end_breaks_a_text() {
    let mut chance = Chance(29);
    let mut written = 0;
    with_each(|text, graph| {
        let ends = all_ends(graph);
        for _ in 0..4 {
            let [a, b] = [0; 2].map(|_| ends[chance.below(ends.len())]);
            let gestures = [
                graph.connect(text, a, b),
                graph.move_wire(text, a, b),
                graph.disconnect(text, b),
            ];
            for change in gestures.into_iter().flatten() {
                Gesture::of(text, graph, change);
                written += 1;
            }
        }
    });
    assert!(written > 300, "{written}");
}

/// Where one can take a wire by its end there is a place to write, so it goes off, or another name is in the way.
#[test]
fn a_wire_that_one_can_take_goes_off() {
    let mut chance = Chance(11);
    let mut off = 0;
    for text in (0..TEXTS / 30).map(|_| program(&mut chance)) {
        let graph = of_text(&text).expect("a program whose brackets are in order");
        let taken = graph.wires.iter().map(|wire| wire.to);
        for to in taken.filter(|&to| graph.wire_into(to).is_some()) {
            let change = graph.disconnect(&text, to);
            let is_no_place = matches!(change, Err(Refusal::Place));
            assert!(!is_no_place, "{to:?} in\n{text}");
            off += 1;
        }
    }
    assert!(off > 100, "{off}");
}

/// Whether a pin of the graph lies there that is this end.
fn lies_at(layout: &Layout, end: End, at: Point) -> bool {
    layout.pin(end).is_some_and(|pin| pin == at)
}

/// Where a pin lies one takes the wire that comes in there or begins one, where none can begin or end there one takes
/// nothing, and a wire that one lets go of at a pin goes in there as the graph says that it can.
#[test]
fn a_hand_takes_and_leaves_what_lies_there() {
    let mut chance = Chance(31);
    let (mut taken, mut begun, mut left) = (0, 0, 0);
    with_each(|text, graph| {
        let layout = &Layout::of(graph);
        let ends = all_ends(graph).into_iter();
        let pins: Vec<(End, Point)> = ends
            .filter_map(|end| Some((end, layout.pin(end)?)))
            .collect();
        for _ in 0..pins.len().min(9) {
            let (end, at) = pins[chance.below(pins.len())];
            let of_that = pins.iter().filter(|(_, pin)| *pin == at);
            let mut of_that = of_that.map(|&(end, _)| end);
            let Some(loose) = graph.loose_at(layout, at, NEAR) else {
                let is_one = |end| graph.takes_a_wire(end);
                assert!(!of_that.any(is_one), "{end:?} in\n{text}");
                continue;
            };
            match loose.off {
                Some(off) => {
                    let wire = graph.wires[off];
                    assert_eq!(loose.at, wire.from, "{text}");
                    assert!(lies_at(layout, wire.to, at), "{wire:?} in\n{text}");
                    taken += 1;
                }
                None => {
                    assert!(lies_at(layout, loose.at, at), "{loose:?} in\n{text}");
                    assert!(graph.takes_a_wire(loose.at), "{loose:?} in\n{text}");
                    begun += 1;
                }
            }
            let &(_, there) = &pins[chance.below(pins.len())];
            if let Some((from, to)) = graph.wire_at(layout, &loose, there, NEAR) {
                assert_eq!(graph.wired(from, to), Some((from, to)), "{text}");
                let ends = [from, to];
                assert!(ends.contains(&loose.at), "{loose:?} {ends:?} in\n{text}");
                let is_from = loose.off.is_none() || loose.at == from;
                assert!(is_from, "{loose:?} {ends:?} in\n{text}");
                left += usize::from(ends.iter().any(|&end| lies_at(layout, end, there)));
            }
        }
    });
    assert!(
        taken > 1000 && begun > 1000 && left > 100,
        "{taken} {begun} {left}"
    );
}

/// Over a node that has a hole a wire goes in there, over one that takes more it is one more, and over a value it goes to
/// that; what one has taken off keeps its beginning.
#[test]
fn a_wire_goes_in_at_what_lies_under_the_hand() {
    let text = "(let [a (hue 1)
      b (mix a _ 0.5)
      c (+ a b)]
  (list a b c (mix 1 2 3)))";
    let graph = of_text(text).expect("a text");
    let layout = &Layout::of(&graph);
    let middle = |of: Rect| Point {
        x: of.x + of.width / 2.0,
        y: of.y + of.height / 2.0,
    };
    // A place on a node at which no value stands.
    let head = |node: usize| {
        let Rect { x, y, width, .. } = layout.boxes[node];
        let slots = (0..graph.nodes[node].inputs.len()).filter_map(|k| layout.slot(node, k));
        let slots: Vec<Rect> = slots.collect();
        let holds = |of: &Rect, x: f64| of.x <= x && x <= of.x + of.width;
        let free = (1..).map(|k| x + width - f64::from(k));
        let mut free = free.take_while(|at| *at > x);
        let x = free.find(|&x| !slots.iter().any(|of| holds(of, x)));
        Point {
            x: x.expect("a free place"),
            y: y + 1.0,
        }
    };
    let inputs = |node: usize| graph.nodes[node].inputs.len();
    let [a, b, c] = ["a", "b", "c"].map(|name| named(&graph, name));
    let of_a = graph
        .loose_at(layout, layout.pin(End::Output(a)).expect("a pin"), 1.0)
        .expect("a wire begins there");
    assert_eq!((of_a.at, of_a.off), (End::Output(a), None));
    let over = |at: Point| graph.wire_at(layout, &of_a, at, 0.0);
    assert_eq!(over(head(b)), Some((End::Output(a), End::Input(b, 1))));
    let more = End::Input(c, inputs(c));
    assert_eq!(over(head(c)), Some((End::Output(a), more)));
    let is_a_mix = |&k: &usize| graph.nodes[k].title == "mix";
    let full = (0..graph.nodes.len()).rfind(is_a_mix).expect("a node");
    assert_eq!(over(head(full)), None);
    for k in 0..inputs(full) {
        let at = middle(layout.slot(full, k).expect("a value"));
        let there = (End::Output(a), End::Input(full, k));
        assert_eq!(over(at), Some(there));
    }
    // The wire from `b` to `c`.
    let pin = layout.pin(End::Input(c, 1)).expect("a pin");
    let loose = graph.loose_at(layout, pin, 1.0).expect("a wire");
    assert_eq!(loose.at, End::Output(b));
    let wire = graph.wires[loose.off.expect("the wire")];
    assert_eq!((wire.from, wire.to), (End::Output(b), End::Input(c, 1)));
    let begins = layout.pin(End::Output(a)).expect("a pin");
    assert_eq!(graph.wire_at(layout, &loose, begins, 0.0), None);
}

/// Each error of a program stands somewhere in its graph: at a wire that ends where it is, or in a circle, or at a node that
/// holds it. What is wrong by itself is not at a wire of another node.
#[test]
fn every_error_stands_in_the_graph() {
    let mut chance = Chance(37);
    let (mut at_a_wire, mut at_a_node) = (0, 0);
    for k in 0..TEXTS / 4 {
        let text = &match k % 2 {
            0 => program(&mut chance),
            _ => unfinished(&mut chance),
        };
        let Ok(graph) = of_text(text) else { continue };
        for error in wrong(&Program::new(text)) {
            let faults = graph.faults(std::slice::from_ref(&error));
            let has = |codes: &BTreeSet<String>| codes.iter().eq([&error.code]);
            assert!(faults.nodes.values().chain(faults.wires.values()).all(has));
            assert!(
                faults.nodes.is_empty() != faults.wires.is_empty(),
                "{error:?} in\n{text}"
            );
            for &node in faults.nodes.keys() {
                let of = &graph.nodes[node];
                let holds = of.range.start <= error.range.start && error.range.end <= of.range.end;
                let is_its_name = of.named_at.contains(&error.range);
                assert!(holds || is_its_name, "{error:?} at {of:?} in\n{text}");
                at_a_node += 1;
            }
            for &wire in faults.wires.keys() {
                let (End::Input(node, _) | End::Output(node)) = graph.wires[wire].to;
                let of = &graph.nodes[node];
                let inputs = of
                    .inputs
                    .iter()
                    .flat_map(|input| [&input.range, &input.last]);
                let holds = inputs.chain(&of.result).any(|range| *range == error.range);
                let is_named = graph
                    .nodes
                    .iter()
                    .any(|of| of.named_at.contains(&error.range));
                assert!(holds || is_named, "{error:?} at {of:?} in\n{text}");
                at_a_wire += 1;
            }
        }
    }
    assert!(
        at_a_wire > 100 && at_a_node > 100,
        "{at_a_wire} {at_a_node}"
    );
}

/// Where names need one another in the same tick, the wires between them are wrong and no others (CYCLE-01).
#[test]
fn a_circle_is_wrong_at_its_wires() {
    let text = "(let [a (+ b 1)
      b (* a 2)
      c (+ a b)]
  c)";
    let graph = of_text(text).expect("a text");
    let errors = wrong(&Program::new(text));
    let faults = graph.faults(&errors);
    let [a, b] = ["a", "b"].map(|name| named(&graph, name));
    let between = |wire: &usize| {
        let ends = [graph.wires[*wire].from, graph.wires[*wire].to];
        ends.iter()
            .all(|(End::Input(node, _) | End::Output(node))| [a, b].contains(node))
    };
    let circle: Vec<usize> = (0..graph.wires.len()).filter(between).collect();
    assert_eq!(circle.len(), 2);
    assert!(faults.wires.keys().eq(&circle), "{faults:?} {errors:?}");
    assert!(faults.nodes.is_empty(), "{faults:?}");
}

/// A node that has been put somewhere lies there also once it gets another name. That is as long as the one before, so
/// that no other node needs more room.
#[test]
fn another_name_leaves_a_node_where_it_was_put() {
    let mut chance = Chance(41);
    let mut renamed = 0;
    for _ in 0..TEXTS / 2 {
        let text = &program(&mut chance);
        let graph = &of_text(text).unwrap();
        let has_a_name = |&node: &usize| !graph.nodes[node].named_at.is_empty();
        let nodes: Vec<usize> = (0..graph.nodes.len()).filter(has_a_name).collect();
        if nodes.is_empty() {
            continue;
        }
        let node = nodes[chance.below(nodes.len())];
        let by = Point { x: 130.0, y: 90.0 };
        let (places, _) = put(graph, &Places::default(), node, by);
        let layout = Opened::of(graph, &places);
        let name = Field::Name(graph.nodes[node].named_at[0].clone());
        let Ok((change, _)) = name.types(text, "z") else {
            continue;
        };
        let new = of_text(&change.text).expect("a text");
        let same = same(graph, &new, &change);
        let now = same.iter().position(|&old| old == Some(node));
        let now =
            now.unwrap_or_else(|| panic!("no {:?} in\n{text}\n{}", graph.nodes[node], change.text));
        assert!(new.nodes[now].names.iter().any(|name| name == "z"));
        let after = Opened::of(&new, &places.follow((graph, &layout), &new, &same, &[]));
        let in_its_region = |graph: &Graph, layout: &Opened, node: usize| {
            let (at, ground) = (layout.seen.boxes[node], layout.ground(graph, node));
            [at.x - ground.x, at.y - ground.y]
        };
        let was = in_its_region(graph, &layout, node);
        let is = in_its_region(&new, &after, now);
        let stays = is_as_far(was, is);
        assert!(stays, "{was:?} {is:?} in\n{text}\n{}", change.text);
        renamed += 1;
    }
    assert!(renamed > 80, "{renamed}");
}
