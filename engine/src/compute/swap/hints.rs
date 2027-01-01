//! What the hints for a swap name in its two versions (SWAP-35 to SWAP-50). A place that a hint writes begins in the body
//! of an island or of a `defop` (SWAP-38). What it names there is a binding, else a call or a form, else a branch, and
//! where none of these is there, something behind a call of a `defop` or in the elements of a `for-each` (SWAP-42).

use std::collections::{HashMap, HashSet};

use super::body::{Body, Branches, Led, Part, Walker};
use super::wander::Kin;
use super::{NEW, OLD, Side};
use crate::module;
use crate::moved::{self, Branch, Key, Segment};
use crate::part::HINTS;
use crate::read::Tree;
use crate::scope::Role;

/// Where a place begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Start {
    Main,
    /// This one of the islands of its version.
    Island(usize),
    /// This one of its operators, a `defop`.
    Defop(usize),
}

/// A step on the way to what a hint names: into this call of a `defop`, or into the elements of this `for-each`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Step {
    pub(super) node: usize,
    pub(super) into: Into,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Into {
    Call,
    /// SWAP-49.
    EachElement,
    Element(Key),
}

/// What a hint names in one version.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Named {
    /// The way from the body where its place begins to the one where it stands.
    pub(super) way: Vec<Step>,
    /// The binding whose name it is.
    pub(super) binding: Option<usize>,
    /// Its expression: what a `let` binds to the name, or the call, the form or the branch itself.
    pub(super) node: Option<usize>,
    pub(super) is_a_branch: bool,
}

/// A hint: what it names in the old version and in the new one.
#[derive(Clone, Debug)]
pub(super) struct Move {
    pub(super) starts: [Start; 2],
    pub(super) named: [Named; 2],
}

/// The name by which an operator goes where that is not its own.
#[derive(Clone, Copy, Debug)]
pub(super) enum By<'h> {
    /// The one of this operator of the new version (SWAP-43).
    New(usize),
    /// This sign, which no name of a program is ([`Kin`]).
    Sign(&'h str),
}

/// The hints of a new version for its swap with an old one.
#[derive(Clone, Debug, Default)]
pub(crate) struct Hints {
    /// What lies in something else that a hint names comes before that (SWAP-37).
    pub(super) moves: Vec<Move>,
    /// The operators that are the same under two names (SWAP-43), by their numbers.
    pub(super) same: Vec<[usize; 2]>,
    /// Those that have wandered to another module (SWAP-71).
    pub(super) kin: Kin,
}

/// What the hints of a new version say of its swap with an old one.
#[derive(Default)]
pub(crate) struct Said {
    pub(crate) hints: Hints,
    /// The hints without any effect (SWAP-45), by their nodes.
    pub(crate) idle: Vec<usize>,
    /// Those that stand in the old version already, which has taken them (SWAP-44, SWAP-48).
    pub(crate) old: Vec<usize>,
}

/// Where something stands in its body, as a hint writes it: the branches around it, and the outermost binding in whose
/// expression it is, with its own name or the head of the form.
struct Spotted<'v> {
    branches: usize,
    outer: Option<&'v str>,
    name: Option<&'v str>,
}

/// What a place can name in one body, each in reading order.
#[derive(Default)]
struct Within<'v> {
    bindings: Vec<(Spotted<'v>, usize)>,
    /// The calls and the forms, and the bare names of operators.
    nodes: Vec<(Spotted<'v>, usize)>,
    branches: Vec<(Spotted<'v>, usize)>,
}

/// A body behind a step of a way, with the way there and the segments that are left for it.
type Behind<'v, 's, 't> = (Body<'v>, Vec<Step>, &'s [Segment<'t>]);

/// One version, in which places are looked for.
struct Version<'v> {
    side: Side<'v>,
    forms: HashMap<usize, Vec<usize>>,
    branches: Branches,
}

