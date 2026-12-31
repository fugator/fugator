//! State on the GPU at a swap. A swap may lose it without a word (SWAP-58), unless its value may flow through a
//! `readback` into the logic (SWAP-59). Where its type changes, or its pool comes to the CPU, it begins anew
//! (SWAP-63, SWAP-65). What finds no place by itself may find one by its content ([`super::content`]).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;

use super::content::Into;
use super::pools::{In, MOST_WAYS, NO_CALL, WAYS};
use super::{Key, NEW, OLD, Pair, Swap, active, has_a_bit, has_a_cell, holds_state, reaching};
use crate::check::DOMAINS;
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
    /// Only what a sequence held that does not go on with it.
    pub(super) rest: bool,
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
    pub(super) firm: Firm,
}

/// Where a value lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Here,
    There,
    /// The text does not show it, and the program makes pools on both sides (`pool-domains`).
    Open,
}

/// Whether something has state that a swap may not lose just so, or loses some.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Firm {
    #[default]
    No,
    /// It hangs on which side a pool lies, and nobody knows that. With a word that confirms the swap neither this nor the next
    /// makes a difference.
    Open,
    /// The rules say something else than the model, or it is not told what they say.
    Disputed,
    Yes,
}

impl Firm {
    /// The reason to stop where a swap without that word hangs on it.
    pub(crate) fn stops(self) -> Option<&'static str> {
        match self {
            Firm::No | Firm::Yes => None,
            Firm::Open => Some(DOMAINS),
            Firm::Disputed => Some(FAULT),
        }
    }
}

/// What of the state of the old version may flow into the logic, worked out once something asks.
#[derive(Default)]
pub(super) struct Flow {
    /// What a `readback` may bring there: each expression with the calls around it; first as if each pool of which the
    /// text does not show where it lies lay on the GPU, then as if it lay on the CPU.
    back: Option<[HashSet<In>; 2]>,
    /// Of a form, with the calls around it, whether it has state that a swap may not lose just so.
    forms: HashMap<In, Firm>,
}

/// An expression, or the code of an operator, in the operator to which its calls lead, and whether it is called from the
/// body of a pool on the GPU.
struct Run {
    nodes: Range<usize>,
    calls: usize,
    there: bool,
}

