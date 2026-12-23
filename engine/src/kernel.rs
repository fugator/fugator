//! A kernel: what the delegate of a `generate` computes for one texel (RASTER-09), or an operator, a
//! `defop` or a `select` that is lifted (RASTER-30, RASTER-31, RASTER-35), as a flat list of steps.
//! The calls in it are written out, so a step knows nothing of names, bindings and instances, and
//! every texel goes through the same steps.
//!
//! What it takes from outside has one value in all texels (GPU-11, GPU-13), or is a raster of which
//! each texel reads the one at its own place, or one at a place that it computes. It is no part of the
//! kernel: a kernel that comes again in a later tick, with other values from outside, is the same one.

use crate::Texels;
use crate::op::Op;

pub use crate::compute::Traced;
pub use crate::reading::Edge;

/// One value that a kernel computes with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scalar {
    /// An `Int`.
    Int(i32),
    /// A `Float`.
    Float(f32),
    /// A `Bool`.
    Bool(bool),
}

/// A field of the place `p` of a texel (RASTER-10, RASTER-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// `p.px`: which texel it is, counted from 0.
    Px,
    /// `p.uv` and `p.uvw`: its middle, between 0 and 1.
    Uv,
    /// `p.size`: how many texels there are.
    Size,
}

impl Field {
    /// The field and the direction of a path on the place, after its name; without a direction it is
    /// the vector of all of them.
    pub(crate) fn of(path: &str) -> (Field, Option<usize>) {
        let (field, direction) = match path.split_once('.') {
            Some((field, direction)) => (field, Some(direction)),
            None => (path, None),
        };
        let field = match field {
            "px" => Field::Px,
            "size" => Field::Size,
            _ => Field::Uv,
        };
        let direction = direction.map(|direction| match direction {
            "x" => 0,
            "y" => 1,
            "z" => 2,
            _ => unreachable!("the checker gives a place its directions"),
        });
        (field, direction)
    }
}

/// What a step gives. A number of a step means one before it.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// A value written in the text.
    Literal(Scalar),
    /// A value from outside, by its number.
    Outside(usize),
    /// The texel at the same place in a raster from outside, by the number of that. The raster has the
    /// size of the one that is computed.
    Texel(usize),
    /// The side of a raster from outside in a direction, as a `Float`: how many texels there are.
    Side(usize, usize),
    /// A texel of a raster from outside.
    Read(Read),
    /// A field of the place, and its direction: 0 for `x`, 1 for `y`, 2 for `z`.
    Place(Field, usize),
    /// An operator over one step or two, `clamp` over three. A call with more arguments is several
    /// steps from the left (LIB-04).
    Call(Op, Vec<usize>),
    /// The `Int` that `hash` has so far, as the first step, with the value of the second one mixed
    /// in (RAND-05, RAND-06). Before the first value it is 0.
    Hash(usize, usize),
    /// What `hash-float` makes of the `Int` that `hash` gives (RAND-06).
    HashFloat(usize),
    /// An `if`: the second step where the first one holds, else the third. The one that is not
    /// taken has no effect on the run (IF-02).
    If(usize, usize, usize),
    /// The value of the first step. The others are arguments of a call that gave it: a call
    /// computes them although its body may not read them.
    With(usize, Vec<usize>),
}

/// Which texel of a raster from outside is read (RASTER-42). A filter over several of them is several
/// such steps, and others that mix what they give (RASTER-49).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// The number of the raster.
    pub raster: usize,
    /// The rule outside the raster.
    pub edge: Edge,
    /// In each direction of the raster the step of the index, an `Int` or a `Float` without a
    /// fraction, and whether the texel after it is meant.
    pub at: Vec<(usize, bool)>,
}

/// The steps of a kernel. The last one gives the texel.
#[derive(Clone, Debug, PartialEq)]
pub struct Kernel {
    pub(crate) steps: Vec<Step>,
}

/// Who needs the value of a step, and under which condition: a step, in the texels in which it is
/// needed itself and, where a condition stands here, the step of that number is as named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    /// The step that takes the value.
    pub by: usize,
    /// The condition of an `if`, and whether it has to hold or not to.
    pub under: Option<(usize, bool)>,
}

impl Kernel {
    /// The steps in the order in which they can be computed.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// For each step who needs it. The last one is needed in every texel, and one that nobody needs
    /// has an empty list.
    pub fn needs(&self) -> Vec<Vec<Need>> {
        let mut needs = vec![Vec::new(); self.steps.len()];
        for (by, step) in self.steps.iter().enumerate().rev() {
            if needs[by].is_empty() && by + 1 < self.steps.len() {
                continue;
            }
            let mut need = |of: usize, under| needs[of].push(Need { by, under });
            match step {
                Step::Literal(_)
                | Step::Outside(_)
                | Step::Texel(_)
                | Step::Side(..)
                | Step::Place(..) => {}
                Step::Read(read) => read.at.iter().for_each(|&(of, _)| need(of, None)),
                Step::Call(_, arguments) => arguments.iter().for_each(|&of| need(of, None)),
                Step::Hash(before, value) => {
                    [before, value].iter().for_each(|&&of| need(of, None));
                }
                Step::HashFloat(of) => need(*of, None),
                Step::If(condition, then, otherwise) => {
                    need(*condition, None);
                    need(*then, Some((*condition, true)));
                    need(*otherwise, Some((*condition, false)));
                }
                Step::With(value, arguments) => {
                    need(*value, None);
                    arguments.iter().for_each(|&of| need(of, None));
                }
            }
        }
        needs
    }
}

/// What a kernel takes from outside.
#[derive(Clone, Copy, Debug)]
pub struct Outside<'a> {
    /// The values that are the same in all texels.
    pub values: &'a [Scalar],
    /// The rasters.
    pub rasters: &'a [Raster<'a>],
}

/// A raster from outside.
#[derive(Clone, Copy, Debug)]
pub struct Raster<'a> {
    /// How many texels it has in each of its two or three directions.
    pub sides: &'a [u32],
    /// Its texels.
    pub texels: Slice<'a>,
}

/// The texels of a raster, those of the first row first (RASTER-10).
#[derive(Clone, Copy, Debug)]
pub enum Slice<'a> {
    /// Of an `Int` each.
    Int(&'a [i32]),
    /// Of a `Float` each.
    Float(&'a [f32]),
    /// Of a `Bool` each.
    Bool(&'a [bool]),
}

/// Why there are no texels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A number that some texel needs left the finite ones (box `non-finite` of `20-expressions`).
    NotFinite,
    /// The raster is larger than what computes it takes.
    TooLarge,
}

/// What computes rasters in the place of the CPU (ADR-0119). The part for the GPU is one; it has a
/// crate of its own, because it needs crates from outside (ADR-0117).
pub trait Device {
    /// The texels of a raster with these two or three sides, those of the first row first and in a
    /// volume those of the first layer (RASTER-10), each by the kernel with this from outside.
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Texels, Refusal>;
}
