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

use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use super::cells::{Element, Key};
use super::collections::EXPRESSION;
use super::function::Applied;
use super::lacking::Lacks;
use super::literal::literal;
use super::{Task, Walk};
use crate::column::{Column, Data};
use crate::part::FAULT;
use crate::read::Item;
use crate::scope::{Declared, Role};

/// The number of the instance of the top level.
pub(super) const TOP: usize = 0;

/// The first number of an instance without state.
const STATELESS: usize = usize::MAX / 2 + 1;

/// For each lane of an instance, the lane of another one that it reads.
pub(super) type Lanes = Rc<[usize]>;

/// A context of `(entered?)` or of `tick-dt`: a branch or an `every-when` with its instance, and the
/// lanes there.
pub(super) type Context = (Key, Lanes);

/// How many instances the engine computes in one tick before it stops, and how many places their
/// expressions have together ([`weight`]). Calls of calls multiply, so a short program can ask for
/// more than any memory holds.
pub(super) const MOST_INSTANCES: usize = 4096;
const MOST_PLACES: usize = 1 << 22;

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
    columns: Vec<Option<Rc<Column>>>,
    /// For a node that is computed and has no value in some lanes, why (FAIL-01).
    lacks: BTreeMap<usize, Lacks>,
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
    /// For a step of a `sequence`, the node of that, and how many steps it has come to before in this tick.
    step: Option<(usize, usize)>,
    /// For the elements of a `for-each` without state which one each lane is, where a `new-id` asks for it.
    pub(super) for_ids: Vec<Element>,
}

