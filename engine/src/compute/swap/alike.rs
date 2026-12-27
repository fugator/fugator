//! How a swap pairs what only a number would tell apart (SWAP-05, SWAP-19): first what has the same text,
//! where a literal of structure counts and one of a value only by its type (SWAP-27), and then in its order.
//!
//! Literals at the same place of forms that are alike but for literals count all or none. Where some of
//! them are of structure and others are not, where their types differ, or where no rule says whether they
//! are, there is more than one way to compare the texts. The swap goes on where all ways lead to the same
//! pairs.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::ops::Range;

use super::code::{Codes, View};
use super::forms::Version;
use super::structure::Sure;
use super::{NEW, OLD, Side};
use crate::part::FAULT;
use crate::read::Bracket;

/// The reason to stop where the ways lead to different pairs: no rule says whether a literal is of structure.
pub(super) const STRUCTURE: &str = "structure";

/// The reason to stop at more ways than these, and over how many nodes they go together.
const WAYS: &str = "more ways to compare two versions than the engine tries";
const MOST_WAYS: usize = 1 << 12;
const MOST_NODES: usize = 1 << 25;

/// Something that only a number may tell apart from another one of its class.
pub(super) struct Unnamed {
    pub(super) node: usize,
    /// What tells it apart, the same number in both versions.
    pub(super) class: usize,
    /// Its text with a gap for each literal.
    pub(super) masked: u32,
}

/// What is paired of two lists.
#[derive(PartialEq)]
pub(super) struct Pairs {
    /// For each of the old ones the new one.
    pub(super) to: Vec<Option<usize>>,
    pub(super) taken: Vec<bool>,
}

impl Pairs {
    pub(super) fn new(old: usize, new: usize) -> Pairs {
        Pairs {
            to: vec![None; old],
            taken: vec![false; new],
        }
    }

    /// Pairs of these what is left and has the same key on both sides, in their order, and gives the new
    /// pairs.
    pub(super) fn step<K: Eq + Hash>(
        &mut self,
        [old, new]: [&[usize]; 2],
        key: impl Fn(usize, usize) -> K,
    ) -> Vec<[usize; 2]> {
        let mut there: HashMap<K, VecDeque<usize>> = HashMap::new();
        for &k in new.iter().filter(|&&k| !self.taken[k]) {
            there.entry(key(NEW, k)).or_default().push_back(k);
        }
        let mut out = Vec::new();
        for &k in old.iter().filter(|&&k| self.to[k].is_none()) {
            let other = there.get_mut(&key(OLD, k)).and_then(VecDeque::pop_front);
            out.extend(other.map(|other| [k, other]));
        }
        for &[k, other] in &out {
            self.to[k] = Some(other);
            self.taken[other] = true;
        }
        out
    }
}

/// Literals that count all or none.
#[derive(Default)]
struct Group {
    texts: Vec<u32>,
    types: Vec<u32>,
    sure: Vec<Sure>,
    /// Those of each version alone.
    by_version: [Vec<Sure>; 2],
}

impl Group {
    fn add(&mut self, side: usize, [text, of]: [u32; 2], sure: Sure) {
        fn note<T: PartialEq>(all: &mut Vec<T>, one: T) {
            if !all.contains(&one) {
                all.push(one);
            }
        }
        note(&mut self.texts, text);
        note(&mut self.types, of);
        note(&mut self.sure, sure);
        note(&mut self.by_version[side], sure);
    }

    /// The ways to count them: each says which of them count by their texts, those from this on; none of
    /// them where nothing stands. Of the others only their types count. Those that are of structure in one version all
    /// count (SWAP-54).
    fn ways(&self) -> Vec<Option<Sure>> {
        let is_structure = |sure: &Vec<Sure>| matches!(sure[..], [Sure::Structure]);
        if self.texts.len() == 1 || self.by_version.iter().any(is_structure) {
            return vec![Some(Sure::Value)];
        }
        if let ([_], [Sure::Value]) = (&self.types[..], &self.sure[..]) {
            return vec![Some(Sure::Structure)];
        }
        // One way for all of them, and one for each sort of them that does not count.
        let mut ways = vec![Some(Sure::Value)];
        for sure in &self.sure {
            ways.push(match sure {
                Sure::Value => Some(Sure::Open),
                Sure::Open => Some(Sure::Structure),
                Sure::Structure => None,
            });
        }
        ways
    }
}

