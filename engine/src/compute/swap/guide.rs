//! Where hints lead at a swap. A hint goes before every other step (SWAP-36): what it names in the old version goes to
//! what it names in the new one, and all that stands in the expression there goes along, as in a pair of bodies
//! (SWAP-37). It holds wherever the body runs in which its places begin (SWAP-47, SWAP-49).
//!
//! A [`Part`] is a pair of bodies, or of two expressions in them that a hint names. All of this says the text: which
//! elements a `for-each` has and what an instance holds makes no difference to it.

use std::collections::HashMap;
use std::sync::Arc;

use super::body::Led;
use super::content::{Into as Leads, stands_in};
use super::forms::{Given, Version};
use super::hints::{Hints, Into, Named, Start, Step};
use super::kept::{Cells, Kept};
use super::steps::Both;
use super::{NEW, OLD, Side, Swap, Whose};
use crate::part::HINTS;
use crate::scope::Role;

/// The part that is the body of the island.
pub(super) const WHOLE: usize = 0;

/// The context in which hints name nothing.
pub(super) const NONE: usize = 0;

/// What a hint names in a version, seen from behind the first steps of the way there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Seen {
    pub(super) of: usize,
    pub(super) gone: usize,
}

/// The hints as they are seen from the two bodies of a pair.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Context {
    /// What they name in them and behind them.
    pub(super) inside: [Vec<Seen>; 2],
    /// Those for the names that can stand in them.
    pub(super) near: Vec<[Option<Seen>; 2]>,
}

/// A hint, on the way to what it names.
#[derive(Clone, Copy, Debug)]
pub(super) struct Guide {
    pub(super) of: usize,
    /// How many steps of its way in the old version lie behind.
    pub(super) gone: usize,
    /// How many steps of each of its ways lead to the two bodies in which it is looked at first.
    begins: [usize; 2],
    /// The calls around the one of these bodies that is of the new version, and their context.
    calls: usize,
    context: usize,
}

/// A body of the old version and the one of the new version that the swap finds for it, or two expressions in them that
/// a hint names.
#[derive(Debug)]
pub(super) struct Part {
    pub(super) codes: [Whose; 2],
    /// The calls of operators around it, by their numbers in [`super::Ways`].
    pub(super) calls: [usize; 2],
    /// The part from which the way leads here; none for the body of the island.
    pub(super) around: Option<usize>,
    pub(super) context: usize,
    /// The hints that may lead away from it, the first one that does counts.
    pub(super) guides: Vec<Guide>,
}

/// What is asked for at a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// The cell of the name of this binding, which the form there binds.
    Name(usize),
    /// The state of the form there, or the sequence.
    Form,
    /// The bit of the branch there.
    Bit,
    /// What is in the instance of the call there, or in the elements of the `for-each`.
    Inside,
}

/// Where the hints lead from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Where {
    /// It lies in this part, which is that where one begins to look if no hint leads away.
    Part(usize),
    /// A hint names the cell itself: that of this binding in these calls takes it, if any does.
    Cell(Option<(usize, usize)>),
}

/// What the swap knows of its hints.
pub(super) struct Guides<'v> {
    pub(super) hints: Arc<Hints>,
    /// Where the bodies of the island begin.
    pub(super) island: [Start; 2],
    pub(super) contexts: Vec<Context>,
    numbers: HashMap<Context, usize>,
    pub(super) parts: Vec<Arc<Part>>,
    /// The part to which each of the guides of another one leads.
    named: HashMap<(usize, usize), usize>,
    /// The part of each call, `for-each` or step in another one.
    below: HashMap<(usize, usize), usize>,
    /// The versions as they are compared in a context, in these two bodies.
    pub(super) read: HashMap<(usize, [Start; 2]), Reads<'v>>,
    /// The versions as they are compared in the body of the island, but for the names in operators.
    pub(super) seen: Option<Arc<[Version<'v>; 2]>>,
    pub(super) cells: Cells,
}

