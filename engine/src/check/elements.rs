//! What computes for each element on the GPU, once for each way in which it may be called (GPU-35, GPU-88): which
//! functions come to a place, through names, through the parameters of a call and through what a call gives. Two calls of
//! one operator are kept apart, by the functions and by the types that each of them gives it.
//!
//! In a body that computes per element every function counts that stands there, called or only named. So does the
//! default of a parameter where the call gives nothing for it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::Checker;
use super::types::Type;
use super::ways::Counted;
use crate::calls::LARGE;
use crate::hints::gives_its_last;
use crate::meant;
use crate::part::FAULT;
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
pub(super) const NOTHING: usize = 0;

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
pub(super) type Body = (usize, usize);

/// A body that computes per element, or one that such a body reaches, once for each of the types that the type variables of
/// the operator around it stand for there.
#[derive(Clone)]
pub(super) struct Computed {
    pub(super) body: GpuBody,
    pub(super) types: Rc<HashMap<usize, Type>>,
}

pub(super) struct Elements<'c, 't, 'a> {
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
    /// The bodies that compute per element without a hole, in themselves and in all that they reach.
    whole: HashSet<Body>,
    deep: usize,
    looked_at: usize,
    pub(super) is_large: bool,
    /// Whether a call that is not known to fit keeps a function that holds itself apart from what it holds, as the model does
    /// where something in the program is wrong.
    apart: bool,
    /// Whether a function that holds itself came to a parameter by such a call, as far as that is asked.
    holds_itself: Option<bool>,
}

impl Checker<'_, '_> {
    /// The bodies that compute per element, and those they reach: of the function that comes to each of these nodes, whoever
    /// gives it, or the node itself where it is a body; and where they are asked for, those that compute texel by texel because
    /// a call is lifted or because the library mixes so. None where there is more to follow than the engine does.
    pub(super) fn per_element(&mut self, nodes: &[usize], with_the_lifted: bool) -> Vec<Computed> {
        let is_on_a_circle = self.scoped.on_circle.contains(&true);
        let is_wrong = is_on_a_circle || !self.found.is_empty();
        let mut elements = Elements::new(self);
        elements.holds_itself = is_wrong.then_some(false);
        let found = elements.all_there(nodes, with_the_lifted);
        if elements.is_large {
            self.unstated.get_or_insert(LARGE);
            return Vec::new();
        }
        if elements.holds_itself == Some(true) {
            // The model takes more functions than can come there, and may find something in one that no body on the GPU calls
            // (GPU-41, #1332).
            let mut elements = Elements::new(self);
            elements.apart = true;
            let by_the_model = elements.all_there(nodes, with_the_lifted);
            let bodies = |of: &[Computed]| of.iter().map(|of| of.body).collect::<HashSet<_>>();
            if elements.is_large || bodies(&by_the_model) != bodies(&found) {
                self.unstated.get_or_insert(FAULT);
            }
        }
        found
    }

    /// For each of these delegates the expressions whose values it gives: one of each function that comes there, whoever gives
    /// it. None where there is more to follow than the engine does.
    pub(super) fn values_given_by(&mut self, delegates: &[usize]) -> Vec<Vec<usize>> {
        let mut elements = Elements::new(self);
        let computed = elements.computed();
        let values = delegates.iter().map(|&delegate| {
            let mut values = Vec::new();
            for worth in elements.worths_around(delegate, &computed) {
                for function in elements.from(delegate, worth) {
                    let bodies = elements.run_by(function, None, None);
                    values.extend(bodies.first().map(|&(value, _)| value));
                }
            }
            let mut seen = HashSet::new();
            values.retain(|&value| seen.insert(value));
            values
        });
        let values = values.collect();
        if elements.is_large {
            self.unstated.get_or_insert(LARGE);
        }
        values
    }

