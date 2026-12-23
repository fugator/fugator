//! `prev` (`40-state`): the start value alone gives a cell its type (PREV-07, PREV-11), and what
//! is written into the cell is expected to have it (PREV-12).
//!
//! The reason to stop here alone, which #362 asks: [`TYPE_OF_A_START`], which type a start value
//! gives its cell, where that is a `Float` that no literal with a point or bare name in it makes,
//! where two `prev` of one name have start values of two types, or where the type expected around
//! the cell may reach into a name in the start value. No rule says whether what is done with a cell
//! may reach into the name (PREV-07 against TYPE-02), and the model decides it by the order in which
//! its code looks.

use std::collections::HashSet;

use super::types::{Number, Type};
use super::{
    Checker, FINDINGS_ON_PREV_AND_IF, Given, NUMBER_OF_FINDINGS, Node, UNSEEN, before_each,
    code_of_a, span, within,
};
use crate::Finding;
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::port;
use crate::read::{Item, Tree};
use crate::scope::{FN_FINDINGS, NAMES, RASTER_TYPES, Role, Scoped, Target};

/// The reason to stop where no rule says which type a start value gives its cell.
const TYPE_OF_A_START: &str = "type of a start value";

/// Where an expression has its type from.
#[derive(Clone, Copy, Default)]
pub(super) struct Sources {
    /// From something in it that is no name and no call of the value of one.
    itself: bool,
    /// Through an empty list, or through a collection that an operation takes.
    pub(super) collection: bool,
    /// As the elements of a collection that an operation computes with as numbers.
    numbers: bool,
    /// Through what an operation calls for each element or step.
    calls: bool,
    /// From the elements of a `retain` over a list that has the type of its elements only from a
    /// name.
    retained: bool,
    /// From the field `value` of such an element: at the start value of a `prev` the model has not
    /// followed the name yet and finds no type.
    unfixed: bool,
}

impl Sources {
    fn or(self, other: Sources) -> Sources {
        Sources {
            itself: self.itself || other.itself,
            collection: self.collection || other.collection,
            numbers: self.numbers || other.numbers,
            calls: self.calls || other.calls,
            retained: self.retained || other.retained,
            unfixed: self.unfixed || other.unfixed,
        }
    }
}
/// The reason to stop at a `prev` that looks back at a field of a record or a vector. By PREV-04 its
/// cell is that of the name; the model gives it one of its own (#312).
pub(crate) const PREV_OF_A_FIELD: &str = "prev on a field path";

impl Checker<'_, '_> {
    /// Where each expression has its type from, as far as the text shows it.
    pub(super) fn sources(&mut self) -> &[Sources] {
        let scoped = self.scoped;
        self.sources.get_or_insert_with(|| {
            let mut of = vec![Sources::default(); scoped.roles.len()];
            // An expression comes after what stands in it and after the bindings it can read.
            for &id in &scoped.order {
                let itself = Sources {
                    itself: true,
                    ..Sources::default()
                };
                let collection = Sources {
                    collection: true,
                    ..Sources::default()
                };
                of[id] = match &scoped.roles[id] {
                    Role::List(items) if items.is_empty() => collection,
                    Role::List(items) => {
                        let items = items.iter().map(|&k| of[k]);
                        items.fold(Sources::default(), Sources::or)
                    }
                    Role::Operation {
                        of: head,
                        args,
                        options,
                    } => {
                        let first = args.first().map_or(itself, |&k| of[k]);
                        match head {
                            Operation::Range
                            | Operation::Count
                            | Operation::Any
                            | Operation::All => itself,
                            Operation::Append => {
                                let second = args.get(1).map_or(itself, |&k| of[k]);
                                first.or(second).or(collection)
                            }
                            _ if head.is_aggregate() => {
                                let options = options.iter().map(|&(_, value)| of[value]);
                                let numbers = Sources {
                                    numbers: true,
                                    ..collection
                                };
                                options.fold(first.or(numbers), Sources::or)
                            }
                            _ => Sources {
                                collection: true,
                                calls: true,
                                retained: first.retained
                                    || *head == Operation::Retain && !first.itself,
                                ..first
                            },
                        }
                    }
                    // An operator over what a call gives has its type from there.
                    Role::Operator(_) => match &self.tree.nodes()[id].item {
                        Item::Seq { children, .. } => Sources {
                            calls: children[1..].iter().any(|&k| of[k].calls),
                            ..itself
                        },
                        Item::Leaf(_) => itself,
                    },
                    Role::Name(used) => {
                        let of = of[scoped.bindings[scoped.uses[*used].binding].expression];
                        let mut fields = self.tree.leaf(id).unwrap_or_default().split('.').skip(1);
                        Sources {
                            itself: false,
                            numbers: false,
                            unfixed: of.unfixed || of.retained && fields.any(|f| f == "value"),
                            ..of
                        }
                    }
                    Role::Prev {
                        start: Some(start), ..
                    } => of[*start].or(collection),
                    Role::If {
                        then, otherwise, ..
                    } => of[*then].or(of[*otherwise]),
                    Role::Body { body, .. }
                    | Role::ResetWhen { body, .. }
                    | Role::EveryWhen { body, .. } => {
                        body.last().map_or(Sources::default(), |&k| of[k])
                    }
                    // An element has the type its collection gives it.
                    Role::Element(Some(k)) => Sources {
                        collection: true,
                        ..of[*k]
                    },
                    Role::ForEach { body, .. } => Sources {
                        collection: true,
                        ..of[body[body.len() - 1]]
                    },
                    Role::Arg | Role::Apply(_) | Role::Fn { .. } | Role::Other => {
                        Sources::default()
                    }
                    _ => itself,
                };
            }
            of
        })
    }

