//! Where a `Seq` arrives (COLL-69, COLL-70): the way of each value through the names, the forms and the calls
//! of a program, followed until what the functions give no longer changes. A `Seq` has the type of a list
//! (COLL-06), so the types do not show one. What is wrong over one is found at the call that passes it on.
//!
//! What a method gets or gives nobody follows, nor a function that a call of itself makes anew each time:
//! where a `Seq` could arrive on such a way, the model is not determined (box `fn-flow` of `50-fn`).

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use super::Checker;
use crate::collection::Operation;
use crate::library::Generic;
use crate::part::FAULT;
use crate::read::{Bracket, Item, Tree};
use crate::scope::{Given, Hole, Kinds, Role, Scoped};

/// The box of the model at what it does not follow.
pub(super) const FLOW: &str = "fn-flow";

/// The reason to stop where following the values takes more than the engine spends on it.
const FOLLOWED: &str = "a Seq that a function passes on";

/// How many expressions the engine follows, each on each of its ways, and how deep in one another: one takes
/// a few hundred bytes of the stack.
const MOST_FOLLOWED: usize = 2_000_000;
const DEEPEST_FOLLOWED: usize = 400;

/// How many calls the model follows, how many of them open, how many functions a value can be, how often
/// functions of one place lie in each other, and how many lists.
const MOST_CALLS: usize = 20_000;
const MOST_OPEN: usize = 40;
const MOST_FUNCTIONS: usize = 20;
const MOST_NESTED: usize = 5;
const MOST_LISTS: usize = 10;

/// What a value is, as far as a `Seq` goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Is(u8);

impl Is {
    /// Not known here.
    const UNSEEN: Is = Is(0);
    const NONE: Is = Is(1);
    const SEQ: Is = Is(2);
    /// Nobody follows it.
    const LOST: Is = Is(4);
    /// It comes out of what the engine has no form for: there it stops anyway.
    const UNHEARD: Is = Is(8);

    fn holds(self, of: Is) -> bool {
        self.0 & of.0 != 0
    }
}

/// The calls through which one comes to a place, by its number among [`Following::ways`]; the first is none.
type Way = usize;

/// A function that a value can be: its `fn` or `defop`, and the number of the names around it. None is one that
/// nobody follows.
type Function = Option<(usize, usize)>;

/// What the checker derives of a value.
#[derive(Clone, Debug, Default)]
struct Shape {
    is: Is,
    /// The functions of which it can be a parameter, where the function is read without a call.
    of_parameters: BTreeSet<usize>,
    /// What its elements are, where one of them can be a collection or a function.
    inside: Option<Arc<Shape>>,
    functions: BTreeSet<Function>,
    /// For each `Seq` that it can be, the first call that passes it on to where it is now.
    passed: BTreeSet<Option<Way>>,
}

/// Two are the same whichever calls pass them on.
impl PartialEq for Shape {
    fn eq(&self, other: &Shape) -> bool {
        self.is == other.is
            && self.of_parameters == other.of_parameters
            && self.functions == other.functions
            && self.inside == other.inside
    }
}

impl Eq for Shape {}

impl Hash for Shape {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.is, &self.of_parameters).hash(state);
        (&self.functions, &self.inside).hash(state);
    }
}

impl Shape {
    fn of(is: Is) -> Shape {
        Shape {
            is,
            ..Shape::default()
        }
    }

    /// A parameter of this function, where no call of it is followed; or what the definition gives that this node names, of
    /// which nobody knows it either.
    fn parameter(function: usize) -> Shape {
        Shape {
            of_parameters: BTreeSet::from([function]),
            ..Shape::default()
        }
    }

    fn list(inside: Shape) -> Shape {
        Shape {
            is: Is::NONE,
            inside: Some(Arc::new(inside)),
            ..Shape::default()
        }
    }

    fn function(function: Function) -> Shape {
        Shape {
            is: Is::NONE,
            functions: BTreeSet::from([function]),
            ..Shape::default()
        }
    }

