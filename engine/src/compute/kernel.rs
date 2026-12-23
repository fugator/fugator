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
//! What stands outside the delegate is computed on the CPU before (GPU-11, GPU-13), also a name
//! that is read only in a branch of an `if` that no texel takes, since only the kernel finds out
//! which one that is. So whatever stops the engine there, such as a number that is not finite, stops
//! the program, although the CPU alone would not have computed it.

use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use super::cells::Key;
use super::instances::TOP;
use super::literal::literal;
use super::operators::apply;
use super::raster::{field_of_a_place, place};
use super::{Task, Walk};
use crate::Texels;
use crate::column::{Column, Data, Extent, Function, TexelPlace};
use crate::kernel::{Field, Kernel, Outside, Scalar, Slice, Step};
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::part::FAULT;
use crate::read::Item;
use crate::scope::{Role, Target};

/// The reason to stop at an expression in a GPU body that has no kernel yet: a form of rasters
/// there, a name of the library, a `match`, and a value that is no number and no `Bool`.
const NO_KERNEL: &str = "GPU body without a kernel";

/// How many steps a kernel has at most, and how many bodies are written out for it; and the reason to
/// stop at more: calls of calls multiply, so a short program can ask for more than any memory holds.
/// The compiler of a shader takes far longer for twice the steps than twice as long: that of Mesa
/// needs some ten seconds for this many additions, and minutes for as many divisions of an `Int`.
const MOST: usize = 1 << 12;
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
    pub(super) rasters: Vec<Rc<Data>>,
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

/// A function: the `fn` or `defop` that is its code, where that stands, and the context there.
#[derive(Clone, Copy)]
struct Callee {
    base: usize,
    around: Around,
    entered: Entered,
}

/// What a node gives.
#[derive(Clone, Copy)]
struct Held {
    what: What,
    /// The step of its value. For what no step gives, a step with all that is computed on the way
    /// there, such as the other arguments of the call that gave it.
    step: Option<usize>,
}

/// What kind of thing a node gives, the same for all texels but for the value of a step.
#[derive(Clone, Copy)]
enum What {
    /// The value of the step.
    Value,
    /// The place `p`.
    Place,
    Function(Callee),
    /// Something from outside that no kernel computes with.
    Other,
    /// Something from outside that is not computed yet, or that hangs on it.
    Unknown,
}

impl From<What> for Held {
    fn from(what: What) -> Self {
        Held { what, step: None }
    }
}

/// A body that is written out: that of the delegate, or that of a call.
struct Body {
    /// The nodes of its code.
    code: Range<usize>,
    around: Around,
    entered: Entered,
    /// What its nodes give, as far as they are there.
    held: BTreeMap<usize, Held>,
    /// For each call in it the body that it calls.
    called: BTreeMap<usize, usize>,
}

struct Builder<'w, 't, 'a, 'r> {
    walk: &'w Walk<'t, 'a, 'r>,
    bodies: Vec<Body>,
    steps: Vec<Step>,
    outside: Vec<Scalar>,
    rasters: Vec<Rc<Data>>,
    /// What a name from outside gives: by the instance, the expression, the lane and the path to
    /// the field that is read.
    names: BTreeMap<(usize, usize, usize, &'t str), Held>,
    needs: Vec<Task>,
}

/// A node of a body.
type At = (usize, usize);

impl<'t, 'a, 'r> Walk<'t, 'a, 'r> {
    /// The kernel of this delegate, or what must be computed before.
    pub(super) fn kernel(&self, of: Function) -> Result<Built, &'static str> {
        let mut builder = Builder::new(self);
        let of = self.outside(of)?;
        let places = vec![What::Place.into(); self.params(of.base).len()];
        let texel = builder.value_of(of, places)?;
        let texel = builder.number(texel)?;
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
        let steps: Result<_, _> = args.iter().map(|&arg| builder.number(arg)).collect();
        let texel = builder.operator(op, steps?)?;
        let texel = builder.number(texel)?;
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
        let [condition, a, b] = [0, 1, 2].map(|k| builder.number(args[k]));
        let texel = builder.push(Step::If(condition?, a?, b?))?;
        let texel = builder.number(texel)?;
        builder.ready(texel)
    }

