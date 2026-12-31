//! The cells that hold just the value of what a hint names (SWAP-51): the names bound to it, and a `prev` that looks back
//! at it. None of them is lost in whose expression it stands. And the inputs of a call that only one of the two places of
//! a hint leads through: they are one cell with the name that is handed to them (SWAP-56).

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use super::body::{Body, Part, Spot};
use super::content::{Into as Leads, stands_in};
use super::fleeting::{Lying, Of};
use super::guide::{NONE, What, Where};
use super::hints::{Into, Start};
use super::pools::{Cell, In};
use super::{Key, NEW, NO_CALL, OLD, Pair, Side, Swap, Whose, active, guide};
use crate::column::{Column, Counts, Data};
use crate::compute::cells::Cells as State;
use crate::compute::instances::TOP;
use crate::part::{FAULT, HINTS};
use crate::scope::{Binding, Role, Target};

/// A cell that holds the value of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Kept {
    /// That of the name of this binding.
    Name(usize),
    /// That of this `prev`, which looks back at no name.
    Prev(usize),
}

/// Such a cell in the calls around it, by their number in [`super::Ways`].
type At = (usize, Kept);

/// A cell of the new version that holds what a hint names there.
#[derive(Clone, Copy, Debug)]
struct Hit {
    at: At,
    /// What the hint names stands in it.
    is_around: bool,
    /// See [`Holding::is_there`].
    is_there: bool,
}

/// Where a value is computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct End {
    /// The expression, or the form that binds a name to which no `let` binds one.
    at: In,
    name: Option<usize>,
}

/// The places of those that are cells. To the model a name around a `for-each` lies in its elements, too, and one in them
/// outside of them, and each is a cell there that nothing reads: what goes to such a one alone is lost without a word.
fn that_are_there(hits: &[Hit]) -> Result<Vec<At>, &'static str> {
    let there: Vec<At> = hits
        .iter()
        .filter(|of| of.is_there)
        .map(|of| of.at)
        .collect();
    match there.is_empty() && !hits.is_empty() {
        true => Err(FAULT),
        false => Ok(there),
    }
}

/// A cell that holds just the value of an expression.
pub(super) struct Holding {
    pub(super) calls: usize,
    pub(super) cell: Kept,
    /// The expression stands in what the cell holds.
    pub(super) is_around: bool,
    /// The cell has a value in just the elements in which the expression is computed.
    is_there: bool,
}

/// A cell of the old version that hints lead to others.
struct Led {
    lying: Lying,
    cell: Kept,
    /// What a hint names gives it its value (SWAP-51).
    is_hinted: bool,
    /// To these of the new version, of which the first is the one that it is.
    to: Vec<At>,
}

/// An input of a call, or the name that is handed to it, and the other one of the two in the new version (SWAP-56).
struct Input {
    lying: Lying,
    cell: Kept,
    to: At,
    /// The loops in whose elements that one lies.
    loops: Vec<usize>,
    /// The lane of the cell that each lane there takes; none where each takes its own.
    lanes: Option<Vec<Option<usize>>>,
}

/// What a swap finds out of the cells that hints name.
#[derive(Default)]
pub(super) struct Cells {
    /// The cells of each version that hold the value of an expression, with that and where their text stands.
    kept: [Vec<(Kept, usize, Start)>; 2],
    ends: HashMap<(usize, In), End>,
    led: Vec<Led>,
    /// The inputs and the names that are handed to them.
    inputs: Vec<Input>,
    /// The cells of the old version whose place hints say, and those among them that find it by themselves, too.
    done: HashSet<Key>,
    first: HashSet<Key>,
    /// The cells of the new version that hints give a value, each with those of the old one that go there.
    taken: HashMap<At, Vec<Key>>,
    /// The cells of the old version that are not lost, since an input takes their value, each with whether that is so in
    /// all lanes.
    handed: HashMap<Key, bool>,
    /// Where something was brought to, and from which cell in each lane.
    brought: HashMap<Key, Vec<Option<Brought>>>,
}

/// What says which of the cells counts that a swap brings to one: the greater one, first the one that was computed last
/// (SWAP-67), and of those of one tick the one for which a hint names just this place, then the one whose expression stands
/// last in the old version (SWAP-72).
type Rank = (u64, bool, usize);

/// A cell of the old version that was brought to one of the new version.
#[derive(Clone, Copy, Debug)]
struct Brought {
    cell: At,
    /// Whether it goes there before it goes to any other one.
    is_first: bool,
}

/// Up to so many steps the values are compared that two cells bring to one, and up to so many for each texel where they are
/// rasters: more than one of any type takes.
const COMPARED: usize = 1 << 22;
const COMPARED_TEXEL: usize = 32;

/// Whether the first of these holds in a lane the same as the second one in another, as far as the engine compares it.
fn are_same(columns: [&Column; 2], lanes: [usize; 2]) -> Result<bool, &'static str> {
    let [one, other] = columns.map(|column| &column.data);
    let mut left = COMPARED;
    if let (Data::Raster(a), Data::Raster(b)) = (one, other) {
        // Mostly the same texels: one cell holds what a call gives, the other one stands in its operator.
        let [a, b] = [&a[lanes[0]], &b[lanes[1]]];
        if a.size == b.size && std::ptr::eq(a.texels(), b.texels()) {
            return Ok(true);
        }
        left = left.max(COMPARED_TEXEL.saturating_mul(a.texels().len()));
    }
    for (data, lane) in [one, other].into_iter().zip(lanes) {
        let only: Vec<bool> = (0..data.len()).map(|k| k == lane).collect();
        data.bring_in(&only)?;
    }
    let are_same = one.same(other, &[lanes], Counts::Bits, &mut left);
    Ok(left > 0 && are_same == [true])
}

/// An instance of the old version.
struct Visit {
    lying: Lying,
    /// The part of its body.
    body: usize,
}

impl Kept {
    /// The node of the cell in its instance.
    fn node(self, side: Side<'_>) -> usize {
        match self {
            Kept::Name(binding) => side.scoped.bindings[binding].name,
            Kept::Prev(node) => node,
        }
    }

    fn of(self) -> Of {
        match self {
            Kept::Name(binding) => Of::Name(binding),
            Kept::Prev(node) => Of::Form(node),
        }
    }

    /// A node in the body in which the cell lies.
    fn stands_at(self, side: Side<'_>) -> usize {
        let Kept::Name(binding) = self else {
            return self.node(side);
        };
        match &side.scoped.roles[side.scoped.bindings[binding].form()] {
            // The names of an element lie in it.
            Role::ForEach { body, .. } => body[0],
            _ => side.scoped.bindings[binding].name,
        }
    }

