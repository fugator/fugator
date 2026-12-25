//! What another version of a program takes over of the state of an island (`69-swap`).
//!
//! A swap goes through the instances of the old version from outside in. The body of an instance and
//! the body in the new version that the swap finds for it are a pair: first those of the island
//! (SWAP-03), then those of each call of an operator and of each `for-each` in them (SWAP-04 to
//! SWAP-07). In a pair each cell goes to the place its name has, and one without a name with its form
//! ([`forms`]). The elements of a `for-each` go with their keys and keep their lanes. Of a sequence each step in
//! which it can stand, or before which it can (STEP-30, STEP-31), is a body of its own, and so is all that lies between
//! these (STEP-41); where one stands that goes on, [`steps`] says.
//!
//! What finds no place is a loss (SWAP-12). The reasons to stop beside that:
//!
//! - [`SHAPES`]: the type of a cell changes, or it is not told how many places a pool gets ([`pools`], box
//!   `shapes`).
//! - [`GPU_STATE`]: a cell holds a value on the GPU (box `gpu-state`).
//! - Which forms are the same depends on whether a literal is of structure, which no rule says
//!   ([`alike`]).
//! - [`NO_KERNEL`]: a kernel computed a `for-each` in the body of another one, and has not told which
//!   elements it had.
//! - [`LARGE_TYPES`]: the type of a cell is deeper or larger than what the engine writes to compare it.
//! - [`IS_AS_A_MATCH`]: it matters whether an `is` is the `match` that it stands for to a swap as well.
//! - [`FAULT`]: the model does not do what the rules say. It keeps bits in the body of a `fn` and behind a
//!   `:key`, where the rules know no state (FN-02, COLL-58), and finds none again in a method; it tells modules apart by their numbers in the block; to it the
//!   name of an operator is bound in its own body; and what a `|>` writes into a step stands before that (STEP-34).

mod alike;
mod body;
mod code;
mod forms;
mod pools;
mod slower;
mod steps;
mod structure;

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use super::cells::{Cells, ElementKey, Fading, Key, Standing, is_new};
use super::instances::TOP;
use super::kernel::NO_KERNEL;
use super::renew::OUTERMOST;
use crate::check::{Checked, LARGE_TYPES, Written};
use crate::column::{Column, Data};
use crate::module::{self, Modules};
use crate::part::FAULT;
use crate::read::{Tree, apart, is_of_a_hold};
use crate::scope::{Declared, Role, Scoped, Spelled, Target, What};
use crate::stored::SHAPES;
use body::{Body, Branches, Names, Part, Walker};
use code::Codes;
use forms::{Found, Kind, Version};
use pools::{Cell, NO_CALL, Refit, Refitted, Ways};
use slower::Slower;
use steps::{Both, Since};
use structure::Origins;

/// The reason to stop at state on the GPU, wherever it would go.
const GPU_STATE: &str = "gpu-state";

/// The reason to stop where a swap does something else if it reads an `is` as the `match` that it stands for
/// (LIB-56), with its branches and their bits. No rule says whether it does (REWRITE-02, #635).
pub(crate) const IS_AS_A_MATCH: &str = "is over a swap";

/// One version of a swap.
#[derive(Clone, Copy)]
pub(crate) struct Side<'v> {
    pub(crate) tree: &'v Tree<'v>,
    pub(crate) modules: &'v Modules,
    pub(crate) scoped: &'v Scoped,
    pub(crate) checked: &'v Checked,
}

/// What the new version of an island begins with.
pub(crate) struct Carried {
    pub(crate) cells: Cells,
    /// State finds no place in it (SWAP-12).
    pub(crate) lost: bool,
    /// Only what the model takes for state may find none.
    pub(crate) doubtful: bool,
    /// The same as `lost` if an `is` is a `match` to a swap as well, and whether something else goes on then.
    pub(crate) lost_as_a_match: bool,
    pub(crate) unlike_a_match: bool,
}

/// An island in both versions.
#[derive(Clone, Copy)]
pub(crate) struct Roots<'v> {
    /// The `defisland`, whose inputs its body sees; none for `main`.
    pub(crate) head: Option<usize>,
    pub(crate) body: &'v [usize],
}

/// The two versions, the old one first.
const OLD: usize = 0;
const NEW: usize = 1;

/// What a body is that of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Whose {
    Island,
    /// The operator or the `for-each` at this node.
    Form(usize),
    /// A step in which a sequence can stand, or before which it can: all of it.
    Step(usize),
    /// A sequence: what lies between such steps in it.
    Sequence(usize),
}

/// An instance of the old version and the one of the new version that takes it over.
struct Pair {
    instances: [usize; 2],
    /// Whose body it computes.
    codes: [Whose; 2],
    /// The calls of operators around it, by their numbers in [`Ways`].
    calls: [usize; 2],
    /// The type variables of its operator stand for other types.
    varied: bool,
    /// The context in which its body stands in the new version, or which that is.
    context: Key,
}

/// What a swap takes over of the state of an island, in a sequence that begins anew nothing.
#[derive(Default)]
struct Undone {
    /// The sequences that begin anew in these lanes, each with its instance.
    sequences: Vec<(Key, Vec<bool>)>,
    /// The names and the numbers of rounds that the new version does not hold where the sequence stands in it
    /// (STEP-53).
    held: Vec<(Key, Vec<bool>)>,
}

/// How a swap reads the two versions.
#[derive(Clone, Copy, Default)]
struct Reading {
    /// Modules are told apart by their names, not by their numbers in the block.
    by_module: bool,
    /// An `is` is the `match` that it stands for, and a `became?` the `rising` over one.
    is_as_a_match: bool,
    /// A `prev` over a hole has a cell, against HOLE-04.
    of_holes: bool,
}