    /// The calls with a body that computes per element, and the functions, in which a hole stands or a case is missing, or
    /// which reach one (GPU-20). Behind each whether that is so whatever the type variables around it stand for.
    pub(super) fn with_a_hole(
        &mut self,
        written: &[(usize, usize)],
        lifted: &[usize],
    ) -> HashMap<usize, bool> {
        let (tree, scoped) = (self.tree, self.scoped);
        let mut elements = Elements::new(self);
        let computed = elements.computed();
        let mut found = HashMap::new();
        for &(call, body) in written {
            elements.note_a_hole(&mut found, call, &computed, |elements, worth| {
                let mut bodies = Vec::new();
                for function in elements.from(body, worth) {
                    bodies.extend(elements.run_by(function, None, None));
                }
                if bodies.is_empty() {
                    bodies.push((body, worth));
                }
                bodies
            });
        }
        for &call in lifted {
            elements.note_a_hole(&mut found, call, &computed, |elements, worth| {
                let called = elements.called_at(call, worth).into_iter();
                let bodies = called.map(|function| elements.run_by(function, Some(call), None));
                bodies.flatten().collect()
            });
        }
        for node in 0..scoped.roles.len() {
            if scoped.mixes(tree, node) {
                elements.note_a_hole(&mut found, node, &computed, |elements, worth| {
                    let mixing = elements.mixing_at(node, worth, true).into_iter();
                    let bodies = mixing.map(|function| elements.run_by(function, None, None));
                    bodies.flatten().collect()
                });
            }
            if matches!(scoped.roles[node], Role::Fn { .. } | Role::Defop(_)) {
                elements.note_a_hole(&mut found, node, &computed, |elements, worth| {
                    let line = None;
                    let form = node;
                    let function = elements.number_of(Function { form, worth, line });
                    elements.run_by(function, None, None)
                });
            }
        }
        if elements.is_large {
            self.unstated.get_or_insert(LARGE);
        }
        found
    }

    /// Those of these `for-each` in whose body an `audio` that gives a voice computes, also in what it calls there: it counts
    /// like state (MEDIA-09). On the clock of the sound an `audio` gives samples (FILE-19).
    pub(super) fn with_voices(&mut self, each: &[usize]) -> HashSet<usize> {
        let (tree, scoped) = (self.tree, self.scoped);
        let clocks = &scoped.outside.clocks;
        let voices = (0..scoped.roles.len()).filter(|&node| {
            let gives_samples = |node| clocks.get(node).is_some_and(|of| of.samples || of.blocks);
            scoped.form_at(tree, node) == Some("audio") && !gives_samples(&node)
        });
        let voices: BTreeSet<usize> = voices.collect();
        let mut found = HashSet::new();
        if voices.is_empty() || each.is_empty() {
            return found;
        }
        let mut elements = Elements::new(self);
        let computed = elements.computed();
        for &each in each {
            let Role::ForEach { body, .. } = &scoped.roles[each] else {
                continue;
            };
            let mut bodies = Vec::new();
            for worth in elements.worths_around(each, &computed) {
                bodies.extend(body.iter().map(|&part| ((part, worth), At::Cpu)));
            }
            elements.reached(&mut bodies, 0);
            let mut bodies = bodies.into_iter();
            if bodies.any(|((body, _), _)| voices.range(body..scoped.ends[body]).next().is_some()) {
                found.insert(each);
            }
        }
        if elements.is_large {
            self.unstated.get_or_insert(LARGE);
        }
        found
    }
}

