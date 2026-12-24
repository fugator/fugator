//! The code of two versions of a program: whether a part of the one and a part of the other are the
//! same, however they are laid out, with their literals (EVERY-16) and without them (SWAP-05).
//!
//! Each code has a number, so two parts are compared at once, however large they are. An `every` is
//! the `every-when` that it stands for, with its `pulse-every` at the place of its `n`, and a `|>`
//! the calls that the tree has for it (REWRITE-02).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::Side;
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item, Tree};
use crate::scope::Role;
use crate::stateful::Stateful;

/// The numbers of the codes of both versions.
#[derive(Default)]
pub(super) struct Codes {
    words: HashMap<String, u32>,
    brackets: HashMap<(Bracket, Vec<u32>), u32>,
    /// An `is` and the `match` that it stands for have one code (LIB-56), and so do a `became?` and the
    /// `rising` over them (STATE-09).
    is_as_a_match: bool,
}

/// The code of each node of a version.
pub(super) struct Code {
    pub(super) whole: Vec<u32>,
    /// With a gap for each literal in it.
    pub(super) masked: Vec<u32>,
    /// The same, but not in the steps in which a sequence can stand: these count as they are written (STEP-41).
    /// Only where there are such steps.
    pub(super) between: Vec<u32>,
    /// For each call of an own sign the word that tells it from others.
    signs: HashMap<usize, u32>,
}

/// What an `is` asks, or a `match` that differs from the one it stands for at most in its literals (LIB-56).
pub(super) struct Asked {
    value: usize,
    case: usize,
    /// How many parts the payload of the case has.
    parts: usize,
    /// What it gives where the value is of the case, and where not.
    pub(super) gives: [bool; 2],
}

impl Asked {
    /// Whether it is an `is` or the `match` that one stands for.
    pub(super) fn is_an_is(&self) -> bool {
        self.gives == [true, false]
    }
}

impl Codes {
    pub(super) fn new(is_as_a_match: bool) -> Codes {
        Codes {
            is_as_a_match,
            ..Codes::default()
        }
    }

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

