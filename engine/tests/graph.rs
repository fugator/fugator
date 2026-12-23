//! Relations between a text and its graph, and between a graph and its places. What a graph looks like is
//! nowhere stated here: each test holds the graph against the text it was made from, against that of
//! another text that says the same, or against its own layout.

use std::ops::Range;
use std::path::PathBuf;
use std::process::{Command, Output};

use fugator::graph::{Carries, End, Entry, Graph, Kind, Layout, Rect, json, of_text, page, svg};
use fugator::json::Json;

/// How far two places may lie from one another that are the same: they are sums of `f64`.
const NEAR: f64 = 0.001;

/// How many texts the tests are held against; most of them can be read.
const TEXTS: usize = 400;

struct Chance(u64);

impl Chance {
    fn of<'s>(&mut self, list: &[&'s str]) -> &'s str {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        list[(self.0 >> 33) as usize % list.len()]
    }
}

/// An expression over the names `a`, `b` and `c`, with every form that has a shape of its own in the graph:
/// `E` stands for an expression, `N` for a name.
fn expression(chance: &mut Chance, depth: usize) -> String {
    let leaves = [
        "a", "b", "c", "a.x", "b.x.y", "1.0", "true", ":k", "\"t<&\"", "_", "now", "Red", "f",
    ];
    let forms = [
        "(let [N E N E] E)",
        "(let [N E] E E)",
        "(do E E)",
        "(|> E (g E) (map (fn [N] E)) f)",
        "(for-each [N E] E)",
        "(for-each [N [E] N [E] :index i :key N] E)",
        "(match E ((Some N) E) ((None) 1) (_ E))",
        "(xfade E :time E ((Some N) E) (_ N))",
        "(prev N E)",
        "(prev E E)",
        "(readback N 0)",
        "(+ E E E)",
        "(if E E E)",
        "(if N 1 N)",
        "(every-when E E)",
        "(reset-when E E E)",
        "(own E :b E)",
        "(own E E)",
        "(N E)",
        "(fold E [E] (fn [N N] E))",
        "(R :x E :y E)",
        "(with E :x E)",
        "(control level)",
        "(port world out)",
        "(send E -> out)",
        "[E E]",
        "{x E}",
        "((fn [N] E) E)",
        "()",
        "(nothing)",
    ];
    let form = match depth {
        0 => chance.of(&leaves),
        _ => chance.of(&forms),
    };
    let mut out = String::new();
    for c in form.chars() {
        match c {
            'E' => {
                let depth = depth - usize::from(chance.of(&["0", "1", "1"]) == "1");
                out.push_str(&expression(chance, if depth > 4 { 0 } else { depth }));
            }
            // `None` and `Some` begin with the letter too, and stand for themselves.
            'N' if !form.contains("None")
                || out.ends_with(['(', ' ', '[']) && !out.ends_with("((") =>
            {
                out.push_str(chance.of(&["a", "b", "c"]));
            }
            c => out.push(c),
        }
    }
    out
}

/// A program with definitions around such expressions.
fn program(chance: &mut Chance) -> String {
    let mut part = |depth| expression(chance, depth);
    let (body, method, inside, main) = (part(2), part(2), part(2), part(3));
    format!(
        "(defrecord R (x Float) (y Float)) ; ä<\n\
         (defop own [(a Float) :b (b Float :default 1.0)] -> Float {body})\n\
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

/// Calls the function with every text that can be read, and gives how many those were.
fn with_each(mut hold: impl FnMut(&str, &Graph)) -> usize {
    let mut chance = Chance(11);
    let mut read = 0;
    for k in 0..TEXTS {
        let text = match k % 2 {
            0 => program(&mut chance),
            _ => broken(&mut chance),
        };
        if let Ok(graph) = of_text(&text) {
            hold(&text, &graph);
            read += 1;
        }
    }
    read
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
/// in a region stands there in the text too, but for the first stage of a chain (DEFOP-28).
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
            }
        }
        for wire in &graph.wires {
            let region = match wire.from {
                End::Input(node, _) => Some(node),
                End::Output(node) => graph.nodes[node].parent,
            };
            assert_eq!(region, graph.region_of(wire), "{wire:?} in\n{text}");
            assert!(region.is_some(), "no wire lies on the sheet: {text}");
        }
    });
}

/// LET-02, LET-03, FN-01, EACH-06, MATCH-01: where a name stands as an input, its wire comes from what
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
                if input.of != Entry::Wire || !is_a_leaf(leaf) || leaf == "now" {
                    continue;
                }
                let name = leaf.split('.').next().unwrap_or(leaf);
                names += 1;
                let has_it = match origin(graph, into(graph, End::Input(number, k))[0]) {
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

/// No node lies on another, each lies in its region, and each wire goes from its one end to its other
/// inside the region it lies in.
#[test]
fn everything_has_a_place_of_its_own() {
    with_each(|text, graph| {
        let layout = Layout::of(graph);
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
                    let are = apart(&at, &layout.boxes[b]);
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
    });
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

/// What the picture holds stands in marks that close, and the page holds the text, character for character.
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
    });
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
    format!(
        "({}{})",
        graph.nodes[node].title,
        inputs.collect::<String>()
    )
}

/// What a text without a region gives and sends.
fn said(text: &str) -> Vec<String> {
    let graph = of_text(text).expect("a text that can be read");
    let gives = into(&graph, End::Output(0));
    let nodes = graph.nodes.iter().enumerate();
    let effects = nodes.filter(|(_, node)| node.kind == Kind::Effect);
    let effects = effects.map(|(k, _)| End::Output(k));
    let ends: Vec<End> = gives.into_iter().chain(effects).collect();
    let mut said: Vec<String> = ends.iter().map(|&end| made_of(&graph, end)).collect();
    said.push(format!("{} nodes", graph.nodes.len()));
    said
}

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
fn folder() -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("graph");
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
    let folder = folder();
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
    let fails = |args: &[&str], said: &str| {
        let output = graph(args);
        let errors = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            !output.status.success() && errors.contains(said),
            "{errors}"
        );
    };
    fails(&[&at("b.fuga"), &at("b.html")], "line 2");
    fails(&[&at("a.fuga"), &at("a.txt")], "a.txt");
    fails(&[&at("a.fuga"), &at("a.fuga")], "a.fuga");
    fails(&[&at("none.fuga")], "none.fuga");
    fails(&[], "usage");
    assert!(!folder.join("b.html").exists() && !folder.join("a.txt").exists());
    let still = std::fs::read_to_string(at("a.fuga")).expect("the program");
    assert_eq!(still, text);
}
