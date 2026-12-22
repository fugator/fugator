//! Computing one tick of a program the checker has passed: a column for each expression, under
//! a mask of the lanes that compute it.
//!
//! An `if` computes its condition and then each branch under the lanes that take it (IF-02); a
//! branch that no lane takes is not computed. A `prev` reads what its cell held when the tick
//! began, and what a tick writes comes to the cells at its end (TICK-02). A cell is found by its
//! place in the program: the leaf of the name it belongs to, or the `prev` itself where it looks
//! back at no name (PREV-02, PREV-04).

use crate::Value;
use crate::arithmetic;
use crate::check::NON_FINITE;
use crate::column::{Column, Data};
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::read::{Item, Tree};
use crate::scope::{Role, Scoped, Target};

/// The number of instances of a program without `for-each` (ADR-0053 sentence 5).
const LANES: usize = 1;

/// What the cells of a program hold between two ticks, each at its place.
pub(crate) struct Cells(Vec<Option<Column>>);

impl Cells {
    /// The cells of a program that has not run.
    pub(crate) fn empty(tree: &Tree<'_>) -> Cells {
        Cells(vec![None; tree.nodes().len()])
    }
}

/// What one tick computes a column for, and under which lanes.
struct Task {
    node: usize,
    active: Vec<bool>,
}

/// The value of `main` in one tick, none where `main` is empty (TICK-04), or the reason to stop.
/// The program has no finding that is an error, so the last expression of `main` gives its value
/// (TICK-06, LET-12).
///
/// Only what this value and the cells need is computed (INCR-01, INCR-27): a binding when its
/// name is first read, or with its `let` where a cell runs with it, once in the tick (LET-05);
/// the expression at `_` only where a cell arises in it (LET-16).
///
/// With one lane, what a node needs is computed under the lanes of the first that needs it; more
/// lanes come with `for-each` (#322).
pub(crate) fn tick(
    tree: &Tree<'_>,
    scoped: &Scoped,
    floats: &[bool],
    cells: &mut Cells,
) -> Result<Option<Value>, &'static str> {
    let nodes = tree.nodes();
    let Some(&last) = tree.tops().last() else {
        return Ok(None);
    };
    let mut columns: Vec<Option<Column>> = vec![None; nodes.len()];
    // What the cells hold once the tick has ended.
    let mut fresh: Vec<(usize, Column)> = Vec::new();
    // What is still to compute, the next on top; each needs what is put above it.
    let mut todo = vec![Task {
        node: last,
        active: vec![true; LANES],
    }];
    while let Some(task) = todo.last() {
        let id = task.node;
        if columns[id].is_some() {
            todo.pop();
            continue;
        }
        let active = task.active.clone();
        let needs: Vec<Task> = needed(tree, scoped, &columns, cells, id, &active)
            .into_iter()
            .filter(|task| columns[task.node].is_none() && task.active.contains(&true))
            .collect();
        if !needs.is_empty() {
            todo.extend(needs.into_iter().rev());
            continue;
        }
        let computed = |k: usize| columns[k].as_ref().expect("computed before");
        let column = match (&scoped.roles[id], &nodes[id].item) {
            (Role::Literal, Item::Leaf(text)) => literal(text, floats[id], active),
            (Role::Operator(op), Item::Seq { children, .. }) => {
                let args: Vec<&Column> = children[1..].iter().map(|&k| computed(k)).collect();
                apply(*op, &args)
            }
            (Role::Name(used), _) => {
                let binding = &scoped.bindings[scoped.uses[*used].binding];
                Column {
                    active,
                    ..computed(binding.expression).clone()
                }
            }
            (Role::Body { bound, body }, _) => {
                // The cell of a name runs with its `let` (PREV-03, PREV-04).
                for &expression in bound {
                    if let Some(name) = scoped.cell_of(expression) {
                        fresh.push((name, computed(expression).clone()));
                    }
                }
                computed(*body.last().expect("a body has an expression")).clone()
            }
            (
                Role::If {
                    condition,
                    then,
                    otherwise,
                },
                _,
            ) => {
                let Data::Bool(condition) = &computed(*condition).data else {
                    unreachable!("the checker gives a condition the type Bool")
                };
                Column::select(
                    condition,
                    columns[*then].as_ref(),
                    columns[*otherwise].as_ref(),
                    &active,
                )
            }
            (Role::Prev { target, start }, _) => {
                let (place, written) = match *target {
                    Target::Name(used) => {
                        let binding = &scoped.bindings[scoped.uses[used].binding];
                        (binding.name, None)
                    }
                    Target::Expression(k) => (id, Some(computed(k).clone())),
                };
                if let Some(written) = written {
                    fresh.push((place, written));
                }
                let start = start.expect("the checker passes no prev without a start value");
                let held = held(cells, place, &active);
                Column::select(
                    &held,
                    cells.0[place].as_ref(),
                    columns[start].as_ref(),
                    &active,
                )
            }
            _ => unreachable!("the checker passes no other expression"),
        };
        if !column.is_finite() {
            return Err(NON_FINITE);
        }
        columns[id] = Some(column);
        todo.pop();
    }
    for (place, column) in fresh {
        Column::keep(&mut cells.0[place], column);
    }
    Ok(columns[last].as_ref().map(|column| column.value(0)))
}

