//! On which side a value lies (`66-gpu`, `67-rasters`): what is read of a raster or summed up over one is a
//! value on the GPU, and what is computed from one lies there too (RASTER-33). No type says so, and no rule
//! says what a form gives that takes a value of the CPU and gets one of the GPU (box `raster-signatures`):
//! the model looks at the values and stops where one comes there.
//!
//! The engine follows the values before it computes: for each expression it knows the sides on which what it
//! gives can lie ([`Sides`]), through names, calls and delegates, until nothing new comes. Where a value that
//! can lie on the GPU comes to something that takes none, and where a value that is shown can lie on either
//! side, it stops. A raster itself lies on the GPU.

use std::collections::{HashMap, HashSet};

use super::raster::{self, FromOutside, SIGNATURES};
use super::types::Name;
use super::{Checker, Typed};
use crate::collection::Operation;
use crate::effect::Goal;
use crate::leaf;
use crate::op::Op;
use crate::part::{FAULT, LIBRARY};
use crate::scope::{self, Role, Scoped, Target};

/// How often the engine goes over a program until nothing new comes; it stops at one that needs more.
const ROUNDS: usize = 64;

/// The sides on which a value can lie: none before anything has come there, and of a list those of its
/// elements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Sides {
    cpu: bool,
    gpu: bool,
}

const NOWHERE: Sides = Sides {
    cpu: false,
    gpu: false,
};
const CPU: Sides = Sides {
    cpu: true,
    gpu: false,
};
const GPU: Sides = Sides {
    cpu: false,
    gpu: true,
};

impl Sides {
    /// Where one of the two values lies.
    fn or(self, other: Sides) -> Sides {
        Sides {
            cpu: self.cpu || other.cpu,
            gpu: self.gpu || other.gpu,
        }
    }

    /// Where a value lies that is computed from these: on the GPU if one of them does.
    fn with(self, other: Sides) -> Sides {
        let (a, b) = (self != NOWHERE, other != NOWHERE);
        Sides {
            cpu: self.cpu && other.cpu,
            gpu: self.gpu && b || other.gpu && a,
        }
    }
}

/// What is called: a `fn`, or this definition by its bare name.
#[derive(Clone, Copy)]
enum Callee {
    Fn(usize),
    Defop(usize),
}

struct Flow<'c, 't, 'a> {
    checker: &'c Checker<'t, 'a>,
    scoped: &'t Scoped,
    of: Vec<Sides>,
    /// The length of each collection that is fixed.
    lengths: Vec<Option<u64>>,
    /// The functions that go another way to their calls than the engine follows: each gets values of the
    /// CPU there.
    others: Vec<Callee>,
    /// The leaves of the parameters and of the binders of a `for-each`.
    is_a_parameter: Vec<bool>,
    /// Something has changed since the round began.
    is_new: bool,
}

impl Checker<'_, '_> {
    /// Where the values of the program lie, for a program that computes with rasters or on the GPU.
    pub(super) fn on_the_gpu(&mut self) -> Typed {
        if !raster::computes_on_the_gpu(self.scoped) {
            return Typed::default();
        }
        let of = |node: usize| Some(self.types.now(self.typ(node)) != super::UNIT);
        self.kinds = scope::kinds(self.tree, self.scoped, of);
        self.all_is_known();
        let mut flow = Flow::new(self);
        let mut rounds = 0;
        while std::mem::take(&mut flow.is_new) && rounds < ROUNDS {
            flow.round();
            rounds += 1;
        }
        let nodes = 0..self.scoped.roles.len();
        let mut stops = match rounds < ROUNDS {
            true => nodes.filter_map(|node| flow.stops_at(node)).next(),
            false => Some(SIGNATURES),
        };
        let (shown, unclear) = flow.shown();
        if unclear {
            stops.get_or_insert(SIGNATURES);
        }
        let on_the_gpu = |node: &usize| flow.of[*node].gpu;
        let nodes = 0..self.scoped.roles.len();
        self.lies_there = nodes.filter(on_the_gpu).collect();
        if let Some(reason) = stops {
            self.leave_open(reason);
        }
        Typed {
            on_the_gpu: shown,
            readbacks: self
                .scoped
                .all(|role| matches!(role, Role::Prev { delay: Some(_), .. }))
                .into_iter()
                .collect(),
            outside: self.types_outside(),
            ..Typed::default()
        }
    }

