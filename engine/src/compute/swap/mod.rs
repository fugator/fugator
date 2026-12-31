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
//! What a `Moved` names goes before all of that (SWAP-36): [`hints`] finds it in both versions, [`guide`] makes a pair of the
//! two expressions, and [`kept`] says which cells get the values of which.
//!
//! What finds no place is a loss (SWAP-12). The reasons to stop beside that:
//!
//! - [`HINTS`]: two `Moved` bring different values to one cell that one expression had in the same tick, in two elements or
//!   two calls (SWAP-72, #1281).
//! - [`HINT_OUT`](crate::part::HINT_OUT): one `Moved` leads out of an element, and a name in every element of the new version
//!   holds the same value (SWAP-51, #1244).
//! - [`SHAPES`]: the type of a cell changes, or it is not told how many places a pool gets ([`pools`], box
//!   `shapes`).
//! - [`GPU_STATE`]: it is not told on which side the pool of a cell lies in the new version, or to which element a value on
//!   the GPU belongs that is found by its content, or whether a raster loses something with its new size ([`sizes`], box
//!   `gpu-state`).
//! - Which forms are the same depends on whether a literal is of structure, which no rule says
//!   ([`alike`]).
//! - [`NO_KERNEL`]: a kernel computed a `for-each` in the body of another one, and has not told which
//!   elements it had.
//! - [`LARGE_TYPES`]: the type of a cell is deeper or larger than what the engine writes to compare it.
//! - [`FAULT`]: the model does not do what the rules say. To it the name of an operator is bound in its own body
//!   (SWAP-08), it takes over a cell whose type variable stands for another type now (SWAP-11), and it loses the function
//!   of a `Some` (EVERY-25; both #837). What only decides whether something may be lost is a reason to stop only without a
//!   word that confirms the swap ([`Firm::Disputed`]).

mod ahead;
mod alike;
mod body;
mod called;
mod code;
mod content;
mod fleeting;
mod forms;
mod guide;
mod handed;
mod hints;
mod kept;
mod pools;
mod readbacks;
mod reads;
mod sizes;
mod slower;
mod steps;
mod structure;
mod wander;

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::{Range, RangeInclusive};
use std::rc::Rc;
use std::sync::Arc;

use super::cells::{Automaton, Cells, ElementKey, Fading, Key, Standing, is_new};
use super::instances::TOP;
use super::kernel::NO_KERNEL;
use super::keyed::Alone;
use super::renew::OUTERMOST;
use crate::check::{Checked, LARGE_TYPES, Written};
use crate::column::Column;
use crate::island::Lapse;
use crate::module::{self, Modules};
use crate::part::{FAULT, HINTS};
use crate::read::{Tree, is_of_a_hold};
use crate::scope::{Declared, Role, Scoped, Spelling, Target, What};
use crate::stored::SHAPES;
pub(crate) use ahead::Ahead;
use ahead::{Bodies, Texts};
use body::{Body, Branches, Led, Names, Part, Walker};
pub(super) use code::Lasting;
use code::{Code, Codes};
use content::OTHER_LANES;
pub(crate) use fleeting::Firm;
use fleeting::{Flow, Light, Lying, Of};
use forms::{Found, Kind, Tables, Told, Version, VersionOf};
use guide::{Guides, Reads, WHOLE, What as Asked, Where};
use handed::Handed;
use hints::Start;
pub(crate) use hints::{Hints, said};
use kept::Kept;
use pools::{Cell, NO_CALL, Refit, Refitted, Ways};
use readbacks::Waiting;
use sizes::Resized;
use steps::{Both, Since};
use structure::Origins;
pub(crate) use wander::called;

/// The reason to stop at state on the GPU where the model leaves open what becomes of it.
pub(super) const GPU_STATE: &str = "gpu-state";

/// One version of a swap, whose text lives longer than it.
#[derive(Clone, Copy)]
pub(crate) struct SideOf<'v, 't> {
    pub(crate) tree: &'v Tree<'t>,
    pub(crate) modules: &'v Modules,
    pub(crate) scoped: &'v Scoped,
    pub(crate) checked: &'v Checked,
}

/// The same, with a text that lives no longer than it.
pub(crate) type Side<'v> = SideOf<'v, 'v>;

/// What the new version of an island begins with.
pub(crate) struct Carried {
    pub(crate) cells: Cells,
    /// Whether state finds no place in it (SWAP-12).
    pub(crate) lost: Firm,
    /// The model does not know whether something is lost: without a word that confirms the swap it stops
    /// ([`GPU_STATE`]).
    pub(crate) untold: Option<&'static str>,
}

/// Where an `every-when` goes.
struct Goes {
    to: Key,
    /// The lanes in which another one has gone there, where it goes by its content; none where it goes by its form.
    taken: Option<Vec<bool>>,
}

/// An island in both versions.
#[derive(Clone, Copy)]
pub(crate) struct Roots<'v> {
    /// The `defisland`, whose inputs its body sees; none for `main`.
    pub(crate) head: Option<usize>,
    pub(crate) body: &'v [usize],
    /// Its cells take no number that is not finite: it is without `:nan-guard false` (ISLAND-43).
    pub(crate) is_guarded: bool,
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
    /// The expression that this hint names.
    Named(usize),
    /// Of nothing: the new version has none for it.
    Nothing,
}

impl Whose {
    /// The bodies that these two compute, a call or a `for-each` of the old version and the one of the new version that takes
    /// over its instance. An element finds no body of an operator, nor the reverse.
    fn called([here, there]: [&Scoped; 2], [call, other]: [usize; 2]) -> Option<[Whose; 2]> {
        let codes = match (&here.roles[call], &there.roles[other]) {
            (Role::ForEach { .. }, Role::ForEach { .. }) => [call, other],
            (Role::Call { defop: a, .. }, Role::Call { defop: b, .. }) => {
                [here.defops[*a].node, there.defops[*b].node]
            }
            _ => return None,
        };
        Some(codes.map(Whose::Form))
    }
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
    /// It lies in an element of a pool on the GPU.
    there: [bool; 2],
    /// The part that is the whole body of the instance of the old version, and the one that these bodies are.
    parts: [usize; 2],
}

/// Something of an instance of the old version that hints lead to another place than the rest of it.
struct Away {
    lying: Lying,
    /// The calls around the rest in the new version, and whether the type variables of its operator stand for other types.
    varied: Option<(usize, bool)>,
    /// As in [`Pair`].
    parts: [usize; 2],
}

