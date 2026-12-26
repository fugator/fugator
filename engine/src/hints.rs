//! The hint on a function that reads something of the context in which it stands and is called in
//! another one (`W-HINWEIS-03`): `(entered?)` (FN-17, FN-18), `tick-dt` and `tick-rate` (FN-19), and
//! `random` and `new-id` (FN-20). It stands at the call of a name that has the function, or the bare name of
//! a `defop` (FN-16), for its value, and at the call of a `defop` or of a method that passes the function on and calls
//! it in another context (FN-24, IFACE-42).
//!
//! A name has it by a `let`, also through further names and through what a `defop`, a `fn` or a method gives back.
//! Which methods a call may run its type says, so the hints come once the types are known. A call has its hint once
//! (FIND-06).

use std::collections::{HashMap, HashSet};

use crate::read::Tree;
use crate::scope::{Defop, Hole, Role, Scoped};
use crate::time::Moment;

/// Where the functions of a program stand, and where their values go.
struct Program<'s, 'a> {
    tree: &'s Tree<'a>,
    scoped: &'s Scoped,
    /// For each call of a method those that it may run.
    methods: &'s HashMap<usize, Vec<usize>>,
    /// For each node the innermost branch or body around it that is a context for `(entered?)` (FN-18).
    context: Vec<Option<usize>>,
    /// The leaves of the uses of each name.
    uses: Vec<Vec<usize>>,
    /// For each leaf that is a use, its binding.
    used: HashMap<usize, usize>,
    /// The name that a `let` binds to the value of an expression.
    names: HashMap<usize, usize>,
    /// The binding of each leaf that binds a name.
    bindings: HashMap<usize, usize>,
    /// Each parameter that its `fn`, `defop` or method gives back: the function and the number.
    given_back: HashSet<(usize, usize)>,
}

/// What a function reads where it stands.
struct Reading<'r> {
    /// Whether the `fn` at this node reads it.
    by_a_fn: &'r dyn Fn(usize) -> bool,
    /// Whether the bare name of this `defop` does.
    by_a_name: &'r dyn Fn(usize) -> bool,
    /// The innermost context of this kind around a node.
    context: &'r [Option<usize>],
}

/// The functions that a call may call, each with the number of the parameter that one of its arguments goes to, where it
/// goes to one.
struct GivenTo {
    call: usize,
    parameters: Vec<(usize, usize)>,
}

/// Which parameters are called, by their bindings.
#[derive(Default)]
struct Called {
    /// Somewhere.
    at_all: HashSet<usize>,
    /// In another context than the function stands whose parameter it is.
    elsewhere: HashSet<usize>,
}

/// The branches of an `if`, also of one with too few or too many parts and of one that is a stage of a chain not
/// written as one, of a `match` or of an `xfade`, the body of
/// a `for-each`, or the steps of a `sequence` (STEP-37).
fn branches_of<'s>(tree: &'s Tree<'_>, scoped: &'s Scoped, node: usize) -> &'s [usize] {
    match &scoped.roles[node] {
        // A later case of a `cond` is no branch, but holds one (COND-03).
        Role::If { otherwise, .. } if tree.goes_on(*otherwise) => &tree.children(node)[2..3],
        Role::If { .. } => &tree.children(node)[2..],
        Role::Apart(_) | Role::Other if tree.head(node) == Some("if") => {
            tree.children(node).get(2..).unwrap_or_default()
        }
        Role::Match { branches, .. } | Role::Fade { branches, .. } => branches,
        Role::ForEach { body, .. } => body,
        Role::Sequence(steps) => steps,
        _ => &[],
    }
}

