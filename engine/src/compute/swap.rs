//! What another version of a program takes over of the state of an island (`69-swap`).
//!
//! A swap goes through the instances of the old version from outside in. The body of an instance
//! and the body in the new version that the swap finds for it are a pair: first those of the
//! island (SWAP-03), then those of each call of an operator with state and of each `for-each` in
//! them (SWAP-04 to SWAP-07). In a pair each cell goes to the place its name has: the branches
//! around the form that binds the name, the outermost binding around that form, and the name
//! ([`Spot`], SWAP-08 to SWAP-10). A cell without a name goes where the binding goes whose whole
//! value it is (SWAP-18). The elements of a `for-each` go with their keys and keep their lanes.
//!
//! What finds no place is a loss (SWAP-12). The reasons to stop beside that:
//!
//! - [`UNCLEAR`]: the question NR-60 asks where a cell goes whose place in its body is not the only
//!   one, or that has no name and is not the whole value of a binding.
//! - [`BLANK`]: the question NR-42 asks where a cell under `_` goes.
//! - [`NO_CASE`]: the question NR-40 asks which place a branch of a `match` has whose pattern does not
//!   name one case alone.
//! - [`SHAPES`]: the type of a cell changes (box `shapes`).
//! - [`GPU_STATE`]: a cell holds a value on the GPU (box `gpu-state`).
//! - [`NO_KERNEL`]: a kernel computed a `for-each` in the body of another one, and has not told to which
//!   branches in it its elements came.
//! - [`FAULT`]: the model finds a place or a loss where the rules see none, or none where they see
//!   one. It keeps a bit for the branches of an `if` in the body of a `fn` and of an operator without
//!   state, where the rules know no state (FN-02, DEFOP-19), and finds no place for the latter; it
//!   finds no operator with state that a `|>` calls; it does not compare the types of parameters,
//!   nor what a definition of a type of the same name says; it drops the cell of a binder that has
//!   another name; and it runs an `every-when` that has changed (EVERY-16) only in the first call of
//!   its operator that comes by.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::cells::{Cells, ElementKey, Fading, Forced, Key};
use super::instances::TOP;
use super::kernel::NO_KERNEL;
use super::renew::OUTERMOST;
use crate::check::{Checked, Written};
use crate::leaf::{self, Kind};
use crate::module::{self, Modules};
use crate::part::FAULT;
use crate::read::Tree;
use crate::scope::{Role, Scoped};
use crate::stored::SHAPES;

/// The reasons to stop at a question to the specification.
const UNCLEAR: &str = "NR-60";
const BLANK: &str = "NR-42";
const NO_CASE: &str = "NR-40";

/// The reason to stop at state on the GPU, wherever it would go.
const GPU_STATE: &str = "gpu-state";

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
    /// The model finds no place for state that has one.
    pub(crate) unseen: bool,
}

/// The two versions, the old one first.
const OLD: usize = 0;
const NEW: usize = 1;

/// In place of a binding: to the model the name of an operator is bound where its parameters are.
const OPERATOR: usize = usize::MAX;

/// In place of the node of an operator or of a `for-each`: the body is that of the island.
const ISLAND: usize = usize::MAX;

/// What a module defines: its name and that of the module, or nothing where the name has the number
/// of the module.
type Defined<'v> = (&'v str, &'v str);

/// A branch around a place: an argument of an `if` or a `when` by its number, or a case of a `match`
/// (SWAP-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Branch<'v> {
    Argument(&'v str, usize),
    Case(Defined<'v>),
}

/// The place of a name in its body (SWAP-08): the number of the branches around the form that binds
/// it, the outermost binding in whose expression that form stands, and the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Spot<'v> {
    branches: usize,
    outer: Option<&'v str>,
    name: &'v str,
}

/// What a node is for the form around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// A branch.
    Branch,
    /// The whole value of a binding.
    Value,
    Other,
}

/// Where a node stands in its body.
#[derive(Clone, Copy, Debug)]
struct Place<'v> {
    branches: usize,
    /// The binding in whose expression it stands.
    bound: Option<Spot<'v>>,
    part: Part,
    /// It stands in a `fn`.
    in_fn: bool,
}

/// A call of an operator with state, or a `for-each`: the binding in whose expression it stands,
/// what stands at its head, and its node.
#[derive(Clone, Copy, Debug)]
struct Call<'v> {
    bound: Option<Spot<'v>>,
    head: Defined<'v>,
    node: usize,
}

/// A body of an island, an operator or a `for-each`.
#[derive(Debug, Default)]
struct Body<'v> {
    places: BTreeMap<usize, Place<'v>>,
    /// The bindings at each spot.
    names: HashMap<Spot<'v>, Vec<usize>>,
    /// The spots of each name.
    spots: HashMap<&'v str, Vec<Spot<'v>>>,
    /// The expression of each binding of a `let`.
    values: HashMap<Spot<'v>, usize>,
    /// The branches with these branches around them, themselves among them, in the expression of
    /// this binding.
    branches: HashMap<(usize, Option<Spot<'v>>), Vec<usize>>,
    /// In their order.
    calls: Vec<Call<'v>>,
    /// A `|>` writes one of the calls.
    chained: bool,
    /// Why a branch in it has no place.
    unclear: Option<&'static str>,
}

/// An instance of the old version and the one of the new version that takes it over.
struct Pair {
    instances: [usize; 2],
    /// The node of the operator or the `for-each` whose body it computes, or [`ISLAND`].
    codes: [usize; 2],
    /// Calls of operators lead to it.
    called: bool,
    /// The type variables of its operator stand for other types.
    varied: bool,
    /// The model finds no cell in it.
    hidden: bool,
}

/// For each call of a body the one that the swap finds for it.
type Matches = Result<Rc<HashMap<usize, usize>>, &'static str>;

