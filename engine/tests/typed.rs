//! What one types into a node of the graph (`fugator::graph::Field`), over the programs of the specification.

use fugator::edit::{Refusal, Splice};
use fugator::graph::{Entry, Field, Graph, Input, Kind, Layout, Point, of_text};
use fugator::read::in_a_line;
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// All that one can type anew in the graph of a text, each of which stands where one has pointed.
fn fields(text: &str, graph: &Graph) -> Vec<Field> {
    let layout = Layout::of(graph);
    let mut fields: Vec<Field> = Vec::new();
    for of in &layout.boxes {
        // The places in the box, two letters apart.
        let steps = |from: f64, length: f64, by: f64| {
            let count = (length / by) as usize;
            (0..=count).map(move |k| from + k as f64 * by)
        };
        for y in steps(of.y + 1.0, of.height.min(90.0), 6.0) {
            for x in steps(of.x + 1.0, of.width, 14.0) {
                let at = Point { x, y };
                let Some(field) = graph.field_at(&layout, text, at) else {
                    continue;
                };
                let room = graph.room_of(&layout, &field);
                let room = room.unwrap_or_else(|| panic!("no room for {field:?} in\n{text}"));
                // Over a value stands what the input is called, and below it the edge of the node.
                let is_there = room.y - 16.0 <= y && y <= room.y + room.height + 5.0;
                assert!(is_there, "{field:?} at {y} and in {room:?}\n{text}");
                if !fields.contains(&field) {
                    fields.push(field);
                }
            }
        }
    }
    fields
}

/// What one can type anew is what one sees: not more of the text that stands around it, and nothing where that cannot be.
#[test]
fn one_types_over_what_one_sees() {
    for (text, seen) in [
        (
            "(let [a (let [b (sin 1.0)] 0.5)] (+ a _))",
            &["0.5", "1.0", "_", "a", "b"][..],
        ),
        (
            "(defisland f :tick 120 :out [(o Float)] (do (send 1 -> o) 0.5))",
            &["0.5", "1", "f"],
        ),
        // Of the `let` that lacks its body nothing is seen but that it is open.
        ("(sin (let [b 1]))", &["1", "b"]),
        ("(let [[a b] (f 1)] (+ a b))", &["1", "a", "b"]),
        ("(let [a (sin 0.5)] a)\n;; ===\n(let [a (sin 0.7)] a)", &[]),
        // Between the first and the last expression of `main` stands the definition.
        (
            "(cos 0.1)\n(defop f [(x Float)] -> Float x)\n(f 1.0)",
            &["0.1", "1.0", "f"],
        ),
    ] {
        let graph = of_text(text).unwrap();
        let found = fields(text, &graph);
        let mut words: Vec<&str> = found.iter().map(|of| &text[of.range().clone()]).collect();
        words.sort_unstable();
        assert_eq!(words, seen, "{text}");
        for field in &found {
            let node = &graph.nodes[graph.node_of(field).unwrap()];
            assert!(node.kind != Kind::Main, "{field:?} in\n{text}");
        }
    }
}

/// What one says beside a value has no room in a field, so it is not lost in it.
#[test]
fn a_comment_is_no_value() {
    let text = "(sin 0.5)";
    let field = Field::Value(5..8);
    let why = field
        .types(text, "0.7 ; half")
        .map(|(change, _)| change.text);
    assert_eq!(why, Err(Refusal::Text("0.7 ; half".to_string())));
    let (change, _) = field.types(text, "\"; so\"").unwrap();
    assert_eq!(change.text, "(sin \"; so\")");
}

/// Wherever a node lets one type something, the field for it stands there, and what one types goes to that place of the text.
/// Where one types what stands there already, nothing changes.
#[test]
fn a_field_stands_where_its_text_does() {
    let mut found = [0; 3];
    for (_, text) in programs().iter().filter(|(k, _)| k % 12 == 0) {
        let Ok(graph) = of_text(text) else { continue };
        for field in fields(text, &graph) {
            let node = &graph.nodes[graph.node_of(&field).expect("it stands at one")];
            let range = field.range().clone();
            let written = &text[range.clone()];
            // One sees there what one types over.
            let seen = in_a_line(written);
            let is_seen = match &field {
                Field::Value(_) => {
                    let is_it = |of: &Input| match of.of {
                        Entry::Hole => seen == "_",
                        _ => in_a_line(&of.written) == seen,
                    };
                    in_a_line(&node.title) == seen || node.inputs.iter().any(is_it)
                }
                Field::Name(_) => node.names.contains(&seen),
                Field::Everywhere(_) => {
                    let mut lines = [&node.title].into_iter().chain(&node.lines);
                    lines.any(|line| line.split([' ', '(', ')']).any(|word| word == seen))
                }
            };
            assert!(is_seen, "{seen} is not in {node:?}\n{text}");
            let (same, _) = field.types(text, written).unwrap();
            assert!(same.text == *text && same.splices.is_empty());
            let call = node.last.start;
            let is_a_head = text[call..].starts_with('(') && call + 1 == range.start;
            // In a program with an error nobody can say whether that of a definition means the same.
            let (kind, typed, is_needed) = match field {
                // At the head of a call one can type a word and no more.
                Field::Value(_) if is_a_head => (0, "getippt", true),
                Field::Value(_) => (0, "(getippt 7)", true),
                Field::Name(_) => (1, "getippt", true),
                Field::Everywhere(_) => (2, "getippt", false),
            };
            let typed = match written.starts_with(char::is_uppercase) {
                true => "Getippt",
                false => typed,
            };
            let change = match field.types(text, typed) {
                Ok((change, _)) => change,
                Err(_) if !is_needed => continue,
                Err(why) => panic!("{written} is refused in\n{text}\n{why}"),
            };
            let is_it = |of: &&Splice| of.range == range && of.text == typed;
            let count = change.splices.iter().filter(is_it).count();
            assert!(count == 1, "{range:?} in\n{text}\n{change:?}");
            // Nothing else changes, but for the other places at which a name stands, and the room behind it.
            let is_same = |of: &Splice| {
                let was = &text[of.range.clone()];
                of.text == typed && was == written || (of.text.clone() + was).trim().is_empty()
            };
            let all = change.splices.len() == 1 || kind > 0 && change.splices.iter().all(is_same);
            assert!(all, "{range:?} in\n{text}\n{change:?}");
            found[kind] += 1;
        }
    }
    assert!(found.iter().all(|&count| count > 30), "{found:?}");
}
