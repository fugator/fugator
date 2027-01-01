//! The instances of the calls.
//!
//! Every place that calls a `defop` or the value of a `fn` has an instance of its own, with cells
//! of its own (DEFOP-03, `20-expressions`, "Der Tick"). An instance is named by the way of calls
//! that leads to it: the instance its call stands in, and the place of the call. That pair gets a
//! number when the call is first computed, and keeps it while the program runs; the top level is
//! number 0. A `fn` has no state of its own and calls none (FN-02, FN-13), so the calls of its
//! value and what they call get a number for the tick alone.
//!
//! An instance computes in lanes. The top level has one, and a call has those of the instance it
//! stands in, of which it computes the ones that reach it: one instance for all of them, under
//! their mask. What computes a body for many places at once makes an instance with a lane for each
//! place, as a `filter` and a `for-each` do for their elements ([`super::each`]) and a `generate`
//! for its texels ([`super::raster`]). The code of a `fn` reads names, and the
//! context of `(entered?)`, in the instance it stands in, which can have other lanes; so an
//! instance knows for each of its lanes which one is meant there, always in the next instance
//! outward.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use super::cells::{Element, Key};
use super::collections::EXPRESSION;
use super::function::Applied;
use super::lacking::Lacks;
use super::late::{Arg, Late};
use super::literal::literal;
use super::{Task, Todo, Walk, either};
use crate::column::{Column, Data, Mask};
use crate::island::Lapse;
use crate::part::FAULT;
use crate::read::Item;
use crate::scope::{Declared, Role};

/// The number of the instance of the top level.
pub(super) const TOP: usize = 0;

/// The first number of an instance without state.
pub(super) const STATELESS: usize = usize::MAX / 2 + 1;

/// Whether an instance has its number for longer than a tick.
pub(super) fn lasts(instance: usize) -> bool {
    instance < STATELESS
}

/// For each lane of an instance, the lane of another one that it reads.
pub(super) type Lanes = Arc<[usize]>;

/// A context of `(entered?)` or of `tick-dt`: a branch or an `every-when` with its instance, and the
/// lanes there.
pub(super) type Context = (Key, Lanes);

/// How many instances the engine computes in one tick before it stops, and how many places their
/// expressions have together ([`weight`]). Calls of calls multiply, so a short program can ask for
/// more than any memory holds.
pub(super) const MOST_INSTANCES: usize = 4096;
pub(super) const MOST_PLACES: usize = 1 << 22;

/// The reason to stop at more.
pub(super) const INSTANCES: &str = "more instances than the engine counts";

/// How many calls of recursive operators may lie in one another (PURE-59).
const MOST_DEEP: usize = 1000;

/// One instance in one tick.
pub(super) struct Frame {
    /// How many calls of recursive operators lead to it (PURE-31).
    deep: usize,
    /// The first node of its code: the `defop`, the `fn`, the `for-each`, or 0 for the top level.
    base: usize,
    /// The number of the expression that may stand and of which it computes a part ([`super::stands`]), 0 for
    /// none.
    made_for: usize,
    /// How many lanes it has.
    lanes: usize,
    /// Whether no state can arise in it.
    stateless: bool,
    /// Whether it computes on the GPU (GPU-01).
    on_the_gpu: bool,
    /// What the type variables of its operator stand for.
    types: Types,
    /// For the call of a `fn`, the instance the `fn` stands in, and for the elements of a
    /// `for-each` that of the `for-each`: what its code does not hold is found there (FN-03,
    /// EACH-13).
    around: Option<(usize, Lanes)>,
    /// How many instances lie around it in this way.
    outward: usize,
    /// A column for each node of its code that has been computed.
    columns: Vec<Option<Arc<Column>>>,
    /// The places of those, some of them more than once: a program has far more nodes than most ticks compute.
    filled: Vec<usize>,
    /// For a node without one whose value a device computes that.
    late: Notes<Arc<Late>>,
    /// For a node that is computed and has no value in some lanes, why (FAIL-01).
    lacks: Notes<Lacks>,
    /// For each call of a `defop` in it and each `for-each` that has begun, the instance it computes in.
    called: Notes<usize>,
    /// The lanes in which a node of it has done what it does once its condition or arguments are computed.
    begun: Notes<Mask>,
    /// How many of the elements of the tick are parts of the values in these.
    pub(super) elements: usize,
    /// The branch of an `if` that is the context of `(entered?)` around the call, none on the top
    /// level (ENTER-02).
    branch: Option<Context>,
    /// The innermost `every-when` inside that context in whose body the call stands (ENTER-08).
    reader: Option<Context>,
    /// The innermost `every-when` in whose body the call stands, for `tick-dt` (EVERY-07).
    slower: Option<Context>,
    /// The call of an operator that computes it; none for the top level, a `fn` and the elements of
    /// a `for-each`.
    call: Option<Key>,
    /// The call of a function that computes it.
    from: Option<Key>,
    /// The bare name of an operator that it computes, which stands in the instance around.
    name: Option<usize>,
    /// Its parameters that its call gives no value and whose defaults it computes itself, before its body.
    owed: Vec<usize>,
    /// For a step of a `sequence`, the node of that, and how many steps it has come to before in this tick.
    step: Option<(usize, usize)>,
    /// For the elements of a `for-each` without state which one each lane is, where a `new-id` asks for it.
    pub(super) for_ids: Vec<Element>,
}

impl Frame {
    /// Whether this node belongs to its code. The node of its code itself stands around it, but a step is that node.
    pub(super) fn holds(&self, node: usize) -> bool {
        let first = self.base + usize::from(self.step.is_none());
        node >= first && node - self.base < self.columns.len()
    }