    /// The code of a version, with this for each word; a sequence can stand in `steps`.
    pub(super) fn of<'v>(
        &mut self,
        side: Side<'v>,
        steps: &HashSet<usize>,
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
        let whole = self.within(side, &signs, all.clone(), |id| words[id], |_| None);
        let gaps = |id: usize| match side.is_a_literal(id) {
            true => gap,
            false => words[id],
        };
        let masked = self.within(side, &signs, all.clone(), gaps, |_| None);
        let between = match steps.is_empty() {
            true => Vec::new(),
            false => {
                let known = |id: usize| steps.contains(&id).then(|| whole[id]);
                self.within(side, &signs, all, gaps, known)
            }
        };
        Code {
            whole,
            masked,
            between,
            signs,
        }
    }

    /// The codes of these nodes, which hold all that stands in one of them, with this for each leaf, and for each
    /// bracket whose code is known, that.
    fn within(
        &mut self,
        side: Side<'_>,
        signs: &HashMap<usize, u32>,
        nodes: Range<usize>,
        leaf: impl Fn(usize) -> u32,
        known: impl Fn(usize) -> Option<u32>,
    ) -> Vec<u32> {
        let first = nodes.start;
        let mut out = vec![0; nodes.len()];
        // What stands in a bracket comes after it.
        for id in nodes.rev() {
            let Item::Seq { bracket, children } = &side.tree.nodes()[id].item else {
                out[id - first] = leaf(id);
                continue;
            };
            if let Some(code) = known(id) {
                out[id - first] = code;
                continue;
            }
            if self.is_as_a_match
                && let Some(asked) = side.asked(id).filter(Asked::is_an_is)
            {
                out[id - first] = self.of_an_is(&asked, |node| out[node - first]);
                continue;
            }
            if self.is_as_a_match
                && let Some(is) = side.is_of_an_edge(id)
            {
                let is = self.of_a_form(side, is, |node| out[node - first]);
                let rising = self.word("rising");
                out[id - first] = self.bracket(*bracket, vec![rising, is]);
                continue;
            }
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

    /// The code of an `is` that is the `match` it stands for, by the codes of its nodes: a case that gets more
    /// parts changes the `match`, and so the text of the `is`.
    pub(super) fn of_an_is(&mut self, asked: &Asked, code: impl Fn(usize) -> u32) -> u32 {
        let gap = self.word("_");
        let mut parts = vec![self.word("is"), code(asked.value), code(asked.case)];
        parts.resize(parts.len() + asked.parts, gap);
        self.bracket(Bracket::Round, parts)
    }

    /// The code of a form that has a cell or a branch at this node, by those of the nodes: at the `n` of an
    /// `every` stands its `pulse-every`, and at the case of a `became?` its `is`.
    pub(super) fn of_a_form(
        &mut self,
        side: Side<'_>,
        node: usize,
        code: impl Fn(usize) -> u32,
    ) -> u32 {
        match side.is_in_an_edge(node).then(|| side.asked(node)).flatten() {
            Some(asked) if self.is_as_a_match => self.of_an_is(&asked, code),
            _ if side.is_a_beat(node) => self.beat(code(node)),
            _ => code(node),
        }
    }

    /// The codes of these forms, in their order, with this for each literal in them; what stands in `steps` counts as
    /// it is written.
    pub(super) fn of_forms(
        &mut self,
        side: Side<'_>,
        code: &Code,
        forms: &[usize],
        steps: Option<&HashSet<usize>>,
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
                nodes = side.nodes_of(form);
                let leaf = |id: usize| match side.is_a_literal(id) {
                    true => literal(id),
                    false => code.whole[id],
                };
                let known = |id: usize| {
                    let is_one = steps.is_some_and(|steps| steps.contains(&id));
                    is_one.then(|| code.whole[id])
                };
                of = self.within(side, &code.signs, nodes.clone(), leaf, known);
            }
            out[k] = self.of_a_form(side, form, |node| of[node - nodes.start]);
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
        matches!(self.scoped.roles[node], Role::Pulse { .. }) && self.tree.leaf(node).is_some()
    }

    /// The `is` of the `became?` at this node, which lies at its case.
    pub(super) fn is_of_an_edge(&self, node: usize) -> Option<usize> {
        match &self.scoped.roles[node] {
            Role::Stateful {
                of: Stateful::Became,
                args,
                ..
            } => args.first().copied(),
            _ => None,
        }
    }

    /// Whether the `is` of a `became?` lies at this node.
    pub(super) fn is_in_an_edge(&self, node: usize) -> bool {
        matches!(self.scoped.roles[node], Role::Is { .. }) && self.tree.leaf(node).is_some()
    }

    /// The value that the `match` asks which this node is, or which the `rising` here is over.
    pub(super) fn looked(&self, node: usize) -> usize {
        let is = match self.is_of_an_edge(node) {
            Some(is) => is,
            None if self.tree.head(node) == Some("rising") => self.tree.children(node)[1],
            None => node,
        };
        self.asked(is).expect("what asks for a case").value
    }

    /// The nodes of an `is` that stand for the branches of its `match`, `((F _ …) true)` and `(_ false)`: its
    /// case and its head, and in a `became?` the head of that for both.
    pub(super) fn branches_of_an_is(&self, is: usize) -> [usize; 2] {
        match *self.tree.children(is) {
            [head, _, case] => [case, head],
            _ => {
                let edge = self.tree.parent(is).expect("a `became?`");
                [self.tree.children(edge)[0]; 2]
            }
        }
    }

    /// The nodes that hold all of the form at this node.
    pub(super) fn nodes_of(&self, node: usize) -> Range<usize> {
        match self.scoped.roles[node] {
            Role::Is { value, .. } if self.is_in_an_edge(node) => value..node + 1,
            _ => node..self.scoped.ends[node],
        }
    }

    /// What the `is` at this node asks, or the `match` of the same shape.
    pub(super) fn asked(&self, node: usize) -> Option<Asked> {
        let tree = self.tree;
        match &self.scoped.roles[node] {
            Role::Is { value, case } => Some(Asked {
                value: *value,
                case: tree.children(node).get(2).map_or(node, |&case| case),
                parts: case.map_or(0, |(of, case)| self.scoped.types[of].parts_of(case)),
                gives: [true, false],
            }),
            Role::Match { value, branches } => {
                let [yes, no] = branches[..] else {
                    return None;
                };
                let (&[pattern, yes], &[other, no]) = (tree.children(yes), tree.children(no))
                else {
                    return None;
                };
                let (&case, parts) = tree.children(pattern).split_first()?;
                let is_a_gap = |&node: &usize| tree.leaf(node) == Some("_");
                let gives = |node: usize| match tree.leaf(node) {
                    Some("true") => Some(true),
                    Some("false") => Some(false),
                    _ => None,
                };
                let asked = Asked {
                    value: *value,
                    case,
                    parts: parts.len(),
                    gives: [gives(yes)?, gives(no)?],
                };
                (is_a_gap(&other) && parts.iter().all(is_a_gap)).then_some(asked)
            }
            _ => None,
        }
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
