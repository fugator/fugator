//! Expressions without a value (`88-failure`). In a tick an expression has a value or none (FAIL-01), and
//! one that needs the value of another has none either where that one has none (FAIL-02).
//!
//! Beside the column of a node its instance keeps in which lanes it is computed and has no value, with the
//! reason. The walk computes all that a node needs before it looks for a value that is missing, so what
//! stands beside one that fails is computed too (FAIL-19). A node of which a lane lacks something gets no
//! further there: no branch is taken, no call begins, and no cell is written (FAIL-03, FAIL-06, FAIL-07).
//! A loop is left there, and without state it begins anew for the lanes that go on.

use std::collections::HashSet;
use std::sync::Arc;

use super::cells::Key;
use super::collections::Loop;
use super::{Task, Walk, both};
use crate::column::{Column, Data, Function, Mask, Origin};
use crate::effect::SIGNATURES;
use crate::scope::{Role, Target};
use crate::{Lack, leaf};

/// For each lane of an instance why a node has no value there; none where it has one or is not computed.
pub(super) type Lacks = Vec<Option<Lack>>;

impl Lack {
    /// What fails with this text (FAIL-14, FAIL-18).
    pub(super) fn of(text: &str) -> Lack {
        Lack {
            text: Arc::from(text),
            unfinished: false,
            is_too_deep: false,
        }
    }

    /// A call that lies too deep (PURE-59).
    pub(super) fn too_deep() -> Lack {
        Lack {
            is_too_deep: true,
            ..Lack::of("depth")
        }
    }

    /// A hole (HOLE-01).
    pub(super) fn hole() -> Lack {
        Lack {
            unfinished: true,
            ..Lack::of("_")
        }
    }
}

impl<'t> Walk<'t, '_, '_> {
    /// Why this node of the code of the instance has no value in this lane, where it has none.
    pub(super) fn lack(&self, (instance, node): Key, lane: usize) -> Option<Lack> {
        let lacks = self.frames[&instance].lacks(node)?;
        lacks[lane].clone()
    }

    /// Whether the node is computed in all of these lanes, with a value or without.
    pub(super) fn is_done(&self, at: Key, active: &[bool]) -> bool {
        self.has(at, active) || self.lacks_any && !self.missing(at, active).contains(&true)
    }

    /// Whether what a call computes is there to go on with: each expression of its body is done, and the last
    /// one, which gives its value, has one (FAIL-04).
    pub(super) fn are_there(&self, needed: &[Task]) -> bool {
        needed
            .iter()
            .all(|task| match self.gives_the_value(task.at) {
                true => self.has(task.at, &task.active),
                false => self.is_done(task.at, &task.active),
            })
    }

    /// Whether it is the last expression in the code of its instance, or a default before that: without the value of an
    /// argument a call has none either (FAIL-02).
    fn gives_the_value(&self, at: Key) -> bool {
        let (instance, node) = at;
        self.last_of(self.frames[&instance].base()) == node || self.is_owed(at)
    }

    /// What is computed just now has no value in these lanes: a column that has none in any.
    pub(super) fn fails(&mut self, lanes: &[bool], why: &Lack) -> Column {
        self.fails_so(lanes.iter().map(|&on| on.then(|| why.clone())).collect())
    }

    /// The same in the lanes for which this says why.
    pub(super) fn fails_so(&mut self, why: Lacks) -> Column {
        let lanes = why.len();
        if why.iter().any(Option::is_some) {
            let failed = self.failed.get_or_insert_with(|| vec![None; lanes]);
            for (failed, why) in failed.iter_mut().zip(why) {
                *failed = failed.take().or(why);
            }
        }
        Column::new(Data::Unit(vec![(); lanes]), vec![false; lanes])
    }

    /// Nothing in this call runs, as it is unfinished (HOLE-05).
    pub(super) fn does_not_run(&mut self, (instance, node): Key, active: &[bool], why: &Lack) {
        self.lacks_any = true;
        self.hangs_on_what_lacks();
        let why: Lacks = active.iter().map(|&on| on.then(|| why.clone())).collect();
        self.leaves_open((instance, node), &why);
        let frame = self.frames.get_mut(&instance).expect("it computes");
        frame.has_no_value(node, why);
    }

