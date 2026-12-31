//! `for-each` (`48-for-each`): the type of its binders (EACH-02, EACH-09), of its key (EACH-22) and of
//! what it gives (EACH-03), and what is found by the kind and the length of its collections (COLL-13,
//! COLL-19 to COLL-21, COLL-54, COLL-57, COLL-64, EACH-31, EACH-32).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::types::{INT, Left, Name, Type, Types, UNIT};
use super::waiting::Later;
use super::{Checker, MISFIT, Step};
use crate::calls::LARGE;
use crate::collection::Operation;
use crate::effect::SIGNATURES;
use crate::leaf;
use crate::part::FAULT;
use crate::read::Tree;
use crate::scope::{self, Elsewhere, Given, Kinds, Role, Scoped, Shown, Small, Target, rates};
use crate::stateful::Stateful;

/// The reason to stop where a pool may lie on the CPU or on the GPU (box `pool-domains` of
/// `64-collections`).
pub(crate) const DOMAINS: &str = "pool-domains";

/// On which sides the pools of a program can lie.
pub(super) struct SidesOfPools {
    /// For each expression, as far as the text shows it ([`scope::sides_of_pools`]).
    shown: Vec<Kinds>,
    /// Those of all pools that the program makes.
    all: Kinds,
    /// Whether a hole of the program, or what is like one, may make another.
    may_be_more: bool,
}

impl SidesOfPools {
    fn new(tree: &Tree<'_>, scoped: &Scoped) -> SidesOfPools {
        let made = scoped.roles.iter().filter_map(|role| match role {
            Role::Pool { side, .. } => Some(side),
            Role::Miscalled {
                gives:
                    Given::Pool {
                        side,
                        is_read: true,
                        ..
                    },
                ..
            } => Some(side),
            _ => None,
        });
        let mut nodes = 0..scoped.roles.len();
        SidesOfPools {
            shown: scope::sides_of_pools(tree, scoped),
            all: made.fold(Kinds::NONE, |all, &side| all.or(side)),
            may_be_more: !scoped.blanks.is_empty()
                || nodes.any(|node| scoped.is_unfinished(tree, node)),
        }
    }

    /// What the text shows of the pool here.
    pub(super) fn shown(&self, pool: usize) -> Kinds {
        self.shown[pool]
    }

    /// Whether the text shows which pools can come here, or the program has no hole that may bring one of either side
    /// (FIND-17).
    pub(super) fn is_told(&self, pool: usize) -> bool {
        let shown = self.shown[pool];
        shown != Kinds::NONE && !(shown.holds(Kinds::UNKNOWN) && self.may_be_more)
    }

    /// Whether a hole may bring the pool here.
    pub(super) fn may_be_of_a_hole(&self, pool: usize) -> bool {
        self.may_be_more && !self.is_told(pool)
    }

    /// The sides on which the pool here can lie. Where the text does not show them all, all pools of the program count.
    pub(super) fn at(&self, pool: usize) -> Kinds {
        let shown = self.shown[pool];
        match shown == Kinds::NONE || shown.holds(Kinds::UNKNOWN) {
            true => shown.without(Kinds::UNKNOWN).or(self.all),
            false => shown,
        }
    }
}

/// The one side that these are; either where a hole says it of one, and none where they are two.
fn one_side(sides: Kinds) -> Option<Kinds> {
    match sides.holds(Kinds::EITHER_POOL) {
        true => Some(Kinds::EITHER_POOL),
        false => sides.only(),
    }
}

impl Checker<'_, '_> {
    pub(super) fn enter_each(&mut self, id: usize) {
        let Role::ForEach {
            pairs, key, body, ..
        } = &self.scoped.roles[id]
        else {
            unreachable!("the node is a for-each")
        };
        self.steps.push(Step::Leave(id));
        self.steps
            .extend(body.iter().rev().map(|&k| Step::Enter(k)));
        self.steps.extend(key.map(Step::Enter));
        self.steps.push(Step::Elements(id));
        let collections = pairs.iter().rev();
        self.steps.extend(collections.map(|&(_, k)| Step::Enter(k)));
    }

    /// The binders get the elements of their collections (EACH-02), and the index is an `Int` (EACH-09).
    pub(super) fn elements(&mut self, id: usize) {
        let Role::ForEach { pairs, index, .. } = &self.scoped.roles[id] else {
            unreachable!("the node is a for-each")
        };
        for &(name, collection) in pairs {
            let element = self.of_a_binder(name, Left::Waits);
            self.element_into(self.typ(collection), collection, element);
            self.bind(name, element);
        }
        if let Some(index) = *index {
            self.bind(index, INT);
        }
    }

