//! What the expressions give, for whoever looks into the program ([`crate::glance`]).
//!
//! A look changes nothing: what is computed for it is what the tick computes anyway, or would without the short cuts. So
//! as long as someone looks, no formula takes several operators in one, as only the last of them has a value then
//! ([`super::formula`]). What stands is not computed for a look ([`super::stands`]): what an expression in it gave when it was
//! computed is still what it gives, so an account of that is kept from tick to tick. In a show no such account is kept,
//! and what the tick has not computed by itself cannot be seen.
//!
//! The accounts are no state of the program: nothing but the look reads them.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use super::Walk;
use super::cells::{Key, Quick};
use super::instances::{Frame, lasts};
use super::lacking::Lacks;
use crate::Value;
use crate::column::{Column, Data};
use crate::glance::{Glance, Many, Watching};
use crate::read::Tree;
use crate::scope::{Role, Stay};

/// Of how many expressions it keeps an account, with those that no tick computes any more.
const MOST: usize = 1 << 16;

/// The number under which all instances are counted that live only for a tick.
const FLEETING: usize = usize::MAX;

/// The accounts of the expressions of one island.
#[derive(Default)]
pub(crate) struct Glances {
    keeps: bool,
    /// The tick that was looked at last, as [`Cells::ticks`](super::Cells) counts them.
    now: u64,
    of: HashMap<Key, Account, Quick>,
    /// For each instance the node at which its code begins, and what it was called from.
    instances: HashMap<usize, (usize, Key), Quick>,
    /// The same for the code of those that live only for a tick.
    fleeting: BTreeMap<usize, Key>,
    /// What was found to stand in this tick.
    stood: BTreeSet<Key>,
    /// Whether no tick was looked at yet.
    is_new: bool,
}

/// What is known of an expression in one instance.
struct Account {
    /// The tick that had a value of it last.
    last: u64,
    /// The one that computed it last, and did not only find that it stands.
    computed: u64,
    sum: Sum,
    /// Whether it was true since the account was given last.
    was_true: bool,
    /// The events that came last, and in which tick.
    came: Option<(u64, Glance)>,
}

/// What an expression gives in all its lanes together.
#[derive(Default)]
struct Sum {
    places: usize,
    first: Option<Glance>,
    range: Option<[f64; 2]>,
    lacks: Option<(Rc<str>, usize)>,
}

/// What there is to see of an expression.
pub(crate) struct Given {
    pub(crate) node: usize,
    pub(crate) places: usize,
    pub(crate) gives: Option<Glance>,
    pub(crate) range: Option<[f64; 2]>,
    pub(crate) lacks: Option<(Rc<str>, usize)>,
    /// For how many ticks nothing has asked for it.
    pub(crate) rests: Option<u64>,
    /// The events that came last, and how many ticks ago.
    pub(crate) came: Option<(Glance, u64)>,
}

impl Sum {
    fn of(column: Option<&Column>, lacks: Option<&Lacks>) -> Sum {
        let mut sum = Sum::default();
        if let Some(column) = column {
            let on = || (0..column.active.len()).filter(|&lane| column.active[lane]);
            sum.places = on().count();
            sum.first = on().next().map(|lane| Glance::of(&column.data, lane));
            let number = |lane: usize| match &column.data {
                Data::Int(of) => f64::from(of[lane]),
                Data::Float(of) => f64::from(of[lane]),
                _ => f64::NAN,
            };
            if sum.places > 1 && matches!(column.data, Data::Int(_) | Data::Float(_)) {
                on().for_each(|lane| sum.reaches([number(lane); 2]));
            }
        }
        for lack in lacks.into_iter().flatten().flatten() {
            sum.lacks_one(&lack.text, 1);
        }
        sum
    }

    fn reaches(&mut self, [least, most]: [f64; 2]) {
        if least.is_finite() && most.is_finite() {
            let [a, b] = self.range.unwrap_or([least, most]);
            self.range = Some([a.min(least), b.max(most)]);
        }
    }

    fn lacks_one(&mut self, text: &Rc<str>, places: usize) {
        let (_, all) = self.lacks.get_or_insert_with(|| (Rc::clone(text), 0));
        *all += places;
    }

    /// The smallest and the largest number in all places, if it gives numbers.
    fn numbers(&self) -> Option<[f64; 2]> {
        self.range.or(self.first.as_ref()?.number().map(|x| [x; 2]))
    }

    /// The same expression in more places.
    fn takes(&mut self, other: &Sum) {
        self.range = self.numbers();
        if let Some(range) = other.numbers() {
            self.reaches(range);
        }
        self.places += other.places;
        self.first = self.first.take().or_else(|| other.first.clone());
        if let Some((text, places)) = &other.lacks {
            self.lacks_one(text, *places);
        }
    }
}