    /// Notes where a hole leaves an expression without a value that nobody takes: the step of a `sequence` in which it
    /// stands is not over (STEP-31).
    fn leaves_open(&mut self, at: Key, why: &Lacks) {
        let is_open = |lack: &Option<Lack>| lack.as_ref().is_some_and(|lack| lack.unfinished);
        if self.scoped.sequences.is_empty()
            || !why.iter().any(is_open)
            || !self.is_before_the_last(at.1)
        {
            return;
        }
        let places = self.places(at, why.len()).into_iter().zip(why);
        let open = places.filter(|(_, lack)| is_open(lack));
        self.left_open.extend(open.map(|(place, _)| place));
    }

    /// Whether it stands in a body before the last expression of that (FAIL-04).
    fn is_before_the_last(&self, node: usize) -> bool {
        let Some(form) = self.tree.parent(node) else {
            return false;
        };
        let body = match &self.scoped.roles[form] {
            Role::Body { body, .. }
            | Role::ResetWhen { body, .. }
            | Role::EveryWhen { body, .. }
            | Role::Fn { body, .. }
            | Role::ForEach { body, .. } => body,
            Role::Defop(defop) => &self.scoped.defops[*defop].body,
            _ => return false,
        };
        body.contains(&node) && body.last() != Some(&node)
    }

    /// Whether the call has a kernel in which a hole stands: it computes only what stands beside that (GPU-20).
    pub(super) fn is_an_unfinished_kernel(&self, node: usize) -> bool {
        self.typed.unfinished.kernels.contains_key(&node)
            // One that mixes the values of its branches runs those.
            && !matches!(self.scoped.roles[node], Role::Fade { .. })
            && !self.is_a_function(node)
    }

    /// Whether what stands at this node is a function.
    pub(super) fn is_a_function(&self, node: usize) -> bool {
        matches!(self.scoped.roles[node], Role::Fn { .. } | Role::Defop(_))
    }

