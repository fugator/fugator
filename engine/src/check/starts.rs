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
    /// the model says otherwise: of two islands with one name it reads the first alone.
    fn written_starts(&self) -> Result<Vec<(usize, bool)>, &'static str> {
        let (scoped, outside) = (self.scoped, &self.scoped.outside);
        let without = scoped.without_a_guard(self.tree, |_| true)?;
        let has_a_second = (0..outside.islands.len()).any(|k| outside.is_a_second_one(k));
        let in_the_model = match has_a_second {
            true => scoped.without_a_guard(self.tree, |k| !outside.is_a_second_one(k))?,
            false => without.clone(),
        };
        let is_guarded = |without: &Option<Vec<bool>>, node: usize| {
            without.as_ref().is_none_or(|without| !without[node])
        };
        let cells = scoped.roles.iter().enumerate();
        let cells = cells.filter_map(|(node, role)| match role {
            Role::Prev { start, .. } => {
                let is_guarded = [&without, &in_the_model].map(|of| is_guarded(of, node));
                let is_one = is_guarded.contains(&true);
                start
                    .filter(|_| is_one)
                    .map(|start| (start, is_guarded[0] != is_guarded[1]))
            }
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
