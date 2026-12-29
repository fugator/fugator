//! Operators over single numbers and `Bool` that lie in one another, such as `(mod (+ n by) 1000)`: under few lanes
//! they are computed in one go, and none of them is a node of the walk by itself. What comes out is the same bit for
//! bit, and it counts as many steps. Whether the values are single numbers is seen when they are there: where they
//! are not, the walk computes each node by itself, as it does under many lanes.
//!
//! Such a formula is a plan of small steps ([`super::small`]) that begins inside an expression which the walk computes. It
//! is made when the types of what it reads are seen, and kept for the next ticks, and so is the value of a literal.

use std::cell::RefCell;
use std::rc::Rc;

use super::cells::Key;
use super::collections::EXPRESSION;
use super::literal::literal;
use super::small::{Code, MOST_TAKEN, Small, bits_of, code_of, go, kind_of};
use super::taken::holds_nothing;
use super::{Task, Walk};
use crate::column::{Column, Data, Mask};
use crate::kernel::{Kind, Scalar};
use crate::library::Head;
use crate::op::Op;
use crate::read::Item;
use crate::scope::{Role, Stay, Target};

/// Under more lanes a column at a time is quicker.
const MOST_LANES: usize = 64;

/// How many nodes a formula has at most. What lies deeper is one of its own.
const MOST_NODES: usize = 256;

/// What the ticks before have found out of a node.
#[derive(Clone, Default)]
pub(super) enum Known {
    #[default]
    Nothing,
    /// It is computed by itself.
    Apart,
    /// The value of a literal, in one lane.
    Literal(Rc<Column>),
    Formula(Rc<Formula>),
}

/// Operators in one another, as far as they stand in one piece in the text.
pub(super) struct Formula {
    /// Each behind its arguments.
    steps: Vec<Step>,
    /// What it reads, in the order of the text.
    reads: Vec<Read>,
    /// How many nodes it has without what the walk computes before, and how many of them compare two values.
    nodes: usize,
    compare: usize,
    /// Its plan for each choice of types that it has met: in a body it can be computed over `Int` at one call and over
    /// `Float` at another. None where it is not over single numbers.
    plans: RefCell<Vec<OfTypes>>,
}

/// The types of what a formula reads, and its plan for them.
type OfTypes = (Vec<Kind>, Option<Rc<Plan>>);

/// The small steps of a formula over numbers of certain types.
struct Plan {
    /// The numbers before the first step. What it reads lies at the beginning, in the order of the text.
    row: Vec<u32>,
    steps: Vec<Small>,
    /// Where its value lies, and of which type that is.
    gives: u32,
    kind: Kind,
}

enum Step {
    Number(Scalar),
    /// The next of what it reads.
    Read,
    /// An operator over so many values.
    Call(Op, usize),
}

/// What the walk computes before.
#[derive(Clone, Copy)]
enum Read {
    /// The value of a name, by its use.
    Name(usize),
    /// What the cell of a name holds, by the `prev` and its use of the name. Where it holds nothing yet, the walk
    /// computes that node.
    Held(usize, usize),
    /// Another node.
    Node(usize),
}

/// The value in this lane, if it is a single number or a `Bool`.
fn number(data: &Data, lane: usize) -> Option<Scalar> {
    match data {
        Data::Int(of) => Some(Scalar::Int(of[lane])),
        Data::Float(of) => Some(Scalar::Float(of[lane])),
        Data::Bool(of) => Some(Scalar::Bool(of[lane])),
        _ => None,
    }
}

