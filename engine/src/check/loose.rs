//! Rasters that are lifted together and of which only the run says whether they have the same size (RASTER-24).
//! Where they have not, nothing comes out, and a hint says so if something keeps what it had before (FAIL-37). The
//! engine gives no such hint, so it stops where something could.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Checker;
use crate::part::FAILURE;
use crate::scope::{Fit, Role};

/// How many expressions the comparison looks at before it takes sizes for different.
const MOST_LOOKED_AT: usize = 1 << 16;

/// The size of a raster, or a size, as the text shows it: two that are equal here are equal in every tick.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Shown {
    /// This text, with what the names in it stand for.
    Text(String, Vec<Shown>),
    /// What this node gives, reached by these calls, and no other place.
    At(usize, Vec<usize>),
    /// What this binding has.
    Bound(usize),
    /// What this name stands for that no text shows.
    Named(String),
}

impl Shown {
    /// Whether the text alone says it, so that it is the same in every tick.
    fn is_settled(&self) -> bool {
        matches!(self, Shown::Text(_, names) if names.iter().all(Shown::is_settled))
    }
}

/// What a call gives the parameters of an operator: for the binding of each the argument, and what is given where the
/// call stands.
#[derive(Default)]
struct Given {
    args: HashMap<usize, (usize, Rc<Given>)>,
    /// The calls that lead there, from the outside in.
    calls: Vec<usize>,
}

struct Sizes<'c, 't, 'a> {
    checker: &'c Checker<'t, 'a>,
    /// The binding of each leaf that binds a name.
    bindings: HashMap<usize, usize>,
    /// The binding of each leaf that is a use of one.
    used: HashMap<usize, usize>,
    /// For each operator the calls of it.
    calls: Vec<Vec<usize>>,
    /// Whether what an operator gives may be something else at each of its calls.
    differing: Vec<bool>,
    looked_at: usize,
}

impl Checker<'_, '_> {
    /// Stops where the hint of FAIL-37 may stand: at rasters whose sizes the text does not show to be equal, where
    /// something that needs what they give keeps what it had, or acts.
    pub(super) fn sizes_that_may_differ(&mut self) {
        if !self.scoped.roles.iter().any(keeps_or_acts) {
            return;
        }
        let mut sites: Vec<usize> = self.lifts.iter().copied().collect();
        sites.sort_unstable();
        sites.retain(|&id| {
            let is_reported = self.there.contains(&(self.line(id), "E-GROESSE-01"));
            !is_reported && self.lifted_there(id).len() > 1
        });
        if sites.is_empty() {
            return;
        }
        let mut sizes = Sizes::new(self);
        sites.retain(|&id| sizes.is_loose(id));
        if sites.is_empty() {
            return;
        }
        let mut needed = Needed::new(self);
        if sites.iter().any(|&id| needed.leads_to_a_cell(id)) {
            self.unstated.get_or_insert(FAILURE);
        }
    }
}

/// Whether it may give something else at each place where its text stands: it has a state of its own, or it reads its
/// place (RAND-02). A `prev` looks at its name, which the text shows.
fn differs_by_its_place(role: &Role) -> bool {
    role.cells() > 0
        || matches!(role, Role::EveryWhen { .. })
        || matches!(role, Role::Make(maker) if maker.reads_its_place())
}

/// Whether it has a cell, is an effect or declares a port.
fn keeps_or_acts(role: &Role) -> bool {
    role.cells() > 0
        || matches!(
            role,
            Role::Prev { .. }
                | Role::EveryWhen { .. }
                | Role::Send { .. }
                | Role::Act
                | Role::Save { .. }
                | Role::Island
                | Role::Source(_)
        )
}

/// What needs a value, on every way through the text. Where it does not know the way, it takes the value for one that
/// a cell needs: the program then stops, and gives nothing wrong.
struct Needed<'c, 't, 'a> {
    checker: &'c Checker<'t, 'a>,
    /// The binding that has the value of each expression.
    bound: HashMap<usize, usize>,
    /// For each binding the uses in this tick.
    uses: Vec<Vec<usize>>,
    /// For each operator its calls.
    calls: Vec<Vec<usize>>,
    /// Whether something in an operator, or in what it calls or names, keeps something or acts.
    keeping: Vec<bool>,
    looked_at: usize,
}

