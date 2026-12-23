//! What is found in a GPU body (GPU-05) and needs types: a list whose length the text does not show
//! (GPU-41, GPU-42), a field that holds a collection (GPU-28), a `String` (GPU-41), and state for the
//! elements of a `Seq` (GPU-63). What the forms alone say is found before
//! (`crate::scope::raster`).
//!
//! What the engine does not know there yet are pools, random numbers and events ([`NO_NUMBERS`]).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::types::{ShapeKind, Type};
use super::{Checker, Given, NUMBER_OF_FINDINGS};
use crate::Finding;
use crate::collection::Operation;
use crate::scope;
use crate::scope::{
    Declared, Dimensions, ElementState, GPU_BODIES, Kinds, MANY_FINDINGS, RASTER_TYPES, Role,
};

/// The reason to stop where a GPU body meets what the engine computes on the CPU alone.
const NO_NUMBERS: &str = "pools, random numbers and events in a GPU body";
/// Whether an `Id` stands in a GPU body, the question NR-13 asks.
const IDS: &str = "NR-13";
/// Whether a GPU body reads a list whose length the text shows, or one of which it does not show that
/// it is a list, the question NR-54 asks.
const LENGTHS: &str = "NR-54";
/// Whether `bounded` reads a field that holds a collection there, the question NR-85 asks.
const BOUNDED_FIELDS: &str = "NR-85";

/// How many places the engine looks at to find what the bodies read.
const MOST_LOOKED_AT: usize = 1 << 22;

impl Checker<'_, '_> {
    /// All that is found there, once the types are known.
    pub(super) fn values_on_the_gpu(&mut self) {
        let scoped = self.scoped;
        if scoped.gpu_bodies.is_empty() {
            return;
        }
        if scoped.gpu_bodies.len().saturating_mul(scoped.uses.len()) > MOST_LOOKED_AT {
            return self.unstated(MANY_FINDINGS);
        }
        self.only_of_the_cpu();
        let asked = self.lists_on_the_gpu();
        let strings = self.strings_on_the_gpu();
        // Whether a list that a question asks about hides them, no rule says.
        if asked && strings {
            self.unstated(GPU_BODIES);
        }
        self.elements_with_state();
        self.decided_on_the_gpu();
        self.texels_of_loops();
    }

