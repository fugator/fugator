//! What a swap finds again in a pair of bodies: the names (SWAP-08, SWAP-10), the forms with state
//! and the branches (SWAP-18 to SWAP-20), and the calls of operators and the `for-each` (SWAP-04 to
//! SWAP-06).
//!
//! What only a number tells apart goes in four steps: first what lies in the same form around it, with
//! the same text and then in its order, and then what is left, again with the same text and then in its
//! order ([`alike`]). Each pair can tell that more lies in the same form, and so the first two steps go on
//! from it.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use std::sync::Arc as Rc;
use std::sync::Arc;

use super::alike::{self, Pairs, Unnamed};
use super::body::{Body, Names, Part, Spot};
use super::code::{Code, Codes};
use super::handed::Handed;
use super::slower::Slower;
use super::structure::{self, Origins, Sure};
use super::{NEW, OLD, Side, SideOf, bindings_of_forms, has_a_cell, reaching};
use crate::part::FAULT;
use crate::read::{is_of_a_hold, is_of_a_try};
use crate::scope::{Role, Target};
use crate::stateful::Stateful;

/// The forms whose state a spot may fail to tell apart (SWAP-20), beside the operators with state of the
/// library.
const HOLDING: [&str; 12] = [
    "let",
    "if",
    "when",
    "match",
    "xfade",
    "prev",
    "every-when",
    "pulse-every",
    "retain",
    "states",
    "playhead",
    "passed?",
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
    /// A form at whose head stands a name of the program, whatever else has that name.
    Call(&'v str),
}

/// The binding in whose expression something stands, as the new version has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bound<'v> {
    Nowhere,
    At(Spot<'v>),
    /// The new version has none for it.
    Lost,
}

/// Which names of a version have a cell: a `prev` reads it, or a `readback`, which looks back like one, or a
/// sequence holds it (STEP-22). Any other is computed anew in each tick, and so it is nothing to take over
/// (SWAP-12).
fn cells(side: Side<'_>, held: &HashSet<usize>) -> HashSet<usize> {
    let bindings = side.scoped.bindings.iter().enumerate();
    bindings
        .filter(|(_, of)| of.looked || held.contains(&of.name))
        .map(|(k, _)| k)
        .collect()
}

/// One version of a swap, with its code as one body of it is compared with another (SWAP-46).
#[derive(Clone)]
pub(super) struct VersionOf<'v, 't> {
    pub(super) told: Rc<Told<'v, 't>>,
    pub(super) code: Arc<Code>,
    /// Its code for the calls that are left when those of what wandered are found, where that is another one (SWAP-71).
    pub(super) left: Option<Arc<Code>>,
    /// The number of its code: 0 where that is as it is written.
    pub(super) number: usize,
}

/// The same, with a text that lives no longer than it.
pub(super) type Version<'v> = VersionOf<'v, 'v>;

impl<'v, 't> Deref for VersionOf<'v, 't> {
    type Target = Told<'v, 't>;

    fn deref(&self) -> &Told<'v, 't> {
        &self.told
    }
}

/// What is gathered of a version once.
pub(super) struct Told<'v, 't> {
    pub(super) side: SideOf<'v, 't>,
    pub(super) tables: Arc<Tables>,
    /// Where its functions go.
    pub(super) handed: Handed,
    /// Where its names get their values.
    pub(super) origins: Origins<'v>,
    /// Of each node, whether a literal there is of structure; only where it matters.
    pub(super) sure: OnceCell<Vec<Sure>>,
}

impl Deref for Told<'_, '_> {
    type Target = Tables;

    fn deref(&self) -> &Tables {
        &self.tables
    }
}

/// What of that lasts for all islands.
pub(super) struct Tables {
    /// The bindings of each form.
    pub(super) forms: HashMap<usize, Vec<usize>>,
    /// Which bindings have a cell.
    pub(super) cells: HashSet<usize>,
    /// The leaves of the names that a sequence holds.
    pub(super) held: HashSet<usize>,
    /// The steps in which a sequence can stand or before which it can, and what it asks: all but the forms through
    /// which it goes.
    pub(super) steps: HashSet<usize>,
    /// Of each operator, whether it has state or reads the context of its call.
    pub(super) stateful: Vec<bool>,
    /// What its `every-when` run.
    pub(super) run: Slower,
    /// From where to where its names go.
    pub(super) names: Arc<structure::Names>,
}

impl Tables {
    /// Those of a version that is read in this way.
    pub(super) fn of(side: Side<'_>) -> Tables {
        let all = side.scoped.sequences.all.iter().flat_map(|of| &of.steps);
        let held = all.flat_map(|&(step, _)| side.scoped.sequences.names(step));
        let held = held.map(|&(leaf, _)| leaf).collect();
        Tables {
            forms: bindings_of_forms(side),
            cells: cells(side, &held),
            held,
            steps: side.steps(),
            stateful: reaching(side.scoped, has_a_cell),
            run: Slower::of(side),
            names: Arc::new(structure::Names::of(side)),
        }
    }
}

impl<'t> VersionOf<'_, 't> {
    /// Of each node, whether a literal there is of structure.
    pub(super) fn structure(&self) -> &[Sure] {
        self.sure.get_or_init(|| structure::of(&self.origins))
    }

    /// Where the way from a name to what gives it its value begins: its first use.
    pub(super) fn reads(&self, binding: usize) -> usize {
        let of = &self.side.scoped.bindings[binding];
        self.origins.first_use(binding).unwrap_or(of.expression)
    }

    /// Whether the pool that this form or another expression gives lies on the GPU: as the text shows it, else as every
    /// pool that the program makes does.
    pub(super) fn lies_there(&self, node: usize) -> bool {
        match self.side.scoped.roles[node] {
            Role::Pool { kind, .. } => kind.on_the_gpu,
            _ => self.side.checked.lies_there.all_pools,
        }
    }

    /// The same, but none where the program makes pools on both sides, or where it hangs on a hole.
    pub(super) fn is_surely_there(&self, node: usize) -> Option<bool> {
        let told = &self.side.checked.lies_there;
        let is_a_pool = matches!(self.side.scoped.roles[node], Role::Pool { .. });
        let is_open = told.unsure.contains(&node) || !is_a_pool && told.are_apart;
        (!is_open).then(|| self.lies_there(node))
    }

    /// The binding of this name at this form.
    pub(super) fn binding(&self, form: usize, name: &str) -> Option<usize> {
        let mut of = self.forms.get(&form)?.iter().copied();
        of.find(|&k| self.side.local(self.side.scoped.bindings[k].name) == name)
    }

    /// The head of the form at this node: an `every` is an `every-when` over a `pulse-every`
    /// (REWRITE-02).
    fn head(&self, node: usize) -> Option<&'t str> {
        match &self.side.scoped.roles[node] {
            Role::Pulse { .. } => Some("pulse-every"),
            _ if self.side.is_an_every(node) => Some("every-when"),
            _ => self.side.tree.head(node),
        }
    }

    /// The kind of the form at this node, as SWAP-19 tells the forms apart: a `when` is an `if`, a `prev` that reads
    /// the cell of a name holds nothing of its own, and what has no head goes by its bracket.
    fn sort(&self, node: usize) -> Option<Kind<'t>> {
        match self.side.scoped.roles[node] {
            Role::Prev {
                target: Target::Name(_),
                delay: None,
                ..
            } => None,
            Role::Call { .. } | Role::Apply(_) => self.side.tree.head(node).map(Kind::Call),
            _ => match self.head(node) {
                Some("when") => Some(Kind::Form("if")),
                Some(head) => Some(Kind::Form(head)),
                None => self.side.tree.bracket(node).map(Kind::Form),
            },
        }
    }

    /// The form at this place whose state a spot may fail to tell.
    fn holds(&self, node: usize) -> bool {
        let holds = |head| HOLDING.contains(&head) || Stateful::of(head).is_some();
        self.head(node).is_some_and(holds)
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
    fn kinds(&self, body: &Body<'t>, place: usize) -> Vec<Kind<'t>> {
        let (place, led) = (body.places[place], body.led());
        let mut out = Vec::new();
        if place.part == Part::Branch {
            out.push(Kind::Branch);
        }
        if place.is_a_step || place.is_led {
            return out;
        }
        match self.sort(place.node) {
            Some(Kind::Form("let")) => {
                let bound = self.forms.get(&place.node).into_iter().flatten();
                let bound = bound.filter(|k| !led.names.contains(k));
                out.extend(bound.filter_map(|&k| {
                    let name = self.side.scoped.bindings[k].name;
                    let name = self.side.local(name);
                    (name != "_").then(|| Kind::Let(name, self.cells.contains(&k)))
                }));
            }
            Some(_) if led.prevs.contains(&place.node) => {}
            // Also what holds nothing: where the way from a literal leads on, no rule says which form of
            // those that are alike the swap finds, and the model stops there.
            Some(kind) => {
                // SWAP-18 names the cell of the whole value of a binding, but not its branches.
                let is_parting = matches!(kind, Kind::Form(head) if PARTING.contains(&head));
                if place.part != Part::Value || is_parting {
                    out.push(kind);
                }
            }
            None => {}
        }
        out
    }
}

/// A form or a branch in a body, beside its [`Unnamed`].
struct Form<'v> {
    kind: Kind<'v>,
    place: usize,
}