    /// Where its code or its call stands, as a place of another instance with the lane there for each lane here: that of a
    /// `fn`, the elements of a `for-each` and a step in the code around it, that of an operator in the branch around its
    /// call, and none where no branch is there.
    pub(super) fn stands_at(&self) -> Option<(Key, &Lanes)> {
        match &self.around {
            Some((around, lanes)) => Some(((*around, self.name.unwrap_or(self.base)), lanes)),
            None => self.branch.as_ref().map(|(branch, lanes)| (*branch, lanes)),
        }
    }
}

/// Something at some of the nodes of an instance, in their order.
struct Notes<T>(Vec<(usize, T)>);

impl<T> Notes<T> {
    /// Where it stands for this node, or where it would.
    fn place(&self, node: usize) -> Result<usize, usize> {
        // Mostly the node is the last one, or comes after it.
        match self.0.last() {
            Some(&(last, _)) if last == node => Ok(self.0.len() - 1),
            Some(&(last, _)) if last > node => self.0.binary_search_by_key(&node, |of| of.0),
            _ => Err(self.0.len()),
        }
    }

    fn get(&self, node: usize) -> Option<&T> {
        self.place(node).ok().map(|k| &self.0[k].1)
    }

    fn insert(&mut self, node: usize, of: T) {
        match self.place(node) {
            Ok(k) => self.0[k].1 = of,
            Err(k) => self.0.insert(k, (node, of)),
        }
    }

    fn remove(&mut self, node: usize) -> Option<T> {
        self.place(node).ok().map(|k| self.0.remove(k).1)
    }

    fn values(&self) -> impl Iterator<Item = &T> {
        self.0.iter().map(|(_, of)| of)
    }
}

impl<T> Default for Notes<T> {
    fn default() -> Notes<T> {
        Notes(Vec::new())
    }
}

impl Frame {
    /// The top level of a program, but for its columns.
    fn top() -> Frame {
        Frame {
            deep: 0,
            base: 0,
            made_for: 0,
            lanes: 1,
            stateless: false,
            on_the_gpu: false,
            types: Types::default(),
            around: None,
            outward: 0,
            columns: Vec::new(),
            filled: Vec::new(),
            late: Notes::default(),
            lacks: Notes::default(),
            called: Notes::default(),
            begun: Notes::default(),
            elements: 0,
            branch: None,
            reader: None,
            slower: None,
            call: None,
            from: None,
            name: None,
            owed: Vec::new(),
            step: None,
            for_ids: Vec::new(),
        }
    }

    /// Its memory serves this one from now on, with places for so many nodes.
    fn becomes(&mut self, frame: Frame, nodes: usize) {
        *self = Frame {
            columns: std::mem::take(&mut self.columns),
            filled: std::mem::take(&mut self.filled),
            late: std::mem::take(&mut self.late),
            lacks: std::mem::take(&mut self.lacks),
            called: std::mem::take(&mut self.called),
            begun: std::mem::take(&mut self.begun),
            ..frame
        };
        // A small one does not keep the memory of a large one.
        if self.columns.capacity() > 64 + 4 * nodes {
            self.columns = Vec::new();
        }
        self.columns.resize(nodes, None);
    }

    /// Nothing is left of it but its memory.
    fn empty(&mut self) {
        for place in self.filled.drain(..) {
            self.columns[place] = None;
        }
        self.late.0.clear();
        self.lacks.0.clear();
        self.called.0.clear();
        self.begun.0.clear();
        self.for_ids.clear();
        (self.around, self.branch, self.reader, self.slower) = (None, None, None, None);
        self.owed.clear();
        self.types.of.clear();
    }

    /// The instance in which the call at this node computes, once it has begun.
    pub(super) fn called(&self, node: usize) -> Option<usize> {
        self.called.get(node).copied()
    }

    pub(super) fn calls(&mut self, node: usize, callee: usize) {
        self.called.insert(node, callee);
    }

    /// The lanes in which the node has begun, if it has in any.
    pub(super) fn begun(&self, node: usize) -> Option<&Mask> {
        self.begun.get(node)
    }

    /// The node has begun in these lanes, too.
    pub(super) fn begins(&mut self, node: usize, lanes: Mask) {
        let lanes = match self.begun.get(node) {
            Some(begun) => either(begun, &lanes),
            None => lanes,
        };
        self.begun.insert(node, lanes);
    }

    /// The node begins anew.
    pub(super) fn begins_anew(&mut self, node: usize) {
        self.begun.remove(node);
    }

    /// Now it computes a step of this `sequence`, the one with this number in the tick.
    pub(super) fn is_a_step(&mut self, sequence: usize, number: usize) {
        self.step = Some((sequence, number));
    }

    /// The `sequence` of which it computes a step, and the number of that in the tick. Its lanes are those of the
    /// instance around it.
    pub(super) fn step(&self) -> Option<(usize, usize)> {
        self.step
    }

    /// Where the function is called that it computes, if it computes one.
    pub(super) fn from(&self) -> Option<Key> {
        self.from
    }

    pub(super) fn base(&self) -> usize {
        self.base
    }

    pub(super) fn lanes(&self) -> usize {
        self.lanes
    }

    pub(super) fn outward(&self) -> usize {
        self.outward
    }

    pub(super) fn is_stateless(&self) -> bool {
        self.stateless
    }

    /// Whether something can stand in it by itself (INCR-19, INCR-21).
    pub(super) fn lets_stand(&self) -> bool {
        !self.stateless && self.deep == 0
    }

    /// Whether it computes on the GPU, as for each texel (GPU-01).
    pub(super) fn computes_on_the_gpu(&self) -> bool {
        self.on_the_gpu
    }

    /// The nodes of its code.
    pub(super) fn nodes(&self) -> Range<usize> {
        self.base..self.base + self.columns.len()
    }

