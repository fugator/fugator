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
//! What runs only in some elements, such as a branch of an `if`, writes only there. The kernel computes
//! both branches, so it says that too: the conditions around the place of each cell ([`Builder::runs`]).

use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use super::cells::Key;
use super::each::Each;
use super::held::{Held, What};
use super::instances::Types;
use super::kernel::{Around, At, Builder, Callee, Entered, NO_KERNEL, Ready, Slower};
use super::outside::Type;
use super::{Task, Walk, add, raster};
use crate::column::{Column, Data, Extent};
use crate::kernel::{Scalar, Step};
use crate::library::Head;
use crate::op::Op;
use crate::scope::{Role, Target};

/// What the body of a `for-each` becomes for the elements in one lane around it.
enum Built {
    /// These expressions outside it must be computed before.
    Needs(Vec<Task>),
    Kernel(Box<OfElements>),
}

/// The kernel of a body, and what to do with what it gives for each element.
struct OfElements {
    ready: Ready,
    /// The value of the body. The first texels that the kernel gives are its parts.
    value: Held,
    /// What comes after them.
    after: Vec<After>,
    /// For each body that is written out in it the call that calls it; none for that of the `for-each`.
    calls: Vec<Option<At>>,
}

/// What the CPU writes down once the kernel has given it, as if it had computed the node itself.
struct After {
    /// The node, or the name whose cell it is, and the body in which it stands.
    at: At,
    /// Whether the kernel gives first where it ran; else it did for each element.
    says_where: bool,
    what: Wrote,
}

enum Wrote {
    /// The cell holds this value.
    Cell(Held),
    /// A `reset-when` whose condition held, or a branch under `:inactive :reset` that was entered.
    Reset,
    /// A branch of an `if` or an `xfade`: whether it was taken.
    Branch,
    /// An `every-when`: whether it was due. Its context, and the `every-when` around it.
    Every(At, Option<Slower>),
    /// A `pulse-every`.
    Pulse,
    /// An `(entered?)` somewhere.
    Entered,
    /// A definition that was called: a swap looks for its call, whether or not it holds state.
    Called,
    /// Nothing. What was computed counts, though no value has it: it must be a finite number (IF-02).
    Nothing,
}

/// What a builder knows of the elements whose body it writes down.
pub(super) struct Elements<'w> {
    /// For each texel the lane of its element in the instance of the `for-each`.
    lanes: &'w [usize],
    /// The lanes there whose element is new in this tick (EACH-14).
    new: &'w [bool],
    /// Of each cell that the kernel reads, by its place, the step that says whether it holds a value,
    /// and that.
    cells: BTreeMap<At, (usize, Held)>,
    /// Of each context that an `(entered?)` reads, the step that says whether the element enters it.
    entering: BTreeMap<At, usize>,
    /// For each `every-when` the step that says whether its body runs, and the one that says whether it
    /// was due.
    every: BTreeMap<At, [usize; 2]>,
    /// The steps that say whether all of these hold, or do not.
    all: BTreeMap<Vec<(usize, bool)>, Option<usize>>,
}

/// The state of a body that is computed for elements.
#[derive(Clone, Copy)]
pub(super) struct State {
    /// The number of its instance, if it has one by now.
    instance: Option<usize>,
    /// The call that calls it; none for the body of the `for-each`.
    call: Option<At>,
}

/// What a device computes of a `for-each`.
pub(super) struct OnTheDevice {
    /// For each lane of the elements, whether its element is new.
    new: Vec<bool>,
    /// What the body gives for the elements so far, those of the lanes around one after another.
    values: Vec<Rc<Data>>,
    /// How many of these lanes are done.
    done: usize,
    /// What the kernel needs from outside, as far as it is not computed yet.
    pub(super) outside: Vec<Task>,
}

impl OnTheDevice {
    pub(super) fn of(new: Vec<bool>) -> OnTheDevice {
        OnTheDevice {
            new,
            values: Vec::new(),
            done: 0,
            outside: Vec::new(),
        }
    }

