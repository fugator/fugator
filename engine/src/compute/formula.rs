//! Operators over single numbers and `Bool` that lie in one another, such as `(mod (+ n by) 1000)`: under few lanes
//! they are computed in one go, and none of them is a node of the walk by itself. What comes out is the same bit for
//! bit, and it counts as many steps. Whether the values are single numbers is seen when they are there: where they
//! are not, the walk computes each node by itself, as it does under many lanes.
//!
//! What it finds out of a node, it keeps for the next ticks, and so it does the value of a literal.

use std::rc::Rc;

use super::cells::Key;
use super::collections::EXPRESSION;
use super::literal::literal;
use super::taken::holds_nothing;
use super::{Task, Walk};
use crate::arithmetic;
use crate::column::{Column, Data, Mask};
use crate::exact;
use crate::kernel::Scalar;
use crate::library::Head;
use crate::op::Op;
use crate::read::Item;
use crate::row::{InRows, Row};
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
pub(super) fn number(data: &Data, lane: usize) -> Option<Scalar> {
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
                    && !self.is_an_unfinished_kernel(node)
                    && !self.typed.unfinished.doubtful.contains(&node) =>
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
        if active[..] == [true] && self.reads_what_comes_late(at.0, formula) {
            // Each of its operators passes it on.
            self.cells.known[at.1] = Known::Apart;
            return Ok(None);
        }
        let mut numbers = std::mem::take(&mut self.numbers);
        let given = self.all_of_a_formula(at.0, formula, active, &mut numbers);
        numbers.clear();
        self.numbers = numbers;
        let Some(data) = given? else {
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

    fn reads_what_comes_late(&self, instance: usize, formula: &Formula) -> bool {
        let comes_late = |read: &Read| match *read {
            Read::Name(used) => {
                let expression = self.expression(used);
                let (owner, _) = self.owner(instance, expression);
                self.frames[&owner].late(expression).is_some()
            }
            Read::Held(node, _) | Read::Node(node) => self.frames[&instance].late(node).is_some(),
        };
        !self.late.is_empty() && formula.reads.iter().any(comes_late)
    }

    /// The value in each lane, which has no meaning in one that does not compute.
    fn all_of_a_formula(
        &self,
        instance: usize,
        formula: &Formula,
        active: &[bool],
        numbers: &mut Vec<Scalar>,
    ) -> Result<Option<Data>, &'static str> {
        /// The value of one kind in the only lane that computes, or in each of more.
        fn put<T: InRows>(held: &mut Row<T>, lanes: usize, lane: usize, value: T) {
            if held.is_empty() {
                held.resize(lanes, T::default());
            }
            held[lane] = value;
        }
        let mut all: Option<Data> = None;
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let Some(value) = self.one_of_a_formula(instance, formula, lane, numbers)? else {
                return Ok(None);
            };
            let all = all.get_or_insert_with(|| match value {
                Scalar::Int(_) => Data::Int(Row::default()),
                Scalar::Float(_) => Data::Float(Row::default()),
                Scalar::Bool(_) => Data::Bool(Row::default()),
            });
            match (all, value) {
                (Data::Int(all), Scalar::Int(x)) => put(all, active.len(), lane, x),
                (Data::Float(all), Scalar::Float(x)) => put(all, active.len(), lane, x),
                (Data::Bool(all), Scalar::Bool(x)) => put(all, active.len(), lane, x),
                _ => unreachable!("each lane has a value of the same type"),
            }
        }
        Ok(all)
    }

    fn one_of_a_formula(
        &self,
        instance: usize,
        formula: &Formula,
        lane: usize,
        numbers: &mut Vec<Scalar>,
    ) -> Result<Option<Scalar>, &'static str> {
        let mut reads = formula.reads.iter();
        numbers.clear();
        for step in &formula.steps {
            let value = match step {
                Step::Number(value) => Some(*value),
                Step::Read => match *reads.next().expect("each step has its own") {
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
                },
                Step::Call(op, count) => {
                    let args = numbers.len() - count;
                    let value = of_one(*op, &numbers[args..]);
                    numbers.truncate(args);
                    value
                }
            };
            match value {
                Some(value) => numbers.push(value),
                None => return Ok(None),
            }
        }
        Ok(numbers.pop())
    }
}

/// Whether [`of_one`] knows the operator.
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