    /// Whether every expression that can be computed has a type: the model would look at the values.
    fn all_is_known(&mut self) {
        for node in 0..self.of.len() {
            // The words of a form have no type.
            let Some(of) =
                self.of[node].filter(|_| !matches!(self.scoped.roles[node], Role::Other))
            else {
                continue;
            };
            if (self.types.has_hole(of) || self.types.has_open(of)) && !self.is_unused(node) {
                self.leave_open(SIGNATURES);
                return;
            }
        }
    }

    /// The types of what kernels can get from outside ([`Typed::outside`]).
    fn types_outside(&mut self) -> HashMap<usize, FromOutside> {
        let mut types = HashMap::new();
        if self.scoped.gpu_bodies.is_empty() {
            return types;
        }
        let named = self
            .scoped
            .bindings
            .iter()
            .map(|binding| binding.expression);
        let cells = self.scoped.all(|role| matches!(role, Role::Prev { .. }));
        for node in named.chain(cells) {
            let of = self.typ(node);
            let held = match self.types.name(of) {
                Some(Name::List | Name::Pool) => self.types.args(of)[0],
                Some(Name::Defined(_)) => of,
                _ => continue,
            };
            let is_a_list = self.types.is_collection(of);
            let of = match self.types.vector(held).filter(|_| is_a_list) {
                Some(of) => Some(FromOutside::Vectors(of)),
                None => self.types.written(held).map(|held| match is_a_list {
                    true => FromOutside::Of(scope::Declared::List(std::rc::Rc::new(held))),
                    false => FromOutside::Of(held),
                }),
            };
            types.extend(of.map(|of| (node, of)));
        }
        types
    }
}

