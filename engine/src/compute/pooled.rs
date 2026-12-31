//! The body of a `for-each` over a pool on the GPU (GPU-05) as a kernel, for a device that computes it
//! in the place of the CPU. The elements are the texels of a raster of one row, in the order of their
//! places, and what each of them has is a raster from outside.
//!
//! So is the state. It lies in the cells, as on the CPU ([`super::cells`]): the kernel gets what each of
//! them holds, with a `Bool` that says for which elements, and gives beside the value of the body what
//! the CPU writes down once it is there: what each cell holds from then on, where a `reset-when` has
//! taken state away, which branches ran, and where an `every-when` was due. An element that is new has
//! nothing in its cells, and the kernel is the same as for all others. So it stays the same while
//! elements come and go.
//!
//! What the CPU does not compute for an element writes nothing down there: what stands in a branch that
//! it does not take, or in a binding that nothing reads (INCR-01). The kernel computes all of it, and what
//! an element needs of that it knows of itself, as only that can stop the engine (IF-02). So each node that
//! writes something down gets a [`Step::Mark`] beside its value ([`Builder::marked`]), and a [`Note`] of the
//! kernel says which elements need it, and gives there what is written down.
//!
//! The CPU computes the body of a `for-each` in blocks from such a kernel, too ([`super::habit`] says when), also over a
//! list, which has a key where a pool has a place. There no value lies on the GPU, and what is not computed yet need not
//! be there before, as in a raster in blocks ([`super::blocks`]).

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::Range;
use std::slice;
use std::sync::Arc;

use super::cells::{Cells, Element, ElementKey, Key, is_new};
use super::collections::MOST_ELEMENTS;
use super::composed::Steps;
use super::each::{Arranged, Each};
use super::fading::{Kept, KeptByLane, Weights};
use super::held::{Agree, Held, What};
use super::instances::Types;
use super::kept::From;
use super::kernel::{Around, At, Builder, Callee, Entered, NO_KERNEL, Ready, Slower, fields_of};
use super::lifted::Texel;
use super::outside::Type;
use super::raster::InBlocks;
use super::samples::DEEPEST;
use super::stateful::covered;
use super::taken::is_finite;
use super::{Task, Walk, both, raster};
use crate::column::{Column, Data, Extent};
use crate::effect::Goal;
use crate::island::Lapse;
use crate::kernel::{Note, Scalar, Step};
use crate::library::Head;
use crate::op::Op;
use crate::scope::{Role, Target};
use crate::stateful::Stateful;
use crate::time::Moment;

/// The context of what stands on the top level of an island ([`super::renew::OUTERMOST`]).
pub(super) const OUTSIDE_ALL: At = (usize::MAX, usize::MAX);

/// What the body of a `for-each` becomes for the elements in one lane around it.
enum Built {
    /// These expressions outside it must be computed before.
    Needs(Vec<Task>),
    Kernel(Box<OfElements>),
}

/// The kernel of a body, and what to do with what it gives for each element.
struct OfElements {
    ready: Ready,
    /// The value of the body, and how many texels the kernel gives for it before its notes.
    value: Held,
    texels: usize,
    /// What its notes say.
    after: Vec<After>,
    /// For each body that is written out in it the call that calls it; none for that of the `for-each`.
    calls: Vec<Option<At>>,
}

impl OfElements {
    /// Whether a cell of one of the elements would get a number that is not finite.
    fn leaves_the_finite(&self, texels: &[Arc<Data>]) -> bool {
        let holds = |k: usize| match &*texels[k] {
            Data::Bool(holds) => &holds[..],
            _ => unreachable!("a condition is a Bool"),
        };
        // Of each note where it says for which elements it holds, and where what comes next lies.
        let (_, notes) = self.ready.kernel.gives();
        let mut begin = self.texels;
        let notes = notes.iter().map(|note| {
            let needed = begin;
            begin += 1 + note.gives.len();
            (needed, needed + 1)
        });
        let mut notes: Vec<_> = notes.collect();
        for After {
            note, under, what, ..
        } in &self.after
        {
            let (needed, next) = &mut notes[*note];
            let mut ran = holds(*needed).to_vec();
            if *under {
                ran = both(&ran, holds(*next));
                *next += 1;
            }
            let (parts, is_a_cell) = match what {
                Wrote::Cell(_, parts) => (*parts, true),
                Wrote::Cases(of) => (of.iter().map(|(_, parts)| 3 + parts).sum(), true),
                Wrote::Branch | Wrote::Every(..) => (1, false),
                _ => (0, false),
            };
            let given = &texels[*next..*next + parts];
            *next += parts;
            if is_a_cell && given.iter().any(|of| !is_finite(of, &ran)) {
                return true;
            }
        }
        false
    }
}

/// What the CPU writes down once the kernel has given it, as if it had computed the node itself. Several
/// may belong to one note: each takes the texels behind those of the one before it.
pub(super) struct After {
    /// The node, or the name whose cell it is, and the body in which it stands.
    pub(super) at: At,
    /// The note, by its number: it is written down only for the elements that need the mark there.
    pub(super) note: usize,
    /// Whether the note gives first a `Bool` that has to hold for that as well.
    pub(super) under: bool,
    pub(super) what: Wrote,
}

pub(super) enum Wrote {
    /// The cell holds this value, whose parts so many texels give.
    Cell(Held, usize),
    /// A `reset-when`, or a branch under `:inactive :reset`, whose state is taken away.
    Reset,
    /// A branch of an `if` or an `xfade`: whether it was taken.
    Branch,
    /// An `xfade` with a `:time`: what the elements keep of each case, and how many texels its value
    /// has.
    Cases(Vec<(Kept, usize)>),
    /// An `every-when`: whether it was due. Its context, and the `every-when` around it.
    Every(At, Option<Slower>),
    /// A `pulse-every`.
    Pulse,
    /// A `send` of a sample: where it goes, and this, whose parts so many steps give.
    Sent(Goal, Held, usize),
    /// What an expression of `main` gives, whose parts so many steps give ([`super::ahead`]).
    Given(Held, usize),
    /// A definition that was called: a swap looks for its call, whether or not it holds state.
    Called,
    /// An `(audio q :on e)`: the time since the last event has gone on.
    Since,
    /// What these steps give in a sample that a kernel can compute; the walk computes any other.
    Expects(Vec<Scalar>),
    /// A read of events, by its number: a swap asks whether it has run.
    Heard(usize),
    /// A read of a source in which nothing stands yet: someone is to open its file.
    Asked(usize),
    /// A `for-each` over a list in the body: a swap looks for one that has elements. The note of this
    /// number says for which elements of the pool it has some.
    Elements(usize),
}

/// What a builder knows of the elements whose body it writes down.
pub(super) struct Elements<'w> {
    /// For each texel the lane of its element in the instance of the `for-each`.
    pub(super) lanes: &'w [usize],
    /// Whether these lie one after another.
    in_order: bool,
    /// The lanes there whose element is new in this tick (EACH-14).
    new: &'w [bool],
    /// Of each cell that the kernel reads, by its place, the step that says whether it holds a value,
    /// and that.
    cells: BTreeMap<(At, &'w str), (usize, Held)>,
    /// Of each context that an `(entered?)` reads, the step that says whether the element enters it.
    entering: BTreeMap<At, usize>,
    /// For each `every-when` the step that says whether its body runs, and the one that says whether it
    /// was due.
    every: BTreeMap<At, [usize; 2]>,
    /// The marks of the nodes that write something down, and at the first node of a body that of the body.
    pub(super) marks: BTreeMap<At, usize>,
    /// Of each `for-each` in a body the mark that each of its elements needs.
    filled: BTreeMap<At, usize>,
    /// Of each `xfade` with a `:time` what the elements keep.
    pub(super) weights: BTreeMap<At, Weights>,
    /// What a name shows, by the place of its expression ([`Builder::shown`]).
    pub(super) shown: BTreeMap<At, Held>,
}

/// The notes of a kernel, and what comes of them.
#[derive(Default)]
pub(super) struct Notes {
    /// The number of the note at each mark.
    at: BTreeMap<usize, usize>,
    pub(super) notes: Vec<Note>,
    pub(super) after: Vec<After>,
}