/// What the operator gives over these values, as `compute/operators.rs` computes it for whole columns; none for values
/// that are not of its types.
fn of_one(op: Op, args: &[Scalar]) -> Option<Scalar> {
    use Scalar::{Bool, Float, Int};
    let in_order = |of_ints: fn(i32, i32) -> bool, of_floats: fn(f32, f32) -> bool| match args {
        [Int(a), Int(b)] => Some(Bool(of_ints(*a, *b))),
        [Float(a), Float(b)] => Some(Bool(of_floats(*a, *b))),
        _ => None,
    };
    let from_left = |of_ints: fn(i32, i32) -> i32, of_floats: fn(f32, f32) -> f32| {
        let (first, rest) = args
            .split_first()
            .filter(|(first, _)| !matches!(first, Bool(_)))?;
        rest.iter()
            .try_fold(*first, |so_far, next| match (so_far, *next) {
                (Int(a), Int(b)) => Some(Int(of_ints(a, b))),
                (Float(a), Float(b)) => Some(Float(of_floats(a, b))),
                _ => None,
            })
    };
    match op {
        Op::Add => from_left(arithmetic::add, |a, b| a + b),
        Op::Subtract => match args {
            [Int(a)] => Some(Int(arithmetic::negate(*a))),
            [Float(a)] => Some(Float(-a)),
            _ => from_left(arithmetic::subtract, |a, b| a - b),
        },
        Op::Multiply => from_left(arithmetic::multiply, |a, b| a * b),
        Op::Divide => from_left(arithmetic::quotient, |a, b| a / b),
        Op::Modulo => match args {
            [Int(_), Int(_)] => from_left(arithmetic::remainder, |a, _| a),
            _ => None,
        },
        Op::Less => in_order(|a, b| a < b, |a, b| a < b),
        Op::Equal => is_equal(args).map(Bool),
        Op::Not => match args {
            [Bool(a)] => Some(Bool(!a)),
            _ => None,
        },
        Op::Library(head) => match head {
            Head::And | Head::Or => {
                let is_and = head == Head::And;
                let all = args.iter().try_fold(is_and, |so_far, arg| match arg {
                    Bool(a) if is_and => Some(so_far && *a),
                    Bool(a) => Some(so_far || *a),
                    _ => None,
                });
                all.map(Bool)
            }
            Head::Greater => in_order(|a, b| a > b, |a, b| a > b),
            Head::AtMost => in_order(|a, b| a <= b, |a, b| a <= b),
            Head::AtLeast => in_order(|a, b| a >= b, |a, b| a >= b),
            Head::NotEqual => is_equal(args).map(|is_equal| Bool(!is_equal)),
            Head::Min => match args {
                [a, b] => smaller(*a, *b),
                _ => None,
            },
            Head::Max => match args {
                [a, b] => larger(*a, *b),
                _ => None,
            },
            Head::Clamp => match args {
                [x, low, high] => smaller(larger(*x, *low)?, *high),
                _ => None,
            },
            _ => of_a_float(head, args),
        },
    }
}

/// `=` over two values of one type.
fn is_equal(args: &[Scalar]) -> Option<bool> {
    match args {
        [Scalar::Int(a), Scalar::Int(b)] => Some(a == b),
        [Scalar::Float(a), Scalar::Float(b)] => Some(a == b),
        [Scalar::Bool(a), Scalar::Bool(b)] => Some(a == b),
        _ => None,
    }
}

/// LIB-14.
fn smaller(a: Scalar, b: Scalar) -> Option<Scalar> {
    match (a, b) {
        (Scalar::Int(a), Scalar::Int(b)) => Some(Scalar::Int(a.min(b))),
        (Scalar::Float(a), Scalar::Float(b)) => Some(Scalar::Float(arithmetic::smaller(a, b))),
        _ => None,
    }
}

/// LIB-15.
fn larger(a: Scalar, b: Scalar) -> Option<Scalar> {
    match (a, b) {
        (Scalar::Int(a), Scalar::Int(b)) => Some(Scalar::Int(a.max(b))),
        (Scalar::Float(a), Scalar::Float(b)) => Some(Scalar::Float(arithmetic::larger(a, b))),
        _ => None,
    }
}