/// Which literals of two versions count together, by the numbers of their nodes, those of the new version
/// behind those of the old one.
#[derive(Default)]
struct Together {
    around: HashMap<usize, usize>,
}

impl Together {
    fn root(&mut self, mut of: usize) -> usize {
        while let Some(&next) = self.around.get(&of) {
            if let Some(&further) = self.around.get(&next) {
                self.around.insert(of, further);
            }
            of = next;
        }
        of
    }

    /// Puts these together, and says whether they were apart.
    fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.root(a), self.root(b));
        if a != b {
            self.around.insert(a, b);
        }
        a != b
    }
}

/// The parts of a program in which these forms lie, each once.
fn parts(version: &Version<'_>, forms: Vec<usize>) -> Vec<Range<usize>> {
    let ends = &version.side.scoped.ends;
    let forms = forms.into_iter().map(|form| form..ends[form]);
    let mut forms: Vec<Range<usize>> = forms.collect();
    forms.sort_unstable_by_key(|of| (of.start, Reverse(of.end)));
    let mut out: Vec<Range<usize>> = Vec::new();
    for form in forms {
        if out.last().is_none_or(|last| form.start >= last.end) {
            out.push(form);
        }
    }
    out
}

struct Alike<'c, 'v> {
    codes: &'c mut Codes,
    versions: [&'c Version<'v>; 2],
    /// What is compared lies between the steps in which a sequence can stand.
    is_between: bool,
    forms: [&'c [Unnamed]; 2],
    /// Which of them only a number may tell apart: another one of its version has the same class.
    repeated: [Vec<bool>; 2],
    /// The text of each with a gap for each literal.
    masked: [Vec<u32>; 2],
    together: Together,
    view: View,
}

/// Pairs these lists of both versions. `assign` does it by a text of each; `at_home` says whether what lies
/// around one of each version is the same, where that may be one of a pair that is the same in every way. In what
/// lies between the steps in which a sequence can stand, `is_between`, these count as they are written.
pub(super) fn paired(
    codes: &mut Codes,
    versions: [&Version<'_>; 2],
    is_between: bool,
    forms: [&[Unnamed]; 2],
    at_home: impl Fn(&dyn Fn([usize; 2]) -> bool, [usize; 2]) -> bool,
    assign: impl Fn([&[u32]; 2]) -> Pairs,
) -> Result<Pairs, &'static str> {
    let mut often = HashMap::new();
    for (side, of) in forms.iter().enumerate() {
        for form in of.iter() {
            *often.entry((side, form.class)).or_insert(0) += 1;
        }
    }
    let is_repeated = |form: &Unnamed| {
        [OLD, NEW]
            .iter()
            .any(|&side| often.get(&(side, form.class)).is_some_and(|&n| n > 1))
    };
    let mut alike = Alike {
        codes,
        versions,
        is_between,
        forms,
        repeated: forms.map(|of| of.iter().map(is_repeated).collect()),
        masked: forms.map(|of| of.iter().map(|form| form.masked).collect()),
        together: Together::default(),
        view: View::Rules,
    };
    let pairs = alike.pairs(&at_home, &assign);
    if !alike.has_holes() {
        return pairs;
    }
    alike.look_as_the_model();
    match (pairs, alike.pairs(&at_home, &assign)) {
        (Ok(pairs), Ok(seen)) if pairs == seen => Ok(pairs),
        (_, Err(STRUCTURE)) => Err(STRUCTURE),
        (Err(WAYS), _) | (_, Err(WAYS)) => Err(WAYS),
        _ => Err(FAULT),
    }
}

impl Alike<'_, '_> {
    /// The pairs, or the reason to stop.
    fn pairs(
        &mut self,
        at_home: &impl Fn(&dyn Fn([usize; 2]) -> bool, [usize; 2]) -> bool,
        assign: &impl Fn([&[u32]; 2]) -> Pairs,
    ) -> Result<Pairs, &'static str> {
        if !self.differ() {
            return Ok(assign(self.masked.each_ref().map(Vec::as_slice)));
        }
        self.join();
        self.agreed(at_home, assign)
    }