struct Swap<'v, 'c> {
    sides: [Side<'v>; 2],
    /// The expressions of the island.
    roots: [&'v [usize]; 2],
    from: &'c Cells,
    to: Cells,
    lost: bool,
    doubtful: bool,
    unseen: bool,
    /// Where each part of the state goes.
    moves: Vec<[Key; 2]>,
    /// Modules are told apart by their names, not by their numbers in the block.
    by_module: bool,
    /// Then the words that mean what a `let`, a parameter, a binder or a pattern binds.
    locals: [HashSet<usize>; 2],
    /// Each list of branches: the number of the list without its last, and that one.
    branches: HashMap<(usize, Branch<'v>), usize>,
    bodies: HashMap<(usize, usize), Rc<Body<'v>>>,
    matches: HashMap<[usize; 2], Matches>,
    /// The bindings of each form.
    forms: [HashMap<usize, Vec<usize>>; 2],
    /// Of each operator, whether it has state or reads the context of its call.
    stateful: [Vec<bool>; 2],
    /// Whether the model keeps bits of an operator of the old version.
    bits: Vec<bool>,
    /// Where the bit of a branch goes, and the first expression of the body of a `for-each`, which
    /// stands for the context that an element is.
    contexts: HashMap<Key, Key>,
    /// Where an `every-when` goes.
    slower: HashMap<Key, Key>,
}

/// Of each operator, whether such a node stands in it or in one that it calls.
fn reaching(scoped: &Scoped, by_name: bool, wanted: impl Fn(&Role) -> bool) -> Vec<bool> {
    let mut out = vec![false; scoped.defops.len()];
    let mut callers = vec![Vec::new(); out.len()];
    let mut todo = Vec::new();
    for (k, defop) in scoped.defops.iter().enumerate() {
        for role in &scoped.roles[defop.node..scoped.ends[defop.node]] {
            match role {
                Role::Call { defop, .. } => callers[*defop].push(k),
                Role::Bare { defop, .. } if by_name => callers[*defop].push(k),
                role if !out[k] && wanted(role) => {
                    out[k] = true;
                    todo.push(k);
                }
                _ => {}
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

/// Whether the model keeps a bit there.
fn has_a_bit(role: &Role) -> bool {
    matches!(
        role,
        Role::If { .. } | Role::Fade { .. } | Role::ForEach { .. }
    )
}

/// The code of a node, however it is laid out, and which of its brackets a `|>` writes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Code {
    text: String,
    chained: Vec<usize>,
}

impl<'v> Side<'v> {
    /// The name of the module in which this node stands.
    fn module(&self, node: usize) -> &'v str {
        let tops = self.tree.tops();
        let after = tops.partition_point(|&top| top <= node);
        let module = self.modules.of(self.tree, tops[after - 1]);
        self.modules.name(module)
    }

    fn code(&self, node: usize, told: impl Fn(usize, &'v str) -> Cow<'v, str>) -> Code {
        let nodes = node..self.scoped.ends[node];
        let is_chained = |&k: &usize| self.tree.nodes()[k].chain().is_some();
        Code {
            text: self.tree.text_as(node, told),
            chained: nodes.filter(is_chained).map(|k| k - node).collect(),
        }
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

    /// The code that the body of an `every-when` is and calls by its name (EVERY-20), also through
    /// that; and whether anything in it acts. With `methods` also that of the methods it can call.
    fn reached(
        &self,
        every: usize,
        methods: bool,
        told: impl Fn(usize, &'v str) -> Cow<'v, str>,
    ) -> (Vec<Code>, bool) {
        let scoped = self.scoped;
        let Role::EveryWhen { body, .. } = &scoped.roles[every] else {
            unreachable!("an every-when")
        };
        let (mut todo, mut seen) = (body.clone(), HashSet::new());
        let (mut out, mut acts) = (Vec::new(), false);
        while let Some(node) = todo.pop() {
            if !seen.insert(node) {
                continue;
            }
            out.push(self.code(node, &told));
            for role in &scoped.roles[node..scoped.ends[node]] {
                match role {
                    Role::Call { defop, .. } => {
                        let of = &scoped.defops[*defop];
                        let methods_of = || scoped.defops.iter().filter(|of| of.free);
                        match (of.method.is_some() || of.free, methods) {
                            (false, _) => todo.push(of.node),
                            (true, true) => todo.extend(methods_of().map(|of| of.node)),
                            (true, false) => {}
                        }
                    }
                    Role::Apply(used) => {
                        let binding = scoped.uses[*used].binding;
                        let expression = scoped.bindings[binding].expression;
                        if matches!(scoped.roles[expression], Role::Fn { .. }) {
                            todo.push(expression);
                        }
                    }
                    Role::Send { .. } | Role::Save { .. } | Role::Act => acts = true,
                    role => acts |= has_a_cell(role),
                }
            }
        }
        out.sort_unstable();
        (out, acts)
    }
}

/// Whether two codes are the same; where they differ only by a `|>`, the model sees another code
/// than the calls it stands for (DEFOP-31).
fn same(a: &Code, b: &Code) -> Result<bool, &'static str> {
    match a.text == b.text {
        true if a.chained != b.chained => Err(FAULT),
        same => Ok(same),
    }
}

/// Whether the types at these nodes, one of each version, are one (SWAP-11).
///
/// A type variable of an operator is one only where it stands for the same types: where that is
/// `varied`, or the types are functions or have other definitions, the model does not see it.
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
    let same = old.text == new.text;
    // What the ports give, the model does not know, and so it may compare other types.
    let as_seen = match (seen(OLD), seen(NEW)) {
        (Some(old), Some(new)) => old.text == new.text,
        (old, new) => old.is_none() && new.is_none(),
    };
    if same != as_seen {
        return Err(FAULT);
    }
    let defined = |side: usize, of: &Written| sides[side].definitions(&of.named);
    if same && (old.function || old.variable && varied || defined(OLD, old) != defined(NEW, new)) {
        return Err(FAULT);
    }
    Ok(same)
}

/// What the new version of an island takes over of the state of the old one, whose expressions
/// `roots` are.
pub(crate) fn carried(
    sides: [Side<'_>; 2],
    roots: [&[usize]; 2],
    from: &Cells,
) -> Result<Carried, &'static str> {
    // What the model does with an `every-when` that still waits for its run after a swap, at the
    // next one, no rule says.
    if from.waits() {
        return Err(FAULT);
    }
    let swap = Swap::of(sides, roots, from, false)?;
    // The model tells the modules apart by their numbers in the block, and so another one before
    // them, or one in their place, changes to it what a name means.
    if sides.iter().any(|side| side.modules.are_many()) {
        let by_rule = Swap::of(sides, roots, from, true).map_err(|_| FAULT)?;
        let result = |of: &Swap<'_, '_>| (of.lost, of.doubtful, of.unseen);
        if by_rule.moves != swap.moves || result(&by_rule) != result(&swap) {
            return Err(FAULT);
        }
    }
    if holds_on_the_gpu(sides[OLD], from) {
        return Err(GPU_STATE);
    }
    // The model drops what a `readback` holds, and says nothing of a loss (#387).
    if from.holds_a_readback() {
        return Err(FAULT);
    }
    Ok(Carried {
        cells: swap.to,
        lost: swap.lost,
        doubtful: swap.doubtful,
        unseen: swap.unseen,
    })
}

/// Whether a cell holds a value on the GPU.
fn holds_on_the_gpu(side: Side<'_>, cells: &Cells) -> bool {
    // The leaf of a name is a node that no other part of the program is.
    let named = side.scoped.bindings.iter();
    let named: HashMap<usize, usize> = named.map(|of| (of.name, of.expression)).collect();
    let lies_there = |place: &usize| {
        let node = named.get(place).unwrap_or(place);
        side.checked.held_on_the_gpu.contains(node)
    };
    let mut values = cells.values.iter();
    values.any(|(&(_, place), column)| lies_there(&place) && column.active.contains(&true))
        || cells
            .loops_with_elements()
            .any(|id| match &side.scoped.roles[id] {
                Role::ForEach { pairs, .. } => pairs.iter().any(|(binder, _)| lies_there(binder)),
                _ => false,
            })
}

/// Whether an island that the new version does not have holds state, and whether the model may take
/// something in it for state that is none.
pub(crate) fn ended(side: Side<'_>, island: usize, cells: &Cells) -> (bool, bool) {
    let scoped = side.scoped;
    let bits = reaching(scoped, true, has_a_bit);
    let holds = |role: &Role| match role {
        Role::Call { defop, .. } | Role::Bare { defop, .. } => bits[*defop],
        role => has_a_bit(role),
    };
    let doubtful = scoped.roles[island..scoped.ends[island]].iter().any(holds);
    (cells.entered || cells.has_state(TOP), doubtful && cells.ran)
}

impl<'v, 'c> Swap<'v, 'c> {
    /// Finds a place for all that `from` holds.
    fn of(
        sides: [Side<'v>; 2],
        roots: [&'v [usize]; 2],
        from: &'c Cells,
        by_module: bool,
    ) -> Result<Self, &'static str> {
        let forms = sides.map(|side| {
            let mut forms: HashMap<usize, Vec<usize>> = HashMap::new();
            for (k, binding) in side.scoped.bindings.iter().enumerate() {
                forms.entry(binding.form()).or_default().push(k);
            }
            forms
        });
        let mut swap = Swap {
            sides,
            roots,
            from,
            to: Cells::new(from.keeps),
            lost: false,
            doubtful: false,
            unseen: false,
            moves: Vec::new(),
            by_module,
            locals: sides.map(|side| match by_module {
                true => side.locals(),
                false => HashSet::new(),
            }),
            branches: HashMap::new(),
            bodies: HashMap::new(),
            matches: HashMap::new(),
            forms,
            stateful: sides.map(|side| reaching(side.scoped, false, has_a_cell)),
            bits: reaching(sides[OLD].scoped, true, has_a_bit),
            contexts: HashMap::from([(OUTERMOST, OUTERMOST)]),
            slower: HashMap::new(),
        };
        // ENTER-13: the top level is a context that stays.
        (swap.to.ran, swap.to.asked, swap.to.entered) = (from.ran, from.ran, from.ran);
        if let Err(reason) = swap.body(OLD, ISLAND) {
            if from.entered {
                return Err(reason);
            }
            // The model keeps the bit of the top level, too, once it has made a function or a
            // binding that waits, and asks for its place.
            if from.ran && roots[OLD].iter().any(|&root| swap.may_ask(root)) {
                return Err(FAULT);
            }
        }
        let mut todo = vec![Pair {
            instances: [TOP; 2],
            codes: [ISLAND; 2],
            called: false,
            varied: false,
            hidden: false,
        }];
        while let Some(pair) = todo.pop() {
            let done = swap.pair(&pair, &mut todo);
            done.map_err(|reason| match pair.hidden && reason != NO_KERNEL {
                true => FAULT,
                false => reason,
            })?;
        }
        swap.entries();
        Ok(swap)
    }

    /// Whether something in this expression of the old version may make a function or a binding.
    fn may_ask(&self, node: usize) -> bool {
        let scoped = self.sides[OLD].scoped;
        let mut roles = scoped.roles[node..scoped.ends[node]].iter();
        roles.any(|role| {
            matches!(
                role,
                Role::Body { .. } | Role::Fn { .. } | Role::Bare { .. } | Role::Call { .. }
            )
        })
    }

    /// The state of this pair, and the pairs in it.
    fn pair(&mut self, pair: &Pair, todo: &mut Vec<Pair>) -> Result<(), &'static str> {
        self.names(pair)?;
        self.values(pair)?;
        self.bits(pair)?;
        self.calls(pair, todo)?;
        // Before the first tick no bit is there to lose.
        match self.from.ran {
            true => self.without_state(pair.codes, false),
            false => Ok(()),
        }
    }

    /// Whether these keys mean the same in both versions: the model tells the cases in them apart by
    /// the numbers of their modules.
    fn keeps_keys<'k>(
        &self,
        mut keys: impl Iterator<Item = &'k ElementKey>,
    ) -> Result<(), &'static str> {
        let [old, new] = self.sides.map(|side| side.modules);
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

    /// The name at this leaf, which a `let`, a parameter, a binder or a pattern binds.
    fn local(&self, side: usize, node: usize) -> Option<&'v str> {
        let name = self.sides[side].tree.leaf(node)?;
        Some(match self.by_module {
            true => module::written(name),
            false => name,
        })
    }

    /// A word of a code, as the other version writes it where it means the same.
    fn told(&self, side: usize, node: usize, word: &'v str) -> Cow<'v, str> {
        match self.by_module {
            false => word.into(),
            true if self.locals[side].contains(&node) => module::without_a_number(word),
            true => self.sides[side].modules.told(word),
        }
    }

    /// The code of a call without the literals in it (SWAP-05).
    fn masked(&self, side: usize, node: usize) -> Code {
        self.sides[side].code(node, |id, leaf| match leaf::kind(leaf) {
            Kind::Number | Kind::String | Kind::Bool => "_".into(),
            _ => self.told(side, id, leaf),
        })
    }

    /// The expressions of this code.
    fn expressions(&self, side: usize, code: usize) -> Vec<usize> {
        match self.sides[side].scoped.roles.get(code) {
            None => self.roots[side].to_vec(),
            Some(Role::ForEach { body, .. }) => body.clone(),
            Some(_) => vec![code],
        }
    }

    /// The body of this code, or why a branch in it has no place.
    fn body(&mut self, side: usize, code: usize) -> Result<Rc<Body<'v>>, &'static str> {
        let body = match self.bodies.get(&(side, code)) {
            Some(body) => Rc::clone(body),
            None => {
                let body = Rc::new(self.walk(side, code));
                self.bodies.insert((side, code), Rc::clone(&body));
                body
            }
        };
        body.unclear.map_or(Ok(body), Err)
    }

    fn walk(&mut self, side: usize, code: usize) -> Body<'v> {
        let Side { tree, scoped, .. } = self.sides[side];
        let roots = self.expressions(side, code);
        let mut out = Body::default();
        let top = Place {
            branches: 0,
            bound: None,
            part: Part::Other,
            in_fn: false,
        };
        let mut todo: Vec<(usize, Place<'v>)> = roots.iter().map(|&root| (root, top)).collect();
        while let Some((node, place)) = todo.pop() {
            out.places.insert(node, place);
            if place.part == Part::Branch {
                let of = out.branches.entry((place.branches, place.bound));
                of.or_default().push(node);
            }
            let spot = |name: &'v str| Spot {
                branches: place.branches,
                outer: place.bound.map(|of| of.outer.unwrap_or(of.name)),
                name,
            };
            let children = tree.children(node);
            let bindings = self.forms[side].get(&node).into_iter().flatten();
            let mut bound: Vec<(&'v str, usize)> = bindings
                .map(|&k| {
                    let name = self.local(side, scoped.bindings[k].name);
                    (name.expect("a name"), k)
                })
                .collect();
            if let Role::Defop(_) = scoped.roles[node] {
                bound.extend(self.local(side, children[1]).map(|name| (name, OPERATOR)));
            }
            for (name, binding) in bound {
                let of = out.names.entry(spot(name)).or_default();
                if of.is_empty() {
                    out.spots.entry(name).or_default().push(spot(name));
                }
                of.push(binding);
            }
            let head = tree.head(node);
            let inside = Place {
                part: Part::Other,
                in_fn: place.in_fn || matches!(scoped.roles[node], Role::Fn { .. }),
                ..place
            };
            if let Some(head) = head {
                let chained = tree.nodes()[node].chain().is_some();
                let called = match scoped.roles[node] {
                    // In one module alone the names have no number.
                    Role::Call { defop, .. } if self.stateful[side][defop] => {
                        Some(match self.by_module {
                            true => {
                                let of = self.sides[side].module(scoped.defops[defop].node);
                                (module::written(head), of)
                            }
                            false => (head, ""),
                        })
                    }
                    Role::ForEach { .. } => Some((head, "")),
                    _ => None,
                };
                if let Some(head) = called {
                    out.chained |= chained;
                    out.calls.push(Call {
                        bound: place.bound,
                        head,
                        node,
                    });
                }
            }
            if head == Some("let") && scoped.roles[node].is_let() {
                for pair in tree.children(children[1]).chunks(2) {
                    let name = self.local(side, pair[0]).expect("a name");
                    out.values.entry(spot(name)).or_insert(pair[1]);
                    let value = Place {
                        bound: Some(spot(name)),
                        part: Part::Value,
                        ..inside
                    };
                    todo.push((pair[1], value));
                }
                todo.extend(children[2..].iter().map(|&k| (k, inside)));
                continue;
            }
            let read = match head {
                Some("for-each") => &children[..2],
                _ => children,
            };
            for (k, &child) in read.iter().enumerate() {
                let branch = match head {
                    Some(word @ ("if" | "when")) if k > 1 => Branch::Argument(word, k),
                    Some("match") if k > 1 => match self.case_of(side, child) {
                        Some(case) if self.by_module => Branch::Case((
                            module::written(case),
                            self.sides[side].modules.named(case),
                        )),
                        Some(case) => Branch::Case((case, "")),
                        None => {
                            out.unclear = Some(NO_CASE);
                            continue;
                        }
                    },
                    _ => {
                        todo.push((child, inside));
                        continue;
                    }
                };
                let next = self.branches.len() + 1;
                let branches = self.branches.entry((place.branches, branch));
                let branch = Place {
                    branches: *branches.or_insert(next),
                    part: Part::Branch,
                    ..inside
                };
                todo.push((child, branch));
            }
        }
        out.calls.sort_unstable_by_key(|call| call.node);
        out
    }

    /// The case that alone names a branch of a `match`.
    fn case_of(&self, side: usize, branch: usize) -> Option<&'v str> {
        let tree = self.sides[side].tree;
        let pattern = *tree.children(branch).first()?;
        let (&case, parts) = tree.children(pattern).split_first()?;
        let plain = parts.iter().all(|&part| tree.leaf(part).is_some());
        tree.leaf(case).filter(|_| plain)
    }

    /// The spot in the new body of a name that the old one binds at this spot: the same, or that of
    /// the same name where each body has one of it (SWAP-08, SWAP-10).
    fn found(
        &self,
        [old, new]: [&Body<'v>; 2],
        spot: Spot<'v>,
    ) -> Result<Option<Spot<'v>>, &'static str> {
        if spot.name == "_" || spot.outer == Some("_") {
            return Err(BLANK);
        }
        let twice = |body: &Body<'v>| body.names.get(&spot).is_some_and(|of| of.len() > 1);
        if twice(old) || twice(new) {
            return Err(UNCLEAR);
        }
        if new.names.contains_key(&spot) {
            return Ok(Some(spot));
        }
        let only = |body: &Body<'v>| match body.spots.get(spot.name).map(Vec::as_slice) {
            Some(&[only]) => Some(only),
            _ => None,
        };
        Ok(only(old).and(only(new)))
    }

    /// The cells of the names in this pair.
    fn names(&mut self, pair: &Pair) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let [here, there] = self.sides.map(|side| side.scoped);
        for (&(_, leaf), column) in self.from.values.range((from, 0)..=(from, usize::MAX)) {
            // The leaf of a name is a node that no other part of the program is.
            let mut bindings = here.bindings.iter();
            let Some(binding) = bindings.find(|of| of.looked && of.name == leaf) else {
                continue;
            };
            if !column.active.contains(&true) {
                continue;
            }
            // Only a cell asks for the places of the branches around it.
            let old = self.body(OLD, pair.codes[OLD])?;
            let new = self.body(NEW, pair.codes[NEW])?;
            let form = binding.form();
            let name = self.local(OLD, leaf).expect("a name");
            if form == pair.codes[OLD] && matches!(here.roles[form], Role::ForEach { .. }) {
                // A binder: the model looks for its name alone.
                let of_form = self.forms[NEW].get(&pair.codes[NEW]).into_iter().flatten();
                let mut of_form = of_form.map(|&k| &there.bindings[k]);
                let is_it = |of: &&crate::scope::Binding| self.local(NEW, of.name) == Some(name);
                let Some(other) = of_form.find(is_it) else {
                    return Err(FAULT);
                };
                if !same_type(
                    self.sides,
                    [binding.expression, other.expression],
                    pair.varied,
                )? {
                    return Err(FAULT);
                }
                if other.looked {
                    let at = self.moved((from, leaf), (to, other.name));
                    self.to.values.insert(at, column.clone());
                }
                continue;
            }
            // An input of an island is bound in no body.
            let place = old.places.get(&form).ok_or(UNCLEAR)?;
            let spot = Spot {
                branches: place.branches,
                outer: place.bound.map(|of| of.outer.unwrap_or(of.name)),
                name,
            };
            let Some(found) = self.found([&old, &new], spot)? else {
                self.lost = true;
                continue;
            };
            let by_let = [
                old.values.contains_key(&spot),
                new.values.contains_key(&found),
            ];
            if by_let[OLD] != by_let[NEW] {
                return Err(SHAPES);
            }
            let other = there.bindings.get(new.names[&found][0]).ok_or(FAULT)?;
            if !same_type(
                self.sides,
                [binding.expression, other.expression],
                pair.varied,
            )? {
                return Err(if by_let[OLD] { SHAPES } else { FAULT });
            }
            if other.looked {
                let at = self.moved((from, leaf), (to, other.name));
                self.to.values.insert(at, column.clone());
            }
        }
        Ok(())
    }

    /// Where the cell of a form without a name goes (SWAP-18).
    fn found_form(&mut self, pair: &Pair, node: usize) -> Result<Option<usize>, &'static str> {
        let old = self.body(OLD, pair.codes[OLD])?;
        let new = self.body(NEW, pair.codes[NEW])?;
        let place = old.places.get(&node).ok_or(FAULT)?;
        let trees = self.sides.map(|side| side.tree);
        let (found, sure) = match (place.part, place.bound) {
            (Part::Value, Some(bound)) => {
                let found = self.found([&old, &new], bound)?;
                (found.and_then(|spot| new.values.get(&spot).copied()), true)
            }
            // The model takes the branch at the same spot, whatever stands there.
            (Part::Branch, _) => (self.found_branch(pair, node)?, false),
            _ => return Err(UNCLEAR),
        };
        let Some(found) = found else {
            return Ok(None);
        };
        if trees[OLD].head(node) != trees[NEW].head(found) {
            return if sure { Ok(None) } else { Err(FAULT) };
        }
        match same_type(self.sides, [node, found], pair.varied)? {
            true => Ok(Some(found)),
            false => Err(if sure { SHAPES } else { FAULT }),
        }
    }

    /// The cells without a name in this pair.
    fn values(&mut self, pair: &Pair) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let cells = self.from;
        let range = (from, 0)..=(from, usize::MAX);
        for (&(_, node), column) in cells.values.range(range.clone()) {
            let role = &self.sides[OLD].scoped.roles[node];
            if !matches!(role, Role::Prev { .. } | Role::EveryWhen { .. })
                || !column.active.contains(&true)
            {
                continue;
            }
            let Some(found) = self.found_form(pair, node)? else {
                self.lost = true;
                continue;
            };
            let at = self.moved((from, node), (to, found));
            self.to.values.insert(at, column.clone());
            if matches!(role, Role::EveryWhen { .. }) {
                self.slower.insert((from, node), (to, found));
                if let Some(sums) = cells.sums.get(&(from, node)) {
                    self.to.sums.insert((to, found), sums.clone());
                }
                self.changed(pair, [node, found], &column.active)?;
            }
        }
        for (&(_, node), counts) in cells.counts.range(range.clone()) {
            if counts.iter().all(|&count| count == 0) {
                continue;
            }
            match self.found_form(pair, node)? {
                Some(found) => {
                    let at = self.moved((from, node), (to, found));
                    self.to.counts.insert(at, counts.clone());
                }
                None => self.lost = true,
            }
        }
        for (&(_, node), held) in cells.retained.range(range.clone()) {
            match self.found_form(pair, node)? {
                Some(found) => {
                    self.keeps_keys(held.entries.iter().flatten().map(|entry| &entry.key))?;
                    let at = self.moved((from, node), (to, found));
                    self.to.retained.insert(at, held.clone());
                }
                None => self.lost = true,
            }
        }
        for (&(_, node), entries) in cells.fades.range(range) {
            if !entries.iter().any(Fading::is_any) {
                continue;
            }
            let Some(found) = self.found_form(pair, node)? else {
                self.lost = true;
                continue;
            };
            let value = |side: usize, node: usize| match self.sides[side].scoped.roles[node] {
                Role::Fade { value, time, .. } => (value, time.is_some()),
                _ => unreachable!("an xfade"),
            };
            let ((old, _), (new, goes_on)) = (value(OLD, node), value(NEW, found));
            // An `xfade` without a `:time` holds nothing, and the model does not see that the cases
            // that this one holds are those of another enum.
            if !goes_on {
                continue;
            }
            if !same_type(self.sides, [old, new], pair.varied)? {
                return Err(FAULT);
            }
            let at = self.moved((from, node), (to, found));
            self.to.fades.insert(at, entries.clone());
        }
        Ok(())
    }

    /// Lets the body of an `every-when` that the swap changes run once, if it is pure (EVERY-16 to
    /// EVERY-20).
    fn changed(
        &mut self,
        pair: &Pair,
        nodes: [usize; 2],
        lanes: &[bool],
    ) -> Result<(), &'static str> {
        if self.sides[NEW].tree.head(nodes[NEW]) != Some("every-when") {
            return Ok(());
        }
        let changes = |methods: bool| {
            let [old, new] = [OLD, NEW].map(|k| {
                self.sides[k].reached(nodes[k], methods, |id, word| self.told(k, id, word))
            });
            let mut same_code = old.0.len() == new.0.len();
            for (a, b) in old.0.iter().zip(&new.0) {
                same_code &= same(a, b)?;
            }
            Ok((!same_code, new.1))
        };
        let (changed, acts) = changes(false)?;
        // The model does not see the methods that the body calls.
        if changes(true)?.0 != changed {
            return Err(FAULT);
        }
        if !changed || acts {
            return Ok(());
        }
        if pair.called && lanes.iter().filter(|&&on| on).count() > 1 {
            return Err(FAULT);
        }
        let [from, to] = pair.instances;
        self.moved((from, nodes[OLD]), (to, nodes[NEW]));
        let forced = Forced {
            instance: pair.instances[NEW],
            lanes: lanes.to_vec(),
            called: pair.called,
        };
        match self.to.forced.insert(nodes[NEW], forced) {
            None => Ok(()),
            // In two calls of its operator.
            Some(_) => Err(FAULT),
        }
    }