    pub(super) fn leave_each(&mut self, id: usize) -> Type {
        let Role::ForEach {
            pairs, key, body, ..
        } = &self.scoped.roles[id]
        else {
            unreachable!("the node is a for-each")
        };
        let line = self.line(id);
        if let Some(key) = *key {
            self.soon(Later::Key {
                of: self.typ(key),
                node: key,
            });
        }
        let inner = self.body(body);
        let last = *body.last().expect("a body has an expression");
        let element = self.types.var(line);
        let out = self.types.left(line, Left::Waits);
        if self.gives_an_element(pairs, inner) {
            self.ended.insert(id);
        } else {
            self.at_end.push(Later::EndOfAnEach(id));
        }
        self.soon(Later::Each {
            first: self.typ(pairs[0].1),
            inner,
            element,
            out,
            node: id,
            last,
        });
        self.soon(Later::Held {
            got: inner,
            node: last,
            element: Some(element),
            among: Rc::default(),
        });
        out
    }

    /// Whether a `for-each` over these gives an element as it is, of a type that no other name may still fix: that is no
    /// `Unit`.
    fn gives_an_element(&mut self, pairs: &[(usize, usize)], inner: Type) -> bool {
        let places = pairs.iter().filter_map(|(name, _)| self.bound.get(name));
        let places: Vec<usize> = places.copied().collect();
        for &place in &places {
            let mut uses = self.wanted[place].iter().flatten();
            if !uses.any(|&(of, _)| self.types.now(of) == self.types.now(inner)) {
                continue;
            }
            let own = self.own[place].expect("it has a type of its own");
            let open = self.types.open(own);
            let is_open = |types: &mut Types, of| types.open(of).iter().any(|v| open.contains(v));
            let is_fixed_elsewhere = !open.is_empty()
                && (0..self.own.len()).any(|other| {
                    let own = self.own[other];
                    let uses = self.wanted[other].iter().flatten();
                    !places.contains(&other)
                        && own
                            .into_iter()
                            .chain(uses.map(|&(of, _)| of))
                            .any(|of| is_open(&mut self.types, of))
                });
            if !is_fixed_elsewhere {
                return true;
            }
        }
        false
    }

    /// What a `for-each` gives: `Unit` where its body does (EFFECT-05), else a collection of the kind of
    /// the first one (EACH-03), and over a pool one whose elements are of a fixed size (COLL-15). Over a pool on
    /// the GPU the body is a GPU body, and a value there is its texel (GPU-79). Where what stands around it takes the
    /// result for `Unit`, an expression in a hole of the body may be one; and where nobody knows what the first
    /// collection is, that says its kind (TYPE-35).
    pub(super) fn each(
        &mut self,
        first: Type,
        inner: Type,
        element: Type,
        out: Type,
        node: usize,
        last: usize,
    ) {
        // What fixed the type of the body did not fix that of the elements.
        let mut inner = self.types.now(inner);
        if self.types.now(out) == UNIT && self.may_be_a_unit(inner, node) {
            inner = UNIT;
        }
        let is_unit = inner == UNIT;
        let kind = match (self.types.name(first), self.types.name(out)) {
            (Some(Name::Any), wanted @ Some(Name::Pool | Name::Events)) => wanted,
            (kind, _) => kind,
        };
        let is_a_pool = kind == Some(Name::Pool) && !is_unit;
        let there = is_a_pool.then(|| self.pool_on_the_gpu(self.first_of(node)));
        let there = there.flatten();
        let inner = match there {
            Some(true) => self.types.texel_view(inner),
            _ => inner,
        };
        self.types.unify(element, inner);
        if is_unit {
            self.becomes(UNIT, out, node);
            return;
        }
        let of = match kind {
            Some(Name::Pool) => Some(self.types.made(Name::Pool, &[element])),
            Some(Name::Events) => Some(self.types.made(Name::Events, &[element])),
            Some(Name::List | Name::Any) => {
                let is_known = kind == Some(Name::List);
                let list = match is_known || self.ended.contains(&node) {
                    true => self.types.list(element),
                    // Of what nobody knows: a list or events, as its uses say later.
                    false => self.listed(element, node),
                };
                if !is_known || self.is_a_list_by_default(first) {
                    self.lists_by_default.push(list);
                }
                Some(list)
            }
            // It has its finding (COLL-61), and the result has no kind (TYPE-30).
            _ => None,
        };
        match of {
            Some(of) => self.becomes(of, out, node),
            None => self.give_up(&[out]),
        }
        if is_a_pool {
            self.soon(Later::FixedSize {
                of: element,
                node: last,
                on_the_gpu: there,
            });
        }
    }

