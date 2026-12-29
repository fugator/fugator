//! What one types into a node of the graph (`fugator::graph::Field`), over the programs of the specification.

use fugator::edit::Splice;
use fugator::graph::{Field, Layout, Point, of_text};
use specs::programs;

#[path = "shared/specs.rs"]
mod specs;

/// Wherever a node lets one type something, the field for it stands there, and what one types goes to that place of the text.
/// Where one types what stands there already, nothing changes.
#[test]
fn a_field_stands_where_its_text_does() {
    let mut found = [0; 3];
    for text in programs().iter().step_by(12) {
        let Ok(graph) = of_text(text) else { continue };
        let layout = Layout::of(&graph);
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
        for field in fields {
            assert!(graph.node_of(&field).is_some());
            let range = field.range().clone();
            let written = &text[range.clone()];
            let (same, _) = field.types(text, written).unwrap();
            assert!(same.text == *text && same.splices.is_empty());
            // A name of a program with an error can have none that means the same.
            let (kind, typed, is_needed) = match field {
                Field::Value(_) => (0, "(getippt 7)", true),
                Field::Name(_) => (1, "getippt", false),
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
            let is_it = |of: &Splice| of.range == range && of.text == typed;
            let is_there = change.splices.iter().any(is_it);
            assert!(is_there, "{range:?} in\n{text}\n{change:?}");
            found[kind] += 1;
        }
    }
    assert!(found.iter().all(|&count| count > 30), "{found:?}");
}
