//! The instances of the calls.
//!
//! Every place that calls a `defop` or the value of a `fn` has an instance of its own, with cells
//! of its own (DEFOP-03, `20-expressions`, "Der Tick"). An instance is named by the way of calls
//! that leads to it: the instance its call stands in, and the place of the call. That pair gets a
//! number when the call is first computed, and keeps it while the program runs; the top level is
//! number 0.

use super::cells::Key;
use super::literal::literal;
use super::{Task, Walk};
use crate::column::Column;
use crate::read::Item;
use crate::scope::{Declared, Role, Scoped};

/// The number of the instance of the top level.
pub(super) const TOP: usize = 0;

/// How many instances the engine computes in one tick before it stops, and how many places their
/// expressions have together. Calls of calls multiply, so a short program can ask for more than
/// any memory holds.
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
    /// What the type variables of its operator stand for.
    pub(super) types: Types,
    /// For the call of a `fn`, the instance the `fn` stands in: what its code does not hold is
    /// found there (FN-03).
    pub(super) around: Option<usize>,
    /// A column for each node of its code that has been computed.
    columns: Vec<Option<Column>>,
    /// The branch of an `if` that is the context of `(entered?)` around the call, none on the top
    /// level (ENTER-02).
    branch: Option<Key>,
    /// The innermost `every-when` inside that context in whose body the call stands (ENTER-08).
    reader: Option<Key>,
    /// The innermost `every-when` in whose body the call stands, for `tick-dt` (EVERY-07).
    slower: Option<Key>,
    /// The call that computes it, none for the top level.
    call: Option<Key>,
}

impl Frame {
    /// The top level of a program of so many nodes.
    pub(super) fn top(nodes: usize) -> Frame {
        Frame {
            deep: 0,
            base: 0,
            types: Types::default(),
            around: None,
            columns: vec![None; nodes],
            branch: None,
            reader: None,
            slower: None,
            call: None,
        }
    }

    pub(super) fn around(&self) -> Option<usize> {
        self.around
    }

    pub(super) fn slower(&self) -> Option<Key> {
        self.slower
    }

    pub(super) fn call(&self) -> Option<Key> {
        self.call
    }

    /// Whether its code is that of a `fn`.
    pub(super) fn is_fn(&self, scoped: &Scoped) -> bool {
        matches!(scoped.roles[self.base], Role::Fn { .. })
    }

    pub(super) fn column(&self, node: usize) -> Option<&Column> {
        self.columns[node - self.base].as_ref()
    }

    pub(super) fn set(&mut self, node: usize, column: Column) {
        self.columns[node - self.base] = Some(column);
    }
}

/// The types that the type variables of an operator stand for in a call of it (TYPE-18).
#[derive(Default)]
pub(super) struct Types {
    /// The first of the variables, which stand in a row.
    pub(super) first: usize,
    pub(super) of: Vec<Declared>,
}

impl Types {
    pub(super) fn get(&self, variable: usize) -> Option<&Declared> {
        self.of.get(variable.checked_sub(self.first)?)
    }
}

/// What a call computes, and where its code stands: as [`crate::column::Function`], where a
/// `defop` stands in no instance.
pub(super) struct Callee {
    /// The `fn`, the `defop` or the method of an instance.
    pub(super) node: usize,
    pub(super) types: Types,
    pub(super) around: Option<usize>,
    pub(super) branch: Option<Key>,
    pub(super) reader: Option<Key>,
    pub(super) slower: Option<Key>,
}

