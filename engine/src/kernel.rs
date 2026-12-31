//! A kernel: what the delegate of a `generate` computes for one texel (RASTER-09), or an operator, a
//! `defop` or a `select` that is lifted (RASTER-30, RASTER-31, RASTER-35), as a flat list of steps.
//! The calls in it are written out, so a step knows nothing of names, bindings and instances, and
//! every texel goes through the same steps. Those of a loop stand between its [`Step::Loop`] and its
//! [`Step::Next`], and a texel goes through them once for each round that it makes.
//!
//! The body of a `for-each` over a pool on the GPU is one too (GPU-05). Its texels are the elements, and
//! for each of them it gives several values: those of which the value of the body is made, and what the
//! state of the element holds from then on.
//!
//! What it takes from outside has one value in all texels (GPU-11, GPU-13), or is a raster of which
//! each texel reads the one at its own place, or one at a place that it computes. It is no part of the
//! kernel: a kernel that comes again in a later tick, with other values from outside, is the same one.

use std::any::Any;
use std::cell::{RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::num::NonZero;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use std::thread::available_parallelism;
use std::time::Duration;

use crate::Texels;
use crate::drawing::Drawing;
use crate::library::Head;
use crate::op::Op;

pub use crate::came::Channel;
pub use crate::compute::Traced;
pub use crate::half::{narrowed, widened, widened_in};
pub use crate::reading::Edge;

/// One of the functions whose exact result the CPU rounds (NUM-20), as a device computes it: near to that
/// (AN-03). One that takes one number passes over the second.
pub type Near = fn(Head, f32, f32) -> f32;

/// One value that a kernel computes with. Two are the same where their bits are, so 0.0 is not -0.0.
#[derive(Clone, Copy, Debug)]
pub enum Scalar {
    /// An `Int`.
    Int(i32),
    /// A `Float`.
    Float(f32),
    /// A `Bool`.
    Bool(bool),
}

impl Scalar {
    pub fn kind(self) -> Kind {
        match self {
            Scalar::Int(_) => Kind::Int,
            Scalar::Float(_) => Kind::Float,
            Scalar::Bool(_) => Kind::Bool,
        }
    }

    /// Its bits, 1 or 0 for a `Bool`.
    pub fn bits(self) -> u32 {
        match self {
            Scalar::Int(x) => x.cast_unsigned(),
            Scalar::Float(x) => x.to_bits(),
            Scalar::Bool(x) => x.into(),
        }
    }
}

impl PartialEq for Scalar {
    fn eq(&self, other: &Scalar) -> bool {
        (self.kind(), self.bits()) == (other.kind(), other.bits())
    }
}

impl Eq for Scalar {}

impl Hash for Scalar {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.kind(), self.bits()).hash(state);
    }
}

/// A field of the place `p` of a texel (RASTER-10, RASTER-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    /// A value written in the text.
    Literal(Scalar),
    /// A value from outside, by its number.
    Outside(usize),
    /// The texel at the same place in a raster from outside, by the number of that. The raster has the
    /// size of the one that is computed.
    Texel(usize),
    /// The side of a raster from outside in a direction, as a `Float`: how many texels there are.
    Side(usize, usize, Option<Chosen>),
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
    /// `noise2` or `noise3` at the place whose components these steps give, with the seed of the last step
    /// (MATH-30).
    Noise(Vec<usize>, usize),
    /// Whether two values of one type are the same bit for bit, so that 0.0 and -0.0 are two.
    Same(usize, usize),
    /// The `Float` of the step rounded to binary16, as a raster holds a channel of a colour (RASTER-50); no
    /// finite number where it is beyond that.
    Half(usize),
    /// What this gives of numbers that are words of times.
    Words(Words, Vec<usize>),
    /// An `if`: the second step where the first one holds, else the third. The one that is not
    /// taken has no effect on the run (IF-02).
    If(usize, usize, usize),
    /// The value of the first step. The others are arguments of a call that gave it: a call
    /// computes them although its body may not read them.
    With(usize, Vec<usize>),
    /// Begins a loop with the first value of each of its states. The steps up to its
    /// [`Step::Next`] are a round, and of them only those there take a value; it gives none itself.
    Loop(Vec<usize>),
    /// The value of a state of the loop that begins at this step, by its number, in a round.
    State(usize, usize),
    /// Ends that loop where the second step does not hold. Each loop has one such step, and it gives
    /// no value.
    While(usize, usize),
    /// The end of a round of that loop, with the value of each state in the next one. It gives none
    /// itself.
    Next(usize, Vec<usize>),
    /// The value of a state of that loop, by its number, once it has ended.
    After(usize, usize),
    /// A `true` that is only a place in the kernel: a [`Note`] says which texels need it. It stands
    /// outside every loop, and what needs it names it beside its value ([`Step::With`]), or in place of
    /// one where it has none.
    Mark,
    /// What the kernel gives for a texel: the values of these steps, and its notes; and for all texels
    /// together it says of each of these marks whether one of them needs it. It is the last step, and
    /// gives no value itself.
    Give(Vec<usize>, Vec<Note>, Vec<usize>),
}

