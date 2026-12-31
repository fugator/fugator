//! What a hand does at the ends of the wires, as a change of the text that the graph was made from
//! (`edit`).
//!
//! A pin at the upper edge of a region is two ends at once: from outside a wire ends there, and inside
//! one begins. So one says only between which two pins a wire is drawn, and which of them it comes from
//! follows from where they lie: a value is seen in the region where it is computed and in those within
//! it, and nowhere else.

use std::ops::Range;

use super::{Carries, End, Entry, Graph, Kind, Wire};
use crate::edit::{Change, Gesture, Input, Own, Place, Refusal, change_at, declared, module_at};
use crate::meaning::Meanings;
use crate::read;

impl Graph {
    /// The two ends in the order in which a value goes through a wire between them; none where none can
    /// lie there. The input behind the last one of a node is the one that it gets where it takes more.
    pub fn wired(&self, a: End, b: End) -> Option<(End, End)> {
        let far = |(from, to): (End, End)| {
            let (source, goal) = (self.source(from)?, self.goal(to)?);
            // A hole that is a node is its own input.
            let is_itself =
                source == goal && matches!(to, End::Input(node, _) if from == End::Output(node));
            if is_itself {
                return None;
            }
            self.within(self.begins_in(from)?, self.ends_in(to)?)
        };
        let ways = [(a, b), (b, a)].into_iter().filter(|_| a != b);
        let ways = ways.filter_map(|way| Some((far(way)?, way)));
        ways.min_by_key(|(far, _)| *far).map(|(_, way)| way)
    }

    /// Whether a wire could begin or end at an end.
    pub fn takes_a_wire(&self, end: End) -> bool {
        self.begins(end) || self.goal(end).is_some()
    }

    /// Whether a new node can go into the wire that ends here: not where it leads through the edge of a region, which
    /// several can follow inside, nor into a `prev`, which takes only a name (LET-03), nor to the function that a call calls.
    pub fn takes_a_node(&self, to: End) -> bool {
        let is_before = |wire: &Wire| wire.to == to && wire.carries == Carries::Before;
        self.goal(to).is_some() && !self.wires.iter().any(is_before)
    }

    /// Whether a wire could begin at an end.
    pub(super) fn begins(&self, end: End) -> bool {
        self.source(end).is_some()
    }

    /// The input of a node at which a wire goes in that one lets go of over it: the first that is
    /// open, or one more where the node takes that.
    pub fn open_input(&self, node: usize) -> Option<End> {
        let of = &self.nodes[node];
        let open = of.inputs.iter().position(|input| input.of == Entry::Hole);
        let input = open.or(of.takes_more.then_some(of.inputs.len()))?;
        Some(End::Input(node, input))
    }

    /// The wire that one takes off at an end.
    pub fn wire_into(&self, to: End) -> Option<usize> {
        self.goal(to)?;
        self.wires.iter().position(|wire| wire.to == to)
    }

    /// Draws a wire in the text that the graph was made from.
    pub fn connect(&self, text: &str, from: End, to: End) -> Result<Change, Refusal> {
        let at = self.source(from).ok_or(Refusal::Place)?;
        written(text, &at, |module| {
            let (from, to) = (module.place(&at)?, self.input(module, to)?);
            Ok(Gesture::Connect { from, to })
        })
    }

    /// Takes the wire off one end and draws it to another one.
    pub fn move_wire(&self, text: &str, at: End, to: End) -> Result<Change, Refusal> {
        let at = self.goal(at).ok_or(Refusal::Place)?;
        written(text, &at, |module| {
            let (at, to) = (module.place(&at)?, self.input(module, to)?);
            Ok(Gesture::Move { at, to })
        })
    }

    /// Takes the wire off an end, where a hole stays.
    pub fn disconnect(&self, text: &str, at: End) -> Result<Change, Refusal> {
        let at = self.goal(at).ok_or(Refusal::Place)?;
        written(text, &at, |module| {
            let at = module.place(&at)?;
            Ok(Gesture::Disconnect { at })
        })
    }

