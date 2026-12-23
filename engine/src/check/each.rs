//! `for-each` (`48-for-each`): the type of its binders (EACH-02, EACH-09), of its key (EACH-21,
//! EACH-22) and of what it gives (EACH-03), and what is found by the kind and the length of its
//! collections (COLL-13, COLL-19 to COLL-21, COLL-54, COLL-57, COLL-64).
//!
//! The kind of a collection shows in the text or, where it does not, in its type; whether one with
//! the type of a list is a `Seq`, the question NR-89 asks. How long a collection is that the text
//! does not write out, the question NR-54 asks.

use std::collections::HashSet;

use super::later::Later;
use super::types::{Number, ShapeKind, Type};
use super::{Checker, Given, NUMBER_OF_FINDINGS, Node, UNSEEN};
use crate::collection::Operation;
use crate::leaf;
use crate::scope::{
    COLLECTION_FINDINGS, Declared, ElementState, GPU_BODIES, Kinds, Parts, RECORD_FINDINGS, Role,
};

/// The reason to stop where a length is not known before the program runs.
const LENGTH: &str = "NR-54";

/// The kind of a collection, as far as the checker knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The text shows it.
    Shown(Kinds),
    /// Only the type shows it.
    Typed(Kinds),
    /// Its type is that of a list, and it may be a `Seq`.
    Open,
    /// It has a finding, or its type is open.
    Lost,
}

impl Kind {
    fn is(self, kind: Kinds) -> bool {
        matches!(self, Kind::Shown(k) | Kind::Typed(k) if k == kind)
    }
}

impl Checker<'_, '_> {
    /// The leaf of a binder: an element of its collection (EACH-02), or the index (EACH-09).
    pub(super) fn check_element(&mut self, id: usize, collection: Option<usize>) -> Node {
        let line = self.line(id);
        let Some(collection) = collection else {
            return Node {
                given: Given::Typed(Type::Number(self.numbers.group(Some(Number::Int)))),
                anchor: Some(Number::Int),
                ..UNSEEN
            };
        };
        let of = self.known[collection];
        // The model does not look at what a `_` stands for.
        if self.tree.leaf(id) == Some("_")
            && let Given::Typed(t) = self.now(of.given)
            && !matches!(t, Type::Var(_) | Type::Unknown)
            && !self.types.is_collection(t)
        {
            self.unstated(COLLECTION_FINDINGS);
        }
        let node = self.element_of(self.line(collection), line, of);
        if let Some(t) = node.given.any_type()
            && matches!(self.types.innermost(t), Type::Var(_))
        {
            self.open_elements.push(id);
        }
        node
    }

    /// An element that its collection gives no type and something else does: beside a finding, the
    /// model does not carry that type further, and no rule says so.
    pub(super) fn elements_fixed_later(&mut self) {
        if self.faults.is_empty() {
            return;
        }
        // What has a finding beside it may take the type away again, and then nothing says so.
        let said = self.faults.iter().any(|f| f.code == "E-TYP-01");
        for id in std::mem::take(&mut self.open_elements) {
            if let Some(of) = self.now(self.known[id].given).any_type()
                && match self.types.innermost(of) {
                    Type::Var(v) => !said && self.types.is_given_up(v),
                    _ => true,
                }
            {
                self.unstated(COLLECTION_FINDINGS);
            }
        }
    }