    /// What a value is that is one of these.
    fn one_of<'s>(shapes: impl IntoIterator<Item = &'s Shape>) -> Shape {
        let mut one = Shape::default();
        let mut insides: Vec<&Shape> = Vec::new();
        for shape in shapes {
            one.is.0 |= shape.is.0;
            one.of_parameters.extend(&shape.of_parameters);
            one.functions.extend(&shape.functions);
            one.passed.extend(&shape.passed);
            insides.extend(shape.inside.as_deref());
        }
        if one.functions.len() > MOST_FUNCTIONS || one.functions.contains(&None) {
            one.functions = BTreeSet::from([None]);
        }
        // Lists lie in each other no deeper than `cut` leaves them.
        one.inside = (!insides.is_empty()).then(|| Arc::new(Shape::one_of(insides)));
        one
    }

    /// The same where each `Seq` in it that the call `before` passed on is passed on by `now`.
    fn handed(&self, before: Option<Way>, now: Option<Way>) -> Shape {
        let passed = self.passed.iter();
        Shape {
            is: self.is,
            of_parameters: self.of_parameters.clone(),
            inside: self
                .inside
                .as_ref()
                .map(|of| Arc::new(of.handed(before, now))),
            functions: self.functions.clone(),
            passed: passed
                .map(|&way| if way == before { now } else { way })
                .collect(),
        }
    }

    /// Whether it can bring a `Seq` to where nobody follows it: as itself, as an element or in a function.
    fn may_carry(&self) -> bool {
        self.is.holds(Is(Is::SEQ.0 | Is::LOST.0))
            || !self.functions.is_empty()
            || self.inside.as_ref().is_some_and(|of| of.may_carry())
    }

    /// The same as so many lists in each other: with an error of the types a list can lie in itself without
    /// end.
    fn cut(self, lists: usize) -> Shape {
        let Some(inside) = self.inside else {
            return self;
        };
        let inside = match lists > 1 {
            true => Arc::unwrap_or_clone(inside).cut(lists - 1),
            false => Shape::of(Is::LOST),
        };
        Shape {
            inside: Some(Arc::new(inside)),
            ..self
        }
    }

    /// What an element of this collection is.
    fn element(&self) -> Shape {
        match &self.inside {
            Some(inside) => (**inside).clone(),
            None => Shape {
                is: Is(self.is.0 & (Is::NONE.0 | Is::UNHEARD.0)),
                of_parameters: self.of_parameters.clone(),
                ..Shape::default()
            },
        }
    }

    /// Which calls pass on what is in it, list by list.
    fn passes(&self) -> Vec<BTreeSet<Option<Way>>> {
        let within = std::iter::successors(Some(self), |of| of.inside.as_deref());
        within.map(|of| of.passed.clone()).collect()
    }
}

/// What the names around a place are, by their bindings.
type Names = Arc<BTreeMap<usize, Shape>>;

/// The names around a function, with the calls that pass on what they are.
type Around = Vec<(usize, Shape, Vec<BTreeSet<Option<Way>>>)>;

/// A function with what its names are, and the way to its call.
type Called = ((usize, Names), Way);

/// An argument of a call: by its position, or by its word.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place<'a> {
    Position(usize),
    Word(&'a str),
}

pub(super) struct Following<'c, 'a> {
    tree: &'c Tree<'a>,
    scoped: &'c Scoped,
    /// Which `for-each` give no collection.
    units: HashSet<usize>,
    /// The bindings, by their expressions or the leaves that stand for them.
    bound: HashMap<usize, usize>,
    /// The ways: each the one before, and its last call.
    ways: Vec<(Way, usize)>,
    numbers: HashMap<(Way, usize), Way>,
    /// What arrives at each expression, on each way to it.
    at: HashMap<usize, BTreeMap<Way, Shape>>,
    /// What each function gives for these names, as far as it is known by now.
    gives: HashMap<Called, Shape>,
    /// The functions that call themselves, and hand on another one each time.
    endless: BTreeSet<usize>,
    around: Vec<Names>,
    numbered: HashMap<Around, usize>,
    depths: HashMap<(usize, usize), usize>,
    /// The calls that the walk is in.
    open: Vec<Called>,
    /// The defaults that the walk is in.
    open_defaults: Vec<usize>,
    calls: usize,
    /// Something was given to a function that nobody follows.
    is_gone: bool,
    /// The functions with a call from outside of them that is followed, those with one that does not fit, and those that are
    /// handed on to where nobody follows them: each of these can be called there with anything.
    called: BTreeSet<usize>,
    unfit: BTreeSet<usize>,
    away: BTreeSet<usize>,
    followed: usize,
    nested: usize,
    /// It takes too much to follow them all.
    is_large: bool,
    /// The model finds no end ([`Following::left_out`]).
    is_misread: bool,
    /// It follows also the name of a definition that is like a hole, as the model does
    /// ([`Scoped::followed_by_the_model`]).
    as_the_model: bool,
}

impl<'c, 'a> Following<'c, 'a> {
    fn new(tree: &'c Tree<'a>, scoped: &'c Scoped, units: HashSet<usize>) -> Following<'c, 'a> {
        let bound = scoped.bindings.iter().enumerate();
        Following {
            tree,
            scoped,
            units,
            bound: bound.map(|(k, of)| (of.expression, k)).collect(),
            ways: vec![(0, 0)],
            numbers: HashMap::new(),
            at: HashMap::new(),
            gives: HashMap::new(),
            endless: BTreeSet::new(),
            around: vec![Names::default()],
            numbered: HashMap::new(),
            depths: HashMap::new(),
            open: Vec::new(),
            open_defaults: Vec::new(),
            calls: 0,
            is_gone: false,
            called: BTreeSet::new(),
            unfit: BTreeSet::new(),
            away: BTreeSet::new(),
            followed: 0,
            nested: 0,
            is_large: false,
            is_misread: false,
            as_the_model: false,
        }
    }

    /// Follows every value, over and over until what the functions give no longer changes.
    fn through(&mut self) {
        loop {
            let before = (self.gives.clone(), self.endless.clone());
            self.at.clear();
            self.open.clear();
            self.is_gone = false;
            for of in [&mut self.called, &mut self.unfit, &mut self.away] {
                of.clear();
            }
            for &top in self.tree.tops() {
                self.follow(top, &Names::default(), 0);
            }
            let ends = self.is_large || self.is_misread;
            if ends || before == (self.gives.clone(), self.endless.clone()) {
                return;
            }
        }
    }

