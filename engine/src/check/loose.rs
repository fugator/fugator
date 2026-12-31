//! Rasters that are lifted together and of which only the run says whether they have the same size (RASTER-24). Where they
//! have not, nothing comes out ([`failing`](super::failing)).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use super::Checker;
use crate::calls;
use crate::device::{self, Before};
use crate::leaf::{self, Kind};
use crate::module;
use crate::port::Owner;
use crate::read::Tree;
use crate::scope::Role;

/// How many expressions the comparison looks at before it is too large.
const MOST_LOOKED_AT: usize = 1 << 16;

/// How deep names, arguments and calls may lie one behind the other: each takes room on the stack.
const MOST_DEEP: usize = 1000;

/// The forms and the names of the island that read what no name of the program holds, so that it may be another value in
/// the next tick (INCR-09). `count` reads only how many pictures a folder has.
const READING: [&str; 21] = [
    "port",
    "control",
    "stored",
    "fired?",
    "ok?",
    "ready?",
    "age",
    "position",
    "texture",
    "audio",
    "file",
    "duration",
    "ended?",
    "count",
    "entered?",
    "random",
    "random2",
    "random3",
    "new-id",
    "track",
    "state-time",
];
const READ_NAMES: [&str; 4] = ["now", "wall-clock", "tick-dt", "tick-rate"];

/// The size of a raster, or what stands somewhere, as the text shows it: two that are equal here are equal in every tick.
#[derive(Clone)]
enum Shown {
    /// A hole stands for it: it may come to be any (FIND-17).
    Open,
    Made(First, Rc<[Shown]>),
    /// Each of these may be it: what an `if` or a `match` gives is the same in two branches only once a hole in them is
    /// filled so.
    Either(Rc<[Shown]>),
    /// What a parameter of an operator gets that only a call in a hole will show, asked for these fields and for the value
    /// itself or its size: any, but none with this one in it, and none of what the operator itself keeps (FIND-17).
    Given(usize, Rc<(Vec<String>, bool)>),
}

/// What tells it from another with the same parts.
#[derive(Clone, PartialEq, Eq)]
enum First {
    /// This text, which gives the same everywhere and in every tick.
    Text(String),
    /// This text, which gives the same everywhere in one tick.
    Reading(String),
    /// What this node gives, reached by these calls from the inside out, and no other place.
    At(Vec<usize>),
    /// The cell of this name, whose form was reached so, or that of a field of it where only a hole will say which name.
    Cell(Vec<usize>, Option<String>),
    /// Each of these may be it: a `prev` looks back at a hole, for which each name around it may stand (FIND-17).
    AnyOf(Rc<[First]>),
    /// What this binding has.
    Bound(usize),
    /// What the program defines by this name: a record, a case or a method.
    Defined(String),
    /// This node, which gives what it is made of.
    Again(usize),
}

impl Shown {
    fn text(text: &str) -> Shown {
        Shown::Made(First::Text(text.into()), Rc::new([]))
    }

    /// What it may be.
    fn may_be(&self) -> &[Shown] {
        match self {
            Shown::Either(each) => each,
            _ => std::slice::from_ref(self),
        }
    }
}

impl First {
    /// What it may be.
    fn may_be(&self) -> &[First] {
        match self {
            First::AnyOf(each) => each,
            _ => std::slice::from_ref(self),
        }
    }

    /// What it and the other one say where they are the same, or may be once the holes are filled.
    fn and(&self, other: &First) -> Option<First> {
        match (self, other) {
            (First::AnyOf(_), _) | (_, First::AnyOf(_)) => {
                let each = self.may_be().iter();
                let both = each.flat_map(|of| other.may_be().iter().filter_map(|it| of.and(it)));
                let both: Rc<[First]> = both.collect();
                (!both.is_empty()).then_some(First::AnyOf(both))
            }
            // Which field of the name it is only the hole says.
            (First::Cell(place, name), First::Cell(at, None)) if place == at => {
                Some(First::Cell(at.clone(), name.clone()))
            }
            (First::Cell(place, None), First::Cell(at, _)) if place == at => Some(other.clone()),
            _ => (self == other).then(|| self.clone()),
        }
    }

    /// Whether it is something that lies in these nodes, such as a state there.
    fn is_made_in(&self, inside: &Range<usize>) -> bool {
        match self {
            First::At(places) | First::Cell(places, _) => {
                places.iter().any(|place| inside.contains(place))
            }
            First::Again(node) => inside.contains(node),
            _ => false,
        }
    }
}

/// What was shown of an expression, asked for the field behind these names and for the value itself or its size.
type Known<'a> = RefCell<HashMap<(usize, Vec<&'a str>, bool), Shown>>;

/// What a call gives a parameter: an argument, with what is given where the call stands, and what this shows by the fields
/// that are asked of it and by whether it is the value itself.
struct Arg<'a> {
    node: usize,
    given: Rc<Given<'a>>,
    seen: Vec<usize>,
    known: RefCell<HashMap<(Vec<&'a str>, bool), Shown>>,
}