impl Pair {
    pub(super) fn lying(&self) -> Lying {
        Lying {
            instance: self.instances[OLD],
            calls: self.calls[OLD],
            there: self.there[OLD],
            rest: false,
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
    /// Where a cell of the old version lies.
    fn side_of(
        &mut self,
        lying: Lying,
        of: Of,
        column: Option<&Column>,
    ) -> Result<Side, &'static str> {
        let versions = std::rc::Rc::clone(&self.versions);
        let side = versions[OLD].side;
        if lying.there {
            return Ok(Side::There);
        }
        let role = match of {
            Of::Name(_) => None,
            Of::Form(node) | Of::Readback(node) => Some(&side.scoped.roles[node]),
        };
        match role {
            Some(Role::Prev { delay: Some(_), .. }) => return Ok(Side::There),
            // Of a film and of a `playhead` or a `passed?` the cell is a time, and the weights of an `xfade` and what a
            // `retain` keeps are values of the CPU.
            Some(
                Role::Look { .. } | Role::Fade { .. } | Role::Operation { .. } | Role::Reads(_),
            ) => {
                return Ok(Side::Here);
            }
            _ => {}
        }
        if let Some(side) = column.and_then(told_by) {
            return Ok(side);
        }
        // The type of a parameter, an element and the name of a pattern is that at its leaf.
        let node = match of {
            Of::Name(binding) => side.scoped.bindings[binding].expression,
            Of::Form(node) | Of::Readback(node) => node,
        };
        // A pool in another cell says itself where it lies.
        let lies_there = &side.checked.lies_there;
        let is_a_pool = lies_there.pools.contains(&node) || lies_there.open.contains(&node);
        let keeps = matches!(role, Some(Role::Stateful { .. } | Role::EveryWhen { .. }));
        match is_a_pool && !keeps {
            true => Ok(Side::Here),
            false => self.ways[OLD].side_of(&versions[OLD], (node, lying.calls)),
        }
    }

    /// The expression that gives a cell its value, with the calls around it: what a name is bound to, what the innermost
    /// call hands to a parameter, what a pattern takes apart, all of a `states` for a name of a group in it, else the form.
    fn expression_of(&self, of: Of, calls: usize) -> In {
        let version = &self.versions[OLD];
        let scoped = version.side.scoped;
        let binding = match of {
            Of::Name(binding) => binding,
            Of::Form(node) | Of::Readback(node) => return (node, calls),
        };
        self.given_to(binding, calls)
            .unwrap_or((scoped.bindings[binding].form(), calls))
    }

    /// What gives a name its value, as [`Self::expression_of`] says; none for one of which nothing tells it.
    fn given_to(&self, binding: usize, calls: usize) -> Option<In> {
        let version = &self.versions[OLD];
        let scoped = version.side.scoped;
        if let Some(given) = version.origins.given(binding) {
            return Some((given, calls));
        }
        let form = scoped.bindings[binding].form();
        if let Role::Branch { value, .. } = scoped.roles[form] {
            return Some((value, calls));
        }
        if let Some(states) = self.states_around(form) {
            return Some((states, calls));
        }
        let (call, around) = self.ways[OLD].calls.innermost(calls)?;
        Some((version.origins.handed_by(call, binding)?, around))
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
        if self.goes_by_a_hint(lying, of) {
            return Ok(());
        }
        let firm = self.is_a_loss(lying, of, column)?;
        if !self.is_handed(lying, of)? {
            self.lost = self.lost.max(firm);
        }
        if firm < Firm::Yes {
            self.left.push(Light { of, lying, firm });
        }
        Ok(())
    }

    /// Whether a swap may not lose this cell just so, nor a part of it.
    pub(super) fn is_a_loss(
        &mut self,
        lying: Lying,
        of: Of,
        column: Option<&Column>,
    ) -> Result<Firm, &'static str> {
        let side = self.side_of(lying, of, column)?;
        if side == Side::Here {
            return Ok(Firm::Yes);
        }
        Ok(match self.is_light(lying.calls, of)? {
            Firm::No if side == Side::Open => Firm::Open,
            firm => firm,
        })
    }