/// For each node the innermost branch of an `if`, a `match` or an `xfade`, or expression in the body of a
/// `for-each`, `every-when` or `reset-when`, around it (FN-18).
fn contexts(tree: &Tree<'_>, scoped: &Scoped) -> Vec<Option<usize>> {
    let mut contexts = vec![None; tree.nodes().len()];
    // A node comes before what stands in it.
    for node in 0..contexts.len() {
        for &child in tree.children(node) {
            contexts[child] = contexts[node];
        }
        let inside: &[usize] = match &scoped.roles[node] {
            Role::ResetWhen { body, .. } | Role::EveryWhen { body, .. } => body,
            _ => branches_of(tree, scoped, node),
        };
        for &child in inside {
            contexts[child] = Some(child);
        }
    }
    contexts
}

impl<'s, 'a> Program<'s, 'a> {
    fn new(
        tree: &'s Tree<'a>,
        scoped: &'s Scoped,
        methods: &'s HashMap<usize, Vec<usize>>,
    ) -> Program<'s, 'a> {
        let mut uses = vec![Vec::new(); scoped.bindings.len()];
        for used in &scoped.uses {
            uses[used.binding].push(used.node);
        }
        let leaves = scoped.bindings.iter().enumerate();
        let by_a_let = leaves
            .clone()
            .filter(|(_, of)| scoped.roles[of.form()].is_let());
        let mut program = Program {
            tree,
            scoped,
            methods,
            context: contexts(tree, scoped),
            uses,
            used: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            names: by_a_let
                .map(|(binding, of)| (of.expression, binding))
                .collect(),
            bindings: leaves.map(|(binding, of)| (of.name, binding)).collect(),
            given_back: HashSet::new(),
        };
        program.given_back = program.all_given_back();
        program
    }

    /// Whether the innermost context around the node does not hold `of`.
    fn is_elsewhere(&self, contexts: &[Option<usize>], node: usize, of: usize) -> bool {
        contexts[node].is_some_and(|around| of < around || of >= self.scoped.ends[around])
    }