struct Swap<'v, 'c> {
    codes: Codes,
    versions: Rc<[Version<'v>; 2]>,
    roots: [Roots<'v>; 2],
    from: &'c Cells,
    to: Cells,
    ways: [Ways; 2],
    /// The old version of the island is one with `:replicate :exact`.
    exact: bool,
    lost: bool,
    doubtful: bool,
    /// Where each part of the state goes.
    moves: Vec<[Key; 2]>,
    reading: Reading,
    branches: Branches,
    bodies: HashMap<(usize, Whose), Rc<Body<'v>>>,
    found: HashMap<[Whose; 2], Rc<Found<'v>>>,
    /// Whether the types at these nodes are the same.
    types: HashMap<([usize; 2], bool), Result<bool, &'static str>>,
    /// The pairs of bodies in which the bits of what has no state, or all, have been looked for.
    looked: HashSet<([Whose; 2], bool)>,
    /// The binding of the leaf of each name of the old version.
    named: HashMap<usize, usize>,
    /// The calls of the old version that computed an operator for the texels of a raster.
    lifted: HashSet<usize>,
    /// Of each operator of the old version, whether a branch or a `for-each` stands in it.
    bits: Vec<bool>,
    /// Of each operator of the new version, whether an `(entered?)` does.
    entered: Vec<bool>,
    /// Of each operator of the old version, whether an `is` does.
    asking: Vec<bool>,
    /// An `(entered?)` may ask for the bit of a branch that was one of an `is`.
    is_asked_for: bool,
    /// Where the bit of a branch goes, and the first expression of the body of a `for-each`, which
    /// stands for the context that an element is.
    contexts: HashMap<Key, Key>,
    /// The `if` of later cases of a `cond` in the new version that get a bit, each with the context around the `cond`.
    later: Vec<[Key; 2]>,
    /// The `every-when` of the old version that have seen an entry of their context.
    looking: BTreeSet<Key>,
    /// Where an `every-when` goes.
    slower: HashMap<Key, Key>,
    /// The sequence in which each step of the old version stands.
    sequences: HashMap<usize, usize>,
    /// The way that only looks where the sequences go on: what begins anew has state that no longer counts, but its
    /// type must stay all the same.
    looks: bool,
    undone: Undone,
    /// For each lane of a sequence that begins anew only for want of them, the leaves of these names.
    missing: HashSet<Vec<usize>>,
    /// The bodies of the instances that the swap has come to.
    visited: Vec<[Whose; 2]>,
}

/// Of each operator, whether such a node stands in it or in one that it calls or names.
fn reaching(scoped: &Scoped, wanted: impl Fn(&Role) -> bool) -> Vec<bool> {
    let mut out = vec![false; scoped.defops.len()];
    let mut callers = vec![Vec::new(); out.len()];
    let mut todo = Vec::new();
    for (k, defop) in scoped.defops.iter().enumerate() {
        for role in &scoped.roles[defop.node..scoped.ends[defop.node]] {
            match role {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => callers[*defop].push(k),
                role if !out[k] && wanted(role) => {
                    out[k] = true;
                    todo.push(k);
                }
                _ => {}
            }
        }
    }
    // A call of a method can be one of that of each instance.
    for (k, defop) in scoped.defops.iter().enumerate() {
        if let Some((interface, number)) = defop.method {
            let instances = scoped.interfaces[interface].instances.values();
            for method in instances.filter_map(|methods| methods[number]) {
                callers[method].push(k);
            }
        }
    }
    while let Some(k) = todo.pop() {
        for &caller in &callers[k] {
            if !std::mem::replace(&mut out[caller], true) {
                todo.push(caller);
            }
        }
    }
    out
}

/// Whether it has a cell, or reads the context of its call; a `prev` over a hole has none (HOLE-04), but may be asked for
/// as if it had one.
fn has_a_cell(role: &Role, of_holes: bool) -> bool {
    match role {
        Role::Prev {
            target: Target::Unsaid(_),
            delay: None,
            ..
        } => of_holes,
        Role::Prev { .. } | Role::EveryWhen { .. } | Role::Entered { .. } => true,
        role => role.cells() > 0,
    }
}

/// Whether this form has state or an `(entered?)`, in itself or in an operator that it calls: only then is
/// the bit of its branches or of its elements something to lose (SWAP-34). A `prev` on a name that is bound
/// outside reads the cell there.
fn holds_state(scoped: &Scoped, stateful: &[bool], form: usize, of_holes: bool) -> bool {
    let inside = form..scoped.ends[form];
    scoped.roles[inside.clone()].iter().any(|role| match role {
        Role::Call { defop, .. } | Role::Bare { defop, .. } => stateful[*defop],
        Role::Prev {
            target: Target::Name(used),
            ..
        } => inside.contains(&scoped.bindings[scoped.uses[*used].binding].form()),
        role => has_a_cell(role, of_holes),
    })
}

/// The reason to stop where only the bits ask, which the model keeps where the rules know no state: the place of a
/// cell under a pair that is taken apart matters to no one else then.
fn unasked(reason: &'static str) -> &'static str {
    match reason {
        apart::UNNAMED => FAULT,
        reason => reason,
    }
}

/// Whether a branch or an element has a bit there.
fn has_a_bit(role: &Role) -> bool {
    matches!(
        role,
        Role::If { .. } | Role::Match { .. } | Role::Fade { .. } | Role::ForEach { .. }
    )
}

impl<'v> Side<'v> {
    /// The name at this leaf, which a `let`, a parameter, a binder or a pattern binds.
    fn local(&self, node: usize, by_module: bool) -> &'v str {
        let name = self.tree.leaf(node).expect("the leaf of a name");
        match by_module {
            true => module::written(name),
            false => name,
        }
    }

    /// How long the longest name of a cell of a `hold-when` in this form is: each has a letter for every other one
    /// around it.
    fn deepest_hold(&self, node: usize) -> usize {
        let leaves = (node..self.tree.end(node)).filter_map(|inside| self.tree.leaf(inside));
        let names = leaves.filter(|leaf| is_of_a_hold(leaf));
        names.map(str::len).max().unwrap_or(0)
    }

    /// Whether a `prev` over a hole stands in it.
    fn looks_back_at_a_hole(&self) -> bool {
        let mut roles = self.scoped.roles.iter();
        roles.any(|role| has_a_cell(role, true) && !has_a_cell(role, false))
    }

    /// Whether an `is` stands in it, or a `became?`, which is a `rising` over one.
    fn has_an_is(&self) -> bool {
        let mut roles = self.scoped.roles.iter();
        roles.any(|role| matches!(role, Role::Is { .. }))
    }

    /// Whether this node stands for a branch of the `match` that an `is` stands for: every one in it but the
    /// value; and in a `became?` its head.
    fn is_branch_of_an_is(&self, node: usize) -> bool {
        let around = self.tree.parent(node);
        let is = around.and_then(|of| match self.scoped.roles[of] {
            Role::Is { .. } => Some(of),
            _ => self.is_of_an_edge(of),
        });
        is.is_some_and(|is| self.branches_of_an_is(is).contains(&node))
    }

    /// Whether an `every-when` stands around this node.
    fn is_in_an_every(&self, node: usize) -> bool {
        let mut around = std::iter::successors(Some(node), |&of| self.tree.parent(of));
        around.any(|of| matches!(self.scoped.roles[of], Role::EveryWhen { .. }))
    }

    /// The words that mean what a `let`, a parameter, a binder or a pattern binds.
    fn locals(&self) -> HashSet<usize> {
        let bound = self.scoped.bindings.iter().map(|of| of.name);
        let used = self.scoped.uses.iter().map(|of| of.node);
        bound.chain(used).collect()
    }

    /// How this version writes a type.
    fn spelled(&self, of: &Written) -> Spelled {
        let text = of.text.clone();
        self.scoped
            .spelled(self.tree, self.modules, text, &of.named)
    }

    /// The same for the type that stands at this node.
    pub(crate) fn spelled_at(&self, node: usize) -> Spelled {
        let words = (node..self.scoped.ends[node]).filter_map(|k| self.tree.leaf(k));
        let types = &self.scoped.types;
        let named = words.filter_map(|word| types.iter().position(|of| of.names.name == word));
        let named: Vec<usize> = named.collect();
        let text = self.tree.text(node);
        self.scoped.spelled(self.tree, self.modules, text, &named)
    }
}

impl<'v> Version<'v> {
    fn new(side: Side<'v>, codes: &mut Codes, reading: Reading) -> Version<'v> {
        let mut forms: HashMap<usize, Vec<usize>> = HashMap::new();
        for (k, binding) in side.scoped.bindings.iter().enumerate() {
            forms.entry(binding.form()).or_default().push(k);
        }
        let all = side.scoped.sequences.all.iter().flat_map(|of| &of.steps);
        let held = all
            .clone()
            .flat_map(|&(step, _)| side.scoped.sequences.names(step));
        let held = held.map(|&(leaf, _)| leaf).collect();
        let steps = all.filter(|(_, what)| !matches!(what, What::Together | What::Through));
        let steps = steps.map(|&(step, _)| step).collect();
        let code = match reading.by_module {
            false => codes.of(side, &steps, |_, word| word.into()),
            true => {
                let locals = side.locals();
                codes.of(side, &steps, |node, word| match locals.contains(&node) {
                    true => module::without_a_number(word),
                    false => side.modules.told(word),
                })
            }
        };
        Version {
            side,
            code,
            forms,
            cells: forms::cells(side, &held),
            held,
            steps,
            stateful: reaching(side.scoped, |role| has_a_cell(role, reading.of_holes)),
            run: Slower::of(side),
            origins: Origins::of(side),
            sure: OnceCell::new(),
            is_as_a_match: reading.is_as_a_match,
        }
    }
}

/// Whether the types at these nodes, one of each version, are one (SWAP-11): they are written alike, and
/// so are the definitions of all that they name (STORE-14).
///
/// A type variable of an operator is one only where it stands for the same types: where that is
/// `varied`, or the types are functions, the model does not see it.
pub(crate) fn same_type(
    sides: [Side<'_>; 2],
    nodes: [usize; 2],
    varied: bool,
) -> Result<bool, &'static str> {
    let held = |side: usize| sides[side].checked.held.get(&nodes[side]);
    let seen = |side: usize| match &sides[side].checked.seen {
        Some(seen) => seen.get(&nodes[side]),
        None => held(side),
    };
    let (Some(old), Some(new)) = (held(OLD), held(NEW)) else {
        return Err(FAULT);
    };
    if old.is_cut || new.is_cut {
        return Err(LARGE_TYPES);
    }
    let are_same =
        |old: &Written, new: &Written| sides[OLD].spelled(old).is(&sides[NEW].spelled(new));
    let same = are_same(old, new)?;
    // What the ports give, the model does not know, and so it may compare other types.
    let as_seen = match (seen(OLD), seen(NEW)) {
        (Some(old), Some(new)) => are_same(old, new)?,
        (old, new) => old.is_none() && new.is_none(),
    };
    if same != as_seen || same && (old.function || old.variable && varied) {
        return Err(FAULT);
    }
    Ok(same)
}

/// What the new version of an island takes over of the state of the old one, which is one with
/// `:replicate :exact` or not.
pub(crate) fn carried(
    sides: [Side<'_>; 2],
    roots: [Roots<'_>; 2],
    from: &Cells,
    exact: bool,
) -> Result<Carried, &'static str> {
    if from.holds_a_readback() || holds_on_the_gpu(sides[OLD], from) {
        return Err(GPU_STATE);
    }
    // Of one that has read nothing yet the model loses the start value at every swap, against SWAP-08 and SWAP-19.
    if !from.readbacks.is_empty() {
        return Err(FAULT);
    }
    let read = |reading: Reading| Taken::over(sides, roots, from, exact, reading);
    let swap = read(Reading::default())?;
    // The model tells the modules apart by their numbers in the block, and so another one before
    // them, or one in their place, changes to it what a name means.
    let are_many = sides.iter().any(|side| side.modules.are_many());
    if are_many {
        let by_rule = read(Reading {
            by_module: true,
            ..Reading::default()
        });
        let by_rule = by_rule.map_err(|_| FAULT)?;
        let result = |of: &Taken| (of.lost, of.doubtful);
        if by_rule.moves != swap.moves
            || by_rule.to.steps != swap.to.steps
            || result(&by_rule) != result(&swap)
        {
            return Err(FAULT);
        }
    }
    let looks_at_holes = !swap.lost && sides[OLD].looks_back_at_a_hole();
    let as_with_a_cell = looks_at_holes.then(|| {
        read(Reading {
            of_holes: true,
            ..Reading::default()
        })
    });
    let may_be_lost = as_with_a_cell.transpose()?.is_some_and(|swap| swap.lost);
    let (mut lost_as_a_match, mut unlike_a_match) = (swap.lost, false);
    if sides.iter().any(|side| side.has_an_is()) {
        let as_a_match = read(Reading {
            by_module: are_many,
            is_as_a_match: true,
            ..Reading::default()
        });
        let as_a_match = as_a_match.map_err(|_| IS_AS_A_MATCH)?;
        if as_a_match.has_a_twist {
            return Err(IS_AS_A_MATCH);
        }
        // Nothing in this version can ask for the bit of a branch of an `is`: that is `true` or `false`.
        let moves = as_a_match.moves.iter();
        let moves = moves.filter(|[_, (_, to)]| !sides[NEW].is_branch_of_an_is(*to));
        unlike_a_match = as_a_match.is_asked_for
            || !moves.eq(&swap.moves)
            || as_a_match.to.steps != swap.to.steps;
        lost_as_a_match = as_a_match.lost;
    }
    Ok(Carried {
        cells: swap.to,
        lost: swap.lost,
        doubtful: swap.doubtful || may_be_lost,
        lost_as_a_match,
        unlike_a_match,
    })
}

/// Whether a cell of an island holds a value on the GPU. A raster and a pool say that themselves, and of
/// other values it is their type that does.
fn holds_on_the_gpu(side: Side<'_>, cells: &Cells) -> bool {
    let Side {
        scoped, checked, ..
    } = side;
    let mut named = HashMap::new();
    let bindings = scoped.bindings.iter();
    named.extend(bindings.map(|of| (of.name, of.expression)));
    let lies_there = |data: &Data, lanes: &[usize], node: usize, variables: bool| {
        // A type variable of the operator around it may stand for one there.
        let varies = variables && checked.held.get(&node).is_some_and(|of| of.variable);
        let of = checked.held_on_the_gpu.get(&node);
        let by_type = varies || of.is_some();
        let of = of.and_then(Option::as_ref);
        data.any_within(lanes, of, &scoped.types, &|data, lanes, of| match data {
            Data::Raster(_) => true,
            Data::Pool(pools) => lanes.iter().any(|&lane| pools.kinds[lane].on_the_gpu),
            Data::List(_) | Data::Record(_) | Data::Case(_) => false,
            _ => {
                let may = matches!(
                    of,
                    None | Some(Declared::Raster(..) | Declared::Variable(_) | Declared::Untyped)
                );
                by_type && may
            }
        })
    };
    let mut todo = vec![(TOP, None, false)];
    while let Some((instance, step, variables)) = todo.pop() {
        let range = (instance, 0)..=(instance, usize::MAX);
        let holds = |node: usize, column: &Column| {
            // Of a film the cell is the time behind its `:on`, and not the picture that it gives.
            let is_a_time = matches!(scoped.roles[node], Role::Look { .. });
            !is_a_time && lies_there(&column.data, &active(column), node, variables)
        };
        let mut values = cells.values.range(range.clone());
        let mut retained = cells.retained.range(range.clone());
        let mut fades = cells.fades.range(range);
        if values.any(|(&(_, node), of)| holds(*named.get(&node).unwrap_or(&node), of))
            || retained.any(|(&(_, node), of)| holds(node, &of.values))
            || fades.any(|(&(_, node), of)| match scoped.roles[node] {
                Role::Fade { value, .. } => of.iter().any(|of| holds(value, &of.value)),
                _ => unreachable!("an xfade"),
            })
        {
            return true;
        }
        todo.extend(cells.calls(instance).map(|(call, callee)| {
            if step != Some(call) && scoped.sequences.what(call).is_some() {
                return (callee, Some(call), variables);
            }
            let there = match (&scoped.roles[call], checked.variables.get(&call)) {
                (Role::ForEach { .. }, _) => variables,
                (_, of) => of.is_some_and(|of| of.raster || of.variable && variables),
            };
            (callee, None, there)
        }));
    }
    false
}

/// The lanes in which a column has values.
fn active(column: &Column) -> Vec<usize> {
    let lanes = 0..column.active.len();
    lanes.filter(|&lane| column.active[lane]).collect()
}

/// Whether an island that the new version does not have holds something to lose (SWAP-12, SWAP-34); with `of_holes` as the
/// model sees it, for which a `prev` over a hole has a cell.
pub(crate) fn ended(side: Side<'_>, island: usize, cells: &Cells, of_holes: bool) -> bool {
    let stateful = reaching(side.scoped, |role| has_a_cell(role, of_holes));
    let holds = |form: usize| holds_state(side.scoped, &stateful, form, of_holes);
    // The bit of its top level is there once it has computed a tick.
    cells.ran() && holds(island) || cells.has(side, TOP, &cells.looking(), &holds)
}

/// What a swap has taken over.
struct Taken {
    to: Cells,
    lost: bool,
    doubtful: bool,
    moves: Vec<[Key; 2]>,
    is_asked_for: bool,
    /// Whether an `is` and a `match` differ only in what they give, where an `is` is read as a `match`.
    has_a_twist: bool,
}

impl Taken {
    /// Finds a place for all that `from` holds.
    fn over(
        sides: [Side<'_>; 2],
        roots: [Roots<'_>; 2],
        from: &Cells,
        exact: bool,
        reading: Reading,
    ) -> Result<Taken, &'static str> {
        let taken = |from: &Cells, begins_anew: bool| {
            let mut of = Swap::of(sides, roots, from, exact, reading, false)?;
            Ok(Taken {
                has_a_twist: reading.is_as_a_match && of.has_a_twist(),
                is_asked_for: of.is_asked_for,
                to: of.to,
                lost: of.lost || begins_anew,
                doubtful: of.doubtful,
                moves: of.moves,
            })
        };
        if from.steps.is_empty() {
            return taken(from, false);
        }
        let Undone { sequences, held } = Swap::of(sides, roots, from, exact, reading, true)?.undone;
        if sequences.is_empty() && held.is_empty() {
            return taken(from, false);
        }
        let mut left = from.clone();
        for ((instance, sequence), lanes) in sequences {
            let range = sequence..sides[OLD].scoped.ends[sequence];
            left.begin_anew(instance, range, &lanes);
        }
        for (at, lanes) in held {
            left.forget(at, &lanes);
        }
        taken(&left, true)
    }
}

impl<'v, 'c> Swap<'v, 'c> {
    /// Finds a place for all that `from` holds; where it only looks, for the steps of the sequences.
    fn of(
        sides: [Side<'v>; 2],
        roots: [Roots<'v>; 2],
        from: &'c Cells,
        exact: bool,
        reading: Reading,
        looks: bool,
    ) -> Result<Self, &'static str> {
        let mut codes = Codes::new(reading.is_as_a_match);
        let versions = sides.map(|side| Version::new(side, &mut codes, reading));
        let bindings = sides[OLD].scoped.bindings.iter().enumerate();
        let mut swap = Swap {
            codes,
            versions: Rc::new(versions),
            roots,
            from,
            to: Cells::new(from.keeps),
            ways: Default::default(),
            exact,
            lost: false,
            doubtful: false,
            moves: Vec::new(),
            reading,
            branches: Branches::default(),
            bodies: HashMap::new(),
            found: HashMap::new(),
            types: HashMap::new(),
            looked: HashSet::new(),
            named: bindings.map(|(k, of)| (of.name, k)).collect(),
            lifted: from.lifted.iter().map(|&(_, call)| call).collect(),
            bits: reaching(sides[OLD].scoped, has_a_bit),
            entered: reaching(sides[NEW].scoped, |role| {
                matches!(role, Role::Entered { .. })
            }),
            asking: reaching(sides[OLD].scoped, |role| matches!(role, Role::Is { .. })),
            is_asked_for: false,
            contexts: HashMap::from([(OUTERMOST, OUTERMOST)]),
            later: Vec::new(),
            looking: from.looking(),
            slower: HashMap::new(),
            sequences: HashMap::new(),
            looks,
            undone: Undone::default(),
            missing: HashSet::new(),
            visited: Vec::new(),
        };
        for sequence in &sides[OLD].scoped.sequences.all {
            let steps = sequence.steps.iter().map(|&(step, _)| step);
            swap.sequences
                .extend(steps.map(|step| (step, sequence.node)));
        }
        // ENTER-13: the top level is a context that stays.
        swap.to.ticks = from.ticks;
        swap.to.dropped = from.dropped;
        let mut todo = vec![Pair {
            instances: [TOP; 2],
            codes: [Whose::Island; 2],
            calls: [NO_CALL; 2],
            varied: false,
            context: OUTERMOST,
        }];
        while let Some(pair) = todo.pop() {
            let found = swap.found(pair.codes);
            swap.visited.push(pair.codes);
            swap.names(&pair, &found)?;
            swap.values(&pair, &found)?;
            swap.bits(&pair, &found)?;
            swap.calls(&pair, &found, &mut todo)?;
            swap.steps(&pair, &found, &mut todo)?;
            // Before the first tick no bit is there to lose.
            if from.ran() && !looks {
                swap.look_for_bits(pair.codes, false)?;
            }
        }
        swap.entries();
        swap.side_by_side()?;
        if reading.is_as_a_match && from.ran() && !looks {
            swap.look_at_each_is()?;
        }
        // The model asks for a name wherever it is in the program, also in another element.
        let known = swap.to.values.iter();
        let known = known.filter(|(_, of)| of.active.contains(&true));
        let known: HashSet<usize> = known.map(|(&(_, leaf), _)| leaf).collect();
        let is_known = |names: &Vec<usize>| names.iter().all(|leaf| known.contains(leaf));
        match swap.missing.iter().any(is_known) {
            true => Err(FAULT),
            false => Ok(swap),
        }
    }

    /// Whether these keys mean the same in both versions: the model tells the cases in them apart by
    /// the numbers of their modules.
    fn keeps_keys<'k>(
        &self,
        mut keys: impl Iterator<Item = &'k ElementKey>,
    ) -> Result<(), &'static str> {
        if self.looks {
            return Ok(());
        }
        let [old, new] = self.versions.each_ref().map(|of| of.side.modules);
        let stays = |name: &str| old.named(name) == new.named(name);
        match keys.all(|key| key.names().into_iter().all(stays)) {
            true => Ok(()),
            false => Err(FAULT),
        }
    }

    /// Notes that what was at the first place is at the second one now, and gives that.
    fn moved(&mut self, from: Key, to: Key) -> Key {
        self.moves.push([from, to]);
        to
    }

    /// Whether what a cell holds has the same type at both nodes (SWAP-11); the reason to stop where not.
    fn same_type(&mut self, nodes: [usize; 2], varied: bool) -> Result<(), &'static str> {
        let sides = self.versions.each_ref().map(|of| of.side);
        let same = self.types.entry((nodes, varied));
        match same.or_insert_with(|| same_type(sides, nodes, varied)) {
            Ok(true) => Ok(()),
            Ok(false) => Err(SHAPES),
            Err(reason) => Err(reason),
        }
    }

    /// The same for a cell without a name, which may hold more than its form gives.
    fn same_types(&mut self, nodes: [usize; 2], varied: bool) -> Result<(), &'static str> {
        self.same_type(nodes, varied)?;
        let sides = self.versions.each_ref().map(|of| of.side);
        let [old, new] = [OLD, NEW].map(|side| sides[side].scoped.roles[nodes[side]].holds_too());
        match (old, new) {
            (Some(old), Some(new)) => self.same_type([old, new], varied),
            _ => Ok(()),
        }
    }

    /// The body of this code.
    fn body(&mut self, side: usize, code: Whose) -> Rc<Body<'v>> {
        if let Some(body) = self.bodies.get(&(side, code)) {
            return Rc::clone(body);
        }
        let version = &self.versions[side];
        let roles = &version.side.scoped.roles;
        let (head, roots, part) = match &code {
            Whose::Island => (self.roots[side].head, self.roots[side].body, Part::Other),
            Whose::Form(node) => match &roles[*node] {
                Role::ForEach { body, .. } => (Some(*node), &body[..], Part::Other),
                _ => (None, std::slice::from_ref(node), Part::Other),
            },
            // It is a context of its own (STEP-37).
            Whose::Step(node) => (None, std::slice::from_ref(node), Part::Branch),
            Whose::Sequence(node) => match &roles[*node] {
                Role::Sequence(steps) => (None, &steps[..], Part::Other),
                _ => unreachable!("a sequence"),
            },
        };
        let walker = Walker {
            side: version.side,
            forms: &version.forms,
            cells: &version.cells,
            steps: matches!(code, Whose::Sequence(_)).then_some(&version.steps),
            by_module: self.reading.by_module,
            is_as_a_match: self.reading.is_as_a_match,
            branches: &mut self.branches,
        };
        let body = Rc::new(walker.walk(head, roots, part));
        self.bodies.insert((side, code), Rc::clone(&body));
        body
    }

    /// What the swap finds again in these two bodies.
    fn found(&mut self, codes: [Whose; 2]) -> Rc<Found<'v>> {
        if let Some(found) = self.found.get(&codes) {
            return Rc::clone(found);
        }
        let bodies = [OLD, NEW].map(|side| self.body(side, codes[side]));
        let versions = self.versions.each_ref();
        let is_between = matches!(codes[OLD], Whose::Sequence(_));
        let by_module = self.reading.by_module;
        let found = Found::new(&mut self.codes, versions, bodies, by_module, is_between);
        let found = Rc::new(found);
        self.found.insert(codes, Rc::clone(&found));
        found
    }

