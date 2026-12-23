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
//! place; it can have other lanes in every tick, and none. The code of a `fn` reads names, and the
//! context of `(entered?)`, in the instance it stands in, which can have other lanes; so an
//! instance knows for each of its lanes which one is meant there, always in the next instance
//! outward.

use std::collections::BTreeMap;
use std::rc::Rc;

use super::cells::Key;
use super::literal::literal;
use super::{Task, Walk};
use crate::column::{Code, Column};
use crate::read::Item;
use crate::scope::Role;

/// The number of the instance of the top level.
pub(super) const TOP: usize = 0;

/// The first number of an instance without state.
const STATELESS: usize = usize::MAX / 2 + 1;

/// For each lane of an instance, the lane of another one that it reads.
pub(super) type Lanes = Rc<[usize]>;

/// A context of `(entered?)`: a branch or an `every-when` with its instance, and the lanes there.
pub(super) type Context = (Key, Lanes);

/// How many instances the engine computes in one tick before it stops, and how many places their
/// expressions have together ([`weight`]). Calls of calls multiply, so a short program can ask for
/// more than any memory holds.
const MOST_INSTANCES: usize = 4096;
const MOST_PLACES: usize = 1 << 22;

/// The reason to stop at more.
const INSTANCES: &str = "more instances than the engine counts";

/// How many calls of recursive operators may lie in one another before the engine stops. No rule
/// says where the limit is (PURE-30 says it is generous); this many the example of PURE-26 needs.
const MOST_DEEP: usize = 4;

/// The reason to stop at more.
const DEPTH: &str = "depth";

/// One instance in one tick.
pub(super) struct Frame {
    /// How many calls of recursive operators lead to it (PURE-31).
    deep: usize,
    /// The first node of its code: the `defop`, the `fn`, or 0 for the top level.
    base: usize,
    /// How many lanes it has.
    lanes: usize,
    /// Whether no state can arise in it.
    stateless: bool,
    /// The instance of a delegate whose texels it computes, itself or one that calls it.
    delegate: Option<usize>,
    /// For the call of a `fn`, the instance the `fn` stands in: what its code does not hold is
    /// found there (FN-03).
    around: Option<(usize, Lanes)>,
    /// A column for each node of its code that has been computed.
    columns: Vec<Option<Column>>,
    /// The branch of an `if` that is the context of `(entered?)` around the call, none on the top
    /// level (ENTER-02).
    branch: Option<Context>,
    /// The innermost `every-when` inside that context in whose body the call stands (ENTER-08).
    reader: Option<Context>,
}

impl Frame {
    /// The top level of a program of so many nodes.
    pub(super) fn top(nodes: usize) -> Frame {
        Frame {
            deep: 0,
            base: 0,
            lanes: 1,
            stateless: false,
            delegate: None,
            around: None,
            columns: vec![None; nodes],
            branch: None,
            reader: None,
        }
    }