impl<'c, 't, 'a> Flow<'c, 't, 'a> {
    fn new(checker: &'c Checker<'t, 'a>) -> Flow<'c, 't, 'a> {
        let scoped = checker.scoped;
        let mut flow = Flow {
            checker,
            scoped,
            of: vec![NOWHERE; scoped.roles.len()],
            lengths: checker.lengths(),
            others: Vec::new(),
            is_a_parameter: vec![false; scoped.roles.len()],
            is_new: true,
        };
        for binding in &scoped.bindings {
            let form = &scoped.roles[binding.form()];
            let is_one = matches!(
                form,
                Role::Fn { .. } | Role::Defop(_) | Role::ForEach { .. }
            );
            flow.is_a_parameter[binding.expression] |= is_one;
        }
        flow.others = flow.others();
        flow
    }

    /// The function that this expression is, written there or behind the names that a `let` binds to it.
    fn callee(&self, node: usize) -> Option<Callee> {
        let (mut node, mut seen) = (node, HashSet::new());
        while seen.insert(node) {
            node = match self.scoped.roles[node] {
                Role::Fn { .. } => return Some(Callee::Fn(node)),
                Role::Bare { defop, .. } => return Some(Callee::Defop(defop)),
                Role::Name(used) if !self.checker.is_a_path(node) => self.bound(used)?,
                _ => return None,
            };
        }
        None
    }

    /// The expression that a `let` binds to the name of this use.
    fn bound(&self, used: usize) -> Option<usize> {
        let binding = &self.scoped.bindings[self.scoped.uses[used].binding];
        self.scoped.roles[binding.form()]
            .is_let()
            .then_some(binding.expression)
    }

    /// The delegates of a form, each an expression.
    fn delegates(&self, node: usize) -> Vec<usize> {
        match &self.scoped.roles[node] {
            Role::Operation { of, args, options } => {
                let mut of: Vec<usize> = match of {
                    Operation::Filter => vec![args[1]],
                    _ => of.delegates().iter().map(|&k| args[k]).collect(),
                };
                let is_a_function = |&&(_, value): &&(usize, usize)| self.is_a_function(value);
                of.extend(
                    options
                        .iter()
                        .filter(is_a_function)
                        .map(|&(_, value)| value),
                );
                of
            }
            Role::Generate { delegate, .. } => vec![*delegate],
            Role::Pool { init, .. } => init.iter().copied().collect(),
            _ => Vec::new(),
        }
    }

    fn is_a_function(&self, node: usize) -> bool {
        self.checker.types.is_function(self.checker.typ(node))
    }

    /// The functions that stand where nothing follows them: as the argument of a call, as what a function
    /// gives.
    fn others(&self) -> Vec<Callee> {
        let scoped = self.scoped;
        // Where a function is called, or goes through a name.
        let mut followed = HashSet::new();
        for (node, role) in scoped.roles.iter().enumerate() {
            followed.extend(self.delegates(node));
            if let Role::Apply(used) = role {
                followed.insert(scoped.uses[*used].node);
            }
        }
        for binding in &scoped.bindings {
            if scoped.roles[binding.form()].is_let() {
                followed.insert(binding.expression);
            }
        }
        let is_there =
            |role: &Role| matches!(role, Role::Fn { .. } | Role::Bare { .. } | Role::Name(_));
        let nodes = scoped.all(is_there).into_iter();
        let lost = nodes.filter(|node| !followed.contains(node));
        lost.filter_map(|node| self.callee(node)).collect()
    }

    /// One way over the program.
    fn round(&mut self) {
        for k in 0..self.others.len() {
            self.gets(self.others[k], &[], CPU);
        }
        for k in 0..self.scoped.order.len() {
            let node = self.scoped.order[k];
            let of = self.gives(node);
            self.comes(node, of);
        }
    }

    /// A value of these sides comes to this place.
    fn comes(&mut self, node: usize, of: Sides) {
        let all = self.of[node].or(of);
        self.is_new |= all != self.of[node];
        self.of[node] = all;
    }

    fn last(&self, body: &[usize]) -> Sides {
        body.last().map_or(NOWHERE, |&last| self.of[last])
    }

    /// Where the elements of a collection lie: those of a pool are read on its side, and so is each texel.
    fn elements(&self, collection: usize) -> Sides {
        match self.is_a(collection, |name| matches!(name, Name::Pool)) {
            true => CPU,
            false => self.of[collection],
        }
    }

    fn is_a(&self, node: usize, wanted: impl Fn(Name) -> bool) -> bool {
        let of = self.checker.typ(node);
        self.checker.types.name(of).is_some_and(wanted)
    }

    fn is_a_vector(&self, node: usize) -> bool {
        self.is_a(node, |name| matches!(name, Name::Vector(_)))
    }

    /// Whether a value of a collection may come here: a list with others in it.
    fn is_a_list(&self, node: usize) -> bool {
        self.is_a(node, |name| matches!(name, Name::List))
    }

    /// A function gets these arguments, and `rest` in each further parameter; what it gives.
    fn gets(&mut self, callee: Callee, args: &[Sides], rest: Sides) -> Sides {
        let scoped = self.scoped;
        match callee {
            Callee::Fn(node) => {
                let Role::Fn { params, body, .. } = &scoped.roles[node] else {
                    unreachable!("a fn")
                };
                for (k, &param) in params.iter().enumerate() {
                    self.comes(param, args.get(k).copied().unwrap_or(rest));
                }
                self.last(body)
            }
            Callee::Defop(defop) => {
                let count = scoped.defops[defop].positional();
                let args = (0..count).map(|k| args.get(k).copied().unwrap_or(rest));
                self.calls(defop, &args.collect::<Vec<_>>())
            }
        }
    }

    /// A definition is called with these arguments. One over texels is lifted over a value on the GPU: it
    /// computes on its texel, and what it gives lies there again (RASTER-31).
    fn calls(&mut self, defop: usize, args: &[Sides]) -> Sides {
        let of = &self.scoped.defops[defop];
        if !of.takes_texels() {
            for (&param, &arg) in of.params.iter().zip(args) {
                self.comes(param, arg);
            }
            return self.last(&of.body);
        }
        for &param in &of.params {
            self.comes(param, CPU);
        }
        let all = args.iter().fold(CPU, |all, &arg| all.with(arg));
        let inside = match all.cpu {
            true => self.last(&of.body),
            false => NOWHERE,
        };
        inside.or(Sides {
            cpu: false,
            gpu: all.gpu,
        })
    }

    /// What a function gives of which the engine does not know which one it is.
    fn anyone(&self) -> Sides {
        let given = self.others.iter().map(|callee| match *callee {
            Callee::Fn(node) => match &self.scoped.roles[node] {
                Role::Fn { body, .. } => self.last(body),
                _ => unreachable!("a fn"),
            },
            Callee::Defop(defop) => self.last(&self.scoped.defops[defop].body),
        });
        given.fold(NOWHERE, Sides::or)
    }

    /// What the delegate at this node gives for these arguments.
    fn given_by(&mut self, delegate: usize, args: &[Sides]) -> Sides {
        match self.callee(delegate) {
            Some(callee) => self.gets(callee, args, CPU),
            None => self.anyone(),
        }
    }

    /// On which sides what this expression gives can lie, as far as is known; what it calls gets its
    /// arguments.
    fn gives(&mut self, node: usize) -> Sides {
        let scoped = self.scoped;
        let any = |flow: &Self, args: &mut dyn Iterator<Item = usize>| {
            args.fold(CPU, |all, arg| all.with(flow.of[arg]))
        };
        match &scoped.roles[node] {
            Role::Body { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. } => self.last(body),
            // A function lies on no side.
            Role::Fn { .. } | Role::Bare { .. } | Role::Empty(_) => NOWHERE,
            Role::Name(used) => {
                let binding = &scoped.bindings[scoped.uses[*used].binding];
                match self.checker.is_a_path(node) {
                    true => CPU,
                    false => self.of[binding.expression],
                }
            }
            // It has what the calls and the forms give it.
            _ if self.is_a_parameter[node] => self.of[node],
            Role::Operator(op) if !matches!(op, Op::Library(_)) => {
                any(self, &mut self.checker.args(node).iter().copied())
            }
            Role::Apply(used) => {
                let args = self.checker.args(node).iter();
                let args: Vec<Sides> = args.map(|&arg| self.of[arg]).collect();
                let head = self.bound(*used).and_then(|bound| self.callee(bound));
                match head {
                    Some(callee) => self.gets(callee, &args, CPU),
                    None => self.anyone(),
                }
            }
            Role::If {
                then, otherwise, ..
            } => self.of[*then].or(self.of[*otherwise]),
            Role::Match { branches, .. } | Role::Fade { branches, .. } => {
                let given = branches.iter().map(|&branch| match scoped.roles[branch] {
                    Role::Branch { expression, .. } => self.of[expression],
                    _ => NOWHERE,
                });
                given.fold(NOWHERE, Sides::or)
            }
            Role::Prev {
                target,
                start: Some(start),
                delay: None,
            } => self.of[*start].or(self.written_by(*target)),
            Role::Call { defop, args, .. } => {
                let args: Vec<Sides> = args.iter().map(|&arg| self.of[arg]).collect();
                match scoped.defops[*defop].method {
                    None => self.calls(*defop, &args),
                    Some(_) => self.calls_a_method(&args),
                }
            }
            Role::List(items) => {
                let items = items.iter().map(|&item| self.of[item]);
                items.fold(NOWHERE, Sides::or)
            }
            Role::Operation { of, args, options } => self.operation(node, *of, args, options),
            Role::Pool { init: None, .. } => CPU,
            Role::Pool {
                init: Some(init), ..
            } => self.given_by(*init, &[CPU]),
            Role::ForEach {
                pairs, index, body, ..
            } => {
                for &(name, collection) in pairs {
                    self.comes(name, self.elements(collection));
                }
                if let Some(index) = *index {
                    self.comes(index, CPU);
                }
                self.last(body)
            }
            Role::Generate { delegate, .. } => {
                self.given_by(*delegate, &[CPU]);
                GPU
            }
            Role::Select(_) | Role::Texel { .. } => GPU,
            _ => CPU,
        }
    }

    /// The bodies of the instances of an interface, any of which a call of a method may take.
    fn calls_a_method(&mut self, args: &[Sides]) -> Sides {
        let mut given = NOWHERE;
        for (defop, of) in self.scoped.defops.iter().enumerate() {
            if of.free {
                given = given.or(self.calls(defop, args));
            }
        }
        given
    }

    /// What a `prev` reads of a later tick.
    fn written_by(&self, target: Target) -> Sides {
        match target {
            Target::Name(used) => {
                let binding = &self.scoped.bindings[self.scoped.uses[used].binding];
                match self.checker.is_a_path(self.scoped.uses[used].node) {
                    true => CPU,
                    false => self.of[binding.expression],
                }
            }
            Target::Expression(node) | Target::Unsaid(node) => self.of[node],
        }
    }

    /// Whether a loop with this number of steps, or over this collection, makes at least one.
    fn goes_on(&self, over: usize) -> bool {
        let count = self.lengths[over].or_else(|| {
            let text = self.checker.tree.leaf(over)?;
            let is_a_number = leaf::kind(text) == leaf::Kind::Number;
            is_a_number.then(|| text.parse().ok()).flatten()
        });
        count.is_some_and(|count| count > 0)
    }

    /// What a loop gives that begins with one value and goes on with another.
    fn looped(&self, start: Sides, step: Sides, goes_on: bool) -> Sides {
        match goes_on {
            true => step,
            false => start.or(step),
        }
    }

    fn operation(
        &mut self,
        node: usize,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
    ) -> Sides {
        // What a loop gave so far comes to its delegate in the next step.
        let before = self.of[node];
        match of {
            Operation::Range | Operation::Retain => CPU,
            Operation::Bounded => self.elements(args[0]),
            Operation::Append => self.of[args[0]].or(self.elements(args[1])),
            Operation::Filter => {
                self.given_by(args[1], &[self.elements(args[0])]);
                self.of[args[0]]
            }
            Operation::Fold => {
                let start = self.of[args[0]];
                let step = self.given_by(args[2], &[start.or(before), self.elements(args[1])]);
                self.looped(start, step, self.goes_on(args[1]))
            }
            Operation::Iterate | Operation::IterateAll => {
                let start = self.of[args[0]];
                let step = self.given_by(args[2], &[start.or(before), CPU]);
                let goes_on = options.is_empty() && self.goes_on(args[1]);
                self.looped(start, step, goes_on && of == Operation::Iterate)
            }
            Operation::IterateUntil => {
                let all = self.of[args[0]].or(before);
                let step = self.given_by(args[1], &[all, CPU]);
                self.given_by(args[2], &[all]);
                all.or(step)
            }
            Operation::Count
            | Operation::Any
            | Operation::All
            | Operation::Sum
            | Operation::Mean
            | Operation::MinOf
            | Operation::MaxOf => self.aggregate(of, args[0], options),
        }
    }

    /// An aggregate over a raster or a pool on the GPU gives a value there, and over a list what its elements
    /// give (RASTER-54, GPU-61).
    fn aggregate(&self, of: Operation, over: usize, options: &[(usize, usize)]) -> Sides {
        if self.is_a(over, |name| matches!(name, Name::Raster(_))) {
            return GPU;
        }
        if self.is_a(over, |name| matches!(name, Name::Pool)) {
            return match self.checker.lies_on_the_gpu(over) {
                Some(true) => GPU,
                Some(false) => CPU,
                None => GPU.or(CPU),
            };
        }
        if of != Operation::Sum {
            return CPU;
        }
        let elements = self.of[over];
        debug_assert!(options.is_empty(), "a sum has no option");
        match elements.gpu && !self.goes_on(over) {
            // Over nothing it is a value of the CPU (COLL-50).
            true => elements.or(CPU),
            false => elements,
        }
    }

    /// The last expression of `main` and what is sent, where it lies on the GPU (RASTER-33); and whether of one
    /// of them no one can say it.
    fn shown(&self) -> (HashSet<usize>, bool) {
        let main = self.scoped.main(self.checker.tree);
        let sent = self.scoped.roles.iter().filter_map(|role| match role {
            Role::Send { value, .. } => Some(*value),
            _ => None,
        });
        let shown = || main.last().copied().into_iter().chain(sent.clone());
        let is_on_the_gpu = |&node: &usize| self.of[node].gpu;
        let is_unclear = shown().any(|node| self.of[node] == CPU.or(GPU));
        (shown().filter(is_on_the_gpu).collect(), is_unclear)
    }

    /// Whether a value of the GPU can come to one of these.
    fn meets(&self, nodes: &[usize]) -> bool {
        nodes.iter().any(|&node| self.of[node].gpu)
    }

    /// Why the engine stops at this expression: a value on the GPU can come to something that takes none, or no
    /// rule says what it gives then.
    fn stops_at(&self, node: usize) -> Option<&'static str> {
        let scoped = self.scoped;
        let stops = |nodes: &[usize]| self.meets(nodes).then_some(SIGNATURES);
        let of_the_library = |nodes: &[usize]| self.meets(nodes).then_some(LIBRARY);
        let args = self.checker.args(node);
        match &scoped.roles[node] {
            Role::Body { .. }
            | Role::Fn { .. }
            | Role::List(_)
            | Role::Generate { .. }
            | Role::SizeOf(_)
            | Role::Prev { delay: None, .. } => None,
            // A field of a vector or of a colour, and below whether two of them are equal.
            Role::Name(used) if self.checker.is_a_path(node) => {
                of_the_library(&[scoped.bindings[scoped.uses[*used].binding].expression])
            }
            Role::Name(_) => None,
            Role::Operator(Op::Library(_)) | Role::Vector { .. } | Role::Timed(_) => {
                of_the_library(args)
            }
            Role::Operator(Op::Equal) if args.iter().any(|&arg| self.is_a_vector(arg)) => {
                of_the_library(args)
            }
            Role::Operator(_) => None,
            Role::Send {
                goal: Goal::Main(_),
                ..
            } => None,
            Role::If { condition, .. }
            | Role::ResetWhen { condition, .. }
            | Role::EveryWhen { condition, .. } => stops(&[*condition]),
            Role::Match { value, .. } => stops(&[*value]),
            Role::Fade {
                value,
                time,
                branches,
                ..
            } => {
                let mut met = vec![*value];
                met.extend(time);
                met.extend(
                    branches
                        .iter()
                        .filter_map(|&branch| match scoped.roles[branch] {
                            Role::Branch { expression, .. } => Some(expression),
                            _ => None,
                        }),
                );
                of_the_library(&met)
            }
            Role::Branch { .. } => None,
            Role::Prev {
                target,
                start: Some(start),
                delay: Some(_),
            } => self.stops_at_a_readback(*target, *start),
            Role::Apply(used) => match self.bound(*used).and_then(|bound| self.callee(bound)) {
                // Lists of values on the GPU go on.
                Some(_) => stops(&self.no_lists(args)),
                None => stops(args),
            },
            Role::Call { defop, args, .. } => match scoped.defops[*defop].takes_texels() {
                true if scoped.defops[*defop].method.is_none() => None,
                _ => stops(&self.no_lists(args)),
            },
            Role::Select(args) => {
                let is_there = args.iter().any(|&arg| self.of[arg] == GPU);
                (!is_there).then_some(SIGNATURES)
            }
            Role::Texel { place, .. } => stops(&[*place]),
            Role::Operation { of, args, options } => self.stops_at_an_operation(*of, args, options),
            Role::Pool { capacity, init, .. } => {
                let given = init.is_some_and(|init| self.result_of(init).gpu);
                stops(&[*capacity]).or(given.then_some(SIGNATURES))
            }
            Role::ForEach {
                pairs, key, body, ..
            } => self.stops_at_a_loop(node, pairs, *key, body),
            role => stops(&self.checker.parts(node, role)),
        }
    }