impl<'c, 't, 'a> Elements<'c, 't, 'a> {
    pub(super) fn new(checker: &'c mut Checker<'t, 'a>) -> Self {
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
            whole: HashSet::new(),
            deep: 0,
            looked_at: 0,
            is_large: false,
            apart: false,
            holds_itself: None,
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

    /// The `fn`, the operator or the method that this function is.
    pub(super) fn form_of(&self, function: usize) -> usize {
        self.functions[function].form
    }

    /// The names of methods of which a hole leaves open whether they lead to this one.
    pub(super) fn left_open_to(&self, method: usize) -> Vec<usize> {
        let ways = &self.checker.ways;
        let open = ways.places().filter(|&node| ways.is_left_open(node));
        let open = open.filter(|&node| ways.each_it_may_be(node).contains(&method));
        open.collect()
    }

    /// What this function computes where nothing runs it.
    pub(super) fn bodies_begun(&mut self, form: usize) -> Vec<Body> {
        let (worth, line) = (NOTHING, None);
        let function = self.number_of(Function { form, worth, line });
        self.run_by(function, None, None)
    }

    /// The types that the type variables of the operator around are worth.
    fn types_in(&self, worth: usize) -> HashMap<usize, Type> {
        let types = self.worths[worth].types.iter();
        types
            .map(|(&variable, &of)| (variable, self.types[of]))
            .collect()
    }

    /// The functions that the expression at this place gives, where the names are worth that.
    pub(super) fn from(&mut self, place: usize, worth: usize) -> BTreeSet<usize> {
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
                    let bodies = self.run_by(function, Some(place), Some(worth));
                    if let Some(&(value, there)) = bodies.first() {
                        found.extend(self.from(value, there));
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
    pub(super) fn called_at(&mut self, call: usize, worth: usize) -> BTreeSet<usize> {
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
        let fresh: Vec<(usize, Type)> = fresh.into_iter().flatten().collect();
        // Of a method only the type variable of its interface chooses where it leads (IFACE-11).
        let chooses = match self.checker.scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let of = &self.checker.scoped.defops[defop];
                of.method.map(|_| of.variables.start)
            }
            _ => None,
        };
        // What goes through a call twice is not followed: a type could grow for ever.
        let mut once = Vec::new();
        for &(variable, own) in &fresh {
            if chooses.is_none_or(|of| of == variable) {
                let at_calls = self.checker.at_calls(own, node).into_iter();
                once.extend(at_calls.map(|(of, _)| of).chain([own]));
            }
        }
        let mut there = Worth::default();
        for (variable, own) in fresh {
            let of = self.checker.types.substituted(own, &types);
            let is_known = |&known: &Type| self.checker.types.are_same(known, of);
            if once.iter().any(is_known) {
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

    /// Whether this function holds itself, whatever the names are worth there.
    fn is_within_itself(&self, function: usize) -> bool {
        let Function { form, worth, .. } = self.functions[function];
        let mut within = self.within(worth).into_iter();
        within.any(|of| self.functions[of].form == form)
    }

    /// Whether it is known that this call has the types of the function that it calls: each argument that of its parameter,
    /// and the call that of the body.
    fn is_known_to_fit(&mut self, form: usize, call: Option<usize>) -> bool {
        let Some(call) = call else {
            return false;
        };
        let (tree, scoped) = (self.checker.tree, self.checker.scoped);
        let args = &tree.children(call)[1..];
        let params = scoped.params_of(form);
        let given = (0..args.len()).filter_map(|k| {
            let number = meant::number_of(tree, scoped, args, k, form)?;
            Some((args[k], *params.get(number)?))
        });
        let mut pairs: Vec<(usize, usize)> = given.collect();
        let Some(&body) = scoped.body_of(form).last() else {
            return false;
        };
        pairs.push((call, body));
        pairs.into_iter().all(|(one, other)| {
            let [one, other] = [one, other].map(|node| self.checker.typ(node));
            let types = &mut self.checker.types;
            !types.has_open(one) && !types.has_any(one) && types.are_same(one, other)
        })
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
    /// library: its value first, then what else stands in its body, and each default that the call leaves in place. Without
    /// what the names are worth the functions that the call gives count already where they stand.
    pub(super) fn run_by(
        &mut self,
        function: usize,
        call: Option<usize>,
        worth: Option<usize>,
    ) -> Vec<Body> {
        self.run(function, call, worth, true)
    }

    /// The same where only a hole may call it: nobody knows what stands there for its named parameters (FIND-17).
    fn run_by_a_hole(&mut self, function: usize) -> Vec<Body> {
        self.run(function, None, None, false)
    }

    fn run(
        &mut self,
        function: usize,
        call: Option<usize>,
        worth: Option<usize>,
        with_defaults: bool,
    ) -> Vec<Body> {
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
        let functions = BTreeMap::new();
        let of_types = there.types.clone();
        let of_types = self.number_of_worth(Worth {
            functions,
            types: of_types,
        });
        for (number, param) in scoped.params_of(form).iter().enumerate() {
            let mut numbers = 0..args.len();
            let given =
                numbers.find(|&k| meant::number_of(tree, scoped, args, k, form) == Some(number));
            let default = defop.filter(|_| with_defaults);
            let default = default.and_then(|of| *scoped.defops[of].defaults.get(number)?);
            let mut functions = match (given, default, worth) {
                (Some(given), _, Some(worth)) => self.from(args[given], worth),
                (None, Some(default), _) => {
                    defaults.push((default, of_types));
                    self.from(default, of_types)
                }
                _ => continue,
            };
            let is_asked = self.apart || self.holds_itself == Some(false);
            let is_apart = is_asked
                && functions.iter().any(|&of| self.is_within_itself(of))
                && !self.is_known_to_fit(form, call);
            if is_apart {
                self.holds_itself = Some(true);
            }
            if in_a_circle || self.apart && is_apart {
                functions = self.unwound(functions, worth.unwrap_or(NOTHING));
            }
            if let Some(&binding) = self.bindings.get(param)
                && !functions.is_empty()
            {
                there.functions.insert(binding, functions);
            }
        }
        let there = self.number_of_worth(there);
        let body = scoped.body_of(form).iter().rev();
        body.map(|&part| (part, there)).chain(defaults).collect()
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
                _ if scoped.mixes(tree, node) => (self.mixing_at(node, worth, by_texel), None),
                _ => continue,
            };
            let line = self.checker.line(node);
            for function in functions {
                let bodies = self.run_by(function, call, given).into_iter();
                found.extend(bodies.map(|body| (body, line)));
            }
        }
        found
    }

    /// The methods with which the library mixes at this node; or only those with which it does so texel by texel.
    pub(super) fn mixing_at(
        &mut self,
        node: usize,
        worth: usize,
        by_texel: bool,
    ) -> BTreeSet<usize> {
        let types = self.types_in(worth);
        let forms = self.checker.leads_where(node, &types, by_texel).into_iter();
        let forms = forms.map(|form| {
            self.number_of(Function {
                form,
                worth: NOTHING,
                line: None,
            })
        });
        forms.collect()
    }

    /// Notes this place if a hole stands in the bodies that this gives for it: once for each of the types that the type
    /// variables around it stand for.
    fn note_a_hole(
        &mut self,
        found: &mut HashMap<usize, bool>,
        place: usize,
        computed: &[Body],
        bodies: impl Fn(&mut Self, usize) -> Vec<Body>,
    ) {
        let tree = self.checker.tree;
        let belongs = |body: usize| {
            self.checker.is_in(place, body) || tree.parent(body).is_some_and(|form| form == place)
        };
        let around = computed.iter().filter(|&&(body, _)| belongs(body));
        let types = around.map(|&(_, worth)| self.worths[worth].types.clone());
        let mut types: Vec<BTreeMap<usize, usize>> = types.filter(|of| !of.is_empty()).collect();
        types.sort_unstable();
        types.dedup();
        if types.is_empty() {
            types.push(BTreeMap::new());
        }
        let mut met = BTreeSet::new();
        for types in types {
            let functions = BTreeMap::new();
            let worth = self.number_of_worth(Worth { functions, types });
            let bodies = bodies(self, worth);
            met.insert(self.meets_a_hole(bodies));
        }
        if met.contains(&true) {
            // Of the slots of a `draw` one is enough.
            *found.entry(place).or_insert(false) |= met.len() == 1;
        }
    }

    /// Whether a hole stands in one of these bodies, which compute per element, or in one that they reach.
    fn meets_a_hole(&mut self, bodies: Vec<Body>) -> bool {
        let mut seen: HashSet<Body> = bodies.iter().copied().collect();
        let mut todo = bodies;
        while let Some(body) = todo.pop() {
            if self.whole.contains(&body) {
                continue;
            }
            if self.checker.is_unfinished(body.0) {
                return true;
            }
            for (body, _) in self.begun(body, At::There, false) {
                if seen.insert(body) {
                    todo.push(body);
                }
            }
            self.is_large |= seen.len() > MOST_KNOWN;
            if self.is_large {
                return false;
            }
        }
        self.whole.extend(seen);
        false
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
            let followed = found.len();
            let meant = &self.checker.meant;
            let bodies = match meant.is_called_by_holes(tree, scoped, defop.node, &[]) {
                true => self.run_by_a_hole(function),
                false => self.run_by(function, None, None),
            };
            let bodies = bodies.into_iter();
            found.extend(bodies.map(|body| (body, At::Cpu)));
            self.reached(&mut found, followed);
        }
        found.into_iter().map(|(body, _)| body).collect()
    }

    /// What [`Checker::per_element`] finds.
    fn all_there(&mut self, nodes: &[usize], with_the_lifted: bool) -> Vec<Computed> {
        let computed = self.computed();
        let mut found = match with_the_lifted {
            true => self.lifted(&computed),
            false => Vec::new(),
        };
        found.extend(self.bodies_at(nodes, &computed));
        self.with_reached(found)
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

    /// What the names are worth in the bodies in which this node stands, each once.
    fn worths_around(&self, node: usize, computed: &[Body]) -> BTreeSet<usize> {
        let there = computed.iter();
        let there = there.filter(|&&(place, _)| self.checker.is_in(node, place));
        there.map(|&(_, worth)| worth).collect()
    }

    /// The bodies of the functions that come to these nodes, or the nodes themselves where they are bodies.
    fn bodies_at(&mut self, nodes: &[usize], computed: &[Body]) -> Vec<(Body, At)> {
        let mut found = Vec::new();
        for &node in nodes {
            let there = self.worths_around(node, computed);
            let before = found.len();
            for &worth in &there {
                for function in self.from(node, worth) {
                    let at = self.functions[function].line.map_or(At::There, At::By);
                    let bodies = self.run_by(function, None, None).into_iter();
                    found.extend(bodies.map(|body| (body, at)));
                }
            }
            // What gives on a hole may give a function (FIND-17).
            let is_a_body = self.checker.is_the_body_of_a_loop(node);
            if found.len() == before && (is_a_body || !self.checker.is_only_a_hole(node)) {
                found.extend(there.into_iter().map(|worth| ((node, worth), At::There)));
            }
        }
        found
    }

    /// These and those they reach, each once for its line and for its types.
    fn with_reached(&mut self, mut found: Vec<(Body, At)>) -> Vec<Computed> {
        let mut seen = HashSet::new();
        found.retain(|&body| seen.insert(body));
        self.reached(&mut found, 0);
        let (mut seen, mut types) = (HashSet::new(), HashMap::new());
        let mut bodies = Vec::new();
        for ((node, worth), at) in found {
            let line = match at {
                At::By(line) => Some(line),
                _ => None,
            };
            let body = GpuBody { node, line };
            let of = &self.worths[worth].types;
            if !seen.insert((body, of.clone())) {
                continue;
            }
            let there = types.entry(of.clone());
            let types = there
                .or_insert_with(|| Rc::new(self.types_in(worth)))
                .clone();
            bodies.push(Computed { body, types });
        }
        bodies
    }
}
