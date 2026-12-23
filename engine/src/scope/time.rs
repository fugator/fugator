//! `now`, `tick-dt`, `tick-rate`, `seconds` and `cycle` (`74-time`, `60-islands`): where they are
//! read, in the body of which `every-when` (EVERY-07), and the hint on a function that reads
//! `tick-dt` or `tick-rate` and is called in such a body in which it does not stand (FN-19).

use std::collections::{BTreeSet, HashSet};

use super::{Context, FN_FINDINGS, Role, Scoped, Step, Target, Walk, finding, identity};
use crate::calls::LARGE;
use crate::collection::Operation;
use crate::part;
use crate::read::{Item, Tree};
use crate::time::{Moment, Timed};

/// The box of the model at a `prev` over one of the names: where they are defined, and with it where
/// the cell is, it does not know (`60-islands`).
const TIME_VALUES: &str = "time-values";

/// The box of the model at a program that reads the time and holds something that is not small
/// (`71-incremental`): whether that computes in every tick, no rule says.
const RATES: &str = "rates";

/// How many nodes the hint visits for one program before the engine stops.
const MOST_VISITED: usize = 1 << 22;

impl<'a> Walk<'_, 'a> {
    /// A name that no binding of the program hides, as a value: one of those the language gives a
    /// value to, or a field path that begins with it.
    pub(super) fn given_name(&mut self, node: usize, name: &'a str) -> Result<(), &'static str> {
        let Some(moment) = Moment::of(name) else {
            return self.unbound(node, name);
        };
        self.out.roles[node] = Role::Moment(moment);
        self.out.order.push(node);
        Ok(())
    }

    /// `(prev now start)` and its like: the engine stops as the model does, where the program has no
    /// error (box `time-values`).
    pub(super) fn state_of_a_moment(
        &mut self,
        node: usize,
        target: usize,
        name: &'a str,
        start: Option<usize>,
        inside: Context,
    ) -> Result<(), &'static str> {
        self.open(TIME_VALUES);
        self.steps.push(Step::Leave(node));
        match start {
            Some(start) => {
                self.steps.push(Step::Started);
                self.steps.push(Step::Enter(start, inside));
                self.steps.push(Step::Start(start));
                self.given_name(target, name)?;
            }
            None => {
                let found = finding("E-ZUSTAND-02", self.line(node));
                self.out.findings.push(found);
                self.out.roles[target] = Role::Moment(Moment::of(name).expect("it is one"));
            }
        }
        self.out.roles[node] = Role::Prev {
            target: Target::Given(target),
            start,
            delay: None,
        };
        Ok(())
    }

    /// Whether a call with this head at `node` is one of `seconds` or `cycle`, whose arguments the
    /// walk reads like those of an operator.
    pub(super) fn is_timed(&mut self, node: usize, head: &str) -> bool {
        let timed = Timed::of(head);
        if let Some(timed) = timed {
            self.out.roles[node] = Role::Timed(timed);
        }
        timed.is_some()
    }
}

/// For each node the innermost `every-when` in whose body it stands, also through a `fn`: there
/// `tick-dt` is the time since the last run (EVERY-07).
fn slower(tree: &Tree<'_>, scoped: &Scoped) -> Vec<Option<usize>> {
    let nodes = tree.nodes();
    let mut slower = vec![None; nodes.len()];
    // A node comes before what stands in it.
    for (id, node) in nodes.iter().enumerate() {
        if let Item::Seq { children, .. } = &node.item {
            for &child in children {
                slower[child] = slower[id];
            }
        }
        if let Role::EveryWhen { body, .. } = &scoped.roles[id] {
            for &k in body {
                slower[k] = Some(id);
            }
        }
    }
    slower
}