impl Walk<'_, '_, '_> {
    /// The value of a literal under one lane.
    pub(super) fn known_literal(&mut self, node: usize) -> Option<Rc<Column>> {
        if let Known::Nothing = self.cells.known[node] {
            self.cells.known[node] = match (&self.scoped.roles[node], &self.tree.nodes()[node].item)
            {
                (Role::Literal, Item::Leaf(text)) if !self.typed.gpu_values.contains_key(&node) => {
                    let value = literal(text, self.typed.floats[node], [true].into());
                    Known::Literal(Rc::new(value))
                }
                _ => return None,
            };
        }
        match &self.cells.known[node] {
            Known::Literal(value) => Some(Rc::clone(value)),
            _ => None,
        }
    }

    /// The formula that begins at this node, where that is worth it under so many lanes.
    pub(super) fn formula(&mut self, node: usize, lanes: usize) -> Option<Rc<Formula>> {
        if lanes > MOST_LANES || !matches!(self.scoped.roles[node], Role::Operator(_)) {
            return None;
        }
        if let Known::Nothing = self.cells.known[node] {
            self.cells.known[node] = match self.formula_at(node) {
                Some(formula) => Known::Formula(Rc::new(formula)),
                None => Known::Apart,
            };
        }
        self.known_formula(node, lanes)
    }

    /// The same where a tick has come to it before.
    pub(super) fn known_formula(&self, node: usize, lanes: usize) -> Option<Rc<Formula>> {
        match &self.cells.known[node] {
            Known::Formula(formula) if lanes <= MOST_LANES => Some(Rc::clone(formula)),
            _ => None,
        }
    }

    /// What it needs under these lanes.
    pub(super) fn needs_of_a_formula(
        &self,
        instance: usize,
        formula: &Formula,
        active: &Mask,
        needs: &mut Vec<Task>,
    ) {
        let on = || (0..active.len()).filter(|&lane| active[lane]);
        let nodes = formula.reads.iter().filter_map(|read| match *read {
            Read::Name(used) => Some(self.expression(used)),
            Read::Held(_, used) if on().all(|lane| self.held(instance, used, lane).is_some()) => {
                None
            }
            Read::Held(node, _) | Read::Node(node) => Some(node),
        });
        needs.extend(Task::of_each(instance, nodes, active));
    }

    /// Each `prev` in the formula that begins at this node.
    pub(super) fn looks_back(&self, node: usize, lanes: usize) -> Vec<usize> {
        let formula = self.known_formula(node, lanes);
        let reads = formula.iter().flat_map(|formula| &formula.reads);
        let nodes = reads.filter_map(|read| match read {
            Read::Held(node, _) => Some(*node),
            _ => None,
        });
        nodes.collect()
    }

    /// The number that the cell of this name holds in the lane.
    fn held(&self, instance: usize, used: usize, lane: usize) -> Option<Scalar> {
        let (place, lanes) = self.cell_of_name(instance, used);
        let cell = self.cells.values.get(&place)?;
        let lane = lanes.map_or(lane, |lanes| lanes[lane]);
        // Where it was never finite the start value counts, which the walk computes.
        let is_held = cell.active[lane]
            && !(self.cells.partly.contains(&place) && holds_nothing(&cell.data, lane));
        number(&cell.data, lane).filter(|_| is_held)
    }

    /// The operator at this node, if it can be one of a formula: neither over rasters nor in the format of a value on
    /// the GPU.
    fn in_a_formula(&self, node: usize) -> Option<Op> {
        match self.scoped.roles[node] {
            Role::Operator(op)
                if is_over_numbers(op)
                    && self.typed.stays.of[node] != Stay::Stands
                    && !self.typed.gpu_values.contains_key(&node)
                    && !self.typed.filled.contains(&node)
                    && !self.is_an_unfinished_kernel(node) =>
            {
                Some(op)
            }
            _ => None,
        }
    }

    fn formula_at(&mut self, node: usize) -> Option<Formula> {
        self.in_a_formula(node)?;
        let mut formula = Formula {
            steps: Vec::new(),
            reads: Vec::new(),
            nodes: 1,
            compare: 0,
            plans: RefCell::default(),
        };
        // An operator comes a second time, behind its arguments.
        let mut todo = vec![(node, false)];
        while let Some((node, is_behind)) = todo.pop() {
            let op = self.in_a_formula(node);
            let args = op.map_or(&[][..], |_| self.arguments(node));
            let step = match op {
                Some(op) if is_behind => {
                    let compares = matches!(op, Op::Equal | Op::Library(Head::NotEqual));
                    formula.compare += usize::from(compares);
                    Step::Call(op, args.len())
                }
                Some(_) if formula.nodes + args.len() <= MOST_NODES => {
                    formula.nodes += args.len();
                    todo.push((node, true));
                    todo.extend(args.iter().rev().map(|&arg| (arg, false)));
                    continue;
                }
                // It is too long.
                Some(_) if formula.steps.is_empty() && todo.is_empty() => return None,
                _ => match self.known_literal(node) {
                    Some(literal) => Step::Number(number(&literal.data, 0)?),
                    None => {
                        let read = self.read_at(node);
                        // The others count where they are read.
                        formula.nodes -= usize::from(!matches!(read, Read::Name(_)));
                        formula.reads.push(read);
                        Step::Read
                    }
                },
            };
            formula.steps.push(step);
        }
        Some(formula)
    }

    /// What a formula reads at this node.
    fn read_at(&self, node: usize) -> Read {
        let is_whole = |used: usize| {
            let name = self.scoped.uses[used].node;
            self.tree.fields(name).is_empty() && !self.typed.gpu_values.contains_key(&node)
        };
        match self.scoped.roles[node] {
            Role::Name(used) if is_whole(used) => Read::Name(used),
            Role::Prev {
                target: Target::Name(used),
                delay: None,
                ..
            } if is_whole(used) => Read::Held(node, used),
            _ => Read::Node(node),
        }
    }

    /// What the formula gives, once all it reads is computed; none where that is not single numbers. From then on its
    /// nodes are computed each by itself.
    pub(super) fn compute_formula(
        &mut self,
        at: Key,
        formula: &Formula,
        active: &Mask,
    ) -> Result<Option<Column>, &'static str> {
        let mut row = std::mem::take(&mut self.numbers);
        let given = self.all_of_a_formula(at.0, formula, active, &mut row);
        self.numbers = row;
        let Some(data) = given else {
            self.cells.known[at.1] = Known::Apart;
            return Ok(None);
        };
        let lanes = active.len();
        let (mut nodes, mut outward) = (formula.nodes, 0);
        for read in &formula.reads {
            match read {
                Read::Name(_) => outward += 1,
                Read::Held(node, _) if self.column((at.0, *node)).is_none() => {
                    (nodes, outward) = (nodes + 1, outward + 1);
                }
                // The walk has counted it.
                Read::Held(..) | Read::Node(_) => {}
            }
        }
        let outward = outward * self.steps_outward(at.0, lanes);
        self.more_steps(nodes * (EXPRESSION + lanes) + outward)?;
        self.more_steps(formula.compare * lanes)?;
        self.parts += formula.compare;
        Ok(Some(Column {
            data,
            active: Rc::clone(active),
        }))
    }

    /// The value in each lane, which has no meaning in one that does not compute.
    fn all_of_a_formula(
        &self,
        instance: usize,
        formula: &Formula,
        active: &[bool],
        row: &mut Vec<u32>,
    ) -> Option<Data> {
        let lanes = active.len();
        let reads = formula.reads.len();
        let mut plan: Option<Rc<Plan>> = None;
        let mut given = vec![0; lanes];
        for lane in (0..lanes).filter(|&lane| active[lane]) {
            let plan = match &plan {
                Some(plan) => plan,
                None => {
                    let of = |read| self.read_in_a_lane(instance, read, lane).map(kind_of);
                    let kinds = formula.reads.iter().map(of).collect::<Option<Vec<_>>>()?;
                    let found = formula.plan(&kinds)?;
                    row.clear();
                    row.extend_from_slice(&found.row);
                    plan.insert(found)
                }
            };
            for (place, read) in row[..reads].iter_mut().zip(&formula.reads) {
                *place = bits_of(self.read_in_a_lane(instance, read, lane)?);
            }
            go::<1>(&plan.steps, row.as_chunks_mut().0);
            given[lane] = row[plan.gives as usize];
        }
        let given = given.into_iter();
        Some(match plan?.kind {
            Kind::Int => Data::Int(given.map(u32::cast_signed).collect::<Vec<_>>().into()),
            Kind::Float => Data::Float(given.map(f32::from_bits).collect::<Vec<_>>().into()),
            Kind::Bool => Data::Bool(given.map(|of| of != 0).collect::<Vec<_>>().into()),
        })
    }

    /// What a formula reads there in this lane, if it is a single number or a `Bool`.
    fn read_in_a_lane(&self, instance: usize, read: &Read, lane: usize) -> Option<Scalar> {
        match *read {
            Read::Node(node) => number(&self.computed((instance, node)).data, lane),
            Read::Held(node, used) => match self.column((instance, node)) {
                Some(column) if column.active[lane] => number(&column.data, lane),
                _ => self.held(instance, used, lane),
            },
            Read::Name(used) => {
                let expression = self.expression(used);
                let (owner, lanes) = self.owner(instance, expression);
                let lane = lanes.map_or(lane, |lanes| lanes[lane]);
                number(&self.computed((owner, expression)).data, lane)
            }
        }
    }
}

