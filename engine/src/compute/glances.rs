//! What the expressions give, for whoever looks into the program ([`crate::glance`]).
//!
//! Some ticks are looked at, about ten in a second. Of such a tick it takes what each expression gave, by the call in which it
//! lies: an account. In between it only keeps what else would be missed, events and what was true for a moment.
//!
//! A look changes nothing. While someone works on the program, the tick that is looked at computes operators one by one that
//! else are one formula ([`super::formula`]), which gives the same bits and counts the same. Whatever else is computed for a
//! look, which is what stands ([`super::stands`]), counts towards no limit, and there is no more of it in a tick than
//! [`A_LOOK`]. In a show nothing is computed for a look.
//!
//! What stands is as it was when it was computed, and so is all that lies in it. So the account of an expression in it holds
//! as long as it stands, if a tick was looked at that computed the whole of it ([`Content`]). Where that is not so, nobody
//! knows what is in it: then of an expression that may lie there nothing is said, or that there may be more places.
//!
//! The accounts are no state of the program: nothing but the look reads them.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::{Rc, Weak};

use super::Walk;
use super::cells::{Key, Quick};
use super::instances::{Frame, lasts};
use super::lacking::Lacks;
use crate::Value;
use crate::column::{Column, Data, Mask};
use crate::glance::{Glance, Watching};
use crate::read::Tree;
use crate::scope::{Role, Scoped, Stay};

/// Of how many expressions it keeps an account that no tick computes any more.
const MOST: usize = 1 << 16;

/// How many steps a tick makes at most only for a look: one or two thousandths of a second.
const A_LOOK: u64 = 1 << 20;

/// How often what stands is computed once more because something in it was too much for the look before.
const PATIENCE: u32 = 8;

/// An expression, by the instance in which it lies. An instance that lives only for a tick has another number in the next
/// one, so it goes by the place in one that lasts from which it was called: then the expression is one with all others that
/// were called from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Place {
    node: usize,
    instance: usize,
    /// The node there from which it was called; none for the instance itself.
    from: Option<usize>,
}

impl Place {
    fn of((instance, node): Key) -> Place {
        Place {
            node,
            instance,
            from: None,
        }
    }
}

/// The accounts of the expressions of one island.
#[derive(Default)]
pub(crate) struct Glances {
    keeps: bool,
    /// Whether the tick that is computed is looked at.
    looks: bool,
    /// The last tick, as [`Cells::ticks`](super::Cells) counts them, and the last one that was looked at.
    now: u64,
    looked: u64,
    of: HashMap<Place, Account, Quick>,
    /// For each instance that lasts the node at which its code begins, and what it was called from.
    instances: HashMap<usize, (usize, Key), Quick>,
    /// For each of the others in this tick what it was called from.
    fleeting: HashMap<usize, Key, Quick>,
    /// The code that was called at a node.
    called: BTreeSet<[usize; 2]>,
    /// What stands in this tick, and in which lanes.
    stands: HashMap<Key, Vec<bool>, Quick>,
    /// What this tick has computed in one go, so that nothing is known of what lies in it.
    closed: HashSet<Key, Quick>,
    /// What is computed, although something in it stands of which nothing is known.
    missed: HashSet<Key, Quick>,
    times_missed: HashMap<Key, u32, Quick>,
    /// How many steps are left for the look.
    left: u64,
    /// The events that came last at a node, and in which tick.
    came: HashMap<usize, (u64, Glance), Quick>,
    /// The nodes that were true since the last look.
    were_true: HashSet<usize, Quick>,
}

/// What is known of an expression at its place.
struct Account {
    /// The tick that was looked at and had a value of it last, or none and why.
    last: u64,
    /// The last look for which it still gave that.
    held: u64,
    content: Content,
    /// What may stand has its value here, by which one knows it again, and the lanes in which it was computed.
    value: Option<(Weak<Column>, Mask)>,
    sum: Sum,
}