    /// A `for-each`: a list of what its body gives, or a pool over a pool (EACH-03).
    pub(super) fn check_for_each(&mut self, id: usize) -> Node {
        let Role::ForEach {
            pairs, key, body, ..
        } = &self.scoped.roles[id]
        else {
            unreachable!("the node is a for-each")
        };
        let line = self.line(id);
        let (last, before_last) = body.split_last().expect("a body has an expression");
        if let Some(key) = *key {
            self.key(key);
        }
        self.unit_before_last(before_last);
        let collections: Vec<usize> = pairs.iter().map(|&(_, k)| k).collect();
        let mut node = self.over(&collections);
        for &k in key.iter().chain(body) {
            node.take(self.known[k]);
        }
        let of = self.known[*last];
        Self::typed_as(&mut node, of);
        // Whether it is a list hangs on its first collection.
        node.applied |= self.known[collections[0]].applied;
        let first = self.now(self.known[collections[0]].given);
        let body = self.now(of.given);
        node.given = match first {
            // What it gives is known once both its collection and its body are.
            Given::Typed(collection)
                if [first, body]
                    .iter()
                    .any(|of| matches!(of, Given::Typed(Type::Var(_)))) =>
            {
                let result = self.types.var(line);
                let element = of.given.any_type();
                let element = element.unwrap_or_else(|| self.given_up(line));
                self.later.push(Later::Each {
                    collection,
                    element,
                    result,
                    line,
                });
                Given::Typed(result)
            }
            given => {
                let kind = given.any_type().and_then(|t| self.types.as_collection(t));
                let kind = kind.map_or(ShapeKind::List, |(kind, _)| kind);
                // What follows from a first collection that is none, no rule says.
                let sound = matches!(given, Given::Typed(t)
                    if t == Type::Unknown || self.types.is_collection(t));
                if kind == ShapeKind::Pool
                    && let Some(of) = of.given.any_type()
                {
                    self.later.push(Later::Fixed { of, line });
                }
                // Whether a collection where the body expects a number is also one that the pool
                // does not carry (COLL-15), no rule says.
                if kind == ShapeKind::Pool
                    && matches!(of.given, Given::Spoiled(_))
                    && self.faults.iter().any(|f| f.code == "E-TYP-06")
                {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
                match (body, sound) {
                    (Given::Typed(Type::Unit), true) => Given::Typed(Type::Unit),
                    (body, _) if body.any_type() == Some(Type::Unit) => {
                        if !sound && matches!(given, Given::Typed(_)) {
                            self.unstated(COLLECTION_FINDINGS);
                        }
                        Given::Spoiled(Some(Type::Unit))
                    }
                    (Given::Typed(t), true) => {
                        let all = self.types.collection(kind, t);
                        self.list_or_pool(given.any_type(), all);
                        Given::Typed(all)
                    }
                    (t, _) => {
                        let t = t.any_type().unwrap_or_else(|| self.given_up(line));
                        Given::Spoiled(Some(self.types.collection(kind, t)))
                    }
                }
            }
        };
        self.no_function(node.given, node.named, "E-FUNKTION-02", line);
        node
    }

    /// The `for-each` whose body is of the type `Unit`: they are, too (EFFECT-05).
    pub(super) fn each_of_units(&mut self) -> HashSet<usize> {
        let roles = self.scoped.roles.iter().enumerate();
        roles
            .filter(|(_, role)| matches!(role, Role::ForEach { .. }))
            .map(|(id, _)| id)
            .filter(|&id| self.now(self.known[id].given).any_type() == Some(Type::Unit))
            .collect()
    }

    /// The last expression in the body of each `for-each` over a pool, and those of any that have no
    /// type here but by what a port or a Control gives.
    pub(super) fn bodies_over_pools(&mut self) -> (HashSet<usize>, HashSet<usize>) {
        let (mut over_pools, mut untyped) = (HashSet::new(), HashSet::new());
        let read = self.what_readers_give();
        for role in &self.scoped.roles {
            let Role::ForEach { pairs, body, .. } = role else {
                continue;
            };
            let last = *body.last().expect("a body has an expression");
            if read.contains(&last) {
                untyped.insert(last);
            }
            let first = self.known[pairs[0].1].given.any_type();
            let first = first.map(|of| self.types.now(of));
            let kind = first.and_then(|of| self.types.as_collection(of));
            if matches!(kind, Some((ShapeKind::Pool, _))) {
                over_pools.insert(last);
            }
        }
        (over_pools, untyped)
    }

    /// A type that no one looks for, as the expression that would have it has a finding.
    fn given_up(&mut self, line: u32) -> Type {
        let t = self.types.var(line);
        self.types.give_up(t);
        t
    }

    /// The expression after `:key`.
    fn key(&mut self, key: usize) {
        let line = self.line(key);
        match self.now(self.known[key].given) {
            Given::Typed(of) => self.later.push(Later::Key { of, line }),
            given => {
                self.passed_over = true;
                let t = given.any_type();
                if t.is_some_and(|t| !self.is_a_key(t)) {
                    self.unstated(NUMBER_OF_FINDINGS);
                }
            }
        }
    }

    /// Whether values of this type are keys (EACH-21), as far as the type is known.
    pub(super) fn is_a_key(&mut self, of: Type) -> bool {
        match self.types.now(of) {
            Type::Number(group) => self.numbers.kind(group) != Some(Number::Float),
            Type::String | Type::Id | Type::Var(_) | Type::Unknown => true,
            Type::Defined(of) => self.is_an_enum_of_keys(of),
            _ => false,
        }
    }

    /// EACH-24: an enum is a key where every part of every payload is one.
    fn is_an_enum_of_keys(&mut self, of: usize) -> bool {
        let (mut todo, mut seen) = (vec![of], HashSet::from([of]));
        while let Some(of) = todo.pop() {
            let Parts::Enum(cases) = &self.scoped.types[of].parts else {
                return false;
            };
            for part in cases.iter().flatten() {
                match part {
                    Declared::Int | Declared::String | Declared::Id => {}
                    Declared::Named(of) if seen.insert(*of) => todo.push(*of),
                    Declared::Named(_) => {}
                    // The definition has the finding (TYPE-09).
                    Declared::Untyped => self.unstated(RECORD_FINDINGS),
                    _ => return false,
                }
            }
        }
        true
    }

    /// What is found by the kinds and the lengths of the collections.
    pub(super) fn each_by_kind(&mut self) {
        let scoped = self.scoped;
        if !scoped
            .roles
            .iter()
            .any(|r| matches!(r, Role::ForEach { .. }))
        {
            return;
        }
        let lengths = self.lengths();
        // Which findings a rule has given and whether it stopped at a question: in what order, no
        // rule says.
        let mut found = [false; 4];
        let mut open = [false; 4];
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::ForEach {
                pairs, key, wrap, ..
            } = role
            else {
                continue;
            };
            let line = self.line(id);
            let kinds: Vec<Kind> = pairs.iter().map(|&(_, k)| self.kind_of_a(k)).collect();
            let pool = |kind: &Kind| kind.is(Kinds::POOL);
            let gpu_pool = |kind: &Kind| kind.is(Kinds::GPU_POOL);
            if self.gpu_pool_unseen(pairs[0].1) {
                self.unstated(GPU_BODIES);
            }
            if key.is_some() {
                match kinds[0] {
                    Kind::Open => {
                        open[0] = true;
                        let reason = self.may_be_a_seq(pairs[0].1);
                        self.stops_later(reason);
                    }
                    Kind::Lost => self.beside_a_finding(pairs[0].1),
                    kind if kind.is(Kinds::SEQ) => {
                        found[0] = true;
                        self.found("E-SAMMLUNG-06", line);
                    }
                    kind if kind.is(Kinds::POOL) => {
                        found[0] = true;
                        self.found("E-SAMMLUNG-03", line);
                    }
                    // GPU-26.
                    kind if kind.is(Kinds::GPU_POOL) => {
                        found[0] = true;
                        self.found("E-GPU-01", line);
                    }
                    _ => {}
                }
            }
            if kinds.len() > 1 {
                for (&(_, k), &kind) in pairs.iter().zip(&kinds) {
                    match kind {
                        Kind::Open => {
                            open[1] = true;
                            let reason = self.may_be_a_seq(k);
                            self.stops_later(reason);
                        }
                        Kind::Lost => self.beside_a_finding(k),
                        _ => {}
                    }
                }
                let pools = kinds.iter().filter(|&kind| pool(kind)).count();
                if pools > 1 {
                    found[1] = true;
                    self.found("E-SAMMLUNG-04", line);
                }
                let on_the_gpu = kinds.iter().filter(|&kind| gpu_pool(kind)).count();
                // GPU-38.
                if on_the_gpu > 0 && on_the_gpu + pools > 1 {
                    found[1] = true;
                    self.found("E-GPU-10", line);
                }
                let pools = pools + on_the_gpu;
                if pools > 0 && pools < kinds.len() {
                    let pool = |kind: &Kind| pool(kind) || gpu_pool(kind);
                    let shown = |kind: &Kind| matches!(kind, Kind::Shown(_)) && !pool(kind);
                    // COLL-21 speaks of a list, whether the text shows it or the type.
                    if !kinds.iter().any(shown) {
                        self.unstated(COLLECTION_FINDINGS);
                    }
                    found[1] = true;
                    self.found("E-SAMMLUNG-05", line);
                }
            }
            let shown_pool = |kind: &Kind| matches!(kind, Kind::Shown(of) if [Kinds::POOL, Kinds::GPU_POOL].contains(of));
            let known: Vec<Option<u64>> = pairs.iter().map(|&(_, k)| lengths[k]).collect();
            if kinds.len() > 1 && !wrap && !kinds.iter().any(shown_pool) {
                if known.contains(&None) {
                    open[2] = true;
                    self.stops_later(LENGTH);
                } else if known.iter().any(|&length| length != known[0]) {
                    found[2] = true;
                    self.found("W-HINWEIS-05", line);
                }
            }
            if key.is_none() && known.contains(&None) && !shown_pool(&kinds[0]) {
                match scoped.state_of_elements[id] {
                    ElementState::None => {}
                    // COLL-57 and EACH-39 do not name a bare name, FN-16 no state.
                    ElementState::Named => self.unstated(COLLECTION_FINDINGS),
                    ElementState::Some => {
                        open[3] = true;
                        self.stops_later(LENGTH);
                    }
                }
            }
        }
        if found.iter().zip(&open).any(|(&found, &open)| found && open) {
            self.unstated(COLLECTION_FINDINGS);
        }
    }