impl Glances {
    /// Those of an island at which nobody has looked yet; none where nobody wants to.
    pub(crate) fn new(watching: Watching) -> Option<Glances> {
        (watching != Watching::Not).then(|| Glances {
            keeps: watching == Watching::Keeps,
            is_new: true,
            ..Glances::default()
        })
    }

    /// Whether the accounts go on from tick to tick.
    pub(crate) fn keep(&self) -> bool {
        self.keeps
    }

    /// Whether they are those for someone who looks in this way.
    pub(crate) fn are_for(&self, watching: Watching) -> bool {
        let keeps = match watching {
            Watching::Not => return false,
            Watching::Reads => false,
            Watching::Keeps => true,
        };
        self.keeps == keeps
    }

    fn key(instance: usize) -> usize {
        if lasts(instance) { instance } else { FLEETING }
    }

    /// Takes what an instance has computed in this tick.
    fn takes(&mut self, instance: usize, frame: &Frame, roles: &[Role]) {
        if frame.computes_on_the_gpu() {
            // It computes for texels.
            return;
        }
        let from = frame.call().or_else(|| {
            let around = frame.around()?;
            Some((around.0, frame.base()))
        });
        let from = from.map(|(around, node)| (Glances::key(around), node));
        let own = Glances::key(instance);
        match from {
            Some(from) if own == FLEETING => _ = self.fleeting.insert(frame.base(), from),
            Some(from) => _ = self.instances.insert(own, (frame.base(), from)),
            None => {}
        }
        for (node, column, lacks) in frame.all_computed() {
            if !gives_something_to_see(&roles[node]) {
                continue;
            }
            let at = (own, node);
            let sum = Sum::of(column, lacks);
            let is_true = matches!(sum.first, Some(Glance::Value(Value::Bool(true))));
            let came = match &sum.first {
                Some(Glance::Many(Many::Events, length, _)) if *length > 0 => sum.first.clone(),
                _ => None,
            };
            let came = came.map(|came| (self.now, came));
            let is_once_more = own == FLEETING;
            match self.of.get_mut(&at) {
                Some(account) if is_once_more && account.last == self.now => {
                    account.sum.takes(&sum);
                    account.was_true |= is_true;
                    account.came = came.or(account.came.take());
                }
                Some(account) => {
                    account.last = self.now;
                    if !self.stood.contains(&at) {
                        account.computed = self.now;
                    }
                    account.sum = sum;
                    account.was_true |= is_true;
                    account.came = came.or(account.came.take());
                }
                None => {
                    let account = Account {
                        last: self.now,
                        computed: self.now,
                        sum,
                        was_true: is_true,
                        came,
                    };
                    self.of.insert(at, account);
                }
            }
        }
    }

    /// What there is to see of each expression, in the order of the nodes.
    pub(crate) fn given(&mut self, tree: &Tree<'_>, stays: &[Stay]) -> Vec<Given> {
        let mut keys: Vec<Key> = self.of.keys().copied().collect();
        keys.sort_unstable_by_key(|&(instance, node)| (node, instance));
        let mut known = HashMap::default();
        let mut out = Vec::new();
        for of in keys.chunk_by(|a, b| a.1 == b.1) {
            let had = |key: &Key, known: &mut HashMap<Key, u64, Quick>| {
                (*key, self.had_a_value(*key, tree, stays, known))
            };
            let had: Vec<(Key, u64)> = of.iter().map(|key| had(key, &mut known)).collect();
            let runs = had.iter().filter(|(_, last)| *last == self.now);
            let mut runs = runs.map(|(key, _)| &self.of[key]).peekable();
            let node = of[0].1;
            if runs.peek().is_some() {
                let runs: Vec<&Account> = runs.collect();
                let mut sum = Sum::default();
                runs.iter().for_each(|of| sum.takes(&of.sum));
                if let ([alone], Some(Glance::Value(Value::Bool(is_true)))) =
                    (&runs[..], &mut sum.first)
                {
                    *is_true |= alone.was_true;
                }
                let came = runs.iter().filter_map(|of| of.came.as_ref());
                let came = came.max_by_key(|(tick, _)| *tick);
                out.push(Given {
                    node,
                    places: sum.places,
                    gives: sum.first,
                    range: sum.range.filter(|_| sum.places > 1),
                    lacks: sum.lacks,
                    rests: None,
                    came: came.map(|(tick, came)| (came.clone(), self.now - tick)),
                });
            } else if let Some(&(key, last)) = had.iter().max_by_key(|(_, last)| *last)
                && key.0 != FLEETING
            {
                let account = &self.of[&key];
                let came = account.came.as_ref();
                out.push(Given {
                    node,
                    places: 0,
                    gives: account.sum.first.clone(),
                    range: None,
                    lacks: None,
                    rests: Some(self.now - last),
                    came: came.map(|(tick, came)| (came.clone(), self.now - tick)),
                });
            }
        }
        for account in self.of.values_mut() {
            account.was_true = false;
        }
        if self.of.len() > MOST {
            let now = self.now;
            self.of.retain(|_, account| account.last == now);
        }
        out
    }