impl Formula {
    /// The plan where what it reads is of these types.
    fn plan(&self, kinds: &[Kind]) -> Option<Rc<Plan>> {
        let mut plans = self.plans.borrow_mut();
        if let Some((_, plan)) = plans.iter().find(|(of, _)| of == kinds) {
            return plan.clone();
        }
        let plan = self.plan_over(kinds).map(Rc::new);
        plans.push((kinds.to_vec(), plan.clone()));
        plan
    }

    fn plan_over(&self, kinds: &[Kind]) -> Option<Plan> {
        let mut writer = Writer {
            row: vec![0; kinds.len()],
            steps: Vec::new(),
        };
        // Where the values lie that no operator has taken yet, and of which type they are.
        let mut values: Vec<(u32, Kind)> = Vec::new();
        let mut reads = (0..).zip(kinds.iter().copied());
        for step in &self.steps {
            let value = match step {
                Step::Number(value) => (writer.place(bits_of(*value)), kind_of(*value)),
                Step::Read => reads.next().expect("each step has its own"),
                Step::Call(op, count) => {
                    let args = values.split_off(values.len() - count);
                    writer.call(*op, &args)?
                }
            };
            values.push(value);
        }
        let (gives, kind) = values.pop()?;
        Some(Plan {
            row: writer.row,
            steps: writer.steps,
            gives,
            kind,
        })
    }
}