/// A call of an operator, its bare name or a `for-each` in a body, beside its [`Unnamed`].
struct Call<'v> {
    bound: Bound<'v>,
    /// Whether it can have state.
    is_stateful: bool,
    /// The form around it that no spot tells from another one.
    around: Around,
}

/// Numbers for what tells forms or calls apart.
fn number<K: std::hash::Hash + Eq>(numbers: &mut HashMap<K, usize>, of: K) -> usize {
    let next = numbers.len();
    *numbers.entry(of).or_insert(next)
}

/// The form of the new version around something, one that no spot tells from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Around {
    Nothing,
    Form(usize),
    /// The new version has none for it.
    Lost,
}

/// The forms of two bodies, and for each place the innermost of those around it that no spot tells from
/// another one.
struct Forms<'v> {
    all: [Vec<Form<'v>>; 2],
    unnamed: [Vec<Unnamed>; 2],
    /// Of the places of such forms, which form that is.
    alike: [HashMap<usize, usize>; 2],
    around: [Vec<Option<usize>>; 2],
}

impl<'v> Forms<'v> {
    fn of(
        versions: [&VersionOf<'_, 'v>; 2],
        bodies: [&Body<'v>; 2],
        all: [Vec<Form<'v>>; 2],
        unnamed: [Vec<Unnamed>; 2],
    ) -> Self {
        let mut often: HashMap<usize, [usize; 2]> = HashMap::new();
        for (side, of) in unnamed.iter().enumerate() {
            for form in of {
                often.entry(form.class).or_default()[side] += 1;
            }
        }
        let alike = [OLD, NEW].map(|side| {
            let holds =
                |form: &Form<'v>| versions[side].holds(bodies[side].places[form.place].node);
            let is_alike = |k: usize| {
                often[&unnamed[side][k].class]
                    .iter()
                    .any(|&count| count > 1)
            };
            let forms = all[side].iter().enumerate();
            let alike = forms.filter(|&(k, form)| is_alike(k) && holds(form));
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
        Forms {
            all,
            unnamed,
            alike,
            around,
        }
    }

    /// Finds the forms again (SWAP-19, SWAP-20).
    fn pairs(
        &self,
        codes: &mut Codes,
        versions: [&VersionOf<'_, 'v>; 2],
        is_between: bool,
    ) -> Result<Pairs, &'static str> {
        let homes = [OLD, NEW].map(|side| {
            let all = self.all[side].iter();
            all.map(|form| self.around[side][form.place])
                .collect::<Vec<_>>()
        });
        let inside = homes.each_ref().map(|homes| {
            let mut inside: HashMap<Option<usize>, Vec<usize>> = HashMap::new();
            for (k, &around) in homes.iter().enumerate() {
                inside.entry(around).or_default().push(k);
            }
            inside
        });
        let at_home = |is_pair: &dyn Fn([usize; 2]) -> bool, [a, b]: [usize; 2]| match (
            homes[OLD][a],
            homes[NEW][b],
        ) {
            (None, None) => true,
            (Some(a), Some(b)) => is_pair([a, b]),
            _ => false,
        };
        let unnamed = self.unnamed.each_ref().map(Vec::as_slice);
        alike::paired(codes, versions, is_between, unnamed, at_home, |texts| {
            self.by(texts, &inside)
        })
    }

    /// Pairs the forms by these texts.
    fn by(&self, texts: [&[u32]; 2], inside: &[HashMap<Option<usize>, Vec<usize>>; 2]) -> Pairs {
        let mut pairs = Pairs::new(self.all[OLD].len(), self.all[NEW].len());
        let all = [OLD, NEW].map(|side| (0..self.all[side].len()).collect::<Vec<_>>());
        let key = |same_text: bool| {
            move |side: usize, k: usize| {
                let class = self.unnamed[side][k].class;
                (class, same_text.then_some(texts[side][k]))
            }
        };
        let holds = |&[old, new]: &[usize; 2]| {
            [old, new]
                .into_iter()
                .enumerate()
                .all(|(side, k)| self.alike[side].get(&self.all[side][k].place) == Some(&k))
        };
        let mut todo = vec![[None, None]];
        for same_text in [None, Some(true), Some(false)] {
            if let Some(same_text) = same_text {
                let found = pairs.step(all.each_ref().map(Vec::as_slice), key(same_text));
                todo.extend(found.into_iter().filter(holds).map(|of| of.map(Some)));
            }
            while let Some(around) = todo.pop() {
                let inside = |side: usize| inside[side].get(&around[side]).map_or(&[][..], |of| of);
                for same_text in [true, false] {
                    let found = pairs.step([inside(OLD), inside(NEW)], key(same_text));
                    todo.extend(found.into_iter().filter(holds).map(|of| of.map(Some)));
                }
            }
        }
        pairs
    }
}

/// The two expressions that a hint names, whose bodies are a pair (SWAP-37).
#[derive(Clone, Copy)]
pub(super) struct Given {
    pub(super) nodes: [usize; 2],
    /// They are the values of two bindings.
    pub(super) are_values: bool,
}

/// A body of the old version and the one of the new version that the swap finds for it, with what it
/// finds in them.
pub(super) struct Found<'v> {
    pub(super) bodies: [Arc<Body<'v>>; 2],
    /// The place in the new body of each form and each branch of the old one; or why that is open, which
    /// matters only where one is asked for.
    forms: Result<HashMap<(usize, Kind<'v>), usize>, &'static str>,
    /// The node of each call and each `for-each` that is found again, and that of the new one.
    calls: Result<HashMap<usize, usize>, &'static str>,
    /// The place in the new body of each `hold-when` and each `try` with `:hold` of the old one (SWAP-53).
    holds: Result<HashMap<usize, usize>, &'static str>,
    given: Option<Given>,
}

impl<'v> Found<'v> {
    /// `is_between` where the bodies are what lies between the steps in which a sequence can stand.
    pub(super) fn new(
        codes: &mut Codes,
        versions: [&VersionOf<'_, 'v>; 2],
        bodies: [Arc<Body<'v>>; 2],
        given: Option<Given>,
        is_between: bool,
    ) -> Found<'v> {
        let mut out = Found {
            bodies,
            forms: Err(FAULT),
            calls: Err(FAULT),
            holds: Err(FAULT),
            given,
        };
        out.holds = out.found_holds(codes, versions, is_between);
        let forms = match out.forms_inside(codes, versions, is_between) {
            Ok(forms) => forms,
            Err(reason) => {
                (out.forms, out.calls) = (Err(reason), Err(reason));
                return out;
            }
        };
        let pairs = forms.pairs(codes, versions, is_between);
        // No instance of a call lies there: a sequence computes each expression in one of its own.
        if !is_between {
            out.calls = match &pairs {
                Ok(pairs) => out.found_calls(codes, versions, &forms, pairs),
                Err(reason) => Err(reason),
            };
        }
        out.forms = pairs.map(|pairs| {
            let pairs = forms.all[OLD].iter().zip(&pairs.to);
            let pairs = pairs.filter_map(|(form, to)| Some((form, forms.all[NEW][(*to)?].place)));
            pairs
                .map(|(form, there)| ((form.place, form.kind), there))
                .collect()
        });
        out
    }

    /// The forms of both bodies, and what tells one from another.
    fn forms_inside(
        &self,
        codes: &mut Codes,
        versions: [&VersionOf<'_, 'v>; 2],
        is_between: bool,
    ) -> Result<Forms<'v>, &'static str> {
        let (mut all, mut unnamed) = ([Vec::new(), Vec::new()], [Vec::new(), Vec::new()]);
        let mut classes = HashMap::new();
        for side in [OLD, NEW] {
            let version = versions[side];
            for (k, place) in self.bodies[side].inside() {
                let kinds = version.kinds(&self.bodies[side], k);
                if kinds.is_empty() {
                    continue;
                }
                let bound = self.bound(side, place.bound)?;
                let node = place.node;
                let code = &version.code;
                let masked = match is_between && !version.steps.is_empty() {
                    true => &code.between,
                    false => &code.masked,
                };
                let masked = match place.is_led {
                    true => codes.word("_"),
                    false => codes.of_a_form(version.side, node, |node| masked[node]),
                };
                for kind in kinds {
                    all[side].push(Form { kind, place: k });
                    unnamed[side].push(Unnamed {
                        node,
                        class: number(&mut classes, (kind, place.branches, bound)),
                        masked,
                    });
                }
            }
        }
        let bodies = self.bodies.each_ref().map(|body| &**body);
        Ok(Forms::of(versions, bodies, all, unnamed))
    }

    /// The `hold-when` and the `try` with `:hold` with the ones that the swap finds for them: at the same place the one that
    /// is unchanged, then the next one, however many others stand around it (SWAP-53).
    fn found_holds(
        &self,
        codes: &mut Codes,
        versions: [&VersionOf<'_, 'v>; 2],
        is_between: bool,
    ) -> Result<HashMap<usize, usize>, &'static str> {
        let (mut places, mut unnamed) = ([Vec::new(), Vec::new()], [Vec::new(), Vec::new()]);
        let mut classes = HashMap::new();
        for side in [OLD, NEW] {
            let (body, version) = (&self.bodies[side], versions[side]);
            let masked = match is_between && !version.steps.is_empty() {
                true => &version.code.between,
                false => &version.code.masked,
            };
            for &(k, name) in &body.holds {
                let place = &body.places[k];
                if place.is_a_step || place.is_led {
                    continue;
                }
                places[side].push(k);
                unnamed[side].push(Unnamed {
                    node: place.node,
                    class: number(&mut classes, (is_of_a_try(name), place.seen)),
                    masked: codes.of_a_form(version.side, place.node, |node| masked[node]),
                });
            }
        }
        if unnamed.iter().any(Vec::is_empty) {
            return Ok(HashMap::new());
        }
        let lists = unnamed.each_ref().map(Vec::as_slice);
        let stand_alike = |_: &dyn Fn([usize; 2]) -> bool, _: [usize; 2]| true;
        let pairs = alike::paired(codes, versions, is_between, lists, stand_alike, |texts| {
            let mut pairs = Pairs::new(places[OLD].len(), places[NEW].len());
            let all = places
                .each_ref()
                .map(|of| (0..of.len()).collect::<Vec<_>>());
            for same_text in [true, false] {
                pairs.step(all.each_ref().map(Vec::as_slice), |side, k| {
                    let text = same_text.then_some(texts[side][k]);
                    (unnamed[side][k].class, text)
                });
            }
            pairs
        })?;
        let pairs = places[OLD].iter().zip(&pairs.to);
        let pairs = pairs.filter_map(|(&place, to)| Some((place, places[NEW][(*to)?])));
        Ok(pairs.collect())
    }

    /// The spot in the new body of a name that the old one binds at this spot: the same, or that of the
    /// same name where each body binds it once (SWAP-08, SWAP-10). Of the names with a cell alone or of
    /// all.
    fn spot(&self, spot: Spot<'v>, of: Names) -> Result<Option<Spot<'v>>, &'static str> {
        let [old, new] = &self.bodies;
        if !new.binders(spot, of).is_empty() {
            return Ok(Some(spot));
        }
        // To the model the name of an operator is bound where its parameters are.
        if of == Names::All && (old.is_of(spot.name) || new.is_of(spot.name)) {
            return Err(FAULT);
        }
        Ok(old.only(spot.name, of).and(new.only(spot.name, of)))
    }

    /// The binding around something, as the new body has it.
    fn bound(&self, side: usize, bound: Option<Spot<'v>>) -> Result<Bound<'v>, &'static str> {
        Ok(match bound {
            None => Bound::Nowhere,
            Some(spot) if side == NEW => Bound::At(spot),
            Some(spot) => (self.spot(spot, Names::All)?).map_or(Bound::Lost, Bound::At),
        })
    }

    /// The calls with the ones that the swap finds for them (SWAP-04 to SWAP-06).
    fn found_calls(
        &self,
        codes: &mut Codes,
        versions: [&VersionOf<'_, 'v>; 2],
        forms: &Forms<'v>,
        pairs: &Pairs,
    ) -> Result<HashMap<usize, usize>, &'static str> {
        // The instances of two calls that a hint names are the same, whatever they call (SWAP-37).
        let given = self.given.filter(|of| {
            let is_one = |side: usize| {
                let node = of.nodes[side];
                let place = self.bodies[side].place_of(node);
                place.is_some_and(|k| !self.bodies[side].places[k].is_led)
                    && versions[side].operator(node).is_some()
            };
            !of.are_values && is_one(OLD) && is_one(NEW)
        });
        let mut found: HashMap<usize, usize> = given
            .map(|of| (of.nodes[OLD], of.nodes[NEW]))
            .into_iter()
            .collect();
        let Some(left) = &versions[OLD].left else {
            found.extend(self.calls_but_for(&found, codes, versions, (forms, pairs), true)?);
            return Ok(found);
        };
        // First by the names of what has wandered to another module, and then by those that the operators had there.
        found.extend(self.calls_but_for(&found, codes, versions, (forms, pairs), false)?);
        let old = VersionOf {
            code: Arc::clone(left),
            left: None,
            ..versions[OLD].clone()
        };
        let versions = [&old, versions[NEW]];
        found.extend(self.calls_but_for(&found, codes, versions, (forms, pairs), true)?);
        Ok(found)
    }

    /// The calls but for these with the ones that the swap finds for them; `at_a_binding` as well by nothing but that.
    fn calls_but_for(
        &self,
        found: &HashMap<usize, usize>,
        codes: &mut Codes,
        versions: [&VersionOf<'_, 'v>; 2],
        (forms, pairs): (&Forms<'v>, &Pairs),
        at_a_binding: bool,
    ) -> Result<Vec<(usize, usize)>, &'static str> {
        let (mut calls, mut unnamed) = ([Vec::new(), Vec::new()], [Vec::new(), Vec::new()]);
        let mut classes = HashMap::new();
        let taken: HashSet<usize> = found.values().copied().collect();
        for side in [OLD, NEW] {
            let version = versions[side];
            for (k, place) in self.bodies[side].inside() {
                let is_found = match side {
                    OLD => found.contains_key(&place.node),
                    _ => taken.contains(&place.node),
                };
                if place.is_led || is_found {
                    continue;
                }
                let Some(of) = version.operator(place.node) else {
                    continue;
                };
                let bound = self.bound(side, place.bound)?;
                calls[side].push(Call {
                    bound,
                    is_stateful: of.0,
                    around: match (forms.around[side][k], side) {
                        (None, _) => Around::Nothing,
                        (Some(form), NEW) => Around::Form(form),
                        (Some(form), _) => pairs.to[form].map_or(Around::Lost, Around::Form),
                    },
                });
                unnamed[side].push(Unnamed {
                    node: place.node,
                    class: number(&mut classes, (bound, of)),
                    masked: version.code.masked[place.node],
                });
            }
        }
        let at_home = |_: &dyn Fn([usize; 2]) -> bool, [a, b]: [usize; 2]| {
            calls[OLD][a].around == calls[NEW][b].around
        };
        let lists = unnamed.each_ref().map(Vec::as_slice);
        let pairs = alike::paired(codes, versions, false, lists, at_home, |texts| {
            calls_by(&calls, &unnamed, texts, at_a_binding)
        })?;
        let pairs = unnamed[OLD].iter().zip(&pairs.to);
        let pairs = pairs.filter_map(|(call, to)| Some((call.node, unnamed[NEW][(*to)?].node)));
        Ok(pairs.collect())
    }

    /// The calls and the `for-each` of the old version whose instances can hold something, also a bit where these operators
    /// have a branch, each with the one of the new version that takes that over.
    pub(super) fn calls_with_state(
        &self,
        old: &VersionOf<'_, 'v>,
        bits: &[bool],
    ) -> impl Iterator<Item = [usize; 2]> {
        let calls = self.calls.iter().flatten();
        let calls = calls.map(|(&call, &other)| [call, other]);
        calls.filter(|&[call, _]| match old.side.scoped.roles[call] {
            Role::Call { defop, .. } => old.stateful[defop] || bits[defop],
            _ => true,
        })
    }

    /// The `for-each` or the call of the new version that takes over the instance of this one.
    pub(super) fn call(&self, node: usize) -> Result<Option<usize>, &'static str> {
        Ok((self.calls.as_ref().map_err(|reason| *reason)?)
            .get(&node)
            .copied())
    }

    /// The place in the new body that binds the name which the form at this place binds: of the names with
    /// a cell alone, where its cell goes, or of all.
    pub(super) fn binder(
        &self,
        versions: [&VersionOf<'_, 'v>; 2],
        place: usize,
        name: &'v str,
        of: Names,
    ) -> Result<Option<usize>, &'static str> {
        let [old, new] = &self.bodies;
        let here = old.places[place];
        let spot = here.spot(name);
        let found = self.spot(spot, of)?;
        let there = found.map_or(&[][..], |spot| new.binders(spot, of));
        if is_of_a_hold(name) {
            let holds = self.holds.as_ref().map_err(|reason| *reason)?;
            if let Some(&there) = holds.get(&place) {
                return Ok(Some(there));
            }
            // By its spot or its name it finds only one that is no other's.
            let mut free = there
                .iter()
                .filter(|&there| holds.values().all(|of| of != there));
            let is_one = old.binders(spot, of).len() == 1;
            return Ok(match (free.next(), free.next()) {
                (Some(&there), None) if is_one => Some(there),
                _ => None,
            });
        }
        if let ([_], &[there]) = (old.binders(spot, of), there) {
            return Ok(Some(there));
        }
        if versions[OLD].head(here.node) == Some("let") {
            let binding = versions[OLD].binding(here.node, name);
            let has_a_cell = binding.is_some_and(|k| versions[OLD].cells.contains(&k));
            return self.form(place, Kind::Let(name, has_a_cell));
        }
        if here.part == Part::Branch {
            // A pattern binds its names at its branch.
            let there = self.form(place, Kind::Branch)?;
            return Ok(there.filter(|there| {
                let spot = new.places[*there].spot(name);
                new.binders(spot, of).contains(there)
            }));
        }
        let mut there = there.iter().copied();
        Ok(there.find(|&there| {
            let place = &new.places[there];
            place.part != Part::Branch && versions[NEW].head(place.node) != Some("let")
        }))
    }

