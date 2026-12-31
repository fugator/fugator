//! What a swap makes of the pools in a cell (SWAP-28 to SWAP-33): each gets as many places as the new
//! version writes for it, and its `:overflow`.
//!
//! How many that are, the `:capacity` of the `pool` says from which the value comes. The way there goes
//! through names, calls and the forms that pass a pool on, and the way to the number through names,
//! parameters and the operators that compute. Where a way leads further, the swap goes on only if both
//! versions say the same there.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::code::Codes;
use super::fleeting::Side;
use super::forms::Version;
use super::structure::{Depends, Origins};
use super::{GPU_STATE, NEW, OLD};
use crate::Size;
use crate::column::{Column, Data, Extent, Place, Pools};
use crate::compute::collections::{ELEMENTS, MOST_ELEMENTS, count};
use crate::compute::instances::Types;
use crate::compute::literal::literal;
use crate::compute::operators;
use crate::compute::raster::size_of;
use crate::part::FAULT;
use crate::read::Bracket;
use crate::scope::{Declared, Role, Target};
use crate::stored::SHAPES;

/// The reason to stop at more ways than these from a cell to a `pool`.
pub(super) const WAYS: &str = "more ways to a pool than the engine follows";
pub(super) const MOST_WAYS: usize = 1 << 16;

/// The forms that give a raster of the size that they say, and those that say a size by numbers.
const SIZED: [&str; 3] = ["generate", "fill", "size-of"];
const MEASURES: [&str; 3] = ["rel", "pixels", "vox"];

/// No call around: the body of an island.
pub(super) const NO_CALL: usize = 0;

/// The calls of operators around the instances of a version, each with those around it.
pub(super) struct Calls {
    /// The number of the calls around each, and its node.
    all: Vec<(usize, usize)>,
    numbers: HashMap<(usize, usize), usize>,
    /// How many nodes the version has: an element of a `for-each` that a hint names by its key is among these calls, too,
    /// and has the node of that and as many more as in [`super::super::keyed`].
    pub(super) nodes: usize,
}

impl Default for Calls {
    fn default() -> Calls {
        Calls {
            all: vec![(NO_CALL, usize::MAX)],
            numbers: HashMap::new(),
            nodes: usize::MAX,
        }
    }
}

impl Calls {
    /// The number of this call within these.
    pub(super) fn within(&mut self, around: usize, call: usize) -> usize {
        let Calls { all, numbers, .. } = self;
        *numbers.entry((around, call)).or_insert_with(|| {
            all.push((around, call));
            all.len() - 1
        })
    }

    /// The number of the element with this key of this `for-each` within these calls.
    pub(super) fn within_an_element(&mut self, around: usize, node: usize, k: usize) -> usize {
        self.within(around, node + (k + 1) * self.nodes)
    }

    /// The last step into these calls: its node, the number of the key where it is one into an element, and the number of
    /// those around it.
    pub(super) fn last(&self, calls: usize) -> Option<(usize, Option<usize>, usize)> {
        let (around, place) = self.all[calls];
        let k = (place / self.nodes).checked_sub(1);
        (calls != NO_CALL).then_some((place % self.nodes, k, around))
    }

    /// The same calls without any elements among them.
    pub(super) fn without_elements(&mut self, calls: usize) -> usize {
        let calls = self.seen_from_outside(calls);
        calls
            .iter()
            .fold(NO_CALL, |all, &call| self.within(all, call))
    }

    /// The nodes of these calls, the outermost first.
    pub(super) fn seen_from_outside(&self, mut calls: usize) -> Vec<usize> {
        let mut out = Vec::new();
        while let Some((call, around)) = self.innermost(calls) {
            out.push(call);
            calls = around;
        }
        out.reverse();
        out
    }

    /// The innermost of these calls, and the number of those around it.
    pub(super) fn innermost(&self, mut calls: usize) -> Option<(usize, usize)> {
        loop {
            match self.last(calls)? {
                (_, Some(_), around) => calls = around,
                (call, None, around) => return Some((call, around)),
            }
        }
    }
}