    /// The bytes of what gives the value that a wire from this end carries: a node, or the name that a
    /// region binds.
    pub(super) fn source(&self, mut end: End) -> Option<Range<usize>> {
        loop {
            let (node, k) = match end {
                End::Output(node) => {
                    let of = &self.nodes[node];
                    // What a branch gives its form gives, and what stands on the sheet gives nothing.
                    let is_one = of.gives && of.parent.is_some() && of.kind != Kind::Branch;
                    return is_one.then(|| of.range.clone());
                }
                End::Input(node, k) => (node, k),
            };
            let input = self.nodes[node].inputs.get(k)?;
            match input.of {
                Entry::Named => return input.binds.clone(),
                // What comes in through the edge has its beginning outside.
                Entry::Through => end = self.wires.iter().find(|wire| wire.to == end)?.from,
                Entry::Value | Entry::Wire | Entry::Hole => return None,
            }
        }
    }

    /// Where a wire to this end goes in.
    pub(super) fn goal(&self, end: End) -> Option<Range<usize>> {
        let (node, k) = match end {
            End::Output(node) => return self.nodes[node].result.clone(),
            End::Input(node, k) => (node, k),
        };
        let of = &self.nodes[node];
        let Some(input) = of.inputs.get(k) else {
            return (of.takes_more && k == of.inputs.len()).then(|| of.range.clone());
        };
        let is_one = match input.of {
            Entry::Value | Entry::Wire | Entry::Hole => !input.fixed,
            // A `for-each` takes a collection where it names an element; what a parameter is its calls say.
            Entry::Named => of.kind == Kind::Form && input.binds.as_ref() != Some(&input.range),
            Entry::Through => false,
        };
        is_one.then(|| input.last.clone())
    }

    /// The input at an end, as a gesture names it.
    pub(super) fn input(&self, module: &Module, to: End) -> Result<Input, Refusal> {
        let range = self.goal(to).ok_or(Refusal::Place)?;
        let (node, place) = (module.node(&range)?, module.place(&range)?);
        Ok(match to {
            End::Input(of, k) if k == self.nodes[of].inputs.len() => Input::Extra {
                node: place,
                number: module.tree.children(node).len(),
            },
            _ => Input::At(place),
        })
    }

    /// The region in which a value from this end is seen.
    fn begins_in(&self, end: End) -> Option<usize> {
        match end {
            End::Input(node, _) => Some(node),
            End::Output(node) => self.nodes[node].parent,
        }
    }

    /// The region in which a wire to this end lies.
    fn ends_in(&self, end: End) -> Option<usize> {
        match end {
            End::Input(node, _) => self.nodes[node].parent,
            End::Output(node) => Some(node),
        }
    }

    /// How many edges lie between a region and one within it; none where that is not within it.
    fn within(&self, region: usize, mut inner: usize) -> Option<usize> {
        let mut far = 0;
        while inner != region {
            inner = self.nodes[inner].parent?;
            far += 1;
        }
        Some(far)
    }
}

/// A gesture in the module in which these bytes of a text stand.
pub(super) fn written(
    text: &str,
    at: &Range<usize>,
    gesture: impl FnOnce(&Module) -> Result<Gesture, Refusal>,
) -> Result<Change, Refusal> {
    let gesture = gesture(&module(text, at)?)?;
    change_at(text, at.start, &gesture)
}

/// The module in which these bytes of a text stand.
pub(super) fn module<'t>(text: &'t str, at: &Range<usize>) -> Result<Module<'t>, Refusal> {
    let range = module_at(text, at.start)?;
    let tree = read::read(&text[range.clone()]).map_err(|_| Refusal::Unread)?;
    Ok(Module { range, tree })
}

/// The module of a text in which a gesture is made.
pub(super) struct Module<'t> {
    pub(super) range: Range<usize>,
    tree: read::Tree<'t>,
}

