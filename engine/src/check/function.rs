//! `fn` and the calls of its value (`50-fn`): FN-05, FN-08, FN-10, TYPE-03, TYPE-04, TYPE-13,
//! DEFOP-34.
//!
//! The reason to stop here is [`FN_FINDINGS`]: what a finding over a `fn`, a `defop` or a function
//! value is, such as one on a type where `Unit` or a parameter reaches into a `fn` (#434).

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::types::Type;
use super::{
    CODE_OF_A_FINDING, Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS, Node, UNSEEN,
    before_each, span, within,
};
use crate::read::{Item, Tree};
use crate::scope::{COLLECTION_FINDINGS, FN_FINDINGS, Role, Scoped};

/// What the whole program says about its functions before any type is known.
pub(super) struct Functions {
    /// Whether this node is the expression of a binding.
    expressions: Vec<bool>,
    /// For each binding, whether a call of its value is given something with a name or a call in
    /// it.
    named_argument: Vec<bool>,
    /// Which nodes stand in a `fn`.
    pub(super) in_fn: Vec<bool>,
    /// For each binding the leaves of its uses, in reading order.
    uses_of: Vec<Vec<usize>>,
    /// For each node, and for the end, how many uses of a parameter used more than once come
    /// before it.
    shared: Vec<usize>,
    /// For each node, and for the end, how many `prev` come before it.
    prevs: Vec<usize>,
    /// For each node, and for the end, how many calls of the value of a name come before it.
    applies: Vec<usize>,
    /// Whether the value of one name is called twice.
    called_twice: bool,
}

impl Functions {
    pub(super) fn of(tree: &Tree<'_>, scoped: &Scoped) -> Functions {
        let nodes = tree.nodes();
        let mut expressions = vec![false; nodes.len()];
        for binding in &scoped.bindings {
            expressions[binding.expression] = true;
        }
        let mut named_argument = vec![false; scoped.bindings.len()];
        let mut in_fn = vec![false; nodes.len()];
        for (id, role) in scoped.roles.iter().enumerate() {
            if let (Role::Apply(used), Item::Seq { children, .. }) = (role, &nodes[id].item) {
                let named = |&k: &usize| {
                    scoped.roles[k..scoped.ends[k]].iter().any(|r| {
                        matches!(
                            r,
                            Role::Name(_) | Role::Apply(_) | Role::Call { .. } | Role::Bare { .. }
                        )
                    })
                };
                named_argument[scoped.uses[*used].binding] |= children[1..].iter().any(named);
            }
            if matches!(role, Role::Fn { .. }) {
                in_fn[id..scoped.ends[id]].fill(true);
            }
        }
        let mut uses_of: Vec<Vec<usize>> = vec![Vec::new(); scoped.bindings.len()];
        for used in &scoped.uses {
            uses_of[used.binding].push(used.node);
        }
        for uses in &mut uses_of {
            uses.sort_unstable();
        }
        let several = several_uses_of_a_parameter(scoped, &uses_of);
        let mut shared = vec![0];
        for (node, several) in several.into_iter().enumerate() {
            shared.push(shared[node] + usize::from(several));
        }
        Functions {
            expressions,
            named_argument,
            in_fn,
            uses_of,
            shared,
            prevs: before_each(nodes.len(), |id| {
                matches!(scoped.roles[id], Role::Prev { .. })
            }),
            applies: before_each(nodes.len(), |id| matches!(scoped.roles[id], Role::Apply(_))),
            called_twice: calls_one_twice(scoped, 0..nodes.len()),
        }
    }

    /// Whether a use of a parameter that is used more than once stands in this node.
    pub(super) fn shares(&self, scoped: &Scoped, id: usize) -> bool {
        self.shared[scoped.ends[id]] > self.shared[id]
    }

    /// Whether a `prev` stands in this node.
    pub(super) fn holds_a_prev(&self, scoped: &Scoped, id: usize) -> bool {
        self.prevs[scoped.ends[id]] > self.prevs[id]
    }

    /// Whether a call of the value of a name stands in this node.
    pub(super) fn holds_a_call(&self, scoped: &Scoped, id: usize) -> bool {
        self.applies[scoped.ends[id]] > self.applies[id]
    }