/// An expression in an instance: its node and the number of the calls around it.
pub(super) type In = (usize, usize);

/// What a version writes of a pool.
struct Written {
    size: Traced,
    ring: bool,
    /// The code of all that its `:init` may depend on.
    init: Option<u32>,
    on_the_gpu: bool,
}

/// What a cell is read by.
#[derive(Clone, Copy)]
pub(super) enum Cell {
    /// Each `prev` on this name.
    Named(usize),
    /// The `prev` whose start value this is, itself.
    Start(usize),
    /// No `prev`.
    Unread,
    /// No `prev`, and the cell holds a pool only as a part of what it keeps, as that of a `changed?` does.
    Within,
}

/// The forms that a start value may not go through on the way to its pool, if it shall fill new places: they
/// change the pool, or keep one.
const CHANGING: [&str; 6] = [
    "append",
    "filter",
    "for-each",
    "prev",
    "every-when",
    "every",
];

/// An expression with what gives its names their values in their place.
#[derive(Clone, Copy)]
struct Traced {
    /// The code of that.
    code: u32,
    /// The number that it gives; none where the way to it leads further.
    number: Option<Number>,
}

/// A number that the text shows.
#[derive(Clone, Copy, Debug)]
enum Number {
    Int(i32),
    Float(f32),
}

impl Number {
    fn of(data: &Data) -> Option<Number> {
        match data {
            Data::Int(of) => Some(Number::Int(of[0])),
            Data::Float(of) => Some(Number::Float(of[0])),
            _ => None,
        }
    }

    /// The same as the only one of its kind.
    fn data(self) -> Data {
        match self {
            Number::Int(of) => Data::Int(vec![of].into()),
            Number::Float(of) => Data::Float(vec![of].into()),
        }
    }

    fn whole(self) -> Option<i32> {
        match self {
            Number::Int(of) => Some(of),
            Number::Float(_) => None,
        }
    }
}

/// The size of a raster as a version writes it.
pub(super) struct Sized {
    /// The code of the size; where the way to it leads further, that of all it may depend on.
    pub(super) code: u32,
    /// Its sides, where the text shows them.
    sides: Option<Vec<Number>>,
}

impl Sized {
    /// How large that is in a run with this size of reference; none where the text does not show it.
    pub(super) fn measured(&self, reference: Size) -> Result<Option<Extent>, &'static str> {
        let Some(sides) = &self.sides else {
            return Ok(None);
        };
        let sides: Vec<Data> = sides.iter().map(|side| side.data()).collect();
        size_of(reference, &sides.iter().collect::<Vec<_>>(), 0).map(Some)
    }
}

/// The ways to the pools of one version.
#[derive(Default)]
pub(super) struct Ways {
    pub(super) calls: Calls,
    /// Each as the code of this number has it.
    traced: HashMap<(usize, In), Traced>,
    /// What the type variables stand for in the operators to which these calls lead.
    types: HashMap<usize, Arc<Types>>,
    visits: usize,
}

impl Ways {
    /// What the type variables stand for in the operator to which these calls lead.
    fn types_at(&mut self, version: &Version<'_>, calls: usize) -> Arc<Types> {
        if let Some(types) = self.types.get(&calls) {
            return Arc::clone(types);
        }
        let all = self.calls.seen_from_outside(calls);
        let types = all.into_iter().fold(Types::default(), |around, call| {
            version.types_at(call, &around)
        });
        let types = Arc::new(types);
        self.types.insert(calls, Arc::clone(&types));
        types
    }

