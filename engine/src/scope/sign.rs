//! Own signs (`84-own-signs`): each stands once for its types (SIGN-03), and is free of its surroundings
//! (SIGN-07). Which calls are ones of an own sign, the types say ([`crate::sign`]).

use std::collections::{BTreeSet, HashMap};

use super::{Role, Walk};
use crate::op::Op;
use crate::part;
use crate::sign::Sign;

impl Walk<'_, '_> {
    /// The findings on own signs, once every body is read.
    pub(super) fn own_signs(&mut self) {
        self.unread_signs();
        let signs = std::mem::take(&mut self.definitions.signs);
        let mut same: HashMap<&Sign, Vec<usize>> = HashMap::new();
        for (&node, sign) in &signs {
            if let Some(sign) = sign
                && !matches!(
                    self.out.roles[node],
                    Role::Other | Role::Pattern { .. } | Role::Hole { .. }
                )
            {
                same.entry(sign).or_default().push(node);
            }
        }
        for nodes in same.values_mut() {
            nodes.sort_unstable();
            let modules: BTreeSet<usize> = nodes.iter().map(|&node| self.module(node)).collect();
            // In several modules each of them is one too many.
            let first = usize::from(modules.len() == 1);
            for &node in &nodes[first..] {
                self.found("E-NAME-02", self.line(node));
            }
        }
        let free: Vec<usize> = self
            .out
            .defops
            .iter()
            // Also one of which only the repair shows for which types it is a sign.
            .filter(|of| signs.contains_key(&of.node))
            .map(|of| of.node)
            .collect();
        if free.is_empty() {
            return;
        }
        let needing = self
            .out
            .reaching(|node, _| self.needs_its_place(node) || self.is_a_when(node));
        for node in free {
            let bound = (node..self.out.ends[node]).filter_map(|k| match self.named_at(k) {
                // The name of the operator stands at the head of a call.
                Some(defop) if needing[defop] => {
                    Some(self.tree.children(k).first().map_or(k, |&head| head))
                }
                _ => (self.needs_its_place(k) || self.is_a_when(k)).then_some(k),
            });
            let lines: BTreeSet<u32> = bound.map(|k| self.line(k)).collect();
            for line in lines {
                self.found("E-FREI-01", line);
            }
        }
    }

    /// Whether this `defop` is named by a sign and stands in a function that computes with the sign, though it may stand
    /// on the top level alone (DEFOP-06). A field that no value there has (TYPE-15), the model finds in some of these
    /// functions only.
    fn is_beside_its_calls(&self, node: usize) -> bool {
        let sign = self.leaf(self.tree.children(node)[1]);
        if sign.and_then(Op::of_a_sign).is_none() {
            return false;
        }
        let around = std::iter::successors(self.tree.parent(node), |&k| self.tree.parent(k));
        let mut functions = around.filter(|&k| self.tree.head(k) == Some("fn"));
        functions.any(|of| (of..self.out.ends[of]).any(|k| self.tree.head(k) == sign))
    }

    /// The operators of which a `defop` with that name has no signature: whether it is an own sign, and for
    /// which types, nobody knows, so what a call gives is like a hole (FIND-12).
    fn unread_signs(&mut self) {
        let signs = &self.definitions.signs;
        let of_signs = signs.iter().map(|(&node, sign)| (node, sign.is_some()));
        let others = self.operators().map(|node| (node, true));
        let nodes: Vec<(usize, bool)> = of_signs.chain(others).collect();
        for (node, is_whole) in nodes {
            if self.is_beside_its_calls(node) {
                self.unstated(part::FAULT);
            }
            let is_typed = match self.out.roles[node] {
                Role::Other => continue,
                Role::Defop(k) => is_whole && self.out.defops[k].is_typed,
                _ => false,
            };
            let name = self.leaf(self.tree.children(node)[1]).expect("a name");
            // The model asks how the name begins.
            if let Some(op) = name.get(..1).and_then(Op::of_a_sign).filter(|_| !is_typed) {
                self.out.unread_signs.push(op);
            }
        }
    }

    fn is_a_when(&self, node: usize) -> bool {
        matches!(self.out.roles[node], Role::If { .. }) && self.tree.head(node) == Some("when")
    }

    /// The module of what stands at a node.
    pub(super) fn module(&self, node: usize) -> usize {
        let tops = self.tree.tops();
        let after = tops.partition_point(|&top| top <= node);
        self.modules.of(self.tree, tops[after - 1])
    }
}