/// Since when what lies in an expression is as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Content {
    /// It was computed as a whole in this tick, which was looked at.
    Of(u64),
    Unknown,
}

/// What the code around an expression does.
#[derive(Clone, Copy)]
enum Around {
    /// What lies in it is that of this tick. If a later one has asked for some of it, to find out whether all of it stands,
    /// that gave the same.
    IsOf(u64),
    /// It has its value, but nobody knows what lies in it.
    Unknown,
    /// Nothing asks for it.
    Rests,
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
    /// Whether there may be more places, of which nothing is known.
    pub(crate) more: bool,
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

impl Account {
    /// What lies in it, if that is so around it.
    fn within(&self, around: Around) -> Around {
        match (around, self.content) {
            (Around::IsOf(tick), _) if self.last < tick => Around::Rests,
            (Around::IsOf(_), Content::Of(tick)) => Around::IsOf(tick),
            (Around::IsOf(_), Content::Unknown) => Around::Unknown,
            (around, _) => around,
        }
    }

    /// Whether it is this value in these lanes of which it knows what lies in it.
    fn knows(&self, value: &Rc<Column>, lanes: &[bool]) -> bool {
        let is_it = |(of, all): &(Weak<Column>, Mask)| {
            std::ptr::eq(of.as_ptr(), Rc::as_ptr(value)) && all[..] == *lanes
        };
        self.content != Content::Unknown && self.value.as_ref().is_some_and(is_it)
    }
}

impl Glances {
    /// Those of an island at which nobody has looked yet; none where nobody wants to.
    pub(crate) fn new(watching: Watching) -> Option<Glances> {
        (watching != Watching::Not).then(|| Glances {
            keeps: watching == Watching::Keeps,
            ..Glances::default()
        })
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

    /// How many expressions it keeps an account of, each in all its places.
    pub(crate) fn places(&self) -> usize {
        self.of.len()
    }

    /// The next tick is looked at, or it is not.
    pub(crate) fn look(&mut self, looks: bool) {
        self.looks = looks;
    }

    /// The place in an instance that lasts from which this one was called, straight or through others.
    fn called_from(&mut self, instance: usize) -> Option<Key> {
        let mut at = *self.fleeting.get(&instance)?;
        let mut way = vec![instance];
        while !lasts(at.0) {
            way.push(at.0);
            at = *self.fleeting.get(&at.0)?;
        }
        for of in way {
            self.fleeting.insert(of, at);
        }
        Some(at)
    }

    /// Takes the events and what is true for a moment.
    fn notes(&mut self, frame: &Frame) {
        for (node, column, _) in frame.all_computed() {
            let Some(column) = column else { continue };
            let mut on = (0..column.active.len()).filter(|&lane| column.active[lane]);
            match &column.data {
                Data::Events(of) => {
                    if let Some(lane) = on.rfind(|&lane| !of[lane].values.is_empty()) {
                        let came = Glance::of(&column.data, lane);
                        self.came.insert(node, (self.now, came));
                    }
                }
                Data::Bool(of) if on.any(|lane| of[lane]) => _ = self.were_true.insert(node),
                _ => {}
            }
        }
    }

    /// Takes what an instance has computed in this tick.
    fn takes(&mut self, instance: usize, frame: &Frame, roles: &[Role], stays: &[Stay]) {
        self.notes(frame);
        if !self.looks || frame.computes_on_the_gpu() {
            // There it computes for texels.
            return;
        }
        let is_lasting = lasts(instance);
        let (instance_of, from) = match is_lasting {
            true => (instance, None),
            false => match self.called_from(instance) {
                Some((of, node)) => (of, Some(node)),
                None => return,
            },
        };
        for (node, column, lacks) in frame.all_computed() {
            let may_stand = is_lasting && stays[node] == Stay::Stands;
            if !may_stand && !gives_something_to_see(&roles[node]) {
                continue;
            }
            let at = (instance, node);
            let place = Place {
                node,
                instance: instance_of,
                from,
            };
            let sum = Sum::of(column.map(|of| &**of), lacks);
            let before = self.of.get_mut(&place);
            if let Some(account) = before
                && account.last == self.now
            {
                account.sum.takes(&sum);
                if is_lasting || self.closed.contains(&at) {
                    // Which of the two something in it belongs to nobody knows.
                    account.content = Content::Unknown;
                }
                continue;
            }
            let is_unknown = self.closed.contains(&at) || self.missed.contains(&at);
            let content = match (is_unknown, self.stands.get(&at), column) {
                (true, ..) => Content::Unknown,
                (_, None, _) => Content::Of(self.now),
                (_, Some(stands), Some(column)) => {
                    let account = self.of.get(&place);
                    let account = account.filter(|_| stands[..] == *column.active);
                    let account = account.filter(|of| of.knows(column, &column.active));
                    account.map_or(Content::Unknown, |of| of.content)
                }
                (_, Some(_), None) => Content::Unknown,
            };
            let value = column.filter(|_| may_stand);
            let account = Account {
                last: self.now,
                held: self.now,
                content,
                value: value.map(|of| (Rc::downgrade(of), Rc::clone(&of.active))),
                sum,
            };
            self.of.insert(place, account);
        }
    }

    /// What there is to see of each expression, in the order of the nodes.
    pub(crate) fn given(&mut self, tree: &Tree<'_>, scoped: &Scoped, stays: &[Stay]) -> Vec<Given> {
        let mut places: Vec<Place> = self.of.keys().copied().collect();
        places.sort_unstable();
        let mut known = Known::default();
        let is = |place: &Place, known: &mut Known| {
            let around = self.around(*place, tree, stays, known);
            match around {
                Around::IsOf(tick) if self.of[place].last < tick => Around::Rests,
                around => around,
            }
        };
        let is: Vec<Around> = places.iter().map(|of| is(of, &mut known)).collect();
        let hides = places.iter().zip(&is).filter(|(place, is)| {
            matches!(is, Around::IsOf(_)) && self.of[place].content == Content::Unknown
        });
        let hides: BTreeSet<usize> = hides.map(|(place, _)| place.node).collect();
        let may_run_unseen = self.lies_in(&hides, scoped);
        for (place, _) in places
            .iter()
            .zip(&is)
            .filter(|(_, is)| matches!(is, Around::IsOf(_)))
        {
            self.of.get_mut(place).expect("it is there").held = self.looked;
        }
        let mut out = Vec::new();
        let mut begin = 0;
        for of in places.chunk_by(|a, b| a.node == b.node) {
            let is = &is[begin..begin + of.len()];
            begin += of.len();
            let node = of[0].node;
            if !gives_something_to_see(&scoped.roles[node]) {
                continue;
            }
            let runs = of.iter().zip(is);
            let runs = runs.filter(|(_, is)| matches!(is, Around::IsOf(_)));
            let runs: Vec<&Account> = runs.map(|(place, _)| &self.of[place]).collect();
            let is_unknown = is.iter().any(|is| matches!(is, Around::Unknown));
            let more = is_unknown || may_run_unseen[node];
            let came = self.came.get(&node);
            let came = came.map(|(tick, came)| (came.clone(), self.now.saturating_sub(*tick)));
            if !runs.is_empty() {
                let mut sum = Sum::default();
                runs.iter().for_each(|of| sum.takes(&of.sum));
                if let (1, Some(Glance::Value(Value::Bool(is_true)))) = (sum.places, &mut sum.first)
                {
                    *is_true |= self.were_true.contains(&node);
                }
                out.push(Given {
                    node,
                    places: sum.places,
                    more,
                    gives: sum.first,
                    range: sum.range.filter(|_| sum.places > 1),
                    lacks: sum.lacks,
                    rests: None,
                    came,
                });
            } else if more {
                // Another island may know something of it.
                out.push(Given {
                    node,
                    places: 0,
                    more,
                    gives: None,
                    range: None,
                    lacks: None,
                    rests: None,
                    came,
                });
            } else if self.keeps
                && let Some(account) = of.iter().map(|of| &self.of[of]).max_by_key(|of| of.held)
            {
                out.push(Given {
                    node,
                    places: 0,
                    more,
                    gives: account.sum.first.clone(),
                    range: None,
                    lacks: None,
                    rests: Some(self.now.saturating_sub(account.held)),
                    came,
                });
            }
        }
        self.were_true.clear();
        if self.of.len() > MOST {
            // Those that go on are as many as the engine computes at most.
            let looked = self.looked;
            self.of.retain(|_, account| account.held == looked);
        }
        out
    }

    /// What the code around this place does.
    fn around(&self, place: Place, tree: &Tree<'_>, stays: &[Stay], known: &mut Known) -> Around {
        // From the inside out, up to one of which that is known or around which nothing may stand.
        let mut way = Vec::new();
        let mut around = Around::IsOf(self.looked);
        let mut at = place;
        while let Some(outer) = self.stands_around(at, tree, stays, known) {
            if let Some(&is) = known.within.get(&outer) {
                around = is;
                break;
            }
            way.push(outer);
            at = outer;
        }
        while let Some(at) = way.pop() {
            around = self.of[&at].within(around);
            known.within.insert(at, around);
        }
        around
    }

    /// The expression around this one that may stand by itself, the next one outward, also around the call that computes it.
    fn stands_around(
        &self,
        place: Place,
        tree: &Tree<'_>,
        stays: &[Stay],
        known: &mut Known,
    ) -> Option<Place> {
        let is_it = |at: Key| {
            let place = Place::of(at);
            (stays[at.1] == Stay::Stands && self.of.contains_key(&place)).then_some(place)
        };
        let mut at = (place.instance, place.node);
        if let Some(from) = place.from {
            // Nothing stands by itself in an instance that is gone with the tick.
            at.1 = from;
            if let Some(found) = is_it(at) {
                return Some(found);
            }
        }
        let mut way = Vec::new();
        let found = loop {
            let begin = self.instances.get(&at.0);
            let outer = tree.parent(at.1).map(|node| (at.0, node));
            at = match (begin, outer) {
                (Some(&(base, from)), _) if at.1 == base || outer == Some((at.0, base)) => {
                    if let Some(&found) = known.around.get(&at.0) {
                        break found;
                    }
                    way.push(at.0);
                    from
                }
                (_, Some(outer)) => outer,
                (_, None) => break None,
            };
            if let Some(found) = is_it(at) {
                break Some(found);
            }
        };
        known.around.extend(way.into_iter().map(|of| (of, found)));
        found
    }

    /// For each node whether it lies in one of these, or in code that one of them calls.
    fn lies_in(&self, these: &BTreeSet<usize>, scoped: &Scoped) -> Vec<bool> {
        let mut lies = vec![false; scoped.roles.len()];
        let mut todo: Vec<(usize, bool)> = these.iter().map(|&node| (node, false)).collect();
        while let Some((node, itself)) = todo.pop() {
            let first = node + usize::from(!itself);
            for within in first..scoped.ends[node] {
                if !std::mem::replace(&mut lies[within], true) {
                    self.calls(within, scoped, &mut todo);
                }
            }
            if !itself {
                self.calls(node, scoped, &mut todo);
            }
        }
        lies
    }

    /// The code that this node calls, as far as the text says so or a look has seen it.
    fn calls(&self, node: usize, scoped: &Scoped, into: &mut Vec<(usize, bool)>) {
        if let Role::Call { defop, .. } | Role::Bare { defop, .. } = scoped.roles[node] {
            into.push((scoped.defops[defop].node, true));
        }
        let seen = self.called.range([node, 0]..=[node, usize::MAX]);
        into.extend(seen.map(|&[_, base]| (base, true)));
    }
}

/// What is found out once for many places.
#[derive(Default)]
struct Known {
    /// Of what may stand what lies in it.
    within: HashMap<Place, Around, Quick>,
    /// For each instance what may stand around its call.
    around: HashMap<usize, Option<Place>, Quick>,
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
    /// Whether someone looks at what each expression gives in this tick, so that each is computed by itself.
    pub(super) fn is_looked_at(&self) -> bool {
        let looks = |of: &&mut Glances| of.keeps && of.looks;
        self.turn.glances.as_ref().is_some_and(looks)
    }