    /// Where the value of this form or of this expression of a name lies, in the operator to which its calls lead.
    pub(super) fn side_of(&mut self, version: &Version<'_>, of: In) -> Result<Side, &'static str> {
        let told = &version.side.checked.lies_there;
        let (node, calls) = of;
        if told.rasters.contains(&node) || told.pools.contains(&node) {
            return Ok(Side::There);
        }
        if let Some(&variable) = told.varied.get(&node) {
            match self.types_at(version, calls).get(variable) {
                Some(Declared::Raster(..)) => return Ok(Side::There),
                // No type is written for a pool.
                None | Some(Declared::Untyped) => {}
                _ => return Ok(Side::Here),
            }
        } else if !told.open.contains(&node) {
            return Ok(Side::Here);
        }
        let (sources, _) = self.sources(version, of)?;
        let roles = &version.side.scoped.roles;
        let is_one = |&(node, _): &In| matches!(roles[node], Role::Pool { .. });
        if !told.open.contains(&node) && !sources.iter().any(is_one) {
            return Ok(Side::Here);
        }
        let sides = sources
            .iter()
            .map(|&(node, _)| version.is_surely_there(node));
        let sides: Vec<Option<bool>> = sides.collect();
        Ok(match sides.contains(&Some(false)) {
            true => Side::Here,
            false if sides.contains(&None) => Side::Open,
            false => Side::There,
        })
    }

    /// What the version writes of the pools from which this value may come; of a value that only holds
    /// some, all it may depend on.
    fn written(
        &mut self,
        codes: &mut Codes,
        version: &Version<'_>,
        of: In,
        is_a_pool: bool,
    ) -> Result<Vec<Written>, &'static str> {
        let sources = match is_a_pool {
            true => self.sources(version, of)?.0,
            false => vec![of],
        };
        Ok(self.all_written(codes, version, sources))
    }

    /// The same of these expressions, each one that `sources` gives.
    fn all_written(
        &mut self,
        codes: &mut Codes,
        version: &Version<'_>,
        sources: Vec<In>,
    ) -> Vec<Written> {
        let sources = sources.into_iter();
        let written = sources.map(|(node, calls)| match version.side.scoped.roles[node] {
            Role::Pool {
                capacity,
                init,
                kind,
                ..
            } => Written {
                size: self.traced(codes, version, (capacity, calls)),
                ring: kind.ring,
                init: init.map(|init| self.traced(codes, version, (init, calls)).code),
                on_the_gpu: kind.on_the_gpu,
            },
            _ => Written {
                size: self.traced(codes, version, (node, calls)),
                ring: false,
                init: None,
                on_the_gpu: version.lies_there(node),
            },
        });
        written.collect()
    }