    /// Each node of its code that has a value in some lane, or none and why.
    pub(super) fn all_computed(
        &self,
    ) -> impl Iterator<Item = (usize, Option<&Arc<Column>>, Option<&Lacks>)> {
        let columns = self.columns.iter().enumerate();
        columns.filter_map(|(k, column)| {
            let node = self.base + k;
            let lacks = match self.lacks.0.is_empty() {
                true => None,
                false => self.lacks.get(node),
            };
            let column = column.as_ref().or_else(|| match self.late.0.is_empty() {
                true => None,
                false => self.late.get(node).map(|late| late.column()),
            });
            (column.is_some() || lacks.is_some()).then_some((node, column, lacks))
        })
    }

    pub(super) fn made_for(&self) -> usize {
        self.made_for
    }

    pub(super) fn branch(&self) -> Option<&Context> {
        self.branch.as_ref()
    }

    pub(super) fn reader(&self) -> Option<&Context> {
        self.reader.as_ref()
    }

    pub(super) fn slower(&self) -> Option<&Context> {
        self.slower.as_ref()
    }

    pub(super) fn types(&self) -> &Types {
        &self.types
    }

    /// The parameters whose defaults it computes itself.
    pub(super) fn owed(&self) -> &[usize] {
        &self.owed
    }

    /// The instance that its code stands in, if it stands in one.
    pub(super) fn around(&self) -> Option<&(usize, Lanes)> {
        self.around.as_ref()
    }

    /// The call of an operator that computes it.
    pub(super) fn call(&self) -> Option<Key> {
        self.call
    }

    /// The bare name of an operator that it computes for a call of the value of that name.
    pub(super) fn name(&self) -> Option<usize> {
        self.name
    }

    /// The column of a node of its code, if it has been computed in any lane. For one that comes late the CPU waits.
    pub(super) fn column(&self, node: usize) -> Option<&Column> {
        match &self.columns[node - self.base] {
            Some(column) => Some(column),
            None => self.late.get(node).map(|late| &**late.column()),
        }
    }

    /// The lanes in which a node of its code has been computed, if there are any.
    pub(super) fn computed(&self, node: usize) -> Option<&[bool]> {
        match &self.columns[node - self.base] {
            Some(column) => Some(&column.active),
            None => self.late.get(node).map(|_| &[true][..]),
        }
    }

    /// The value of a node of its code for which the CPU would have to wait.
    pub(super) fn late(&self, node: usize) -> Option<&Arc<Late>> {
        self.late.get(node).filter(|late| late.waits())
    }

    /// This value of a node of its code comes late. It has one lane.
    pub(super) fn comes_late(&mut self, node: usize, late: Arc<Late>) {
        self.late.insert(node, late);
    }

    /// Nothing is computed any more for these nodes.
    pub(super) fn forget(&mut self, nodes: Range<usize>) {
        self.columns[nodes.start - self.base..nodes.end - self.base].fill(None);
        self.late.0.retain(|(node, _)| !nodes.contains(node));
    }

    /// So many lanes, of which the new ones have computed nothing and see nothing yet.
    fn grow(&mut self, lanes: usize) {
        fn grow<T>(seen: &mut Option<(T, Lanes)>, lanes: usize) {
            if let Some((_, seen)) = seen {
                let new = lanes - seen.len();
                *seen = seen.iter().copied().chain(vec![0; new]).collect();
            }
        }
        grow(&mut self.around, lanes);
        grow(&mut self.branch, lanes);
        grow(&mut self.reader, lanes);
        grow(&mut self.slower, lanes);
        for (node, late) in std::mem::take(&mut self.late).0 {
            self.columns[node - self.base] = Some(Arc::clone(late.column()));
            self.filled.push(node - self.base);
        }
        for column in self.columns.iter_mut().flatten() {
            Arc::make_mut(column).grow(lanes);
        }
        for (_, lacks) in &mut self.lacks.0 {
            lacks.resize(lanes, None);
        }
        for (_, begun) in &mut self.begun.0 {
            let new = vec![false; lanes - begun.len()];
            *begun = begun.iter().copied().chain(new).collect();
        }
        self.lanes = lanes;
    }

    /// The column takes over the lanes in which this one is computed.
    pub(super) fn set(&mut self, node: usize, column: impl Into<Arc<Column>>) {
        let column = column.into();
        match &mut self.columns[node - self.base] {
            place @ None => {
                *place = Some(column);
                self.filled.push(node - self.base);
            }
            place => {
                let mut old = place.take().map(Arc::unwrap_or_clone);
                Column::keep(&mut old, Arc::unwrap_or_clone(column));
                *place = old.map(Arc::new);
            }
        }
    }

    /// The column that a node of its code shares with another one.
    pub(super) fn shared(&self, node: usize) -> Option<&Arc<Column>> {
        let column = self.columns[node - self.base].as_ref();
        column.or_else(|| self.late.get(node).map(|late| late.column()))
    }

    /// A node that has not been computed takes the column of another one.
    pub(super) fn share(&mut self, node: usize, column: Arc<Column>) {
        if !self.late.0.is_empty() {
            self.late.remove(node);
        }
        self.columns[node - self.base] = Some(column);
        self.filled.push(node - self.base);
    }

    /// Why this node has no value, in each lane in which it is computed and has none.
    pub(super) fn lacks(&self, node: usize) -> Option<&Lacks> {
        self.lacks.get(node)
    }

    /// Whether it lies in a call of a recursive operator.
    pub(super) fn is_in_a_recursion(&self) -> bool {
        self.deep > 0
    }

    /// Whether it is the instance of a call that fails, as it is one more than may lie in one another (PURE-59).
    pub(super) fn is_too_deep(&self) -> bool {
        self.deep > MOST_DEEP
    }