    /// What is asked for to find it, and where.
    fn asked(self, side: Side<'_>) -> (usize, What) {
        match self {
            Kept::Name(k) => (side.scoped.bindings[k].form(), What::Name(k)),
            Kept::Prev(node) => (node, What::Form),
        }
    }
}

impl Side<'_> {
    /// Whether this node stands in a sequence.
    fn is_in_a_sequence(&self, node: usize) -> bool {
        let mut around = std::iter::successors(Some(node), |&node| self.tree.parent(node));
        around.any(|node| matches!(self.scoped.roles[node], Role::Sequence(_)))
    }
}

impl<'v> Swap<'v, '_> {
    /// Gathers the cells of both versions that hold the value of an expression.
    pub(super) fn gathers_the_kept(&mut self) {
        for side in [OLD, NEW] {
            let of = self.versions[side].side;
            let bindings = of.scoped.bindings.iter().enumerate();
            let names = bindings.filter_map(|(k, binding)| {
                let value = of.value_of(binding)?;
                (of.tree.leaf(binding.name) != Some("_")).then_some((Kept::Name(k), value))
            });
            let roles = of.scoped.roles.iter().enumerate();
            let prevs = roles.filter_map(|(node, role)| match role {
                Role::Prev {
                    target: Target::Expression(value),
                    delay: None,
                    ..
                } => Some((Kept::Prev(node), *value)),
                _ => None,
            });
            let all = names.chain(prevs);
            let all = all.map(|(cell, value)| (cell, value, of.home(value)));
            self.guides.cells.kept[side] = all.collect();
        }
    }

    /// Where the value of the expression at this node is computed in these calls: a `let` gives that of its last expression,
    /// a call that of the body of its operator, a name that of its binding.
    fn end(&mut self, side: usize, at: In) -> End {
        if let Some(&known) = self.guides.cells.ends.get(&(side, at)) {
            return known;
        }
        let (mut now, mut seen) = (at, HashSet::new());
        let end = loop {
            let (node, calls) = now;
            seen.insert(node);
            let version = &self.versions[side];
            let Side { tree, scoped, .. } = version.side;
            let last = |body: &[usize]| *body.last().expect("a body gives a value");
            let is_a_let = tree.head(node) == Some("let") && scoped.roles[node].is_let();
            let next = if is_a_let {
                (last(tree.children(node)), calls)
            } else if let (Role::Call { .. }, Some(defop)) =
                (&scoped.roles[node], version.side.operator_at(node))
            {
                let body = last(&scoped.defops[defop].body);
                (body, self.ways[side].calls.within(calls, node))
            } else if let (Some(_), Some(binding)) =
                (tree.name(node), version.origins.binding(node))
            {
                let of = &scoped.bindings[binding];
                match version.side.value_of(of) {
                    Some(value) if seen.contains(&value) => {
                        let at = (value, calls);
                        break End { at, name: None };
                    }
                    Some(value) => (value, calls),
                    None => {
                        let at = (of.form(), calls);
                        let name = Some(binding);
                        break End { at, name };
                    }
                }
            } else {
                break End {
                    at: now,
                    name: None,
                };
            };
            // A value that is its own computes none.
            if seen.contains(&next.0) {
                break End {
                    at: now,
                    name: None,
                };
            }
            now = next;
        };
        self.guides.cells.ends.insert((side, at), end);
        end
    }

    /// The same of what a hint names in a version, seen from the body in which its place begins, or from behind the first
    /// steps of the way there.
    pub(super) fn end_of(&mut self, side: usize, of: guide::Seen) -> (In, Option<usize>) {
        let named = self.guides.named(side, of).clone();
        let way = self.guides.left(side, of).to_vec();
        let way = way.iter().filter(|step| step.into == Into::Call);
        let calls = way.fold(NO_CALL, |calls, step| {
            self.ways[side].calls.within(calls, step.node)
        });
        let end = match (named.node, named.binding) {
            (Some(node), _) => self.end(side, (node, calls)),
            (None, Some(binding)) => {
                let form = self.versions[side].side.scoped.bindings[binding].form();
                let name = Some(binding);
                End {
                    at: (form, calls),
                    name,
                }
            }
            (None, None) => unreachable!("it names a binding or an expression"),
        };
        (end.at, end.name)
    }

    /// The same of a name that is bound in the body behind these calls.
    pub(super) fn end_of_a_name(
        &mut self,
        side: usize,
        binding: usize,
        calls: usize,
    ) -> (In, Option<usize>) {
        let of = self.versions[side].side;
        let bound = &of.scoped.bindings[binding];
        match of.value_of(bound) {
            Some(value) => {
                let end = self.end(side, (value, calls));
                (end.at, end.name)
            }
            None => ((bound.form(), calls), Some(binding)),
        }
    }

    /// The numbers of these calls and of all around them, from outside in.
    fn calls_around(&self, side: usize, mut calls: usize) -> Vec<usize> {
        let mut out = vec![calls];
        while let Some((_, _, around)) = self.ways[side].calls.last(calls) {
            out.push(around);
            calls = around;
        }
        out.reverse();
        out
    }

    /// Where what stands at a node in some calls lies in the body that these compute, which are around them.
    fn seen_from(&self, side: usize, (mut node, mut calls): In, around: usize) -> Option<usize> {
        while calls != around {
            (node, _, calls) = self.ways[side].calls.last(calls)?;
        }
        Some(node)
    }

    /// Whether what stands at a node in some calls stands in this expression in these.
    fn stands_in(&self, side: usize, at: In, (whole, around): In) -> bool {
        let inside = self.seen_from(side, at, around);
        let whole = whole..self.versions[side].side.scoped.ends[whole];
        inside.is_some_and(|inside| whole.contains(&inside))
    }

    /// Where the text of the body stands that these calls compute, the outermost of which are in this one.
    fn home_in(&self, side: usize, outermost: Start, calls: usize) -> Start {
        let innermost = self.ways[side].calls.innermost(calls);
        innermost.map_or(outermost, |(call, _)| {
            let defop = self.versions[side].side.operator_at(call);
            Start::Defop(defop.expect("the calls are those of operators"))
        })
    }

    /// These calls without the innermost elements in which this node does not stand.
    fn elements_around(&self, side: usize, mut calls: usize, node: usize) -> usize {
        let loops = stands_in(self.versions[side].side, node);
        while let Some((alone, Some(_), around)) = self.ways[side].calls.last(calls)
            && !loops.contains(&(alone, Leads::Element))
        {
            calls = around;
        }
        calls
    }

    /// The `for-each` in the elements of which this node stands, also with the calls around it.
    fn elements_of(&self, side: usize, (mut node, mut calls): In) -> Vec<usize> {
        let mut out = Vec::new();
        loop {
            let around = stands_in(self.versions[side].side, node);
            let loops = around
                .iter()
                .rev()
                .filter(|(_, into)| *into == Leads::Element);
            out.extend(loops.map(|(form, _)| *form));
            let Some((form, _, outside)) = self.ways[side].calls.last(calls) else {
                return out;
            };
            (node, calls) = (form, outside);
        }
    }

    /// The cells that hold just the value of this expression, seen from the body in which the outermost of its calls stand.
    pub(super) fn holding(&mut self, side: usize, home: Start, at: In) -> Vec<Holding> {
        let end = self.end(side, at);
        let elements = self.elements_of(side, at);
        let mut out = Vec::new();
        for calls in self.calls_around(side, end.at.1) {
            let home = self.home_in(side, home, calls);
            let kept = self.guides.cells.kept[side].iter();
            let kept = kept.filter(|(.., of)| *of == home);
            for (cell, value, _) in kept.copied().collect::<Vec<_>>() {
                if self.end(side, (value, calls)) == end {
                    let stands_at = cell.stands_at(self.versions[side].side);
                    out.push(Holding {
                        calls,
                        cell,
                        is_around: self.stands_in(side, at, (value, calls)),
                        is_there: self.elements_of(side, (stands_at, calls)) == elements,
                    });
                }
            }
        }
        out
    }

    /// What a cell of the old version holds.
    fn value_kept(&self, cell: Kept) -> Option<usize> {
        let side = self.versions[OLD].side;
        match cell {
            Kept::Name(binding) => side.value_of(&side.scoped.bindings[binding]),
            Kept::Prev(node) => Some(side.tree.children(node)[1]),
        }
    }

    /// Whether what a hint names stands in this cell of the old version and gives its value, and the cells of the new one
    /// that hold what it names there.
    fn held_by_a_hint(&mut self, (calls, cell): At) -> Result<(bool, Vec<Hit>), &'static str> {
        let mut hits: [Vec<Hit>; 2] = Default::default();
        let mut is_around = false;
        let Some(value) = self.value_kept(cell) else {
            return Ok((false, Vec::new()));
        };
        let whole = (value, calls);
        let end = self.end(OLD, whole);
        for around in self.calls_around(OLD, end.at.1) {
            let last = self.ways[OLD].calls.last(around);
            // No hint begins in an element.
            if matches!(last, Some((_, Some(_), _))) {
                continue;
            }
            let begin = self.home_in(OLD, self.guides.island[OLD], around);
            let hints = std::rc::Rc::clone(&self.guides.hints);
            if !hints.moves.iter().any(|of| of.starts[OLD] == begin) {
                continue;
            }
            let Some((call, _, outside)) = last else {
                self.hits(
                    guide::WHOLE,
                    (around, end),
                    whole,
                    &mut hits,
                    &mut is_around,
                )?;
                continue;
            };
            let body = self.part_at(call, outside)?;
            let body = self.below(body, (call, None))?;
            self.hits(body, (around, end), whole, &mut hits, &mut is_around)?;
        }
        let [beside, inside] = hits;
        Ok((is_around, if is_around { inside } else { beside }))
    }

    /// The same by the hints that begin in this body.
    fn hits(
        &mut self,
        body: usize,
        (around, end): (usize, End),
        whole: In,
        hits: &mut [Vec<Hit>; 2],
        is_around: &mut bool,
    ) -> Result<(), &'static str> {
        let part = std::rc::Rc::clone(&self.guides.parts[body]);
        let hints = std::rc::Rc::clone(&self.guides.hints);
        if part.context == NONE {
            return Ok(());
        }
        let elements = self.elements_of(OLD, whole);
        for guide in part.guides.iter().filter(|guide| guide.begins_there()) {
            let [old, new] = &hints.moves[guide.of].named;
            let (Some(old_node), Some(new_node)) = (old.node, new.node) else {
                continue;
            };
            let Some((keys, calls)) = self.keys_on(OLD, [around, end.at.1], &old.way) else {
                continue;
            };
            let at = (old_node, calls);
            // What computes a value in the elements holds none of what is computed outside of them, nor the other way round.
            if self.end(OLD, at) != end || self.elements_of(OLD, at) != elements {
                continue;
            }
            let side = usize::from(self.stands_in(OLD, at, whole));
            *is_around |= side == 1;
            let there = (new_node, self.calls_on(NEW, guide.calls, (&new.way, &keys)));
            for held in self.holding(NEW, self.guides.island[NEW], there) {
                let at = (held.calls, held.cell);
                match hits[side].iter_mut().find(|known| known.at == at) {
                    Some(known) => known.is_around |= held.is_around,
                    None => hits[side].push(Hit {
                        at,
                        is_around: held.is_around,
                        is_there: held.is_there,
                    }),
                }
            }
        }
        Ok(())
    }

    /// Whether this cell of the new version holds a value over a tick.
    fn is_kept(&self, (_, cell): At) -> bool {
        match cell {
            Kept::Name(binding) => self.versions[NEW].cells.contains(&binding),
            Kept::Prev(_) => true,
        }
    }

    /// The name of a cell; none of one that has none.
    fn name_of(&self, side: usize, cell: Kept) -> Option<&str> {
        let of = self.versions[side].side;
        match cell {
            Kept::Name(k) => Some(of.local(of.scoped.bindings[k].name)),
            Kept::Prev(_) => None,
        }
    }

    /// The place in the new version that a cell of the old one finds by itself or by a hint that names it.
    fn own_place(&mut self, (calls, cell): At) -> Result<Option<At>, &'static str> {
        let side = self.versions[OLD].side;
        let body = self.part_at(cell.stands_at(side), calls)?;
        let (node, what) = cell.asked(side);
        let part = match self.leads(body, node, what)?.0 {
            Where::Cell(there) => return Ok(there.map(|(calls, k)| (calls, Kept::Name(k)))),
            Where::Part(part) => part,
        };
        let of = std::rc::Rc::clone(&self.guides.parts[part]);
        if of.codes[NEW] == Whose::Nothing {
            return Ok(None);
        }
        if side.is_in_a_sequence(node) {
            return Err(HINTS);
        }
        let found = self.found(of.codes, part);
        let Some(place) = found.bodies[OLD].place_of(node) else {
            return Ok(None);
        };
        let there = match cell {
            Kept::Name(k) => self.binder_of(&found, place, k)?.map(Kept::Name),
            Kept::Prev(_) => {
                let there = found.state(self.versions.each_ref(), place)?;
                there.map(|there| Kept::Prev(found.bodies[NEW].places[there].node))
            }
        };
        Ok(there.map(|there| (of.calls[NEW], there)))
    }

    /// The instances of the old version, each with its part.
    fn visits(&mut self) -> Result<Vec<Visit>, &'static str> {
        let mut out = vec![Visit {
            lying: Lying {
                instance: TOP,
                calls: NO_CALL,
                there: false,
                rest: false,
            },
            body: guide::WHOLE,
        }];
        let mut next = 0;
        while let Some(visit) = out.get(next) {
            let (lying, body) = (visit.lying, visit.body);
            next += 1;
            for (call, instance) in self.from.calls(lying.instance).collect::<Vec<_>>() {
                if self.is_of_a_method(call) {
                    continue;
                }
                let into = self.leads_into(call, lying.instance);
                let mut lying = Lying { instance, ..lying };
                let body = match into {
                    Leads::Step => self.step_below(body, call)?,
                    Leads::Element => {
                        let loops = &self.versions[OLD].side.checked.lies_there.loops;
                        lying.there |= loops.contains(&call);
                        lying.calls = self.calls_in(lying.calls, call, instance);
                        let k = self.from.is_alone(instance).map(|(k, _)| k);
                        self.below(body, (call, k))?
                    }
                    Leads::Operator => {
                        lying.calls = self.ways[OLD].calls.within(lying.calls, call);
                        self.below(body, (call, None))?
                    }
                };
                out.push(Visit { lying, body });
            }
        }
        Ok(out)
    }

    /// Finds out which cells hints lead to which others, before any other step.
    pub(super) fn follows_the_cells(&mut self) -> Result<(), &'static str> {
        let visits = self.visits()?;
        let side = self.versions[OLD].side;
        let mut held = Vec::new();
        for visit in &visits {
            let instance = visit.lying.instance;
            for (&(_, node), column) in self.from.values.range(super::range_of(instance)) {
                if !column.active.contains(&true) {
                    continue;
                }
                let cell = match self.named.get(&node) {
                    Some(k) if !self.versions[OLD].cells.contains(k) => continue,
                    Some(&k) => Kept::Name(k),
                    None => match side.scoped.roles[node] {
                        Role::Prev {
                            target: Target::Expression(_),
                            delay: None,
                            ..
                        } => Kept::Prev(node),
                        _ => continue,
                    },
                };
                held.push((visit, cell));
            }
        }
        let mut first = Vec::new();
        for &(visit, cell) in &held {
            let key = (visit.lying.instance, cell.node(side));
            let at = (visit.lying.calls, cell);
            let (is_around, there) = self.held_by_a_hint(at)?;
            // Also where the name that has its value now holds none over a tick, the hint alone says where it goes (SWAP-36).
            let is_hinted = is_around || !there.is_empty();
            let there: Vec<Hit> = there.into_iter().filter(|of| self.is_kept(of.at)).collect();
            let (node, what) = cell.asked(side);
            if (is_around || !there.is_empty()) && side.is_in_a_sequence(node) {
                return Err(HINTS);
            }
            let has_its_name =
                |swap: &Self, of: &Hit| swap.name_of(NEW, of.at.1) == swap.name_of(OLD, cell);
            let named = there.iter().filter(|of| has_its_name(self, of));
            let mut named: Vec<Hit> = named.copied().collect();
            let to = if is_around {
                let others = there.iter().filter(|of| of.is_around);
                named.extend(others.filter(|of| !has_its_name(self, of)));
                that_are_there(&named)?
            } else {
                let led = self.leads(visit.body, node, what)?.0;
                let own = match led {
                    Where::Cell(there) => {
                        let there = there.map(|(calls, k)| (calls, Kept::Name(k)));
                        there.filter(|&at| self.is_kept(at))
                    }
                    Where::Part(_) if !is_hinted => continue,
                    Where::Part(_) => self.own_place(at)?,
                };
                match (own, led) {
                    (Some(own), Where::Part(_)) => {
                        self.guides.cells.taken.entry(own).or_default().push(key);
                        first.push((visit.lying, cell, own));
                        continue;
                    }
                    (Some(own), _) => vec![own],
                    (None, _) => that_are_there(&named)?,
                }
            };
            let cells = &mut self.guides.cells;
            if is_hinted {
                for &there in &to {
                    cells.taken.entry(there).or_default().push(key);
                }
            }
            cells.done.insert(key);
            cells.led.push(Led {
                lying: visit.lying,
                cell,
                is_hinted,
                to,
            });
        }
        let cells = &mut self.guides.cells;
        let mut brought: HashMap<At, usize> = HashMap::new();
        let all = cells.led.iter().flat_map(|of| &of.to);
        for &there in all.chain(first.iter().map(|(_, _, own)| own)) {
            *brought.entry(there).or_default() += 1;
        }
        for (lying, cell, own) in first {
            let key = (lying.instance, cell.node(side));
            // It finds that as any other does, but where others are brought there, too, only one of them counts.
            if brought[&own] > 1 {
                cells.done.insert(key);
                cells.led.push(Led {
                    lying,
                    cell,
                    is_hinted: true,
                    to: vec![own],
                });
            } else {
                cells.first.insert(key);
            }
        }
        let held: Vec<(Lying, Kept)> = held
            .into_iter()
            .map(|(visit, cell)| (visit.lying, cell))
            .collect();
        self.follows_the_inputs(&visits, &held)
    }

    /// The names in the new version that are this one of the old version, whether or not they hold anything.
    fn homes(&mut self, at: At) -> Result<Vec<At>, &'static str> {
        let (is_around, there) = self.held_by_a_hint(at)?;
        if is_around {
            return that_are_there(&there);
        }
        let own = self.own_place(at)?.filter(|&at| self.is_kept(at));
        Ok(match own {
            Some(own) => vec![own],
            None => self.own_wire(at)?.into_iter().collect(),
        })
    }

    /// The name of the new version that is this one of the old version by its spot, whether or not they hold anything.
    fn own_wire(&mut self, (calls, cell): At) -> Result<Option<At>, &'static str> {
        let Kept::Name(k) = cell else {
            return self.own_place((calls, cell));
        };
        let side = self.versions[OLD].side;
        let body = self.part_at(cell.stands_at(side), calls)?;
        let node = side.scoped.bindings[k].form();
        let part = match self.leads(body, node, What::Name(k))?.0 {
            Where::Cell(there) => return Ok(there.map(|(calls, k)| (calls, Kept::Name(k)))),
            Where::Part(part) => part,
        };
        let of = std::rc::Rc::clone(&self.guides.parts[part]);
        if of.codes[NEW] == Whose::Nothing {
            return Ok(None);
        }
        let found = self.found(of.codes, part);
        let name = side.local(side.scoped.bindings[k].name);
        let wires = [OLD, NEW].map(|side| self.wires(side, &found.bodies[side], name));
        let [old, new] = &wires;
        let Some(&(spot, _)) = old.iter().find(|&&(_, of)| of == k) else {
            return Ok(None);
        };
        // The same spot, or that of the name where each body binds it once.
        let there = match (new.iter().any(|&(of, _)| of == spot), &old[..], &new[..]) {
            (true, ..) => spot,
            (false, [_], &[(there, _)]) => there,
            _ => return Ok(None),
        };
        let at = |wires: &[(Spot<'_>, usize)], spot: Spot<'_>| {
            let there = wires.iter().filter(|&&(of, _)| of == spot);
            there.map(|&(_, k)| k).collect::<Vec<usize>>()
        };
        let (old, new) = (at(old, spot), at(new, there));
        if old.len() != new.len() {
            return Ok(None);
        }
        let there = old.iter().position(|&of| of == k).map(|at| new[at]);
        Ok(there.map(|there| (of.calls[NEW], Kept::Name(there))))
    }

    /// The bindings of this name in a body, each with its spot; those of a `for-each` in the body that it computes.
    fn wires(&self, side: usize, body: &Body<'v>, name: &str) -> Vec<(Spot<'v>, usize)> {
        let version = &self.versions[side];
        let of = version.side;
        let mut out = Vec::new();
        for place in &body.places {
            if place.part != Part::Head
                && matches!(of.scoped.roles[place.node], Role::ForEach { .. })
            {
                continue;
            }
            for &k in version.forms.get(&place.node).into_iter().flatten() {
                let its = of.local(of.scoped.bindings[k].name);
                if its == name && !body.led().names.contains(&k) {
                    out.push((place.spot(its), k));
                }
            }
        }
        out
    }

    /// The inputs of the calls through which only one place of a hint leads, wherever something has state behind that of the
    /// old version (SWAP-56).
    fn follows_the_inputs(
        &mut self,
        visits: &[Visit],
        held: &[(Lying, Kept)],
    ) -> Result<(), &'static str> {
        let hints = std::rc::Rc::clone(&self.guides.hints);
        let mut seen = HashSet::new();
        for visit in visits {
            // Which hints begin in its body and in those around it, and whose way leads to it.
            let mut bodies = Vec::new();
            for (of, _, into) in self.way_from_outside(visit.lying.instance) {
                if into == Leads::Operator {
                    bodies.push(of);
                }
            }
            bodies.insert(0, TOP);
            for instance in bodies {
                let of = visits.iter().find(|of| of.lying.instance == instance);
                let of = of.expect("every instance has its part");
                let part = std::rc::Rc::clone(&self.guides.parts[of.body]);
                for guide in part.guides.iter().filter(|guide| guide.begins_there()) {
                    let ways = hints.moves[guide.of].named.each_ref().map(|of| &of.way[..]);
                    if ways
                        .iter()
                        .all(|way| way.iter().all(|step| step.into != Into::Call))
                    {
                        continue;
                    }
                    let through = [instance, visit.lying.instance];
                    let Some(keys) = self.leads_through(ways[OLD], through) else {
                        continue;
                    };
                    if !seen.insert((instance, guide.of, keys.clone())) {
                        continue;
                    }
                    let crossed = [OLD, NEW].map(|side| {
                        let calls = ways[side].iter().enumerate();
                        let calls = calls.filter(|(_, step)| step.into == Into::Call);
                        let calls = calls.map(|(k, step)| {
                            let way = &ways[side][..=k];
                            let calls = self.calls_on(side, part.calls[side], (way, &keys));
                            let defop = self.versions[side].side.operator_at(step.node);
                            (
                                calls,
                                defop.expect("a way leads through calls of operators"),
                            )
                        });
                        calls.collect::<Vec<_>>()
                    });
                    self.hands_over(crossed, visit.lying.instance, held)?;
                }
            }
        }
        Ok(())
    }

    /// The number of the key of each element that this way leaves open, where it leads from the one instance of the old
    /// version to the other one, or to one around that.
    fn leads_through(
        &mut self,
        way: &[super::hints::Step],
        [from, to]: [usize; 2],
    ) -> Option<Vec<Option<usize>>> {
        let mut inside = self.way_from_outside(to).into_iter();
        if from != TOP {
            inside.by_ref().find(|&(instance, ..)| instance == from);
        }
        let mut inside = inside.filter(|&(_, _, into)| into != Leads::Step);
        let mut keys = Vec::new();
        for step in way {
            let (instance, node, _) = inside.next()?;
            let k = self.from.is_alone(instance).map(|(k, _)| k);
            match &step.into {
                _ if step.node != node => return None,
                Into::Element(key) if self.guides.number_of(key) != k => return None,
                Into::EachElement => keys.push(k),
                Into::Element(_) | Into::Call => {}
            }
        }
        Some(keys)
    }

    /// The inputs of those of these calls, each with its operator, that only one of the two ways of a hint leads through,
    /// where something has state in the instance `through` of the old version, to which its way there leads.
    fn hands_over(
        &mut self,
        crossed: [Vec<(usize, usize)>; 2],
        through: usize,
        held: &[(Lying, Kept)],
    ) -> Result<(), &'static str> {
        let sides = self.versions.each_ref().map(|of| of.side);
        let hints = &self.guides.hints;
        let name =
            |side: usize, defop: usize| sides[side].called(sides[side].scoped.defops[defop].node);
        let names = [OLD, NEW].map(|side| {
            let names = crossed[side]
                .iter()
                .map(|&(_, defop)| match hints.goes_by(side, defop) {
                    Some(new) => name(NEW, new),
                    None => name(side, defop),
                });
            names.collect::<Vec<_>>()
        });
        for side in [OLD, NEW] {
            let calls = crossed[side].iter().zip(&names[side]);
            let calls = calls.filter(|(_, name)| !names[NEW - side].contains(name));
            let calls: Vec<(usize, usize)> = calls.map(|(&of, _)| of).collect();
            for &(call, defop) in &calls {
                let form = sides[side].scoped.defops[defop].node;
                let inputs = self.versions[side].forms.get(&form).cloned();
                let mut inputs = inputs.unwrap_or_default();
                inputs.retain(|k| self.versions[side].cells.contains(k));
                for input in inputs {
                    let Some(name) = self.wire_outside(side, (call, input), &calls) else {
                        continue;
                    };
                    let name = (name.0, Kept::Name(name.1));
                    let input = (call, Kept::Name(input));
                    if side == NEW {
                        for &(lying, cell) in held {
                            if self.homes((lying.calls, cell))?.contains(&name) {
                                self.hands((lying, cell), input, through)?;
                            }
                        }
                        continue;
                    }
                    let is_it = |of: &&(Lying, Kept)| (of.0.calls, of.1) == input;
                    if let Some(&of) = held.iter().find(is_it) {
                        for there in self.homes(name)? {
                            if self.is_kept(there) {
                                self.hands(of, there, through)?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Notes that this cell of the old version goes there as an input or as the name that is handed to one: where something
    /// has state in the instance `through`.
    fn hands(
        &mut self,
        (lying, cell): (Lying, Kept),
        to: At,
        through: usize,
    ) -> Result<(), &'static str> {
        if let Some((input, all)) = self.goes_from((lying, cell), to, through)? {
            let from = (lying.instance, cell.node(self.versions[OLD].side));
            let cells = &mut self.guides.cells;
            *cells.handed.entry(from).or_default() |= all;
            cells.inputs.push(input);
        }
        Ok(())
    }

    /// From which lanes this cell of the old version goes there, by the elements around the instance `through`, and whether none
    /// of them is lost; none where nothing goes.
    fn goes_from(
        &mut self,
        (lying, cell): (Lying, Kept),
        (calls, there): At,
        through: usize,
    ) -> Result<Option<(Input, bool)>, &'static str> {
        let from = (lying.instance, cell.node(self.versions[OLD].side));
        let node = there.stands_at(self.versions[NEW].side);
        let deep = self.loops_there((calls, node));
        let mut loops = self.loops_from_outside(through);
        let mine = self.loops_from_outside(lying.instance);
        if !loops.starts_with(&mine) || loops.len() < deep {
            return Err(HINTS);
        }
        // The lanes that go nowhere yet.
        let mut left = self.from.values[&from].active.to_vec();
        let mut taken: Vec<Option<usize>> = Vec::new();
        for lane in self.in_use(through) {
            // Where it lies in each of the loops around it, from outside in.
            let mut lanes = vec![lane];
            for instance in loops.iter().rev() {
                let element = &self.from.elements[instance][lanes[lanes.len() - 1]];
                lanes.push(element.as_ref().expect("it is in use").around);
            }
            lanes.reverse();
            let [lane, to] = [mine.len(), deep].map(|deep| lanes[deep]);
            if self.from.values[&from].active.get(lane) != Some(&true) {
                continue;
            }
            left[lane] = false;
            taken.resize(taken.len().max(to + 1), None);
            taken[to] = Some(match taken[to] {
                Some(other) if other != lane => self.later(from, [other, lane])?,
                _ => lane,
            });
        }
        if taken.is_empty() {
            return Ok(None);
        }
        // Of several that go to one, none is lost.
        let all = !left.contains(&true);
        let mut each = taken.iter().enumerate();
        let is_its_own = each.all(|(to, lane)| lane.is_none_or(|lane| lane == to));
        let lanes = match all && deep == mine.len() && is_its_own {
            true => None,
            false => Some(taken),
        };
        loops.truncate(deep);
        let input = Input {
            lying,
            cell,
            to: (calls, there),
            loops,
            lanes,
        };
        Ok(Some((input, all)))
    }

    /// The lanes of this instance of the old version in which something has state: in it or in what is called from there.
    fn in_use(&self, instance: usize) -> Vec<usize> {
        let old = &self.versions[OLD];
        let is_no_cell = |node: usize| {
            let name = self.named.get(&node);
            name.is_some_and(|name| !old.cells.contains(name))
        };
        let inside = self.from.in_use(instance, &is_no_cell);
        let came = self.from.came.get(&instance);
        let is_in_use = |lane: usize| inside.get(lane) == Some(&true);
        let elements = self.from.elements.get(&instance);
        let elements = elements.map(|of| of.iter().map(Option::is_some).collect());
        let alone = self.from.is_alone(instance).map(|(_, of)| of.to_vec());
        match elements.or(alone) {
            // An element has a bit, unless it only came with a swap.
            Some(elements) => {
                let there = (0..elements.len()).filter(|&lane| {
                    let came = came.is_some_and(|came| came.get(lane) == Some(&true));
                    elements[lane] && (!came || is_in_use(lane))
                });
                there.collect()
            }
            None => (0..inside.len()).filter(|&lane| is_in_use(lane)).collect(),
        }
    }

    /// Of two lanes of a cell of the old version the one that was computed last (SWAP-67).
    fn later(&self, at: Key, lanes: [usize; 2]) -> Result<usize, &'static str> {
        let ticks = self.from.computed.get(&at);
        let ticks = lanes.map(|lane| ticks?.of(lane));
        let [one, other] = lanes;
        match ticks {
            [Some(a), Some(b)] if a != b => Ok(if a < b { other } else { one }),
            _ => {
                let column = &*self.from.values[&at];
                are_same([column; 2], lanes)?.then_some(one).ok_or(HINTS)
            }
        }
    }

    /// The name from which an input of one of these calls gets its value, over each of them; none where that is no name.
    fn wire_outside(
        &self,
        side: usize,
        (mut calls, mut binding): (usize, usize),
        over: &[(usize, usize)],
    ) -> Option<(usize, usize)> {
        let version = &self.versions[side];
        let scoped = version.side.scoped;
        while let Some(&(_, defop)) = over.iter().find(|&&(call, _)| call == calls)
            && scoped.bindings[binding].form() == scoped.defops[defop].node
        {
            let (call, around) = self.ways[side].calls.innermost(calls)?;
            let given = version.origins.handed_by(call, binding)?;
            // What stands in the operator itself if the call hands it nothing is no name outside.
            if !(call..scoped.ends[call]).contains(&given) {
                return None;
            }
            version.side.tree.name(given)?;
            binding = version.origins.binding(given)?;
            let stands_at = Kept::Name(binding).stands_at(version.side);
            calls = self.elements_around(side, around, stands_at);
        }
        Some((calls, binding))
    }

    /// Whether the place of this cell of the old version is said by a hint, so that no other step asks for it.
    pub(super) fn is_led(&self, key: Key) -> bool {
        self.guides.cells.done.contains(&key)
    }

    /// The lanes in which a cell of the old version that finds this one by itself may not go there: where a hint gives it to
    /// another one (SWAP-36), which one element can have and the next one not.
    fn taken_lanes(&self, pair: &Pair, key: Key, there: Kept) -> Vec<bool> {
        let cells = &self.guides.cells;
        let taken = cells.taken.get(&(pair.calls[NEW], there));
        let Some(taken) = taken.filter(|_| !cells.first.contains(&key)) else {
            return Vec::new();
        };
        let mut lanes = Vec::new();
        for &of in taken {
            // An element keeps its lane in the new version, also where it comes from another `for-each`.
            let theirs = self.from.lanes_at(of);
            lanes.resize(lanes.len().max(theirs.len()), false);
            for (lane, is_there) in lanes.iter_mut().zip(theirs) {
                *lane |= is_there;
            }
        }
        lanes
    }

    /// What this cell of the old version holds goes to that one, which it finds by itself, in the lanes in which it may; what
    /// stays behind, if anything does.
    pub(super) fn goes_by_itself(
        &mut self,
        pair: &Pair,
        key: Key,
        [cell, there]: [Kept; 2],
    ) -> Result<Option<State>, &'static str> {
        let goes_on = |swap: &mut Self, cells: &State| match (cell, there) {
            (Kept::Name(a), Kept::Name(b)) => swap.takes_a_name(pair, [a, b], cells),
            (Kept::Prev(a), Kept::Prev(b)) => swap.takes_a_form(pair, [a, b], cells, None),
            _ => unreachable!("a name goes to a name by itself, and a form to a form"),
        };
        let taken = self.taken_lanes(pair, key, there);
        let from = self.from;
        if !taken.contains(&true) {
            let goes_on = goes_on(self, from)?;
            return Ok((!goes_on).then(|| from.only_at(key)));
        }
        let [mut goes, mut stays] = [from.only_at(key), from.only_at(key)];
        goes.leave_at(key, &taken);
        let lanes = goes.lanes_at(key);
        if lanes.contains(&true) && goes_on(self, &goes)? {
            stays.leave_at(key, &lanes);
        }
        Ok(Some(stays))
    }

    /// The node of a cell that holds the value of an expression.
    fn node_of(&self, of: Of) -> Option<usize> {
        match of {
            Of::Name(binding) => Some(self.versions[OLD].side.scoped.bindings[binding].name),
            Of::Form(node) => Some(node),
            Of::Readback(_) => None,
        }
    }

    /// Whether a hint alone says where this cell goes, so that nothing else asks what becomes of it.
    pub(super) fn goes_by_a_hint(&self, lying: Lying, of: Of) -> bool {
        let node = self.node_of(of);
        node.is_some_and(|node| self.guides.cells.done.contains(&(lying.instance, node)))
    }

    /// Whether an input takes the value of this cell, so that it is not lost.
    pub(super) fn is_handed(&self, lying: Lying, of: Of) -> Result<bool, &'static str> {
        let node = self.node_of(of);
        let handed = node.and_then(|node| self.guides.cells.handed.get(&(lying.instance, node)));
        match handed {
            Some(false) => Err(HINTS),
            handed => Ok(handed.is_some()),
        }
    }

    /// Brings the cells that hints name to their places.
    pub(super) fn brings_the_cells(&mut self) -> Result<(), &'static str> {
        let led = std::mem::take(&mut self.guides.cells.led);
        for of in &led {
            let goes_on = match of.to.first() {
                Some(&first) => self.brings((of.lying, of.cell), first, true)?,
                None => false,
            };
            if goes_on || self.looks {
                continue;
            }
            let key = (of.lying.instance, of.cell.node(self.versions[OLD].side));
            let column = self.from.values.get(&key).map(|cell| &**cell);
            if !of.is_hinted {
                // It may still go by its content.
                self.guides.cells.done.remove(&key);
                self.loses(of.lying, of.cell.of(), column)?;
            } else if !self.is_handed(of.lying, of.cell.of())? {
                let firm = self.is_a_loss(of.lying, of.cell.of(), column)?;
                self.lost = self.lost.max(firm);
            }
        }
        for of in &led {
            for &there in of.to.iter().skip(1) {
                self.brings((of.lying, of.cell), there, false)?;
            }
        }
        Ok(())
    }

    /// Brings the inputs to their places (SWAP-56).
    pub(super) fn brings_the_inputs(&mut self) -> Result<(), &'static str> {
        let inputs = std::mem::take(&mut self.guides.cells.inputs);
        for input in &inputs {
            self.brings_to(input, false)?;
        }
        Ok(())
    }

    /// Brings what this cell of the old version holds to that one of the new version; `is_first` where that is the one that it
    /// is, and no other one that holds the same value (SWAP-51).
    fn brings(
        &mut self,
        (lying, cell): (Lying, Kept),
        to: At,
        is_first: bool,
    ) -> Result<bool, &'static str> {
        let loops = self.loops_from_outside(lying.instance);
        let node = to.1.stands_at(self.versions[NEW].side);
        // The elements that no hint names come together in one that a hint names.
        if self.loops_there((to.0, node)) < loops.len() {
            let input = self.goes_from((lying, cell), to, lying.instance)?;
            return input.map_or(Ok(true), |(input, _)| self.brings_to(&input, is_first));
        }
        let input = Input {
            lying,
            cell,
            to,
            loops,
            lanes: None,
        };
        self.brings_to(&input, is_first)
    }

    /// The expression whose value this cell of the old version holds, or where it lies if it holds that of none.
    fn stands_at(&self, cell: Kept) -> usize {
        let side = self.versions[OLD].side;
        match cell {
            Kept::Name(k) => {
                let of = &side.scoped.bindings[k];
                let is_the_same = |other: &&Binding| {
                    other.form() == of.form()
                        && side.tree.name(other.name) == side.tree.name(of.name)
                };
                let same = side.scoped.bindings.iter().filter(is_the_same);
                let last = same.map(|of| of.expression).max();
                last.unwrap_or(of.expression)
            }
            Kept::Prev(node) => side.tree.children(node)[1],
        }
    }

    /// How much this cell counts among those that go to that one, computed in this tick.
    fn rank(&mut self, of: Brought, tick: Option<u64>, to: At) -> Result<Rank, &'static str> {
        let stands_at = self.stands_at(of.cell.1);
        let is_its_own = self.own_place(of.cell)? == Some(to);
        // A value is there, so there is a tick that has computed it.
        Ok((tick.ok_or(FAULT)?, is_its_own, stands_at))
    }

    /// Brings what a cell holds to another one. Of several that go to one, only the one with the greatest [`Rank`] stays in
    /// each lane.
    fn brings_to(&mut self, input: &Input, is_first: bool) -> Result<bool, &'static str> {
        let &Input {
            lying,
            cell,
            to: (calls, there),
            ref loops,
            ref lanes,
        } = input;
        let sides = self.versions.each_ref().map(|of| of.side);
        let node = there.stands_at(sides[NEW]);
        let lanes_there = match lanes {
            Some(lanes) => lanes.iter().map(Option::is_some).collect(),
            None => self.lanes_of(lying.instance),
        };
        let to = self.instance_of((loops, &lanes_there), lying.there, (calls, node));
        let to = to.map_err(|reason| match reason {
            super::GPU_STATE => HINTS,
            reason => reason,
        })?;
        let Some((instance, is_in_a_loop)) = to else {
            return Ok(false);
        };
        let calls = [lying.calls, calls];
        let mut pair = Pair::of_a_cell(
            [lying.instance, instance],
            calls,
            [lying.there, is_in_a_loop],
        );
        pair.varied = self.are_varied(calls);
        let from = (lying.instance, cell.node(sides[OLD]));
        let to = (instance, there.node(sides[NEW]));
        let mine = Brought {
            cell: (lying.calls, cell),
            is_first,
        };
        let mut before = self.to.only_at(to);
        let mut held = match lanes {
            Some(_) if lying.there || is_in_a_loop => return Err(HINTS),
            Some(lanes) => self.from.only_in_lanes(from, lanes),
            None => self.from.only_at(from),
        };
        let mut taken = before.lanes_at(to);
        let mut brought = self.guides.cells.brought.remove(&to).unwrap_or_default();
        let mut counts = vec![false; taken.len()];
        for lane in active(&held.values[&from]) {
            let theirs = brought.get(lane).copied().flatten();
            let Some(theirs) = theirs.filter(|_| taken.get(lane) == Some(&true)) else {
                continue;
            };
            let tick = |of: &State, at: Key| of.computed.get(&at)?.of(lane);
            let ticks = [tick(&held, from), tick(&before, to)];
            if are_same([&held.values[&from], &before.values[&to]], [lane; 2])? {
                // Which one it is shows only where another swap asks for the tick.
                counts[lane] = ticks[0] > ticks[1];
                continue;
            }
            let ranks = [
                self.rank(mine, ticks[0], input.to)?,
                self.rank(theirs, ticks[1], input.to)?,
            ];
            counts[lane] = match ranks[0].cmp(&ranks[1]) {
                // Of two of one expression no sentence says which one it is.
                Ordering::Equal => return Err(HINTS),
                // The model goes by that first.
                order if is_first != theirs.is_first && order.is_gt() != is_first => {
                    return Err(FAULT);
                }
                order => order.is_gt(),
            };
        }
        before.leave_at(to, &counts);
        taken = before.lanes_at(to);
        held.leave_at(from, &taken);
        let comes = held.lanes_at(from);
        if !comes.contains(&true) {
            self.guides.cells.brought.insert(to, brought);
            return Ok(true);
        }
        let went = self.went.get(&from).cloned();
        let goes_on = match (cell, there) {
            (Kept::Name(a), Kept::Name(b)) => self.takes_a_name(&pair, [a, b], &held)?,
            (Kept::Prev(a), Kept::Prev(b)) => self.takes_a_form(&pair, [a, b], &held, None)?,
            _ => self.takes_a_value(&pair, [cell, there], &held.values[&from])?,
        };
        if goes_on {
            if let Some(lanes) = lanes {
                self.goes_in_lanes(from, went, lanes);
            }
            match held.computed.remove(&from) {
                Some(computed) => _ = self.to.computed.insert(to, computed),
                None => _ = self.to.computed.remove(&to),
            }
            self.to.join_at(to, &before);
            brought.resize(brought.len().max(comes.len()), None);
            let lanes = brought.iter_mut().zip(&comes);
            lanes
                .filter(|(_, comes)| **comes)
                .for_each(|(of, _)| *of = Some(mine));
        }
        self.guides.cells.brought.insert(to, brought);
        Ok(goes_on)
    }

    /// Notes that of a cell of the old version these lanes went to the new one, beside those that `went` before.
    fn goes_in_lanes(&mut self, from: Key, went: Option<Vec<bool>>, lanes: &[Option<usize>]) {
        let mut went = went.unwrap_or_default();
        for &lane in lanes.iter().flatten() {
            went.resize(went.len().max(lane + 1), false);
            went[lane] = true;
        }
        self.went.insert(from, went);
    }

    /// What a name holds goes to a `prev` that looks back at none, or the reverse.
    fn takes_a_value(
        &mut self,
        pair: &Pair,
        [cell, there]: [Kept; 2],
        column: &Column,
    ) -> Result<bool, &'static str> {
        let sides = self.versions.each_ref().map(|of| of.side);
        let reads = |side: usize, cell: Kept| match cell {
            Kept::Name(k) => self.versions[side].reads(k),
            Kept::Prev(node) => node,
        };
        let begins = [reads(OLD, cell), reads(NEW, there)];
        let nodes = [cell.node(sides[OLD]), there.node(sides[NEW])];
        if !self.goes_on(pair, cell.of(), nodes, begins[NEW], Some(column))? {
            return Ok(false);
        }
        let places = [OLD, NEW].map(|side| (pair.instances[side], nodes[side]));
        self.notes_sizes(pair, [cell.of(), there.of()], places, column)?;
        let read_by = match there {
            Kept::Name(k) => Cell::Named(k),
            Kept::Prev(node) => match sides[NEW].scoped.roles[node] {
                Role::Prev {
                    start: Some(start), ..
                } => Cell::Start(start),
                _ => Cell::Unread,
            },
        };
        let column = self.refitted(pair, cell.of(), begins, read_by, column, None)?;
        let [from, to] = places;
        let to = self.moved(from, to);
        self.to.values.insert(to, column.into());
        Ok(true)
    }
}
