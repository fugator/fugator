//! State on the GPU at a swap. A swap may lose it without a word (SWAP-58), unless its value may flow through a
//! `readback` into the logic (SWAP-59). Where its type changes, or its pool comes to the CPU, it begins anew
//! (SWAP-63, SWAP-65). What finds no place by itself may find one by its content ([`super::content`]).

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::content::Into;
use super::pools::{In, MOST_WAYS, NO_CALL, WAYS};
use super::{Key, NEW, OF_A_SEQUENCE, OLD, Pair, Swap, active, has_a_cell};
use crate::column::{Column, Data};
use crate::compute::cells::{Fading, Standing};
use crate::compute::instances::TOP;
use crate::compute::readback::Held;
use crate::part::FAULT;
use crate::scope::{Role, Target};
use crate::stored::SHAPES;

/// The forms whose first part says whether what stands in them computes.
const GATES: [&str; 7] = [
    "if",
    "when",
    "match",
    "xfade",
    "every-when",
    "reset-when",
    "for-each",
];

/// Where a cell of the old version lies.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lying {
    pub(super) instance: usize,
    /// The calls of operators around it, by their numbers in [`super::Ways`].
    pub(super) calls: usize,
    /// It lies in an element of a pool on the GPU.
    pub(super) there: bool,
}

/// What a cell of the old version belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Of {
    /// The name of this binding.
    Name(usize),
    /// The form at this node.
    Form(usize),
    /// What the `readback` at this node holds beside the cell of what it reads.
    Readback(usize),
}

/// A cell on the GPU that a swap may lose without a word.
#[derive(Clone, Copy, Debug)]
pub(super) struct Light {
    pub(super) of: Of,
    pub(super) lying: Lying,
}

/// Where a value lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Here,
    There,
    /// It is not told.
    Open,
}

/// Whether something has state that a swap may not lose just so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Firm {
    No,
    /// By the rules it has none, but the model finds some.
    ForTheModel,
    Yes,
}

/// What of the state of the old version may flow into the logic, worked out once something asks.
#[derive(Default)]
pub(super) struct Flow {
    /// What a `readback` may bring there: each expression with the calls around it; first of the forms of which it is
    /// told where they lie, then as if all others lay on the CPU.
    back: Option<[HashSet<In>; 2]>,
    /// The same, in whatever instance.
    nodes: [HashSet<usize>; 2],
    /// Of an operator, called from the body of a pool on the GPU or not, whether it has such state.
    operators: HashMap<(usize, bool), Firm>,
}

impl Pair {
    pub(super) fn lying(&self) -> Lying {
        Lying {
            instance: self.instances[OLD],
            calls: self.calls[OLD],
            there: self.there[OLD],
        }
    }
}

/// Where the pools and the rasters lie that this column holds itself; none where it holds something else.
fn told_by(column: &Column) -> Option<Side> {
    match &column.data {
        Data::Raster(_) => Some(Side::There),
        Data::Pool(pools) => {
            let mut lanes = active(column).into_iter();
            let is_there = |lane: usize| pools.kinds[lane].on_the_gpu;
            let first = lanes.next().map(is_there)?;
            Some(match (first, lanes.all(|lane| is_there(lane) == first)) {
                (true, true) => Side::There,
                (false, true) => Side::Here,
                (_, false) => Side::Open,
            })
        }
        _ => None,
    }
}