impl Pair {
    /// Instances in which only a cell of the one goes to one of the other, but no body to a body.
    fn of_a_cell(instances: [usize; 2], calls: [usize; 2], there: [bool; 2]) -> Pair {
        Pair {
            instances,
            codes: [Whose::Island; 2],
            calls,
            varied: false,
            context: OUTERMOST,
            there,
            parts: [WHOLE; 2],
        }
    }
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

struct Swap<'v, 'c> {
    codes: &'c mut Codes,
    /// The two versions as they are compared in the pair that is looked at.
    versions: Rc<[Version<'v>; 2]>,
    /// The operators of each in whose code a hint names something for some of their instances only.
    apart: Rc<[Vec<usize>; 2]>,
    /// The two versions as they are written.
    plain: Reads<'v>,
    guides: Guides<'v>,
    roots: [Roots<'v>; 2],
    /// All that the old version holds.
    whole: &'c Cells,
    /// What is left of that where the sequences do not go on with all of it.
    from: &'c Cells,
    to: Cells,
    ways: [Ways; 2],
    /// The old version of the island is one with `:replicate :exact`.
    exact: bool,
    lost: Firm,
    /// Whether a pool or a `readback` that finds its place loses something there (SWAP-29).
    cut: Firm,
    resized: Resized<'v>,
    /// Whether it is untold that something is lost.
    untold: bool,
    /// Where each part of the state goes.
    moves: Vec<[Key; 2]>,
    branches: &'c mut Branches,
    /// What is found again in two bodies without a hint, as far as that is known.
    known: &'c HashMap<Bodies, Arc<Found<'v>>>,
    /// Each in the context in which it is seen.
    bodies: HashMap<(usize, Whose, usize), Arc<Body<'v>>>,
    found: HashMap<([Whose; 2], usize), Arc<Found<'v>>>,
    /// Whether the types at these nodes are the same.
    types: HashMap<([usize; 2], bool), Result<bool, &'static str>>,
    /// The binding of the leaf of each name of the old version.
    named: HashMap<usize, usize>,
    /// Of each operator of the old version, whether a branch or a `for-each` stands in it.
    bits: Vec<bool>,
    /// Of each operator of the new version, whether an `(entered?)` does.
    entered: Vec<bool>,
    /// Where the bit of a branch goes, and the first expression of the body of a `for-each`, which
    /// stands for the context that an element is.
    contexts: HashMap<Key, Key>,
    /// The `if` of later cases of a `cond` in the new version that get a bit, each with the context around the `cond`.
    later: Vec<[Key; 2]>,
    /// The `every-when` of the old version that have seen an entry of their context.
    looking: BTreeSet<Key>,
    /// Where an `every-when` goes.
    slower: HashMap<Key, Vec<Goes>>,
    /// The lanes in which the cell of a name goes anywhere.
    went: HashMap<Key, Vec<bool>>,
    /// The sequence in which each step of the old version stands.
    sequences: HashMap<usize, usize>,
    /// The way that only looks where the sequences go on: what begins anew has state that no longer counts, but its
    /// type must stay all the same.
    looks: bool,
    undone: Undone,
    /// What of the state may flow into the logic (SWAP-59).
    flow: Flow,
    /// What found no place by itself and may be lost without a word.
    left: Vec<Light>,
    /// The `readback` that found a place.
    waiting: Vec<Waiting>,
    /// Where each instance of the old version is called; empty until something asks.
    around: HashMap<usize, Key>,
}

/// The bindings of each form.
fn bindings_of_forms(side: Side<'_>) -> HashMap<usize, Vec<usize>> {
    let mut out: HashMap<usize, Vec<usize>> = HashMap::new();
    for (k, binding) in side.scoped.bindings.iter().enumerate() {
        out.entry(binding.form()).or_default().push(k);
    }
    out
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

/// Whether it has a cell, or reads the context of its call; a `prev` over a hole has none (HOLE-04), nor does a `readback`:
/// what the latter holds, its start value, goes only to one at its place.
fn has_a_cell(role: &Role) -> bool {
    match role {
        Role::Prev {
            target: Target::Unsaid(_),
            ..
        } => false,
        Role::Prev { .. } | Role::EveryWhen { .. } | Role::Entered { .. } => true,
        role => role.cells() > 0,
    }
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

impl<'t> SideOf<'_, 't> {
    /// The name at this leaf, which a `let`, a parameter, a binder or a pattern binds.
    fn local(&self, node: usize) -> &'t str {
        module::written(self.tree.leaf(node).expect("the leaf of a name"))
    }

    /// What a swap calls the operator or the island whose definition this is.
    fn called(&self, definition: usize) -> Cow<'t, str> {
        let name = self.tree.children(definition)[1];
        self.modules
            .told(self.tree.leaf(name).expect("the leaf of a name"))
    }

    /// The steps in which a sequence can stand or before which it can, and what it asks: all but the forms through
    /// which it goes.
    fn steps(&self) -> HashSet<usize> {
        let all = self.scoped.sequences.all.iter().flat_map(|of| &of.steps);
        let steps = all.filter(|(_, what)| !matches!(what, What::Together | What::Through));
        steps.map(|&(step, _)| step).collect()
    }

    /// The words that mean what a `let`, a parameter, a binder or a pattern binds.
    fn locals(&self) -> HashSet<usize> {
        let bound = self.scoped.bindings.iter().map(|of| of.name);
        let used = self.scoped.uses.iter().map(|of| of.node);
        bound.chain(used).collect()
    }

    /// How this version writes a type.
    fn spelled(&self, of: &Written) -> Spelling {
        self.scoped
            .spelled(self.tree, self.modules, &of.text, &of.named)
    }

    /// The same for the type that stands at this node.
    pub(crate) fn spelled_at(&self, node: usize) -> Spelling {
        let words = (node..self.scoped.ends[node]).filter_map(|k| self.tree.leaf(k));
        let types = &self.scoped.types;
        let named = words.filter_map(|word| types.iter().position(|of| of.names.name == word));
        let named: Vec<usize> = named.collect();
        let text = self.tree.text(node);
        self.scoped.spelled(self.tree, self.modules, &text, &named)
    }
}

impl<'v, 't> VersionOf<'v, 't> {
    /// A version with its code, which is as it is written.
    fn new(side: SideOf<'v, 't>, code: Arc<Code>, tables: Arc<Tables>) -> Self {
        let names = Arc::clone(&tables.names);
        let told = Told {
            side,
            tables,
            handed: Handed::of(side),
            origins: Origins { side, names },
            sure: OnceCell::new(),
        };
        VersionOf {
            told: Rc::new(told),
            code,
            left: None,
            number: 0,
        }
    }

    /// What this body of it is walked with, where hints name these places in it.
    fn walker<'c>(
        &'c self,
        code: Whose,
        branches: &'c mut Branches,
        led: Led,
    ) -> Walker<'v, 't, 'c> {
        Walker {
            side: self.side,
            forms: &self.forms,
            cells: &self.cells,
            steps: matches!(code, Whose::Sequence(_)).then_some(&self.steps),
            branches,
            led,
        }
    }

    /// This body of it, which no hint names; `roots` are those of the island.
    fn body(&self, roots: Roots<'_>, code: Whose, walker: Walker<'_, 't, '_>) -> Body<'t> {
        let roles = &self.side.scoped.roles;
        match &code {
            Whose::Island => walker.walk(roots.head, roots.body, Part::Other),
            Whose::Form(node) => match &roles[*node] {
                Role::ForEach { body, .. } => walker.walk(Some(*node), body, Part::Other),
                _ => walker.walk(None, std::slice::from_ref(node), Part::Other),
            },
            // It is a context of its own (STEP-37).
            Whose::Step(node) => walker.walk(None, std::slice::from_ref(node), Part::Branch),
            Whose::Sequence(node) => match &roles[*node] {
                Role::Sequence(steps) => walker.walk(None, steps, Part::Other),
                _ => unreachable!("a sequence"),
            },
            Whose::Named(_) | Whose::Nothing => walker.walk(None, &[], Part::Other),
        }
    }
}

impl<'v> Version<'v> {
    /// The same with these words in its code instead of those that stand at these nodes; what follows a point there is
    /// told, too. That code has this number.
    fn told_as(&self, codes: &mut Codes, words: &HashMap<usize, String>, number: usize) -> Self {
        VersionOf {
            told: Rc::clone(&self.told),
            code: self.code_with(codes, words),
            left: None,
            number,
        }
    }

    fn code_with(&self, codes: &mut Codes, words: &HashMap<usize, String>) -> Arc<Code> {
        Arc::new(code_of(self.side, codes, &self.steps, words))
    }
}