    /// The node has no value in the lanes for which this says why.
    pub(super) fn has_no_value(&mut self, node: usize, why: Lacks) {
        let mut lacks = self.lacks.remove(node).unwrap_or_default();
        lacks.resize(why.len(), None);
        for (lack, why) in lacks.iter_mut().zip(why) {
            *lack = why.or(lack.take());
        }
        self.lacks.insert(node, lacks);
    }

    /// What more lanes of a call see around them.
    fn reach(&mut self, of: Callee, active: &[bool]) {
        fn meet<T>(seen: &mut Option<(T, Lanes)>, more: Option<(T, Lanes)>, active: &[bool]) {
            let (Some((_, seen)), Some((_, more))) = (seen, more) else {
                return;
            };
            let seen = Arc::make_mut(seen);
            for (lane, _) in active.iter().enumerate().filter(|&(_, &a)| a) {
                seen[lane] = more[lane];
            }
        }
        meet(&mut self.around, of.around, active);
        meet(&mut self.branch, of.branch, active);
        meet(&mut self.reader, of.reader, active);
        meet(&mut self.slower, of.slower, active);
    }
}

/// The instances that a tick computes, by their numbers: those with state from 0 on, and those without
/// from [`STATELESS`] on.
#[derive(Default)]
pub(super) struct Frames {
    /// The place of each among all, [`NOWHERE`] for one that does not compute.
    places: [Vec<usize>; 2],
    all: Vec<Frame>,
    /// The places of those that nobody reads any more, for others to use their memory.
    free: Vec<usize>,
    /// For those who compute, what is still to compute and what an expression needs: empty here, and as many pairs as were in use
    /// at the same time.
    lists: Vec<(Vec<Todo>, Vec<Task>)>,
}

const NOWHERE: usize = usize::MAX;

/// What it holds beside the memory belongs to one tick.
impl Clone for Frames {
    fn clone(&self) -> Frames {
        Frames::default()
    }
}

impl Frames {
    /// A tick begins with the top level of a program of so many nodes.
    pub(super) fn begin(&mut self, nodes: usize) {
        self.insert(TOP, Frame::top(), nodes);
    }

    /// Only the memory is left of them once a tick has ended.
    pub(super) fn at_the_end(mut self) -> Frames {
        for place in self.places.iter_mut().flat_map(|of| of.drain(..)) {
            if place != NOWHERE {
                self.all[place].empty();
            }
        }
        // Where the next tick makes the same ones in the same order, each finds its own memory.
        self.free.clear();
        self.free.extend((0..self.all.len()).rev());
        self
    }

    /// Two empty lists for someone who computes, with the memory of those that came back last.
    pub(super) fn two_lists(&mut self) -> (Vec<Todo>, Vec<Task>) {
        self.lists.pop().unwrap_or_else(|| {
            #[cfg(test)]
            tests::ANEW.with(|anew| anew.update(|count| count + 1));
            Default::default()
        })
    }

    /// They are empty again, and others may have them. Those of an unusually long list do not keep all of its memory.
    pub(super) fn takes_back(&mut self, (mut todo, mut needs): (Vec<Todo>, Vec<Task>)) {
        const STAYS: usize = 1 << 12;
        debug_assert!(todo.is_empty() && needs.is_empty(), "all is computed");
        todo.shrink_to(STAYS);
        needs.shrink_to(STAYS);
        self.lists.push((todo, needs));
    }

    /// Where the place of the instance stands.
    fn of(instance: usize) -> (usize, usize) {
        match instance.checked_sub(STATELESS) {
            None => (0, instance),
            Some(instance) => (1, instance),
        }
    }

    fn place(&self, instance: usize) -> Option<usize> {
        let (of, k) = Frames::of(instance);
        let place = self.places[of].get(k).copied();
        place.filter(|&place| place != NOWHERE)
    }

    pub(super) fn len(&self) -> usize {
        self.all.len() - self.free.len()
    }

    /// Whether this tick has made the instance.
    pub(super) fn has(&self, instance: usize) -> bool {
        self.place(instance).is_some()
    }

    /// All that this tick has made and somebody may still read.
    pub(super) fn all(&self) -> impl Iterator<Item = (usize, &Frame)> {
        let numbers = self.places.iter().zip([0, STATELESS]);
        let numbers = numbers.flat_map(|(of, first)| {
            of.iter()
                .enumerate()
                .map(move |(k, &place)| (first + k, place))
        });
        let made = numbers.filter(|&(_, place)| place != NOWHERE);
        made.map(|(instance, place)| (instance, &self.all[place]))
    }

    pub(super) fn get_mut(&mut self, instance: &usize) -> Option<&mut Frame> {
        let place = self.place(*instance)?;
        Some(&mut self.all[place])
    }

    /// The instance computes in this frame, with places for so many nodes.
    fn insert(&mut self, instance: usize, frame: Frame, nodes: usize) {
        self.remove(instance);
        let place = self.free.pop().unwrap_or_else(|| {
            self.all.push(Frame::top());
            self.all.len() - 1
        });
        self.all[place].becomes(frame, nodes);
        let (of, k) = Frames::of(instance);
        let places = &mut self.places[of];
        if places.len() <= k {
            places.resize(k + 1, NOWHERE);
        }
        places[k] = place;
    }

    /// Nobody reads the instance any more.
    fn remove(&mut self, instance: usize) {
        if let Some(place) = self.place(instance) {
            self.all[place].empty();
            self.free.push(place);
            let (of, k) = Frames::of(instance);
            self.places[of][k] = NOWHERE;
        }
    }
}

impl std::ops::Index<&usize> for Frames {
    type Output = Frame;

    fn index(&self, instance: &usize) -> &Frame {
        let (of, k) = Frames::of(*instance);
        self.all.get(self.places[of][k]).expect("it computes")
    }
}