    /// Whether what this body gives may still be `Unit`: an expression in a hole says it.
    fn may_be_a_unit(&mut self, inner: Type, each: usize) -> bool {
        self.types.is_any(inner)
            || (self.types.root(inner)).is_some_and(|v| self.left_to_holes(each).contains(&v))
    }

    /// The first collection of a `for-each`.
    fn first_of(&self, each: usize) -> usize {
        match &self.scoped.roles[each] {
            Role::ForEach { pairs, .. } => pairs[0].1,
            _ => unreachable!("a for-each"),
        }
    }

    /// The `for-each` that give `Unit`, as their body does (EFFECT-05).
    pub(super) fn each_of_units(&self) -> HashSet<usize> {
        let roles = self.scoped.roles.iter().enumerate();
        roles
            .filter(|(_, role)| matches!(role, Role::ForEach { .. }))
            .map(|(id, _)| id)
            .filter(|&id| self.types.now(self.typ(id)) == UNIT)
            .collect()
    }

    /// Whether a `for-each` gives a collection: not where its body gives `Unit` (EACH-03).
    pub(super) fn gives_a_collection(&self, id: usize) -> bool {
        let Role::ForEach { body, .. } = &self.scoped.roles[id] else {
            return false;
        };
        let last = *body.last().expect("a body has an expression");
        self.types.now(self.typ(last)) != UNIT
    }

    /// The `for-each` without state in the body of which a voice plays (MEDIA-09).
    fn playing(&mut self) -> HashSet<usize> {
        let scoped = self.scoped;
        let roles = scoped.roles.iter().enumerate();
        let each = roles.filter(|(id, role)| {
            matches!(role, Role::ForEach { .. }) && !scoped.state_of_elements[*id]
        });
        let each: Vec<usize> = each.map(|(id, _)| id).collect();
        self.with_voices(&each)
    }