impl<'c, 't, 'a> Needed<'c, 't, 'a> {
    fn new(checker: &'c Checker<'t, 'a>) -> Self {
        let scoped = checker.scoped;
        let mut uses = vec![Vec::new(); scoped.bindings.len()];
        for of in scoped.uses.iter().filter(|of| !of.in_prev) {
            uses[of.binding].push(of.node);
        }
        let lets = scoped.bindings.iter().enumerate();
        let lets = lets.filter(|(_, of)| scoped.roles[of.form()].is_let());
        Needed {
            checker,
            bound: lets.map(|(k, of)| (of.expression, k)).collect(),
            uses,
            calls: calls_of(checker),
            keeping: scoped.reaching(|_, role| keeps_or_acts(role)),
            looked_at: 0,
        }
    }

    /// Whether a cell, an effect or a port may be without a new value where this expression has none (FAIL-03,
    /// FAIL-06 to FAIL-08).
    fn leads_to_a_cell(&mut self, id: usize) -> bool {
        let (mut needing, mut next) = (vec![id], 0);
        let mut seen = HashSet::from([id]);
        while let Some(&node) = needing.get(next) {
            next += 1;
            match self.needing(node) {
                Some(more) if self.looked_at <= MOST_LOOKED_AT => {
                    needing.extend(more.into_iter().filter(|&k| seen.insert(k)));
                }
                _ => return true,
            }
        }
        false
    }

    /// What has no value where this expression has none; nothing where a cell may be one that needs it.
    fn needing(&mut self, node: usize) -> Option<Vec<usize>> {
        self.looked_at += 1;
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        if let Some(&binding) = self.bound.get(&node) {
            let is_kept = scoped.bindings[binding].looked;
            return (!is_kept).then(|| self.needing_the_name(binding));
        }
        let Some(form) = tree.parent(node) else {
            return Some(Vec::new()); // Nobody needs the value of `main` (TICK-01).
        };
        let children = tree.children(form);
        let is_last = children.last() == Some(&node);
        let is_first = children.get(1) == Some(&node);
        // Nobody needs an expression before the last one of a body.
        let of_a_body = || if is_last { vec![form] } else { Vec::new() };
        let role = &scoped.roles[form];
        match role {
            Role::Defop(index) => {
                let defop = &scoped.defops[*index];
                // A default is computed where a call gives nothing.
                if defop.method.is_some() || !defop.body.contains(&node) {
                    return None;
                }
                if !is_last {
                    return Some(Vec::new());
                }
                let is_its_name =
                    |role: &Role| matches!(role, Role::Bare { defop, .. } if defop == index);
                let is_a_value = scoped.roles.iter().any(is_its_name);
                (!is_a_value).then(|| self.calls[*index].clone())
            }
            Role::Branch { expression, .. } if *expression == node => {
                let of = tree.parent(form)?;
                (scoped.roles[of].cells() == 0).then(|| vec![of])
            }
            Role::Body { .. } | Role::Fn { .. } => Some(of_a_body()),
            Role::ForEach { .. } | Role::ResetWhen { .. } if !is_first => Some(of_a_body()),
            Role::If { .. } => (!is_first || !self.keeps(form)).then(|| vec![form]),
            Role::Prev { .. } => (!is_first).then(|| vec![form]),
            Role::Call { defop, .. } if self.keeping[*defop] => None,
            Role::Apply(used) => {
                let function = scoped.bindings[scoped.uses[*used].binding].expression;
                let is_one = matches!(scoped.roles[function], Role::Fn { .. });
                (is_one && !self.keeps(function)).then(|| vec![form])
            }
            Role::Match { .. }
            | Role::Branch { .. }
            | Role::Fade { .. }
            | Role::ForEach { .. }
            | Role::ResetWhen { .. }
            | Role::Definition
            | Role::Apart(_)
            | Role::Other => None,
            role if keeps_or_acts(role) => None,
            _ => {
                let is_a_function =
                    |&&k: &&usize| matches!(scoped.roles[k], Role::Fn { .. } | Role::Bare { .. });
                let mut functions = children.iter().filter(is_a_function);
                (!functions.any(|&k| self.keeps(k))).then(|| vec![form])
            }
        }
    }