    /// A tick begins into which someone may look.
    pub(super) fn begins_a_look(&mut self) {
        let Some(glances) = &mut self.turn.glances else {
            return;
        };
        glances.now = self.cells.ticks;
        if glances.looks {
            glances.looked = glances.now;
            glances.left = A_LOOK;
            glances.fleeting.clear();
            glances.stands.clear();
            glances.closed.clear();
            glances.missed.clear();
        }
    }

    /// This instance computes for what stands at this place: the code that begins at `base`.
    pub(super) fn is_made_for(&mut self, instance: usize, base: usize, at: Key) {
        if let Some(glances) = &mut self.turn.glances
            && glances.looks
        {
            match lasts(instance) {
                true => _ = glances.instances.insert(instance, (base, at)),
                false => _ = glances.fleeting.insert(instance, at),
            }
            glances.called.insert([at.1, base]);
        }
    }

    /// What lies in this expression is computed, but not node by node.
    pub(super) fn is_computed_in_one_go(&mut self, at: Key) {
        if let Some(glances) = &mut self.turn.glances
            && glances.looks
        {
            glances.closed.insert(at);
        }
    }

    /// This expression has a value in these lanes without having been computed.
    pub(super) fn is_seen_to_stand(&mut self, at: Key, lanes: &[bool]) {
        if let Some(glances) = &mut self.turn.glances
            && glances.looks
        {
            let stands = glances.stands.entry(at).or_default();
            stands.resize(stands.len().max(lanes.len()), false);
            for (stands, on) in stands.iter_mut().zip(lanes) {
                *stands |= on;
            }
        }
    }