    /// Whether it is told which of the forms go together; the reason to stop where not.
    pub(super) fn are_told(&self) -> Result<(), &'static str> {
        self.forms.as_ref().map(|_| ()).map_err(|reason| *reason)
    }

    /// The place in the new body of the form or the branch at this place.
    pub(super) fn form(&self, place: usize, kind: Kind<'v>) -> Result<Option<usize>, &'static str> {
        let forms = self.forms.as_ref().map_err(|reason| *reason)?;
        Ok(forms.get(&(place, kind)).copied())
    }

    /// The place in the new body where the state of the form at this place goes that has no name: with
    /// the binding whose whole value it is (SWAP-18), or that of the form that is the same.
    pub(super) fn state(
        &self,
        versions: [&VersionOf<'_, 'v>; 2],
        place: usize,
    ) -> Result<Option<usize>, &'static str> {
        let here = self.bodies[OLD].places[place];
        let Some(sort) = versions[OLD].sort(here.node) else {
            return Err(FAULT);
        };
        let new = &self.bodies[NEW];
        let (Part::Value, Some(bound)) = (here.part, here.bound) else {
            return self.form(place, sort);
        };
        let Some(around) = here.around else {
            // The value of a binding that a hint names, and in the new version that of the other one.
            let there = self.given.map(|of| of.nodes[NEW]);
            let there = there.filter(|&value| versions[NEW].sort(value) == Some(sort));
            return Ok(there.and_then(|value| new.place_of(value)));
        };
        let there = self.binder(versions, around, bound.name, Names::All)?;
        let value = there.and_then(|there| new.value(new.places[there].node, bound.name));
        let there = value.filter(|&value| versions[NEW].sort(value) == Some(sort));
        Ok(there.and_then(|value| new.place_of(value)))
    }
}