/// The names over one `Float`, and those over two.
fn of_a_float(head: Head, args: &[Scalar]) -> Option<Scalar> {
    use super::library::{ease_in, ease_in_out, ease_out};
    use Scalar::{Float, Int};
    let x = match *args {
        [Int(n)] if head == Head::Abs => return Some(Int(arithmetic::magnitude(n))),
        [Int(n)] if head == Head::Float => return Some(Float(n as f32)),
        [Float(a), Float(b)] => {
            return match head {
                Head::Atan2 => Some(Float(exact::atan2(a, b))),
                Head::Pow => Some(Float(exact::pow(a, b))),
                _ => None,
            };
        }
        [Float(x)] => x,
        _ => return None,
    };
    let whole = |x: f32| Some(Int(arithmetic::whole(x)));
    Some(Float(match head {
        Head::FloorInt => return whole(x.floor()),
        Head::CeilInt => return whole(x.ceil()),
        Head::RoundInt => return whole(x.round_ties_even()),
        Head::Int => return whole(x),
        Head::Abs => x.abs(),
        Head::Sqrt => x.sqrt(),
        Head::Floor => x.floor(),
        Head::Ceil => x.ceil(),
        Head::Round => x.round_ties_even(),
        Head::Fract => x - x.floor(),
        Head::EaseIn => ease_in(x),
        Head::EaseOut => ease_out(x),
        Head::EaseInOut => ease_in_out(x),
        Head::Sin => exact::sin(x),
        Head::Cos => exact::cos(x),
        Head::Tan => exact::tan(x),
        Head::Asin => exact::asin(x),
        Head::Acos => exact::acos(x),
        Head::Atan => exact::atan(x),
        Head::Exp => exact::exp(x),
        Head::Log => exact::log(x),
        _ => return None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compute::operators::apply;

    /// NUM-11, LIB-04 to LIB-24, MATH-09 to MATH-19: what comes out for one value is what comes out for a column.
    #[test]
    fn one_value_is_computed_as_a_column_is() {
        let ints = [0, 1, -1, 2, -7, 12, i32::MAX, i32::MIN];
        let floats = [
            0.0,
            -0.0,
            0.25,
            0.5,
            -0.5,
            1.0,
            1.5,
            2.5,
            -3.75,
            9.5,
            1e-40,
            3e9,
            -1e20,
            f32::MAX,
        ];
        let mut values: Vec<Scalar> = ints.map(Scalar::Int).to_vec();
        values.extend(floats.map(Scalar::Float));
        values.extend([true, false].map(Scalar::Bool));
        let mut computed = 0;
        let mut compare = |op: Op, args: &[Scalar]| {
            let Some(one) = of_one(op, args) else {
                return false;
            };
            let columns: Vec<Column> = args.iter().map(column).collect();
            let columns: Vec<&Column> = columns.iter().collect();
            let whole = number(&apply(op, &columns, [true].into()).data, 0);
            let bits = |of: Option<Scalar>| match of {
                Some(Scalar::Float(x)) => (0, x.to_bits() as i32),
                Some(Scalar::Int(n)) => (1, n),
                Some(Scalar::Bool(b)) => (2, i32::from(b)),
                None => (3, 0),
            };
            assert_eq!(bits(Some(one)), bits(whole), "{op:?} {args:?}");
            computed += 1;
            true
        };
        for op in all() {
            let mut is_known = false;
            for &a in &values {
                is_known |= compare(op, &[a]);
                for &b in &values {
                    is_known |= compare(op, &[a, b]);
                    for &c in &values {
                        is_known |= compare(op, &[a, b, c]);
                    }
                }
            }
            assert!(is_known, "{op:?}");
        }
        assert!(computed > 10_000);
    }

    fn column(value: &Scalar) -> Column {
        let data = match *value {
            Scalar::Int(n) => Data::Int(vec![n].into()),
            Scalar::Float(x) => Data::Float(vec![x].into()),
            Scalar::Bool(b) => Data::Bool(vec![b].into()),
        };
        Column::new(data, [true])
    }

    fn all() -> impl Iterator<Item = Op> {
        let names = [
            "+",
            "-",
            "*",
            "/",
            "mod",
            "<",
            "=",
            "not",
            "and",
            "or",
            ">",
            "<=",
            ">=",
            "not=",
            "min",
            "max",
            "clamp",
            "abs",
            "sqrt",
            "floor",
            "ceil",
            "round",
            "fract",
            "floor-int",
            "ceil-int",
            "round-int",
            "int",
            "float",
            "ease-in",
            "ease-out",
            "ease-in-out",
            "sin",
            "cos",
            "tan",
            "asin",
            "acos",
            "atan",
            "exp",
            "log",
            "atan2",
            "pow",
        ];
        names.into_iter().map(|name| {
            let op = Op::of(name).unwrap_or_else(|| panic!("{name}"));
            assert!(is_over_numbers(op), "{name}");
            op
        })
    }
}
