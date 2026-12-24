//! What a swap makes of the pools in a cell (SWAP-28 to SWAP-31): each gets as many places as the new
//! version writes for it.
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
use crate::scope::{Declared, Role};
use crate::stored::SHAPES;

/// The reasons to stop where the swap changes `:overflow`, and where a pool with an `:init` grows.
const OVERFLOW: &str = "NR-206";
const INIT: &str = "NR-205";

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
    init: bool,
    on_the_gpu: bool,
}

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
            true => self.sources(version, of)?,
            false => vec![of],
        };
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
                init: init.is_some(),
                on_the_gpu: kind.on_the_gpu,
            },
            _ => Written {
                size: self.traced(codes, version, (node, calls)),
                ring: false,
                init: false,
                on_the_gpu: false,
            },
        });
        Ok(written.collect())
    }

    /// The expressions from which the pool that this one gives may come, in the order of the text: each a
    /// `pool`, or one from which the way leads further.
    fn sources(&mut self, version: &Version<'_>, of: In) -> Result<Vec<In>, &'static str> {
        let (tree, scoped) = (version.side.tree, version.side.scoped);
        let (mut out, mut seen, mut todo) = (Vec::new(), HashSet::new(), vec![of]);
        while let Some(of) = todo.pop() {
            if !seen.insert(of) {
                continue;
            }
            if seen.len() > MOST_WAYS {
                return Err(WAYS);
            }
            let (node, calls) = of;
            let from: Option<Vec<In>> = match scoped.roles[node] {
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
        Ok(out)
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
        column: &Column,
        lanes: &[usize],
    ) -> Result<Refitted, &'static str> {
        let types = &self.versions[OLD].side.scoped.types;
        let is_a_pool = |data: &Data| matches!(data, Data::Pool(_));
        let holds_one = |data: &Data, _: &[usize], _: Option<&Declared>| is_a_pool(data);
        let mut out = Refitted {
            column: column.clone(),
            lost: false,
            dropped: 0,
        };
        if !column.data.any_within(lanes, None, types, &holds_one) {
            return Ok(out);
        }
        let mut written = |side: usize| {
            let (version, is_a_pool) = (self.versions[side], is_a_pool(&column.data));
            self.ways[side].written(self.codes, version, begins[side], is_a_pool)
        };
        let (old, new) = (written(OLD)?, written(NEW)?);
        if new.iter().any(|of| of.on_the_gpu) {
            return Err(GPU_STATE);
        }
        let is_same = |(old, new): (&Written, &Written)| {
            old.size.code == new.size.code && old.ring == new.ring
        };
        let are_same = old.len() == new.len() && old.iter().zip(&new).all(is_same);
        let Data::Pool(pools) = &column.data else {
            return if are_same { Ok(out) } else { Err(SHAPES) };
        };
        let (before, after) = (numbers(&old), numbers(&new));
        let has_one_of =
            |of: &HashSet<usize>| lanes.iter().all(|&lane| of.contains(&pools.spans[lane].1));
        if are_same && before.as_ref().is_none_or(has_one_of) {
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
        let differs = |of: &Written| lanes.iter().any(|&lane| pools.kinds[lane].ring != of.ring);
        if new.iter().any(differs) {
            return Err(OVERFLOW);
        }
        if after > before && new.iter().any(|of| of.init) {
            return Err(INIT);
        }
        let dropped = || {
            let places = lanes.iter().map(|&lane| pools.places(lane));
            places.flat_map(|of| &of[after.min(before)..])
        };
        out.lost = after < before && (!self.exact || dropped().any(|place| place.filled));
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
        out.column.data = Data::Pool(with_places(pools, &lengths, self.generation)?);
        Ok(out)
    }
}

/// How many places these pools have; none where the way to one leads further.
fn numbers(of: &[Written]) -> Option<HashSet<usize>> {
    of.iter().map(|of| of.size.number.map(count)).collect()
}

/// The pools with these numbers of places: the first of those they had, and behind them empty ones of this
/// generation (SWAP-31).
fn with_places(pools: &Pools, lengths: &[usize], generation: u32) -> Result<Pools, &'static str> {
    let empty = Place {
        generation,
        ..Place::default()
    };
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
            places.resize(to + length, empty);
        }
        out.spans[lane] = (to, length);
        out.values.spans[lane].1 = kept.iter().filter(|place| place.filled).count();
    }
    out.places = Rc::new(places);
    Ok(out)
}