/// Two versions with the names that hints give (SWAP-46).
#[derive(Clone)]
pub(super) struct Reads<'v> {
    pub(super) versions: Arc<[Version<'v>; 2]>,
    /// The operators of each in whose code a hint names something for some of their instances only.
    pub(super) apart: Arc<[Vec<usize>; 2]>,
}

/// How the names in a body are read of which this part is the innermost one around it.
pub(super) struct Level<'v> {
    /// The calls around the part, the outermost first.
    pub(super) calls: [Vec<usize>; 2],
    pub(super) reads: Reads<'v>,
}

impl Guide {
    /// Whether what it names in the old version lies in the body that it is seen from.
    pub(super) fn is_there(&self, hints: &Hints) -> bool {
        self.gone == hints.moves[self.of].named[OLD].way.len()
    }

    /// Whether it begins in that body.
    pub(super) fn begins_there(&self) -> bool {
        self.gone == self.begins[OLD]
    }
}

impl<'v> Side<'v> {
    /// The operator or the island in whose text this node stands.
    pub(super) fn home(&self, node: usize) -> Start {
        let mut around = std::iter::successors(Some(node), |&node| self.tree.parent(node));
        let top = around.by_ref().last().expect("the node itself");
        let mut islands = self.scoped.outside.islands.iter();
        match self.scoped.roles[top] {
            Role::Defop(defop) => Start::Defop(defop),
            _ => match islands.position(|of| of.node == top) {
                Some(island) => Start::Island(island),
                None => Start::Main,
            },
        }
    }
}

