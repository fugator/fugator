//! What another version of a program takes over of the state of an island (`69-swap`).
//!
//! A swap goes through the instances of the old version from outside in. The body of an instance and
//! the body in the new version that the swap finds for it are a pair: first those of the island
//! (SWAP-03), then those of each call of an operator and of each `for-each` in them (SWAP-04 to
//! SWAP-07). In a pair each cell goes to the place its name has, and one without a name with its form
//! ([`forms`]). The elements of a `for-each` go with their keys and keep their lanes.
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
//!   `:key`, where the rules know no state (FN-02, COLL-58), and finds none again in a method; it does not see the methods that an
//!   `every-when` calls (EVERY-20); it tells modules apart by their numbers in the block; and to it the
//!   name of an operator is bound in its own body.

mod alike;
mod body;
mod code;
mod forms;
mod pools;
mod slower;
mod structure;

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use super::cells::{Cells, ElementKey, Fading, Key};
use super::instances::TOP;
use super::kernel::NO_KERNEL;
use super::renew::OUTERMOST;
use crate::check::{Checked, LARGE_TYPES, Written};
use crate::column::{Column, Data};
use crate::module::{self, Modules};
use crate::part::FAULT;
use crate::read::Tree;
use crate::scope::{Declared, Role, Scoped, Target};
use crate::stateful::Stateful;
use crate::stored::SHAPES;
use body::{Body, Branches, Names, Part, Walker};
use code::Codes;
use forms::{Found, Kind, Version};
use pools::{Cell, NO_CALL, Refit, Refitted, Ways};
use slower::Slower;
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

/// In place of the node of an operator or of a `for-each`: the body is that of the island.
const ISLAND: usize = usize::MAX;

/// An instance of the old version and the one of the new version that takes it over.
struct Pair {
    instances: [usize; 2],
    /// The node of the operator or the `for-each` whose body it computes, or [`ISLAND`].
    codes: [usize; 2],
    /// The calls of operators around it, by their numbers in [`Ways`].
    calls: [usize; 2],
    /// The type variables of its operator stand for other types.
    varied: bool,
}

/// How a swap reads the two versions.
#[derive(Clone, Copy, Default)]
struct Reading {
    /// Modules are told apart by their names, not by their numbers in the block.
    by_module: bool,
    /// An `is` is the `match` that it stands for.
    is_as_a_match: bool,
}

