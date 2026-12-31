//! The names in the texts that a swap compares, as hints give them (SWAP-46). A name that both versions have and no hint
//! names is itself. Two others are the same if by a hint both name the same, or what has just the value of that. So the
//! code of a version is another one in each pair of bodies, by the hints that can be seen from there.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use super::code::Code;
use super::forms::{Version, VersionOf};
use super::guide::{Reads, Seen, WHOLE};
use super::hints::{By, Into, Start};
use super::wander::Left;
use super::{NEW, NO_CALL, OLD, Swap};
use crate::scope::Role;

/// The hints that name something for the names in a text: in each version what, seen from its body.
type Near = [Option<Seen>; 2];

/// Where a value is computed, and the binding of a name that has none.
type End = ((usize, usize), Option<usize>);

/// The code of a version for each set of names that hints give in a run of an operator.
pub(super) type OfRuns = HashMap<(usize, Vec<(usize, String)>), Arc<Code>>;

/// The numbers of some hints: two have the same one where in one of the two versions the same value lies behind both.
struct Numbered {
    /// What each names in a version, with its value and its number.
    named: [Vec<(Seen, End, usize)>; 2],
    /// What sets these numbers apart from others.
    of: String,
}

impl<'v> Swap<'v, '_> {
    /// The two versions as they are compared in this part.
    pub(super) fn read_in(&mut self, part: usize) -> Reads<'v> {
        if self.guides.are_none() {
            return self.plain.clone();
        }
        let of = Rc::clone(&self.guides.parts[part]);
        let homes = self.homes_of(part);
        let key = (of.context, homes);
        if let Some(known) = self.guides.read.get(&key) {
            return known.clone();
        }
        let near = self.guides.contexts[of.context].near.clone();
        let numbered = self.all_numbered(homes, &near);
        let mut apart: [Vec<usize>; 2] = Default::default();
        let versions = [OLD, NEW].map(|side| {
            let others = self.names_without_hints(NEW - side, &near);
            let mut told = HashMap::new();
            for (k, (homes_of, of)) in numbered.iter().enumerate() {
                // In the body of the pair all hints that can be seen from there count, and nothing else.
                if k > 0 && homes_of[side] == homes[side] {
                    continue;
                }
                self.tells(side, homes_of[side], (of, &[]), &others, &mut told);
                self.sets_apart(side, of, &others, &mut apart[side]);
            }
            // The two before are the one that only the island tells.
            let number = self.guides.read.len() + 2;
            let hints = Rc::clone(&self.guides.hints);
            let left = (!hints.kin.left[side].is_empty()).then(|| {
                let mut told = told.clone();
                self.tells_the_operators(side, &mut told, &hints.kin.left[side]);
                self.plain.versions[side].code_with(self.codes, &told)
            });
            self.tells_the_operators(side, &mut told, &Left::default());
            let version = self.told_as(side, &told, number);
            VersionOf { left, ..version }
        });
        let reads = Reads {
            versions: Rc::new(versions),
            apart: Rc::new(apart),
        };
        self.guides.read.insert(key, reads.clone());
        reads
    }

    /// Where the texts of the two bodies stand in which this part lies.
    fn homes_of(&self, part: usize) -> [Start; 2] {
        let of = &self.guides.parts[part];
        [OLD, NEW].map(|side| {
            let innermost = self.ways[side].calls.innermost(of.calls[side]);
            innermost.map_or(self.guides.island[side], |(call, _)| {
                let defop = self.versions[side].side.operator_at(call);
                Start::Defop(defop.expect("the calls are those of operators"))
            })
        })
    }

    fn told_as(
        &mut self,
        side: usize,
        told: &HashMap<usize, String>,
        number: usize,
    ) -> Version<'v> {
        let version = &self.plain.versions[side];
        match told.is_empty() {
            true => version.clone(),
            false => version.told_as(self.codes, told, number),
        }
    }

    /// The two versions as the model compares what gives a pool its places: with the names that hints give in the body of
    /// the island, and those in an operator as they are written.
    pub(super) fn as_in_the_island(&mut self) -> Rc<[Version<'v>; 2]> {
        if self.guides.are_none() {
            return Rc::clone(&self.plain.versions);
        }
        if let Some(known) = &self.guides.seen {
            return Rc::clone(known);
        }
        let near = self.guides.contexts[self.guides.parts[WHOLE].context]
            .near
            .clone();
        let of = self.numbered(&near, String::new());
        let versions = [OLD, NEW].map(|side| {
            let others = self.names_without_hints(NEW - side, &near);
            let mut told = HashMap::new();
            self.tells(
                side,
                self.guides.island[side],
                (&of, &[]),
                &others,
                &mut told,
            );
            self.tells_the_operators(side, &mut told, &Left::default());
            self.told_as(side, &told, 1)
        });
        let versions = Rc::new(versions);
        self.guides.seen = Some(Rc::clone(&versions));
        versions
    }

    /// The hints that can be seen from two bodies that begin so, and then those that begin in each operator.
    fn all_numbered(&mut self, homes: [Start; 2], near: &[Near]) -> Vec<([Start; 2], Numbered)> {
        let mut out = vec![(homes, self.numbered(near, String::new()))];
        let hints = Rc::clone(&self.guides.hints);
        let mut starts: Vec<[Start; 2]> = Vec::new();
        for of in &hints.moves {
            if matches!(of.starts[OLD], Start::Defop(_)) && !starts.contains(&of.starts) {
                starts.push(of.starts);
            }
        }
        for (k, &starts) in starts.iter().enumerate() {
            let moves = hints.moves.iter().enumerate();
            let begun = moves.filter(|(_, of)| of.starts == starts);
            let begun = begun.map(|(of, _)| [Some(Seen { of, gone: 0 }); 2]);
            let begun: Vec<Near> = begun.collect();
            out.push((starts, self.numbered(&begun, format!(" {k}"))));
        }
        out
    }

    fn numbered(&mut self, near: &[Near], of: String) -> Numbered {
        let ends = [OLD, NEW].map(|side| {
            let ends = near.iter().map(|of| Some(self.end_of(side, of[side]?)));
            ends.collect::<Vec<_>>()
        });
        let mut numbers: Vec<usize> = (0..near.len()).collect();
        for ends in &ends {
            for i in 0..near.len() {
                for j in i + 1..near.len() {
                    if ends[i].is_some() && ends[i] == ends[j] {
                        let (to, from) = (numbers[i], numbers[j]);
                        let others = numbers.iter_mut().filter(|number| **number == from);
                        others.for_each(|number| *number = to);
                    }
                }
            }
        }
        let named = [OLD, NEW].map(|side| {
            let of = near.iter().zip(&ends[side]).zip(&numbers);
            let of = of.filter_map(|((of, end), &number)| Some((of[side]?, (*end)?, number)));
            of.collect()
        });
        Numbered { named, of }
    }

    /// The names of a version that no hint names, by the island or the operator in which each is bound.
    fn names_without_hints(
        &self,
        side: usize,
        near: &[Near],
    ) -> HashSet<(Option<Cow<'v, str>>, &'v str)> {
        let moves = self.guides.hints.moves.iter();
        let mut named: HashSet<usize> = moves.filter_map(|of| of.named[side].binding).collect();
        let near = near.iter().filter_map(|of| of[side]);
        named.extend(near.filter_map(|of| self.guides.named(side, of).binding));
        let of = self.versions[side].side;
        let bindings = of.scoped.bindings.iter().enumerate();
        let others = bindings.filter(|(k, _)| !named.contains(k));
        others
            .map(|(_, binding)| {
                let name = of.local(binding.name);
                (self.called(side, of.home(binding.name)), name)
            })
            .collect()
    }

    /// The name of an operator or of an island, as the new version has it; none for `main`.
    fn called(&self, side: usize, home: Start) -> Option<Cow<'v, str>> {
        let name = |side: usize, node: usize| self.versions[side].side.called(node);
        let scoped = |side: usize| self.versions[side].side.scoped;
        match home {
            Start::Main => None,
            Start::Island(k) => Some(name(side, scoped(side).outside.islands[k].node)),
            Start::Defop(k) => {
                let defop = |side: usize, k: usize| name(side, scoped(side).defops[k].node);
                Some(match self.guides.hints.goes_by(side, k) {
                    Some(By::New(k)) => defop(NEW, k),
                    Some(By::Sign(sign)) => sign.to_string().into(),
                    None => defop(side, k),
                })
            }
        }
    }

    /// Notes the names that these hints give the leaves of an island or an operator, where these calls lead there from the
    /// body in which they begin. What is told already stays.
    fn tells(
        &mut self,
        side: usize,
        home: Start,
        (of, calls): (&Numbered, &[usize]),
        others: &HashSet<(Option<Cow<'v, str>>, &'v str)>,
        told: &mut HashMap<usize, String>,
    ) {
        if of.named[side].is_empty() {
            return;
        }
        let version = self.versions[side].side;
        let ways = &mut self.ways[side].calls;
        let behind = calls
            .iter()
            .fold(NO_CALL, |all, &call| ways.within(all, call));
        for binding in 0..version.scoped.bindings.len() {
            let leaf = version.scoped.bindings[binding].name;
            let name = version.local(leaf);
            if version.home(leaf) != home || name == "_" {
                continue;
            }
            let is_named = |of: &&(Seen, End, usize)| {
                let left = self.guides.left(side, of.0).iter();
                let left = left.filter(|step| step.into == Into::Call);
                self.guides.named(side, of.0).binding == Some(binding)
                    && left.map(|step| step.node).eq(calls.iter().copied())
            };
            let mut number = of.named[side].iter().find(is_named).map(|of| of.2);
            if number.is_none() && !others.contains(&(self.called(side, home), name)) {
                let end = self.end_of_a_name(side, binding, behind);
                number = of.named[side].iter().find(|of| of.1 == end).map(|of| of.2);
            }
            let Some(number) = number else {
                continue;
            };
            let uses = self.versions[side].origins.uses(binding).iter().copied();
            for node in uses.chain([leaf]) {
                // No text of a program has a space before it. What stands behind a point stays.
                let fields = version.tree.fields(node);
                let name = || format!(" {number}{}.{fields}", of.of);
                told.entry(node).or_insert_with(name);
            }
        }
    }

    /// Notes the operators in whose code these hints name something from outside: the one that is called there only.
    fn sets_apart(
        &self,
        side: usize,
        of: &Numbered,
        others: &HashSet<(Option<Cow<'v, str>>, &'v str)>,
        apart: &mut Vec<usize>,
    ) {
        let version = self.versions[side].side;
        for &(seen, ((_, calls), _), _) in &of.named[side] {
            let mut steps = self.guides.left(side, seen).iter().rev();
            let call = steps.find(|step| step.into == Into::Call);
            if self.guides.named(side, seen).binding.is_some() {
                apart.extend(call.and_then(|step| version.operator_at(step.node)));
            }
            let Some((call, _)) = self.ways[side].calls.innermost(calls) else {
                continue;
            };
            let Some(defop) = version.operator_at(call) else {
                continue;
            };
            let home = Start::Defop(defop);
            let mut bindings = version.scoped.bindings.iter();
            let is_alone = bindings.any(|binding| {
                let name = version.local(binding.name);
                version.home(binding.name) == home
                    && !others.contains(&(self.called(side, home), name))
            });
            apart.extend(is_alone.then_some(defop));
        }
    }

    /// Notes the names of what is the same under two names (SWAP-43, SWAP-70, SWAP-71), but for these.
    fn tells_the_operators(&self, side: usize, told: &mut HashMap<usize, String>, but_for: &Left) {
        let version = self.versions[side].side;
        let hints = &self.guides.hints;
        if hints.kin.has_words() {
            let locals = version.locals();
            let nodes = (0..version.scoped.roles.len()).filter(|node| !locals.contains(node));
            told.extend(
                nodes
                    .filter_map(|node| Some((node, hints.kin.word(version, side, node, but_for)?))),
            );
        }
        let name = |defop: usize| {
            let new = self.versions[NEW].side;
            new.called(new.scoped.defops[defop].node)
        };
        let defops = 0..version.scoped.defops.len();
        let same = defops.filter_map(|defop| {
            // No name of a program has a space before it, and one that goes by its own stands as it is written.
            let said = match (but_for.operators.get(&defop), hints.goes_by(side, defop)?) {
                (_, By::New(new)) => Ok(format!(" {}", name(new))),
                (Some(own), By::Sign(_)) => Err(own),
                (None, By::Sign(sign)) => Ok(format!(" {sign}")),
            };
            Some((defop, said))
        });
        let same: HashMap<usize, Result<String, &String>> = same.collect();
        if same.is_empty() {
            return;
        }
        let word = |leaf: usize, said: &Result<String, &String>| match said {
            Ok(said) => said.clone(),
            Err(own) => version
                .tree
                .word_as_code(leaf, own.as_str().into())
                .into_owned(),
        };
        for (&defop, said) in &same {
            let node = version.scoped.defops[defop].node;
            let leaf = version.tree.children(node)[1];
            told.insert(leaf, word(leaf, said));
        }
        for (node, role) in version.scoped.roles.iter().enumerate() {
            let (leaf, defop) = match role {
                Role::Call { defop, .. } => (version.tree.children(node)[0], defop),
                Role::Bare { defop, .. } => (node, defop),
                _ => continue,
            };
            if let Some(said) = same.get(defop) {
                told.insert(leaf, word(leaf, said));
            }
        }
    }

    /// The names that hints give in the operator of the innermost of these calls, as they are seen from the body of the
    /// island: only where they are others than in the other calls of it, and [`Reads`] does not have them.
    pub(super) fn told_behind(&mut self, side: usize, calls: usize) -> HashMap<usize, String> {
        let mut told = HashMap::new();
        let version = self.versions[side].side;
        let calls = self.ways[side].calls.seen_from_outside(calls);
        let home = calls.last().and_then(|&call| version.operator_at(call));
        if let Some(home) = home.filter(|home| self.apart[side].contains(home)) {
            self.tells_a_run(side, WHOLE, (home, &calls), &mut told);
        }
        told
    }

    /// The code of a version, as it is seen from this part of a body where these calls lead from there to a run of this
    /// operator: for the text of that alone. Runs in which hints give the same names have the same code.
    pub(super) fn code_of_a_run(
        &mut self,
        side: usize,
        part: usize,
        run: (usize, &[usize]),
        known: &mut OfRuns,
    ) -> Arc<Code> {
        let mut told = HashMap::new();
        self.tells_a_run(side, part, run, &mut told);
        let mut names: Vec<_> = told.clone().into_iter().collect();
        names.sort_unstable();
        let of = known.entry((side, names)).or_insert_with(|| {
            self.tells_the_operators(side, &mut told, &Left::default());
            self.plain.versions[side].code_with(self.codes, &told)
        });
        Arc::clone(of)
    }

    /// Notes the names that hints give in this operator, where these calls lead from this part of a body to a run of it.
    fn tells_a_run(
        &mut self,
        side: usize,
        part: usize,
        (defop, calls): (usize, &[usize]),
        told: &mut HashMap<usize, String>,
    ) {
        let version = self.versions[side].side;
        let near = self.guides.contexts[self.guides.parts[part].context]
            .near
            .clone();
        let numbered = self.all_numbered(self.homes_of(part), &near);
        let others = self.names_without_hints(NEW - side, &near);
        let (whole, begun) = numbered.split_first().expect("those of the body");
        let home = Start::Defop(defop);
        self.tells(side, home, (&whole.1, calls), &others, told);
        for (k, &call) in calls.iter().enumerate() {
            let begins = version.operator_at(call).map(Start::Defop);
            for (_, of) in begun
                .iter()
                .filter(|(starts, _)| Some(starts[side]) == begins)
            {
                self.tells(side, home, (of, &calls[k + 1..]), &others, told);
            }
        }
    }
}