    /// The uses of a name, and each `fn` around one that gets it from outside (FN-03).
    fn needing_the_name(&mut self, binding: usize) -> Vec<usize> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let uses = &self.uses[binding];
        let mut needing = uses.clone();
        for &node in uses {
            let mut around = tree.parent(node);
            while let Some(form) = around.filter(|&k| k != scoped.bindings[binding].form()) {
                self.looked_at += 1;
                if matches!(scoped.roles[form], Role::Fn { .. }) {
                    needing.push(form);
                }
                around = tree.parent(form);
            }
        }
        needing
    }

    /// Whether something in the node keeps something or acts.
    fn keeps(&mut self, node: usize) -> bool {
        let scoped = self.checker.scoped;
        let nodes = node..scoped.ends[node];
        self.looked_at += nodes.len();
        scoped.roles[nodes].iter().any(|role| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => self.keeping[defop],
            Role::Apply(_) => true,
            ref role => keeps_or_acts(role),
        })
    }
}

/// The calls of each operator.
fn calls_of(checker: &Checker<'_, '_>) -> Vec<Vec<usize>> {
    let mut calls = vec![Vec::new(); checker.scoped.defops.len()];
    for (node, role) in checker.scoped.roles.iter().enumerate() {
        if let Role::Call { defop, .. } = role {
            calls[*defop].push(node);
        }
    }
    calls
}

impl<'c, 't, 'a> Sizes<'c, 't, 'a> {
    fn new(checker: &'c Checker<'t, 'a>) -> Self {
        let scoped = checker.scoped;
        let bindings = scoped.bindings.iter().enumerate();
        Sizes {
            checker,
            bindings: bindings.map(|(k, binding)| (binding.name, k)).collect(),
            used: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            calls: calls_of(checker),
            differing: scoped.reaching(|_, role| differs_by_its_place(role)),
            looked_at: 0,
        }
    }

    /// Whether the text shows, on one of the ways of calls to this place, two sizes that are not the same.
    fn is_loose(&mut self, id: usize) -> bool {
        let rasters = self.checker.lifted_there(id);
        let ways = self.ways_to(id, &mut Vec::new());
        ways.iter().any(|given| {
            let sizes: HashSet<Shown> = rasters
                .iter()
                .map(|&raster| self.shown(raster, given, &mut Vec::new()))
                .collect();
            sizes.len() > 1 || self.looked_at > MOST_LOOKED_AT
        })
    }

    /// What is given at this place, once for each way of calls that leads to it.
    fn ways_to(&mut self, id: usize, seen: &mut Vec<usize>) -> Vec<Rc<Given>> {
        self.looked_at += 1;
        let mut ways = Vec::new();
        if let Some(defop) = self.checker.scoped.defop_around(id)
            && !seen.contains(&defop)
            && self.looked_at <= MOST_LOOKED_AT
        {
            seen.push(defop);
            for call in self.calls[defop].clone() {
                let outer = self.ways_to(call, seen);
                ways.extend(outer.iter().map(|outer| self.given_by(call, outer)));
            }
            seen.pop();
        }
        if ways.is_empty() {
            ways.push(Rc::default());
        }
        ways
    }

    /// What this call gives the parameters of its operator.
    fn given_by(&self, call: usize, outer: &Rc<Given>) -> Rc<Given> {
        let Role::Call {
            defop,
            args,
            fit: Fit::Fits,
            ..
        } = &self.checker.scoped.roles[call]
        else {
            return Rc::default();
        };
        let params = self.checker.scoped.defops[*defop].params.iter();
        let is_written = |arg: usize| self.checker.tree.parent(arg) == Some(call);
        let given = params.zip(args).filter(|&(_, &arg)| is_written(arg));
        let given = given.filter_map(|(param, &arg)| {
            Some((*self.bindings.get(param)?, (arg, Rc::clone(outer))))
        });
        let calls = outer.calls.iter().copied().chain([call]);
        Rc::new(Given {
            args: given.collect(),
            calls: calls.collect(),
        })
    }

    fn shown(&mut self, node: usize, given: &Rc<Given>, seen: &mut Vec<usize>) -> Shown {
        self.looked_at += 1;
        if seen.contains(&node) || self.looked_at > MOST_LOOKED_AT {
            return Shown::At(node, given.calls.clone());
        }
        seen.push(node);
        let shown = self.shown_by(node, given, seen);
        seen.pop();
        shown
    }