    /// A `prev`: what its start value is (PREV-07).
    pub(super) fn check_prev(&mut self, id: usize, target: Target, start: Option<usize>) -> Node {
        let line = self.tree.nodes()[id].line;
        let Some(start) = start else {
            return self.node_of_a_target(target);
        };
        let looked_at = match target {
            Target::Name(used) => self.scoped.bindings[self.scoped.uses[used].binding].expression,
            Target::Expression(k) | Target::Given(k) => k,
        };
        if self.is_open(self.known[looked_at]) {
            self.looks_at_open.insert(id);
        }
        // What stands in the head of an island the model does not type.
        if !self.scoped.is_in_a_head(id) {
            self.cells.push(id);
        }
        let node = self.node_of_a_target(target);
        let node = self.started(node, start, line);
        self.no_function(node.given, node.named, "E-FUNKTION-02", line);
        node
    }

    /// What a `prev` is by its start value, beside what is known of what it looks back at (PREV-07).
    pub(super) fn started(&mut self, node: Node, start: usize, line: u32) -> Node {
        let of = self.known[start];
        let node = self.node_of_a_start(node, start);
        // A field of a value whose record only a later use or the call of a value shows: the model
        // looks for it before.
        let later = matches!(self.scoped.roles[start], Role::Name(_))
            && !self.fields_of(start).is_empty()
            && (of.applied || self.is_open(of));
        if later || self.sources()[start].unfixed {
            self.unstated(TYPE_OF_A_START);
        }
        // The model finds no type for a start value of the type of a field of a place.
        if let Given::Typed(Type::Number(group)) = node.given
            && self.numbers.is_lent(group)
        {
            self.unstated(RASTER_TYPES);
        }
        if matches!(node.given, Given::Typed(Type::Events(_))) {
            self.open.get_or_insert(port::CARRIED);
        }
        // Whether that its elements have no type is a finding beside one of a type that it has, no
        // rule says.
        if !self.faults.is_empty()
            && let Given::Spoiled(Some(of)) = self.now(of.given)
            && self.types.is_collection(of)
            && self.sources()[start].collection
        {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        // A list with no element and no name in it has no whole type, and what is written into the
        // cell does not give it one (PREV-07, COLL-60).
        if let Given::Typed(shape) = of.given
            && !of.bare
        {
            let innermost = self.types.innermost(shape);
            let open = matches!(innermost, Type::Var(_));
            let sources = self.sources()[start];
            // An `Int`, as a literal without a point is one (PREV-08).
            let int = match innermost {
                Type::Number(group) => sources.numbers && self.numbers.settled(group),
                _ => false,
            };
            if of.outer < start {
                let operator = matches!(self.scoped.roles[start], Role::Operator(_));
                if sources.collection && !sources.itself && !int || operator && sources.calls {
                    self.unstated(TYPE_OF_A_START);
                }
            } else if open && self.types.as_collection(self.types.at(shape)).is_none() {
                // A call that says nothing of its type: what stands around the cell fixes it.
                self.unstated(TYPE_OF_A_START);
            } else if open {
                // The calls of a function in it can still fix it.
                if sources.calls {
                    self.unstated(TYPE_OF_A_START);
                }
                self.fault("E-TYP-01", line);
                self.types.give_up(innermost);
            }
        }
        node
    }

    /// What is known of a `prev` by what it looks back at alone. That may be checked later; it is
    /// compared with the type of the cell once every expression has its type.
    pub(super) fn node_of_a_target(&self, target: Target) -> Node {
        let nodes = self.tree.nodes();
        let target_node = match target {
            Target::Name(used) => self.scoped.uses[used].node,
            Target::Expression(k) | Target::Given(k) => k,
        };
        let mut node = Node {
            given: Given::Spoiled(None),
            names: Some((nodes[target_node].line, nodes[target_node].line)),
            ..UNSEEN
        };
        if let Target::Expression(k) = target {
            node.names = span(node.names, self.known[k].names);
            node.flawed = self.known[k].flawed;
        }
        node
    }

    /// What is known of a `prev` with this start value, which gives it its type (PREV-07), beside what
    /// is known of what it looks back at.
    pub(super) fn node_of_a_start(&mut self, around: Node, start: usize) -> Node {
        let of = self.known[start];
        let mut node = Node {
            given: match of.given {
                Given::NoValue => Given::Spoiled(None),
                given => given,
            },
            names: span(around.names, of.names),
            bare: false,
            applied: of.applied || of.bare && of.outer < start,
            chosen: of.named,
            flawed: around.flawed || of.flawed,
            ..of
        };
        // A number that neither it nor a name from outside makes a `Float` is an `Int` (PREV-08,
        // NUM-08).
        if let Some(shape) = of.given.any_type()
            && let Type::Number(group) = self.types.innermost(shape)
            && of.anchor.is_none()
            && of.outer >= start
        {
            self.numbers.fix_int(group);
            node.anchor = self.numbers.kind(group);
        }
        node
    }

    /// In a `fn` what a `prev` writes is expected where it stands, before the uses of the `fn` fix
    /// more.
    pub(super) fn written_in_a_fn(&mut self, id: usize) {
        if let Role::Prev {
            target,
            start: Some(_),
            delay: None,
        } = self.scoped.roles[id]
            && self.functions.in_fn[id]
            && !matches!(target, Target::Name(used) if self.scoped.uses[used].forward)
        {
            if self.cells.last() == Some(&id) {
                self.cells.pop();
            }
            self.written(id);
        }
    }

    /// What is written into each cell (PREV-12).
    pub(super) fn written_at_last(&mut self) {
        let before = self.faults.len();
        for id in std::mem::take(&mut self.cells) {
            self.written(id);
        }
        if before != self.faults.len() && before > 0 {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// The value that goes into the cell of the `prev` at `id` is expected to have the type of the
    /// cell (PREV-12).
    fn written(&mut self, id: usize) {
        let scoped = self.scoped;
        let tree = self.tree;
        let nodes = tree.nodes();
        let Role::Prev {
            target,
            start: Some(start),
            delay: None,
        } = scoped.roles[id]
        else {
            unreachable!("a prev with a start value")
        };
        let line = nodes[id].line;
        let (mut cell, of) = (self.known[id], self.known[start]);
        let (expression, target_node) = match target {
            Target::Expression(k) | Target::Given(k) => (k, k),
            Target::Name(used) => {
                let used = &scoped.uses[used];
                (scoped.bindings[used.binding].expression, used.node)
            }
        };
        // In a `fn` the model looks at what is written also where it is ambiguous which of two
        // bindings that is (LET-04).
        if matches!(target, Target::Name(used) if scoped.uses[used].ambiguous)
            && self.functions.in_fn[id]
        {
            self.unstated(NAMES);
        }
        self.beside(start, expression, true);
        let mut written = self.known[expression];
        cell.given = self.now(cell.given);
        written.given = self.now(written.given);
        // An operator over a parameter that nothing has fixed yet: what is written would give the
        // cell its type here, and the start value does (PREV-07).
        if matches!(scoped.roles[start], Role::Operator(_))
            && matches!(cell.given, Given::Typed(Type::Var(_)))
        {
            self.unstated(TYPE_OF_A_START);
        }
        let same_line = nodes[start].line == line
            && nodes[target_node].line == line
            && within(self.known[id].names, line)
            && within(of.names, line)
            && within(written.names, line);
        let before = self.faults.len();
        if let Item::Leaf(text) = nodes[target_node].item
            && leaf::kind(text) == Kind::FieldPath
            && !matches!(target, Target::Given(_))
        {
            match written.given {
                Given::Typed(Type::Unknown) => {}
                Given::Typed(Type::Defined(_) | Type::Vector { .. } | Type::Var(_)) => {
                    self.unstated(PREV_OF_A_FIELD);
                }
                Given::Typed(of) if self.types.as_retained(of).is_some() => {
                    self.unstated(PREV_OF_A_FIELD);
                }
                // No other type holds a field (REC-04), other than the place of a texel.
                Given::Typed(of) => {
                    self.stranger(&[of]);
                    self.fault_on(&[of], "E-TYP-11", line);
                }
                _ => self.unstated(NUMBER_OF_FINDINGS),
            }
        } else {
            // Two lists of numbers meet as their elements do.
            let (cell, written_as) = match (cell.given, written.given) {
                (Given::Typed(a), Given::Typed(b)) => {
                    let (a, b) = self.types.peeled(a, b);
                    (Given::Typed(a), Given::Typed(b))
                }
                other => other,
            };
            match (cell, written_as) {
                (Given::Typed(Type::Number(a)), Given::Typed(Type::Number(b))) => {
                    if !self.numbers.join(a, b) {
                        // Where only its uses fix the type of what is written, the finding could be
                        // theirs (TYPE-03).
                        if written.anchor.is_none() {
                            self.unstated(NUMBER_OF_FINDINGS);
                        }
                        self.fault("E-TYP-05", line);
                    }
                }
                (Given::Typed(a), Given::Typed(b)) => {
                    self.fixed_by_a_cell |= matches!(b, Type::Var(_)) && written.applied;
                    if !self.unify(a, b) {
                        // Beside the finding on a cell that holds a function (FN-27), whether
                        // another function in it is one of the types too, no rule says.
                        if self.types.is_function(a) && self.types.is_function(b) {
                            self.unstated(NUMBER_OF_FINDINGS);
                        }
                        self.fault_on(&[a, b], "E-TYP-05", line);
                    }
                }
                (a, b) => {
                    self.passed_over = true;
                    self.meet_flawed(a, b);
                    // Whether what stands in a `fn` beside a start value with a finding is looked
                    // at, no rule says.
                    let function = b.any_type().is_some_and(|t| self.types.is_function(t));
                    if function || !self.alike(a.any_type(), b.any_type()) {
                        self.unstated(NUMBER_OF_FINDINGS);
                    }
                }
            }
        }
        if self.faults.len() != before {
            for t in [cell.given.any_type(), written.given.any_type()]
                .into_iter()
                .flatten()
            {
                self.types.spoil(t);
            }
            if !same_line {
                self.unstated(FINDINGS_ON_PREV_AND_IF);
            }
            // Nor does a rule say it where a later use has fixed the type of what is written.
            if self.sources()[target_node].calls || self.looks_at_open.contains(&id) {
                self.unstated(code_of_a(written));
            }
            // PREV-12 gives the code at the expression that is written. Where that is no bare name
            // and its type comes from one, the model gives the finding at the name's uses, with
            // another code, and no rule does.
            if matches!(target, Target::Expression(_)) && (written.named || written.applied) {
                self.unstated(code_of_a(written));
            }
            // As much holds for a name bound in the start value of another cell to one from outside.
            let bound_at = match target {
                Target::Name(used) => scoped.bindings[scoped.uses[used].binding].expression,
                Target::Expression(_) | Target::Given(_) => id,
            };
            let mut starts = scoped.roles.iter().filter_map(|role| match role {
                Role::Prev { start, .. } => *start,
                _ => None,
            });
            if written.named
                && starts.any(|of| (of..scoped.ends[of]).contains(&bound_at) && of <= id)
            {
                self.unstated(code_of_a(written));
            }
        }
    }

    /// Stops where a name from outside a start value makes its cell a `Float` and no rule says that
    /// it may, and where a finding may carry the type expected around the cell into such a name.
    pub(super) fn starts(&mut self) {
        let scoped = self.scoped;
        for role in &scoped.roles {
            let (Role::Prev {
                start: Some(start), ..
            }
            | Role::PrevOfUnknown { start: Some(start) }) = *role
            else {
                continue;
            };
            let of = self.known[start];
            if of.outer >= start {
                continue;
            }
            let shape = of.given.any_type().map(|t| self.types.innermost(t));
            let float = matches!(shape, Some(Type::Number(group))
                if self.numbers.kind(group) == Some(Number::Float));
            // Over a name whose type comes from another one, the model does not always find the
            // type of an operator in a start value.
            let number = matches!(shape, Some(Type::Number(_)));
            if float && !of.pointed && !(of.bare && of.anchor == Some(Number::Float))
                || number && (of.chained || of.applied && !of.bare)
                || of.named && self.faults.len() > self.apart
                // Beside a value with a finding, its type may be the wrong one, too.
                || number && of.anchor.is_none() && !of.bare && self.passed_over
            {
                self.unstated(TYPE_OF_A_START);
            }
        }
    }

    /// The model finds no whole type for a start value that holds a call of the value of a name, also
    /// where the signature of that function gives it one: no rule says so. Nor for one whose type
    /// nothing fixes, such as in a `fn` that no one calls.
    pub(super) fn calls_in_starts(&mut self) {
        let scoped = self.scoped;
        let params: HashSet<usize> = scoped
            .roles
            .iter()
            .filter_map(|role| match role {
                Role::Fn { params, .. } => Some(params),
                _ => None,
            })
            .flatten()
            .chain(&self.open_elements)
            .copied()
            .collect();
        // For each node the first of them that something in it uses, by where it is bound.
        let nodes = self.tree.nodes();
        let mut first = vec![usize::MAX; nodes.len()];
        for used in &scoped.uses {
            let bound = scoped.bindings[used.binding].expression;
            if params.contains(&bound) {
                first[used.node] = bound;
            }
        }
        for id in (0..nodes.len()).rev() {
            if let Item::Seq { children, .. } = &nodes[id].item {
                let of = children.iter().map(|&k| first[k]).min();
                first[id] = first[id].min(of.unwrap_or(usize::MAX));
            }
        }
        let applied = before_each(nodes.len(), |id| matches!(scoped.roles[id], Role::Apply(_)));
        for role in &scoped.roles {
            if let Role::Prev {
                start: Some(start), ..
            }
            | Role::PrevOfUnknown { start: Some(start) } = *role
            {
                if applied[scoped.ends[start]] > applied[start] {
                    self.unstated(TYPE_OF_A_START);
                }
                // In a `fn`, the model may type a start value before anything fixes the parameters,
                // and in a `for-each` before anything fixes the element of an empty list. One bound in
                // the start value has its type there.
                let open = self.known[start].given.any_type();
                let through = matches!(scoped.roles[start], Role::Name(_) | Role::Call { .. });
                let innermost = open.map(|t| self.types.innermost(t));
                let number = matches!(innermost, Some(Type::Number(_)));
                // A parameter that a loop gives a raster has no type in the model yet.
                let raster = innermost.is_some_and(|t| self.is_raster(t));
                if (number && !through || raster) && first[start] < start {
                    self.unstated(TYPE_OF_A_START);
                }
                if matches!(innermost, Some(Type::Var(v)) if !self.types.is_given_up(v)) {
                    self.unstated(TYPE_OF_A_START);
                }
            }
        }
    }

    /// One cell has one type: where two `prev` of a name have start values of two types, no rule says
    /// which one gives it.
    pub(super) fn two_starts(&mut self) {
        let scoped = self.scoped;
        for prevs in prevs_of_names(scoped) {
            let Some((&(first, _), others)) = prevs.split_first() else {
                continue;
            };
            for &(id, _) in others {
                if !self.alike(
                    self.known[first].given.any_type(),
                    self.known[id].given.any_type(),
                ) {
                    self.unstated(TYPE_OF_A_START);
                }
            }
        }
    }

    /// What a `prev` without a start value looks back at has no cell and no type that a rule names.
    pub(super) fn without_a_start(&mut self) {
        // `E-AUFRUF-01` of a call that the walk found is one of those of the types.
        let arity = self.findings.iter().any(|f| f.code == "E-AUFRUF-01");
        let mut roles = self.scoped.roles.iter();
        if (arity || !self.faults.is_empty())
            && roles.any(|role| {
                matches!(
                    role,
                    Role::Prev {
                        start: None,
                        delay: None,
                        ..
                    } | Role::PrevOfUnknown { start: None }
                )
            })
        {
            self.unstated(FINDINGS_ON_PREV_AND_IF);
        }
    }

    /// Two `prev` of one name whose start values are not written alike are a hint (PREV-04), at the
    /// later one.
    pub(super) fn hints(&mut self) {
        let scoped = self.scoped;
        let tree = self.tree;
        for prevs in prevs_of_names(scoped) {
            let Some((&(first, start), others)) = prevs.split_first() else {
                continue;
            };
            let mut differ = false;
            for &(_, other) in others {
                // One difference is enough: two nested start values are alike for a long way.
                // Whether a value that a chain writes out is written like another, no rule says.
                if tree.nodes()[start].written().is_empty()
                    || tree.nodes()[other].written().is_empty()
                {
                    self.unstated(FN_FINDINGS);
                }
                if differ || tree.nodes()[start].written() == tree.nodes()[other].written() {
                    continue;
                }
                // The same expression in another text: whether that is written alike, no rule says.
                if same_expression(tree, start, other) {
                    self.unstated(FINDINGS_ON_PREV_AND_IF);
                } else {
                    differ = true;
                }
            }
            if !differ {
                continue;
            }
            if others.len() > 1 {
                self.unstated(FINDINGS_ON_PREV_AND_IF);
            }
            let later = others[0].0;
            let line = tree.nodes()[later].line;
            if tree.nodes()[first].line != line {
                self.unstated(FINDINGS_ON_PREV_AND_IF);
            }
            self.findings.push(Finding {
                code: "W-HINWEIS-02".to_string(),
                line,
            });
        }
    }
}

/// For each binding the `prev` that look back at it with a start value, in reading order.
fn prevs_of_names(scoped: &Scoped) -> Vec<Vec<(usize, usize)>> {
    let mut of: Vec<Vec<(usize, usize)>> = vec![Vec::new(); scoped.bindings.len()];
    for (id, role) in scoped.roles.iter().enumerate() {
        if let Role::Prev {
            target: Target::Name(used),
            start: Some(start),
            delay: None,
        } = *role
        {
            of[scoped.uses[used].binding].push((id, start));
        }
    }
    of
}

/// Whether the two nodes begin the same expression: the same brackets with the same leaves. A
/// node and what stands in it are numbered in a row.
fn same_expression(tree: &Tree<'_>, a: usize, b: usize) -> bool {
    let nodes = tree.nodes();
    let mut open = 1;
    let (mut a, mut b) = (a, b);
    while open > 0 {
        match (&nodes[a].item, &nodes[b].item) {
            (Item::Leaf(x), Item::Leaf(y)) if x == y => {}
            (
                Item::Seq {
                    bracket: x,
                    children: in_x,
                },
                Item::Seq {
                    bracket: y,
                    children: in_y,
                },
            ) if x == y && in_x.len() == in_y.len() => open += in_x.len(),
            _ => return false,
        }
        open -= 1;
        (a, b) = (a + 1, b + 1);
    }
    true
}