    /// Whether every pool that this expression may give lies on the CPU.
    pub(super) fn lie_here(&mut self, version: &Version<'_>, of: In) -> Result<bool, &'static str> {
        let (sources, _) = self.sources(version, of)?;
        let mut sources = sources.into_iter();
        Ok(sources.all(|(node, _)| !version.lies_there(node)))
    }

    /// The size of the raster that this expression gives.
    pub(super) fn size(&mut self, codes: &mut Codes, version: &Version<'_>, mut of: In) -> Sized {
        loop {
            while version.side.tree.name(of.0).is_some()
                && let Some(given) = self.given(&version.origins, of)
            {
                of = given;
            }
            let (node, calls) = of;
            let parts = version.side.tree.children(node);
            match version.origins.built_in(node) {
                Some(head) if SIZED.contains(&head) => of = (parts[1], calls),
                Some(head) if MEASURES.contains(&head) => {
                    let sides = parts[1..].iter();
                    let sides = sides.map(|&part| self.traced(codes, version, (part, calls)));
                    let sides: Vec<Traced> = sides.collect();
                    let head = version.code.head(version.side.tree, node);
                    let out = [head].into_iter().chain(sides.iter().map(|side| side.code));
                    return Sized {
                        code: codes.bracket(Bracket::Round, out.collect()),
                        sides: sides.iter().map(|side| side.number).collect(),
                    };
                }
                _ => {
                    let Some(size) = version.side.scoped.picture_read(version.side.tree, node)
                    else {
                        return Sized {
                            code: self.traced(codes, version, of).code,
                            sides: None,
                        };
                    };
                    // No text of a program has a space before it. The model does not follow a read to its size, so where
                    // that changes it does not know how large the picture was.
                    let code = size.map(|side| codes.word(&format!(" {side}")));
                    return Sized {
                        code: codes.bracket(Bracket::Square, code.to_vec()),
                        sides: None,
                    };
                }
            }
        }
    }

    /// The expressions from which the pool that this one gives may come, in the order of the text: each a
    /// `pool`, or one from which the way leads further. With them whether a form on the way changes it.
    fn sources(&mut self, version: &Version<'_>, of: In) -> Result<(Vec<In>, bool), &'static str> {
        let (tree, scoped) = (version.side.tree, version.side.scoped);
        let (mut out, mut seen, mut todo) = (Vec::new(), HashSet::new(), vec![of]);
        let mut changes = false;
        while let Some(of) = todo.pop() {
            if !seen.insert(of) {
                continue;
            }
            if seen.len() > MOST_WAYS {
                return Err(WAYS);
            }
            let (node, calls) = of;
            let head = version.origins.built_in(node);
            changes |= head.is_some_and(|head| CHANGING.contains(&head));
            let from: Option<Vec<In>> = match scoped.roles[node] {
                // A hole gives no pool (HOLE-01).
                _ if scoped.blanks.contains(&node) => Some(Vec::new()),
                _ if tree.name(node).is_some() => {
                    self.given(&version.origins, of).map(|given| vec![given])
                }
                // It calls itself.
                Role::Call { .. } if self.calls.seen_from_outside(calls).contains(&node) => None,
                Role::Call { defop, .. } if scoped.defops[defop].method.is_none() => {
                    let body = &scoped.defops[defop].body;
                    Some(vec![(body[body.len() - 1], self.calls.within(calls, node))])
                }
                _ => passed_on(version, node)
                    .map(|from| from.into_iter().map(|node| (node, calls)).collect()),
            };
            match from {
                Some(from) => todo.extend(from.into_iter().rev()),
                None => out.push(of),
            }
        }
        Ok((out, changes))
    }

    /// What gives a name its value in an instance: what its `let` binds to it, or what the innermost call
    /// hands to the parameter.
    pub(super) fn given(&self, origins: &Origins<'_>, (node, calls): In) -> Option<In> {
        let binding = origins.binding(node)?;
        if let Some(value) = origins.bound(binding) {
            return Some((value, calls));
        }
        let (call, around) = self.calls.innermost(calls)?;
        Some((origins.handed_by(call, binding)?, around))
    }

    /// Where a number of places comes from, and which it is.
    fn traced(&mut self, codes: &mut Codes, version: &Version<'_>, of: In) -> Traced {
        let (side, origins) = (version.side, &version.origins);
        let mut todo = vec![of];
        while let Some(&of) = todo.last() {
            let (node, calls) = of;
            let is_a_name = side.tree.name(node).is_some();
            let given = is_a_name.then(|| self.given(origins, of)).flatten();
            let parts: Vec<In> = match given {
                Some(given) => vec![given],
                None if origins.computes(node) => {
                    let args = side.tree.children(node)[1..].iter();
                    args.map(|&arg| (arg, calls)).collect()
                }
                None => Vec::new(),
            };
            let before = todo.len();
            todo.extend(
                parts
                    .iter()
                    .filter(|part| !self.traced.contains_key(&(version.number, **part))),
            );
            if todo.len() > before {
                continue;
            }
            todo.pop();
            if self.traced.contains_key(&(version.number, of)) {
                continue;
            }
            let known: Vec<Traced> = (parts.iter())
                .map(|&part| self.traced[&(version.number, part)])
                .collect();
            let traced = match (&known[..], side.tree.leaf(node)) {
                (&[given], Some(_)) => given,
                (_, Some(text)) if side.is_a_literal(node) => Traced {
                    code: version.code.whole[node],
                    number: Number::of(
                        &literal(text, side.checked.typed.floats[node], [true].into()).data,
                    ),
                },
                (_, None) if origins.computes(node) => {
                    let head = version.code.head(side.tree, node);
                    let codes_of = [head].into_iter().chain(known.iter().map(|of| of.code));
                    let numbers = known.iter().map(|of| of.number);
                    Traced {
                        code: codes.bracket(Bracket::Round, codes_of.collect()),
                        number: computed(&side.scoped.roles[node], numbers.collect()),
                    }
                }
                _ => Traced {
                    code: self.leads_further(codes, version, of),
                    number: None,
                },
            };
            self.traced.insert((version.number, of), traced);
        }
        self.traced[&(version.number, of)]
    }

    /// The code of all that a value may depend on.
    fn leads_further(
        &mut self,
        codes: &mut Codes,
        version: &Version<'_>,
        (node, mut calls): In,
    ) -> u32 {
        let whole = &version.code.whole;
        // No text of a program has a space before it.
        let mut parts = vec![codes.word(" further"), whole[node]];
        match version.origins.depends(node, &mut self.visits) {
            Depends::On(nodes) => parts.extend(nodes.into_iter().map(|node| whole[node])),
            Depends::OnAll => parts.extend(version.side.tree.tops().iter().map(|&top| whole[top])),
        }
        while let Some((call, around)) = self.calls.innermost(calls) {
            parts.push(whole[call]);
            calls = around;
        }
        codes.bracket(Bracket::Square, parts)
    }
}

/// The expressions from which a form gets the pool that it gives, one of them or changed; none where the
/// swap does not follow it.
fn passed_on(version: &Version<'_>, node: usize) -> Option<Vec<usize>> {
    let (tree, scoped) = (version.side.tree, version.side.scoped);
    let head = version.origins.built_in(node)?;
    let items = tree.children(node);
    Some(match (head, &scoped.roles[node]) {
        ("append" | "filter" | "delay", _) => items[1..2].to_vec(),
        ("prev", _) => items[1..].to_vec(),
        ("if", _) => items[2..].to_vec(),
        ("let" | "do" | "every" | "every-when" | "reset-when", _) => {
            items[items.len() - 1..].to_vec()
        }
        (_, Role::ForEach { pairs, .. }) => vec![pairs[0].1],
        (_, Role::Match { branches, .. }) => {
            let branches = branches.iter().map(|&branch| match scoped.roles[branch] {
                Role::Branch { expression, .. } => expression,
                _ => unreachable!("a branch"),
            });
            branches.collect()
        }
        _ => return None,
    })
}

/// What an operator gives over these numbers; none where it is no number.
fn computed(role: &Role, numbers: Vec<Option<Number>>) -> Option<Number> {
    let Role::Operator(op) = role else {
        return None;
    };
    let columns = numbers.into_iter();
    let columns = columns.map(|of| Some(Column::new(of?.data(), [true])));
    let columns: Vec<Column> = columns.collect::<Option<_>>()?;
    let columns: Vec<&Column> = columns.iter().collect();
    let column = operators::apply(*op, &columns, [true].into());
    Number::of(&column.data)
}

/// What a swap takes over of the pools of a cell.
pub(super) struct Refitted {
    pub(super) column: Column,
    /// Some of them lose places (SWAP-29), in an exact island some that are filled (SWAP-30).
    pub(super) lost: bool,
}

/// What gives the pools of an island as many places as the new version writes for them.
pub(super) struct Refit<'r, 'v> {
    pub(super) codes: &'r mut Codes,
    pub(super) versions: [&'r Version<'v>; 2],
    /// The two versions with all names that hints give (SWAP-46), where there are any: the model leaves out some.
    pub(super) by_the_rules: Option<[&'r Version<'v>; 2]>,
    pub(super) ways: &'r mut [Ways; 2],
    /// The island is one with `:replicate :exact`.
    pub(super) exact: bool,
}

impl Refit<'_, '_> {
    /// The pools in these lanes of a cell. In both versions it is told where the way to them begins.
    pub(super) fn refitted(
        &mut self,
        begins: [In; 2],
        cell: Cell,
        column: &Column,
        lanes: &[usize],
    ) -> Result<Refitted, &'static str> {
        let types = &self.versions[OLD].side.scoped.types;
        let holds_one =
            |data: &Data, _: &[usize], _: Option<&Declared>| matches!(data, Data::Pool(_));
        let pools = match &column.data {
            Data::Pool(pools) if !matches!(cell, Cell::Within) => Some(pools),
            _ => None,
        };
        let mut out = Refitted {
            column: column.clone(),
            lost: false,
        };
        if !column.data.any_within(lanes, None, types, &holds_one) {
            return Ok(out);
        }
        let mut written = |side: usize, version: &Version<'_>| {
            self.ways[side].written(self.codes, version, begins[side], pools.is_some())
        };
        let [before, now] = self.versions;
        let (old, new) = (written(OLD, before)?, written(NEW, now)?);
        let is_same = |(old, new): (&Written, &Written)| {
            old.size.code == new.size.code && old.ring == new.ring
        };
        let are_same = old.len() == new.len() && old.iter().zip(&new).all(is_same);
        if let (Some([before, now]), true) = (self.by_the_rules, are_same) {
            let (old, new) = (written(OLD, before)?, written(NEW, now)?);
            if !old.iter().zip(&new).all(is_same) {
                return Err(FAULT);
            }
        }
        let side_of = |of: &[Written]| {
            let sides: HashSet<bool> = of.iter().map(|of| of.on_the_gpu).collect();
            sides
        };
        let sides = [side_of(&old), side_of(&new)];
        if let (Data::Pool(pools), true) = (&mut out.column.data, pools.is_some())
            && sides[OLD] != sides[NEW]
        {
            // SWAP-65: from the CPU to the GPU it takes its elements along.
            let [is_there] = sides[NEW].iter().copied().collect::<Vec<_>>()[..] else {
                return Err(GPU_STATE);
            };
            for &lane in lanes {
                pools.kinds[lane].on_the_gpu = is_there;
            }
        }
        if pools.is_none() {
            return if are_same { Ok(out) } else { Err(SHAPES) };
        }
        let Data::Pool(pools) = out.column.data.clone() else {
            unreachable!("a pool")
        };
        let pools = &pools;
        let (before, after) = (numbers(&old), numbers(&new));
        let has_one_of =
            |of: &HashSet<usize>| lanes.iter().all(|&lane| of.contains(&pools.spans[lane].1));
        let is_kept = |&lane: &usize| {
            !pools.awaits(lane) && old.iter().any(|of| of.ring == pools.kinds[lane].ring)
        };
        if are_same && before.as_ref().is_none_or(has_one_of) && lanes.iter().all(is_kept) {
            return Ok(out);
        }
        let one = |of: Option<HashSet<usize>>| match of?.into_iter().collect::<Vec<_>>()[..] {
            [one] => Some(one),
            _ => None,
        };
        let (Some(before), Some(after)) = (one(before), one(after)) else {
            return Err(SHAPES);
        };
        if lanes.iter().any(|&lane| pools.spans[lane].1 != before) {
            return Err(SHAPES);
        }
        let ring = new[0].ring;
        if new.iter().any(|of| of.ring != ring) {
            return Err(SHAPES);
        }
        let is_awaited = |&lane: &usize| {
            let places = pools.places(lane).iter().take(after);
            places.clone().any(|place| place.awaits)
        };
        let awaits = lanes.iter().any(is_awaited);
        let fills = match awaits || after > before {
            true => self.fills(cell, begins[NEW].1, &new, after, awaits.then_some(&old[..]))?,
            false => false,
        };
        let dropped = || {
            let places = lanes.iter().map(|&lane| pools.places(lane));
            places.flat_map(|of| &of[after.min(before)..])
        };
        out.lost =
            after < before && (!self.exact || dropped().any(|place| place.filled || place.awaits));
        let mut lengths: Vec<usize> = (0..pools.spans.len())
            .map(|lane| {
                if column.active[lane] {
                    pools.spans[lane].1
                } else {
                    0
                }
            })
            .collect();
        lanes.iter().for_each(|&lane| lengths[lane] = after);
        let mut pools = with_places(pools, &lengths, fills)?;
        lanes.iter().for_each(|&lane| pools.kinds[lane].ring = ring);
        out.column.data = Data::Pool(pools);
        Ok(out)
    }