    /// The kind of a collection does not show, as it has a finding: whether another one follows
    /// from its kind, no rule says.
    fn beside_a_finding(&mut self, collection: usize) {
        if let Given::Spoiled(Some(t)) = self.now(self.known[collection].given)
            && (matches!(t, Type::Var(_)) || self.types.is_collection(t))
        {
            self.unstated(NUMBER_OF_FINDINGS);
        }
    }

    fn kind_of_a(&mut self, collection: usize) -> Kind {
        if let Some(kind) = self.kinds()[collection].only() {
            return Kind::Shown(kind);
        }
        // In a field a `Seq` is stored as a list (COLL-08).
        let path = self
            .tree
            .leaf(collection)
            .is_some_and(|text| text.contains('.'));
        let seqs = self.has_a_seq() && !path;
        match self.now(self.known[collection].given) {
            Given::Typed(t) => match self.types.as_collection(t) {
                Some((ShapeKind::Pool, _)) => match self.lies_on_the_gpu(collection) {
                    Some(true) => Kind::Typed(Kinds::GPU_POOL),
                    Some(false) => Kind::Typed(Kinds::POOL),
                    None => Kind::Lost,
                },
                Some((ShapeKind::List, _)) if seqs => Kind::Open,
                Some((ShapeKind::List, _)) => Kind::Typed(Kinds::LIST),
                _ => Kind::Lost,
            },
            _ => Kind::Lost,
        }
    }