impl<'w> Elements<'w> {
    /// The one of an island in the clock of samples: its state is that of one element that is not new.
    pub(super) fn one() -> Elements<'w> {
        Elements {
            lanes: &[0],
            in_order: false,
            new: &[false],
            cells: BTreeMap::new(),
            entering: BTreeMap::new(),
            every: BTreeMap::new(),
            marks: BTreeMap::new(),
            filled: BTreeMap::new(),
            weights: BTreeMap::new(),
            shown: BTreeMap::new(),
        }
    }
}

impl Notes {
    /// One more thing to write down where this mark is needed, and the steps that say it, the first of
    /// them the condition, if it has one.
    pub(super) fn add(
        &mut self,
        mark: usize,
        at: At,
        under: Option<usize>,
        says: Vec<usize>,
        what: Wrote,
    ) {
        let note = self.of(mark);
        self.notes[note].gives.extend(under.into_iter().chain(says));
        self.after.push(After {
            at,
            note,
            under: under.is_some(),
            what,
        });
    }

    /// The number of the note at this mark.
    pub(super) fn of(&mut self, mark: usize) -> usize {
        let next = self.notes.len();
        let note = *self.at.entry(mark).or_insert(next);
        if note == next {
            let gives = Vec::new();
            self.notes.push(Note { mark, gives });
        }
        note
    }
}

/// The state of a body that is computed for elements.
#[derive(Clone, Copy)]
pub(super) struct State {
    /// The number of its instance, if it has one by now.
    pub(super) instance: Option<usize>,
    /// The call that calls it; none for the body of the `for-each`. In the kernel of a sample the `for-each`, too.
    pub(super) call: Option<At>,
    /// In the kernel of a sample its lane in that, if the cells have its element by now.
    pub(super) lane: usize,
    pub(super) is_there: bool,
    /// Which element of its `for-each` it is there.
    pub(super) number: usize,
}

impl State {
    /// That of the body of the `for-each` or the island with this instance.
    pub(super) fn of(instance: Option<usize>) -> State {
        State {
            instance,
            call: None,
            lane: 0,
            is_there: true,
            number: 0,
        }
    }
}

/// What a device computes of a `for-each`, or the blocks ([`super::blocks`]).
pub(super) struct OnTheDevice {
    /// For each lane of the elements, whether its element is new.
    new: Vec<bool>,
    /// Where the blocks compute it, what they are at.
    in_blocks: Option<Blocked>,
    /// What the body gives for the elements so far, those of the lanes around one after another.
    values: Vec<Arc<Data>>,
    /// How many of these lanes are done.
    done: usize,
    /// What the kernel needs from outside, as far as it is not computed yet.
    pub(super) outside: Vec<Task>,
}

/// What the blocks have computed of a `for-each`. Nothing of it is written down before all of it is there: up to
/// then the walk can still compute the body in their place.
pub(super) struct Blocked {
    otherwise: Otherwise,
    /// Whether the body computes on the GPU (GPU-05).
    is_on_the_gpu: bool,
    /// How many parts of the program the making of the kernels may still look at.
    to_look_at: usize,
    /// For each lane around that is done, if it has elements, their kernel and what that gives.
    given: Vec<Option<OfABody>>,
}

/// The kernel of a body and what it gives for the elements of one lane around.
type OfABody = (Box<OfElements>, Vec<Arc<Data>>);

/// How the walk computes the body where the blocks do not.
pub(super) enum Otherwise {
    /// For elements without state, each in the lane of its place among all.
    Stateless(Vec<Element>),
    /// For those in these lanes, of which these are new, if any are.
    Arranged(Arranged, Option<Vec<bool>>),
}

impl Otherwise {
    /// Whether the elements lie in their lanes in their order, one after another.
    fn is_in_order(&self) -> bool {
        match self {
            Otherwise::Stateless(_) => true,
            Otherwise::Arranged(of, _) => of.in_order,
        }
    }
}

impl Blocked {
    pub(super) fn of(otherwise: Otherwise, to_look_at: usize, is_on_the_gpu: bool) -> Blocked {
        Blocked {
            otherwise,
            is_on_the_gpu,
            to_look_at,
            given: Vec::new(),
        }
    }
}

impl OnTheDevice {
    pub(super) fn in_blocks(new: Vec<bool>, blocked: Blocked) -> OnTheDevice {
        let mut of = OnTheDevice::of(new);
        of.in_blocks = Some(blocked);
        of
    }

    pub(super) fn is_in_blocks(&self) -> bool {
        self.in_blocks.is_some()
    }

    pub(super) fn of(new: Vec<bool>) -> OnTheDevice {
        OnTheDevice {
            new,
            in_blocks: None,
            values: Vec::new(),
            done: 0,
            outside: Vec::new(),
        }
    }

    /// How the walk computes the body in the place of the blocks.
    pub(super) fn otherwise(self) -> Otherwise {
        let blocked = self.in_blocks.expect("the blocks compute it");
        blocked.otherwise
    }

    /// The values of all elements in their order.
    pub(super) fn values(mut self) -> Data {
        if self.values.len() == 1 {
            let of = self.values.pop().expect("there is one");
            return Arc::try_unwrap(of).unwrap_or_else(|of| Data::clone(&of));
        }
        let pieces = self.values.iter().map(|of| (&**of, 0, of.len()));
        Data::joined(&pieces.collect::<Vec<_>>())
    }
}