    /// Whether a hole stands in these forms, or a number whose type one leaves open.
    fn has_holes(&self) -> bool {
        [OLD, NEW].into_iter().any(|side| {
            let version = self.versions[side];
            let Side {
                tree,
                scoped,
                checked,
                ..
            } = version.side;
            let is_one = |node: usize| {
                checked.open_numbers.contains(&node)
                    || tree.leaf(node).is_some() && scoped.is_a_written_hole(tree, node)
            };
            parts(version, self.those(side, |_| true))
                .into_iter()
                .flatten()
                .any(is_one)
        })
    }

    /// Goes on to look at the forms as the model does.
    fn look_as_the_model(&mut self) {
        self.view = View::Model;
        self.together = Together::default();
        let hole = self.codes.word("_");
        self.masked = [OLD, NEW].map(|side| {
            let nodes: Vec<usize> = self.forms[side].iter().map(|form| form.node).collect();
            let literals = self.literals(side, nodes.clone());
            let words = literals.into_iter().map(|node| (node, hole)).collect();
            self.codes_of(side, &nodes, &words)
        });
    }

    /// The pairs, if they are the same however the literals count, or the reason to stop.
    fn agreed(
        &mut self,
        at_home: &impl Fn(&dyn Fn([usize; 2]) -> bool, [usize; 2]) -> bool,
        assign: &impl Fn([&[u32]; 2]) -> Pairs,
    ) -> Result<Pairs, &'static str> {
        let groups = self.groups([OLD, NEW].map(|side| self.those(side, |_| true)));
        let several = |of: &Group| of.ways().len() > 1;
        let mut open: Vec<usize> = Vec::new();
        if groups.values().any(several) {
            let still = self.still(at_home);
            let moving = [OLD, NEW].map(|side| self.those(side, |of| !still.contains(&of.class)));
            let of_these = self.groups(moving);
            open.extend(of_these.keys().filter(|root| several(&groups[root])));
            open.sort_unstable();
        }
        let ways: Vec<Vec<Option<Sure>>> = open.iter().map(|root| groups[root].ways()).collect();
        let count = ways.iter().map(Vec::len).fold(1, usize::saturating_mul);
        let nodes = self.versions.iter().map(|of| of.side.scoped.roles.len());
        if count > MOST_WAYS || count > 1 && count.saturating_mul(nodes.sum()) > MOST_NODES {
            return Err(WAYS);
        }
        let mut pairs: Option<Pairs> = None;
        for way in 0..count {
            let mut chosen: HashMap<usize, Option<Sure>> = groups
                .iter()
                .map(|(&root, of)| (root, of.ways()[0]))
                .collect();
            let mut rest = way;
            for (root, ways) in open.iter().zip(&ways) {
                chosen.insert(*root, ways[rest % ways.len()]);
                rest /= ways.len();
            }
            let texts = self.texts(&chosen);
            let now = assign(texts.each_ref().map(Vec::as_slice));
            match &pairs {
                None => pairs = Some(now),
                Some(before) if *before == now => {}
                Some(_) => return Err(STRUCTURE),
            }
        }
        Ok(pairs.expect("there is one way at least"))
    }

    /// The number of a node of a version among those of both.
    fn number(&self, side: usize, node: usize) -> usize {
        match side {
            OLD => node,
            _ => self.versions[OLD].side.scoped.roles.len() + node,
        }
    }

    /// The steps in which a sequence can stand, where they count as they are written.
    fn steps(&self, side: usize) -> Option<&HashSet<usize>> {
        self.is_between.then_some(&self.versions[side].steps)
    }

    /// The literals in these forms, but not those in such a step.
    fn literals(&self, side: usize, forms: Vec<usize>) -> Vec<usize> {
        let version = self.versions[side];
        let steps = self.steps(side);
        let mut out = Vec::new();
        for part in parts(version, forms) {
            let mut node = part.start;
            while node < part.end {
                if steps.is_some_and(|steps| steps.contains(&node)) {
                    node = version.side.scoped.ends[node];
                    continue;
                }
                if version.side.is_a_literal(node) {
                    out.push(node);
                }
                node += 1;
            }
        }
        out
    }

    /// The codes of these forms with these for the literals in them.
    fn codes_of(&mut self, side: usize, forms: &[usize], words: &HashMap<usize, u32>) -> Vec<u32> {
        let version = self.versions[side];
        let steps = self.is_between.then_some(&version.steps);
        let word = |node: usize| {
            let word = words.get(&node).copied();
            word.unwrap_or(version.code.whole[node])
        };
        self.codes
            .of_forms(version.side, &version.code, forms, steps, word)
    }

    /// The forms of a version that are not alone in their class and fulfil this.
    fn those(&self, side: usize, wanted: impl Fn(&Unnamed) -> bool) -> Vec<usize> {
        let forms = self.forms[side].iter().zip(&self.repeated[side]);
        let forms = forms.filter(|&(form, &repeated)| repeated && wanted(form));
        forms.map(|(form, _)| form.node).collect()
    }

    /// Whether literals alone tell any of them apart.
    fn differ(&mut self) -> bool {
        let mut texts = HashMap::new();
        [OLD, NEW].into_iter().any(|side| {
            let version = self.versions[side];
            let forms = self.forms[side].iter().zip(&self.repeated[side]);
            let mut forms = forms.zip(&self.masked[side]);
            forms.any(|((form, &repeated), &masked)| {
                let whole = |node: usize| version.code.whole[node];
                repeated && {
                    let whole = self.codes.of_a_form(version.side, form.node, whole);
                    *texts.entry(masked).or_insert(whole) != whole
                }
            })
        })
    }

    /// Puts the literals together that stand at the same place of forms that are alike but for literals.
    fn join(&mut self) {
        if self.view == View::Model {
            return self.join_in_order();
        }
        let sides = self.versions.map(|of| of.side);
        let trees = sides.map(|of| of.tree);
        let mut first: HashMap<u32, (usize, usize)> = HashMap::new();
        for side in [OLD, NEW] {
            let forms = self.forms[side].iter().zip(&self.repeated[side]);
            for ((form, &repeated), &masked) in forms.zip(&self.masked[side]) {
                if !repeated {
                    continue;
                }
                let here = (side, form.node);
                let mut todo = vec![(*first.entry(masked).or_insert(here), here)];
                while let Some((a, b)) = todo.pop() {
                    // The `n` of an `every` stands for the `pulse-every` that counts to it.
                    let is_a_leaf = |(side, node): (usize, usize)| trees[side].leaf(node).is_some();
                    let counted =
                        |(side, node): (usize, usize)| (side, trees[side].children(node)[1]);
                    let (a, b) = match (is_a_leaf(a), is_a_leaf(b)) {
                        (true, false) => (a, counted(b)),
                        (false, true) => (counted(a), b),
                        _ => (a, b),
                    };
                    let [x, y] = [a, b].map(|(side, node)| self.number(side, node));
                    if self.together.join(x, y) {
                        let parts = trees[a.0]
                            .children(a.1)
                            .iter()
                            .zip(trees[b.0].children(b.1));
                        todo.extend(parts.map(|(&x, &y)| ((a.0, x), (b.0, y))));
                    }
                }
            }
        }
    }

    /// Puts the literals together as the model does: the first of each of such forms, the second of each, and so on.
    fn join_in_order(&mut self) {
        let mut first: HashMap<(u32, usize), usize> = HashMap::new();
        for side in [OLD, NEW] {
            for k in 0..self.forms[side].len() {
                if !self.repeated[side][k] {
                    continue;
                }
                let literals = self.literals(side, vec![self.forms[side][k].node]);
                for (place, node) in literals.into_iter().enumerate() {
                    let number = self.number(side, node);
                    let masked = self.masked[side][k];
                    let other = *first.entry((masked, place)).or_insert(number);
                    self.together.join(other, number);
                }
            }
        }
    }

    /// The word of the type of a literal.
    fn type_of(&mut self, side: usize, node: usize) -> u32 {
        let word = self.versions[side].side.type_of_a_literal(node, self.view);
        self.codes.word(word)
    }

    /// The literals in these forms, by the ones they count together with.
    fn groups(&mut self, forms: [Vec<usize>; 2]) -> HashMap<usize, Group> {
        let mut out: HashMap<usize, Group> = HashMap::new();
        for (side, forms) in forms.into_iter().enumerate() {
            let version = self.versions[side];
            for node in self.literals(side, forms) {
                let words = [version.code.whole[node], self.type_of(side, node)];
                let root = self.together.root(self.number(side, node));
                let sure = version.structure()[node];
                out.entry(root).or_default().add(side, words, sure);
            }
        }
        out
    }

    /// The classes in which each form of the old version has in the new one, at its place, one that is the
    /// same in every way, and so has what lies around it. However the literals count, these are pairs.
    fn still(
        &mut self,
        at_home: &impl Fn(&dyn Fn([usize; 2]) -> bool, [usize; 2]) -> bool,
    ) -> HashSet<usize> {
        let exact = [OLD, NEW].map(|side| {
            let version = self.versions[side];
            let nodes: Vec<usize> = self.forms[side].iter().map(|form| form.node).collect();
            let mut words = HashMap::new();
            for node in self.literals(side, nodes.clone()) {
                let sure = match version.structure()[node] {
                    Sure::Value => " value",
                    Sure::Open => " open",
                    Sure::Structure => " structure",
                };
                let parts = [
                    version.code.whole[node],
                    self.type_of(side, node),
                    self.codes.word(sure),
                ];
                words.insert(node, self.codes.bracket(Bracket::Square, parts.to_vec()));
            }
            self.codes_of(side, &nodes, &words)
        });
        let mut classes: HashMap<usize, [Vec<usize>; 2]> = HashMap::new();
        let mut places = [Vec::new(), Vec::new()];
        for side in [OLD, NEW] {
            for (k, form) in self.forms[side].iter().enumerate() {
                let class = &mut classes.entry(form.class).or_default()[side];
                places[side].push(class.len());
                class.push(k);
            }
        }
        let mut still = HashSet::new();
        for (&class, [old, new]) in &classes {
            let same = |(&x, &y): (&usize, &usize)| exact[OLD][x] == exact[NEW][y];
            if old.len() == new.len() && old.iter().zip(new).all(same) {
                still.insert(class);
            }
        }
        // One that lies in another one is as still as that is.
        loop {
            let is_still = |[a, b]: [usize; 2]| {
                let classes = [self.forms[OLD][a].class, self.forms[NEW][b].class];
                classes[OLD] == classes[NEW]
                    && places[OLD][a] == places[NEW][b]
                    && still.contains(&classes[OLD])
            };
            let mut moving = Vec::new();
            for class in &still {
                let [old, new] = &classes[class];
                if !(old.iter().zip(new)).all(|(&x, &y)| at_home(&is_still, [x, y])) {
                    moving.push(*class);
                }
            }
            if moving.is_empty() {
                return still;
            }
            for class in moving {
                still.remove(&class);
            }
        }
    }

    /// The text of each form where its literals count in this way.
    fn texts(&mut self, chosen: &HashMap<usize, Option<Sure>>) -> [Vec<u32>; 2] {
        [OLD, NEW].map(|side| {
            let version = self.versions[side];
            let forms = self.those(side, |_| true);
            let mut words = HashMap::new();
            for node in self.literals(side, forms.clone()) {
                let root = self.together.root(self.number(side, node));
                let counts = chosen[&root].is_some_and(|from| version.structure()[node] >= from);
                let word = match counts {
                    true => version.code.whole[node],
                    false => self.type_of(side, node),
                };
                words.insert(node, word);
            }
            let texts = match self.view {
                View::Rules => self.codes_of(side, &forms, &words),
                View::Model => Vec::new(),
            };
            let mut out = self.masked[side].clone();
            let repeated: Vec<usize> = (0..out.len()).filter(|&k| self.repeated[side][k]).collect();
            for (n, k) in repeated.into_iter().enumerate() {
                out[k] = match self.view {
                    View::Rules => texts[n],
                    View::Model => {
                        let literals = self.literals(side, vec![forms[n]]);
                        let words = literals.iter().map(|node| words[node]);
                        let parts = [out[k]].into_iter().chain(words).collect();
                        self.codes.bracket(Bracket::Square, parts)
                    }
                };
            }
            out
        })
    }
}