    /// Stops where a texel of another raster decides on the elements of a collection there or on the end
    /// of a loop, or where a value of the body may decide in a `select`: the model stops at them (box
    /// `raster-signatures`), as at an `if` that a texel decides.
    fn decided_on_the_gpu(&mut self) {
        let scoped = self.scoped;
        let mut asked = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            let (of, args) = match role {
                Role::Operation { of, args, .. } => (of, args),
                Role::Select(args) => {
                    if !scoped.is_surely_on_the_gpu(args[0]) {
                        asked.push(id);
                    }
                    continue;
                }
                _ => continue,
            };
            let decide = match of {
                Operation::Any | Operation::All => args.get(..1),
                // For a loop the value of a step, which the condition gets, and the condition.
                Operation::Filter | Operation::IterateUntil => args.get(1..),
                _ => None,
            };
            for &k in decide.unwrap_or(&[]) {
                let Some(of) = self.known[k].given.any_type() else {
                    continue;
                };
                let of = match self.types.as_function(of) {
                    Some((_, gives)) => gives,
                    None => self.types.innermost(of),
                };
                let of = self.types.now(of);
                if matches!(self.types.as_raster(of), Some((Dimensions::Zero, _))) {
                    asked.push(id);
                    break;
                }
            }
        }
        let mut bodies = scoped.gpu_bodies.iter();
        if bodies.any(|body| !scoped.of_those_in(&asked, body.node).is_empty()) {
            self.stops_later(RASTER_TYPES);
        }
    }

    /// Stops where a GPU body has what the engine computes on the CPU alone, or an `Id`.
    fn only_of_the_cpu(&mut self) {
        let bodies = self.scoped.gpu_bodies.iter().map(|body| body.node);
        let bodies = bodies.chain(self.scoped.beside_gpu_bodies.iter().copied());
        let bodies: BTreeSet<usize> = bodies.collect();
        let mut seen = HashMap::new();
        let mut next = 0;
        for body in bodies {
            for id in next.max(body)..self.scoped.ends[body] {
                next = id + 1;
                let given = self.known[id].given.any_type();
                let given = given.map(|of| self.types.now(of));
                if given == Some(Type::Id) {
                    self.open.get_or_insert(IDS);
                }
                let not_yet = |shape| !matches!(shape, ShapeKind::List | ShapeKind::Pool);
                if self.scoped.roles[id].is_of_the_cpu()
                    || given.is_some_and(|of| self.holds(of, not_yet, &mut seen))
                {
                    return self.unstated(NO_NUMBERS);
                }
            }
        }
    }

    /// GPU-28, GPU-41, GPU-42: what a GPU body reads that holds a collection, other than through
    /// `bounded`. Says whether one of the lists meets a question.
    fn lists_on_the_gpu(&mut self) -> bool {
        let scoped = self.scoped;
        let bounded = scoped.roles.iter().filter_map(|role| match role {
            Role::Operation {
                of: Operation::Bounded,
                args,
                ..
            } => args.first().copied(),
            _ => None,
        });
        let bounded: HashSet<usize> = bounded.collect();
        let lengths = self.lengths();
        let kinds = self.kinds().to_vec();
        // Those that show without the type of what the body of a `for-each` gives.
        let without_types = scope::kinds(self.tree, scoped, |_| None);
        let mut seen = HashMap::new();
        // The lines of a list, and those of a field; whether one of them meets a question.
        let mut found = [BTreeSet::new(), BTreeSet::new()];
        let mut open = [false; 2];
        for used in &scoped.uses {
            let id = used.node;
            let around = scoped.gpu_bodies.iter();
            let around = around.filter(|body| (body.node..scoped.ends[body.node]).contains(&id));
            let mut around = around.peekable();
            let beside = scoped.is_beside_the_gpu(&[id]);
            if around.peek().is_none() && !beside {
                continue;
            }
            let of = self.known[id].given.any_type();
            let of = of.map(|of| self.types.now(of));
            let is_a_field = self.tree.leaf(id).is_some_and(|text| text.contains('.'));
            let listed = kinds[id].only() == Some(Kinds::LIST);
            let holds = match is_a_field {
                true => of.is_some_and(|of| self.holds(of, |_| true, &mut seen)),
                false => {
                    let list = of.and_then(|of| self.types.as_collection(of));
                    listed || matches!(list, Some((ShapeKind::List, _)))
                }
            };
            if !holds || !is_a_field && bounded.contains(&id) {
                continue;
            }
            if beside {
                self.unstated(GPU_BODIES);
            }
            if self.given_up[id] && without_types[id].only() != kinds[id].only() {
                self.unstated(RASTER_TYPES);
            }
            let line = self.line(id);
            if is_a_field {
                match bounded.contains(&id) {
                    true => {
                        open[1] = true;
                        self.open.get_or_insert(BOUNDED_FIELDS);
                    }
                    false => found[1].extend(around.map(|body| body.line.unwrap_or(line))),
                }
                continue;
            }
            // A list that is made in the body has its finding there (GPU-29).
            let name = scoped.bindings[used.binding].name;
            let outside = |node: usize| !(node..scoped.ends[node]).contains(&name);
            if !listed || lengths[id].is_some() && around.clone().any(|body| outside(body.node)) {
                open[0] = true;
                self.open.get_or_insert(LENGTHS);
            } else {
                let around = around.filter(|body| outside(body.node));
                found[0].extend(around.map(|body| body.line.unwrap_or(line)));
            }
        }
        // Which of them comes first, no rule says.
        if found
            .iter()
            .zip(open)
            .any(|(found, open)| !found.is_empty() && open)
        {
            self.unstated(GPU_BODIES);
        }
        let [lists, fields] = found;
        self.found_on_the_gpu("E-GPU-04", lists);
        self.found_on_the_gpu("E-GPU-03", fields);
        open[0]
    }

    /// GPU-63: state for each element of a `Seq`.
    fn elements_with_state(&mut self) {
        let scoped = self.scoped;
        let mut each = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::ForEach { pairs, .. } = role else {
                continue;
            };
            let state = scoped.state_of_elements[id];
            let is_there = |body: usize| (body..scoped.ends[body]).contains(&id);
            let mut bodies = scoped.gpu_bodies.iter().map(|body| body.node);
            if state == ElementState::None
                || !bodies.any(is_there) && !scoped.is_beside_the_gpu(&[id])
            {
                continue;
            }
            let kinds: Vec<Option<Kinds>> =
                pairs.iter().map(|&(_, k)| self.kinds()[k].only()).collect();
            let is_a_seq = kinds.contains(&Some(Kinds::SEQ));
            if state == ElementState::Named || !is_a_seq && kinds.contains(&None) {
                self.unstated(GPU_BODIES);
            }
            if is_a_seq {
                each.push(id);
            }
        }
        if scoped.is_beside_the_gpu(&each) {
            self.unstated(GPU_BODIES);
        }
        // Whether two of them in one line are two findings, no rule says.
        let lines_of = |nodes: &[usize]| -> Vec<u32> {
            nodes.iter().map(|&id| self.tree.nodes()[id].line).collect()
        };
        let mut bodies = scoped.gpu_bodies.iter();
        if bodies.any(|body| {
            let inside = scoped.of_those_in(&each, body.node);
            let mut lines = lines_of(inside);
            lines.sort_unstable();
            inside.len() > 1 && (body.line.is_some() || lines.windows(2).any(|w| w[0] == w[1]))
        }) {
            self.unstated(NUMBER_OF_FINDINGS);
        }
        let lines: Vec<u32> = scoped.lines_on_the_gpu(self.tree, &each).collect();
        self.found_on_the_gpu("E-GPU-15", lines);
    }

    /// A finding in each of these lines, also where another sentence has one of this code there.
    fn found_on_the_gpu(&mut self, code: &str, lines: impl IntoIterator<Item = u32>) {
        for line in lines {
            let code = code.to_string();
            let found = Finding { code, line };
            match self.findings.contains(&found) {
                true => self.repeated.push(found),
                false => self.findings.push(found),
            }
        }
    }

    /// Whether a value of this type is a collection of such a kind or events, or one lies in it, also
    /// in a field or a payload. `seen` says it of the records and the enums that were asked about.
    fn holds(
        &mut self,
        of: Type,
        kind: impl Fn(ShapeKind) -> bool,
        seen: &mut HashMap<usize, bool>,
    ) -> bool {
        match self.types.now(of) {
            Type::Events(_) => true,
            of @ Type::Made(_) => match self.types.as_collection(of) {
                Some((shape, _)) => kind(shape),
                None => false,
            },
            // Only the type of a list can be written in a definition.
            Type::Defined(_) if !kind(ShapeKind::List) => false,
            Type::Defined(of) => {
                let mut todo = vec![of];
                let mut inside = HashSet::new();
                while let Some(of) = todo.pop() {
                    if !inside.insert(of) {
                        continue;
                    }
                    if let Some(&holds) = seen.get(&of) {
                        if holds {
                            return true;
                        }
                        continue;
                    }
                    for part in self.scoped.types[of].held() {
                        match part {
                            Declared::List(_) => {
                                seen.insert(of, true);
                                return true;
                            }
                            Declared::Named(of) => todo.push(*of),
                            _ => {}
                        }
                    }
                }
                seen.insert(of, false);
                false
            }
            _ => false,
        }
    }

    /// GPU-41: a `String` in a GPU body, once for each line that has it: the line of the
    /// expression, or that of the call in the GPU body through which it is reached. Says whether there
    /// is one.
    fn strings_on_the_gpu(&mut self) -> bool {
        let mut strings = Vec::new();
        for &id in &self.scoped.order {
            let role = &self.scoped.roles[id];
            let given = self.now(self.known[id].given);
            if matches!(role, Role::Arg | Role::Param(_)) || given != Given::Typed(Type::String) {
                continue;
            }
            strings.push(id);
        }
        strings.sort_unstable();
        let lines = self.scoped.lines_on_the_gpu(self.tree, &strings);
        let lines: Vec<u32> = lines.collect();
        // Where only the type of a name says that it is a `String`, the model does not see it where it
        // gave that type up, nor always beside a finding of a type.
        let named = |&id: &usize| !matches!(self.scoped.roles[id], Role::Literal);
        if !lines.is_empty() {
            if strings.iter().any(|&id| self.given_up[id]) {
                self.unstated(RASTER_TYPES);
            }
            if !self.faults.is_empty() && strings.iter().any(named) {
                self.unstated(GPU_BODIES);
            }
        }
        let found = !lines.is_empty();
        self.found_on_the_gpu("E-GPU-04", lines);
        found
    }
}