impl Walk<'_, '_, '_> {
    /// The instance whose code holds the node, as seen from `instance`: itself, or one around
    /// the `fn` it computes.
    pub(super) fn owner(&self, mut instance: usize, node: usize) -> usize {
        loop {
            let frame = &self.frames[&instance];
            let inside = node >= frame.base && node - frame.base < frame.columns.len();
            match frame.around {
                Some(around) if !inside => instance = around,
                _ => return instance,
            }
        }
    }

    /// The calls of operators that lead to this instance. A `fn` has no place of its own (FN-03):
    /// what it computes stands where the `fn` does.
    pub(super) fn calls_to(&self, mut instance: usize) -> Vec<usize> {
        let mut calls = Vec::new();
        loop {
            let frame = &self.frames[&instance];
            instance = match (frame.around, frame.call) {
                (Some(around), _) => around,
                (None, Some((caller, call))) => {
                    calls.push(call);
                    caller
                }
                (None, None) => return calls,
            };
        }
    }

    /// The context of what stands in `branch` and in the body of `reader` in this instance, as
    /// far as they are its own; else that of its call.
    pub(super) fn context(
        &self,
        instance: usize,
        branch: Option<usize>,
        reader: Option<usize>,
    ) -> (Option<Key>, Option<Key>) {
        let frame = &self.frames[&instance];
        let outer = match branch {
            Some(_) => None,
            None => frame.reader,
        };
        (
            branch.map(|b| (instance, b)).or(frame.branch),
            reader.map(|r| (instance, r)).or(outer),
        )
    }

    /// Makes the instance of a call, with the arguments as the values of the parameters.
    pub(super) fn begin_instance(
        &mut self,
        at: Key,
        of: Callee,
        args: &[usize],
        active: &[bool],
    ) -> Result<(), &'static str> {
        let (instance, _) = at;
        let scoped = self.scoped;
        let callee = self.cells.instance(at);
        let base = of.node;
        let (params, recursive) = match &scoped.roles[base] {
            Role::Fn { params, .. } => (params, false),
            Role::Defop(defop) => {
                let defop = &scoped.defops[*defop];
                (&defop.params, defop.circle.is_some())
            }
            _ => unreachable!("a call computes a body"),
        };
        let places = scoped.ends[base] - base;
        self.places += places;
        if self.frames.len() >= MOST_INSTANCES || self.places > MOST_PLACES {
            return Err(INSTANCES);
        }
        let deep = self.frames[&instance].deep + usize::from(recursive);
        if deep > MOST_DEEP {
            return Err(DEPTH);
        }
        let mut frame = Frame {
            deep,
            base,
            types: of.types,
            around: of.around,
            columns: vec![None; places],
            branch: of.branch,
            reader: of.reader,
            slower: of.slower,
            call: Some(at),
        };
        for (&arg, &param) in args.iter().zip(params) {
            let column = match self.tree.nodes()[arg].item {
                // A default stands in no instance, and is a literal (DEFOP-30).
                Item::Leaf(text) if scoped.is_default(arg) => {
                    literal(text, self.typed.floats[arg], active.to_vec())
                }
                _ => self.column((instance, arg)).expect("computed").clone(),
            };
            // The cell of a parameter belongs to the instance and runs with it (DEFOP-03).
            if let Some(name) = scoped.cell_of(param) {
                self.written.push(((callee, name), column.clone()));
            }
            frame.set(param, column);
        }
        self.frames.insert(callee, frame);
        self.called.insert(at, callee);
        Ok(())
    }

    /// The body that the call at `at` computes, and its instance; none while the call has not
    /// begun.
    fn body_of(&self, at: Key) -> Option<(usize, &[usize])> {
        let &callee = self.called.get(&at)?;
        let body = match &self.scoped.roles[self.frames[&callee].base] {
            Role::Fn { body, .. } => body,
            Role::Defop(defop) => &self.scoped.defops[*defop].body,
            _ => unreachable!("a call computes a body"),
        };
        Some((callee, body))
    }

    /// The body, once the call has begun.
    pub(super) fn needs_of_the_callee(&self, at: Key, active: &[bool]) -> Option<Vec<Task>> {
        let (callee, body) = self.body_of(at)?;
        Some(Task::each(callee, body.iter().copied(), active))
    }

    /// The value of the body in the instance of the call.
    pub(super) fn compute_called(&self, at: Key, active: Vec<bool>) -> Column {
        let (callee, body) = self.body_of(at).expect("the call has begun");
        Column {
            active,
            ..self.value_of_body(callee, body).clone()
        }
    }
}