impl Guides<'_> {
    pub(super) fn of(hints: Arc<Hints>, sides: [Side<'_>; 2], heads: [Option<usize>; 2]) -> Self {
        let island =
            [OLD, NEW].map(|side| heads[side].map_or(Start::Main, |node| sides[side].home(node)));
        let mut out = Guides {
            hints,
            island,
            contexts: vec![Context::default()],
            numbers: HashMap::from([(Context::default(), NONE)]),
            parts: Vec::new(),
            named: HashMap::new(),
            below: HashMap::new(),
            read: HashMap::new(),
            seen: None,
            cells: Cells::default(),
        };
        let begun = out.begun(island);
        let context = out.behind(NONE, [&[], &[]], &begun);
        let context = out.number(context);
        let guides = out.guides(&begun, 0, context);
        out.add(Part {
            codes: [Whose::Island; 2],
            calls: [super::NO_CALL; 2],
            around: None,
            context,
            guides,
        });
        out
    }

    /// Whether no hint says anything of the swap.
    pub(super) fn are_none(&self) -> bool {
        self.hints.are_none()
    }

    fn add(&mut self, part: Part) -> usize {
        self.parts.push(Arc::new(part));
        self.parts.len() - 1
    }

    fn number(&mut self, of: Context) -> usize {
        let next = self.contexts.len();
        *self.numbers.entry(of).or_insert_with_key(|of| {
            self.contexts.push(of.clone());
            next
        })
    }

    pub(super) fn named(&self, side: usize, of: Seen) -> &Named {
        &self.hints.moves[of.of].named[side]
    }

    /// The steps that are left on the way to it.
    pub(super) fn left(&self, side: usize, of: Seen) -> &[Step] {
        &self.named(side, of).way[of.gone..]
    }

    /// The hints that begin in these two bodies.
    fn begun(&self, starts: [Start; 2]) -> Vec<[Seen; 2]> {
        let moves = self.hints.moves.iter().enumerate();
        let begun = moves.filter(|(_, of)| of.starts == starts);
        begun.map(|(of, _)| [Seen { of, gone: 0 }; 2]).collect()
    }

    /// These hints, looked at first in two bodies, of which this one of the new version is computed in these calls.
    fn guides(&self, begun: &[[Seen; 2]], calls: usize, context: usize) -> Vec<Guide> {
        let guides = begun.iter().map(|&[old, new]| Guide {
            of: old.of,
            gone: old.gone,
            begins: [old.gone, new.gone],
            calls,
            context,
        });
        guides.collect()
    }

    /// The hints as they are seen behind these ways from the bodies of a context, with those that begin there.
    fn behind(&self, context: usize, ways: [&[Step]; 2], begun: &[[Seen; 2]]) -> Context {
        let around = &self.contexts[context];
        let mut out = Context::default();
        for side in [OLD, NEW] {
            let inside = around.inside[side].iter();
            let inside = inside.filter_map(|&of| self.farther(side, of, ways[side]));
            let begun = begun.iter().map(|of| of[side]);
            out.inside[side] = inside.chain(begun).collect();
        }
        let near = around.near.iter().map(|of| {
            [OLD, NEW].map(|side| of[side].and_then(|of| self.nearer(side, of, ways[side])))
        });
        let near = near.filter(|of| of.iter().any(Option::is_some));
        let begun = begun.iter().map(|of| of.map(Some));
        out.near = near.chain(begun).collect();
        out
    }

    /// The same seen from the end of this way; none where it does not lie behind that.
    fn farther(&self, side: usize, of: Seen, way: &[Step]) -> Option<Seen> {
        self.left(side, of).starts_with(way).then(|| Seen {
            gone: of.gone + way.len(),
            ..of
        })
    }

    /// The same of what a name means: in an element the names around it still stand, in the body of a call only its own.
    fn nearer(&self, side: usize, mut of: Seen, way: &[Step]) -> Option<Seen> {
        for step in way {
            let first = self.left(side, of).first();
            if step.into != Into::Call && first.is_none_or(|first| first.node != step.node) {
                continue;
            }
            of = self.farther(side, of, std::slice::from_ref(step))?;
        }
        Some(of)
    }

    /// Whether the expression that a hint names holds what another one names, both seen from its body.
    fn holds(&self, side: Side<'_>, k: usize, outer: usize, inner: Seen) -> bool {
        let node = self.hints.moves[outer].named[k].node;
        let node = node.expect("it names an expression");
        let of = self.named(k, inner);
        let call = self.left(k, inner).iter();
        let call = call.map(|step| (&step.into, step.node));
        let mut call = call.filter(|(into, _)| **into == Into::Call);
        let form = |k: usize| side.scoped.bindings[k].form();
        let at = match call.next() {
            Some((_, call)) => return (node..side.scoped.ends[node]).contains(&call),
            None => of.node.or(of.binding.map(form)),
        };
        let at = at.expect("it names a binding or an expression");
        let is_a_call = |of: &Named| of.binding.is_none() && !of.is_a_branch;
        (node..side.scoped.ends[node]).contains(&at)
            && (at != node
                || of.node.is_none()
                || is_a_call(of) && !is_a_call(&self.hints.moves[outer].named[k]))
    }
}