    /// Whether an expression that stands in some of these lanes is computed in all of them all the same, because whoever
    /// looks does not know what lies in it. Its value took so many steps.
    pub(super) fn is_computed_for_a_look(
        &mut self,
        at: Key,
        (value, steps): (&Rc<Column>, u64),
        [stands, active]: [&[bool]; 2],
    ) -> bool {
        // Another raster would take its place on the GPU.
        if !self.is_looked_at() || !stands.contains(&true) || value.data.has_rasters() {
            return false;
        }
        let around = self.computed_around();
        let glances = self.turn.glances.as_mut().expect("someone looks");
        let account = glances.of.get(&Place::of(at));
        if stands == active && account.is_some_and(|of| of.knows(value, active)) {
            return false;
        }
        if let Some(left) = glances.left.checked_sub(steps) {
            glances.left = left;
            return true;
        }
        if steps <= A_LOOK {
            // The next look may have enough left for it, if it comes to it.
            for around in around {
                let times = glances.times_missed.entry(around).or_default();
                *times += 1;
                if *times <= PATIENCE {
                    glances.missed.insert(around);
                }
            }
        }
        false
    }

    /// Nobody in the tick reads this instance any more, so whoever looks into it does so now.
    pub(super) fn looks_at(&mut self, instance: usize) {
        if let (Some(glances), true) = (&mut self.turn.glances, self.frames.has(instance)) {
            let (roles, stays) = (&self.scoped.roles, &self.typed.stays.of);
            glances.takes(instance, &self.frames[&instance], roles, stays);
        }
    }

    /// The tick has computed everything.
    pub(super) fn ends_the_look(&mut self) {
        if let Some(glances) = &mut self.turn.glances {
            let (roles, stays) = (&self.scoped.roles, &self.typed.stays.of);
            for (instance, frame) in self.frames.all() {
                glances.takes(instance, frame, roles, stays);
            }
        }
    }
}
