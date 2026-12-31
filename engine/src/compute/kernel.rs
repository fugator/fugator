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
//! which one that is. So whatever stops the engine there, such as more elements than it counts, stops
//! the program, although the CPU alone would not have computed it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use super::cells::Key;
use super::clips::Holds;
use super::costs::{Origin, Origins};
use super::held::{Held, InPlace, What, number_of};
use super::instances::{TOP, Types};
use super::kept::{Asked, From, Given, Giver, Question, Recorded, Seen};
use super::lifted::Texel;
use super::literal::literal;
use super::loops::{Fact, Making, OverNothing};
use super::mixing::Way;
use super::outside::{Image, Shape, Type, numbers_of};
use super::picked::Pick;
use super::pooled::{Elements, State};
use super::port::{Reader, shows_events};
use super::resized::{How, Place};
use super::samples::Fed;
use super::stands::Notes;
use super::unrolled::Unrolled;
use super::{Task, Walk, collections, operators, time};
use crate::collection::Operation;
use crate::column::{Column, Data, Extent, Function, Names, Of, Raster};
use crate::kernel::{self, Chosen, Kernel, Note, Read, Scalar, Step};
use crate::library::{Generic, Head, NONE, SOME};
use crate::op::Op;
use crate::read::Item;
use crate::reading::{Filter, Reading};
use crate::scope::{Declared, Dimensions, Role, Stay, Target};

/// The reason to stop at an expression in a GPU body that has no kernel yet: a time that a texel, a round or an
/// element computes, also that of a picture of a film; a raster or a time that an element keeps; a list or a
/// function as the value so far of a loop; a function that puts lists together or looks for an element; two lists
/// with gaps beside each other; what a swap asks of a second `for-each` in the body; and a reading with an edge rule
/// or a filter that no text names. The README says all of them.
pub(super) const NO_KERNEL: &str = "GPU body without a kernel";

/// Stops at what is lifted over a raster: what it gives arises in the GPU body.
fn no_raster(args: &[Held]) -> Result<(), &'static str> {
    match args.iter().any(Held::is_a_raster) {
        true => Err(NO_KERNEL),
        false => Ok(()),
    }
}

/// How many steps a kernel has at most, and how many bodies are written out for it; and the reason to
/// stop at more: calls of calls multiply, so a short program can ask for more than any memory holds.
/// The compiler of a shader takes far longer for twice the steps than twice as long: that of Mesa
/// needs some ten seconds for this many additions, and minutes for as many divisions of an `Int`.
const MOST: usize = 1 << 12;
/// The same for all that a tick of `main` computes ahead ([`super::ahead`]): no compiler sees it.
pub(super) const MOST_OF_A_TICK: usize = 1 << 17;
/// The same for a sample, which no shader computes: enough for some two hundred voices of a small synthesizer.
pub(super) const MOST_IN_A_SAMPLE: usize = 1 << 14;
/// How many parts the builder of a kernel looks at in all: expressions, and what a value is made of.
/// Not every one of them has a step, such as a `String` in a record that no texel reads; so the steps
/// alone hold neither its time nor its memory. A step takes about four; where a kernel may have very many, that counts.
const MOST_PARTS: usize = 1 << 18;
const PARTS_OF_A_STEP: usize = 8;
/// How many elements the builder copies in the time in which it looks at one part.
const COPIED: usize = 1 << 8;
/// How many steps a texel makes at most on a device, those of a loop once for each round. No one can stop a GPU
/// that computes; one that needs too long takes the whole computer with it. The CPU counts the steps while it makes
/// them ([`super::blocks::MOST_STEPS`]).
pub(super) const MOST_MADE: u64 = 1 << 22;
/// How many steps all texels of a tick make at most on a device: more than a tick has on the CPU
/// ([`Walk::more_steps`]), since a GPU makes hundreds of them at once.
const MOST_ON_THE_DEVICE: u64 = 1 << 36;
pub(super) const STEPS: &str = "larger kernels than the engine counts";

/// What a delegate becomes.
pub(super) enum Built {
    /// These expressions outside it must be computed before.
    Needs(Vec<Task>),
    Kernel(Box<OfATexel>),
}

/// The kernel of the texels of a raster, and the value of one, whose parts it gives.
pub(super) struct OfATexel {
    pub(super) ready: Ready,
    pub(super) value: Held,
}

/// A kernel with what it takes from outside.
pub(super) struct Ready {
    pub(super) kernel: Arc<Kernel>,
    pub(super) values: Vec<Scalar>,
    pub(super) rasters: Vec<Raster>,
    pub(super) readers: Vec<Reader>,
    pub(super) missing: Vec<Missing>,
    /// How many steps a texel makes at most.
    pub(super) made: u64,
    /// What it needs to stay ([`super::kept`]), if it can.
    pub(super) recorded: Option<Box<Recorded>>,
    /// Which nodes its steps come from, for whoever asks what each of them costs.
    pub(super) origins: Arc<Origins>,
}

/// An expression outside the delegate that is not computed yet, where the CPU makes the kernel for
/// itself. It computes no more than some texel needs, so any value stands for this one until a texel
/// asks for it.
pub(super) struct Missing {
    pub(super) task: Task,
    /// The mark that each texel needs which needs the value, and whether every texel does.
    mark: usize,
    always: bool,
}

impl Ready {
    /// What every texel needs that is not computed yet.
    pub(super) fn always_missing(&self) -> Vec<Task> {
        let missing = self.missing.iter().filter(|of| of.always);
        missing.map(|of| of.task.clone()).collect()
    }

    /// Its rasters, as a kernel takes them.
    pub(super) fn rasters_of_a_kernel(&self) -> Vec<kernel::Raster<'_>> {
        let rasters = self.rasters.iter().map(|of| kernel::Raster {
            sides: of.size.sides(),
            texels: of.texels().slice(),
        });
        rasters.collect()
    }

    /// Brings those that lie on a device to the CPU, where the walk would do so.
    pub(super) fn bring(&mut self) -> Result<(), &'static str> {
        for raster in &mut self.rasters {
            raster.texels().bring()?;
            if let Some(cases) = raster.texels().here().cases() {
                *raster = Raster::new(raster.size, Arc::new(numbers_of(cases)));
            }
        }
        Ok(())
    }

    /// The same for the CPU: what it has of a device it reads here.
    pub(super) fn rasters_here(&self) -> Vec<kernel::Raster<'_>> {
        let rasters = self.rasters.iter().map(|of| kernel::Raster {
            sides: of.size.sides(),
            texels: of.texels().slice_here(),
        });
        rasters.collect()
    }
}

/// A raster of a body.
enum Which<'h> {
    /// That of this image.
    Image(usize),
    /// One of these two.
    One(&'h Arc<[Held; 2]>),
}

/// What a kernel computes over a raster, and none where only each of the two that a choice has gives something.
type OverARaster<'c, B> = dyn FnMut(&mut B, Which<'_>) -> Result<Option<Held>, &'static str> + 'c;

/// Where the code of a function stands.
#[derive(Clone, Copy)]
pub(super) enum Around {
    /// In this instance on the CPU, and in this lane of it.
    Outside(usize, usize),
    /// In the body of this number.
    Body(usize),
}

/// The context of `(entered?)` in a body: that of the function it computes (FN-04, DEFOP-17).
#[derive(Clone, Copy)]
pub(super) enum Entered {
    /// The branch and the `every-when` on the CPU, each with its instance and the lane there.
    Outside([Option<(Key, usize)>; 2]),
    /// This context in a body, and this `every-when` in it whose body that reads it (ENTER-08): what a
    /// branch was in the tick before is state, which only the body for the elements of a pool has.
    In(At, Option<At>),
    /// None that something reads.
    Inside,
}

/// The `every-when` in whose body something stands, so that its runs are the ticks there (EVERY-07).
#[derive(Clone, Copy)]
pub(super) enum Slower {
    /// On the CPU, with the lane there.
    Outside(Key, usize),
    /// In a body.
    Inside(At),
}

/// A function: the `fn` or `defop` that is its code, what its type variables stand for, where it
/// stands, and the context there.
#[derive(Clone)]
pub(super) struct Callee {
    pub(super) base: usize,
    pub(super) types: Arc<Types>,
    pub(super) around: Around,
    pub(super) entered: Entered,
    pub(super) slower: Option<Slower>,
    /// The call that calls it here, or the bare name of an operator, which stands for one there (RAND-11).
    pub(super) call: Option<Caller>,
    /// Which function that is where it stands outside.
    pub(super) from: From,
}

/// The call of an operator.
#[derive(Clone, Copy)]
pub(super) enum Caller {
    /// On the CPU, over rasters (GPU-31).
    Outside(Key),
    /// In a body.
    Body(At),
}

/// A body that is written out: that of the delegate, or that of a call.
pub(super) struct Body {
    /// The nodes of its code.
    pub(super) code: Range<usize>,
    /// Whether it is that of `main`: then the first node is not that of the body, but one in it.
    pub(super) is_main: bool,
    types: Arc<Types>,
    pub(super) around: Around,
    from: From,
    pub(super) entered: Entered,
    pub(super) slower: Option<Slower>,
    /// The call of the operator that it is the body of, or the bare name of that; none for a `fn`.
    pub(super) call: Option<Caller>,
    /// Where it has state for each element of a pool; none for any other body.
    pub(super) state: Option<State>,
    /// What its nodes give, as far as they are there.
    held: BTreeMap<usize, Held>,
    /// Its parameters that the call leaves out: the body computes their defaults (DEFOP-33).
    owed: Vec<usize>,
    /// For each call in it the body that it calls.
    pub(super) called: BTreeMap<usize, usize>,
    /// For each `match` in it the branches that a texel can take, in their order.
    branches: BTreeMap<usize, Vec<Branch>>,
    /// The round of a loop that computes it.
    pub(super) round: usize,
    /// The node at which it was called; none for the first one.
    called_at: Option<At>,
    /// For how many elements one like it is written out.
    pub(super) times: usize,
}

/// A branch of a `match` that a texel can take.
#[derive(Clone, Copy)]
pub(super) struct Branch {
    pub(super) branch: usize,
    /// The step that says whether the pattern fits, none where it always does. With a weight, whether
    /// the branch runs, which several can.
    pub(super) fits: Option<usize>,
    pub(super) expression: usize,
    /// The step of its weight, in an `xfade` with a `:time`.
    pub(super) weight: Option<usize>,
}

impl Body {
    /// That of an island, which stands in these nodes.
    pub(super) fn of_an_island(code: Range<usize>, state: State) -> Body {
        Body {
            code,
            is_main: false,
            types: Arc::default(),
            around: Around::Outside(TOP, 0),
            from: From::Here,
            entered: Entered::Outside([None, None]),
            slower: None,
            call: None,
            state: Some(state),
            held: BTreeMap::new(),
            owed: Vec::new(),
            called: BTreeMap::new(),
            branches: BTreeMap::new(),
            round: 0,
            called_at: None,
            times: 1,
        }
    }

    /// Whether the node, which lies before the end of its code, is one in it, and not the body itself or one around it.
    pub(super) fn holds(&self, node: usize) -> bool {
        node > self.code.start || self.is_main
    }

    /// The branches of this `match` that a texel can take.
    pub(super) fn taken(&self, node: usize) -> &[Branch] {
        self.branches.get(&node).map_or(&[], |branches| branches)
    }
}

