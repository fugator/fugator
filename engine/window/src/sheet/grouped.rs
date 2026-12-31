//! Nodes that one puts into a definition of their own in the graph, and a call that one writes out again.

use fugator::edit::Beside;
use fugator::graph::Field;
use fugator::{Program, Size};

use super::typed::Typing;
use super::{Drawn, Sheet, on_the_sheet};

impl Drawn {
    fn program(&self, size: Option<Size>) -> Program<'_> {
        Program {
            text: self.project.written(),
            size: size.unwrap_or(Size::Unknown),
        }
    }
}

impl Sheet {
    /// Whether what is chosen can become a definition: it stands in a region, and not on the sheet.
    pub(super) fn can_group(&self) -> bool {
        let (Some(nodes), Some(Ok(drawn))) = (self.goes(), &self.drawn) else {
            return false;
        };
        let nodes = nodes.iter();
        nodes
            .map(|&node| &drawn.graph.nodes[node])
            .all(|of| of.parent.is_some())
    }

    /// The node that is chosen alone, if it calls a definition of the program.
    pub(super) fn called(&self) -> Option<usize> {
        let (&[node], Some(Ok(drawn))) = (self.goes()?, &self.drawn) else {
            return None;
        };
        drawn.graph.calls_a_definition(node).then_some(node)
    }

    /// Puts the nodes that are chosen into a definition. The call lies where the last of them lay, and one types a
    /// name for it at once.
    pub(super) fn groups(&mut self) {
        let (Some(nodes), Some(Ok(drawn))) = (self.goes(), &self.drawn) else {
            return;
        };
        let place = |&node: &usize| on_the_sheet(&drawn.layout.seen.boxes[node]);
        // Below what goes in and above what it goes to lies the last of them.
        let places = nodes.iter().map(place);
        let at = places.max_by(|a, b| a.max.y.total_cmp(&b.max.y));
        let region = nodes.first().and_then(|&of| drawn.graph.nodes[of].parent);
        // What lies beside them stays where one sees it. One without a name can get one now, and is another one by that.
        let far = |node: &usize| {
            let is_named = !drawn.graph.nodes[*node].named_at.is_empty();
            let far = at.map_or(0.0, |at| place(node).distance_sq_to_pos(at.center()));
            if is_named { far } else { f32::MAX }
        };
        let others = region.map_or(&[][..], |of| &drawn.graph.nodes[of].inner);
        let others = others.iter().copied().filter(|of| !nodes.contains(of));
        let stays = others.min_by(|a, b| far(a).total_cmp(&far(b)));
        let stays = stays.or_else(|| self.beside(drawn, nodes));
        let puts = region.zip(at);
        let puts = puts.map(|(region, at)| (region, vec![(0, at.center_top())]));
        let grouped = drawn.graph.group(&drawn.program(self.size), nodes);
        // What was refused before is another matter.
        self.refused = None;
        match grouped {
            Ok(of) => {
                let typing = Typing::of(&of.change.text, Field::Everywhere(of.name));
                self.changes_with(Ok(of.change), stays, puts, None);
                if self.refused.is_none() {
                    self.typing = Some(typing);
                }
                self.says_beside("group", &of.beside);
            }
            Err(refusal) => self.changes(Err(refusal), None),
        }
    }

    /// Writes what the definition does in the place of the call that is chosen.
    pub(super) fn dissolves(&mut self) {
        let (Some(node), Some(Ok(drawn))) = (self.called(), &self.drawn) else {
            return;
        };
        let change = drawn.graph.dissolve(&drawn.program(self.size), node);
        let stays = self.beside(drawn, &[node]);
        self.refused = None;
        match change {
            Ok((change, beside)) => {
                self.changes(Ok(change), stays);
                self.says_beside("dissolve", &beside);
            }
            Err(refusal) => self.changes(Err(refusal), None),
        }
    }

    /// The line below the graph says what else changes by what one has done.
    pub(super) fn says_beside(&mut self, what: &str, beside: &[Beside]) {
        if beside.is_empty() || self.refused.is_some() {
            return;
        }
        let beside: Vec<String> = beside.iter().map(Beside::to_string).collect();
        self.refused = Some(format!("{what}: {}", beside.join("; ")));
        (self.chosen, self.part) = (None, None);
    }
}