/// Pairs these calls by these texts, and then `at_a_binding` those of which one is left on each side there, whatever
/// operator they call (SWAP-06).
fn calls_by(
    calls: &[Vec<Call<'_>>; 2],
    unnamed: &[Vec<Unnamed>; 2],
    texts: [&[u32]; 2],
    at_a_binding: bool,
) -> Pairs {
    let mut pairs = Pairs::new(calls[OLD].len(), calls[NEW].len());
    let all = [OLD, NEW].map(|side| (0..calls[side].len()).collect::<Vec<_>>());
    let all = all.each_ref().map(Vec::as_slice);
    for (same_form, same_text) in [(true, true), (true, false), (false, true), (false, false)] {
        pairs.step(all, |side, k| {
            let around = same_form.then_some(calls[side][k].around);
            let text = same_text.then_some(texts[side][k]);
            (unnamed[side][k].class, around, text)
        });
    }
    if !at_a_binding {
        return pairs;
    }
    let mut left: HashMap<_, [Vec<usize>; 2]> = HashMap::new();
    for (side, of) in calls.iter().enumerate() {
        for (k, call) in of.iter().enumerate() {
            let is_paired = match side {
                OLD => pairs.to[k].is_some(),
                _ => pairs.taken[k],
            };
            if !is_paired && call.bound != Bound::Nowhere {
                left.entry((call.bound, call.is_stateful)).or_default()[side].push(k);
            }
        }
    }
    for [old, new] in left.into_values() {
        if let (&[old], &[new]) = (&old[..], &new[..]) {
            pairs.to[old] = Some(new);
            pairs.taken[new] = true;
        }
    }
    pairs
}