    fn shown_by(&mut self, node: usize, given: &Rc<Given>, seen: &mut Vec<usize>) -> Shown {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        if self.is_a_path(node) {
            return Shown::Text(tree.text(node), Vec::new());
        }
        if let Some(&binding) = self.used.get(&node) {
            let of = &scoped.bindings[binding];
            return match given.args.get(&binding) {
                Some((arg, outer)) => self.shown(*arg, &Rc::clone(outer), seen),
                None if scoped.roles[of.form()].is_let() => self.shown(of.expression, given, seen),
                None => Shown::Bound(binding),
            };
        }
        if tree.name(node).is_some() {
            return Shown::Named(tree.text(node));
        }
        let args = tree.children(node).get(1..).unwrap_or_default();
        let one_of = |branches: Vec<usize>, sizes: &mut Self, seen: &mut Vec<usize>| {
            let each = branches.iter();
            let shown: HashSet<Shown> = each.map(|&k| sizes.shown(k, given, seen)).collect();
            let mut shown = shown.into_iter();
            match (shown.next(), shown.next()) {
                (Some(only), None) => only,
                _ => Shown::At(node, given.calls.clone()),
            }
        };
        match (&scoped.roles[node], scoped.form_at(tree, node), args) {
            (_, Some("let" | "do"), &[.., last]) => self.shown(last, given, seen),
            (_, Some("if"), &[_, ref branches @ ..]) => one_of(branches.to_vec(), self, seen),
            (Role::Match { branches, .. }, ..) => {
                let expressions = branches.iter().filter_map(|&k| match scoped.roles[k] {
                    Role::Branch { expression, .. } => Some(expression),
                    _ => None,
                });
                one_of(expressions.collect(), self, seen)
            }
            (_, Some("size-of" | "generate" | "fill"), &[of, ..]) => self.shown(of, given, seen),
            (Role::Prev { .. }, _, &[_, start, ..]) => {
                let shown = self.shown(start, given, seen);
                match shown.is_settled() {
                    true => shown,
                    false => Shown::At(node, given.calls.clone()),
                }
            }
            (Role::Call { defop, .. }, ..) => match tree.children(scoped.defops[*defop].node) {
                [.., last] => {
                    let given = self.given_by(node, given);
                    self.shown(*last, &given, seen)
                }
                [] => Shown::At(node, given.calls.clone()),
            },
            _ => match self.checker.lifted_there(node).first() {
                Some(&first) if self.checker.lifts.contains(&node) => {
                    self.shown(first, given, seen)
                }
                _ if self.differs_by_its_place(node) => Shown::At(node, given.calls.clone()),
                _ => {
                    let names = (node..tree.end(node)).filter(|&k| {
                        k != node
                            && !self.is_a_path(k)
                            && (self.used.contains_key(&k) || self.is_the_head_of_a_call(k))
                    });
                    let names: Vec<usize> = names.collect();
                    let names = names.into_iter().map(|k| match self.used.contains_key(&k) {
                        true => self.shown(k, given, seen),
                        false => Shown::Named(tree.text(k)),
                    });
                    Shown::Text(tree.text(node), names.collect())
                }
            },
        }
    }

    /// Whether something in this text may give something else at each place where the same text stands.
    fn differs_by_its_place(&mut self, node: usize) -> bool {
        let scoped = self.checker.scoped;
        let nodes = node..scoped.ends[node];
        self.looked_at += nodes.len();
        scoped.roles[nodes].iter().any(|role| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => self.differing[defop],
            Role::Apply(used) => {
                let function = scoped.bindings[scoped.uses[used].binding].expression;
                match scoped.roles[function] {
                    Role::Fn { .. } => scoped.roles[function..scoped.ends[function]]
                        .iter()
                        .any(differs_by_its_place),
                    _ => false,
                }
            }
            ref role => differs_by_its_place(role),
        })
    }

    /// Whether a field path stands here: what it leads to, no other text says.
    fn is_a_path(&self, leaf: usize) -> bool {
        self.used.contains_key(&leaf) && !self.checker.tree.fields(leaf).is_empty()
    }

    /// Whether the name of an operator stands here at the head of a call: what the call gives, the text does not say.
    fn is_the_head_of_a_call(&self, leaf: usize) -> bool {
        let tree = self.checker.tree;
        tree.parent(leaf).is_some_and(|call| {
            tree.children(call).first() == Some(&leaf)
                && matches!(self.checker.scoped.roles[call], Role::Call { .. })
        })
    }
}
