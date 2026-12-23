//! What can only be told once every type that is fixed is known: `+ - * /` over arguments whose
//! type nothing had fixed, which values are functions, and the values whose type stays open
//! (TYPE-13).

use std::collections::HashSet;

use super::renew::RESET_CONDITION;
use super::types::{ShapeKind, Type};
use super::{CODE_OF_A_FINDING, Checker, LINE_OF_A_FINDING, NUMBER_OF_FINDINGS};
use crate::identity::Maker;
use crate::library::Head;
use crate::op::Op;
use crate::part::LIBRARY;
use crate::scope::{FN_FINDINGS, RECORD_FINDINGS, Role};
use crate::time::Timed;

/// The reason to stop at `=` or `<` over values of a type variable: the question NR-95 asks what
/// that is.
const AT_A_VARIABLE: &str = "NR-95";

/// A call that waits for the types of its arguments.
#[derive(Clone, Copy, Debug)]
pub(super) enum Waiting {
    Operator(Op),
    /// `abs`, which takes numbers and no times.
    Magnitude,
    Timed(Timed),
}

/// What waits until the types are known.
#[derive(Debug)]
pub(super) enum Later {
    /// `+ - * /` over an argument whose type nothing had fixed: the arguments and the result are
    /// numbers or times, where they are fixed at all; and `seconds` or `cycle` over one.
    Arithmetic {
        call: Waiting,
        args: Vec<Type>,
        result: Type,
        line: u32,
    },
    /// A field path that goes on from a value of this type, by its last `left` fields, to one of
    /// the type `result`.
    Field {
        of: Type,
        id: usize,
        left: usize,
        result: Type,
    },
    /// `with` over a value of this type.
    With {
        of: Type,
        id: usize,
        record: usize,
        values: Vec<(Option<usize>, usize)>,
        paired: bool,
    },
    /// A single word in a pattern over a value of this type.
    Word { of: Type, leaf: usize },
    /// The `match` over a value of this type.
    Matched { of: Type, id: usize },
    /// The type variables of an operator stand for these types at its use at `id`, whose arguments
    /// `fit`.
    Stands {
        id: usize,
        defop: usize,
        types: Vec<Type>,
        fit: bool,
    },
    /// `=` or `<` over two values of this type.
    Compared { of: Type, less: bool, line: u32 },
    /// A form that yields no function (FN-29), or a cell that holds none (FN-27).
    NoFunction {
        of: Type,
        code: &'static str,
        line: u32,
    },
    /// An argument of a function of `75-identity`.
    Made { of: Type, maker: Maker, line: u32 },
    /// A call of a name of the library over an argument whose type nothing had fixed.
    Library {
        head: Head,
        arg: Type,
        result: Type,
        line: u32,
    },
    /// The type `mix` asks for `Lerp`, and whether a parameter of a `fn` stands for one of its
    /// values.
    Lerp {
        of: Type,
        of_a_parameter: bool,
        line: u32,
    },
    /// The condition of a `reset-when`.
    Reset { of: Type },
    /// The value of a `do`, at which the model and LET-14 differ where it is a function.
    Do { of: Type },
}