/// The types that the type variables of an operator stand for in a call of it (TYPE-18).
#[derive(Clone, Default, PartialEq)]
pub(super) struct Types {
    /// The first of the variables, which stand in a row.
    pub(super) first: usize,
    pub(super) of: Vec<Declared>,
}

impl Types {
    pub(super) fn get(&self, variable: usize) -> Option<&Declared> {
        self.of.get(variable.checked_sub(self.first)?)
    }

    /// The type with what they say in the place of its variables; nobody knows one that they do not name.
    pub(super) fn put_in(&self, of: &Declared) -> Declared {
        match of {
            Declared::Variable(variable) => {
                self.get(*variable).cloned().unwrap_or(Declared::Untyped)
            }
            of => of.with_args(|part| self.put_in(part)),
        }
    }

    /// What those of an operator stand for at a use of it that fixed these.
    pub(super) fn at_a_use(&self, variables: &Range<usize>, fixed: &[Declared]) -> Types {
        Types {
            first: variables.start,
            of: fixed.iter().map(|of| self.put_in(of)).collect(),
        }
    }
}

/// What a call computes, and where its code stands: as [`crate::column::Function`], where a
/// `defop` that is called by its name stands in no instance.
pub(super) struct Callee {
    /// The node of its code: a `defop` or the method of an instance, a `fn`, or a `for-each` for its
    /// elements.
    pub(super) base: usize,
    pub(super) types: Types,
    /// Whether no state can arise in it.
    pub(super) stateless: bool,
    pub(super) around: Option<(usize, Lanes)>,
    pub(super) branch: Option<Context>,
    pub(super) reader: Option<Context>,
    pub(super) slower: Option<Context>,
    /// The bare name of the operator that it computes: the call of that stands there (RAND-11).
    pub(super) name: Option<usize>,
    /// The parameters whose defaults it computes ([`Walk::owed_by`]).
    pub(super) owed: Vec<usize>,
}

/// How much of the memory of a tick these columns take, sixteen lanes as much as a place.
fn weight(columns: usize, lanes: usize) -> usize {
    columns * (1 + lanes / 16)
}

impl<'t> Walk<'t, '_, '_> {
    /// The instance whose code holds the node, as seen from `instance`: itself, or one around
    /// the `fn` it computes, then with the lane there for each lane here.
    pub(super) fn owner(&self, mut instance: usize, node: usize) -> (usize, Option<Lanes>) {
        let mut seen: Option<Lanes> = None;
        loop {
            let frame = &self.frames[&instance];
            let inside = frame.holds(node);
            match &frame.around {
                Some((around, _)) if !inside && frame.step.is_some() => instance = *around,
                Some((around, lanes)) if !inside => {
                    seen = Some(match seen {
                        None => lanes.clone(),
                        Some(seen) => seen.iter().map(|&lane| lanes[lane]).collect(),
                    });
                    instance = *around;
                }
                _ => return (instance, seen),
            }
        }
    }

    /// This node of the code of the instance or of one around it, as a context.
    pub(super) fn own(&self, instance: usize, node: usize) -> Context {
        let (owner, lanes) = self.owner(instance, node);
        let all = || (0..self.frames[&instance].lanes).collect();
        ((owner, node), lanes.unwrap_or_else(all))
    }

    /// The context of what stands in `branch` and in the body of `reader` in this instance, as
    /// far as they are its own; else that of its call.
    pub(super) fn context(
        &self,
        instance: usize,
        branch: Option<usize>,
        reader: Option<usize>,
    ) -> (Option<Context>, Option<Context>) {
        let frame = &self.frames[&instance];
        // The key of a `for-each` stands in the context around it (EACH-13), and is computed apart.
        let own = |node: Option<usize>| Some(self.own(instance, node?));
        let outer = match branch {
            Some(_) => None,
            None => frame.reader.clone(),
        };
        (
            own(branch).or_else(|| frame.branch.clone()),
            own(reader).or(outer),
        )
    }

    /// The values of these arguments of a call, in its lanes.
    pub(super) fn given(&self, instance: usize, args: &[usize], active: &Mask) -> Vec<Arg> {
        let frame = &self.frames[&instance];
        let given = args.iter().map(|&arg| match self.default(arg, active) {
            Some(default) => default.into(),
            None => match (frame.late(arg), &active[..]) {
                (Some(late), [true]) => Arg::Late(Arc::clone(late)),
                _ => match frame.shared(arg) {
                    Some(column) => Column::in_lanes(column, active).into(),
                    // That of a parameter `_` needs no value.
                    None => {
                        let nothing = Data::Unit(vec![(); active.len()]);
                        Column::new(nothing, active.clone()).into()
                    }
                },
            },
        });
        given.collect()
    }