    /// The values of all elements in their order.
    pub(super) fn values(&self) -> Data {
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
                let given = &each.given;
                let built = self.kernel_of_elements(at, device, given, (lanes, elements))?;
                let of = match built {
                    Built::Needs(tasks) => {
                        device.outside = tasks;
                        return Ok(());
                    }
                    Built::Kernel(of) => of,
                };
                self.more_elements(of.ready.kernel.gives().len().saturating_mul(length))?;
                let row = u32::try_from(length).map_err(|_| raster::LARGE)?;
                let texels = self.all_of_the_device(&of.ready, Extent::of(&[row, 1]))?;
                let value = self.write_down(at, of, texels, (lanes, device.new.len()))?;
                device.values.push(Rc::new(value));
            }
            device.done += 1;
        }
        Ok(())
    }

    /// The kernel of the body for these elements of one lane around it, whose binders have these
    /// values; or what must be computed before.
    fn kernel_of_elements(
        &self,
        (instance, id): Key,
        device: &OnTheDevice,
        given: &[Data],
        (lanes, elements): (&[usize], Range<usize>),
    ) -> Result<Built, &'static str> {
        let mut builder = Builder::new(self);
        builder.elements = Some(Elements {
            lanes,
            new: &device.new,
            cells: BTreeMap::new(),
            entering: BTreeMap::new(),
            every: BTreeMap::new(),
            all: BTreeMap::new(),
        });
        let elements: Vec<usize> = elements.collect();
        let given = given.iter().map(|data| data.pick(&elements));
        let given = given.map(|data| builder.of_each_element(&data));
        let given = given.collect::<Result<_, _>>()?;
        let slower = self.slower(instance, id);
        let of = Callee {
            base: id,
            types: Rc::new(Types::default()),
            around: Around::Outside(instance, device.done),
            entered: Entered::Inside,
            slower: slower.map(|(every, of)| Slower::Outside(every, of[device.done])),
        };
        let body = builder.body(of, given)?;
        builder.bodies[body].state = Some(State {
            instance: self.cells.called_at((instance, id)),
            call: None,
        });
        let result = builder.result_of(body);
        let built = builder.walk_through(result);
        // What it met without them says nothing.
        if !builder.needs.is_empty() {
            return Ok(Built::Needs(builder.needs));
        }
        built?;
        let value = builder.given(result);
        let leaves = builder.leaves_that_count(&value, None)?;
        let (mut gives, more) = leaves.ok_or(NO_KERNEL)?;
        let mut after = Vec::new();
        builder.count_in(body, more, &mut gives, &mut after);
        builder.what_it_writes(&mut gives, &mut after)?;
        let calls = builder.bodies.iter();
        let calls = calls.map(|body| body.state.and_then(|state| state.call));
        let calls = calls.collect();
        // A value of the program from outside has no part.
        if gives.is_empty() {
            gives.push(builder.push(Step::Literal(Scalar::Bool(true)))?);
        }
        Ok(Built::Kernel(Box::new(OfElements {
            ready: builder.ready(gives)?,
            value,
            after,
            calls,
        })))
    }

    /// Writes down what the kernel gave for the elements in these lanes of so many, and gives the values
    /// of the body.
    fn write_down(
        &mut self,
        at: Key,
        of: Box<OfElements>,
        texels: Vec<Rc<Data>>,
        (lanes, many): (&[usize], usize),
    ) -> Result<Data, &'static str> {
        let mut texels = texels.into_iter();
        let value = self.data_of(&of.value, &mut texels, lanes.len());
        // For each lane the element in it; the others have a value of no meaning.
        let mut element = vec![0; many];
        let mut on = vec![false; many];
        for (k, &lane) in lanes.iter().enumerate() {
            (element[lane], on[lane]) = (k, true);
        }
        let in_the_lanes = |given: Option<Rc<Data>>| -> Vec<bool> {
            let given = given.expect("the kernel gives it");
            let Data::Bool(given) = &*given else {
                unreachable!("a condition is a Bool")
            };
            let lanes = element.iter().zip(&on);
            lanes.map(|(&k, &on)| on && given[k]).collect()
        };
        let mut instances = BTreeMap::new();
        for After {
            at: (body, node),
            says_where,
            what,
        } in of.after
        {
            let ran = match says_where {
                true => in_the_lanes(texels.next()),
                false => on.clone(),
            };
            let held = match &what {
                Wrote::Cell(held) => Some(self.data_of(held, &mut texels, lanes.len())),
                _ => None,
            };
            let holds = match &what {
                Wrote::Branch | Wrote::Every(..) => in_the_lanes(texels.next()),
                _ => Vec::new(),
            };
            if let Wrote::Nothing = what {
                texels.next();
                continue;
            }
            // Nor has the CPU an instance of what no element calls.
            if !ran.contains(&true) {
                continue;
            }
            let instance = self.instance_of_a_body(at, body, &of.calls, &mut instances);
            let here = (instance, node);
            match what {
                Wrote::Cell(_) => {
                    let held = held.expect("it is there").pick(&element);
                    self.written.push((here, Column::new(held, ran)));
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
                Wrote::Every((context, branch), slower) => {
                    let mut runs = holds.clone();
                    add(&mut runs, &self.cells.runs_after_a_swap(here, &ran)?);
                    let context = self.instance_of_a_body(at, context, &of.calls, &mut instances);
                    let context = Some(((context, branch), None));
                    self.cells.run(here, context, &runs);
                    let around = match slower {
                        None => vec![self.turn.tick_dt(); many],
                        Some(Slower::Outside(every, lane)) => {
                            vec![self.lengths[&every][lane]; many]
                        }
                        Some(Slower::Inside((body, every))) => {
                            let around =
                                self.instance_of_a_body(at, body, &of.calls, &mut instances);
                            let around = self.lengths.get(&(around, every));
                            around.cloned().unwrap_or_else(|| vec![0; many])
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
                Wrote::Entered => (self.asked, self.cells.entered) = (true, true),
                Wrote::Called | Wrote::Nothing => {}
            }
        }
        Ok(value)
    }

    /// The number of the instance of this body, a new one for a body that had none; those that are
    /// known by now.
    fn instance_of_a_body(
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
                    let instance = self.cells.instance(each);
                    known.insert(around, instance);
                    break instance;
                }
            }
        };
        for (body, call) in inside.into_iter().rev() {
            instance = self.cells.instance((instance, call));
            known.insert(body, instance);
        }
        instance
    }
}