    /// Where the bit of a branch goes (ENTER-13).
    fn found_branch(&mut self, pair: &Pair, node: usize) -> Result<Option<usize>, &'static str> {
        self.found_branch_of(pair.codes, node)
    }

    fn found_branch_of(
        &mut self,
        codes: [usize; 2],
        node: usize,
    ) -> Result<Option<usize>, &'static str> {
        let old = self.body(OLD, codes[OLD])?;
        let new = self.body(NEW, codes[NEW])?;
        let place = old.places.get(&node).ok_or(FAULT)?;
        let bound = match place.bound {
            Some(bound) => self.found([&old, &new], bound)?,
            None => None,
        };
        let there = new.branches.get(&(place.branches, bound));
        let there = there.map_or(&[][..], Vec::as_slice);
        if there.len() > 1 || old.branches[&(place.branches, place.bound)].len() > 1 {
            return Err(UNCLEAR);
        }
        match there.first() {
            // The binding is gone, and the model takes a branch outside of every binding for it.
            Some(_) if bound.is_none() && place.bound.is_some() => Err(FAULT),
            found => Ok(found.copied()),
        }
    }

    /// The bits of the branches in this pair.
    fn bits(&mut self, pair: &Pair) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        for (&(_, node), bits) in self.from.branches.range((from, 0)..=(from, usize::MAX)) {
            // A `when` has one branch, and the engine keeps a bit for the other one at its head.
            let is_head = matches!(self.sides[OLD].scoped.roles[node], Role::Nothing)
                && self.sides[OLD].tree.leaf(node).is_some();
            if is_head || !bits.iter().any(|bit| bit.known) {
                continue;
            }
            if self.is_of_an_xfade(node) {
                return Err(UNCLEAR);
            }
            let Some(found) = self.found_branch(pair, node)? else {
                self.lost = true;
                continue;
            };
            let at = self.moved((from, node), (to, found));
            self.contexts.insert((from, node), at);
            self.to.branches.insert(at, bits.clone());
        }
        Ok(())
    }

    /// The calls of a body with the ones the swap finds for them (SWAP-04 to SWAP-06).
    fn matches(&mut self, codes: [usize; 2]) -> Matches {
        if let Some(matches) = self.matches.get(&codes) {
            return matches.clone();
        }
        let matches = self.matched(codes).map(Rc::new);
        self.matches.insert(codes, matches.clone());
        matches
    }

    fn matched(&mut self, codes: [usize; 2]) -> Result<HashMap<usize, usize>, &'static str> {
        let old = self.body(OLD, codes[OLD])?;
        let new = self.body(NEW, codes[NEW])?;
        // The model does not find a call that a `|>` writes.
        if old.chained || new.chained {
            return Err(FAULT);
        }
        let mut groups: Vec<(Option<Spot<'v>>, Vec<Call<'v>>)> = Vec::new();
        for &call in &old.calls {
            let bound = match call.bound {
                Some(bound) => match self.found([&old, &new], bound)? {
                    Some(found) => Some(found),
                    None => {
                        // The model puts it among the calls outside of every binding.
                        let mut calls = new.calls.iter();
                        if calls.any(|of| of.bound.is_none() && of.head == call.head) {
                            return Err(FAULT);
                        }
                        continue;
                    }
                },
                None => None,
            };
            match groups.iter_mut().find(|group| group.0 == bound) {
                Some(group) => group.1.push(call),
                None => groups.push((bound, vec![call])),
            }
        }
        let mut out = HashMap::new();
        for (bound, here) in groups {
            let there: Vec<Call<'v>> = new
                .calls
                .iter()
                .filter(|call| call.bound == bound)
                .copied()
                .collect();
            let mut taken = HashSet::new();
            let mut heads: Vec<Defined<'v>> = here.iter().map(|call| call.head).collect();
            heads.sort_unstable();
            heads.dedup();
            for head in heads {
                let of = |calls: &[Call<'v>]| -> Vec<usize> {
                    let calls = calls.iter().filter(|call| call.head == head);
                    calls.map(|call| call.node).collect()
                };
                self.by_code([of(&here), of(&there)], &mut out, &mut taken)?;
            }
            // SWAP-06: one is left on each side at a binding.
            let mut left_here = here.iter().filter(|call| !out.contains_key(&call.node));
            let mut left_there = there.iter().filter(|call| !taken.contains(&call.node));
            if bound.is_some()
                && let (Some(a), None) = (left_here.next(), left_here.next())
                && let (Some(b), None) = (left_there.next(), left_there.next())
            {
                let (a, b) = (a.node, b.node);
                out.insert(a, b);
            }
        }
        Ok(out)
    }

    /// The calls of one operator at one binding: first those whose code but for its literals is the
    /// only such one on both sides, then the others in their order (SWAP-05).
    fn by_code(
        &self,
        [here, there]: [Vec<usize>; 2],
        out: &mut HashMap<usize, usize>,
        taken: &mut HashSet<usize>,
    ) -> Result<(), &'static str> {
        let codes = |side: usize, calls: &[usize]| -> Vec<Code> {
            let code = |&call: &usize| self.masked(side, call);
            calls.iter().map(code).collect()
        };
        let (old, new) = (codes(OLD, &here), codes(NEW, &there));
        // Of each code, which calls have it.
        let mut of: HashMap<&str, [Vec<usize>; 2]> = HashMap::new();
        let mut first: HashMap<&str, &Code> = HashMap::new();
        for (side, codes) in [&old, &new].into_iter().enumerate() {
            for (k, code) in codes.iter().enumerate() {
                same(first.entry(&code.text).or_insert(code), code)?;
                of.entry(&code.text).or_default()[side].push(k);
            }
        }
        for (k, code) in old.iter().enumerate() {
            if let [a, b] = &of[code.text.as_str()]
                && let (&[_], &[only]) = (&a[..], &b[..])
            {
                out.insert(here[k], there[only]);
                taken.insert(there[only]);
            }
        }
        let rest = there.into_iter().filter(|call| !taken.contains(call));
        let rest: Vec<usize> = rest.collect();
        let left = here.into_iter().filter(|call| !out.contains_key(call));
        let pairs: Vec<(usize, usize)> = left.zip(rest).collect();
        for (a, b) in pairs {
            out.insert(a, b);
            taken.insert(b);
        }
        Ok(())
    }

    /// The instances of the calls in this pair.
    fn calls(&mut self, pair: &Pair, todo: &mut Vec<Pair>) -> Result<(), &'static str> {
        let [from, to] = pair.instances;
        let [here, there] = self.sides.map(|side| side.scoped);
        for (call, callee) in self.from.calls(from) {
            let has_state = self.from.has_state(callee);
            let (stateful, bits) = match here.roles[call] {
                Role::Call { defop, .. } => (self.stateful[OLD][defop], self.bits[defop]),
                _ => (true, false),
            };
            if !has_state && !bits {
                continue;
            }
            let matches = self.matches(pair.codes);
            let matches = if has_state {
                matches?
            } else {
                matches.map_err(|_| FAULT)?
            };
            if !stateful {
                self.doubtful = true;
                continue;
            }
            let Some(&found) = matches.get(&call) else {
                self.lost |= has_state;
                self.doubtful = true;
                continue;
            };
            let codes = match (&here.roles[call], &there.roles[found]) {
                (Role::ForEach { .. }, Role::ForEach { .. }) => [call, found],
                (Role::Call { defop: a, .. }, Role::Call { defop: b, .. }) => {
                    [here.defops[*a].node, there.defops[*b].node]
                }
                // An element finds no body of an operator, nor the reverse.
                _ => {
                    self.lost |= has_state;
                    self.doubtful = true;
                    continue;
                }
            };
            let at = self.moved((from, call), (to, found));
            let instance = self.to.instance(at);
            if let Some(elements) = self.from.elements.get(&callee) {
                // Each element is a context, and so the places in its body are asked for.
                self.body(OLD, codes[OLD])?;
                self.keeps_keys(elements.iter().flatten().map(|element| &element.key))?;
                self.to.elements.insert(instance, elements.clone());
                let first = |side: usize, code: usize| match &self.sides[side].scoped.roles[code] {
                    Role::ForEach { body, .. } => body[0],
                    _ => unreachable!("a for-each"),
                };
                let context = (instance, first(NEW, codes[NEW]));
                self.contexts
                    .insert((callee, first(OLD, codes[OLD])), context);
                if pair.codes[OLD] != ISLAND {
                    let binders = self.forms[OLD].get(&call).into_iter().flatten();
                    let binders: Vec<usize> = binders.map(|&k| here.bindings[k].name).collect();
                    self.unseen |= self.from.has_state_but(callee, &binders);
                    if let Role::ForEach { body, .. } = &here.roles[call] {
                        let has_bits = body.iter().any(|&node| self.has_bits(node));
                        self.doubtful |= has_bits;
                        if has_bits && self.from.are_untold(callee) {
                            return Err(NO_KERNEL);
                        }
                    }
                }
            }
            let is_call = matches!(here.roles[call], Role::Call { .. });
            // Of a `for-each` in an operator or in another one, the model finds only the elements and
            // their binders.
            let hidden = pair.hidden || !is_call && pair.codes[OLD] != ISLAND;
            todo.push(Pair {
                instances: [callee, instance],
                codes,
                called: pair.called || is_call,
                varied: pair.varied && !is_call || is_call && self.varies(pair, [call, found])?,
                hidden,
            });
        }
        Ok(())
    }

    /// Whether the type variables of an operator stand for other types in the new call.
    fn varies(&self, pair: &Pair, calls: [usize; 2]) -> Result<bool, &'static str> {
        let written = |side: usize| {
            let of = self.sides[side].checked.typed.fixed.get(&calls[side]);
            let of = of.map_or(&[][..], Vec::as_slice);
            Written::of_all(self.sides[side].scoped, of).ok_or(FAULT)
        };
        let (old, new) = (written(OLD)?, written(NEW)?);
        let defined = |side: usize, of: &Written| self.sides[side].definitions(&of.named);
        Ok(old.text != new.text
            || old.variable && pair.varied
            || defined(OLD, &old) != defined(NEW, &new))
    }

    /// The bits that the model keeps in the bodies of the `fn` in this body, or in all of it, where
    /// no state is. Whether it has computed them, the engine does not know.
    fn without_state(&mut self, codes: [usize; 2], all: bool) -> Result<(), &'static str> {
        let mut todo = vec![(codes, all)];
        let mut seen = HashSet::new();
        while let Some((codes, all)) = todo.pop() {
            if !seen.insert((codes, all)) {
                continue;
            }
            let here = self.sides[OLD].scoped;
            let old = match self.body(OLD, codes[OLD]) {
                Ok(old) => old,
                // Only a bit in it asks for a place.
                Err(_) => {
                    let of = self.expressions(OLD, codes[OLD]);
                    match of.into_iter().any(|node| self.has_bits(node)) {
                        true => return Err(FAULT),
                        false => continue,
                    }
                }
            };
            for (&node, place) in &old.places {
                let role = &here.roles[node];
                if let Role::ForEach { key: Some(key), .. } = role
                    && self.has_bits(*key)
                {
                    return Err(FAULT);
                }
                if matches!(role, Role::Bare { defop, .. } if self.bits[*defop]) {
                    self.doubtful = true;
                }
                if !(all || place.in_fn) {
                    continue;
                }
                if matches!(role, Role::Call { defop, .. } if self.bits[*defop]) {
                    self.doubtful = true;
                }
                if self.is_of_an_xfade(node) {
                    return Err(FAULT);
                }
                let found = if place.part == Part::Branch && !self.is_of_a_match(node) {
                    self.found_branch_of(codes, node)
                } else if let Role::ForEach { .. } = role {
                    self.matches(codes).map(|of| of.get(&node).copied())
                } else {
                    continue;
                };
                let Some(found) = found.map_err(|_| FAULT)? else {
                    self.doubtful = true;
                    continue;
                };
                let new = self.body(NEW, codes[NEW]).map_err(|_| FAULT)?;
                if !all && !new.places[&found].in_fn {
                    return Err(FAULT);
                }
                if let Role::ForEach { .. } = role {
                    match self.sides[NEW].scoped.roles[found] {
                        Role::ForEach { .. } => todo.push(([node, found], true)),
                        _ => return Err(FAULT),
                    }
                }
            }
        }
        Ok(())
    }

    fn has_bits(&self, node: usize) -> bool {
        let here = self.sides[OLD].scoped;
        let mut roles = here.roles[node..here.ends[node]].iter();
        roles.any(|role| match role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => self.bits[*defop],
            role => has_a_bit(role),
        })
    }

    fn is_of_a_match(&self, node: usize) -> bool {
        let role = &self.sides[OLD].scoped.roles[node];
        matches!(role, Role::Branch { fade: None, .. })
    }

    /// Whether it is a branch of an `xfade`: which place its bit has, no rule says (NR-60).
    fn is_of_an_xfade(&self, node: usize) -> bool {
        let role = &self.sides[OLD].scoped.roles[node];
        matches!(role, Role::Branch { fade: Some(_), .. })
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
    /// Whether any state is in this instance or in one that is called from there.
    fn has_state(&self, instance: usize) -> bool {
        self.elements
            .get(&instance)
            .is_some_and(|of| of.iter().any(Option::is_some))
            || self.has_state_but(instance, &[])
    }

    /// The same for all but the elements of this instance and the cells of these names.
    fn has_state_but(&self, instance: usize, names: &[usize]) -> bool {
        let mut todo = vec![instance];
        while let Some(instance) = todo.pop() {
            let range = (instance, 0)..=(instance, usize::MAX);
            let mut values = self.values.range(range.clone());
            if values.any(|(at, of)| of.active.contains(&true) && !names.contains(&at.1))
                || (self.counts.range(range.clone())).any(|(_, of)| of.iter().any(|&n| n > 0))
                || (self.fades.range(range.clone())).any(|(_, of)| of.iter().any(Fading::is_any))
                || self.retained.range(range.clone()).next().is_some()
                || (self.branches.range(range)).any(|(_, of)| of.iter().any(|bit| bit.known))
            {
                return true;
            }
            for (_, callee) in self.calls(instance) {
                if self
                    .elements
                    .get(&callee)
                    .is_some_and(|of| of.iter().any(Option::is_some))
                {
                    return true;
                }
                todo.push(callee);
            }
        }
        false
    }

    /// The active lanes in which the body of this `every-when` runs because a swap has changed it
    /// (EVERY-16); it does so once.
    pub(super) fn runs_after_a_swap(
        &mut self,
        (instance, node): Key,
        active: &[bool],
    ) -> Result<Vec<bool>, &'static str> {
        let none = vec![false; active.len()];
        let Some(forced) = self.forced.get_mut(&node) else {
            return Ok(none);
        };
        let waits = |lane: usize| forced.lanes.get(lane) == Some(&true);
        let on = (0..active.len()).filter(|&lane| active[lane]);
        // To the model, another call of the operator is the one that waits, too.
        if forced.instance != instance || forced.called && on.clone().any(|lane| !waits(lane)) {
            return Err(FAULT);
        }
        let runs: Vec<bool> = (0..active.len()).map(|k| active[k] && waits(k)).collect();
        for (waits, &runs) in forced.lanes.iter_mut().zip(&runs) {
            *waits &= !runs;
        }
        if !forced.lanes.contains(&true) {
            self.forced.remove(&node);
        }
        Ok(runs)
    }
}
