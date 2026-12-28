//! The code of two versions of a program: whether a part of the one and a part of the other are the
//! same, however they are laid out, with their literals (EVERY-16) and without them (SWAP-05).
//!
//! Each code has a number, so two parts are compared at once, however large they are. An `every` is
//! the `every-when` that it stands for, with its `pulse-every` at the place of its `n`, and a `|>`
//! the calls that the tree has for it (REWRITE-02).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use super::Side;
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item, Tree, is_of_a_hold, is_of_a_try};
use crate::scope::Role;

/// The numbers of the codes of both versions.
#[derive(Default)]
pub(super) struct Codes {
    words: HashMap<String, u32>,
    brackets: HashMap<(Bracket, Vec<u32>), u32>,
}

/// How a hole counts, and a number beside one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum View {
    /// It is no literal, and a number whose type it leaves open is an `Int`, as the program computes with one (TYPE-39).
    Rules,
    /// To the model it looks like the gap of a literal, so that it takes the next literal for the one that stands in its
    /// place, and the type that it leaves open is another one than `Int`.
    Model,
}

/// A code that outlasts the swap in whose numbers it is written: what it is made of, each part behind its own parts.
#[derive(Clone, Debug)]
pub(in crate::compute) struct Lasting(Rc<[Part]>);

#[derive(Clone, Debug)]
enum Part {
    Word(String),
    Bracket(Bracket, Vec<usize>),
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

    /// These codes in a form that needs none of the numbers.
    pub(super) fn lasting(&self, codes: impl Iterator<Item = u32>) -> HashMap<u32, Lasting> {
        enum Made<'c> {
            Word(&'c str),
            Bracket(Bracket, &'c [u32]),
        }
        let words = self.words.iter().map(|(word, &k)| (k, Made::Word(word)));
        let brackets = self.brackets.iter();
        let brackets = brackets.map(|((bracket, parts), &k)| (k, Made::Bracket(*bracket, parts)));
        let made: HashMap<u32, Made<'_>> = words.chain(brackets).collect();
        let written = codes.map(|code| {
            let (mut out, mut places) = (Vec::new(), HashMap::new());
            let mut todo = vec![code];
            while let Some(&code) = todo.last() {
                let part = match &made[&code] {
                    Made::Word(word) => Part::Word(word.to_string()),
                    Made::Bracket(bracket, parts) => {
                        let before = todo.len();
                        let missing = parts.iter().filter(|part| !places.contains_key(*part));
                        todo.extend(missing);
                        if todo.len() > before {
                            continue;
                        }
                        Part::Bracket(*bracket, parts.iter().map(|part| places[part]).collect())
                    }
                };
                todo.pop();
                places.entry(code).or_insert_with(|| {
                    out.push(part);
                    out.len() - 1
                });
            }
            (code, Lasting(out.into()))
        });
        written.collect()
    }

    /// The code that this one has here.
    pub(super) fn of_a_lasting(&mut self, Lasting(parts): &Lasting) -> u32 {
        let mut codes: Vec<u32> = Vec::with_capacity(parts.len());
        for part in &parts[..] {
            let code = match part {
                Part::Word(word) => self.word(word),
                Part::Bracket(bracket, parts) => {
                    self.bracket(*bracket, parts.iter().map(|&part| codes[part]).collect())
                }
            };
            codes.push(code);
        }
        *codes.last().expect("it is made of something")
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
        // No text of a program has a space before it.
        let gap = self.word(" _");
        let all = 0..words.len();
        let whole = self.within(side, &signs, all.clone(), |id| words[id], |_| None);
        // How many others stand around a `hold-when` does not count (SWAP-53).
        let held = [" of hold-when", " of try"].map(|word| self.word(word));
        let gaps = |id: usize| match side.tree.leaf(id) {
            _ if side.is_a_literal(id) => gap,
            Some(name) if is_of_a_hold(name) => held[usize::from(is_of_a_try(name))],
            _ => words[id],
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

    /// The code of a form that has a cell or a branch at this node, by those of the nodes: at the `n` of an
    /// `every` stands its `pulse-every`.
    pub(super) fn of_a_form(
        &mut self,
        side: Side<'_>,
        node: usize,
        code: impl Fn(usize) -> u32,
    ) -> u32 {
        match side.is_a_beat(node) {
            true => self.beat(code(node)),
            false => code(node),
        }
    }

    /// The code of the expression of a cell, with a gap for each literal and one word for each of its `own` uses, whatever
    /// field path stands behind it (SWAP-60, SWAP-61), and with the names that are told. As the rules see it and as the model does, to which a hole looks
    /// like the gap of a literal.
    pub(super) fn of_content(
        &mut self,
        side: Side<'_>,
        code: &Code,
        node: usize,
        (own, told): (&HashSet<usize>, &HashMap<usize, String>),
    ) -> [u32; 2] {
        let nodes = node..side.scoped.ends[node];
        // No text of a program has a space before it.
        let mut words: HashMap<usize, u32> = HashMap::new();
        for (&leaf, name) in told.iter().filter(|(leaf, _)| nodes.contains(leaf)) {
            words.insert(leaf, self.word(name));
        }
        for &used in own.iter().filter(|used| nodes.contains(used)) {
            let word = format!(" own.{}", side.tree.fields(used));
            words.insert(used, self.word(&word));
        }
        let gaps = [self.word(" _"), self.word("_")];
        gaps.map(|gap| {
            let leaf = |id: usize| {
                let is_a_gap = side.is_a_literal(id);
                let word = words.get(&id).copied().or(is_a_gap.then_some(gap));
                word.unwrap_or(code.masked[id])
            };
            let of = self.within(side, &code.signs, nodes.clone(), leaf, |_| None);
            self.of_a_form(side, node, |id| of[id - nodes.start])
        })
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
                nodes = form..ends[form];
                let leaf = |id: usize| match side.is_a_literal(id) {
                    true => literal(id),
                    false => code.masked[id],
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

    /// The type of the literal at this node.
    pub(super) fn type_of_a_literal(&self, node: usize, view: View) -> &'static str {
        if view == View::Model && self.checked.open_numbers.contains(&node) {
            return " ?";
        }
        let text = self.tree.leaf(node).expect("a literal");
        // No text of a program has a space before it.
        match leaf::kind(text) {
            Kind::Number if self.checked.typed.floats[node] => " Float",
            Kind::Number => " Int",
            Kind::String => " String",
            _ => " Bool",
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