/// What a step computes with times, each in words of 32 bits, the lowest first: a `ShowTime` has four of them and a
/// `Duration` two (TIME-02). Only the kernel of a sample of sound has such steps, and that the CPU computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Words {
    /// 1 where the sum of two words and of a third one, which is 0 or 1, is more than a word holds, else 0.
    Carry,
    /// 1 where the first word is less than the second one and a third one, which is 0 or 1, else 0.
    Borrow,
    /// The same of the highest words of two times, as a `Bool`: these can be below zero.
    Below,
    /// What stands above the highest word of a time: -1 where that is below zero, else 0.
    Sign,
    /// Of so many seconds, an `Int` or a `Float`, the word of this number (TIME-09).
    OfSeconds(usize),
    /// The seconds of a time in four words (TIME-10).
    Seconds,
    /// The share of a period, in two words, that a time in four words has reached (TIME-12).
    Cycle,
    /// What the source of this number has at the time in four words, on the left side or, with a 1, on the right one
    /// (FILE-07).
    Sound(usize, usize),
}

/// What a kernel tells about a texel beside its values: first whether it needs this [`Step::Mark`], and
/// then the values of these steps, where it does; elsewhere a 0 or a `false` stands for each. A note
/// needs no step itself, so it stops nothing.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Note {
    pub mark: usize,
    pub gives: Vec<usize>,
}

/// The three steps of a loop that say where it begins, where it can end, and where a round does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loop {
    /// Its [`Step::Loop`].
    pub begin: usize,
    /// Its [`Step::While`].
    pub leave: usize,
    /// Its [`Step::Next`].
    pub next: usize,
}

impl Loop {
    /// Whether the step belongs to a round of it, or of a loop in it.
    pub fn holds(&self, step: usize) -> bool {
        self.begin < step && step < self.next
    }
}

impl Step {
    /// The steps whose values this one takes, each with the condition under which it does, as
    /// [`Need::under`].
    pub fn takes(&self) -> Vec<(usize, Option<(usize, bool)>)> {
        let all = |of: &[usize]| of.iter().map(|&of| (of, None)).collect();
        match self {
            Step::Literal(_)
            | Step::Outside(_)
            | Step::Texel(_)
            | Step::Place(..)
            | Step::State(..)
            | Step::After(..)
            | Step::Mark => Vec::new(),
            Step::Side(_, _, chosen) => chosen.iter().map(|of| (of.place, None)).collect(),
            Step::Read(read) => {
                let at = read.at.iter().map(|&(of, _)| of);
                let all = at.chain(read.chosen.map(|of| of.place));
                all.map(|of| (of, None)).collect()
            }
            Step::Call(_, of)
            | Step::Words(_, of)
            | Step::Loop(of)
            | Step::Next(_, of)
            | Step::Give(of, ..) => all(of),
            Step::Hash(a, b) | Step::Same(a, b) => all(&[*a, *b]),
            Step::Noise(at, seed) => all(&[&at[..], &[*seed]].concat()),
            Step::HashFloat(of) | Step::Half(of) | Step::While(_, of) => all(&[*of]),
            Step::If(condition, then, otherwise) => vec![
                (*condition, None),
                (*then, Some((*condition, true))),
                (*otherwise, Some((*condition, false))),
            ],
            Step::With(value, arguments) => all(&[&[*value], &arguments[..]].concat()),
        }
    }

    /// The rasters from outside that it needs: their texels or their sizes.
    pub(crate) fn reads(&self) -> Range<usize> {
        let (first, chosen) = match self {
            Step::Texel(raster) => (*raster, None),
            Step::Side(raster, _, chosen) => (*raster, *chosen),
            Step::Read(read) => (read.raster, read.chosen),
            _ => return 0..0,
        };
        first..first + chosen.map_or(1, |chosen| chosen.count)
    }

    /// Takes what comes from outside from places that are so many further behind.
    fn moves_outside(&mut self, values: usize, rasters: usize) {
        match self {
            Step::Outside(value) => *value += values,
            Step::Texel(raster) | Step::Side(raster, ..) => *raster += rasters,
            Step::Read(read) => read.raster += rasters,
            _ => {}
        }
    }

    /// Puts for the number of each step that this one names the one that stands here at it.
    pub(crate) fn renumber(&mut self, place: &[usize]) {
        let of = |step: &mut usize| *step = place[*step];
        match self {
            Step::Literal(_) | Step::Outside(_) | Step::Texel(_) | Step::Place(..) | Step::Mark => {
            }
            Step::Side(_, _, chosen) => chosen.iter_mut().for_each(|chosen| of(&mut chosen.place)),
            Step::Read(read) => {
                read.at.iter_mut().for_each(|(step, _)| of(step));
                read.chosen
                    .iter_mut()
                    .for_each(|chosen| of(&mut chosen.place));
            }
            Step::Call(_, steps) | Step::Words(_, steps) | Step::Loop(steps) => {
                steps.iter_mut().for_each(of);
            }
            Step::Give(steps, notes, asked) => {
                steps.iter_mut().for_each(of);
                asked.iter_mut().for_each(of);
                for note in notes {
                    of(&mut note.mark);
                    note.gives.iter_mut().for_each(of);
                }
            }
            Step::Hash(a, b) | Step::Same(a, b) | Step::While(a, b) => {
                [a, b].into_iter().for_each(of)
            }
            Step::HashFloat(step)
            | Step::Half(step)
            | Step::State(step, _)
            | Step::After(step, _) => of(step),
            Step::If(a, b, c) => [a, b, c].into_iter().for_each(of),
            Step::With(step, steps) | Step::Next(step, steps) | Step::Noise(steps, step) => {
                of(step);
                steps.iter_mut().for_each(of);
            }
        }
    }
}