/// The lanes of `active` in which the cell at this place holds a value.
fn held(cells: &Cells, place: usize, active: &[bool]) -> Vec<bool> {
    active
        .iter()
        .enumerate()
        .map(|(lane, &a)| a && cells.0[place].as_ref().is_some_and(|c| c.active[lane]))
        .collect()
}

/// What the node at `id` needs before it can be computed under these lanes, as far as that can
/// be said by now: the branches of an `if` once its condition is computed.
fn needed(
    tree: &Tree<'_>,
    scoped: &Scoped,
    columns: &[Option<Column>],
    cells: &Cells,
    id: usize,
    active: &[bool],
) -> Vec<Task> {
    let task = |node: usize, active: Vec<bool>| Task { node, active };
    let under = |node: usize| task(node, active.to_vec());
    match &scoped.roles[id] {
        Role::Name(used) => vec![under(
            scoped.bindings[scoped.uses[*used].binding].expression,
        )],
        Role::Operator(_) => match &tree.nodes()[id].item {
            Item::Seq { children, .. } => children[1..].iter().map(|&k| under(k)).collect(),
            Item::Leaf(_) => unreachable!("a call is a bracket"),
        },
        Role::Body { bound, body } => bound
            .iter()
            .filter(|&&k| scoped.eager[k])
            .chain(body.last())
            .map(|&k| under(k))
            .collect(),
        Role::If {
            condition,
            then,
            otherwise,
        } => {
            let Some(column) = &columns[*condition] else {
                return vec![under(*condition)];
            };
            let Data::Bool(holds) = &column.data else {
                unreachable!("the checker gives a condition the type Bool")
            };
            let taking = |taken: bool| {
                active
                    .iter()
                    .zip(holds)
                    .map(|(&a, &h)| a && h == taken)
                    .collect()
            };
            vec![task(*then, taking(true)), task(*otherwise, taking(false))]
        }
        Role::Prev { target, start } => {
            let (place, mut needs) = match *target {
                Target::Name(used) => (scoped.bindings[scoped.uses[used].binding].name, Vec::new()),
                Target::Expression(k) => (id, vec![under(k)]),
            };
            // The start value only where no value is held (PREV-06).
            let held = held(cells, place, active);
            let without = active.iter().zip(held).map(|(&a, h)| a && !h).collect();
            needs.extend(start.map(|start| task(start, without)));
            needs
        }
        _ => Vec::new(),
    }
}

/// The column of a leaf that is a value.
fn literal(text: &str, float: bool, active: Vec<bool>) -> Column {
    let data = match leaf::kind(text) {
        // binary32, rounded to nearest, ties to even (NUM-10).
        Kind::Number if float => Data::Float(vec![text.parse().expect("digits"); LANES]),
        Kind::Number => Data::Int(vec![
            text.parse().expect("the checker saw the range");
            LANES
        ]),
        Kind::Bool => Data::Bool(vec![text == "true"; LANES]),
        Kind::String => Data::String(vec![string_of(text); LANES]),
        Kind::Keyword => Data::Keyword(vec![text.to_string(); LANES]),
        _ => unreachable!("the checker passes only leaves that are values"),
    };
    Column::new(data, active)
}

