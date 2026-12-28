//! A start value that the text gives as a number so large that it is infinite as a `Float` (FINITE-19).

use super::Checker;
use super::types::FLOAT;
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item};
use crate::scope::Role;

/// What makes a value of the values that stand in it, beside records and cases.
const BUILDERS: [&str; 14] = [
    "list", "vec2", "vec3", "rgb", "rgba", "Some", "Ok", "Err", "pair", "pose", "camera", "curve",
    "mesh", "anim",
];

impl Checker<'_, '_> {
    /// Reports each such number, once the types say which numbers are a `Float`.
    pub(super) fn endless_starts(&mut self) {
        let mut todo = match self.written_starts() {
            Ok(starts) => starts,
            Err(reason) => {
                self.unstated.get_or_insert(reason);
                return;
            }
        };
        while let Some((node, is_missed)) = todo.pop() {
            let each = |children: &[usize]| -> Vec<(usize, bool)> {
                children.iter().map(|&child| (child, is_missed)).collect()
            };
            match &self.tree.nodes()[node].item {
                Item::Leaf(text) if leaf::kind(text) == Kind::Number => {
                    let is_endless = text.parse::<f32>().is_ok_and(f32::is_infinite);
                    match is_endless && self.types.now(self.typ(node)) == FLOAT {
                        true if is_missed => {
                            self.unstated.get_or_insert(part::FAULT);
                        }
                        true => self.found_there("E-ZUSTAND-03", self.line(node)),
                        false => {}
                    }
                }
                Item::Seq {
                    bracket: Bracket::Round,
                    children,
                } => {
                    if self.builds_a_value(node) {
                        todo.extend(each(&children[1..]));
                    }
                }
                Item::Seq { children, .. } => todo.extend(each(children)),
                Item::Leaf(_) => {}
            }
        }
    }

    fn builds_a_value(&self, node: usize) -> bool {
        let scoped = self.scoped;
        let is_named = match scoped.roles[node] {
            Role::Record { .. } | Role::Case { .. } => true,
            Role::Hole { .. } => {
                scoped.is_named_like_a_record(self.tree, node)
                    || scoped.is_named_like_a_case(self.tree, node)
            }
            _ => false,
        };
        let head = scoped.form_at(self.tree, node);
        is_named || head.is_some_and(|head| BUILDERS.contains(&head))
    }

    /// The start values of what refuses a number that is not finite: of each `prev` and `readback` but for those that
    /// only islands with `:nan-guard false` compute (ISLAND-43), and what counts like one (FINITE-18). Each with whether
    /// the model misses that: of two islands with one name it reads the head of the first alone.
    fn written_starts(&self) -> Result<Vec<(usize, bool)>, &'static str> {
        let (scoped, outside) = (self.scoped, &self.scoped.outside);
        let without = scoped.without_a_guard(self.tree)?;
        let is_guarded = |node: usize| without.as_ref().is_none_or(|without| !without[node]);
        let mut islands = outside.islands.iter().enumerate();
        let is_misread =
            islands.any(|(k, of)| of.takes_everything(self.tree) && outside.is_a_second_one(k));
        // Not so what stands in an island whose head the model reads.
        let is_in = |body: &[usize], node: usize| {
            let mut body = body.iter();
            body.any(|&of| (of..scoped.ends[of]).contains(&node))
        };
        let is_misread = |node: usize| {
            let mut islands = outside.islands.iter().enumerate();
            is_misread
                && !islands.any(|(k, of)| !outside.is_a_second_one(k) && is_in(&of.body, node))
        };
        let cells = scoped.roles.iter().enumerate();
        let cells = cells.filter_map(|(node, role)| match role {
            Role::Prev { start, .. } => match is_guarded(node) {
                true => start.map(|start| (start, false)),
                false => start
                    .map(|start| (start, true))
                    .filter(|_| is_misread(node)),
            },
            _ => None,
        });
        let readers = outside.reads.iter().filter(|read| !read.is_input);
        let entries = outside.islands.iter().enumerate();
        let entries = entries.flat_map(|(k, island)| {
            let is_missed = outside.is_a_second_one(k);
            island.inits().map(move |init| (init, is_missed))
        });
        let controls = outside.sources.controls.iter();
        let stored = outside.stored.all.iter();
        let starts = controls.filter_map(|control| control.default);
        let starts = starts.chain(stored.filter_map(|stored| stored.start));
        let starts = cells
            .chain(
                readers
                    .filter_map(|read| read.init)
                    .map(|init| (init, false)),
            )
            .chain(entries)
            .chain(starts.map(|start| (start, false)));
        Ok(starts.collect())
    }
}