/// Which texel of a raster from outside is read (RASTER-42). A filter over several of them is several
/// such steps, and others that mix what they give (RASTER-49).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Read {
    /// The number of the raster.
    pub raster: usize,
    /// Where it is one of several, that is the first of them.
    pub chosen: Option<Chosen>,
    /// The rule outside the raster.
    pub edge: Edge,
    /// In each direction of the raster the step of the index, an `Int` or a `Float` without a
    /// fraction, and whether the texel after it is meant.
    pub at: Vec<(usize, bool)>,
}

/// Which one of several rasters from outside is meant, whose numbers follow each other: their texels are of one type, and
/// each has its own size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chosen {
    /// The step of its place among them, an `Int` from 0 on.
    pub place: usize,
    /// How many there are.
    pub count: usize,
}

impl Chosen {
    /// How far behind the first one the raster of this place stands. A lane that does not need it can hold any number.
    pub(crate) fn behind(self, place: i32) -> usize {
        usize::try_from(place).map_or(0, |place| place.min(self.count - 1))
    }
}

/// The steps of a kernel. The last one is its [`Step::Give`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Kernel {
    pub(crate) steps: Vec<Step>,
    pub(crate) wholes: Vec<Range<usize>>,
    pub(crate) colors: Vec<[usize; 4]>,
    pub(crate) gives_colors: Vec<usize>,
    /// See [`Kernel::is_for_a_cell`].
    pub(crate) is_for_a_cell: bool,
    pub(crate) mark: Mark,
}

/// The number of a kernel ([`Kernel::mark`]), once someone has asked for it. Whoever copies a kernel may change it then, so the
/// copy gets another one. What a kernel computes does not hang on it.
#[derive(Default)]
pub(crate) struct Mark(OnceLock<u64>);

impl Clone for Mark {
    fn clone(&self) -> Mark {
        Mark::default()
    }
}

impl fmt::Debug for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a mark")
    }
}

impl PartialEq for Mark {
    fn eq(&self, _: &Mark) -> bool {
        true
    }
}

impl Eq for Mark {}

impl Hash for Mark {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

/// A kernel that gives another one some of its rasters, each of the size that this other one computes.
#[derive(Clone, Copy, Debug)]
pub struct Inner<'k> {
    pub kernel: &'k Kernel,
    /// How many values it takes from outside, and how many rasters.
    pub takes: [usize; 2],
    /// The numbers of these rasters, each with which of its values are the texels.
    pub gives: &'k [(usize, usize)],
}

/// Values that a kernel gives for a texel and that count as one, such as the channels of a colour, each with the number of a
/// raster from outside.
pub(crate) type Part = Vec<(usize, usize)>;

/// Who needs the value of a step, and under which condition: a step, in the texels in which it is
/// needed itself and, where a condition stands here, the step of that number is as named. In a loop
/// that holds for each round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    /// The step that takes the value.
    pub by: usize,
    /// The condition of an `if`, and whether it has to hold or not to.
    pub under: Option<(usize, bool)>,
}

impl Kernel {
    /// A number that no other kernel has. Who keeps something for a kernel finds it again so, and does not go over its steps: a
    /// kernel stays from tick to tick where it can. Two that are alike have different ones.
    pub fn mark(&self) -> u64 {
        static LAST: AtomicU64 = AtomicU64::new(0);
        *self.mark.0.get_or_init(|| LAST.fetch_add(1, Relaxed))
    }

    /// The steps in the order in which they can be computed.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The numbers of those rasters from outside that are the parts of one, such as the channels of a picture. Most of the
    /// time the same pass of a device has given all of them, and then they lie there side by side.
    pub fn wholes(&self) -> &[Range<usize>] {
        &self.wholes
    }

    /// The numbers of those rasters from outside that hold the reds, the greens, the blues and the opacities of colours, for
    /// each colour that a raster has. All of these are numbers of binary16 (RASTER-50), or no finite ones.
    pub fn colors(&self) -> &[[usize; 4]] {
        &self.colors
    }

    /// At which of the values that it gives for a texel the four channels of a colour begin that are such numbers.
    pub fn gives_colors(&self) -> &[usize] {
        &self.gives_colors
    }

    /// The steps whose values it gives for a texel, and its notes.
    pub fn gives(&self) -> (&[usize], &[Note]) {
        match self.steps.last() {
            Some(Step::Give(steps, notes, _)) => (steps, notes),
            _ => unreachable!("a kernel ends with what it gives"),
        }
    }

    /// The marks of which it says whether any texel needs them.
    pub fn asks(&self) -> &[usize] {
        match self.steps.last() {
            Some(Step::Give(.., asked)) => asked,
            _ => unreachable!("a kernel ends with what it gives"),
        }
    }

    /// The raster of which this step reads the texel at the place of the one that is computed, where that raster has the same
    /// size.
    fn reads_its_place(&self, step: &Step) -> Option<usize> {
        match step {
            Step::Texel(raster) => Some(*raster),
            Step::Read(read) if read.chosen.is_none() => {
                let is_its = |(direction, &(step, next)): (usize, &(usize, bool))| {
                    !next && self.steps[step] == Step::Place(Field::Px, direction)
                };
                let is_its = read.at.iter().enumerate().all(is_its);
                is_its.then_some(read.raster)
            }
            _ => None,
        }
    }

