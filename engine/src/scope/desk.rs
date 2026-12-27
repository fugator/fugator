//! The declarations for the desk (`99-cues`): `Presets`, `Cues` and `Bindings`, and what the checker finds on
//! them without types.
//!
//! The model is not determined at an entry that is not written as its chapter says, and at a declaration
//! without a name or that does not stand on the top level (box `library`).

use std::collections::HashSet;

use super::effect::top_of;
use super::{Context, Role, Scoped, Step, Walk};
use crate::desk::{Board, CueList, Does, Source, What};
use crate::device::Shows;
use crate::part;
use crate::source::Control;

impl Scoped {
    /// The Controls that the walk has met as such, each with its number: where the program has a case of this name,
    /// `(Control w …)` calls that one.
    pub(crate) fn controls_of_the_desk(&self) -> impl Iterator<Item = (usize, &Control)> {
        let controls = self.outside.sources.controls.iter().enumerate();
        controls.filter(|(_, of)| matches!(self.roles[of.node], Role::Source(_)))
    }

    /// The Control of this name; none where two have it, too.
    pub(crate) fn control_called(&self, name: &str) -> Option<usize> {
        let mut controls = self
            .controls_of_the_desk()
            .filter(|(_, of)| of.name == name);
        let (control, _) = controls.next()?;
        controls.next().is_none().then_some(control)
    }
}

