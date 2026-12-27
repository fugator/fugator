//! What computes for each element on the GPU, once for each way in which it may be called (GPU-35, GPU-88): which
//! functions come to a place, through names, through the parameters of a call and through what a call gives. Two calls of
//! one operator are kept apart, by the functions and by the types that each of them gives it.
//!
//! In a body that computes per element every function counts that stands there, called or only named. So does the
//! default of a parameter where the call gives nothing for it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::Checker;
use super::types::Type;
use super::ways::Counted;
use crate::calls::LARGE;
use crate::hints::gives_its_last;
use crate::meant;
use crate::scope::{GpuBody, Role};

/// How many places, each once for what the names are worth there, the engine looks at before it stops, and how deep one
/// may lead to the next.
const MOST_KNOWN: usize = 1 << 14;
const DEEPEST: usize = 256;

/// How many nodes it looks at to find what the bodies call.
const MOST_LOOKED_AT: usize = 1 << 22;

/// A function that comes to a place.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Function {
    /// The `fn`, the operator or the method.
    form: usize,
    /// What the names are worth in its body: the number of a [`Worth`].
    worth: usize,
    /// The line where a name gives it; none for a `fn`.
    line: Option<u32>,
}

/// What names are worth where a body computes.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
struct Worth {
    /// For the binding of a parameter the numbers of the functions that come there.
    functions: BTreeMap<usize, BTreeSet<usize>>,
    /// For a type variable the number of its type.
    types: BTreeMap<usize, usize>,
}

/// Where nothing is known of the names.
const NOTHING: usize = 0;

/// Where a body computes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum At {
    Cpu,
    /// Per element, in a body that nothing had to call.
    There,
    /// Per element, reached by the call in this line.
    By(u32),
}

/// A part of the program that computes: its place, and what the names are worth there.
type Body = (usize, usize);

struct Elements<'c, 't, 'a> {
    checker: &'c mut Checker<'t, 'a>,
    /// The binding of each leaf that binds a name, and of each leaf that is a use of one.
    bindings: HashMap<usize, usize>,
    used: HashMap<usize, usize>,
    counted: Counted,
    functions: Vec<Function>,
    worths: Vec<Worth>,
    types: Vec<Type>,
    /// The numbers of the functions and of what names are worth.
    numbers: HashMap<Function, usize>,
    numbers_of_worths: HashMap<Worth, usize>,
    /// The functions that a place gives where the names are worth that.
    known: HashMap<Body, BTreeSet<usize>>,
    /// The names that stand in a `fn`, and those behind them.
    behind: HashMap<usize, BTreeSet<usize>>,
    deep: usize,
    looked_at: usize,
    is_large: bool,
}

impl Checker<'_, '_> {
    /// The bodies that compute per element, and those they reach: of the function that comes to each of these nodes,
    /// whoever gives it, or the node itself where it is a body. For each of the lists of nodes; to the first one belongs
    /// what computes texel by texel because a call is lifted or because the library mixes so. None where there is more to
    /// follow than the engine does.
    pub(super) fn per_element(&mut self, nodes: [&[usize]; 2]) -> [Vec<GpuBody>; 2] {
        let mut elements = Elements::new(self);
        let computed = elements.computed();
        let lifted = elements.lifted(&computed);
        let found = nodes.map(|nodes| elements.bodies_at(nodes, &computed));
        let [first, second] = found;
        let first = lifted.into_iter().chain(first).collect();
        let found = [first, second].map(|bodies| elements.with_reached(bodies));
        if elements.is_large {
            self.unstated.get_or_insert(LARGE);
            return Default::default();
        }
        found
    }
}

impl<'c, 't, 'a> Elements<'c, 't, 'a> {
    fn new(checker: &'c mut Checker<'t, 'a>) -> Self {
        let scoped = checker.scoped;
        let bindings = scoped.bindings.iter().enumerate();
        Elements {
            bindings: bindings.map(|(k, binding)| (binding.name, k)).collect(),
            used: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            counted: checker.counted(),
            checker,
            functions: Vec::new(),
            worths: vec![Worth::default()],
            types: Vec::new(),
            numbers: HashMap::new(),
            numbers_of_worths: HashMap::from([(Worth::default(), NOTHING)]),
            known: HashMap::new(),
            behind: HashMap::new(),
            deep: 0,
            looked_at: 0,
            is_large: false,
        }
    }

    fn number_of(&mut self, function: Function) -> usize {
        let next = self.functions.len();
        let number = *self.numbers.entry(function).or_insert(next);
        if number == next {
            self.functions.push(function);
        }
        number
    }

