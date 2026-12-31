//! What a swap finds by its content (SWAP-60): a cell on the GPU that found no place by itself goes to the one of the
//! new version with the same expression, if each version has just one like it. The name of the cell does not count in
//! it, and neither does a literal that only gives a value (SWAP-61).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::alike::STRUCTURE;
use super::fleeting::{Light, Lying, Of};
use super::structure::Sure;
use super::{GPU_STATE, Key, NEW, NO_CALL, OLD, Pair, Side, Swap, has_a_cell};
use crate::compute::cells::Cells;
use crate::compute::instances::TOP;
use crate::compute::kernel::NO_KERNEL;
use crate::scope::Role;

/// Says that the content of a cell leads into a `for-each` that has the same elements in other lanes than the one around
/// it: then the swap begins again, with all of them in the same lanes. No program stops for it.
pub(super) const OTHER_LANES: &str = "a value on the GPU found by its content in other lanes";

/// What leads into an instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Into {
    Operator,
    Element,
    Step,
}

/// A cell that the text of a version has.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Written {
    /// The calls of operators around it, by their numbers in [`super::Ways`].
    calls: usize,
    /// The binding of its name.
    binding: Option<usize>,
    /// The expression of the name, or the form.
    expression: usize,
}

impl Written {
    /// The key of the cell in its instance.
    fn node(&self, swap: &Swap<'_, '_>, side: usize) -> usize {
        let scoped = swap.versions[side].side.scoped;
        self.binding
            .map_or(self.expression, |k| scoped.bindings[k].name)
    }
}

/// The expression of a cell as its content counts: its code with a gap for each literal and one word for its own name,
/// and the literals.
type Seen = (u32, Rc<[usize]>);

/// The `for-each` in whose elements this node stands and the steps of sequences in which it does, from outside in.
pub(super) fn stands_in(side: Side<'_>, node: usize) -> Vec<(usize, Into)> {
    let Side { tree, scoped, .. } = side;
    let (mut around, mut inner, mut is_in_a_step) = (Vec::new(), node, false);
    while let Some(form) = tree.parent(inner) {
        // All steps of a sequence begin in the instance in which it stands itself, also one in another. What stands
        // between them lies there itself.
        if !is_in_a_step && scoped.sequences.what(inner).is_some() {
            around.extend((scoped.sequences.is_computed(inner)).then_some((inner, Into::Step)));
            is_in_a_step = true;
        }
        is_in_a_step &= !matches!(scoped.roles[form], Role::Sequence(_));
        let parts = tree.children(form);
        let is_a_loop = matches!(scoped.roles[form], Role::ForEach { .. });
        if is_a_loop && inner != parts[0] && inner != parts[1] {
            around.push((form, Into::Element));
        }
        inner = form;
    }
    around.reverse();
    around
}

