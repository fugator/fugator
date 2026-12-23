//! What a swap finds again in a pair of bodies: the names (SWAP-08, SWAP-10), the forms with state
//! and the branches (SWAP-18 to SWAP-20), and the calls of operators and the `for-each` (SWAP-04 to
//! SWAP-06).
//!
//! What only a number tells apart goes in four steps: first what lies in the same form around it, with
//! the same code and then in its order, and then what is left, again with the same code and then in its
//! order. Each pair can tell that more lies in the same form, and so the first two steps go on from it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::rc::Rc;

use super::body::{Body, Part, Spot};
use super::code::Code;
use super::slower::Slower;
use super::{NEW, OLD, Side};
use crate::part::FAULT;
use crate::scope::{Role, Target};

/// The forms whose state a spot may fail to tell apart (SWAP-20).
const HOLDING: [&str; 9] = [
    "let",
    "if",
    "when",
    "match",
    "xfade",
    "prev",
    "every-when",
    "pulse-every",
    "retain",
];

/// The forms with branches: these are also forms of their own where they are the whole value of a
/// binding.
const PARTING: [&str; 3] = ["if", "match", "xfade"];

/// What a form is to the ones it may be taken for (SWAP-19).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Kind<'v> {
    Branch,
    /// A `let` that binds this name, and whether that has a cell.
    Let(&'v str, bool),
    /// A form with this head; that of a `when` is the `if` it stands for.
    Form(&'v str),
}

/// The binding in whose expression something stands, as the new version has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bound<'v> {
    Nowhere,
    At(Spot<'v>),
    /// The new version has none for it.
    Lost,
}

/// Which names of a version have a cell: a `prev` reads it, and not only a `readback`.
pub(super) fn cells(side: Side<'_>) -> HashSet<usize> {
    let roles = side.scoped.roles.iter();
    let read = roles.filter_map(|role| match role {
        Role::Prev {
            target: Target::Name(used),
            delay: None,
            ..
        } => Some(side.scoped.uses[*used].binding),
        _ => None,
    });
    read.collect()
}

/// One version of a swap with what is gathered of it once.
pub(super) struct Version<'v> {
    pub(super) side: Side<'v>,
    pub(super) code: Code,
    /// The bindings of each form.
    pub(super) forms: HashMap<usize, Vec<usize>>,
    /// Which bindings have a cell.
    pub(super) cells: HashSet<usize>,
    /// Of each operator, whether it has state or reads the context of its call.
    pub(super) stateful: Vec<bool>,
    /// What its `every-when` run.
    pub(super) run: Slower,
}

impl<'v> Version<'v> {
    /// The binding of this name at this form.
    pub(super) fn binding(&self, form: usize, name: &str, by_module: bool) -> Option<usize> {
        let mut of = self.forms.get(&form)?.iter().copied();
        of.find(|&k| {
            self.side
                .local(self.side.scoped.bindings[k].name, by_module)
                == name
        })
    }

    /// The head of the form at this node: an `every` is an `every-when` over a `pulse-every`
    /// (REWRITE-02).
    fn head(&self, node: usize) -> Option<&'v str> {
        match &self.side.scoped.roles[node] {
            Role::Pulse(_) => Some("pulse-every"),
            _ if self.side.is_an_every(node) => Some("every-when"),
            _ => self.side.tree.head(node),
        }
    }

    /// The same, as SWAP-19 tells the forms apart: a `when` is an `if`, and a `prev` that reads the cell of
    /// a name holds nothing of its own.
    fn sort(&self, node: usize) -> Option<&'v str> {
        match self.side.scoped.roles[node] {
            Role::Prev {
                target: Target::Name(_),
                delay: None,
                ..
            } => None,
            _ => match self.head(node) {
                Some("when") => Some("if"),
                head => head,
            },
        }
    }

    /// The form at this place whose state a spot may fail to tell.
    fn holds(&self, node: usize) -> bool {
        self.head(node).is_some_and(|head| HOLDING.contains(&head))
    }

    /// Whether the call, the bare name of an operator or the `for-each` at this node can have state, and
    /// its operator; none where another form stands there. The call of a method is none (IFACE-11).
    fn operator(&self, node: usize) -> Option<(bool, u32)> {
        match self.side.scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let is_a_method = self.side.scoped.defops[defop].method.is_some();
                (!is_a_method).then(|| (self.stateful[defop], self.code.head(self.side.tree, node)))
            }
            Role::ForEach { .. } => Some((true, self.code.head(self.side.tree, node))),
            _ => None,
        }
    }

    /// The kinds of the form at this place: a branch, a `let` for each name, another form.
    fn kinds(&self, body: &Body<'v>, place: usize, by_module: bool) -> Vec<Kind<'v>> {
        let place = body.places[place];
        let mut out = Vec::new();
        if place.part == Part::Branch {
            out.push(Kind::Branch);
        }
        match self.sort(place.node) {
            Some("let") => {
                let bound = self.forms.get(&place.node).into_iter().flatten();
                out.extend(bound.filter_map(|&k| {
                    let name = self.side.scoped.bindings[k].name;
                    let name = self.side.local(name, by_module);
                    (name != "_").then(|| Kind::Let(name, self.cells.contains(&k)))
                }));
            }
            Some(head) if HOLDING.contains(&head) => {
                // SWAP-18 names the cell of the whole value of a binding, but not its branches.
                if place.part != Part::Value || PARTING.contains(&head) {
                    out.push(Kind::Form(head));
                }
            }
            _ => {}
        }
        out
    }
}