    /// What arrives at an expression with these names around it, on this way.
    fn follow(&mut self, node: usize, names: &Names, way: Way) -> Shape {
        self.followed += 1;
        self.is_large |= self.followed > MOST_FOLLOWED || self.nested > DEEPEST_FOLLOWED;
        if self.is_large || self.is_misread {
            return Shape::default();
        }
        self.nested += 1;
        let shape = self.shape(node, names, way).cut(MOST_LISTS);
        self.nested -= 1;
        let arrives = self.at.entry(node).or_default().entry(way);
        let arrives = arrives.or_default();
        *arrives = Shape::one_of([&*arrives, &shape]);
        arrives.clone()
    }

    fn each(&mut self, nodes: &[usize], names: &Names, way: Way) -> Vec<Shape> {
        nodes.iter().map(|&k| self.follow(k, names, way)).collect()
    }

    /// What the last of these expressions gives.
    fn last(&mut self, nodes: &[usize], names: &Names, way: Way) -> Shape {
        self.each(nodes, names, way).pop().unwrap_or_default()
    }

    fn shape(&mut self, node: usize, names: &Names, way: Way) -> Shape {
        let (tree, scoped) = (self.tree, self.scoped);
        let (bracket, children) = match &tree.nodes()[node].item {
            Item::Leaf(_) => return self.name(node, names),
            Item::Seq { bracket, children } => (*bracket, children),
        };
        let Some(items) = tree
            .call_of(node)
            .filter(|items| tree.leaf(items[0]).is_some())
        else {
            let items = self.each(children, names, way);
            // A call without a name is like a hole.
            return match bracket {
                Bracket::Round => Shape::of(Is::UNHEARD),
                _ => Shape::list(Shape::one_of(&items)),
            };
        };
        match &scoped.roles[node] {
            Role::Body { bound, body } => {
                let mut names = names.clone();
                for &expression in bound {
                    let of = self.follow(expression, &names, way);
                    self.bind(&mut names, expression, of);
                }
                self.last(body, &names, way)
            }
            Role::Fn { body, .. } => {
                self.each(body, names, way);
                self.function(node, names)
            }
            Role::Defop(defop) => {
                let of = &scoped.defops[*defop];
                for &default in of.defaults.iter().flatten() {
                    self.left_out(default, way);
                }
                self.each(&of.body, names, way);
                Shape::of(Is::NONE)
            }
            Role::ForEach { .. } => self.elements(node, names, way),
            Role::Match { value, branches }
            | Role::Fade {
                value, branches, ..
            } => {
                let whole = self.follow(*value, names, way);
                let mut given = Vec::new();
                for &branch in branches {
                    let Role::Branch {
                        pattern,
                        expression,
                        ..
                    } = scoped.roles[branch]
                    else {
                        continue;
                    };
                    let mut names = names.clone();
                    // A name as the whole pattern is the value itself (MATCH-02).
                    self.bind(&mut names, pattern, whole.clone());
                    given.push(self.follow(expression, &names, way));
                }
                Shape::one_of(&given)
            }
            // Each of its values is one of an enum, in which everything is stored (COLL-08).
            Role::States {
                start,
                events,
                groups,
            } => {
                let lines = scoped.lines_of(groups).flat_map(|(_, line)| {
                    let aim = (!line.goes_back).then_some(line.aim);
                    [aim, line.after, line.when]
                });
                let parts = [Some(*start), *events].into_iter().chain(lines);
                let parts: Vec<usize> = parts.flatten().collect();
                self.each(&parts, names, way);
                Shape::of(Is::NONE)
            }
            Role::Apply(_)
            | Role::Call { .. }
            | Role::Record { .. }
            | Role::Case { .. }
            | Role::Hole {
                of: Hole::Method, ..
            } => self.a_call(node, items, names, way),
            Role::Hole { .. } if self.of_a_hole(node).is_some() => {
                self.a_call(node, items, names, way)
            }
            // Of one that is not written as it must be the checker looks at some parts, and what it gives nobody heard of
            // (FIND-12).
            Role::Apart(parts) => {
                self.each(parts, names, way);
                Shape::of(Is::UNHEARD)
            }
            // An operator that is not chosen yet gives what nobody heard of (HOLE-03).
            Role::Hole { .. } if scoped.is_a_written_hole(tree, node) => {
                self.each(&items[1..], names, way);
                Shape::of(Is::UNHEARD)
            }
            // The name of a definition that is like a hole means no function.
            Role::Hole { .. } if scoped.is_of_a_definition(node) => {
                self.each(&items[1..], names, way);
                Shape::parameter(node)
            }
            role => {
                let given = self.each(&items[1..], names, way);
                self.of_a_form(node, role, &given, way)
            }
        }
    }