    /// The leaves of the parameters of a `fn`, of a `defop` or of a method.
    fn params_of(&self, function: usize) -> &'s [usize] {
        match &self.scoped.roles[function] {
            Role::Fn { params, .. } => params,
            Role::Defop(defop) => &self.scoped.defops[*defop].params,
            _ => &[],
        }
    }

    /// The functions that a call may call, as far as the text and the types show them: a `defop`, the `fn` to which a
    /// `let` binds the name, or the methods of the instances for the type there.
    fn called_by(&self, call: usize) -> &[usize] {
        let one = match &self.scoped.roles[call] {
            Role::Call { defop, .. } => {
                let of = &self.scoped.defops[*defop];
                if of.method.is_some() {
                    return self.methods.get(&call).map_or(&[], Vec::as_slice);
                }
                &of.node
            }
            Role::Apply(used) => {
                let of = &self.scoped.bindings[self.scoped.uses[*used].binding];
                if !matches!(self.scoped.roles[of.expression], Role::Fn { .. }) {
                    return &[];
                }
                &of.expression
            }
            _ => return &[],
        };
        std::slice::from_ref(one)
    }

    /// The number of the parameter that this argument of a call goes to, also where the arguments do not fit the
    /// parameters: then there may be none.
    fn number_of(&self, args: &[usize], arg: usize, function: usize) -> Option<usize> {
        let Role::Defop(defop) = self.scoped.roles[function] else {
            return Some(arg);
        };
        let defop = &self.scoped.defops[defop];
        if defop.free {
            return Some(arg);
        }
        match arg.checked_sub(defop.positional()) {
            None => Some(arg),
            Some(named) if named % 2 == 1 => defop.number_of(self.tree.keyword(args[arg - 1])?),
            Some(_) => None,
        }
    }

    /// The argument that a call of the function gives to this parameter.
    fn given_for(&self, call: usize, function: usize, number: usize) -> Option<usize> {
        let args = &self.tree.children(call)[1..];
        let mut numbers = 0..args.len();
        let of = numbers.find(|&arg| self.number_of(args, arg, function) == Some(number));
        of.map(|arg| args[arg])
    }

    /// The binding of the parameter with this number; `_` binds nothing (DEFOP-36).
    fn param(&self, function: usize, number: usize) -> Option<usize> {
        let leaf = self.params_of(function).get(number)?;
        self.bindings.get(leaf).copied()
    }

    /// Where the value at this place goes, if it is an argument of a call.
    fn given_to(&self, place: usize) -> Option<GivenTo> {
        let call = self.tree.parent(place)?;
        let functions = self.called_by(call);
        if functions.is_empty() {
            return None;
        }
        let args = &self.tree.children(call)[1..];
        // The parts of a form stand in the order of their nodes.
        let arg = args.binary_search(&place).ok()?;
        let functions = functions.iter();
        let parameters = functions.filter_map(|&of| Some((of, self.number_of(args, arg, of)?)));
        Some(GivenTo {
            call,
            parameters: parameters.collect(),
        })
    }

    /// Whether it is an argument of an operator whose body the checker does not read (box `options`).
    fn is_unread_at(&self, place: usize) -> bool {
        let call = self.tree.parent(place).map(|call| &self.scoped.roles[call]);
        matches!(call, Some(Role::Hole { args, of: Hole::Defop }) if args.contains(&place))
    }

    /// The place whose value a call of the function gives.
    fn end_of(&self, function: usize) -> Option<usize> {
        self.tree.children(function).last().copied()
    }

    /// The parameters that a `fn`, a `defop` or a method gives back: the value of its body is that of the parameter,
    /// through names, `let`, `do` and calls of others that give theirs back. One that calls itself on the way gives
    /// nothing back.
    fn all_given_back(&self) -> HashSet<(usize, usize)> {
        let functions = (0..self.scoped.roles.len())
            .filter(|&node| matches!(self.scoped.roles[node], Role::Fn { .. } | Role::Defop(_)));
        let mut todo: Vec<(usize, usize)> = functions
            .filter_map(|function| Some((function, self.end_of(function)?)))
            .collect();
        let mut back = HashSet::new();
        // The calls that give what these functions give back, each with the function it ends.
        let mut waiting: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        let mut seen = HashSet::new();
        while let Some((function, mut place)) = todo.pop() {
            let inside = function..self.scoped.ends[function];
            // A value may go in a circle through names.
            while seen.insert((function, place)) {
                if gives_its_last(self.tree, self.scoped, place) {
                    place = *self.tree.children(place).last().expect("the head");
                } else if let Some(&binding) = self.used.get(&place) {
                    let of = &self.scoped.bindings[binding];
                    if of.form() == function {
                        let mut params = self.params_of(function).iter();
                        let number = params
                            .position(|&param| param == of.name)
                            .expect("a parameter");
                        back.insert((function, number));
                        let waiting = waiting.get(&function).into_iter().flatten();
                        todo.extend(waiting.filter_map(|&(caller, call)| {
                            Some((caller, self.given_for(call, function, number)?))
                        }));
                        break;
                    }
                    if self.names.get(&of.expression) != Some(&binding)
                        || !inside.contains(&of.expression)
                    {
                        break;
                    }
                    place = of.expression;
                } else {
                    for &called in self.called_by(place) {
                        waiting.entry(called).or_default().push((function, place));
                        let numbers = 0..self.params_of(called).len();
                        let numbers = numbers.filter(|&number| back.contains(&(called, number)));
                        todo.extend(numbers.filter_map(|number| {
                            Some((function, self.given_for(place, called, number)?))
                        }));
                    }
                    break;
                }
            }
        }
        back
    }

    /// The places where the value of these goes, each with the use of a name that it comes from: through the
    /// names that a `let` binds to it, and the calls that give it back.
    fn way_of(&self, from: &[usize]) -> Vec<(usize, usize)> {
        let mut todo: Vec<(usize, usize)> = from.iter().map(|&node| (node, node)).collect();
        let mut way = Vec::new();
        let mut seen = HashSet::new();
        while let Some((used, node)) = todo.pop() {
            let place = value_place(self.tree, self.scoped, node);
            if !seen.insert(place) {
                continue;
            }
            way.push((used, place));
            if let Some(&name) = self.names.get(&place) {
                todo.extend(self.uses[name].iter().map(|&used| (used, used)));
            } else if let Some(to) = self.given_to(place)
                && to.parameters.iter().any(|of| self.given_back.contains(of))
            {
                todo.push((used, to.call));
            }
        }
        way
    }

    /// The calls of the function whose value stands at the first of these places.
    fn calls_on(&self, way: &[(usize, usize)]) -> impl Iterator<Item = usize> {
        way.iter().filter_map(|&(_, place)| {
            let call = self.tree.parent(place)?;
            let is_called = matches!(self.scoped.roles[call], Role::Apply(_));
            (is_called && self.tree.children(call)[0] == place).then_some(call)
        })
    }

    /// The parameters that are called, by the functions they belong to or by those that these pass them on to
    /// (FN-24). What else gets one counts as calling it there (FN-23), but what only gives it back does not, nor
    /// does an operator that gets it as `_` or whose body the checker does not read.
    fn called(&self, contexts: &[Option<usize>]) -> Called {
        // For each parameter those that are passed on to it, and whether that happens in another context.
        let mut passed_on: HashMap<usize, Vec<(usize, bool)>> = HashMap::new();
        let mut todo = Vec::new();
        for (function, role) in self.scoped.roles.iter().enumerate() {
            if !matches!(role, Role::Fn { .. } | Role::Defop(_)) {
                continue;
            }
            for number in 0..self.params_of(function).len() {
                let Some(param) = self.param(function, number) else {
                    continue;
                };
                for (used, place) in self.way_of(&self.uses[param]) {
                    if self.names.contains_key(&place)
                        || self.end_of(function) == Some(place)
                        || self.is_unread_at(place)
                    {
                        continue;
                    }
                    let is_away = self.is_elsewhere(contexts, used, function);
                    let Some(to) = self.given_to(place) else {
                        todo.push((param, is_away));
                        continue;
                    };
                    for (function, number) in to.parameters {
                        if let Some(to) = self.param(function, number) {
                            passed_on.entry(to).or_default().push((param, is_away));
                        }
                    }
                }
            }
        }
        let mut called = Called::default();
        while let Some((param, is_away)) = todo.pop() {
            let is_new = called.at_all.insert(param);
            let is_new_there = is_away && called.elsewhere.insert(param);
            for &(from, is_there) in passed_on.get(&param).into_iter().flatten() {
                if is_new || is_new_there {
                    todo.push((from, is_there || is_new_there));
                }
            }
        }
        called
    }

    /// Whether the function at this node, a `fn` or the bare name of a `defop`, reads something there.
    fn is_reading(&self, reading: &Reading<'_>, node: usize) -> bool {
        match self.scoped.roles[node] {
            Role::Fn { .. } => (reading.by_a_fn)(node),
            Role::Bare { defop, .. } => (reading.by_a_name)(defop),
            _ => false,
        }
    }

    /// The calls with a hint for what is read: those of a name that has the function for its value (FN-16,
    /// FN-17), and those of a `defop` or a method that pass it on (FN-24, IFACE-42).
    fn hints(&self, reading: &Reading<'_>) -> HashSet<usize> {
        let mut found = HashSet::new();
        // The function that stands at a place.
        let mut arrived = HashMap::new();
        for of in (0..self.scoped.roles.len()).filter(|&node| self.is_reading(reading, node)) {
            let way = self.way_of(&[of]);
            let calls = self.calls_on(&way);
            found.extend(calls.filter(|&call| self.is_elsewhere(reading.context, call, of)));
            arrived.extend(way.iter().map(|&(_, place)| (place, of)));
        }
        if arrived.is_empty() {
            return found;
        }
        let called = self.called(reading.context);
        for (&place, &of) in &arrived {
            if let Some(to) = self.given_to(place)
                && matches!(self.scoped.roles[to.call], Role::Call { .. })
            {
                let is_away = self.is_elsewhere(reading.context, to.call, of);
                let by_place = match is_away {
                    true => &called.at_all,
                    false => &called.elsewhere,
                };
                let mut parameters = to.parameters.into_iter();
                let mut parameters = parameters.by_ref().filter_map(|(of, k)| self.param(of, k));
                if parameters.any(|param| by_place.contains(&param)) {
                    found.insert(to.call);
                }
            }
        }
        found
    }
}

