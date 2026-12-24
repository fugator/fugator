//! The code of two versions of a program: whether a part of the one and a part of the other are the
//! same, however they are laid out, with their literals (EVERY-16) and without them (SWAP-05).
//!
//! Each code has a number, so two parts are compared at once, however large they are. An `every` is
//! the `every-when` that it stands for, with its `pulse-every` at the place of its `n`, and a `|>`
//! the calls that the tree has for it (REWRITE-02).

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;

use super::Side;
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item, Tree};
use crate::scope::Role;

/// The numbers of the codes of both versions.
#[derive(Default)]
pub(super) struct Codes {
    words: HashMap<String, u32>,
    brackets: HashMap<(Bracket, Vec<u32>), u32>,
}

/// The code of each node of a version.
pub(super) struct Code {
    pub(super) whole: Vec<u32>,
    /// With a gap for each literal in it.
    pub(super) masked: Vec<u32>,
    /// For each call of an own sign the word that tells it from others.
    signs: HashMap<usize, u32>,
}

impl Codes {
    fn next(&self) -> u32 {
        (self.words.len() + self.brackets.len()) as u32
    }

    pub(super) fn word(&mut self, word: &str) -> u32 {
        let next = self.next();
        match self.words.get(word) {
            Some(&number) => number,
            None => *self.words.entry(word.to_string()).or_insert(next),
        }
    }

    pub(super) fn bracket(&mut self, bracket: Bracket, parts: Vec<u32>) -> u32 {
        let next = self.next();
        *self.brackets.entry((bracket, parts)).or_insert(next)
    }

    /// The code of a version, with this for each word.
    pub(super) fn of<'v>(
        &mut self,
        side: Side<'v>,
        told: impl Fn(usize, &'v str) -> Cow<'v, str>,
    ) -> Code {
        let nodes = side.tree.nodes().iter().enumerate();
        let signs = nodes.clone().filter_map(|(id, node)| {
            let sign = side.sign(node.sign()?, &told);
            Some((id, self.word(&sign)))
        });
        let signs = signs.collect();
        let words = nodes.map(|(id, node)| match &node.item {
            Item::Leaf(text) => self.word(&told(id, text)),
            Item::Seq { .. } => 0,
        });
        let words: Vec<u32> = words.collect();
        let gap = self.word("_");
        let all = 0..words.len();
        let whole = self.within(side, &signs, all.clone(), |id| words[id]);
        let masked = self.within(side, &signs, all, |id| match side.is_a_literal(id) {
            true => gap,
            false => words[id],
        });
        Code {
            whole,
            masked,
            signs,
        }
    }

    /// The codes of these nodes, which hold all that stands in one of them, with this for each leaf.
    fn within(
        &mut self,
        side: Side<'_>,
        signs: &HashMap<usize, u32>,
        nodes: Range<usize>,
        leaf: impl Fn(usize) -> u32,
    ) -> Vec<u32> {
        let first = nodes.start;
        let mut out = vec![0; nodes.len()];
        // What stands in a bracket comes after it.
        for id in nodes.rev() {
            let Item::Seq { bracket, children } = &side.tree.nodes()[id].item else {
                out[id - first] = leaf(id);
                continue;
            };
            let mut parts: Vec<u32> = children.iter().map(|&child| out[child - first]).collect();
            if let Some(&sign) = signs.get(&id) {
                parts[0] = sign;
            }
            if side.is_an_every(id) {
                parts[0] = self.word("every-when");
                parts[1] = self.beat(parts[1]);
            }
            out[id - first] = self.bracket(*bracket, parts);
        }
        out
    }

    /// The `pulse-every` that counts to the number of this code.
    fn beat(&mut self, number: u32) -> u32 {
        let pulse = self.word("pulse-every");
        self.bracket(Bracket::Round, vec![pulse, number])
    }

    /// The masked code of `(match value ((case _ …) true) (_ false))`, by those of the value and the case.
    pub(super) fn written_out(&mut self, value: u32, case: u32, parts: usize) -> u32 {
        // A name that nothing reads has the same mark as a literal.
        let gap = self.word("_");
        let mut pattern = vec![case];
        pattern.resize(1 + parts, gap);
        let branches = [self.bracket(Bracket::Round, pattern), gap];
        let [yes, no] = branches.map(|of| self.bracket(Bracket::Round, vec![of, gap]));
        let head = self.word("match");
        self.bracket(Bracket::Round, vec![head, value, yes, no])
    }

    /// The code of a form that has a cell or a branch at this node, by that of the node: at the `n` of an
    /// `every` stands its `pulse-every`.
    pub(super) fn of_a_form(&mut self, side: Side<'_>, node: usize, code: u32) -> u32 {
        match side.is_a_beat(node) {
            true => self.beat(code),
            false => code,
        }
    }

    /// The codes of these forms, in their order, with this for each literal in them.
    pub(super) fn of_forms(
        &mut self,
        side: Side<'_>,
        code: &Code,
        forms: &[usize],
        literal: impl Fn(usize) -> u32,
    ) -> Vec<u32> {
        let ends = &side.scoped.ends;
        let mut order: Vec<usize> = (0..forms.len()).collect();
        order.sort_unstable_by_key(|&k| (forms[k], std::cmp::Reverse(ends[forms[k]])));
        let (mut nodes, mut of) = (0..0, Vec::new());
        let mut out = vec![0; forms.len()];
        for k in order {
            let form = forms[k];
            if form >= nodes.end {
                nodes = form..ends[form];
                of = self.within(side, &code.signs, nodes.clone(), |id| {
                    match side.is_a_literal(id) {
                        true => literal(id),
                        false => code.whole[id],
                    }
                });
            }
            out[k] = self.of_a_form(side, form, of[form - nodes.start]);
        }
        out
    }
}

impl Code {
    /// The word at the head of a call, or a bare name.
    pub(super) fn head(&self, tree: &Tree<'_>, node: usize) -> u32 {
        let word = tree.children(node).first().map_or(node, |&head| head);
        self.signs.get(&node).copied().unwrap_or(self.whole[word])
    }
}

impl<'v> Side<'v> {
    pub(super) fn is_an_every(&self, node: usize) -> bool {
        matches!(self.scoped.roles[node], Role::EveryWhen { .. })
            && self.tree.head(node) == Some("every")
    }

    /// Whether it is the `n` of an `every`, where its `pulse-every` stands.
    pub(super) fn is_a_beat(&self, node: usize) -> bool {
        matches!(self.scoped.roles[node], Role::Pulse(_)) && self.tree.leaf(node).is_some()
    }

    /// Whether a number, a text, `true` or `false` stands there.
    pub(super) fn is_a_literal(&self, node: usize) -> bool {
        let kind = self.tree.leaf(node).map(leaf::kind);
        matches!(kind, Some(Kind::Number | Kind::String | Kind::Bool))
    }

    /// An own sign with the types it is for, which tell it from another one (SIGN-05): the one that
    /// this form on the top level is.
    fn sign(&self, top: usize, told: &impl Fn(usize, &'v str) -> Cow<'v, str>) -> String {
        let form = self.tree.children(top);
        let parameters = self.tree.parameters(form[2]).into_iter().flatten();
        let types = parameters.map(|of| self.tree.text_as(of.of, told));
        let types: Vec<String> = types.collect();
        format!("{}({})", self.tree.text(form[1]), types.join(" "))
    }
}
