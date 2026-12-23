//! The delegate of a `generate`, and what is lifted over rasters, as a kernel ([`crate::kernel`]), for
//! a device that computes the texels in the place of the CPU.
//!
//! It goes through a body as the walk does, but once for all texels: a node gives a step in place
//! of a column, both branches of an `if` are written down, and a call writes out the body it calls.
//! No form chooses between two functions (FN-05), so it is known which one that is. A `defop` can
//! still call itself, through a name outside the delegate that the checker does not follow (#449):
//! then only the limit on the bodies brings that to an end, because no texel has decided yet which
//! branches it takes.
//!
//! What is read of a raster becomes several steps: those that find the texel, one for each texel that
//! is read, and those that mix them (RASTER-49), so that nothing is computed out of sight. A `match`
//! becomes an `if` for each of its branches.
//!
//! What stands outside the delegate is computed on the CPU before (GPU-11, GPU-13), also a name
//! that is read only in a branch of an `if` that no texel takes, since only the kernel finds out
//! which one that is. So whatever stops the engine there, such as a number that is not finite, stops
//! the program, although the CPU alone would not have computed it.

use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use super::cells::Key;
use super::held::{Held, What, number_of};
use super::instances::{TOP, Types};
use super::literal::literal;
use super::{Task, Walk};
use crate::collection::Operation;
use crate::column::{Column, Data, Function, Raster};
use crate::identity::Maker;
use crate::kernel::{Kernel, Read, Scalar, Step};
use crate::leaf::{self, Kind};
use crate::library::Head;
use crate::op::Op;
use crate::part::FAULT;
use crate::read::Item;
use crate::reading::{Filter, Reading};
use crate::scope::{Declared, Role, Target};

/// The reason to stop at an expression in a GPU body that has no kernel yet: a raster that arises
/// there, such as by a `generate` in a `generate`, what is computed with a time, and the `hash` of a
/// keyword.
pub(super) const NO_KERNEL: &str = "GPU body without a kernel";

/// How many steps a kernel has at most, and how many bodies are written out for it; and the reason to
/// stop at more: calls of calls multiply, so a short program can ask for more than any memory holds.
/// The compiler of a shader takes far longer for twice the steps than twice as long: that of Mesa
/// needs some ten seconds for this many additions, and minutes for as many divisions of an `Int`.
const MOST: usize = 1 << 12;
/// How many parts the builder of a kernel looks at in all: expressions, and what a value is made of.
/// Not every one of them has a step, such as a `String` in a record that no texel reads; so the steps
/// alone hold neither its time nor its memory.
const MOST_PARTS: usize = 1 << 18;
const STEPS: &str = "larger kernels than the engine counts";

/// What a delegate becomes.
pub(super) enum Built {
    /// These expressions outside it must be computed before.
    Needs(Vec<Task>),
    Kernel(Ready),
}

/// A kernel with what it takes from outside.
pub(super) struct Ready {
    pub(super) kernel: Kernel,
    pub(super) values: Vec<Scalar>,
    pub(super) rasters: Vec<Raster>,
}

/// Where the code of a function stands.
#[derive(Clone, Copy)]
enum Around {
    /// In this instance on the CPU, and in this lane of it.
    Outside(usize, usize),
    /// In the body of this number.
    Body(usize),
}

/// The context of `(entered?)` in a body: that of the function it computes (FN-04, DEFOP-17).
#[derive(Clone, Copy)]
enum Entered {
    /// The branch and the `every-when` on the CPU, each with its instance and the lane there.
    Outside([Option<(Key, usize)>; 2]),
    /// A branch that each texel takes or not. No program reads one: that would be state.
    Inside,
}

/// A function: the `fn` or `defop` that is its code, what its type variables stand for, where it
/// stands, and the context there.
#[derive(Clone)]
pub(super) struct Callee {
    base: usize,
    types: Rc<Types>,
    around: Around,
    entered: Entered,
}

/// A body that is written out: that of the delegate, or that of a call.
struct Body {
    /// The nodes of its code.
    code: Range<usize>,
    types: Rc<Types>,
    around: Around,
    entered: Entered,
    /// What its nodes give, as far as they are there.
    held: BTreeMap<usize, Held>,
    /// For each call in it the body that it calls.
    called: BTreeMap<usize, usize>,
    /// For each `match` in it the branches that a texel can take, in their order.
    branches: BTreeMap<usize, Vec<Branch>>,
}

/// A branch of a `match` that a texel can take.
#[derive(Clone, Copy)]
struct Branch {
    /// The step that says whether the pattern fits, none where it always does.
    fits: Option<usize>,
    expression: usize,
}

