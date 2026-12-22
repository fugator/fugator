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
use crate::scope::{Declared, Role};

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
        }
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
}

impl Walk<'_, '_> {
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
        // A default stands in the definition, in no instance, and is a literal (DEFOP-30).
        let (params, defaults, recursive) = match &scoped.roles[base] {
            Role::Fn { params, .. } => (params, &[][..], false),
            Role::Defop(defop) => {
                let defop = &scoped.defops[*defop];
                (&defop.params, &defop.defaults[..], defop.circle.is_some())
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
        };
        for (&arg, &param) in args.iter().zip(params) {
            let column = match self.tree.nodes()[arg].item {
                Item::Leaf(text) if defaults.contains(&Some(arg)) => {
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

    /// The last expression of the body that the call at `at` computes, in its instance; none
    /// while the call has not begun.
    fn result_of(&self, at: Key) -> Option<Key> {
        let &callee = self.called.get(&at)?;
        let body = match &self.scoped.roles[self.frames[&callee].base] {
            Role::Fn { body, .. } => body,
            Role::Defop(defop) => &self.scoped.defops[*defop].body,
            _ => unreachable!("a call computes a body"),
        };
        Some((callee, *body.last().expect("a body has an expression")))
    }

    /// The body, once the call has begun.
    pub(super) fn needs_of_the_callee(&self, at: Key, active: &[bool]) -> Option<Vec<Task>> {
        let active = active.to_vec();
        Some(vec![Task {
            at: self.result_of(at)?,
            active,
        }])
    }

    /// The value of the body in the instance of the call.
    pub(super) fn compute_called(&self, at: Key, active: Vec<bool>) -> Column {
        let result = self.result_of(at).expect("the call has begun");
        Column {
            active,
            ..self.computed(result).clone()
        }
    }
}