/// What is given at a place: what the last call on the way there gives the parameters, by their bindings; the operator that
/// it runs, with the places of the calls that lead to it; or the operator that only a hole may call; what is given where
/// that call stands; and what the names that a `let` binds stand for there.
#[derive(Default)]
struct Given<'a> {
    args: Vec<(usize, Rc<Arg<'a>>)>,
    places: Option<(usize, Rc<[usize]>)>,
    by_a_hole: Option<usize>,
    outer: Option<Rc<Given<'a>>>,
    known: Known<'a>,
}

impl<'a> Given<'a> {
    /// This and what is given where the calls on the way stand, from the inside out.
    fn all(&self) -> impl Iterator<Item = &Given<'a>> {
        std::iter::successors(Some(self), |given| given.outer.as_deref())
    }

    fn arg(&self, binding: usize) -> Option<&Rc<Arg<'a>>> {
        let mut args = self.all().flat_map(|given| given.args.iter().rev());
        args.find(|(of, _)| *of == binding).map(|(_, arg)| arg)
    }

    /// Whether only a call in a hole will give something to the parameters of this operator here.
    fn is_by_a_hole(&self, operator: usize) -> bool {
        self.all().any(|given| given.by_a_hole == Some(operator))
    }

    fn places_of(&self, operator: usize) -> &[usize] {
        let mut places = self.all().filter_map(|given| given.places.as_ref());
        let places = places.find(|(of, _)| *of == operator);
        places.map_or(&[], |(_, places)| places)
    }
}

/// What is asked of a place: the size of the raster there, or of the field behind these names; or the value itself.
#[derive(Clone, Copy)]
struct Asked<'f, 'a> {
    fields: &'f [&'a str],
    whole: bool,
}

const THE_VALUE: Asked<'static, 'static> = Asked {
    fields: &[],
    whole: true,
};

struct Sizes<'c, 't, 'a> {
    checker: &'c Checker<'t, 'a>,
    /// The binding of each leaf that binds a name.
    bindings: HashMap<usize, usize>,
    /// The binding of each leaf that is a use of one.
    used: HashMap<usize, usize>,
    /// For each node the innermost function around it.
    around: Vec<Option<usize>>,
    /// For each `fn` its calls, where it goes nowhere else.
    calls: HashMap<usize, Vec<usize>>,
    /// Whether a node need not give what the same text gives elsewhere, as state arises there, or it reads the contexts
    /// around it (ENTER-02) or the place of its call (RAND-02); and whether it reads what may be another value in the next
    /// tick. Of both also the calls that run one.
    is_its_own: Vec<bool>,
    is_reading: Vec<bool>,
    /// The names of the islands: one of them may send another size, a device or a texture keeps its own.
    islands: Vec<&'a str>,
    /// The names of the records, the cases and the methods that the program defines.
    defined: HashSet<&'a str>,
    /// The operators and the methods to which a name leads.
    named: HashSet<usize>,
    looked_at: usize,
    /// Of how many expressions one inside the other the size is asked just now.
    deep: usize,
}

/// The calls over rasters whose sizes the text does not show to be equal.
#[derive(Default)]
pub(super) struct Loose {
    pub(super) calls: Vec<usize>,
    /// There is too much to look at to say it of all of them.
    pub(super) is_large: bool,
}

/// The names that the definitions of types and of interfaces give. A `defrecord` gives its name wherever it stands, also
/// where it is not written as it must be (FIND-11), but in no pattern (MATCH-01); the others give the names in them, on the
/// top level alone and where they are written as they must be.
fn defined<'a>(tree: &Tree<'a>) -> HashSet<&'a str> {
    let none = module::no_definitions_in(tree, 0..tree.size());
    let mut names = HashSet::new();
    for node in 0..tree.nodes().len() {
        let children = tree.children(node);
        let named: Vec<usize> = match (tree.head(node), tree.parent(node)) {
            (Some("defrecord"), _) if !none.contains(&node) => {
                children.get(1).copied().into_iter().collect()
            }
            (Some("defenum"), None) => {
                let parts = tree.enum_parts(children).map(|of| of.parts);
                parts.into_iter().flatten().map(|(case, _)| case).collect()
            }
            (Some("definterface"), None) => {
                let parts = tree.interface_parts(node, &children[1..]);
                let methods = parts.filter(|of| of.parameter.is_some());
                let methods = methods.into_iter().flat_map(|of| of.methods);
                methods.map(|method| method.name).collect()
            }
            _ => continue,
        };
        names.extend(named.into_iter().filter_map(|name| tree.leaf(name)));
    }
    names
}