    /// The numbers of those rasters of which it reads only the texel at the place of the one that it computes, but no other one,
    /// where they have the same size.
    pub fn at_its_place(&self) -> Vec<usize> {
        let (mut there, mut elsewhere) = (BTreeSet::new(), BTreeSet::new());
        for step in &self.steps {
            match self.reads_its_place(step) {
                Some(raster) => {
                    there.insert(raster);
                }
                None if matches!(step, Step::Read(_)) => elsewhere.extend(step.reads()),
                None => {}
            }
        }
        there.difference(&elsewhere).copied().collect()
    }

    /// Whether a cell takes what it gives when the tick ends, so that somebody has it until the next one at least. Whoever computes
    /// it can do so at once: that cannot be left out.
    pub fn is_for_a_cell(&self) -> bool {
        self.is_for_a_cell
    }

    /// The same kernel, but it computes itself what these ones give it, of which it reads only the texel at the place of its own
    /// ([`Kernel::at_its_place`]). No step reads those rasters any more, but they keep their numbers. From outside it takes so many
    /// values and rasters as before, and behind them those of each of these, one after the other.
    ///
    /// None of these has notes, nor asks for a mark, nor is it one of a sample of sound.
    pub fn with_inner(&self, [values, rasters]: [usize; 2], inner: &[Inner<'_>]) -> Kernel {
        let mut whole = Kernel {
            steps: Vec::new(),
            wholes: self.wholes.clone(),
            colors: self.colors.clone(),
            gives_colors: self.gives_colors.clone(),
            is_for_a_cell: self.is_for_a_cell,
            mark: Mark::default(),
        };
        // Which step stands for the texel of a raster.
        let mut texels = BTreeMap::new();
        let (mut values, mut rasters) = (values, rasters);
        for of in inner {
            let first = whole.steps.len();
            let place: Vec<usize> = (first..first + of.kernel.steps.len()).collect();
            let (given, _) = of.kernel.gives();
            texels.extend(
                of.gives
                    .iter()
                    .map(|&(raster, k)| (raster, first + given[k])),
            );
            let steps = &of.kernel.steps[..of.kernel.steps.len() - 1];
            whole.steps.extend(steps.iter().map(|step| {
                let mut step = step.clone();
                step.renumber(&place);
                step.moves_outside(values, rasters);
                step
            }));
            let wholes = of.kernel.wholes.iter();
            whole
                .wholes
                .extend(wholes.map(|of| of.start + rasters..of.end + rasters));
            let colors = of.kernel.colors.iter();
            whole
                .colors
                .extend(colors.map(|of| of.map(|raster| raster + rasters)));
            values += of.takes[0];
            rasters += of.takes[1];
        }
        let mut place = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            if let Some(raster) = self.reads_its_place(step)
                && let Some(&step) = texels.get(&raster)
            {
                place.push(step);
                continue;
            }
            place.push(whole.steps.len());
            let mut step = step.clone();
            step.renumber(&place);
            whole.steps.push(step);
        }
        whole
    }

    /// The same kernel, but where a value of one of these parts is not finite, each of that part is the texel at the same place in the
    /// raster that is named beside it. These rasters come behind the others from outside, are numbers of `Float` and as large as the
    /// one that it computes, and in their format as what it gives is ([`Kernel::gives_colors`]). That holds only where the `Bool` of
    /// this number does, which comes behind the other values from outside; else nothing needs these rasters.
    pub(crate) fn or_else(&self, parts: &[Part], holds: usize) -> Kernel {
        let mut kernel = self.clone();
        kernel.is_for_a_cell = true;
        let Some(Step::Give(mut gives, notes, asked)) = kernel.steps.pop() else {
            unreachable!("a kernel ends with what it gives")
        };
        let mut push = |step| {
            kernel.steps.push(step);
            kernel.steps.len() - 1
        };
        let holds = push(Step::Outside(holds));
        let always = push(Step::Literal(Scalar::Bool(true)));
        for part in parts {
            // What is taken from itself leaves zero, and NaN where it is not finite (NUM-22), which stays in every sum.
            let left = part
                .iter()
                .map(|&(k, _)| Step::Call(Op::Subtract, vec![gives[k]; 2]));
            let left: Vec<usize> = left.map(&mut push).collect();
            let sum = left
                .into_iter()
                .reduce(|sum, x| push(Step::Call(Op::Add, vec![sum, x])));
            let Some(sum) = sum else { continue };
            let are_finite = push(Step::Call(Op::Equal, vec![sum, sum]));
            let stays = push(Step::If(holds, are_finite, always));
            for &(k, raster) in part {
                let there = push(Step::Texel(raster));
                gives[k] = push(Step::If(stays, gives[k], there));
            }
        }
        kernel.steps.push(Step::Give(gives, notes, asked));
        let mut rasters = parts.iter().flatten().map(|&(_, raster)| raster);
        if let Some(first) = rasters.next() {
            let last = rasters.next_back().unwrap_or(first);
            kernel.wholes.push(first..last + 1);
        }
        for part in parts {
            if let [(r, red), (_, green), (_, blue), (_, alpha)] = part[..]
                && kernel.gives_colors.contains(&r)
            {
                kernel.colors.push([red, green, blue, alpha]);
            }
        }
        kernel
    }

    /// How many values it gives for a texel, with all that its notes give.
    pub fn count(&self) -> usize {
        let (steps, notes) = self.gives();
        let notes = notes.iter().map(|note| 1 + note.gives.len());
        steps.len() + notes.sum::<usize>()
    }