impl Walk<'_, '_> {
    /// `(Presets name …)`, `(Cues name …)` or `(Bindings name …)` where the walk meets it: the host computes its
    /// expressions (CUE-12).
    pub(super) fn desk_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some(name) = children.get(1).and_then(|&name| self.name(name)) else {
            return self.hole(node, part::LIBRARY);
        };
        let declared = (node, name.to_string());
        self.out.outside.sources.declared.push(declared);
        self.out.roles[node] = Role::Source(None);
        let mut board = Board::default();
        board.add(self.tree, node);
        let unread: HashSet<usize> = board.unread.iter().copied().collect();
        for &entry in &board.unread {
            self.open_at(entry, part::LIBRARY);
        }
        let mut parts: Vec<usize> = board.computed().chain(unread.iter().copied()).collect();
        parts.sort_unstable();
        self.steps.push(Step::Leave(node));
        for part in parts.into_iter().rev() {
            match unread.contains(&part) {
                true => self.nobody_knows(part, part::LIBRARY),
                false => self.steps.push(Step::Enter(part, context)),
            }
        }
    }

    /// What only the whole program shows of the declarations for the desk.
    pub(super) fn desk(&mut self) {
        let mut board = std::mem::take(&mut self.out.outside.sources.board);
        let mut found = self.cues_and_presets(&board);
        self.actions(&board, &mut found);
        self.binds(&board, &mut found);
        // CUE-12.
        let reading = self.reading_or_acting();
        let bound = board.computed();
        let bound = bound.filter(|&part| self.is_bound_outside(part, &reading));
        found.extend(bound.map(|part| ("E-FREI-01", part)));
        let behind = board.binds.iter().filter_map(|bind| match bind.does {
            Does::Else(node) => Some(node),
            Does::Action(_) => None,
        });
        let from_elsewhere = behind.filter(|&node| self.is_from_elsewhere(node));
        board.from_elsewhere = from_elsewhere.collect();
        self.out.outside.sources.board = board;
        for (code, node) in found {
            self.found(code, self.line(node));
        }
    }

    /// Whether the `use` of a module that is not in the program may bring this name (MOD-52).
    fn is_from_elsewhere(&self, name: usize) -> bool {
        let module = self.modules.of(self.tree, top_of(self.tree, name));
        self.modules.is_unsure(module)
    }

    fn cues_and_presets(&self, board: &Board) -> Vec<(&'static str, usize)> {
        let mut found = Vec::new();
        for list in &board.lists {
            // CUE-05.
            let keys = list.keys.iter().map(|(node, key)| (*node, key));
            found.extend(later_ones(keys).map(|cue| ("E-CUE-01", cue)));
        }
        // CUE-06.
        let presets = board.presets.iter().map(|of| (of.node, &of.name));
        found.extend(later_ones(presets).map(|preset| ("E-CUE-01", preset)));
        let named: HashSet<&str> = board.presets.iter().map(|of| of.name.as_str()).collect();
        // CUE-07.
        let recalled = board.cues().filter_map(|cue| cue.recall);
        let unknown =
            recalled.filter(|&name| !self.is_one_of(name, &named) && !self.is_from_elsewhere(name));
        found.extend(unknown.map(|name| ("E-CUE-02", name)));
        // CUE-09.
        let controls = self.out.controls_of_the_desk();
        let controls: HashSet<&str> = controls.map(|(_, of)| of.name.as_str()).collect();
        let set = board.pairs().map(|pair| pair.0);
        let unknown =
            set.filter(|&name| !self.is_one_of(name, &controls) && !self.is_from_elsewhere(name));
        found.extend(unknown.map(|name| ("E-PORT-03", name)));
        found
    }

    fn is_one_of(&self, name: usize, of: &HashSet<&str>) -> bool {
        self.leaf(name).is_some_and(|name| of.contains(name))
    }

    fn actions(&self, board: &Board, found: &mut Vec<(&'static str, usize)>) {
        let is_so_called = |node: usize| move |of: &&CueList| self.leaf(node) == Some(&of.name);
        for action in board.actions() {
            match action.what {
                // CUE-08.
                What::Go { list, cue } => match board.lists.iter().find(is_so_called(list)) {
                    None if self.is_from_elsewhere(list) => {}
                    None => found.push(("E-CUE-02", list)),
                    Some(of) => {
                        let is_there = |cue: usize| {
                            let mut keys = of.keys.iter();
                            keys.any(|(_, key)| self.leaf(cue) == Some(key))
                        };
                        let missing = cue.filter(|&cue| !is_there(cue));
                        found.extend(missing.map(|cue| ("E-CUE-02", cue)));
                    }
                },
                // CUE-38.
                What::Send { target, port, .. } => {
                    let name = self.leaf(target).unwrap_or_default();
                    let takes_it = match port {
                        Some(port) => {
                            let port = self.leaf(port).unwrap_or_default();
                            let entry = self.out.outside.input(name, port);
                            entry.is_some_and(|entry| entry.from.is_none())
                        }
                        None => {
                            let sinks = &self.out.outside.sinks;
                            let sink = self.out.outside.sink(name).map(|sink| sinks[sink].shows);
                            matches!(sink, Some(Shows::Messages(_)))
                        }
                    };
                    let is_silent = || self.is_from_elsewhere(target) || self.is_told_there(name);
                    if !takes_it && !is_silent() {
                        found.push(("E-PORT-04", action.node));
                    }
                }
                What::Panic => {}
            }
        }
    }

    /// Whether something else says already that nobody knows what has this name: two have it (ISLAND-16, MOD-15), an
    /// island is not written as one (FIND-12), or nobody knows the kind of the declaration.
    fn is_told_there(&self, name: &str) -> bool {
        let tree = self.tree;
        let is_named = |&node: &usize| {
            let of = tree.children(node).get(1);
            of.is_some_and(|&of| tree.text(of) == name)
        };
        let islands = (0..tree.nodes().len()).filter(|&node| tree.head(node) == Some("defisland"));
        let islands = islands.filter(is_named).count();
        let declared = tree.tops().iter().copied();
        let declared = declared.filter(|&top| crate::module::is_a_declaration(tree, top));
        let declared: Vec<usize> = declared.collect();
        let in_a_venue = declared.iter().copied().filter(|&top| {
            // What stands in one beside its outputs.
            tree.head(top) == Some("Venue")
        });
        let in_a_venue = in_a_venue.flat_map(|top| tree.children(top).iter().skip(2).copied());
        let in_a_venue = in_a_venue.filter(|&inner| {
            crate::module::is_a_declaration(tree, inner) && tree.head(inner) != Some("Output")
        });
        let declared = declared.iter().copied().chain(in_a_venue);
        let declared = declared.filter(is_named).count();
        let outside = &self.out.outside;
        let is_an_island = outside.islands.iter().any(|island| island.name == name);
        islands + declared > 1
            || islands == 1 && !is_an_island
            || declared == 1 && outside.declared.get(name) == Some(&false)
    }

    fn binds(&self, board: &Board, found: &mut Vec<(&'static str, usize)>) {
        // CUE-43.
        let sources = board.binds.iter().map(|bind| (bind.node, &bind.source));
        found.extend(later_ones(sources).map(|bind| ("E-CUE-01", bind)));
        for bind in &board.binds {
            // CUE-45.
            if let (Source::Key(_), Does::Else(does)) = (&bind.source, &bind.does) {
                let triggers = &self.out.outside.sources.triggers;
                let is_a_trigger = self.leaf(*does).is_some_and(|t| triggers.contains_key(t));
                if !is_a_trigger && !self.is_from_elsewhere(*does) {
                    found.push(("E-CUE-03", bind.node));
                }
            }
        }
    }
}

/// Those of these nodes whose name one before them has.
fn later_ones<T: PartialEq>(
    named: impl Iterator<Item = (usize, T)>,
) -> impl Iterator<Item = usize> {
    let named: Vec<(usize, T)> = named.collect();
    let is_later = |k: usize| named[..k].iter().any(|before| before.1 == named[k].1);
    let later: Vec<usize> = (0..named.len())
        .filter(|&k| is_later(k))
        .map(|k| named[k].0)
        .collect();
    later.into_iter()
}