pub(super) struct Builder<'w, 't, 'a, 'r> {
    walk: &'w Walk<'t, 'a, 'r>,
    bodies: Vec<Body>,
    pub(super) steps: Vec<Step>,
    outside: Vec<Scalar>,
    rasters: Vec<Raster>,
    /// What a name from outside gives: by the instance, the expression, the lane and the path to
    /// the field that is read.
    names: BTreeMap<(usize, usize, usize, &'t str), Held>,
    needs: Vec<Task>,
    /// How many parts it has looked at ([`MOST_PARTS`]).
    parts: usize,
}

/// A node of a body.
type At = (usize, usize);

impl<'t, 'a, 'r> Walk<'t, 'a, 'r> {
    /// The kernel of this delegate for a raster of so many directions, or what must be computed
    /// before.
    pub(super) fn kernel(&self, of: Function, directions: usize) -> Result<Built, &'static str> {
        let mut builder = Builder::new(self);
        let of = self.outside(of)?;
        let places = vec![What::Place(directions).into(); self.params(of.base).len()];
        let texel = builder.value_of(of, places)?;
        let texel = builder.number(&texel)?;
        if !builder.needs.is_empty() {
            return Ok(Built::Needs(builder.needs));
        }
        builder.ready(texel).map(Built::Kernel)
    }

    /// The kernel of an operator over these arguments, some of which are rasters in this lane.
    pub(super) fn kernel_of_an_operator(
        &self,
        op: Op,
        args: &[&Column],
        lane: usize,
    ) -> Result<Ready, &'static str> {
        let mut builder = Builder::new(self);
        let args = builder.texels(args, lane)?;
        let texel = builder.operator(op, &args)?;
        let texel = builder.number(&texel)?;
        builder.ready(texel)
    }

    /// The kernel of a `select` over a condition and two sides. Both sides are there already, so to
    /// take one of them is all that is left of it (RASTER-36).
    pub(super) fn kernel_of_a_select(
        &self,
        args: &[&Column],
        lane: usize,
    ) -> Result<Ready, &'static str> {
        let mut builder = Builder::new(self);
        let args = builder.texels(args, lane)?;
        let [condition, a, b] = [0, 1, 2].map(|k| builder.number(&args[k]));
        let texel = builder.push(Step::If(condition?, a?, b?))?;
        builder.ready(texel)
    }

    /// The kernel of the operator that this call takes, lifted over these arguments.
    pub(super) fn kernel_of_a_defop(
        &self,
        at: Key,
        defop: usize,
        args: &[&Column],
        lane: usize,
    ) -> Result<Ready, &'static str> {
        let mut builder = Builder::new(self);
        let args = builder.texels(args, lane)?;
        let (base, types) = self.operator_at(at, defop)?;
        let callee = Callee {
            base,
            types: Rc::new(types),
            // It captures nothing, and without state it reads no context (GPU-31).
            around: Around::Outside(TOP, 0),
            entered: Entered::Inside,
        };
        let texel = builder.value_of(callee, args)?;
        let texel = builder.number(&texel)?;
        builder.ready(texel)
    }

    /// A function that stands outside the delegate.
    fn outside(&self, of: Function) -> Result<Callee, &'static str> {
        let callee = self.callee(&[of], &[true])?;
        let context = [callee.branch, callee.reader];
        Ok(Callee {
            base: callee.base,
            types: Rc::new(callee.types),
            around: Around::Outside(of.origin.instance, of.lane),
            entered: Entered::Outside(context.map(|of| of.map(|(key, lanes)| (key, lanes[0])))),
        })
    }
}

impl<'w, 't, 'a, 'r> Builder<'w, 't, 'a, 'r> {
    fn new(walk: &'w Walk<'t, 'a, 'r>) -> Self {
        Builder {
            walk,
            bodies: Vec::new(),
            steps: Vec::new(),
            outside: Vec::new(),
            rasters: Vec::new(),
            names: BTreeMap::new(),
            needs: Vec::new(),
            parts: 0,
        }
    }