    /// Its loops, in the order in which they end.
    pub fn loops(&self) -> Vec<Loop> {
        let mut leaves = BTreeMap::new();
        let mut loops = Vec::new();
        for (step, of) in self.steps.iter().enumerate() {
            match *of {
                Step::While(begin, _) => {
                    leaves.insert(begin, step);
                }
                Step::Next(begin, _) => loops.push(Loop {
                    begin,
                    leave: leaves[&begin],
                    next: step,
                }),
                _ => {}
            }
        }
        loops
    }

    /// The steps before this loop of which the largest says how many rounds it makes: it goes on as long as its first state,
    /// which is always the number of the round, is less than one of them. None where anything else can end it.
    pub(crate) fn rounds(&self, of: &Loop) -> Option<Vec<usize>> {
        let Step::While(_, condition) = self.steps[of.leave] else {
            unreachable!("it ends there")
        };
        let is_the_round =
            |step: usize| matches!(self.steps[step], Step::State(begin, 0) if begin == of.begin);
        let (mut todo, mut out) = (vec![condition], Vec::new());
        while let Some(step) = todo.pop() {
            match &self.steps[step] {
                Step::Call(Op::Library(Head::Or), either) => todo.extend(either),
                Step::Call(Op::Less, both) if is_the_round(both[0]) && both[1] < of.begin => {
                    out.push(both[1]);
                }
                _ => return None,
            }
        }
        Some(out)
    }

    /// For each step who needs it. The last one is needed in every texel, and one that nobody needs
    /// has an empty list. Who needs a value of a loop needs its [`Step::Next`], and that needs all
    /// that a round computes for the next one.
    pub fn needs(&self) -> Vec<Vec<Need>> {
        self.needs_with(&[])
    }

    /// The same where every texel also needs what the notes give.
    pub(crate) fn needs_with_the_notes(&self) -> Vec<Vec<Need>> {
        let (_, notes) = self.gives();
        let notes = notes.iter();
        let noted: Vec<usize> = notes.flat_map(|note| note.gives.iter().copied()).collect();
        self.needs_with(&noted)
    }

    /// The steps that anything asks for: what a texel can need, and what the notes give.
    pub fn used(&self) -> Vec<bool> {
        let needs = self.needs_with_the_notes();
        let mut used: Vec<bool> = needs.iter().map(|needs| !needs.is_empty()).collect();
        used[self.steps.len() - 1] = true;
        used
    }

    /// The steps that every texel needs, whatever it computes, with these values from outside.
    pub(crate) fn always_needed(&self, outside: &[Scalar]) -> Vec<bool> {
        let last = self.steps.len() - 1;
        let mut always = vec![false; self.steps.len()];
        always[last] = true;
        // A loop can make no round. Of such a one a texel needs no more than that it was there.
        let mut in_a_round = vec![false; self.steps.len()];
        let mut may_end = vec![false; self.steps.len()];
        let at_first = self.at_first(outside);
        for of in self.loops() {
            let Step::While(_, condition) = self.steps[of.leave] else {
                unreachable!("there a loop is left")
            };
            if at_first[condition] != Some(Scalar::Bool(true)) {
                in_a_round[of.begin + 1..of.next].fill(true);
                may_end[of.begin] = true;
            }
        }
        for (step, needs) in self.needs().iter().enumerate().take(last).rev() {
            let by_all = |need: &Need| {
                let by_a_round = match self.steps[need.by] {
                    Step::Next(begin, _) => begin != step && may_end[begin],
                    _ => false,
                };
                need.under.is_none() && always[need.by] && !by_a_round
            };
            always[step] = !in_a_round[step] && needs.iter().any(by_all);
        }
        always
    }