impl Module<'_> {
    /// The same for the gestures, of the text that it was read from.
    pub(super) fn own<'t>(&self, text: &'t str) -> Own<'t> {
        Own::of(text, self.range.clone())
    }

    /// The node of the tree that stands at these bytes of the text.
    fn node(&self, at: &Range<usize>) -> Result<usize, Refusal> {
        let by = self.range.start;
        let is_it = |of: &read::Node| {
            let own = of.range();
            own.start + by == at.start && own.end + by == at.end
        };
        let node = self.tree.nodes().iter().position(is_it);
        // Between two modules no wire lies.
        node.ok_or(Refusal::Place)
    }

    /// The bytes of the first expression that begins at this byte of the text.
    pub(super) fn expression_at(&self, at: usize) -> Option<Range<usize>> {
        let mut nodes = self.tree.nodes().iter().map(read::Node::range);
        let of = nodes.find(|of| of.start + self.range.start == at)?;
        Some(of.start + self.range.start..of.end + self.range.start)
    }

    /// Under which bytes the checker knows what an expression gives. It has a chain as the calls for which that stands, of
    /// which each begins where its stage does and has no words of its own, and a `cond`, `try` or `hold-when` in the same way.
    pub(super) fn computed_at(&self, at: &Range<usize>) -> Option<Range<usize>> {
        let mut node = self.node(at).ok()?;
        while let &[_, _, .., last] = self.tree.children(node)
            && self.tree.head(node) == Some("|>")
        {
            node = last;
        }
        let around = self.tree.around(node);
        let is_a_stage = around.is_some_and(|of| self.tree.head(of) == Some("|>"));
        let start = self.tree.nodes()[node].range().start + self.range.start;
        let is_written_out = self.tree.is_a_rewrite(node);
        Some(
            match is_written_out || is_a_stage && self.tree.number(node) > 1 {
                true => start..start,
                false => start..start + self.tree.nodes()[node].range().len(),
            },
        )
    }

    /// All expressions in the form on the top level in which these bytes stand.
    pub(super) fn expressions_around(&self, text: &str, at: &Range<usize>) -> Vec<Range<usize>> {
        let by = self.range.start;
        let tops = self.tree.tops();
        let nodes = self.tree.nodes();
        let of = tops.partition_point(|&top| nodes[top].range().start + by <= at.start);
        let Some(top) = of.checked_sub(1).map(|of| tops[of]) else {
            return Vec::new();
        };
        let meanings = Meanings::among(&self.tree, &self.own(text).brought);
        let is_one = |&node: &usize| meanings.is_an_expression(node);
        let all = (top..self.tree.end(top)).filter(is_one);
        let range = |node: usize| nodes[node].range();
        all.map(|node| range(node).start + by..range(node).end + by)
            .collect()
    }

    pub(super) fn place(&self, at: &Range<usize>) -> Result<Place, Refusal> {
        Ok(self.tree.place(self.node(at)?))
    }

    /// The bytes of the name that the form at these gives a definition, an island or a declaration.
    pub(super) fn declared(&self, form: &Range<usize>) -> Option<Range<usize>> {
        let top = self.node(form).ok()?;
        declared(&self.tree, top)?;
        let name = self.tree.nodes()[*self.tree.children(top).get(1)?].range();
        Some(name.start + self.range.start..name.end + self.range.start)
    }

    /// The number among the children of the node at the first bytes of the one in which that at the others stands. What a
    /// stage of a chain gets from the one before it counts as its first.
    pub(super) fn input_of(&self, node: &Range<usize>, input: &Range<usize>) -> Option<usize> {
        let (node, mut inner) = (self.node(node).ok()?, self.node(input).ok()?);
        while let Some(around) = self.tree.around(inner) {
            if around == node {
                return Some(self.tree.number(inner));
            }
            inner = around;
        }
        let chain = self.tree.around(node)?;
        (self.tree.head(chain) == Some("|>")).then_some(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MOD-11: what an operator that another module brings takes are expressions, also where the library has a form of its name
    /// that takes a word there.
    #[test]
    fn an_operator_of_another_module_takes_expressions() {
        let around = |name: &str| {
            let text = format!(
                "(use m)\n(let [a 1] ({name} a))\n;; ---\n(module m)\n(defop {name} [(x Int)] -> Int x)"
            );
            let call = "(use m)\n".len()..text.find("\n;;").unwrap();
            let around = module(&text, &call)
                .unwrap()
                .expressions_around(&text, &call);
            let words = around.into_iter().map(|of| text[of].replace(name, "NAME"));
            words.collect::<Vec<_>>()
        };
        assert_eq!(around("port"), around("other"));
    }
}