    /// Counts what is looked at.
    pub(super) fn more_parts(&mut self, parts: usize) -> Result<(), &'static str> {
        self.parts = self.parts.saturating_add(parts);
        match self.parts > MOST_PARTS {
            true => Err(STEPS),
            false => Ok(()),
        }
    }

    /// The kernel whose texel this step gives: as the last one.
    fn ready(mut self, texel: usize) -> Result<Ready, &'static str> {
        if texel + 1 != self.steps.len() {
            self.push(Step::With(texel, Vec::new()))?;
        }
        Ok(Ready {
            kernel: Kernel { steps: self.steps },
            values: self.outside,
            rasters: self.rasters,
        })
    }

    /// What the columns have in this lane for each texel: a raster its texel at the same place, and
    /// anything else its value.
    fn texels(&mut self, args: &[&Column], lane: usize) -> Result<Vec<Held>, &'static str> {
        let mut given = Vec::new();
        for column in args {
            given.push(match &column.data {
                Data::Raster(rasters) => {
                    self.rasters.push(rasters[lane].clone());
                    self.value(Step::Texel(self.rasters.len() - 1))?
                }
                data => self.held_outside(data, lane)?,
            });
        }
        Ok(given)
    }

    /// What this function gives for these values of its parameters.
    fn value_of(&mut self, of: Callee, given: Vec<Held>) -> Result<Held, &'static str> {
        let body = self.body(of, given)?;
        let result = self.result_of(body);
        self.walk_through(result)?;
        Ok(self.given(result))
    }

    /// An operator over these values, from the left (LIB-04).
    fn operator(&mut self, op: Op, args: &[Held]) -> Result<Held, &'static str> {
        if let (Op::Equal, [a, b]) = (op, args) {
            return self.equal(a, b);
        }
        let args: Result<Vec<usize>, _> = args.iter().map(|arg| self.number(arg)).collect();
        let args = args?;
        let one = Step::Literal(Scalar::Float(1.0));
        Ok(Held::of_step(match (op, &args[..]) {
            // LIB-23: `x - floor(x)`. Every step that rounds stands in the kernel.
            (Op::Library(Head::Fract), &[x]) => {
                let floor = self.push(Step::Call(Op::Library(Head::Floor), vec![x]))?;
                self.push(Step::Call(Op::Subtract, vec![x, floor]))?
            }
            // LIB-29: `(+ (* (- 1.0 w) a) (* w b))` (FADE-18).
            (Op::Library(Head::Mix), &[a, b, w]) => {
                let one = self.push(one)?;
                let rest = self.push(Step::Call(Op::Subtract, vec![one, w]))?;
                let a = self.push(Step::Call(Op::Multiply, vec![rest, a]))?;
                let b = self.push(Step::Call(Op::Multiply, vec![w, b]))?;
                self.push(Step::Call(Op::Add, vec![a, b]))?
            }
            // One step for the three of them.
            (Op::Library(Head::Clamp), _) => self.push(Step::Call(op, args))?,
            _ => {
                let mut args = args;
                let first = args.drain(..args.len().min(2)).collect();
                let mut so_far = self.push(Step::Call(op, first))?;
                for next in args {
                    so_far = self.push(Step::Call(op, vec![so_far, next]))?;
                }
                so_far
            }
        }))
    }

    /// What a `texel` or a `sample` reads of this raster at this place (RASTER-42 to RASTER-49,
    /// RASTER-61).
    fn reading(&mut self, raster: &Held, place: &Held, how: Reading) -> Result<Held, &'static str> {
        let place_of = match &place.what {
            What::Unknown => return Ok(What::Unknown.into()),
            What::Record(vector) => {
                let components = vector.fields.iter();
                let components = components.map(|component| self.number(component));
                components.collect::<Result<Vec<_>, _>>()?
            }
            _ => return Err(NO_KERNEL),
        };
        let texel = self.over_a_raster(raster, &mut |builder, raster| {
            builder.read_at(raster, &place_of, how)
        })?;
        self.with(texel, raster.step.into_iter().chain(place.step))
    }

    /// What this gives over a raster from outside, or over the one that a texel chooses (IF-01).
    fn over_a_raster(
        &mut self,
        raster: &Held,
        of: &mut dyn FnMut(&mut Self, usize) -> Result<Held, &'static str>,
    ) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        match &raster.what {
            What::Raster(number) => of(self, *number),
            What::Either(condition, two) => {
                let a = self.over_a_raster(&two[0], of)?;
                let b = self.over_a_raster(&two[1], of)?;
                self.either(*condition, &a, &b)
            }
            What::Unknown => Ok(What::Unknown.into()),
            _ => Err(NO_KERNEL),
        }
    }

    fn read_at(
        &mut self,
        raster: usize,
        place: &[usize],
        how: Reading,
    ) -> Result<Held, &'static str> {
        let read = |at: Vec<(usize, bool)>| {
            Step::Read(Read {
                raster,
                edge: how.edge,
                at,
            })
        };
        if how.filter == Filter::None {
            return self.value(read(place.iter().map(|&index| (index, false)).collect()));
        }
        let floor = Op::Library(Head::Floor);
        // In each direction the texel at or before the place, and how far it is to the next one.
        let (mut texel, mut way) = (Vec::new(), Vec::new());
        for (direction, &u) in place.iter().enumerate() {
            let side = self.push(Step::Side(raster, direction))?;
            let mut t = self.push(Step::Call(Op::Multiply, vec![u, side]))?;
            if how.filter == Filter::Linear {
                let half = self.push(Step::Literal(Scalar::Float(0.5)))?;
                t = self.push(Step::Call(Op::Subtract, vec![t, half]))?;
            }
            let whole = self.push(Step::Call(floor, vec![t]))?;
            texel.push((whole, false));
            if how.filter == Filter::Linear {
                way.push(self.push(Step::Call(Op::Subtract, vec![t, whole]))?);
            }
        }
        if how.filter == Filter::Nearest {
            return self.value(read(texel));
        }
        // The bits of a number say in which directions it is the next texel.
        let mut texels = Vec::new();
        for corner in 0..1 << place.len() {
            let mut at = texel.clone();
            for (direction, (_, next)) in at.iter_mut().enumerate() {
                *next = corner >> direction & 1 == 1;
            }
            texels.push(self.push(read(at))?);
        }
        // Mixed first in `x`, then in `y`, then in `z`: `a · (1 − f) + b · f`.
        let one = self.push(Step::Literal(Scalar::Float(1.0)))?;
        for f in way {
            let rest = self.push(Step::Call(Op::Subtract, vec![one, f]))?;
            let mut mixed = Vec::new();
            for two in texels.chunks(2) {
                let a = self.push(Step::Call(Op::Multiply, vec![two[0], rest]))?;
                let b = self.push(Step::Call(Op::Multiply, vec![two[1], f]))?;
                mixed.push(self.push(Step::Call(Op::Add, vec![a, b]))?);
            }
            texels = mixed;
        }
        Ok(Held::of_step(texels[0]))
    }

    /// An aggregate over a raster (RASTER-54): the same for all texels, so the CPU computes it before.
    fn aggregate(
        &mut self,
        of: Operation,
        raster: &Held,
        float: bool,
    ) -> Result<Held, &'static str> {
        let value = self.over_a_raster(raster, &mut |builder, raster| {
            let texels = &builder.rasters[raster].texels;
            let value = builder.walk.aggregate_of_texels(of, texels, float);
            if matches!(&value, Data::Float(of) if !of[0].is_finite()) {
                // It stops the engine only where a texel needs it, so a step that leaves the finite
                // numbers stands for it.
                let [one, zero] = [1.0, 0.0].map(|x| builder.push(Step::Literal(Scalar::Float(x))));
                return builder.value(Step::Call(Op::Divide, vec![one?, zero?]));
            }
            builder.held_outside(&value, 0)
        })?;
        self.with(value, raster.step)
    }

    /// The branches of a `match` over this value that a texel can take, in their order, and what the
    /// names in their patterns catch (MATCH-02, MATCH-03); none while a pattern asks for a value that
    /// is not computed yet.
    fn branches(
        &mut self,
        body: usize,
        value: &Held,
        branches: &[usize],
    ) -> Result<Option<Vec<Branch>>, &'static str> {
        let mut taken = Vec::new();
        for &branch in branches {
            let Role::Branch {
                pattern,
                expression,
                ..
            } = self.walk.scoped.roles[branch]
            else {
                unreachable!("a branch")
            };
            let (mut fits, mut caught) = (Vec::new(), Vec::new());
            let mut can_fit = true;
            let mut todo = vec![(pattern, value.clone())];
            while let Some((node, of)) = todo.pop() {
                match &self.walk.scoped.roles[node] {
                    Role::Caught => caught.push((node, of)),
                    Role::Pattern { case, parts, .. } => {
                        let of = match of.what {
                            What::Case(of) => of,
                            What::Unknown => return Ok(None),
                            _ => unreachable!("the checker finds cases only in enums"),
                        };
                        let Some(payload) = of.payload(*case) else {
                            can_fit = false;
                            break;
                        };
                        if of.payloads.len() > 1 {
                            fits.push(self.is_the_case(of.case, *case)?);
                        }
                        todo.extend(parts.iter().copied().zip(payload.iter().cloned()));
                    }
                    _ => {}
                }
            }
            if !can_fit {
                continue;
            }
            self.bodies[body].held.extend(caught);
            let fits = match fits.is_empty() {
                true => None,
                false => Some(self.all(fits)?),
            };
            taken.push(Branch { fits, expression });
            if fits.is_none() {
                break;
            }
        }
        Ok(Some(taken))
    }

    /// Finds out what this node gives, and before it what it needs. The walk keeps its own stack: no
    /// program makes it recurse (ADR-0053 sentence 5).
    fn walk_through(&mut self, last: At) -> Result<(), &'static str> {
        let mut todo = vec![last];
        while let Some(&at) = todo.last() {
            if self.held(at).is_some() {
                todo.pop();
                continue;
            }
            let mut before = self.before(at);
            self.more_parts(1 + before.len())?;
            before.retain(|&at| self.held(at).is_none());
            if !before.is_empty() {
                todo.extend(before.into_iter().rev());
            } else if let Some(held) = self.give(at)? {
                self.bodies[at.0].held.insert(at.1, held);
                todo.pop();
            }
        }
        Ok(())
    }

    fn held(&self, (body, node): At) -> Option<Held> {
        self.bodies[body].held.get(&node).cloned()
    }

    /// What a node gives that the walk has been at.
    fn given(&self, at: At) -> Held {
        self.held(at).expect("given")
    }

    /// What must be there before the node gives anything: for a call its arguments, then the body
    /// it calls.
    fn before(&self, at: At) -> Vec<At> {
        let (body, node) = at;
        let here = |nodes: &[usize]| -> Vec<At> { nodes.iter().map(|&k| (body, k)).collect() };
        if let Some(&callee) = self.bodies[body].called.get(&node) {
            return vec![self.result_of(callee)];
        }
        // The expression that a name reads, where it stands in the delegate.
        let read = |used: usize| {
            let expression = self.walk.expression(used);
            match self.owner(body, expression) {
                Around::Body(owner) => Some((owner, expression)),
                Around::Outside(..) => None,
            }
        };
        match &self.walk.scoped.roles[node] {
            Role::Operator(_) => here(self.walk.arguments(node)),
            Role::Name(used) => read(*used).into_iter().collect(),
            Role::Body { bound, body: last } => {
                let mut nodes = self.eager(bound);
                nodes.extend(last.last());
                here(&nodes)
            }
            Role::ResetWhen {
                condition,
                body: last,
            } => {
                let mut nodes = vec![*condition];
                nodes.extend(last.last());
                here(&nodes)
            }
            Role::If {
                condition,
                then,
                otherwise,
            } => here(&[*condition, *then, *otherwise]),
            Role::Apply(used) => {
                let mut nodes: Vec<At> = read(*used).into_iter().collect();
                nodes.extend(here(self.walk.arguments(node)));
                nodes
            }
            Role::Call { args, .. } | Role::Case { parts: args, .. } => here(args),
            Role::Vector { parts, .. } => here(parts),
            Role::Record { values, .. } => here(&values_of(values)),
            Role::With { record, values, .. } => {
                here(&[&[*record], &values_of(values)[..]].concat())
            }
            Role::Match { value, .. } => match self.bodies[body].branches.get(&node) {
                None => here(&[*value]),
                Some(branches) => {
                    let expressions = branches.iter().map(|branch| branch.expression);
                    here(&expressions.collect::<Vec<_>>())
                }
            },
            Role::Select(args) => here(args),
            Role::Texel { raster, place, .. } => here(&[*raster, *place]),
            Role::Operation { args, options, .. } => {
                let options = options.iter().map(|&(_, value)| value);
                here(&args.iter().copied().chain(options).collect::<Vec<_>>())
            }
            Role::SizeOf(of) | Role::Rel(of) => here(&[*of]),
            Role::Vox(sides) => here(sides),
            Role::Timed(_) | Role::Make(_) => here(self.walk.arguments(node)),
            // The start value only where no value is held (PREV-06).
            Role::Prev {
                target: Target::Name(used),
                start: Some(start),
                delay: None,
            } if self.cell(body, *used).is_none() => here(&[*start]),
            _ => Vec::new(),
        }
    }

    /// The cell of a name outside the delegate, and the lane in it, where a value is held.
    fn cell(&self, body: usize, used: usize) -> Option<(&'w Data, usize)> {
        let name = self.walk.scoped.bindings[self.walk.scoped.uses[used].binding].name;
        let Around::Outside(instance, lane) = self.owner(body, name) else {
            unreachable!("no state arises in a GPU body (RASTER-14)")
        };
        let cell = self.walk.cells.values.get(&(instance, name))?;
        // An element of a `for-each` that is new has no lane there yet.
        let held = cell.active.get(lane) == Some(&true);
        held.then_some((&cell.data, lane))
    }

    /// What the node gives. None where it is a call whose body was not written out yet, or a `match`
    /// whose branches were not known; now it is begun.
    fn give(&mut self, at: At) -> Result<Option<Held>, &'static str> {
        let (body, node) = at;
        let walk = self.walk;
        let held = match &walk.scoped.roles[node] {
            Role::Literal => {
                let literal = literal(self.leaf(node), walk.typed.floats[node], vec![true]);
                match self.scalar(&literal.data, 0) {
                    Some((what, value)) => Held {
                        what,
                        step: Some(self.push(Step::Literal(value))?),
                    },
                    None => What::Other.into(),
                }
            }
            Role::Operator(op) => {
                let args = walk.arguments(node).iter();
                let args: Vec<Held> = args.map(|&arg| self.given((body, arg))).collect();
                self.operator(*op, &args)?
            }
            Role::Name(used) => {
                let text = self.leaf(node);
                let path = match leaf::kind(text) {
                    Kind::FieldPath => text.split_once('.').map_or("", |(_, path)| path),
                    _ => "",
                };
                self.read(body, *used, path)?
            }
            Role::Body { bound, body: last } => {
                let last = *last.last().expect("a body has an expression");
                let eager = self.steps_of(body, &self.eager(bound));
                self.with(self.given((body, last)), eager)?
            }
            // No state arises in it that it could take away.
            Role::ResetWhen {
                condition,
                body: last,
            } => {
                let last = *last.last().expect("a body has an expression");
                let condition = self.steps_of(body, &[*condition]);
                self.with(self.given((body, last)), condition)?
            }
            Role::If {
                condition,
                then,
                otherwise,
            } => {
                let [condition, then, otherwise] =
                    [condition, then, otherwise].map(|&k| self.given((body, k)));
                let condition = self.number(&condition)?;
                self.either(condition, &then, &otherwise)?
            }
            Role::Match { value, branches } => {
                let value = self.given((body, *value));
                let Some(taken) = self.bodies[body].branches.get(&node).cloned() else {
                    let Some(taken) = self.branches(body, &value, branches)? else {
                        return Ok(Some(What::Unknown.into()));
                    };
                    self.bodies[body].branches.insert(node, taken);
                    return Ok(None);
                };
                let mut taken = taken.into_iter().rev();
                // The checker passes only a `match` whose last branch fits where no other does.
                let last = taken.next().ok_or(NO_KERNEL)?;
                let mut held = self.given((body, last.expression));
                for Branch { fits, expression } in taken {
                    let fits = fits.expect("another branch comes after it");
                    let branch = self.given((body, expression));
                    held = self.either(fits, &branch, &held)?;
                }
                self.with(held, value.step)?
            }
            // Both sides are computed (RASTER-36).
            Role::Select(args) => {
                let [condition, a, b] = args.map(|k| self.given((body, k)));
                let condition = self.number(&condition)?;
                if [&a, &b].iter().any(|of| of.is_a_raster()) {
                    return Err(NO_KERNEL);
                }
                let held = self.either(condition, &a, &b)?;
                self.with(held, a.step.into_iter().chain(b.step))?
            }
            Role::Record { of, values, .. } => {
                let names = Rc::clone(&walk.scoped.types[*of].names);
                let values = values_of(values).into_iter();
                let fields = values.map(|value| self.given((body, value)));
                let fields = fields.collect();
                self.record(names, fields)?
            }
            Role::Case { case, parts, .. } => {
                let parts = parts.iter().map(|&part| self.given((body, part)));
                let payload: Vec<Held> = parts.collect();
                let number = self.push(Step::Literal(number_of(*case)))?;
                self.case(number, vec![(*case, payload)])?
            }
            Role::With { record, values, .. } => {
                let held = self.given((body, *record));
                match &held.what {
                    What::Unknown => held,
                    What::Record(of) => {
                        let mut fields = of.fields.clone();
                        for &(word, value) in values {
                            let word = self.leaf(word.expect("the checker passes only pairs"));
                            let number = of.names.parts.iter().position(|name| *name == word[1..]);
                            let number =
                                number.expect("the checker passes only fields of the record");
                            fields[number] = self.given((body, value));
                        }
                        let names = Rc::clone(&of.names);
                        let changed = self.record(names, fields)?;
                        self.with(changed, held.step)?
                    }
                    _ => unreachable!("the checker lets with change only records"),
                }
            }
            Role::Vector { of, parts } => {
                let parts = parts.iter().map(|&part| self.given((body, part)));
                let parts = parts.collect();
                self.vector(*of, parts)?
            }
            Role::Texel { raster, place, how } => {
                let [raster, place] = [raster, place].map(|&k| self.given((body, k)));
                self.reading(&raster, &place, *how)?
            }
            Role::Operation { of, args, options } if of.is_aggregate() => {
                let raster = self.given((body, args[0]));
                let options: Vec<usize> = options.iter().map(|&(_, value)| value).collect();
                let options = self.steps_of(body, &options);
                let value = self.aggregate(*of, &raster, walk.typed.floats[node])?;
                self.with(value, options)?
            }
            Role::Make(maker @ (Maker::Hash | Maker::HashFloat)) => {
                let mut hash = self.push(Step::Literal(Scalar::Int(0)))?;
                let mut also = Vec::new();
                for &arg in walk.arguments(node) {
                    let held = self.given((body, arg));
                    let value = match &held.what {
                        // An enum without a payload is the number of its case (RAND-05).
                        What::Case(of) => of.case,
                        _ => self.number(&held)?,
                    };
                    hash = self.push(Step::Hash(hash, value))?;
                    also.extend(held.step.filter(|&step| step != value));
                }
                if *maker == Maker::HashFloat {
                    hash = self.push(Step::HashFloat(hash))?;
                }
                self.with(Held::of_step(hash), also)?
            }
            // Sizes and times: no kernel computes with them, but some are there and not read.
            Role::SizeOf(_) | Role::Rel(_) | Role::Vox(_) | Role::Timed(_) | Role::Moment(_) => {
                let parts: Vec<usize> = self.before(at).into_iter().map(|(_, k)| k).collect();
                let parts = self.steps_of(body, &parts);
                self.with(What::Other.into(), parts)?
            }
            Role::Fn { branch, .. } => {
                let code = (node, Types::default());
                What::Function(self.inside(body, code, *branch)).into()
            }
            Role::Bare { defop, branch, .. } => {
                let code = self.code_of_an_operator(body, node, *defop)?;
                What::Function(self.inside(body, code, *branch)).into()
            }
            Role::Apply(used) => {
                let function = self.read(body, *used, "")?;
                match function.what {
                    What::Function(callee) => {
                        return self.called(at, callee, function.step, walk.arguments(node));
                    }
                    What::Unknown => function,
                    _ => unreachable!("the checker calls only functions"),
                }
            }
            Role::Call {
                defop,
                args,
                branch,
                ..
            } => {
                let code = self.code_of_an_operator(body, node, *defop)?;
                let callee = self.inside(body, code, *branch);
                return self.called(at, callee, None, args);
            }
            Role::Prev {
                target: Target::Name(used),
                start: Some(start),
                delay: None,
            } => match self.cell(body, *used) {
                Some((data, lane)) => self.held_outside(data, lane)?,
                None => self.given((body, *start)),
            },
            Role::Entered { branch: None, .. } => match self.bodies[body].entered {
                Entered::Outside(context) => {
                    let entered = match context {
                        [_, Some((reader, lane))] => walk.since[&reader][lane],
                        [Some((branch, lane)), None] => walk.entering[&branch][lane],
                        // As on the CPU.
                        [None, None] if walk.cells.ran && !walk.cells.asked => return Err(FAULT),
                        // True in the first tick (ENTER-03).
                        [None, None] => !walk.cells.ran,
                    };
                    self.outside(Scalar::Bool(entered))?
                }
                Entered::Inside => return Err(NO_KERNEL),
            },
            _ => return Err(NO_KERNEL),
        };
        Ok(Some(held))
    }

    /// The value of the body that a call calls. A call computes every argument, also one that its
    /// body does not read, and before them the function, which may have a step of its own.
    fn called(
        &mut self,
        (body, node): At,
        of: Callee,
        function: Option<usize>,
        args: &[usize],
    ) -> Result<Option<Held>, &'static str> {
        if let Some(&callee) = self.bodies[body].called.get(&node) {
            let result = self.given(self.result_of(callee));
            let mut also = self.steps_of(body, args);
            also.extend(function);
            return self.with(result, also).map(Some);
        }
        let given = args.iter().map(|&k| self.given((body, k))).collect();
        let callee = self.body(of, given)?;
        self.bodies[body].called.insert(node, callee);
        Ok(None)
    }

    /// The steps of these nodes.
    fn steps_of(&self, body: usize, nodes: &[usize]) -> Vec<usize> {
        let steps = nodes.iter().filter_map(|&k| self.given((body, k)).step);
        steps.collect()
    }

    /// A function that stands in this body, in this branch of an `if` there.
    fn inside(&self, body: usize, (base, types): (usize, Types), branch: Option<usize>) -> Callee {
        Callee {
            base,
            types: Rc::new(types),
            around: Around::Body(body),
            entered: match branch {
                Some(_) => Entered::Inside,
                None => self.bodies[body].entered,
            },
        }
    }

    /// The code of the operator that a call or a bare name at this node takes, and what its type
    /// variables stand for, as `Walk::operator_at`.
    fn code_of_an_operator(
        &self,
        body: usize,
        node: usize,
        defop: usize,
    ) -> Result<(usize, Types), &'static str> {
        let stands_for = |of: &Declared| self.stands_for(body, of);
        self.walk.operator_of(node, defop, stands_for)
    }

    /// The type that this one is in this body, as `Walk::stands_for`.
    fn stands_for(&self, mut body: usize, of: &Declared) -> Declared {
        let variable = match of {
            Declared::Variable(variable) => variable,
            Declared::List(of) => return Declared::List(Rc::new(self.stands_for(body, of))),
            _ => return of.clone(),
        };
        loop {
            if let Some(of) = self.bodies[body].types.get(*variable) {
                return of.clone();
            }
            match self.bodies[body].around {
                Around::Body(around) => body = around,
                Around::Outside(instance, _) => return self.walk.stands_for(instance, of),
            }
        }
    }

    /// The body of a function with these values of its parameters, and its number.
    fn body(&mut self, of: Callee, given: Vec<Held>) -> Result<usize, &'static str> {
        if self.bodies.len() >= MOST {
            return Err(STEPS);
        }
        let params = self.walk.params(of.base).into_iter();
        self.bodies.push(Body {
            code: of.base..self.walk.scoped.ends[of.base],
            types: of.types,
            around: of.around,
            entered: of.entered,
            held: params.zip(given).collect(),
            called: BTreeMap::new(),
            branches: BTreeMap::new(),
        });
        Ok(self.bodies.len() - 1)
    }

    /// The last expression of a body.
    fn result_of(&self, body: usize) -> At {
        (body, self.walk.last_of(self.bodies[body].code.start))
    }

    /// The bindings of a `let` that are computed though no one may read them.
    fn eager(&self, bound: &[usize]) -> Vec<usize> {
        let eager = &self.walk.scoped.eager;
        bound.iter().copied().filter(|&k| eager[k]).collect()
    }

    fn leaf(&self, node: usize) -> &'t str {
        match self.walk.tree.nodes()[node].item {
            Item::Leaf(text) => text,
            Item::Seq { .. } => unreachable!("a literal and a name are leaves"),
        }
    }

    /// Where the node stands, as seen from this body: in it, or around the functions that lead
    /// there.
    fn owner(&self, mut body: usize, node: usize) -> Around {
        loop {
            // The function itself stands around its code.
            let code = &self.bodies[body].code;
            if code.start < node && node < code.end {
                return Around::Body(body);
            }
            match self.bodies[body].around {
                Around::Body(around) => body = around,
                Around::Outside(instance, lane) => {
                    let (owner, lanes) = self.walk.owner(instance, node);
                    return Around::Outside(owner, lanes.map_or(lane, |lanes| lanes[lane]));
                }
            }
        }
    }

    /// What a name gives, or for a field path that begins with it this field.
    fn read(&mut self, body: usize, used: usize, path: &'t str) -> Result<Held, &'static str> {
        let expression = self.walk.expression(used);
        let (instance, lane) = match self.owner(body, expression) {
            Around::Body(owner) => return self.field(self.given((owner, expression)), path),
            Around::Outside(instance, lane) => (instance, lane),
        };
        if let Some(held) = self.names.get(&(instance, expression, lane, path)) {
            return Ok(held.clone());
        }
        let column = self.walk.column((instance, expression));
        let held = match column.filter(|column| column.active[lane]) {
            None => {
                let mut active = vec![false; self.walk.frames[&instance].lanes()];
                active[lane] = true;
                self.needs.push(Task {
                    at: (instance, expression),
                    active,
                });
                What::Unknown.into()
            }
            Some(column) => {
                let names = path.split('.').filter(|name| !name.is_empty());
                let field = names.fold(&column.data, |of, name| of.field(name));
                self.held_outside(field, lane)?
            }
        };
        self.names
            .insert((instance, expression, lane, path), held.clone());
        Ok(held)
    }

    /// What this lane of a column outside the delegate gives.
    fn held_outside(&mut self, data: &Data, lane: usize) -> Result<Held, &'static str> {
        if let Some((what, value)) = self.scalar(data, lane) {
            let step = self.outside(value)?.step;
            return Ok(Held { what, step });
        }
        Ok(match data {
            Data::Function(functions) => What::Function(self.walk.outside(functions[lane])?).into(),
            Data::Raster(rasters) => {
                self.rasters.push(rasters[lane].clone());
                What::Raster(self.rasters.len() - 1).into()
            }
            Data::Record(of) => {
                let fields = data.fields().iter();
                let fields = fields.map(|field| self.held_outside(field, lane));
                let fields = fields.collect::<Result<_, _>>()?;
                self.record(Rc::clone(of.names()), fields)?
            }
            Data::Case(_) => {
                let case = data.cases().expect("it is an enum")[lane];
                let (_, payload) = data.payload(case);
                let payload = payload.iter().map(|part| self.held_outside(part, lane));
                let payload = payload.collect::<Result<_, _>>()?;
                let number = self.outside(number_of(case))?;
                let number = self.number(&number)?;
                self.case(number, vec![(case, payload)])?
            }
            _ => What::Other.into(),
        })
    }

    /// The value of this lane, where a kernel computes with it.
    fn scalar(&self, data: &Data, lane: usize) -> Option<(What, Scalar)> {
        let value = match data {
            Data::Int(values) => Scalar::Int(values[lane]),
            Data::Float(values) => Scalar::Float(values[lane]),
            Data::Bool(values) => Scalar::Bool(values[lane]),
            // By the place where it stands first in the text: two are equal where that is the same
            // one.
            Data::Keyword(words) => {
                let mut nodes = self.walk.tree.nodes().iter();
                let word =
                    |item: &Item<'_>| matches!(item, Item::Leaf(text) if **text == *words[lane]);
                let first = nodes.position(|node| word(&node.item))?;
                return Some((What::Keyword, number_of(first)));
            }
            _ => return None,
        };
        Some((What::Value, value))
    }

    /// One more value from outside.
    fn outside(&mut self, value: Scalar) -> Result<Held, &'static str> {
        self.outside.push(value);
        self.value(Step::Outside(self.outside.len() - 1))
    }

    /// What one more step gives.
    pub(super) fn value(&mut self, step: Step) -> Result<Held, &'static str> {
        self.push(step).map(Held::of_step)
    }

    /// One more step, and its number.
    pub(super) fn push(&mut self, step: Step) -> Result<usize, &'static str> {
        if self.steps.len() >= MOST {
            return Err(STEPS);
        }
        self.steps.push(step);
        Ok(self.steps.len() - 1)
    }
}

/// The expressions of the values that a record or a `with` gets.
fn values_of(values: &[(Option<usize>, usize)]) -> Vec<usize> {
    values.iter().map(|&(_, value)| value).collect()
}