    /// The kernel of a `defop` that is lifted over these arguments.
    pub(super) fn kernel_of_a_defop(
        &self,
        defop: usize,
        args: &[&Column],
        lane: usize,
    ) -> Result<Ready, &'static str> {
        let mut builder = Builder::new(self);
        let args = builder.texels(args, lane)?;
        let callee = Callee {
            base: self.scoped.defops[defop].node,
            // It captures nothing, and without state it reads no context (GPU-31).
            around: Around::Outside(TOP, 0),
            entered: Entered::Inside,
        };
        let texel = builder.value_of(callee, args)?;
        let texel = builder.number(texel)?;
        builder.ready(texel)
    }

    /// A function that stands outside the delegate.
    fn outside(&self, of: Function) -> Result<Callee, &'static str> {
        let callee = self.callee(&[of], &[true])?;
        let context = [callee.branch, callee.reader];
        Ok(Callee {
            base: callee.base,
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
                    self.rasters.push(Rc::clone(&rasters[lane].texels));
                    self.push(Step::Texel(self.rasters.len() - 1))?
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

    /// An operator over the values of these steps, from the left (LIB-04).
    fn operator(&mut self, op: Op, args: Vec<usize>) -> Result<Held, &'static str> {
        let mut args = args;
        let first = args.drain(..args.len().min(2)).collect();
        let mut so_far = self.push(Step::Call(op, first))?;
        for next in args {
            let before = self.number(so_far)?;
            so_far = self.push(Step::Call(op, vec![before, next]))?;
        }
        Ok(so_far)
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
        self.bodies[body].held.get(&node).copied()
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
            Role::Call { args, .. } => here(args),
            // The start value only where no value is held (PREV-06).
            Role::Prev {
                target: Target::Name(used),
                start: Some(start),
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

    /// What the node gives. None where it is a call whose body was not written out yet; now it is
    /// begun.
    fn give(&mut self, at: At) -> Result<Option<Held>, &'static str> {
        let (body, node) = at;
        let walk = self.walk;
        let held = match &walk.scoped.roles[node] {
            Role::Literal => {
                let literal = literal(self.leaf(node), walk.typed.floats[node], vec![true]);
                match scalar(&literal.data, 0) {
                    Some(value) => self.push(Step::Literal(value))?,
                    None => What::Other.into(),
                }
            }
            Role::Operator(Op::Library(_)) => return Err(NO_KERNEL),
            Role::Operator(op) => {
                let mut args = Vec::new();
                for &arg in walk.arguments(node) {
                    args.push(self.step((body, arg))?);
                }
                self.operator(*op, args)?
            }
            Role::Name(used) => {
                let text = self.leaf(node);
                let path = match leaf::kind(text) {
                    Kind::FieldPath => text.split_once('.').map_or("", |(_, path)| path),
                    _ => "",
                };
                let held = self.read(body, *used, path)?;
                match held.what {
                    What::Place if !path.is_empty() => {
                        let (field, direction) = Field::of(path);
                        let field = self.push(Step::Place(field, direction.ok_or(NO_KERNEL)?))?;
                        self.with(field, held.step)?
                    }
                    _ => held,
                }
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
                    [condition, then, otherwise].map(|&k| self.step((body, k)));
                self.push(Step::If(condition?, then?, otherwise?))?
            }
            Role::Fn { branch, .. } => What::Function(self.inside(body, node, *branch)).into(),
            Role::Bare { defop, branch, .. } => {
                let base = self.code_of_an_operator(node, *defop)?;
                What::Function(self.inside(body, base, *branch)).into()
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
                let callee = self.inside(body, self.code_of_an_operator(node, *defop)?, *branch);
                return self.called(at, callee, None, args);
            }
            Role::Prev {
                target: Target::Name(used),
                start: Some(start),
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

    /// The same as what is held, where these steps are computed too.
    fn with(
        &mut self,
        mut held: Held,
        also: impl IntoIterator<Item = usize>,
    ) -> Result<Held, &'static str> {
        let mut also = also.into_iter().peekable();
        if also.peek().is_some() {
            // What no step gives has no value: any of the steps can stand in front.
            let value = held.step.or_else(|| also.next()).expect("one of them");
            let also: Vec<usize> = also.collect();
            held.step = match &also[..] {
                [] => Some(value),
                _ => self.push(Step::With(value, also))?.step,
            };
        }
        Ok(held)
    }

    /// A function that stands in this body, in this branch of an `if` there.
    fn inside(&self, body: usize, base: usize, branch: Option<usize>) -> Callee {
        Callee {
            base,
            around: Around::Body(body),
            entered: match branch {
                Some(_) => Entered::Inside,
                None => self.bodies[body].entered,
            },
        }
    }

    /// The code of the operator that a call or a bare name at this node takes, as
    /// `Walk::operator_at`. Which type a variable stands for hangs on the calls around it, which a
    /// body here does not know.
    fn code_of_an_operator(&self, node: usize, defop: usize) -> Result<usize, &'static str> {
        let of = &self.walk.scoped.defops[defop];
        let Some((interface, number)) = of.method else {
            return Ok(of.node);
        };
        let of = self.walk.typed.fixed.get(&node).and_then(|of| of.first());
        let instances = &self.walk.scoped.interfaces[interface].instances;
        let methods = of.and_then(|of| instances.get(of));
        let method = methods.and_then(|methods| methods[number]);
        Ok(self.walk.scoped.defops[method.ok_or(NO_KERNEL)?].node)
    }

    /// The body of a function with these values of its parameters, and its number.
    fn body(&mut self, of: Callee, given: Vec<Held>) -> Result<usize, &'static str> {
        if self.bodies.len() >= MOST {
            return Err(STEPS);
        }
        let params = self.walk.params(of.base).into_iter();
        self.bodies.push(Body {
            code: of.base..self.walk.scoped.ends[of.base],
            around: of.around,
            entered: of.entered,
            held: params.zip(given).collect(),
            called: BTreeMap::new(),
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

    /// What a name gives, or for a field path that begins with it this field of a record outside.
    /// The field of a place is another step.
    fn read(&mut self, body: usize, used: usize, path: &'t str) -> Result<Held, &'static str> {
        let expression = self.walk.expression(used);
        let (instance, lane) = match self.owner(body, expression) {
            Around::Body(owner) => return Ok(self.given((owner, expression))),
            Around::Outside(instance, lane) => (instance, lane),
        };
        if let Some(&held) = self.names.get(&(instance, expression, lane, path)) {
            return Ok(held);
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
        self.names.insert((instance, expression, lane, path), held);
        Ok(held)
    }

    /// What this lane of a column outside the delegate gives.
    fn held_outside(&mut self, data: &Data, lane: usize) -> Result<Held, &'static str> {
        Ok(match (scalar(data, lane), data) {
            (Some(value), _) => self.outside(value)?,
            (None, Data::Function(functions)) => {
                What::Function(self.walk.outside(functions[lane])?).into()
            }
            _ => What::Other.into(),
        })
    }

    /// One more value from outside.
    fn outside(&mut self, value: Scalar) -> Result<Held, &'static str> {
        self.outside.push(value);
        self.push(Step::Outside(self.outside.len() - 1))
    }

    /// The number of the step whose value the node gives.
    fn step(&self, at: At) -> Result<usize, &'static str> {
        self.number(self.given(at))
    }

    fn number(&self, held: Held) -> Result<usize, &'static str> {
        match held.what {
            What::Value => Ok(held.step.expect("a value has a step")),
            // No kernel comes of this walk; it only finds out what else it needs.
            What::Unknown => Ok(0),
            What::Place | What::Function(_) | What::Other => Err(NO_KERNEL),
        }
    }

    fn push(&mut self, step: Step) -> Result<Held, &'static str> {
        if self.steps.len() >= MOST {
            return Err(STEPS);
        }
        self.steps.push(step);
        Ok(Held {
            what: What::Value,
            step: Some(self.steps.len() - 1),
        })
    }
}

/// The value of this lane, where a kernel computes with it.
fn scalar(data: &Data, lane: usize) -> Option<Scalar> {
    match data {
        Data::Int(values) => Some(Scalar::Int(values[lane])),
        Data::Float(values) => Some(Scalar::Float(values[lane])),
        Data::Bool(values) => Some(Scalar::Bool(values[lane])),
        // No kernel computes with other values yet.
        _ => None,
    }
}

/// What the CPU gives in some texels, step by step.
#[derive(Clone, Debug)]
pub struct Traced {
    /// For each step its value in each of these texels.
    pub values: Vec<Texels>,
    /// For each step whether each of these texels needs its value.
    pub needed: Vec<Vec<bool>>,
}

impl Kernel {
    /// Computes these texels of a raster of this size on the CPU, by their numbers along the rows and
    /// then the layers (RASTER-10): what a device has to give, and all that it computes on the way
    /// there.
    pub fn trace(&self, sides: &[u32], outside: Outside<'_>, texels: Range<usize>) -> Traced {
        let size = Extent::of(sides);
        let lanes = texels.len();
        let places = texels.clone().map(|texel| place(size, texel));
        let places: Vec<TexelPlace> = places.collect();
        let all = |value: Scalar| match value {
            Scalar::Int(x) => Data::Int(vec![x; lanes]),
            Scalar::Float(x) => Data::Float(vec![x; lanes]),
            Scalar::Bool(x) => Data::Bool(vec![x; lanes]),
        };
        let on = vec![true; lanes];
        let mut columns: Vec<Column> = Vec::new();
        for step in self.steps() {
            let column = match step {
                Step::Literal(value) => Column::new(all(*value), on.clone()),
                Step::Outside(k) => Column::new(all(outside.values[*k]), on.clone()),
                Step::Texel(k) => {
                    let texels = texels.clone();
                    let data = match outside.rasters[*k] {
                        Slice::Int(of) => Data::Int(of[texels].to_vec()),
                        Slice::Float(of) => Data::Float(of[texels].to_vec()),
                        Slice::Bool(of) => Data::Bool(of[texels].to_vec()),
                    };
                    Column::new(data, on.clone())
                }
                Step::Place(field, k) => {
                    Column::new(field_of_a_place(&places, *field, *k), on.clone())
                }
                Step::Call(op, args) => {
                    let args: Vec<&Column> = args.iter().map(|&k| &columns[k]).collect();
                    apply(*op, &args, on.clone())
                }
                Step::If(condition, then, otherwise) => {
                    let [then, otherwise] = [then, otherwise].map(|&k| Some(&columns[k]));
                    Column::select(holds(&columns[*condition]), then, otherwise, &on)
                }
                Step::With(value, _) => columns[*value].clone(),
            };
            columns.push(column);
        }
        let mut needed = vec![vec![false; lanes]; columns.len()];
        for (step, needs) in self.needs().iter().enumerate().rev() {
            if step + 1 == columns.len() {
                needed[step] = on.clone();
            }
            for need in needs {
                for lane in 0..lanes {
                    let under = |(k, holding): (usize, bool)| holds(&columns[k])[lane] == holding;
                    needed[step][lane] |= needed[need.by][lane] && need.under.is_none_or(under);
                }
            }
        }
        let values = columns.into_iter().map(|column| match column.data {
            Data::Int(values) => Texels::Int(values),
            Data::Float(values) => Texels::Float(values),
            Data::Bool(values) => Texels::Bool(values),
            _ => unreachable!("a step gives a number or a Bool"),
        });
        Traced {
            values: values.collect(),
            needed,
        }
    }
}

/// The values of a condition.
fn holds(condition: &Column) -> &[bool] {
    let Data::Bool(holds) = &condition.data else {
        unreachable!("the checker gives a condition the type Bool")
    };
    holds
}