/// The place whose value the node gives: a `let` and a `do` give what stands last in them.
pub(crate) fn value_place(tree: &Tree<'_>, scoped: &Scoped, mut node: usize) -> usize {
    while let Some(up) = tree.parent(node)
        && tree.children(up).last() == Some(&node)
        && gives_its_last(tree, scoped, up)
    {
        node = up;
    }
    node
}

/// Whether the node is a `let` or a `do`: the program's own `do` is called like any other function (LET-08,
/// DEFOP-08).
fn gives_its_last(tree: &Tree<'_>, scoped: &Scoped, node: usize) -> bool {
    match tree.head(node) {
        Some("let") => true,
        Some("do") => matches!(scoped.roles[node], Role::Body { .. }),
        _ => false,
    }
}

/// Which `defop` read something where they are called: those that do so themselves, and those that call one
/// without state there.
fn through_calls(
    scoped: &Scoped,
    mut reads: Vec<bool>,
    is_there: impl Fn(usize, usize) -> bool,
) -> Vec<bool> {
    let mut callers = vec![Vec::new(); reads.len()];
    for (defop, of) in scoped.defops.iter().enumerate() {
        for node in of.node..scoped.ends[of.node] {
            if let Some(called) = pure_call(scoped, node)
                && is_there(node, of.node)
            {
                callers[called].push(defop);
            }
        }
    }
    let mut grown: Vec<usize> = (0..reads.len()).filter(|&defop| reads[defop]).collect();
    while let Some(defop) = grown.pop() {
        for &caller in &callers[defop] {
            if !std::mem::replace(&mut reads[caller], true) {
                grown.push(caller);
            }
        }
    }
    reads
}