    /// Makes the instance of a call, or adds these lanes to it, with these values of the
    /// parameters. Its number.
    pub(super) fn enter(
        &mut self,
        at: Key,
        of: Callee,
        given: Vec<impl Into<Arg>>,
        active: &[bool],
    ) -> Result<usize, &'static str> {
        let callee = match self.called(at) {
            Some(callee) => {
                self.reach(callee, of, active);
                callee
            }
            None => {
                let callee = self.make(at, of, active.len())?;
                self.calls(at, callee);
                callee
            }
        };
        self.give(callee, given)?;
        Ok(callee)
    }

    /// Whether this computes on the GPU (GPU-05).
    pub(super) fn is_on_the_gpu(&self, (instance, _): Key) -> bool {
        self.frames[&instance].on_the_gpu
    }

    /// What this calls computes on the GPU, and so does what that calls (GPU-05).
    pub(super) fn calls_on_the_gpu(&mut self, at: Key) {
        let applied = self.applied.get(&at).into_iter().flatten();
        let called = self.called(at).into_iter();
        for callee in called.chain(applied.map(|part| part.callee)) {
            let frame = self.frames.get_mut(&callee).expect("it has begun");
            frame.on_the_gpu = true;
        }
    }

    /// Adds these lanes to an instance.
    pub(super) fn reach(&mut self, callee: usize, of: Callee, active: &[bool]) {
        let frame = self.frames.get_mut(&callee).expect("it computes");
        frame.reach(of, active);
    }

    /// Gives an instance the values of its parameters.
    pub(super) fn give(
        &mut self,
        callee: usize,
        given: Vec<impl Into<Arg>>,
    ) -> Result<(), &'static str> {
        let params = self.params(self.frames[&callee].base).into_owned();
        let is_stateless = self.frames[&callee].stateless;
        for (column, param) in given.into_iter().zip(params) {
            // Nobody reads that of a `_`, and it computes a default itself.
            if self.lacks_any && !self.is_named(param) || self.frames[&callee].owed.contains(&param)
            {
                continue;
            }
            let cell = self.scoped.cell_of(param).filter(|_| !is_stateless);
            let mut column = match column.into() {
                Arg::Now(column) => column,
                // It shows what its cell holds after the tick, and that hangs on the numbers.
                Arg::Late(late) if !is_stateless && self.shows_a_cell((callee, param)) => {
                    Arc::clone(late.column())
                }
                Arg::Late(late) => {
                    if let Some(name) = cell {
                        self.written_late.push(((callee, name), Arc::clone(&late)));
                    }
                    let frame = self.frames.get_mut(&callee).expect("it computes");
                    frame.comes_late(param, late);
                    continue;
                }
            };
            // The cell of a parameter belongs to the instance and runs with it (DEFOP-03), that of
            // a binder of a `for-each` to the element (EACH-13).
            if let Some(name) = cell {
                column = self.shows((callee, param), column);
                self.write((callee, name), Arc::clone(&column));
            }
            let frame = self.frames.get_mut(&callee).expect("it computes");
            frame.set(param, column);
        }
        Ok(())
    }

    /// The value of a default (DEFOP-33), which stands in no instance; none for any other argument. One that is no
    /// literal has its value in the instance of the call, and nobody reads this one.
    pub(super) fn default(&self, arg: usize, active: &[bool]) -> Option<Column> {
        let is_default = self.scoped.is_default(arg);
        is_default.then(|| match self.tree.nodes()[arg].item {
            Item::Leaf(text) if self.is_a_literal(arg) => {
                literal(text, self.typed.floats[arg], active.into())
            }
            _ => Column::new(Data::Unit(vec![(); active.len()]), active),
        })
    }

    fn is_a_literal(&self, node: usize) -> bool {
        matches!(self.scoped.roles[node], Role::Literal)
    }

    /// The parameters of the operator at this node for which a call has only a default that computes something: each
    /// call computes it anew, with the operator and before its body.
    pub(super) fn owed_by(&self, base: usize, args: &[usize]) -> Vec<usize> {
        let owed = args
            .iter()
            .filter(|&&arg| self.scoped.is_default(arg) && !self.is_a_literal(arg));
        let mut owed = owed.peekable();
        if owed.peek().is_none() {
            return Vec::new();
        }
        let owed: Vec<usize> = owed.copied().collect();
        let params = self.params(base);
        let is_owed = |&&param: &&usize| {
            let default = self.scoped.default_of(param);
            default.is_some_and(|default| owed.contains(&default))
        };
        params.iter().filter(is_owed).copied().collect()
    }

    /// Whether an instance has no value yet in some of these lanes for a parameter whose default it computes.
    pub(super) fn owes(&self, callee: usize, active: &[bool]) -> bool {
        let mut owed = self.frames[&callee].owed.iter();
        owed.any(|&param| !self.has((callee, param), active))
    }

    /// Whether this node is such a parameter in this instance.
    pub(super) fn is_owed(&self, (instance, node): Key) -> bool {
        self.frames[&instance].owed.contains(&node)
    }

    /// Forgets the instances that the call at this place has in this tick, with all that is called
    /// from them: nobody reads them any more. What the cells hold of them stays. Gives how many of the
    /// elements of the tick were parts of the values in them.
    pub(super) fn leave(&mut self, at: Key) -> usize {
        fn clear<V>(map: &mut BTreeMap<Key, V>, instance: usize) -> Vec<V> {
            let range = (instance, 0)..=(instance, usize::MAX);
            let keys: Vec<Key> = map.range(range).map(|(&key, _)| key).collect();
            keys.iter().filter_map(|key| map.remove(key)).collect()
        }
        let callees = |parts: Vec<Applied>| parts.into_iter().map(|part| part.callee);
        let frame = self.frames.get_mut(&at.0);
        let called = frame.and_then(|frame| frame.called.remove(at.1));
        let mut inside: Vec<usize> = called.into_iter().collect();
        inside.extend(self.applied.remove(&at).into_iter().flat_map(callees));
        let mut elements = 0;
        while let Some(instance) = inside.pop() {
            self.looks_at(instance);
            if let Some(frame) = self.frames.get_mut(&instance) {
                self.places -= weight(frame.columns.len(), frame.lanes);
                elements += frame.elements;
                inside.extend(frame.called.values());
                self.frames.remove(instance);
            }
            let applied = clear(&mut self.applied, instance).into_iter();
            inside.extend(applied.flat_map(callees));
            let outlived = clear(&mut self.outlived, instance).into_iter();
            inside.extend(outlived.flatten());
            clear(&mut self.taken, instance);
            clear(&mut self.read, instance);
            clear(&mut self.loops, instance);
            clear(&mut self.generated, instance);
            clear(&mut self.runs, instance);
            clear(&mut self.shares, instance);
            clear(&mut self.lost, instance);
            clear(&mut self.entering, instance);
            clear(&mut self.since, instance);
            clear(&mut self.lapses, instance);
            clear(&mut self.drawn, instance);
        }
        elements
    }

    /// The names that an instance of this code gets its values under.
    pub(super) fn params(&self, base: usize) -> Cow<'t, [usize]> {
        match &self.scoped.roles[base] {
            Role::Fn { params, .. } => params.into(),
            Role::Defop(defop) => (&self.scoped.defops[*defop].params).into(),
            // The index comes after the elements; where no name stands for it, no one reads it.
            Role::ForEach { pairs, index, .. } => {
                let binders = pairs.iter().map(|&(name, _)| name);
                binders.chain(*index).collect()
            }
            _ => unreachable!("the code of an instance"),
        }
    }

    /// Gives this instance of a `for-each`, if it computes in this tick, and all that is called
    /// from there this many lanes.
    pub(super) fn grow(&mut self, instance: usize, lanes: usize) -> Result<(), &'static str> {
        let mut inside = vec![instance];
        while let Some(instance) = inside.pop() {
            let Some(frame) = self.frames.get_mut(&instance) else {
                continue;
            };
            if frame.lanes == lanes {
                return Ok(());
            }
            self.places -= weight(frame.columns.len(), frame.lanes);
            frame.grow(lanes);
            self.places += weight(frame.columns.len(), frame.lanes);
            let calls: Vec<usize> = frame.called.values().copied().collect();
            let range = (instance, 0)..=(instance, usize::MAX);
            let masks = [&mut self.runs, &mut self.entering, &mut self.since];
            for mask in masks {
                for (_, mask) in mask.range_mut(range.clone()) {
                    mask.resize(lanes, false);
                }
            }
            for mask in self.taken.range_mut(range.clone()).flat_map(|(_, t)| t) {
                mask.1.resize(lanes, false);
            }
            for lapses in self.lapses.range_mut(range.clone()) {
                lapses.1.resize(lanes, Lapse::default());
            }
            for part in self.applied.range_mut(range.clone()).flat_map(|(_, p)| p) {
                part.lanes.resize(lanes, false);
                inside.push(part.callee);
            }
            // The lanes of a `for-each` in it are those of its own elements.
            let of_elements = |callee: &usize| {
                let base = self.frames[callee].base;
                matches!(self.scoped.roles[base], Role::ForEach { .. })
            };
            inside.extend(calls.into_iter().filter(|callee| !of_elements(callee)));
        }
        match self.places > self.most.places {
            true => Err(INSTANCES),
            false => Ok(()),
        }
    }

    /// Whether one more instance of this code may have so many lanes ([`Walk::make`]).
    pub(super) fn has_room_for(&self, base: usize, lanes: usize) -> bool {
        self.places + weight(self.scoped.ends[base] - base, lanes) <= self.most.places
    }

    /// A new instance for the call at this place.
    pub(super) fn make(
        &mut self,
        at: Key,
        of: Callee,
        lanes: usize,
    ) -> Result<usize, &'static str> {
        let scoped = self.scoped;
        let base = of.base;
        // A function lies in the calls around the place where it stands, not where it is called
        // (FN-03, PURE-31).
        let frame = &self.frames[&of.around.as_ref().map_or(at.0, |(around, _)| *around)];
        let counts = self.is_recursive(base);
        let deep = frame.deep + usize::from(counts);
        let on_the_gpu = self.is_on_the_gpu(at);
        let stateless = frame.stateless || of.stateless;
        let outward = of.around.as_ref().map_or(0, |_| frame.outward + 1);
        let nodes = scoped.ends[base] - base;
        self.more_steps(4 * EXPRESSION + 16 * nodes)?;
        if self.frames.len() >= self.most.instances || !self.has_room_for(base, lanes) {
            return Err(INSTANCES);
        }
        self.places += weight(nodes, lanes);
        if deep > MOST_DEEP {
            if self.typed.counted.is_unsaid() {
                return Err(FAULT);
            }
            self.reaches_the_limit = true;
        }
        let is_called = of.name.is_none() && matches!(scoped.roles[base], Role::Defop(_));
        let is_function = of.name.is_some() || matches!(scoped.roles[base], Role::Fn { .. });
        let callee = if stateless {
            self.stateless += 1;
            STATELESS + self.stateless
        } else {
            self.cells.instance(at)
        };
        let frame = Frame {
            deep,
            base,
            made_for: self.opens.now(),
            lanes,
            stateless,
            on_the_gpu,
            types: of.types,
            around: of.around,
            outward,
            branch: of.branch,
            reader: of.reader,
            slower: of.slower,
            call: is_called.then_some(at),
            from: is_function.then_some(at),
            name: of.name,
            owed: of.owed,
            ..Frame::top()
        };
        self.frames.insert(callee, frame, nodes);
        self.is_made_for(callee, base, at);
        Ok(callee)
    }

    /// Whether the operator at this node may call itself, also through others (PURE-31).
    pub(super) fn is_recursive(&self, base: usize) -> bool {
        match self.scoped.roles[base] {
            Role::Defop(defop) => self.typed.counted.holds(defop),
            _ => false,
        }
    }

    /// What this instance computes for its call in these lanes: its body, and before that each default that it needs.
    /// Where one has no value, the body does not run.
    fn nodes_of(&self, callee: usize, active: &[bool]) -> &[usize] {
        let frame = &self.frames[&callee];
        match self.owes(callee, active) {
            true => &frame.owed,
            false => self.code_of(frame.base),
        }
    }

    /// The expressions of the body of the `fn`, `defop` or `for-each` at this node.
    fn code_of(&self, node: usize) -> &'t [usize] {
        match &self.scoped.roles[node] {
            Role::Fn { body, .. } | Role::ForEach { body, .. } => body,
            Role::Defop(defop) => &self.scoped.defops[*defop].body,
            _ => unreachable!("an instance computes a body"),
        }
    }

    /// What this instance has to compute for its call in these lanes.
    pub(super) fn tasks_of(&self, callee: usize, active: &Mask) -> Vec<Task> {
        Task::each(
            callee,
            self.nodes_of(callee, active).iter().copied(),
            active,
        )
    }

    /// The last expression of the body that this instance computes for its call.
    pub(super) fn result_of(&self, callee: usize) -> Key {
        (callee, self.last_of(self.frames[&callee].base))
    }

    /// The last expression of the body of the `fn` or `defop` at this node.
    pub(super) fn last_of(&self, node: usize) -> usize {
        *(self.code_of(node).last()).expect("a body has an expression")
    }

    /// The instance of the call, once that has begun in all of these lanes.
    pub(super) fn callee_of(&self, at: Key, active: &[bool]) -> Option<usize> {
        self.has_begun(at, active).then(|| self.inner(at))
    }

    /// The instance in which the call of a `defop` or the `for-each` at this place computes, if there is one.
    pub(super) fn called(&self, (instance, node): Key) -> Option<usize> {
        self.frames[&instance].called(node)
    }

    /// The same for one that has begun.
    pub(super) fn inner(&self, at: Key) -> usize {
        self.called(at).expect("it has begun")
    }

    /// From now on the call at this place computes in this instance.
    pub(super) fn calls(&mut self, (instance, node): Key, callee: usize) {
        let frame = self.frames.get_mut(&instance).expect("it computes");
        frame.calls(node, callee);
    }

    /// The value of the body in the instance of the call.
    pub(super) fn compute_called(&self, at: Key, active: Mask) -> Column {
        Column {
            active,
            ..self.computed(self.result_of(self.inner(at))).clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::column::Data;
    use crate::{Outcome, Program, Recording, run};

    thread_local! {
        /// How often two lists came without memory on this thread.
        pub(super) static ANEW: Cell<usize> = const { Cell::new(0) };
    }

    /// The lists with what is still to compute serve the next tick, also where one who computes calls for another one, and
    /// where a `fold` goes back to go another way.
    #[test]
    fn the_lists_of_a_tick_serve_the_next_one() {
        for body in [
            "(* n 2)",
            "(sum (for-each [x [1 2 3]] (+ x n)))",
            "(fold 0 (range 9) (fn [a i] (+ (* 2 a) (* n i))))",
            "(fold [0] (range 24) (fn [a i] (append a [(sum (for-each [y (range 1500)] (+ y n)))])))",
            "(down (+ 20 (mod n 2)))",
            "(let [f (fn [x] (+ x n))] (f (f 1)))",
        ] {
            let text = format!(
                "(defop down [(x Int)] -> Int (if (< x 1) 0 (+ 1 (down (- x 1)))))
                 (let [n (+ (prev n 0) 1)] {body})"
            );
            let anew = |ticks| {
                let before = ANEW.with(Cell::get);
                let outcome = run(&Program::new(&text), &Recording::ticks(ticks));
                assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
                ANEW.with(Cell::get) - before
            };
            let few = anew(3);
            assert!(few > 0, "{body}");
            assert_eq!(anew(9), few, "{body}");
        }
    }

    /// A note is found at its node, in whatever order they came.
    #[test]
    fn notes_lie_at_their_nodes() {
        for order in [[2, 5, 7, 9], [9, 7, 5, 2], [5, 9, 2, 7]] {
            let mut notes = Notes::default();
            for node in order {
                assert_eq!(notes.get(node), None);
                notes.insert(node, 0);
                notes.insert(node, 10 * node);
            }
            for node in 0..12 {
                let there = order.contains(&node).then_some(10 * node);
                assert_eq!(notes.get(node).copied(), there);
            }
            assert_eq!(
                notes.values().copied().collect::<Vec<_>>(),
                [20, 50, 70, 90]
            );
            assert_eq!(notes.remove(5), Some(50));
            assert_eq!(notes.remove(5), None);
            assert_eq!(notes.values().copied().collect::<Vec<_>>(), [20, 70, 90]);
        }
    }

    /// TICK-02: an instance finds nothing in its memory of what another one or another tick left there.
    #[test]
    fn memory_that_is_used_again_is_empty() {
        let mut frames = Frames::default();
        let is_empty = |frame: &Frame, nodes: usize| {
            frame.columns.len() == nodes
                && frame.columns.iter().all(Option::is_none)
                && (0..nodes)
                    .all(|node| frame.called(node).is_none() && frame.begun(node).is_none())
                && frame.for_ids.is_empty()
                && frame.around.is_none()
        };
        let fill = |frame: &mut Frame, nodes: usize| {
            for node in 0..nodes {
                frame.set(node, Column::new(Data::Int(vec![7].into()), [true]));
                frame.calls(node, 3);
                frame.begins(node, [true].into());
            }
            frame.around = Some((TOP, [0].into()));
        };
        for tick in 0..4 {
            // Each instance has now more nodes and now fewer than the one before in its memory.
            let of = |k: usize| 1 + (5 * k + 3 * tick) % 11;
            frames.begin(9);
            assert!(is_empty(&frames[&TOP], 9));
            fill(frames.get_mut(&TOP).expect("it is there"), 9);
            for k in 1..20 {
                let instance = if k % 3 == 0 { STATELESS + k } else { k };
                frames.insert(instance, Frame::top(), of(k));
                assert!(is_empty(&frames[&instance], of(k)), "{tick} {k}");
                fill(frames.get_mut(&instance).expect("it is there"), of(k));
                if k % 4 == 0 {
                    frames.remove(instance);
                    assert!(!frames.has(instance));
                }
            }
            assert_eq!(frames.len(), 1 + 19 - 4);
            frames = frames.at_the_end();
            assert_eq!(frames.len(), 0);
            assert!(!frames.has(TOP) && !frames.has(1));
        }
    }
}