/// The text of a leaf that is no name. Two numbers are the same where their values are: `02` is `2`.
fn text_of(leaf: &str) -> String {
    let number = match leaf::kind(leaf) {
        Kind::Number if leaf.contains('.') => leaf.parse().ok().map(|of: f64| format!("{of:?}")),
        Kind::Number => leaf.parse().ok().map(|of: i128| of.to_string()),
        _ => None,
    };
    number.unwrap_or_else(|| leaf.to_string())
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
        let mut sizes = Sizes::new(self);
        sizes.follow();
        sites.retain(|&id| sizes.is_loose(id));
        Loose {
            is_large: sizes.is_large(),
            calls: sites,
        }
    }
}

impl<'c, 't, 'a> Sizes<'c, 't, 'a> {
    fn new(checker: &'c Checker<'t, 'a>) -> Self {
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
        let islands = tree.tops().iter();
        let islands = islands.filter(|&&top| tree.head(top) == Some("defisland"));
        let islands = islands.filter_map(|&top| tree.leaf(*tree.children(top).get(1)?));
        let names = (0..scoped.roles.len()).filter(|&node| {
            let is_a_name = matches!(scoped.roles[node], Role::Call { .. } | Role::Bare { .. });
            is_a_name || scoped.mixes(tree, node)
        });
        let named = names.flat_map(|node| checker.ways.leads(scoped, node));
        let mut sizes = Sizes {
            checker,
            bindings: bindings.map(|(k, binding)| (binding.name, k)).collect(),
            used: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            around,
            calls: HashMap::new(),
            is_its_own: Vec::new(),
            is_reading: Vec::new(),
            islands: islands.collect(),
            defined: defined(tree),
            named: named.collect(),
            looked_at: 0,
            deep: 0,
        };
        let nodes = 0..scoped.roles.len();
        sizes.is_its_own = sizes.reaching(nodes.clone().filter(|&node| sizes.has_its_own(node)));
        sizes.is_reading = sizes.reaching(nodes.filter(|&node| sizes.reads(node)));
        sizes
    }

    fn has_its_own(&self, node: usize) -> bool {
        let role = &self.checker.scoped.roles[node];
        role.is_state(self.checker.tree)
            || matches!(role, Role::Make(maker) if maker.reads_its_place())
    }

    fn reads(&self, node: usize) -> bool {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let is_free = |leaf: &usize| !self.used.contains_key(leaf);
        if let Some(text) = tree.leaf(node) {
            let name = text.split('.').next().unwrap_or_default();
            // Nobody reads what stands under a form that nobody knows, or in one that is written wrong and binds names
            // (FIND-10).
            let is_read = !matches!(scoped.roles[node], Role::Other);
            return READ_NAMES.contains(&name) && is_free(&node) && is_read;
        }
        match scoped.form_at(tree, node) {
            Some("count") => {
                let last = tree.children(node).last();
                last.is_some_and(|last| tree.name(*last).is_some() && is_free(last))
            }
            head => head.is_some_and(|head| READING.contains(&head)),
        }
    }

    /// These nodes, and each call and each bare name of an operator with one of them in its body; that of a `fn` stands
    /// in the text its name stands for.
    fn reaching(&self, nodes: impl Iterator<Item = usize>) -> Vec<bool> {
        let scoped = self.checker.scoped;
        let mut names: HashMap<usize, Vec<usize>> = HashMap::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            if let Role::Bare { defop, .. } = role {
                let function = scoped.defops[*defop].node;
                names.entry(function).or_default().push(node);
            }
        }
        let mut found = vec![false; scoped.roles.len()];
        let mut todo: Vec<usize> = nodes.collect();
        while let Some(node) = todo.pop() {
            if std::mem::replace(&mut found[node], true) {
                continue;
            }
            let mut function = self.around[node];
            while let Some(form) = function {
                if matches!(scoped.roles[form], Role::Defop(_)) {
                    todo.extend(self.checker.meant.calls_of(form));
                    // A second place in it leads nowhere new.
                    todo.extend(names.remove(&form).into_iter().flatten());
                }
                function = self.around[form];
            }
        }
        found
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

    fn is_large(&self) -> bool {
        self.looked_at > MOST_LOOKED_AT
    }

    /// The calls of this function, where the text shows all of them.
    fn calls_of(&self, function: usize) -> Vec<usize> {
        match self.checker.scoped.roles[function] {
            Role::Fn { .. } => self.calls.get(&function).cloned().unwrap_or_default(),
            _ => self.checker.meant.calls_of(function).to_vec(),
        }
    }

    /// Where something lies too deep, it is too large as well.
    fn count(&mut self, deep: usize) {
        self.looked_at += match deep > MOST_DEEP {
            true => MOST_LOOKED_AT + 1,
            false => 1,
        };
    }

    /// Whether the text shows, on one of the ways of calls to this place, two sizes that are not the same.
    fn is_loose(&mut self, id: usize) -> bool {
        let rasters = self.checker.lifted_there(id);
        let size = Asked {
            fields: &[],
            whole: false,
        };
        let ways = self.ways_to(id, &mut Vec::new());
        ways.iter().any(|given| {
            let sizes = rasters.iter();
            let sizes = sizes.map(|&raster| self.shown(raster, given, &mut Vec::new(), size));
            let sizes: Vec<Shown> = sizes.collect();
            self.are_unlike(&sizes) || self.is_large()
        })
    }