    /// What each step gives in the first round of the loops around it, where that is known: enough of it to
    /// know that a loop over a list with elements makes a round.
    fn at_first(&self, outside: &[Scalar]) -> Vec<Option<Scalar>> {
        let mut known: Vec<Option<Scalar>> = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            let of = |step: &usize| known[*step];
            let value = match step {
                Step::Literal(value) => Some(*value),
                Step::Outside(k) => Some(outside[*k]),
                Step::State(begin, state) => match &self.steps[*begin] {
                    Step::Loop(first) => of(&first[*state]),
                    _ => unreachable!("a state is one of a loop"),
                },
                Step::Call(Op::Less, args) => match (of(&args[0]), of(&args[1])) {
                    (Some(Scalar::Int(a)), Some(Scalar::Int(b))) => Some(Scalar::Bool(a < b)),
                    (Some(Scalar::Float(a)), Some(Scalar::Float(b))) => Some(Scalar::Bool(a < b)),
                    _ => None,
                },
                Step::Call(Op::Not, args) => match of(&args[0]) {
                    Some(Scalar::Bool(holds)) => Some(Scalar::Bool(!holds)),
                    _ => None,
                },
                Step::If(condition, then, otherwise) => match of(condition) {
                    Some(Scalar::Bool(true)) => of(then),
                    Some(_) => of(otherwise),
                    None => None,
                },
                // What stands for a value that is not there yet says nothing of it.
                _ => None,
            };
            known.push(value);
        }
        known
    }

    /// Lets it say of one more mark whether any texel needs it.
    pub(crate) fn ask(&mut self, mark: usize) {
        match self.steps.last_mut() {
            Some(Step::Give(.., asked)) => asked.push(mark),
            _ => unreachable!("a kernel ends with what it gives"),
        }
    }

    /// The same where the last step needs these as well.
    fn needs_with(&self, more: &[usize]) -> Vec<Vec<Need>> {
        let mut needs = vec![Vec::new(); self.steps.len()];
        let last = Need {
            by: self.steps.len() - 1,
            under: None,
        };
        more.iter().for_each(|&step| needs[step].push(last));
        let loops = self.loops();
        let loops: BTreeMap<usize, Loop> = loops.into_iter().map(|of| (of.begin, of)).collect();
        for (by, step) in self.steps.iter().enumerate().rev() {
            if needs[by].is_empty() && by + 1 < self.steps.len() {
                continue;
            }
            let mut need = |of: usize, under| needs[of].push(Need { by, under });
            match step {
                Step::After(begin, _) => need(loops[begin].next, None),
                Step::Next(begin, _) => {
                    need(*begin, None);
                    need(loops[begin].leave, None);
                }
                _ => {}
            }
            for (of, under) in step.takes() {
                need(of, under);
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

/// The type of a texel, as a kernel reads and gives one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Int,
    Float,
    Bool,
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
    /// Those that a device has computed and kept ([`Device::keep`]), or a [`Channel`] of a picture that came from
    /// outside.
    There(&'a Arc<dyn There>),
}

impl Slice<'_> {
    pub fn kind(&self) -> Kind {
        match self {
            Slice::Int(_) => Kind::Int,
            Slice::Float(_) => Kind::Float,
            Slice::Bool(_) => Kind::Bool,
            Slice::There(there) => there.kind(),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Slice::Int(texels) => texels.len(),
            Slice::Float(texels) => texels.len(),
            Slice::Bool(texels) => texels.len(),
            Slice::There(there) => there.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Texels that lie where a device computed them, or as they came from outside ([`Channel`]), as long as someone has this.
/// Whoever reads them later has them by this alone, so that no others can be taken for them.
pub trait There: fmt::Debug + Send + Sync {
    fn kind(&self) -> Kind;

    /// How many they are.
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Brings them to the CPU, or says why the device is gone.
    fn read(&self) -> Result<Texels, String>;

    /// The same for all of these, of which it is one. A device can bring them in one go.
    fn read_all(&self, all: &[&Arc<dyn There>]) -> Result<Vec<Texels>, String> {
        all.iter().map(|of| of.read()).collect()
    }

    /// Which numbers among them are not finite. The CPU waits for that where the device has not computed them yet. Texels that
    /// are gone it takes for [`Beyond::Never`], so that whoever asks looks at them and hears that.
    fn beyond(&self) -> Beyond;

    /// Whether it is known by now that every number among them is finite. Nobody waits for that.
    fn are_known_as_finite(&self) -> bool {
        false
    }

    /// These parts, of which these texels are the numbers of one, with others in the place of those that go; or why the
    /// device is gone. None where the CPU has to do it, for which it reads them.
    fn settled(&self, _: Parts<'_>) -> Option<Result<Vec<Arc<dyn There>>, String>> {
        None
    }

    /// What the device made, by which it knows them, or the [`Channel`].
    fn as_any(&self) -> &dyn Any;
}

/// Which of the numbers of texels on a device are not finite, at least as many as this says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Beyond {
    Nothing,
    /// One of them.
    Some,
    /// And one was never finite in a cell: it is [`NEVER`].
    Never,
}

impl Beyond {
    pub fn of(texels: &Texels) -> Beyond {
        match texels {
            Texels::Float(all) if all.iter().any(|x| x.to_bits() == NEVER) => Beyond::Never,
            Texels::Float(all) if all.iter().any(|x| !x.is_finite()) => Beyond::Some,
            Texels::Vector(components) => {
                let components = components.iter().map(Beyond::of);
                components.max().unwrap_or(Beyond::Nothing)
            }
            _ => Beyond::Nothing,
        }
    }
}

/// The bits of a number in a cell that was never finite there: a NaN that no computation gives, and that binary16 has too.
pub const NEVER: u32 = 0x7FED_4000;

/// So many texels that were on a device and went with it before they were computed.
#[derive(Debug)]
pub(crate) struct Gone(usize);

impl Gone {
    pub(crate) fn of(len: usize) -> Gone {
        Gone(len)
    }
}

impl There for Gone {
    fn kind(&self) -> Kind {
        Kind::Float
    }

    fn len(&self) -> usize {
        self.0
    }

    fn read(&self) -> Result<Texels, String> {
        Err("they went with their device".to_string())
    }

    fn beyond(&self) -> Beyond {
        Beyond::Nothing
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Parts of texels, for each texel one: a number, or the numbers of a vector or a colour, which a cell takes or not as a
/// whole (FINITE-06).
#[derive(Clone, Copy, Debug)]
pub struct Parts<'a> {
    /// For each number of a part the texels of all of them, of `Float`.
    pub of: &'a [Slice<'a>],
    pub goes: Goes,
    /// What takes the place of a part that goes: what these have there, where they are.
    pub others: Option<&'a [Slice<'a>]>,
    /// Else each of its numbers is this one.
    pub instead: f32,
    /// Whether they are the reds, the greens, the blues and the opacities of colours, whose numbers are those of binary16
    /// (RASTER-50).
    pub are_colors: bool,
}

/// Which parts go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// Those with a number that is not finite.
    NotFinite,
    /// Those with one that was never finite in a cell, [`NEVER`].
    Never,
}

/// What a device computes for a raster.
#[derive(Clone, Debug, PartialEq)]
pub struct Given {
    /// The texels, those of the first row first and in a volume those of the first layer (RASTER-10).
    /// For each value that the kernel gives ([`Kernel::gives`]) they are a raster of their own, in that
    /// order: after those of its values for each note one of `Bool` and those of its steps.
    pub texels: Vec<Texels>,
    /// For each mark that the kernel asks for ([`Kernel::asks`]) whether any texel needs it.
    pub needed: Vec<bool>,
}

/// The same where the texels may stay on the device.
#[derive(Clone, Debug)]
pub struct Kept {
    /// As [`Given::texels`].
    pub texels: Vec<Computed>,
    /// As [`Given::needed`].
    pub needed: Vec<bool>,
}

impl From<Given> for Kept {
    fn from(Given { texels, needed }: Given) -> Kept {
        let texels = texels.into_iter().map(Computed::Here);
        Kept {
            texels: texels.collect(),
            needed,
        }
    }
}

/// Where texels are that a device has computed.
#[derive(Clone, Debug)]
pub enum Computed {
    /// On the CPU.
    Here(Texels),
    /// Where they were computed.
    There(Arc<dyn There>),
}

/// Why there are no texels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A number of a drawing is not finite, or so small that a device may take it for 0: then the CPU draws.
    NotFinite,
    /// The raster is larger than what computes it takes.
    TooLarge,
    /// The device still gets ready for this drawing, which can take seconds, and until then the CPU draws it. Only where
    /// that takes it no long time ([`crate::drawing::Drawing::is_light`]).
    NotYet,
    /// The device is gone, for this reason, as after a crash of its driver. It computes nothing more.
    Lost(String),
}

/// What computes rasters in the place of the CPU (ADR-0119). The part for the GPU is one; it has a
/// crate of its own, because it needs crates from outside (ADR-0117).
///
/// NaN and infinity are numbers for it like others (NUM-22), and where it gives the bits of a NaN, they are those of
/// `f32::NAN` (NUM-24).
///
/// It goes with the ticks of `main`, which compute on another thread where they take long and a program plays.
pub trait Device: Send {
    /// The texels of a raster with these two or three sides, each by the kernel with this from outside.
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal>;

    /// The same for texels that the CPU may never read. The device can keep them, and then a kernel can
    /// read them there ([`Slice::There`]); one that keeps nothing gives them at once.
    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.texels(kernel, sides, outside).map(Kept::from)
    }

    /// Draws shapes onto a raster of colours (ADR-0184) and gives it as a raster of `Float` for each part of them, which
    /// may stay on the device. Each number of them is finite: where one would not be it refuses ([`Refusal::NotFinite`]). Where it
    /// refuses and is not gone, the CPU draws, as it does for a device that does not draw.
    fn draw(&mut self, _: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        Err(Refusal::TooLarge)
    }

    /// Whether it has drawn lately and could go on without saying of each drawing at once whether the CPU has to do it: whoever
    /// computes ticks then keeps the state with which one begins.
    fn draws(&self) -> bool {
        false
    }

    /// A tick begins. Where it can begin again, the device may take for granted that it can draw what it is given, and say only
    /// later that it could not ([`Device::was_wrong`]); else it says so at once.
    fn begins_a_tick(&mut self, _can_begin_again: bool) {}

    /// Whether something that it has drawn in this tick has to be drawn by the CPU. What the tick gave does not count then: it has to
    /// begin again, and it says so once. Until then the device goes on as if the picture were right, and fails no read for it:
    /// zeros would stand for what was to be read, also in the state with which the tick begins again.
    fn was_wrong(&mut self) -> bool {
        false
    }

    /// The passes from now on count for this number, until the next call of this: [`Device::timed`] says how long they took.
    fn times(&mut self, _: Option<u64>) {}

    /// Of which numbers it is known by now, and was not before, how long the device computed for them. It does not wait for
    /// that.
    fn timed(&mut self) -> Vec<Timed> {
        Vec::new()
    }

    /// Whether it can say that at all.
    fn tells_time(&self) -> bool {
        false
    }

    /// What it has done so far.
    fn meter(&self) -> Meter {
        Meter::default()
    }

    /// Whether it reads the pictures of files and cameras as they came, each channel as a [`Channel`]. One that does not
    /// gets a `Float` for each texel.
    fn takes_channels(&self) -> bool {
        false
    }

    /// The tick has ended. A device may do its work only when something of it is asked for: now it does the rest, or says why
    /// it is gone.
    fn end_a_tick(&mut self) -> Result<(), String> {
        Ok(())
    }
}