/// What only the whole program shows: where the model stops for the time (box `rates`), and the
/// hint of FN-19 at each call that has none of FN-17 (`hinted`, which takes these up, too).
pub(super) fn add(tree: &Tree<'_>, scoped: &mut Scoped, hinted: &mut HashSet<usize>) {
    // How far an `xfade` goes in a tick rests on the length of that tick, too, and how much of its
    // weight an element of a `retain` loses (FADE-31, FADE-44).
    let rests_on_it = |role: &Role| {
        matches!(
            role,
            Role::Moment(_)
                | Role::Fade { time: Some(_), .. }
                | Role::Operation {
                    of: Operation::Retain,
                    ..
                }
        )
    };
    if scoped.roles.iter().any(rests_on_it) {
        scoped.slower = slower(tree, scoped);
    }
    let read = |role: &Role| matches!(role, Role::Moment(_));
    let reads = scoped.roles.iter().any(read);
    if !reads && !identity::changes(tree) {
        return;
    }
    // Neither is a recursive operator small nor what goes over a collection nor a list, and the
    // bounds of a Control are written as one (INCR-18).
    let not_small = scoped.roles.iter().any(|role| match role {
        Role::Call { defop, .. } => scoped.defops[*defop].circle.is_some(),
        Role::Count(_) => true,
        role => role.is_over_a_collection(),
    }) || (0..scoped.roles.len())
        .any(|id| scoped.is_named_as_an_operation(tree, id))
        || scoped
            .outside
            .sources
            .controls
            .iter()
            .any(|of| of.has_range);
    if not_small {
        scoped.open.get_or_insert(RATES);
    }
    if !reads {
        return;
    }
    let slower = &scoped.slower;
    // For each node in the body of a `fn` or a `defop`, whether it reads the length of a tick where
    // that `fn` or `defop` stands: outside the bodies of the `every-when` in it.
    let reads_here = |place: usize| {
        let here = slower[place];
        (place..scoped.ends[place]).filter(move |&k| slower[k] == here)
    };
    let length = |node: usize| {
        matches!(
            scoped.roles[node],
            Role::Moment(Moment::TickDt | Moment::TickRate)
        )
    };
    let mut visited = 0;
    // The operators without state that read it at their call, also through one another.
    let count = scoped.defops.len();
    let mut reads = vec![false; count];
    let mut callers = vec![Vec::new(); count];
    let mut grown = Vec::new();
    for (defop, of) in scoped.defops.iter().enumerate() {
        for node in reads_here(of.node) {
            visited += 1;
            if let Role::Call { defop: called, .. } = scoped.roles[node]
                && !scoped.defops[called].stateful
            {
                callers[called].push(defop);
            }
            reads[defop] |= length(node);
        }
        if reads[defop] {
            grown.push(defop);
        }
    }
    while let Some(defop) = grown.pop() {
        for &caller in &callers[defop] {
            if !std::mem::replace(&mut reads[caller], true) {
                grown.push(caller);
            }
        }
    }
    let fns: Vec<usize> = (0..tree.nodes().len())
        .filter(|&id| matches!(scoped.roles[id], Role::Fn { .. }))
        .collect();
    let mut readers = BTreeSet::new();
    for f in fns {
        let mut reading = false;
        for node in reads_here(f) {
            visited += 1;
            reading |= length(node)
                || matches!(scoped.roles[node], Role::Call { defop, .. }
                    if reads[defop] && !scoped.defops[defop].stateful);
        }
        if visited > MOST_VISITED {
            break;
        }
        if reading {
            readers.insert(f);
        }
    }
    if visited > MOST_VISITED {
        scoped.unstated.get_or_insert(LARGE);
        return;
    }
    let mut found = Vec::new();
    let mut called = HashSet::new();
    for (call, role) in scoped.roles.iter().enumerate() {
        // The calls of the name that a `let` binds to it (FN-26), one finding for each (FN-21).
        let Role::Apply(used) = *role else {
            continue;
        };
        let binding = &scoped.bindings[scoped.uses[used].binding];
        let f = binding.expression;
        let elsewhere = slower[call].is_some_and(|e| f < e || f >= scoped.ends[e]);
        if !elsewhere || hinted.contains(&call) || !scoped.roles[binding.form()].is_let() {
            continue;
        }
        if readers.contains(&f) {
            found.push(call);
            called.insert(f);
        } else if !matches!(scoped.roles[f], Role::Fn { .. })
            && readers.range(f..scoped.ends[f]).next().is_some()
        {
            // A form that gives the function, which FN-26 does not speak of.
            scoped.unstated.get_or_insert(FN_FINDINGS);
        }
    }
    let is_reader = |f: usize| readers.contains(&f);
    if called
        .iter()
        .any(|&f| identity::gives_another(scoped, f, is_reader))
    {
        scoped.unstated.get_or_insert(part::FAULT);
    }
    let line = |&call: &usize| finding("W-HINWEIS-03", tree.nodes()[call].line);
    scoped.repeated.extend(found.iter().map(line));
    hinted.extend(found);
}