    /// What is given at this place, once for each way of calls that leads to it.
    fn ways_to(&mut self, id: usize, seen: &mut Vec<usize>) -> Vec<Rc<Given<'a>>> {
        self.count(seen.len());
        let mut around = self.around[id];
        while let Some(function) = around.filter(|function| seen.contains(function)) {
            around = self.around[function];
        }
        let Some(function) = around.filter(|_| !self.is_large()) else {
            return vec![Rc::default()];
        };
        // Of what an operator gets that no name leads to yet, but a hole may, the text says nothing.
        let is_an_operator = matches!(self.checker.scoped.roles[function], Role::Defop(_));
        if is_an_operator
            && !self.named.contains(&function)
            && self.is_called_by_holes(function, seen)
        {
            let outer = self.ways_to(function, seen).into_iter();
            let ways = outer.map(|outer| {
                Rc::new(Given {
                    by_a_hole: Some(function),
                    outer: Some(outer),
                    ..Given::default()
                })
            });
            return ways.collect();
        }
        let mut ways = Vec::new();
        seen.push(function);
        for call in self.calls_of(function) {
            for outer in self.ways_to(call, seen) {
                self.count(seen.len());
                if self.is_large() {
                    // Nobody asks for them any more.
                    break;
                }
                ways.push(self.given_by(call, function, &outer, &[]));
            }
        }
        seen.pop();
        match ways.is_empty() {
            true => self.ways_to(function, seen),
            false => ways,
        }
    }

    /// Whether only a hole may call this operator, also through these functions (FIND-17).
    fn is_called_by_holes(&self, function: usize, through: &[usize]) -> bool {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        self.checker
            .meant
            .is_called_by_holes(tree, scoped, function, through)
    }

    /// Whether a hole leaves open which instance the call of a method takes (HOLE-03).
    fn is_left_open(&self, call: usize) -> bool {
        let named = self.checker.named_by(call);
        named.is_some_and(|name| self.checker.ways.is_left_open(name))
    }

    /// The functions that this call may run, in groups of which one runs in any case.
    fn groups_run(&self, call: usize) -> Vec<Vec<usize>> {
        let checker = self.checker;
        match checker.named_by(call).filter(|_| self.is_left_open(call)) {
            Some(name) => {
                let groups = checker.ways.alternatives(checker.scoped, name).into_iter();
                groups
                    .map(|group| group.into_iter().flatten().collect())
                    .collect()
            }
            None => checker
                .meant
                .by(call)
                .iter()
                .map(|&form| vec![form])
                .collect(),
        }
    }

    /// What this call gives the parameters of the function that it runs, beside what is given where it stands.
    fn given_by(
        &self,
        call: usize,
        function: usize,
        outer: &Rc<Given<'a>>,
        seen: &[usize],
    ) -> Rc<Given<'a>> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let mut args = Vec::new();
        // What a `fn` reads it reads at its own place, whoever calls it (FN-20).
        let is_an_operator = matches!(scoped.roles[function], Role::Defop(_));
        let places = is_an_operator.then(|| (function, self.place_in(call, outer).into()));
        let runs_it = self.checker.meant.by(call).contains(&function);
        for (k, &node) in tree.children(call)[1..].iter().enumerate() {
            let given = self.checker.meant.given_to(tree, scoped, call, node);
            let given = given.into_iter().filter(|&(of, _)| of == function);
            // To one of the methods between which a hole leaves the choice goes what stands at its place.
            let left = if runs_it {
                None
            } else {
                scoped.number_in_method(tree, function, k)
            };
            for number in given.map(|(_, number)| number).chain(left) {
                let param = scoped.params_of(function).get(number);
                if let Some(&binding) = param.and_then(|param| self.bindings.get(param)) {
                    let arg = Arg {
                        node,
                        given: outer.clone(),
                        seen: seen.to_vec(),
                        known: RefCell::default(),
                    };
                    args.push((binding, Rc::new(arg)));
                }
            }
        }
        Rc::new(Given {
            args,
            places,
            by_a_hole: None,
            outer: Some(outer.clone()),
            known: RefCell::default(),
        })
    }

    /// This place, with those of the calls of operators that lead to it: one place in an operator gives two values at two
    /// calls.
    fn place_in(&self, node: usize, given: &Given<'a>) -> Vec<usize> {
        let mut place = vec![node];
        let mut function = Some(node);
        while let Some(form) = function {
            place.extend(given.places_of(form));
            function = self.around[form];
        }
        place
    }

    fn shown(
        &mut self,
        node: usize,
        given: &Rc<Given<'a>>,
        seen: &mut Vec<usize>,
        asked: Asked<'_, 'a>,
    ) -> Shown {
        self.count(self.deep);
        let tree = self.checker.tree;
        let parts = tree.children(node);
        // Of an operator that is not chosen yet the text says nothing either.
        let is_not_chosen = self.checker.meant.is_not_chosen(node);
        if is_not_chosen || asked.whole && self.is_left_open(node) || self.is_large() {
            return Shown::Open;
        }
        let is_known = seen.contains(&node);
        seen.push(node);
        self.deep += 1;
        let shown = match is_known {
            true => {
                let args = parts.get(1..).unwrap_or_default();
                let args = self.values(args, given, seen);
                self.made(First::Again(node), asked, args)
            }
            false => self.shown_by(node, given, seen, asked),
        };
        seen.pop();
        self.deep -= 1;
        shown
    }

    /// What this and these parts show, asked for a field.
    fn made(&self, first: First, asked: Asked<'_, 'a>, parts: Vec<Shown>) -> Shown {
        let fields = asked.fields.iter().map(|field| Shown::text(field));
        Shown::Made(first, fields.chain(parts).collect())
    }

    /// The values of these places, as the text shows them.
    fn values(
        &mut self,
        nodes: &[usize],
        given: &Rc<Given<'a>>,
        seen: &mut Vec<usize>,
    ) -> Vec<Shown> {
        let nodes = nodes.iter();
        let values = nodes.map(|&node| self.shown(node, given, seen, THE_VALUE));
        values.collect()
    }

    fn shown_by(
        &mut self,
        node: usize,
        given: &Rc<Given<'a>>,
        seen: &mut Vec<usize>,
        asked: Asked<'_, 'a>,
    ) -> Shown {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let there = |sizes: &Self| First::At(sizes.place_in(node, given));
        if self.is_its_own[node] && tree.name(node).is_some() {
            return self.made(there(self), asked, Vec::new());
        }
        if self.used.contains_key(&node)
            || tree.name(node).is_some()
            || !tree.fields(node).is_empty()
        {
            return self.shown_by_name(node, given, seen, asked);
        }
        let (head, args) = (
            scoped.form_at(tree, node),
            tree.children(node).get(1..).unwrap_or_default(),
        );
        let the_size = Asked {
            fields: &[],
            whole: false,
        };
        match (head, args) {
            (Some("let" | "do"), &[.., last]) => return self.shown(last, given, seen, asked),
            (Some(head @ ("if" | "match")), &[value, ref branches @ ..]) => {
                let of = |&branch: &usize| match head {
                    "if" => Some(branch),
                    _ => tree.children(branch).get(1).copied(),
                };
                let found = branches.iter().filter_map(of);
                let found = found.map(|branch| self.shown(branch, given, seen, asked));
                let found: Vec<Shown> = found.collect();
                let mut parts = self.values(&[value], given, seen);
                if head == "match" {
                    let patterns = branches.iter().map(|&branch| {
                        let pattern = tree.children(branch).first();
                        Shown::text(&pattern.map_or(String::new(), |&pattern| tree.text(pattern)))
                    });
                    parts.extend(patterns);
                }
                return self.one_of(found, |found| {
                    parts.extend(found);
                    Shown::Made(First::Text(head.into()), parts.into())
                });
            }
            _ => {}
        }
        if let Some((field, further)) = asked.fields.split_first() {
            let is_it = |word: usize| {
                tree.leaf(word).and_then(|word| word.strip_prefix(':')) == Some(field)
            };
            let value = args.windows(2).rev().find(|pair| is_it(pair[0]));
            let builds = matches!(scoped.roles[node], Role::Record { .. }) || head == Some("with");
            if let Some(pair) = value.filter(|_| builds) {
                let asked = Asked {
                    fields: further,
                    ..asked
                };
                return self.shown(pair[1], given, seen, asked);
            }
            if let (Some("with"), Some(&record)) = (head, args.first()) {
                return self.shown(record, given, seen, asked);
            }
        }
        match (head, args) {
            (Some("size-of"), &[raster, ..]) => return self.shown(raster, given, seen, the_size),
            (Some("prev"), &[target, start, ..]) => {
                if !asked.whole {
                    // The cell keeps the size it began with (RASTER-76).
                    let size = self.shown(start, given, seen, asked);
                    if self.is_settled(&size) {
                        return size;
                    }
                }
                let cell = self.cell(node, target, given);
                let parts = self.values(&args[1..], given, seen);
                return self.made(cell, asked, parts);
            }
            (Some("generate" | "fill"), &[size, ..]) if !asked.whole => {
                return self.shown(size, given, seen, THE_VALUE);
            }
            _ => {}
        }
        if !asked.whole {
            let groups = self.groups_run(node);
            if !groups.is_empty() {
                let mut found = Vec::new();
                for group in groups {
                    let sizes = group.iter().filter_map(|&function| {
                        // What it gets stands outside of the call.
                        let outside = seen[..seen.len() - 1].to_vec();
                        let given = self.given_by(node, function, given, &outside);
                        let last = *tree.children(function).last()?;
                        Some(self.shown(last, &given, seen, asked))
                    });
                    let mut sizes: Vec<Shown> = sizes.collect();
                    found.push(match sizes.len() {
                        1 => sizes.remove(0),
                        _ => self.each_of(sizes),
                    });
                }
                let there = self.made(there(self), asked, Vec::new());
                return self.one_of(found, |_| there);
            }
            let rasters = self.checker.lifted_there(node);
            if let Some(&first) = rasters.first()
                && self.checker.lifts.contains(&node)
            {
                return self.shown(first, given, seen, asked);
            }
        }
        if self.is_its_own[node] {
            return self.made(there(self), asked, Vec::new());
        }
        let Some(bracket) = tree.bracket(node) else {
            return self.made(First::Text(text_of(&tree.text(node))), asked, Vec::new());
        };
        let kept = match head {
            Some("port") if !asked.whole => self.size_of_a_picture(node),
            _ => None,
        };
        if let Some(kept) = &kept {
            let own = args
                .windows(2)
                .find(|pair| tree.leaf(pair[0]) == Some(":init"));
            let own = own.map(|pair| self.shown(pair[1], given, seen, asked));
            if own.is_none_or(|own| self.may_agree(&own, kept)) {
                return kept.clone();
            }
        }
        let from_an_island = || {
            let from = args.first().and_then(|&from| tree.leaf(from));
            head == Some("port") && from.is_some_and(|from| self.islands.contains(&from))
        };
        let keeps_its_size = !asked.whole && !from_an_island() && kept.is_none();
        let stands = !self.is_reading[node] || keeps_its_size;
        let first = match stands {
            true => First::Text(bracket.into()),
            false => First::Reading(bracket.into()),
        };
        let parts = self.values(tree.children(node), given, seen);
        self.made(first, asked, parts)
    }

    /// The size of the picture that this `port` of a camera gives, as its declaration says it (DEVICE-35), written as one
    /// made with `pixels`; none where it says none, or where a hole stands for it.
    fn size_of_a_picture(&self, node: usize) -> Option<Shown> {
        let scoped = self.checker.scoped;
        let Role::Read(read) = scoped.roles[node] else {
            return None;
        };
        let outside = &scoped.outside;
        let output = &outside.outputs[outside.reads[read].output?];
        let (Some(Before::NoPicture(_)), Owner::Device(of)) = (&output.before, output.owner) else {
            return None;
        };
        let size = outside.sources.devices[of].option(":size");
        let size = device::size_of_the_picture(self.checker.tree, size)?;
        let sides = size.map(|side| Shown::text(&side.to_string()));
        let parts: Vec<Shown> = [Shown::text("pixels")].into_iter().chain(sides).collect();
        Some(Shown::Made(First::Text("(".into()), parts.into()))
    }

    /// The same for a name or a path to a field that begins with one.
    fn shown_by_name(
        &mut self,
        node: usize,
        given: &Rc<Given<'a>>,
        seen: &mut Vec<usize>,
        asked: Asked<'_, 'a>,
    ) -> Shown {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let path = tree
            .fields(node)
            .split('.')
            .filter(|field| !field.is_empty());
        let fields: Vec<&'a str> = path.chain(asked.fields.iter().copied()).collect();
        let asked = Asked {
            fields: &fields,
            ..asked
        };
        let Some(&binding) = self.used.get(&node) else {
            let (text, code) = (tree.text(node), tree.code(node));
            // Under a form that nobody knows it means nothing.
            let is_other = |&of: &usize| matches!(scoped.roles[of], Role::Other);
            let is_met = !is_other(&node) || !tree.parent(node).is_some_and(|up| is_other(&up));
            let name = text.split('.').next().filter(|_| is_met);
            // A case behind an `is` that is like a hole says nothing (FIND-17).
            if name.is_some_and(|name| scoped.like_holes.contains_key(name)) {
                return Shown::Open;
            }
            let first = match name {
                Some(name) if self.defined.contains(name) => First::Defined(name.into()),
                _ if self.is_reading[node] => First::Reading(code),
                _ => First::Text(code),
            };
            return self.made(first, asked, Vec::new());
        };
        if let Some(arg) = given.arg(binding).cloned() {
            let key = (fields.clone(), asked.whole);
            if let Some(known) = arg.known.borrow().get(&key) {
                return known.clone();
            }
            let shown = self.shown(arg.node, &arg.given, &mut arg.seen.clone(), asked);
            arg.known.borrow_mut().insert(key, shown.clone());
            return shown;
        }
        let of = &scoped.bindings[binding];
        if given.is_by_a_hole(of.form()) {
            let fields = fields.iter().map(|&field| field.to_string());
            return Shown::Given(binding, Rc::new((fields.collect(), asked.whole)));
        }
        if scoped.roles[of.form()].is_let() {
            // What a name stands for is looked at once.
            let key = (of.expression, fields.clone(), asked.whole);
            if let Some(known) = given.known.borrow().get(&key) {
                return known.clone();
            }
            let shown = self.shown(of.expression, given, seen, asked);
            given.known.borrow_mut().insert(key, shown.clone());
            return shown;
        }
        let (first, taken) = self.what_it_names(binding);
        let taken: Vec<usize> = taken.into_iter().collect();
        let value = self.values(&taken, given, seen);
        self.made(first, asked, value)
    }

    /// What of it the name of this binding stands for, and the expression a form other than a `let` takes its value from:
    /// of a `match` the part its pattern names, equal in two that look at the same; else this name of this form, of what
    /// stands behind the head.
    fn what_it_names(&self, binding: usize) -> (First, Option<usize>) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let of = &scoped.bindings[binding];
        let form = of.form();
        let behind = |form: usize| tree.children(form).get(1).copied();
        match scoped.roles[form] {
            Role::Branch {
                value,
                pattern,
                fade: None,
                ..
            } => {
                let name = tree.leaf(of.name).unwrap_or_default();
                let part = format!("{} {name}", tree.text(pattern));
                (First::Text(part), Some(value))
            }
            Role::Branch { value, .. } => (First::Bound(binding), Some(value)),
            _ => (First::Bound(binding), behind(form)),
        }
    }

    /// The cell of the `prev` here, which looks back at this: of a hole that of each name around it, and of a field of it.
    fn cell(&self, node: usize, target: usize, given: &Given<'a>) -> First {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        if tree.is_blank(target) {
            let bindings = scoped.bindings.iter().enumerate();
            let around =
                bindings.filter(|(_, of)| (of.form()..scoped.ends[of.form()]).contains(&node));
            let cells = around.flat_map(|(binding, of)| {
                let name = tree.leaf(of.name).map(str::to_string);
                [name, None].map(|name| self.cell_of(binding, name, given))
            });
            let mut each: Vec<First> = Vec::new();
            for cell in cells {
                if !each.contains(&cell) {
                    each.push(cell);
                }
            }
            if !each.is_empty() {
                return First::AnyOf(each.into());
            }
        }
        match self.used.get(&target) {
            Some(&binding) => self.cell_of(binding, Some(tree.text(target)), given),
            None => First::At(self.place_in(node, given)),
        }
    }

    /// The cell of what this binding has, or of a field of it.
    fn cell_of(&self, binding: usize, name: Option<String>, given: &Given<'a>) -> First {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let of = &scoped.bindings[binding];
        let place = self.place_in(of.form(), given);
        let is_let = scoped.roles[of.form()].is_let();
        let is_a_number = tree.leaf(of.expression).is_some() && tree.name(of.expression).is_none();
        match is_let && is_a_number {
            // It looks back on a number, which stays (RASTER-58).
            true => First::Text(format!("{place:?} {name:?}")),
            false => First::Cell(place, name),
        }
    }

    /// Whether one of these sizes is another than one of the others, whatever comes into the holes in them (FIND-17).
    fn are_unlike(&mut self, sizes: &[Shown]) -> bool {
        let mut each = sizes.iter().enumerate();
        each.any(|(k, a)| sizes[k + 1..].iter().any(|b| !self.may_agree(a, b)))
    }

    /// Whether the two are the same, or may be once the holes are filled.
    fn may_agree(&mut self, a: &Shown, b: &Shown) -> bool {
        self.looked_at += 1;
        if self.is_large() {
            return true;
        }
        match (a, b) {
            (Shown::Open, _) | (_, Shown::Open) => true,
            (Shown::Either(..), _) | (_, Shown::Either(..)) => {
                let mut each = a.may_be().iter();
                each.any(|a| b.may_be().iter().any(|b| self.may_agree(a, b)))
            }
            (Shown::Given(..), Shown::Given(..)) => true,
            (given @ Shown::Given(binding, _), other)
            | (other, given @ Shown::Given(binding, _)) => {
                let scoped = self.checker.scoped;
                let operator = scoped.bindings[*binding].form();
                !self.has_part(other, given)
                    && !self.is_made_in(other, operator..scoped.ends[operator])
            }
            (Shown::Made(a, of_a), Shown::Made(b, of_b)) => {
                if a == b && Rc::ptr_eq(of_a, of_b) {
                    return true;
                }
                let mut pairs = of_a.iter().zip(of_b.iter());
                a.and(b).is_some()
                    && of_a.len() == of_b.len()
                    && pairs.all(|(a, b)| self.may_agree(a, b))
            }
        }
    }

    /// Whether this one is the size, or a part of it.
    fn has_part(&mut self, size: &Shown, given: &Shown) -> bool {
        self.looked_at += 1;
        match (size, given) {
            (Shown::Given(a, asked), Shown::Given(b, by)) => a == b && asked == by,
            (Shown::Made(_, parts), _) => {
                self.is_large() || parts.iter().any(|part| self.has_part(part, given))
            }
            _ => false,
        }
    }

    /// Whether something that lies in these nodes, such as a state there, is a part of this size.
    fn is_made_in(&mut self, size: &Shown, inside: Range<usize>) -> bool {
        self.looked_at += 1;
        let Shown::Made(first, parts) = size else {
            return false;
        };
        let is_first = match first {
            First::Bound(binding) => {
                inside.contains(&self.checker.scoped.bindings[*binding].form())
            }
            _ => first.is_made_in(&inside),
        };
        let mut parts = parts.iter();
        is_first || self.is_large() || parts.any(|part| self.is_made_in(part, inside.clone()))
    }

    /// Whether no hole says anything of this size.
    fn has_no_hole(&mut self, size: &Shown) -> bool {
        self.looked_at += 1;
        match size {
            Shown::Made(First::AnyOf(_), _) => false,
            Shown::Made(_, parts) => {
                self.is_large() || parts.iter().all(|part| self.has_no_hole(part))
            }
            _ => false,
        }
    }

    /// Whether the two say the same.
    fn is_the_same(&mut self, a: &Shown, b: &Shown) -> bool {
        self.looked_at += 1;
        if self.is_large() {
            return true;
        }
        let mut in_pairs = |a: &Rc<[Shown]>, b: &Rc<[Shown]>| {
            let mut pairs = a.iter().zip(b.iter());
            let are_as_many = a.len() == b.len();
            Rc::ptr_eq(a, b) || are_as_many && pairs.all(|(a, b)| self.is_the_same(a, b))
        };
        match (a, b) {
            (Shown::Open, Shown::Open) => true,
            (Shown::Made(a, of_a), Shown::Made(b, of_b)) => a == b && in_pairs(of_a, of_b),
            (Shown::Either(a), Shown::Either(b)) => in_pairs(a, b),
            (Shown::Given(..), Shown::Given(..)) => self.has_part(a, b),
            _ => false,
        }
    }

    /// Each of these, once.
    fn each_of(&mut self, sizes: impl IntoIterator<Item = Shown>) -> Shown {
        let mut each: Vec<Shown> = Vec::new();
        for size in sizes {
            for one in size.may_be() {
                if !each.iter().any(|of| self.is_the_same(of, one)) {
                    each.push(one.clone());
                }
            }
        }
        Shown::Either(each.into())
    }

    /// What one of these gives, of which nobody knows which: what they say together where they are the same, or this other
    /// thing. Where only what comes into a hole says it, it may be both.
    fn one_of(&mut self, found: Vec<Shown>, otherwise: impl FnOnce(Vec<Shown>) -> Shown) -> Shown {
        // What a part of it may be is not said twice: a chain of them would never end.
        let parts = found.iter().map(|size| match size {
            Shown::Either(_) => Shown::Open,
            _ => size.clone(),
        });
        let said = otherwise(parts.collect());
        if self.are_unlike(&found) {
            return said;
        }
        let is_sure = found.iter().all(|size| self.has_no_hole(size));
        let same = self.either(found);
        match is_sure {
            true => same,
            false => self.each_of([same, said]),
        }
    }

    /// What at least one of these sizes says, which may be the same.
    fn either(&mut self, sizes: Vec<Shown>) -> Shown {
        let both = sizes.into_iter().reduce(|a, b| self.either_of(&a, &b));
        both.unwrap_or(Shown::Open)
    }

    fn either_of(&mut self, a: &Shown, b: &Shown) -> Shown {
        self.looked_at += 1;
        match (a, b) {
            (Shown::Either(..), _) | (_, Shown::Either(..)) => {
                let mut both = Vec::new();
                for a in a.may_be() {
                    for b in b.may_be() {
                        if self.may_agree(a, b) && !self.is_large() {
                            both.push(self.either_of(a, b));
                        }
                    }
                }
                self.each_of(both)
            }
            (Shown::Open, known) | (known, Shown::Open) => known.clone(),
            (known, Shown::Given(..)) | (Shown::Given(..), known) => known.clone(),
            (Shown::Made(_, of_a), Shown::Made(_, of_b))
                if self.is_large() || Rc::ptr_eq(of_a, of_b) =>
            {
                a.clone()
            }
            (Shown::Made(first, of_a), Shown::Made(other, of_b)) => {
                let pairs = of_a.iter().zip(of_b.iter());
                let parts = pairs.map(|(a, b)| self.either_of(a, b));
                let parts = parts.collect();
                Shown::Made(first.and(other).unwrap_or_else(|| first.clone()), parts)
            }
        }
    }

    /// Whether the text alone says this size, so that it is the same in every tick, or may say it once the holes are filled.
    fn is_settled(&mut self, size: &Shown) -> bool {
        self.looked_at += 1;
        match size {
            Shown::Open | Shown::Given(..) => true,
            Shown::Either(each) => self.is_large() || each.iter().any(|size| self.is_settled(size)),
            Shown::Made(first, parts) => {
                let mut first = first.may_be().iter();
                first.any(|first| matches!(first, First::Text(_)))
                    && (self.is_large() || parts.iter().all(|part| self.is_settled(part)))
            }
        }
    }
}
