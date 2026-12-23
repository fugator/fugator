//! What can only be told once every type that is fixed is known: `+ - * /` over arguments whose
//! type nothing had fixed, the elements of a collection whose type nothing had fixed, which values
//! are functions, and the values whose type stays open (TYPE-13).

use std::collections::HashSet;

use super::renew::RESET_CONDITION;
use super::types::{LARGE_TYPES, MOST_VISITED, ShapeKind, Type};
use super::{CODE_OF_A_FINDING, Checker, Given, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS};
use crate::Finding;
use crate::part::LIBRARY;
use crate::scope::{COLLECTION_FINDINGS, FN_FINDINGS, Role};

/// The box of the model for a type of which no rule says whether a pool carries it.
const TEXELS: &str = "texel-types";

/// What waits until the types are known.
#[derive(Debug)]
pub(super) enum Later {
    /// `+ - * /` over an argument whose type nothing had fixed: the arguments and the result are
    /// numbers, where they are fixed at all.
    Arithmetic {
        args: Vec<Type>,
        result: Type,
        line: u32,
    },
    /// The elements of a collection whose type nothing had fixed have this type.
    Element {
        collection: Type,
        element: Type,
        line: u32,
    },
    /// A `for-each` over a collection whose type nothing had fixed: what its body gives, and what
    /// it gives itself (EACH-03).
    Each {
        collection: Type,
        element: Type,
        result: Type,
        line: u32,
    },
    /// What a pool carries, a value of a fixed size (COLL-15).
    Fixed { of: Type, line: u32 },
    /// The value after `:key` (EACH-22).
    Key { of: Type, line: u32 },
    /// `=` or `<` over two values of this type.
    Compared { of: Type, less: bool, line: u32 },
    /// A form that yields no function (FN-29), or a cell or a list that holds none (FN-27).
    NoFunction {
        of: Type,
        code: &'static str,
        line: u32,
    },
    /// The same where the value has a finding already.
    LostFunction { of: Type },
    /// The condition of a `reset-when`.
    Reset { of: Type },
    /// The value of a `do`, at which the model and LET-14 differ where it is a function.
    Do { of: Type },
    /// What a `mean`, `min-of` or `max-of` without `:else` goes over (COLL-49).
    Else { of: Type, line: u32 },
    /// What stands after the collection of an aggregate (COLL-46).
    Delegate { of: Type, line: u32 },
    /// The stages of an `iterate-all`.
    Stages { of: Type },
}

impl Checker<'_, '_> {
    /// The value of a form, a cell or a list, which is no function (FN-27, FN-29).
    pub(super) fn no_function(&mut self, given: Given, code: &'static str, line: u32) {
        match given {
            Given::Typed(of) => self.later.push(Later::NoFunction { of, code, line }),
            Given::Spoiled(Some(of)) => self.later.push(Later::LostFunction { of }),
            _ => {}
        }
    }