    /// The call of a function, a record or a case.
    fn a_call(&mut self, node: usize, items: &[usize], names: &Names, way: Way) -> Shape {
        let (tree, scoped) = (self.tree, self.scoped);
        let args = self.each(&items[1..], names, way);
        let Some((positional, options)) = tree.options_apart(&items[1..]) else {
            return Shape::default(); // DEFOP-34
        };
        let of = |k: usize| {
            args[items[1..]
                .iter()
                .position(|&of| of == k)
                .expect("an argument")]
            .clone()
        };
        let mut given: Vec<(Place<'a>, Shape)> = positional
            .iter()
            .enumerate()
            .map(|(at, &k)| (Place::Position(at), of(k)))
            .collect();
        for (word, value) in options {
            let word = tree.leaf(word).expect("a keyword");
            given.push((Place::Word(word), of(value)));
        }
        let called = match scoped.roles[node] {
            Role::Apply(used) => self.used(used, names),
            Role::Call { defop, .. } => self.operator(defop),
            Role::Hole { .. } => {
                let of = self.of_a_hole(node);
                of.unwrap_or_else(|| Shape::function(None))
            }
            _ => Shape::parameter(node),
        };
        self.call(&called, &given, (node, way), true)
    }

    /// The function that the name of a definition means which is like a hole, where it follows one: a `defop`, or a method,
    /// which nobody follows.
    fn of_a_hole(&self, node: usize) -> Option<Shape> {
        match *self.scoped.followed_by_the_model(node) {
            _ if !self.as_the_model => None,
            [] => None,
            [defop] if !self.scoped.defops[defop].free => Some(self.operator(defop)),
            _ => Some(Shape::function(None)),
        }
    }

    /// What a form or an operator of the language gives.
    fn of_a_form(&mut self, node: usize, role: &Role, given: &[Shape], way: Way) -> Shape {
        match (role, self.tree.head(node)) {
            _ if self.scoped.is_known_by_nobody(self.tree, node) => Shape::of(Is::UNHEARD),
            (Role::If { .. }, Some("if")) => Shape::one_of(&given[1..]),
            (Role::ResetWhen { .. } | Role::EveryWhen { .. }, _) => {
                given.last().cloned().unwrap_or_default()
            }
            (Role::Prev { delay: None, .. }, _) => Shape::of(Is::NONE), // COLL-08
            // What is in the payload is stored there; the other value goes on.
            (
                Role::Generic {
                    of: Generic::OrElse,
                    ..
                },
                _,
            ) => Shape::one_of([&Shape::of(Is::NONE), &given[1]]),
            (Role::Operation { of, .. }, _) => self.operation(*of, given, (node, way)),
            (
                Role::Miscalled {
                    gives: Given::Of(of),
                    ..
                },
                _,
            ) => self.operation(*of, given, (node, way)),
            (Role::List(_), _) => Shape::list(Shape::one_of(given)),
            (Role::Other, _) => Shape::of(Is::UNHEARD),
            // Another delegate gets elements of the collections beside it.
            _ => self.elements_given(given, (node, way)),
        }
    }

    /// What an operation over collections gives, and what its delegates get from it.
    fn operation(&mut self, of: Operation, given: &[Shape], at: (usize, Way)) -> Shape {
        let first = given
            .first()
            .cloned()
            .unwrap_or_else(|| Shape::of(Is::NONE));
        if matches!(of, Operation::Range | Operation::Bounded) {
            return Shape {
                is: Is::SEQ,
                inside: match of {
                    Operation::Bounded => Some(Arc::new(first.element())),
                    _ => first.inside,
                },
                passed: BTreeSet::from([None]),
                ..Shape::default()
            };
        }
        let delegates = of.delegates();
        if !delegates.is_empty() && delegates.iter().all(|&k| k < given.len()) {
            // What the delegate gets first is the start value, and then what it gives.
            let mut state = first;
            loop {
                let before = state;
                let args = [
                    (Place::Position(0), before.clone()),
                    (Place::Position(1), given[1].element()),
                ];
                let steps: Vec<Shape> = delegates
                    .iter()
                    .map(|&k| self.call(&given[k], &args, at, false))
                    .collect();
                state = Shape::one_of([&before, &steps[0]]);
                if before == state || self.is_large {
                    break;
                }
            }
            return match of {
                Operation::IterateAll => Shape::list(state),
                _ => state,
            };
        }
        let all = self.elements_given(given, at);
        match of {
            Operation::Filter => first,
            _ => all,
        }
    }

    fn elements_given(&mut self, given: &[Shape], at: (usize, Way)) -> Shape {
        let elements: Vec<Shape> = given.iter().map(Shape::element).collect();
        let inside = Shape::one_of(&elements);
        let args = |k| (Place::Position(k), inside.clone());
        let args: Vec<(Place<'a>, Shape)> = (0..given.len()).map(args).collect();
        for of in given {
            self.call(of, &args, at, false);
        }
        Shape::list(inside)
    }

    /// A `for-each`: each name is an element of its collection, and the kind is that of the first (COLL-09).
    fn elements(&mut self, node: usize, names: &Names, way: Way) -> Shape {
        let Role::ForEach {
            pairs, key, body, ..
        } = &self.scoped.roles[node]
        else {
            unreachable!("the node is a for-each")
        };
        let collections: Vec<usize> = pairs.iter().map(|&(_, k)| k).collect();
        let over = self.each(&collections, names, way);
        let mut names = names.clone();
        for (&(name, _), of) in pairs.iter().zip(&over) {
            self.bind(&mut names, name, of.element());
        }
        self.each(key.as_slice(), &names, way);
        let inside = self.last(body, &names, way);
        match self.units.contains(&node) {
            true => Shape::of(Is::NONE),
            false => Shape {
                is: over[0].is,
                of_parameters: over[0].of_parameters.clone(),
                inside: Some(Arc::new(inside)),
                functions: BTreeSet::new(),
                passed: over[0].passed.clone(),
            },
        }
    }

    /// The name that this expression, or the leaf that stands for it, is bound to.
    fn bind(&self, names: &mut Names, expression: usize, of: Shape) {
        if let Some(&binding) = self.bound.get(&expression) {
            Arc::make_mut(names).insert(binding, of);
        }
    }

    /// What a leaf is: a name, or something else that is no `Seq`. What stands in a field or in a payload is
    /// stored there (COLL-08).
    fn name(&self, node: usize, names: &Names) -> Shape {
        match self.scoped.roles[node] {
            Role::Name(used) if self.tree.name(node).is_some() => self.used(used, names),
            Role::Bare { defop, .. } => self.operator(defop),
            Role::Hole {
                of: Hole::Method, ..
            } => Shape::function(None),
            Role::BareBuilder => Shape::parameter(node),
            _ if self.scoped.is_a_written_hole(self.tree, node) => Shape::of(Is::UNHEARD),
            _ => {
                let of = self.of_a_hole(node);
                of.unwrap_or_else(|| Shape::of(Is::NONE))
            }
        }
    }

    fn used(&self, used: usize, names: &Names) -> Shape {
        let binding = self.scoped.uses[used].binding;
        if let Some(of) = names.get(&binding) {
            return of.clone();
        }
        let form = self.scoped.bindings[binding].form();
        let is_a_part = match self.scoped.roles[form] {
            Role::Branch { pattern, .. } => self.tree.leaf(pattern).is_none(),
            Role::Group { .. } | Role::Line(_) => true,
            _ => false,
        };
        match is_a_part {
            true => Shape::of(Is::NONE),
            false => Shape::parameter(form),
        }
    }

    /// The function that the name of an operator means: nobody follows a method, for which instance it is, only
    /// the types say.
    fn operator(&self, defop: usize) -> Shape {
        let of = &self.scoped.defops[defop];
        if of.method.is_some() {
            Shape::function(None)
        } else if of.is_typed {
            Shape::function(Some((of.node, 0)))
        } else {
            Shape::parameter(of.node)
        }
    }

    /// The `fn` at this node with the names around it. The same names have the same number, so that it takes one
    /// step to compare two functions, however many lie in the names around them.
    fn function(&mut self, node: usize, names: &Names) -> Shape {
        let key = names.iter().map(|(&k, of)| (k, of.clone(), of.passes()));
        let next = self.around.len();
        let number = *self.numbered.entry(key.collect()).or_insert(next);
        if number == next {
            self.around.push(names.clone());
        }
        if self.depth(node, number) < MOST_NESTED {
            return Shape::function(Some((node, number)));
        }
        // Who calls itself here hands on another function each time.
        let mut called = HashSet::new();
        let twice = self
            .open
            .iter()
            .map(|((of, _), _)| *of)
            .filter(|&of| !called.insert(of));
        self.endless.extend(twice);
        Shape::function(None)
    }

    /// How often functions from this node lie in each other among the names with this number.
    fn depth(&mut self, node: usize, number: usize) -> usize {
        if let Some(&depth) = self.depths.get(&(node, number)) {
            return depth;
        }
        self.nested += 1;
        self.is_large |= self.nested > DEEPEST_FOLLOWED;
        let names = self.around[number].clone();
        let mut depth = 0;
        for &(of, number) in names.values().flat_map(|of| &of.functions).flatten() {
            if !self.is_large {
                depth = depth.max(usize::from(of == node) + self.depth(node, number));
            }
        }
        self.nested -= 1;
        self.depths.insert((node, number), depth);
        depth
    }

    fn way(&mut self, before: Way, call: usize) -> Way {
        let next = self.ways.len();
        let way = *self.numbers.entry((before, call)).or_insert(next);
        if way == next {
            self.ways.push((before, call));
        }
        way
    }

    /// Where a function binds each of its arguments: the leaf of the parameter.
    fn places(&self, node: usize) -> Vec<(Place<'c>, usize)> {
        match &self.scoped.roles[node] {
            Role::Fn { params, .. } => {
                let params = params.iter().enumerate();
                params
                    .map(|(k, &param)| (Place::Position(k), param))
                    .collect()
            }
            Role::Defop(defop) => {
                let of = &self.scoped.defops[*defop];
                let params = of.params.iter().enumerate();
                let place = |k: usize| match k.checked_sub(of.positional()) {
                    None => Place::Position(k),
                    Some(k) => Place::Word(&of.named[k]),
                };
                params.map(|(k, &param)| (place(k), param)).collect()
            }
            _ => unreachable!("a function"),
        }
    }

    /// What a call of these functions gives. Where the program writes the call and the arguments do not fit the
    /// parameters, nothing arrives there (FIND-16).
    fn call(
        &mut self,
        called: &Shape,
        given: &[(Place<'_>, Shape)],
        (node, way): (usize, Way),
        is_written: bool,
    ) -> Shape {
        // What a parameter gives.
        let mut results = vec![Shape {
            of_parameters: called.of_parameters.clone(),
            ..Shape::default()
        }];
        let shapes = || given.iter().map(|(_, of)| of);
        for &function in &called.functions {
            self.calls += 1;
            let Some((of, around)) = function.filter(|_| self.calls <= MOST_CALLS) else {
                self.is_gone |= shapes().any(Shape::may_carry);
                self.hand_away(shapes());
                results.push(Shape::of(Is::LOST));
                continue;
            };
            let here = self.way(way, node);
            // A `fn` that stands in the call is called on the way to it.
            let is_inside = node <= of && of < self.scoped.ends[node];
            let inner = if is_inside { way } else { here };
            let places = self.places(of);
            let mut taken: BTreeMap<usize, Shape> = BTreeMap::new();
            if let Role::Defop(defop) = self.scoped.roles[of] {
                let of = &self.scoped.defops[defop];
                for (&param, default) in of.params.iter().zip(&of.defaults) {
                    if let Some(default) = *default {
                        let default = self.left_out(default, way);
                        taken.insert(param, default);
                    }
                }
            }
            let mut has_places = true;
            for (at, shape) in given {
                match places.iter().find(|(place, _)| place == at) {
                    Some(&(_, param)) => _ = taken.insert(param, shape.clone()),
                    None => has_places = false,
                }
            }
            if is_written && (taken.len() < places.len() || !has_places) {
                self.unfit.insert(of);
                continue;
            }
            // Else it calls itself.
            if !(of..self.scoped.ends[of]).contains(&node) {
                self.called.insert(of);
            }
            let mut names = self.around[around].clone();
            for (param, shape) in taken {
                self.bind(&mut names, param, shape.handed(None, Some(here)));
            }
            let key = (of, names);
            let same = self.open.iter().find(|(open, _)| *open == key);
            let is_again = self.open.iter().any(|((open, _), _)| *open == of);
            if let Some(same) = same {
                results.push(self.gives.get(same).cloned().unwrap_or_default());
            } else if is_again && self.endless.contains(&of) || self.open.len() >= MOST_OPEN {
                self.endless.insert(of); // Each call of itself hands on another function.
                self.hand_away(shapes());
                results.push(Shape::of(Is::LOST));
            } else {
                let call = (key, here);
                self.open.push(call.clone());
                let body = match &self.scoped.roles[of] {
                    Role::Fn { body, .. } => body,
                    Role::Defop(defop) => &self.scoped.defops[*defop].body,
                    _ => unreachable!("a function"),
                };
                let result = self.last(body, &call.0.1, inner);
                self.open.pop();
                let gives = self.gives.entry(call).or_default();
                *gives = Shape::one_of([&*gives, &result]);
                results.push(gives.handed(Some(here), None));
            }
        }
        Shape::one_of(&results)
    }

    /// What a default gives where a call leaves it out (DEFOP-33). The model follows it also where the call gives something else,
    /// and finds no end where it leads to a call of its own operator.
    fn left_out(&mut self, default: usize, way: Way) -> Shape {
        if self.open_defaults.contains(&default) {
            self.is_misread = true;
            return Shape::default();
        }
        self.open_defaults.push(default);
        let shape = self.follow(default, &Names::default(), way);
        self.open_defaults.pop();
        shape
    }

    /// These go to where nobody follows them, and with each function in them those among the names around it.
    fn hand_away<'s>(&mut self, given: impl Iterator<Item = &'s Shape>) {
        let functions = |of: &Shape| of.functions.iter().flatten().copied().collect::<Vec<_>>();
        let mut todo: Vec<(usize, usize)> = given.flat_map(functions).collect();
        while let Some((of, around)) = todo.pop() {
            if self.away.insert(of) {
                todo.extend(self.around[around].values().flat_map(functions));
            }
        }
    }

    /// Whether something can arrive at this expression that nobody follows.
    fn is_lost(&self, node: usize, of: &Shape) -> bool {
        let is_in = |of: &usize| *of <= node && node < self.scoped.ends[*of];
        of.is.holds(Is::LOST)
            || of.is == Is::UNSEEN && (self.is_gone || !of.of_parameters.is_disjoint(&self.away))
            || self.endless.iter().any(is_in)
    }

    /// What arrives at this expression, on each way to it. That a function is read without a call is no way once a call of it is
    /// followed, unless others can call it too where nobody follows. Where nothing else arrives, the functions call only each
    /// other, and it stands for the list they take; but not beside a call that does not fit (FIND-16).
    fn arriving(&self, node: usize) -> BTreeMap<Way, Shape> {
        let Some(ways) = self.at.get(&node) else {
            return BTreeMap::from([(0, Shape::default())]);
        };
        let is_told = |of: &usize| {
            (self.called.contains(of) || self.unfit.contains(of)) && !self.away.contains(of)
        };
        let mut from_a_call = ways.clone();
        from_a_call.retain(|_, of| {
            let is_a_parameter = !of.of_parameters.is_empty();
            of.of_parameters.retain(|function| !is_told(function));
            !is_a_parameter || of.is != Is::UNSEEN || !of.of_parameters.is_empty()
        });
        if from_a_call.is_empty() {
            from_a_call.clone_from(ways);
            from_a_call.retain(|_, of| of.of_parameters.is_disjoint(&self.unfit));
        }
        from_a_call
    }

    /// Whether something can arrive at this expression from a call that nobody follows.
    pub(super) fn may_get_what_nobody_follows(&self, node: usize) -> bool {
        self.arriving(node)
            .values()
            .any(|of| self.is_lost(node, of))
    }

    /// The ways on which a `Seq` arrives at this expression; none at all where the checker cannot say whether
    /// one does.
    fn bringing_a_seq(&self, node: usize) -> Option<Vec<(Way, &Shape)>> {
        let ways = self.at.get(&node).into_iter().flatten();
        let ways: Vec<(Way, &Shape)> = ways.map(|(&way, of)| (way, of)).collect();
        let is_a_seq = |(_, of): &(Way, &Shape)| of.is.holds(Is::SEQ);
        let arriving: Vec<(Way, &Shape)> = ways.iter().copied().filter(is_a_seq).collect();
        let is_unknown = arriving.is_empty() && ways.iter().any(|(_, of)| self.is_lost(node, of));
        (!is_unknown).then_some(arriving)
    }

    /// The calls that pass a `Seq` on to this expression, on whatever way; none of them where it arises there.
    /// None at all where the checker cannot say whether one arrives.
    pub(super) fn passed(&self, node: usize) -> Option<BTreeSet<Option<usize>>> {
        let passed = self
            .bringing_a_seq(node)?
            .into_iter()
            .flat_map(|(_, of)| &of.passed);
        Some(passed.map(|way| way.map(|way| self.ways[way].1)).collect())
    }

    /// The first call that `is_there` holds for on each way on which a `Seq` arrives at this expression; none at
    /// all where the checker cannot say whether one does.
    pub(super) fn entries(
        &self,
        node: usize,
        is_there: impl Fn(usize) -> bool,
    ) -> Option<BTreeSet<usize>> {
        let arriving = self.bringing_a_seq(node)?.into_iter();
        let first = |(way, _)| self.calls(way).into_iter().find(|&call| is_there(call));
        Some(arriving.filter_map(first).collect())
    }

    /// The calls of a way, from the outermost.
    fn calls(&self, way: Way) -> Vec<usize> {
        let of = std::iter::successors((way > 0).then_some(way), |&way| {
            Some(self.ways[way].0).filter(|&before| before > 0)
        });
        let mut calls: Vec<usize> = of.map(|way| self.ways[way].1).collect();
        calls.reverse();
        calls
    }

    /// The lines in which a list that need not be a `Seq` arrives at this expression in a GPU body (COLL-69): its own where it
    /// stands in the body, else that of the first call in a GPU body on each way to it; and whether that hangs on what nobody
    /// follows at one of these calls, while the others stand (FIND-02). None where it hangs on that in the body itself.
    /// `may_be_called`, a hole may call a function around this node: what arrives there may be a `Seq` (FIND-17).
    pub(super) fn unbounded(
        &self,
        node: usize,
        is_there: impl Fn(usize) -> bool,
        may_be_called: &dyn Fn(usize) -> bool,
    ) -> Option<(BTreeSet<u32>, bool)> {
        let line = |node: usize| self.tree.nodes()[node].line;
        let arriving = self.arriving(node).into_iter();
        let arriving = arriving.map(|(way, of)| (self.calls(way), of));
        let arriving: Vec<(Vec<usize>, Shape)> = arriving.collect();
        let outermost = |way: &[usize]| way.first().copied().unwrap_or(node);
        let is_a_seq = |(way, of): &(Vec<usize>, Shape)| {
            self.is_a_seq(node, of, || may_be_called(outermost(way)))
        };
        if is_there(node) {
            let is_loose = is_one_loose(arriving.iter().map(is_a_seq))?;
            return Some((is_loose.then(|| line(node)).into_iter().collect(), false));
        }
        let tops = self.tree.tops().iter().copied();
        let instances = tops.filter(|&top| self.tree.head(top) == Some("instance"));
        let instances: Vec<_> = instances.map(|top| top..self.scoped.ends[top]).collect();
        let (mut by_line, mut is_open) = (BTreeMap::new(), false);
        for one in &arriving {
            // Nobody follows what arrives in a method.
            if instances.iter().any(|of| of.contains(&outermost(&one.0))) {
                is_open = true;
            } else if let Some(&entry) = one.0.iter().find(|&&call| is_there(call)) {
                let there: &mut Vec<Option<bool>> = by_line.entry(line(entry)).or_default();
                there.push(is_a_seq(one));
            }
        }
        let mut found = BTreeSet::new();
        for (line, there) in by_line {
            match is_one_loose(there.into_iter()) {
                Some(true) => _ = found.insert(line),
                Some(false) => {}
                None => is_open = true,
            }
        }
        Some((found, is_open))
    }

    /// Whether what arrives on one way is a `Seq`, in each branch; none where nobody knows it. Where one branch brings a list
    /// that is none for sure, the others do not count, nor does a parameter that no call gives anything.
    fn is_a_seq(&self, node: usize, of: &Shape, may_be_called: impl Fn() -> bool) -> Option<bool> {
        if !of.is.holds(Is::NONE) {
            let is_a_parameter = !of.of_parameters.is_empty();
            let may_come = (is_a_parameter || of.is == Is::UNSEEN) && may_be_called();
            let of_parameters = || Shape {
                of_parameters: of.of_parameters.clone(),
                ..Shape::default()
            };
            let is_lost = match may_come || !is_a_parameter {
                true => self.is_lost(node, of),
                false => self.is_lost(node, &of_parameters()),
            };
            if is_lost || may_come {
                return (!is_lost).then_some(true);
            }
        }
        let is_only_a_seq = of.is == Is::SEQ && of.of_parameters.is_empty();
        Some(is_only_a_seq || of.is.holds(Is::UNHEARD))
    }
}

/// Whether one of these is no `Seq`. That counts, whatever nobody knows of the others (FIND-02); else none where one of them
/// is not known.
fn is_one_loose(are_seqs: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut is_known = true;
    for is_a_seq in are_seqs {
        match is_a_seq {
            Some(false) => return Some(true),
            Some(true) => {}
            None => is_known = false,
        }
    }
    is_known.then_some(false)
}

/// Whether something in the program makes a `Seq` (COLL-10, COLL-12). A `range` of which nobody can tell the
/// arguments from the options (DEFOP-34) does not.
pub(super) fn makes_a_seq(tree: &Tree, scoped: &Scoped) -> bool {
    let makes_one = |of: &Operation| matches!(of, Operation::Range | Operation::Bounded);
    let is_one = |(id, role): (usize, &Role)| match role {
        Role::Operation { of, .. } => makes_one(of),
        Role::Miscalled {
            gives: Given::Of(of),
            ..
        } => makes_one(of) && tree.options_apart(&tree.children(id)[1..]).is_some(),
        _ => false,
    };
    scoped.roles.iter().enumerate().any(is_one)
}

impl<'t, 'a> Checker<'t, 'a> {
    /// What arrives where, once every type is known: the checker follows it once, where something asks it.
    pub(super) fn followed<'f>(
        &mut self,
        following: &'f OnceCell<Following<'t, 'a>>,
    ) -> Option<&'f Following<'t, 'a>> {
        let of = following.get_or_init(|| {
            let mut following = Following::new(self.tree, self.scoped, self.each_of_units());
            following.through();
            following
        });
        if of.is_large {
            self.unstated.get_or_insert(FOLLOWED);
            return None;
        }
        if of.is_misread {
            self.unstated.get_or_insert(FAULT);
            return None;
        }
        Some(of)
    }

    /// E-SAMMLUNG-08 at an `append` to a `Seq` (COLL-65), E-SAMMLUNG-06 at a `:key` over one (COLL-13).
    pub(super) fn over_a_seq(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        let (tree, scoped) = (self.tree, self.scoped);
        if !makes_a_seq(tree, scoped) {
            return;
        }
        // The collection, the line where it stands, and the finding there.
        let mut places = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            match role {
                Role::ForEach {
                    pairs,
                    key: Some(_),
                    ..
                } => {
                    places.push((pairs[0].1, self.line(id), "E-SAMMLUNG-06"));
                }
                Role::Operation {
                    of: Operation::Append,
                    args,
                    ..
                } => {
                    let args = args.first();
                    places.extend(args.map(|&k| (k, self.line(k), "E-SAMMLUNG-08")));
                }
                Role::Miscalled {
                    gives: Given::Of(Operation::Append),
                    ..
                } => {
                    let args = tree.options_apart(&tree.children(id)[1..]);
                    let first = args.and_then(|(args, _)| args.first().copied());
                    places.extend(first.map(|k| (k, self.line(k), "E-SAMMLUNG-08")));
                }
                _ => {}
            }
        }
        places.retain(|&(k, ..)| matches!(self.kinds[k].only(), None | Some(Kinds::SEQ)));
        if places.is_empty() {
            return;
        }
        let Some(following) = self.followed(following) else {
            return;
        };
        // Each place has its own findings, also where two stand in one line.
        let found = |following: &Following<'_, '_>| {
            let mut found: Vec<(&'static str, u32)> = Vec::new();
            let mut is_open = false;
            for &(collection, line, code) in &places {
                let passed = following.passed(collection);
                is_open |= passed.is_none();
                let lines = passed.into_iter().flatten();
                let lines = lines.map(|call| call.map_or(line, |call| tree.nodes()[call].line));
                let lines: BTreeSet<u32> = lines.collect();
                found.extend(lines.into_iter().map(|line| (code, line)));
            }
            (found, is_open)
        };
        let (by_the_rules, is_open) = found(following);
        if scoped.is_one_followed_by_the_model() {
            let mut following = Following::new(tree, scoped, self.each_of_units());
            following.as_the_model = true;
            following.through();
            let (by_the_model, _) = found(&following);
            if following.is_large || by_the_model != by_the_rules {
                self.unstated.get_or_insert(FAULT);
            }
        }
        if is_open {
            self.leave_open(FLOW);
        }
        for (code, line) in by_the_rules {
            self.found_there(code, line);
        }
    }
}