impl Walk<'_, '_, '_> {
    /// Computes the body for the elements of one lane around after another, up to one that needs
    /// something from outside.
    pub(super) fn go_on_the_device(
        &mut self,
        at: Key,
        each: &mut Each,
    ) -> Result<(), &'static str> {
        let device = each.device.as_mut().expect("a device computes it");
        device.outside.clear();
        while let Some(&length) = each.lengths.get(device.done) {
            let first = each.lengths[..device.done].iter().sum();
            let elements: Range<usize> = first..first + length;
            if length > 0 {
                let lanes = each.lanes.as_ref().expect("the elements have their lanes");
                let lanes = &lanes[elements.clone()];
                let given = each.given.iter().map(|data| data.part_of(elements.clone()));
                let given: Vec<Cow<'_, Data>> = given.collect();
                let built = self.built(|builder| {
                    self.kernel_of_elements(builder, at, device, (&given, lanes, false))
                })?;
                let of = match built {
                    Built::Needs(tasks) => {
                        device.outside = tasks;
                        return Ok(());
                    }
                    Built::Kernel(of) => of,
                };
                self.more_elements(of.ready.kernel.count().saturating_mul(length))?;
                let row = u32::try_from(length).map_err(|_| raster::LARGE)?;
                let texels = self.all_of_the_device(&of.ready, Extent::of(&[row, 1]))?;
                let value = self.write_down(at, of, texels, (lanes, device.new.len(), false))?;
                device.values.push(Arc::new(value));
            }
            device.done += 1;
        }
        Ok(())
    }

    /// Computes the body for all elements in blocks, or up to where they need something from outside. Where they
    /// cannot say what it gives, the walk has to compute it for all of them, in this way.
    pub(super) fn go_on_in_blocks(
        &mut self,
        at: Key,
        each: &mut Each,
    ) -> Result<Option<Otherwise>, &'static str> {
        let device = each.device.as_mut().expect("the blocks compute it");
        let mut blocked = device.in_blocks.take().expect("the blocks compute it");
        device.outside.clear();
        let lanes = each.lanes.as_ref().expect("the elements have their lanes");
        let mut first = each.lengths[..device.done].iter().sum();
        while let Some(&length) = each.lengths.get(device.done) {
            let elements: Range<usize> = first..first + length;
            first += length;
            if length == 0 {
                blocked.given.push(None);
                device.done += 1;
                continue;
            }
            let of = (&*each.lengths, &**lanes, elements);
            match self.elements_in_blocks(at, &each.given, device, &mut blocked, of) {
                InBlocks::Computed(of) => blocked.given.push(Some(of)),
                InBlocks::Needs(tasks) => {
                    device.outside = tasks;
                    device.in_blocks = Some(blocked);
                    return Ok(None);
                }
                InBlocks::Never => {
                    let elements = lanes.len();
                    self.gives_up_the_blocks(at, elements);
                    return Ok(Some(blocked.otherwise));
                }
            }
            device.done += 1;
        }
        let mut given = blocked.given.iter().flatten();
        let leaves = self.is_guarded && given.any(|(of, texels)| of.leaves_the_finite(texels));
        if leaves {
            // What a cell takes of that, and what its name shows then, the walk knows.
            let (_, id) = at;
            self.without_a_kernel.insert(id, lanes.len() as u128);
            self.came_as_a_kernel(at, false);
            return Ok(Some(blocked.otherwise));
        }
        self.came_as_a_kernel(at, true);
        self.is_computed_in_one_go(at);
        let in_order = blocked.otherwise.is_in_order();
        let mut first = 0;
        for (of, &length) in blocked.given.drain(..).zip(&*each.lengths) {
            if let Some((of, texels)) = of {
                let lanes = &lanes[first..first + length];
                let many = device.new.len();
                let of_all = in_order && length == many;
                let value = self.write_down(at, of, texels, (lanes, many, of_all))?;
                device.values.push(Arc::new(value));
            }
            first += length;
        }
        device.in_blocks = Some(blocked);
        Ok(None)
    }

    /// The blocks do not compute the body for so many elements in this tick.
    pub(super) fn gives_up_the_blocks(&mut self, at: Key, elements: usize) {
        self.without_a_kernel.insert(at.1, elements as u128);
        self.came_as_a_kernel(at, false);
    }

    /// What the blocks say to these elements, those of the next lane around.
    fn elements_in_blocks(
        &mut self,
        at: Key,
        given: &[Data],
        device: &OnTheDevice,
        blocked: &mut Blocked,
        (lengths, lanes, elements): (&[usize], &[usize], Range<usize>),
    ) -> InBlocks<OfABody> {
        let lanes = &lanes[elements.clone()];
        let given: Vec<Cow<'_, Data>> = match &blocked.otherwise {
            Otherwise::Stateless(_) => {
                let given = given.iter().map(|data| data.part_of(elements.clone()));
                given.collect()
            }
            Otherwise::Arranged(of, _) => {
                let given = of.given.iter().map(|given| match of.in_order {
                    true => given.data.part_of(elements.clone()),
                    false => Cow::Owned(given.data.pick(lanes)),
                });
                given.collect()
            }
        };
        let in_order = blocked.otherwise.is_in_order();
        // What else has a kernel has nothing to do with this limit.
        let before = self.to_look_at.replace(blocked.to_look_at);
        let built = self.built(|mut builder| {
            builder.for_a_device = false;
            builder.is_on_the_gpu = blocked.is_on_the_gpu;
            self.kernel_of_elements(builder, at, device, (&given, lanes, in_order))
        });
        blocked.to_look_at = self.to_look_at.replace(before);
        let of = match built {
            Ok(Built::Kernel(of)) => of,
            Ok(Built::Needs(tasks)) => return InBlocks::Needs(tasks),
            Err(_) => return InBlocks::Never,
        };
        let missing = of.ready.always_missing();
        if !missing.is_empty() {
            return InBlocks::Needs(missing);
        }
        let Ok(row) = u32::try_from(lanes.len()) else {
            return InBlocks::Never;
        };
        if of.ready.kernel.count().saturating_mul(lanes.len()) > MOST_ELEMENTS
            || !self.is_worth_blocks(at, &of.ready, lengths)
        {
            return InBlocks::Never;
        }
        let idle = self.idle_steps(&of.ready, lanes.len());
        let mut left = self.of_elements;
        let given = self.given_in_blocks(&of.ready, Extent::of(&[row, 1]), (true, idle), &mut left);
        self.of_elements = left;
        match given {
            InBlocks::Computed(texels) => InBlocks::Computed((of, texels)),
            InBlocks::Needs(tasks) => InBlocks::Needs(tasks),
            InBlocks::Never => InBlocks::Never,
        }
    }

    /// The kernel of the body for the elements of one lane around it, whose binders have these values, in these lanes,
    /// which lie in the same order or not; or what must be computed before.
    fn kernel_of_elements<'w>(
        &self,
        mut builder: Builder<'w, '_, '_, '_>,
        (instance, id): Key,
        device: &'w OnTheDevice,
        (given, lanes, in_order): (&[Cow<'_, Data>], &'w [usize], bool),
    ) -> Result<Built, &'static str> {
        builder.elements = Some(Elements {
            lanes,
            in_order,
            new: &device.new,
            cells: BTreeMap::new(),
            entering: BTreeMap::new(),
            every: BTreeMap::new(),
            marks: BTreeMap::new(),
            filled: BTreeMap::new(),
            weights: BTreeMap::new(),
            shown: BTreeMap::new(),
        });
        let given = given.iter().map(|data| builder.of_each_element(data));
        let given = given.collect::<Result<_, _>>()?;
        let slower = self.slower(instance, id);
        let of = Callee {
            base: id,
            types: Arc::new(Types::default()),
            around: Around::Outside(instance, device.done),
            entered: Entered::Inside,
            slower: slower.map(|(every, of)| Slower::Outside(every, of[device.done])),
            call: None,
            from: From::Here,
        };
        let body = builder.body(of, given)?;
        // In a `fn` there is none, and the CPU writes nothing down (FN-02).
        if !self.frames[&instance].is_stateless() {
            builder.bodies[body].state = Some(State::of(self.cells.called_at((instance, id))));
        }
        let result = builder.result_of(body);
        let built = builder.walk_through(result);
        // What it met without them says nothing.
        if !builder.needs.is_empty() {
            return Ok(Built::Needs(builder.needs));
        }
        built?;
        let value = builder.given(result);
        let leaves = builder.leaves_that_count(&value)?;
        let (gives, mut more) = leaves.ok_or(NO_KERNEL)?;
        // The binders run with the body.
        if builder.has_cells(id) {
            let mark = builder.push(Step::Mark)?;
            more.push(mark);
            let elements = builder.elements.as_mut().expect("it has some");
            elements.marks.insert((body, id), mark);
        }
        let gives = builder.with_the_first(gives, more)?;
        let Notes { notes, after, .. } = builder.what_it_writes()?;
        let calls = builder.bodies.iter();
        let calls = calls.map(|body| body.state.and_then(|state| state.call));
        let calls = calls.collect();
        Ok(Built::Kernel(Box::new(OfElements {
            texels: gives.len(),
            ready: builder.ready(gives, notes)?,
            value,
            after,
            calls,
        })))
    }

    /// Writes down what the kernel gave for the elements in these lanes of so many, and gives the values
    /// of the body. `of_all` says that each lane has the element of its place.
    fn write_down(
        &mut self,
        at: Key,
        of: Box<OfElements>,
        texels: Vec<Arc<Data>>,
        (lanes, many, of_all): (&[usize], usize, bool),
    ) -> Result<Data, &'static str> {
        let (_, notes) = of.ready.kernel.gives();
        let mut texels = texels.into_iter();
        let mut of_the_value = texels.by_ref().take(of.texels);
        let value = self.data_of(&of.value, &mut of_the_value, lanes.len());
        of_the_value.for_each(drop);
        // Of each note, for which elements it holds and what it gives.
        let mut notes: Vec<_> = notes
            .iter()
            .map(|note| {
                let needed = texels.next().expect("the kernel gives it");
                let given: Vec<Arc<Data>> = texels.by_ref().take(note.gives.len()).collect();
                (needed, given.into_iter())
            })
            .collect();
        // For each lane the element in it.
        let mut element = Vec::new();
        if !of_all {
            element.resize(many, None);
            for (k, &lane) in lanes.iter().enumerate() {
                element[lane] = Some(k);
            }
        }
        let in_the_lanes = |given: &Data| -> Vec<bool> {
            let Data::Bool(given) = given else {
                unreachable!("a condition is a Bool")
            };
            if of_all {
                return given.to_vec();
            }
            let of = |element: &Option<usize>| element.is_some_and(|k| given[k]);
            element.iter().map(of).collect()
        };
        let filled = notes.iter().map(|(needed, _)| in_the_lanes(needed));
        let filled: Vec<Vec<bool>> = filled.collect();
        let mut instances = BTreeMap::new();
        for After {
            at: (body, node),
            note,
            under,
            what,
        } in of.after
        {
            let (needed, given) = &mut notes[note];
            let mut ran = in_the_lanes(needed);
            let mut next = || given.next().expect("the kernel gives it");
            if under {
                ran = both(&ran, &in_the_lanes(&next()));
            }
            // Of an element in which it did not run the texels say nothing; there stands what another one
            // has.
            let some = ran.iter().position(|&ran| ran);
            let as_they_lie = of_all && !ran.contains(&false);
            let mut elements = Vec::new();
            if let Some(some) = some.filter(|_| !as_they_lie) {
                let element = |lane: usize| match of_all {
                    true => lane,
                    false => element[lane].expect("an element ran there"),
                };
                let of_lanes = ran.iter().enumerate();
                let of_lanes = of_lanes.map(|(lane, &ran)| element(if ran { lane } else { some }));
                elements = of_lanes.collect();
            }
            let mut of_the_lanes = |parts: usize| -> Vec<Arc<Data>> {
                let texels = (0..parts).map(|_| next());
                match as_they_lie {
                    true => texels.collect(),
                    false => texels.map(|of| Arc::new(of.pick(&elements))).collect(),
                }
            };
            let (mut held, mut cases) = (None, Vec::new());
            match &what {
                Wrote::Cell(of, parts) => {
                    let texels = of_the_lanes(*parts);
                    held = some.map(|_| self.data_of(of, &mut texels.into_iter(), many));
                }
                Wrote::Cases(of) => {
                    for (kept, parts) in of {
                        let mut texels = of_the_lanes(3 + parts).into_iter();
                        let first = [texels.next(), texels.next(), texels.next()];
                        let [Some(has), Some(is_it), Some(weight)] = &first else {
                            unreachable!("the kernel gives them")
                        };
                        let (Data::Bool(has), Data::Bool(is_it), Data::Float(weight)) =
                            (&**has, &**is_it, &**weight)
                        else {
                            unreachable!(
                                "whether it has a weight, whether it is the case of now, and that weight"
                            )
                        };
                        if some.is_some() {
                            cases.push(KeptByLane {
                                case: kept.case,
                                has: has.to_vec(),
                                is_it: is_it.to_vec(),
                                weight: weight.to_vec(),
                                value: self.data_of(&kept.value, &mut texels, many),
                            });
                        }
                    }
                }
                _ => {}
            }
            let holds = match &what {
                Wrote::Branch | Wrote::Every(..) => in_the_lanes(&next()),
                _ => Vec::new(),
            };
            // Nor has the CPU an instance of what no element calls.
            if some.is_none() {
                continue;
            }
            let instance = self
                .cells
                .instance_of_a_body(at, body, &of.calls, &mut instances);
            let here = (instance, node);
            match what {
                Wrote::Cell(..) => {
                    let held = Column::new(held.expect("some element ran it"), ran);
                    match self.scoped.roles[node] {
                        // What is only compared stays as it is (STATE-43).
                        Role::Stateful { of, .. } if of != Stateful::Smooth => {
                            self.write_as_it_is(here, held);
                        }
                        _ => self.write(here, held),
                    }
                }
                Wrote::Reset => {
                    let ends = &self.scoped.ends;
                    let range = match &self.scoped.roles[node] {
                        Role::ResetWhen { body, .. } => body[0]..ends[node],
                        _ => self.expression_of(node)..ends[self.expression_of(node)],
                    };
                    self.cells.begin_anew(instance, range, &ran);
                }
                Wrote::Branch => {
                    self.enter_a_branch(here, &holds, &ran);
                }
                Wrote::Cases(_) => self.keep_the_cases(here, cases, &ran)?,
                Wrote::Every((context, branch), slower) => {
                    let mut runs = holds.clone();
                    self.cells.run_after_a_swap(here, &mut runs, &ran);
                    let context =
                        self.cells
                            .instance_of_a_body(at, context, &of.calls, &mut instances);
                    let context = Some(((context, branch), None));
                    self.cells.run(here, context, &runs);
                    let around = match slower {
                        None => vec![self.turn.lapse(); many],
                        Some(Slower::Outside(every, lane)) => {
                            vec![self.lapses[&every][lane]; many]
                        }
                        Some(Slower::Inside((body, every))) => {
                            let around =
                                self.cells
                                    .instance_of_a_body(at, body, &of.calls, &mut instances);
                            let around = self.lapses.get(&(around, every));
                            around
                                .cloned()
                                .unwrap_or_else(|| vec![Lapse::default(); many])
                        }
                    };
                    self.add_up(here, &around, &ran, &holds);
                }
                Wrote::Pulse => {
                    let counts = self.cells.counts.entry(here);
                    let counts = counts.or_insert_with(|| vec![0; many]);
                    for (count, &ran) in counts.iter_mut().zip(&ran) {
                        *count += u64::from(ran);
                    }
                }
                Wrote::Elements(note) => {
                    let has_some = |&around: &usize| ran[around] && filled[note][around];
                    let now = (0..many).filter(has_some).map(|around| Element {
                        around,
                        key: ElementKey::Some,
                        rank: 0,
                    });
                    let of_the_list = self.cells.instance(here);
                    self.cells.elements_of(of_the_list, now.collect(), &ran);
                }
                Wrote::Called => {}
                Wrote::Heard(_) | Wrote::Asked(_) | Wrote::Since => {
                    unreachable!("only a sample says it")
                }
                Wrote::Sent(..) | Wrote::Expects(_) => unreachable!("only a sample says it"),
                Wrote::Given(..) => unreachable!("that is one of `main`"),
            }
        }
        Ok(value)
    }
}