impl Frame {
    /// The top level of a program of so many nodes.
    pub(super) fn top(nodes: usize) -> Frame {
        Frame {
            deep: 0,
            base: 0,
            lanes: 1,
            stateless: false,
            on_the_gpu: false,
            types: Types::default(),
            around: None,
            outward: 0,
            columns: vec![None; nodes],
            lacks: BTreeMap::new(),
            elements: 0,
            branch: None,
            reader: None,
            slower: None,
            call: None,
            step: None,
            for_ids: Vec::new(),
        }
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

    /// The instance that its code stands in, if it stands in one.
    pub(super) fn around(&self) -> Option<&(usize, Lanes)> {
        self.around.as_ref()
    }

    /// The call of an operator that computes it.
    pub(super) fn call(&self) -> Option<Key> {
        self.call
    }

    pub(super) fn column(&self, node: usize) -> Option<&Column> {
        self.columns[node - self.base].as_deref()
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
        for column in self.columns.iter_mut().flatten() {
            Rc::make_mut(column).grow(lanes);
        }
        for lacks in self.lacks.values_mut() {
            lacks.resize(lanes, None);
        }
        self.lanes = lanes;
    }

    /// The column takes over the lanes in which this one is computed.
    pub(super) fn set(&mut self, node: usize, column: Column) {
        match &mut self.columns[node - self.base] {
            place @ None => *place = Some(Rc::new(column)),
            place => {
                let mut old = place.take().map(Rc::unwrap_or_clone);
                Column::keep(&mut old, column);
                *place = old.map(Rc::new);
            }
        }
    }

    /// The column that a node of its code shares with another one.
    pub(super) fn shared(&self, node: usize) -> Option<&Rc<Column>> {
        self.columns[node - self.base].as_ref()
    }

    /// A node that has not been computed takes the column of another one.
    pub(super) fn share(&mut self, node: usize, column: Rc<Column>) {
        self.columns[node - self.base] = Some(column);
    }

    /// Why this node has no value, in each lane in which it is computed and has none.
    pub(super) fn lacks(&self, node: usize) -> Option<&Lacks> {
        self.lacks.get(&node)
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
        let lacks = self
            .lacks
            .entry(node)
            .or_insert_with(|| vec![None; why.len()]);
        for (lack, why) in lacks.iter_mut().zip(why) {
            *lack = why.or(lack.take());
        }
    }

    /// What more lanes of a call see around them.
    fn reach(&mut self, of: Callee, active: &[bool]) {
        fn meet<T>(seen: &mut Option<(T, Lanes)>, more: Option<(T, Lanes)>, active: &[bool]) {
            let (Some((_, seen)), Some((_, more))) = (seen, more) else {
                return;
            };
            let seen = Rc::make_mut(seen);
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
    of: [Vec<Option<Box<Frame>>>; 2],
    len: usize,
}

impl Frames {
    fn place(instance: usize) -> (usize, usize) {
        match instance.checked_sub(STATELESS) {
            None => (0, instance),
            Some(instance) => (1, instance),
        }
    }

    pub(super) fn len(&self) -> usize {
        self.len
    }

    pub(super) fn get_mut(&mut self, instance: &usize) -> Option<&mut Frame> {
        let (of, k) = Frames::place(*instance);
        self.of[of].get_mut(k)?.as_deref_mut()
    }

    pub(super) fn insert(&mut self, instance: usize, frame: Frame) {
        let (of, k) = Frames::place(instance);
        let frames = &mut self.of[of];
        if frames.len() <= k {
            frames.resize_with(k + 1, || None);
        }
        self.len += usize::from(frames[k].is_none());
        frames[k] = Some(Box::new(frame));
    }

    fn remove(&mut self, instance: &usize) -> Option<Box<Frame>> {
        let (of, k) = Frames::place(*instance);
        let frame = self.of[of].get_mut(k)?.take();
        self.len -= usize::from(frame.is_some());
        frame
    }
}

impl std::ops::Index<&usize> for Frames {
    type Output = Frame;

    fn index(&self, instance: &usize) -> &Frame {
        let (of, k) = Frames::place(*instance);
        self.of[of][k].as_deref().expect("it computes")
    }
}

/// The types that the type variables of an operator stand for in a call of it (TYPE-18).
#[derive(Clone, Default)]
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
}

/// How much of the memory of a tick these columns take, sixteen lanes as much as a place.
fn weight(columns: &[Option<Rc<Column>>], lanes: usize) -> usize {
    columns.len() * (1 + lanes / 16)
}

impl<'t> Walk<'t, '_, '_> {
    /// The instance whose code holds the node, as seen from `instance`: itself, or one around
    /// the `fn` it computes, then with the lane there for each lane here.
    pub(super) fn owner(&self, mut instance: usize, node: usize) -> (usize, Option<Lanes>) {
        let mut seen: Option<Lanes> = None;
        loop {
            let frame = &self.frames[&instance];
            // The node of its code itself stands around it, but a step is that node.
            let first = frame.base + usize::from(frame.step.is_none());
            let inside = node >= first && node - frame.base < frame.columns.len();
            match &frame.around {
                Some((around, _)) if !inside && frame.step.is_some() => instance = *around,
                Some((around, lanes)) if !inside => {
                    seen = Some(match seen {
                        None => Rc::clone(lanes),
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
    pub(super) fn given(&self, instance: usize, args: &[usize], active: &[bool]) -> Vec<Column> {
        let given = args.iter().map(|&arg| match self.default(arg, active) {
            Some(default) => default,
            None => match self.column((instance, arg)) {
                Some(column) => Column {
                    active: active.to_vec(),
                    ..column.clone()
                },
                // That of a parameter `_` needs no value.
                None => Column::new(Data::Unit(vec![(); active.len()]), active.to_vec()),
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
        given: Vec<Column>,
        active: &[bool],
    ) -> Result<usize, &'static str> {
        let callee = match self.called.get(&at) {
            Some(&callee) => {
                self.reach(callee, of, active);
                callee
            }
            None => {
                let callee = self.make(at, of, active.len())?;
                self.called.insert(at, callee);
                callee
            }
        };
        self.give(callee, given);
        Ok(callee)
    }

    /// Whether this computes on the GPU (GPU-05).
    pub(super) fn is_on_the_gpu(&self, (instance, id): Key) -> bool {
        self.frames[&instance].on_the_gpu || self.typed.filled.contains(&id)
    }

    /// What this calls computes on the GPU, and so does what that calls (GPU-05).
    pub(super) fn calls_on_the_gpu(&mut self, at: Key) -> Result<(), &'static str> {
        let applied = self.applied.get(&at).into_iter().flatten();
        let called = self.called.get(&at).copied().into_iter();
        for callee in called.chain(applied.map(|part| part.callee)) {
            let frame = self.frames.get_mut(&callee).expect("it has begun");
            frame.on_the_gpu = true;
            let base = frame.base;
            self.runs_on_the_gpu(base)?;
        }
        Ok(())
    }

    /// Stops at a function in which a hole stands: a kernel that has one never runs (GPU-20), but the model does not see
    /// it in a function that the kernel gets as a value.
    fn runs_on_the_gpu(&self, function: usize) -> Result<(), &'static str> {
        match self.typed.unfinished.functions.contains(&function) {
            true => Err(FAULT),
            false => Ok(()),
        }
    }

    /// Adds these lanes to an instance.
    pub(super) fn reach(&mut self, callee: usize, of: Callee, active: &[bool]) {
        let frame = self.frames.get_mut(&callee).expect("it computes");
        frame.reach(of, active);
    }

    /// Gives an instance the values of its parameters.
    pub(super) fn give(&mut self, callee: usize, given: Vec<Column>) {
        let params = self.params(self.frames[&callee].base);
        // Nobody reads that of a `_`.
        let is_unread = |param| self.lacks_any && !self.is_named(param);
        let unread: Vec<bool> = params.iter().map(|&param| is_unread(param)).collect();
        let frame = self.frames.get_mut(&callee).expect("it computes");
        let params = params.into_iter().zip(unread);
        for (column, (param, _)) in given.into_iter().zip(params).filter(|(_, of)| !of.1) {
            // The cell of a parameter belongs to the instance and runs with it (DEFOP-03), that of
            // a binder of a `for-each` to the element (EACH-13).
            if let Some(name) = self.scoped.cell_of(param).filter(|_| !frame.stateless) {
                self.written.push(((callee, name), column.clone()));
            }
            frame.set(param, column);
        }
    }

    /// The value of a default, which stands in no instance and is a literal (DEFOP-30); none for any
    /// other argument.
    pub(super) fn default(&self, arg: usize, active: &[bool]) -> Option<Column> {
        match self.tree.nodes()[arg].item {
            Item::Leaf(text) if self.scoped.is_default(arg) => {
                Some(literal(text, self.typed.floats[arg], active.to_vec()))
            }
            _ => None,
        }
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
        let mut inside: Vec<usize> = self.called.remove(&at).into_iter().collect();
        inside.extend(self.applied.remove(&at).into_iter().flat_map(callees));
        let mut elements = 0;
        while let Some(instance) = inside.pop() {
            if let Some(frame) = self.frames.remove(&instance) {
                self.places -= weight(&frame.columns, frame.lanes);
                elements += frame.elements;
            }
            inside.extend(clear(&mut self.called, instance));
            let applied = clear(&mut self.applied, instance).into_iter();
            inside.extend(applied.flat_map(callees));
            let outlived = clear(&mut self.outlived, instance).into_iter();
            inside.extend(outlived.flatten());
            clear(&mut self.begun, instance);
            clear(&mut self.taken, instance);
            clear(&mut self.read, instance);
            clear(&mut self.loops, instance);
            clear(&mut self.generated, instance);
            clear(&mut self.runs, instance);
            clear(&mut self.shares, instance);
            clear(&mut self.lost, instance);
            clear(&mut self.served, instance);
            clear(&mut self.entering, instance);
            clear(&mut self.since, instance);
            clear(&mut self.lengths, instance);
            clear(&mut self.drawn, instance);
        }
        elements
    }

    /// The names that an instance of this code gets its values under.
    pub(super) fn params(&self, base: usize) -> Vec<usize> {
        match &self.scoped.roles[base] {
            Role::Fn { params, .. } => params.clone(),
            Role::Defop(defop) => self.scoped.defops[*defop].params.clone(),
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
            self.places -= weight(&frame.columns, frame.lanes);
            frame.grow(lanes);
            self.places += weight(&frame.columns, frame.lanes);
            let range = (instance, 0)..=(instance, usize::MAX);
            let masks = [
                &mut self.begun,
                &mut self.runs,
                &mut self.served,
                &mut self.entering,
                &mut self.since,
            ];
            for mask in masks {
                for (_, mask) in mask.range_mut(range.clone()) {
                    mask.resize(lanes, false);
                }
            }
            for mask in self.taken.range_mut(range.clone()).flat_map(|(_, t)| t) {
                mask.1.resize(lanes, false);
            }
            for lengths in self.lengths.range_mut(range.clone()) {
                lengths.1.resize(lanes, 0);
            }
            for part in self.applied.range_mut(range.clone()).flat_map(|(_, p)| p) {
                part.lanes.resize(lanes, false);
                inside.push(part.callee);
            }
            // The lanes of a `for-each` in it are those of its own elements.
            let calls = self.called.range(range).map(|(_, &callee)| callee);
            let of_elements = |callee: &usize| {
                let base = self.frames[callee].base;
                matches!(self.scoped.roles[base], Role::ForEach { .. })
            };
            inside.extend(calls.filter(|callee| !of_elements(callee)));
        }
        match self.places > MOST_PLACES {
            true => Err(INSTANCES),
            false => Ok(()),
        }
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
        if counts && self.takes_other_types(at.0, base, &of.types) {
            return Err(FAULT);
        }
        let on_the_gpu = self.is_on_the_gpu(at);
        if on_the_gpu {
            self.runs_on_the_gpu(base)?;
        }
        let stateless = frame.stateless || of.stateless;
        let outward = of.around.as_ref().map_or(0, |_| frame.outward + 1);
        let columns = vec![None; scoped.ends[base] - base];
        self.more_steps(4 * EXPRESSION + 16 * columns.len())?;
        self.places += weight(&columns, lanes);
        if self.frames.len() >= MOST_INSTANCES || self.places > MOST_PLACES {
            return Err(INSTANCES);
        }
        if deep > MOST_DEEP {
            if self.typed.counted.is_unsaid() {
                return Err(FAULT);
            }
            self.reaches_the_limit = true;
        }
        let callee = if stateless {
            self.stateless += 1;
            STATELESS + self.stateless
        } else {
            self.cells.instance(at)
        };
        let frame = Frame {
            deep,
            base,
            lanes,
            stateless,
            on_the_gpu,
            types: of.types,
            around: of.around,
            outward,
            columns,
            lacks: BTreeMap::new(),
            elements: 0,
            branch: of.branch,
            reader: of.reader,
            slower: of.slower,
            call: matches!(scoped.roles[base], Role::Defop(_)).then_some(at),
            step: None,
            for_ids: Vec::new(),
        };
        self.frames.insert(callee, frame);
        Ok(callee)
    }

    /// Whether the operator at this node may call itself, also through others (PURE-31).
    pub(super) fn is_recursive(&self, base: usize) -> bool {
        match self.scoped.roles[base] {
            Role::Defop(defop) => self.typed.counted.holds(defop),
            _ => false,
        }
    }

    /// Whether a call of this operator lies in one that gave another type to a type variable of which its `:where` asks
    /// something: the model takes the method for the types of the outermost call at every depth (IFACE-11, #794).
    fn takes_other_types(&self, mut instance: usize, base: usize, types: &Types) -> bool {
        let variables = &self.scoped.variables[types.first..][..types.of.len()];
        if variables.iter().all(|of| of.needs.is_empty()) {
            return false;
        }
        let mut outermost = None;
        loop {
            let frame = &self.frames[&instance];
            instance = match (frame.call, &frame.around) {
                (Some((caller, _)), _) => {
                    if frame.base == base {
                        outermost = Some(&frame.types);
                    }
                    caller
                }
                (None, Some((around, _))) => *around,
                (None, None) => break,
            };
        }
        outermost.is_some_and(|outermost| outermost.of != types.of)
    }

    /// The body that this instance computes for its call.
    fn body_of(&self, callee: usize) -> &'t [usize] {
        self.code_of(self.frames[&callee].base)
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
    pub(super) fn tasks_of(&self, callee: usize, active: &[bool]) -> Vec<Task> {
        Task::each(callee, self.body_of(callee).iter().copied(), active)
    }

    /// The last expression of the body that this instance computes for its call.
    pub(super) fn result_of(&self, callee: usize) -> Key {
        (callee, self.last_of(self.frames[&callee].base))
    }

    /// The last expression of the body of the `fn` or `defop` at this node.
    pub(super) fn last_of(&self, node: usize) -> usize {
        *(self.code_of(node).last()).expect("a body has an expression")
    }

    /// The body, once the call has begun in all of these lanes.
    pub(super) fn needs_of_the_callee(&self, at: Key, active: &[bool]) -> Option<Vec<Task>> {
        self.has_begun(at, active)
            .then(|| self.tasks_of(self.called[&at], active))
    }

    /// The value of the body in the instance of the call.
    pub(super) fn compute_called(&self, at: Key, active: Vec<bool>) -> Column {
        Column {
            active,
            ..self.computed(self.result_of(self.called[&at])).clone()
        }
    }
}
