//! A kernel: the steps of one computation that every lane goes through. It says nothing about the
//! text of a program: the part for the CPU makes the steps of a delegate from one
//! ([`fugator::kernel`]), and here each texel of its raster is a lane.

use fugator::Op;
use fugator::drawing::Fragment;
use fugator::kernel::{self, Loop, Need, Note, Outside, Scalar};

use crate::lanes::{Kind, Lanes};
use crate::own::Own;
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
    /// What only the kernel of a raster has.
    pub(crate) raster: Option<OfARaster>,
}

/// What the kernel of a raster says of its steps.
#[derive(Clone, Debug)]
pub(crate) struct OfARaster {
    /// For each step who needs it.
    pub(crate) needs: Vec<Vec<Need>>,
    /// For each step whether anything asks for it, a note among them.
    pub(crate) used: Vec<bool>,
    pub(crate) loops: Vec<Loop>,
    /// Where among its results the four channels of a colour begin.
    colors: Vec<usize>,
}

/// A word that the shader writes for a lane.
pub(crate) enum Word {
    One(Gives, Kind),
    /// Two channels of a colour, by the steps that give them, or give them before they are rounded to binary16.
    Two([usize; 2]),
}

/// What a lane gives for each result.
pub(crate) enum Gives {
    /// The value of a step.
    Of(usize),
    /// Whether it needs this mark.
    Needs(usize),
    /// The value of the second step where it needs the mark, else 0.
    Where(usize, usize),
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
    /// That step rounded to binary16.
    Half(usize),
    /// The value of that step.
    With(usize),
    /// Begins a loop with the first value of each state. This and the next two give no value.
    Loop(Vec<usize>),
    /// Ends the loop that begins at the first step where the second one does not hold.
    While(usize, usize),
    /// Ends a round of that loop, with the value of each state in the next one.
    Next(usize, Vec<usize>),
    /// A `true` that is only a place, of which a note says which lanes need it.
    Mark,
    /// The last step: the values of these are the results, and what the notes give.
    Give(Vec<usize>, Vec<Note>, Vec<usize>),
}

impl Kernel {
    pub fn new() -> Kernel {
        Kernel::default()
    }

    /// The kernel of a raster: step by step the one the part for the CPU gives, with what comes from
    /// outside of these types. Its inputs are the rasters.
    pub(crate) fn of_a_raster(kernel: &kernel::Kernel, outside: Outside<'_>, own: &Own) -> Kernel {
        let texel = |raster| What::Word(wgsl::texel_of_the_lane(raster, own));
        Kernel::with_texels(kernel, outside, own, &texel)
    }

    /// The kernel of `:fragment` in the shader that draws.
    pub(crate) fn of_a_fragment(fragment: &Fragment<'_>, own: &Own) -> Kernel {
        let texel = |raster: usize| {
            let takes = fragment.takes[raster].expect("a step reads it");
            wgsl::taken(raster, takes)
        };
        Kernel::with_texels(fragment.kernel, fragment.outside, own, &texel)
    }