    /// The last tick in which the expression had a value: where it is a part of one that stands, that of this one, if it was
    /// computed with it.
    fn had_a_value(
        &self,
        key: Key,
        tree: &Tree<'_>,
        stays: &[Stay],
        known: &mut HashMap<Key, u64, Quick>,
    ) -> u64 {
        // From the inside out, up to one of which that is known or around which none stands.
        let mut way = vec![key];
        let mut outer: Option<(Key, u64)> = None;
        while outer.is_none()
            && let Some(around) = self.stands_around(way[way.len() - 1], tree, stays)
        {
            if around.0 == FLEETING && way.contains(&around) {
                // An operator that calls itself is around itself.
                break;
            }
            match known.get(&around) {
                Some(&last) => outer = Some((around, last)),
                None => way.push(around),
            }
        }
        while let Some(at) = way.pop() {
            let mut last = self.of[&at].last;
            if let Some((around, then)) = outer
                && self.of[&around].computed == last
            {
                last = then;
            }
            known.insert(at, last);
            outer = Some((at, last));
        }
        known[&key]
    }

    /// The expression around this one that may stand by itself, the next one outward, also around the call that computes it.
    fn stands_around(&self, (instance, node): Key, tree: &Tree<'_>, stays: &[Stay]) -> Option<Key> {
        let mut at = (instance, node);
        // One that calls itself, over others or not, has been met everywhere after that many calls.
        let mut calls = self.fleeting.len();
        loop {
            at = (at.0, tree.parent(at.1)?);
            let from = match at.0 {
                FLEETING => {
                    let from = self.fleeting.get(&at.1);
                    if from.is_some() {
                        calls = calls.checked_sub(1)?;
                    }
                    from
                }
                instance => {
                    let of = self.instances.get(&instance);
                    of.and_then(|(base, from)| (*base == at.1).then_some(from))
                }
            };
            at = from.copied().unwrap_or(at);
            if stays[at.1] == Stay::Stands && self.of.contains_key(&at) {
                return Some(at);
            }
        }
    }
}

/// Whether the node is an expression of which the text does not say itself what it gives.
fn gives_something_to_see(role: &Role) -> bool {
    !matches!(
        role,
        Role::Other
            | Role::Literal
            | Role::Arg
            | Role::Param
            | Role::Element
            | Role::Caught
            | Role::Fn { .. }
            | Role::Bare { .. }
    )
}

impl Walk<'_, '_, '_> {
    /// Whether someone looks at what each expression gives, so that each is computed by itself.
    pub(super) fn is_looked_at(&self) -> bool {
        self.turn.glances.as_ref().is_some_and(|of| of.keeps)
    }

    /// A tick begins into which someone may look.
    pub(super) fn begins_a_look(&mut self) {
        let Some(glances) = &mut self.turn.glances else {
            return;
        };
        glances.now = self.cells.ticks;
        glances.stood.clear();
        if !glances.keeps {
            glances.of.clear();
        } else if std::mem::take(&mut glances.is_new) {
            // Of what stood before nobody has seen what is in it.
            self.cells.stood.clear();
        }
    }

    /// This expression has a value without having been computed.
    pub(super) fn is_seen_to_stand(&mut self, at: Key) {
        if let Some(glances) = &mut self.turn.glances {
            glances.stood.insert(at);
        }
    }

    /// Nobody in the tick reads this instance any more, so whoever looks into it does so now.
    pub(super) fn looks_at(&mut self, instance: usize) {
        if let (Some(glances), true) = (&mut self.turn.glances, self.frames.has(instance)) {
            glances.takes(instance, &self.frames[&instance], &self.scoped.roles);
        }
    }

    /// The tick has computed everything.
    pub(super) fn ends_the_look(&mut self) {
        if let Some(glances) = &mut self.turn.glances {
            for (instance, frame) in self.frames.all() {
                glances.takes(instance, frame, &self.scoped.roles);
            }
        }
    }
}