pub(super) struct Builder<'w, 't, 'a, 'r> {
    pub(super) walk: Seen<'w, 't, 'a, 'r>,
    /// The arguments of an operator over whole rasters, whose kernel it is.
    pub(super) given: Given<'w>,
    pub(super) bodies: Vec<Body>,
    /// All steps in the order in which they were made. Each has its number in it, until the kernel
    /// is there; where they stand in that, the rounds say.
    pub(super) steps: Vec<Step>,
    /// The node for which each of them was made, and how often a texel makes it at most.
    origins: Vec<Origin>,
    /// The one that it walks through now.
    node: Option<At>,
    /// What is known of the value of each step.
    pub(super) facts: Vec<Fact>,
    /// The kernel and the rounds of its loops, first those of the kernel itself. What a round needs
    /// from around it can be made while the round is; so it stands before the loop.
    pub(super) rounds: Vec<Round>,
    /// Which of them gets the next step.
    pub(super) round: usize,
    /// For how many elements the next body is written out.
    pub(super) times: usize,
    /// The loops that are being written, by their node.
    pub(super) making: BTreeMap<At, Making>,
    /// In the kernel of a sample what waits for the bodies of elements, by its node.
    pub(super) unrolled: BTreeMap<At, Unrolled>,
    /// The first values of loops, where an enum in them needs the payloads of cases that only a later
    /// round gives.
    pub(super) first: BTreeMap<At, Held>,
    /// How many steps a texel makes at most.
    pub(super) made: u64,
    pub(super) outside: Vec<Scalar>,
    pub(super) rasters: Vec<Raster>,
    /// Those that are the parts of one image each.
    pub(super) wholes: Vec<Range<usize>>,
    /// See [`Kernel::colors`] and [`Kernel::gives_colors`].
    pub(super) colors: Vec<[usize; 4]>,
    gives_colors: Vec<usize>,
    pub(super) images: Vec<Image>,
    /// What it reads in the place of rasters, as some of their texels were not finite.
    pub(super) in_place: Vec<InPlace>,
    /// The functions that came from outside: the instance and the lane of what is around each.
    pub(super) functions: Vec<(usize, usize)>,
    /// The clips that hold where a track is read, by the form that reads it.
    pub(super) clips: BTreeMap<At, Vec<Holds>>,
    /// What it has asked the walk, each question once: a loop that is written again asks for the same raster.
    pub(super) asked: RefCell<Asked<'t>>,
    /// What a cell gives of those that a `prev` reads in another size since a swap, and whether a part of them waits for the start
    /// value.
    pub(super) anew: Vec<(Place<'t>, (Extent, How), Held, bool)>,
    /// The images of the fields that are read of others, by the number of that one and the path.
    pub(super) fields: BTreeMap<(usize, String), usize>,
    /// The choices between several rasters ([`super::picked`]), the rasters that stand behind each other for them, by the
    /// numbers of their images, and which raster each of those stands for.
    pub(super) picks: Vec<Pick>,
    pub(super) behind_each_other: BTreeMap<Arc<[usize]>, Option<Arc<Shape>>>,
    pub(super) copies: Vec<(usize, usize)>,
    /// The images of a folder from which each texel chooses, by the source and their place.
    pub(super) pictures: BTreeMap<(usize, usize), usize>,
    pub(super) needs: Vec<Task>,
    /// The readers of ports that have no value.
    pub(super) readers: Vec<Reader>,
    pub(super) missing: Vec<Missing>,
    /// The expressions outside the delegate that are computed and that it reads, where it is a part of what may
    /// stand: with the steps and the rasters that each has made.
    pub(super) seen: Vec<(Task, Range<usize>, Range<usize>)>,
    /// How many steps and how many bodies it has at most.
    pub(super) most: usize,
    /// How many parts it has looked at ([`Builder::most_parts`]).
    parts: usize,
    /// Whether nothing may take the steps that it makes now, those of which that is so, and how often a texel makes each:
    /// they count only at the end.
    pub(super) is_spare: bool,
    spare: Vec<(usize, u64)>,
    /// In how many lists without an element it stands with what it looks at ([`super::outside`]).
    pub(super) empty: usize,
    /// Where its texels are the elements of a pool: which ones, and what of their state it reads.
    pub(super) elements: Option<Elements<'w>>,
    /// Where it is the kernel of a sample: what it reads anew in each of them ([`super::samples`]).
    pub(super) fed: Option<Fed>,
    /// In how many methods that mix two values it stands ([`super::mixing`]).
    pub(super) within: usize,
    /// Whether a device computes the kernel.
    pub(super) for_a_device: bool,
    /// Whether it computes what stands in a GPU body, where a colour keeps its `Float` (RASTER-51).
    pub(super) is_on_the_gpu: bool,
}

/// The steps of the kernel that no loop repeats, or those of a round of a loop.
pub(super) struct Round {
    /// Their numbers in their order, with those of the loops in it that are written.
    pub(super) order: Vec<usize>,
    /// How often a texel makes them at most.
    pub(super) times: u64,
    /// In how many loops it lies.
    pub(super) depth: usize,
}

/// A node of a body.
pub(super) type At = (usize, usize);

impl<'t, 'a, 'r> Walk<'t, 'a, 'r> {
    /// What this builds, and builds anew where it has met another stranger: what it looked up before
    /// that knows only the others.
    pub(super) fn built<'w, T>(
        &'w self,
        build: impl Fn(Builder<'w, 't, 'a, 'r>) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        self.built_over(Given::default(), build)
    }

    /// The same over these arguments of an operator.
    fn built_over<'w, T>(
        &'w self,
        given: Given<'w>,
        build: impl Fn(Builder<'w, 't, 'a, 'r>) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        loop {
            let known = self.strangers.borrow().len();
            let built = build(Builder::new(self, given));
            if self.strangers.borrow().len() == known {
                return built;
            }
        }
    }

    /// The kernel of this delegate for a raster of so many directions, or what must be computed
    /// before.
    pub(super) fn kernel(&self, of: Function, directions: usize) -> Result<Built, &'static str> {
        let of = self.outside(of)?;
        let anew = || {
            let params = self.params(of.base);
            let is_a_place = |&param: &usize| self.scoped.default_of(param).is_none();
            let places = params
                .iter()
                .map(|param| is_a_place(param).then(|| What::Place(directions).into()));
            let places: Vec<Option<Held>> = places.collect();
            self.built(|builder| builder.one_value(of.clone(), places.clone()))
        };
        self.kept_or_anew(self.giver(&of, directions), &anew)
    }

    /// The kernel of this one that stays, or the one that this makes, which stays from now on if it can.
    fn kept_or_anew(
        &self,
        of: Giver<'_>,
        anew: &dyn Fn() -> Result<Built, &'static str>,
    ) -> Result<Built, &'static str> {
        // A build with assertions makes each one anew, too, and compares the two and what they note.
        let before = cfg!(debug_assertions).then(|| self.opens.notes());
        if let Some(kernel) = self.kept_kernel(&of) {
            let other = before.and_then(|before| self.differs(&kernel, before, anew));
            debug_assert_eq!(other, None, "it is the same one");
            return Ok(Built::Kernel(Box::new(kernel)));
        }
        let noted = before.map(|before| self.opens.exchange(before));
        let mut built = anew()?;
        let is_noted = noted.is_none_or(|noted| self.opens.notes().cover(&noted));
        debug_assert!(is_noted, "one that is not taken leaves nothing behind");
        if let Built::Kernel(kernel) = &mut built {
            #[cfg(test)]
            super::kept::tests::made(&of);
            self.keep_kernel(of, kernel);
        }
        Ok(built)
    }

    /// What is another in the kernel that this makes, if it is not the same one with the same values and rasters, or does
    /// not note the same from there on.
    fn differs(
        &self,
        kernel: &OfATexel,
        before: Notes,
        anew: &dyn Fn() -> Result<Built, &'static str>,
    ) -> Option<String> {
        let left = self.to_look_at.get();
        let noted = self.opens.exchange(before);
        let anew = anew();
        self.to_look_at.set(left);
        let notes_as_much = noted.cover(&self.opens.notes());
        let notes_anew = self.opens.exchange(noted);
        let notes_no_more = notes_anew.cover(&self.opens.notes());
        let anew = match anew {
            Ok(Built::Kernel(anew)) => anew,
            Ok(Built::Needs(_)) => return Some("it needs something".to_string()),
            Err(why) => return Some(why.to_string()),
        };
        let (a, b) = (&kernel.ready, &anew.ready);
        let is_one = |(a, b): (&Raster, &Raster)| {
            let (of, other) = (a.texels(), b.texels());
            // A list is written down anew each time, and NaN is one like another here.
            let are_there = || !of.is_away() && !other.is_away();
            let are_like = || format!("{of:?}") == format!("{other:?}");
            a.size == b.size && (std::ptr::eq(of, other) || are_there() && are_like())
        };
        let parts = [
            (a.kernel != b.kernel, "steps"),
            (a.values != b.values, "values"),
            (a.made != b.made, "sizes"),
            (!b.missing.is_empty() || !b.readers.is_empty(), "missing"),
            (!kernel.value.is_like(&anew.value), "value"),
            (!notes_as_much, "notes too little"),
            (!notes_no_more, "notes too much"),
            (
                a.rasters.len() != b.rasters.len() || !a.rasters.iter().zip(&b.rasters).all(is_one),
                "rasters",
            ),
        ];
        let other = parts.iter().find(|(is_other, _)| *is_other)?.1;
        Some(format!(
            "{other}: {:?} {:?}, anew {:?} {:?}",
            a.kernel, a.values, b.kernel, b.values
        ))
    }

    /// The kernel of what computes a texel from those of these arguments, some of which are rasters in this
    /// lane. They are there already, so to take one of two is all that is left of a `select` (RASTER-36). It can stay
    /// where it is that of this node, which stands there.
    pub(super) fn kernel_over(
        &self,
        of: &Texel,
        node: Option<usize>,
        given: &[&Column],
        lane: usize,
    ) -> Result<OfATexel, &'static str> {
        let there: Vec<Option<&Column>> = given.iter().copied().map(Some).collect();
        let given = Given { of: &there, lane };
        let anew = || {
            self.built_over(given, |mut builder| {
                let args = (0..given.of.len()).map(|k| builder.argument(k));
                let args = args.collect::<Result<Vec<_>, _>>()?;
                let texel = builder.texel(of, &args)?;
                builder.for_a_raster(texel)
            })
        };
        let Some((of, node)) = of.can_stay().zip(node) else {
            return anew();
        };
        let anew = || anew().map(|kernel| Built::Kernel(Box::new(kernel)));
        match self.kept_or_anew(Giver::operator(of, node, given), &anew)? {
            Built::Kernel(kernel) => Ok(*kernel),
            Built::Needs(_) => unreachable!("its arguments are there"),
        }
    }

    /// The kernel of the operator that this call takes, lifted over these arguments, or what must be
    /// computed before.
    pub(super) fn kernel_of_a_defop(
        &self,
        at: Key,
        defop: usize,
        args: &[usize],
        lane: usize,
    ) -> Result<Built, &'static str> {
        let (base, types) = self.operator_at(at, defop)?;
        let slower = self.slower(at.0, at.1);
        let callee = Callee {
            base,
            types: Arc::new(types),
            // It captures nothing, and without state it reads no other context (GPU-31).
            around: Around::Outside(TOP, 0),
            entered: Entered::Inside,
            slower: slower.map(|(every, lanes)| Slower::Outside(every, lanes[lane])),
            call: Some(Caller::Outside(at)),
            from: From::Here,
        };
        // A default stands in the operator, not where the call does.
        let is_written = |arg| !self.scoped.is_default(arg);
        let there = args.iter().map(|&arg| match is_written(arg) {
            true => self.column((at.0, arg)),
            false => None,
        });
        let there: Vec<Option<&Column>> = there.collect();
        let given = Given { of: &there, lane };
        let anew = || {
            self.built_over(given, |mut builder| {
                let args = args.iter().enumerate();
                let args = args.map(|(k, &arg)| match is_written(arg) {
                    true => builder.argument(k).map(Some),
                    false => Ok(None),
                });
                let args = args.collect::<Result<Vec<_>, _>>()?;
                builder.one_value(callee.clone(), args)
            })
        };
        self.kept_or_anew(Giver::defop(&callee, at.1, given), &anew)
    }

    /// The kernel of what the loop at this node, which has these arguments and options, gives in this lane, or
    /// what must be computed before.
    pub(super) fn kernel_of_a_loop(
        &self,
        (instance, node): Key,
        given: &[usize],
        lane: usize,
    ) -> Result<Built, &'static str> {
        self.built(|mut builder| {
            // The CPU computes it also where a device computes the texels.
            builder.for_a_device = false;
            builder.is_on_the_gpu = self.is_on_the_gpu((instance, node));
            let mut held = BTreeMap::new();
            for &k in given {
                let data = &self.computed((instance, k)).data;
                held.insert(k, builder.held_outside(data, lane, builder.type_of(k))?);
            }
            // Nothing stands in this body but the loop.
            builder.bodies.push(Body {
                code: node..node,
                is_main: false,
                types: Arc::default(),
                around: Around::Outside(instance, lane),
                from: From::Here,
                entered: Entered::Inside,
                slower: None,
                call: None,
                state: None,
                held,
                owed: Vec::new(),
                called: BTreeMap::new(),
                branches: BTreeMap::new(),
                round: 0,
                called_at: None,
                times: 1,
            });
            builder.one_given_at((0, node), false)
        })
    }

    /// Counts the steps that so many texels make on a device.
    pub(super) fn more_on_the_device(
        &self,
        ready: &Ready,
        texels: usize,
    ) -> Result<(), &'static str> {
        let more = ready.made.saturating_mul(texels as u64);
        let all = self.on_the_device.get().saturating_add(more);
        self.on_the_device.set(all);
        match all > MOST_ON_THE_DEVICE {
            true => Err(collections::STEPS),
            false => Ok(()),
        }
    }

    /// How many more steps the texels of this tick may make on a device.
    pub(super) fn steps_left_on_the_device(&self) -> u64 {
        MOST_ON_THE_DEVICE.saturating_sub(self.on_the_device.get())
    }

    /// A function that stands outside the delegate.
    pub(super) fn outside(&self, of: Function) -> Result<Callee, &'static str> {
        let callee = self.callee(&[of], &[true])?;
        let context = [callee.branch, callee.reader];
        Ok(Callee {
            base: callee.base,
            types: Arc::new(callee.types),
            around: Around::Outside(of.origin.instance, of.lane),
            entered: Entered::Outside(context.map(|of| of.map(|(key, lanes)| (key, lanes[0])))),
            slower: (callee.slower).map(|(key, lanes)| Slower::Outside(key, lanes[0])),
            call: (callee.name).map(|name| Caller::Outside((of.origin.instance, name))),
            from: From::Here,
        })
    }
}