impl Checker<'_, '_> {
    /// What waited for the types.
    pub(super) fn solve(&mut self) {
        let before = self.faults.len();
        let waiting = self.settle();
        self.beside_an_open_type(&waiting);
        self.library_in_vain(&waiting);
        for later in waiting {
            self.known_at_last(later);
        }
        if self.faults.len() > before && self.functions.any_shared() {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    /// What gives a type once those before it are known, until none of it gets further. What
    /// still waits then.
    fn settle(&mut self) -> Vec<Later> {
        let mut waiting = std::mem::take(&mut self.later);
        loop {
            let count = waiting.len();
            let mut still = Vec::new();
            for later in waiting {
                let before = self.faults.len();
                let settled = match &later {
                    Later::Arithmetic {
                        call,
                        args,
                        result,
                        line,
                    } => self.arithmetic(*call, args, *result, *line),
                    Later::Library {
                        head,
                        arg,
                        result,
                        line,
                    } => self.library_solve(*head, *arg, *result, *line),
                    Later::Field {
                        of,
                        id,
                        left,
                        result,
                    } => self.rest_of_a_path(*id, *of, *left, *result),
                    Later::With {
                        of,
                        id,
                        record,
                        values,
                        paired,
                    } => self.with(*id, *of, *record, values, *paired),
                    Later::Word { of, leaf } => self.word(*leaf, *of),
                    _ => false,
                };
                if !settled {
                    still.push(later);
                } else if self.faults.len() > before
                    && self.one_line.is_none()
                    && !matches!(later, Later::Word { .. })
                {
                    self.unstated(LINE_OF_A_FINDING);
                }
            }
            // A path that got further may wait anew.
            still.append(&mut self.later);
            waiting = still;
            if waiting.len() == count {
                return waiting;
            }
        }
    }

    /// `+ - * /`, `abs`, `seconds` or `cycle` over arguments of these types, once they are known;
    /// whether they are.
    fn arithmetic(&mut self, call: Waiting, args: &[Type], result: Type, line: u32) -> bool {
        let types: Vec<Type> = args.iter().map(|&t| self.types.now(t)).collect();
        if types.iter().any(|t| matches!(t, Type::Var(_))) {
            return false;
        }
        let before = (self.faults.len(), self.torn.len());
        let given = match call {
            Waiting::Timed(timed) => self.timed_at_last(timed, line, &types).any_type(),
            Waiting::Operator(op) if types.iter().any(|t| t.is_time()) => {
                self.over_times(op, line, &types).any_type()
            }
            Waiting::Operator(_) | Waiting::Magnitude => {
                let mut group = None;
                for &t in &types {
                    match (t, group) {
                        (Type::Number(g), None) => group = Some(g),
                        (Type::Number(g), Some(first)) => {
                            self.join(line, first, g, false);
                        }
                        _ => self.fault("E-TYP-09", line),
                    }
                }
                group.map(Type::Number)
            }
        };
        if let Some(given) = given
            && !self.unify(result, given)
        {
            // What fixed the result by now is no number: whether the finding stands there or here,
            // and with which code, no rule says.
            self.unstated(CODE_OF_A_FINDING);
            self.fault("E-TYP-09", line);
        }
        if (self.faults.len(), self.torn.len()) != before {
            for &t in &types {
                self.types.spoil(t);
            }
            self.types.spoil(result);
            if self.one_line.is_none() {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
        true
    }

    /// `+ - * /` beside a number fix nothing (LIB-34); the arguments that are numbers are of one
    /// type.
    fn beside_an_open_type(&mut self, waiting: &[Later]) {
        for later in waiting {
            let Later::Arithmetic {
                args, result, line, ..
            } = later
            else {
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
    fn known_at_last(&mut self, later: Later) {
        let before = self.faults.len();
        let of = match later {
            Later::Arithmetic { .. } | Later::Word { .. } => return,
            Later::Library {
                head, arg, result, ..
            } => return self.library_open(head, arg, result),
            Later::Lerp {
                of,
                of_a_parameter,
                line,
            } => {
                if let Type::Rigid(variable) = self.types.now(of) {
                    self.lacks(variable, None);
                    return;
                }
                self.library_lerp(of, of_a_parameter, line);
                of
            }
            Later::Matched { of, id } => {
                self.matched(id, of);
                return;
            }
            Later::Stands {
                id,
                defop,
                types,
                fit,
            } => {
                self.stands(id, defop, &types, fit);
                return;
            }
            // Its type stays open, which has its finding, unless no one uses it (TYPE-13).
            Later::Field { id, .. } | Later::With { id, .. } => {
                self.unsettled.push(id);
                return;
            }
            Later::Compared { of, less, line } => {
                self.compared(of, less, line);
                of
            }
            Later::NoFunction { of, code, line } => {
                let of = self.types.now(of);
                if self.types.is_function(of) {
                    self.fault(code, line);
                }
                of
            }
            Later::Made { of, maker, line } => {
                let of = self.types.now(of);
                self.made_of(of, maker, line);
                of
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
            if self.one_line.is_none() {
                self.unstated(LINE_OF_A_FINDING);
            }
        }
    }

    /// `=` or `<` over two values of this type: two functions do not compare (FN-27).
    fn compared(&mut self, of: Type, less: bool, line: u32) {
        match self.types.now(of) {
            Type::Number(_) | Type::Var(_) | Type::ShowTime | Type::Duration => {}
            Type::Bool | Type::String | Type::Keyword | Type::Id if !less => {}
            // With an `Id` there is nothing to compute (ID-01).
            Type::Id => self.fault("E-TYP-09", line),
            // What `<` does at another type than a number, only the library says.
            Type::Bool | Type::String | Type::Keyword => self.open = Some(LIBRARY),
            Type::Unit | Type::Events(_) if !less => self.fault("E-TYP-12", line),
            Type::Unit | Type::Events(_) => self.open = Some(LIBRARY),
            Type::Defined(of) => self.compared_values(of, less, line),
            Type::Rigid(of) => {
                let needs = self.scoped.variables[of].needs.iter();
                let mut needs = needs.map(|&interface| &self.scoped.interfaces[interface]);
                if needs.any(|interface| interface.hides) {
                    self.unstated(RECORD_FINDINGS);
                }
                self.open = Some(AT_A_VARIABLE);
            }
            Type::Made(shape) => match self.types.shapes[shape].kind {
                ShapeKind::Function => self.fault("E-FUNKTION-04", line),
            },
        }
    }

    /// A value whose type nothing fixes is `E-TYP-01`, except in a `fn` that no one uses
    /// (TYPE-13, FN-08).
    pub(super) fn open_types(&mut self) {
        let scoped = self.scoped;
        let tree = self.tree;
        if self.types.vars.is_empty() {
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
            | Role::EveryWhen { body, .. } => Some(&body[..]),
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
        // What a field path or a `with` over a value without a type has beside its finding, no
        // rule says.
        if self.unsettled.iter().any(|&id| !exempt[id]) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let (mut open, mut seen) = (Vec::new(), HashSet::new());
        for &id in &scoped.order {
            if !exempt[id]
                && !matches!(scoped.roles[id], Role::Defop(_))
                && let Some(t) = self.known[id].given.any_type()
            {
                self.types.open(t, &mut seen, &mut open);
            }
            // Types can be large; the walk over them is bounded.
            if open.len() > 8 {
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
        self.library_unfixed(&open);
        if unread || open.iter().any(|&v| self.types.vars[v].spoiled) {
            self.unstated(NUMBER_OF_FINDINGS);
            return;
        }
        // One finding for one value: two that are open apart from each other may be two.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            if !matches!(role, Role::Arg) || exempt[id] {
                continue;
            }
            let mut mine = Vec::new();
            if let Some(t) = self.known[id].given.any_type() {
                self.types.open(t, &mut HashSet::new(), &mut mine);
            }
            if mine.is_empty() {
                continue;
            }
            let (meet, apart): (Vec<_>, Vec<_>) = groups
                .into_iter()
                .partition(|group| group.iter().any(|v| mine.contains(v)));
            mine.extend(meet.into_iter().flatten());
            groups = apart;
            groups.push(mine);
            if groups.len() > 8 {
                break;
            }
        }
        if groups.len() > 1 || groups.is_empty() && open.len() > 1 {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let line = self.types.vars[open[0]].line;
        if self.one_line.is_none() {
            self.unstated(LINE_OF_A_FINDING);
        }
        self.fault("E-TYP-01", line);
    }
}
