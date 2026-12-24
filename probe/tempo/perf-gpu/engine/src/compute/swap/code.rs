//! The code of two versions of a program: whether a part of the one and a part of the other are the
//! same, however they are laid out, with their literals (EVERY-16) and without them (SWAP-05).
//!
//! Each code has a number, so two parts are compared at once, however large they are. An `every` is
//! the `every-when` that it stands for, with its `pulse-every` at the place of its `n`, and a `|>`
//! the calls that the tree has for it (REWRITE-02).

use std::borrow::Cow;
use std::collections::HashMap;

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
    /// Without the literals in it.
    pub(super) masked: Vec<u32>,
    /// For the `n` of an `every` the `pulse-every` that stands there, without literals.
    beats: HashMap<usize, u32>,
    /// For each call of an own sign the word that tells it from others.
    signs: HashMap<usize, u32>,
}

impl Codes {
    fn next(&self) -> u32 {
        (self.words.len() + self.brackets.len()) as u32
    }

    fn word(&mut self, word: &str) -> u32 {
        let next = self.next();
        match self.words.get(word) {
            Some(&number) => number,
            None => *self.words.entry(word.to_string()).or_insert(next),
        }
    }

    fn call(&mut self, bracket: Bracket, parts: Vec<u32>) -> u32 {
        let next = self.next();
        *self.brackets.entry((bracket, parts)).or_insert(next)
    }

    /// The code of a version, with this for each word.
    pub(super) fn of<'v>(
        &mut self,
        side: Side<'v>,
        told: impl Fn(usize, &'v str) -> Cow<'v, str>,
    ) -> Code {
        let nodes = side.tree.nodes();
        let (mut whole, mut masked) = (vec![0; nodes.len()], vec![0; nodes.len()]);
        let (mut beats, mut signs) = (HashMap::new(), HashMap::new());
        // What stands in a bracket comes after it.
        for (id, node) in nodes.iter().enumerate().rev() {
            let (bracket, children) = match &node.item {
                Item::Leaf(text) => {
                    whole[id] = self.word(&told(id, text));
                    masked[id] = match leaf::kind(text) {
                        Kind::Number | Kind::String | Kind::Bool => self.word("_"),
                        _ => whole[id],
                    };
                    continue;
                }
                Item::Seq { bracket, children } => (*bracket, children),
            };
            let mut numbers = [&whole, &masked].map(|of: &Vec<u32>| -> Vec<u32> {
                children.iter().map(|&child| of[child]).collect()
            });
            if let Some(top) = node.sign() {
                let sign = self.word(&side.sign(top, &told));
                numbers.iter_mut().for_each(|parts| parts[0] = sign);
                signs.insert(id, sign);
            }
            if side.is_an_every(id) {
                let (every, pulse) = (self.word("every-when"), self.word("pulse-every"));
                for parts in &mut numbers {
                    parts[0] = every;
                    parts[1] = self.call(Bracket::Round, vec![pulse, parts[1]]);
                }
                beats.insert(children[1], numbers[1][1]);
            }
            let [with, without] = numbers.map(|parts| self.call(bracket, parts));
            (whole[id], masked[id]) = (with, without);
        }
        Code {
            whole,
            masked,
            beats,
            signs,
        }
    }
}

impl Code {
    /// The code of the form that has a cell or a branch at this node, without its literals.
    pub(super) fn of_a_form(&self, node: usize) -> u32 {
        self.beats.get(&node).copied().unwrap_or(self.masked[node])
    }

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
