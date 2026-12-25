//! Where a sequence goes on after a swap (STEP-34, STEP-35, STEP-42 to STEP-55): each step that it stands in has a
//! partner in the new version, and there it stands on; or it begins anew.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::Range;

use super::forms::Version;
use super::{NEW, OLD};
use crate::compute::cells::Standing;
use crate::part::FAULT;
use crate::read::Tree;
use crate::scope::{Role, What};

/// What a step is to the ones that it may be paired with (STEP-42).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Sort<'v> {
    Waits,
    Lasts,
    Acts,
    Together,
    /// A form through which the sequence goes, by its head.
    Through(&'v str),
}

/// What tells a step from the others of its sequence (STEP-34): its name, its code, and all that stands before it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Mark<'v> {
    Name(u32),
    Code(Sort<'v>, u32),
    Before(Sort<'v>, usize),
}

/// A bracket or a leaf before a step in the text: the number of all before that, how deep it stands, and what it is.
type Before = (usize, usize, Option<u32>, Option<&'static str>);

/// The step of a new version for each of the old one that has a partner.
type Partners = HashMap<usize, usize>;

/// A sequence of the old version and the one of the new version that takes it over.
pub(super) struct Both<'c, 'v> {
    versions: [&'c Version<'v>; 2],
    /// Their nodes.
    nodes: [usize; 2],
    /// Their steps, in the order of the text.
    steps: [&'v [(usize, What)]; 2],
    partners: Partners,
    /// What the model says of them, where a step can be a chain.
    of_the_model: Option<Partners>,
    /// The actions, the waiting steps and those that last, each `do` taken apart, in the order of the text (STEP-55).
    leaves: [Vec<usize>; 2],
}

/// Since when a sequence stands in a step of the new version, or has it behind it: by the numbers of the steps of the old
/// one that say so.
pub(super) enum Since {
    /// It stands there as in this one.
    As(usize),
    /// It is over as long as the last of these.
    Last(Vec<usize>),
}

/// Where a sequence goes on.
pub(super) struct Way {
    /// The leaves of the names that the new sequence must have there already, as it cannot compute them now (STEP-35,
    /// STEP-48).
    pub(super) needed: BTreeSet<usize>,
    /// The leaves of all names that it holds there, and each `repeat` with `:times` around it, whose rounds it does
    /// (STEP-53).
    pub(super) held: HashSet<usize>,
    /// Where it stands then, or the reason to stop.
    pub(super) stands: Result<Vec<(usize, Since)>, &'static str>,
}

/// The innermost form around two nodes, of which the first stands before the second and not around it.
fn around(version: &Version<'_>, first: usize, second: usize) -> usize {
    let mut at = first;
    while second >= version.side.scoped.ends[at] {
        at = version
            .side
            .tree
            .parent(at)
            .expect("a sequence stands around");
    }
    at
}

fn is_in(version: &Version<'_>, node: usize, form: usize) -> bool {
    (form..version.side.scoped.ends[form]).contains(&node)
}

/// The number of all that stands before each node of a sequence. The text is that of the program in which a `|>` is the
/// call that it stands for (REWRITE-02, ADR-0134). To the model, what a chain writes into a stage stands before that, as
/// it does in the program itself.
fn all_before(
    version: &Version<'_>,
    sequence: usize,
    numbers: &mut HashMap<Before, usize>,
    as_the_model: bool,
) -> HashMap<usize, usize> {
    let tree = version.side.tree;
    let (mut deep, mut stages) = (HashMap::new(), HashMap::new());
    let mut nodes: Vec<usize> = (sequence..version.side.scoped.ends[sequence]).collect();
    for &node in &nodes {
        let around = tree.parent(node).and_then(|of| deep.get(&of));
        let depth: usize = around.map_or(0, |of| of + 1);
        let beside = stages.get(&node).map(|stage| deep[stage]);
        let is_around = as_the_model && tree.is_a_chain(node);
        deep.insert(node, beside.unwrap_or(depth) + usize::from(is_around));
        if let Some(value) = tree.value_of_a_stage(node).filter(|_| as_the_model) {
            stages.insert(value, node);
        }
    }
    if as_the_model {
        nodes.sort_by_key(|&node| tree.nodes()[node].range().start);
    }
    let mut before = HashMap::new();
    let (mut all, mut inside) = (0, 0..0);
    for node in nodes {
        before.insert(node, all);
        if inside.contains(&node) {
            continue;
        }
        // Where an `is` is the `match` that it stands for, both are one thing there (LIB-56).
        let is_one =
            version.is_as_a_match && version.side.asked(node).is_some_and(|of| of.is_an_is());
        if is_one {
            inside = node..version.side.scoped.ends[node];
        }
        let word = (is_one || tree.leaf(node).is_some()).then(|| version.code.whole[node]);
        let next = numbers.len() + 1;
        let one = (all, deep[&node], word, tree.bracket(node));
        all = *numbers.entry(one).or_insert(next);
    }
    before
}

/// For each step of a sequence what it is and what tells it from the others.
fn marked<'v>(
    version: &Version<'v>,
    steps: &[(usize, What)],
    before: &HashMap<usize, usize>,
) -> Vec<(usize, [Option<Mark<'v>>; 3])> {
    let tree: &'v Tree<'v> = version.side.tree;
    let code = &version.code.whole;
    let marks = |&(node, what): &(usize, What)| {
        let sort = match what {
            What::Waits => Sort::Waits,
            What::Lasts(_) => Sort::Lasts,
            What::Acts => Sort::Acts,
            What::Together => Sort::Together,
            What::Through => Sort::Through(tree.head(node)?),
            What::Asked | What::Unknown => return None,
        };
        let name = match version.side.scoped.roles[node] {
            Role::Waits(waiting) => waiting.name.map(|name| Mark::Name(code[name])),
            _ => None,
        };
        let by_code = Mark::Code(sort, code[node]);
        let marks = [name, Some(by_code), Some(Mark::Before(sort, before[&node]))];
        Some((node, marks))
    };
    steps.iter().filter_map(marks).collect()
}

/// The partners of the steps of two versions (STEP-34).
fn partners(versions: [Vec<(usize, [Option<Mark<'_>>; 3])>; 2]) -> Partners {
    let (mut partners, mut taken) = (HashMap::new(), HashSet::new());
    for k in 0..3 {
        let mut alike: HashMap<Mark<'_>, [Vec<usize>; 2]> = HashMap::new();
        for (side, of) in versions.iter().enumerate() {
            for (node, marks) in of {
                if let Some(mark) = marks[k] {
                    alike.entry(mark).or_default()[side].push(*node);
                }
            }
        }
        for [old, new] in alike.into_values() {
            if let (&[old], &[new]) = (&old[..], &new[..])
                && !partners.contains_key(&old)
                && taken.insert(new)
            {
                partners.insert(old, new);
            }
        }
    }
    partners
}

/// The actions, the waiting steps and those that last among these steps, each `do` taken apart.
fn leaves(version: &Version<'_>, steps: &[(usize, What)]) -> Vec<usize> {
    let tree = version.side.tree;
    let mut out = Vec::new();
    for &(node, what) in steps {
        if !matches!(what, What::Waits | What::Lasts(_) | What::Acts) {
            continue;
        }
        let mut todo = vec![node];
        while let Some(node) = todo.pop() {
            // The program's own `do` is a call like any other (LET-08, DEFOP-08).
            match (tree.head(node), &version.side.scoped.roles[node]) {
                (Some("do"), Role::Body { body, .. }) => todo.extend(body.iter().rev()),
                _ => out.push(node),
            }
        }
    }
    out
}

impl<'c, 'v> Both<'c, 'v> {
    pub(super) fn new(versions: [&'c Version<'v>; 2], nodes: [usize; 2]) -> Both<'c, 'v> {
        let steps = [OLD, NEW].map(|side| {
            let sequences = &versions[side].side.scoped.sequences;
            &sequences.all[sequences.number(nodes[side])].steps[..]
        });
        let found = |as_the_model: bool| {
            let mut numbers = HashMap::new();
            partners([OLD, NEW].map(|side| {
                let version = versions[side];
                let before = all_before(version, nodes[side], &mut numbers, as_the_model);
                marked(version, steps[side], &before)
            }))
        };
        let has_a_chain = |side: usize| {
            let tree = versions[side].side.tree;
            let mut all = nodes[side]..versions[side].side.scoped.ends[nodes[side]];
            all.any(|node| tree.is_a_chain(node))
        };
        Both {
            versions,
            nodes,
            steps,
            partners: found(false),
            of_the_model: [OLD, NEW].into_iter().any(has_a_chain).then(|| found(true)),
            leaves: [OLD, NEW].map(|side| leaves(versions[side], steps[side])),
        }
    }

    /// The step of the new version that is the partner of this one of the old version.
    pub(super) fn partner(&self, step: usize) -> Result<Option<usize>, &'static str> {
        let partner = self.partners.get(&step);
        match &self.of_the_model {
            Some(of) if of.get(&step) != partner => Err(FAULT),
            _ => Ok(partner.copied()),
        }
    }

    /// Where a sequence goes on that stands in the first `standing` of these steps, or that is over where there are none;
    /// the others are the parts of a `together`, or the last step, that are over. None where it begins anew.
    pub(super) fn way(
        &self,
        steps: &[(usize, Standing)],
        standing: usize,
    ) -> Result<Option<Way>, &'static str> {
        let new = self.versions[NEW];
        let is_over = standing == 0;
        let behind = if is_over { 0..steps.len() } else { 0..standing };
        let running = steps[behind.clone()].iter();
        let running = running.map(|&(node, _)| self.partner(node));
        let running = running.collect::<Result<Option<Vec<usize>>, _>>()?;
        let Some(running) = running else {
            return Ok(None);
        };
        if !self.stand_together(&running)
            || is_over && new.side.checked.never_ending.contains(&running[0])
        {
            return Ok(None);
        }
        let names = running.iter().flat_map(|&step| self.names_behind(step));
        let names: Vec<(usize, bool)> = names.collect();
        let needed = names.iter().filter(|(_, is_needed)| *is_needed);
        let is_counted = |&form: &usize| {
            let role = &new.side.scoped.roles[form];
            matches!(role, Role::Repeat { times: Some(_), .. })
        };
        let forms = running.iter().flat_map(|&step| self.around(NEW, step));
        let counted = forms.map(|(form, _)| form).filter(is_counted);
        let ended = if is_over { 0..0 } else { standing..steps.len() };
        let mut stands = self.parts_done(steps, behind.clone(), ended, &running);
        if let Ok(stands) = &mut stands {
            match behind.clone().max_by_key(|&k| steps[k].0) {
                // It goes on behind the partner of its last step (STEP-50).
                Some(last) if is_over => stands.push((running[0], Since::Last(vec![last]))),
                _ => stands.extend(behind.map(|k| (running[k], Since::As(k)))),
            }
        }
        Ok(Some(Way {
            needed: needed.map(|&(leaf, _)| leaf).collect(),
            held: names.iter().map(|&(leaf, _)| leaf).chain(counted).collect(),
            stands,
        }))
    }

    /// Whether a sequence can stand in all these steps of the new version at once: any two of them lie in two parts of a
    /// `together` (STEP-52).
    fn stand_together(&self, running: &[usize]) -> bool {
        let new = self.versions[NEW];
        let mut running = running.to_vec();
        running.sort_unstable();
        // The form around two of them is one of those around two neighbours.
        running.windows(2).all(|of| {
            let form = around(new, of[0], of[1]);
            matches!(new.side.scoped.roles[form], Role::Together(_))
        })
    }

    /// The leaves of the names that a sequence of the new version holds in this step, each with whether it must have
    /// the value already: that of a pattern, and that of a waiting step (STEP-35, STEP-48).
    fn names_behind(&self, step: usize) -> Vec<(usize, bool)> {
        let new = self.versions[NEW];
        let scoped = new.side.scoped;
        let mut out = Vec::new();
        for (form, inside) in self.around(NEW, step) {
            if scoped.sequences.what(form) != Some(What::Through) {
                continue;
            }
            let is_a_match = matches!(scoped.roles[form], Role::Match { .. });
            for &(leaf, expression) in scoped.sequences.names(form) {
                if is_a_match {
                    // The step lies in this branch.
                    if is_in(new, leaf, inside) {
                        out.push((leaf, true));
                    }
                } else if expression < step && !is_in(new, step, expression) {
                    let waits = matches!(scoped.roles[expression], Role::Waits(_));
                    out.push((leaf, waits));
                }
            }
        }
        out
    }

    /// The forms around a step in its sequence from inside out, the last one is that; each with the part of it in which
    /// the step lies.
    fn around(&self, side: usize, step: usize) -> impl Iterator<Item = (usize, usize)> {
        let tree = self.versions[side].side.tree;
        let (mut at, whole) = (step, self.nodes[side]);
        std::iter::from_fn(move || {
            if at == whole {
                return None;
            }
            let inside = at;
            at = tree.parent(at).expect("a sequence stands around");
            Some((at, inside))
        })
    }

    /// The leaves of a sequence in these nodes.
    fn leaves_in(&self, side: usize, nodes: Range<usize>) -> &[usize] {
        let leaves = &self.leaves[side];
        let [from, to] = [nodes.start, nodes.end].map(|to| leaves.partition_point(|&k| k < to));
        &leaves[from..to]
    }

    /// The parts of the new version, beside those the sequence stands in, that are not new, each with since when it has
    /// been over (STEP-55). Of these steps of the old version it stands in or behind those of `behind`, and those of
    /// `ended` are the parts that are over there.
    fn parts_done(
        &self,
        steps: &[(usize, Standing)],
        behind: Range<usize>,
        ended: Range<usize>,
        running: &[usize],
    ) -> Result<Vec<(usize, Since)>, &'static str> {
        let [old, new] = self.versions;
        let within = |side: usize, node: usize| node..self.versions[side].side.scoped.ends[node];
        let mut sorted = running.to_vec();
        sorted.sort_unstable();
        let runs_in = |node: usize| {
            let nodes = within(NEW, node);
            let first = sorted.partition_point(|&step| step < nodes.start);
            sorted.get(first).is_some_and(|step| nodes.contains(step))
        };
        let mut parts = Vec::new();
        for &(node, _) in self.steps[NEW] {
            if let Role::Together(all) = &new.side.scoped.roles[node]
                && runs_in(node)
            {
                parts.extend(all.iter().copied().filter(|&part| !runs_in(part)));
            }
        }
        if parts.is_empty() {
            return Ok(Vec::new());
        }
        // What the old one has behind it, and by which of its steps.
        let mut over: Vec<(usize, usize)> = Vec::new();
        let mut places: HashMap<usize, usize> = HashMap::new();
        let mut note = |leaves: &[usize], by: usize| {
            for &node in leaves {
                match places.entry(node) {
                    Entry::Occupied(place) => over[*place.get()].1 = by,
                    Entry::Vacant(place) => {
                        place.insert(over.len());
                        over.push((node, by));
                    }
                }
            }
        };
        for by in ended.clone() {
            note(self.leaves_in(OLD, within(OLD, steps[by].0)), by);
        }
        // It ended when this step began, or earlier: all that comes before, but in another branch or part.
        for by in behind {
            let mut before = Vec::new();
            for (form, inside) in self.around(OLD, steps[by].0) {
                let role = &old.side.scoped.roles[form];
                if !matches!(
                    role,
                    Role::If { .. } | Role::Match { .. } | Role::Together(_)
                ) {
                    before.push(self.leaves_in(OLD, form..inside));
                }
            }
            for leaves in before.into_iter().rev() {
                note(leaves, by);
            }
        }
        // Of those with the same code the first one is taken.
        let mut alike: HashMap<u32, VecDeque<usize>> = HashMap::new();
        for (k, &(node, _)) in over.iter().enumerate() {
            let code = old.code.whole[node];
            alike.entry(code).or_default().push_back(k);
        }
        let mut is_left = vec![true; over.len()];
        let mut done: Vec<Option<Vec<usize>>> = Vec::new();
        for &part in &parts {
            let mut wanted: HashMap<u32, usize> = HashMap::new();
            for &node in self.leaves_in(NEW, within(NEW, part)) {
                *wanted.entry(new.code.whole[node]).or_default() += 1;
            }
            let there = |code: &u32| alike.get(code).map_or(0, VecDeque::len);
            if wanted.iter().any(|(code, &count)| there(code) < count) {
                done.push(None);
                continue;
            }
            let mut taken = Vec::new();
            for (code, count) in wanted {
                taken.extend(
                    alike
                        .get_mut(&code)
                        .into_iter()
                        .flat_map(|of| of.drain(..count)),
                );
            }
            for &k in &taken {
                is_left[k] = false;
            }
            let by: BTreeSet<usize> = taken.iter().map(|&k| over[k].1).collect();
            if by.iter().any(|&by| steps[by].1 == Standing::Lasting) {
                // The model knows no time of a step that lasts, and fails.
                return Err(FAULT);
            }
            done.push((!by.is_empty()).then(|| by.into_iter().collect()));
        }
        // Those that the swap has changed, counted from the first.
        let left = over.iter().zip(&is_left).filter(|(_, is_left)| **is_left);
        let left: BTreeSet<usize> = left.map(|((node, _), _)| *node).collect();
        let is_changed = |&k: &usize| left.range(within(OLD, steps[k].0)).next().is_some();
        let mut changed = ended.filter(is_changed);
        let done = parts.into_iter().zip(done).filter_map(|(part, by)| {
            let by = by.or_else(|| changed.next().map(|by| vec![by]))?;
            Some((part, Since::Last(by)))
        });
        Ok(done.collect())
    }
}