impl Swap<'_, '_> {
    /// The cells that the text of the island holds.
    fn written_cells(&mut self, side: usize) -> Result<Vec<Written>, &'static str> {
        let bodies = self.bodies_run(side)?;
        let version = &self.versions[side];
        let scoped = version.side.scoped;
        let mut bound: Vec<(usize, usize)> = (version.cells.iter())
            .filter(|&&k| version.origins.bound(k).is_some())
            .map(|&k| (scoped.bindings[k].name, k))
            .collect();
        bound.sort_unstable();
        let mut out = Vec::new();
        for (nodes, calls) in bodies {
            let from = bound.partition_point(|&(leaf, _)| leaf < nodes.start);
            let names = bound[from..].iter();
            let names = names.take_while(|&&(leaf, _)| leaf < nodes.end);
            out.extend(names.map(|&(_, k)| Written {
                calls,
                binding: Some(k),
                expression: scoped.bindings[k].expression,
            }));
            let forms = nodes.filter(|&node| has_a_cell(&scoped.roles[node]));
            out.extend(forms.map(|expression| Written {
                calls,
                binding: None,
                expression,
            }));
        }
        Ok(out)
    }

    /// Its expression, with these names in it.
    fn seen(&mut self, side: usize, of: Written, told: &HashMap<usize, String>) -> Seen {
        let version = &self.versions[side];
        let uses = of.binding.map(|k| version.origins.uses(k));
        let own: HashSet<usize> = uses.into_iter().flatten().copied().collect();
        let code =
            (self.codes).of_content(version.side, &version.code, of.expression, (&own, told));
        let nodes = of.expression..version.side.scoped.ends[of.expression];
        let literals = nodes.filter(|&node| version.side.is_a_literal(node));
        (code, literals.collect())
    }

    /// Whether what these cells hold has the same content: their expressions are the same but for literals that only give
    /// a value (SWAP-61).
    fn are_alike(&self, sides: [usize; 2], seen: [&Seen; 2]) -> Result<bool, &'static str> {
        let [(old, xs), (new, ys)] = seen;
        if old != new {
            return Ok(false);
        }
        let mut out = Ok(true);
        for (&x, &y) in xs.iter().zip(ys.iter()) {
            match self.are_one(sides, [x, y]) {
                // One that differs for sure settles it, before one of which it is not told.
                Ok(false) => return Ok(false),
                Ok(true) => {}
                Err(reason) => out = Err(reason),
            }
        }
        out
    }

    /// Whether these literals, at the same place of two expressions, count as one: only one of a value may be another.
    fn are_one(&self, sides: [usize; 2], literals: [usize; 2]) -> Result<bool, &'static str> {
        let versions = sides.map(|side| &self.versions[side]);
        let whole = [0, 1].map(|k| versions[k].code.whole[literals[k]]);
        if whole[0] == whole[1] {
            return Ok(true);
        }
        let sure = [0, 1].map(|k| versions[k].structure()[literals[k]]);
        let types = [0, 1].map(|k| versions[k].side.type_of_a_literal(literals[k]));
        if sure.contains(&Sure::Structure) || types[0] != types[1] {
            return Ok(false);
        }
        match sure.contains(&Sure::Open) {
            true => Err(STRUCTURE),
            false => Ok(true),
        }
    }

    /// Gives each cell on the GPU that found no place the one with its content.
    pub(super) fn by_content(&mut self) -> Result<(), &'static str> {
        let mut left = std::mem::take(&mut self.left);
        if left.is_empty() {
            return Ok(());
        }
        // What a `readback` holds goes with the value it reads itself, and so asks for its place before that has gone.
        left.sort_by_key(|light| !matches!(light.of, Of::Readback(_)));
        let cells = [self.written_cells(OLD)?, self.written_cells(NEW)?];
        // The cells of an operator look alike in all of its calls, but where a hint gives a name for some of these only.
        let mut seen: [HashMap<Written, Seen>; 2] = Default::default();
        let mut told: [HashMap<usize, HashMap<usize, String>>; 2] = Default::default();
        for side in [OLD, NEW] {
            for &of in &cells[side] {
                if !told[side].contains_key(&of.calls) {
                    let names = self.told_behind(side, of.calls);
                    told[side].insert(of.calls, names);
                }
            }
        }
        let key = |side: usize, of: Written| Written {
            calls: match told[side][&of.calls].is_empty() {
                true => NO_CALL,
                false => of.calls,
            },
            ..of
        };
        for side in [OLD, NEW] {
            for &of in &cells[side] {
                let key = key(side, of);
                if !seen[side].contains_key(&key) {
                    let of = self.seen(side, of, &told[side][&of.calls]);
                    seen[side].insert(key, of);
                }
            }
        }
        for light in left {
            let calls = light.lying.calls;
            let calls = self.ways[OLD].calls.without_elements(calls);
            let (binding, node) = match light.of {
                Of::Name(k) => (Some(k), None),
                Of::Form(node) | Of::Readback(node) => (None, Some(node)),
            };
            let is_it = |of: &&Written| {
                of.calls == calls
                    && of.binding == binding
                    && node.is_none_or(|node| of.expression == node)
            };
            // The name of an element or a parameter has no expression of its own.
            let Some(&here) = cells[OLD].iter().find(is_it) else {
                continue;
            };
            let its = seen[OLD][&key(OLD, here)].clone();
            let mut same = [Vec::new(), Vec::new()];
            for side in [OLD, NEW] {
                for &of in &cells[side] {
                    if of.binding.is_some() != here.binding.is_some() {
                        continue;
                    }
                    let other = &seen[side][&key(side, of)];
                    if self.are_alike([OLD, side], [&its, other])? {
                        same[side].push(of);
                    }
                }
            }
            if let ([_], &[there]) = (&same[OLD][..], &same[NEW][..]) {
                // To the model it is none that goes by its content, or by the rules it is none.
                if let Some(reason) = light.firm.stops() {
                    return Err(reason);
                }
                self.goes_to(light, there)?;
            }
        }
        Ok(())
    }

    /// The cell goes to this one, in the lanes in which no other has it: an element goes there by itself.
    fn goes_to(&mut self, light: Light, there: Written) -> Result<(), &'static str> {
        let Lying {
            instance: from,
            calls,
            there: lies_there,
            ..
        } = light.lying;
        let at = (there.calls, there.node(self, NEW));
        let at = (self.in_the_same_elements(from, at)?, at.1);
        let (loops, lanes) = (self.loops_from_outside(from), self.lanes_of(from));
        let found = self.instance_of((&loops, &lanes), lies_there, at)?;
        let Some((instance, is_in_a_loop)) = found else {
            return Ok(());
        };
        let calls = [calls, at.0];
        let mut pair = Pair::of_a_cell([from, instance], calls, [lies_there, is_in_a_loop]);
        pair.varied = self.are_varied(calls);
        let to = (instance, there.node(self, NEW));
        let before = self.to.only_at(to);
        let taken = before.lanes_at(to);
        // Where its type does not fit, it is lost all the same.
        match (light.of, there.binding) {
            (Of::Readback(node), None) => {
                self.waits(&pair, light.lying, [node, there.expression], taken)?;
            }
            (Of::Name(k), Some(other)) => {
                let at = (from, self.versions[OLD].side.scoped.bindings[k].name);
                let held = self.held_by(light.lying, at, &taken);
                if held.lanes_at(at).contains(&true) {
                    self.takes_a_name(&pair, [k, other], &held)?;
                    self.to.join_at(to, &before);
                }
            }
            (Of::Form(node), None) => {
                let at = (from, node);
                let held = self.held_by(light.lying, at, &taken);
                if held.lanes_at(at).contains(&true) || self.looking.contains(&at) {
                    self.takes_a_form(&pair, [node, there.expression], &held, Some(&taken))?;
                    self.to.join_at(to, &before);
                }
            }
            _ => unreachable!("a name goes to a name"),
        }
        Ok(())
    }

    /// Whether type variables of an operator that these calls of the two versions lead through stand for something.
    pub(super) fn are_varied(&self, calls: [usize; 2]) -> bool {
        [OLD, NEW].into_iter().any(|side| {
            let checked = self.versions[side].side.checked;
            let around = self.ways[side].calls.seen_from_outside(calls[side]);
            let mut around = around.iter();
            around.any(|call| checked.variables.contains_key(call))
        })
    }

    /// What this place of the old version holds that found no place by itself, but for these lanes.
    fn held_by(&self, lying: Lying, at: Key, taken: &[bool]) -> Cells {
        let mut out = match lying.rest {
            false => self.from.only_at(at),
            true => {
                let mut whole = self.whole.only_at(at);
                whole.leave_at(at, &self.from.lanes_at(at));
                whole
            }
        };
        out.leave_at(at, taken);
        out
    }

    /// What leads from outside in to this node in these calls of a version, into an element that is alone with the number of
    /// its key.
    pub(super) fn way_in(
        &self,
        side: usize,
        (mut calls, node): (usize, usize),
    ) -> Vec<(usize, Option<usize>, Into)> {
        let of = self.versions[side].side;
        let mut way = Vec::new();
        let mut inner = Some(node);
        while let Some(node) = inner {
            for (form, into) in stands_in(of, node).into_iter().rev() {
                let mut k = None;
                if into == Into::Element
                    && let Some((alone, number @ Some(_), around)) =
                        self.ways[side].calls.last(calls)
                    && alone == form
                {
                    (k, calls) = (number, around);
                }
                way.push((form, k, into));
            }
            inner = self.ways[side]
                .calls
                .innermost(calls)
                .map(|(call, around)| {
                    calls = around;
                    way.push((call, None, Into::Operator));
                    call
                });
        }
        way.reverse();
        way
    }

    /// How many `for-each` are around this node in these calls of the new version, of whose elements this is none that is
    /// alone.
    pub(super) fn loops_there(&self, at: (usize, usize)) -> usize {
        let way = self.way_in(NEW, at).into_iter();
        way.filter(|&(_, k, into)| into == Into::Element && k.is_none())
            .count()
    }

    /// These calls to a node of the new version in the element with the same key as the one in which this instance of the old
    /// version lies, for each `for-each` around both. Where there are more or fewer of them, no text says which one it is.
    fn in_the_same_elements(
        &mut self,
        from: usize,
        (calls, node): (usize, usize),
    ) -> Result<usize, &'static str> {
        let way = self.way_from_outside(from).into_iter();
        let loops = way.filter(|&(_, _, into)| into == Into::Element);
        let loops: Vec<usize> = loops.map(|(instance, ..)| instance).collect();
        let keys = loops
            .iter()
            .map(|&instance| self.from.is_alone(instance).map(|(k, _)| k));
        let keys: Vec<Option<usize>> = keys.collect();
        let way = self.way_in(NEW, (calls, node));
        let there = way.iter().filter(|(_, _, into)| *into == Into::Element);
        if there.count() != keys.len() {
            return Err(GPU_STATE);
        }
        if keys.iter().all(Option::is_none) {
            return Ok(calls);
        }
        let mut keys = keys.into_iter();
        Ok(way.into_iter().fold(NO_CALL, |all, (node, _, into)| {
            let ways = &mut self.ways[NEW].calls;
            match into {
                Into::Operator => ways.within(all, node),
                Into::Step => all,
                Into::Element => match keys.next().flatten() {
                    Some(k) => ways.within_an_element(all, node, k),
                    None => all,
                },
            }
        }))
    }

    /// The instance in the new version, at this node in these calls, in which something lies that takes over a cell of the
    /// old one, in the elements of these loops there, and whether that is in an element of a pool on the GPU; none where
    /// the old one is and this is not (SWAP-65). An element goes with the one that the swap has found for it, and one that is
    /// alone is there in these lanes.
    pub(super) fn instance_of(
        &mut self,
        (loops, lanes): (&[usize], &[bool]),
        lies_there: bool,
        at: (usize, usize),
    ) -> Result<Option<(usize, bool)>, &'static str> {
        let loops_there = &self.versions[NEW].side.checked.lies_there.loops;
        let way = self.way_in(NEW, at);
        if self.loops_there(at) != loops.len() {
            return Err(GPU_STATE);
        }
        let is_there = way.iter().any(|(form, ..)| loops_there.contains(form));
        if lies_there && !is_there {
            return Ok(None);
        }
        let mut instance = TOP;
        let mut loops = loops.iter();
        for (node, k, into) in way {
            instance = match into {
                // In a step in which the sequence does not stand it waits for another swap: what the sequence comes to
                // begins anew (STEP-37).
                Into::Operator | Into::Step => self.to.instance((instance, node)),
                Into::Element if let Some(k) = k => {
                    let there = self.to.instance_alone((instance, node), k);
                    for (lane, &is_there) in lanes.iter().enumerate() {
                        if is_there {
                            self.to.is_there_alone(there, lane, true);
                        }
                    }
                    there
                }
                Into::Element => {
                    let old = loops.next().expect("as many as there");
                    self.elements_go_along(*old, (instance, node))?
                }
            };
        }
        Ok(Some((instance, is_there)))
    }

    /// The elements of a `for-each` go along with what is in one of them, to this one of the new version. Where that has
    /// one with the same key, it is that one. That they were there before does not go along: an `(entered?)` asks for it.
    fn elements_go_along(&mut self, old: usize, new: Key) -> Result<usize, &'static str> {
        let instance = self.to.instance(new);
        let from = self.from;
        let elements = from.elements.get(&old).map_or(&[][..], |of| &of[..]);
        if self.to.has_elements(instance, elements) {
            return Ok(instance);
        }
        let (_, call) = self.way_to(old);
        let is_untold =
            from.are_untold(old) && (self.to.has_any(instance) || self.reads_elements(call, new.1));
        if !self.looks && (is_untold || self.to.are_untold(instance)) {
            return Err(NO_KERNEL);
        }
        match self.to.come_to(instance, elements) {
            true => Ok(instance),
            false => Err(OTHER_LANES),
        }
    }

    /// The instances of the old version whose lanes are the elements around this one, from outside in, itself included: not
    /// those of an element that is alone, which lies in the lanes around it.
    pub(super) fn loops_from_outside(&mut self, instance: usize) -> Vec<usize> {
        let way = self.way_from_outside(instance).into_iter();
        let loops = way.map(|(instance, ..)| instance);
        loops
            .filter(|instance| self.from.elements.contains_key(instance))
            .collect()
    }

    /// The lanes of this instance of the old version in which there is an element, where it lies in any.
    pub(super) fn lanes_of(&mut self, instance: usize) -> Vec<bool> {
        let way = self.way_from_outside(instance);
        let there = way.iter().rev().find_map(|&(instance, ..)| {
            let elements = self.from.elements.get(&instance);
            let elements = elements.map(|of| of.iter().map(Option::is_some).collect());
            elements.or_else(|| Some(self.from.is_alone(instance)?.1.to_vec()))
        });
        there.unwrap_or_else(|| vec![true])
    }

    /// The instances of the old version on the way to this one and it itself, from outside in, each with the node that
    /// leads into it and what that is.
    pub(super) fn way_from_outside(&mut self, mut instance: usize) -> Vec<(usize, usize, Into)> {
        let mut way = Vec::new();
        while instance != TOP {
            let (around, call) = self.way_to(instance);
            way.push((instance, call, self.leads_into(call, around)));
            instance = around;
        }
        way.reverse();
        way
    }

    /// What this node leads into that is called in an instance of the old version.
    pub(super) fn leads_into(&mut self, call: usize, instance: usize) -> Into {
        let scoped = self.versions[OLD].side.scoped;
        // A step can be a call or a `for-each` itself, which stands in it then.
        let is_a_step = scoped.sequences.is_computed(call);
        if is_a_step && (instance == TOP || self.way_to(instance).1 != call) {
            return Into::Step;
        }
        match scoped.roles[call] {
            Role::ForEach { .. } => Into::Element,
            _ => Into::Operator,
        }
    }

    /// The instance around this one of the old version, and the call or the `for-each` there that leads to it.
    pub(super) fn way_to(&mut self, instance: usize) -> Key {
        if self.around.is_empty() {
            self.around = self.whole.around();
        }
        self.around[&instance]
    }
}