    /// Whether the node is the name of a `fn` that has another use: whether a finding there is one
    /// of two uses that need two types (FN-10), no rule says where the `fn` alone would not fit
    /// either.
    pub(super) fn used_again(&self, scoped: &Scoped, node: usize) -> bool {
        let Role::Name(used) = scoped.roles[node] else {
            return false;
        };
        let binding = scoped.uses[used].binding;
        let expression = scoped.bindings[binding].expression;
        matches!(scoped.roles[expression], Role::Fn { .. }) && self.uses_of[binding].len() > 1
    }

    /// Whether an argument of a call of a name holds that name, as a call or as a value.
    fn call_into_themselves(&self, scoped: &Scoped) -> bool {
        scoped.roles.iter().enumerate().any(|(id, role)| {
            let Role::Apply(used) = role else {
                return false;
            };
            let used = &scoped.uses[*used];
            // The use at the head is the first one in the call.
            let uses = &self.uses_of[used.binding];
            let next = uses.partition_point(|&at| at <= used.node);
            uses.get(next).is_some_and(|&at| at < scoped.ends[id])
        })
    }

    /// Whether any parameter is used more than once.
    pub(super) fn any_shared(&self) -> bool {
        self.shared.last().is_some_and(|&uses| uses > 0)
    }
}

impl Checker<'_, '_> {
    /// A `fn` (FN-01): a function of its parameters that gives the last expression of its body.
    pub(super) fn check_fn(&mut self, id: usize, params: &[usize], body: &[usize]) -> Node {
        let line = self.line(id);
        let (&last, before_last) = body.split_last().expect("a body has an expression");
        self.unit_before_last(before_last);
        let of = self.known[last];
        let mut node = UNSEEN;
        for &k in body {
            node.take(self.known[k]);
        }
        let params: Vec<Type> = params
            .iter()
            .map(|&p| {
                let given = self.known[p].given;
                given.any_type().expect("a parameter has a variable")
            })
            .collect();
        let result = match self.now(of.given) {
            Given::Typed(t) => t,
            // Without the types of the ports: what a reader gives fits every type.
            _ if self.faults.is_empty() && self.is_untyped_by_a_reader(last) => Type::Unknown,
            other => {
                let result = self.types.var(line);
                self.types.spoil(result);
                self.beside.push(result);
                if let Some(t) = other.any_type() {
                    self.types.spoil(t);
                    self.lost.push((result, t));
                }
                result
            }
        };
        node.given = Given::Typed(self.types.function(&params, result));
        node
    }