impl<'v> Swap<'v, '_> {
    /// Where the hints lead what is asked for at this node of a body, and all the others that come before that one.
    pub(super) fn leads(
        &mut self,
        body: usize,
        node: usize,
        what: What,
    ) -> Result<(Where, Vec<Guide>), &'static str> {
        let (mut part, mut others) = (body, Vec::new());
        'inside: loop {
            let of = Arc::clone(&self.guides.parts[part]);
            for (k, guide) in of.guides.iter().enumerate() {
                let hints = Arc::clone(&self.guides.hints);
                let [old, new] = &hints.moves[guide.of].named;
                others.push(*guide);
                if !guide.is_there(&hints) {
                    continue;
                }
                if matches!(what, What::Name(k) if old.binding == Some(k)) {
                    let calls = self.calls_behind(guide);
                    return Ok((Where::Cell(new.binding.map(|k| (calls, k))), others));
                }
                let (Some(whole), Some(_)) = (old.node, new.node) else {
                    continue;
                };
                let inside = whole..self.versions[OLD].side.scoped.ends[whole];
                // The bit of a branch belongs to the form around it.
                let is_outside = what == What::Bit && node == whole && !old.is_a_branch;
                if inside.contains(&node) && !is_outside {
                    others.pop();
                    part = self.named_part(part, k)?;
                    continue 'inside;
                }
            }
            return Ok((Where::Part(part), others));
        }
    }

    /// The calls around what this hint names in the new version.
    pub(super) fn calls_behind(&mut self, guide: &Guide) -> usize {
        let hints = Arc::clone(&self.guides.hints);
        let way = &hints.moves[guide.of].named[NEW].way[guide.begins[NEW]..];
        self.calls_on(NEW, guide.calls, way)
    }

    /// The calls on this way, with these around it.
    pub(super) fn calls_on(&mut self, side: usize, calls: usize, way: &[Step]) -> usize {
        let steps = way.iter().filter(|step| step.into == Into::Call);
        steps.fold(calls, |calls, step| {
            self.ways[side].calls.within(calls, step.node)
        })
    }

    /// The two expressions that this one of the guides of a part names.
    fn named_part(&mut self, part: usize, guide: usize) -> Result<usize, &'static str> {
        if let Some(&known) = self.guides.named.get(&(part, guide)) {
            return Ok(known);
        }
        let around = Arc::clone(&self.guides.parts[part]);
        let guide_of = around.guides[guide];
        let sides = self.versions.each_ref().map(|of| of.side);
        let hints = Arc::clone(&self.guides.hints);
        let ways = [OLD, NEW]
            .map(|side| &hints.moves[guide_of.of].named[side].way[guide_of.begins[side]..]);
        // The hints that begin in the operator of the last call on the way.
        let last = ways.map(|way| way.iter().rposition(|step| step.into == Into::Call));
        let begun = match last {
            [Some(old), Some(new)] => {
                let last = [old, new];
                let starts = [OLD, NEW].map(|side| {
                    let call = ways[side][last[side]].node;
                    let defop = sides[side].operator_at(call);
                    Start::Defop(defop.expect("a way leads through calls of operators"))
                });
                let elements = [OLD, NEW].map(|side| &ways[side][last[side] + 1..]);
                let begun = self.guides.begun(starts).into_iter();
                let begun = begun.filter_map(|of| {
                    let old = self.guides.farther(OLD, of[OLD], elements[OLD])?;
                    let new = self.guides.farther(NEW, of[NEW], elements[NEW])?;
                    Some([old, new])
                });
                begun.collect()
            }
            _ => Vec::new(),
        };
        let guides = &self.guides;
        let mut context = guides.behind(guide_of.context, ways, &begun);
        for side in [OLD, NEW] {
            let holds = |&of: &Seen| guides.holds(sides[side], side, guide_of.of, of);
            context.inside[side].retain(holds);
        }
        let holds = |of: &&[Seen; 2]| guides.holds(sides[OLD], OLD, guide_of.of, of[OLD]);
        let begun: Vec<[Seen; 2]> = begun.iter().filter(holds).copied().collect();
        let calls = [around.calls[OLD], self.calls_behind(&guide_of)];
        let context = self.guides.number(context);
        let number = self.guides.add(Part {
            codes: [Whose::Named(guide_of.of); 2],
            calls,
            around: Some(part),
            context,
            guides: self.guides.guides(&begun, calls[NEW], context),
        });
        self.guides.named.insert((part, guide), number);
        Ok(number)
    }

    /// The part that is behind this call in a body, or in the elements of this `for-each`: where the new version has
    /// nothing for it, only hints lead away from there.
    pub(super) fn below(&mut self, body: usize, call: usize) -> Result<usize, &'static str> {
        if let Some(&known) = self.guides.below.get(&(body, call)) {
            return Ok(known);
        }
        let (Where::Part(part), others) = self.leads(body, call, What::Inside)? else {
            unreachable!("only a cell is named as one")
        };
        let around = Arc::clone(&self.guides.parts[part]);
        let hints = Arc::clone(&self.guides.hints);
        let leads_on = |guide: &Guide| {
            let step = hints.moves[guide.of].named[OLD].way.get(guide.gone);
            step.is_some_and(|step| step.node == call)
        };
        let passing = others.into_iter().filter(leads_on);
        let passing = passing.map(|guide| Guide {
            gone: guide.gone + 1,
            ..guide
        });
        let mut guides: Vec<Guide> = passing.collect();
        let there = match around.codes[NEW] {
            Whose::Nothing => None,
            _ => self.found(around.codes, part).call(call)?,
        };
        let sides = self.versions.each_ref().map(|of| of.side);
        let operators = there.map(|there| {
            let [old, new] = [(OLD, call), (NEW, there)];
            [old, new].map(|(side, node)| sides[side].operator_at(node))
        });
        let is_a_loop =
            |side: Side<'_>, node: usize| matches!(side.scoped.roles[node], Role::ForEach { .. });
        let mut codes = [call, call].map(Whose::Form);
        if let Some(defop) = sides[OLD].operator_at(call) {
            codes[OLD] = Whose::Form(sides[OLD].scoped.defops[defop].node);
        }
        codes[NEW] = Whose::Nothing;
        let mut calls = [around.calls[OLD], super::NO_CALL];
        if sides[OLD].operator_at(call).is_some() {
            calls[OLD] = self.ways[OLD].calls.within(calls[OLD], call);
        }
        let mut context = NONE;
        if let (Some(there), Some(operators)) = (there, operators) {
            let mut begun = Vec::new();
            let mut into = None;
            match operators {
                [Some(old), Some(new)] => {
                    codes[NEW] = Whose::Form(sides[NEW].scoped.defops[new].node);
                    calls[NEW] = self.ways[NEW].calls.within(around.calls[NEW], there);
                    begun = self.guides.begun([old, new].map(Start::Defop));
                    into = Some(Into::Call);
                }
                [None, None] if is_a_loop(sides[OLD], call) && is_a_loop(sides[NEW], there) => {
                    codes[NEW] = Whose::Form(there);
                    calls[NEW] = around.calls[NEW];
                    into = Some(Into::EachElement);
                }
                // An element finds no body of an operator, nor the reverse.
                _ => {}
            }
            if let Some(into) = into {
                let steps = [call, there].map(|node| Step {
                    node,
                    into: into.clone(),
                });
                let ways = steps.each_ref().map(std::slice::from_ref);
                let behind = self.guides.behind(around.context, ways, &begun);
                context = self.guides.number(behind);
                guides.extend(self.guides.guides(&begun, calls[NEW], context));
            }
        }
        let number = self.guides.add(Part {
            codes,
            calls,
            around: Some(part),
            context,
            guides,
        });
        self.guides.below.insert((body, call), number);
        Ok(number)
    }

    /// The part that is this step of a sequence in a body, in which that can stand.
    pub(super) fn step_below(&mut self, body: usize, step: usize) -> Result<usize, &'static str> {
        if let Some(&known) = self.guides.below.get(&(body, step)) {
            return Ok(known);
        }
        let sequence = self.sequences[&step];
        let (Where::Part(part), guides) = self.leads(body, sequence, What::Form)? else {
            unreachable!("only a cell is named as one")
        };
        let around = Arc::clone(&self.guides.parts[part]);
        let mut codes = [Whose::Step(step), Whose::Nothing];
        if around.codes[NEW] != Whose::Nothing {
            let versions = self.read_in(part).versions;
            let found = self.found(around.codes, part);
            let place = found.bodies[OLD].place_of(sequence);
            let there = match place {
                Some(place) => found.state(versions.each_ref(), place)?,
                None => None,
            };
            if let Some(there) = there {
                let other = found.bodies[NEW].places[there].node;
                let both = Both::new(versions.each_ref(), [sequence, other]);
                if let Some(there) = both.partner(step) {
                    codes[NEW] = Whose::Step(there);
                }
            }
        }
        let number = self.guides.add(Part {
            codes,
            calls: around.calls,
            around: Some(part),
            context: around.context,
            guides,
        });
        self.guides.below.insert((body, step), number);
        Ok(number)
    }

    /// The part in which one begins to look for what stands at this node in these calls of the old version.
    pub(super) fn part_at(&mut self, node: usize, calls: usize) -> Result<usize, &'static str> {
        let around = self.ways[OLD].calls.seen_from_outside(calls);
        let mut part = WHOLE;
        let nodes = around.iter().map(|&call| (call, true));
        for (node, is_a_call) in nodes.chain([(node, false)]) {
            for (form, into) in stands_in(self.versions[OLD].side, node) {
                part = match into {
                    Leads::Step => self.step_below(part, form)?,
                    _ => self.below(part, form)?,
                };
            }
            if is_a_call {
                part = self.below(part, node)?;
            }
        }
        Ok(part)
    }

    /// This part and those around it, from inside out.
    pub(super) fn levels(&mut self, part: usize) -> Vec<Level<'v>> {
        let mut out = Vec::new();
        let mut next = Some(part);
        while let Some(part) = next {
            let of = Arc::clone(&self.guides.parts[part]);
            out.push(Level {
                calls: [OLD, NEW]
                    .map(|side| self.ways[side].calls.seen_from_outside(of.calls[side])),
                reads: self.read_in(part),
            });
            next = of.around;
        }
        out
    }

    /// Whether what is asked for at this node lies in this part of the body.
    pub(super) fn lies_in(
        &mut self,
        [body, part]: [usize; 2],
        node: usize,
        what: What,
    ) -> Result<bool, &'static str> {
        if self.guides.are_none() {
            return Ok(true);
        }
        Ok(self.leads(body, node, what)?.0 == Where::Part(part))
    }

    /// What hints name in a body of a version, as it is seen in this context.
    pub(super) fn led(&mut self, side: usize, code: Whose, context: usize) -> Led {
        let mut out = Led::default();
        let inside = self.guides.contexts[context].inside[side].clone();
        for of in inside {
            let named = self.guides.named(side, of).clone();
            let way = self.guides.left(side, of).to_vec();
            if way.is_empty() {
                if let Some(node) = named.node {
                    *out.nodes.entry(node).or_default() |= named.is_a_branch;
                }
                out.names.extend(named.binding);
            }
            let Some(node) = named.node else {
                continue;
            };
            let calls = self.calls_on(side, super::NO_CALL, &way);
            let home = match code {
                Whose::Island => self.guides.island[side],
                Whose::Form(node) | Whose::Step(node) | Whose::Sequence(node) => {
                    self.versions[side].side.home(node)
                }
                Whose::Named(of) => {
                    let node = self.guides.hints.moves[of].named[side].node;
                    self.versions[side]
                        .side
                        .home(node.expect("it names an expression"))
                }
                Whose::Nothing => continue,
            };
            // Each cell of this body that holds just the value of it, if it stands in the expression of that.
            for held in self.holding(side, home, (node, calls)) {
                if held.calls == super::NO_CALL && held.is_around {
                    match held.cell {
                        Kept::Name(binding) => out.names.insert(binding),
                        Kept::Prev(node) => out.prevs.insert(node),
                    };
                }
            }
        }
        out
    }

    /// The two expressions of a pair that a hint names.
    pub(super) fn given(&self, codes: [Whose; 2]) -> Option<Given> {
        let [Whose::Named(of), Whose::Named(_)] = codes else {
            return None;
        };
        let named = &self.guides.hints.moves[of].named;
        Some(Given {
            nodes: named
                .each_ref()
                .map(|of| of.node.expect("it names an expression")),
            are_values: named.iter().all(|of| of.binding.is_some()),
        })
    }

    /// Finds out where the hints lead the cells that they name; the reason to stop where one names an element by its key:
    /// the engine follows the elements of a `for-each` together.
    pub(super) fn follows_the_hints(&mut self) -> Result<(), &'static str> {
        let moves = self.guides.hints.moves.iter();
        let mut steps = moves.flat_map(|of| of.named.iter().flat_map(|of| &of.way));
        if steps.any(|step| matches!(step.into, Into::Element(_))) {
            return Err(HINTS);
        }
        self.gathers_the_kept();
        self.follows_the_cells()
    }
}