/// Writes the small steps of a formula down.
struct Writer {
    row: Vec<u32>,
    steps: Vec<Small>,
}

impl Writer {
    fn place(&mut self, value: u32) -> u32 {
        self.row.push(value);
        (self.row.len() - 1) as u32
    }

    fn step(&mut self, code: Code, args: &[(u32, Kind)]) -> u32 {
        let mut from = [0; MOST_TAKEN];
        for (from, (place, _)) in from.iter_mut().zip(args) {
            *from = *place;
        }
        let to = self.place(0);
        self.steps.push(Small { code, from, to });
        to
    }

    /// An operator over these numbers. One over more than it takes goes over them from the left (LIB-04).
    fn call(&mut self, op: Op, args: &[(u32, Kind)]) -> Option<(u32, Kind)> {
        let (first, rest) = args.split_first()?;
        if rest.iter().any(|(_, kind)| *kind != first.1) {
            return None;
        }
        if op == Op::Library(Head::NotEqual) {
            let is_equal = self.call(Op::Equal, args)?;
            return self.call(Op::Not, &[is_equal]);
        }
        let from_left = match op {
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide | Op::Modulo => true,
            Op::Library(head) => matches!(head, Head::And | Head::Or),
            _ => false,
        };
        let (code, kind) = code_of(op, args.len(), first.1)?;
        if !from_left || rest.is_empty() {
            return Some((self.step(code, args), kind));
        }
        let of_two = |so_far, next: &(u32, Kind)| (self.step(code, &[so_far, *next]), kind);
        Some(rest.iter().fold(*first, of_two))
    }
}

/// Whether there is a small step for the operator.
fn is_over_numbers(op: Op) -> bool {
    match op {
        Op::Library(head) => matches!(
            head,
            Head::And
                | Head::Or
                | Head::Greater
                | Head::AtMost
                | Head::AtLeast
                | Head::NotEqual
                | Head::Min
                | Head::Max
                | Head::Clamp
                | Head::Abs
                | Head::Sqrt
                | Head::Floor
                | Head::Ceil
                | Head::Round
                | Head::Fract
                | Head::FloorInt
                | Head::CeilInt
                | Head::RoundInt
                | Head::Int
                | Head::Float
                | Head::EaseIn
                | Head::EaseOut
                | Head::EaseInOut
                | Head::Sin
                | Head::Cos
                | Head::Tan
                | Head::Asin
                | Head::Acos
                | Head::Atan
                | Head::Exp
                | Head::Log
                | Head::Atan2
                | Head::Pow
        ),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compute::small::scalar;
    use crate::compute::small::tests::{as_a_column, same};

    /// What a formula of one operator over these values gives.
    fn of_one(op: Op, args: &[Scalar]) -> Option<Scalar> {
        let mut steps: Vec<Step> = args.iter().map(|_| Step::Read).collect();
        steps.push(Step::Call(op, args.len()));
        let formula = Formula {
            steps,
            reads: Vec::new(),
            nodes: 1,
            compare: 0,
            plans: RefCell::default(),
        };
        let kinds: Vec<Kind> = args.iter().copied().map(kind_of).collect();
        let plan = formula.plan(&kinds)?;
        let mut row = plan.row.clone();
        for (place, value) in row.iter_mut().zip(args) {
            *place = bits_of(*value);
        }
        go::<1>(&plan.steps, row.as_chunks_mut().0);
        Some(scalar(row[plan.gives as usize], plan.kind))
    }

    /// LIB-04, NUM-11: an operator over many values goes over them from the left, and `not=` is no step of its own.
    #[test]
    fn a_formula_computes_an_operator_as_a_column_is_computed() {
        let ints = [7, -3, 0, i32::MAX, 2, i32::MIN].map(Scalar::Int);
        let floats = [0.1, -2.5, 1e20, 0.3, f32::MAX, -0.0].map(Scalar::Float);
        let bools = [true, false, true, true, false, false].map(Scalar::Bool);
        let mut computed = 0;
        for name in ["+", "-", "*", "/", "mod", "=", "not=", "and", "or", "min"] {
            let op = Op::of(name).expect("it is there");
            for values in [ints, floats, bools] {
                for args in (1..=values.len()).flat_map(|many| values.windows(many)) {
                    if op.takes(args.len())
                        && let Some(one) = of_one(op, args)
                    {
                        assert_eq!(same(one), same(as_a_column(op, args)), "{name} {args:?}");
                        computed += 1;
                    }
                }
            }
        }
        assert!(computed > 100, "{computed}");
        let mixed = [Scalar::Int(1), Scalar::Float(1.0)];
        assert!(Op::of("+").is_some_and(|op| of_one(op, &mixed).is_none()));
    }
}