    pub(super) fn lanes(&self) -> usize {
        self.lanes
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

    pub(super) fn column(&self, node: usize) -> Option<&Column> {
        self.columns[node - self.base].as_ref()
    }

    /// The column takes over the lanes in which this one is computed.
    pub(super) fn set(&mut self, node: usize, column: Column) {
        Column::keep(&mut self.columns[node - self.base], column);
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
    }
}

/// What a call computes, and where its code stands: as [`crate::column::Function`], where a
/// `defop` that is called by its name stands in no instance.
pub(super) struct Callee {
    pub(super) code: Code,
    pub(super) around: Option<(usize, Lanes)>,
    pub(super) branch: Option<Context>,
    pub(super) reader: Option<Context>,
}

/// How much of the memory of a tick these columns take, sixteen lanes as much as a place.
fn weight(columns: &[Option<Column>], lanes: usize) -> usize {
    columns.len() * (1 + lanes / 16)
}

impl<'t> Walk<'t, '_> {
    /// The instance whose code holds the node, as seen from `instance`: itself, or one around
    /// the `fn` it computes, then with the lane there for each lane here.
    pub(super) fn owner(&self, mut instance: usize, node: usize) -> (usize, Option<Lanes>) {
        let mut seen: Option<Lanes> = None;
        loop {
            let frame = &self.frames[&instance];
            let inside = node >= frame.base && node - frame.base < frame.columns.len();
            match &frame.around {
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

    /// The context of what stands in `branch` and in the body of `reader` in this instance, as
    /// far as they are its own; else that of its call.
    pub(super) fn context(
        &self,
        instance: usize,
        branch: Option<usize>,
        reader: Option<usize>,
    ) -> (Option<Context>, Option<Context>) {
        let frame = &self.frames[&instance];
        let own = |node: Option<usize>| {
            let node = node?;
            Some(((instance, node), (0..frame.lanes).collect()))
        };
        let outer = match branch {
            Some(_) => None,
            None => frame.reader.clone(),
        };
        (
            own(branch).or_else(|| frame.branch.clone()),
            own(reader).or(outer),
        )
    }

    /// Makes the instance of a call, or adds these lanes to it, with the arguments as the values
    /// of the parameters.
    pub(super) fn begin_instance(
        &mut self,
        at: Key,
        of: Callee,
        args: &[usize],
        active: &[bool],
    ) -> Result<(), &'static str> {
        let (instance, _) = at;
        let scoped = self.scoped;
        let given = args.iter().map(|&arg| match self.default(arg, active) {
            Some(default) => default,
            None => Column {
                active: active.to_vec(),
                ..self.computed((instance, arg)).clone()
            },
        });
        let given: Vec<Column> = given.collect();

        let code = of.code;
        let callee = match self.called.get(&at) {
            Some(&callee) => {
                let frame = self.frames.get_mut(&callee).expect("it computes");
                frame.reach(of, active);
                callee
            }
            None => {
                let lanes = self.frames[&instance].lanes;
                let callee = self.make(at, of, lanes, false)?;
                self.called.insert(at, callee);
                callee
            }
        };
        let params = self.params(code);
        let frame = self.frames.get_mut(&callee).expect("it computes");
        for (column, &param) in given.into_iter().zip(params) {
            // The cell of a parameter belongs to the instance and runs with it (DEFOP-03).
            if let Some(name) = scoped.cell_of(param) {
                self.written.push(((callee, name), column.clone()));
            }
            frame.set(param, column);
        }
        Ok(())
    }

    /// The value of a default, which stands in no instance and is a literal (DEFOP-30); none for any
    /// other argument.
    pub(super) fn default(&self, arg: usize, active: &[bool]) -> Option<Column> {
        match self.tree.nodes()[arg].item {
            Item::Leaf(text) if self.scoped.is_default(arg) => {
                Some(literal(text, self.floats[arg], active.to_vec()))
            }
            _ => None,
        }
    }

    pub(super) fn params(&self, code: Code) -> &'t [usize] {
        match code {
            Code::Defop(defop) => &self.scoped.defops[defop].params,
            Code::Fn(node) => match &self.scoped.roles[node] {
                Role::Fn { params, .. } => params,
                _ => unreachable!("the code of a fn"),
            },
        }
    }

    /// A new instance for the call, or the `generate`, at this place.
    pub(super) fn make(
        &mut self,
        at: Key,
        of: Callee,
        lanes: usize,
        delegate: bool,
    ) -> Result<usize, &'static str> {
        let scoped = self.scoped;
        let (base, recursive) = match of.code {
            Code::Defop(defop) => {
                let defop = &scoped.defops[defop];
                (defop.node, defop.circle.is_some())
            }
            Code::Fn(node) => (node, false),
        };
        let frame = &self.frames[&at.0];
        let deep = frame.deep + usize::from(recursive);
        // What computes texels has no state (GPU-31, RASTER-14).
        let stateless = frame.stateless || of.around.is_some() || delegate;
        let around = frame.delegate;
        let columns = vec![None; scoped.ends[base] - base];
        self.places += weight(&columns, lanes);
        if self.frames.len() >= MOST_INSTANCES || self.places > MOST_PLACES {
            return Err(INSTANCES);
        }
        if deep > MOST_DEEP {
            return Err(DEPTH);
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
            delegate: if delegate { Some(callee) } else { around },
            around: of.around,
            columns,
            branch: of.branch,
            reader: of.reader,
        };
        self.frames.insert(callee, frame);
        Ok(callee)
    }

    /// Takes away the instance of a delegate, and those that computed its texels with it.
    pub(super) fn forget(&mut self, delegate: usize) {
        let made = self.frames.range(delegate..);
        let made = made.filter(|(_, frame)| frame.delegate == Some(delegate));
        let gone: Vec<usize> = made.map(|(&instance, _)| instance).collect();
        fn clear<V>(map: &mut BTreeMap<Key, V>, instance: usize) {
            let inside = map.range((instance, 0)..=(instance, usize::MAX));
            let inside: Vec<Key> = inside.map(|(&key, _)| key).collect();
            for key in inside {
                map.remove(&key);
            }
        }
        for instance in gone {
            let frame = self.frames.remove(&instance).expect("it computed");
            self.places -= weight(&frame.columns, frame.lanes);
            clear(&mut self.begun, instance);
            clear(&mut self.called, instance);
            clear(&mut self.extents, instance);
            clear(&mut self.generated, instance);
        }
    }

    /// The last expression of the body that this instance computes for its call.
    pub(super) fn result_of(&self, callee: usize) -> Key {
        (callee, self.last_of(self.frames[&callee].base))
    }

    /// The last expression of the body of the `fn` or `defop` at this node.
    pub(super) fn last_of(&self, node: usize) -> usize {
        let body = match &self.scoped.roles[node] {
            Role::Fn { body, .. } => body,
            Role::Defop(defop) => &self.scoped.defops[*defop].body,
            _ => unreachable!("a call computes a body"),
        };
        *body.last().expect("a body has an expression")
    }

    /// The body, once the call has begun in all of these lanes.
    pub(super) fn needs_of_the_callee(&self, at: Key, active: &[bool]) -> Option<Vec<Task>> {
        if !self.has_begun(at, active) {
            return None;
        }
        Some(vec![Task {
            at: self.result_of(self.called[&at]),
            active: active.to_vec(),
        }])
    }

    /// The value of the body in the instance of the call.
    pub(super) fn compute_called(&self, at: Key, active: Vec<bool>) -> Column {
        Column {
            active,
            ..self.computed(self.result_of(self.called[&at])).clone()
        }
    }
}