    /// What a cell of the new version takes over of a column of the old one: the pools in it get as many
    /// places as the new version writes for them (SWAP-28), but for these lanes, in which it is computed
    /// anew. The way to the pools begins at these nodes.
    fn refitted(
        &mut self,
        pair: &Pair,
        nodes: [usize; 2],
        cell: Cell,
        column: &Column,
        anew: Option<&[bool]>,
    ) -> Result<Column, &'static str> {
        if self.looks {
            return Ok(column.clone());
        }
        let mut lanes = active(column);
        lanes.retain(|&lane| anew.is_none_or(|anew| !anew[lane]));
        let mut refit = Refit {
            codes: &mut self.codes,
            versions: self.versions.each_ref(),
            ways: &mut self.ways,
            exact: self.exact,
            generation: self.from.dropped,
        };
        let begins = [OLD, NEW].map(|side| (nodes[side], pair.calls[side]));
        let Refitted {
            column,
            lost,
            dropped,
        } = refit.refitted(begins, cell, column, &lanes)?;
        self.lost |= lost;
        self.to.dropped = self.to.dropped.max(dropped);
        Ok(column)
    }

    /// The cells of the names in this pair; those that a sequence holds lie between its steps.
    fn names(&mut self, pair: &Pair, found: &Found<'v>) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let cells = self.from;
        let (range, is_held) = match pair.codes[OLD] {
            Whose::Sequence(node) => (node..self.versions[OLD].side.scoped.ends[node], true),
            _ => (0..usize::MAX, false),
        };
        for (&(_, leaf), column) in cells.values.range((from, range.start)..(from, range.end)) {
            // The leaf of a name is a node that no other part of the program is.
            let Some(&k) = self.named.get(&leaf) else {
                continue;
            };
            if self.versions[OLD].held.contains(&leaf) != is_held {
                continue;
            }
            let [old, new] = &*self.versions;
            if !column.active.contains(&true) || !old.cells.contains(&k) {
                continue;
            }
            let binding = &old.side.scoped.bindings[k];
            let by_module = self.reading.by_module;
            let name = old.side.local(leaf, by_module);
            let [here, there] = &found.bodies;
            let place = here.place_of(binding.form()).ok_or(FAULT)?;
            let place = found.binder(self.versions.each_ref(), place, name, Names::Kept)?;
            let Some(place) = place else {
                self.lost = true;
                continue;
            };
            let other = new.binding(there.places[place].node, name, by_module);
            let other = other.expect("it binds the name");
            let (first, cell) = ([old.reads(k), new.reads(other)], Cell::Named(other));
            let other = &new.side.scoped.bindings[other];
            let nodes = [binding.expression, other.expression];
            let at = (to, other.name);
            self.same_type(nodes, pair.varied)?;
            let column = self.refitted(pair, first, cell, column, None)?;
            let at = self.moved((from, leaf), at);
            self.to.values.insert(at, column);
        }
        Ok(())
    }

    /// Where the state of a form without a name goes; none is a loss.
    fn form(&mut self, found: &Found<'v>, node: usize) -> Result<Option<usize>, &'static str> {
        let place = found.bodies[OLD].place_of(node).ok_or(FAULT)?;
        let there = found.state(self.versions.each_ref(), place)?;
        self.lost |= there.is_none();
        Ok(there.map(|there| found.bodies[NEW].places[there].node))
    }

    /// The cells without a name in this pair.
    fn values(&mut self, pair: &Pair, found: &Found<'v>) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let cells = self.from;
        let [here, there] = self.versions.each_ref().map(|of| of.side.scoped);
        let range = (from, 0)..=(from, usize::MAX);
        for (&(_, node), column) in cells.values.range(range.clone()) {
            let is_an_every = match here.roles[node] {
                Role::Prev { .. } | Role::Look { .. } => false,
                Role::EveryWhen { .. } => true,
                Role::Stateful { .. } => false,
                // A name.
                _ => continue,
            };
            if !column.active.contains(&true) {
                continue;
            }
            let Some(other) = self.form(found, node)? else {
                continue;
            };
            // Of a film or a sound the time since the last event (FILE-17), and nothing of what it shows.
            if let Role::Look { .. } = here.roles[node] {
                let at = self.moved((from, node), (to, other));
                self.to.values.insert(at, column.clone());
                continue;
            }
            self.same_types([node, other], pair.varied)?;
            let at = self.moved((from, node), (to, other));
            let anew = match is_an_every {
                true => self.changed(pair, [(from, node), at], &column.active)?,
                false => None,
            };
            let cell = match there.roles[other] {
                Role::Prev {
                    start: Some(start), ..
                } => Cell::Start(start),
                Role::Stateful { .. } => Cell::Within,
                _ => Cell::Unread,
            };
            let column = self.refitted(pair, [node, other], cell, column, anew.as_deref())?;
            self.to.values.insert(at, column);
            if is_an_every {
                self.keeps_time((from, node), at);
            }
            if let Some(anew) = anew {
                self.moved((from, node), at);
                self.to.forced.insert(at, anew);
            }
        }
        // One whose value a `reset-when` took still knows what it has seen of its context (ENTER-08, ENTER-13), and one
        // whose condition or body lacks a value how long that has been so (EVERY-07).
        let mut without: BTreeSet<Key> = self.looking.range(range.clone()).copied().collect();
        without.extend(cells.sums.range(range.clone()).map(|(&every, _)| every));
        without.retain(|every| {
            let value = cells.values.get(every);
            value.is_none_or(|of| !of.active.contains(&true))
        });
        for every in without {
            if let Some(other) = self.form(found, every.1)? {
                self.keeps_time(every, (to, other));
            }
        }
        for (&(_, node), counts) in cells.counts.range(range.clone()) {
            if counts.iter().all(|&count| count == 0) {
                continue;
            }
            if let Some(other) = self.form(found, node)? {
                let at = self.moved((from, node), (to, other));
                self.to.counts.insert(at, counts.clone());
            }
        }
        for (&(_, node), held) in cells.retained.range(range.clone()) {
            if let Some(other) = self.form(found, node)? {
                self.same_types([node, other], pair.varied)?;
                self.keeps_keys(held.entries.iter().flatten().map(|entry| &entry.key))?;
                let mut held = held.clone();
                held.values =
                    self.refitted(pair, [node, other], Cell::Unread, &held.values, None)?;
                let at = self.moved((from, node), (to, other));
                self.to.retained.insert(at, held);
            }
        }
        for (&(_, node), entries) in cells.fades.range(range) {
            if !entries.iter().any(Fading::is_any) {
                continue;
            }
            let Some(other) = self.form(found, node)? else {
                continue;
            };
            let (
                Role::Fade { value: old, .. },
                &Role::Fade {
                    value: new, time, ..
                },
            ) = (&here.roles[node], &there.roles[other])
            else {
                unreachable!("an xfade")
            };
            // Without a `:time` it holds nothing.
            if time.is_none() {
                self.lost = true;
                continue;
            }
            self.same_type([*old, new], pair.varied)?;
            let mut entries = entries.clone();
            for entry in &mut entries {
                entry.value =
                    self.refitted(pair, [node, other], Cell::Unread, &entry.value, None)?;
            }
            let at = self.moved((from, node), (to, other));
            self.to.fades.insert(at, entries);
        }
        Ok(())
    }

    /// An `every-when` goes to this place of the new version, with the time since its body has run.
    fn keeps_time(&mut self, every: Key, at: Key) {
        self.slower.insert(every, at);
        if let Some(sums) = self.from.sums.get(&every) {
            self.to.sums.insert(at, sums.clone());
        }
    }

    /// The lanes in which the body of an `every-when` runs once although its condition may not hold: those
    /// in which it holds a value, where the swap changes the body, and those in which it has not run since
    /// an earlier swap that did, if the body is pure (EVERY-16 to EVERY-20).
    fn changed(
        &self,
        pair: &Pair,
        at: [Key; 2],
        active: &[bool],
    ) -> Result<Option<Vec<bool>>, &'static str> {
        let nodes = at.map(|(_, node)| node);
        if self.looks || self.versions[NEW].acts(nodes[NEW], false) {
            return Ok(None);
        }
        let around = [OLD, NEW].map(|side| {
            let calls = self.ways[side].calls.seen_from_outside(pair.calls[side]);
            self.versions[side].types_within(calls.into_iter())
        });
        let changed = !slower::are_the_same_code(&self.versions, nodes, around)?;
        let waiting = self.from.forced.get(&at[OLD]);
        let waits = |lane: usize| waiting.is_some_and(|of| of.get(lane) == Some(&true));
        let anew = active.iter().enumerate();
        let anew: Vec<bool> = anew
            .map(|(lane, &on)| on && (changed || waits(lane)))
            .collect();
        if !anew.contains(&true) {
            return Ok(None);
        }
        // For the model a `prev` over a hole has a cell, against HOLE-04, and so the body is not pure.
        match self.versions[NEW].acts(nodes[NEW], true) {
            true => Err(FAULT),
            false => Ok(Some(anew)),
        }
    }

    /// The bits of the branches in this pair (ENTER-13).
    fn bits(&mut self, pair: &Pair, found: &Found<'v>) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let cells = self.from;
        for (&(_, node), bits) in cells.branches.range((from, 0)..=(from, usize::MAX)) {
            // A `when` has one branch, and the engine keeps a bit for the other one at its head.
            let Some(place) = found.bodies[OLD].place_of(node) else {
                continue;
            };
            if !bits.iter().any(|bit| bit.known) {
                continue;
            }
            match found.form(place, Kind::Branch)? {
                Some(there) => {
                    let context = self.context(pair, found, there);
                    let there = found.bodies[NEW].places[there].node;
                    let at = self.moved((from, node), (to, there));
                    self.contexts.insert((from, node), at);
                    self.to.branches.insert(at, bits.clone());
                    if self.versions[NEW].side.tree.goes_on(there) {
                        self.later.push([at, context]);
                    }
                }
                None => {
                    let form = found.bodies[OLD].places[place].around;
                    let form = form.expect("a branch stands in its form");
                    self.lost |= self.holds_state(found.bodies[OLD].places[form].node);
                }
            }
        }
        Ok(())
    }

    /// The context in the new version around this place of it, or the one that it is itself. A later case of a `cond`
    /// is none (COND-03).
    fn context(&self, pair: &Pair, found: &Found<'v>, place: usize) -> Key {
        let places = &found.bodies[NEW].places;
        let tree = self.versions[NEW].side.tree;
        let mut around = Some(place);
        while let Some(place) = around.map(|k| places[k]) {
            if place.part == Part::Branch && !tree.goes_on(place.node) {
                return (pair.instances[NEW], place.node);
            }
            around = place.around;
        }
        pair.context
    }

    /// The instances of the calls in this pair.
    fn calls(
        &mut self,
        pair: &Pair,
        found: &Found<'v>,
        todo: &mut Vec<Pair>,
    ) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let cells = self.from;
        let [here, there] = self.versions.each_ref().map(|of| of.side.scoped);
        for (call, callee) in cells.calls(from) {
            // What a sequence computes in an instance of its own.
            if pair.codes[OLD] != Whose::Step(call) && here.sequences.what(call).is_some() {
                continue;
            }
            let side = self.versions[OLD].side;
            let holds = |counts: &dyn Fn(usize) -> bool| {
                counts(call) && cells.are_elements(callee)
                    || cells.has(side, callee, &self.looking, counts)
            };
            if !holds(&|_| true) {
                continue;
            }
            let loses = holds(&|form| self.holds_state(form));
            if self.is_of_a_method(call) {
                // By the rules it goes with its call; the model finds no body of a method again.
                self.doubtful |= loses;
                continue;
            }
            let Some(other) = found.call(call)? else {
                self.lost |= loses;
                continue;
            };
            let codes = match (&here.roles[call], &there.roles[other]) {
                (Role::ForEach { .. }, Role::ForEach { .. }) => [call, other],
                (Role::Call { defop: a, .. }, Role::Call { defop: b, .. }) => {
                    [here.defops[*a].node, there.defops[*b].node]
                }
                // An element finds no body of an operator, nor the reverse.
                _ => {
                    self.lost |= loses;
                    continue;
                }
            };
            let codes = codes.map(Whose::Form);
            let at = self.moved((from, call), (to, other));
            let instance = self.to.instance(at);
            let place = found.bodies[NEW].place_of(other).ok_or(FAULT)?;
            let mut context = self.context(pair, found, place);
            if let Some(elements) = cells.elements.get(&callee) {
                self.keeps_keys(elements.iter().flatten().map(|element| &element.key))?;
                if !self.looks && cells.are_untold(callee) && self.reads_elements(call, other) {
                    return Err(NO_KERNEL);
                }
                self.to.elements.insert(instance, elements.clone());
                let first = |scoped: &Scoped, node: usize| match &scoped.roles[node] {
                    Role::ForEach { body, .. } => body[0],
                    _ => unreachable!("a for-each"),
                };
                context = (instance, first(there, other));
                self.contexts.insert((callee, first(here, call)), context);
            }
            let of_the_calls = [call, other];
            let is_call = matches!(here.roles[call], Role::Call { .. });
            todo.push(Pair {
                instances: [callee, instance],
                codes,
                calls: [OLD, NEW].map(|side| match is_call {
                    true => (self.ways[side].calls).within(pair.calls[side], of_the_calls[side]),
                    false => pair.calls[side],
                }),
                varied: match is_call {
                    true => self.varies(pair, of_the_calls)?,
                    false => pair.varied,
                },
                context,
            });
        }
        Ok(())
    }

    /// The sequences in this pair (STEP-34).
    fn steps(
        &mut self,
        pair: &Pair,
        found: &Found<'v>,
        todo: &mut Vec<Pair>,
    ) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let cells = self.from;
        let mut sequences: BTreeMap<usize, Vec<(usize, &[Standing])>> = BTreeMap::new();
        for (&(_, step), of) in cells.steps.range((from, 0)..=(from, usize::MAX)) {
            if of.iter().any(|&standing| standing != Standing::Not) {
                let steps = sequences.entry(self.sequences[&step]).or_default();
                steps.push((step, of));
            }
        }
        for (sequence, held) in sequences {
            // Without a place all is lost that it holds.
            let Some(other) = self.form(found, sequence)? else {
                continue;
            };
            self.moved((from, sequence), (to, other));
            let within = |instances: [usize; 2], codes: [Whose; 2]| Pair {
                instances,
                codes,
                ..*pair
            };
            let between = within(pair.instances, [sequence, other].map(Whose::Sequence));
            let range = (from, sequence)..(from, self.versions[OLD].side.scoped.ends[sequence]);
            let names = cells.values.range(range);
            let names = names.filter(|(_, of)| of.active.contains(&true));
            let names: Vec<usize> = names.map(|(&(_, leaf), _)| leaf).collect();
            let is_counted = |of: &Standing| matches!(of, Standing::Rounds(_));
            let mut rounds = Vec::new();
            let moves = self.moves.len();
            if !names.is_empty() || held.iter().any(|(_, of)| of.iter().any(is_counted)) {
                let found = self.found(between.codes);
                self.names(&between, &found)?;
                for &(step, of) in held.iter().filter(|(_, of)| of.iter().any(is_counted)) {
                    if let Some(there) = self.form(&found, step)? {
                        self.moved((from, step), (to, there));
                        rounds.push((step, there, of));
                    }
                }
            }
            let names: Vec<[usize; 2]> = self.moves[moves..]
                .iter()
                .filter(|[(_, leaf), _]| names.contains(leaf))
                .map(|&[(_, leaf), (_, there)]| [leaf, there])
                .collect();
            let versions = Rc::clone(&self.versions);
            let both = Both::new(versions.each_ref(), [sequence, other]);
            for (step, _) in &held {
                let codes = match versions[OLD].steps.contains(step) {
                    false => between.codes,
                    true => match both.partner(*step) {
                        Some(there) => [*step, there].map(Whose::Step),
                        None => continue,
                    },
                };
                // The model finds the place of where it stands among those of all forms in that body.
                self.found(codes).are_told()?;
            }
            for &(step, of) in &held {
                let stands = |of: &Standing| matches!(of, Standing::Since(_) | Standing::Lasting);
                let Some(callee) = cells.called_at((from, step)) else {
                    continue;
                };
                if let Some(there) = both.partner(step)
                    && of.iter().any(stands)
                {
                    self.moves.push([(from, step), (to, there)]);
                    let instance = self.to.instance((to, there));
                    todo.push(within([callee, instance], [step, there].map(Whose::Step)));
                }
            }
            let lanes = held[0].1.len();
            let mut anew = vec![false; lanes];
            let mut forgotten: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
            // Where it goes on depends on the steps, not on the time in them, and is worked out once for all lanes that
            // stand in the same ones.
            let mut ways = HashMap::new();
            for lane in 0..lanes {
                let (mut steps, mut ended) = (Vec::new(), Vec::new());
                for &(step, of) in &held {
                    match of[lane] {
                        Standing::Since(_) | Standing::Lasting | Standing::Before => {
                            steps.push((step, of[lane]));
                        }
                        Standing::Over(_) => ended.push((step, of[lane])),
                        Standing::Not | Standing::Rounds(_) => {}
                    }
                }
                let standing = steps.len();
                steps.append(&mut ended);
                if steps.is_empty() {
                    continue;
                }
                let alike = steps
                    .iter()
                    .map(|&(step, of)| (step, of == Standing::Lasting));
                let alike: Vec<(usize, bool)> = alike.collect();
                let way = ways
                    .entry((alike, standing))
                    .or_insert_with(|| both.way(&steps, standing));
                let Some(way) = way.as_ref().map_err(|reason| *reason)? else {
                    anew[lane] = true;
                    continue;
                };
                let is_unknown = |leaf: &usize| {
                    let cell = self.to.values.get(&(to, *leaf));
                    !cell.is_some_and(|cell| cell.active[lane])
                };
                let unknown: Vec<usize> = way.needed.iter().copied().filter(is_unknown).collect();
                if !unknown.is_empty() {
                    anew[lane] = true;
                    self.missing.insert(unknown);
                    continue;
                }
                for (step, since) in way.stands.as_ref().map_err(|reason| *reason)? {
                    let standing = match since {
                        Since::As(k) => steps[*k].1,
                        Since::Last(of) => {
                            let ago = of.iter().filter_map(|&k| steps[k].1.ago());
                            Standing::Over(ago.min().expect("one of them says so"))
                        }
                    };
                    self.to.stand((to, *step), (lane, lanes), standing);
                }
                let mut forget = |node| {
                    let of = forgotten.entry(node).or_insert_with(|| vec![false; lanes]);
                    of[lane] = true;
                };
                for &[leaf, there] in &names {
                    if !way.held.contains(&there) && cells.values[&(from, leaf)].active[lane] {
                        forget(leaf);
                    }
                }
                for &(step, there, of) in &rounds {
                    match way.held.contains(&there) {
                        true => self.to.stand((to, there), (lane, lanes), of[lane]),
                        false if is_counted(&of[lane]) => forget(step),
                        false => {}
                    }
                }
            }
            let forgotten = forgotten.into_iter();
            (self.undone.held).extend(forgotten.map(|(node, lanes)| ((from, node), lanes)));
            if anew.contains(&true) {
                self.undone.sequences.push(((from, sequence), anew));
            }
        }
        Ok(())
    }

    /// Whether this form of the old version has state or an `(entered?)`.
    fn holds_state(&self, form: usize) -> bool {
        let old = &self.versions[OLD];
        let form = match old.side.scoped.roles[form] {
            // That of a `became?` holds what its value does.
            Role::Is { value, .. } => value,
            _ => form,
        };
        let of_holes = self.reading.of_holes;
        holds_state(old.side.scoped, &old.stateful, form, of_holes)
    }

    fn is_of_a_method(&self, call: usize) -> bool {
        let scoped = self.versions[OLD].side.scoped;
        matches!(scoped.roles[call], Role::Call { defop, .. } if scoped.defops[defop].method.is_some())
    }

    /// Whether it matters which elements a `for-each` had: a bit in it is known of some of them, or the new
    /// one asks whether they were there.
    fn reads_elements(&self, old: usize, new: usize) -> bool {
        let here = self.versions[OLD].side.scoped;
        self.has_bits(old + 1..here.ends[old]) || self.asks(new)
    }

    /// Whether the type variables of an operator stand for other types in the new call.
    fn varies(&self, pair: &Pair, calls: [usize; 2]) -> Result<bool, &'static str> {
        let sides = self.versions.each_ref().map(|of| of.side);
        let none = Written::default();
        let written = |side: usize| {
            let checked = sides[side].checked;
            match checked.variables.get(&calls[side]) {
                // One is too large to be written.
                None if checked.typed.fixed.contains_key(&calls[side]) => Err(FAULT),
                of => Ok(of.unwrap_or(&none)),
            }
        };
        let (old, new) = (written(OLD)?, written(NEW)?);
        Ok(old.function
            || old.variable && pair.varied
            || sides[OLD].spelled(old) != sides[NEW].spelled(new))
    }

    /// Looks for the bits that the model keeps where the rules know no state: in the `fn` and the keys of
    /// this body, or in all of it, and in the operators that they call or that are functions. Whether it
    /// has computed them, the engine does not know; one that finds no place makes a loss doubtful, and one
    /// that an `(entered?)` of the new version may ask for, all of it.
    fn look_for_bits(&mut self, codes: [Whose; 2], all: bool) -> Result<(), &'static str> {
        let mut todo = vec![(codes, all)];
        while let Some((codes, all)) = todo.pop() {
            if self.doubtful || !self.looked.insert((codes, all)) {
                continue;
            }
            let found = self.found(codes);
            let here = self.versions[OLD].side.scoped;
            for (k, place) in found.bodies[OLD].inside() {
                let role = &here.roles[place.node];
                let is_a_value = matches!(role, Role::Bare { .. });
                if !(all || place.is_stateless || is_a_value || self.lifted.contains(&place.node)) {
                    continue;
                }
                if place.part == Part::Branch {
                    match found.form(k, Kind::Branch).map_err(unasked)? {
                        Some(there) if self.asks(found.bodies[NEW].places[there].node) => {
                            return Err(FAULT);
                        }
                        Some(_) => {}
                        None => {
                            let form = place.around.expect("a branch stands in its form");
                            self.doubtful |= self.holds_state(found.bodies[OLD].places[form].node);
                        }
                    }
                }
                match role {
                    Role::Call { defop, .. } | Role::Bare { defop, .. } if self.bits[*defop] => {}
                    Role::ForEach { .. } => {}
                    _ => continue,
                }
                match self.called(&found, place.node).map_err(unasked)? {
                    Some(codes) => todo.push((codes, true)),
                    None => self.doubtful |= self.holds_state(place.node),
                }
            }
        }
        Ok(())
    }

    /// The bodies that the `for-each`, the call or the bare name at this node of the old version computes, and what
    /// the swap finds for it.
    fn called(&self, found: &Found<'v>, node: usize) -> Result<Option<[Whose; 2]>, &'static str> {
        let [here, new] = self.versions.each_ref().map(|of| of.side.scoped);
        let there = found.call(node)?.map(|of| (of, &new.roles[of]));
        Ok(match (&here.roles[node], there) {
            (Role::ForEach { .. }, Some((other, Role::ForEach { .. }))) => {
                Some([node, other].map(Whose::Form))
            }
            (
                Role::Call { defop: a, .. } | Role::Bare { defop: a, .. },
                Some((_, Role::Call { defop: b, .. } | Role::Bare { defop: b, .. })),
            ) => Some([here.defops[*a].node, new.defops[*b].node].map(Whose::Form)),
            _ => None,
        })
    }

    /// Looks for the bits of the branches of each `is` of the old version, as those of a `match`: one that finds
    /// no place is a loss where state or an `(entered?)` stands in the `is` (SWAP-34), and one that finds a branch of
    /// a written `match` may be asked for there (ENTER-15), also in a later version where that has not computed it
    /// by then (ENTER-04). Whether the old version has computed an `is`, the engine does not know.
    fn look_at_each_is(&mut self) -> Result<(), &'static str> {
        let (mut todo, mut seen) = (std::mem::take(&mut self.visited), HashSet::new());
        while let Some(codes) = todo.pop() {
            if !seen.insert(codes) {
                continue;
            }
            let found = self.found(codes);
            let here = &self.versions[OLD];
            let body = &found.bodies[OLD];
            for (k, place) in body.inside() {
                match here.side.scoped.roles[place.node] {
                    Role::Call { defop, .. } | Role::Bare { defop, .. } if !self.asking[defop] => {}
                    Role::Call { .. } | Role::Bare { .. } | Role::ForEach { .. } => {
                        todo.extend(self.called(&found, place.node).map_err(unasked)?);
                    }
                    _ => {}
                }
                if !here.side.is_branch_of_an_is(place.node) {
                    continue;
                }
                let around = place.around.map(|around| body.places[around].node);
                match found.form(k, Kind::Branch).map_err(unasked)? {
                    None => self.lost |= around.is_some_and(|is| self.holds_state(is)),
                    Some(there) => {
                        let new = self.versions[NEW].side;
                        let body = &found.bodies[NEW];
                        let branch = body.places[there];
                        let is_in_none = branch
                            .around
                            .is_some_and(|of| body.places[of].branches == 0);
                        let runs_in_each_tick = codes == [Whose::Island; 2]
                            && self.roots[NEW].head.is_none()
                            && is_in_none
                            && !new.is_in_an_every(branch.node);
                        self.is_asked_for |= !new.is_branch_of_an_is(branch.node)
                            && (self.asks(branch.node) || !runs_in_each_tick);
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether an `(entered?)` stands in this form of the new version or in an operator that it calls.
    fn asks(&self, node: usize) -> bool {
        let scoped = self.versions[NEW].side.scoped;
        let mut roles = scoped.roles[node..scoped.ends[node]].iter();
        roles.any(|role| match role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => self.entered[*defop],
            role => matches!(role, Role::Entered { .. }),
        })
    }

    /// Whether an `is` and a `match` differ only in what they give, `(_ true)` instead of `(_ false)`. How far the
    /// literals of a `match` count that is not written, this reading does not follow (SWAP-05).
    fn has_a_twist(&mut self) -> bool {
        let mut codes = [HashSet::new(), HashSet::new()];
        for version in self.versions.iter() {
            for node in 0..version.side.scoped.roles.len() {
                if let Some(asked) = version.side.asked(node) {
                    let code = self
                        .codes
                        .of_an_is(&asked, |node| version.code.masked[node]);
                    let is_short = matches!(version.side.scoped.roles[node], Role::Is { .. });
                    if is_short || !asked.is_an_is() {
                        codes[usize::from(is_short)].insert(code);
                    }
                }
            }
        }
        !codes[0].is_disjoint(&codes[1])
    }

    /// Whether a branch or an element has a bit in these nodes of the old version.
    fn has_bits(&self, nodes: Range<usize>) -> bool {
        self.versions[OLD].side.scoped.roles[nodes]
            .iter()
            .any(|role| match role {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => self.bits[*defop],
                role => has_a_bit(role),
            })
    }

    /// What each `every-when` has seen of the entries of its context goes with both (ENTER-13).
    fn entries(&mut self) {
        for (&(context, every), seen) in &self.from.seen {
            let to = self.contexts.get(&context).zip(self.slower.get(&every));
            // Where one of them finds no place, its own state is lost, too.
            if let Some((&context, &every)) = to {
                self.to.seen.insert((context, every), seen.clone());
            }
        }
    }

    /// What the bits of later cases of a `cond` in the new version come to, for a `cond` keeps none (COND-03): the old
    /// version has an `if` in the last branch of another one there (COND-07). Where that `if` did not run, no case in it
    /// did, whatever their bits still say. An `every-when` in its condition reads the context around the `cond` now
    /// (ENTER-08). Its body has something to see there if it still waits to see that the `if` was entered, or if that
    /// context was entered since it ran. For the model it is enough to have seen the last entry of one of the two.
    fn side_by_side(&mut self) -> Result<(), &'static str> {
        let side = self.versions[NEW].side;
        for [later, around] in std::mem::take(&mut self.later) {
            let bits = self
                .to
                .branches
                .remove(&later)
                .expect("the bit of a later case");
            let cases = side.scoped.cases(side.tree, later.1);
            for &value in &cases.values {
                let of = self.to.branches.get_mut(&(later.0, value));
                for (of, bit) in of.into_iter().flatten().zip(&bits) {
                    of.was &= !bit.known || bit.was;
                }
            }
            let condition = cases.conditions[0];
            let condition = condition..side.scoped.ends[condition];
            let stands_there = |&every: &Key| {
                let node = self.to.node_in(later.0, every);
                node.is_some_and(|node| condition.contains(&node))
            };
            let seen_in = |context: Key| {
                let seen = self.to.seen.range((context, (0, 0))..);
                seen.map(|(&(of, every), _)| (of, every))
                    .take_while(move |&(of, _)| of == context)
                    .map(|(_, every)| every)
            };
            let mut readers: BTreeSet<Key> = seen_in(later).collect();
            readers.extend(seen_in(around).filter(stands_there));
            for every in readers {
                let asks = self.asks(every.1);
                let of_the_if = self.to.seen.remove(&(later, every));
                let around_it = self.to.branches.get(&around);
                let seen = self.to.seen.entry((around, every));
                let seen = seen.or_insert_with(|| vec![None; bits.len()]);
                for (lane, (seen, bit)) in seen.iter_mut().zip(&bits).enumerate() {
                    let of_the_if = of_the_if.as_ref().and_then(|of| of[lane]);
                    let entered = around_it.and_then(|bits| bits.get(lane));
                    let entered = entered.map_or(0, |bit| bit.entered);
                    let ran = of_the_if.max(*seen);
                    let waits = is_new(of_the_if, bit.entered) && is_new(*seen, entered);
                    if asks && waits != (is_new(ran, bit.entered) || is_new(ran, entered)) {
                        return Err(FAULT);
                    }
                    *seen = ran.filter(|_| !waits);
                }
            }
        }
        Ok(())
    }
}

impl Cells {
    /// The `every-when` that have seen an entry of their context (ENTER-08).
    fn looking(&self) -> BTreeSet<Key> {
        let seen = self.seen.iter();
        let some = seen.filter(|(_, seen)| seen.iter().any(Option::is_some));
        some.map(|(&(_, every), _)| every).collect()
    }

    /// Whether anything is in this instance, or in one that is called from there, that a swap can lose, with the
    /// `every-when` that are `looking`. A bit counts only where that holds of the form it belongs to (SWAP-34).
    fn has(
        &self,
        side: Side<'_>,
        instance: usize,
        looking: &BTreeSet<Key>,
        counts: &dyn Fn(usize) -> bool,
    ) -> bool {
        // The branch of a `match` stands in its form, and so does that of an `if`.
        let form = |branch: usize| {
            side.tree
                .parent(branch)
                .expect("a branch stands in its form")
        };
        let mut todo = vec![instance];
        while let Some(instance) = todo.pop() {
            let range = (instance, 0)..=(instance, usize::MAX);
            let mut values = self.values.range(range.clone());
            let mut bits = self.branches.range(range.clone());
            if values.any(|(_, of)| of.active.contains(&true))
                || (self.counts.range(range.clone())).any(|(_, of)| of.iter().any(|&n| n > 0))
                || (self.fades.range(range.clone())).any(|(_, of)| of.iter().any(Fading::is_any))
                || self.retained.range(range.clone()).next().is_some()
                || looking.range(range.clone()).next().is_some()
                || (self.steps.range(range)).any(|(_, of)| of.iter().any(|&of| of != Standing::Not))
                || bits.any(|(&(_, at), of)| of.iter().any(|bit| bit.known) && counts(form(at)))
            {
                return true;
            }
            for (call, callee) in self.calls(instance) {
                if self.are_elements(callee) && counts(call) {
                    return true;
                }
                todo.push(callee);
            }
        }
        false
    }

    /// Whether it is an instance of the body of a `for-each` that has elements.
    fn are_elements(&self, instance: usize) -> bool {
        let elements = self.elements.get(&instance);
        elements.is_some_and(|of| of.iter().any(Option::is_some))
    }
}
