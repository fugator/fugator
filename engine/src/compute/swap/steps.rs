//! Where a sequence goes on after a swap (STEP-34, STEP-35, STEP-42 to STEP-55): each step that it stands in has a
//! partner in the new version, and there it stands on; or it begins anew.

use std::collections::{BTreeSet, HashMap, HashSet};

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

/// A bracket or a leaf before a step: the number of all before that, how deep it stands, how far behind the head of a
/// stage of a `|>` its value stands, and what it is.
type Before = (usize, usize, usize, Option<u32>, Option<&'static str>);

/// A sequence of the old version and the one of the new version that takes it over.
pub(super) struct Both<'c, 'v> {
    versions: [&'c Version<'v>; 2],
    /// Their steps, in the order of the text.
    steps: [&'v [(usize, What)]; 2],
    /// The step of the new one for each of the old one that has a partner.
    pub(super) partners: HashMap<usize, usize>,
    /// The actions, the waiting steps and those that last, each `do` taken apart (STEP-55).
    leaves: [Vec<usize>; 2],
}

/// Where a lane of a sequence stands: the steps, or the last one and the parts of a `together` that are over.
pub(super) type Stands = Vec<(usize, Standing)>;

/// What becomes of a lane.
pub(super) enum Fate {
    /// It begins anew.
    Lost,
    /// It would go on, but the new sequence is behind the bindings of these names, whose leaves these are, and cannot
    /// compute them now (STEP-35, STEP-48).
    Without(Vec<usize>),
    GoesOn {
        /// How it stands in the steps of the new version.
        stands: Stands,
        /// Those that are the partners of the ones it stood in.
        running: Vec<usize>,
    },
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

/// For each step of a sequence what it is and what tells it from the others.
fn marked<'v>(
    version: &Version<'v>,
    sequence: usize,
    steps: &[(usize, What)],
    numbers: &mut HashMap<Before, usize>,
) -> Vec<(usize, [Option<Mark<'v>>; 3])> {
    let tree: &'v Tree<'v> = version.side.tree;
    let code = &version.code.whole;
    let wanted: HashSet<usize> = steps.iter().map(|&(node, _)| node).collect();
    let (mut before, mut deep) = (HashMap::new(), HashMap::new());
    let mut all = 0;
    let within = sequence..version.side.scoped.ends[sequence];
    for (node, &word) in within.clone().zip(&code[within]) {
        if wanted.contains(&node) {
            before.insert(node, all);
        }
        let around = tree.parent(node).and_then(|of| deep.get(&of));
        let depth = around.map_or(0, |of| of + 1);
        deep.insert(node, depth);
        let word = tree.leaf(node).map(|_| word);
        let value = tree.value_of_a_stage(node).map_or(0, |value| value - node);
        let next = numbers.len() + 1;
        let one = (all, depth, value, word, tree.bracket(node));
        all = *numbers.entry(one).or_insert(next);
    }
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
            match tree.head(node) {
                Some("do") => todo.extend(tree.children(node)[1..].iter().rev()),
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
        let marked =
            [OLD, NEW].map(|side| marked(versions[side], nodes[side], steps[side], &mut numbers));
        let (mut partners, mut taken) = (HashMap::new(), HashSet::new());
        for k in 0..3 {
            let mut alike: HashMap<Mark<'v>, [Vec<usize>; 2]> = HashMap::new();
            for (side, of) in marked.iter().enumerate() {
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
        Both {
            versions,
            steps,
            partners,
            leaves: [OLD, NEW].map(|side| leaves(versions[side], steps[side])),
        }
    }

    /// What becomes of a lane that stands in these steps, or whose sequence is over, if there are none; `ended` are the
    /// parts of a `together`, or the last step, that are over. Which names of the new version it has, `is_known` says.
    pub(super) fn fate(
        &self,
        stands: &[(usize, Standing)],
        ended: &[(usize, i128)],
        is_known: impl Fn(usize) -> bool,
    ) -> Result<Fate, &'static str> {
        let new = self.versions[NEW];
        let behind: Stands = match stands {
            [] => ended
                .iter()
                .map(|&(node, since)| (node, Standing::Over(since)))
                .collect(),
            _ => stands.to_vec(),
        };
        let partners = behind.iter().map(|(node, _)| self.partners.get(node));
        let Some(running) = partners.map(|of| of.copied()).collect::<Option<Vec<_>>>() else {
            return Ok(Fate::Lost);
        };
        if !self.stand_together(&running)
            || stands.is_empty() && new.side.checked.never_ending.contains(&running[0])
        {
            return Ok(Fate::Lost);
        }
        let names = running.iter().flat_map(|&step| self.names_behind(step));
        let missing = names.filter(|&(leaf, is_needed)| is_needed && !is_known(leaf));
        let missing: BTreeSet<usize> = missing.map(|(leaf, _)| leaf).collect();
        if !missing.is_empty() {
            return Ok(Fate::Without(missing.into_iter().collect()));
        }
        let parts = if stands.is_empty() { &[] } else { ended };
        let mut out = self.parts_done(&behind, parts, &running)?;
        match ended.iter().max() {
            // It goes on behind the partner of its last step (STEP-50).
            Some(&(_, since)) if stands.is_empty() => out.push((running[0], Standing::Over(since))),
            _ => {
                let stands = stands.iter().zip(&running);
                out.extend(stands.map(|(&(_, standing), &step)| (step, standing)));
            }
        }
        Ok(Fate::GoesOn {
            stands: out,
            running,
        })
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
    pub(super) fn names_behind(&self, step: usize) -> Vec<(usize, bool)> {
        let new = self.versions[NEW];
        let scoped = new.side.scoped;
        let mut out = Vec::new();
        for &(form, what) in self.steps[NEW] {
            if what != What::Through || !is_in(new, step, form) {
                continue;
            }
            for &(leaf, expression) in scoped.sequences.names(form) {
                match &scoped.roles[form] {
                    Role::Match { branches, .. } => {
                        let is_there = |&&branch: &&usize| {
                            is_in(new, step, branch) && is_in(new, leaf, branch)
                        };
                        if branches.iter().any(|branch| is_there(&branch)) {
                            out.push((leaf, true));
                        }
                    }
                    _ if expression < step && !is_in(new, step, expression) => {
                        let waits = matches!(scoped.roles[expression], Role::Waits(_));
                        out.push((leaf, waits));
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// Whether this `repeat` with `:times` of the new version stands around one of these steps (STEP-53).
    pub(super) fn repeats(&self, repeat: usize, running: &[usize]) -> bool {
        let new = self.versions[NEW];
        let is_counted = matches!(
            new.side.scoped.roles[repeat],
            Role::Repeat { times: Some(_), .. }
        );
        is_counted && running.iter().any(|&step| is_in(new, step, repeat))
    }

    /// The parts of the new version, beside those the sequence stands in, that are not new, each with how long it has
    /// been over (STEP-55). `behind` are the steps it stands in or behind in the old version, and `ended` the parts
    /// that are over there.
    fn parts_done(
        &self,
        behind: &[(usize, Standing)],
        ended: &[(usize, i128)],
        running: &[usize],
    ) -> Result<Stands, &'static str> {
        let [old, new] = self.versions;
        let runs_in = |node: usize| running.iter().any(|&step| is_in(new, step, node));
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
        // What the old one has behind it, and since when.
        let mut over: Vec<(usize, Standing)> = Vec::new();
        let mut note = |node: usize, since: Standing| match over.iter_mut().find(|of| of.0 == node)
        {
            Some(of) => of.1 = since,
            None => over.push((node, since)),
        };
        for &(part, since) in ended {
            let leaves = self.leaves[OLD].iter();
            for &node in leaves.filter(|&&node| is_in(old, node, part)) {
                note(node, Standing::Over(since));
            }
        }
        // It ended when this step began, or earlier.
        for &(step, since) in behind {
            let leaves = self.leaves[OLD].iter();
            for &node in leaves.filter(|&&node| self.is_before(node, step)) {
                note(node, since);
            }
        }
        let mut done: Vec<Option<Standing>> = Vec::new();
        for &part in &parts {
            let mut taken: Vec<usize> = Vec::new();
            let leaves = self.leaves[NEW].iter();
            let mut leaves = leaves.filter(|&&node| is_in(new, node, part));
            let is_done = leaves.all(|&node| {
                let code = new.code.whole[node];
                let mut found = over.iter().map(|of| of.0);
                let found = found.find(|k| !taken.contains(k) && old.code.whole[*k] == code);
                taken.extend(found);
                found.is_some()
            });
            if !is_done {
                done.push(None);
                continue;
            }
            let mut since: Option<i128> = None;
            for &node in &taken {
                let of = over.iter().position(|of| of.0 == node);
                let of = over.remove(of.expect("it has been found"));
                let (Standing::Since(ago) | Standing::Over(ago)) = of.1 else {
                    // The model knows no time of a step that lasts, and fails.
                    return Err(FAULT);
                };
                since = Some(since.map_or(ago, |since| since.min(ago)));
            }
            done.push(since.map(Standing::Over));
        }
        // Those that the swap has changed, counted from the first.
        let is_changed = |part: usize| over.iter().any(|&(node, _)| is_in(old, node, part));
        let mut changed = ended.iter().filter(|&&(part, _)| is_changed(part));
        let done = parts.into_iter().zip(done).filter_map(|(part, since)| {
            let since = since.or_else(|| changed.next().map(|&(_, since)| Standing::Over(since)));
            Some((part, since?))
        });
        Ok(done.collect())
    }

    /// Whether a sequence of the old version that stands in the second step has the first one behind it: it comes before,
    /// and in no other branch or part.
    fn is_before(&self, node: usize, step: usize) -> bool {
        let old = self.versions[OLD];
        node < step
            && !matches!(
                old.side.scoped.roles[around(old, node, step)],
                Role::If { .. } | Role::Match { .. } | Role::Together(_)
            )
    }
}
