//! Rasters that are lifted together and of which only the run says whether they have the same size (RASTER-24). Where they
//! have not, nothing comes out ([`failing`](super::failing)).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Checker;
use crate::scope::Role;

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
    /// Something in a text of which it does not say what it gives; and something of which the program says it, a
    /// record or a case.
    Unsaid,
    Made,
    /// The field to which this path leads, in what the name stands for.
    Field(String, Box<Shown>),
}

impl Shown {
    /// Whether the text alone says it, so that it is the same in every tick.
    fn is_settled(&self) -> bool {
        match self {
            Shown::Text(_, names) => names.iter().all(Shown::is_settled),
            Shown::Field(_, of) => of.is_fixed(),
            _ => false,
        }
    }

    /// The same where a record or a case only holds it.
    fn is_fixed(&self) -> bool {
        match self {
            Shown::Text(_, names) => names.iter().all(Shown::is_fixed),
            Shown::Field(_, of) => of.is_fixed(),
            Shown::Made => true,
            _ => false,
        }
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
    /// As the model reads the text: to it one text gives one value wherever it stands, and the path to a field is a text of
    /// its own.
    as_the_model: bool,
    /// The binding of each leaf that binds a name.
    bindings: HashMap<usize, usize>,
    /// The binding of each leaf that is a use of one.
    used: HashMap<usize, usize>,
    /// For each operator the calls of it.
    calls: Vec<Vec<usize>>,
    /// Where the name of a definition of the program is a value or the head of a call.
    defined: HashSet<usize>,
    /// Whether what an operator gives may be something else at each of its calls.
    differing: Vec<bool>,
    looked_at: usize,
}

/// The calls over rasters whose sizes the text does not show to be equal.
#[derive(Default)]
pub(super) struct Loose {
    pub(super) by_the_rules: Vec<usize>,
    pub(super) by_the_model: Vec<usize>,
    /// There is too much to look at to say it of all of them.
    pub(super) is_large: bool,
}

impl Checker<'_, '_> {
    pub(super) fn sizes_that_may_differ(&mut self) -> Loose {
        let mut sites: Vec<usize> = self.lifts.iter().copied().collect();
        sites.sort_unstable();
        sites.retain(|&id| {
            let is_reported = self.there.contains(&(self.line(id), "E-GROESSE-01"));
            !is_reported && self.lifted_there(id).len() > 1
        });
        if sites.is_empty() {
            return Loose::default();
        }
        let mut is_large = false;
        let mut loose = |as_the_model: bool| {
            let mut sizes = Sizes::new(self, as_the_model);
            let found = sites.iter().copied().filter(|&id| sizes.is_loose(id));
            let found = found.collect();
            is_large |= sizes.looked_at > MOST_LOOKED_AT;
            found
        };
        Loose {
            by_the_rules: loose(false),
            by_the_model: loose(true),
            is_large,
        }
    }
}

/// Whether it may give something else at each place where its text stands: it has a state of its own, or it reads its
/// place (RAND-02) or whether the branch around it was just entered. A `prev` looks at its name, which the text shows.
fn differs_by_its_place(role: &Role) -> bool {
    role.cells() > 0
        || matches!(role, Role::EveryWhen { .. } | Role::Entered { .. })
        || matches!(role, Role::Make(maker) if maker.reads_its_place())
}

/// Whether the text does not say what it gives, though that is the same everywhere in one tick: it reads something that
/// may be another value in the next one, or an operator of the program gives it.
fn is_unsaid(role: &Role) -> bool {
    matches!(
        role,
        Role::Pulse { .. }
            | Role::Prev { .. }
            | Role::Read(_)
            | Role::Source(_)
            | Role::Content { .. }
            | Role::Fired(_)
            | Role::Status { .. }
            | Role::Moment(_)
            | Role::Call { .. }
            | Role::Bare { .. }
            | Role::Miscalled { .. }
    )
}

/// Whether it names a record or a case, which the text of a size does not say either.
fn builds_a_value(role: &Role) -> bool {
    matches!(
        role,
        Role::Record { .. }
            | Role::Case { .. }
            | Role::BareBuilder
            | Role::Is { case: Some(_), .. }
    )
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
    fn new(checker: &'c Checker<'t, 'a>, as_the_model: bool) -> Self {
        let scoped = checker.scoped;
        let bindings = scoped.bindings.iter().enumerate();
        Sizes {
            checker,
            as_the_model,
            bindings: bindings.map(|(k, binding)| (binding.name, k)).collect(),
            used: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            calls: calls_of(checker),
            defined: scoped.defined.iter().copied().collect(),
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
        let Role::Call { defop, .. } = self.checker.scoped.roles[call] else {
            return Rc::default();
        };
        let (tree, defop) = (self.checker.tree, &self.checker.scoped.defops[defop]);
        let args = &tree.children(call)[1..];
        let given = args.iter().enumerate().filter_map(|(k, &arg)| {
            let param = defop.params[defop.takes(tree, args, k)?];
            Some((*self.bindings.get(&param)?, (arg, Rc::clone(outer))))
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
            return self.only_there(node, given);
        }
        seen.push(node);
        let shown = self.shown_by(node, given, seen);
        seen.pop();
        shown
    }

    /// What this place gives and no other one shows.
    fn only_there(&self, node: usize, given: &Given) -> Shown {
        let calls = match self.as_the_model {
            true => Vec::new(),
            false => given.calls.clone(),
        };
        Shown::At(node, calls)
    }

    fn shown_by(&mut self, node: usize, given: &Rc<Given>, seen: &mut Vec<usize>) -> Shown {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        if let Some(&binding) = self.used.get(&node) {
            let is_a_path = !tree.fields(node).is_empty();
            if is_a_path && self.as_the_model {
                return Shown::Text(tree.text(node), Vec::new());
            }
            let of = &scoped.bindings[binding];
            let value = match given.args.get(&binding) {
                Some((arg, outer)) => self.shown(*arg, &Rc::clone(outer), seen),
                None if scoped.roles[of.form()].is_let() => self.shown(of.expression, given, seen),
                None => Shown::Bound(binding),
            };
            return match is_a_path {
                true => Shown::Field(tree.text(node), Box::new(value)),
                false => value,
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
                _ => sizes.only_there(node, given),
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
                    false => self.only_there(node, given),
                }
            }
            (Role::Call { defop, .. }, ..) => match tree.children(scoped.defops[*defop].node) {
                [.., last] => {
                    let given = self.given_by(node, given);
                    self.shown(*last, &given, seen)
                }
                [] => self.only_there(node, given),
            },
            // How large it is the text says, and it does not change (DEVICE-35).
            _ if !self.as_the_model && scoped.picture_read(tree, node).is_some() => {
                Shown::Text(tree.text(node), Vec::new())
            }
            _ => match self.checker.lifted_there(node).first() {
                Some(&first) if self.checker.lifts.contains(&node) => {
                    self.shown(first, given, seen)
                }
                _ if !self.as_the_model && self.differs_by_its_place(node) => {
                    self.only_there(node, given)
                }
                _ => {
                    let mut names = Vec::new();
                    let inside = node..scoped.ends[node];
                    for (role, k) in scoped.roles[inside.clone()].iter().zip(inside) {
                        if k != node && self.used.contains_key(&k) {
                            // The text says already where a path leads.
                            if !self.as_the_model || tree.fields(k).is_empty() {
                                names.push(self.shown(k, given, seen));
                            }
                        } else if self.as_the_model {
                            // What it gives is what is written, whatever that reads, but not what a definition of the
                            // program gives.
                            names.extend(self.defined.contains(&k).then_some(Shown::Unsaid));
                        } else if is_unsaid(role) {
                            names.push(Shown::Unsaid);
                        } else if builds_a_value(role)
                            // Of a definition that is written wrong the text names it all the same.
                            || matches!(role, Role::Hole { .. }) && self.defined.contains(&k)
                        {
                            names.push(Shown::Made);
                        }
                    }
                    Shown::Text(tree.text(node), names)
                }
            },
        }
    }

    /// Whether something in this text may give something else at each place where the same text stands. What a `fn` reads
    /// it reads at its own place, whoever calls it (FN-20).
    fn differs_by_its_place(&mut self, node: usize) -> bool {
        let scoped = self.checker.scoped;
        let nodes = node..scoped.ends[node];
        self.looked_at += nodes.len();
        scoped.roles[nodes].iter().any(|role| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => self.differing[defop],
            ref role => differs_by_its_place(role),
        })
    }
}
