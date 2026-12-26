//! Where state arises, and where none may (`53-purity`): in a start value (PREV-06, PREV-09, EVERY-03,
//! ENTER-09, EACH-39, DEFOP-18), in a `fn` (FN-02, FN-12, FN-13, FN-15), behind `:key` (COLL-58), in an
//! operator that promises to be pure or calls itself (PURE-19, PURE-27), and in a method of an instance
//! (PURE-22); there and in a default nothing may read or act either (DEFOP-38). A place that lies in several
//! of them has a finding for each (PURE-09).
//!
//! What a `defop` brings to the places that name it: state (DEFOP-19), or the bit of the context that it
//! reads at its call (DEFOP-17).

use std::collections::{HashMap, HashSet};

use super::effect::Place;
use super::names::circles;
use super::{Context, Defop, Role, Scoped, Target, Walk};
use crate::civil::ReadBy;
use crate::part::FAULT;
use crate::read::Tree;

/// The reason to stop where there would be more findings than the engine counts: each place has its own
/// (PURE-09), so their number can grow with the square of the depth.
pub(crate) const MANY_FINDINGS: &str = "more findings than the engine counts";

/// How many findings on state a program may have before the engine stops with [`MANY_FINDINGS`]. So many
/// take less than a megabyte.
const MOST_FINDINGS: usize = 10_000;

/// The box of the model at an operator with state that is called at several places, one of them in a branch
/// (DEFOP-04).
const INSTANCES: &str = "instances";

/// The forms that read something of their surroundings (PORT-22, RAND-07).
const READERS: [&str; 11] = [
    "port", "control", "stored", "fired?", "random", "random2", "random3", "new-id", "ok?",
    "ready?", "age",
];

/// The forms that act (PORT-22).
const ACTS: [&str; 4] = ["send", "output", "emit", "Save"];

/// A place where a form has state, reads the bit of a context or names a `defop`, which may do both.
#[derive(Clone, Copy)]
pub(super) struct Site {
    pub(super) node: usize,
    /// The innermost branch or body of a `for-each` around, also around a `fn`.
    through: Option<usize>,
    starts: Reach,
    fns: Reach,
    /// Whether a `fn` is around.
    is_in_a_fn: bool,
    /// Whether a branch or a step of a `sequence` is around.
    pub(super) is_in_a_branch: bool,
    /// The same, but for the later cases of a `cond`: each is no branch of the `if` before it (COND-03).
    is_in_an_own_branch: bool,
}

/// How many of the start values, or of the `fn` and the `:key`, around a place hold what arises there.
#[derive(Clone, Copy)]
struct Reach {
    /// A cell.
    cell: usize,
    /// The bit of the innermost branch or element around.
    bit: usize,
}

/// A call or a bare name of a `defop` in the body of another: which one it names, and whether a branch or
/// the body of a `for-each` lies between.
#[derive(Clone, Copy)]
struct Named {
    defop: usize,
    is_inside: bool,
}

impl<'t, 'a> Walk<'t, 'a> {
    /// Notes a place, once the role of the node is known.
    pub(super) fn site(&mut self, node: usize, context: Context) {
        let around = |places: &[usize], end: Option<usize>| {
            end.map_or(0, |end| places.partition_point(|&place| place < end))
        };
        // The cell of a name lies where the name is bound (PREV-06, FN-02).
        let cells = match self.out.roles[node] {
            Role::Prev {
                target: Target::Name(used),
                delay: None,
                ..
            } => {
                let form = self.out.bindings[self.out.uses[used].binding].form();
                let after = Some(form + 1);
                [around(&self.starts, after), around(&self.fns, after)]
            }
            Role::Prev { .. } if self.out.unbound.contains(&node) => [0, 0],
            // Whose cell it is, nobody says; behind `:key` none may be (COLL-58).
            Role::Prev {
                target: Target::Unsaid(_),
                delay: None,
                ..
            } => [0, self.keys],
            _ => [self.starts.len(), self.fns.len()],
        };
        let [starts, fns] = [&self.starts, &self.fns].map(|of| around(of, context.through));
        self.sites.push(Site {
            node,
            through: context.through,
            starts: Reach {
                cell: cells[0],
                bit: starts,
            },
            fns: Reach {
                cell: cells[1],
                bit: fns,
            },
            is_in_a_fn: self.fns.len() > self.keys + self.pure,
            is_in_a_branch: context.is_in_a_branch,
            is_in_an_own_branch: context.is_in_an_own_branch,
        });
    }