impl<'t> Builder<'_, 't, '_, '_> {
    /// What each element has in a column with a lane for each of them.
    fn of_each_element(&mut self, data: &Data) -> Result<Held, &'static str> {
        let shape = self.shape_of(data, Type::Unknown)?.ok_or(NO_KERNEL)?;
        self.at_the_place(&shape)
    }

    /// The step of a `Bool` from outside for each element.
    fn flag(&mut self, of_lane: impl Fn(usize) -> bool) -> Result<usize, &'static str> {
        let elements = self.elements.as_ref().expect("it has some");
        let flags = elements.lanes.iter().map(|&lane| of_lane(lane)).collect();
        let raster = self.row(Data::Bool(flags))?;
        self.push(Step::Texel(raster))
    }

    /// The state of a body that this call in another one calls.
    pub(super) fn state_of_a_call(&self, (body, call): At) -> Option<State> {
        let of = self.bodies[body].state?;
        let instance = of.instance;
        Some(State {
            instance: instance.and_then(|of| self.walk.cells.called_at((of, call))),
            call: Some((body, call)),
        })
    }

    /// The nodes around this one in the body where it stands, from the inside out, each with the one in
    /// it that leads here; then those around the call of that body, up to the body of the `for-each`.
    fn around(&self, at: At) -> impl Iterator<Item = (At, usize)> {
        let mut here = Some(at);
        std::iter::from_fn(move || {
            loop {
                let (body, node) = here?;
                let around = self.walk.tree.around(node);
                match around.filter(|&around| around > self.bodies[body].code.start) {
                    Some(around) => {
                        here = Some((body, around));
                        return Some(((body, around), node));
                    }
                    None => here = self.bodies[body].state.and_then(|state| state.call),
                }
            }
        })
    }

    /// What holds, or does not, wherever this node is computed. It must be there by now.
    fn conditions(&self, at: At) -> Vec<(usize, bool)> {
        let mut all = Vec::new();
        for ((body, around), node) in self.around(at) {
            let number = |node: usize| {
                let held = self.given((body, node));
                self.number(&held).expect("a condition is a Bool")
            };
            match &self.walk.scoped.roles[around] {
                Role::If {
                    condition, then, ..
                } if node != *condition => all.push((number(*condition), node == *then)),
                Role::Branch { .. } => {
                    let form = self.walk.tree.around(around).expect("it is in a match");
                    all.extend(self.conditions_of_a_branch((body, form), around));
                }
                Role::EveryWhen { condition, .. } if node != *condition => {
                    let elements = self.elements.as_ref().expect("it has some");
                    all.push((elements.every[&(body, around)][0], true));
                }
                _ => {}
            }
        }
        all
    }

    /// Whether an element that computes a `match` or an `xfade` takes this branch of it: no one before
    /// it fits, and it does.
    fn conditions_of_a_branch(&self, (body, form): At, branch: usize) -> Vec<(usize, bool)> {
        let mut all = Vec::new();
        for of in self.bodies[body].taken(form) {
            if of.branch == branch {
                all.extend(of.fits.map(|fits| (fits, true)));
                break;
            }
            all.extend(of.fits.map(|fits| (fits, false)));
        }
        all
    }

    /// Whether all of these hold or do not, as they say; none where nothing is asked.
    fn all_hold(&mut self, conditions: Vec<(usize, bool)>) -> Result<Option<usize>, &'static str> {
        let elements = self.elements.as_ref().expect("it has some");
        if let Some(&all) = elements.all.get(&conditions) {
            return Ok(all);
        }
        let mut all = None;
        for &(step, holds) in &conditions {
            let step = match holds {
                true => step,
                false => self.push(Step::Call(Op::Not, vec![step]))?,
            };
            all = Some(self.both(all, step)?);
        }
        let elements = self.elements.as_mut().expect("it has some");
        elements.all.insert(conditions, all);
        Ok(all)
    }

    /// Where this node is computed: the step that says so; none where it is for each element.
    fn runs(&mut self, at: At) -> Result<Option<usize>, &'static str> {
        let conditions = self.conditions(at);
        self.all_hold(conditions)
    }

    /// Where one of these nodes is computed, as [`Builder::runs`] says it; none where there is no node.
    fn runs_one_of(&mut self, nodes: &[At]) -> Result<Option<Option<usize>>, &'static str> {
        let mut any = None;
        for &at in nodes {
            any = match (any, self.runs(at)?) {
                (_, None) => return Ok(Some(None)),
                (None, Some(step)) => Some(step),
                (Some(any), Some(step)) => {
                    let or = Op::Library(Head::Or);
                    Some(self.push(Step::Call(or, vec![any, step]))?)
                }
            };
        }
        Ok(any.map(Some))
    }

    /// The step that says whether a `reset-when` around this place takes away the state there, or a
    /// branch under `:inactive :reset` that is entered (FADE-25); none where there is no such one. It is
    /// asked only where the place is computed.
    fn resets(&mut self, at: At) -> Result<Option<usize>, &'static str> {
        let mut resets = Vec::new();
        let around: Vec<(At, usize)> = self.around(at).collect();
        for ((body, around), node) in around {
            match self.walk.scoped.roles[around] {
                Role::ResetWhen { condition, .. } if node != condition => {
                    resets.push(self.number(&self.given((body, condition)))?);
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
        let mut any = None;
        for step in resets {
            any = Some(match any {
                None => step,
                Some(any) => self.push(Step::Call(Op::Library(Head::Or), vec![any, step]))?,
            });
        }
        Ok(any)
    }

    /// This, where nothing has taken away the state at the place in this tick, else the other.
    fn unless_reset(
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

    /// What the cell at this place holds of each element, which is like this value: the step that says
    /// whether it holds one, and that.
    fn cell_of_each(&mut self, at: At, like: &Held) -> Result<(usize, Held), &'static str> {
        let elements = self.elements.as_ref().ok_or(NO_KERNEL)?;
        if let Some(cell) = elements.cells.get(&at) {
            return Ok(cell.clone());
        }
        let (body, node) = at;
        // One for each element of a list in the body has no place in the cells of a `for-each`.
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let walk = self.walk;
        let cell = state
            .instance
            .and_then(|of| walk.cells.values.get(&(of, node)));
        let lanes = elements.lanes;
        // It is there for every round that reads it later.
        let round = std::mem::take(&mut self.round);
        let held =
            self.flag(|lane| cell.is_some_and(|cell| cell.active.get(lane) == Some(&true)))?;
        let held = self.unless_reset(at, held, false)?;
        let value = match cell {
            Some(cell) => {
                // Of an element that has none it is any value.
                let last = cell.active.len() - 1;
                let lanes: Vec<usize> = lanes.iter().map(|&lane| lane.min(last)).collect();
                self.of_each_element(&cell.data.pick(&lanes))?
            }
            None => {
                let any = self.anything_like(like)?.ok_or(NO_KERNEL)?;
                self.of_each_element(&any.pick(&vec![0; lanes.len()]))?
            }
        };
        self.round = round;
        let elements = self.elements.as_mut().expect("it has some");
        elements.cells.insert(at, (held, value.clone()));
        Ok((held, value))
    }

    /// A `prev` that looks back at the cell at this place, with this start value (PREV-06).
    pub(super) fn looks_back(&mut self, at: At, start: &Held) -> Result<Held, &'static str> {
        if matches!(start.what, What::Unknown) {
            return Ok(What::Unknown.into());
        }
        let (held, value) = self.cell_of_each(at, start)?;
        self.either(held, &value, start)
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
        let (held, last) = self.cell_of_each(at, value)?;
        let holds = self.number(condition)?;
        let empty = self.push(Step::Call(Op::Not, vec![held]))?;
        let or = Op::Library(Head::Or);
        let due = self.push(Step::Call(or, vec![holds, empty]))?;
        let mut runs = due;
        let (_, node) = at;
        let cells = &self.walk.cells;
        if let Some(waiting) = cells.waiting(node) {
            let waits = self.flag(|lane| waiting.get(lane) == Some(&true))?;
            runs = self.push(Step::Call(or, vec![due, waits]))?;
        }
        let elements = self.elements.as_mut().expect("it has some");
        elements.every.insert(at, [runs, due]);
        let value = self.either(runs, value, &last)?;
        self.with(value, condition.step)
    }

    /// The beat of a `pulse-every` that counts to `n` (EVERY-14).
    pub(super) fn pulse(&mut self, at: At, n: u32) -> Result<Held, &'static str> {
        let (body, node) = at;
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let walk = self.walk;
        let counts = state
            .instance
            .and_then(|of| walk.cells.counts.get(&(of, node)));
        let beats = self.flag(|lane| {
            let count = counts.and_then(|counts| counts.get(lane));
            count.is_none_or(|count| count % u64::from(n) == 0)
        })?;
        self.unless_reset(at, beats, true).map(Held::of_step)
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
        // Whether the context was entered since the last run (ENTER-08).
        let state = self.bodies[body].state.ok_or(NO_KERNEL)?;
        let around = self.bodies[context.0]
            .state
            .and_then(|state| state.instance);
        let cells = &self.walk.cells;
        let places = around.zip(state.instance);
        let seen = places.and_then(|(around, of)| {
            let place = ((around, context.1), (of, node));
            cells.seen.get(&place)
        });
        let entries = around.and_then(|of| cells.branches.get(&(of, context.1)));
        let since = self.flag(|lane| {
            let entries = entries.and_then(|bits| bits.get(lane));
            let entries = entries.map_or(0, |bit| bit.entries);
            let seen = seen.and_then(|seen| seen.get(lane)).copied().flatten();
            seen != Some(entries)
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
        let is_the_body = matches!(&self.walk.scoped.roles[of.code.start],
            Role::ForEach { body, .. } if body[0] == node);
        let new = elements.new;
        let walk = self.walk;
        let round = std::mem::take(&mut self.round);
        let entering = match is_the_body {
            true => self.flag(|lane| new[lane])?,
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
    /// away, then what ran, then the cells. The steps that say it come behind the others.
    fn what_it_writes(
        &mut self,
        gives: &mut Vec<usize>,
        after: &mut Vec<After>,
    ) -> Result<(), &'static str> {
        let (mut resets, mut ran, mut cells) = (Vec::new(), Vec::new(), Vec::new());
        let (mut asks, mut calls) = (Vec::new(), Vec::new());
        let scoped = self.walk.scoped;
        for body in 0..self.bodies.len() {
            let Some(state) = self.bodies[body].state else {
                continue;
            };
            let code = self.bodies[body].code.clone();
            calls.extend(state.call.map(|call| ((body, code.start), call)));
            // The cell of a parameter, or of a binder, runs with the body.
            for param in self.walk.params(code.start) {
                if let Some(name) = scoped.cell_of(param) {
                    cells.push(((body, name), code.start, (body, param)));
                }
            }
            let mut nodes = code.start + 1..code.end;
            while let Some(node) = nodes.next() {
                let at = (body, node);
                let is_there = self.bodies[body].is_there(node);
                match &scoped.roles[node] {
                    // It has no state, or none that a kernel knows.
                    Role::Fn { .. } | Role::ForEach { .. } | Role::Generate { .. } => {
                        nodes.start = scoped.ends[node];
                    }
                    _ if !is_there => {}
                    Role::Body { bound, .. } => {
                        for &expression in bound {
                            if let Some(name) = scoped.cell_of(expression) {
                                cells.push(((body, name), node, (body, expression)));
                            }
                        }
                    }
                    Role::Prev {
                        target: Target::Expression(of) | Target::Given(of),
                        delay: None,
                        ..
                    } => cells.push((at, node, (body, *of))),
                    Role::EveryWhen { body: last, .. } => {
                        ran.push(at);
                        let last = *last.last().expect("a body has an expression");
                        cells.push((at, last, (body, last)));
                    }
                    Role::ResetWhen { .. } => resets.push(at),
                    Role::Entered { .. } => asks.push(at),
                    Role::If { .. } | Role::Pulse(_) => ran.push(at),
                    role @ (Role::Match { .. } | Role::Fade { .. }) => {
                        ran.push(at);
                        let is_reset = matches!(role, Role::Fade { resets: true, .. });
                        if is_reset {
                            asks.push(at);
                        }
                        for of in self.bodies[body].taken(node) {
                            if is_reset {
                                resets.push((body, of.branch));
                            }
                            let Role::Branch { pattern, .. } = scoped.roles[of.branch] else {
                                unreachable!("a branch")
                            };
                            for leaf in pattern..scoped.ends[pattern] {
                                if let Some(name) = scoped.cell_of(leaf) {
                                    cells.push(((body, name), leaf, (body, leaf)));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(asked) = self.runs_one_of(&asks)? {
            gives.extend(asked);
            after.push(After {
                at: (0, self.bodies[0].code.start),
                says_where: asked.is_some(),
                what: Wrote::Entered,
            });
        }
        if self.walk.cells.keeps {
            for (at, call) in calls {
                let runs = self.runs(call)?;
                gives.extend(runs);
                after.push(After {
                    at,
                    says_where: runs.is_some(),
                    what: Wrote::Called,
                });
            }
        }
        for (body, node) in resets {
            let mut conditions = self.conditions((body, node));
            let resets = match scoped.roles[node] {
                Role::ResetWhen { condition, .. } => self.number(&self.given((body, condition)))?,
                _ => {
                    let form = self.walk.tree.around(node).expect("it is in an xfade");
                    conditions.extend(self.conditions_of_a_branch((body, form), node));
                    self.enters((body, node))?
                }
            };
            conditions.push((resets, true));
            gives.extend(self.all_hold(conditions)?);
            after.push(After {
                at: (body, node),
                says_where: true,
                what: Wrote::Reset,
            });
        }
        for at in ran {
            self.what_ran(at, gives, after)?;
        }
        for (at, place, (body, of)) in cells {
            let runs = match place == self.bodies[body].code.start {
                // The call that calls it.
                true => match self.bodies[body].state.and_then(|state| state.call) {
                    Some(call) => self.runs(call)?,
                    None => None,
                },
                false => self.runs((body, place))?,
            };
            gives.extend(runs);
            let held = self.given((body, of));
            let leaves = self.leaves_that_count(&held, runs)?;
            let (leaves, more) = leaves.ok_or(NO_KERNEL)?;
            gives.extend(leaves);
            after.push(After {
                at,
                says_where: runs.is_some(),
                what: Wrote::Cell(held),
            });
            self.count_in(body, more, gives, after);
        }
        Ok(())
    }

    /// The kernel gives these steps too, though nothing comes of them.
    fn count_in(
        &self,
        body: usize,
        steps: Vec<usize>,
        gives: &mut Vec<usize>,
        after: &mut Vec<After>,
    ) {
        for step in steps {
            gives.push(step);
            after.push(After {
                at: (body, self.bodies[body].code.start),
                says_where: false,
                what: Wrote::Nothing,
            });
        }
    }

    /// What this node writes down beside a cell.
    fn what_ran(
        &mut self,
        at: At,
        gives: &mut Vec<usize>,
        after: &mut Vec<After>,
    ) -> Result<(), &'static str> {
        let (body, node) = at;
        let scoped = self.walk.scoped;
        let mut write = |builder: &mut Self, node: usize, says: Option<usize>, what: Wrote| {
            let runs = builder.runs(at)?;
            gives.extend(runs);
            gives.extend(says);
            after.push(After {
                at: (body, node),
                says_where: runs.is_some(),
                what,
            });
            Ok(())
        };
        match &scoped.roles[node] {
            Role::Pulse(_) => write(self, node, None, Wrote::Pulse),
            Role::EveryWhen { branch, .. } => {
                let context = match branch {
                    Some(branch) => (self.owner_of(body, *branch)?, *branch),
                    None => match self.bodies[body].entered {
                        Entered::In(context, _) => context,
                        _ => return Err(NO_KERNEL),
                    },
                };
                let slower = self.slower(at);
                let elements = self.elements.as_ref().expect("it has some");
                let [_, due] = elements.every[&at];
                write(self, node, Some(due), Wrote::Every(context, slower))
            }
            of => {
                let branches: Vec<(usize, Vec<(usize, bool)>)> = match of {
                    Role::If {
                        condition,
                        then,
                        otherwise,
                    } => {
                        let condition = self.number(&self.given((body, *condition)))?;
                        let of = [(*then, true), (*otherwise, false)];
                        of.map(|(branch, holds)| (branch, vec![(condition, holds)]))
                            .into()
                    }
                    Role::Fade { .. } => {
                        let taken = self.bodies[body].taken(node).iter();
                        let of =
                            taken.map(|of| (of.branch, self.conditions_of_a_branch(at, of.branch)));
                        of.collect()
                    }
                    // The branch of a `match` is no context (ENTER-01).
                    _ => return Ok(()),
                };
                for (branch, conditions) in branches {
                    let elements = self.elements.as_ref().expect("it has some");
                    // Another version of the program may ask what this one does not.
                    if elements.entering.contains_key(&(body, branch)) || self.walk.cells.keeps {
                        let mut all = self.conditions(at);
                        all.extend(conditions);
                        let taking = match self.all_hold(all)? {
                            Some(taking) => taking,
                            None => self.push(Step::Literal(Scalar::Bool(true)))?,
                        };
                        write(self, branch, Some(taking), Wrote::Branch)?;
                    }
                }
                Ok(())
            }
        }
    }

    /// The body in whose code the node stands.
    fn owner_of(&self, body: usize, node: usize) -> Result<usize, &'static str> {
        match self.owner(body, node) {
            Around::Body(owner) => Ok(owner),
            Around::Outside(..) => Err(NO_KERNEL),
        }
    }
}