/// A form or a branch in a body.
struct Form<'v> {
    key: (Kind<'v>, usize, Bound<'v>),
    place: usize,
    code: u32,
}

/// A call of an operator, its bare name or a `for-each` in a body.
struct Call<'v> {
    bound: Bound<'v>,
    /// Whether it can have state, and its operator.
    of: (bool, u32),
    /// The form around it that no spot tells from another one.
    around: Around,
    code: u32,
    node: usize,
}

/// The form of the new version around something, one that no spot tells from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Around {
    Nothing,
    Form(usize),
    /// The new version has none for it.
    Lost,
}

/// What is paired of two lists.
struct Pairs {
    /// For each of the old ones the new one.
    to: Vec<Option<usize>>,
    taken: Vec<bool>,
}

impl Pairs {
    fn new(old: usize, new: usize) -> Pairs {
        Pairs {
            to: vec![None; old],
            taken: vec![false; new],
        }
    }

    /// Pairs of these what is left and has the same key on both sides, in their order, and gives the new
    /// pairs.
    fn step<K: Eq + Hash>(
        &mut self,
        [old, new]: [&[usize]; 2],
        key: impl Fn(usize, usize) -> K,
    ) -> Vec<[usize; 2]> {
        let mut there: HashMap<K, VecDeque<usize>> = HashMap::new();
        for &k in new.iter().filter(|&&k| !self.taken[k]) {
            there.entry(key(NEW, k)).or_default().push_back(k);
        }
        let mut out = Vec::new();
        for &k in old.iter().filter(|&&k| self.to[k].is_none()) {
            let other = there.get_mut(&key(OLD, k)).and_then(VecDeque::pop_front);
            out.extend(other.map(|other| [k, other]));
        }
        for &[k, other] in &out {
            self.to[k] = Some(other);
            self.taken[other] = true;
        }
        out
    }
}

/// The forms of two bodies, and for each place the innermost of those around it that no spot tells from
/// another one.
struct Forms<'v> {
    all: [Vec<Form<'v>>; 2],
    /// Of the places of such forms, which form that is.
    alike: [HashMap<usize, usize>; 2],
    around: [Vec<Option<usize>>; 2],
}