/// The characters of a string as it is written: what stands between its quotes, each escape as
/// its character (READ-05, READ-10).
fn string_of(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text[1..text.len() - 1].chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next().expect("the reader saw the escape") {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            },
            c => c,
        });
    }
    out
}

/// An operator over its arguments, lane by lane; a lane that does not compute keeps a value of no
/// meaning.
fn apply(op: Op, args: &[&Column]) -> Column {
    let lanes = args[0].active.len();
    let active: Vec<bool> = (0..lanes)
        .map(|k| args.iter().all(|a| a.active[k]))
        .collect();
    let data = match (op, &args[0].data) {
        (Op::Not, Data::Bool(a)) => Data::Bool(a.iter().map(|&x| !x).collect()),
        // IFACE-01: numbers, `Bool`, `String` and `Keyword` compare by themselves.
        (Op::Equal, a) => Data::Bool(match (a, &args[1].data) {
            (Data::Int(a), Data::Int(b)) => zip(a, b, |a, b| a == b),
            // NUM-17: equal by IEEE 754.
            (Data::Float(a), Data::Float(b)) => zip(a, b, |a, b| a == b),
            (Data::Bool(a), Data::Bool(b)) => zip(a, b, |a, b| a == b),
            (Data::String(a), Data::String(b)) | (Data::Keyword(a), Data::Keyword(b)) => {
                a.iter().zip(b).map(|(a, b)| a == b).collect()
            }
            _ => unreachable!("the checker gives both sides one type"),
        }),
        (Op::Less, a) => Data::Bool(match (a, &args[1].data) {
            (Data::Int(a), Data::Int(b)) => zip(a, b, |a, b| a < b),
            // NUM-18: less by IEEE 754.
            (Data::Float(a), Data::Float(b)) => zip(a, b, |a, b| a < b),
            _ => unreachable!("the checker passes < only for numbers"),
        }),
        (Op::Subtract, Data::Int(a)) if args.len() == 1 => {
            Data::Int(a.iter().map(|&x| arithmetic::negate(x)).collect())
        }
        // LIB-08: the same Float with the other sign.
        (Op::Subtract, Data::Float(a)) if args.len() == 1 => {
            Data::Float(a.iter().map(|&x| -x).collect())
        }
        // More than two arguments are computed from the left (LIB-04).
        (_, Data::Int(first)) => {
            let operation = match op {
                Op::Add => arithmetic::add,
                Op::Subtract => arithmetic::subtract,
                Op::Multiply => arithmetic::multiply,
                Op::Divide => arithmetic::quotient,
                Op::Modulo => arithmetic::remainder,
                _ => unreachable!("an operator on two numbers"),
            };
            Data::Int(args[1..].iter().fold(first.clone(), |so_far, next| {
                let Data::Int(next) = &next.data else {
                    unreachable!("the checker gives the arguments one type")
                };
                zip(&so_far, next, operation)
            }))
        }
        // NUM-11: IEEE 754 in binary32, rounded to nearest, ties to even.
        (_, Data::Float(first)) => {
            let operation: fn(f32, f32) -> f32 = match op {
                Op::Add => |a, b| a + b,
                Op::Subtract => |a, b| a - b,
                Op::Multiply => |a, b| a * b,
                Op::Divide => |a, b| a / b,
                _ => unreachable!("an operator on two Float"),
            };
            Data::Float(args[1..].iter().fold(first.clone(), |so_far, next| {
                let Data::Float(next) = &next.data else {
                    unreachable!("the checker gives the arguments one type")
                };
                zip(&so_far, next, operation)
            }))
        }
        _ => unreachable!("the checker gives the arguments their types"),
    };
    // A step from the left that leaves the finite numbers does not come back into them: the
    // arguments are finite, and infinity or NaN beside a finite number stays one or the other.
    Column::new(data, active)
}

fn zip<T: Copy, R>(a: &[T], b: &[T], operation: impl Fn(T, T) -> R) -> Vec<R> {
    a.iter().zip(b).map(|(&a, &b)| operation(a, b)).collect()
}