/// What a swap from the first of these versions to the second one is told by the hints of the second.
pub(crate) fn said(sides: [Side<'_>; 2]) -> Result<Said, &'static str> {
    let hints = |side: usize| {
        let tree = sides[side].tree;
        let tops = tree.tops().iter().copied();
        tops.filter(move |&top| moved::is_one(tree, top))
    };
    let mut out = Said::default();
    out.hints.kin = Kin::of(sides)?;
    if hints(NEW).next().is_none() {
        return Ok(out);
    }
    let taken: HashSet<String> = hints(OLD).map(|top| sides[OLD].tree.text(top)).collect();
    let mut versions = sides.map(Version::new);
    for top in hints(NEW) {
        if taken.contains(&sides[NEW].tree.text(top)) {
            out.old.push(top);
        } else if !out.hints.takes(&mut versions, top)? {
            out.idle.push(top);
        }
    }
    let tree = sides[OLD].tree;
    out.hints.moves.sort_by_key(|of| {
        let old = &of.named[OLD];
        let size = old.node.map_or(0, |node| tree.end(node) - node);
        let is_a_call = old.binding.is_none() && !old.is_a_branch;
        (usize::MAX - old.way.len(), size, !is_a_call)
    });
    Ok(out)
}

impl Step {
    /// Whether the way of a hint that goes this step goes this other one, too: that to each element goes to any (SWAP-49).
    pub(super) fn goes(&self, other: &Step) -> bool {
        let is_any = self.into == Into::EachElement && other.into != Into::Call;
        self.node == other.node && (is_any || self.into == other.into)
    }
}

impl Hints {
    /// Through how many calls the way of one of these leads at most.
    pub(super) fn longest(&self) -> usize {
        let named = self.moves.iter().flat_map(|of| &of.named);
        let calls = named.map(|of| of.way.iter().filter(|step| step.into == Into::Call).count());
        calls.max().unwrap_or(0)
    }

    /// The keys of the elements that they name, each once.
    pub(super) fn keys(&self) -> Vec<Key> {
        let mut out = Vec::new();
        let steps = (self.moves.iter()).flat_map(|of| of.named.iter().flat_map(|of| &of.way));
        for step in steps {
            if let Into::Element(key) = &step.into
                && !out.contains(key)
            {
                out.push(key.clone());
            }
        }
        out
    }

    pub(crate) fn are_none(&self) -> bool {
        self.moves.is_empty() && self.same.is_empty() && self.kin.is_empty()
    }

    /// By which name this operator goes, where that is another name than its own: what a hint says of it comes first.
    pub(super) fn goes_by(&self, side: usize, defop: usize) -> Option<By<'_>> {
        let said = self.same.iter().find(|of| of[side] == defop);
        let sign = || self.kin.alike[side].get(&defop).map(|sign| By::Sign(sign));
        said.map(|of| By::New(of[NEW])).or_else(sign)
    }

    /// Whether the hint at this node of the new version has an effect: then it is one of these.
    fn takes(&mut self, versions: &mut [Version<'_>; 2], top: usize) -> Result<bool, &'static str> {
        let tree = versions[NEW].side.tree;
        let inside = top..tree.end(top);
        // Whether `f/glow` names a `defop` of the module `f` in a place, no rule says.
        let mut names = inside.filter_map(|node| tree.name(node));
        if names.any(|name| name.trim_matches('/').contains('/')) {
            return Err(HINTS);
        }
        let mut found = Vec::new();
        for (version, &place) in versions.iter_mut().zip(&tree.children(top)[1..]) {
            let place = moved::named(tree, place).expect("the hint is written as one");
            let mut hits = Vec::new();
            for start in version.starts(place.start) {
                if place.segments.is_empty() {
                    hits.push((start, None));
                    continue;
                }
                let named = version.named(start, &place.segments)?;
                hits.extend(named.into_iter().map(|named| (start, Some(named))));
            }
            let mut hits = hits.into_iter();
            let (Some(hit), None) = (hits.next(), hits.next()) else {
                return Ok(false);
            };
            found.push(hit);
        }
        let (Some((new, there)), Some((old, here))) = (found.pop(), found.pop()) else {
            unreachable!("a hint has two places")
        };
        let is_an_operator = |start: Start| matches!(start, Start::Defop(_));
        if is_an_operator(old) != is_an_operator(new) {
            return Ok(false);
        }
        let sides = [OLD, NEW].map(|side| versions[side].side);
        let is_the_same_island = || sides[OLD].island(old) == sides[NEW].island(new);
        match (here, there) {
            (Some(here), Some(there)) => {
                let loops = |of: &Named| {
                    let steps = of.way.iter();
                    steps.filter(|step| step.into == Into::EachElement).count()
                };
                if loops(&here) != loops(&there) {
                    return Ok(false);
                }
                if !is_an_operator(old) && !is_the_same_island() {
                    return Err(HINTS);
                }
                let of = Move {
                    starts: [old, new],
                    named: [here, there],
                };
                let is_named = |before: &Move| {
                    let is_one = |side: usize| sides[side].names_the_same([before, &of], side);
                    is_one(OLD) || is_one(NEW)
                };
                if self.moves.iter().any(is_named) {
                    return Ok(false);
                }
                self.moves.push(of);
                Ok(true)
            }
            (None, None) => {
                let (Start::Defop(old), Start::Defop(new)) = (old, new) else {
                    return Err(HINTS);
                };
                if self.same.iter().any(|&[a, b]| a == old || b == new) {
                    return Ok(false);
                }
                self.same.push([old, new]);
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

impl<'v> Side<'v> {
    /// The name of an island.
    fn island(&self, start: Start) -> Option<&'v str> {
        match start {
            Start::Main => Some("main"),
            Start::Island(k) => Some(&self.scoped.outside.islands[k].name),
            Start::Defop(_) => None,
        }
    }

    /// The operator that the call or the bare name at this node computes; none for a method.
    pub(super) fn operator_at(&self, node: usize) -> Option<usize> {
        match self.scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                self.is_a_defop(defop).then_some(defop)
            }
            _ => None,
        }
    }

    fn is_a_defop(&self, defop: usize) -> bool {
        self.tree.head(self.scoped.defops[defop].node) == Some("defop")
    }

    /// Whether two hints name the same in this version, in some instance or some element.
    fn names_the_same(&self, moves: [&Move; 2], side: usize) -> bool {
        let mut of = moves.map(|of| (of.starts[side], &of.named[side]));
        if of[0].1.way.len() < of[1].1.way.len() {
            of.reverse();
        }
        let [(mut start, far), (other, near)] = of;
        let cut = far.way.len() - near.way.len();
        if let Some(step) = cut.checked_sub(1).map(|last| &far.way[last]) {
            // The shorter way must begin in the `defop` that the longer one goes through.
            match (&step.into, self.operator_at(step.node)) {
                (Into::Call, Some(defop)) => start = Start::Defop(defop),
                _ => return false,
            }
        }
        let is_one = |(a, b): (&Step, &Step)| {
            let is_any = [a, b].iter().any(|step| step.into == Into::EachElement);
            a.node == b.node && (is_any || a.into == b.into)
        };
        start == other
            && far.way[cut..].iter().zip(&near.way).all(is_one)
            && (far.binding, far.node, far.is_a_branch)
                == (near.binding, near.node, near.is_a_branch)
    }
}

impl<'v> Version<'v> {
    fn new(side: Side<'v>) -> Self {
        Version {
            side,
            forms: super::bindings_of_forms(side),
            branches: Branches::default(),
        }
    }

    /// Where a place with this first name can begin (SWAP-38).
    fn starts(&self, name: &str) -> Vec<Start> {
        let Side { tree, scoped, .. } = self.side;
        let mut out = Vec::new();
        if name == "main" {
            out.push(Start::Main);
        }
        let mut islands = scoped.outside.islands.iter();
        out.extend(islands.position(|of| of.name == name).map(Start::Island));
        for (k, defop) in scoped.defops.iter().enumerate() {
            let is_it = |&leaf: &usize| tree.leaf(leaf).map(module::written) == Some(name);
            if self.side.is_a_defop(k) && tree.children(defop.node).get(1).is_some_and(is_it) {
                out.push(Start::Defop(k));
            }
        }
        out
    }

    /// The body in which such a place begins.
    fn body(&mut self, start: Start) -> Body<'v> {
        let Side { tree, scoped, .. } = self.side;
        let main;
        let (head, roots) = match start {
            Start::Main => {
                main = scoped.main(tree);
                (None, &main[..])
            }
            Start::Island(k) => {
                let island = &scoped.outside.islands[k];
                (Some(island.node), &island.body[..])
            }
            Start::Defop(k) => (None, std::slice::from_ref(&scoped.defops[k].node)),
        };
        self.walked(head, roots)
    }

    fn walked(&mut self, head: Option<usize>, roots: &[usize]) -> Body<'v> {
        let walker = Walker {
            side: self.side,
            forms: &self.forms,
            cells: &HashSet::new(),
            steps: None,
            branches: &mut self.branches,
            led: Led::default(),
        };
        walker.walk(head, roots, Part::Other)
    }

    /// What these segments name from there on.
    fn named(
        &mut self,
        start: Start,
        segments: &[Segment<'_>],
    ) -> Result<Vec<Named>, &'static str> {
        let body = self.body(start);
        let mut out = Vec::new();
        // The bodies in which it goes on, the next on top, each with the way there and the segments that are left.
        let mut todo = vec![(body, Vec::new(), segments)];
        while let Some((body, way, segments)) = todo.pop() {
            let within = self.within(&body);
            let found = self.stands_for(&within, segments);
            if !found.is_empty() {
                out.extend(found.into_iter().map(|of| Named {
                    way: way.clone(),
                    ..of
                }));
                continue;
            }
            let mut behind = Vec::new();
            for cut in 1..segments.len() {
                let (first, rest) = segments.split_at(cut);
                for node in self.meant(&within.nodes, first) {
                    behind.extend(self.behind(node, rest, &way)?);
                }
            }
            behind.reverse();
            todo.append(&mut behind);
        }
        Ok(out)
    }

    /// The body behind a call or in the elements of a `for-each`, with the way there and the segments left for it.
    fn behind<'s, 't>(
        &mut self,
        node: usize,
        segments: &'s [Segment<'t>],
        way: &[Step],
    ) -> Result<Option<Behind<'v, 's, 't>>, &'static str> {
        let scoped = self.side.scoped;
        let mut segments = segments;
        let (body, into) = match &scoped.roles[node] {
            _ if let Some(defop) = self.side.operator_at(node) => {
                (self.body(Start::Defop(defop)), Into::Call)
            }
            Role::ForEach { body, .. } => {
                let mut into = Into::EachElement;
                if let [Segment::Key(key), rest @ ..] = segments {
                    (into, segments) = (Into::Element(key.clone()), rest);
                }
                (self.walked(Some(node), body), into)
            }
            // What stands in a sequence, a place does not name yet.
            Role::Sequence(_) => return Err(HINTS),
            _ => return Ok(None),
        };
        if segments.is_empty() {
            return Ok(None);
        }
        let mut way = way.to_vec();
        way.push(Step { node, into });
        Ok(Some((body, way, segments)))
    }

    /// What a place can name in this body.
    fn within(&self, body: &Body<'v>) -> Within<'v> {
        let scoped = self.side.scoped;
        let mut out = Within::default();
        let mut is_hidden: Vec<bool> = Vec::new();
        for place in &body.places {
            let spotted = |name: Option<&'v str>| Spotted {
                branches: place.branches,
                outer: place.bound.map(|of| of.outer.unwrap_or(of.name)),
                name,
            };
            let is_head = place.part == Part::Head;
            if is_head || !matches!(scoped.roles[place.node], Role::ForEach { .. }) {
                let bound = self.forms.get(&place.node).into_iter().flatten();
                let bound = bound.map(|&k| (self.side.local(scoped.bindings[k].name), k));
                let bound = bound.filter(|(name, _)| *name != "_");
                out.bindings
                    .extend(bound.map(|(name, k)| (spotted(Some(name)), k)));
            }
            // No call that has a name stands in a pattern, nor in a `defop` before its body.
            let hides = |around: usize| {
                is_hidden[around] || self.side.hides(&body.places[around], place.node)
            };
            let hidden = place.around.is_some_and(hides);
            is_hidden.push(hidden);
            if is_head {
                continue;
            }
            if place.part == Part::Branch {
                out.branches.push((spotted(None), place.node));
            }
            if let Some(head) = self.side.name_of_a_form(place.node).filter(|_| !hidden) {
                out.nodes.push((spotted(Some(head)), place.node));
            }
        }
        out
    }

    /// What these segments name in this body itself (SWAP-39 to SWAP-41, SWAP-50).
    fn stands_for(&self, within: &Within<'v>, segments: &[Segment<'_>]) -> Vec<Named> {
        let scoped = self.side.scoped;
        let named = |binding: Option<usize>, node: Option<usize>, is_a_branch: bool| Named {
            way: Vec::new(),
            binding,
            node,
            is_a_branch,
        };
        let bindings = || {
            let found = self.meant(&within.bindings, segments).into_iter();
            let value = |k: usize| self.side.value_of(&scoped.bindings[k]);
            let found = found.map(|k| named(Some(k), value(k), false));
            found.collect::<Vec<_>>()
        };
        let nodes = |segments: &[Segment<'_>]| {
            let found = self.meant(&within.nodes, segments).into_iter();
            found
                .map(|node| named(None, Some(node), false))
                .collect::<Vec<_>>()
        };
        if let [around @ .., Segment::Name(name, Some(_))] = segments {
            // A number counts the bindings only where no call and no form has this head (SWAP-40).
            let mut all = around.to_vec();
            all.push(Segment::Name(name, None));
            return match nodes(&all).is_empty() {
                true => bindings(),
                false => nodes(segments),
            };
        }
        let mut found = bindings();
        if found.is_empty() {
            found = nodes(segments);
        }
        if found.is_empty() {
            let branches = self.branches_meant(&within.branches, segments).into_iter();
            found.extend(branches.map(|node| named(None, Some(node), true)));
        }
        found
    }

    /// Of these those that the segments mean: names, then branches, then its own name.
    fn meant(&self, all: &[(Spotted<'v>, usize)], segments: &[Segment<'_>]) -> Vec<usize> {
        let [around @ .., Segment::Name(name, number)] = segments else {
            return Vec::new();
        };
        let hits = self.at(all, around, Some(name)).into_iter();
        match number {
            None => hits.collect(),
            Some(number) => hits.skip(number - 1).take(1).collect(),
        }
    }

    /// Of these branches those that the segments mean.
    fn branches_meant(&self, all: &[(Spotted<'v>, usize)], segments: &[Segment<'_>]) -> Vec<usize> {
        match segments.last() {
            Some(Segment::Branch(_)) => self.at(all, segments, None),
            _ => Vec::new(),
        }
    }

    /// Of these those with this name around which stands what the segments say: at most the outermost binding, and then
    /// the branches.
    fn at(
        &self,
        all: &[(Spotted<'v>, usize)],
        around: &[Segment<'_>],
        name: Option<&str>,
    ) -> Vec<usize> {
        let (outer, branches) = match around {
            [Segment::Name(outer, None), branches @ ..] => (Some(*outer), branches),
            branches => (None, branches),
        };
        let branches = branches.iter().map(|segment| match segment {
            Segment::Branch(branch) => Some(branch),
            _ => None,
        });
        let Some(branches) = branches.collect::<Option<Vec<&Branch>>>() else {
            return Vec::new();
        };
        let is_it = |of: &Spotted<'v>| {
            (of.outer, of.name) == (outer, name) && self.branches.are(of.branches, &branches)
        };
        let hits = all.iter().filter(|(of, _)| is_it(of));
        hits.map(|&(_, what)| what).collect()
    }
}

impl<'v> Side<'v> {
    /// The name by which a place names the call or the form at this node: its head as the rewritten program has it, or the
    /// name of an operator that stands there bare.
    fn name_of_a_form(&self, node: usize) -> Option<&'v str> {
        let head = match &self.scoped.roles[node] {
            Role::Pulse { .. } => "pulse-every",
            Role::Bare { .. } => self.tree.leaf(node)?,
            _ if self.is_an_every(node) => "every-when",
            _ => {
                let head = *self.tree.call_of(node)?.first()?;
                self.tree.name(head)?
            }
        };
        match module::written(head) {
            "defop" => None,
            "when" => Some("if"),
            head => Some(head),
        }
    }

    /// Whether this node of a place is the pattern of a branch or a part of a `defop` before its body.
    fn hides(&self, around: &super::body::Place<'_>, node: usize) -> bool {
        let tree: &Tree<'_> = self.tree;
        match self.scoped.roles[around.node] {
            Role::Defop(defop) => !self.scoped.defops[defop].body.contains(&node),
            _ => {
                let is_first = tree.children(around.node).first() == Some(&node);
                let form = tree.parent(around.node).and_then(|form| tree.head(form));
                around.part == Part::Branch && is_first && !matches!(form, Some("if" | "when"))
            }
        }
    }

    /// What a `let` binds to this name; none where another form binds it.
    pub(super) fn value_of(&self, binding: &crate::scope::Binding) -> Option<usize> {
        let form = binding.form();
        let is_a_let = self.tree.head(form) == Some("let") && self.scoped.roles[form].is_let();
        let vector = is_a_let.then(|| self.tree.children(form)[1])?;
        let pairs = self.tree.children(vector).chunks(2);
        let mut values = pairs.filter(|pair| pair[0] == binding.name);
        values.next().map(|pair| pair[1])
    }
}