    fn number_of_worth(&mut self, worth: Worth) -> usize {
        let next = self.worths.len();
        let number = *self.numbers_of_worths.entry(worth.clone()).or_insert(next);
        if number == next {
            self.worths.push(worth);
        }
        number
    }

    fn number_of_type(&mut self, of: Type) -> usize {
        let types = &mut self.checker.types;
        let known = self
            .types
            .iter()
            .position(|&known| types.are_same(known, of));
        known.unwrap_or_else(|| {
            self.types.push(of);
            self.types.len() - 1
        })
    }

    /// The types that the type variables of the operator around are worth.
    fn types_in(&self, worth: usize) -> HashMap<usize, Type> {
        let types = self.worths[worth].types.iter();
        types
            .map(|(&variable, &of)| (variable, self.types[of]))
            .collect()
    }

    /// The functions that the expression at this place gives, where the names are worth that.
    fn from(&mut self, place: usize, worth: usize) -> BTreeSet<usize> {
        if let Some(known) = self.known.get(&(place, worth)) {
            return known.clone();
        }
        if self.known.len() > MOST_KNOWN || self.deep > DEEPEST {
            self.is_large = true;
            return BTreeSet::new();
        }
        // A call that must first be computed itself gives none.
        self.known.insert((place, worth), BTreeSet::new());
        self.deep += 1;
        let found = self.given_by(place, worth);
        self.deep -= 1;
        self.known.insert((place, worth), found.clone());
        found
    }

