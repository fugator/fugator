//! What a swap finds by its content (SWAP-60): a cell on the GPU that found no place by itself goes to the one of the
//! new version with the same expression, if each version has just one like it. The name of the cell does not count in
//! it, and neither does a literal that only gives a value (SWAP-61).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::alike::STRUCTURE;
use super::fleeting::{Light, Lying, Of};
use super::structure::Sure;
use super::{GPU_STATE, Key, NEW, OLD, Pair, Swap, has_a_cell};
use crate::compute::instances::TOP;
use crate::scope::Role;

/// The reason to stop where the content of a cell leads into a `for-each` or a step of a sequence that the swap has not
/// found for the one around it, or between the steps of a sequence.
const ELSEWHERE: &str = "a value on the GPU found by its content in another loop";

/// What leads into an instance.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Into {
    Operator,
    Element,
    Step,
}

/// A cell that the text of a version has.
#[derive(Clone, Copy)]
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

    fn seen(&mut self, side: usize, of: Written) -> Seen {
        let version = &self.versions[side];
        let uses = of.binding.map(|k| version.origins.uses(k));
        let own: HashSet<usize> = uses.into_iter().flatten().copied().collect();
        let code = (self.codes).of_content(version.side, &version.code, of.expression, &own);
        let nodes = of.expression..version.side.scoped.ends[of.expression];
        let literals = nodes.filter(|&node| version.side.is_a_literal(node));
        (code, literals.collect())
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
        let left = std::mem::take(&mut self.left);
        if left.is_empty() {
            return Ok(());
        }
        let cells = [self.written_cells(OLD)?, self.written_cells(NEW)?];
        let mut seen: [HashMap<(Option<usize>, usize), Seen>; 2] = Default::default();
        for side in [OLD, NEW] {
            for &of in &cells[side] {
                let key = (of.binding, of.expression);
                if !seen[side].contains_key(&key) {
                    let of = self.seen(side, of);
                    seen[side].insert(key, of);
                }
            }
        }
        for light in left {
            let (binding, node) = match light.of {
                Of::Name(k) => (Some(k), None),
                Of::Form(node) | Of::Readback(node) => (None, Some(node)),
            };
            let is_it = |of: &&Written| {
                of.calls == light.lying.calls
                    && of.binding == binding
                    && node.is_none_or(|node| of.expression == node)
            };
            // The name of an element or a parameter has no expression of its own.
            let Some(&here) = cells[OLD].iter().find(is_it) else {
                continue;
            };
            let (code, literals) = seen[OLD][&(here.binding, here.expression)].clone();
            let mut same = [Vec::new(), Vec::new()];
            for side in [OLD, NEW] {
                for &of in &cells[side] {
                    let (other, others) = &seen[side][&(of.binding, of.expression)];
                    if *other != code || of.binding.is_some() != here.binding.is_some() {
                        continue;
                    }
                    let mut pairs = literals.iter().zip(others.iter());
                    let mut are_one = Ok(true);
                    // One that differs for sure settles it, before one of which it is not told.
                    for (&a, &b) in &mut pairs {
                        match self.are_one([OLD, side], [a, b]) {
                            Ok(false) => {
                                are_one = Ok(false);
                                break;
                            }
                            Ok(true) => {}
                            Err(reason) => are_one = Err(reason),
                        }
                    }
                    if are_one? {
                        same[side].push(of);
                    }
                }
            }
            if let ([_], &[there]) = (&same[OLD][..], &same[NEW][..]) {
                self.goes_to(light, there)?;
            }
        }
        Ok(())
    }

    /// The cell goes to this one, if no other has it.
    fn goes_to(&mut self, light: Light, there: Written) -> Result<(), &'static str> {
        let Lying {
            instance: from,
            calls,
            there: lies_there,
        } = light.lying;
        let Some((instance, is_in_a_loop)) = self.instance_of(from, lies_there, there)? else {
            return Ok(());
        };
        let to = (instance, there.node(self, NEW));
        let is_taken = match light.of {
            Of::Readback(_) => self.waiting.iter().any(|of| of.to == to),
            _ => self.to.holds_at(to),
        };
        if is_taken {
            return Ok(());
        }
        let is_varied = |side: usize, calls: usize| {
            let checked = self.versions[side].side.checked;
            let around = self.ways[side].calls.seen_from_outside(calls);
            around
                .iter()
                .any(|call| checked.variables.contains_key(call))
        };
        let calls = [calls, there.calls];
        let mut pair = Pair::of_a_cell([from, instance], calls, [lies_there, is_in_a_loop]);
        pair.varied = is_varied(OLD, calls[OLD]) || is_varied(NEW, calls[NEW]);
        // Where its type does not fit, it is lost all the same.
        match (light.of, there.binding) {
            (Of::Name(k), Some(other)) => self.takes_a_name(&pair, k, other)?,
            (Of::Form(node), None) => self.takes_a_form(&pair, node, there.expression)?,
            (Of::Readback(node), None) => {
                self.waits(&pair, node, Some(there.expression))?;
                true
            }
            _ => unreachable!("a name goes to a name"),
        };
        Ok(())
    }

    /// The instance in the new version in which this cell lies that takes over one of this old instance, and whether
    /// that is in an element of a pool on the GPU; none where the old one is and this is not (SWAP-65). An element goes
    /// with the one that the swap has found for it.
    fn instance_of(
        &mut self,
        from: usize,
        lies_there: bool,
        there: Written,
    ) -> Result<Option<(usize, bool)>, &'static str> {
        let version = &self.versions[NEW];
        let (tree, scoped) = (version.side.tree, version.side.scoped);
        let loops_there = &version.side.checked.lies_there.loops;
        let calls = self.ways[NEW].calls.seen_from_outside(there.calls);
        let mut way = Vec::new();
        for (node, is_a_call) in
            (calls.into_iter().map(|call| (call, true))).chain([(there.node(self, NEW), false)])
        {
            let (mut around, mut inner, mut is_in_a_step) = (Vec::new(), node, false);
            while let Some(form) = tree.parent(inner) {
                // All steps of a sequence begin in the instance in which it stands itself, also one in another.
                if !is_in_a_step && scoped.sequences.what(inner).is_some() {
                    if !scoped.sequences.is_computed(inner) {
                        return Err(ELSEWHERE);
                    }
                    around.push((inner, Into::Step));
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
            way.extend(around.into_iter().rev());
            way.extend(is_a_call.then_some((node, Into::Operator)));
        }
        let of_the_old = self.way_from_outside(from);
        let kinds = |way: &mut dyn Iterator<Item = Into>, all: bool| {
            let is_one = |of: &Into| *of == Into::Element || all && *of == Into::Step;
            way.filter(is_one).collect::<Vec<Into>>()
        };
        let [new, old] = [false, true].map(|all| {
            let new = kinds(&mut way.iter().map(|&(_, into)| into), all);
            [
                new,
                kinds(&mut of_the_old.iter().map(|&(_, into)| into), all),
            ]
        });
        match () {
            () if new[0].len() != new[1].len() => return Err(GPU_STATE),
            () if old[0] != old[1] => return Err(ELSEWHERE),
            () => {}
        }
        let is_there = way.iter().any(|(form, _)| loops_there.contains(form));
        if lies_there && !is_there {
            return Ok(None);
        }
        let mut instance = TOP;
        let mut of_the_old = of_the_old.into_iter();
        for (node, into) in way {
            instance = match into {
                Into::Operator => self.to.instance((instance, node)),
                Into::Element | Into::Step => {
                    let others = &mut of_the_old;
                    let other = others.find(|&(_, into)| into != Into::Operator);
                    let (old, _) = other.expect("as many as there");
                    match self.to.called_at((instance, node)) {
                        Some(new) if self.partners.get(&old) == Some(&new) => new,
                        None if into == Into::Element && !self.partners.contains_key(&old) => {
                            self.goes_along(old, (instance, node))?
                        }
                        _ => return Err(ELSEWHERE),
                    }
                }
            };
        }
        Ok(Some((instance, is_there)))
    }

    /// The elements of a `for-each` that found no place itself go along with what is in one of them. That they were
    /// there before does not: an `(entered?)` would ask for it.
    fn goes_along(&mut self, old: usize, new: Key) -> Result<usize, &'static str> {
        if self.asks(new.1) {
            return Err(ELSEWHERE);
        }
        let (_, call) = self.way_to(old);
        let instance = self.to.instance(new);
        self.takes_the_elements([old, instance], [call, new.1])?;
        self.partners.insert(old, instance);
        Ok(instance)
    }

    /// The instances of the old version on the way to this one and it itself, from outside in, each with what leads into
    /// it.
    fn way_from_outside(&mut self, mut instance: usize) -> Vec<(usize, Into)> {
        let mut way = Vec::new();
        while instance != TOP {
            let (around, call) = self.way_to(instance);
            way.push((instance, call));
            instance = around;
        }
        let scoped = self.versions[OLD].side.scoped;
        let mut step = None;
        let way = way.into_iter().rev().map(|(instance, call)| {
            // A step can be a call or a `for-each` itself, which stands in it then.
            let is_a_step = step != Some(call) && scoped.sequences.is_computed(call);
            step = is_a_step.then_some(call);
            let into = match scoped.roles[call] {
                _ if is_a_step => Into::Step,
                Role::ForEach { .. } => Into::Element,
                _ => Into::Operator,
            };
            (instance, into)
        });
        way.collect()
    }

    /// The instance around this one of the old version, and the call or the `for-each` there that leads to it.
    pub(super) fn way_to(&mut self, instance: usize) -> Key {
        if self.around.is_empty() {
            self.around = self.from.around();
        }
        self.around[&instance]
    }
}
