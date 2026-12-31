//! Relations between a graph, its layout and a hand that points at it: on which ground a point lies, where a new node
//! goes to which a wire leads there, and what becomes of a place whose node is called something else. What a graph looks
//! like is not stated here: it is held against its own layout, or against what it was before.

use fugator::edit::{Gesture, change};
use fugator::graph::offers::Spot;
use fugator::graph::{End, Graph, Layout, Opened, Places, Point, of_text, same};
use fugator::read::read;

/// Regions beside one another, and regions in regions.
const TEXTS: [&str; 3] = [
    "(defop r [(x Float)] -> Float (let [t (+ x 1.0) u (* t t)] (- u t)))\n\
     (let [a (r 1.0) b (r a)] (output main (fill (rel 1.0) (+ a b))))",
    "(let [bild (generate (rel 1.0) (fn [p] (let [h (* p.uv.x 2.0) k (fn [q] (+ q h))] (k (k h)))))\n\
      n (for-each [x (list 1 2 3)] (let [y (* x x)] (for-each [z (list 1 2)] (+ y z))))]\n\
      (output main bild))",
    "(let [f (fn [x] (let [g (fn [y] (let [h (fn [z] (+ x (* y z)))] (h (h y))))] (g (g x))))] (f 2))",
];

fn graph(text: &str) -> (Graph, Layout) {
    let graph = of_text(text).expect("a text");
    let layout = Layout::of(&graph);
    (graph, layout)
}

/// The region in which a node lies, the one around that, and so on.
fn around(graph: &Graph, node: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(graph.nodes[node].parent, |&of| graph.nodes[of].parent)
}

/// Points everywhere on the sheet, also beside all nodes.
fn points(layout: &Layout) -> Vec<Point> {
    let step = |k: usize, of: f64| (k as f64 + 0.5) * of / 80.0;
    let rows = (0..80).map(|k| step(k, layout.height));
    let points = rows.flat_map(|y| (0..80).map(move |k| (step(k, layout.width), y)));
    points.map(|(x, y)| Point { x, y }).collect()
}

/// The ground of a region is what one sees of it below its words, beside all that lies in it.
#[test]
fn a_ground_belongs_to_the_innermost_region() {
    for text in TEXTS {
        let (graph, layout) = graph(text);
        let mut met = vec![0; graph.nodes.len()];
        for at in points(&layout) {
            let holds = |&node: &usize| {
                let of = layout.boxes[node];
                let is_beside = at.x < of.x || at.x > of.x + of.width;
                !(is_beside || at.y < of.y || at.y > of.y + of.height)
            };
            let there: Vec<usize> = (0..graph.nodes.len()).filter(holds).collect();
            // All the others that hold the point lie around this one.
            let innermost = there
                .iter()
                .max_by_key(|&&node| around(&graph, node).count());
            let ground = innermost.copied().filter(|&node| {
                let head = layout.head(&graph, node);
                graph.nodes[node].region && at.y > head.y + head.height
            });
            assert_eq!(graph.ground_at(&layout, at), ground, "{at:?} in\n{text}");
            if let Some(node) = ground {
                met[node] += 1;
            }
        }
        let regions = (0..met.len()).filter(|&node| graph.nodes[node].region);
        let regions: Vec<usize> = regions.collect();
        assert!(regions.len() > 1 && regions.iter().all(|&node| met[node] > 0));
    }
}

/// A new node comes behind what begins where it is to stand, and else before what the wire goes into: the inputs of a
/// region begin wires inside, also in the regions in there, and its output one outside.
#[test]
fn a_new_node_stands_where_its_wire_can_begin() {
    for text in TEXTS {
        let (graph, layout) = graph(text);
        let (mut inside, mut outside, mut deeper) = (0, 0, 0);
        for at in points(&layout) {
            let ground = graph.ground_at(&layout, at);
            for (node, of) in graph.nodes.iter().enumerate() {
                let output = End::Output(node);
                let input = (0..of.inputs.len()).map(|k| End::Input(node, k));
                for end in input.chain([output]) {
                    let Some(ground) = ground else {
                        assert_eq!(graph.spot_for(&layout, end, at), None);
                        continue;
                    };
                    let is_deeper = around(&graph, ground).any(|of| of == node);
                    let is_inside = of.region && (ground == node || is_deeper);
                    let said = graph.spot_for(&layout, end, at).expect("a ground");
                    // At a pin of a region through which nothing goes in, no wire may begin at all.
                    let is_known = |&wire: &fugator::graph::Wire| wire.from == end;
                    let begins = match end == output {
                        true => !is_inside,
                        false => is_inside && said == Spot::Behind(end, ground),
                    };
                    if is_inside && end != output && graph.wires.iter().any(is_known) {
                        assert!(begins, "{end:?} at {at:?} in\n{text}");
                    }
                    let spot = match begins {
                        true => Spot::Behind(end, ground),
                        false => Spot::Before(end),
                    };
                    assert_eq!(said, spot, "{end:?} at {at:?} in\n{text}");
                    inside += usize::from(begins && end != output);
                    deeper += usize::from(begins && end != output && is_deeper);
                    outside += usize::from(!begins);
                }
            }
        }
        assert!(inside > 0 && outside > 0, "{inside} {outside} in\n{text}");
        assert!(deeper > 0 || text == TEXTS[0], "none deeper in\n{text}");
    }
}

/// ADR-0158: a place belongs to a name. Once a node is called something else, nothing lies at its old name any more, and
/// called as before it has the places that there were.
#[test]
fn another_name_leaves_no_place_behind() {
    let text = "(let [ziel (f now) bild (g ziel)] (output main (k bild ziel)))";
    let (before, layout) = graph(text);
    let named = |graph: &Graph, name: &str| {
        let is_it = |of: &fugator::graph::Node| of.names.iter().any(|of| of == name);
        graph.nodes.iter().position(is_it).expect("a node")
    };
    let to = |graph: &Graph, places: &Places, [old, new]: [&str; 2], text: &str| {
        let node = &graph.nodes[named(graph, old)];
        let tree = read(text).expect("a text");
        let mut binder = tree.nodes().iter();
        let binder = binder.rposition(|of| of.range() == node.named_at[0]);
        let gesture = Gesture::Name {
            node: tree.place(binder.expect("a binder")),
            name: new.to_string(),
        };
        let change = change(text, &gesture).expect("a name");
        let now = of_text(&change.text).expect("a text");
        let same = same(graph, &now, &change);
        let seen = Opened::of(graph, places);
        let places = places.follow((graph, &seen), &now, &same, &[]);
        (now, places, change.text)
    };
    for name in ["ziel", "bild"] {
        let node = named(&before, name);
        let by = Point { x: 130.0, y: 90.0 };
        let shown = layout.moved(&before, node, by);
        let places = Places::default().moved(&before, &shown, node);
        let places = places.after(&before, &Layout::with(&before, &places));
        let (now, other, changed) = to(&before, &places, [name, "foto"], text);
        let says = |of: &Places, name: &str| of.text().contains(&format!("\"{name}\":"));
        assert!(says(&places, name) && !says(&places, "foto"));
        assert!(says(&other, "foto") && !says(&other, name), "{other:?}");
        let (_, back, same) = to(&now, &other, ["foto", name], &changed);
        assert_eq!((back, &*same), (places, text));
    }
}