impl<'w, 't, 'a, 'r> Builder<'w, 't, 'a, 'r> {
    /// That of a delegate, or of an operator over whole rasters with these arguments.
    pub(super) fn new(walk: &'w Walk<'t, 'a, 'r>, given: Given<'w>) -> Self {
        Builder {
            given,
            walk: Seen::of(walk),
            bodies: Vec::new(),
            steps: Vec::new(),
            origins: Vec::new(),
            node: None,
            facts: Vec::new(),
            rounds: vec![Round {
                order: Vec::new(),
                times: 1,
                depth: 0,
            }],
            round: 0,
            times: 1,
            making: BTreeMap::new(),
            unrolled: BTreeMap::new(),
            first: BTreeMap::new(),
            made: 0,
            outside: Vec::new(),
            rasters: Vec::new(),
            wholes: Vec::new(),
            colors: Vec::new(),
            gives_colors: Vec::new(),
            images: Vec::new(),
            in_place: Vec::new(),
            functions: Vec::new(),
            clips: BTreeMap::new(),
            asked: RefCell::default(),
            anew: Vec::new(),
            fields: BTreeMap::new(),
            picks: Vec::new(),
            behind_each_other: BTreeMap::new(),
            copies: Vec::new(),
            pictures: BTreeMap::new(),
            needs: Vec::new(),
            readers: Vec::new(),
            missing: Vec::new(),
            seen: Vec::new(),
            most: MOST,
            parts: 0,
            is_spare: false,
            spare: Vec::new(),
            empty: 0,
            elements: None,
            fed: None,
            within: 0,
            for_a_device: walk.turn.by.is_a_device(),
            is_on_the_gpu: true,
        }
    }