    /// The same, where this stands for the texel of a raster in a lane.
    fn with_texels(
        kernel: &kernel::Kernel,
        outside: Outside<'_>,
        own: &Own,
        texel: &dyn Fn(usize) -> What,
    ) -> Kernel {
        let mut of = Kernel::new();
        of.inputs = (outside.rasters.iter())
            .map(|raster| raster.texels.kind())
            .collect();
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
                    of.push(texel(*k), of.inputs[*k]);
                }
                kernel::Step::Side(k, direction, chosen) => {
                    let side = format!("f32({})", wgsl::side(*k, *chosen, *direction));
                    of.push(What::Computed(side), Kind::Float);
                }
                kernel::Step::Read(read) => {
                    of.reads = true;
                    let is_whole = |step: usize| of.steps[step].1 == Kind::Float;
                    let word = What::Word(wgsl::read(read, own, is_whole));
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
                kernel::Step::Noise(at, seed) => {
                    of.push(What::Computed(wgsl::noise(at, *seed)), Kind::Float);
                }
                kernel::Step::Same(a, b) => {
                    of.push(
                        What::Computed(wgsl::same(*a, *b, of.steps[*a].1)),
                        Kind::Bool,
                    );
                }
                kernel::Step::Half(value) => {
                    of.push(What::Half(*value), Kind::Float);
                }
                kernel::Step::If(condition, then, otherwise) => {
                    let [condition, a, b] = [condition, then, otherwise].map(|&k| wgsl::name(k));
                    let text = format!("select({b}, {a}, {condition})");
                    of.push(What::Computed(text), of.steps[*then].1);
                }
                kernel::Step::With(value, _) => {
                    of.push(What::With(*value), of.steps[*value].1);
                }
                // Only the kernel of a sample of sound has one, and no device computes that.
                kernel::Step::Words(..) => unreachable!("only a sample has a time in words"),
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
                kernel::Step::Mark => {
                    of.push(What::Mark, Kind::Bool);
                }
                kernel::Step::Give(values, notes, asked) => {
                    let give = What::Give(values.clone(), notes.clone(), asked.clone());
                    of.push(give, Kind::Bool);
                }
            }
        }
        of.raster = Some(OfARaster {
            needs: kernel.needs(),
            used: kernel.used(),
            loops: kernel.loops(),
            colors: kernel.gives_colors().to_vec(),
        });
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

    /// The results, each with its type; none for a kernel without a step.
    pub(crate) fn results(&self) -> Vec<(Gives, Kind)> {
        let results = match self.steps.last() {
            Some((What::Give(steps, notes, _), _)) => {
                let steps = steps.iter().map(|&k| Gives::Of(k));
                let notes = notes.iter().flat_map(|note| {
                    let given = note.gives.iter().map(|&k| Gives::Where(note.mark, k));
                    [Gives::Needs(note.mark)].into_iter().chain(given)
                });
                steps.chain(notes).collect()
            }
            Some(_) => vec![Gives::Of(self.steps.len() - 1)],
            None => Vec::new(),
        };
        let kind = |of: &Gives| match *of {
            Gives::Of(k) | Gives::Needs(k) | Gives::Where(_, k) => self.steps[k].1,
        };
        let results = results.into_iter();
        results
            .map(|of| (kind(&of), of))
            .map(|(kind, of)| (of, kind))
            .collect()
    }

    /// The same, a word for each or for two of them.
    pub(crate) fn words(&self) -> Vec<Word> {
        let colors = self.raster.as_ref().map_or(&[][..], |of| &of.colors);
        let mut words = Vec::new();
        let mut results = self.results().into_iter().enumerate();
        while let Some((at, (result, kind))) = results.next() {
            match result {
                Gives::Of(k) if colors.contains(&at) => {
                    let mut channel = || match results.next() {
                        Some((_, (Gives::Of(k), _))) => self.unrounded(k),
                        _ => unreachable!("a colour has four channels"),
                    };
                    words.push(Word::Two([self.unrounded(k), channel()]));
                    words.push(Word::Two([channel(), channel()]));
                }
                _ => words.push(Word::One(result, kind)),
            }
        }
        words
    }

    /// The step of which this one is the number of binary16.
    fn unrounded(&self, step: usize) -> usize {
        match self.steps[step].0 {
            What::Half(of) => of,
            What::With(of) => self.unrounded(of),
            _ => step,
        }
    }

    /// The marks of which it says whether any lane needs them.
    pub(crate) fn asks(&self) -> &[usize] {
        match self.steps.last() {
            Some((What::Give(.., asked), _)) => asked,
            _ => &[],
        }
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

/// The 32 bits of a value, as those of a lane.
pub(crate) fn bits(value: Scalar) -> u32 {
    let one = match value {
        Scalar::Int(x) => Lanes::Int(vec![x]),
        Scalar::Float(x) => Lanes::Float(vec![x]),
        Scalar::Bool(x) => Lanes::Bool(vec![x]),
    };
    one.bits()[0]
}