    /// What waited for the types.
    pub(super) fn solve(&mut self) {
        let before = self.faults.len();
        let nodes = self.tree.nodes();
        let one_line = nodes.iter().all(|n| n.line == nodes[0].line);
        let waiting = self.waiting(one_line);
        let waiting = self.fixed_from_outside(waiting, one_line);
        self.beside_an_open_type(&waiting);
        for later in waiting {
            self.known_at_last(later, one_line);
            if self.types.visited > MOST_VISITED {
                self.unstated(LARGE_TYPES);
                break;
            }
        }
        if self.faults.len() > before && self.functions.any_shared() {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// `+ - * /` whose arguments have their types by now, and the elements of collections that have
    /// theirs, until none of it gets further. What still waits then.
    fn waiting(&mut self, one_line: bool) -> Vec<Later> {
        let mut waiting = std::mem::take(&mut self.later);
        loop {
            let count = waiting.len();
            let mut still = Vec::new();
            for later in waiting {
                if let Later::Element {
                    collection,
                    element,
                    line,
                } = later
                    && !matches!(self.types.now(collection), Type::Var(_))
                {
                    self.elements(collection, element, line, one_line);
                    continue;
                }
                if let Later::Each {
                    collection,
                    element,
                    result,
                    line,
                } = later
                    && !matches!(self.types.now(collection), Type::Var(_))
                    && !matches!(self.types.now(element), Type::Var(_))
                {
                    self.result_of_each(collection, element, result, line);
                    continue;
                }
                let Later::Arithmetic { args, result, line } = later else {
                    still.push(later);
                    continue;
                };
                let types: Vec<Type> = args.iter().map(|&t| self.types.now(t)).collect();
                if types.iter().any(|t| matches!(t, Type::Var(_))) {
                    still.push(Later::Arithmetic { args, result, line });
                    continue;
                }
                let before = (self.faults.len(), self.torn.len());
                let mut group = None;
                for &t in &types {
                    match (t, group) {
                        (Type::Number(g), None) => group = Some(g),
                        (Type::Number(g), Some(first)) => {
                            self.join(line, first, g, false);
                        }
                        // Over a collection that a parameter brings the model gives the finding at
                        // the call, with another code.
                        _ if self.types.is_collection(t) => self.unstated(COLLECTION_FINDINGS),
                        _ => self.fault("E-TYP-09", line),
                    }
                }
                if let Some(group) = group
                    && !self.unify(result, Type::Number(group))
                {
                    // What fixed the result by now is no number: whether the finding stands there
                    // or here, and with which code, no rule says.
                    self.unstated(CODE_OF_A_FINDING);
                    self.fault("E-TYP-09", line);
                }
                if (self.faults.len(), self.torn.len()) != before {
                    for &t in &types {
                        self.types.spoil(t);
                    }
                    self.types.spoil(result);
                    if !one_line {
                        self.unstated(LINE_OF_A_FINDING);
                    }
                }
            }
            waiting = still;
            let further = waiting.len() < count;
            waiting.append(&mut self.later);
            if !further {
                return waiting;
            }
        }
    }

    /// The elements of a collection whose type is known by now.
    fn elements(&mut self, collection: Type, element: Type, line: u32, one_line: bool) {
        let collection = self.types.now(collection);
        let Some((_, of)) = self.types.as_collection(collection) else {
            // COLL-61.
            self.fault("E-TYP-07", line);
            self.types.give_up(element);
            if !one_line {
                self.unstated(LINE_OF_A_FINDING);
            }
            return;
        };
        // Where the elements are of another type than what is done with them, the model says
        // nothing (#434); the rules do, but in which line and how often they do not say.
        if !self.unify(of, element) {
            self.unstated(COLLECTION_FINDINGS);
        }
    }

    /// Each `for-each` whose body still has an open type gives a list of that type (EACH-03). Where
    /// only what is done with the list fixes it, the model finds none and says `E-TYP-01`, which no
    /// rule does.
    fn fixed_from_outside(&mut self, waiting: Vec<Later>, one_line: bool) -> Vec<Later> {
        let mut open = Vec::new();
        for later in waiting {
            match later {
                Later::Each {
                    collection,
                    element,
                    result,
                    line,
                } if !matches!(self.types.now(collection), Type::Var(_)) => {
                    self.result_of_each(collection, element, result, line);
                    open.push(element);
                }
                _ => self.later.push(later),
            }
        }
        if open.is_empty() {
            return std::mem::take(&mut self.later);
        }
        let waiting = self.waiting(one_line);
        let fixed = |&of: &Type| !matches!(self.types.now(of), Type::Var(_));
        if open.iter().any(fixed) {
            self.unstated(COLLECTION_FINDINGS);
        }
        waiting
    }

    /// What a `for-each` gives whose collection is known by now.
    fn result_of_each(&mut self, collection: Type, element: Type, result: Type, line: u32) {
        let collection = self.types.now(collection);
        let kind = self.types.as_collection(collection);
        let kind = kind.map_or(ShapeKind::List, |(kind, _)| kind);
        if kind == ShapeKind::Pool {
            self.later.push(Later::Fixed { of: element, line });
        }
        let given = match self.types.now(element) {
            Type::Unit => Type::Unit,
            element => self.types.collection(kind, element),
        };
        // Which finding it is where what is done with it needs another type, no rule says.
        if !self.unify(result, given) {
            self.unstated(COLLECTION_FINDINGS);
        }
    }

    /// `+ - * /` beside a number fix nothing (LIB-34); the arguments that are numbers are of one
    /// type.
    fn beside_an_open_type(&mut self, waiting: &[Later]) {
        for later in waiting {
            let Later::Arithmetic { args, result, line } = later else {
                continue;
            };
            let mut group = None;
            for &t in args {
                if let Type::Number(g) = self.types.now(t) {
                    match group {
                        None => group = Some(g),
                        Some(first) => {
                            self.join(*line, first, g, false);
                        }
                    }
                }
            }
            // What the result is where an argument stays open, no rule says once something else
            // fixes it.
            if !matches!(self.types.now(*result), Type::Var(_)) {
                self.unstated(NUMBER_OF_FINDINGS);
            }
        }
    }

    /// What asks only which type a value has in the end.
    fn known_at_last(&mut self, later: Later, one_line: bool) {
        let before = self.faults.len();
        let (of, line) = match later {
            Later::Arithmetic { .. } | Later::Element { .. } | Later::Each { .. } => return,
            Later::Fixed { of, line } => {
                match self.types.now(of) {
                    Type::Made(_) => self.fault("E-TYP-09", line),
                    Type::String | Type::Keyword => self.open = Some(TEXELS),
                    _ => {}
                }
                (of, line)
            }
            Later::Key { of, line } => {
                if !self.is_a_key(of) {
                    self.fault("E-TYP-02", line);
                }
                (of, line)
            }
            Later::Compared { of, less, line } => {
                self.compared(of, less, line);
                (of, line)
            }
            Later::NoFunction { of, code, line } => {
                let of = self.types.now(of);
                let function = match code {
                    "E-FUNKTION-02" => self.types.has_function(of),
                    _ => self.types.is_function(of),
                };
                if function {
                    self.fault(code, line);
                }
                (of, line)
            }
            Later::LostFunction { of } => {
                // Whether a function is a finding beside another one, no rule says.
                if self.types.has_function(of) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                return;
            }
            Later::Else { of, line } => {
                let of = self.types.now(of);
                // Beside another finding on what it goes over, the model does not give this one.
                if self.types.is_collection(of) {
                    self.findings.push(Finding {
                        code: "E-SAMMLUNG-01".to_string(),
                        line,
                    });
                } else {
                    self.unstated(COLLECTION_FINDINGS);
                }
                (of, line)
            }
            Later::Delegate { of, line } => {
                let of = self.types.now(of);
                match of {
                    Type::Var(_) => self.unstated(COLLECTION_FINDINGS),
                    _ if self.types.is_function(of) => self.fault("E-SAMMLUNG-07", line),
                    _ => self.fault("E-AUFRUF-01", line),
                }
                (of, line)
            }
            Later::Stages { of } => {
                // FN-27 says that a function is no element; the model gives no finding here.
                if self.types.has_function(of) {
                    self.unstated(COLLECTION_FINDINGS);
                }
                return;
            }
            Later::Do { of } => {
                let of = self.types.now(of);
                if self.types.is_function(of) {
                    self.unstated(FN_FINDINGS);
                }
                return;
            }
            Later::Reset { of } => {
                if self.types.now(of) != Type::Bool {
                    self.unstated(RESET_CONDITION);
                }
                return;
            }
        };
        if self.faults.len() != before {
            self.types.spoil(of);
            if !one_line && self.tree.nodes().iter().any(|n| n.line != line) {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
    }

    /// `=` or `<` over two values of this type: two functions do not compare (FN-27).
    fn compared(&mut self, of: Type, less: bool, line: u32) {
        match self.types.now(of) {
            Type::Number(_) | Type::Var(_) => {}
            Type::Bool | Type::String | Type::Keyword if !less => {}
            // What `<` does at another type than a number, only the library says.
            Type::Bool | Type::String | Type::Keyword => self.open = Some(LIBRARY),
            Type::Unit => self.unstated(NUMBER_OF_FINDINGS),
            Type::Made(shape) => match self.types.shapes[shape].kind {
                ShapeKind::Function => self.fault("E-FUNKTION-04", line),
                // What two collections are to each other, only the library says.
                ShapeKind::List | ShapeKind::Pool => self.open = Some(LIBRARY),
            },
        }
    }

    /// A value whose type nothing fixes is `E-TYP-01`, except in a `fn` that no one uses
    /// (TYPE-13, FN-08).
    pub(super) fn open_types(&mut self) {
        let scoped = self.scoped;
        let tree = self.tree;
        if self.types.vars.is_empty() && !self.numbers.any_unsettled() {
            return;
        }
        let nodes = tree.nodes();
        let mut used = vec![false; scoped.bindings.len()];
        let mut early = vec![false; scoped.bindings.len()];
        for of in &scoped.uses {
            if of.forward {
                early[of.binding] = true;
            } else {
                used[of.binding] = true;
            }
        }
        let mut exempt = vec![false; nodes.len()];
        // A `fn` before the last expression of a body: nobody uses it (TYPE-13).
        let bodies = scoped.roles.iter().filter_map(|role| match role {
            Role::Body { body, .. }
            | Role::Fn { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. }
            | Role::ForEach { body, .. } => Some(&body[..]),
            Role::Defop(defop) => Some(&scoped.defops[*defop].body[..]),
            _ => None,
        });
        let main = scoped.main(tree);
        for body in bodies.chain([&main[..]]) {
            let before_last = body.split_last().map_or(&[][..], |(_, before)| before);
            for &id in before_last {
                if matches!(scoped.roles[id], Role::Fn { .. }) {
                    exempt[id..scoped.ends[id]].fill(true);
                }
            }
        }
        for (binding, of) in scoped.bindings.iter().enumerate() {
            if !used[binding] && matches!(scoped.roles[of.expression], Role::Fn { .. }) {
                exempt[of.expression..scoped.ends[of.expression]].fill(true);
            }
        }
        let (mut open, mut seen) = (Open::default(), [HashSet::new(), HashSet::new()]);
        for &id in &scoped.order {
            if !exempt[id]
                && !matches!(scoped.roles[id], Role::Defop(_))
                && let Some(t) = self.known[id].given.any_type()
            {
                self.open_in(t, &mut seen, &mut open);
            }
            // Types can be large; the walk over them is bounded.
            if open.types.len() + open.numbers.len() > 8 {
                break;
            }
        }
        // A function no one uses inside the expression of a name no one uses: whether it is one
        // of those that TYPE-13 leaves open, the rules do not say.
        let unread = scoped.bindings.iter().enumerate().any(|(binding, of)| {
            // A name that only a use before its binding reads: whether that is a use, no
            // rule says.
            !used[binding]
                && (early[binding] || !exempt[of.expression])
                && (of.expression..scoped.ends[of.expression])
                    .any(|k| matches!(scoped.roles[k], Role::Fn { .. }))
        });
        if open.is_empty() {
            return;
        }
        let spoiled = open.types.iter().any(|&v| self.types.vars[v].spoiled)
            || !open.numbers.is_empty() && !self.faults.is_empty()
            || self.passed_over;
        if unread || spoiled {
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        }
        // One finding for one value: two that are open apart from each other may be two.
        let mut groups: Vec<Open> = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            let source = match role {
                Role::Arg => true,
                Role::List(items) => items.is_empty(),
                _ => false,
            };
            if !source || exempt[id] {
                continue;
            }
            let mut mine = Open::default();
            if let Some(t) = self.known[id].given.any_type() {
                self.open_in(t, &mut [HashSet::new(), HashSet::new()], &mut mine);
            }
            if mine.is_empty() {
                continue;
            }
            let (meet, apart): (Vec<_>, Vec<_>) =
                groups.into_iter().partition(|group| group.meets(&mine));
            for group in meet {
                mine.types.extend(group.types);
                mine.numbers.extend(group.numbers);
            }
            groups = apart;
            groups.push(mine);
            if groups.len() > 8 {
                break;
            }
        }
        if groups.len() > 1 || groups.is_empty() && open.types.len() + open.numbers.len() > 1 {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let line = match open.types[..] {
            [first, ..] => self.types.vars[first].line,
            [] => nodes[0].line,
        };
        if nodes.iter().any(|node| node.line != line) {
            self.unstated(LINE_OF_A_FINDING);
        }
        self.fault("E-TYP-01", line);
    }

    /// What nothing has fixed in this type, except where it has a finding already.
    fn open_in(&mut self, t: Type, seen: &mut [HashSet<usize>; 2], open: &mut Open) {
        self.types.open(t, &mut seen[0], &mut open.types);
        open.types.retain(|&v| !self.types.is_given_up(v));
        if self.numbers.any_unsettled() {
            self.types
                .unsettled(&mut self.numbers, t, &mut seen[1], &mut open.numbers);
        }
    }
}

/// What nothing has fixed: types, and groups of numbers that may be an `Int` or a `Float`.
#[derive(Default)]
struct Open {
    types: Vec<usize>,
    numbers: Vec<usize>,
}

impl Open {
    fn is_empty(&self) -> bool {
        self.types.is_empty() && self.numbers.is_empty()
    }

    fn meets(&self, other: &Open) -> bool {
        self.types.iter().any(|v| other.types.contains(v))
            || self.numbers.iter().any(|g| other.numbers.contains(g))
    }
}