impl<'v> Swap<'v, '_> {
    /// Where a cell of the old version lies, in an element of a pool on the GPU or not.
    fn side_of(&self, there: bool, of: Of, column: Option<&Column>) -> Side {
        let side = self.versions[OLD].side;
        let told = &side.checked.lies_there;
        if there {
            return Side::There;
        }
        let role = match of {
            Of::Name(_) => None,
            Of::Form(node) | Of::Readback(node) => Some(&side.scoped.roles[node]),
        };
        match role {
            Some(Role::Prev { delay: Some(_), .. }) => return Side::There,
            // Of a film the cell is a time, and the weights of an `xfade` and what a `retain` keeps are values of
            // the CPU.
            Some(Role::Look { .. } | Role::Fade { .. } | Role::Operation { .. }) => {
                return Side::Here;
            }
            _ => {}
        }
        if let Some(side) = column.and_then(told_by) {
            return side;
        }
        let node = self.expression_of(of);
        let is_one_of = |nodes: &HashSet<usize>| node.is_some_and(|node| nodes.contains(&node));
        let keeps = matches!(role, Some(Role::Stateful { .. }));
        if is_one_of(&told.rasters) || keeps && is_one_of(&told.pools) {
            Side::There
        } else if is_one_of(&told.open) {
            Side::Open
        } else {
            Side::Here
        }
    }

    /// The expression that gives a cell its value; none for a parameter and the name of a pattern.
    fn expression_of(&self, of: Of) -> Option<usize> {
        match of {
            Of::Name(binding) => self.versions[OLD].origins.given(binding),
            Of::Form(node) | Of::Readback(node) => Some(node),
        }
    }

    /// A cell of the old version finds no place.
    pub(super) fn loses(
        &mut self,
        lying: Lying,
        of: Of,
        column: Option<&Column>,
    ) -> Result<(), &'static str> {
        if self.looks {
            return Ok(());
        }
        match self.is_a_loss(lying, of, column)? {
            true => self.lost = true,
            false => self.left.push(Light { of, lying }),
        }
        Ok(())
    }

    /// Whether a swap may not lose this cell just so, nor a part of it.
    pub(super) fn is_a_loss(
        &mut self,
        lying: Lying,
        of: Of,
        column: Option<&Column>,
    ) -> Result<bool, &'static str> {
        let side = self.side_of(lying.there, of, column);
        if side == Side::Here || !self.is_light(lying.calls, of)? {
            return Ok(true);
        }
        match side {
            // To the model a cell whose type is a type variable is one of the logic (#848).
            Side::Open => Err(FAULT),
            _ => Ok(false),
        }
    }

    /// Whether the value of a cell on the GPU can not flow into the logic (SWAP-59).
    fn is_light(&mut self, calls: usize, of: Of) -> Result<bool, &'static str> {
        self.look_what_comes_back()?;
        let Some(expression) = self.expression_of(of) else {
            // The model does not follow what a call hands to a parameter, or a `match` to its patterns.
            let origins = &self.versions[OLD].origins;
            let Of::Name(binding) = of else {
                unreachable!("a form gives its value itself")
            };
            let uses = origins.uses(binding);
            let nodes = &self.flow.nodes[1];
            return match uses.iter().any(|used| nodes.contains(used)) {
                true => Err(FAULT),
                false => Ok(true),
            };
        };
        let back = self.flow.back.as_ref().expect("looked for");
        let is_back = [0, 1].map(|k| back[k].contains(&(expression, calls)));
        match is_back {
            [true, _] => Ok(false),
            [false, true] => Err(FAULT),
            _ => Ok(true),
        }
    }

    fn look_what_comes_back(&mut self) -> Result<(), &'static str> {
        if self.flow.back.is_none() {
            let is_told = self.versions[OLD].side.checked.lies_there.open.is_empty();
            let surely = self.what_comes_back(false)?;
            let maybe = match is_told {
                true => surely.clone(),
                false => self.what_comes_back(true)?,
            };
            let back = [surely, maybe];
            self.flow.nodes = back
                .each_ref()
                .map(|back| back.iter().map(|&(node, _)| node).collect());
            self.flow.back = Some(back);
        }
        Ok(())
    }

    /// What a `readback` may bring into the logic, where the forms count of which it is not told where they lie, or
    /// do not.
    fn what_comes_back(&mut self, with_the_open: bool) -> Result<HashSet<In>, &'static str> {
        let logic = self.logic(with_the_open)?;
        let from = self.sources_of(logic)?;
        let roles = &self.versions[OLD].side.scoped.roles;
        let is_a_readback = |node: usize| matches!(roles[node], Role::Prev { delay: Some(_), .. });
        let from = from.into_iter().filter(|&(node, _)| is_a_readback(node));
        self.sources_of(from.collect())
    }

    /// Each expression of the island that has state on the CPU, sends or saves, with what decides whether it
    /// computes.
    fn logic(&mut self, with_the_open: bool) -> Result<Vec<In>, &'static str> {
        let versions = std::rc::Rc::clone(&self.versions);
        let side = versions[OLD].side;
        let scoped = side.scoped;
        let told = &side.checked.lies_there;
        let mut out = Vec::new();
        for (nodes, calls) in self.bodies_run(OLD)? {
            for node in nodes {
                let role = &scoped.roles[node];
                let has_a_part = has_a_cell(role)
                    || matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
                if !has_a_part || matches!(role, Role::Prev { delay: Some(_), .. }) {
                    continue;
                }
                let lies_there = told.rasters.contains(&node)
                    || told.pools.contains(&node)
                    || !with_the_open && told.open.contains(&node);
                let from = match (lies_there, role) {
                    (false, _) => node,
                    // Its weights lie on the CPU.
                    (true, Role::Fade { value, .. }) => *value,
                    _ => continue,
                };
                out.push((from, calls));
                self.conditions((node, calls), &mut out);
                if out.len() > MOST_WAYS {
                    return Err(WAYS);
                }
            }
        }
        Ok(out)
    }

    /// Each body of the island in a version, as the nodes of an expression in it, with the calls that lead there.
    pub(super) fn bodies_run(
        &mut self,
        side: usize,
    ) -> Result<Vec<(Range<usize>, usize)>, &'static str> {
        let scoped = self.versions[side].side.scoped;
        let whole = |node: usize| node..scoped.ends[node];
        let roots = self.roots[side].body.iter();
        let mut out: Vec<_> = roots.map(|&root| (whole(root), NO_CALL)).collect();
        let (mut k, mut nodes_seen) = (0, 0);
        while let Some((nodes, calls)) = out.get(k).cloned() {
            k += 1;
            nodes_seen += nodes.len();
            if nodes_seen > 16 * MOST_WAYS {
                return Err(WAYS);
            }
            for node in nodes {
                let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = scoped.roles[node]
                else {
                    continue;
                };
                let of = &scoped.defops[defop];
                if of.method.is_some() {
                    // The model finds no body of a method.
                    match self.versions[side].stateful[defop] {
                        true => return Err(FAULT),
                        false => continue,
                    }
                }
                let around = self.ways[side].calls.seen_from_outside(calls);
                if !around.contains(&node) {
                    let within = self.ways[side].calls.within(calls, node);
                    out.extend(of.body.iter().map(|&body| (whole(body), within)));
                }
            }
        }
        Ok(out)
    }

    /// What decides whether this expression computes, there and around each of the calls that lead to it.
    fn conditions(&self, (node, calls): In, out: &mut Vec<In>) {
        let tree = self.versions[OLD].side.tree;
        let (mut node, mut calls) = (node, calls);
        loop {
            while let Some(around) = tree.parent(node) {
                let parts = tree.children(around);
                let is_a_gate = tree.head(around).is_some_and(|head| GATES.contains(&head));
                if is_a_gate && node != parts[0] && node != parts[1] {
                    out.push((parts[1], calls));
                }
                node = around;
            }
            match self.ways[OLD].calls.innermost(calls) {
                Some((call, around)) => (node, calls) = (call, around),
                None => return,
            }
        }
    }

    /// Everything that the values of these expressions may come from.
    fn sources_of(&mut self, from: Vec<In>) -> Result<HashSet<In>, &'static str> {
        let versions = std::rc::Rc::clone(&self.versions);
        let (version, scoped) = (&versions[OLD], versions[OLD].side.scoped);
        let (mut seen, mut todo) = (HashSet::new(), from);
        while let Some(of) = todo.pop() {
            if !seen.insert(of) {
                continue;
            }
            if seen.len() > 16 * MOST_WAYS {
                return Err(WAYS);
            }
            let (node, calls) = of;
            let parts = version.side.tree.children(node).iter();
            todo.extend(parts.map(|&part| (part, calls)));
            if let Role::Call { defop, .. } | Role::Bare { defop, .. } = scoped.roles[node] {
                let of = &scoped.defops[defop];
                match of.method {
                    Some(_) if version.stateful[defop] => return Err(FAULT),
                    Some(_) => {}
                    None => {
                        let within = self.ways[OLD].calls.within(calls, node);
                        todo.extend(of.body.iter().map(|&body| (body, within)));
                    }
                }
                continue;
            }
            let Some(binding) = version.origins.binding(node) else {
                continue;
            };
            if let Some(given) = self.ways[OLD].given(&version.origins, of) {
                todo.push(given);
            } else if let Some(given) = version.origins.given(binding) {
                todo.push((given, calls));
            } else if let Role::Branch { value, .. } = scoped.roles[scoped.bindings[binding].form()]
            {
                todo.push((value, calls));
            }
        }
        Ok(seen)
    }

    /// Whether this form of the old version has state that a swap may not lose just so, or an `(entered?)` (SWAP-34).
    pub(super) fn holds_firmly(&mut self, form: usize) -> Result<Firm, &'static str> {
        let version = &self.versions[OLD];
        let form = match version.side.scoped.roles[form] {
            // That of a `became?` holds what its value does.
            Role::Is { value, .. } => value,
            _ => form,
        };
        if !super::holds_state(version.side.scoped, &version.stateful, form) {
            return Ok(Firm::No);
        }
        let told = &version.side.checked.lies_there;
        let nodes = [&told.loops, &told.rasters, &told.pools, &told.open];
        if nodes.iter().all(|of| of.is_empty()) && !self.has_a_readback() {
            return Ok(Firm::Yes);
        }
        self.look_what_comes_back()?;
        let (firm, is_open) = self.firmest(form, form, false)?;
        match is_open {
            // #848, as in [`Self::is_a_loss`].
            true if firm < Firm::Yes => Err(FAULT),
            _ => Ok(firm),
        }
    }

    fn has_a_readback(&self) -> bool {
        let mut roles = self.versions[OLD].side.scoped.roles.iter();
        roles.any(|role| matches!(role, Role::Prev { delay: Some(_), .. }))
    }

    /// The same of all in this form, called from the body of a pool on the GPU or not, and whether something of it
    /// is not told. A `prev` on a name that is bound outside of `whole` reads the cell there.
    fn firmest(
        &mut self,
        form: usize,
        whole: usize,
        called_there: bool,
    ) -> Result<(Firm, bool), &'static str> {
        let versions = std::rc::Rc::clone(&self.versions);
        let (side, scoped) = (versions[OLD].side, versions[OLD].side.scoped);
        let told = &side.checked.lies_there;
        let inside = whole..scoped.ends[whole];
        let (mut firm, mut is_open) = (Firm::No, false);
        for node in form..scoped.ends[form] {
            if firm == Firm::Yes {
                break;
            }
            let there = self.is_in_a_loop_there(node);
            let role = &scoped.roles[node];
            let binding = match *role {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    if versions[OLD].stateful[defop] {
                        let there = called_there || there;
                        let of = match self.flow.operators.get(&(defop, there)) {
                            Some(&of) => of,
                            None => {
                                // An operator does not call itself; until it is known, it has none.
                                self.flow.operators.insert((defop, there), Firm::No);
                                let node = scoped.defops[defop].node;
                                let (of, open) = self.firmest(node, node, there)?;
                                is_open |= open;
                                self.flow.operators.insert((defop, there), of);
                                of
                            }
                        };
                        firm = firm.max(of);
                    }
                    continue;
                }
                Role::Prev {
                    target: Target::Name(used),
                    ..
                } => {
                    let binding = scoped.uses[used].binding;
                    if !inside.contains(&scoped.bindings[binding].form()) {
                        continue;
                    }
                    Some(binding)
                }
                Role::Prev {
                    target: Target::Unsaid(_),
                    ..
                } => continue,
                _ if has_a_cell(role) => None,
                _ => continue,
            };
            let expression = match binding {
                Some(binding) => versions[OLD].origins.given(binding),
                None => Some(node),
            };
            let comes_back = |k: usize| {
                let nodes = &self.flow.nodes[k];
                expression.is_some_and(|expression| nodes.contains(&expression))
            };
            let is_a_readback = matches!(role, Role::Prev { delay: Some(_), .. });
            let is_a_fade = matches!(role, Role::Fade { .. });
            let lies_there = there
                || is_a_readback
                || told.rasters.contains(&node)
                || told.pools.contains(&node);
            is_open |= told.open.contains(&node) || comes_back(0) != comes_back(1);
            firm = firm.max(match lies_there && !is_a_fade && !comes_back(0) {
                true => Firm::No,
                // The model asks only for the loops in the same text.
                false if called_there && !comes_back(0) => Firm::ForTheModel,
                false => Firm::Yes,
            });
        }
        Ok((firm, is_open))
    }

    /// Whether this node of the old version stands in the body of a `for-each` over a pool on the GPU.
    fn is_in_a_loop_there(&self, node: usize) -> bool {
        let side = self.versions[OLD].side;
        let loops = &side.checked.lies_there.loops;
        if loops.is_empty() {
            return false;
        }
        let mut inner = node;
        while let Some(around) = side.tree.parent(inner) {
            let parts = side.tree.children(around);
            if loops.contains(&around) && inner != parts[0] && inner != parts[1] {
                return true;
            }
            inner = around;
        }
        false
    }

    /// The bit of a branch or an element that this form has finds no place.
    pub(super) fn loses_a_bit(
        &mut self,
        lying: Lying,
        bit: usize,
        form: usize,
    ) -> Result<(), &'static str> {
        if self.looks {
            return Ok(());
        }
        match self.holds_firmly(form)? {
            Firm::No => {}
            _ if lying.there && self.is_light(lying.calls, Of::Form(bit))? => {}
            Firm::ForTheModel => return Err(FAULT),
            Firm::Yes => self.lost = true,
        }
        Ok(())
    }

    /// All that this instance holds, and those that are called from there, finds no place.
    pub(super) fn loses_all(&mut self, lying: Lying) -> Result<(), &'static str> {
        if self.looks {
            return Ok(());
        }
        let versions = std::rc::Rc::clone(&self.versions);
        let side = versions[OLD].side;
        let cells = self.from;
        let mut todo = vec![lying];
        while let Some(lying) = todo.pop() {
            let instance = lying.instance;
            let range = (instance, 0)..=(instance, usize::MAX);
            for (&(_, node), column) in cells.values.range(range.clone()) {
                if !column.active.contains(&true) {
                    continue;
                }
                let of = match self.named.get(&node) {
                    Some(&binding) => Of::Name(binding),
                    None => Of::Form(node),
                };
                self.loses(lying, of, Some(column))?;
            }
            for (&(_, node), _) in cells.readbacks.range(range.clone()) {
                self.loses(lying, Of::Readback(node), None)?;
            }
            let counts = cells.counts.range(range.clone());
            let counts = counts.filter(|(_, of)| of.iter().any(|&count| count > 0));
            let fades = cells.fades.range(range.clone());
            let fades = fades.filter(|(_, of)| of.iter().any(Fading::is_any));
            let retained = cells.retained.range(range.clone());
            let steps = cells.steps.range(range.clone());
            let steps = steps.filter(|(_, of)| of.iter().any(|&of| of != Standing::Not));
            let counts = counts.map(|(key, _)| key).chain(fades.map(|(key, _)| key));
            let keeps = retained
                .map(|(key, _)| key)
                .chain(steps.map(|(key, _)| key));
            for &(_, node) in counts.chain(keeps) {
                self.loses(lying, Of::Form(node), None)?;
            }
            // One whose value a `reset-when` took still knows what it has seen of its context.
            let looking = self.looking.range(range.clone()).copied();
            for every in looking.collect::<Vec<Key>>() {
                let value = cells.values.get(&every);
                if value.is_none_or(|of| !of.active.contains(&true)) {
                    self.loses(lying, Of::Form(every.1), None)?;
                }
            }
            for (&(_, node), bits) in cells.branches.range(range) {
                if bits.iter().any(|bit| bit.known) {
                    let form = side.tree.parent(node).expect("a branch stands in its form");
                    self.loses_a_bit(lying, node, form)?;
                }
            }
            for (call, callee) in cells.calls(instance) {
                todo.push(self.loses_the_elements(lying, call, callee)?);
            }
        }
        Ok(())
    }

    /// The instance that this call or `for-each` leads to finds no place, with all that is called from there.
    pub(super) fn loses_a_call(
        &mut self,
        lying: Lying,
        call: usize,
        callee: usize,
    ) -> Result<(), &'static str> {
        if self.looks {
            return Ok(());
        }
        let inside = self.loses_the_elements(lying, call, callee)?;
        self.loses_all(inside)
    }

    /// The bits of the elements that this instance has, if it is one of a `for-each`, find no place. Gives where the
    /// cells of the instance lie.
    fn loses_the_elements(
        &mut self,
        lying: Lying,
        call: usize,
        callee: usize,
    ) -> Result<Lying, &'static str> {
        let side = self.versions[OLD].side;
        let mut inside = Lying {
            instance: callee,
            ..lying
        };
        match self.leads_into(call, lying.instance) {
            Into::Step => {}
            Into::Element => {
                inside.there |= side.checked.lies_there.loops.contains(&call);
                if self.from.are_elements(callee) {
                    self.loses_a_bit(inside, call, call)?;
                }
            }
            Into::Operator => inside.calls = self.ways[OLD].calls.within(lying.calls, call),
        }
        Ok(inside)
    }

    /// What a sequence held that begins anew, or that holds it no more, finds no place by itself (STEP-35, STEP-53):
    /// what is in the whole of the old version and not in what is left of it.
    pub(super) fn loses_what_sequences_held(&mut self) -> Result<(), &'static str> {
        let (whole, left) = (self.whole, self.from);
        let is_there =
            |column: Option<&Column>, lane: usize| column.is_some_and(|of| of.active[lane]);
        for (&(instance, node), column) in &whole.values {
            let now = left.values.get(&(instance, node));
            let lanes = active(column);
            let stay = lanes.iter().filter(|&&lane| is_there(now, lane)).count();
            if stay == lanes.len() {
                continue;
            }
            let of = match self.named.get(&node) {
                Some(&binding) => Of::Name(binding),
                None => Of::Form(node),
            };
            let lying = self.lying(instance);
            let is_a_loss = self.is_a_loss(lying, of, Some(column))?;
            match is_a_loss {
                true => self.lost = true,
                false if stay > 0 => return Err(OF_A_SEQUENCE),
                false => self.left.push(Light { of, lying }),
            }
        }
        for (&(instance, node), held) in &whole.readbacks {
            let count = |of: Option<&Held>| of.map_or(0, Held::count);
            let now = count(left.readbacks.get(&(instance, node)));
            if now == held.count() {
                continue;
            }
            let (of, lying) = (Of::Readback(node), self.lying(instance));
            match self.is_a_loss(lying, of, None)? {
                true => self.lost = true,
                false if now > 0 => return Err(OF_A_SEQUENCE),
                false => self.left.push(Light { of, lying }),
            }
        }
        Ok(())
    }

    /// Where what this instance of the old version holds lies.
    fn lying(&mut self, instance: usize) -> Lying {
        let mut lying = Lying {
            instance: TOP,
            calls: NO_CALL,
            there: false,
        };
        for (inner, call, into) in self.way_from_outside(instance) {
            match into {
                Into::Step => {}
                Into::Element => {
                    let loops = &self.versions[OLD].side.checked.lies_there.loops;
                    lying.there |= loops.contains(&call);
                }
                Into::Operator => {
                    lying.calls = self.ways[OLD].calls.within(lying.calls, call);
                }
            }
            lying.instance = inner;
        }
        lying
    }

    /// Whether a cell of the old version goes on where the swap finds a place for it. One on the GPU begins anew where
    /// its type changes (SWAP-63) or its pool comes to the CPU (SWAP-65); for any other a change of its type is a
    /// reason to stop. The types are those at these nodes, and from these the ways to a pool begin.
    pub(super) fn goes_on(
        &mut self,
        pair: &Pair,
        of: Of,
        nodes: [usize; 2],
        begins: usize,
        column: Option<&Column>,
    ) -> Result<bool, &'static str> {
        let is_unnamed = !matches!(of, Of::Name(_));
        let side = self.side_of(pair.there[OLD], of, column);
        if side == Side::There {
            let is_a_pool = matches!(column, Some(of) if matches!(of.data, Data::Pool(_)));
            let leaves = match is_a_pool {
                true => {
                    let version = &self.versions[NEW];
                    let from = (begins, pair.calls[NEW]);
                    self.ways[NEW].lie_here(version, from)?
                }
                false => pair.there == [true, false],
            };
            if leaves {
                return Ok(false);
            }
        }
        let same = self.same_type(nodes, pair.varied);
        if let (Err(SHAPES), true) = (same, side != Side::Here) {
            let sides = self.versions.each_ref().map(|of| of.side);
            if super::are_called_alike(sides, nodes) {
                return Err(SHAPES);
            }
            return match side {
                // #848, as in [`Self::is_a_loss`].
                Side::Open => Err(FAULT),
                _ => Ok(false),
            };
        }
        same?;
        if is_unnamed {
            let same = self.same_type_of_the_rest(nodes, pair.varied);
            // The model asks only for the type that the form gives.
            same.map_err(|reason| match side {
                Side::Here => reason,
                _ => FAULT,
            })?;
        }
        Ok(true)
    }
}