/// The `defop` without state that is called here (DEFOP-19).
fn pure_call(scoped: &Scoped, node: usize) -> Option<usize> {
    match scoped.roles[node] {
        Role::Call { defop, .. } => {
            let of = &scoped.defops[defop];
            (of.method.is_none() && !of.stateful).then_some(defop)
        }
        _ => None,
    }
}

/// For each node, and for the end, how many nodes before it are such.
fn counted(count: usize, is_such: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut before = vec![0; count + 1];
    for node in 0..count {
        before[node + 1] = before[node] + usize::from(is_such(node));
    }
    before
}

/// Which nodes read `(entered?)` where they stand: outside of their own branches and element bodies (FN-12,
/// FN-17), also through an operator without state that they call or name (FN-22).
fn reads_the_bit(tree: &Tree<'_>, scoped: &Scoped) -> Vec<bool> {
    let mut reads = vec![false; scoped.roles.len()];
    for node in (0..reads.len()).rev() {
        let itself = match scoped.roles[node] {
            Role::Entered { branch, .. } => branch.is_none(),
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let of = &scoped.defops[defop];
                of.reads && !of.stateful
            }
            _ => false,
        };
        let branches = branches_of(tree, scoped, node);
        let mut here = tree
            .children(node)
            .iter()
            .filter(|child| !branches.contains(child));
        reads[node] = itself || here.any(|&child| reads[child]);
    }
    reads
}