impl<'v> Forms<'v> {
    fn of(versions: [&Version<'v>; 2], bodies: [&Body<'v>; 2], all: [Vec<Form<'v>>; 2]) -> Self {
        let mut often: HashMap<_, [usize; 2]> = HashMap::new();
        for (side, of) in all.iter().enumerate() {
            for form in of {
                often.entry(form.key).or_default()[side] += 1;
            }
        }
        let is_alike = |form: &Form<'v>| often[&form.key].iter().any(|&count| count > 1);
        let alike = [OLD, NEW].map(|side| {
            let holds =
                |form: &Form<'v>| versions[side].holds(bodies[side].places[form.place].node);
            let forms = all[side].iter().enumerate();
            let alike = forms.filter(|(_, form)| is_alike(form) && holds(form));
            alike
                .map(|(k, form)| (form.place, k))
                .collect::<HashMap<_, _>>()
        });
        let around = [OLD, NEW].map(|side| {
            let mut out: Vec<Option<usize>> = Vec::new();
            for place in &bodies[side].places {
                let next = |around: usize| alike[side].get(&around).copied().or(out[around]);
                out.push(place.around.and_then(next));
            }
            out
        });
        Forms { all, alike, around }
    }

    /// Finds the forms again (SWAP-19, SWAP-20).
    fn pairs(&self) -> Pairs {
        let mut pairs = Pairs::new(self.all[OLD].len(), self.all[NEW].len());
        let inside = [OLD, NEW].map(|side| {
            let mut inside: HashMap<Option<usize>, Vec<usize>> = HashMap::new();
            for (k, form) in self.all[side].iter().enumerate() {
                let around = self.around[side][form.place];
                inside.entry(around).or_default().push(k);
            }
            inside
        });
        let all = [OLD, NEW].map(|side| (0..self.all[side].len()).collect::<Vec<_>>());
        let key = |same_code: bool| {
            move |side: usize, k: usize| {
                let form = &self.all[side][k];
                (form.key, same_code.then_some(form.code))
            }
        };
        let holds = |&[old, new]: &[usize; 2]| {
            [old, new]
                .into_iter()
                .enumerate()
                .all(|(side, k)| self.alike[side].get(&self.all[side][k].place) == Some(&k))
        };
        let mut todo = vec![[None, None]];
        for same_code in [None, Some(true), Some(false)] {
            if let Some(same_code) = same_code {
                let found = pairs.step(all.each_ref().map(Vec::as_slice), key(same_code));
                todo.extend(found.into_iter().filter(holds).map(|of| of.map(Some)));
            }
            while let Some(around) = todo.pop() {
                let inside = |side: usize| inside[side].get(&around[side]).map_or(&[][..], |of| of);
                for same_code in [true, false] {
                    let found = pairs.step([inside(OLD), inside(NEW)], key(same_code));
                    todo.extend(found.into_iter().filter(holds).map(|of| of.map(Some)));
                }
            }
        }
        pairs
    }
}

/// A body of the old version and the one of the new version that the swap finds for it, with what it
/// finds in them.
pub(super) struct Found<'v> {
    pub(super) bodies: [Rc<Body<'v>>; 2],
    /// The place in the new body of each form and each branch of the old one.
    forms: HashMap<(usize, Kind<'v>), usize>,
    /// The node of each call and each `for-each` that is found again, and that of the new one.
    pub(super) calls: HashMap<usize, usize>,
    by_module: bool,
}

impl<'v> Found<'v> {
    pub(super) fn new(
        versions: [&Version<'v>; 2],
        bodies: [Rc<Body<'v>>; 2],
        by_module: bool,
    ) -> Result<Found<'v>, &'static str> {
        let mut out = Found {
            bodies,
            forms: HashMap::new(),
            calls: HashMap::new(),
            by_module,
        };
        let mut all = [Vec::new(), Vec::new()];
        for side in [OLD, NEW] {
            let body = &out.bodies[side];
            for (k, place) in body.places.iter().enumerate() {
                let kinds = versions[side].kinds(body, k, by_module);
                if kinds.is_empty() {
                    continue;
                }
                let bound = out.bound(side, place.bound)?;
                all[side].extend(kinds.into_iter().map(|kind| Form {
                    key: (kind, place.branches, bound),
                    place: k,
                    code: versions[side].code.of_a_form(place.node),
                }));
            }
        }
        let forms = Forms::of(versions, out.bodies.each_ref().map(|body| &**body), all);
        let pairs = forms.pairs();
        for (form, to) in forms.all[OLD].iter().zip(&pairs.to) {
            if let Some(to) = *to {
                let there = forms.all[NEW][to].place;
                out.forms.insert((form.place, form.key.0), there);
            }
        }
        out.calls = out.found_calls(versions, &forms, &pairs)?;
        Ok(out)
    }

    /// The spot in the new body of a name that the old one binds at this spot: the same, or that of the
    /// same name where each body binds it once (SWAP-08, SWAP-10).
    fn spot(&self, spot: Spot<'v>) -> Result<Option<Spot<'v>>, &'static str> {
        let [old, new] = &self.bodies;
        if !new.binders(spot).is_empty() {
            return Ok(Some(spot));
        }
        // To the model the name of an operator is bound where its parameters are.
        if old.is_of(spot.name) || new.is_of(spot.name) {
            return Err(FAULT);
        }
        Ok(old.only(spot.name).and(new.only(spot.name)))
    }

    /// The binding around something, as the new body has it.
    fn bound(&self, side: usize, bound: Option<Spot<'v>>) -> Result<Bound<'v>, &'static str> {
        Ok(match bound {
            None => Bound::Nowhere,
            Some(spot) if side == NEW => Bound::At(spot),
            Some(spot) => self.spot(spot)?.map_or(Bound::Lost, Bound::At),
        })
    }

    /// The calls with the ones that the swap finds for them (SWAP-04 to SWAP-06).
    fn found_calls(
        &self,
        versions: [&Version<'v>; 2],
        forms: &Forms<'v>,
        pairs: &Pairs,
    ) -> Result<HashMap<usize, usize>, &'static str> {
        let mut calls = [Vec::new(), Vec::new()];
        for side in [OLD, NEW] {
            let version = versions[side];
            for (k, place) in self.bodies[side].places.iter().enumerate() {
                let Some(of) = version.operator(place.node) else {
                    continue;
                };
                calls[side].push(Call {
                    bound: self.bound(side, place.bound)?,
                    of,
                    around: match (forms.around[side][k], side) {
                        (None, _) => Around::Nothing,
                        (Some(form), NEW) => Around::Form(form),
                        (Some(form), _) => pairs.to[form].map_or(Around::Lost, Around::Form),
                    },
                    code: version.code.masked[place.node],
                    node: place.node,
                });
            }
        }
        let mut pairs = Pairs::new(calls[OLD].len(), calls[NEW].len());
        let all = [OLD, NEW].map(|side| (0..calls[side].len()).collect::<Vec<_>>());
        let all = all.each_ref().map(Vec::as_slice);
        for (same_form, same_code) in [(true, true), (true, false), (false, true), (false, false)] {
            pairs.step(all, |side, k| {
                let call = &calls[side][k];
                let around = same_form.then_some(call.around);
                (call.bound, call.of, around, same_code.then_some(call.code))
            });
        }
        // SWAP-06: one is left on each side at a binding.
        let mut left: HashMap<_, [Vec<usize>; 2]> = HashMap::new();
        for (side, of) in calls.iter().enumerate() {
            for (k, call) in of.iter().enumerate() {
                let is_paired = match side {
                    OLD => pairs.to[k].is_some(),
                    _ => pairs.taken[k],
                };
                if !is_paired && call.bound != Bound::Nowhere {
                    left.entry((call.bound, call.of.0)).or_default()[side].push(k);
                }
            }
        }
        for [old, new] in left.into_values() {
            if let ([old], [new]) = (&old[..], &new[..]) {
                pairs.to[*old] = Some(*new);
            }
        }
        let found = calls[OLD].iter().zip(&pairs.to);
        Ok(found
            .filter_map(|(call, to)| Some((call.node, calls[NEW][(*to)?].node)))
            .collect())
    }

    /// The place in the new body where the cell of a name goes that the form at this place binds.
    pub(super) fn name(
        &self,
        old: &Version<'v>,
        place: usize,
        name: &'v str,
    ) -> Result<Option<usize>, &'static str> {
        let here = self.bodies[OLD].places[place];
        let spot = here.spot(name);
        if let Some(found) = self.spot(spot)?
            && let ([_], &[there]) = (
                self.bodies[OLD].binders(spot),
                self.bodies[NEW].binders(found),
            )
        {
            return Ok(Some(there));
        }
        if old.head(here.node) == Some("let") {
            let binding = old.binding(here.node, name, self.by_module);
            let has_a_cell = binding.is_some_and(|k| old.cells.contains(&k));
            return Ok(self.form(place, Kind::Let(name, has_a_cell)));
        }
        // A pattern binds its names at its branch.
        let there = self.form(place, Kind::Branch);
        Ok(there.filter(|there| {
            let new = &self.bodies[NEW];
            new.binders(new.places[*there].spot(name)).contains(there)
        }))
    }

    /// The place in the new body of the form or the branch at this place.
    pub(super) fn form(&self, place: usize, kind: Kind<'v>) -> Option<usize> {
        self.forms.get(&(place, kind)).copied()
    }

    /// The place in the new body where the state of the form at this place goes that has no name: with
    /// the binding whose whole value it is (SWAP-18), or that of the form that is the same.
    pub(super) fn state(
        &self,
        versions: [&Version<'v>; 2],
        place: usize,
    ) -> Result<Option<usize>, &'static str> {
        let here = self.bodies[OLD].places[place];
        let Some(sort) = versions[OLD].sort(here.node) else {
            return Err(FAULT);
        };
        let (Part::Value, Some(bound), Some(around)) = (here.part, here.bound, here.around) else {
            return Ok(self.form(place, Kind::Form(sort)));
        };
        let new = &self.bodies[NEW];
        let there = self.name(versions[OLD], around, bound.name)?;
        let value = there.and_then(|there| new.value(new.places[there].node, bound.name));
        let there = value.filter(|&value| versions[NEW].sort(value) == Some(sort));
        Ok(there.and_then(|value| new.place_of(value)))
    }
}