    /// Whether the new places of a pool wait for what the start value of each `prev` that reads them has there
    /// (SWAP-32, SWAP-55); if not, they are empty. The pool of so many places comes from these, and where an earlier
    /// swap has left places that nothing has read yet, those of the old version stand beside.
    fn fills(
        &mut self,
        cell: Cell,
        calls: usize,
        sources: &[Written],
        places: usize,
        awaited: Option<&[Written]>,
    ) -> Result<bool, &'static str> {
        let (version, ways) = (self.versions[NEW], &mut self.ways[NEW]);
        let scoped = version.side.scoped;
        let begins: Vec<usize> = match cell {
            Cell::Unread | Cell::Within => Vec::new(),
            Cell::Start(start) => vec![start],
            Cell::Named(binding) => (scoped.roles.iter())
                .filter_map(|role| match role {
                    &Role::Prev {
                        target: Target::Name(used),
                        start,
                        delay: None,
                    } if scoped.uses[used].binding == binding => start,
                    _ => None,
                })
                .collect(),
        };
        let (mut starts, mut changes) = (Vec::new(), false);
        for start in begins {
            let (sources, changes_it) = ways.sources(version, (start, calls))?;
            starts.extend(ways.all_written(self.codes, version, sources));
            changes |= changes_it;
        }
        let codes =
            |of: &[Written]| -> HashSet<Option<u32>> { of.iter().map(|of| of.init).collect() };
        let inits = match &starts[..] {
            [] => codes(sources),
            starts => codes(starts),
        };
        let sizes = numbers(&starts).ok_or(SHAPES)?;
        if awaited.is_some_and(|old| codes(old) != inits || inits.len() > 1) {
            return Err(SHAPES);
        }
        if inits == HashSet::from([None]) {
            return Ok(false);
        }
        // A name that a sequence holds is read not only by a `prev`.
        let is_held = |binding: usize| version.held.contains(&scoped.bindings[binding].name);
        changes |= matches!(cell, Cell::Named(binding) if is_held(binding));
        match sizes == HashSet::from([places]) && !changes {
            true => Ok(true),
            false => Err(SHAPES),
        }
    }
}