/// The lines of the hints on a program in which each call of a method may run these. None where the model finds one that
/// the engine does not.
pub(crate) fn hints(
    tree: &Tree<'_>,
    scoped: &Scoped,
    methods: &HashMap<usize, Vec<usize>>,
) -> Option<Vec<u32>> {
    let is_a_function = |role: &Role| matches!(role, Role::Fn { .. } | Role::Bare { .. });
    if !scoped.roles.iter().any(is_a_function) {
        return Some(Vec::new());
    }
    let program = Program::new(tree, scoped, methods);
    let count = scoped.roles.len();
    // FN-16, FN-17, FN-24.
    let bit = reads_the_bit(tree, scoped);
    let mut found = program.hints(&Reading {
        by_a_fn: &|node| bit[node],
        by_a_name: &|defop| scoped.defops[defop].reads,
        context: &program.context,
    });

    // FN-19: outside of the bodies of the `every-when` in it.
    let length = |role: &Role| matches!(role, Role::Moment(Moment::TickDt | Moment::TickRate));
    if scoped.roles.iter().any(length) {
        let slower = &scoped.slower;
        let is_there = |node: usize, of: usize| slower[node] == slower[of];
        let itself = |of: usize| {
            let mut nodes = of..scoped.ends[of];
            nodes.any(|node| length(&scoped.roles[node]) && is_there(node, of))
        };
        let of_defops = scoped.defops.iter().map(|of| itself(of.node)).collect();
        let of_defops = through_calls(scoped, of_defops, is_there);
        let by_a_call = |of: usize| {
            let mut nodes = of..scoped.ends[of];
            nodes.any(|node| {
                let called = pure_call(scoped, node);
                called.is_some_and(|defop| of_defops[defop]) && is_there(node, of)
            })
        };
        let of_the_tick = program.hints(&Reading {
            by_a_fn: &|node| itself(node) || by_a_call(node),
            by_a_name: &|defop| of_defops[defop],
            context: slower,
        });
        found.extend(of_the_tick);
    }

    // FN-20: at each call. The model takes what stands in a type of a `defop` for something that it reads, too.
    let placed = |role: &Role| matches!(role, Role::Make(maker) if maker.reads_its_place());
    let is_a_word_for_one = |node: usize| {
        matches!(scoped.roles[node], Role::Other)
            && matches!(tree.head(node), Some("random" | "new-id"))
    };
    let in_a_type = |of: &Defop| {
        let end = of.body.first().copied().unwrap_or(scoped.ends[of.node]);
        (of.node..end).any(is_a_word_for_one)
    };
    let in_types: Vec<bool> = scoped.defops.iter().map(in_a_type).collect();
    let is_misread = in_types.contains(&true);
    if is_misread || scoped.roles.iter().any(placed) {
        let own = counted(count, |node| placed(&scoped.roles[node]));
        let itself = |of: usize| own[scoped.ends[of]] > own[of];
        let itself_there = scoped.defops.iter().map(|of| itself(of.node));
        let itself_there: Vec<bool> = itself_there.collect();
        let calls_of_those = |of_defops: Vec<bool>| {
            let of_defops = through_calls(scoped, of_defops, |_, _| true);
            let called = counted(count, |node| {
                pure_call(scoped, node).is_some_and(|defop| of_defops[defop])
            });
            let functions =
                (0..count).filter(|&node| matches!(scoped.roles[node], Role::Fn { .. }));
            let functions = functions.filter(|&function| {
                itself(function) || called[scoped.ends[function]] > called[function]
            });
            let calls = functions.flat_map(|function| {
                let way = program.way_of(&[function]);
                program.calls_on(&way).collect::<Vec<_>>()
            });
            calls.collect::<HashSet<usize>>()
        };
        let of_the_place = calls_of_those(itself_there.clone());
        if is_misread {
            let either = itself_there.iter().zip(&in_types).map(|(a, b)| a | b);
            let misread = calls_of_those(either.collect());
            if !misread.is_subset(&(&found | &of_the_place)) {
                return None;
            }
        }
        found.extend(of_the_place);
    }

    let mut found: Vec<usize> = found.into_iter().collect();
    found.sort_unstable();
    let lines = found.into_iter().map(|call| tree.nodes()[call].line);
    Some(lines.collect())
}
