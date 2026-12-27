//! Rasters that are lifted together and of which only the run says whether they have the same size (RASTER-24). Where they
//! have not, nothing comes out ([`failing`](super::failing)).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Checker;
use crate::calls;
use crate::scope::Role;

/// How many expressions the comparison looks at before it takes sizes for different.
const MOST_LOOKED_AT: usize = 1 << 18;

/// The size of a raster, or a size, as the text shows it: two that are equal here are equal in every tick.
#[derive(Clone, PartialEq, Eq)]
enum Shown {
    /// A hole stands for it: it may come to be any (FIND-17).
    Open,
    /// This text of a leaf that stands for nothing else.
    Leaf(String),
    /// This name, with what it stands for.
    Name(String, Box<Shown>),
    /// What stands between brackets.
    Form(&'static str, Vec<Shown>),
    /// What this node gives, reached by these calls, and no other place.
    At(usize, Option<Rc<Way>>),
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
    /// Whether the text alone says it, so that it is the same in every tick, or may say it once the holes are filled.
    fn is_settled(&self) -> bool {
        match self {
            Shown::Open | Shown::Leaf(_) => true,
            Shown::Name(_, of) => of.is_settled(),
            Shown::Form(_, parts) => parts.iter().all(Shown::is_settled),
            Shown::Field(_, of) => of.is_fixed(),
            _ => false,
        }
    }

    /// The same where a record or a case only holds it.
    fn is_fixed(&self) -> bool {
        match self {
            Shown::Open | Shown::Leaf(_) | Shown::Made => true,
            Shown::Name(_, of) | Shown::Field(_, of) => of.is_fixed(),
            Shown::Form(_, parts) => parts.iter().all(Shown::is_fixed),
            _ => false,
        }
    }

    /// Of how many parts it consists.
    fn count(&self) -> usize {
        1 + match self {
            Shown::Name(_, of) | Shown::Field(_, of) => of.count(),
            Shown::Form(_, parts) => parts.iter().map(Shown::count).sum(),
            _ => 0,
        }
    }

    /// Whether the two are the same, or may be once the holes are filled (FIND-17).
    fn may_agree(&self, other: &Shown) -> bool {
        match (self, other) {
            (Shown::Open, _) | (_, Shown::Open) => true,
            (Shown::Name(a, of_a), Shown::Name(b, of_b))
            | (Shown::Field(a, of_a), Shown::Field(b, of_b)) => a == b && of_a.may_agree(of_b),
            (Shown::Form(a, of_a), Shown::Form(b, of_b)) => {
                let mut pairs = of_a.iter().zip(of_b);
                a == b && of_a.len() == of_b.len() && pairs.all(|(a, b)| a.may_agree(b))
            }
            (a, b) => a == b,
        }
    }
}

/// What several branches or methods show together: the size of all of them, if each may have the same one.
fn of_all(sizes: Vec<Shown>) -> Option<Shown> {
    if are_unlike(&sizes) {
        return None;
    }
    let known = sizes.into_iter().find(|size| *size != Shown::Open);
    Some(known.unwrap_or(Shown::Open))
}

/// Whether one of these sizes is another than one of the others, whatever comes into the holes in them (FIND-17).
fn are_unlike(sizes: &[Shown]) -> bool {
    let mut each = sizes.iter().enumerate();
    each.any(|(k, a)| sizes[k + 1..].iter().any(|b| !a.may_agree(b)))
}

/// The calls that lead to a place, from the inside out.
#[derive(PartialEq, Eq)]
struct Way {
    call: usize,
    outer: Option<Rc<Way>>,
}

/// What the calls on the way to a place give the parameters: the size of the argument for the binding of each, with
/// the count of its parts.
#[derive(Default)]
struct Given {
    args: HashMap<usize, (Rc<Shown>, usize)>,
    way: Option<Rc<Way>>,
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
    /// Where the name of a definition of the program is a value or the head of a call.
    defined: HashSet<usize>,
    /// For each node the innermost function around it.
    around: Vec<Option<usize>>,
    /// The functions in which a `fn` stands, which reads what they are given.
    holds_another: HashSet<usize>,
    /// For each `fn` its calls, where it goes nowhere else.
    calls: HashMap<usize, Vec<usize>>,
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
        let loose = |as_the_model: bool| {
            let mut sizes = Sizes::new(self, as_the_model);
            sizes.follow();
            let found = sites.iter().copied().filter(|&id| sizes.is_loose(id));
            let found: Vec<usize> = found.collect();
            (sizes.looked_at <= MOST_LOOKED_AT).then_some(found)
        };
        let both = loose(false).and_then(|by_the_rules| Some((by_the_rules, loose(true)?)));
        let Some((by_the_rules, by_the_model)) = both else {
            return Loose {
                is_large: true,
                ..Loose::default()
            };
        };
        Loose {
            by_the_rules,
            by_the_model,
            is_large: false,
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

impl<'c, 't, 'a> Sizes<'c, 't, 'a> {
    fn new(checker: &'c Checker<'t, 'a>, as_the_model: bool) -> Self {
        let (tree, scoped) = (checker.tree, checker.scoped);
        let bindings = scoped.bindings.iter().enumerate();
        let mut around: Vec<Option<usize>> = Vec::with_capacity(scoped.roles.len());
        for node in 0..scoped.roles.len() {
            // What is around a node comes before it.
            let up = tree.parent(node);
            around.push(up.and_then(|up| match scoped.roles[up] {
                Role::Fn { .. } | Role::Defop(_) => Some(up),
                _ => around[up],
            }));
        }
        let mut holds_another = HashSet::new();
        for function in scoped.all(|role| matches!(role, Role::Fn { .. })) {
            let mut outer = around[function];
            while let Some(of) = outer.filter(|&of| holds_another.insert(of)) {
                outer = around[of];
            }
        }
        Sizes {
            checker,
            as_the_model,
            bindings: bindings.map(|(k, binding)| (binding.name, k)).collect(),
            used: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            defined: scoped.defined.iter().copied().collect(),
            around,
            holds_another,
            calls: HashMap::new(),
            differing: scoped.reaching(|_, role| differs_by_its_place(role)),
            looked_at: 0,
        }
    }

    /// Finds the calls of each `fn`.
    fn follow(&mut self) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let mut program = calls::Program::new(tree, scoped, self.checker.meant.clone());
        for function in scoped.all(|role| matches!(role, Role::Fn { .. })) {
            let (calls, others) = program.goes_to(function, &mut Vec::new());
            let known = self.checker.meant.calls_of(function);
            // One that goes to a call that does not say what it gives has none.
            if others.is_empty() && calls.iter().all(|call| known.contains(call)) {
                self.calls.insert(function, known.to_vec());
            }
        }
    }

    /// The calls of this function, where the text shows all of them.
    fn calls_of(&self, function: usize) -> Vec<usize> {
        match self.checker.scoped.roles[function] {
            Role::Fn { .. } => self.calls.get(&function).cloned().unwrap_or_default(),
            _ => self.checker.meant.calls_of(function).to_vec(),
        }
    }

    /// Whether the text shows, on one of the ways of calls to this place, two sizes that are not the same.
    fn is_loose(&mut self, id: usize) -> bool {
        let rasters = self.checker.lifted_there(id);
        let ways = self.ways_to(id, &mut Vec::new());
        ways.iter().any(|given| {
            let sizes = rasters.iter();
            let sizes = sizes.map(|&raster| self.shown(raster, given, &mut Vec::new()));
            let sizes: Vec<Shown> = sizes.collect();
            are_unlike(&sizes) || self.looked_at > MOST_LOOKED_AT
        })
    }

    /// What is given at this place, once for each way of calls that leads to it.
    fn ways_to(&mut self, id: usize, seen: &mut Vec<usize>) -> Vec<Rc<Given>> {
        self.looked_at += 1;
        let mut around = self.around[id];
        while let Some(function) = around.filter(|function| seen.contains(function)) {
            around = self.around[function];
        }
        let Some(function) = around.filter(|_| self.looked_at <= MOST_LOOKED_AT) else {
            return vec![Rc::default()];
        };
        let mut ways = Vec::new();
        seen.push(function);
        for call in self.calls_of(function) {
            for outer in self.ways_to(call, seen) {
                if self.looked_at > MOST_LOOKED_AT {
                    break;
                }
                ways.push(self.given_by(call, function, &outer, &mut Vec::new()));
            }
        }
        seen.pop();
        match ways.is_empty() {
            true => self.ways_to(function, seen),
            false => ways,
        }
    }

    /// What this call gives the parameters of the function that it runs, beside what is given where it stands.
    fn given_by(
        &mut self,
        call: usize,
        function: usize,
        outer: &Rc<Given>,
        seen: &mut Vec<usize>,
    ) -> Rc<Given> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let is_read_inside = |binding: usize| {
            self.holds_another
                .contains(&scoped.bindings[binding].form())
        };
        let args = outer.args.iter().filter(|&(&of, _)| is_read_inside(of));
        let mut args: HashMap<_, _> = args.map(|(&of, size)| (of, size.clone())).collect();
        for &arg in &tree.children(call)[1..] {
            let given = self.checker.meant.given_to(tree, scoped, call, arg);
            let given = given.into_iter().filter(|&(of, _)| of == function);
            for (_, number) in given {
                let param = scoped.params_of(function).get(number);
                if let Some(&binding) = param.and_then(|param| self.bindings.get(param)) {
                    let size = self.shown(arg, outer, seen);
                    let count = size.count();
                    args.insert(binding, (Rc::new(size), count));
                }
            }
        }
        let outer = outer.way.clone();
        let way = Some(Rc::new(Way { call, outer }));
        Rc::new(Given { args, way })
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
        let way = given.way.clone().filter(|_| !self.as_the_model);
        Shown::At(node, way)
    }