struct Swap<'v, 'c> {
    codes: Codes,
    versions: [Version<'v>; 2],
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
    bodies: HashMap<(usize, usize), Rc<Body<'v>>>,
    found: HashMap<[usize; 2], Result<Rc<Found<'v>>, &'static str>>,
    /// Whether the types at these nodes are the same.
    types: HashMap<([usize; 2], bool), Result<bool, &'static str>>,
    /// The pairs of bodies in which the bits of what has no state, or all, have been looked for.
    looked: HashSet<([usize; 2], bool)>,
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
    /// Where an `every-when` goes.
    slower: HashMap<Key, Key>,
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

/// Whether it has a cell, or reads the context of its call.
fn has_a_cell(role: &Role) -> bool {
    matches!(
        role,
        Role::Prev { .. } | Role::EveryWhen { .. } | Role::Entered { .. }
    ) || role.cells() > 0
}

/// Whether this form has state or an `(entered?)`, in itself or in an operator that it calls: only then is
/// the bit of its branches or of its elements something to lose (SWAP-34). A `prev` on a name that is bound
/// outside reads the cell there.
fn holds_state(scoped: &Scoped, stateful: &[bool], form: usize) -> bool {
    let inside = form..scoped.ends[form];
    scoped.roles[inside.clone()].iter().any(|role| match role {
        Role::Call { defop, .. } | Role::Bare { defop, .. } => stateful[*defop],
        Role::Prev {
            target: Target::Name(used),
            ..
        } => inside.contains(&scoped.bindings[scoped.uses[*used].binding].form()),
        Role::Prev {
            target: Target::Unsaid(_),
            ..
        } => false,
        role => has_a_cell(role),
    })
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

    /// Whether an `is` stands in it. That in a `became?` is none for a swap.
    fn has_an_is(&self) -> bool {
        let mut roles = self.scoped.roles.iter().enumerate();
        roles.any(|(node, role)| matches!(role, Role::Is { .. }) && self.tree.leaf(node).is_none())
    }

    /// Whether this node stands for a branch of the `match` that an `is` stands for: every one in it but the
    /// value.
    fn is_branch_of_an_is(&self, node: usize) -> bool {
        let around = self.tree.parent(node).map(|of| &self.scoped.roles[of]);
        matches!(around, Some(Role::Is { value, .. }) if *value != node)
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

    /// The definitions of these types and of all that they name.
    pub(crate) fn definitions(&self, of: &[usize]) -> BTreeSet<String> {
        self.scoped.definitions(self.tree, self.modules, of)
    }

    /// The same for the type that stands at this node.
    pub(crate) fn definitions_in(&self, node: usize) -> BTreeSet<String> {
        let words = (node..self.scoped.ends[node]).filter_map(|k| self.tree.leaf(k));
        let types = &self.scoped.types;
        let named = words.filter_map(|word| types.iter().position(|of| of.names.name == word));
        self.definitions(&named.collect::<Vec<_>>())
    }
}

impl<'v> Version<'v> {
    fn new(side: Side<'v>, codes: &mut Codes, reading: Reading) -> Version<'v> {
        let mut forms: HashMap<usize, Vec<usize>> = HashMap::new();
        for (k, binding) in side.scoped.bindings.iter().enumerate() {
            forms.entry(binding.form()).or_default().push(k);
        }
        let code = match reading.by_module {
            false => codes.of(side, |_, word| word.into()),
            true => {
                let locals = side.locals();
                codes.of(side, |node, word| match locals.contains(&node) {
                    true => module::without_a_number(word),
                    false => side.modules.told(word),
                })
            }
        };
        Version {
            side,
            code,
            forms,
            cells: forms::cells(side),
            stateful: reaching(side.scoped, has_a_cell),
            run: Slower::of(side.scoped),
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
    let are_same = |old: &Written, new: &Written| {
        old.text == new.text
            && sides[OLD].definitions(&old.named) == sides[NEW].definitions(&new.named)
    };
    let same = are_same(old, new);
    // What the ports give, the model does not know, and so it may compare other types.
    let as_seen = match (seen(OLD), seen(NEW)) {
        (Some(old), Some(new)) => are_same(old, new),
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
    let read = |reading: Reading| Swap::of(sides, roots, from, exact, reading);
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
        let result = |of: &Swap<'_, '_>| (of.lost, of.doubtful);
        if by_rule.moves != swap.moves || result(&by_rule) != result(&swap) {
            return Err(FAULT);
        }
    }
    let (mut lost_as_a_match, mut unlike_a_match) = (swap.lost, false);
    if sides.iter().any(|side| side.has_an_is()) {
        let as_a_match = read(Reading {
            by_module: are_many,
            is_as_a_match: true,
        });
        let mut as_a_match = as_a_match.map_err(|_| IS_AS_A_MATCH)?;
        if as_a_match.has_a_twist() {
            return Err(IS_AS_A_MATCH);
        }
        // Nothing in this version can ask for the bit of a branch of an `is`: that is `true` or `false`.
        let moves = as_a_match.moves.iter();
        let moves = moves.filter(|[_, (_, to)]| !sides[NEW].is_branch_of_an_is(*to));
        unlike_a_match = as_a_match.is_asked_for || !moves.eq(&swap.moves);
        lost_as_a_match = as_a_match.lost;
    }
    Ok(Carried {
        cells: swap.to,
        lost: swap.lost,
        doubtful: swap.doubtful,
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
    let mut todo = vec![(TOP, false)];
    while let Some((instance, variables)) = todo.pop() {
        let range = (instance, 0)..=(instance, usize::MAX);
        let holds = |node: usize, column: &Column| {
            lies_there(&column.data, &active(column), node, variables)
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
            let there = match (&scoped.roles[call], checked.variables.get(&call)) {
                (Role::ForEach { .. }, _) => variables,
                (_, of) => of.is_some_and(|of| of.raster || of.variable && variables),
            };
            (callee, there)
        }));
    }
    false
}

/// Whether it may matter that a `became?` is the `rising` over a `match` that it stands for (STATE-09) to a swap as
/// well, which no rule says either. It does not where all of them stay. Nor does it where neither version has
/// another `rising` or `match` that could be taken for one of them and where no `match` could lose the bit of its
/// branch, with state in its value (SWAP-34): then a `became?` and that pair of forms find their places alike.
fn may_be_a_rising(versions: &[Version<'_>; 2]) -> bool {
    let [old, new] = versions.each_ref().map(edges_of_cases);
    if old == new {
        return false;
    }
    let of = old.iter().chain(&new);
    let asked: HashSet<(u32, usize)> = of.clone().map(|of| (of.case, of.parts)).collect();
    let cases: HashSet<u32> = asked.iter().map(|&(case, _)| case).collect();
    let is_alike = |version: &Version<'_>| {
        let is_one = |role: &Role| {
            matches!(role, Role::Match { .. }) || role.stateful() == Some(Stateful::Rising)
        };
        version.side.scoped.roles.iter().any(is_one) || version.side.has_an_is()
    };
    asked.len() > cases.len()
        || cases.len() > 1 && of.clone().any(|of| of.holds_state)
        || versions.iter().any(is_alike)
}

/// A `became?` as [`may_be_a_rising`] compares it.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct EdgeOfACase {
    text: u32,
    case: u32,
    /// How many parts the case has.
    parts: usize,
    /// Whether state stands in the value.
    holds_state: bool,
}

/// Every `became?` of a version, in an order of their own.
fn edges_of_cases(version: &Version<'_>) -> Vec<EdgeOfACase> {
    let (scoped, code) = (version.side.scoped, &version.code.whole);
    let roles = scoped.roles.iter().enumerate();
    let edges = roles.filter_map(|(node, role)| match role {
        Role::Stateful {
            of: Stateful::Became,
            args,
            ..
        } => Some((node, args[0])),
        _ => None,
    });
    let edges = edges.map(|(node, is)| {
        let Role::Is { value, case } = scoped.roles[is] else {
            unreachable!("the `is` of a `became?`")
        };
        EdgeOfACase {
            text: code[node],
            case: code[is],
            parts: case.map_or(0, |(of, case)| scoped.types[of].parts_of(case)),
            holds_state: holds_state(scoped, &version.stateful, value),
        }
    });
    let mut edges: Vec<EdgeOfACase> = edges.collect();
    edges.sort_unstable();
    edges
}

/// The lanes in which a column has values.
fn active(column: &Column) -> Vec<usize> {
    let lanes = 0..column.active.len();
    lanes.filter(|&lane| column.active[lane]).collect()
}

/// Whether an island that the new version does not have holds something to lose (SWAP-12, SWAP-34).
pub(crate) fn ended(side: Side<'_>, island: usize, cells: &Cells) -> bool {
    let stateful = reaching(side.scoped, has_a_cell);
    let holds = |form: usize| holds_state(side.scoped, &stateful, form);
    // The bit of its top level is there once it has computed a tick.
    cells.ran && holds(island) || cells.has(side, TOP, &holds)
}

impl<'v, 'c> Swap<'v, 'c> {
    /// Finds a place for all that `from` holds.
    fn of(
        sides: [Side<'v>; 2],
        roots: [Roots<'v>; 2],
        from: &'c Cells,
        exact: bool,
        reading: Reading,
    ) -> Result<Self, &'static str> {
        let mut codes = Codes::new(reading.is_as_a_match);
        let versions = sides.map(|side| Version::new(side, &mut codes, reading));
        if may_be_a_rising(&versions) {
            return Err(IS_AS_A_MATCH);
        }
        let bindings = sides[OLD].scoped.bindings.iter().enumerate();
        let mut swap = Swap {
            codes,
            versions,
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
            slower: HashMap::new(),
        };
        // ENTER-13: the top level is a context that stays.
        swap.to.ran = from.ran;
        swap.to.dropped = from.dropped;
        let mut todo = vec![Pair {
            instances: [TOP; 2],
            codes: [ISLAND; 2],
            calls: [NO_CALL; 2],
            varied: false,
        }];
        while let Some(pair) = todo.pop() {
            let found = swap.found(pair.codes)?;
            swap.names(&pair, &found)?;
            swap.values(&pair, &found)?;
            swap.bits(&pair, &found)?;
            swap.calls(&pair, &found, &mut todo)?;
            // Before the first tick no bit is there to lose.
            if from.ran {
                swap.look_for_bits(pair.codes, false)?;
            }
        }
        swap.entries();
        if reading.is_as_a_match && from.ran {
            swap.look_at_each_is()?;
        }
        Ok(swap)
    }

    /// Whether these keys mean the same in both versions: the model tells the cases in them apart by
    /// the numbers of their modules.
    fn keeps_keys<'k>(
        &self,
        mut keys: impl Iterator<Item = &'k ElementKey>,
    ) -> Result<(), &'static str> {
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
    fn body(&mut self, side: usize, code: usize) -> Rc<Body<'v>> {
        if let Some(body) = self.bodies.get(&(side, code)) {
            return Rc::clone(body);
        }
        let version = &self.versions[side];
        let (head, roots) = match version.side.scoped.roles.get(code) {
            None => (self.roots[side].head, self.roots[side].body),
            Some(Role::ForEach { body, .. }) => (Some(code), &body[..]),
            Some(_) => (None, &[code][..]),
        };
        let walker = Walker {
            side: version.side,
            forms: &version.forms,
            cells: &version.cells,
            by_module: self.reading.by_module,
            is_as_a_match: self.reading.is_as_a_match,
            branches: &mut self.branches,
        };
        let body = Rc::new(walker.walk(head, roots));
        self.bodies.insert((side, code), Rc::clone(&body));
        body
    }

    /// What the swap finds again in these two bodies.
    fn found(&mut self, codes: [usize; 2]) -> Result<Rc<Found<'v>>, &'static str> {
        if let Some(found) = self.found.get(&codes) {
            return found.clone();
        }
        let bodies = [OLD, NEW].map(|side| self.body(side, codes[side]));
        let versions = self.versions.each_ref();
        let by_module = self.reading.by_module;
        let found = Found::new(&mut self.codes, versions, bodies, by_module).map(Rc::new);
        self.found.insert(codes, found.clone());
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

    /// The cells of the names in this pair.
    fn names(&mut self, pair: &Pair, found: &Found<'v>) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let cells = self.from;
        for (&(_, leaf), column) in cells.values.range((from, 0)..=(from, usize::MAX)) {
            // The leaf of a name is a node that no other part of the program is.
            let Some(&k) = self.named.get(&leaf) else {
                continue;
            };
            let [old, new] = &self.versions;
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
                Role::Prev { .. } => false,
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
            self.same_types([node, other], pair.varied)?;
            let at = self.moved((from, node), (to, other));
            let anew = match is_an_every {
                true => self.changed([(from, node), at], &column.active)?,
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
                self.slower.insert((from, node), at);
                if let Some(sums) = cells.sums.get(&(from, node)) {
                    self.to.sums.insert(at, sums.clone());
                }
            }
            if let Some(anew) = anew {
                self.moved((from, node), at);
                self.to.forced.insert(at, anew);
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

    /// The lanes in which the body of an `every-when` runs once although its condition may not hold: those
    /// in which it holds a value, where the swap changes the body, and those in which it has not run since
    /// an earlier swap that did, if the body is pure (EVERY-16 to EVERY-20).
    fn changed(&self, at: [Key; 2], active: &[bool]) -> Result<Option<Vec<bool>>, &'static str> {
        let changes = |methods: bool| {
            let nodes = at.map(|(_, node)| node);
            let [old, new] = [OLD, NEW].map(|k| self.versions[k].runs(nodes[k], methods));
            (old.0 != new.0, new.1)
        };
        let (changed, acts) = changes(false);
        if acts {
            return Ok(None);
        }
        // The model does not see the methods that the body calls.
        if changes(true).0 != changed {
            return Err(FAULT);
        }
        let waiting = self.from.forced.get(&at[OLD]);
        let waits = |lane: usize| waiting.is_some_and(|of| of.get(lane) == Some(&true));
        let anew = active.iter().enumerate();
        let anew: Vec<bool> = anew
            .map(|(lane, &on)| on && (changed || waits(lane)))
            .collect();
        Ok(anew.contains(&true).then_some(anew))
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
                    let there = found.bodies[NEW].places[there].node;
                    let at = self.moved((from, node), (to, there));
                    self.contexts.insert((from, node), at);
                    self.to.branches.insert(at, bits.clone());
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
            let side = self.versions[OLD].side;
            let holds = |counts: &dyn Fn(usize) -> bool| {
                counts(call) && cells.are_elements(callee) || cells.has(side, callee, counts)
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
            let at = self.moved((from, call), (to, other));
            let instance = self.to.instance(at);
            if let Some(elements) = cells.elements.get(&callee) {
                self.keeps_keys(elements.iter().flatten().map(|element| &element.key))?;
                if cells.are_untold(callee) && self.reads_elements(call, other) {
                    return Err(NO_KERNEL);
                }
                self.to.elements.insert(instance, elements.clone());
                let first = |scoped: &Scoped, node: usize| match &scoped.roles[node] {
                    Role::ForEach { body, .. } => body[0],
                    _ => unreachable!("a for-each"),
                };
                let context = (instance, first(there, other));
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
            });
        }
        Ok(())
    }

    /// Whether this form of the old version has state or an `(entered?)`.
    fn holds_state(&self, form: usize) -> bool {
        let old = &self.versions[OLD];
        holds_state(old.side.scoped, &old.stateful, form)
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
        let defined = |side: usize, of: &Written| sides[side].definitions(&of.named);
        Ok(old.text != new.text
            || old.function
            || old.variable && pair.varied
            || defined(OLD, old) != defined(NEW, new))
    }

    /// Looks for the bits that the model keeps where the rules know no state: in the `fn` and the keys of
    /// this body, or in all of it, and in the operators that they call or that are functions. Whether it
    /// has computed them, the engine does not know; one that finds no place makes a loss doubtful, and one
    /// that an `(entered?)` of the new version may ask for, all of it.
    fn look_for_bits(&mut self, codes: [usize; 2], all: bool) -> Result<(), &'static str> {
        let mut todo = vec![(codes, all)];
        while let Some((codes, all)) = todo.pop() {
            if self.doubtful || !self.looked.insert((codes, all)) {
                continue;
            }
            let found = self.found(codes)?;
            let here = self.versions[OLD].side.scoped;
            for (k, place) in found.bodies[OLD].inside() {
                let role = &here.roles[place.node];
                let is_a_value = matches!(role, Role::Bare { .. });
                if !(all || place.is_stateless || is_a_value || self.lifted.contains(&place.node)) {
                    continue;
                }
                if place.part == Part::Branch {
                    match found.form(k, Kind::Branch)? {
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
                match self.called(&found, place.node)? {
                    Some(codes) => todo.push((codes, true)),
                    None => self.doubtful |= self.holds_state(place.node),
                }
            }
        }
        Ok(())
    }

    /// The bodies that the `for-each`, the call or the bare name at this node of the old version computes, and what
    /// the swap finds for it.
    fn called(&self, found: &Found<'v>, node: usize) -> Result<Option<[usize; 2]>, &'static str> {
        let [here, new] = self.versions.each_ref().map(|of| of.side.scoped);
        let there = found.call(node)?.map(|of| (of, &new.roles[of]));
        Ok(match (&here.roles[node], there) {
            (Role::ForEach { .. }, Some((other, Role::ForEach { .. }))) => Some([node, other]),
            (
                Role::Call { defop: a, .. } | Role::Bare { defop: a, .. },
                Some((_, Role::Call { defop: b, .. } | Role::Bare { defop: b, .. })),
            ) => Some([here.defops[*a].node, new.defops[*b].node]),
            _ => None,
        })
    }

    /// Looks for the bits of the branches of each `is` of the old version, as those of a `match`: one that finds
    /// no place is a loss where state or an `(entered?)` stands in the `is` (SWAP-34), and one that finds a branch of
    /// a written `match` may be asked for there (ENTER-15), also in a later version where that has not computed it
    /// by then (ENTER-04). Whether the old version has computed an `is`, the engine does not know.
    fn look_at_each_is(&mut self) -> Result<(), &'static str> {
        let (mut todo, mut seen) = (vec![[ISLAND; 2]], HashSet::new());
        while let Some(codes) = todo.pop() {
            if !seen.insert(codes) {
                continue;
            }
            let found = self.found(codes)?;
            let here = &self.versions[OLD];
            let body = &found.bodies[OLD];
            for (k, place) in body.inside() {
                match here.side.scoped.roles[place.node] {
                    Role::Call { defop, .. } | Role::Bare { defop, .. } if !self.asking[defop] => {}
                    Role::Call { .. } | Role::Bare { .. } | Role::ForEach { .. } => {
                        todo.extend(self.called(&found, place.node)?);
                    }
                    _ => {}
                }
                if !here.side.is_branch_of_an_is(place.node) {
                    continue;
                }
                let around = place.around.map(|around| body.places[around].node);
                match found.form(k, Kind::Branch)? {
                    None => self.lost |= around.is_some_and(|is| self.holds_state(is)),
                    Some(there) => {
                        let new = self.versions[NEW].side;
                        let body = &found.bodies[NEW];
                        let branch = body.places[there];
                        let is_in_none = branch
                            .around
                            .is_some_and(|of| body.places[of].branches == 0);
                        let runs_in_each_tick = codes == [ISLAND; 2]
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
        for version in &self.versions {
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
}

impl Cells {
    /// Whether anything is in this instance, or in one that is called from there, that a swap can lose. A
    /// bit counts only where that holds of the form it belongs to (SWAP-34).
    fn has(&self, side: Side<'_>, instance: usize, counts: &dyn Fn(usize) -> bool) -> bool {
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
                || self.retained.range(range).next().is_some()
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
