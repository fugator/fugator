//! The types of what a program says for the desk of a show (`99-cues`), and the findings that hang on them.

use std::collections::HashSet;

use super::types::{ANY, FLOAT, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::desk::{Cue, Does, Source, What};
use crate::device::Shows;
use crate::port::Owner;
use crate::scope::Role;

impl Checker<'_, '_> {
    /// The expressions that the host computes, each with the type of its place.
    pub(super) fn walk_desk(&mut self) {
        let outside = &self.scoped.outside;
        let board = &outside.sources.board;
        let mut computed: Vec<usize> = board.computed().collect();
        computed.sort_unstable();
        self.walk_these(computed);
        for (control, value) in board.pairs() {
            // CUE-10. The readers of the Control say first which type it has.
            self.soon(Later::Stands {
                want: self.type_of_the_control_called(self.tree.leaf(control)),
                got: self.typ(value),
                node: value,
            });
        }
        for fade in board.fades() {
            self.expect(FLOAT, self.typ(fade), fade, MISFIT); // CUE-13
        }
        for action in board.actions() {
            // CUE-33.
            let What::Send {
                target,
                port,
                value,
            } = action.what
            else {
                continue;
            };
            let named = |node: usize| self.tree.leaf(node).unwrap_or_default();
            let Some(port) = port else {
                let to = outside
                    .sink(named(target))
                    .map(|sink| outside.sinks[sink].shows);
                if let Some(Shows::Messages(device)) = to {
                    self.soon(Later::Told {
                        of: self.typ(value),
                        device,
                        node: value,
                    });
                }
                continue;
            };
            if let Some(entry) = outside.input(named(target), named(port)) {
                let of = self.type_of_a_port(&entry.declared, entry.events, entry.is_unread);
                let want = match self.types.name(of) {
                    Some(Name::Events) => self.types.args(of)[0],
                    _ => of,
                };
                self.expect(want, self.typ(value), value, MISFIT);
            }
        }
    }

    /// The type of the Control of this name: any where nobody can say it.
    fn type_of_the_control_called(&self, name: Option<&str>) -> Type {
        let control = name.and_then(|name| self.scoped.control_called(name));
        control.and_then(|k| self.controls[k]).unwrap_or(ANY)
    }

    /// The functions that a cue sets for a Control.
    pub(super) fn functions_of_cues(&self) -> HashSet<usize> {
        let set = self.scoped.outside.sources.board.pairs().map(|of| of.1);
        set.filter(|&value| self.types.name(self.typ(value)) == Some(Name::Function))
            .collect()
    }

    /// What is found of the desk once the types are known.
    pub(super) fn of_the_desk(&mut self) {
        let sources = &self.scoped.outside.sources;
        for bind in &sources.board.binds {
            // CUE-44.
            let does = match (&bind.source, &bind.does) {
                (Source::Key(_), _) => continue,
                (Source::Turns(_), Does::Action(action)) => action.node,
                (Source::Turns(_), Does::Else(node)) => *node,
            };
            let name = self.tree.leaf(does);
            let mut controls = self.scoped.controls_of_the_desk();
            let control = controls.find(|(_, of)| name == Some(&of.name));
            let of = self.type_of_the_control_called(name);
            let fits = control.is_some_and(|(_, control)| control.has_range)
                && [FLOAT, ANY].contains(&self.types.now(of));
            if !fits && !sources.board.from_elsewhere.contains(&does) {
                self.found_there("E-CUE-03", self.line(bind.node));
            }
        }
        self.fades_beside_an_xfade();
    }

    /// Where the way of a cue to a case of an enum is not to be seen: an `xfade` goes it in its own time (CUE-60), or
    /// has the value under a name, which has no weights (CUE-61).
    fn fades_beside_an_xfade(&mut self) {
        let (tree, board) = (self.tree, &self.scoped.outside.sources.board);
        let is_an_enum = |control: &&str| {
            let of = self.type_of_the_control_called(Some(control));
            self.is_an_enum(of) || self.types.name(of) == Some(Name::Option)
        };
        // The Controls with an enum that each cue with a `:fade` sets.
        let fading = board.cues().filter(|cue| cue.fade.is_some());
        let set_by = |cue: &Cue| -> HashSet<&str> {
            let set = board.set_by(tree, cue).into_iter();
            set.map(|(control, _)| control).filter(is_an_enum).collect()
        };
        let fading: Vec<(usize, HashSet<&str>)> =
            fading.map(|cue| (cue.node, set_by(cue))).collect();
        let set: HashSet<&str> = fading.iter().flat_map(|(_, set)| set).copied().collect();
        if set.is_empty() {
            return;
        }
        let (mut timed, mut found) = (HashSet::new(), Vec::new());
        for (node, role) in self.scoped.roles.iter().enumerate() {
            let Role::Fade { value, time, .. } = role else {
                continue;
            };
            let Some(control) = self.weighed_by(*value).filter(|name| set.contains(name)) else {
                continue;
            };
            match time {
                Some(_) => _ = timed.insert(control),
                None if matches!(self.scoped.roles[*value], Role::Name(_)) => {
                    found.push(("W-HINWEIS-36", node));
                }
                None => {}
            }
        }
        let unseen = fading.iter().filter(|(_, set)| !set.is_disjoint(&timed));
        found.extend(unseen.map(|&(cue, _)| ("W-HINWEIS-35", cue)));
        for (code, node) in found {
            self.found_there(code, self.line(node));
        }
    }

    /// The name of the Control whose value the first argument of an `xfade` is, itself or by a name that a `let`
    /// binds to it.
    fn weighed_by(&self, value: usize) -> Option<&str> {
        let (mut at, mut seen) = (value, HashSet::new());
        while seen.insert(at) {
            match self.scoped.roles[at] {
                Role::Name(used) => {
                    let binding = &self.scoped.bindings[self.scoped.uses[used].binding];
                    if self.tree.head(binding.form()) != Some("let") {
                        return None;
                    }
                    at = binding.expression;
                }
                Role::Read(read) => {
                    let output = self.scoped.outside.reads[read].output?;
                    let output = &self.scoped.outside.outputs[output];
                    let is_a_control = output.owner == Owner::Show && !output.events;
                    return is_a_control.then_some(&*output.name);
                }
                _ => return None,
            }
        }
        None
    }
}