impl Cells {
    /// The number of the instance of this body, a new one for a body that had none; those that are
    /// known by now.
    pub(super) fn instance_of_a_body(
        &mut self,
        each: Key,
        body: usize,
        calls: &[Option<At>],
        known: &mut BTreeMap<usize, usize>,
    ) -> usize {
        // The calls from this body outward, up to one whose number is known.
        let (mut inside, mut around) = (Vec::new(), body);
        let mut instance = loop {
            if let Some(&instance) = known.get(&around) {
                break instance;
            }
            match calls[around] {
                Some((caller, call)) => {
                    inside.push((around, call));
                    around = caller;
                }
                None => {
                    let instance = self.instance(each);
                    known.insert(around, instance);
                    break instance;
                }
            }
        };
        for (body, call) in inside.into_iter().rev() {
            instance = self.instance((instance, call));
            known.insert(body, instance);
        }
        instance
    }
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// What each element has in a column with a lane for each of them.
    pub(super) fn of_each_element(&mut self, data: &Data) -> Result<Held, &'static str> {
        if self.fed.is_some() {
            return Err(NO_KERNEL);
        }
        let shape = self.shape_of(data, Type::Unknown)?;
        self.at_the_place(&shape)
    }

    /// The step of a `Bool` from outside for each element.
    pub(super) fn flag(&mut self, of_lane: impl Fn(usize) -> bool) -> Result<usize, &'static str> {
        // What a cell says to the first of many samples it does not say to the next one.
        if self.fed.is_some() {
            return Err(NO_KERNEL);
        }
        let elements = self.elements.as_ref().expect("it has some");
        let flags = elements.lanes.iter().map(|&lane| of_lane(lane)).collect();
        self.flags(Data::Bool(flags))
    }

    /// The step of this `Bool` for each element.
    fn flags(&mut self, flags: Data) -> Result<usize, &'static str> {
        // A device keeps its kernel while elements come and go; the blocks make a new one in each tick.
        if let Data::Bool(flags) = &flags
            && !self.for_a_device
            && let Some(&first) = flags.first()
            && !flags.contains(&!first)
        {
            return self.push(Step::Literal(Scalar::Bool(first)));
        }
        let raster = self.row(flags)?;
        self.push(Step::Texel(raster))
    }

    /// The lanes of the elements among so many, if they lie one after another and all are there.
    fn in_a_row(&self, many: usize) -> Option<Range<usize>> {
        let elements = self.elements.as_ref().filter(|of| of.in_order)?;
        let first = *elements.lanes.first()?;
        let lanes = first..first + elements.lanes.len();
        (lanes.end <= many).then_some(lanes)
    }

    /// The state of a body that this call in another one calls.
    pub(super) fn state_of_a_call(&self, (body, call): At) -> Option<State> {
        let of = self.bodies[body].state?;
        let instance = of.instance;
        Some(State {
            instance: instance.and_then(|of| self.walk.now().cells.called_at((of, call))),
            call: Some((body, call)),
            number: 0,
            ..of
        })
    }

    /// The nodes around this one in the body where it stands, from the inside out, each with the one in
    /// it that leads here; then those around the call of that body, up to the body of the `for-each`.
    pub(super) fn around(&self, at: At) -> impl Iterator<Item = (At, usize)> {
        let mut here = Some(at);
        std::iter::from_fn(move || {
            loop {
                let (body, node) = here?;
                let around = self.walk.tree.around(node);
                match around.filter(|&around| self.bodies[body].holds(around)) {
                    Some(around) => {
                        here = Some((body, around));
                        return Some(((body, around), node));
                    }
                    None => here = self.bodies[body].state.and_then(|state| state.call),
                }
            }
        })
    }

    /// Whether a name of these parameters or binders has a cell.
    pub(super) fn has_cells(&self, base: usize) -> bool {
        let params = self.walk.params(base);
        params
            .iter()
            .any(|&k| self.walk.scoped.cell_of(k).is_some())
    }

    /// What this node gives, with a mark beside it if it writes something down: whoever needs the value
    /// needs the mark.
    pub(super) fn marked(&mut self, at: At, held: Held) -> Result<Held, &'static str> {
        let (body, node) = at;
        let (Some(elements), Some(role)) = (&self.elements, self.walk.scoped.roles.get(node))
        else {
            return Ok(held);
        };
        if self.bodies[body].state.is_none() || matches!(held.what, What::Unknown) {
            return Ok(held);
        }
        let scoped = self.walk.scoped;
        let keeps = self.walk.now().cells.keeps;
        // What stands in the branches is there by now.
        let is_read = |branches: &[usize]| {
            let mut branches = branches.iter();
            keeps || branches.any(|&branch| self.is_asked(elements, (body, branch)))
        };
        let writes = match role {
            Role::EveryWhen { .. }
            | Role::ResetWhen { .. }
            | Role::Pulse { .. }
            | Role::Stateful { .. } => true,
            Role::Fade { time: Some(_), .. } => true,
            Role::Prev { target, .. } => !matches!(target, Target::Name(_)),
            // The cell of an input runs in every tick (PREV-03).
            Role::Read(read) => {
                self.fed.is_some()
                    && (self.is_the_first_run(*read)
                        || scoped.outside.reads[*read].is_input && scoped.cell_of(node).is_some())
            }
            Role::Fired(read) => self.fed.is_some() && self.is_the_first_run(*read),
            Role::Look { of, on, .. } => {
                self.fed.is_some() && (on.is_some() || of.is_some_and(|of| self.asks_for(of)))
            }
            Role::Body { bound, .. } => bound.iter().any(|&k| scoped.cell_of(k).is_some()),
            // The first `if` of a `cond` keeps the bits of all cases, for they lie side by side (COND-03).
            Role::If { .. } if self.walk.tree.goes_on(node) => false,
            Role::If { .. } => is_read(&scoped.cases(self.walk.tree, node).values),
            Role::Match { branches, .. } | Role::Fade { branches, .. } => {
                let catches = |&branch: &usize| {
                    let mut inside = branch..scoped.ends[branch];
                    inside.any(|leaf| scoped.cell_of(leaf).is_some())
                };
                let resets = matches!(role, Role::Fade { resets: true, .. });
                resets || is_read(branches) || branches.iter().any(catches)
            }
            Role::Call { .. } => {
                let callee = self.bodies[body].called.get(&node);
                keeps || callee.is_some_and(|&of| self.has_cells(self.bodies[of].code.start))
            }
            Role::ForEach { .. } => keeps && self.fed.is_none(),
            _ => false,
        };
        if !writes {
            return Ok(held);
        }
        let mark = self.mark()?;
        let elements = self.elements.as_mut().expect("it has some");
        elements.marks.insert(at, mark);
        self.with(held, [mark])
    }

    /// Whether anything may ask whether this branch begins to compute: an `(entered?)`, or after a gap what counts time in
    /// it (LAG-15).
    fn is_asked(&self, elements: &Elements, (body, branch): At) -> bool {
        let scoped = self.walk.scoped;
        let counts = |node: usize| match &scoped.roles[node] {
            Role::Fade { time: Some(_), .. } | Role::EveryWhen { .. } => true,
            Role::Call { .. } => {
                let callee = self.bodies[body].called.get(&node);
                callee.is_some_and(|&of| self.has_cells(self.bodies[of].code.start))
            }
            _ => false,
        };
        elements.entering.contains_key(&(body, branch)) || (branch..scoped.ends[branch]).any(counts)
    }

    /// The mark that each element of this `for-each` in a body needs, where a swap may ask whether it
    /// has some.
    pub(super) fn has_elements(&mut self, at: At) -> Result<Option<usize>, &'static str> {
        let (body, _) = at;
        if self.bodies[body].state.is_none() || !self.walk.now().cells.keeps {
            return Ok(None);
        }
        // The walk knows more of its elements than whether there are some, and so does a swap after it.
        if !self.for_a_device {
            return Err(NO_KERNEL);
        }
        let filled = |of: &Self| {
            of.elements
                .as_ref()
                .and_then(|of| of.filled.get(&at).copied())
        };
        if let Some(mark) = filled(self) {
            return Ok(Some(mark));
        }
        let mark = self.mark()?;
        let elements = self.elements.as_mut().expect("it has some");
        elements.filled.insert(at, mark);
        Ok(Some(mark))
    }

    /// One more mark. It stands before every loop.
    pub(super) fn mark(&mut self) -> Result<usize, &'static str> {
        let round = std::mem::take(&mut self.round);
        let mark = self.push(Step::Mark);
        self.round = round;
        mark
    }

    /// Whether an element that computes a `match` or an `xfade` takes this branch of it: no one before
    /// it fits, and it does; none where each does.
    fn takes(&mut self, (body, form): At, branch: usize) -> Result<Option<usize>, &'static str> {
        let taken = self.bodies[body].taken(form);
        let of = taken.iter().find(|of| of.branch == branch);
        // Under a `:time` it runs beside others.
        if let Some(of) = of.filter(|of| of.weight.is_some()) {
            return Ok(of.fits);
        }
        let mut all = None;
        for k in 0..self.bodies[body].taken(form).len() {
            let of = self.bodies[body].taken(form)[k];
            let Some(fits) = of.fits else {
                break;
            };
            if of.branch == branch {
                all = Some(self.both(all, fits)?);
                break;
            }
            let not = self.push(Step::Call(Op::Not, vec![fits]))?;
            all = Some(self.both(all, not)?);
        }
        Ok(all)
    }

    /// The step that says whether a `reset-when` around this place takes away the state there, or a
    /// branch under `:inactive :reset` that is entered (FADE-25); none where there is no such one. What
    /// computes the place computes all that stands around it, and so these conditions.
    pub(super) fn resets(&mut self, at: At) -> Result<Option<usize>, &'static str> {
        let mut resets = Vec::new();
        let around: Vec<(At, usize)> = self.around(at).collect();
        for ((body, around), node) in around {
            match self.walk.scoped.roles[around] {
                Role::ResetWhen { condition, .. } if node != condition => {
                    // A tick may look at something in it, and not at the form itself.
                    let condition = self.held((body, condition)).ok_or(NO_KERNEL)?;
                    resets.push(self.number(&condition)?);
                }
                Role::Branch { pattern, .. } if node != pattern => {
                    let form = self.walk.tree.around(around).expect("it is in a match");
                    if let Role::Fade { resets: true, .. } = self.walk.scoped.roles[form] {
                        resets.push(self.enters((body, around))?);
                    }
                }
                _ => {}
            }
        }
        self.any(resets)
    }

    /// This, where nothing has taken away the state at the place in this tick, else the other.
    pub(super) fn unless_reset(
        &mut self,
        at: At,
        flag: usize,
        otherwise: bool,
    ) -> Result<usize, &'static str> {
        match self.resets(at)? {
            None => Ok(flag),
            Some(resets) => {
                let otherwise = self.push(Step::Literal(Scalar::Bool(otherwise)))?;
                self.push(Step::If(resets, otherwise, flag))
            }
        }
    }

    /// Whether a part lies behind this path in the cell at this place that was never finite ([`Builder::waits`]).
    fn waits_at(&self, (body, node): At, path: &str) -> Result<bool, &'static str> {
        let Some(instance) = self.bodies[body].state.and_then(|state| state.instance) else {
            return Ok(false);
        };
        let at = (instance, node);
        let cell = self.walk.now().cells.values.get(&at);
        cell.map_or(Ok(false), |cell| {
            self.waits(at, &cell.data.behind(fields_of(path)))
        })
    }

    /// What the cell at this place holds of each element, which is like this value: the step that says
    /// whether it holds one, and that.
    pub(super) fn cell_of_each(
        &mut self,
        at: At,
        path: &'t str,
        like: &Held,
    ) -> Result<(usize, Held), &'static str> {
        let elements = self.elements.as_ref().ok_or(NO_KERNEL)?;
        if let Some(cell) = elements.cells.get(&(at, path)) {
            return Ok(cell.clone());
        }
        if self.fed.is_some() {
            let cell = self.cell_of_a_sample(at, path, like)?;
            let elements = self.elements.as_mut().expect("it has some");
            elements.cells.insert((at, path), cell.clone());
            return Ok(cell);
        }
        let (body, node) = at;
        // One for each element of a list in the body has no place in the cells of a `for-each`.
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let walk = self.walk.now();
        let cell = state
            .instance
            .and_then(|of| walk.cells.values.get(&(of, node)));
        let lanes = elements.lanes;
        // It is there for every round that reads it later.
        let round = std::mem::take(&mut self.round);
        let in_a_row = cell.and_then(|cell| self.in_a_row(cell.active.len()));
        let held = match (cell, &in_a_row) {
            (Some(cell), Some(lanes)) => {
                self.flags(Data::Bool(cell.active[lanes.clone()].into()))?
            }
            _ => self.flag(|lane| cell.is_some_and(|cell| cell.active.get(lane) == Some(&true)))?,
        };
        let held = self.unless_reset(at, held, false)?;
        let value = match cell {
            Some(cell) if let Some(lanes) = in_a_row => {
                self.of_each_element(&cell.data.behind(fields_of(path)).part_of(lanes))?
            }
            Some(cell) => {
                // Of an element that has none it is any value.
                let last = cell.active.len() - 1;
                let lanes: Vec<usize> = lanes.iter().map(|&lane| lane.min(last)).collect();
                self.of_each_element(&cell.data.behind(fields_of(path)).pick(&lanes))?
            }
            None => {
                let any = self.anything_like(like)?.ok_or(NO_KERNEL)?;
                self.of_each_element(&any.pick(&vec![0; lanes.len()]))?
            }
        };
        self.round = round;
        let elements = self.elements.as_mut().expect("it has some");
        elements.cells.insert((at, path), (held, value.clone()));
        Ok((held, value))
    }

    /// A `prev` that looks back at the cell at this place, with this start value (PREV-06).
    pub(super) fn looks_back(
        &mut self,
        at: At,
        path: &'t str,
        start: &Held,
    ) -> Result<Held, &'static str> {
        if matches!(start.what, What::Unknown) {
            return Ok(What::Unknown.into());
        }
        let (held, mut value) = self.cell_of_each(at, path, start)?;
        if self.waits_at(at, path)? {
            // An element without such a part has no need of its start value.
            let filled = self.filled(&value, start)?;
            let is_whole = self.is_whole(&value)?;
            value = self.either(is_whole, &value, &filled)?;
        }
        let start = self.as_the_guard_has_it(start)?;
        self.either(held, &value, &start)
    }

    /// An `every-when` over this condition, whose body gives this where it runs: where the condition
    /// holds or no value is held (EVERY-02, EVERY-05), and once after a swap that changed it (EVERY-16).
    pub(super) fn every_when(
        &mut self,
        at: At,
        condition: &Held,
        value: &Held,
    ) -> Result<Held, &'static str> {
        if [condition, value]
            .iter()
            .any(|of| matches!(of.what, What::Unknown))
        {
            return Ok(What::Unknown.into());
        }
        let (mut held, mut last) = self.cell_of_each(at, "", value)?;
        if self.waits_at(at, "")? {
            held = self.holds_a_value(held, &last)?;
            // There is no start value.
            last = self.as_a_start(&last)?;
        }
        let holds = self.number(condition)?;
        let empty = self.push(Step::Call(Op::Not, vec![held]))?;
        let or = Op::Library(Head::Or);
        let due = self.push(Step::Call(or, vec![holds, empty]))?;
        let mut runs = due;
        let (body, node) = at;
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let forced = &self.walk.now().cells.forced;
        if let Some(waiting) = state.instance.and_then(|of| forced.get(&(of, node))) {
            let waits = self.flag(|lane| waiting.get(lane) == Some(&true))?;
            runs = self.push(Step::Call(or, vec![due, waits]))?;
        }
        let elements = self.elements.as_mut().expect("it has some");
        elements.every.insert(at, [runs, due]);
        let value = self.either(runs, value, &last)?;
        self.with(value, condition.step)
    }

    /// The beat of a `pulse-every` that counts to `every` (EVERY-14, EVERY-23).
    pub(super) fn pulse(
        &mut self,
        at: At,
        every: usize,
        first: usize,
    ) -> Result<Held, &'static str> {
        let (body, node) = at;
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let walk = self.walk.now();
        let counts = state
            .instance
            .and_then(|of| walk.cells.counts.get(&(of, node)));
        if self.fed.is_some() {
            let count = counts.and_then(|counts| counts.get(state.lane));
            let now = count.unwrap_or(&0) % every as u64 == first as u64;
            let beats = self.beats_of_a_sample(at, (every, first), now)?;
            return self.unless_reset(at, beats, first == 0).map(Held::of_step);
        }
        let beats = self.flag(|lane| {
            let count = counts.and_then(|counts| counts.get(lane)).unwrap_or(&0);
            count % every as u64 == first as u64
        })?;
        self.unless_reset(at, beats, first == 0).map(Held::of_step)
    }

    /// An operator with state of the library over these arguments: one that compares a value with the last one, goes
    /// from there to the new one, or only asks whether there was one (STATE-04 to STATE-06, STATE-19, STATE-24).
    pub(super) fn stateful(
        &mut self,
        at: At,
        of: Stateful,
        args: &[Held],
    ) -> Result<Held, &'static str> {
        if args.iter().any(|of| matches!(of.what, What::Unknown)) {
            return Ok(What::Unknown.into());
        }
        let like = match args.first() {
            Some(value) => value.clone(),
            None => self.value(Step::Literal(Scalar::Bool(true)))?,
        };
        let not = |of: usize| Step::Call(Op::Not, vec![of]);
        let (ran, before) = match of {
            Stateful::Rising
            | Stateful::Falling
            | Stateful::Changed
            | Stateful::Became
            | Stateful::First
            | Stateful::Smooth => self.cell_of_each(at, "", &like)?,
            _ => return Err(NO_KERNEL),
        };
        if of == Stateful::Smooth {
            // Of a value that was never finite it starts anew with the one that goes in now (STATE-44).
            let ran = match self.waits_at(at, "")? {
                true => self.holds_a_value(ran, &before)?,
                false => ran,
            };
            return self.smooth(at, (ran, &before), &like, &args[1]);
        }
        let holds = match of {
            Stateful::First => return self.value(not(ran)),
            Stateful::Changed => {
                let same = self.agree(&before, &like, Agree::Bits)?;
                self.push(not(same))?
            }
            _ => {
                let [was, now] = [self.number(&before)?, self.number(&like)?];
                let (was, now) = match of {
                    Stateful::Falling => (was, self.push(not(now))?),
                    _ => (self.push(not(was))?, now),
                };
                self.both(Some(was), now)?
            }
        };
        let held = self.both(Some(ran), holds)?;
        // The value goes to the cell also where there was none before.
        let (leaves, more) = self.leaves_that_count(&like)?.ok_or(NO_KERNEL)?;
        self.with(Held::of_step(held), leaves.into_iter().chain(more))
    }

    /// A `smooth` that goes to this value within this time (STATE-24 to STATE-27).
    fn smooth(
        &mut self,
        at: At,
        (ran, before): (usize, &Held),
        value: &Held,
        time: &Held,
    ) -> Result<Held, &'static str> {
        let share = self.share_of_the_way(at, time)?;
        let time = self.number(time)?;
        let zero = self.push(Step::Literal(Scalar::Float(0.0)))?;
        let takes_time = self.push(Step::Call(Op::Less, vec![zero, time]))?;
        let goes = self.both(Some(ran), takes_time)?;
        let of = Texel::Smoothed(self.way_at(at));
        let smoothed = self.texel(&of, &[before.clone(), value.clone(), share])?;
        let held = self.either(goes, &smoothed, value)?;
        let (leaves, more) = self.leaves_that_count(value)?.ok_or(NO_KERNEL)?;
        self.with(held, leaves.into_iter().chain(more).chain([time]))
    }

    /// How much of the way the `smooth` at this place goes in this tick if it takes this time (STATE-24), as `covered`
    /// has it. It has a meaning only where the time is above zero.
    fn share_of_the_way(&mut self, at: At, time: &Held) -> Result<Held, &'static str> {
        if self.is_of_a_tick() {
            return self.share_in_this_tick(at, time);
        }
        // Where the length of the tick and the time are the same for all elements the CPU computes it once, rounded
        // exactly.
        let mut covers = |_: &mut Self, times: &[&Data]| match times {
            [Data::Duration(length), Data::Float(time)] => {
                let share = match time[0] > 0.0 {
                    true => covered(length[0].into(), time[0]),
                    false => 1.0,
                };
                Ok(Data::Float(vec![share].into()))
            }
            _ => unreachable!("the checker gives it a Float"),
        };
        let once = self
            .moment(at, Moment::TickDt)
            .and_then(|length| self.computed_before(&[length, time.clone()], &mut covers));
        if !matches!(once, Err(NO_KERNEL)) {
            return once;
        }
        let length = self.seconds_of_a_tick(at, |lapse| lapse.dt)?;
        self.goes_in(length, time)
    }

    /// The same in a tick that is computed ahead, where no two need to have the same length.
    fn share_in_this_tick(&mut self, at: At, time: &Held) -> Result<Held, &'static str> {
        // What lies in the body of an `every-when` adds up the lengths.
        if self.slower(at).is_some() {
            return Err(NO_KERNEL);
        }
        let once = self.found_before(slice::from_ref(time), &mut |builder, _, known| {
            let [Data::Float(time)] = known else {
                unreachable!("the checker gives it a Float")
            };
            match time[0] > 0.0 {
                true => builder.covers_in_this_tick(time[0]).map(Held::of_step),
                false => builder.float(1.0),
            }
        });
        if !matches!(once, Err(NO_KERNEL)) {
            return once;
        }
        let length = self.seconds_of_this_tick()?;
        self.goes_in(length, time)
    }

    /// How much of the way it goes in so many seconds.
    fn goes_in(&mut self, seconds: usize, time: &Held) -> Result<Held, &'static str> {
        let length = Held::of_step(seconds);
        let back = self.call(Op::Subtract, &[&length])?;
        let exponent = self.call(Op::Divide, &[&back, time])?;
        let left = self.name(Head::Exp, &[&exponent])?;
        let whole = self.float(1.0)?;
        self.call(Op::Subtract, &[&whole, &left])
    }

    /// `(entered?)` in this context, and in the body of this `every-when` in it.
    pub(super) fn entered(
        &mut self,
        context: At,
        reader: Option<At>,
    ) -> Result<Held, &'static str> {
        let entering = self.enters(context)?;
        let Some((body, node)) = reader else {
            return Ok(Held::of_step(entering));
        };
        if self.fed.is_some() {
            return Err(NO_KERNEL);
        }
        // Whether the context was entered since the last run (ENTER-08).
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let around = self.bodies[context.0]
            .state
            .and_then(|state| state.instance);
        let cells = &self.walk.now().cells;
        let places = around.zip(state.instance);
        let seen = places.and_then(|(around, of)| {
            let place = ((around, context.1), (of, node));
            cells.seen.get(&place)
        });
        let bits = around.and_then(|of| cells.branches.get(&(of, context.1)));
        let since = self.flag(|lane| {
            let bit = bits.and_then(|bits| bits.get(lane));
            let seen = seen.and_then(|seen| seen.get(lane)).copied().flatten();
            is_new(seen, bit.map_or(0, |bit| bit.entered))
        })?;
        let since = self.unless_reset(context, since, true)?;
        let or = Op::Library(Head::Or);
        self.value(Step::Call(or, vec![entering, since]))
    }

    /// Whether an element that computes something in this context enters it in this tick: the branch of
    /// an `if` or an `xfade` that it did not run in the tick before (ENTER-01), or the body of the
    /// `for-each`, where it is new (EACH-14).
    fn enters(&mut self, context: At) -> Result<usize, &'static str> {
        let elements = self.elements.as_ref().ok_or(NO_KERNEL)?;
        if let Some(&entering) = elements.entering.get(&context) {
            return Ok(entering);
        }
        let (body, node) = context;
        let of = &self.bodies[body];
        let state = of.state.ok_or(NO_KERNEL)?;
        let is_the_body = !of.is_main
            && matches!(&self.walk.scoped.roles[of.code.start],
            Role::ForEach { body, .. } if body[0] == node);
        let new = elements.new;
        let walk = self.walk.now();
        let round = std::mem::take(&mut self.round);
        let entering = match is_the_body {
            // The walk computes the first sample of an element.
            true if self.fed.is_some() => self.push(Step::Literal(Scalar::Bool(false)))?,
            true => self.flag(|lane| new[lane])?,
            false if self.fed.is_some() => {
                let bits = state
                    .instance
                    .and_then(|of| walk.cells.branches.get(&(of, node)));
                let bit = bits.and_then(|bits| bits.get(state.lane));
                let now = bit.is_none_or(|bit| !bit.was);
                let entering = self.enters_in_a_sample(context, now)?;
                self.unless_reset(context, entering, true)?
            }
            false => {
                let bits = state
                    .instance
                    .and_then(|of| walk.cells.branches.get(&(of, node)));
                let entering = self.flag(|lane| {
                    let bit = bits.and_then(|bits| bits.get(lane));
                    bit.is_none_or(|bit| !bit.was)
                })?;
                self.unless_reset(context, entering, true)?
            }
        };
        self.round = round;
        let elements = self.elements.as_mut().expect("it has some");
        elements.entering.insert(context, entering);
        Ok(entering)
    }

    /// All that the bodies write down, in the order in which the CPU does: first where state is taken
    /// away, then what ran, then the cells.
    pub(super) fn what_it_writes(&mut self) -> Result<Notes, &'static str> {
        let mut last = None;
        let notes = self.what_is_written(&mut last);
        if let Some(at) = last.filter(|_| notes.is_err()) {
            self.fails_in_a_tick(at);
        }
        notes
    }

    /// The same, and at which node it is.
    fn what_is_written(&mut self, last: &mut Option<At>) -> Result<Notes, &'static str> {
        let mut notes = Notes::default();
        let elements = self.elements.as_ref().expect("it has some");
        let marks = elements.marks.clone();
        let scoped = self.walk.scoped;
        let (mut ran, mut cells) = (Vec::new(), Vec::new());
        // The first node of a body stands before all others in it.
        for (&at, &mark) in &marks {
            *last = Some(at);
            let (body, node) = at;
            // The cells of parameters, or of binders, run with the body.
            let with_a_body = |callee: usize| {
                let params = self.walk.params(self.bodies[callee].code.start);
                params.into_owned().into_iter().filter_map(move |k| {
                    let name = scoped.cell_of(k)?;
                    Some((mark, (callee, name), None, (callee, k)))
                })
            };
            if !self.bodies[body].holds(node) {
                cells.extend(with_a_body(body));
                continue;
            }
            match &scoped.roles[node] {
                Role::Call { .. } => {
                    let callee = self.bodies[body].called[&node];
                    if self.walk.now().cells.keeps {
                        let at = (callee, self.bodies[callee].code.start);
                        notes.add(mark, at, None, Vec::new(), Wrote::Called);
                    }
                    cells.extend(with_a_body(callee));
                }
                Role::ForEach { .. } => {
                    // Without one no loop goes over its elements.
                    let elements = self.elements.as_ref().expect("it has some");
                    let filled = *elements.filled.get(&at).ok_or(NO_KERNEL)?;
                    let filled = notes.of(filled);
                    notes.add(mark, at, None, Vec::new(), Wrote::Elements(filled));
                }
                Role::Body { bound, .. } => {
                    let bound = bound.iter();
                    cells.extend(bound.filter_map(|&k| {
                        let name = scoped.cell_of(k)?;
                        Some((mark, (body, name), None, (body, k)))
                    }));
                }
                Role::Read(read) | Role::Fired(read) => {
                    if self.is_the_first_run(*read) {
                        notes.add(mark, at, None, Vec::new(), Wrote::Heard(*read));
                    }
                    if scoped.outside.reads[*read].is_input
                        && let Some(name) = scoped.cell_of(node)
                    {
                        cells.push((mark, (body, name), None, (body, node)));
                    }
                }
                Role::Prev {
                    target: Target::Expression(of) | Target::Unsaid(of),
                    ..
                } => cells.push((mark, at, None, (body, *of))),
                Role::Stateful { of, args, .. } => {
                    let of = match of {
                        Stateful::First | Stateful::Smooth => node,
                        _ => args[0],
                    };
                    cells.push((mark, at, None, (body, of)));
                }
                Role::ResetWhen { condition, .. } => {
                    let holds = self.number(&self.given((body, *condition)))?;
                    notes.add(mark, at, Some(holds), Vec::new(), Wrote::Reset);
                }
                Role::EveryWhen { body: last, .. } => {
                    ran.push((mark, at));
                    let elements = self.elements.as_ref().expect("it has some");
                    let [runs, _] = elements.every[&at];
                    let last = *last.last().expect("a body has an expression");
                    cells.push((mark, at, Some(runs), (body, last)));
                }
                Role::If { .. } | Role::Pulse { .. } => ran.push((mark, at)),
                Role::Look { of, on, .. } => {
                    if on.is_some() {
                        notes.add(mark, at, None, Vec::new(), Wrote::Since);
                    }
                    if let Some(of) = of.filter(|&of| self.asks_for(of)) {
                        notes.add(mark, at, None, Vec::new(), Wrote::Asked(of));
                    }
                }
                role @ (Role::Match { .. } | Role::Fade { .. }) => {
                    ran.push((mark, at));
                    let resets = matches!(role, Role::Fade { resets: true, .. });
                    for k in 0..self.bodies[body].taken(node).len() {
                        let branch = self.bodies[body].taken(node)[k].branch;
                        let Role::Branch { pattern, .. } = scoped.roles[branch] else {
                            unreachable!("a branch")
                        };
                        let leaves = pattern..scoped.ends[pattern];
                        let caught = leaves.filter_map(|leaf| Some((leaf, scoped.cell_of(leaf)?)));
                        let caught: Vec<(usize, usize)> = caught.collect();
                        if !resets && caught.is_empty() {
                            continue;
                        }
                        let taken = self.takes(at, branch)?;
                        for (leaf, name) in caught {
                            cells.push((mark, (body, name), taken, (body, leaf)));
                        }
                        if resets {
                            let enters = self.enters((body, branch))?;
                            let enters = self.both(taken, enters)?;
                            let at = (body, branch);
                            notes.add(mark, at, Some(enters), Vec::new(), Wrote::Reset);
                        }
                    }
                }
                _ => {}
            }
        }
        for (mark, at) in ran {
            *last = Some(at);
            self.what_ran(mark, at, &mut notes)?;
        }
        for (mark, at, under, of) in cells {
            *last = Some(of);
            let held = self.given(of);
            let held = self.with_times_in_words(&held)?;
            // What else counts there counts already: whoever needs the mark needs the value.
            let (leaves, _) = self.leaves_that_count(&held)?.ok_or(NO_KERNEL)?;
            let parts = leaves.len();
            notes.add(mark, at, under, leaves, Wrote::Cell(held, parts));
        }
        Ok(notes)
    }

    /// What this node writes down beside a cell.
    fn what_ran(&mut self, mark: usize, at: At, notes: &mut Notes) -> Result<(), &'static str> {
        let (body, node) = at;
        let scoped = self.walk.scoped;
        let branches: Vec<(usize, Option<usize>)> = match &scoped.roles[node] {
            Role::Pulse { .. } => {
                notes.add(mark, at, None, Vec::new(), Wrote::Pulse);
                return Ok(());
            }
            Role::EveryWhen { .. } => {
                let (context, slower) = self.clock_of(at)?;
                let elements = self.elements.as_ref().expect("it has some");
                let [_, due] = elements.every[&at];
                notes.add(mark, at, None, vec![due], Wrote::Every(context, slower));
                return Ok(());
            }
            Role::If { .. } => {
                let cases = scoped.cases(self.walk.tree, node);
                let (mut branches, mut others) = (Vec::new(), None);
                for (&condition, &value) in cases.conditions.iter().zip(&cases.values) {
                    let holds = self.number(&self.given((body, condition)))?;
                    let not = self.push(Step::Call(Op::Not, vec![holds]))?;
                    branches.push((value, Some(self.both(others, holds)?)));
                    others = Some(self.both(others, not)?);
                }
                branches.push((cases.last(), others));
                branches
            }
            role @ (Role::Match { .. } | Role::Fade { .. }) => {
                if let Role::Fade { time: Some(_), .. } = role {
                    self.what_it_keeps(mark, at, notes)?;
                }
                let branches = self.bodies[body].taken(node).iter();
                let branches: Vec<usize> = branches.map(|of| of.branch).collect();
                let of = branches.into_iter();
                let of = of.map(|branch| Ok((branch, self.takes(at, branch)?)));
                of.collect::<Result<_, &'static str>>()?
            }
            _ => return Ok(()),
        };
        for (branch, taking) in branches {
            let elements = self.elements.as_ref().expect("it has some");
            // Another version of the program may ask what this one does not.
            if self.is_asked(elements, (body, branch)) || self.walk.now().cells.keeps {
                let taking = match taking {
                    Some(taking) => taking,
                    None => self.push(Step::Literal(Scalar::Bool(true)))?,
                };
                notes.add(mark, (body, branch), None, vec![taking], Wrote::Branch);
            }
        }
        Ok(())
    }

    /// The branch in which this `every-when` runs, and the one around it: where nobody can write them down, or what it
    /// counts there hangs on a gap, there is no kernel.
    pub(super) fn clock_of(&self, at: At) -> Result<(At, Option<Slower>), &'static str> {
        let (body, node) = at;
        let Role::EveryWhen { branch, .. } = &self.walk.scoped.roles[node] else {
            unreachable!("an `every-when`")
        };
        let context = match branch {
            Some(branch) => (self.owner_of(body, *branch)?, *branch),
            None => match self.bodies[body].entered {
                Entered::In(context, _) => context,
                Entered::Outside([None, _]) if self.fed.is_some() => OUTSIDE_ALL,
                _ => return Err(NO_KERNEL),
            },
        };
        let slower = self.slower(at);
        match &slower {
            // The row knows how long its ticks were, and that none of its samples lies behind a gap (`Walk::block`).
            None | Some(Slower::Inside(_)) if self.fed.is_some() => self.has_room_to_count(at)?,
            Some(Slower::Outside(..)) if self.is_of_a_tick() => return Err(NO_KERNEL),
            _ => self.sees_no_gap(at)?,
        }
        Ok((context, slower))
    }

    /// Whether the row can count for this `every-when`: not where too many others stand around it, each in the body of the
    /// next one ([`DEEPEST`]).
    fn has_room_to_count(&self, at: At) -> Result<(), &'static str> {
        let around = std::iter::successors(Some(at), |&at| match self.slower(at) {
            Some(Slower::Inside(every)) => Some(every),
            _ => None,
        });
        match around.take(DEEPEST + 1).count() > DEEPEST {
            true => Err(NO_KERNEL),
            false => Ok(()),
        }
    }

    /// What an `xfade` with a `:time` keeps of each case.
    fn what_it_keeps(
        &mut self,
        mark: usize,
        at: At,
        notes: &mut Notes,
    ) -> Result<(), &'static str> {
        let elements = self.elements.as_ref().expect("it has some");
        let weights = &elements.weights[&at];
        let (kept, is_it) = (weights.cases.clone(), weights.is_it.clone());
        let (mut says, mut cases) = (Vec::new(), Vec::new());
        for (of, is_it) in kept.into_iter().zip(is_it) {
            says.push(match of.has {
                Some(has) => has,
                None => self.push(Step::Literal(Scalar::Bool(true)))?,
            });
            says.push(is_it);
            says.push(of.weight);
            let (leaves, _) = self.leaves_that_count(&of.value)?.ok_or(NO_KERNEL)?;
            cases.push((of, leaves.len()));
            says.extend(leaves);
        }
        notes.add(mark, at, None, says, Wrote::Cases(cases));
        Ok(())
    }

    /// The body in whose code the node stands.
    fn owner_of(&self, body: usize, node: usize) -> Result<usize, &'static str> {
        match self.owner(body, node) {
            Around::Body(owner) => Ok(owner),
            Around::Outside(..) => Err(NO_KERNEL),
        }
    }
}