    /// Counts what is looked at.
    pub(super) fn more_parts(&mut self, parts: usize) -> Result<(), &'static str> {
        self.parts = self.parts.saturating_add(parts);
        let to_look_at = &self.walk.beside().to_look_at;
        let left = to_look_at.get().checked_sub(parts);
        to_look_at.set(left.unwrap_or(0));
        match left {
            Some(_) if self.parts <= self.most_parts() => Ok(()),
            _ => Err(self.too_large()),
        }
    }

    /// How many parts it looks at, at most: the more, the more steps it may make.
    pub(super) fn most_parts(&self) -> usize {
        MOST_PARTS.max(PARTS_OF_A_STEP * self.most)
    }

    /// Whether it has no room for another step, or cannot look at another part.
    pub(super) fn is_full(&self) -> bool {
        let steps = self.steps.len() - self.spare.len();
        steps.max(self.bodies.len()) >= self.most || self.parts > self.most_parts()
    }

    /// Whether a texel may make more steps than a device lets it.
    fn makes_too_many(&self) -> bool {
        self.for_a_device && self.made > MOST_MADE
    }

    /// The reason to stop at a kernel that is too large. One that calls what calls itself has no end: there is none,
    /// however much the engine counts (GPU-37).
    pub(super) fn too_large(&self) -> &'static str {
        let calls_itself = |body: &Body| self.walk.is_recursive(body.code.start);
        match self.bodies.iter().any(calls_itself) {
            true => NO_KERNEL,
            false => STEPS,
        }
    }

    /// Counts elements or texels that are copied, whether a kernel reads them or not. So many of them take about
    /// as long as to look at a part.
    pub(super) fn more_copied(&mut self, elements: usize) -> Result<(), &'static str> {
        self.more_parts(1 + elements / COPIED)
    }

    /// The kernel that gives the value of this function for these values of its parameters, or what must
    /// be computed before.
    fn one_value(mut self, of: Callee, given: Vec<Option<Held>>) -> Result<Built, &'static str> {
        let body = self.body_of_a_call(of, given)?;
        let result = self.result_of(body);
        self.one_given_at(result, true)
    }

    /// The same for what this node gives, in a raster or not.
    pub(super) fn one_given_at(mut self, at: At, in_a_raster: bool) -> Result<Built, &'static str> {
        let texel = self.walk_through(at).map(|()| self.given(at));
        // What it met without them says nothing.
        if !self.needs.is_empty() {
            return Ok(Built::Needs(self.needs));
        }
        let kernel = match in_a_raster {
            true => self.for_a_raster(texel?)?,
            false => self.that_gives(texel?)?,
        };
        let missing = kernel.ready.always_missing();
        Ok(match missing.is_empty() {
            true => Built::Kernel(Box::new(kernel)),
            false => Built::Needs(missing),
        })
    }

    /// The kernel that gives this value for each texel of a raster, in the format of its colours.
    pub(super) fn for_a_raster(mut self, value: Held) -> Result<OfATexel, &'static str> {
        if !value.can_be_given() {
            return Err(NO_KERNEL);
        }
        self.round = 0;
        let value = self.in_format(&value)?;
        self.gives(value, true)
    }

    /// The kernel that gives this value for each texel, part by part.
    pub(super) fn that_gives(self, value: Held) -> Result<OfATexel, &'static str> {
        self.gives(value, false)
    }

    /// The same, and whether it is in the format of a raster ([`Builder::in_format`]).
    fn gives(mut self, value: Held, in_format: bool) -> Result<OfATexel, &'static str> {
        if !value.can_be_given() {
            return Err(NO_KERNEL);
        }
        self.round = 0;
        let (leaves, more) = self.leaves_that_count(&value)?.ok_or(NO_KERNEL)?;
        if in_format {
            self.gives_colors = value.colors_among(&leaves);
        }
        let leaves = self.with_the_first(leaves, more)?;
        Ok(OfATexel {
            ready: self.ready(leaves, Vec::new())?,
            value,
        })
    }

    /// The kernel that gives the values of these steps for each texel, and these notes.
    pub(super) fn ready(
        mut self,
        gives: Vec<usize>,
        notes: Vec<Note>,
    ) -> Result<Ready, &'static str> {
        self.round = 0;
        self.push(Step::Give(gives, notes, Vec::new()))?;
        // From here on a step has the number of its place.
        let mut order = std::mem::take(&mut self.rounds[0].order);
        self.keep_what_counts(&mut order);
        self.count_the_spare(&order)?;
        let mut place = vec![usize::MAX; self.steps.len()];
        for (k, &step) in order.iter().enumerate() {
            place[step] = k;
        }
        let origins = Arc::new(Origins {
            of: order.iter().map(|&step| self.origins[step]).collect(),
            called: self.bodies.iter().map(|body| body.called_at).collect(),
        });
        let mut steps = Vec::with_capacity(order.len());
        for step in order {
            let mut step = std::mem::replace(&mut self.steps[step], Step::Outside(0));
            step.renumber(&place);
            steps.push(step);
        }
        let mut kernel = Kernel {
            steps,
            wholes: std::mem::take(&mut self.wholes),
            colors: std::mem::take(&mut self.colors),
            gives_colors: std::mem::take(&mut self.gives_colors),
            is_for_a_cell: false,
        };
        // The texels that no step reads need no way to the device or from there. Of some of these rasters the size counts.
        let mut reads = vec![false; self.rasters.len()];
        for step in &kernel.steps {
            if !matches!(step, Step::Side(..)) {
                reads[step.reads()].fill(true);
            }
        }
        let recorded = self.recorded(&reads).map(Box::new);
        let (mut readers, mut missing) = (self.readers, self.missing);
        if !readers.is_empty() || !missing.is_empty() || !self.seen.is_empty() {
            let always = kernel.always_needed(&self.outside);
            let mut is_read = vec![false; self.rasters.len()];
            for (step, _) in kernel
                .steps
                .iter()
                .zip(&always)
                .filter(|(_, always)| **always)
            {
                if let Step::Read(_) = step {
                    is_read[step.reads()].fill(true);
                }
            }
            for (copy, raster) in self.copies {
                is_read[raster] |= is_read[copy];
            }
            for (task, mut steps, mut rasters) in self.seen {
                // A device has all of them computed before.
                let is_needed = self.for_a_device
                    || steps.any(|k| always.get(place[k]) == Some(&true))
                    || rasters.any(|k| is_read[k]);
                self.walk.beside().note_for_a_kernel(&task, is_needed);
            }
            let readers = readers.iter_mut().map(|of| (of.mark, &mut of.always));
            let missing = missing.iter_mut().map(|of| (of.mark, &mut of.always));
            for (mark, is_always) in readers.chain(missing) {
                *is_always = always[place[mark]];
                if !*is_always {
                    kernel.ask(place[mark]);
                }
            }
        }
        let unread = self.rasters.iter_mut().zip(reads);
        let unread = unread.filter(|(_, is_read)| !is_read);
        unread.for_each(|(raster, _)| *raster = raster.without_texels());
        Ok(Ready {
            kernel: Arc::new(kernel),
            values: self.outside,
            rasters: self.rasters,
            readers,
            missing,
            made: self.made,
            recorded,
            origins,
        })
    }

    /// Takes the steps away whose values nobody takes, such as the comparisons of a choice that one step reads, or the
    /// channels of a colour of which only one counts. A loop stays, and so does a mark, which others know by its number.
    fn keep_what_counts(&mut self, order: &mut Vec<usize>) {
        // What only stands beside a value says nothing where it hangs on no mark. But which steps every texel needs says
        // also which values from outside do (`seen`), except on a device, which has all of them and wants the same kernel
        // in every tick.
        if self.for_a_device || self.seen.is_empty() {
            let is_mark = |&step: &usize| matches!(self.steps[step], Step::Mark);
            let has_marks = order.iter().any(is_mark);
            let mut hangs = vec![false; self.steps.len()];
            for &step in &*order {
                hangs[step] = match &mut self.steps[step] {
                    Step::Mark => true,
                    Step::State(..) | Step::After(..) => has_marks,
                    of => {
                        if let Step::With(_, beside) = of {
                            beside.retain(|&by| hangs[by]);
                        }
                        of.takes().iter().any(|&(by, _)| hangs[by])
                    }
                };
            }
        }
        let mut counts = vec![false; self.steps.len()];
        for &step in order.iter().rev() {
            let of = &self.steps[step];
            counts[step] |= matches!(
                of,
                Step::Loop(_) | Step::While(..) | Step::Next(..) | Step::Mark | Step::Give(..)
            );
            if counts[step] {
                of.takes().iter().for_each(|&(by, _)| counts[by] = true);
            }
            if let Step::Give(_, notes, _) = of {
                let told = notes.iter().flat_map(|note| &note.gives);
                told.for_each(|&by| counts[by] = true);
            }
        }
        order.retain(|&step| counts[step]);
    }

    /// Counts those of the spare steps that something takes: only now it is known how large the kernel is.
    fn count_the_spare(&mut self, order: &[usize]) -> Result<(), &'static str> {
        let mut is_taken = vec![false; self.steps.len()];
        order.iter().for_each(|&step| is_taken[step] = true);
        let taken = self.spare.iter().filter(|(step, _)| is_taken[*step]);
        self.made = taken.fold(self.made, |made, (_, times)| made.saturating_add(*times));
        match order.len() > self.most || self.makes_too_many() {
            true => Err(self.too_large()),
            false => Ok(()),
        }
    }

    /// What the operator over whole rasters has for each texel as the argument of this number: of a raster its texel at the
    /// same place, and anything else as it is.
    fn argument(&mut self, k: usize) -> Result<Held, &'static str> {
        let Some(held) = self.ask(Question::argument(k), (TOP, 0))? else {
            // That of a parameter `_` needs no value.
            return Ok(What::Unknown.into());
        };
        match held.what {
            What::Raster(image) => {
                let shape = Arc::clone(&self.images[image].shape);
                self.at_the_place(&shape)
            }
            _ => Ok(held),
        }
    }

    /// What this function gives for these values of its parameters.
    pub(super) fn value_of(&mut self, of: Callee, given: Vec<Held>) -> Result<Held, &'static str> {
        let body = self.body(of, given)?;
        let result = self.result_of(body);
        self.walk_through(result)?;
        Ok(self.given(result))
    }

    /// An operator over what these nodes of a body give.
    fn operator_at(&mut self, at: At, op: Op, args: &[usize]) -> Result<Held, &'static str> {
        let args: Vec<Held> = args.iter().map(|&arg| self.given((at.0, arg))).collect();
        no_raster(&args)?;
        if self.walk.typed.unread.contains(&at.1) {
            return Ok(args[0].clone());
        }
        match self.way_at(at) {
            Way::Library => self.operator(op, &args),
            way => self.mixed_by(&way, [&args[0], &args[1]], &args[2]),
        }
    }

    /// An operator over these values, from the left (LIB-04).
    pub(super) fn operator(&mut self, op: Op, args: &[Held]) -> Result<Held, &'static str> {
        // Whether it is a number or a vector nobody knows yet.
        if args.iter().any(|arg| matches!(arg.what, What::Unknown)) {
            return Ok(What::Unknown.into());
        }
        if let Some(held) = self.over_words(op, args)? {
            return Ok(held);
        }
        if args.iter().any(Held::is_the_same) {
            return self.computed_before(args, &mut |_, args| {
                let args = args.iter().map(|&arg| Column::new(arg.clone(), [true]));
                let args: Vec<Column> = args.collect();
                let args: Vec<&Column> = args.iter().collect();
                Ok(operators::apply(op, &args, [true].into()).data)
            });
        }
        if let (Op::Equal, [a, b]) = (op, args) {
            return self.equal(a, b);
        }
        if let Some(held) = self.ordered(op, args)? {
            return Ok(held);
        }
        let ways = args.iter().filter_map(|arg| arg.step);
        if let Op::Library(head) = op
            && !head.is_per_component()
        {
            let held = match head.is_composed() {
                true => self.composed(head, args)?,
                false => self.over_all(head, args)?,
            };
            return self.with(held, ways);
        }
        let vector = args.iter().find_map(|arg| match &arg.what {
            What::Record(of) => Some(Arc::clone(&of.names)),
            _ => None,
        });
        let is_a_sign = matches!(op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide);
        let is_of_the_program = |names: &Arc<Names>| names.of != Of::Vector;
        if is_a_sign && vector.as_ref().is_some_and(is_of_the_program) {
            // A hole leaves open which sign of the program it means (SIGN-09).
            return Err(NO_KERNEL);
        }
        if let Some(names) = vector {
            // Per component, a number beside a vector with each (LIB-33, LIB-34).
            let components = (0..names.parts.len()).map(|k| {
                let args = args.iter().map(|arg| match &arg.what {
                    What::Record(of) => of.fields[k].clone(),
                    _ => arg.clone(),
                });
                self.operator(op, &args.collect::<Vec<_>>())
            });
            let components = components.collect::<Result<_, _>>()?;
            let vector = self.record(names, components)?;
            // What was computed on the way to a whole vector counts, too.
            return self.with(vector, ways);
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
            (Op::Library(Head::Mix | Head::Lerp), &[a, b, w]) => {
                let one = self.push(one)?;
                let rest = self.push(Step::Call(Op::Subtract, vec![one, w]))?;
                let a = self.push(Step::Call(Op::Multiply, vec![rest, a]))?;
                let b = self.push(Step::Call(Op::Multiply, vec![w, b]))?;
                self.push(Step::Call(Op::Add, vec![a, b]))?
            }
            (Op::Library(head @ (Head::EaseIn | Head::EaseOut | Head::EaseInOut)), &[x]) => {
                self.curve(head, x)?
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

    /// A curve over 0 to 1 (STATE-36 to STATE-39). Every step that rounds stands in the kernel.
    fn curve(&mut self, of: Head, x: usize) -> Result<usize, &'static str> {
        let numbers = [0.0, 0.5, 1.0, 2.0].map(|of| self.push(Step::Literal(Scalar::Float(of))));
        let [zero, half, one, two] = numbers;
        let (zero, half, one, two) = (zero?, half?, one?, two?);
        let mut call = |op, args: &[usize]| self.push(Step::Call(op, args.to_vec()));
        let x = call(Op::Library(Head::Clamp), &[x, zero, one])?;
        let square = call(Op::Multiply, &[x, x])?;
        match of {
            Head::EaseIn => Ok(square),
            Head::EaseOut => {
                let rest = call(Op::Subtract, &[two, x])?;
                call(Op::Multiply, &[x, rest])
            }
            _ => {
                let begins = call(Op::Less, &[x, half])?;
                let below = call(Op::Multiply, &[two, square])?;
                let rest = call(Op::Subtract, &[one, x])?;
                let rest = call(Op::Multiply, &[rest, rest])?;
                let rest = call(Op::Multiply, &[two, rest])?;
                let above = call(Op::Subtract, &[one, rest])?;
                self.push(Step::If(begins, below, above))
            }
        }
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
        let texel = self.over_a_raster(raster, &mut |builder, which| {
            let (shape, chosen) = match which {
                Which::Image(image) => (builder.shape_of_image(image), None),
                Which::One(two) => match builder.picked(two)? {
                    Some(picked) => (picked.shape, Some(picked.chosen)),
                    None => return Ok(None),
                },
            };
            builder.read_at(&shape, chosen, &place_of, how).map(Some)
        })?;
        self.with(texel, raster.step.into_iter().chain(place.step))
    }

    /// What this gives over a raster from outside, or over the one that a texel chooses (IF-01). It is asked for a choice
    /// first, and then for each of the two.
    fn over_a_raster(
        &mut self,
        raster: &Held,
        of: &mut OverARaster<'_, Self>,
    ) -> Result<Held, &'static str> {
        self.more_parts(1)?;
        match &raster.what {
            What::Raster(number) => of(self, Which::Image(*number))?.ok_or(NO_KERNEL),
            What::Either(condition, two) => {
                if let Some(held) = of(self, Which::One(two))? {
                    return Ok(held);
                }
                let a = self.over_a_raster(&two[0], of)?;
                let b = self.over_a_raster(&two[1], of)?;
                self.either(*condition, &a, &b)
            }
            What::Unknown => Ok(What::Unknown.into()),
            _ => Err(NO_KERNEL),
        }
    }

    pub(super) fn read_at(
        &mut self,
        shape: &Shape,
        chosen: Option<Chosen>,
        place: &[usize],
        how: Reading,
    ) -> Result<Held, &'static str> {
        let read = |raster: usize, at: Vec<(usize, bool)>| {
            Step::Read(Read {
                raster,
                chosen,
                edge: how.edge,
                at,
            })
        };
        if how.filter == Filter::None {
            let texel: Vec<(usize, bool)> = place.iter().map(|&index| (index, false)).collect();
            return self.read_by(shape, &mut |builder, raster| {
                builder.push(read(raster, texel.clone()))
            });
        }
        // All of its rasters have one size.
        let first = shape.first().ok_or(NO_KERNEL)?;
        let floor = Op::Library(Head::Floor);
        // In each direction the texel at or before the place, and how far it is to the next one.
        let (mut texel, mut way) = (Vec::new(), Vec::new());
        for (direction, &u) in place.iter().enumerate() {
            let side = self.push(Step::Side(first, direction, chosen))?;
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
        let value = self.read_by(shape, &mut |builder, raster| {
            // A filter mixes numbers of `Float`; of anything else it takes the texel before the place.
            let mixes = builder.look_of(raster).0 == Some(kernel::Kind::Float);
            if how.filter == Filter::Nearest || !mixes {
                return builder.push(read(raster, texel.clone()));
            }
            // The bits of a number say in which directions it is the next texel.
            let mut texels = Vec::new();
            for corner in 0..1 << place.len() {
                let mut at = texel.clone();
                for (direction, (_, next)) in at.iter_mut().enumerate() {
                    *next = corner >> direction & 1 == 1;
                }
                texels.push(builder.push(read(raster, at))?);
            }
            // Mixed first in `x`, then in `y`, then in `z`: `a · (1 − f) + b · f`.
            let one = builder.push(Step::Literal(Scalar::Float(1.0)))?;
            for &f in &way {
                let rest = builder.push(Step::Call(Op::Subtract, vec![one, f]))?;
                let mut mixed = Vec::new();
                for two in texels.chunks(2) {
                    let a = builder.push(Step::Call(Op::Multiply, vec![two[0], rest]))?;
                    let b = builder.push(Step::Call(Op::Multiply, vec![two[1], f]))?;
                    mixed.push(builder.push(Step::Call(Op::Add, vec![a, b]))?);
                }
                texels = mixed;
            }
            Ok(texels[0])
        })?;
        match how.filter {
            // What it mixes of colours has more digits than a colour in a raster.
            Filter::Linear => self.in_format(&value),
            Filter::None | Filter::Nearest => Ok(value),
        }
    }

    /// An aggregate over a raster (RASTER-54): the same for all texels, so the CPU computes it before.
    fn aggregate(
        &mut self,
        node: usize,
        of: Operation,
        raster: &Held,
    ) -> Result<Held, &'static str> {
        let value = self.over_a_raster(raster, &mut |builder, which| {
            let Which::Image(image) = which else {
                return Ok(None);
            };
            let raster = builder.raster_now(image);
            let value = builder.walk.now().aggregate_of_texels(node, of, raster)?;
            builder.held_outside(&value, 0, Type::Unknown).map(Some)
        })?;
        self.with(value, raster.step)
    }

    /// The branches of a `match` over this value that a texel can take, in their order, and what the
    /// names in their patterns catch (MATCH-02, MATCH-03); none while a pattern asks for a value that
    /// is not computed yet.
    pub(super) fn branches(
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
                            // What stands for the element of a list that has none.
                            _ => return Err(NO_KERNEL),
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
            taken.push(Branch {
                branch,
                fits,
                expression,
                weight: None,
            });
            if fits.is_none() {
                break;
            }
        }
        Ok(Some(taken))
    }

    /// Finds out what this node gives, and before it what it needs. The walk keeps its own stack: no
    /// program makes it recurse (ADR-0053 sentence 5).
    pub(super) fn walk_through(&mut self, last: At) -> Result<(), &'static str> {
        let mut todo = vec![last];
        let around = self.node;
        let walked = self.goes_through(&mut todo);
        self.node = around;
        if walked.is_err()
            && let Some(&at) = todo.last()
        {
            self.fails_in_a_tick(at);
        }
        walked
    }

    fn goes_through(&mut self, todo: &mut Vec<At>) -> Result<(), &'static str> {
        while let Some(&at) = todo.last() {
            if self.held(at).is_some() {
                todo.pop();
                continue;
            }
            self.round = self.bodies[at.0].round;
            // One that stands for all elements of a list costs what the node does that gives the list.
            let nodes = self.walk.tree.nodes().len();
            self.node = Some((at.0, at.1.checked_sub(nodes).unwrap_or(at.1)));
            self.times = self.bodies[at.0].times;
            self.begins_in_a_tick(at);
            if self.has_too_many_anew(todo) {
                return Err(NO_KERNEL);
            }
            let mut before = self.before(at);
            self.more_parts(1 + before.len())?;
            before.retain(|&at| self.held(at).is_none());
            if !before.is_empty() {
                todo.extend(before.into_iter().rev());
            } else if let Some(held) = self.give(at)? {
                let held = self.marked(at, held)?;
                let held = self.in_its_format(at, held)?;
                self.bodies[at.0].held.insert(at.1, held);
                self.ends_in_a_tick(at)?;
                todo.pop();
            }
        }
        Ok(())
    }

    pub(super) fn held(&self, (body, node): At) -> Option<Held> {
        self.bodies[body].held.get(&node).cloned()
    }

    /// What a node gives that the walk has been at.
    pub(super) fn given(&self, at: At) -> Held {
        self.held(at).expect("given")
    }

    /// What must be there before the node gives anything: for a call its arguments, then the body
    /// it calls.
    fn before(&self, at: At) -> Vec<At> {
        let (body, node) = at;
        if self.is_of_the_time_alone(at).is_some() {
            return Vec::new();
        }
        let here = |nodes: &[usize]| -> Vec<At> { nodes.iter().map(|&k| (body, k)).collect() };
        if let Some(making) = self.making.get(&at) {
            return making.waits.clone();
        }
        if let Some(unrolled) = self.unrolled.get(&at) {
            return unrolled.waits.clone();
        }
        // What is handed on, and for a list whose elements are computed a loop that does.
        let handed_on = |nodes: &[usize]| -> Vec<At> {
            let lists = nodes.iter().filter(|&&k| {
                let held = self.bodies[body].held.get(&k);
                held.is_some_and(|held| self.computes_elements(held))
            });
            let lists = lists.map(|&k| (body, self.elements_of(k)));
            here(nodes).into_iter().chain(lists).collect()
        };
        if node >= self.walk.tree.nodes().len() {
            return Vec::new();
        }
        if let Some(&callee) = self.bodies[body].called.get(&node) {
            let owed = self.bodies[callee]
                .owed
                .iter()
                .map(|&param| (callee, param));
            return owed.chain([self.result_of(callee)]).collect();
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
            Role::Named { args, .. } => here(args),
            Role::Name(used) => read(*used).into_iter().collect(),
            Role::Body { bound, body: last } => {
                let mut nodes = handed_on(&self.eager(bound));
                // Only a sample acts, and so it needs what stands before the last one.
                let all = if self.fed.is_some() {
                    0
                } else {
                    last.len().saturating_sub(1)
                };
                nodes.extend(last[all..].iter().map(|&k| (body, k)));
                nodes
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
                nodes.extend(handed_on(self.walk.arguments(node)));
                nodes
            }
            Role::Call { args, .. } => handed_on(&self.written(args)),
            Role::Param => {
                let default = self.walk.scoped.default_of(node).expect("it has one");
                handed_on(&[default])
            }
            Role::Case { parts, .. } | Role::Generic { args: parts, .. } => handed_on(parts),
            Role::Vector { parts, .. } | Role::Merge(parts) => here(parts),
            Role::Record { values, .. } => handed_on(&values_of(values)),
            Role::With { record, values, .. } => {
                [here(&[*record]), handed_on(&values_of(values))].concat()
            }
            role @ (Role::Match { value, .. } | Role::Fade { value, .. }) => {
                match self.bodies[body].branches.get(&node) {
                    None => {
                        let time = match role {
                            Role::Fade { time, .. } => *time,
                            _ => None,
                        };
                        handed_on(&[*value].into_iter().chain(time).collect::<Vec<_>>())
                    }
                    Some(branches) => {
                        let expressions = branches.iter().map(|branch| branch.expression);
                        here(&expressions.collect::<Vec<_>>())
                    }
                }
            }
            Role::Select(args) => here(args),
            Role::Texel { raster, place, .. } => here(&[*raster, *place]),
            Role::List(items) if self.fed.is_some() => here(items),
            Role::Operation { args, options, .. } => {
                let options = options.iter().map(|&(_, value)| value);
                here(&args.iter().copied().chain(options).collect::<Vec<_>>())
            }
            Role::ForEach { pairs, .. } => {
                let lists: Vec<usize> = pairs.iter().map(|&(_, list)| list).collect();
                let held = lists.iter().map(|k| self.bodies[body].held.get(k));
                let gaps: Vec<bool> = held.map(|of| of.is_some_and(Held::has_gaps)).collect();
                match gaps.contains(&true) {
                    // It does not come to all elements of the others.
                    true => {
                        let others = lists.iter().zip(gaps).filter(|&(_, gaps)| !gaps);
                        let others: Vec<usize> = others.map(|(&k, _)| k).collect();
                        [here(&lists), handed_on(&others)].concat()
                    }
                    false => here(&lists),
                }
            }
            // It has no value where a name from outside has none that it reads anywhere (FAIL-02), also where no call comes
            // there. What a GPU body asks for it says before.
            Role::Fn { .. } if self.fed.is_some() => {
                let captured = self.walk.scoped.captures(node);
                let there = captured.filter_map(|k| match self.owner(body, k) {
                    Around::Body(owner) => Some((owner, k)),
                    Around::Outside(..) => None,
                });
                there.collect()
            }
            Role::SizeOf(of) | Role::Rel(of) | Role::Is { value: of, .. } => here(&[*of]),
            Role::Sides(sides) => here(sides),
            // It is asked for as a whole.
            Role::Timed(_) if self.goes_by_the_clock(node) => Vec::new(),
            Role::Timed(_) | Role::Make(_) => here(self.walk.arguments(node)),
            Role::Send { value, .. } if self.fed.is_some() => here(&[*value]),
            // Also in a tick that does not read its start value: the kernel should be the same.
            Role::Read(read) => here(self.walk.scoped.outside.reads[*read].init.as_slice()),
            Role::Look { .. } => here(&self.walk.look(node).nodes().collect::<Vec<_>>()),
            Role::Reads(reading) => self.before_a_track(at, reading),
            Role::Stateful { args, .. } => here(args),
            Role::EveryWhen {
                condition,
                body: last,
                ..
            } => {
                let mut nodes = vec![*condition];
                nodes.extend(last.last());
                here(&nodes)
            }
            Role::Prev {
                target,
                start: Some(start),
                delay: None,
            } => {
                // What stands behind `:resize` in every tick where a cell stands in it, else only where a raster is converted.
                let how = self.walk.resize_of(node);
                let mut asks = how.is_some_and(|how| self.walk.scoped.eager[how]);
                let mut nodes = Vec::new();
                match *target {
                    // The start value only where a value is missing, and where it says in which size a raster is read.
                    Target::Name(used) => match self.cell_owner(body, used) {
                        (Around::Outside(instance, lane), name) => {
                            let (from, begins) = self.begins(body);
                            let waits = self.whether(Question::waits(from, used), begins);
                            let waits = waits == Ok(true);
                            let starts = Question::starts(from, used);
                            if waits || self.whether(starts, begins) == Ok(true) {
                                nodes.push(*start);
                            }
                            let begun = self.held((body, *start)).filter(|_| waits);
                            let at = (instance, name, lane, self.path_behind(used));
                            asks |= begun.is_some_and(|begun| self.converts(at, &begun));
                        }
                        _ => nodes.push(*start),
                    },
                    Target::Expression(of) | Target::Unsaid(of) => nodes.extend([of, *start]),
                }
                nodes.extend(how.filter(|_| asks));
                here(&nodes)
            }
            _ => Vec::new(),
        }
    }

    /// Where the cell of a name lies, and the name.
    fn cell_owner(&self, body: usize, used: usize) -> (Around, usize) {
        let name = self.name_of(used);
        (self.owner(body, name), name)
    }

    /// The name whose cell a `prev` reads here.
    pub(super) fn name_of(&self, used: usize) -> usize {
        self.walk.scoped.bindings[self.walk.scoped.uses[used].binding].name
    }

    /// The path of the fields that stands behind the name where it is used.
    pub(super) fn path_behind(&self, used: usize) -> &'t str {
        let path = self.leaf(self.walk.scoped.uses[used].node);
        path.split_once('.').map_or("", |(_, fields)| fields)
    }

    /// The cell of this name in an instance outside the delegate, where it holds a value in this lane.
    pub(super) fn cell(&self, instance: usize, name: usize, lane: usize) -> Option<&'w Column> {
        let cells = &self.walk.beside().cells;
        let cell = cells.values.get(&(instance, name)).map(|cell| &**cell);
        // An element of a `for-each` that is new has no lane there yet.
        cell.filter(|cell| cell.active.get(lane) == Some(&true))
    }

    /// Whether a `prev` that reads this cell behind this path needs its start value: where it holds nothing in this lane
    /// (PREV-06), or a part of what is read was never finite in it (FINITE-13).
    pub(super) fn starts(&self, at: At, lane: usize, path: &str) -> Result<bool, &'static str> {
        let (instance, name) = at;
        match self.cell(instance, name, lane) {
            None => Ok(true),
            Some(_) if !self.walk.beside().cells.partly.contains(&at) => Ok(false),
            Some(cell) => {
                let (held, lane) = self.walk.beside().in_a_lane(&cell.data, lane, path)?;
                self.waits(at, &held.pick(&[lane]))
            }
        }
    }

    /// What such a cell holds, or the field that this path reads of it, of this type; none where it
    /// holds nothing.
    pub(super) fn in_the_cell(
        &mut self,
        (instance, name, lane, path): Place<'t>,
        of: Type<'t>,
    ) -> Result<Option<Held>, &'static str> {
        let Some(cell) = self.cell(instance, name, lane) else {
            return Ok(None);
        };
        let (data, lane) = self.walk.beside().in_a_lane(&cell.data, lane, path)?;
        self.held_outside(&data, lane, of).map(Some)
    }

    /// What a node gives, as the walk holds it: outside a GPU body a value on the GPU has the format of its
    /// colours (RASTER-50).
    fn in_its_format(&mut self, at: At, held: Held) -> Result<Held, &'static str> {
        let of = self.walk.typed.gpu_values.get(&at.1);
        let Some(of) = of.filter(|_| !self.is_on_the_gpu) else {
            return Ok(held);
        };
        match self.stands_for(at.0, of) {
            Declared::Raster(Dimensions::Zero, _) => self.in_format(&held),
            _ => Ok(held),
        }
    }

    /// The text shows that no value on the GPU lies in what a `changed?` compares (NR-121).
    fn can_be_compared(&self, body: usize, id: usize) -> Result<(), &'static str> {
        let Some(compared) = self.walk.typed.compared.get(&id) else {
            return Ok(());
        };
        if self.is_on_the_gpu && compared.made_there {
            return Ok(());
        }
        match self.stands_for(body, &compared.of) {
            // The body reads it as its number (GPU-79).
            Declared::Raster(Dimensions::Zero, _) if self.is_on_the_gpu => Ok(()),
            of if of.is_of_plain_parts(&self.walk.scoped.types) => Ok(()),
            _ => Err(NO_KERNEL),
        }
    }

    /// What the node gives. None where it is a call whose body was not written out yet, or a `match`
    /// whose branches were not known; now it is begun.
    fn give(&mut self, at: At) -> Result<Option<Held>, &'static str> {
        let (body, node) = at;
        let (scoped, typed) = (self.walk.scoped, self.walk.typed);
        if let Some(making) = self.making.remove(&at) {
            let Some(held) = self.go(at, making)? else {
                return Ok(None);
            };
            return self.looped(at, held).map(Some);
        }
        if let Some(unrolled) = self.unrolled.remove(&at) {
            let Some(held) = self.go_on_unrolled(at, unrolled)? else {
                return Ok(None);
            };
            return self.looped(at, held).map(Some);
        }
        if let Some(list) = node.checked_sub(self.walk.tree.nodes().len()) {
            let list = self.given((body, list));
            return self.all_elements(at, &list);
        }
        if typed.stays.of[node] == Stay::Moves {
            let is_slower = self.slower(at).is_some();
            self.asked.get_mut().moves.push((node, is_slower));
            self.walk.beside().note_what_moves(node, is_slower);
        }
        if let Some(node) = self.is_of_the_time_alone(at) {
            return self.of_the_time(node).map(Some);
        }
        if typed.uncovered.contains(&node) {
            // It has no value where no branch fits, and no step says that.
            return Err(NO_KERNEL);
        }
        if self.fed.is_some() {
            self.can_be_in_a_sample(at)?;
        }
        let held = match &scoped.roles[node] {
            Role::Nothing if self.fed.is_some() => self.value(Step::Literal(Scalar::Bool(true)))?,
            Role::Send { value, goal } if self.fed.is_some() => self.sends(at, *value, *goal)?,
            Role::Literal => {
                let literal = literal(self.leaf(node), typed.floats[node], [true].into());
                match self.scalar(&literal.data, 0) {
                    Some((what, value)) => Held {
                        what,
                        step: Some(self.push(Step::Literal(value))?),
                    },
                    None => Held::the_same(literal.data),
                }
            }
            Role::Operator(op) => self.operator_at(at, *op, self.walk.arguments(node))?,
            Role::Named { op, args, .. } => self.operator_at(at, *op, args)?,
            Role::Constant(x) => self.value(Step::Literal(Scalar::Float(*x)))?,
            Role::Name(used) => self.read(body, *used, Some(node))?,
            Role::Param => {
                let default = scoped.default_of(node).expect("it has one");
                self.given((body, default))
            }
            Role::Body { bound, body: last } => {
                let (&last, others) = last.split_last().expect("a body has an expression");
                let mut eager = self.steps_of(body, &self.eager(bound));
                if self.fed.is_some() {
                    eager.extend(self.steps_of(body, others));
                }
                self.with(self.given((body, last)), eager)?
            }
            // What state it takes away, a cell in it asks.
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
            Role::Fade {
                value,
                time: Some(time),
                branches,
                ..
            } => {
                let Some(taken) = self.bodies[body].branches.get(&node).cloned() else {
                    let given = [value, time].map(|&k| self.given((body, k)));
                    let Some(taken) = self.fades(at, [&given[0], &given[1]], branches)? else {
                        return Ok(Some(What::Unknown.into()));
                    };
                    self.bodies[body].branches.insert(node, taken);
                    return Ok(None);
                };
                let mean = self.mean_of_the_branches(at, &taken)?;
                let also = self.steps_of(body, &[*value, *time]);
                self.with(mean, also)?
            }
            Role::Fade {
                value,
                time: None,
                branches,
                ..
            } if let Some(weights) = self.weights_there(*value) => {
                let Some(taken) = self.bodies[body].branches.get(&node).cloned() else {
                    let Some(taken) = self.fades_by_a_cue(at, *value, weights, branches)? else {
                        return Ok(Some(What::Unknown.into()));
                    };
                    self.bodies[body].branches.insert(node, taken);
                    return Ok(None);
                };
                let mean = self.mean_of_the_branches(at, &taken)?;
                let also = self.steps_of(body, &[*value]);
                self.with(mean, also)?
            }
            // Else an `xfade` without a `:time` gives the value of one branch (FADE-06, FADE-17).
            Role::Match { value, branches }
            | Role::Fade {
                value, branches, ..
            } => {
                let steps = self.steps_of(body, &[*value]);
                let Some(taken) = self.bodies[body].branches.get(&node).cloned() else {
                    let still = match scoped.roles[node] {
                        Role::Fade { .. } => self.still_by_a_cue(*value)?,
                        _ => None,
                    };
                    let value = still.unwrap_or_else(|| self.given((body, *value)));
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
                for Branch {
                    fits, expression, ..
                } in taken
                {
                    let fits = fits.expect("another branch comes after it");
                    let branch = self.given((body, expression));
                    held = self.either(fits, &branch, &held)?;
                }
                self.with(held, steps)?
            }
            // Both sides are computed (RASTER-36).
            Role::Select(args) => {
                let args = args.map(|k| self.given((body, k)));
                no_raster(&args)?;
                self.selected(&args)?
            }
            Role::Record { of, values, .. } => {
                let names = Arc::clone(&scoped.types[*of].names);
                let values = values_of(values);
                let fields = values.iter().map(|&value| self.given((body, value)));
                let fields = fields.collect();
                let made = self.record(names, fields)?;
                self.with(made, self.steps_of_elements(body, &values))?
            }
            Role::Case { of, case, parts } => {
                let payload = parts.iter().map(|&part| self.given((body, part)));
                let payload = payload.collect();
                let made = self.case_of(*of, *case, payload)?;
                self.with(made, self.steps_of_elements(body, parts))?
            }
            Role::Generic { of, args } => {
                let steps = match self.fed.is_some() {
                    true => self.steps_of(body, args),
                    false => self.steps_of_elements(body, args),
                };
                let args: Vec<Held> = args.iter().map(|&arg| self.given((body, arg))).collect();
                let given = match (of, &args[..]) {
                    (Generic::OrElse, [option, otherwise]) => self.or_else(option, otherwise)?,
                    (Generic::Pair, _) => self.record(Names::of_a_pair(), args)?,
                    (Generic::IsNone, [option]) => self.is_of(option, NONE)?,
                    (Generic::At(edge), [list, place]) if self.fed.is_some() => {
                        let item = self.item_at(list, place, *edge)?;
                        self.item_or_none(item)?
                    }
                    (Generic::First | Generic::Last, [list]) if self.fed.is_some() => {
                        self.item_at_an_end(list, *of == Generic::Last)?
                    }
                    (Generic::Contains, [list, wanted]) if self.fed.is_some() => {
                        self.is_an_item(list, wanted)?
                    }
                    (Generic::At(edge), [list, place]) => {
                        match self.element_of(list, place, *edge)? {
                            Some((held, is_there)) => self.option_of(held, is_there)?,
                            None => What::Unknown.into(),
                        }
                    }
                    (Generic::Contains, [list, wanted]) => {
                        match self.contains(at, [list, wanted])? {
                            Some(held) => held,
                            None => return Ok(None),
                        }
                    }
                    _ => match of.case() {
                        Some((of, case)) => self.case_of(scoped.built_in(of), case, args)?,
                        // The functions over lists and maps.
                        None => return Err(NO_KERNEL),
                    },
                };
                self.with(given, steps)?
            }
            Role::List(items) if self.fed.is_some() => {
                let items = items.iter().map(|&item| self.given((body, item)));
                self.written_items(items.collect())?
            }
            Role::Empty(_) if self.fed.is_some() => self.items(Vec::new())?,
            Role::Is { value, case } => {
                let value = self.given((body, *value));
                let (_, case) = case.expect("the engine stops at a case that nobody knows");
                self.is_of(&value, case)?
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
                        let names = Arc::clone(&of.names);
                        let changed = self.record(names, fields)?;
                        let elements = self.steps_of_elements(body, &values_of(values));
                        self.with(changed, held.step.into_iter().chain(elements))?
                    }
                    // What stands for the element of a list that has none.
                    _ => return Err(NO_KERNEL),
                }
            }
            Role::Vector { of, parts } => {
                let parts = parts.iter().map(|&part| self.given((body, part)));
                let parts = parts.collect();
                self.vector(*of, parts)?
            }
            Role::Texel {
                raster,
                place,
                edge,
                filter,
            } => {
                let [raster, place] = [raster, place].map(|&k| self.given((body, k)));
                let how = Reading::of(*edge, *filter).ok_or(NO_KERNEL)?;
                let read = self.reading(&raster, &place, how)?;
                self.with(read, raster.step.into_iter().chain(place.step))?
            }
            Role::Operation { of, args, options } => {
                let args: Vec<Held> = args.iter().map(|&arg| self.given((body, arg))).collect();
                let option = options.first().map(|&(_, value)| self.given((body, value)));
                // No sample has an event, and those are counted in the ticks (PORT-05).
                let is_a_list = !args.first().is_some_and(shows_events) || *of != Operation::Count;
                let held = match self.fed.is_some() && is_a_list {
                    true => self.operation_in_a_sample(at, *of, &args, option)?,
                    false => self.operation(at, *of, &args, option)?,
                };
                let Some(held) = held else {
                    return Ok(None);
                };
                self.looped(at, held)?
            }
            Role::ForEach { pairs, wrap, .. } => {
                let nodes: Vec<usize> = pairs.iter().map(|&(_, list)| list).collect();
                let lists: Vec<Held> = nodes.iter().map(|&k| self.given((body, k))).collect();
                if self.fed.is_some() {
                    return self.each_in_a_sample(at, &lists, *wrap);
                }
                let held = self.each_of(at, &lists, *wrap)?;
                let also = self.steps_of(body, &nodes);
                self.with(held, also)?
            }
            Role::Make(maker) => {
                let args = self.walk.arguments(node).iter();
                let args: Vec<Held> = args.map(|&arg| self.given((body, arg))).collect();
                self.made(at, *maker, &args)?
            }
            Role::Read(read) => self.read_a_port(at, *read)?,
            Role::Look { .. } => self.looked_at(at)?,
            Role::Silence => self.silent_in_a_sample()?,
            Role::Reads(reading) if !reading.clips.is_empty() => {
                return self.reads_the_clips(at, reading);
            }
            Role::Reads(reading) => self.reads_a_timeline(at, reading)?,
            Role::Fired(read) => self.fired(at, *read)?,
            Role::Merge(args) => {
                let args: Vec<Held> = args.iter().map(|&arg| self.given((body, arg))).collect();
                self.merge(&args)?
            }
            Role::SizeOf(raster) => {
                let raster = self.given((body, *raster));
                let size = match &raster.what {
                    What::Raster(number) => {
                        Held::the_same(Data::Size(vec![self.size_of_image(*number)]))
                    }
                    What::Unknown => What::Unknown.into(),
                    _ => What::Other.into(),
                };
                self.with(size, raster.step)?
            }
            Role::Rel(k) => self.size(body, &[*k])?,
            Role::Sides(sides) => self.size(body, sides)?,
            Role::Timed(_) if self.goes_by_the_clock(node) => {
                let (from, begins) = self.begins(body);
                let held = self.ask(Question::clock(from, node), begins)?;
                held.expect("it gives something")
            }
            Role::Timed(timed) => {
                let args = self.walk.arguments(node).iter();
                let args: Vec<Held> = args.map(|&arg| self.given((body, arg))).collect();
                match self.hang_on_a_sample(&args) {
                    true => self.timed_in_words(*timed, &args)?,
                    false => self.computed_before(&args, &mut |_, args| {
                        Ok(time::apply(*timed, args, &[true]))
                    })?,
                }
            }
            Role::Moment(moment) => self.moment(at, *moment)?,
            Role::Status { of, status } => {
                let data = Data::of(&self.walk.now().status(*of, *status)?, 1, &scoped.types);
                self.held_outside(&data, 0, Type::Unknown)?
            }
            Role::Fn { branch, reader, .. } => {
                let code = (node, Types::default());
                What::Function(self.inside(at, code, (*branch, *reader))).into()
            }
            Role::Bare {
                defop,
                branch,
                reader,
                ..
            } => {
                let code = self.code_of_an_operator(body, node, *defop)?;
                What::Function(self.inside(at, code, (*branch, *reader))).into()
            }
            Role::Apply(used) => {
                let function = self.read(body, *used, None)?;
                match function.what {
                    What::Function(callee) => {
                        return self.called(at, callee, function.step, self.walk.arguments(node));
                    }
                    What::Unknown => function,
                    _ => return Err(NO_KERNEL),
                }
            }
            Role::Call {
                defop,
                args,
                branch,
                reader,
                ..
            } => {
                let code = self.code_of_an_operator(body, node, *defop)?;
                let callee = self.inside(at, code, (*branch, *reader));
                if typed.lifted.contains(&node) {
                    let written = self.written(args).into_iter();
                    no_raster(&written.map(|k| self.given((body, k))).collect::<Vec<_>>())?;
                }
                return self.called(at, callee, None, args);
            }
            Role::Prev {
                target,
                start: Some(start),
                delay: None,
            } => {
                let how = self.walk.resize_of(node);
                let runs = how.is_some_and(|how| self.walk.scoped.eager[how]);
                let how = how.and_then(|how| self.held((body, how)));
                let read = match *target {
                    Target::Name(used) => match self.cell_owner(body, used) {
                        (Around::Body(owner), name) => {
                            let start = self.given((body, *start));
                            self.looks_back((owner, name), self.path_behind(used), &start)?
                        }
                        (Around::Outside(instance, lane), name) => {
                            let (from, begins) = self.begins(body);
                            if self.whether(Question::waits(from, used), begins)? {
                                let at = (instance, name, lane, self.path_behind(used));
                                let start = self.given((body, *start));
                                let of = self.type_of(node);
                                let given = (&start, how.as_ref());
                                let asks = [
                                    Question::starts(from, used),
                                    Question::cell(from, used, node),
                                ];
                                let asks = (asks, begins);
                                let read = self.reads_after_a_swap(node, at, of, given, asks)?;
                                self.with(read, start.step)?
                            } else {
                                let waits = self.whether(Question::starts(from, used), begins)?;
                                let start = waits.then(|| self.given((body, *start)));
                                let cell = Question::cell(from, used, node);
                                match (self.ask(cell, begins)?, start) {
                                    (Some(held), Some(start)) => self.filled(&held, &start)?,
                                    (Some(held), None) => held,
                                    (None, start) => {
                                        let start = start.expect("else the cell holds a value");
                                        self.as_the_guard_has_it(&start)?
                                    }
                                }
                            }
                        }
                    },
                    Target::Expression(of) | Target::Unsaid(of) => {
                        let [of, start] = [of, *start].map(|k| self.given((body, k)));
                        let last = self.looks_back(at, "", &start)?;
                        self.with(last, of.step)?
                    }
                };
                let also = how.filter(|_| runs).and_then(|how| how.step);
                self.with(read, also)?
            }
            Role::EveryWhen {
                condition,
                body: last,
                ..
            } => {
                let last = *last.last().expect("a body has an expression");
                let [condition, value] = [*condition, last].map(|k| self.given((body, k)));
                self.every_when(at, &condition, &value)?
            }
            Role::Pulse { every, first } => self.pulse(at, *every, *first)?,
            Role::Stateful { of, args, .. } => {
                if of.compares_any_value() {
                    self.can_be_compared(body, args[0])?;
                }
                let args: Vec<Held> = args.iter().map(|&k| self.given((body, k))).collect();
                self.stateful(at, *of, &args)?
            }
            Role::Entered { branch, reader } => match self.context(body, *branch, *reader) {
                Entered::In(context, reader) => self.entered(context, reader)?,
                Entered::Outside(context) => {
                    let entered = match context {
                        [_, Some((reader, lane))] => self.walk.now().since[&reader][lane],
                        [Some((branch, lane)), None] => self.walk.now().entering[&branch][lane],
                        // True in the first tick (ENTER-03).
                        [None, None] => !self.walk.now().cells.ran(),
                    };
                    self.outside(Scalar::Bool(entered))?
                }
                Entered::Inside => return Err(NO_KERNEL),
            },
            _ => return Err(NO_KERNEL),
        };
        Ok(Some(held))
    }

    /// An operation over these arguments and the value of its option. None where it is a loop that waits
    /// for a body.
    pub(super) fn operation(
        &mut self,
        at: At,
        of: Operation,
        args: &[Held],
        option: Option<Held>,
    ) -> Result<Option<Held>, &'static str> {
        let (_, node) = at;
        let number = |held: &Option<Held>| match held {
            Some(held) => self.number(held).map(Some),
            None => Ok(None),
        };
        match (of, args) {
            (Operation::Range, [n]) => {
                let (n, most) = (self.number(n)?, number(&option)?);
                self.range(n, most).map(Some)
            }
            (Operation::Bounded, [list, most]) => {
                let most = self.number(most)?;
                self.bounded(list, most).map(Some)
            }
            (Operation::Filter, [list, keep]) => self.filtered(list, keep).map(Some),
            (Operation::Fold, [first, list, step]) => self.fold(at, [first, list, step]),
            (Operation::Iterate, [first, n, step]) => {
                let (n, most) = (self.number(n)?, number(&option)?);
                let most = self.at_most(n, most)?;
                self.iterate(at, [first, step], None, most)
            }
            (Operation::IterateUntil, [first, step, done]) => {
                let most = number(&option)?.ok_or(NO_KERNEL)?;
                self.iterate(at, [first, step], Some(done), most)
            }
            (Operation::Count, [events]) if shows_events(events) => {
                self.counted(events.clone()).map(Some)
            }
            (of, [raster, ..]) if of.is_aggregate() => {
                if !matches!(raster.what, What::List(_)) {
                    return self.aggregate(node, of, raster).map(Some);
                }
                // The first value of its loop has the type of the elements.
                if self.walk.typed.open_aggregates.contains(&node) {
                    return Err(NO_KERNEL);
                }
                let float = self.walk.typed.floats[node];
                if of == Operation::Count
                    && let Some(length) = self.count_of(raster)?
                {
                    return Ok(Some(length));
                }
                let over_nothing = match option {
                    Some(otherwise) => OverNothing::Else(otherwise),
                    None if self.walk.typed.sums_of_anything.contains(&node) => OverNothing::Stop,
                    None => OverNothing::Zero,
                };
                self.aggregate_of(at, of, raster, float, over_nothing)
            }
            _ => Err(NO_KERNEL),
        }
    }

    /// This case of an enum, with its payload.
    fn case_of(
        &mut self,
        of: usize,
        case: usize,
        payload: Vec<Held>,
    ) -> Result<Held, &'static str> {
        let number = self.push(Step::Literal(number_of(case)))?;
        let names = &self.walk.scoped.types[of].names;
        self.case(names, number, vec![(case, payload)])
    }

    /// A `Some` with this value where the condition holds, else a `None`.
    fn option_of(&mut self, held: Held, is_there: usize) -> Result<Held, &'static str> {
        let [some, none] = [SOME, NONE].map(|case| self.push(Step::Literal(number_of(case))));
        let case = self.push(Step::If(is_there, some?, none?))?;
        let names = &self.walk.scoped.types[self.walk.scoped.option].names;
        self.case(names, case, vec![(SOME, vec![held]), (NONE, Vec::new())])
    }

    /// The same in a sample; none where the list has no element.
    pub(super) fn item_or_none(
        &mut self,
        item: Option<(Held, usize)>,
    ) -> Result<Held, &'static str> {
        if let Some((held, is_there)) = item {
            return self.option_of(held, is_there);
        }
        let none = self.push(Step::Literal(number_of(NONE)))?;
        let names = &self.walk.scoped.types[self.walk.scoped.option].names;
        self.case(names, none, vec![(NONE, Vec::new())])
    }

    /// What is in a `Some`, else the other value (LIB-45). Both are computed.
    fn or_else(&mut self, option: &Held, otherwise: &Held) -> Result<Held, &'static str> {
        let held = match &option.what {
            What::Unknown => return Ok(What::Unknown.into()),
            What::Case(of) => match of.payload(SOME) {
                None => otherwise.clone(),
                Some(held) if of.payloads.len() == 1 => held[0].clone(),
                Some(held) => {
                    let is_there = self.is_the_case(of.case, SOME)?;
                    self.either(is_there, &held[0], otherwise)?
                }
            },
            _ => return Err(NO_KERNEL),
        };
        self.with(held, option.step.into_iter().chain(otherwise.step))
    }

    /// Whether a value is of this case (LIB-56).
    fn is_of(&mut self, value: &Held, case: usize) -> Result<Held, &'static str> {
        let of = match &value.what {
            What::Unknown => return Ok(What::Unknown.into()),
            What::Case(of) => of,
            _ => return Err(NO_KERNEL),
        };
        let is_one = match of.payload(case) {
            None => self.push(Step::Literal(Scalar::Bool(false)))?,
            Some(_) if of.payloads.len() == 1 => self.push(Step::Literal(Scalar::Bool(true)))?,
            Some(_) => self.is_the_case(of.case, case)?,
        };
        self.with(Held::of_step(is_one), value.step)
    }

    /// One of two values by a condition, both computed (RASTER-36).
    fn selected(&mut self, args: &[Held]) -> Result<Held, &'static str> {
        let [condition, a, b] = args else {
            unreachable!("a select has three arguments")
        };
        let condition = self.number(condition)?;
        let held = self.either(condition, a, b)?;
        self.with(held, a.step.into_iter().chain(b.step))
    }

    /// The value of a node that had a loop or waited for a body, with all that its arguments compute.
    fn looped(&mut self, (body, node): At, held: Held) -> Result<Held, &'static str> {
        let all: Vec<usize> = match self.walk.scoped.roles.get(node) {
            Some(Role::Operation { args, options, .. }) => {
                let options = options.iter().map(|&(_, value)| value);
                args.iter().copied().chain(options).collect()
            }
            Some(Role::Operator(_)) => self.walk.arguments(node).to_vec(),
            Some(Role::Named { args, .. }) => args.clone(),
            Some(Role::Select(args)) => args.to_vec(),
            Some(Role::Call { args, .. }) => self.written(args),
            Some(Role::Texel { raster, place, .. }) => vec![*raster, *place],
            _ => return Ok(held),
        };
        let also = self.steps_of(body, &all);
        self.with(held, also)
    }

    /// The number of the node that stands for all elements of the list which this node gives.
    fn elements_of(&self, node: usize) -> usize {
        self.walk.tree.nodes().len() + node
    }

    /// The body of a `for-each` for these elements and, where it has a name for it, their place.
    pub(super) fn body_of_each(
        &mut self,
        (body, node): At,
        given: Vec<Held>,
    ) -> Result<usize, &'static str> {
        let of = Callee {
            base: node,
            types: Arc::default(),
            around: Around::Body(body),
            entered: self.bodies[body].entered,
            slower: self.slower((body, node)),
            call: None,
            from: From::Here,
        };
        self.body(of, given)
    }

    /// Whether a `for-each` has a name for the place, and the expression of its key.
    pub(super) fn index_and_key(&self, (_, node): At) -> (bool, Option<usize>) {
        match &self.walk.scoped.roles[node] {
            Role::ForEach { index, key, .. } => (index.is_some(), *key),
            _ => unreachable!("the node is a for-each"),
        }
    }

    /// One more raster from outside, and its number.
    pub(super) fn raster(&mut self, raster: Raster) -> usize {
        self.raster_comes();
        self.rasters.push(raster);
        self.rasters.len() - 1
    }

    /// The kind of the texels of this raster, and in how many directions they lie.
    pub(super) fn look_of(&self, raster: usize) -> (Option<kernel::Kind>, usize) {
        let raster = &self.rasters[raster];
        (raster.texels().kind(), raster.size.sides().len())
    }

    pub(super) fn shape_of_image(&self, image: usize) -> Arc<Shape> {
        Arc::clone(&self.images[image].shape)
    }

    /// What this value from outside is, and not only its kind.
    pub(super) fn outside_of(&self, value: usize) -> Scalar {
        self.is_exact(value);
        self.outside[value]
    }

    /// How many parts it has looked at.
    pub(super) fn parts(&self) -> usize {
        self.parts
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
            let mut also = self.steps_of(body, &self.written(args));
            let owed = self.bodies[callee].owed.iter();
            let defaults = owed.filter_map(|&param| self.walk.scoped.default_of(param));
            also.extend(self.steps_of(callee, &defaults.collect::<Vec<_>>()));
            also.extend(function);
            return self.with(result, also).map(Some);
        }
        let is_default = |k| self.walk.scoped.is_default(k);
        let given = args
            .iter()
            .map(|&k| (!is_default(k)).then(|| self.given((body, k))));
        let given = given.collect();
        // The bare name of an operator is the call of it, wherever its value is called (RAND-11).
        let call = of.call.or(Some(Caller::Body((body, node))));
        let callee = self.body_of_a_call(Callee { call, ..of }, given)?;
        // The value of a `fn` has no state (FN-02).
        if let Role::Call { .. } = self.walk.scoped.roles[node] {
            self.bodies[callee].state = self.state_of_a_call((body, node));
        }
        self.bodies[body].called.insert(node, callee);
        Ok(None)
    }

    /// The steps of these nodes, and those of the elements of a list that is handed on.
    fn steps_of(&self, body: usize, nodes: &[usize]) -> Vec<usize> {
        let steps = nodes.iter().filter_map(|&k| self.given((body, k)).step);
        let elements = self.steps_of_elements(body, nodes);
        steps.chain(elements).collect()
    }

    /// Of these nodes those of the elements alone: a value with parts has the steps of the others.
    fn steps_of_elements(&self, body: usize, nodes: &[usize]) -> Vec<usize> {
        let elements = nodes.iter().map(|&k| (body, self.elements_of(k)));
        elements.filter_map(|at| self.held(at)?.step).collect()
    }

    /// The context of what stands in this branch of an `if` and in the body of this `every-when`, as
    /// `Walk::context`.
    fn context(&self, body: usize, branch: Option<usize>, reader: Option<usize>) -> Entered {
        let own = |node: usize| match self.owner(body, node) {
            Around::Body(owner) => Some((owner, node)),
            Around::Outside(..) => None,
        };
        match (branch, self.bodies[body].entered, reader) {
            (Some(branch), _, reader) => match own(branch) {
                Some(context) => Entered::In(context, reader.and_then(own)),
                None => Entered::Inside,
            },
            (None, entered, None) => entered,
            (None, Entered::In(context, _), Some(reader)) => Entered::In(context, own(reader)),
            _ => Entered::Inside,
        }
    }

    /// A function that stands at this node, in this branch of an `if` and this `every-when` there.
    pub(super) fn inside(
        &self,
        at: At,
        (base, types): (usize, Types),
        (branch, reader): (Option<usize>, Option<usize>),
    ) -> Callee {
        let (body, node) = at;
        let is_a_name = matches!(self.walk.scoped.roles[node], Role::Bare { .. });
        Callee {
            base,
            types: Arc::new(types),
            around: Around::Body(body),
            entered: self.context(body, branch, reader),
            slower: self.slower(at),
            call: is_a_name.then_some(Caller::Body(at)),
            from: From::Here,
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
    pub(super) fn stands_for(&self, mut body: usize, of: &Declared) -> Declared {
        let variable = match of {
            Declared::Variable(variable) => variable,
            _ => return of.with_args(|part| self.stands_for(body, part)),
        };
        loop {
            if let Some(of) = self.bodies[body].types.get(*variable) {
                return of.clone();
            }
            match self.bodies[body].around {
                Around::Body(around) => body = around,
                Around::Outside(instance, _) => return self.walk.beside().stands_for(instance, of),
            }
        }
    }

    /// Of the arguments of a call those that it names: a default stands in the body of the operator.
    fn written(&self, args: &[usize]) -> Vec<usize> {
        let args = args.iter().copied();
        args.filter(|&k| !self.walk.scoped.is_default(k)).collect()
    }

    /// The body of a function with these values of its parameters, and its number.
    pub(super) fn body(&mut self, of: Callee, given: Vec<Held>) -> Result<usize, &'static str> {
        self.body_of_a_call(of, given.into_iter().map(Some).collect())
    }

    /// The same where a call leaves some of them out.
    fn body_of_a_call(
        &mut self,
        of: Callee,
        given: Vec<Option<Held>>,
    ) -> Result<usize, &'static str> {
        if self.bodies.len() >= self.most {
            return Err(self.too_large());
        }
        self.is_written_out(of.base)?;
        let params = self.walk.params(of.base);
        let held = params.iter().copied().zip(given);
        let held: BTreeMap<usize, Held> = held.filter_map(|(k, of)| Some((k, of?))).collect();
        let is_owed = |param: &usize| {
            !held.contains_key(param) && self.walk.scoped.default_of(*param).is_some()
        };
        let owed = params.iter().copied().filter(is_owed).collect();
        let is_an_operator = matches!(self.walk.scoped.roles[of.base], Role::Defop(_));
        self.bodies.push(Body {
            code: of.base..self.walk.scoped.ends[of.base],
            is_main: false,
            types: of.types,
            around: of.around,
            from: of.from,
            entered: of.entered,
            slower: of.slower,
            call: of.call.filter(|_| is_an_operator),
            state: None,
            held,
            owed,
            called: BTreeMap::new(),
            branches: BTreeMap::new(),
            round: self.round,
            called_at: self.node,
            times: self.times,
        });
        Ok(self.bodies.len() - 1)
    }

    /// The last expression of a body.
    pub(super) fn result_of(&self, body: usize) -> At {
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
    pub(super) fn owner(&self, mut body: usize, node: usize) -> Around {
        loop {
            // The function itself stands around its code.
            if self.bodies[body].holds(node) && node < self.bodies[body].code.end {
                return Around::Body(body);
            }
            match self.bodies[body].around {
                Around::Body(around) => body = around,
                Around::Outside(instance, lane) => {
                    let (owner, lane) = self.walk.stands_in((instance, lane), node);
                    return Around::Outside(owner, lane);
                }
            }
        }
    }

    /// The function outside in which this body stands, and the instance and the lane of what is around that.
    pub(super) fn begins(&self, mut body: usize) -> (From, (usize, usize)) {
        loop {
            let of = &self.bodies[body];
            match of.around {
                Around::Body(around) => body = around,
                Around::Outside(instance, lane) => return (of.from, (instance, lane)),
            }
        }
    }

    /// What a name gives, or where a field path that begins with it stands at this node, this field.
    fn read(&mut self, body: usize, used: usize, at: Option<usize>) -> Result<Held, &'static str> {
        let expression = self.walk.expression(used);
        if let Around::Body(owner) = self.owner(body, expression) {
            let shown = self.shown((owner, expression))?;
            return self.field(shown, self.walk.path_at(at));
        }
        let (from, begins) = self.begins(body);
        let held = self.ask(Question::name(from, expression, at), begins)?;
        Ok(held.expect("a name gives something, or stands for what it will"))
    }

    /// The same for one that stands outside the delegate, in this lane of the instance.
    pub(super) fn read_outside(
        &mut self,
        (instance, lane): (usize, usize),
        expression: usize,
        path: &'t str,
    ) -> Result<Held, &'static str> {
        let of = self.type_at(self.type_of(expression), path);
        let column = self.walk.beside().column((instance, expression));
        let Some(column) = column.filter(|column| column.active[lane]) else {
            return self.not_there(self.only(instance, expression, lane), of);
        };
        let (field, there) = self.walk.beside().in_a_lane(&column.data, lane, path)?;
        let [steps, rasters] = [self.steps.len(), self.rasters.len()];
        let held = self.held_outside(&field, there, of)?;
        if self.walk.beside().opens.now() != 0 {
            let [steps, rasters] = [steps..self.steps.len(), rasters..self.rasters.len()];
            let task = self.only(instance, expression, lane);
            self.seen.push((task, steps, rasters));
        }
        Ok(held)
    }

    /// This expression in one lane of an instance on the CPU.
    fn only(&self, instance: usize, expression: usize, lane: usize) -> Task {
        let mut active = vec![false; self.walk.beside().frames[&instance].lanes()];
        active[lane] = true;
        Task {
            at: (instance, expression),
            active: active.into(),
        }
    }

    /// What stands for a value of this type from outside that is not computed yet: for a device, that needs
    /// all of them before, [`What::Unknown`].
    pub(super) fn not_there(&mut self, task: Task, of: Type<'t>) -> Result<Held, &'static str> {
        let role = &self.walk.scoped.roles[task.at.1];
        // A function comes about without anything being computed.
        if self.for_a_device || matches!(role, Role::Fn { .. }) {
            self.needs.push(task);
            return Ok(What::Unknown.into());
        }
        let any = self.any_outside(of)?.ok_or(NO_KERNEL)?;
        let held = self.held_outside(&any, 0, of)?;
        let mark = self.mark()?;
        self.missing.push(Missing {
            task,
            mark,
            always: false,
        });
        self.with_its_mark(&held, mark)
    }

    /// What one more step gives.
    pub(super) fn value(&mut self, step: Step) -> Result<Held, &'static str> {
        self.push(step).map(Held::of_step)
    }

    /// One more step, and its number.
    pub(super) fn push(&mut self, step: Step) -> Result<usize, &'static str> {
        let times = self.rounds[self.round].times;
        match self.is_spare {
            true => self.spare.push((self.steps.len(), times)),
            false => self.made = self.made.saturating_add(times),
        }
        if self.steps.len() - self.spare.len() >= self.most || self.makes_too_many() {
            return Err(self.too_large());
        }
        self.rounds[self.round].order.push(self.steps.len());
        let fact = self.fact_of(&step);
        // What a round computes hangs on the value that its loop leaves.
        if let Step::While(begin, _) | Step::Next(begin, _) = step {
            self.facts[begin].counts |= fact.counts;
        }
        self.facts.push(fact);
        self.origins.push(Origin::of(self.node, times));
        self.steps.push(step);
        Ok(self.steps.len() - 1)
    }
}

/// The names of the fields on a path; none on an empty one.
pub(super) fn fields_of(path: &str) -> impl Iterator<Item = &str> {
    path.split('.').filter(|name| !name.is_empty())
}

/// The expressions of the values that a record or a `with` gets.
fn values_of(values: &[(Option<usize>, usize)]) -> Vec<usize> {
    values.iter().map(|&(_, value)| value).collect()
}
