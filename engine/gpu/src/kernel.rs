//! A kernel: the steps of one computation that every lane goes through. It says nothing about the
//! text of a program: the part for the CPU makes the steps of a delegate from one
//! ([`fugator::kernel`]), and here each texel of its raster is a lane.

use fugator::Op;
use fugator::kernel::{self, Loop, Need, Outside, Raster, Scalar, Slice};

use crate::lanes::{Kind, Lanes};
use crate::wgsl;

/// The steps of a computation, each with the type of its value. The last one is the result, or says which
/// steps are.
#[derive(Clone, Debug, Default)]
pub struct Kernel {
    pub(crate) steps: Vec<(What, Kind)>,
    /// The type of each input.
    pub(crate) inputs: Vec<Kind>,
    /// Whether it reads a raster at a place that it computes.
    pub(crate) reads: bool,
    /// Of the kernel of a raster, for each step who needs it, and its loops.
    pub(crate) raster: Option<(Vec<Vec<Need>>, Vec<Loop>)>,
}

/// A step of the kernel that gave it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step(usize);

#[derive(Clone, Debug)]
pub(crate) enum What {
    /// The value of an input in this lane.
    Input(usize),
    /// The bits of a texel of an input, which is a raster: WGSL for the word that holds them.
    Word(String),
    /// A value that is the same in every lane, by its number.
    Same(usize),
    /// WGSL over the steps before.
    Computed(String),
    /// WGSL over the steps before, for a `Float` that is rounded: it can leave the finite numbers.
    Rounded(String),
    /// Begins a loop with the first value of each state. This and the next two give no value.
    Loop(Vec<usize>),
    /// Ends the loop that begins at the first step where the second one does not hold.
    While(usize, usize),
    /// Ends a round of that loop, with the value of each state in the next one.
    Next(usize, Vec<usize>),
    /// The last step: the values of these are the results.
    Give(Vec<usize>),
}

impl Kernel {
    pub fn new() -> Kernel {
        Kernel::default()
    }

    /// The kernel of a raster: step by step the one the part for the CPU gives, with what comes from
    /// outside of these types. Its inputs are the rasters.
    pub(crate) fn of_a_raster(kernel: &kernel::Kernel, outside: Outside<'_>) -> Kernel {
        let mut of = Kernel::new();
        of.inputs = outside.rasters.iter().map(of_texels).collect();
        for step in kernel.steps() {
            match step {
                kernel::Step::Literal(value) => {
                    let (text, kind) = wgsl::literal(*value);
                    of.push(What::Computed(text), kind);
                }
                kernel::Step::Outside(k) => {
                    of.push(What::Same(*k), kind(outside.values[*k]));
                }
                kernel::Step::Texel(k) => {
                    of.push(What::Word(wgsl::texel_of_the_lane(*k)), of.inputs[*k]);
                }
                kernel::Step::Side(k, direction) => {
                    let side = format!("f32({})", wgsl::side(*k, *direction));
                    of.push(What::Computed(side), Kind::Float);
                }
                kernel::Step::Read(read) => {
                    of.reads = true;
                    let is_whole = |step: usize| of.steps[step].1 == Kind::Float;
                    let word = What::Word(wgsl::read(read, is_whole));
                    of.push(word, of.inputs[read.raster]);
                }
                kernel::Step::Place(field, direction) => {
                    let (what, kind) = wgsl::place(*field, *direction);
                    of.push(what, kind);
                }
                kernel::Step::Call(op, arguments) => {
                    let arguments: Vec<Step> = arguments.iter().map(|&k| Step(k)).collect();
                    of.call(*op, &arguments)
                        .expect("the checker passes the call");
                }
                kernel::Step::Hash(before, value) => {
                    let text = wgsl::hash(*before, *value, of.steps[*value].1);
                    of.push(What::Computed(text), Kind::Int);
                }
                kernel::Step::HashFloat(hash) => {
                    of.push(What::Computed(wgsl::hash_float(*hash)), Kind::Float);
                }
                kernel::Step::If(condition, then, otherwise) => {
                    let [condition, a, b] = [condition, then, otherwise].map(|&k| wgsl::name(k));
                    let text = format!("select({b}, {a}, {condition})");
                    of.push(What::Computed(text), of.steps[*then].1);
                }
                kernel::Step::With(value, _) => {
                    of.push(What::Computed(wgsl::name(*value)), of.steps[*value].1);
                }
                kernel::Step::Loop(first) => {
                    of.push(What::Loop(first.clone()), Kind::Bool);
                }
                kernel::Step::State(begin, state) | kernel::Step::After(begin, state) => {
                    let What::Loop(first) = &of.steps[*begin].0 else {
                        unreachable!("a loop begins there")
                    };
                    let kind = of.steps[first[*state]].1;
                    of.push(What::Computed(wgsl::state(*begin, *state)), kind);
                }
                kernel::Step::While(begin, condition) => {
                    of.push(What::While(*begin, *condition), Kind::Bool);
                }
                kernel::Step::Next(begin, values) => {
                    of.push(What::Next(*begin, values.clone()), Kind::Bool);
                }
                kernel::Step::Give(values) => {
                    of.push(What::Give(values.clone()), Kind::Bool);
                }
            }
        }
        of.raster = Some((kernel.needs(), kernel.loops()));
        of
    }

    /// One more input with values of this type.
    pub fn input(&mut self, kind: Kind) -> Step {
        self.inputs.push(kind);
        self.push(What::Input(self.inputs.len() - 1), kind)
    }

    /// The call of an operator over steps of this kernel; none where the operator does not take
    /// arguments of these types or this number.
    pub fn call(&mut self, op: Op, arguments: &[Step]) -> Option<Step> {
        let kinds: Vec<Kind> = arguments.iter().map(|&Step(k)| self.steps[k].1).collect();
        let names: Vec<String> = arguments.iter().map(|&Step(k)| wgsl::name(k)).collect();
        let (what, kind) = wgsl::operator(op, &kinds, &names)?;
        Some(self.push(what, kind))
    }

    /// The steps whose values are the results, each with its type; none for a kernel without a step.
    pub(crate) fn results(&self) -> Vec<(usize, Kind)> {
        let results = match self.steps.last() {
            Some((What::Give(steps), _)) => steps.clone(),
            Some(_) => vec![self.steps.len() - 1],
            None => Vec::new(),
        };
        results.iter().map(|&k| (k, self.steps[k].1)).collect()
    }

    fn push(&mut self, what: What, kind: Kind) -> Step {
        self.steps.push((what, kind));
        Step(self.steps.len() - 1)
    }
}

fn kind(value: Scalar) -> Kind {
    match value {
        Scalar::Int(_) => Kind::Int,
        Scalar::Float(_) => Kind::Float,
        Scalar::Bool(_) => Kind::Bool,
    }
}

fn of_texels(raster: &Raster<'_>) -> Kind {
    match raster.texels {
        Slice::Int(_) => Kind::Int,
        Slice::Float(_) => Kind::Float,
        Slice::Bool(_) => Kind::Bool,
    }
}

/// The 32 bits of a value, as those of a lane.
pub(crate) fn bits(value: Scalar) -> u32 {
    let one = match value {
        Scalar::Int(x) => Lanes::Int(vec![x]),
        Scalar::Float(x) => Lanes::Float(vec![x]),
        Scalar::Bool(x) => Lanes::Bool(vec![x]),
    };
    one.bits()[0]
}
