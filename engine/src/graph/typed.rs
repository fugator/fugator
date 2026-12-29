//! What one types into a node at the place where it stands: a value, or its name.

use std::ops::Range;

use super::face::{self, SMALL_LINE};
use super::hand::{module, written};
use super::layout::{Layout, Point, Rect};
use super::{End, Entry, Graph, Kind, Node};
use crate::block;
use crate::edit::{Beside, Change, Gesture, Input, Refusal, everywhere};
use crate::lexed::{Sort, pieces};
use crate::read::in_a_line;

/// A piece of the text that one types anew in the graph, by its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    /// A value at an input, a hole, or a node that is itself one of both.
    Value(Range<usize>),
    /// The name of a node.
    Name(Range<usize>),
    /// That of a definition, an island or a declaration, which every module of the program can read, where it is said or at
    /// the head of a call.
    Everywhere(Range<usize>),
}

impl Field {
    /// Where in the text it stands.
    pub fn range(&self) -> &Range<usize> {
        let (Field::Value(range) | Field::Name(range) | Field::Everywhere(range)) = self;
        range
    }

    /// Writes there what someone has typed, and says what changes beside that. An empty value is a hole.
    pub fn types(&self, text: &str, typed: &str) -> Result<(Change, Vec<Beside>), Refusal> {
        let typed = typed.trim().to_string();
        if typed == text[self.range().clone()] {
            return Ok((Change::none(text), Vec::new()));
        }
        let change = match self {
            // What one says beside a value has no room there.
            Field::Value(_) if holds_a_comment(&typed) => Err(Refusal::Text(typed)),
            Field::Value(range) => written(text, range, |module| {
                let input = Input::At(module.place(range)?);
                let text = match &typed[..] {
                    "" => "_".to_string(),
                    _ => typed,
                };
                Ok(Gesture::Set { input, text })
            }),
            Field::Name(range) => written(text, range, |module| {
                let node = module.place(range)?;
                Ok(Gesture::Name { node, name: typed })
            }),
            Field::Everywhere(range) => {
                let renamed = everywhere(text, range.start, &typed)?;
                let change = Change::replacing(text, renamed.splices);
                return Ok((change, renamed.beside));
            }
        };
        Ok((change?, Vec::new()))
    }
}

fn holds_a_comment(text: &str) -> bool {
    let pieces = pieces(text);
    pieces.iter().any(|(_, sort)| *sort == Sort::Comment)
}

impl Graph {
    /// What of a node one can type at a point of the sheet.
    pub fn field_at(&self, layout: &Layout, text: &str, at: Point) -> Option<Field> {
        let field = self.piece_at(layout, text, at)?;
        let is_one = match &field {
            // Some words at an input stand for nothing that has a value, such as the port in `(port s n)`.
            Field::Value(range) => {
                let another = if &text[range.clone()] == "0" {
                    "1"
                } else {
                    "0"
                };
                field.types(text, another).is_ok()
            }
            // A vector that takes a pair apart has no name of its own.
            Field::Name(range) => {
                let another = match text[range.clone()].starts_with(char::is_uppercase) {
                    true => "Another",
                    false => "another",
                };
                let names = (1..).map(|k| format!("{another}{k}"));
                let mut names = names.filter(|of| !text.contains(of));
                let another = names.next().expect("numbers do not end");
                field.types(text, &another).is_ok()
            }
            Field::Everywhere(_) => matches!(block::versions(text), Ok(None)),
        };
        is_one.then_some(field)
    }

    /// The piece of the text that stands at a point of the sheet, if it is the kind of thing that one types.
    fn piece_at(&self, layout: &Layout, text: &str, at: Point) -> Option<Field> {
        // What lies in a region stands behind it in the list, and of a region only its words count.
        let is_there = |&node: &usize| layout.head(self, node).holds(at);
        let node = (0..self.nodes.len()).rev().find(is_there)?;
        let of = &self.nodes[node];
        let holds = |k: &usize| layout.slot(node, *k).is_some_and(|slot| slot.holds(at));
        // One types over what one sees there, and not over more, such as a chain of which only the last stage counts.
        let is_seen =
            |range: &Range<usize>, seen: &str| in_a_line(&text[range.clone()]) == in_a_line(seen);
        if let Some(k) = (0..of.inputs.len()).find(holds) {
            let input = &of.inputs[k];
            let seen = match input.of {
                Entry::Hole => "_",
                _ => &input.written,
            };
            let value = self.value(node, k).filter(|range| is_seen(range, seen));
            return value.map(Field::Value);
        }
        if let Some(row) = layout.names(node).filter(|row| row.holds(at)) {
            // Several names of one value stand one behind the other.
            let ends = of.names.iter().scan(row.x, |x, name| {
                *x += face::small(name) + face::small(", ");
                Some(*x)
            });
            let k = ends.take(of.names.len() - 1).filter(|x| *x < at.x).count();
            // What a keyword gives is called by that.
            let is_a_name = |of: &&Range<usize>| !text[(*of).clone()].starts_with(':');
            let name = of.named_at.get(k).filter(is_a_name);
            return name.cloned().map(Field::Name);
        }
        if !layout.first_line(self, node).holds(at) {
            return None;
        }
        if of.kind == Kind::Value {
            let value = self.itself(node);
            let value = value.filter(|range| is_seen(range, &of.title));
            return value.map(Field::Value);
        }
        let is_on_the_sheet = of.parent.is_none() && !of.range.is_empty();
        let name = || module(text, &of.range).ok()?.declared(&of.range);
        is_on_the_sheet.then(name)?.map(Field::Everywhere)
    }

