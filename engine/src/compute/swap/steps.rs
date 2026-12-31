//! Where a sequence goes on after a swap (STEP-34, STEP-35, STEP-42 to STEP-55, STEP-61): each step that it stands in has a
//! partner in the new version, and there it stands on; or it begins anew.

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::ops::Range;

use super::forms::Version;
use super::{NEW, OLD};
use crate::compute::cells::Standing;
use crate::read::Tree;
use crate::scope::{Role, What};

/// What a step is to the ones that it may be paired with (STEP-42).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Sort<'v> {
    Waits,
    Lasts,
    Acts,
    Asked,
    Together,
    /// A hole, or what is like one.
    Unknown,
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
    /// The actions, the waiting steps, those that last and the holes, each `do` taken apart, in the order of the text
    /// (STEP-55).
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
    /// Where it stands then.
    pub(super) stands: Vec<(usize, Since)>,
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
/// call that it stands for (REWRITE-02, ADR-0134).
fn all_before(
    version: &Version<'_>,
    sequence: usize,
    numbers: &mut HashMap<Before, usize>,
) -> HashMap<usize, usize> {
    let tree = version.side.tree;
    let mut deep: HashMap<usize, usize> = HashMap::new();
    let nodes = sequence..version.side.scoped.ends[sequence];
    for node in nodes.clone() {
        let around = tree.parent(node).and_then(|of| deep.get(&of));
        deep.insert(node, around.map_or(0, |of| of + 1));
    }
    let mut before = HashMap::new();
    let mut all = 0;
    for node in nodes {
        before.insert(node, all);
        let word = tree.leaf(node).map(|_| version.code.whole[node]);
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
            What::Asked => Sort::Asked,
            What::Unknown => Sort::Unknown,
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
    // A hole with what fills it, whatever that is (STEP-56).
    let [old, new] = &versions;
    for &(hole, [.., mark]) in old {
        let Some(Mark::Before(Sort::Unknown, before)) = mark else {
            continue;
        };
        let fills =
            |mark: Option<Mark<'_>>| matches!(mark, Some(Mark::Before(_, of)) if of == before);
        if let Some(&(there, _)) = new.iter().rfind(|(_, [.., mark])| fills(*mark)) {
            partners.insert(hole, there);
            taken.insert(there);
        }
    }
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

/// The actions, the waiting steps, those that last and the holes among these steps, each `do` taken apart.
fn leaves(version: &Version<'_>, steps: &[(usize, What)]) -> Vec<usize> {
    let tree = version.side.tree;
    let mut out = Vec::new();
    for &(node, what) in steps {
        if !matches!(
            what,
            What::Waits | What::Lasts(_) | What::Acts | What::Unknown
        ) {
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
        let mut numbers = HashMap::new();
        let partners = partners([OLD, NEW].map(|side| {
            let version = versions[side];
            let before = all_before(version, nodes[side], &mut numbers);
            marked(version, steps[side], &before)
        }));
        Both {
            versions,
            nodes,
            steps,
            partners,
            leaves: [OLD, NEW].map(|side| leaves(versions[side], steps[side])),
        }
    }

    /// The step of the new version that is the partner of this one of the old version.
    pub(super) fn partner(&self, step: usize) -> Option<usize> {
        self.partners.get(&step).copied()
    }

    /// Where a sequence goes on that stands in the first `standing` of these steps, or that is over where there are none;
    /// the others are the parts of a `together`, or the last step, that are over. None where it begins anew.
    pub(super) fn way(&self, steps: &[(usize, Standing)], standing: usize) -> Option<Way> {
        let new = self.versions[NEW];
        let is_over = standing == 0;
        let behind = if is_over { 0..steps.len() } else { 0..standing };
        let running = steps[behind.clone()].iter();
        let running = running.map(|&(node, _)| self.partner(node));
        let running: Vec<usize> = running.collect::<Option<_>>()?;
        let checked = new.side.checked;
        if !self.stand_together(&running)
            || is_over && checked.never_ending.contains(&running[0])
            || checked.with_values.contains(&self.nodes[NEW]) && self.may_end(&running)
        {
            return None;
        }
        let mut stands = steps[..standing].iter().zip(&running);
        if stands.any(|(&(old, _), &new)| self.happens_twice(old, new)) {
            return None;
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
        match behind.clone().max_by_key(|&k| steps[k].0) {
            // It goes on behind the partner of its last step (STEP-50).
            Some(last) if is_over => stands.push((running[0], Since::Last(vec![last]))),
            _ => stands.extend(behind.map(|k| (running[k], Since::As(k)))),
        }
        Some(Way {
            needed: needed.map(|&(leaf, _)| leaf).collect(),
            held: names.iter().map(|&(leaf, _)| leaf).chain(counted).collect(),
            stands,
        })
    }

    /// Whether the sequence of the new version can come to an end from these steps (STEP-59).
    fn may_end(&self, running: &[usize]) -> bool {
        let side = &self.versions[NEW].side;
        let Role::Sequence(steps) = &side.scoped.roles[self.nodes[NEW]] else {
            unreachable!("a sequence")
        };
        let stays = &side.checked.staying;
        side.scoped.may_end(side.tree, steps, running, stays)
    }

    /// Whether something that a sequence in this step of the old version has done would happen again in the new one, where it
    /// goes on in this one (STEP-61): the partner lies in an action, which waits as a whole. What stands before that
    /// action with the same text is counted first.
    fn happens_twice(&self, old: usize, new: usize) -> bool {
        let [before, now] = self.versions;
        let mut actions = self.steps[NEW].iter();
        let whole = actions.find(|&&(node, what)| {
            matches!(what, What::Acts | What::Unknown) && is_in(now, new, node)
        });
        let Some(&(whole, _)) = whole else {
            return false;
        };
        let mut done: HashMap<u32, usize> = HashMap::new();
        for &leaf in self.leaves_before(OLD, old).into_iter().flatten() {
            *done.entry(before.code.whole[leaf]).or_default() += 1;
        }
        for &leaf in self.leaves_before(NEW, whole).into_iter().flatten() {
            if let Some(count) = done.get_mut(&now.code.whole[leaf]) {
                *count = count.saturating_sub(1);
            }
        }
        let nodes = whole..now.side.scoped.ends[whole];
        let mut inside = self.leaves_in(NEW, nodes).iter();
        inside.any(|&leaf| {
            done.get(&now.code.whole[leaf])
                .is_some_and(|&count| count > 0)
        })
    }

    /// The leaves that a sequence in this step has behind it, in the order of the text: all that comes before, but in another
    /// branch or part.
    fn leaves_before(&self, side: usize, step: usize) -> Vec<&[usize]> {
        let mut before = Vec::new();
        for (form, inside) in self.around(side, step) {
            let role = &self.versions[side].side.scoped.roles[form];
            if !matches!(
                role,
                Role::If { .. } | Role::Match { .. } | Role::Together(_)
            ) {
                before.push(self.leaves_in(side, form..inside));
            }
        }
        before.reverse();
        before
    }

    /// Whether a sequence can stand in all these steps of the new version at once: any two of them lie in two parts of a
    /// `together`, so none of them is a `together` in which another lies (STEP-52).
    fn stand_together(&self, running: &[usize]) -> bool {
        let new = self.versions[NEW];
        let mut running = running.to_vec();
        running.sort_unstable();
        // The form around two of them is one of those around two neighbours.
        running.windows(2).all(|of| {
            let form = around(new, of[0], of[1]);
            form != of[0] && matches!(new.side.scoped.roles[form], Role::Together(_))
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
    ) -> Vec<(usize, Since)> {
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
            return Vec::new();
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
            for leaves in self.leaves_before(OLD, steps[by].0) {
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
        done.collect()
    }
}