    /// Those of these arguments that are no lists.
    fn no_lists(&self, args: &[usize]) -> Vec<usize> {
        let args = args.iter().copied();
        args.filter(|&arg| !self.is_a_list(arg)).collect()
    }

    /// What the delegate here gives, as far as it is known.
    fn result_of(&self, delegate: usize) -> Sides {
        match self.callee(delegate) {
            Some(Callee::Fn(node)) => match &self.scoped.roles[node] {
                Role::Fn { body, .. } => self.last(body),
                _ => unreachable!("a fn"),
            },
            Some(Callee::Defop(defop)) => self.last(&self.scoped.defops[defop].body),
            None => self.anyone(),
        }
    }

    /// A `readback` reads a value on the GPU, or a pool there (GPU-51, GPU-71), and its start value lies on the
    /// CPU.
    fn stops_at_a_readback(&self, target: Target, start: usize) -> Option<&'static str> {
        let read = match target {
            Target::Name(used) => self.scoped.uses[used].node,
            Target::Expression(node) | Target::Unsaid(node) => node,
        };
        let is_there = match self.is_a(read, |name| matches!(name, Name::Pool)) {
            true => self.checker.lies_on_the_gpu(read) == Some(true),
            false => self.written_by(target) == GPU && !self.is_a_list(read),
        };
        (!is_there || self.of[start].gpu).then_some(SIGNATURES)
    }

    fn stops_at_an_operation(
        &self,
        of: Operation,
        args: &[usize],
        options: &[(usize, usize)],
    ) -> Option<&'static str> {
        let options: Vec<usize> = options.iter().map(|&(_, value)| value).collect();
        let stops = |nodes: &[usize]| self.meets(nodes).then_some(SIGNATURES);
        let is_a_raster = |node: usize| self.is_a(node, |name| matches!(name, Name::Raster(_)));
        // What goes over a collection takes no raster for one; only an aggregate does (RASTER-54).
        let over = match of {
            Operation::Fold => &args[1..2],
            Operation::Append => args,
            Operation::Filter | Operation::Bounded | Operation::Retain => &args[..1],
            _ => &[],
        };
        if over.iter().any(|&node| is_a_raster(node)) {
            return Some(SIGNATURES);
        }
        let truth = |delegate: usize| self.result_of(delegate).gpu.then_some(SIGNATURES);
        let delegates = of
            .delegates()
            .iter()
            .any(|&k| self.callee(args[k]).is_none());
        let lost = (delegates && self.meets(&args[..2])).then_some(SIGNATURES);
        let own = match of {
            Operation::Range | Operation::Retain => stops(args),
            Operation::Bounded => stops(&args[1..]),
            Operation::Filter => truth(args[1]),
            Operation::Append => {
                let all = self.of[args[0]].or(self.elements(args[1]));
                let is_a_pool = self.is_a(args[0], |name| matches!(name, Name::Pool));
                (all.gpu && (all.cpu || is_a_pool)).then_some(SIGNATURES)
            }
            Operation::Fold | Operation::Count | Operation::Sum => None,
            Operation::Iterate | Operation::IterateAll => stops(&args[1..2]),
            Operation::IterateUntil => truth(args[2]),
            Operation::Any | Operation::All | Operation::Mean => {
                self.has_gpu_elements(args[0]).then_some(SIGNATURES)
            }
            // The model takes every comparison on the GPU for true (against COLL-59).
            Operation::MinOf | Operation::MaxOf => self.has_gpu_elements(args[0]).then_some(FAULT),
        };
        own.or(lost).or(stops(&options))
    }

    /// Whether this is a list some of whose elements can lie on the GPU.
    fn has_gpu_elements(&self, collection: usize) -> bool {
        self.is_a_list(collection) && self.of[collection].gpu
    }

    fn stops_at_a_loop(
        &self,
        node: usize,
        pairs: &[(usize, usize)],
        key: Option<usize>,
        body: &[usize],
    ) -> Option<&'static str> {
        let is_a_raster = |node: usize| self.is_a(node, |name| matches!(name, Name::Raster(_)));
        let is_over_a_raster = pairs.iter().any(|&(_, over)| is_a_raster(over));
        // The model asks for the type of what a pool holds then, as far as the rules know it.
        let is_over_a_pool = self.is_a(pairs[0].1, |name| matches!(name, Name::Pool));
        let is_unsure = self
            .checker
            .known
            .is_some_and(|known| known.unsure_loops.contains(&node));
        let stops = is_over_a_raster
            || key.is_some_and(|key| self.of[key].gpu)
            || is_over_a_pool && (is_unsure || self.last(body).gpu);
        stops.then_some(SIGNATURES)
    }
}