/// The code of a version, with these words where some are told.
fn code_of<'v>(
    side: Side<'v>,
    codes: &mut Codes,
    steps: &HashSet<usize>,
    words: &HashMap<usize, String>,
) -> Code {
    let locals = side.locals();
    codes.of(side, steps, |node, word| {
        let word = match words.get(&node) {
            Some(told) => return told.clone().into(),
            None if locals.contains(&node) => module::without_a_mark(word),
            None => side.modules.told(word),
        };
        side.tree.word_as_code(node, word)
    })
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
        |old: &Written, new: &Written| sides[OLD].spelled(old) == sides[NEW].spelled(new);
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

/// Whether both versions define what this type of the new one names in the same way (SWAP-11).
pub(crate) fn define_the_same(sides: [Side<'_>; 2], of: &Declared) -> bool {
    let is = of.named();
    let types = sides.map(|side| &side.scoped.types);
    let name_of = |k: &usize| &types[NEW][*k].names.name;
    let was = is.iter().map(name_of);
    let was = was.map(|name| types[OLD].iter().position(|of| of.names.name == *name));
    let Some(was) = was.collect::<Option<Vec<usize>>>() else {
        return false;
    };
    let [old, new] = [(OLD, &was), (NEW, &is)].map(|(side, named)| {
        let Side { tree, modules, .. } = sides[side];
        sides[side].scoped.spelled(tree, modules, "", named)
    });
    old == new
}

/// What the new version of an island takes over of the state of the old one, which is one with
/// `:replicate :exact` or not, by these hints for the swap.
pub(crate) fn carried<'v, 't: 'v>(
    sides: [Side<'v>; 2],
    roots: [Roots<'v>; 2],
    from: &Cells,
    exact: bool,
    hints: &Rc<Hints>,
    ahead: &mut Ahead<'t>,
) -> Result<Carried, &'static str> {
    let texts = ahead.texts(sides);
    let between = Between {
        sides,
        roots,
        exact,
        hints,
    };
    let swap = Taken::over(between, from, texts)?;
    let mut cells = swap.to;
    let [was, is] = roots.map(|of| of.is_guarded);
    if !was || !from.partly.is_empty() {
        cells.go_on(sides[NEW].scoped, is && !was);
    }
    Ok(Carried {
        cells,
        lost: swap.lost,
        untold: swap.untold.then_some(GPU_STATE),
    })
}

/// Whether the types at these nodes, one of each version, are written alike: then only a definition that they name may
/// differ.
fn are_called_alike(sides: [Side<'_>; 2], nodes: [usize; 2]) -> bool {
    let text = |side: usize| Some(&sides[side].checked.held.get(&nodes[side])?.text);
    text(OLD) == text(NEW)
}

/// Whether nothing fixes a part of the type at one of these nodes.
pub(crate) fn is_one_open(sides: [Side<'_>; 2], nodes: [usize; 2]) -> bool {
    let mut held = [OLD, NEW]
        .iter()
        .filter_map(|&side| sides[side].checked.held.get(&nodes[side]));
    held.any(|of| of.is_open)
}

/// The keys of what this instance holds.
fn range_of(instance: usize) -> RangeInclusive<Key> {
    (instance, 0)..=(instance, usize::MAX)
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
    cells.ran() && holds(island) || cells.has(side, TOP, &cells.looking(), &holds)
}

/// An island in two versions, and how they are read.
#[derive(Clone, Copy)]
struct Between<'a, 'v> {
    sides: [Side<'v>; 2],
    roots: [Roots<'v>; 2],
    /// Whether it is one with `:replicate :exact`.
    exact: bool,
    hints: &'a Rc<Hints>,
}

/// What a swap has taken over.
struct Taken {
    to: Cells,
    lost: Firm,
    untold: bool,
}

impl Taken {
    /// Finds a place for all that `from` holds.
    fn over<'v, 't: 'v>(
        between: Between<'_, 'v>,
        from: &Cells,
        texts: &mut Texts<'t>,
    ) -> Result<Taken, &'static str> {
        let keys = between.hints.keys();
        let mut over = |from: &Cells, alone: Option<Alone>| {
            let over = Taken::over_all(between, from, &alone, texts);
            match over {
                Err(OTHER_LANES) => {
                    Taken::over_all(between, &from.with_common_lanes(), &alone, texts)
                }
                over => over,
            }
        };
        if keys.is_empty() {
            return over(from, None);
        }
        // Which elements a kernel had is not known.
        if from.elements.keys().any(|&of| from.are_untold(of)) {
            return Err(NO_KERNEL);
        }
        let keys: Arc<[Option<ElementKey>]> = keys.iter().map(ElementKey::named).collect();
        let nodes = between.sides.map(|side| side.scoped.roles.len());
        let from = from.with_these_alone(&keys, nodes[OLD]);
        let to = Alone::with(&keys, nodes[NEW]);
        let taken = over(&from, Some(to))?;
        Ok(Taken {
            to: taken.to.with_all_together(),
            ..taken
        })
    }

    /// The same where each element that a hint names is alone in its instance, as in that of the new version.
    fn over_all<'v, 't: 'v>(
        between: Between<'_, 'v>,
        from: &Cells,
        alone: &Option<Alone>,
        texts: &mut Texts<'t>,
    ) -> Result<Taken, &'static str> {
        let taken = |left: &Cells, is_a_loss: bool, texts: &mut Texts<'t>| {
            let of = Swap::of(between, [from, left], (false, alone), texts)?;
            Ok(Taken {
                to: of.to,
                lost: if is_a_loss { Firm::Yes } else { of.lost },
                untold: of.untold && !is_a_loss,
            })
        };
        if from.steps.is_empty() {
            return taken(from, false, texts);
        }
        let looked = Swap::of(between, [from; 2], (true, alone), texts)?;
        let Undone { sequences, held } = looked.undone;
        if sequences.is_empty() && held.is_empty() {
            return taken(from, false, texts);
        }
        // How a sequence stands and the rounds of a `repeat` lie on the CPU.
        let is_a_loss =
            !sequences.is_empty() || held.iter().any(|(at, _)| from.steps.contains_key(at));
        let mut left = from.clone();
        for ((instance, sequence), lanes) in sequences {
            let range = sequence..between.sides[OLD].scoped.ends[sequence];
            left.begin_anew(instance, range, &lanes);
        }
        for (at, lanes) in held {
            left.forget(at, &lanes);
        }
        taken(&left, is_a_loss, texts)
    }
}

impl<'v, 'c> Swap<'v, 'c> {
    /// Finds a place for all that the old version holds, and for what is left of that where sequences do not go on with
    /// all of it; where it only looks, for the steps of the sequences.
    fn of<'t: 'v>(
        between: Between<'_, 'v>,
        [whole, from]: [&'c Cells; 2],
        (looks, alone): (bool, &Option<Alone>),
        texts: &'c mut Texts<'t>,
    ) -> Result<Self, &'static str> {
        let Between {
            sides,
            roots,
            exact,
            hints,
        } = between;
        let versions = Rc::new(texts.versions(sides));
        let plain = Reads {
            versions: Rc::clone(&versions),
            apart: Rc::default(),
        };
        let bindings = sides[OLD].scoped.bindings.iter().enumerate();
        let mut swap = Swap {
            codes: &mut texts.codes,
            versions,
            apart: Rc::clone(&plain.apart),
            plain,
            guides: Guides::of(Rc::clone(hints), sides, roots.map(|of| of.head)),
            roots,
            whole,
            from,
            to: Cells::new(from.keeps),
            ways: Default::default(),
            exact,
            lost: Firm::No,
            cut: Firm::No,
            resized: Resized::default(),
            untold: false,
            moves: Vec::new(),
            branches: &mut texts.branches,
            known: &texts.found,
            bodies: HashMap::new(),
            found: HashMap::new(),
            types: HashMap::new(),
            named: bindings.map(|(k, of)| (of.name, k)).collect(),
            bits: reaching(sides[OLD].scoped, has_a_bit),
            entered: reaching(sides[NEW].scoped, |role| {
                matches!(role, Role::Entered { .. })
            }),
            contexts: HashMap::from([(OUTERMOST, OUTERMOST)]),
            later: Vec::new(),
            looking: from.looking(),
            slower: HashMap::new(),
            went: HashMap::new(),
            sequences: HashMap::new(),
            looks,
            undone: Undone::default(),
            flow: Flow::default(),
            left: Vec::new(),
            waiting: Vec::new(),
            around: HashMap::new(),
        };
        for sequence in &sides[OLD].scoped.sequences.all {
            let steps = sequence.steps.iter().map(|&(step, _)| step);
            swap.sequences
                .extend(steps.map(|step| (step, sequence.node)));
        }
        // ENTER-13: the top level is a context that stays.
        swap.to.ticks = from.ticks;
        swap.to.alone = alone.clone();
        if alone.is_some() {
            for (ways, side) in swap.ways.iter_mut().zip(sides) {
                ways.calls.nodes = side.scoped.roles.len();
            }
        }
        if !hints.are_none() {
            swap.follows_the_hints()?;
        }
        let mut todo = vec![Pair::of_a_cell([TOP; 2], [NO_CALL; 2], [false; 2])];
        // An element goes with those that the swap finds by themselves first.
        let mut away = Vec::new();
        loop {
            let pair = match (todo.pop(), away.pop()) {
                (Some(pair), later) => {
                    away.extend(later);
                    pair
                }
                (None, Some(of)) => swap.goes_away(&of)?,
                (None, None) => break,
            };
            if !hints.are_none() {
                swap.reads_as(pair.parts[1]);
                swap.leads_away(&pair, &mut away)?;
            }
            let found = swap.found(pair.codes, pair.parts[1]);
            swap.stood_still(&found)?;
            swap.names(&pair, &found)?;
            swap.values(&pair, &found)?;
            swap.bits(&pair, &found)?;
            swap.calls(&pair, &found, &mut todo)?;
            swap.steps(&pair, &found, &mut todo)?;
        }
        swap.reads_as(WHOLE);
        swap.brings_the_cells()?;
        if !std::ptr::eq(whole, from) {
            swap.loses_what_sequences_held()?;
        }
        swap.by_content()?;
        swap.brings_the_inputs()?;
        swap.readbacks()?;
        swap.entries()?;
        swap.side_by_side()?;
        swap.loses_bits_in_functions();
        swap.untold = swap.tells_the_sizes(swap.cut);
        Ok(swap)
    }

    /// Notes that what was at the first place is at the second one now, and gives that.
    fn moved(&mut self, from: Key, to: Key) -> Key {
        self.moves.push([from, to]);
        match self.from.computed.get(&from) {
            Some(computed) => _ = self.to.computed.insert(to, computed.clone()),
            None => _ = self.to.computed.remove(&to),
        }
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

    /// The same for what a cell without a name holds beside what its form gives.
    fn same_type_of_the_rest(
        &mut self,
        nodes: [usize; 2],
        varied: bool,
    ) -> Result<(), &'static str> {
        let sides = self.versions.each_ref().map(|of| of.side);
        let [old, new] = [OLD, NEW].map(|side| sides[side].scoped.roles[nodes[side]].holds_too());
        match (old, new) {
            (Some(old), Some(new)) => self.same_type([old, new], varied),
            _ => Ok(()),
        }
    }

    /// The body of this code, as it is seen in this context.
    fn body(&mut self, side: usize, code: Whose, context: usize) -> Arc<Body<'v>> {
        if let Some(body) = self.bodies.get(&(side, code, context)) {
            return Arc::clone(body);
        }
        let led = match context {
            guide::NONE => Led::default(),
            _ => self.led(side, code, context),
        };
        let versions = Rc::clone(&self.versions);
        let walker = versions[side].walker(code, self.branches, led);
        let body = match code {
            Whose::Named(of) => {
                let named = &self.guides.hints.moves[of].named;
                let node = named[side].node.expect("it names an expression");
                let roots = std::slice::from_ref(&node);
                match (named[OLD].binding, named[NEW].binding) {
                    (Some(_), Some(binding)) => {
                        let new = versions[NEW].side;
                        let name = new.scoped.bindings[binding].name;
                        walker.walk_a_value(node, new.local(name))
                    }
                    _ if named[NEW].is_a_branch => walker.walk(None, roots, Part::Branch),
                    _ => walker.walk(None, roots, Part::Other),
                }
            }
            _ => versions[side].body(self.roots[side], code, walker),
        };
        let body = Arc::new(body);
        self.bodies.insert((side, code, context), Arc::clone(&body));
        body
    }

    /// Stops where a loop over a pool on the GPU goes on that did not run, because a hole stood in it (GPU-20): its cells
    /// keep what they held (FAIL-07), but the model computes them on beside the hole.
    fn stood_still(&self, found: &Found<'v>) -> Result<(), &'static str> {
        let [old, new] = self.versions.each_ref().map(|of| of.side);
        let unfinished = &old.checked.typed.unfinished;
        if unfinished.kernels.is_empty() {
            return Ok(());
        }
        let stateful = reaching(old.scoped, has_a_cell);
        let mut loops = (unfinished.kernels.keys().chain(unfinished.reads.keys())).filter(|&&k| {
            matches!(old.scoped.roles[k], Role::ForEach { .. })
                && holds_state(old.scoped, &stateful, k)
        });
        let goes_on = |&k: &usize| {
            let other = found.call(k).ok().flatten();
            other.is_some_and(|other| !new.checked.typed.unfinished.kernels.contains_key(&other))
        };
        match loops.any(goes_on) {
            true => Err(FAULT),
            false => Ok(()),
        }
    }

    /// What the swap finds again in these two bodies, which lie in this part.
    fn found(&mut self, codes: [Whose; 2], part: usize) -> Arc<Found<'v>> {
        let context = self.guides.parts[part].context;
        let known = self.known.get(&Bodies::of(codes, self.roots));
        let known = known.filter(|_| self.guides.are_none());
        if let Some(found) = known.or_else(|| self.found.get(&(codes, context))) {
            return Arc::clone(found);
        }
        let bodies = [OLD, NEW].map(|side| self.body(side, codes[side], context));
        let versions = self.read_in(part).versions;
        let is_between = matches!(codes[OLD], Whose::Sequence(_));
        let given = self.given(codes);
        let versions = versions.each_ref();
        let found = Found::new(self.codes, versions, bodies, given, is_between);
        let found = Arc::new(found);
        self.found.insert((codes, context), Arc::clone(&found));
        found
    }

    /// From here on the two versions are compared as in this part.
    fn reads_as(&mut self, part: usize) {
        let Reads { versions, apart } = self.read_in(part);
        (self.versions, self.apart) = (versions, apart);
    }

    /// What a cell of the new version takes over of a column of the old one: the pools in it get as many
    /// places as the new version writes for them (SWAP-28), but for these lanes, in which it is computed
    /// anew. The way to the pools begins at these nodes.
    fn refitted(
        &mut self,
        pair: &Pair,
        of: Of,
        nodes: [usize; 2],
        cell: Cell,
        column: &Column,
        anew: Option<&[bool]>,
    ) -> Result<Column, &'static str> {
        if self.looks {
            return Ok(column.clone());
        }
        let held = column;
        let mut lanes = active(column);
        lanes.retain(|&lane| anew.is_none_or(|anew| !anew[lane]));
        let seen = self.as_in_the_island();
        let mut refit = Refit {
            codes: self.codes,
            versions: seen.each_ref(),
            by_the_rules: (!self.guides.are_none()).then_some(self.versions.each_ref()),
            ways: &mut self.ways,
            exact: self.exact,
        };
        // That of a `readback` comes from what it looks back at (GPU-71).
        let begins = [OLD, NEW].map(|side| {
            let Side { tree, scoped, .. } = self.versions[side].side;
            let node = match scoped.roles[nodes[side]] {
                Role::Prev { delay: Some(_), .. } => tree.children(nodes[side])[1],
                _ => nodes[side],
            };
            (node, pair.calls[side])
        });
        let Refitted { column, lost } = refit.refitted(begins, cell, column, &lanes)?;
        if lost {
            let firm = self.is_a_loss(pair.lying(), of, Some(held))?;
            self.cut = self.cut.max(firm);
        }
        Ok(column)
    }

    /// The cells of the names in this pair; those that a sequence holds lie between its steps.
    fn names(&mut self, pair: &Pair, found: &Found<'v>) -> Result<(), &'static str> {
        let from = pair.instances[OLD];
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
            let versions = Rc::clone(&self.versions);
            let old = &versions[OLD];
            if !column.active.contains(&true) || !old.cells.contains(&k) {
                continue;
            }
            let form = old.side.scoped.bindings[k].form();
            let key = (from, leaf);
            if self.is_led(key) || !self.lies_in(pair.parts, form, Asked::Name(k))? {
                continue;
            }
            let place = found.bodies[OLD].place_of(form).ok_or(FAULT)?;
            let goes_on = match self.binder_of(found, place, k)? {
                Some(other) if self.is_free(pair, key, Kept::Name(other))? => {
                    self.takes_a_name(pair, [k, other], cells)?
                }
                _ => false,
            };
            if !goes_on {
                self.loses(pair.lying(), Of::Name(k), Some(column))?;
            }
        }
        Ok(())
    }

    /// The binding of the new version to which the cell of this one of the old version goes by itself, which the form at
    /// this place binds.
    fn binder_of(
        &self,
        found: &Found<'v>,
        place: usize,
        binding: usize,
    ) -> Result<Option<usize>, &'static str> {
        let [old, new] = &*self.versions;
        let name = (old.side).local(old.side.scoped.bindings[binding].name);
        let there = found.binder(self.versions.each_ref(), place, name, Names::Kept)?;
        Ok(there.map(|there| {
            let form = found.bodies[NEW].places[there].node;
            let there = match is_of_a_hold(name) {
                // Its name says how many others stand around it.
                true => new.forms.get(&form).and_then(|of| of.first().copied()),
                false => new.binding(form, name),
            };
            there.expect("it binds the name")
        }))
    }

    /// The cell of this name of the old version, as it stands in these cells, goes to that one of the new version; not
    /// where it begins anew there.
    fn takes_a_name(
        &mut self,
        pair: &Pair,
        [name, other]: [usize; 2],
        cells: &Cells,
    ) -> Result<bool, &'static str> {
        let [from, to] = pair.instances;
        let [old, new] = &*self.versions;
        let first = [old.reads(name), new.reads(other)];
        let bindings = [
            &old.side.scoped.bindings[name],
            &new.side.scoped.bindings[other],
        ];
        let nodes = bindings.map(|of| of.name);
        let [leaf, at] = nodes;
        let column = &cells.values[&(from, leaf)];
        if !self.goes_on(pair, Of::Name(name), nodes, first[NEW], Some(column))? {
            return Ok(false);
        }
        let places = [(from, leaf), (to, at)];
        self.notes_sizes(pair, [Of::Name(name), Of::Name(other)], places, column)?;
        let column = self.refitted(
            pair,
            Of::Name(name),
            first,
            Cell::Named(other),
            column,
            None,
        )?;
        let at = self.moved((from, leaf), (to, at));
        let went = self.went.entry((from, leaf)).or_default();
        went.resize(went.len().max(column.active.len()), false);
        for lane in active(&column) {
            went[lane] = true;
        }
        self.to.values.insert(at, column.into());
        Ok(true)
    }

    /// Where the state of a form without a name goes.
    fn form(&self, found: &Found<'v>, node: usize) -> Result<Option<usize>, &'static str> {
        let place = found.bodies[OLD].place_of(node).ok_or(FAULT)?;
        let there = found.state(self.versions.each_ref(), place)?;
        Ok(there.map(|there| found.bodies[NEW].places[there].node))
    }

    /// The cells without a name in this pair.
    fn values(&mut self, pair: &Pair, found: &Found<'v>) -> Result<(), &'static str> {
        let from = pair.instances[OLD];
        for (node, column) in self.forms_with_state(from) {
            let key = (from, node);
            if self.is_led(key) || !self.lies_in(pair.parts, node, Asked::Form)? {
                continue;
            }
            let goes_on = match self.form(found, node)? {
                Some(other) if self.is_free(pair, key, Kept::Prev(other))? => {
                    self.takes_a_form(pair, [node, other], self.from, None)?
                }
                _ => false,
            };
            if !goes_on {
                self.loses(pair.lying(), Of::Form(node), column)?;
            }
        }
        for (every, since) in self.waiting(from) {
            if !self.lies_in(pair.parts, every.1, Asked::Form)? {
                continue;
            }
            match self.form(found, every.1)? {
                Some(other) => {
                    let at = (pair.instances[NEW], other);
                    self.to.sums.insert(at, since.to_vec());
                    let goes = Goes {
                        to: at,
                        taken: None,
                    };
                    self.slower.entry(every).or_default().push(goes);
                }
                None => self.loses_a_wait(pair.lying(), every.1)?,
            }
        }
        if self.looks {
            return Ok(());
        }
        for &(_, node) in self
            .from
            .readbacks
            .range(range_of(from))
            .map(|(key, _)| key)
        {
            if !self.lies_in(pair.parts, node, Asked::Form)? {
                continue;
            }
            match self.form(found, node)? {
                Some(other) => self.waits(pair, pair.lying(), [node, other], Vec::new())?,
                None => self.loses(pair.lying(), Of::Readback(node), None)?,
            }
        }
        Ok(())
    }

    /// Each `every-when` of this instance of the old version whose condition or body has lacked a value ever since: it knows
    /// how long that has been so (EVERY-07).
    fn waiting(&self, instance: usize) -> Vec<(Key, &'c [Option<Lapse>])> {
        let cells = self.from;
        let sums = cells.sums.range(range_of(instance)).filter(|(every, of)| {
            let value = cells.values.get(every);
            of.iter().any(Option::is_some)
                && value.is_none_or(|of| !of.active.contains(&true))
                && !self.looking.contains(every)
        });
        sums.map(|(&every, of)| (every, &of[..])).collect()
    }

    /// The forms without a name that have state in this instance of the old version, each with its value: not the
    /// `readback`, nor the sequences.
    fn forms_with_state(&self, instance: usize) -> Vec<(usize, Option<&'c Column>)> {
        let cells = self.from;
        let range = range_of(instance);
        let mut out = Vec::new();
        for (&(_, node), column) in cells.values.range(range.clone()) {
            if column.active.contains(&true) && !self.named.contains_key(&node) {
                out.push((node, Some(&**column)));
            }
        }
        // One whose value a `reset-when` took still knows what it has seen of its context (ENTER-08, ENTER-13).
        let looking = self.looking.range(range.clone()).filter(|&every| {
            let value = cells.values.get(every);
            value.is_none_or(|of| !of.active.contains(&true))
        });
        let counts = cells.counts.range(range.clone());
        let counts = counts.filter(|(_, of)| of.iter().any(|&count| count > 0));
        let retained = cells.retained.range(range.clone());
        let automata = cells.automata.range(range.clone());
        let automata = automata.filter(|(_, of)| of.has_begun());
        let fades = cells.fades.range(range);
        let fades = fades.filter(|(_, of)| of.iter().any(Fading::is_any));
        let keys = (looking.chain(counts.map(|(key, _)| key)))
            .chain(retained.map(|(key, _)| key))
            .chain(automata.map(|(key, _)| key))
            .chain(fades.map(|(key, _)| key));
        out.extend(keys.map(|&(_, node)| (node, None)));
        out
    }

    /// The state of this form of the old version, as it stands in these cells, goes to that one of the new version, by its
    /// content where the lanes are named in which that is taken; not where it begins anew there.
    fn takes_a_form(
        &mut self,
        pair: &Pair,
        [node, other]: [usize; 2],
        cells: &Cells,
        taken: Option<&[bool]>,
    ) -> Result<bool, &'static str> {
        let [from, to] = pair.instances;
        let [here, there] = self.versions.each_ref().map(|of| of.side.scoped);
        let (key, at) = ((from, node), (to, other));
        let (of, nodes) = (Of::Form(node), [node, other]);
        let column = cells.values.get(&key);
        let column = column.filter(|column| column.active.contains(&true));
        // Of a film or a sound the time since the last event (FILE-17), and nothing of what it shows; and a place on a
        // `Timeline`, whatever that is now (LINE-21, LINE-26).
        if let (Role::Look { .. } | Role::Reads(_), Some(column)) = (&here.roles[node], column) {
            let at = self.moved(key, at);
            self.to.values.insert(at, Arc::clone(column));
            return Ok(true);
        }
        if let Role::Fade { value: old, .. } = here.roles[node] {
            let Role::Fade {
                value: new, time, ..
            } = there.roles[other]
            else {
                unreachable!("an xfade")
            };
            // Without a `:time` it holds nothing.
            if time.is_none() || !self.goes_on(pair, of, [old, new], other, None)? {
                return Ok(false);
            }
            let mut entries = cells.fades[&key].clone();
            for entry in &mut entries {
                entry.value = self.refitted(pair, of, nodes, Cell::Unread, &entry.value, None)?;
            }
            let at = self.moved(key, at);
            self.to.fades.insert(at, entries);
            return Ok(true);
        }
        let column = column.map(|cell| &**cell);
        if !self.goes_on(pair, of, nodes, other, column)? {
            return Ok(false);
        }
        let is_a_readback = matches!(here.roles[node], Role::Prev { delay: Some(_), .. });
        if is_a_readback && self.reads_elsewhere(pair, nodes)? {
            if column.is_some() {
                self.cut = self.cut.max(self.is_a_loss(pair.lying(), of, column)?);
            }
            return Ok(true);
        }
        if let Some(column) = column {
            self.notes_sizes(pair, nodes.map(Of::Form), [key, at], column)?;
            let is_an_every = matches!(here.roles[node], Role::EveryWhen { .. });
            let anew = match is_an_every {
                true => self.changed(pair, [key, at], &column.active)?,
                false => None,
            };
            let cell = match there.roles[other] {
                Role::Prev {
                    start: Some(start), ..
                } => Cell::Start(start),
                Role::Stateful { .. } => Cell::Within,
                _ => Cell::Unread,
            };
            let column = self.refitted(pair, of, nodes, cell, column, anew.as_deref())?;
            let at = self.moved(key, at);
            self.to.values.insert(at, column.into());
            if let Some(anew) = anew {
                self.moved(key, at);
                self.to.forced.insert(at, anew);
            }
        }
        if let Some(sums) = cells.sums.get(&key) {
            self.to.sums.insert(at, sums.clone());
        }
        if let Some(counts) = cells.counts.get(&key) {
            let at = self.moved(key, at);
            self.to.counts.insert(at, counts.clone());
        }
        if let Some(held) = cells.retained.get(&key) {
            self.notes_sizes(pair, nodes.map(Of::Form), [key, at], &held.values)?;
            let mut held = held.clone();
            held.values = self.refitted(pair, of, nodes, Cell::Unread, &held.values, None)?;
            let at = self.moved(key, at);
            self.to.retained.insert(at, held);
        }
        if let Some(held) = cells.automata.get(&key) {
            let held = self.takes_a_states(pair, [key, at], held)?;
            let at = self.moved(key, at);
            self.to.automata.insert(at, held);
        }
        if self.looking.contains(&key) || matches!(here.roles[node], Role::EveryWhen { .. }) {
            let goes = self.slower.entry(key).or_default();
            goes.push(Goes {
                to: at,
                taken: taken.map(<[bool]>::to_vec),
            });
        }
        Ok(true)
    }

    /// What a `states` of the new version takes over (STATES-04, STATES-13). A raster in a state stays as it is, whatever
    /// size the start has now: SWAP-64 speaks of what a `prev` reads.
    fn takes_a_states(
        &mut self,
        pair: &Pair,
        at: [Key; 2],
        held: &Automaton,
    ) -> Result<Automaton, &'static str> {
        let nodes = at.map(|(_, node)| node);
        let (of, both) = (Of::Form(nodes[OLD]), nodes.map(Of::Form));
        let mut held = held.clone();
        self.notes_sizes(pair, both, at, &held.state)?;
        held.state = self.refitted(pair, of, nodes, Cell::Unread, &held.state, None)?;
        for (lane, past) in held.past.iter_mut().enumerate() {
            for (state, _) in past {
                let past = Column::new(state.clone(), [true]);
                self.notes_sizes_of(pair, both, at, &past, Some(lane))?;
                *state = self
                    .refitted(pair, of, nodes, Cell::Unread, &past, None)?
                    .data;
            }
        }
        if held.waiting.iter().any(|events| !events.is_empty()) {
            let events = [OLD, NEW].map(|side| {
                let role = &self.versions[side].side.scoped.roles[nodes[side]];
                match role {
                    Role::States { events, .. } => *events,
                    _ => unreachable!("a states"),
                }
            });
            match events {
                [Some(old), Some(new)] => self.same_type([old, new], pair.varied)?,
                _ => {
                    self.lost = Firm::Yes;
                    held.waiting.iter_mut().for_each(Vec::clear);
                }
            }
        }
        Ok(held)
    }

    /// The lanes in which the body of an `every-when` runs once although its condition may not hold: those
    /// in which it holds a value, where the swap changes the body, and those in which it has not run since
    /// an earlier swap that did, if the body is pure (EVERY-16 to EVERY-20).
    fn changed(
        &mut self,
        pair: &Pair,
        at: [Key; 2],
        active: &[bool],
    ) -> Result<Option<Vec<bool>>, &'static str> {
        let nodes = at.map(|(_, node)| node);
        if self.looks || self.versions[NEW].acts(nodes[NEW]) {
            return Ok(None);
        }
        let levels = self.levels(pair.parts[1]);
        let around =
            [OLD, NEW].map(|side| self.ways[side].calls.seen_from_outside(pair.calls[side]));
        let longest = self.guides.hints.longest();
        let (mut known, mut codes) = (HashMap::new(), HashMap::new());
        let mut apart = |side: usize, part: usize, code: usize, calls: &[usize]| {
            let of = known.entry((side, part, calls.to_vec()));
            let of = of.or_insert_with(|| {
                let Start::Defop(defop) = self.versions[side].side.home(code) else {
                    unreachable!("only the text of an operator is apart")
                };
                self.code_of_a_run(side, part, (defop, calls), &mut codes)
            });
            of.whole[code]
        };
        let mut apart = called::Apart {
            text: &mut apart,
            longest,
        };
        let are_same = called::are_the_same(&levels, nodes, &around, &mut apart)?;
        let changed = !are_same.ok_or(FAULT)?;
        let waiting = self.from.forced.get(&at[OLD]);
        let waits = |lane: usize| waiting.is_some_and(|of| of.get(lane) == Some(&true));
        let anew = active.iter().enumerate();
        let anew: Vec<bool> = anew
            .map(|(lane, &on)| on && (changed || waits(lane)))
            .collect();
        if !anew.contains(&true) {
            return Ok(None);
        }
        Ok(Some(anew))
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
            if !bits.iter().any(|bit| bit.known) || !self.lies_in(pair.parts, node, Asked::Bit)? {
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
                    let form = self.versions[OLD].side.tree.parent(node);
                    let form = form.expect("a branch stands in its form");
                    self.loses_a_bit(pair.lying(), node, form)?;
                }
            }
        }
        Ok(())
    }

    /// The context in the new version around this place of it, or the one that it is itself. A later case of a `cond`
    /// is none (COND-03), and no group of a `states` (STATES-18).
    fn context(&self, pair: &Pair, found: &Found<'v>, place: usize) -> Key {
        let places = &found.bodies[NEW].places;
        let Side { tree, scoped, .. } = self.versions[NEW].side;
        let is_a_group = |node: usize| matches!(scoped.roles[node], Role::Group { .. });
        let mut around = Some(place);
        while let Some(place) = around.map(|k| places[k]) {
            if place.part == Part::Branch && !tree.goes_on(place.node) && !is_a_group(place.node) {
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
            if self.step_of(pair) != Some(call) && here.sequences.what(call).is_some() {
                continue;
            }
            let side = self.versions[OLD].side;
            let is_anything =
                cells.are_elements(callee) || cells.has(side, callee, &self.looking, &|_| true);
            // A method has no state.
            if !is_anything
                || self.is_of_a_method(call)
                || !self.lies_in(pair.parts, call, Asked::Inside)?
            {
                continue;
            }
            let Some(other) = found.call(call)? else {
                self.loses_an_instance(pair, [call, callee], todo)?;
                continue;
            };
            let Some(codes) = Whose::called([here, there], [call, other]) else {
                self.loses_an_instance(pair, [call, callee], todo)?;
                continue;
            };
            let lies_there = [(OLD, call), (NEW, other)].map(|(side, node)| {
                let loops = &self.versions[side].side.checked.lies_there.loops;
                pair.there[side] || loops.contains(&node)
            });
            // SWAP-65: nothing takes over what lies on the GPU, where its pool is on the CPU now.
            if lies_there == [true, false] {
                self.loses_an_instance(pair, [call, callee], todo)?;
                continue;
            }
            let at = self.moved((from, call), (to, other));
            let alone = cells.is_alone(callee);
            let k = alone.map(|(k, _)| k);
            let instance = match k {
                Some(k) => self.to.instance_alone(at, k),
                None => self.to.instance(at),
            };
            let place = found.bodies[NEW].place_of(other).ok_or(FAULT)?;
            let mut context = self.context(pair, found, place);
            let are_elements = match alone {
                Some((_, there)) => {
                    let came = cells.came.get(&callee);
                    for lane in (0..there.len()).filter(|&lane| there[lane]) {
                        let came = came.is_some_and(|came| came.get(lane) == Some(&true));
                        self.to.is_there_alone(instance, lane, came);
                    }
                    true
                }
                None => self.takes_the_elements([callee, instance], [call, other])?,
            };
            if are_elements {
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
                calls: [OLD, NEW].map(|side| {
                    let ways = &mut self.ways[side].calls;
                    let (calls, node) = (pair.calls[side], of_the_calls[side]);
                    match k {
                        Some(k) => ways.within_an_element(calls, node, k),
                        None if is_call => ways.within(calls, node),
                        None => calls,
                    }
                }),
                varied: match is_call {
                    true => self.varies(pair, of_the_calls)?,
                    false => pair.varied,
                },
                context,
                there: lies_there,
                parts: match self.guides.are_none() {
                    true => [WHOLE; 2],
                    false => [self.below(pair.parts[0], (call, k))?; 2],
                },
            });
        }
        Ok(())
    }

    /// The step of a sequence that this instance of the old version is.
    fn step_of(&self, pair: &Pair) -> Option<usize> {
        let whole = match self.guides.are_none() {
            true => pair.codes[OLD],
            false => self.guides.parts[pair.parts[0]].codes[OLD],
        };
        match whole {
            Whose::Step(step) => Some(step),
            _ => None,
        }
    }

    /// The instance that this call, `for-each` or step leads to finds no place, but for what hints name in it.
    fn loses_an_instance(
        &mut self,
        pair: &Pair,
        [call, callee]: [usize; 2],
        todo: &mut Vec<Pair>,
    ) -> Result<(), &'static str> {
        if self.guides.are_none() {
            return self.loses_a_call(pair.lying(), call, callee);
        }
        let below = match self.leads_into(call, pair.instances[OLD]) {
            content::Into::Step => self.step_below(pair.parts[0], call)?,
            _ => {
                let k = self.from.is_alone(callee).map(|(k, _)| k);
                self.below(pair.parts[0], (call, k))?
            }
        };
        if self.guides.parts[below].guides.is_empty() {
            return self.loses_a_call(pair.lying(), call, callee);
        }
        if self.guides.parts[below].codes[NEW] != Whose::Nothing {
            // The swap finds a body for it and still takes over nothing.
            return Err(HINTS);
        }
        let lying = self.loses_the_elements(pair.lying(), call, callee)?;
        todo.push(self.lost_in([below; 2], lying));
        Ok(())
    }

    /// The pair of a body of the old version and nothing.
    fn lost_in(&self, parts: [usize; 2], lying: Lying) -> Pair {
        Pair {
            codes: [self.guides.parts[parts[1]].codes[OLD], Whose::Nothing],
            parts,
            ..Pair::of_a_cell(
                [lying.instance, usize::MAX],
                [lying.calls, NO_CALL],
                [lying.there, false],
            )
        }
    }

    /// Notes each part to which hints lead something that this instance of the old version holds, once it is looked at.
    fn leads_away(&mut self, pair: &Pair, away: &mut Vec<Away>) -> Result<(), &'static str> {
        let [body, part] = pair.parts;
        if body != part {
            return Ok(());
        }
        let cells = self.from;
        let versions = Rc::clone(&self.versions);
        let old = &versions[OLD];
        let (from, step) = (pair.instances[OLD], self.step_of(pair));
        let mut asked = Vec::new();
        for (&(_, leaf), column) in cells.values.range(range_of(from)) {
            let k = self.named.get(&leaf).filter(|k| old.cells.contains(k));
            let Some(&k) = k.filter(|_| column.active.contains(&true)) else {
                continue;
            };
            if self.is_led((from, leaf)) {
                continue;
            }
            let form = old.side.scoped.bindings[k].form();
            if old.held.contains(&leaf) {
                // It goes with its sequence.
                let there = self.leads(body, form, Asked::Name(k))?.0;
                let sequence = self.sequence_around(leaf);
                if there != self.leads(body, sequence, Asked::Form)?.0 {
                    return Err(HINTS);
                }
                continue;
            }
            asked.push((form, Asked::Name(k)));
        }
        let forms = self.forms_with_state(from).into_iter();
        let forms = forms.filter(|&(node, _)| !self.is_led((from, node)));
        asked.extend(forms.map(|(node, _)| (node, Asked::Form)));
        let waiting = self.waiting(from).into_iter();
        asked.extend(waiting.map(|((_, every), _)| (every, Asked::Form)));
        let readbacks = cells.readbacks.range(range_of(from));
        asked.extend(readbacks.map(|(&(_, node), _)| (node, Asked::Form)));
        let bits = cells.branches.range(range_of(from));
        let bits = bits.filter(|(_, bits)| bits.iter().any(|bit| bit.known));
        asked.extend(bits.map(|(&(_, node), _)| (node, Asked::Bit)));
        let steps = cells.steps.range(range_of(from));
        asked.extend(steps.map(|(&(_, step), _)| (self.sequences[&step], Asked::Form)));
        asked.extend(cells.calls(from).map(|(call, _)| {
            match step != Some(call) && old.side.scoped.sequences.what(call).is_some() {
                true => (self.sequences[&call], Asked::Form),
                false => (call, Asked::Inside),
            }
        }));
        let mut parts = Vec::new();
        for (node, what) in asked {
            if let Where::Part(there) = self.leads(body, node, what)?.0
                && there != body
                && !parts.contains(&there)
            {
                parts.push(there);
            }
        }
        let is_there = pair.codes[NEW] != Whose::Nothing;
        away.extend(parts.into_iter().map(|there| Away {
            lying: pair.lying(),
            varied: is_there.then_some((pair.calls[NEW], pair.varied)),
            parts: [body, there],
        }));
        Ok(())
    }

    /// The pair of the two expressions that a hint names, for what an instance of the old version holds in its one.
    fn goes_away(&mut self, of: &Away) -> Result<Pair, &'static str> {
        let part = Rc::clone(&self.guides.parts[of.parts[1]]);
        let Whose::Named(k) = part.codes[NEW] else {
            unreachable!("a hint leads there")
        };
        let node = self.guides.hints.moves[k].named[NEW].node;
        let node = node.expect("it names an expression");
        let Lying {
            instance: from,
            there: lies_there,
            ..
        } = of.lying;
        let (loops, lanes) = (self.loops_from_outside(from), self.lanes_of(from));
        let at = (part.calls[NEW], node);
        let found = self.instance_of((&loops, &lanes), lies_there, at)?;
        let Some((instance, is_there)) = found else {
            return Ok(self.lost_in(of.parts, of.lying));
        };
        Ok(Pair {
            instances: [from, instance],
            codes: part.codes,
            calls: part.calls,
            varied: match of.varied {
                Some((calls, varied)) if calls == part.calls[NEW] => varied,
                _ => self.are_varied(part.calls),
            },
            context: self.context_around((instance, node)),
            there: [lies_there, is_there],
            parts: of.parts,
        })
    }

    /// The context in which this node stands in an instance of the new version, or which it is.
    fn context_around(&self, (mut instance, mut node): Key) -> Key {
        let side = self.versions[NEW].side;
        let Side { tree, scoped, .. } = side;
        let around = self.to.around();
        loop {
            loop {
                let is_a_group = matches!(scoped.roles[node], Role::Group { .. });
                let is_a_branch = side.is_a_branch(node) && !tree.goes_on(node) && !is_a_group;
                if is_a_branch || scoped.sequences.is_computed(node) {
                    return (instance, node);
                }
                let Some(form) = tree.parent(node) else {
                    break;
                };
                match &scoped.roles[form] {
                    Role::ForEach { body, .. } if body.contains(&node) => {
                        return (instance, body[0]);
                    }
                    _ => node = form,
                }
            }
            match around.get(&instance) {
                Some(&way) => (instance, node) = way,
                None => return OUTERMOST,
            }
        }
    }

    /// The elements that this instance has, if it is one of a `for-each`, are now those of the other one.
    fn takes_the_elements(
        &mut self,
        instances: [usize; 2],
        loops: [usize; 2],
    ) -> Result<bool, &'static str> {
        let cells = self.from;
        let Some(elements) = cells.elements.get(&instances[OLD]) else {
            return Ok(false);
        };
        let is_untold = !self.looks && cells.are_untold(instances[OLD]);
        if is_untold && self.reads_elements(loops[OLD], loops[NEW]) {
            return Err(NO_KERNEL);
        }
        let came = cells.came.get(&instances[OLD]);
        if self.to.has_any(instances[NEW]) {
            // Something in one of the elements came there before by a hint.
            if !self.to.come_to(instances[NEW], elements) {
                return Err(OTHER_LANES);
            }
            let there = self.to.came.entry(instances[NEW]).or_default();
            for (lane, element) in elements.iter().enumerate() {
                if element.is_some() {
                    there[lane] = came.is_some_and(|came| came.get(lane) == Some(&true));
                }
            }
            return Ok(true);
        }
        self.to.elements.insert(instances[NEW], elements.clone());
        if let Some(came) = came {
            self.to.came.insert(instances[NEW], came.clone());
        }
        Ok(true)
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
        // An earlier swap can have brought something by its content to where the sequence does not stand.
        let side = self.versions[OLD].side;
        let own = self.step_of(pair);
        let mut inside: BTreeMap<usize, Vec<Key>> = BTreeMap::new();
        for (step, callee) in cells.calls(from) {
            if own != Some(step)
                && side.scoped.sequences.what(step).is_some()
                && cells.has(side, callee, &self.looking, &|_| true)
            {
                let sequence = self.sequences[&step];
                inside.entry(sequence).or_default().push((step, callee));
                sequences.entry(sequence).or_default();
            }
        }
        for (&(_, leaf), column) in cells.values.range(range_of(from)) {
            if column.active.contains(&true) && self.versions[OLD].held.contains(&leaf) {
                sequences.entry(self.sequence_around(leaf)).or_default();
            }
        }
        for (sequence, held) in sequences {
            if !self.lies_in(pair.parts, sequence, Asked::Form)? {
                continue;
            }
            let inside = inside.remove(&sequence).unwrap_or_default();
            // Without a place all is lost that it holds: how it stands lies on the CPU.
            let Some(other) = self.form(found, sequence)? else {
                if !held.is_empty() {
                    self.lost = Firm::Yes;
                }
                self.loses_a_sequence(pair, sequence, &inside, todo)?;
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
                let found = self.found(between.codes, pair.parts[1]);
                self.names(&between, &found)?;
                for &(step, of) in held.iter().filter(|(_, of)| of.iter().any(is_counted)) {
                    match self.form(&found, step)? {
                        Some(there) => {
                            self.moved((from, step), (to, there));
                            rounds.push((step, there, of));
                        }
                        None => self.lost = Firm::Yes,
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
                let part = match codes[OLD] {
                    Whose::Step(step) if !self.guides.are_none() => {
                        self.step_below(pair.parts[0], step)?
                    }
                    _ => pair.parts[1],
                };
                self.found(codes, part).are_told()?;
            }
            for (step, callee) in inside {
                let Some(there) = both.partner(step) else {
                    // What the sequence holds there is lost with how it stands.
                    self.loses_an_instance(pair, [step, callee], todo)?;
                    continue;
                };
                let instance = self.to.instance((to, there));
                let parts = match self.guides.are_none() {
                    true => [WHOLE; 2],
                    false => [self.step_below(pair.parts[0], step)?; 2],
                };
                todo.push(Pair {
                    parts,
                    ..within([callee, instance], [step, there].map(Whose::Step))
                });
            }
            let Some((_, first)) = held.first() else {
                continue;
            };
            let lanes = first.len();
            let mut anew = vec![false; lanes];
            let mut forgotten: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
            // Where it goes on depends on the steps, not on the time in them, and is worked out once for all lanes that
            // stand in the same ones.
            let mut ways = HashMap::new();
            for lane in 0..lanes {
                let (mut steps, mut ended) = (Vec::new(), Vec::new());
                for &(step, of) in &held {
                    match of[lane] {
                        Standing::Since { .. } | Standing::Lasting | Standing::Before => {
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
                let Some(way) = way else {
                    anew[lane] = true;
                    continue;
                };
                let is_unknown = |leaf: &usize| {
                    let cell = self.to.values.get(&(to, *leaf));
                    !cell.is_some_and(|cell| cell.active[lane])
                };
                if way.needed.iter().any(is_unknown) {
                    anew[lane] = true;
                    continue;
                }
                for (step, since) in &way.stands {
                    let standing = match since {
                        Since::As(k) => steps[*k].1,
                        Since::Last(of) => {
                            // A step that lasts has no time of its own: what comes before it ended before this
                            // tick.
                            let ago = of.iter().map(|&k| steps[k].1.ago().unwrap_or(0));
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

    /// A sequence finds no place, nor does what it holds between its steps and in these, each with its instance.
    fn loses_a_sequence(
        &mut self,
        pair: &Pair,
        sequence: usize,
        steps: &[Key],
        todo: &mut Vec<Pair>,
    ) -> Result<(), &'static str> {
        let lying = pair.lying();
        let nodes = sequence..self.versions[OLD].side.scoped.ends[sequence];
        let cells = self.from;
        let names = (lying.instance, nodes.start)..(lying.instance, nodes.end);
        for (&(_, leaf), column) in cells.values.range(names) {
            if column.active.contains(&true)
                && self.versions[OLD].held.contains(&leaf)
                && self.sequence_around(leaf) == sequence
            {
                self.loses(lying, Of::Name(self.named[&leaf]), Some(column))?;
            }
        }
        for &(step, callee) in steps {
            self.loses_an_instance(pair, [step, callee], todo)?;
        }
        Ok(())
    }

    /// The innermost sequence around a node of the old version.
    fn sequence_around(&self, node: usize) -> usize {
        let side = self.versions[OLD].side;
        let mut around = std::iter::successors(Some(node), |&node| side.tree.parent(node));
        let is_one = |node: &usize| matches!(side.scoped.roles[*node], Role::Sequence(_));
        around.find(is_one).expect("a sequence stands around")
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

    /// Whether an `(entered?)` stands in this form of the new version or in an operator that it calls.
    fn asks(&self, node: usize) -> bool {
        let scoped = self.versions[NEW].side.scoped;
        let mut roles = scoped.roles[node..scoped.ends[node]].iter();
        roles.any(|role| match role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => self.entered[*defop],
            role => matches!(role, Role::Entered { .. }),
        })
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

    /// What each `every-when` has seen of the entries of its context goes with both (ENTER-13). One that goes by its
    /// content has seen what it has at the context in which it stands now (SWAP-60): in one that is new it will see the
    /// entry (ENTER-14), and in another one it has missed none where there was none to see.
    fn entries(&mut self) -> Result<(), &'static str> {
        let from = self.from;
        let contexts: HashSet<Key> = self.contexts.values().copied().collect();
        for (&(context, every), seen) in &from.seen {
            let context = self.contexts.get(&context).copied();
            for Goes { to, taken } in self.slower.get(&every).into_iter().flatten() {
                let (there, taken) = match (context, taken) {
                    (Some(context), None) => (context, &Vec::new()),
                    (None, None) => continue,
                    (_, Some(taken)) => (self.context_there(*to), taken),
                };
                if !contexts.contains(&there) {
                    continue;
                }
                let bits = self.to.branches.get(&there);
                // An element that came here with what goes by its content was not there.
                let came = self.to.came.get(&there.0).filter(|_| bits.is_none());
                let asks = self.asks_around(to.1);
                let mut noted = vec![None; seen.len()];
                for (lane, (noted, ran)) in noted.iter_mut().zip(seen).enumerate() {
                    if ran.is_none() || taken.get(lane) == Some(&true) {
                        continue;
                    }
                    if context == Some(there) {
                        *noted = *ran;
                        continue;
                    }
                    let bit = bits.map(|bits| &bits[lane]);
                    let has_come = came.is_some_and(|came| came.get(lane) == Some(&true));
                    if has_come || bit.is_some_and(|bit| !bit.known) {
                        continue;
                    }
                    if asks && bit.is_some_and(|bit| bit.entered > 0) {
                        return Err(GPU_STATE);
                    }
                    *noted = Some(0);
                }
                let to = self.to.seen.entry((there, *to));
                let to = to.or_insert_with(|| vec![None; seen.len()]);
                for (to, noted) in to.iter_mut().zip(noted) {
                    *to = noted.or(*to);
                }
            }
        }
        Ok(())
    }

    /// The innermost context in the new version around this place, or the top level (ENTER-02).
    fn context_there(&self, place: Key) -> Key {
        let tree = self.versions[NEW].side.tree;
        let (mut instance, mut inner) = place;
        loop {
            while let Some(form) = tree.parent(inner) {
                if self.is_a_context(form, inner) {
                    let first = match &self.versions[NEW].side.scoped.roles[form] {
                        Role::ForEach { body, .. } => body[0],
                        _ => inner,
                    };
                    return (instance, first);
                }
                inner = form;
            }
            match self.to.way_to(instance) {
                Some(way) => (instance, inner) = way,
                None => return OUTERMOST,
            }
        }
    }

    /// Whether this part of a form of the new version is a context for an `(entered?)` in it: a branch, an element or a
    /// step, but no later case of a `cond` (COND-03).
    fn is_a_context(&self, form: usize, part: usize) -> bool {
        let Side { tree, scoped, .. } = self.versions[NEW].side;
        if tree.goes_on(part) {
            return false;
        }
        let behind = |k: usize| tree.children(form).iter().skip(k).any(|&of| of == part);
        scoped.sequences.is_computed(part)
            || match &scoped.roles[form] {
                Role::If { .. } | Role::ForEach { .. } => behind(2),
                Role::Match { branches, .. } | Role::Fade { branches, .. } => {
                    branches.contains(&part)
                }
                _ => false,
            }
    }

    /// Whether an `(entered?)` in the body of this `every-when` of the new version, or in an operator that it calls,
    /// asks the context around it: none in a branch, nor one in the body of another `every-when` (ENTER-08).
    fn asks_around(&self, every: usize) -> bool {
        let Side { tree, scoped, .. } = self.versions[NEW].side;
        let mut todo = tree.children(every)[2..].to_vec();
        // Each operator once: it may call itself.
        let mut met = HashSet::new();
        while let Some(node) = todo.pop() {
            let is_slower = match &scoped.roles[node] {
                Role::Entered { .. } => return true,
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    todo.extend(met.insert(*defop).then_some(scoped.defops[*defop].node));
                    false
                }
                Role::EveryWhen { .. } => true,
                _ => false,
            };
            let parts = tree.children(node).iter().enumerate();
            let parts =
                parts.filter(|&(k, &part)| !(is_slower && k > 1) && !self.is_a_context(node, part));
            todo.extend(parts.map(|(_, &part)| part));
        }
        false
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
                || (self.automata.range(range.clone())).any(|(_, of)| of.has_begun())
                || self.readbacks.range(range.clone()).next().is_some()
                || looking.range(range.clone()).next().is_some()
                || (self.sums.range(range.clone())).any(|(_, of)| of.iter().any(Option::is_some))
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

    /// Whether it is an instance of the body of a `for-each` that has elements, not only such that a swap gave it.
    fn are_elements(&self, instance: usize) -> bool {
        let came = self.came.get(&instance);
        let came = |lane: usize| came.is_some_and(|of| of.get(lane) == Some(&true));
        if let Some((_, there)) = self.is_alone(instance) {
            return (there.iter().enumerate()).any(|(lane, &is_there)| is_there && !came(lane));
        }
        let elements = self.elements.get(&instance).into_iter().flatten();
        (elements.enumerate()).any(|(lane, of)| of.is_some() && !came(lane))
    }
}
