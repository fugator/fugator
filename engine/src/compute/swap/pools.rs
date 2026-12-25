//! What a swap makes of the pools in a cell (SWAP-28 to SWAP-33): each gets as many places as the new
//! version writes for it, and its `:overflow`.
//!
//! How many that are, the `:capacity` of the `pool` says from which the value comes. The way there goes
//! through names, calls and the forms that pass a pool on, and the way to the number through names,
//! parameters and the operators that compute. Where a way leads further, the swap goes on only if both
//! versions say the same there.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::code::Codes;
use super::forms::Version;
use super::structure::{Depends, Origins};
use super::{GPU_STATE, NEW, OLD};
use crate::column::{Column, Data, Place, Pools};
use crate::compute::collections::{ELEMENTS, MOST_ELEMENTS, count};
use crate::compute::operators;
use crate::read::Bracket;
use crate::scope::{Declared, Role, Target};
use crate::stored::SHAPES;

/// The reason to stop where several `:init` could fill the new places of a pool.
const INIT: &str = "NR-207";

/// The reason to stop at more ways than these from a cell to a `pool`.
const WAYS: &str = "more ways to a pool than the engine follows";
const MOST_WAYS: usize = 1 << 16;

/// No call around: the body of an island.
pub(super) const NO_CALL: usize = 0;

/// The calls of operators around the instances of a version, each with those around it.
pub(super) struct Calls {
    /// The number of the calls around each, and its node.
    all: Vec<(usize, usize)>,
    numbers: HashMap<(usize, usize), usize>,
}

impl Default for Calls {
    fn default() -> Calls {
        Calls {
            all: vec![(NO_CALL, usize::MAX)],
            numbers: HashMap::new(),
        }
    }
}