    /// What is found by the kinds and the lengths of the collections, once every type is known.
    pub(super) fn each_by_kind(&mut self) {
        let scoped = self.scoped;
        let is_one = |role: &Role| matches!(role, Role::ForEach { .. });
        if !scoped.roles.iter().any(is_one) {
            return;
        }
        // A list of one hole has one element, or none where a type comes into it (COLL-54).
        let lengths = [0, 1].map(|lone| self.lengths(None, lone));
        let settled = self.lengths(Some(u64::MAX), 1);
        let events = self.shown_events();
        self.state_over_events(&events);
        let playing = self.playing();
        let lasts = |id: usize| scoped.state_of_elements[id] || playing.contains(&id);
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::ForEach {
                pairs, key, wrap, ..
            } = role
            else {
                continue;
            };
            let line = self.line(id);
            let first = pairs[0].1;
            let shown: Vec<Option<Kinds>> =
                pairs.iter().map(|&(_, k)| self.kinds[k].only()).collect();
            // Only a second collection, a `:key` and state on the index ask what the text does not show.
            let is_on_an_index = key.is_none()
                && pairs.iter().any(|&(_, k)| settled[k].is_none())
                && lasts(id)
                && !self.types.is_any(self.typ(first));
            let is_asked = key.is_some() || is_on_an_index;
            let known: Vec<Option<Kinds>> = (pairs.iter().zip(&shown).enumerate())
                .map(|(place, (&(_, k), of))| {
                    let by_type = || self.kind_by_type(k);
                    let is_asked = pairs.len() > 1 || is_asked && place == 0;
                    of.or_else(|| is_asked.then(by_type).flatten())
                })
                .collect();
            // Which kinds stand together, nobody knows where a pool may lie on either side.
            let is_unsure = known.contains(&None)
                && pairs.iter().zip(&known).any(|(&(_, k), of)| {
                    of.is_none() && self.types.name(self.typ(k)) == Some(Name::Pool)
                });
            let pools_here = self.kinds_of_the_pools(pairs);
            if key.is_some() {
                if known[0] == Some(Kinds::POOL) {
                    self.found_there("E-SAMMLUNG-03", line);
                }
                // One that a hole may bring from either side has a finding on both (FIND-18).
                let is_wrong = match pools_here[0] {
                    Some(Kinds::UNKNOWN) => self.sides_of_pools().all == Kinds::GPU_POOL,
                    of => matches!(of, Some(Kinds::GPU_POOL | Kinds::EITHER_POOL)),
                };
                if is_wrong {
                    self.found_there("E-GPU-01", line);
                }
            }
            let count = |of: &[Option<Kinds>], kind: Kinds| {
                of.iter().filter(|&&of| of == Some(kind)).count()
            };
            let collections: Vec<usize> = pairs.iter().map(|&(_, k)| k).collect();
            let two_pools = |of: &[Option<Kinds>]| count(of, Kinds::POOL) > 1;
            if !is_unsure && let Some(line) = self.line_beside(id, &collections, &known, two_pools)
            {
                self.found_there("E-SAMMLUNG-04", line);
            }
            // Two pools, and not both on the CPU (GPU-38); on whichever side one lies that a hole says, there is a finding.
            let two_not_on_the_cpu = |of: &[Option<Kinds>]| {
                let mut there = of.iter().flatten();
                of.iter().flatten().count() > 1
                    && there.any(|kind| [Kinds::GPU_POOL, Kinds::EITHER_POOL].contains(kind))
            };
            if let Some(line) = self.line_beside(id, &collections, &pools_here, two_not_on_the_cpu)
            {
                self.found_there("E-GPU-10", line);
            }
            // Events stand alone (COLL-21), and beside a pool stands no list.
            let of_events: Vec<bool> = collections
                .iter()
                .map(|&k| events[k] == Some(true))
                .collect();
            let beside_events = |of: &[bool]| of.len() > 1 && of.contains(&true);
            let is_a_pool = |of: &Option<Kinds>| of.is_some_and(Kinds::is_a_pool);
            let beside_a_pool = |of: &[Option<Kinds>]| {
                of.iter().any(is_a_pool) && count(of, Kinds::LIST) + count(of, Kinds::SEQ) > 0
            };
            let apart = self.line_beside(id, &collections, &of_events, beside_events);
            let apart = apart.or_else(|| self.line_beside(id, &collections, &known, beside_a_pool));
            if !is_unsure && let Some(line) = apart {
                self.found_there("E-SAMMLUNG-05", line);
            }
            if pairs.len() > 1 && !wrap && !shown.iter().any(is_a_pool) {
                let mut may_be = pairs.iter().map(|&(_, k)| [0, 1].map(|of| lengths[of][k]));
                let may_be = may_be.by_ref().filter(|of| of.iter().any(Option::is_some));
                let may_be: Vec<[Option<u64>; 2]> = may_be.collect();
                let may_all_be = |length: &Option<u64>| may_be.iter().all(|of| of.contains(length));
                let first = may_be.first();
                if first
                    .is_some_and(|first| !first.iter().flatten().any(|&of| may_all_be(&Some(of))))
                {
                    self.found_there("W-HINWEIS-05", line);
                }
            }
            // The state hangs on the index of the element (COLL-57). A collection of which nobody knows what it is may be a
            // pool or of a fixed length (FIND-17).
            let is_a_list = matches!(known[0], Some(Kinds::LIST | Kinds::SEQ));
            if !is_unsure && is_on_an_index && (is_a_list || events[first] == Some(true)) {
                self.found_there("W-ZUSTAND-02", line);
            }
        }
    }

    /// The line where the collections of this `for-each` may not stand beside each other, each being what `are` says:
    /// that of the `for-each`, or where they may without a parameter whose type a call brought, that of the argument
    /// (TYPE-32).
    fn line_beside<T: Clone>(
        &mut self,
        id: usize,
        collections: &[usize],
        are: &[T],
        wrong: impl Fn(&[T]) -> bool,
    ) -> Option<u32> {
        let mut order: Vec<usize> = (0..collections.len()).collect();
        order.sort_by_key(|&k| self.brought(collections[k]).is_some());
        let order_of: Vec<T> = order.iter().map(|&k| are[k].clone()).collect();
        let last = (1..=order.len()).find(|&count| wrong(&order_of[..count]))?;
        let last = collections[order[last - 1]];
        Some(match self.brought(last) {
            Some(_) => self.blamed(last, MISFIT).0,
            None => self.line(id),
        })
    }

    /// For each expression whether its value is events, as the text or its type shows it; none where
    /// neither does.
    fn shown_events(&mut self) -> Vec<Option<bool>> {
        let scoped = self.scoped;
        let mut of = vec![Some(false); scoped.roles.len()];
        let on_a_hole = std::mem::take(&mut self.on_a_hole);
        let mut without: Option<Vec<bool>> = None;
        for &id in &scoped.order {
            of[id] = match &scoped.roles[id] {
                Role::Read(read) => Some(scoped.outside.reads[*read].seen),
                // What is not written as its form is like a hole (FIND-03, FIND-12).
                Role::Apart(_) => Some(false),
                // What a `when` gives is `Unit` (IF-07).
                Role::If { .. } if self.tree.head(id) == Some("when") => Some(false),
                Role::If {
                    then, otherwise, ..
                } => either([of[*then], of[*otherwise]]),
                Role::Match { branches, .. } => {
                    let values = branches.iter().map(|&branch| match scoped.roles[branch] {
                        Role::Branch { expression, .. } => of[expression],
                        _ => Some(false),
                    });
                    either(values)
                }
                Role::Body { body, .. } if self.tree.head(id) == Some("let") => {
                    of[*body.last().expect("a body has an expression")]
                }
                Role::ForEach { pairs, .. } => of[pairs[0].1],
                role => self.events_by_type(id, role, &of).or_else(|| {
                    // That a hole does not say it is no fault (TYPE-35).
                    let mut holes = scoped.blanks.range(id..scoped.ends[id]);
                    let is_beside = on_a_hole.contains_key(&id) || holes.next().is_some();
                    let tree = self.tree;
                    let none =
                        || scoped.no_events(tree, &on_a_hole, |node| self.shown_by_type(node));
                    (is_beside && without.get_or_insert_with(none)[id]).then_some(false)
                }),
            };
        }
        self.on_a_hole = on_a_hole;
        of
    }

    /// What the type of this node shows of its value.
    fn shown_by_type(&mut self, node: usize) -> Shown {
        let of = self.typ(node);
        match self.types.name(of) {
            Some(Name::Events) => Shown::Events,
            Some(name) if name != Name::Any && !self.types.has_events(of) => Shown::Nothing,
            _ => Shown::Unsaid,
        }
    }

    /// Events where none may stand (PREV-13, STEP-46, EVERY-11), of which a type may show that they are some.
    pub(super) fn events_elsewhere(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        self.events_in_a_delay();
        let on_a_hole = std::mem::take(&mut self.on_a_hole);
        let Elsewhere {
            found,
            open,
            unstated,
        } = scoped.events_elsewhere(tree, &on_a_hole, |node| self.shown_by_type(node));
        self.on_a_hole = on_a_hole;
        for (code, node) in found {
            self.found_there(code, self.line(node));
        }
        if let Some((node, reason)) = open {
            self.leave_open_at(node, reason);
        }
        if let Some(reason) = unstated {
            self.unstated.get_or_insert(reason);
        }
    }

    /// A `delay` carries no events into a later tick, whether the text shows them or only their type (NATIVE-20).
    fn events_in_a_delay(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        let delays = scoped.roles.iter().enumerate();
        let delays = delays.filter(|(_, role)| role.stateful().is_some_and(Stateful::is_native));
        let kept = delays.filter_map(|(node, _)| Some((node, *tree.children(node).get(1)?)));
        let kept: Vec<(usize, usize)> = kept.collect();
        if kept.is_empty() {
            return;
        }
        let shown = self.shown_events();
        for (node, of) in kept {
            // A name that comes back to itself has the type of what it gives.
            if shown[of] == Some(true) || self.shown_by_type(of) == Shown::Events {
                self.found_there("E-ZUSTAND-01", self.line(node));
            }
        }
    }

    /// The same of a name that a `let` binds, and of what only its type shows.
    fn events_by_type(&self, id: usize, role: &Role, of: &[Option<bool>]) -> Option<bool> {
        let scoped = self.scoped;
        if let Role::Name(used) = role
            && !self.is_a_path(id)
        {
            let binding = &scoped.bindings[scoped.uses[*used].binding];
            if scoped.roles[binding.form()].is_let() {
                return of[binding.expression];
            }
        }
        let typ = self.typ(id);
        let is_known = !self.types.is_any(typ);
        is_known.then(|| self.types.name(typ) == Some(Name::Events))
    }

    /// EACH-31, EACH-32: no state in the body of a `for-each` over events, which live one tick. The cell of a
    /// name from outside of the body is no state of the body, and what holds for it is open.
    fn state_over_events(&mut self, events: &[Option<bool>]) {
        let scoped = self.scoped;
        let mut bodies = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            if let Role::ForEach { pairs, body, .. } = role {
                let known = either(pairs.iter().map(|&(_, k)| events[k]));
                let end = scoped.ends[*body.last().expect("a body has an expression")];
                bodies.extend((known != Some(false)).then_some((body[0], id, end, known)));
            }
        }
        bodies.sort_unstable();
        // Those around a node: over events, and those of which nothing shows whether they are.
        let (mut over_events, mut unclear) = (Vec::new(), Vec::new());
        let mut lines = [HashSet::new(), HashSet::new()];
        let mut next = bodies.iter().peekable();
        let Some(&(first, ..)) = bodies.first() else {
            return;
        };
        for node in first..scoped.roles.len() {
            for around in [&mut over_events, &mut unclear] {
                while around.last().is_some_and(|&(_, end)| end <= node) {
                    around.pop();
                }
            }
            while let Some(&&(_, id, end, known)) = next.peek().filter(|&&&(at, ..)| at == node) {
                next.next();
                match known {
                    Some(_) => over_events.push((id, end)),
                    None => unclear.push((id, end)),
                }
            }
            if over_events.is_empty() && unclear.is_empty() {
                continue;
            }
            let state = scoped.state_at(node);
            // A cell of its own belongs to a form in the body.
            let is_own = |around: &[(usize, usize)]| {
                let outermost = around.first();
                outermost.is_some_and(|&(each, _)| state.cell.is_some_and(|form| form >= each))
            };
            let line = self.line(node);
            if is_own(&over_events) {
                lines[0].insert(line);
            }
            if state.other && !over_events.is_empty() {
                lines[1].insert(line);
            }
            if is_own(&unclear) || !unclear.is_empty() && state.other {
                self.leave_open_at(node, SIGNATURES);
            }
        }
        for line in lines.into_iter().flatten() {
            self.found_there("E-ZUSTAND-01", line);
        }
    }

    /// The kind of a collection that the text does not show, as far as its type says it. A `Seq` has the
    /// type of a list (COLL-06).
    fn kind_by_type(&mut self, collection: usize) -> Option<Kinds> {
        let of = self.typ(collection);
        match self.types.name(of).filter(|_| !self.types.is_any(of))? {
            Name::Pool => {
                let side = self.side_of_all_pools();
                if side.is_none() {
                    self.leave_open_at(collection, DOMAINS);
                }
                side
            }
            Name::List => Some(Kinds::LIST),
            _ => None,
        }
    }

    /// What gives a `for-each` its elements is a collection (COLL-61). At a `_`, which binds nothing, the model
    /// does not look and fails in the tick.
    pub(super) fn without_a_binder(&mut self) {
        let all = self.scoped.roles.iter().filter_map(|role| match role {
            Role::ForEach { pairs, .. } => Some(pairs),
            _ => None,
        });
        let unbound = all
            .flatten()
            .filter(|(name, _)| !self.bound.contains_key(name));
        let kinds: Vec<Option<Name>> = unbound
            .map(|&(_, k)| self.types.name(self.typ(k)))
            .collect();
        let is_one = |of: &Name| matches!(of, Name::Any | Name::List | Name::Pool | Name::Events);
        if !kinds.iter().flatten().all(is_one) {
            self.leave_open(FAULT);
        }
    }

    /// The hints on what stands from tick to tick and what does not: a `:key` where the elements have no state and
    /// nothing stands for them (COLL-56), what is not small and runs in every tick (INCR-28), and what is not small where native
    /// code calls it for each element (INCR-31).
    pub(super) fn what_stands(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        let side_of_all_pools = self.side_of_all_pools();
        let playing = self.playing();
        let lasts = |id: usize| scoped.state_of_elements[id] || playing.contains(&id);
        let is_on_the_gpu = |collection: usize| {
            let of = self.typ(collection);
            let is_a_pool = || !self.types.is_any(of) && self.types.name(of) == Some(Name::Pool);
            let side = match self.kinds[collection].only() {
                None if is_a_pool() => Some(side_of_all_pools.ok_or(DOMAINS)?),
                side => side,
            };
            Ok(side == Some(Kinds::GPU_POOL))
        };
        // One of a name that is wrong itself says nothing about it.
        let is_from_a_hole = |node: usize| {
            let is_wrong = match scoped.roles[node] {
                Role::Name(used) => self.is_like_a_hole(used),
                // The name has its own finding, and not a call of it.
                Role::Hole { of, .. } => {
                    let is_one = of != scope::Hole::Anything || scoped.is_of_a_definition(node);
                    tree.leaf(node).is_some() && is_one
                }
                _ => false,
            };
            self.of[node].is_some() && self.types.is_any(self.typ(node)) && !is_wrong
        };
        let small = Small::new(
            tree,
            scoped,
            &self.ways,
            &self.meant,
            &self.places.bodies,
            &is_on_the_gpu,
            &is_from_a_hole,
        );
        let (mut without, mut open) = (Vec::new(), Vec::new());
        let mut is_unstated = false;
        for (each, role) in scoped.roles.iter().enumerate() {
            let Role::ForEach {
                key: Some(_), body, ..
            } = role
            else {
                continue;
            };
            let may_stand = |as_the_model: bool| {
                small.may_stand_for_each(body, each, &self.of_unread_signs, as_the_model)
            };
            if lasts(each) || may_stand(false) {
                continue;
            }
            match small.stands_for_each(body, each) {
                Ok(true) => {}
                Ok(false) if may_stand(true) => is_unstated = true,
                Ok(false) => without.push(self.line(each)),
                Err(reason) => open.push((each, reason)),
            }
        }
        let mut costly = Vec::new();
        for role in &scoped.roles {
            let Role::Draw(drawing) = role else {
                continue;
            };
            for slot in drawing.called_for_each_text() {
                if self.types.name(self.typ(slot)) != Some(Name::Function) {
                    continue;
                }
                match small.costs_each_element(slot) {
                    Ok(true) => costly.push(self.line(slot)),
                    Ok(false) => {}
                    Err(reason) => open.push((slot, reason)),
                }
            }
        }
        let every_tick = rates::every_tick(&small);
        if is_unstated || small.takes_for_small() {
            self.unstated.get_or_insert(FAULT);
        }
        if let Some(node) = every_tick.misread {
            self.place.get_or_insert((FAULT, node));
            self.unstated.get_or_insert(FAULT);
        }
        if every_tick.is_large {
            self.unstated.get_or_insert(LARGE);
        }
        for line in without {
            self.found_there("W-HINWEIS-01", line);
        }
        for line in every_tick.lines {
            self.found_there("W-KOSTEN-02", line);
        }
        for line in costly {
            self.found_there("W-KOSTEN-03", line);
        }
        open.extend(every_tick.open);
        for (node, reason) in open {
            self.leave_open_at(node, reason);
        }
    }

    /// The sides of the pools here, which the text shows without the types.
    pub(super) fn sides_of_pools(&mut self) -> Rc<SidesOfPools> {
        let (tree, scoped) = (self.tree, self.scoped);
        let made = self
            .sides_of_pools
            .get_or_insert_with(|| Rc::new(SidesOfPools::new(tree, scoped)));
        Rc::clone(made)
    }

    /// Where every pool that the program makes lies; on either side where a hole says it of one, and none where they lie
    /// apart.
    pub(super) fn side_of_all_pools(&mut self) -> Option<Kinds> {
        one_side(self.sides_of_pools().all)
    }

    /// Where the pool here lies: as the text shows it, or else as all pools of the program do. None where these lie apart,
    /// and there the model stops, and where the program makes none.
    fn side_of_the_pool(&mut self, pool: usize) -> Option<Kinds> {
        if self.is_said_to_loop_there(pool) {
            return Some(Kinds::GPU_POOL);
        }
        let sides = self.sides_of_pools().at(pool);
        let side = one_side(sides);
        if side.is_none() && sides != Kinds::NONE {
            self.leave_open_at(pool, DOMAINS);
        }
        side
    }

    /// Whether the other look knows from the start that this is a pool on the GPU ([`Checker::loops_there`]).
    fn is_said_to_loop_there(&self, pool: usize) -> bool {
        let known = self.loops_there.as_ref();
        known.is_some_and(|known| known.contains(&pool))
    }

    /// Whether the pool here lies on the GPU; none where nobody knows it.
    pub(super) fn pool_on_the_gpu(&mut self, pool: usize) -> Option<bool> {
        if self.is_brought_by_a_hole(pool) {
            return None;
        }
        self.side_of_the_pool(pool)?.lies_there()
    }

    /// Whether only a hole can bring the pool here.
    pub(super) fn is_brought_by_a_hole(&mut self, pool: usize) -> bool {
        self.sides_of_pools().may_be_of_a_hole(pool) && self.arriving_at(pool).is_only_a_hole()
    }

    /// Whether a pool on the GPU can come here where a hole leaves the side of the pool open ([`Self::pool_on_the_gpu`]).
    pub(super) fn may_run_over_one_on_the_gpu(&mut self, pool: usize) -> bool {
        let sides = self.sides_of_pools().at(pool);
        sides.holds(Kinds::GPU_POOL) && !self.arriving_at(pool).is_only_a_hole()
    }

    /// The kind of the pool here, also where only its type says that it is one; none for what is none, and
    /// [`Kinds::UNKNOWN`] where the text does not show the side and a hole may bring a pool of either here (FIND-17).
    pub(super) fn kind_of_the_pool(&mut self, node: usize) -> Option<Kinds> {
        if self.is_said_to_loop_there(node) {
            return Some(Kinds::GPU_POOL);
        }
        if self.types.name(self.typ(node)) != Some(Name::Pool) {
            // Beside an error the type may be missing.
            return self.kinds[node].only().filter(|kind| kind.is_a_pool());
        }
        let shown = self.sides_of_pools().shown(node);
        let is_shown = match shown.holds(Kinds::UNKNOWN) {
            true => !(self.sides_of_pools().may_be_more && self.arriving_at(node).is_from_a_hole()),
            false => shown != Kinds::NONE,
        };
        match is_shown {
            true => self.side_of_the_pool(node),
            false => Some(Kinds::UNKNOWN),
        }
    }

    /// The kinds of the pools that a `for-each` runs over, none for a collection that is none.
    pub(super) fn kinds_of_the_pools(&mut self, pairs: &[(usize, usize)]) -> Vec<Option<Kinds>> {
        let all = pairs.iter();
        all.map(|&(_, of)| self.kind_of_the_pool(of)).collect()
    }

    /// Whether all pools that the program makes lie on the GPU. Where they lie apart, the model stops at this node.
    pub(super) fn are_all_pools_on_the_gpu(&mut self, node: usize) -> bool {
        let side = self.side_of_all_pools();
        if side.is_none() && self.makes_a_pool() {
            self.leave_open_at(node, DOMAINS);
        }
        side == Some(Kinds::GPU_POOL)
    }

    pub(super) fn makes_a_pool(&mut self) -> bool {
        self.sides_of_pools().all != Kinds::NONE
    }

    /// The length of each collection that is fixed before the program runs (COLL-66 to COLL-68).
    /// Where nobody knows what an expression gives, this is one, and `lone` is that of a list of one hole.
    pub(super) fn lengths(&self, unknown: Option<u64>, lone: u64) -> Vec<Option<u64>> {
        let scoped = self.scoped;
        let length = |id: usize, of: &[Option<u64>]| match &scoped.roles[id] {
            _ if scoped.is_known_by_nobody(self.tree, id) => unknown,
            Role::List(items) => Some(match items[..] {
                [only] if self.tree.is_blank(only) => lone,
                _ => items.len() as u64,
            }),
            Role::Empty(_) => Some(0),
            Role::Operation {
                of: Operation::Range,
                args,
                options,
            } if options.is_empty() => match args[..] {
                [only] if self.tree.is_blank(only) => unknown,
                [only] => self.tree.leaf(only).and_then(whole),
                _ => None,
            },
            Role::ForEach { pairs, wrap, .. } if self.gives_a_collection(id) => {
                let all: Option<Vec<u64>> = pairs.iter().map(|&(_, k)| of[k]).collect();
                all.map(|all| match *wrap && !all.contains(&0) {
                    true => all[0],
                    false => all.into_iter().min().expect("it has a collection"),
                })
            }
            Role::Name(used) if !self.is_a_path(id) => {
                of[scoped.bindings[scoped.uses[*used].binding].expression]
            }
            _ => None,
        };
        let mut of = vec![None; scoped.roles.len()];
        for &id in &scoped.order {
            of[id] = length(id, &of);
        }
        // The text says it of a name also where its binding comes later (LET-03), and then of what stands before that.
        if scoped.uses.iter().any(|used| used.forward) {
            let mut readers: HashMap<usize, Vec<usize>> = HashMap::new();
            for &id in &scoped.order {
                let read = match &scoped.roles[id] {
                    Role::ForEach { pairs, .. } => pairs.iter().map(|&(_, k)| k).collect(),
                    Role::Name(used) => {
                        vec![scoped.bindings[scoped.uses[*used].binding].expression]
                    }
                    _ => continue,
                };
                for of in read {
                    readers.entry(of).or_default().push(id);
                }
            }
            let mut todo: Vec<usize> = readers.keys().copied().collect();
            while let Some(read) = todo.pop() {
                for &id in readers.get(&read).into_iter().flatten() {
                    if of[read].is_some() && of[id].is_none() {
                        of[id] = length(id, &of);
                        todo.extend(of[id].map(|_| id));
                    }
                }
            }
        }
        // A name that a `prev` looks back at may be bound behind it.
        for role in &scoped.roles {
            if let Role::Prev {
                target: Target::Name(used),
                ..
            } = *role
            {
                let used = &scoped.uses[used];
                if !self.is_a_path(used.node) {
                    of[used.node] = of[scoped.bindings[used.binding].expression];
                }
            }
        }
        of
    }
}

/// Whether one of several values is events: one that is counts more than one of which nothing shows it.
fn either(of: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
    let mut either = Some(false);
    for of in of {
        match of {
            Some(true) => return of,
            None => either = None,
            Some(false) => {}
        }
    }
    either
}

/// How many elements a `range` over this literal has; none where it is no literal of an `Int`.
fn whole(text: &str) -> Option<u64> {
    if leaf::kind(text) != leaf::Kind::Number || text.contains('.') {
        return None;
    }
    match text.strip_prefix('-') {
        Some(_) => Some(0),
        // One longer than any list is as long as another only where it is the same.
        None => Some(text.parse().unwrap_or(u64::MAX)),
    }
}