/// How long a device computed for a number that it was given ([`Device::times`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timed {
    pub number: u64,
    pub took: Duration,
    /// Whether that is its part of work that several numbers share, and so an estimate.
    pub is_a_part: bool,
}

/// How long the CPU has waited for a device since its beginning, and how many bytes went there and came back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Meter {
    pub waited: Duration,
    pub up: u64,
    pub down: u64,
}

impl Meter {
    /// What has come since this one.
    pub(crate) fn since(&self, before: &Meter) -> Meter {
        Meter {
            waited: self.waited.saturating_sub(before.waited),
            up: self.up.saturating_sub(before.up),
            down: self.down.saturating_sub(before.down),
        }
    }
}

/// Which rasters the CPU computes as kernels, too, many texels at once, in place of going through the
/// program for them, and whether it computes again what has not changed. Both ways give the same bits. Only a
/// tick that reaches a limit of the engine may get further with them, as it costs fewer steps; and one that
/// stops for more than one reason may tell another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blocks {
    /// How many texels such a raster has at least: for fewer the kernel is not worth its making.
    pub from: usize,
    /// How many threads compute it at most.
    pub threads: usize,
    /// How many texels it has at least for each part of the program that the making of its kernel looks at:
    /// that goes through all of a delegate, also what no texel needs.
    pub for_a_part: usize,
    /// How many rounds a `fold` or an `iterate` outside a raster makes at least, for each lane in which it is
    /// computed: then its value is that of a kernel, too.
    pub rounds: usize,
    /// Whether an expression that is not small stands as long as nothing changes that it reads, in place of being
    /// computed in every tick (INCR-06). On a device it always does.
    pub stands: bool,
    /// Whether the ticks of an island in the clock of samples are computed as a kernel, many one after the other.
    pub samples: bool,
    /// Whether a tick of `main` and of any other island computes the numbers in it ahead, all of them as one list of steps.
    /// Beside a device it always does.
    pub ahead: bool,
    /// From how long a tick of an island on it is worth a thread of its own beside another one that begins at the same
    /// time (ISLAND-04).
    pub beside: Duration,
    /// From how long a tick of an island on it goes on while the others compute what comes behind it, where a program plays:
    /// then the show does not wait for it, and a recording says how long it took (LAG-29, LAG-34). One of `main` does so from
    /// four times as long: that is about a tick of `show`, and nobody is late for a picture that takes less.
    pub apart: Duration,
}