    /// The same, worked out: only a `let`, a `do`, a `fn`, a name and the call of what gives a function give one (FN-29).
    fn given_by(&mut self, place: usize, worth: usize) -> BTreeSet<usize> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        match scoped.roles[place] {
            Role::Call { .. } | Role::Apply(_) => {
                let mut found = BTreeSet::new();
                for function in self.called_at(place, worth) {
                    let (body, _) = self.run_by(function, Some(place), Some(worth));
                    if let Some((body, there)) = body {
                        found.extend(self.from(body, there));
                    }
                }
                found
            }
            Role::Fn { .. } => {
                let names = self.names_behind(place);
                let mut worth = self.worths[worth].clone();
                worth.functions.retain(|binding, _| names.contains(binding));
                let worth = self.number_of_worth(worth);
                BTreeSet::from([self.number_of(Function {
                    form: place,
                    worth,
                    line: None,
                })])
            }
            Role::Bare { .. } => self.named(place, worth),
            _ if self.used.contains_key(&place) => self.behind_a_name(self.used[&place], worth),
            _ if gives_its_last(tree, scoped, place) => {
                let last = tree.children(place).last();
                last.map_or_else(BTreeSet::new, |&last| self.from(last, worth))
            }
            _ => BTreeSet::new(),
        }
    }

    /// Those that a name stands for: what a `let` binds to it, or what comes to the parameter.
    fn behind_a_name(&mut self, binding: usize, worth: usize) -> BTreeSet<usize> {
        let of = &self.checker.scoped.bindings[binding];
        if self.checker.scoped.roles[of.form()].is_let() {
            return self.from(of.expression, worth);
        }
        let known = self.worths[worth].functions.get(&binding);
        known.cloned().unwrap_or_default()
    }

    /// Those that this call calls.
    fn called_at(&mut self, call: usize, worth: usize) -> BTreeSet<usize> {
        match self.checker.scoped.roles[call] {
            Role::Apply(used) => {
                let binding = self.checker.scoped.uses[used].binding;
                self.behind_a_name(binding, worth)
            }
            _ => self.named(call, worth),
        }
    }

    /// The operator or the methods that the name at this node, that of a call or a bare one, leads to where the names are
    /// worth that, each with the types that it takes there.
    fn named(&mut self, node: usize, worth: usize) -> BTreeSet<usize> {
        let types = self.types_in(worth);
        let fresh = self.checker.instantiated.get(&node).cloned();
        let mut there = Worth::default();
        for (variable, own) in fresh.into_iter().flatten() {
            let of = self.checker.types.substituted(own, &types);
            // What goes through a call twice is not followed: a type could grow for ever.
            let at_calls = self.checker.at_calls(own, node).into_iter();
            let mut once = at_calls.map(|(of, _)| of).chain([own]);
            if once.any(|known| self.checker.types.are_same(known, of)) {
                there.types.insert(variable, self.number_of_type(of));
            }
        }
        let worth = self.number_of_worth(there);
        let head = self.checker.tree.children(node).first();
        let line = Some(self.checker.line(head.copied().unwrap_or(node)));
        let forms = self.checker.leads_where(node, &types, false).into_iter();
        let forms = forms.map(|form| self.number_of(Function { form, worth, line }));
        forms.collect()
    }

    /// The names that stand in this place, and those behind the names of a `let` there.
    fn names_behind(&mut self, place: usize) -> BTreeSet<usize> {
        if let Some(known) = self.behind.get(&place) {
            return known.clone();
        }
        let scoped = self.checker.scoped;
        let mut found = BTreeSet::new();
        let mut todo = vec![place];
        while let Some(place) = todo.pop() {
            for node in place..scoped.ends[place] {
                self.looked_at += 1;
                let Some(&binding) = self.used.get(&node) else {
                    continue;
                };
                let of = &scoped.bindings[binding];
                if found.insert(binding) && scoped.roles[of.form()].is_let() {
                    todo.push(of.expression);
                }
            }
        }
        self.behind.insert(place, found.clone());
        found
    }

    /// The functions that the names there are worth, and those that the names in these are.
    fn within(&self, worth: usize) -> BTreeSet<usize> {
        let mut found = BTreeSet::new();
        let mut todo = vec![worth];
        while let Some(worth) = todo.pop() {
            for &function in self.worths[worth].functions.values().flatten() {
                if found.insert(function) {
                    todo.push(self.functions[function].worth);
                }
            }
        }
        found
    }

    /// These for an operator that may call itself: one that holds functions from here comes beside them instead of around
    /// them. Otherwise each call could put one more around the others, for ever.
    fn unwound(&mut self, functions: BTreeSet<usize>, worth: usize) -> BTreeSet<usize> {
        let held = self.within(worth);
        let mut found = BTreeSet::new();
        for function in functions {
            let mut within = self.within(self.functions[function].worth);
            if held.contains(&function) || within.is_disjoint(&held) {
                found.insert(function);
                continue;
            }
            within.insert(function);
            for function in within {
                let worth = NOTHING;
                let of = self.functions[function];
                found.insert(self.number_of(Function { worth, ..of }));
            }
        }
        found
    }

    /// What such a function computes when this call calls it where the names are worth that, or, without a call, the
    /// library: its body, and each default that the call leaves in place. Without what the names are worth the functions
    /// that the call gives count already where they stand.
    fn run_by(
        &mut self,
        function: usize,
        call: Option<usize>,
        worth: Option<usize>,
    ) -> (Option<Body>, Vec<Body>) {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let Function {
            form, worth: own, ..
        } = self.functions[function];
        let args = call.map_or(&[][..], |call| &tree.children(call)[1..]);
        let defop = match scoped.roles[form] {
            Role::Defop(defop) => Some(defop),
            _ => None,
        };
        let in_a_circle = defop.is_some_and(|defop| self.counted.holds(defop));
        let (mut there, mut defaults) = (self.worths[own].clone(), Vec::new());
        for (number, param) in scoped.params_of(form).iter().enumerate() {
            let mut numbers = 0..args.len();
            let given =
                numbers.find(|&k| meant::number_of(tree, scoped, args, k, form) == Some(number));
            let default = defop.and_then(|of| *scoped.defops[of].defaults.get(number)?);
            let mut functions = match (given, default, worth) {
                (Some(given), _, Some(worth)) => self.from(args[given], worth),
                (None, Some(default), _) => {
                    defaults.push((default, NOTHING));
                    self.from(default, NOTHING)
                }
                _ => continue,
            };
            if in_a_circle {
                functions = self.unwound(functions, worth.unwrap_or(NOTHING));
            }
            if let Some(&binding) = self.bindings.get(param)
                && !functions.is_empty()
            {
                there.functions.insert(binding, functions);
            }
        }
        let there = self.number_of_worth(there);
        let body = tree.children(form).last();
        (body.map(|&body| (body, there)), defaults)
    }

    /// The bodies that what stands at this place computes: of the functions called there, of those named there without a
    /// call, and of the instances with which the library mixes there; each with the line there. Or only of what is lifted
    /// there, or mixed texel by texel.
    fn begun(&mut self, (place, worth): Body, at: At, by_texel: bool) -> Vec<(Body, u32)> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        // Per element the functions that a call gives count already where they stand.
        let given = (at == At::Cpu && !by_texel).then_some(worth);
        let mut found = Vec::new();
        self.looked_at += scoped.ends[place] - place;
        self.is_large |= self.looked_at > MOST_LOOKED_AT;
        if self.is_large {
            return found;
        }
        for node in place..scoped.ends[place] {
            let is_a_head = || {
                let up = tree.parent(node).filter(|&up| tree.children(up)[0] == node);
                up.is_some_and(|up| matches!(scoped.roles[up], Role::Apply(_)))
            };
            let (functions, call) = match scoped.roles[node] {
                Role::Call { .. } | Role::Apply(_) if !by_texel || self.checker.is_lifted(node) => {
                    (self.called_at(node, worth), Some(node))
                }
                Role::Bare { .. } if !by_texel => (self.named(node, worth), None),
                _ if !by_texel && self.used.contains_key(&node) && !is_a_head() => {
                    (self.behind_a_name(self.used[&node], worth), None)
                }
                _ if scoped.mixes(tree, node) => {
                    let types = self.types_in(worth);
                    let forms = self.checker.leads_where(node, &types, by_texel).into_iter();
                    let forms = forms.map(|form| {
                        self.number_of(Function {
                            form,
                            worth: NOTHING,
                            line: None,
                        })
                    });
                    (forms.collect(), None)
                }
                _ => continue,
            };
            let line = self.checker.line(node);
            for function in functions {
                let (body, defaults) = self.run_by(function, call, given);
                found.extend(body.into_iter().chain(defaults).map(|body| (body, line)));
            }
        }
        found
    }

    /// These bodies and those they reach, each with its line or with that of the first call. On the CPU it follows the
    /// functions that a call gives; per element all that stands there counts. The first ones are followed already.
    fn reached(&mut self, found: &mut Vec<(Body, At)>, followed: usize) {
        let mut seen: HashSet<(Body, At)> = found.iter().copied().collect();
        let mut next = followed;
        while let Some(&(body, at)) = found.get(next) {
            next += 1;
            for (body, line) in self.begun(body, at, false) {
                let at = if at == At::There { At::By(line) } else { at };
                if seen.insert((body, at)) {
                    found.push((body, at));
                }
            }
            self.is_large |= found.len() > MOST_KNOWN;
            if self.is_large {
                return;
            }
        }
    }

    /// What the program computes, once for each way in which it may be called: the forms on the top level and each body
    /// with what its names are worth there; of an operator that nothing calls, with its defaults.
    fn computed(&mut self) -> Vec<Body> {
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let tops = tree.tops().iter();
        let mut found: Vec<(Body, At)> = tops.map(|&top| ((top, NOTHING), At::Cpu)).collect();
        self.reached(&mut found, 0);
        for defop in scoped.defops.iter().filter(|of| !of.free) {
            let body = tree.children(defop.node).last();
            if found.iter().any(|((place, _), _)| Some(place) == body) {
                continue;
            }
            let function = self.number_of(Function {
                form: defop.node,
                worth: NOTHING,
                line: None,
            });
            let (body, defaults) = self.run_by(function, None, None);
            let followed = found.len();
            let more = body.into_iter().chain(defaults);
            found.extend(more.map(|body| (body, At::Cpu)));
            self.reached(&mut found, followed);
        }
        found.into_iter().map(|(body, _)| body).collect()
    }

    /// The bodies that compute texel by texel because a call is lifted, or because the library mixes so.
    fn lifted(&mut self, computed: &[Body]) -> Vec<(Body, At)> {
        let mut found = Vec::new();
        for &body in computed {
            let begun = self.begun(body, At::Cpu, true).into_iter();
            found.extend(begun.map(|(body, line)| (body, At::By(line))));
        }
        found
    }

    /// The bodies of the functions that come to these nodes, or the nodes themselves where they are bodies.
    fn bodies_at(&mut self, nodes: &[usize], computed: &[Body]) -> Vec<(Body, At)> {
        let scoped = self.checker.scoped;
        let mut found = Vec::new();
        for &node in nodes {
            let there = computed.iter();
            let there = there.filter(|&&(place, _)| place <= node && node < scoped.ends[place]);
            let there: BTreeSet<usize> = there.map(|&(_, worth)| worth).collect();
            let before = found.len();
            for &worth in &there {
                for function in self.from(node, worth) {
                    let at = self.functions[function].line.map_or(At::There, At::By);
                    let (body, defaults) = self.run_by(function, None, None);
                    found.extend(body.into_iter().chain(defaults).map(|body| (body, at)));
                }
            }
            if found.len() == before {
                found.extend(there.into_iter().map(|worth| ((node, worth), At::There)));
            }
        }
        found
    }

    fn with_reached(&mut self, mut found: Vec<(Body, At)>) -> Vec<GpuBody> {
        let mut seen = HashSet::new();
        found.retain(|&body| seen.insert(body));
        self.reached(&mut found, 0);
        let bodies = found.into_iter().map(|((node, _), at)| GpuBody {
            node,
            line: match at {
                At::By(line) => Some(line),
                _ => None,
            },
        });
        bodies.collect()
    }
}