    /// Whether the value of a cell on the GPU may flow into the logic (SWAP-59).
    fn is_light(&mut self, calls: usize, of: Of) -> Result<Firm, &'static str> {
        self.look_what_comes_back()?;
        let calls = self.ways[OLD].calls.without_elements(calls);
        let expression = self.expression_of(of, calls);
        let back = self.flow.back.as_ref().expect("looked for");
        Ok(match [0, 1].map(|k| back[k].contains(&expression)) {
            [true, _] => Firm::Yes,
            [false, true] => Firm::Open,
            _ => Firm::No,
        })
    }

    fn look_what_comes_back(&mut self) -> Result<(), &'static str> {
        if self.flow.back.is_none() {
            let surely = self.what_comes_back(false)?;
            let maybe = match self.versions[OLD].side.checked.lies_there.are_apart {
                false => surely.clone(),
                true => self.what_comes_back(true)?,
            };
            self.flow.back = Some([surely, maybe]);
        }
        Ok(())
    }

    /// What a `readback` may bring into the logic, where the pools of which the text does not show where they lie count
    /// as such of the CPU or not.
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
        let scoped = versions[OLD].side.scoped;
        let mut out = Vec::new();
        for (nodes, calls) in self.bodies_run(OLD)? {
            for node in nodes {
                let role = &scoped.roles[node];
                let has_a_part = has_a_cell(role)
                    || matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
                if !has_a_part || matches!(role, Role::Prev { delay: Some(_), .. }) {
                    continue;
                }
                let lies_there = match self.ways[OLD].side_of(&versions[OLD], (node, calls))? {
                    Side::There => true,
                    Side::Open => !with_the_open,
                    Side::Here => false,
                };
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
        let ends = &self.versions[side].side.scoped.ends;
        let roots = self.roots[side].body.iter();
        let roots = roots.map(|&root| Run {
            nodes: root..ends[root],
            calls: NO_CALL,
            there: false,
        });
        let bodies = self.bodies_from(side, roots.collect())?.into_iter();
        Ok(bodies.map(|run| (run.nodes, run.calls)).collect())
    }

    /// These, and each body that is called in them.
    fn bodies_from(&mut self, side: usize, mut out: Vec<Run>) -> Result<Vec<Run>, &'static str> {
        let scoped = self.versions[side].side.scoped;
        let whole = |node: usize| node..scoped.ends[node];
        let (mut k, mut nodes_seen) = (0, 0);
        while let Some(run) = out.get(k) {
            let (nodes, calls, there) = (run.nodes.clone(), run.calls, run.there);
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
                // A method has no state (PURE-22).
                if of.method.is_some() {
                    continue;
                }
                let around = self.ways[side].calls.seen_from_outside(calls);
                if !around.contains(&node) {
                    let within = self.ways[side].calls.within(calls, node);
                    let there = there || side == OLD && self.is_in_a_loop_there(node);
                    out.extend(of.body.iter().map(|&body| Run {
                        nodes: whole(body),
                        calls: within,
                        there,
                    }));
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
                    Some(_) => {}
                    // It calls itself.
                    None if self.ways[OLD]
                        .calls
                        .seen_from_outside(calls)
                        .contains(&node) => {}
                    None => {
                        let within = self.ways[OLD].calls.within(calls, node);
                        todo.extend(of.body.iter().map(|&body| (body, within)));
                    }
                }
                continue;
            }
            if let Some(binding) = version.origins.binding(node) {
                todo.extend(self.given_to(binding, calls));
            }
        }
        Ok(seen)
    }

    /// The `states` in whose groups and lines this form of the old version binds a name; none for another form.
    fn states_around(&self, form: usize) -> Option<usize> {
        let side = self.versions[OLD].side;
        let role = &side.scoped.roles[form];
        if !matches!(role, Role::Group { .. } | Role::Line(_)) {
            return None;
        }
        let mut around = std::iter::successors(Some(form), |&node| side.tree.parent(node));
        around.find(|&node| matches!(side.scoped.roles[node], Role::States { .. }))
    }

    /// Whether this form of the old version, in the operator to which these calls lead, has state that a swap may not lose
    /// just so, or an `(entered?)` (SWAP-34).
    pub(super) fn holds_firmly(&mut self, form: usize, calls: usize) -> Result<Firm, &'static str> {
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
        let is_none_there = nodes.iter().all(|of| of.is_empty()) && told.varied.is_empty();
        if is_none_there && !self.has_a_readback() {
            return Ok(Firm::Yes);
        }
        let calls = self.ways[OLD].calls.without_elements(calls);
        if let Some(&firm) = self.flow.forms.get(&(form, calls)) {
            return Ok(firm);
        }
        let firm = self.firmest(form, calls)?;
        self.flow.forms.insert((form, calls), firm);
        Ok(firm)
    }

    fn has_a_readback(&self) -> bool {
        let mut roles = self.versions[OLD].side.scoped.roles.iter();
        roles.any(|role| matches!(role, Role::Prev { delay: Some(_), .. }))
    }

    /// The same of all state in this form and in what it calls. A `prev` on a name that is bound outside of the form reads
    /// the cell there.
    fn firmest(&mut self, form: usize, calls: usize) -> Result<Firm, &'static str> {
        let versions = std::rc::Rc::clone(&self.versions);
        let scoped = versions[OLD].side.scoped;
        let whole = form..scoped.ends[form];
        let run = Run {
            nodes: whole.clone(),
            calls,
            there: false,
        };
        let mut out = Firm::No;
        for (k, run) in self.bodies_from(OLD, vec![run])?.into_iter().enumerate() {
            for node in run.nodes {
                if out == Firm::Yes {
                    return Ok(out);
                }
                let role = &scoped.roles[node];
                let of = match *role {
                    Role::Prev {
                        target: Target::Name(used),
                        ..
                    } => {
                        let binding = scoped.uses[used].binding;
                        if k == 0 && !whole.contains(&scoped.bindings[binding].form()) {
                            continue;
                        }
                        Of::Name(binding)
                    }
                    _ if has_a_cell(role) => Of::Form(node),
                    _ => continue,
                };
                let is_in_a_loop = self.is_in_a_loop_there(node);
                let side = match role {
                    Role::Fade { .. } => Side::Here,
                    Role::Prev { delay: Some(_), .. } => Side::There,
                    _ if is_in_a_loop => Side::There,
                    _ => self.ways[OLD].side_of(&versions[OLD], (node, run.calls))?,
                };
                let light = match side {
                    // The model asks only for the loops in the same text.
                    Side::Here if !run.there => Firm::Yes,
                    _ => self.is_light(run.calls, of)?,
                };
                out = out.max(match (side, light) {
                    (Side::Here, Firm::No) => Firm::Disputed,
                    (Side::Open, Firm::No) => Firm::Open,
                    (_, light) => light,
                });
            }
        }
        Ok(out)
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
        let mut firm = self.holds_firmly(form, lying.calls)?;
        if firm > Firm::No && lying.there {
            firm = firm.min(self.is_light(lying.calls, Of::Form(bit))?);
        }
        self.lost = self.lost.max(firm);
        Ok(())
    }

    /// To the model an operator called in a `fn` has the bits of its branches there, though a `fn` holds no state
    /// (FN-02), and a swap without that call loses them; those of the `fn` itself it does not count. Here nothing in
    /// a `fn` has any, so where the new version has fewer of them it is not told whether something is lost (#940).
    pub(super) fn loses_bits_in_functions(&mut self) {
        if self.looks || self.lost > Firm::No {
            return;
        }
        let [old, new] = [OLD, NEW].map(|k| self.bits_in_functions(k));
        let fewer =
            |(of, count): (&(&str, bool), &usize)| new.get(of).is_none_or(|new| new < count);
        if old.iter().any(fewer) {
            self.lost = Firm::Disputed;
        }
    }

    /// The operators of this version that run in a function and have a bit to lose (SWAP-34): how often each is
    /// named there, and how many such forms it has.
    fn bits_in_functions(&self, version: usize) -> HashMap<(&'v str, bool), usize> {
        let version = &self.versions[version];
        let super::Side { tree, scoped, .. } = version.side;
        let bits = reaching(scoped, has_a_bit);
        let mut found = HashMap::new();
        let mut seen = HashSet::new();
        let is_in_a_function = |node: usize| {
            let mut around = std::iter::successors(tree.parent(node), |&node| tree.parent(node));
            around.any(|node| matches!(scoped.roles[node], Role::Fn { .. }))
        };
        let named = |node: usize| match scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                Some(defop).filter(|&defop| bits[defop] && version.stateful[defop])
            }
            _ => None,
        };
        let nodes = 0..scoped.roles.len();
        let of_a_function = |&node: &usize| match scoped.roles[node] {
            Role::Bare { .. } => true,
            _ => named(node).is_some() && is_in_a_function(node),
        };
        let mut todo: Vec<usize> = nodes.filter(of_a_function).filter_map(named).collect();
        while let Some(defop) = todo.pop() {
            let node = scoped.defops[defop].node;
            let name = tree.leaf(tree.children(node)[1]).expect("its name");
            *found.entry((name, false)).or_default() += 1;
            if !seen.insert(defop) {
                continue;
            }
            for inside in node..scoped.ends[node] {
                todo.extend(named(inside));
                let role = &scoped.roles[inside];
                if has_a_bit(role) && holds_state(scoped, &version.stateful, inside) {
                    *found.entry((name, true)).or_default() += 1;
                }
            }
        }
        found
    }

    /// How long this `every-when` has lacked a value finds no place. It belongs to the value that is not there.
    pub(super) fn loses_a_wait(&mut self, lying: Lying, every: usize) -> Result<(), &'static str> {
        if !self.looks {
            let firm = self.is_a_loss(lying, Of::Form(every), None)?;
            self.lost = self.lost.max(firm);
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
            let automata = cells.automata.range(range.clone());
            let automata = automata.filter(|(_, of)| of.has_begun());
            let keeps = retained
                .map(|(key, _)| key)
                .chain(automata.map(|(key, _)| key))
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
            for (every, _) in self.waiting(instance) {
                self.loses_a_wait(lying, every.1)?;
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
    pub(super) fn loses_the_elements(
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
                inside.calls = self.calls_in(lying.calls, call, callee);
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
        let is_less = |whole: Vec<bool>, left: Vec<bool>| {
            let mut lanes = whole.into_iter().enumerate();
            lanes.any(|(lane, holds)| holds && left.get(lane) != Some(&true))
        };
        let keys = whole.values.keys().chain(whole.counts.keys());
        let keys = keys.chain(whole.retained.keys()).chain(whole.fades.keys());
        let keys = keys.chain(whole.automata.keys());
        for at in keys.copied().collect::<BTreeSet<Key>>() {
            if is_less(whole.lanes_at(at), left.lanes_at(at)) {
                let of = match self.named.get(&at.1) {
                    Some(&binding) => Of::Name(binding),
                    None => Of::Form(at.1),
                };
                let lying = self.lying(at.0);
                self.loses(lying, of, whole.values.get(&at).map(|cell| &**cell))?;
            }
        }
        for (&(instance, node), held) in &whole.readbacks {
            let now = left.readbacks.get(&(instance, node));
            if is_less(held.lanes(), now.map_or(Vec::new(), Held::lanes)) {
                let lying = self.lying(instance);
                self.loses(lying, Of::Readback(node), None)?;
            }
        }
        Ok(())
    }

    /// The calls around what lies in an instance of the elements of this `for-each` of the old version, with these around
    /// that.
    pub(super) fn calls_in(&mut self, calls: usize, node: usize, instance: usize) -> usize {
        match self.from.is_alone(instance) {
            Some((k, _)) => (self.ways[OLD].calls).within_an_element(calls, node, k),
            None => calls,
        }
    }

    /// Where what this instance of the old version holds lies that a sequence does not go on with.
    fn lying(&mut self, instance: usize) -> Lying {
        let mut lying = Lying {
            instance: TOP,
            calls: NO_CALL,
            there: false,
            rest: true,
        };
        for (inner, call, into) in self.way_from_outside(instance) {
            match into {
                Into::Step => {}
                Into::Element => {
                    let loops = &self.versions[OLD].side.checked.lies_there.loops;
                    lying.there |= loops.contains(&call);
                    lying.calls = self.calls_in(lying.calls, call, inner);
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
        let side = self.side_of(pair.lying(), of, column)?;
        if side == Side::There {
            let pools = column.filter(|of| matches!(of.data, Data::Pool(_)));
            let from = (begins, pair.calls[NEW]);
            let leaves = match pools.and_then(told_by) {
                // It reads from the GPU only (GPU-71), so what it holds stays.
                Some(_) if self.is_a_readback(of) => false,
                Some(_) => self.ways[NEW].lie_here(&self.versions[NEW], from)?,
                None => pair.there == [true, false],
            };
            if leaves {
                return Ok(false);
            }
        }
        // An `every-when` that has no value holds nothing whose type could change (SWAP-11).
        if let (Of::Form(node), None) = (of, column)
            && let Role::EveryWhen { .. } = self.versions[OLD].side.scoped.roles[node]
        {
            return Ok(true);
        }
        let same = self.same_type(nodes, pair.varied);
        if let (Err(SHAPES), true) = (same, side != Side::Here) {
            let sides = self.versions.each_ref().map(|of| of.side);
            if super::are_called_alike(sides, nodes) || super::is_one_open(sides, nodes) {
                return Err(SHAPES);
            }
            return match side == Side::Open {
                true => Err(DOMAINS),
                false => Ok(false),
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

    /// Whether this is what a `readback` of the old version holds.
    fn is_a_readback(&self, of: Of) -> bool {
        let (Of::Form(node) | Of::Readback(node)) = of else {
            return false;
        };
        let role = &self.versions[OLD].side.scoped.roles[node];
        matches!(role, Role::Prev { delay: Some(_), .. })
    }
}