impl Blocks {
    /// None of them.
    pub const NONE: Blocks = Blocks {
        from: usize::MAX,
        threads: 1,
        for_a_part: 0,
        rounds: usize::MAX,
        stands: false,
        samples: false,
        ahead: false,
        beside: Duration::MAX,
        apart: Duration::MAX,
    };
}

/// As many threads as the computer has processors for.
impl Default for Blocks {
    fn default() -> Self {
        static THREADS: OnceLock<usize> = OnceLock::new();
        let threads = || available_parallelism().map_or(1, NonZero::get);
        Blocks {
            from: 256,
            threads: *THREADS.get_or_init(threads),
            for_a_part: 1,
            rounds: 16,
            stands: true,
            samples: true,
            ahead: true,
            beside: Duration::from_micros(200),
            apart: Duration::from_millis(2),
        }
    }
}

/// What computes the texels of rasters.
pub(crate) enum By<'d> {
    /// The CPU, some of them in blocks.
    Cpu(Blocks),
    /// A device, and what a program has on the GPU beside them. Who makes a kernel for it may have it compute another one
    /// before.
    Device(RefCell<&'d mut (dyn Device + 'static)>),
}

impl<'d> By<'d> {
    /// This device, or the CPU where there is none.
    pub(crate) fn of(device: Option<&'d mut (dyn Device + 'static)>) -> Self {
        match device {
            Some(device) => By::Device(RefCell::new(device)),
            None => By::Cpu(Blocks::default()),
        }
    }

    /// The same, for a while.
    pub(crate) fn again(&mut self) -> By<'_> {
        match self {
            By::Cpu(blocks) => By::Cpu(*blocks),
            By::Device(device) => By::Device(RefCell::new(&mut **device.get_mut())),
        }
    }

    /// The same for whoever has it for a shorter time, such as the threads of a scope.
    pub(crate) fn shorter<'s>(self) -> By<'s>
    where
        'd: 's,
    {
        match self {
            By::Cpu(blocks) => By::Cpu(blocks),
            By::Device(device) => By::Device(RefCell::new(device.into_inner())),
        }
    }

    /// What a device has said of the time that it needed ([`Device::timed`]).
    pub(crate) fn timed(&mut self) -> Vec<Timed> {
        match self {
            By::Cpu(_) => Vec::new(),
            By::Device(device) => device.get_mut().timed(),
        }
    }

    /// Whether there is a device that says so.
    pub(crate) fn tells_time(&self) -> bool {
        match self {
            By::Cpu(_) => false,
            By::Device(device) => device.borrow().tells_time(),
        }
    }

    pub(crate) fn meter(&self) -> Meter {
        match self {
            By::Cpu(_) => Meter::default(),
            By::Device(device) => device.borrow().meter(),
        }
    }

    pub(crate) fn is_a_device(&self) -> bool {
        matches!(self, By::Device(_))
    }

    /// The device for whoever knows that there is one.
    pub(crate) fn device(&self) -> RefMut<'_, &'d mut (dyn Device + 'static)> {
        match self {
            By::Device(device) => device.borrow_mut(),
            By::Cpu(_) => unreachable!("a device computes it"),
        }
    }

    /// Whether there is a device that has drawn lately ([`Device::draws`]).
    pub(crate) fn draws(&self) -> bool {
        match self {
            By::Cpu(_) => false,
            By::Device(device) => device.borrow().draws(),
        }
    }

    /// Whether the pictures of files and cameras stay as they came ([`Device::takes_channels`]).
    pub(crate) fn takes_channels(&self) -> bool {
        match self {
            By::Cpu(_) => false,
            By::Device(device) => device.borrow().takes_channels(),
        }
    }

    /// How the CPU computes what does not go to the device.
    pub(crate) fn on_the_cpu(&self) -> Blocks {
        match self {
            By::Cpu(blocks) => *blocks,
            By::Device(_) => Blocks::default(),
        }
    }
}