    /// Where the walk stands at this node, for the findings on effects.
    pub(super) fn place(&self, node: usize) -> Place {
        Place {
            node,
            in_fn: !self.fns.is_empty(),
            // In the `:init` of a pool nothing may act either, as in a delegate (EFFECT-21).
            in_start: self.starts.len() > self.pools,
        }
    }

    /// Notes a call or a bare name of a `defop`.
    pub(super) fn name_of_defop(&mut self, node: usize, context: Context) {
        let place = self.place(node);
        self.out.effects.names.push(place);
        self.site(node, context);
    }

    /// The `defop` that a call or a bare name names.
    pub(super) fn named_at(&self, node: usize) -> Option<usize> {
        match self.out.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => Some(defop),
            _ => None,
        }
    }

    /// How many cells a form of the text has at a node.
    fn cells_at(&self, node: usize) -> usize {
        match &self.out.roles[node] {
            Role::Prev {
                target: Target::Unsaid(_),
                delay: None,
                ..
            } => 0,
            Role::Prev { .. } | Role::EveryWhen { .. } => 1,
            role => role.cells(),
        }
    }

    /// The places in a node.
    pub(super) fn sites_in(&self, node: usize) -> &[Site] {
        let first = self.sites.partition_point(|site| site.node < node);
        let end = self
            .sites
            .partition_point(|site| site.node < self.out.ends[node]);
        &self.sites[first..end]
    }

    /// The findings on state, once every body is read.
    pub(super) fn purity(&mut self) {
        self.sites.sort_by_key(|site| site.node);
        self.facts_of_defops();
        let mut found = Vec::new();
        for site in &self.sites {
            self.found_at(site, &mut found);
            if found.len() > MOST_FINDINGS {
                return self.unstated(MANY_FINDINGS);
            }
        }
        if self.has_a_bit_twice() {
            return self.unstated(FAULT);
        }
        self.found_in_defops(&mut found);
        self.found_in_defaults(&mut found);
        if found.len() > MOST_FINDINGS {
            return self.unstated(MANY_FINDINGS);
        }
        for (code, node) in found {
            self.found(code, self.line(node));
        }
    }

    /// What the start values, the `fn` and the `:key` around a place have for a finding.
    fn found_at(&self, site: &Site, found: &mut Vec<(&'static str, usize)>) {
        let node = site.node;
        let callee = self.named_at(node).map(|defop| &self.out.defops[defop]);
        let (starts, fns) = match (&self.out.roles[node], callee) {
            (_, Some(callee)) if callee.stateful => {
                // Outside of a `fn` the name itself is one with state (FN-15).
                let is_a_value = matches!(self.out.roles[node], Role::Bare { .. });
                if is_a_value && !site.is_in_a_fn {
                    found.push(("E-REIN-01", node));
                }
                (site.starts.cell, site.fns.cell)
            }
            (_, Some(callee)) if callee.reads => (site.starts.bit, site.fns.bit),
            (_, Some(_)) => return,
            (Role::Entered { .. }, _) => (site.starts.bit, site.fns.bit),
            (Role::Prev { .. }, _) => (site.starts.cell, site.fns.cell),
            _ => {
                let cells = self.cells_at(node);
                (cells * site.starts.cell, cells * site.fns.cell)
            }
        };
        let most = MOST_FINDINGS + 1;
        found.extend(std::iter::repeat_n(("E-REIN-05", node), starts.min(most)));
        found.extend(std::iter::repeat_n(("E-REIN-01", node), fns.min(most)));
    }

    /// How many cells arise at a place for each run of what stands at this node around it, such as a `fn`
    /// (RASTER-14).
    pub(super) fn cells_for(&self, site: &Site, function: usize) -> usize {
        let is_inside = site.through.is_some_and(|branch| branch > function);
        match self.out.roles[site.node] {
            Role::Prev {
                target: Target::Name(used),
                delay: None,
                ..
            } => {
                let form = self.out.bindings[self.out.uses[used].binding].form();
                usize::from(form >= function)
            }
            Role::Entered { .. } => usize::from(is_inside),
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let defop = &self.out.defops[defop];
                usize::from(defop.stateful || defop.reads && is_inside)
            }
            _ => self.cells_at(site.node),
        }
    }

    /// RASTER-14: the delegate of a `generate` computes for each texel and has no state.
    pub(super) fn state_in_delegates(&mut self) {
        let mut found = Vec::new();
        for &delegate in &self.out.delegates {
            if !matches!(
                self.out.roles[delegate],
                Role::Fn { .. } | Role::Bare { .. }
            ) {
                continue;
            }
            for site in self.sites_in(delegate) {
                let cells = self.cells_for(site, delegate);
                found.extend(std::iter::repeat_n(self.line(site.node), cells));
            }
            if found.len() > MOST_FINDINGS {
                return self.unstated(MANY_FINDINGS);
            }
        }
        for line in found {
            self.found("E-LIFT-02", line);
        }
    }

    /// The `defop` in whose body or defaults a node lies, if it lies in one.
    pub(super) fn lies_in(&self, node: usize) -> Option<usize> {
        self.out.defop_around(node)
    }

    /// Which `defop` lies on a circle of calls (PURE-25), which has state (DEFOP-19) and which reads
    /// `(entered?)` at its call (DEFOP-17), itself or through those it names.
    fn facts_of_defops(&mut self) {
        let count = self.out.defops.len();
        let mut named: Vec<Vec<Named>> = vec![Vec::new(); count];
        let (mut reads, mut cells) = (vec![false; count], vec![false; count]);
        let mut calls = vec![0usize; count];
        for site in &self.sites {
            let callee = self.named_at(site.node);
            if let (Some(callee), Role::Call { .. }) = (callee, &self.out.roles[site.node]) {
                calls[callee] += 1;
            }
            let Some(of) = self.lies_in(site.node) else {
                continue;
            };
            let is_inside = self.is_a_bit_of(site, of);
            match callee {
                Some(defop) => named[of].push(Named { defop, is_inside }),
                None => {
                    reads[of] |=
                        matches!(self.out.roles[site.node], Role::Entered { .. }) && !is_inside;
                    cells[of] |= self.cells_in(site, of) > 0;
                }
            }
        }
        let mut every: Vec<Vec<usize>> = named
            .iter()
            .map(|of| of.iter().map(|to| to.defop).collect())
            .collect();
        let outside: Vec<Vec<usize>> = named
            .iter()
            .map(|of| {
                of.iter()
                    .filter(|to| !to.is_inside)
                    .map(|to| to.defop)
                    .collect()
            })
            .collect();
        spread(&outside, &mut reads);
        for (of, named) in named.iter().enumerate() {
            // The bit of an own branch is state of this operator (DEFOP-18).
            cells[of] |= named.iter().any(|to| to.is_inside && reads[to.defop]);
        }
        let mut stateful = cells.clone();
        spread(&every, &mut stateful);
        for (of, circle) in circles(&every).into_iter().enumerate() {
            let defop = &mut self.out.defops[of];
            (defop.circle, defop.stateful) = (circle, stateful[of]);
            (defop.reads, defop.has_cells) = (reads[of], cells[of]);
        }
        for (of, next) in every.iter_mut().enumerate() {
            next.extend(self.defined_methods(of));
            next.extend(self.mixing_methods(of));
        }
        for (of, circle) in circles(&every).into_iter().enumerate() {
            self.out.defops[of].is_counted = circle.is_some();
        }
        let several = self.out.defops.iter().zip(calls);
        let mut several = several.filter(|(of, calls)| of.stateful && *calls > 1);
        if let Some(call) = several.find_map(|(of, _)| of.resting) {
            self.open_at(call, INSTANCES);
        }
    }

    /// The method of each instance that a method of an interface may stand for.
    fn defined_methods(&self, method: usize) -> impl Iterator<Item = usize> {
        let name = |defop: &Defop| self.tree.head(defop.node);
        let defops = &self.out.defops;
        let of = defops[method].method.and(name(&defops[method]));
        (0..defops.len()).filter(move |&k| of.is_some() && defops[k].free && name(&defops[k]) == of)
    }

    /// The method of each instance of `Lerp` with which the library may mix in this one (FADE-52, IFACE-28).
    fn mixing_methods(&self, defop: usize) -> impl Iterator<Item = usize> {
        let node = self.out.defops[defop].node;
        let mut inside = node..self.out.ends[node];
        let is_mixing = inside.any(|node| self.out.mixes(self.tree, node));
        let defops = self.out.defops.iter().enumerate();
        let methods = defops.filter(move |_| is_mixing);
        let methods = methods.filter(|(_, of)| of.free && self.tree.head(of.node) == Some("lerp"));
        methods.map(|(k, _)| k)
    }

    /// Whether a branch or the body of a `for-each` lies between a `defop` and a place in it.
    fn is_a_bit_of(&self, site: &Site, defop: usize) -> bool {
        let of = self.out.defops[defop].node;
        site.through.is_some_and(|branch| branch > of)
    }

    /// How many cells of a `defop` a form in its body has (DEFOP-19): that of a name it does not bind lies
    /// elsewhere (DEFOP-20).
    fn cells_in(&self, site: &Site, defop: usize) -> usize {
        match self.out.roles[site.node] {
            Role::Entered { .. } => usize::from(self.is_a_bit_of(site, defop)),
            Role::Call { .. } | Role::Bare { .. } => 0,
            Role::Prev { .. } => self
                .cells_at(site.node)
                .min(self.cells_for(site, self.out.defops[defop].node)),
            _ => self.cells_at(site.node),
        }
    }

    /// Whether an `(entered?)` in a method reads the bit of an element, and no branch is around it there. It is one finding
    /// (PURE-22), and the model gives two (#876).
    fn has_a_bit_twice(&self) -> bool {
        let of_elements = self.sites.iter().filter(|site| {
            !site.is_in_an_own_branch && matches!(self.out.roles[site.node], Role::Entered { .. })
        });
        let mut defops =
            of_elements.filter_map(|site| Some((site, self.out.defop_around(site.node)?)));
        defops.any(|(site, of)| self.out.defops[of].free && self.is_a_bit_of(site, of))
    }

    /// PURE-19, PURE-27, PURE-22: what a `defop` or a method may not have in its body, at the form or at the
    /// call that leads there.
    fn found_in_defops(&self, found: &mut Vec<(&'static str, usize)>) {
        let is_read =
            |node: usize| self.reads(node) || matches!(self.out.roles[node], Role::Entered { .. });
        let reading = self.out.reaching(|node, _| is_read(node));
        for (of, defop) in self.out.defops.iter().enumerate() {
            let is_recursive = defop.circle.is_some() && defop.stateful;
            if !defop.pure && !is_recursive && !defop.free {
                continue;
            }
            let mut leads: HashMap<usize, bool> = HashMap::new();
            for site in self.sites_in(defop.node) {
                let mut cells = self.cells_in(site, of);
                if let Some(callee) = self.named_at(site.node) {
                    let leads = *leads
                        .entry(callee)
                        .or_insert_with(|| self.leads_to_a_cell(callee, of));
                    let is_a_bit = self.out.defops[callee].reads && self.is_a_bit_of(site, of);
                    cells = usize::from(leads || is_a_bit);
                    let callee_brings = self.out.defops[callee].stateful || reading[callee];
                    found.extend((defop.free && callee_brings).then_some(("E-FREI-01", site.node)));
                } else if defop.free {
                    found.extend(std::iter::repeat_n(("E-FREI-01", site.node), cells));
                }
                for (code, is) in [("E-REIN-06", defop.pure), ("E-REKURSION-01", is_recursive)] {
                    found.extend(std::iter::repeat_n(
                        (code, site.node),
                        if is { cells } else { 0 },
                    ));
                }
            }
            if defop.free {
                // An `(entered?)` in a branch is a cell in the body (DEFOP-19), and counts as one.
                let sites = self.sites_in(defop.node).iter();
                let cells: HashSet<usize> = sites
                    .filter(|&site| self.is_a_bit_of(site, of))
                    .map(|site| site.node)
                    .collect();
                let is_the_bit = |k: usize| {
                    matches!(self.out.roles[k], Role::Entered { .. }) && !cells.contains(&k)
                };
                let nodes = defop.node..self.out.ends[defop.node];
                for k in nodes.filter(|&k| !self.is_in_a_pattern(k)) {
                    let times = self.times_it_reads(k) + usize::from(is_the_bit(k));
                    found.extend(std::iter::repeat_n(("E-FREI-01", k), times));
                }
            }
        }
    }

    /// Whether a way of calls leads from this `defop` to a cell, but for ways through the other one.
    fn leads_to_a_cell(&self, from: usize, without: usize) -> bool {
        let mut seen = HashSet::from([without]);
        let mut todo = vec![from];
        while let Some(of) = todo.pop() {
            if !seen.insert(of) {
                continue;
            }
            let defop = &self.out.defops[of];
            if defop.has_cells {
                return true;
            }
            let sites = self.sites_in(defop.node).iter();
            todo.extend(sites.filter_map(|site| self.named_at(site.node)));
        }
        false
    }

    /// Whether a form reads something of its surroundings beside `(entered?)`: a port, a Control, a
    /// `Stored`, a trigger, the time or its place (PORT-22, RAND-07), or the time zone of the computer.
    pub(super) fn reads(&self, node: usize) -> bool {
        self.times_it_reads(node) > 0
    }

    /// How many findings a node has where it may read nothing: at `wall-clock.date` it reads the clock and the
    /// time zone.
    fn times_it_reads(&self, node: usize) -> usize {
        usize::from(self.reads_more_than_the_zone(node)) + self.times_it_reads_the_zone(node)
    }

    fn reads_more_than_the_zone(&self, node: usize) -> bool {
        let role = &self.out.roles[node];
        matches!(role, Role::Moment(_) | Role::Look { .. } | Role::Read(_))
            || matches!(role, Role::Reads(of) if of.by.is_like_a_source())
            // PURE-21: whoever names a font.
            || self.out.fonts.contains_key(&node)
            || self.is_a_form_of(node, &READERS)
    }

    /// TIME-23, TIME-33, TIME-42 to TIME-44. The checker says so, as it takes the types.
    fn times_it_reads_the_zone(&self, node: usize) -> usize {
        let reads = [ReadBy::Itself, ReadBy::ItsText].map(|by| (node, by));
        let reads = reads
            .iter()
            .filter(|read| self.out.zone_reads.contains(read));
        reads.count()
    }

    /// Whether the checker reads a node as a form with one of these heads, however it is written. What the program
    /// defines can have such a name, too: a method of an interface, or a `defop` that is like a hole.
    pub(super) fn is_a_form_of(&self, node: usize, heads: &[&str]) -> bool {
        let is_met = !matches!(
            self.out.roles[node],
            Role::Other
                | Role::Apply(_)
                | Role::Call { .. }
                | Role::Record { .. }
                | Role::Case { .. }
                | Role::Definition
                | Role::Defop(_)
                | Role::Branch { .. }
                | Role::Pattern { .. }
        );
        let is_one =
            |head: &str| heads.contains(&head) && !self.definitions.meanings.contains_key(head);
        is_met && self.tree.head(node).is_some_and(is_one)
    }

    /// Whether a form reads something, has state or acts: what is free of its surroundings holds none such
    /// (PORT-22).
    pub(super) fn needs_its_place(&self, node: usize) -> bool {
        self.needs_more_than_the_zone(node) || self.times_it_reads_the_zone(node) > 0
    }

    fn needs_more_than_the_zone(&self, node: usize) -> bool {
        let role = &self.out.roles[node];
        matches!(
            role,
            Role::Entered { .. } | Role::Prev { .. } | Role::EveryWhen { .. }
        ) || role.cells() > 0
            || self.reads_more_than_the_zone(node)
            || self.is_a_form_of(node, &ACTS)
    }

    /// Whether something in one of the values of a script, or in an operator that it names, needs its place. The
    /// script says itself in which time zone the computer stands, so what reads that does not count
    /// (`72-sources`).
    pub(super) fn is_a_value_bound(&self) -> bool {
        let mut values = self.tree.values().iter().peekable();
        if values.peek().is_none() {
            return false;
        }
        let needing = self
            .out
            .reaching(|node, _| self.needs_more_than_the_zone(node));
        let mut nodes = values.flat_map(|&value| value..self.out.ends[value]);
        nodes.any(|k| {
            self.needs_more_than_the_zone(k) || self.named_at(k).is_some_and(|of| needing[of])
        })
    }

    /// Whether something in a node, or in an operator that it names, needs its place. For each `defop`
    /// `needing` says so.
    pub(super) fn is_bound_to_its_place(&self, node: usize, needing: &[bool]) -> bool {
        (node..self.out.ends[node]).any(|k| {
            self.needs_its_place(k) || self.named_at(k).is_some_and(|defop| needing[defop])
        })
    }

    /// Which `defop` need their place, themselves or through those they name.
    pub(super) fn needing_their_place(&self) -> Vec<bool> {
        self.out.reaching(|node, _| self.needs_its_place(node))
    }

    /// Whether what stands under `:init` in the head of an island, or a part of a Control, is bound to its
    /// surroundings (PORT-22, PORT-37 to PORT-39): it has state, itself or by a call, for which the bare name of
    /// an operator stands too (FN-16), or something in it or in an operator that it names reads or acts. For each
    /// `defop` `reading` says whether that is so in it.
    pub(super) fn is_bound_outside(&self, node: usize, reading: &[bool]) -> bool {
        (node..self.out.ends[node]).any(|k| {
            self.needs_its_place(k)
                || self
                    .named_at(k)
                    .is_some_and(|defop| reading[defop] || self.out.defops[defop].stateful)
        })
    }

    /// Which `defop` read or act, themselves or through those they name.
    pub(super) fn reading_or_acting(&self) -> Vec<bool> {
        self.out.reaching(|node, role| {
            matches!(role, Role::Entered { .. })
                || self.reads(node)
                || self.is_a_form_of(node, &ACTS)
        })
    }

    /// DEFOP-38: a default is free of its surroundings.
    fn found_in_defaults(&self, found: &mut Vec<(&'static str, usize)>) {
        if self.out.defaults.is_empty() {
            return;
        }
        let needing = self.needing_their_place();
        let defaults = self.out.defaults.iter().copied();
        let bound = defaults.filter(|&default| self.is_bound_to_its_place(default, &needing));
        found.extend(bound.map(|default| ("E-FREI-01", default)));
    }
}

impl Scoped {
    /// Whether the node is a `send`, an `output`, an `emit` or a `Save`, also one that is not written as it must be.
    pub(crate) fn acts_at(&self, tree: &Tree<'_>, node: usize) -> bool {
        let head = self.form_at(tree, node);
        head.is_some_and(|head| ACTS.contains(&head))
    }

    /// Each of them that is written so.
    pub(crate) fn acts(&self) -> impl Iterator<Item = usize> {
        self.effects.acts.iter().map(|place| place.node)
    }

    /// Each `defop` in whose body something of this kind stands, or in that of one that it calls or names, also
    /// through others.
    pub(crate) fn reaching(&self, is_it: impl Fn(usize, &Role) -> bool) -> Vec<bool> {
        self.reaching_through(is_it, |role| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => Some(defop),
            _ => None,
        })
    }

    /// The same where only a call leads on.
    pub(super) fn reaching_by_calls(&self, is_it: impl Fn(usize, &Role) -> bool) -> Vec<bool> {
        self.reaching_through(is_it, |role| match *role {
            Role::Call { defop, .. } => Some(defop),
            _ => None,
        })
    }

    fn reaching_through(
        &self,
        is_it: impl Fn(usize, &Role) -> bool,
        leads_to: fn(&Role) -> Option<usize>,
    ) -> Vec<bool> {
        let mut named = vec![Vec::new(); self.defops.len()];
        let mut reaching = vec![false; self.defops.len()];
        for (at, defop) in self.defops.iter().enumerate() {
            let nodes = defop.node..self.ends[defop.node];
            for (role, node) in self.roles[nodes.clone()].iter().zip(nodes) {
                named[at].extend(leads_to(role));
                reaching[at] |= is_it(node, role);
            }
        }
        spread(&named, &mut reaching);
        reaching
    }
}

/// Spreads a fact from each `defop` to those that name it.
pub(super) fn spread(named: &[Vec<usize>], fact: &mut [bool]) {
    let mut by = vec![Vec::new(); named.len()];
    for (of, named) in named.iter().enumerate() {
        for &to in named {
            by[to].push(of);
        }
    }
    let mut todo: Vec<usize> = (0..fact.len()).filter(|&of| fact[of]).collect();
    while let Some(of) = todo.pop() {
        for &caller in &by[of] {
            if !std::mem::replace(&mut fact[caller], true) {
                todo.push(caller);
            }
        }
    }
}