    fn shown_by(&mut self, node: usize, given: &Rc<Given>, seen: &mut Vec<usize>) -> Shown {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        if tree.is_blank(node) {
            return Shown::Open;
        }
        if let Some(&binding) = self.used.get(&node) {
            let is_a_path = !tree.fields(node).is_empty();
            if is_a_path && self.as_the_model {
                return Shown::Leaf(tree.text(node));
            }
            let of = &scoped.bindings[binding];
            let value = match given.args.get(&binding) {
                // It stands at each use as a whole, and those may be many (MOST_LOOKED_AT).
                Some((size, count)) => {
                    self.looked_at += count;
                    if self.looked_at > MOST_LOOKED_AT {
                        return self.only_there(node, given);
                    }
                    Shown::clone(size)
                }
                None if scoped.roles[of.form()].is_let() => self.shown(of.expression, given, seen),
                None => Shown::Bound(binding),
            };
            return match (is_a_path, &value) {
                (true, Shown::Open) | (false, _) => value,
                (true, _) => Shown::Field(tree.text(node), Box::new(value)),
            };
        }
        if tree.name(node).is_some() {
            return Shown::Named(tree.text(node));
        }
        let args = tree.children(node).get(1..).unwrap_or_default();
        let one_of = |branches: Vec<usize>, sizes: &mut Self, seen: &mut Vec<usize>| {
            let each = branches.iter().map(|&k| sizes.shown(k, given, seen));
            of_all(each.collect()).unwrap_or_else(|| sizes.only_there(node, given))
        };
        match (&scoped.roles[node], scoped.form_at(tree, node), args) {
            (_, Some("let" | "do"), &[.., last]) => return self.shown(last, given, seen),
            (_, Some("if"), &[_, ref branches @ ..]) => {
                return one_of(branches.to_vec(), self, seen);
            }
            (Role::Match { branches, .. }, ..) => {
                let expressions = branches.iter().filter_map(|&k| match scoped.roles[k] {
                    Role::Branch { expression, .. } => Some(expression),
                    _ => None,
                });
                return one_of(expressions.collect(), self, seen);
            }
            (_, Some("size-of" | "generate" | "fill"), &[of, ..]) => {
                return self.shown(of, given, seen);
            }
            (Role::Prev { .. }, _, &[_, start, ..]) => {
                let shown = self.shown(start, given, seen);
                return match shown.is_settled() {
                    true => shown,
                    false => self.only_there(node, given),
                };
            }
            _ => {}
        }
        let runs = self.checker.meant.by(node).to_vec();
        if !runs.is_empty() {
            let sizes = runs.into_iter().filter_map(|function| {
                // What it gets stands outside of the call.
                let of_the_call = seen.pop();
                let given = self.given_by(node, function, given, seen);
                seen.extend(of_the_call);
                Some(self.shown(*tree.children(function).last()?, &given, seen))
            });
            return of_all(sizes.collect()).unwrap_or_else(|| self.only_there(node, given));
        }
        // How large it is the text says, and it does not change (DEVICE-35).
        if !self.as_the_model && scoped.picture_read(tree, node).is_some() {
            return Shown::Leaf(tree.text(node));
        }
        let rasters = self.checker.lifted_there(node);
        match rasters.first() {
            Some(&first) if self.checker.lifts.contains(&node) => self.shown(first, given, seen),
            _ if tree
                .children(node)
                .first()
                .is_some_and(|&of| tree.is_blank(of)) =>
            {
                Shown::Open
            }
            _ if !self.as_the_model && self.differs_by_its_place(node) => {
                self.only_there(node, given)
            }
            _ => self.written(node, given, seen),
        }
    }