    /// Whether the pool here lies on the GPU: as the text shows it, or else where all pools of the
    /// program lie on one side; the type does not say it (box `pool-domains`).
    pub(super) fn lies_on_the_gpu(&self, pool: usize) -> Option<bool> {
        match self.scoped.kinds.get(pool).map(|of| of.if_any()) {
            Some(Some(of)) => Some(of == Kinds::GPU_POOL),
            // No pool lies there.
            None => Some(false),
            Some(None) => {
                let mut roles = self.scoped.roles.iter();
                let on_the_cpu =
                    |role: &Role| matches!(role, Role::Pool { kind, .. } if !kind.on_the_gpu);
                (!roles.any(on_the_cpu)).then_some(true)
            }
        }
    }

    /// Whether a `for-each` goes over a pool that lies on the GPU, or may, and the text does not show
    /// it: its body is one of the GPU then (GPU-05), and the model does not look at it as one. The same
    /// where only the text shows one and the types say otherwise.
    fn gpu_pool_unseen(&mut self, first: usize) -> bool {
        let shown =
            self.scoped.kinds.get(first).and_then(|of| of.if_any()) == Some(Kinds::GPU_POOL);
        let given = self.known[first].given.any_type();
        let is_one = given.is_some_and(|of| {
            let of = self.types.now(of);
            matches!(self.types.as_collection(of), Some((ShapeKind::Pool, _)))
        });
        match shown {
            true => self.kinds()[first].only() != Some(Kinds::GPU_POOL),
            false => is_one && self.lies_on_the_gpu(first) != Some(false),
        }
    }

    /// Whether the program forms a `Seq`.
    pub(super) fn has_a_seq(&self) -> bool {
        self.scoped.roles.iter().any(|role| {
            let Role::Operation { of, .. } = role else {
                return false;
            };
            matches!(of, Operation::Range | Operation::Bounded)
        })
    }

    /// The length of each collection, where the text writes it out (COLL-54).
    pub(super) fn lengths(&self) -> Vec<Option<u64>> {
        let scoped = self.scoped;
        let mut of = vec![None; scoped.roles.len()];
        for &id in &scoped.order {
            of[id] = match &scoped.roles[id] {
                Role::List(items) => Some(items.len() as u64),
                Role::Empty(_) => Some(0),
                Role::Operation {
                    of: Operation::Range,
                    args,
                    options,
                } if options.is_empty() => match args[..] {
                    [only] => self.tree.leaf(only).and_then(whole),
                    _ => None,
                },
                Role::Name(used) if self.tree.leaf(id).is_some_and(|t| !t.contains('.')) => {
                    of[scoped.bindings[scoped.uses[*used].binding].expression]
                }
                _ => None,
            };
        }
        of
    }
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