    /// Whether the kernel at this node does not begin in all of these lanes: a function in which a hole stands comes to it
    /// as a value, so that it has none (GPU-20), or the names that such a function reads are still to be computed.
    pub(super) fn gets_a_hole(&mut self, at: Key, active: &Mask) -> Result<bool, &'static str> {
        let (instance, node) = at;
        let scoped = self.scoped;
        self.comes_first.remove(&at);
        let given: Vec<usize> = match &scoped.roles[node] {
            Role::Generate { delegate, .. } => vec![*delegate],
            Role::Draw(drawing) => drawing.bodies().collect(),
            Role::ForEach { .. } if self.typed.unfinished.reads.contains_key(&node) => Vec::new(),
            _ => return Ok(false),
        };
        if given.iter().any(|&of| !self.has((instance, of), active)) {
            return Ok(false);
        }
        let (mut asked, mut why) = (Vec::new(), vec![None; active.len()]);
        for lane in (0..active.len()).filter(|&lane| active[lane]) {
            let mut todo = Vec::new();
            for &of in given.iter().rev() {
                if let Data::Function(functions) = &self.computed((instance, of)).data {
                    todo.push(functions[lane]);
                }
            }
            if given.is_empty() {
                todo = self.functions_read((instance, node), lane, &mut asked);
            }
            if self.brings_a_hole(todo, &mut asked)? {
                why[lane] = Some(Lack::hole());
            }
        }
        if !asked.is_empty() {
            self.comes_first.insert(at, asked);
            return Ok(true);
        }
        let any = why.iter().any(Option::is_some);
        if any {
            self.failed = Some(why);
        }
        Ok(any)
    }

    /// Whether a hole stands in one of these functions, or in one that they read from outside. Notes what is still to be
    /// computed to say so.
    fn brings_a_hole(
        &self,
        mut todo: Vec<Function>,
        asked: &mut Vec<Task>,
    ) -> Result<bool, &'static str> {
        let mut seen = HashSet::new();
        while let Some(function) = todo.pop() {
            if !seen.insert((function.origin, function.lane)) {
                continue;
            }
            let Origin { node, instance, .. } = function.origin;
            let form = match self.scoped.roles[node] {
                Role::Bare { defop, .. } => self.operator_at((instance, node), defop)?.0,
                _ => node,
            };
            match self.typed.unfinished.kernels.get(&form) {
                Some(true) => return Ok(true),
                Some(false) => return Err(SIGNATURES),
                None => {
                    todo.extend({ self.functions_read((instance, node), function.lane, asked) })
                }
            }
        }
        Ok(false)
    }

    /// The functions that what stands at this place reads from outside in this lane, the last one first. Notes what is
    /// still to be computed.
    fn functions_read(
        &self,
        (instance, node): Key,
        lane: usize,
        asked: &mut Vec<Task>,
    ) -> Vec<Function> {
        let read = self.typed.unfinished.reads.get(&node).into_iter().flatten();
        let mut found = Vec::new();
        for &used in read.rev() {
            let expression = self.expression(used);
            let (owner, lanes) = self.owner(instance, expression);
            let lane = lanes.map_or(lane, |lanes| lanes[lane]);
            let at = (owner, expression);
            let mut active = vec![false; self.frames[&owner].lanes()];
            active[lane] = true;
            match self.column(at) {
                Some(Column {
                    data: Data::Function(functions),
                    active,
                }) if active[lane] => {
                    found.push(functions[lane]);
                }
                _ if self.is_done(at, &active) => {}
                _ => asked.push(Task {
                    at,
                    active: active.into(),
                }),
            }
        }
        found
    }

    /// What such a call computes outside its kernel, a function that it gets among it.
    pub(super) fn beside_the_kernel(&self, node: usize) -> Vec<usize> {
        match &self.scoped.roles[node] {
            Role::Generate { size, delegate } => vec![*size, *delegate],
            Role::Draw(drawing) => drawing.parts(),
            Role::ForEach { pairs, .. } => {
                pairs.iter().map(|&(_, collection)| collection).collect()
            }
            Role::Call { args, .. } | Role::Generic { args, .. } | Role::Stateful { args, .. } => {
                args.clone()
            }
            _ => self.arguments(node).to_vec(),
        }
    }

    /// The node has no value in the lanes for which this says why. What runs with it runs all the same.
    pub(super) fn has_no_value(&mut self, at: Key, mut why: Lacks) {
        let (instance, node) = at;
        self.lacks_any = true;
        self.hangs_on_what_lacks();
        if self.reaches_the_limit && !self.gives_up_at(at) {
            for lack in why.iter_mut().flatten() {
                lack.is_too_deep = false;
            }
        }
        self.leaves_open(at, &why);
        self.leaves_unsent(at, why.len());
        let lanes: Vec<bool> = why.iter().map(Option::is_some).collect();
        let frame = self.frames.get_mut(&instance).expect("it computes");
        frame.has_no_value(node, why);
        match &self.scoped.roles[node] {
            Role::Body { bound, .. } => self.write_bound(instance, bound),
            Role::Send { goal, .. } => self.unsent.push(*goal),
            Role::Match { .. } | Role::Fade { .. } => {
                let taken = self.taken.get(&at).into_iter().flatten();
                let taken = taken.map(|(branch, taking)| (*branch, taking));
                let ran = taken.chain(self.running(at));
                let ran = ran.filter(|(_, taking)| both(taking, &lanes).contains(&true));
                let ran: Vec<usize> = ran.map(|(branch, _)| branch).collect();
                for branch in ran {
                    self.write_the_names(instance, branch);
                }
            }
            // What it looks back on is there for the next tick (FAIL-09).
            Role::Prev {
                target: Target::Expression(k) | Target::Unsaid(k),
                ..
            } => {
                self.write_the_value(at, (instance, *k));
            }
            // The time goes on where its condition lacks a value (EVERY-07).
            Role::EveryWhen { .. } => {
                let has_begun = |lane: usize| {
                    let begun = self.frames[&instance].begun(node);
                    begun.is_some_and(|begun| begun[lane])
                };
                let waits = (0..lanes.len()).map(|lane| lanes[lane] && !has_begun(lane));
                let waits: Vec<bool> = waits.collect();
                let around = self.lapse(instance, node);
                self.add_up(at, &around, &waits, &vec![false; waits.len()]);
            }
            _ => {}
        }
    }

    /// Notes what this node would send if it were known whether, or how often, it is the turn of that (FALLBACK-18).
    fn leaves_unsent(&mut self, (instance, node): Key, lanes: usize) {
        let (decide, parts): (Vec<usize>, &[usize]) = match &self.scoped.roles[node] {
            Role::If {
                condition,
                then,
                otherwise,
            } => (vec![*condition], &[*then, *otherwise]),
            Role::Match { value, branches }
            | Role::Fade {
                value, branches, ..
            } => (vec![*value], branches),
            Role::ResetWhen { condition, body }
            | Role::EveryWhen {
                condition, body, ..
            } => (vec![*condition], body),
            Role::ForEach { pairs, body, .. } => {
                let collections = pairs.iter().map(|&(_, collection)| collection);
                (collections.collect(), body)
            }
            _ => return,
        };
        let mut decide = decide.into_iter().map(|of| (instance, of));
        if decide.any(|of| (0..lanes).any(|lane| self.lack(of, lane).is_some())) {
            for &part in parts {
                self.sends_nothing_of(part);
            }
        }
    }

    /// Notes all that this expression can send, also in the operators it calls, where a note may hang on it.
    pub(super) fn sends_nothing_of(&mut self, expression: usize) {
        if !self.scoped.outside.has_instruments() {
            return;
        }
        let mut called = HashSet::new();
        let mut parts = vec![expression];
        while let Some(part) = parts.pop() {
            for role in &self.scoped.roles[part..self.scoped.ends[part]] {
                match role {
                    Role::Send { goal, .. } => self.unsent.push(*goal),
                    Role::Call { defop, .. } if called.insert(*defop) => {
                        parts.extend(&self.scoped.defops[*defop].body);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Whether the node gives up at once where something in it lies too deep: it stands in a call of a recursive operator,
    /// and is no name, whose value is computed elsewhere, nor a loop that computes all its elements before it looks at them.
    fn gives_up_at(&self, (instance, node): Key) -> bool {
        self.frames[&instance].is_in_a_recursion()
            && !matches!(
                self.scoped.roles[node],
                Role::Name(_) | Role::ForEach { .. } | Role::Fade { .. }
            )
    }

    /// Whether this node lacks a value in some of these lanes because something in it lies too deep.
    pub(super) fn is_given_up(&self, (instance, node): Key, active: &[bool]) -> bool {
        let lacks = self.frames[&instance].lacks(node).into_iter().flatten();
        let mut lacks = lacks.zip(active).filter(|&(_, &on)| on);
        lacks.any(|(lack, _)| lack.as_ref().is_some_and(|lack| lack.is_too_deep))
    }

    /// Gives up the lanes of a node in which the first thing that lacks a value lies too deep, before the others are
    /// computed: calls that call themselves twice would have no end. Whether it did in any.
    pub(super) fn gives_up(&mut self, at: Key, active: &Mask) -> bool {
        if !self.gives_up_at(at)
            || self.loops.contains_key(&at)
            || self.drawn.contains_key(&at)
            || self.computes_a_raster(at)
        {
            return false;
        }
        let mut why = self.lacks_of_the_needs(at, active);
        for lack in &mut why {
            lack.take_if(|lack| !lack.is_too_deep);
        }
        let any = why.iter().any(Option::is_some);
        if any {
            self.has_no_value(at, why);
        }
        any
    }

    /// Goes on with a node of which all that it needs is done, but something lacks a value: notes in which of
    /// these lanes it has none either, or takes another way. Whether it did.
    pub(super) fn passes_on(&mut self, at: Key, active: &Mask) -> Result<bool, &'static str> {
        let needs = self.needed(at, active);
        let mut needs = needs.into_iter().map(|task| self.of_the_owner(task));
        let are_all_there = needs.all(|task| self.has(task.at, &task.active));
        if !are_all_there {
            self.hangs_on_what_lacks();
        }
        if self.draws_another_way(at)? {
            return Ok(true);
        }
        let why = match self.loops.get(&at) {
            Some(Loop::Long(_)) => {
                if are_all_there {
                    return Ok(false);
                }
                // The rounds that the walk makes need only what they read.
                self.without_a_kernel.insert(at.1, u128::MAX);
                self.loops.remove(&at);
                return Ok(true);
            }
            Some(Loop::Each(_)) => {
                if self.leaves_the_blocks(at)? {
                    return Ok(true);
                }
                self.lacks_in_each(at, active)?
            }
            Some(Loop::Steps(_)) => self.lacks_in_the_steps(at),
            Some(Loop::Mixing(_)) => self.lacks_in_the_mixing(at, active.len()),
            // It stands there and goes on later (STEP-30, STEP-31, STATES-31 to STATES-33).
            Some(Loop::Sequence(_) | Loop::States(_)) => return Ok(false),
            Some(of @ Loop::Gathering { .. }) => {
                let around = of.lanes_of_the_calls().expect("all lanes call at once");
                let why = self.lacks_of_the_applied(at, &of.calls_in(active));
                first_of_each(why, &around, active.len())
            }
            Some(of) => match of.lanes_of_the_calls() {
                None => return Ok(false),
                Some(around) => {
                    let why = self.lacks_of_the_applied(at, &vec![true; around.len()]);
                    first_of_each(why, &around, active.len())
                }
            },
            None if self.computes_a_raster(at) => return self.passes_on_in_a_raster(at),
            None => self.lacks_of_the_needs(at, active),
        };
        if why.iter().all(Option::is_none) {
            return Ok(false);
        }
        if matches!(self.scoped.roles[at.1], Role::Fade { .. }) {
            let lanes: Vec<bool> = why.iter().map(Option::is_some).collect();
            self.acts_alone(at, &lanes)?;
        }
        self.has_no_value(at, why);
        // The other lanes draw anew.
        self.drawn.remove(&at);
        let goes_on = self.missing(at, active).contains(&true);
        match self.loops.get(&at) {
            None => {}
            // Its lanes go on side by side, and what the elements or the other steps have computed stays.
            Some(Loop::Steps(_) | Loop::Each(_) | Loop::Gathering { .. }) if goes_on => {}
            Some(Loop::Each(_)) => self.leaves_the_elements(at),
            Some(_) => self.begins_anew(at),
        }
        Ok(true)
    }

    /// Takes away what the loop at this node has computed. It begins again for the lanes that are not done.
    pub(super) fn begins_anew(&mut self, at: Key) {
        self.is_at_the_end(at, 0, false);
        self.loops.remove(&at);
        self.leave(at);
        // An `xfade` has its branches, whose values are mixed anew.
        if !matches!(self.scoped.roles[at.1], Role::Fade { .. }) {
            let frame = self.frames.get_mut(&at.0).expect("it computes");
            frame.begins_anew(at.1);
        }
    }

    fn needed(&self, at: Key, active: &Mask) -> Vec<Task> {
        let mut needs = Vec::new();
        self.needs(at, active, &mut needs);
        needs
    }

    pub(super) fn are_all_there(&self, needed: &[Task]) -> bool {
        needed.iter().all(|task| self.has(task.at, &task.active))
    }

    /// Why what this place calls gives no value in each of these lanes, where it gives none: of several calls in a
    /// lane by the first that does not.
    pub(super) fn lacks_of_the_applied(&self, at: Key, lanes: &[bool]) -> Lacks {
        let mut why = vec![None; lanes.len()];
        for part in self.applied.get(&at).into_iter().flatten() {
            let lacks = self.lacks_of_the_call(part.callee, &both(lanes, &part.lanes));
            for (why, lack) in why.iter_mut().zip(lacks) {
                *why = why.take().or(lack);
            }
        }
        why
    }

    /// Why this instance gives no value in each of these lanes, where it gives none: a default that has none, or its last
    /// expression.
    pub(super) fn lacks_of_the_call(&self, callee: usize, lanes: &[bool]) -> Lacks {
        let frame = &self.frames[&callee];
        let last = self.last_of(frame.base());
        let mut why = vec![None; lanes.len()];
        for &node in frame.owed().iter().chain([&last]) {
            let Some(lacks) = frame.lacks(node) else {
                continue;
            };
            for lane in (0..lanes.len()).filter(|&lane| lanes[lane]) {
                if why[lane].is_none() {
                    why[lane].clone_from(&lacks[lane]);
                }
            }
        }
        why
    }

    /// Why the node has no value in each lane, by what it needs: the first of them in the text says it (FAIL-19), as far as
    /// that is known by now.
    fn lacks_of_the_needs(&self, at: Key, active: &Mask) -> Lacks {
        let mut needs = self.needed(at, active);
        needs.retain(|task| self.needs_the_value(at, task.at));
        // At a call of the value of a name that name comes first, wherever it is bound.
        let is_applied = matches!(self.scoped.roles[at.1], Role::Apply(_));
        let from = usize::from(is_applied).min(needs.len());
        // A function says what it uses from outside in the order of the text.
        let is_in_order = matches!(self.scoped.roles[at.1], Role::Fn { .. });
        if !is_in_order {
            needs[from..].sort_by_key(|task| task.at.1);
        }
        let mut why = vec![None; active.len()];
        let mut is_open = active.to_vec();
        for (k, task) in needs.iter().enumerate() {
            let (instance, node) = task.at;
            let (owner, lanes) = self.owner(instance, node);
            // The start value of a `Stored` and of a Control is one for all lanes.
            let of_the_need = |lane: usize| lane.min(task.active.len() - 1);
            let lacks = self.frames[&owner].lacks(node);
            let there = |lane: usize| {
                let lane = of_the_need(lane);
                lanes.as_ref().map_or(lane, |lanes| lanes[lane])
            };
            let given = self.frames[&owner].column(node);
            let is_given = |lane: usize| given.is_some_and(|of| of.active[there(lane)]);
            for lane in (0..active.len()).filter(|&lane| task.active[of_the_need(lane)]) {
                if !is_open[lane] || is_given(lane) || k >= from && !self.is_read(at, node, lane) {
                    continue;
                }
                why[lane] = lacks.and_then(|lacks| lacks[there(lane)].clone());
                is_open[lane] = false;
            }
        }
        why
    }

    /// Whether the node has no value where this one, which is computed before it, has none.
    fn needs_the_value(&self, (instance, node): Key, needed: Key) -> bool {
        let is_last = |body: &[usize]| body.last() == Some(&needed.1);
        match &self.scoped.roles[node] {
            // FAIL-04.
            Role::Body { body, .. } => is_last(body),
            Role::ResetWhen { condition, body }
            | Role::EveryWhen {
                condition, body, ..
            } => needed.1 == *condition || is_last(body),
            // FAIL-07.
            Role::Prev {
                target: Target::Expression(k) | Target::Unsaid(k),
                ..
            } => needed.1 != *k,
            // It says why there is none.
            Role::Catch(_) => false,
            // LETTER-45.
            Role::Hud { text, .. } => needed.1 != *text,
            Role::Hole { .. } => false,
            Role::Call { .. } | Role::Apply(_) | Role::Generic { .. } | Role::OverScores(_)
                if needed.0 != instance =>
            {
                self.gives_the_value(needed)
            }
            Role::Reads(reading) if !reading.clips.is_empty() && needed.0 != instance => {
                self.gives_the_value(needed)
            }
            _ => true,
        }
    }

    /// Whether what this call calls in this lane reads the argument at this node (DEFOP-36, LET-09).
    fn is_read(&self, (instance, node): Key, arg: usize, lane: usize) -> bool {
        match &self.scoped.roles[node] {
            Role::Call { defop, args, .. } => {
                let k = args.iter().position(|&of| of == arg);
                k.is_none_or(|k| self.reads_the_argument(*defop, k, arg))
            }
            Role::Apply(used) => {
                let k = self.arguments(node).iter().position(|&of| of == arg);
                k.is_none_or(|k| match &self.read(instance, *used).data {
                    Data::Function(functions) => self.reads_as(functions[lane], k),
                    _ => unreachable!("the checker calls only functions"),
                })
            }
            // It may run and lack a value where no raster is converted (SWAP-64).
            Role::Prev { .. } if self.resize_of(node) == Some(arg) => {
                self.asks_how((instance, node), lane)
            }
            // Each lane reads only the Keys around its place (LINE-09).
            Role::Reads(reading) => self.reads_there(instance, reading, arg, lane),
            _ => true,
        }
    }

    /// Whether a call of this operator needs the value of its argument with this number, which stands at the node `arg`.
    /// One that computes texel by texel takes the size of its raster from a texture or a volume (RASTER-30).
    pub(super) fn reads_the_argument(&self, defop: usize, k: usize, arg: usize) -> bool {
        self.is_named(self.scoped.defops[defop].params[k]) || self.typed.sizing.contains(&arg)
    }

    /// The same of a function.
    pub(super) fn reads_as(&self, function: Function, k: usize) -> bool {
        self.is_named(match &self.scoped.roles[function.origin.node] {
            Role::Fn { params, .. } => params[k],
            Role::Bare { defop, .. } => self.scoped.defops[*defop].params[k],
            _ => unreachable!("a function is one of these"),
        })
    }

    /// Whether this parameter is a name, and not `_`.
    pub(super) fn is_named(&self, param: usize) -> bool {
        self.tree.leaf(param).map(leaf::kind) != Some(leaf::Kind::Blank)
    }
}

/// For each of so many lanes the first reason among those of these others, each of which belongs to one of them.
pub(super) fn first_of_each(why: Lacks, around: &[usize], lanes: usize) -> Lacks {
    let mut first = vec![None; lanes];
    for (why, &lane) in why.into_iter().zip(around) {
        if first[lane].is_none() {
            first[lane] = why;
        }
    }
    first
}