    /// The text of a size, with what the names in it stand for.
    fn written(&mut self, node: usize, given: &Rc<Given>, seen: &mut Vec<usize>) -> Shown {
        self.looked_at += 1;
        if self.looked_at > MOST_LOOKED_AT {
            return self.only_there(node, given);
        }
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let role = &scoped.roles[node];
        let is_of_the_program = self.defined.contains(&node);
        // Of a definition that is written wrong the text names it all the same.
        let is_like_a_hole = is_of_the_program && matches!(role, Role::Hole { .. });
        // What no text says of it: the model looks at the names that the program defines.
        let beside = match self.as_the_model {
            true => is_of_the_program.then_some(Shown::Unsaid),
            false if is_unsaid(role) => Some(Shown::Unsaid),
            false => (is_like_a_hole || builds_a_value(role)).then_some(Shown::Made),
        };
        let Some(bracket) = tree.bracket(node) else {
            let is_a_path = !tree.fields(node).is_empty();
            // The text says already where a path leads.
            if self.used.contains_key(&node) && !(self.as_the_model && is_a_path) {
                let of = self.shown(node, given, seen);
                return Shown::Name(tree.text(node), Box::new(of));
            }
            return match beside {
                _ if tree.is_blank(node) => Shown::Open,
                Some(of) => Shown::Name(tree.text(node), Box::new(of)),
                None => Shown::Leaf(tree.text(node)),
            };
        };
        let parts = tree.children(node);
        let is_open = parts.first().is_some_and(|&of| tree.is_blank(of));
        if is_open && !self.as_the_model && bracket == "(" {
            return Shown::Open;
        }
        let shown = parts.iter().map(|&part| self.written(part, given, seen));
        let mut shown: Vec<Shown> = shown.collect();
        shown.extend(beside);
        Shown::Form(bracket, shown)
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