/// How many places these pools have; none where the way to one leads further.
fn numbers(of: &[Written]) -> Option<HashSet<usize>> {
    let numbers = of.iter().map(|of| of.size.number?.whole().map(count));
    numbers.collect()
}

/// The pools with these numbers of places: the first of those they had, and behind them empty ones, which may wait for
/// what the start value has there (SWAP-31).
fn with_places(pools: &Pools, lengths: &[usize], awaits: bool) -> Result<Pools, &'static str> {
    let (mut out, mut places) = (pools.clone(), Vec::new());
    // Lanes can share their places.
    let mut moved = HashMap::new();
    for (lane, &length) in lengths.iter().enumerate() {
        let (begin, had) = pools.spans[lane];
        let kept = &pools.places[begin..begin + had.min(length)];
        let next = places.len();
        let more = out.pasts[lane].resize(pools.places(lane), length);
        let to = *moved
            .entry((begin, had, more.clone(), length))
            .or_insert(next);
        if to == next {
            if next.saturating_add(length) > MOST_ELEMENTS {
                return Err(ELEMENTS);
            }
            places.extend(kept);
            places.extend(more.into_iter().map(|generation| Place {
                generation,
                awaits,
                ..Place::default()
            }));
        }
        out.spans[lane] = (to, length);
        out.values.spans[lane].1 = kept.iter().filter(|place| place.filled).count();
    }
    out.places = Arc::new(places);
    Ok(out)
}