    /// The bytes of what stands in the text at an input, or of the hole there; none where a wire comes in, or where nothing
    /// could be written.
    fn value(&self, node: usize, k: usize) -> Option<Range<usize>> {
        let is_one = matches!(self.nodes[node].inputs[k].of, Entry::Value | Entry::Hole);
        is_one.then(|| self.goal(End::Input(node, k)))?
    }

    /// The same for a node that is itself a value; none where it only passes on what comes in.
    fn itself(&self, node: usize) -> Option<Range<usize>> {
        let of = &self.nodes[node];
        let is_one = of.kind == Kind::Value && !of.title.is_empty();
        is_one.then(|| of.last.clone())
    }

    /// The node at which a field stands; none where the graph has no such.
    pub fn node_of(&self, field: &Field) -> Option<usize> {
        self.held_by(field).map(|(node, _)| node)
    }

    /// The room on the sheet in which a field stands; none where the graph has no such.
    pub fn room_of(&self, layout: &Layout, field: &Field) -> Option<Rect> {
        let (node, input) = self.held_by(field)?;
        match (field, input) {
            (_, Some(k)) => layout.room(self, node, k),
            (Field::Name(_), None) => layout.names(node),
            _ => Some(layout.first_line(self, node)),
        }
    }

    /// The node at which a field stands, and at which of its inputs, where it stands at one.
    fn held_by(&self, field: &Field) -> Option<(usize, Option<usize>)> {
        let range = field.range();
        let mut nodes = self.nodes.iter().enumerate();
        match field {
            // What lies in a region stands behind it in the list.
            Field::Value(_) => nodes.rev().find_map(|(node, of)| {
                let is_it = |k: &usize| self.value(node, *k).as_ref() == Some(range);
                let slot = (0..of.inputs.len()).find(is_it);
                let is_itself = self.itself(node).as_ref() == Some(range);
                (slot.is_some() || is_itself).then_some((node, slot))
            }),
            Field::Name(_) => {
                let is_it = |(_, of): &(usize, &Node)| of.named_at.contains(range);
                nodes.find(is_it).map(|(node, _)| (node, None))
            }
            Field::Everywhere(_) => {
                // At the head of a call it stands there, and else at what it names.
                let is_called =
                    |of: &Node| of.parent.is_some() && of.range.start + 1 == range.start;
                if let Some(node) = self.nodes.iter().position(is_called) {
                    return Some((node, None));
                }
                let holds = |(_, of): &(usize, &Node)| {
                    let own = &of.range;
                    // What stands in `main` can have definitions between it.
                    let is_one = of.parent.is_none() && of.kind != Kind::Main;
                    is_one && own.start <= range.start && range.end <= own.end
                };
                nodes.find(holds).map(|(node, _)| (node, None))
            }
        }
    }
}

impl Layout {
    /// The row with the names of a node, from the first letter on.
    fn names(&self, node: usize) -> Option<Rect> {
        let row = self.faces[node].named?;
        let at = self.boxes[node];
        let (x, y) = (at.x + row.x, at.y + row.y);
        Some(Rect { x, y, ..row })
    }

    /// The upper line of a node.
    fn first_line(&self, graph: &Graph, node: usize) -> Rect {
        let head = self.head(graph, node);
        let height = head.height.min(face::FIRST);
        Rect { height, ..head }
    }

    /// The room of what stands at an input, without the word before it.
    fn room(&self, graph: &Graph, node: usize, k: usize) -> Option<Rect> {
        let slot = self.slot(node, k)?;
        let is_a_line = slot.height == SMALL_LINE;
        let name = graph.nodes[node].inputs[k].name.as_deref();
        let word = name.filter(|_| is_a_line);
        let before = word.map_or(0.0, |name| {
            face::EDGE + face::small(name) + face::small(" ")
        });
        // What stands in the head stands in its last line.
        let height = slot.height.min(face::LINE + 5.0);
        Some(Rect {
            x: slot.x + before,
            y: slot.bottom() - height,
            width: slot.width - before,
            height,
        })
    }
}