impl Calls {
    /// The number of this call within these.
    pub(super) fn within(&mut self, around: usize, call: usize) -> usize {
        let Calls { all, numbers } = self;
        *numbers.entry((around, call)).or_insert_with(|| {
            all.push((around, call));
            all.len() - 1
        })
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
    fn innermost(&self, calls: usize) -> Option<(usize, usize)> {
        let (around, call) = self.all[calls];
        (calls != NO_CALL).then_some((call, around))
    }
}

/// An expression in an instance: its node and the number of the calls around it.
type In = (usize, usize);

/// What a version writes of a pool.
struct Written {
    size: Traced,
    ring: bool,
    init: Option<Init>,
    on_the_gpu: bool,
}

/// The `:init` of a pool.
#[derive(Clone, Copy)]
struct Init {
    /// The expression that gives it.
    of: In,
    /// The code of all it may depend on.
    code: u32,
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
    number: Option<i32>,
}

/// The ways to the pools of one version.
#[derive(Default)]
pub(super) struct Ways {
    pub(super) calls: Calls,
    traced: HashMap<In, Traced>,
    visits: usize,
}

impl Ways {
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
                init: init.map(|init| self.init(codes, version, (init, calls))),
                on_the_gpu: kind.on_the_gpu,
            },
            _ => Written {
                size: self.traced(codes, version, (node, calls)),
                ring: false,
                init: None,
                on_the_gpu: false,
            },
        });
        written.collect()
    }

    /// The `:init` that this expression gives.
    fn init(&mut self, codes: &mut Codes, version: &Version<'_>, mut of: In) -> Init {
        let code = self.traced(codes, version, of).code;
        while version.side.tree.name(of.0).is_some()
            && let Some(given) = self.given(&version.origins, of)
        {
            of = given;
        }
        Init { of, code }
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
    fn given(&self, origins: &Origins<'_>, (node, calls): In) -> Option<In> {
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
            todo.extend(parts.iter().filter(|part| !self.traced.contains_key(part)));
            if todo.len() > before {
                continue;
            }
            todo.pop();
            if self.traced.contains_key(&of) {
                continue;
            }
            let known: Vec<Traced> = parts.iter().map(|part| self.traced[part]).collect();
            let traced = match (&known[..], side.tree.leaf(node)) {
                (&[given], Some(_)) => given,
                (_, Some(text)) if side.is_a_literal(node) => Traced {
                    code: version.code.whole[node],
                    number: text.parse().ok(),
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
            self.traced.insert(of, traced);
        }
        self.traced[&of]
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
        ("append" | "filter", _) => items[1..2].to_vec(),
        ("prev", _) => items[1..].to_vec(),
        ("if", _) => items[2..].to_vec(),
        ("let" | "every" | "every-when", _) => items[items.len() - 1..].to_vec(),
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

/// What an operator gives over these whole numbers; none where it is no whole number.
fn computed(role: &Role, numbers: Vec<Option<i32>>) -> Option<i32> {
    let Role::Operator(op) = role else {
        return None;
    };
    let columns = numbers.into_iter().map(|of| {
        let of = Data::Int(vec![of?]);
        Some(Column::new(of, vec![true]))
    });
    let columns: Vec<Column> = columns.collect::<Option<_>>()?;
    let columns: Vec<&Column> = columns.iter().collect();
    match operators::apply(*op, &columns, vec![true]).data {
        Data::Int(of) => Some(of[0]),
        _ => None,
    }
}

/// What a swap takes over of the pools of a cell.
pub(super) struct Refitted {
    pub(super) column: Column,
    /// Some of them lose places (SWAP-29), in an exact island some that are filled (SWAP-30).
    pub(super) lost: bool,
    /// The highest generation of a place that fell away.
    pub(super) dropped: u32,
}

/// What gives the pools of an island as many places as the new version writes for them.
pub(super) struct Refit<'r, 'v> {
    pub(super) codes: &'r mut Codes,
    pub(super) versions: [&'r Version<'v>; 2],
    pub(super) ways: &'r mut [Ways; 2],
    /// The island is one with `:replicate :exact`.
    pub(super) exact: bool,
    /// Each new place follows on this generation, so that no element of a place that fell away before
    /// comes back (COLL-24).
    pub(super) generation: u32,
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
            dropped: 0,
        };
        if !column.data.any_within(lanes, None, types, &holds_one) {
            return Ok(out);
        }
        let mut written = |side: usize| {
            let version = self.versions[side];
            self.ways[side].written(self.codes, version, begins[side], pools.is_some())
        };
        let (old, new) = (written(OLD)?, written(NEW)?);
        if new.iter().any(|of| of.on_the_gpu) {
            return Err(GPU_STATE);
        }
        let is_same = |(old, new): (&Written, &Written)| {
            old.size.code == new.size.code && old.ring == new.ring
        };
        let are_same = old.len() == new.len() && old.iter().zip(&new).all(is_same);
        let Some(pools) = pools else {
            return if are_same { Ok(out) } else { Err(SHAPES) };
        };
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
        out.dropped = dropped().map(|place| place.generation).max().unwrap_or(0);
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
        let more = Place {
            generation: self.generation,
            awaits: fills,
            ..Place::default()
        };
        let mut pools = with_places(pools, &lengths, more)?;
        lanes.iter().for_each(|&lane| pools.kinds[lane].ring = ring);
        out.column.data = Data::Pool(pools);
        Ok(out)
    }

    /// Whether the new places of a pool wait for what the start value of a `prev` has there (SWAP-32); if
    /// not, they are empty. The pool of so many places comes from these, and where an earlier swap has left
    /// places that nothing has read yet, those of the old version stand beside.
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
                        ..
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
        let codes = |of: &[Written]| -> HashSet<Option<u32>> {
            of.iter().map(|of| of.init.map(|init| init.code)).collect()
        };
        let mut inits = codes(sources);
        inits.extend(codes(&starts));
        let sizes = numbers(&starts).ok_or(SHAPES)?;
        if awaited.is_some_and(|old| codes(old) != inits) {
            return Err(SHAPES);
        }
        if inits.len() > 1 {
            return Err(INIT);
        }
        if inits.contains(&None) {
            return Ok(false);
        }
        let of = sources.iter().chain(&starts).filter_map(|of| of.init);
        let of: HashSet<In> = of.map(|init| init.of).collect();
        // A name that a sequence holds is read not only by a `prev`.
        let is_held = |binding: usize| version.held.contains(&scoped.bindings[binding].name);
        changes |= matches!(cell, Cell::Named(binding) if is_held(binding));
        match sizes == HashSet::from([places]) && of.len() == 1 && !changes {
            true => Ok(true),
            false => Err(SHAPES),
        }
    }
}

/// How many places these pools have; none where the way to one leads further.
fn numbers(of: &[Written]) -> Option<HashSet<usize>> {
    of.iter().map(|of| of.size.number.map(count)).collect()
}

/// The pools with these numbers of places: the first of those they had, and behind them ones like this
/// (SWAP-31).
fn with_places(pools: &Pools, lengths: &[usize], more: Place) -> Result<Pools, &'static str> {
    let (mut out, mut places) = (pools.clone(), Vec::new());
    // Lanes can share their places.
    let mut moved = HashMap::new();
    for (lane, &length) in lengths.iter().enumerate() {
        let (begin, had) = pools.spans[lane];
        let kept = &pools.places[begin..begin + had.min(length)];
        let next = places.len();
        let to = *moved.entry((begin, had, length)).or_insert(next);
        if to == next {
            if next.saturating_add(length) > MOST_ELEMENTS {
                return Err(ELEMENTS);
            }
            places.extend(kept);
            places.resize(to + length, more);
        }
        out.spans[lane] = (to, length);
        out.values.spans[lane].1 = kept.iter().filter(|place| place.filled).count();
    }
    out.places = Rc::new(places);
    Ok(out)
}