    /// Whether the result of a `fn` whose last expression has a finding is checked where the `fn`
    /// goes, no rule says.
    pub(super) fn lost_results(&mut self) {
        for (result, own) in std::mem::take(&mut self.lost) {
            let (result, own) = (self.seen(result), self.seen(own));
            if !matches!(result, Type::Var(_) | Type::Unknown)
                && (own == Type::Unknown || !self.alike(Some(result), Some(own)))
            {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
    }

    /// The leaf of a parameter of a `fn`.
    pub(super) fn check_arg(&mut self, id: usize) -> Node {
        let line = self.line(id);
        let of = self.place(id).or_else(|| self.raster_for(id));
        let of = of.unwrap_or_else(|| self.types.var(line));
        Node {
            given: Given::Typed(of),
            names: Some((line, line)),
            outer: id,
            bare: true,
            ..UNSEEN
        }
    }

    /// A call of the value of a name.
    pub(super) fn check_apply(&mut self, id: usize, used: usize) -> Node {
        let nodes = self.tree.nodes();
        let scoped = self.scoped;
        let line = nodes[id].line;
        let Item::Seq { children, .. } = &nodes[id].item else {
            unreachable!("a call is a bracket")
        };
        let head = self.name(used, nodes[children[0]].line);
        let given = &children[1..];
        let mut node = Node {
            names: head.names,
            outer: head.outer,
            named: true,
            applied: true,
            ..UNSEEN
        };
        for &k in given {
            node.names = span(node.names, self.known[k].names);
            node.outer = node.outer.min(self.known[k].outer);
            node.flawed |= self.known[k].flawed;
        }
        if head.tainted || given.iter().any(|&k| self.known[k].tainted) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let same_line = within(node.names, line) && children.iter().all(|&k| nodes[k].line == line);
        let args: Vec<Given> = given
            .iter()
            .map(|&k| self.now(self.known[k].given))
            .collect();
        self.raster_among(&args);
        let binding = scoped.uses[used].binding;
        let expression = scoped.bindings[binding].expression;
        let own = self.own.get(&expression).copied();
        // A `fn` given to itself: which of its uses a finding names, no rule says.
        let own_argument = given.iter().any(|&k| {
            let uses = &self.functions.uses_of[binding];
            let first = uses.partition_point(|&use_at| use_at < k);
            uses.get(first)
                .is_some_and(|&use_at| use_at < scoped.ends[k])
        });
        let faults = self.faults.len();
        let by_a_name: Vec<bool> = given
            .iter()
            .map(|&k| self.known[k].named || self.known[k].applied)
            .collect();
        node.given = self.apply(line, head.given, &args, &by_a_name, own, same_line);
        // Where only its uses fix the type of a name in an argument, this call may be one of two
        // uses that need two types (TYPE-03).
        let by_uses = given.iter().any(|&k| {
            let of = &self.known[k];
            let shape = of.given.any_type().map(|t| self.types.innermost(t));
            of.names.is_some() && of.anchor.is_none() && matches!(shape, Some(Type::Number(_)))
        });
        if (own_argument || by_uses) && self.faults.len() > faults {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // Where a call of this name is given something with a name in it, the model may name that
        // name with `E-TYP-09` where FN-10 speaks of two uses: no rule says which it is.
        let two = self.faults[faults..].iter().any(|f| f.code == "E-TYP-10");
        if two && self.functions.named_argument[binding] {
            self.unstated(FN_FINDINGS);
        }
        node
    }

    /// Keeps the type of a function that is the expression of a binding, as it is before any use.
    pub(super) fn keep_own(&mut self, id: usize) {
        if self.functions.expressions[id]
            && let Given::Typed(of) = self.now(self.known[id].given)
            && self.types.is_function(of)
        {
            let copied = self.types.copy(&mut self.numbers, of, &mut HashMap::new());
            self.own.insert(id, copied);
        }
    }

    /// Whether a finding at this node may be one of two uses that need two types (TYPE-03), which
    /// no rule says: it holds two calls of the value of one name, or what stands in it comes
    /// through a call and some name is called twice.
    pub(super) fn meets_another_call(&self, id: usize) -> bool {
        let scoped = self.scoped;
        self.functions.called_twice && self.over_a_call(id)
            || calls_one_twice(scoped, id..scoped.ends[id])
    }

    /// Whether the type of something that stands in this node comes through a call of the value of
    /// a name.
    pub(super) fn over_a_call(&self, id: usize) -> bool {
        match &self.tree.nodes()[id].item {
            Item::Seq { children, .. } => children.iter().any(|&k| self.known[k].applied),
            Item::Leaf(_) => false,
        }
    }

    /// Whether a call of the value of a name has an argument whose type comes through such a call.
    fn calls_over_a_call(&self) -> bool {
        let nodes = self.tree.nodes().iter().zip(&self.scoped.roles);
        nodes.into_iter().any(|(node, role)| match &node.item {
            Item::Seq { children, .. } if matches!(role, Role::Apply(_)) => {
                children[1..].iter().any(|&k| self.known[k].applied)
            }
            _ => false,
        })
    }

    /// Where a finding may be one that the model gives at another place or with another code.
    pub(super) fn findings_on_calls(&mut self) {
        // In a `fn` with parameters that nothing calls by a name, no rule says what the result of
        // a call in its body has to do with them.
        if self.faults.iter().any(|f| f.code != "E-TYP-01")
            && uncalled_with_a_call(self.scoped, &self.known)
        {
            self.unstated(FN_FINDINGS);
        }
        // Where a cell gives such a call its type, a finding in the call may be one of the cell
        // (PREV-12), which no rule says.
        if self.fixed_by_a_cell && !self.faults.is_empty() {
            self.unstated(CODE_OF_A_FINDING);
        }
        // Where the value of a call goes back into the same `fn`, or a call is given what comes
        // through another one, a finding around it may be the one of two uses that need two types
        // (TYPE-03), which no rule says.
        if self.faults.iter().any(|f| f.code == "E-TYP-09")
            && (self.functions.call_into_themselves(self.scoped) || self.calls_over_a_call())
        {
            self.unstated(FN_FINDINGS);
        }
    }

    /// A call of the value of a name (20-expressions, FN-05): the value is a function of as many
    /// parameters as there are arguments, and they have its types. `own` is the type of the
    /// name's expression before any use, where that is a function; `by_a_name` which arguments have
    /// their type from a name.
    fn apply(
        &mut self,
        line: u32,
        head: Given,
        args: &[Given],
        by_a_name: &[bool],
        own: Option<Type>,
        same_line: bool,
    ) -> Given {
        let head = self.now(head);
        let Given::Typed(of) = head else {
            // No rule says what a call of what has no type brings.
            if head.any_type().is_some() {
                self.unstated(NUMBER_OF_FINDINGS);
            }
            self.passed_over = true;
            for arg in args {
                if let Some(t) = arg.any_type() {
                    self.types.spoil(t);
                }
            }
            return Given::Spoiled(None);
        };
        let mut types = Vec::new();
        for &arg in args {
            types.push(match arg {
                Given::Typed(t) => t,
                _ => {
                    self.passed_over = true;
                    let open = self.types.var(line);
                    self.types.spoil(open);
                    // Whether the parameter has the type that a finding touches, no rule says: it
                    // must make no difference.
                    if let Some(t) = arg.any_type().map(|t| self.types.now(t)) {
                        if matches!(t, Type::Defined(_) | Type::Rigid(_) | Type::Made(_)) {
                            self.unstated(NUMBER_OF_FINDINGS);
                        }
                        self.lost.push((open, t));
                    }
                    open
                }
            });
        }
        let before = (self.faults.len(), self.torn.len());
        let function = self.types.as_function(of);
        let function = function.map(|(params, result)| (params.to_vec(), result));
        let given = if let Some((params, result)) = function {
            if params.len() != types.len() {
                // DEFOP-34. Where another use fixed the number, the finding could be that of two
                // uses (TYPE-03).
                if own.is_none() {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                self.fault("E-AUFRUF-01", line);
                Given::Spoiled(None)
            } else if params
                .iter()
                .zip(&types)
                .zip(by_a_name)
                .all(|((&p, &a), &named)| {
                    if named {
                        self.brings(p);
                    }
                    self.unify(p, a)
                })
            {
                Given::Typed(self.given_by_a_fn(result, line))
            } else {
                self.misfit(line, &types, own);
                Given::Spoiled(None)
            }
        } else if let Type::Var(_) = of {
            let result = self.types.var(line);
            let wanted = self.types.function(&types, result);
            if self.unify(of, wanted) {
                Given::Typed(result)
            } else {
                self.unstated(NUMBER_OF_FINDINGS);
                Given::Spoiled(None)
            }
        } else if of == Type::Unknown {
            // What it takes and gives, nobody knows (TYPE-06, TYPE-07).
            for &t in &types {
                self.meet_unknown(t);
            }
            Given::Typed(Type::Unknown)
        } else {
            // A value that is no function (TYPE-04). Whether a collection there is one where an
            // element is expected (COLL-03), no rule says.
            self.stranger(&[of]);
            if self.types.is_collection(of) {
                self.unstated(COLLECTION_FINDINGS);
            }
            self.fault_on(&[of], "E-TYP-09", line);
            Given::Spoiled(None)
        };
        if (self.faults.len(), self.torn.len()) != before {
            for &t in &types {
                self.types.spoil(t);
            }
            self.types.spoil(of);
            if !same_line {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        given
    }

    /// Arguments that do not have the types of the parameters. Where the expression of the name
    /// takes them by itself, another use needs other types: `E-TYP-10` (FN-10, TYPE-03). Else
    /// `E-TYP-09` (TYPE-04).
    fn misfit(&mut self, line: u32, args: &[Type], own: Option<Type>) {
        let Some(own) = own else {
            // A parameter, or a name whose expression is another name: which of the uses the
            // finding names, no rule says.
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        };
        // Two parameters of one type that is not fixed: whether the type that one of the arguments
        // brings to both is asked for too, such as for `=` or for an instance, no rule says.
        let plain = |t: &Type| {
            let t = self.types.now(*t);
            matches!(
                t,
                Type::Number(_) | Type::Bool | Type::String | Type::Keyword
            )
        };
        let asks = !self.scoped.interfaces.is_empty() || !args.iter().all(plain);
        if asks && self.has_parameters_of_one_type(own) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let mut made = HashMap::new();
        let own = self.types.copy(&mut self.numbers, own, &mut made);
        let args: Vec<Type> = args
            .iter()
            .map(|&a| self.types.copy(&mut self.numbers, a, &mut made))
            .collect();
        let result = self.types.var(line);
        let wanted = self.types.function(&args, result);
        match self.clash(own, wanted) {
            None => self.fault("E-TYP-10", line),
            Some((a, b)) => {
                self.fault("E-TYP-09", line);
                // Over a name the model gives the code of a collection for an element, or of an
                // element for a collection (COLL-03, COLL-61), over anything else it does not.
                if self.types.is_collection(a) != self.types.is_collection(b) {
                    self.unstated(COLLECTION_FINDINGS);
                }
            }
        }
    }

    /// Whether something that nothing has fixed lies in the types of two parameters of a function.
    fn has_parameters_of_one_type(&mut self, function: Type) -> bool {
        let params = self.types.as_function(function);
        let params = params.map_or(Vec::new(), |(params, _)| params.to_vec());
        let mut met = HashSet::new();
        params.into_iter().any(|param| {
            let mut open = Vec::new();
            self.types.open(param, &mut HashSet::new(), &mut open);
            open.into_iter().any(|of| !met.insert(of))
        })
    }
}

/// Which nodes are a use of a parameter of a `fn`, itself or through other names, a `let` or an
/// `if`, where one of the names on that way is used more than once.
fn several_uses_of_a_parameter(scoped: &Scoped, uses_of: &[Vec<usize>]) -> Vec<bool> {
    /// Whether the value of a node is that of a parameter, and over how many uses.
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum Way {
        None,
        Once,
        Several,
    }
    let of_a_use = |ways: &[Way], binding: usize| {
        let way = ways[scoped.bindings[binding].expression];
        match way {
            Way::Once if uses_of[binding].len() > 1 => Way::Several,
            way => way,
        }
    };
    let mut ways = vec![Way::None; scoped.roles.len()];
    // An expression comes after what stands in it and after the bindings it can read.
    for &id in &scoped.order {
        ways[id] = match &scoped.roles[id] {
            Role::Arg => Way::Once,
            Role::Name(used) => of_a_use(&ways, scoped.uses[*used].binding),
            Role::Body { body, .. } => body.last().map_or(Way::None, |&last| ways[last]),
            Role::If {
                then, otherwise, ..
            } => ways[*then].max(ways[*otherwise]),
            _ => Way::None,
        };
    }
    let mut several = vec![false; scoped.roles.len()];
    for used in &scoped.uses {
        several[used.node] = of_a_use(&ways, used.binding) == Way::Several;
    }
    several
}

/// Whether two calls of the value of one name are among these nodes.
fn calls_one_twice(scoped: &Scoped, nodes: Range<usize>) -> bool {
    let mut called = HashSet::new();
    scoped.roles[nodes]
        .iter()
        .any(|role| matches!(role, Role::Apply(used) if !called.insert(scoped.uses[*used].binding)))
}

/// Whether a `fn` with parameters that no call by a name calls uses one of them and calls a name
/// whose expression can give a `fn`, or reads a name whose type comes through such a call.
fn uncalled_with_a_call(scoped: &Scoped, known: &[Node]) -> bool {
    let called: HashSet<usize> = scoped
        .roles
        .iter()
        .filter_map(|role| match role {
            Role::Apply(used) => Some(scoped.bindings[scoped.uses[*used].binding].expression),
            _ => None,
        })
        .collect();
    let calls = before_each(scoped.roles.len(), |node| {
        let used = match scoped.roles[node] {
            Role::Apply(used) => used,
            Role::Name(_) => return known[node].applied,
            _ => return false,
        };
        let expression = scoped.bindings[scoped.uses[used].binding].expression;
        matches!(
            scoped.roles[expression],
            Role::Fn { .. }
                | Role::Body { .. }
                | Role::If { .. }
                | Role::Caught
                | Role::Apply(_)
                | Role::Bare { .. }
        )
    });
    // For each parameter of such a `fn`, that `fn`.
    let mut of: HashMap<usize, usize> = HashMap::new();
    for (id, role) in scoped.roles.iter().enumerate() {
        if let Role::Fn { params, .. } = role
            && !called.contains(&id)
            && calls[scoped.ends[id]] > calls[id]
        {
            of.extend(params.iter().map(|&p| (p, id)));
        }
    }
    scoped.uses.iter().any(|used| {
        let fn_of = of.get(&scoped.bindings[used.binding].expression);
        fn_of.is_some_and(|&id| (id..scoped.ends[id]).contains(&used.node))
    })
}
