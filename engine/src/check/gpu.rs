//! What is wrong on the GPU, or with a value of it (`66-gpu`), once the types are known: in each GPU body and
//! in those its calls reach, at the pools there, and on the top level outside of them. Which bodies these
//! are says [`super::places`], what is wrong with the rasters themselves [`super::sizes`].

use std::cell::{Cell, OnceCell};
use std::collections::BTreeSet;

use super::each::DOMAINS;
use super::following::{FLOW, Following, makes_a_seq};
use super::types::{ANY, DURATION, ID, Name, SHOW_TIME, STRING, Shape, Type, Types};
use super::{BOOL, Checker, INT, MISFIT};
use crate::collection::Operation;
use crate::leaf;
use crate::library::Generic;
use crate::read::{Bracket, Item};
use crate::reading::Filter;
use crate::scope::{
    Binding, Common, Dimensions, Geometry, Given, GpuBody, Kinds, Parts, Role, Target,
    makes_a_collection, most,
};
use crate::stateful::Stateful;

/// The heads of the forms with a condition, or with a value that says which branch computes (GPU-30).
const CONDITIONS: [&str; 6] = ["if", "when", "every-when", "reset-when", "match", "is"];

impl<'t, 'a> Checker<'t, 'a> {
    /// What is wrong on the GPU, or with a value of it.
    pub(super) fn on_the_gpu(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        self.in_gpu_bodies(following);
        self.pools_on_the_gpu();
        self.state_over_a_raster();
        if self.has_a_gpu {
            self.counts_on_the_gpu();
            self.conditions_on_the_gpu();
            self.state_in_the_lifted();
            self.readings_with_a_filter();
            self.loops_over_rasters();
            self.readbacks();
            self.rasters_of_elements();
            self.native_operators_there();
        }
        self.appended_to_the_cpu();
    }

    /// What does not stand in a GPU body: by its form alone ([`Checker::forms_there`]), a field of no fixed size
    /// (GPU-28), a curve or a mesh (GPU-24), a list whose length is not fixed (GPU-41), state per element of a `Seq` (GPU-63), a `String`
    /// (GPU-41), an `Id` (ID-08) and what makes a raster (GPU-83).
    fn in_gpu_bodies(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        let scoped = self.scoped;
        if self.places.bodies.is_empty() {
            return;
        }
        self.functions_in_payloads();
        self.times_there();
        self.comparisons_there();
        self.forms_there();
        let bodies: Vec<usize> = self.places.bodies.iter().map(|body| body.node).collect();
        let mut inside = scoped.inside(&bodies);
        // Where a name is bound stands no expression.
        for binding in &scoped.bindings {
            inside[binding.name] = false;
        }
        // A parameter with the name `_` binds nothing.
        let is_none =
            |id: usize| self.tree.is_blank(id) && !scoped.is_a_written_hole(self.tree, id);
        let typed =
            (0..inside.len()).filter(|&id| inside[id] && self.of[id].is_some() && !is_none(id));
        let typed: Vec<usize> = typed.collect();
        self.fields_there(&typed);
        self.geometry_there(&typed);
        self.lists_there(&typed, following);
        self.state_there(following);
        let maps = self.maps_there(&typed);
        self.values_there("E-GPU-04", STRING, &typed, maps);
        self.values_there("E-GPU-17", ID, &typed, BTreeSet::new());
        self.rasters_there();
        self.lists_as_texels(following);
    }

    /// E-TYP-09 where a GPU body keeps a time until the next tick, also in another value: in the cell of a `prev`, whose
    /// place is that of the name it reads, as the value of an `every-when`, and of an operator with state (STATE-40).
    fn times_there(&mut self) {
        let scoped = self.scoped;
        // What is kept, and where its cell is; an operator that counts a time keeps one whatever it gets.
        let mut kept: Vec<(usize, usize, bool)> = Vec::new();
        for (id, role) in scoped.roles.iter().enumerate() {
            match *role {
                Role::Prev {
                    start: Some(start),
                    ref target,
                    ..
                } => match *target {
                    Target::Name(used) => {
                        let of = &scoped.bindings[scoped.uses[used].binding];
                        kept.push((start, of.form(), false));
                    }
                    Target::Expression(_) => kept.push((start, id, false)),
                    // What a hole or a field of something unknown stands for may come from outside (TYPE-35).
                    Target::Unsaid(leaf) => {
                        let kind = self.tree.leaf(leaf).map(leaf::kind);
                        if !matches!(kind, Some(leaf::Kind::Blank | leaf::Kind::FieldPath)) {
                            kept.push((start, id, false));
                        }
                    }
                },
                Role::EveryWhen { .. } => kept.push((id, id, false)),
                Role::Reads(ref of) if of.by.has_state() => kept.push((id, id, true)),
                ref role => {
                    let first = self.tree.children(id).get(1).copied();
                    match role.stateful() {
                        Some(of) if of.is_timed() => kept.push((id, id, true)),
                        Some(_) => kept.extend(first.map(|first| (first, id, false))),
                        None => {}
                    }
                }
            }
        }
        let mut lines = BTreeSet::new();
        for (node, place, is_timed) in kept {
            if is_timed || self.keeps_a_time(node) {
                let bodies = self.places.bodies.iter();
                let bodies = bodies
                    .filter(|of| self.is_in(node, of.node) && self.belongs_to(place, of.node));
                lines.extend(bodies.map(|of| of.line.unwrap_or(self.line(node))));
            }
        }
        lines.retain(|&line| !self.found.contains(&(line, MISFIT)));
        self.found_in(MISFIT, lines);
    }

    /// Whether what is kept there, such as the start value of a `prev`, has a time in it. Where something in a start value
    /// has no type, that of what the `prev` looks back at says it (PREV-07).
    fn keeps_a_time(&mut self, node: usize) -> bool {
        let is_a_time = |types: &Types, of| matches!(types.now(of), SHOW_TIME | DURATION);
        let own = self.of[node].unwrap_or(ANY);
        if self.carries(own, is_a_time) {
            return true;
        }
        let roles = &self.scoped.roles;
        let nobody_knows = |id: usize| matches!(roles[id], Role::Hole { .. } | Role::Apart(_));
        let Some(prev) = self.tree.parent(node) else {
            return false;
        };
        let target = match &roles[prev] {
            Role::Prev { target, start, .. } if *start == Some(node) => {
                self.scoped.looked_at(*target)
            }
            _ => return false,
        };
        if !(node..self.scoped.ends[node]).any(nobody_knows) {
            return false;
        }
        let mut todo = vec![(own, self.of[target].unwrap_or(ANY))];
        while let Some((own, written)) = todo.pop() {
            if self.types.is_open(own) || self.types.now(own) == ANY {
                if self.carries(written, is_a_time) {
                    return true;
                }
            } else if self.types.name(own) == self.types.name(written) {
                let args = |of| self.types.args(of).to_vec();
                todo.extend(args(own).into_iter().zip(args(written)));
            }
        }
        false
    }

    /// E-GPU-03 where a GPU body compares values that hold a list or a map; of a list or a map itself, its elements are
    /// asked (DATA-38).
    fn comparisons_there(&mut self) {
        let is_one = |types: &Types, of| matches!(types.name(of), Some(Name::List | Name::Map));
        let holds_one = |checker: &mut Self, mut of: Type| {
            // Of a map the values: its keys hold neither.
            if is_one(&checker.types, of) {
                of = *checker.types.args(of).last().expect("it has elements");
            }
            checker.carries(of, is_one)
        };
        let asked = self.asked_there(Some(Common::Eq), &holds_one);
        let mut lines: BTreeSet<u32> = asked.into_iter().flat_map(|(_, lines)| lines).collect();
        lines.extend(self.lines_where_asked(Some(Common::Eq), &holds_one));
        self.found_in("E-GPU-03", lines);
    }

    /// The lines at which a GPU body asks a type of which this holds for an interface, or for this one, each with the
    /// node that asks. What a `:where` asks there comes beside ([`Checker::lines_where_asked`]).
    fn asked_there(
        &mut self,
        interface: Option<Common>,
        holds: &dyn Fn(&mut Self, Type) -> bool,
    ) -> Vec<(usize, BTreeSet<u32>)> {
        let mut found = Vec::new();
        for met in self.interfaces_met.clone() {
            if interface.is_some_and(|interface| interface != met.interface) {
                continue;
            }
            found.push((met.node, self.lines_where(met.of, met.node, holds)));
        }
        found
    }

    /// What no GPU body does, by its form alone: nothing fails in it (GPU-18), it makes no collection (GPU-29),
    /// sends nothing for each element (GPU-36), calls nothing that calls itself (GPU-37), and the text gives
    /// each of its loops a number of steps or a `:max` (GPU-43); and no `sequence` and no `states` runs in it (STEP-36,
    /// STATES-24).
    fn forms_there(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        let fails = |id: usize, role: &Role| match role {
            Role::Generic { of, .. }
            | Role::Miscalled {
                gives: Given::Generic(of),
                ..
            } => *of == Generic::Raise || of.that_fails().is_some(),
            Role::Catch(_) => true,
            // The library has more with `!` than the engine.
            Role::Apart(_) => tree.head(id).is_some_and(|head| head.ends_with('!')),
            _ => false,
        };
        let sends = |id: usize, _: &Role| matches!(scoped.form_at(tree, id), Some("send" | "emit"));
        let makes = |_: usize, role: &Role| makes_a_collection(role);
        let endless = |id: usize, _: &Role| scoped.is_an_endless_loop(tree, id);
        self.where_a_body_has("E-GPU-05", &fails);
        self.where_a_body_has("E-GPU-04", &makes);
        self.where_a_body_has("E-GPU-12", &sends);
        let recursive = self.lines_of_what_calls_itself();
        self.found_in("E-GPU-06", recursive);
        self.where_a_body_has("E-SCHLEIFE-02", &endless);
        // Each `sequence` has a finding of its own (STEP-36).
        for sequence in &scoped.sequences.all {
            for line in self.lines_on_the_gpu(&[sequence.node]) {
                self.found_there("E-ABLAUF-01", line);
            }
        }
        // The same for each `states` (STATES-24).
        for id in scoped.all(|role| matches!(role, Role::States { .. })) {
            for line in self.lines_on_the_gpu(&[id]) {
                self.found_there("E-AUTOMAT-02", line);
            }
        }
    }

    /// E-GPU-07 where a native operator computes for each element on the GPU: in a GPU body, or in the delegate of a `filter`
    /// over a pool there, which is none (GPU-05, GPU-35); and where one that the program declares computes for each place of
    /// such a pool, in the delegate behind its `:init` (GPU-88). Which functions those are says [`super::elements`]. A
    /// `delay` there has state, which has a finding (COLL-58).
    fn native_operators_there(&mut self) {
        let scoped = self.scoped;
        let roles = scoped.roles.iter().enumerate();
        let declared = roles
            .clone()
            .filter(|(_, role)| matches!(role, Role::Native(_)));
        let declared: Vec<usize> = declared.map(|(id, _)| id).collect();
        let native = roles.clone().filter(|(id, role)| {
            let is_a_delay = || role.stateful().is_some_and(Stateful::is_native);
            declared.binary_search(id).is_ok() || is_a_delay()
        });
        let native: Vec<usize> = native.map(|(id, _)| id).collect();
        if native.is_empty() {
            return;
        }
        let tree = self.tree;
        let mut is_a_pool_there = |id: usize| self.kind_of_the_pool(id) == Some(Kinds::GPU_POOL);
        let filters = roles.filter_map(|(id, role)| match role {
            Role::Operation { of, args, .. } if *of == Operation::Filter && is_a_pool_there(id) => {
                args.get(1).copied()
            }
            _ => None,
        });
        let filters: Vec<usize> = filters.collect();
        let mut inits = scoped.inits.clone();
        inits.retain(|&init| tree.parent(init).is_some_and(&mut is_a_pool_there));
        self.found_at("E-GPU-07", &native);
        for (nodes, natives) in [(filters, native), (inits, declared)] {
            if !nodes.is_empty() {
                let bodies = self.per_element(&nodes, false).into_iter();
                let bodies: Vec<GpuBody> = bodies.map(|of| of.body).collect();
                self.found_in("E-GPU-07", self.lines_in(&bodies, &natives));
            }
        }
    }

    /// A finding in each line where a GPU body has a node that is `wanted`.
    fn where_a_body_has(&mut self, code: &'static str, wanted: &dyn Fn(usize, &Role) -> bool) {
        let roles = self.scoped.roles.iter().enumerate();
        let nodes = roles.filter(|&(id, role)| wanted(id, role));
        let nodes: Vec<usize> = nodes.map(|(id, _)| id).collect();
        self.found_in(code, self.lines_on_the_gpu(&nodes));
    }

    /// E-GPU-04 where a texture or a volume is made in a GPU body: by its form, or because something is lifted
    /// over one (GPU-83).
    fn rasters_there(&mut self) {
        let scoped = self.scoped;
        let is_one = |&id: &usize| match scoped.roles[id] {
            Role::Generate { .. } | Role::Fill { .. } => true,
            Role::Miscalled { .. } => matches!(self.tree.head(id), Some("generate" | "fill")),
            _ => self.lifts.contains(&id) && self.types.has_sides(self.typ(id)),
        };
        let made: Vec<usize> = (0..scoped.roles.len()).filter(is_one).collect();
        self.found_in("E-GPU-04", self.lines_on_the_gpu(&made));
    }

    /// E-TYP-09 where the delegate of a `generate` gives a list or a `String`, which is no texel (GPU-84): once in a
    /// line, and only where nothing else is wrong with it in each function that comes there, whoever gives it.
    fn lists_as_texels(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        let mut asked = Vec::new();
        for (id, role) in self.scoped.roles.iter().enumerate() {
            let &Role::Generate { delegate, .. } = role else {
                continue;
            };
            let of = self.typ(delegate);
            // One in a line is enough (TYPE-21).
            if !self.types.is_function(of) || self.found.contains(&(self.line(id), MISFIT)) {
                continue;
            }
            let args = self.types.args(of);
            let gives = *args.last().expect("a function gives something");
            if self.types.now(gives) == STRING || self.types.name(gives) == Some(Name::List) {
                asked.push((id, delegate, gives));
            }
        }
        if asked.is_empty() {
            return;
        }
        let delegates: Vec<usize> = asked.iter().map(|&(_, delegate, _)| delegate).collect();
        let given = self.values_given_by(&delegates).into_iter();
        for ((id, _, gives), values) in asked.into_iter().zip(given) {
            // What gives something else is another fault (ADR-0182).
            let is_wrong = |&&value: &&usize| {
                let of = self.typ(value);
                self.types.are_same(of, gives) || self.types.has_variable(of)
            };
            let wrong: Vec<usize> = values.iter().filter(is_wrong).copied().collect();
            let values = if wrong.is_empty() { values } else { wrong };
            let codes = values.iter();
            let codes = codes.map(|&value| self.has_a_code(value, gives, following));
            let Some(codes) = codes.collect::<Option<Vec<bool>>>() else {
                // Only this `generate` is left open; the next one is looked at.
                self.leave_open_at(id, FLOW);
                continue;
            };
            let rest = values.iter().zip(&codes).filter(|&(_, has_one)| !has_one);
            let rest: Vec<usize> = rest.map(|(&value, _)| value).collect();
            // Beside one that has a finding, what stands in a hole may have one, too (FIND-17).
            let is_told = rest.len() < values.len();
            if !is_told || !rest.into_iter().all(|value| self.is_only_a_hole(value)) {
                self.report(MISFIT, self.line(id));
            }
        }
    }

    /// Whether something else is wrong with the `String` or the list that this expression in a GPU body gives: a
    /// `String` there or a list of no fixed length (GPU-41), a field (GPU-28), or that the list is made there
    /// (GPU-29). None where nobody knows whether a `Seq` arrives there.
    fn has_a_code(
        &mut self,
        node: usize,
        gives: Type,
        following: &OnceCell<Following<'t, 'a>>,
    ) -> Option<bool> {
        let of = self.typ(node);
        let is_a_variable = matches!(self.types.name(of), Some(Name::Rigid(_)));
        let is_a_string = |of: Type| self.types.now(of) == STRING;
        if is_a_string(of) || is_a_variable && is_a_string(gives) || self.is_a_path(node) {
            return Some(true);
        }
        let is_a_list = |checker: &mut Self, of: Type| checker.types.name(of) == Some(Name::List);
        let (mut loose, may_be_loose) = self.loose();
        loose[node] |= may_be_loose[node] && !self.lines_where(of, node, &is_a_list).is_empty();
        let followed = self.followed(following)?;
        let some_open = Cell::new(false);
        if !self
            .loose_lines(&loose, Some(followed), node, &some_open)?
            .is_empty()
        {
            return Some(true);
        }
        let made = self.scoped.behind_names(node);
        if self.makes_one(made) && !self.lines_on_the_gpu(&[made]).is_empty() {
            return Some(true);
        }
        let is_open = some_open.get() || followed.may_get_what_nobody_follows(node);
        (!is_open).then_some(false)
    }

    /// The finding in each line in which one of these nodes is reported.
    fn found_at(&mut self, code: &'static str, nodes: &[usize]) {
        self.found_in(code, self.lines_on_the_gpu(nodes));
    }

    fn found_in(&mut self, code: &'static str, lines: BTreeSet<u32>) {
        for line in lines {
            self.found_there(code, line);
        }
    }

    /// The collections of which a `bounded` takes a fixed number of elements, and those of which a call may whose
    /// operator a hole still stands for (FIND-17).
    fn bounded(&self) -> BTreeSet<usize> {
        let roles = self.scoped.roles.iter();
        let bounded = roles.filter_map(|role| match role {
            Role::Operation {
                of: Operation::Bounded,
                args,
                options,
            } if args.len() == 2 && options.is_empty() => Some(args[0]),
            _ => None,
        });
        let holes = self.scoped.blanks.iter().filter_map(|&hole| {
            let call = self.tree.parent(hole)?;
            let parts = self.tree.children(call);
            let is_a_call = matches!(
                self.tree.nodes()[call].item,
                Item::Seq {
                    bracket: Bracket::Round,
                    ..
                }
            );
            (is_a_call && parts.len() == 3 && parts[0] == hole).then(|| parts[1])
        });
        bounded.chain(holes).collect()
    }

    /// E-GPU-03 at a field that holds a collection, also in a record in it, but for a list that a `bounded` cuts
    /// (GPU-28, GPU-70), and once more each where it holds an animation (ANIM-24) or a score (SCORE-38).
    fn fields_there(&mut self, typed: &[usize]) {
        let bounded = self.bounded();
        let (mut found, mut anims, mut scores) = (Vec::new(), Vec::new(), Vec::new());
        for &id in typed {
            if !self.is_a_path(id) {
                continue;
            }
            let is_a_list = self.types.name(self.typ(id)) == Some(Name::List);
            let [a_collection, an_anim, a_score] = self.unfixed_in(self.typ(id));
            if a_collection && !(is_a_list && bounded.contains(&id)) {
                found.push(id);
            }
            if an_anim {
                anims.push(id);
            }
            if a_score {
                scores.push(id);
            }
        }
        self.found_at("E-GPU-03", &found);
        self.found_at("E-GPU-03", &anims);
        self.found_at("E-GPU-03", &scores);
    }

    /// Whether this is a field path whose field holds a collection, also in a record in it (COLL-15).
    fn is_an_unfixed_field(&mut self, id: usize) -> bool {
        self.is_a_path(id) && self.unfixed_in(self.typ(id)).contains(&true)
    }

    /// Whether this is such a field, or a name in the same GPU body for what a `match` or a `let` takes out of one,
    /// also through further names: the field has its own finding (GPU-28).
    fn is_out_of_a_field(&mut self, id: usize) -> bool {
        let (mut at, mut seen) = (id, BTreeSet::new());
        while !self.is_an_unfixed_field(at) {
            let is_new = matches!(self.scoped.roles[at], Role::Name(_)) && seen.insert(at);
            let Some(&of) = self.gives_on(at).first().filter(|_| is_new) else {
                return false;
            };
            at = of;
        }
        true
    }

    /// E-GPU-03 where a body reads a curve, a mesh or a text that is set by a name that is bound outside of it (GPU-24,
    /// LETTER-08), and E-GPU-04 where it is an animation or a score, which count as lists there (ANIM-24, SCORE-38).
    fn geometry_there(&mut self, typed: &[usize]) {
        let (mut drawn, mut anims, mut scores) = (Vec::new(), Vec::new(), Vec::new());
        for &id in typed.iter().filter(|&&id| !self.is_a_path(id)) {
            match self.types.name(self.typ(id)) {
                Some(Name::Geometry(Geometry::Anim)) => anims.push(id),
                Some(Name::Geometry(_) | Name::Layout) => drawn.push(id),
                Some(Name::Score) => scores.push(id),
                _ => {}
            }
        }
        self.found_in("E-GPU-03", self.lines_of_what_is_captured(&drawn));
        self.found_in("E-GPU-04", self.lines_of_what_is_captured(&anims));
        self.found_in("E-GPU-04", self.lines_of_what_is_captured(&scores));
    }

    /// E-GPU-04 where a list whose length is not fixed comes into a GPU body or arises there, once: not at what gives
    /// it on, nor at what is made there, and neither under a `bounded` nor at a field, which have their own findings
    /// (GPU-41, COLL-66 to COLL-70).
    fn lists_there(&mut self, typed: &[usize], following: &OnceCell<Following<'t, 'a>>) {
        let (mut loose, may_be_loose) = self.loose();
        let is_a_list = |checker: &mut Self, of: Type| checker.types.name(of) == Some(Name::List);
        for &id in typed {
            // One that only a call gives.
            loose[id] |=
                may_be_loose[id] && !self.lines_where(self.typ(id), id, &is_a_list).is_empty();
        }
        let is_first = |&id: &usize| loose[id] && !self.is_a_path(id) && !self.makes_one(id);
        let first: Vec<usize> = typed.iter().copied().filter(is_first).collect();
        let mut of_a_field = first.clone();
        of_a_field.retain(|&id| self.is_out_of_a_field(id));
        let gives_on: Vec<Vec<usize>> = first.iter().map(|&id| self.gives_on(id)).collect();
        let mut asked = first.iter().chain(gives_on.iter().flatten());
        let is_asked = asked.any(|&id| loose[id] && self.is_unclear(id));
        let of = is_asked.then(|| self.followed(following)).flatten();
        if is_asked && of.is_none() {
            return;
        }
        let some_open = Cell::new(false);
        let lines = |id: usize| self.loose_lines(&loose, of, id, &some_open);
        // The lines at which what a node gives on is reported, if a list arrives there of which nobody knows it.
        let lines_open = |id: usize| {
            let (mut todo, mut seen) = (vec![id], BTreeSet::new());
            while let Some(id) = todo.pop() {
                let mut parts = self.gives_on(id);
                parts.retain(|&part| lines(part).is_none() && seen.insert(part));
                todo.extend(parts);
            }
            let lines = seen.into_iter().map(|part| self.line(part));
            lines.collect::<BTreeSet<u32>>()
        };
        let (mut found, mut is_open) = (BTreeSet::new(), false);
        for (&id, before) in first.iter().zip(&gives_on) {
            let Some(here) = lines(id) else {
                is_open = true;
                continue;
            };
            if here.is_empty() || of_a_field.contains(&id) {
                continue;
            }
            // What it gives on is reported there, in a function for each call of its own.
            let there = before.iter().filter_map(|&k| lines(k)).flatten();
            let there: BTreeSet<u32> = there.collect();
            let is_told = !there.is_empty() && self.places.is_there(id);
            if is_told || before.iter().any(|&k| self.makes_one(k)) {
                continue;
            }
            if lines_open(id).iter().any(|&line| line != self.line(id)) {
                // It stands there or in this line, nobody knows.
                is_open = true;
                continue;
            }
            found.extend(here.difference(&there));
        }
        if is_open || some_open.get() {
            self.leave_open(FLOW);
        }
        self.found_in("E-GPU-04", found);
    }

    /// For each node whether it is a list whose length nothing fixes, wherever it stands, but for one of which a
    /// `bounded` takes some elements, and one that may be a `Seq` because a hole may (TYPE-35); and whether it is one
    /// where it is a list.
    fn loose(&self) -> (Vec<bool>, Vec<bool>) {
        let (bounded, mut lengths) = (self.bounded(), self.lengths(Some(u64::MAX), u64::MAX));
        for (id, role) in self.scoped.roles.iter().enumerate() {
            if let (Role::Prev { .. }, Some(&target)) = (role, self.args(id).first())
                && let Some(of) = self.scoped.expression_of(self.tree, target)
            {
                lengths[target] = lengths[of];
            }
        }
        let nodes = 0..self.scoped.roles.len();
        let may_be = |id: usize| {
            lengths[id].is_none() && !bounded.contains(&id) && self.kinds[id] != Kinds::NONE
        };
        let may_be: Vec<bool> = nodes.map(may_be).collect();
        let is_a_list = |id: usize| self.types.name(self.typ(id)) == Some(Name::List);
        let loose = may_be.iter().enumerate();
        let loose = loose.map(|(id, &may_be)| may_be && is_a_list(id)).collect();
        (loose, may_be)
    }

    /// Whether only the way of its values shows whether the list here is a `Seq`.
    fn is_unclear(&self, id: usize) -> bool {
        !matches!(self.kinds[id].only(), Some(Kinds::LIST | Kinds::SEQ))
    }

    /// The lines in which such a loose list is reported at a node; none where nobody can say whether it is one. Where nobody
    /// can say it only of some calls, `some_open` says so.
    fn loose_lines(
        &self,
        loose: &[bool],
        following: Option<&Following<'t, 'a>>,
        id: usize,
        some_open: &Cell<bool>,
    ) -> Option<BTreeSet<u32>> {
        match self.kinds[id].only() {
            _ if !loose[id] => Some(BTreeSet::new()),
            Some(Kinds::LIST) => Some(self.lines_on_the_gpu(&[id])),
            Some(Kinds::SEQ) => Some(BTreeSet::new()),
            _ => {
                let own = self.places.bodies.iter().filter(|of| of.line.is_none());
                let around: Vec<_> = own.map(|of| of.node..self.scoped.ends[of.node]).collect();
                let around: Vec<_> = around.into_iter().filter(|of| of.contains(&id)).collect();
                // What stands in the GPU body does not call the function around it.
                let is_outside = |hole: usize| !around.iter().any(|of| of.contains(&hole));
                let may_be_called = |from: usize| {
                    let mut functions = self.scoped.functions_around(self.tree, from);
                    functions.any(|of| {
                        let holes = self.meant.naming_holes(self.scoped, of);
                        let mut holes = holes.into_iter();
                        holes.any(|hole| is_outside(hole) || !self.is_in(hole, of))
                    })
                };
                let is_there = |k: usize| self.places.is_there(k);
                let (lines, is_open) = following?.unbounded(id, is_there, &may_be_called)?;
                some_open.set(some_open.get() || is_open);
                Some(lines)
            }
        }
    }

    /// Whether a collection is made here.
    fn makes_one(&self, id: usize) -> bool {
        let is_square = matches!(
            self.tree.nodes()[id].item,
            Item::Seq {
                bracket: Bracket::Square,
                ..
            }
        );
        is_square || makes_a_collection(&self.scoped.roles[id])
    }

    /// The expressions whose value or whose elements this one gives on, as far as it stands in the same GPU body: for
    /// a name in the pattern of a `match` the value that is matched.
    fn gives_on(&self, id: usize) -> Vec<usize> {
        let scoped = self.scoped;
        let matched = || scoped.matched_by(self.tree, id);
        if let Some(of) = scoped.expression_of(self.tree, id).or_else(matched) {
            let holds = |node: usize, k: usize| (node..scoped.ends[node]).contains(&k);
            let mut bodies = self.places.bodies.iter();
            let is_beside = bodies.any(|body| holds(body.node, id) && holds(body.node, of));
            return is_beside.then_some(of).into_iter().collect();
        }
        match &scoped.roles[id] {
            Role::ForEach { pairs, .. } => pairs.iter().map(|&(_, k)| k).collect(),
            Role::Match { branches, .. } | Role::Fade { branches, .. } => {
                let expressions =
                    branches
                        .iter()
                        .filter_map(|&branch| match scoped.roles[branch] {
                            Role::Branch { expression, .. } => Some(expression),
                            _ => None,
                        });
                expressions.collect()
            }
            Role::Body { body, .. } if self.tree.head(id) == Some("let") => {
                body.last().copied().into_iter().collect()
            }
            _ => self.args(id).to_vec(),
        }
    }

    /// E-GPU-15 at a `for-each` over a `Seq` whose elements have state: in the body where the `Seq` arises, and at each
    /// call there that passes one on (GPU-63).
    fn state_there(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        let scoped = self.scoped;
        if !makes_a_seq(self.tree, scoped) {
            return;
        }
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::ForEach { pairs, .. } = role else {
                continue;
            };
            let mut bodies = self.places.bodies.iter();
            let is_reached = bodies.any(|of| (of.node..scoped.ends[of.node]).contains(&id));
            if !is_reached || !scoped.state_of_elements[id] {
                continue;
            }
            let mut lines = BTreeSet::new();
            for &(_, collection) in pairs {
                if !matches!(self.kinds[collection].only(), None | Some(Kinds::SEQ)) {
                    continue;
                }
                let Some(of) = self.followed(following) else {
                    return;
                };
                let is_there = |k: usize| self.places.is_there(k);
                let (Some(passed), Some(entries)) =
                    (of.passed(collection), of.entries(collection, is_there))
                else {
                    self.leave_open_at(id, FLOW);
                    continue;
                };
                if self.places.is_there(id) {
                    let at = passed.into_iter().map(|call| self.line(call.unwrap_or(id)));
                    lines.extend(at);
                }
                lines.extend(entries.into_iter().map(|call| self.line(call)));
            }
            self.found_in("E-GPU-15", lines);
        }
    }

    /// Which function a pattern takes out of a payload is not followed, so nobody knows whether a hole stands in it or whether
    /// it can fail (GPU-18, GPU-20): neither where a GPU body calls it nor where the program hands it on, perhaps to one.
    fn functions_in_payloads(&mut self) {
        let scoped = self.scoped;
        let is_of_a_pattern = |of: &Binding| {
            let is_a_branch = |form| matches!(scoped.roles[form], Role::Branch { .. });
            of.expression == of.name && is_a_branch(of.form())
        };
        for of in &scoped.uses {
            let binding = &scoped.bindings[of.binding];
            if !is_of_a_pattern(binding) || !self.types.is_function(self.typ(binding.name)) {
                continue;
            }
            let call = self.tree.parent(of.node);
            let call = call.and_then(|call| self.tree.call_of(call));
            let is_called = call.is_some_and(|call| call[0] == of.node);
            if !is_called || self.places.is_there(of.node) {
                self.leave_open_at(of.node, FLOW);
            }
        }
    }

    /// The lines at which a map stands in a GPU body (GPU-41), but for one out of a field, which has its own finding
    /// (GPU-28).
    fn maps_there(&mut self, typed: &[usize]) -> BTreeSet<u32> {
        let is_a_map = |checker: &mut Self, of: Type| checker.types.name(of) == Some(Name::Map);
        let mut lines = BTreeSet::new();
        let is_one = |types: &Types, of: Type| types.name(of) == Some(Name::Map);
        for &id in typed {
            let here = self.lines_where(self.typ(id), id, &is_a_map);
            if !here.is_empty()
                && !self.is_out_of_a_field(id)
                && !self.is_typed_from_beside(id, &is_one)
            {
                lines.extend(here);
            }
        }
        lines
    }

    /// A finding where a GPU body has a value of this type: as the value of an expression, or inside what it
    /// compares, orders or mixes, which reads every field; there it stands where that begins (FIND-07). So
    /// it does at these `others`.
    fn values_there(
        &mut self,
        code: &'static str,
        wanted: Type,
        typed: &[usize],
        others: BTreeSet<u32>,
    ) {
        let is_wanted = |checker: &mut Self, of: Type| checker.types.now(of) == wanted;
        let holds_one = |checker: &mut Self, of: Type| {
            checker.types.now(of) != wanted
                && checker.carries(of, |types, of| types.now(of) == wanted)
        };
        let mut lines = others;
        for &id in typed {
            let here = self.lines_where(self.typ(id), id, &is_wanted);
            if !here.is_empty()
                && !self.is_typed_from_beside(id, &|types, of| types.now(of) == wanted)
            {
                lines.extend(here);
            }
        }
        for (_, there) in self.asked_there(None, &holds_one) {
            lines.extend(there);
        }
        for (node, there) in self.asked_there(None, &is_wanted) {
            // Where one stands beside it, that one has its own.
            let mut items = self.tree.children(node).to_vec();
            items.retain(|&item| self.of[item].is_some());
            let stands_beside = !there.is_empty()
                && items.into_iter().any(|item| {
                    let of = self.typ(item);
                    !self.lines_where(of, item, &is_wanted).is_empty()
                });
            if !stands_beside {
                lines.extend(there);
            }
        }
        lines.extend(self.lines_where_asked(None, &holds_one));
        lines.extend(self.lines_where_asked(None, &is_wanted));
        self.found_in(code, lines);
    }

    /// E-GPU-08 at a pool on the GPU whose elements have an `Id` in a field (GPU-33). No `fold` goes over such a
    /// pool, E-GPU-09 (GPU-34).
    fn pools_on_the_gpu(&mut self) {
        for (id, role) in self.scoped.roles.iter().enumerate() {
            match role {
                Role::Pool { .. }
                | Role::Miscalled {
                    gives: Given::Pool { is_read: true, .. },
                    ..
                } if self.kinds[id].only() == Some(Kinds::GPU_POOL) => {
                    let of = self.typ(id);
                    if self.types.name(of) != Some(Name::Pool) {
                        continue;
                    }
                    let element = self.types.args(of)[0];
                    let is_an_id = |checker: &Checker<'_, '_>, of| checker.types.now(of) == ID;
                    if is_an_id(self, element) || !self.holds(element, false, is_an_id) {
                        continue;
                    }
                    self.found_there("E-GPU-08", self.line(id));
                }
                Role::Operation {
                    of: Operation::Fold,
                    args,
                    options,
                } if options.is_empty()
                    && args.len() == 3
                    && self.kind_of_the_pool(args[1]) == Some(Kinds::GPU_POOL) =>
                {
                    self.found_there("E-GPU-09", self.line(id));
                }
                _ => {}
            }
        }
    }

    /// E-GPU-19 at an `append` that takes a pool on the GPU to a collection on the CPU, wherever it computes there
    /// (GPU-89). Where the finding hangs on a side that the text does not show, the model stops.
    fn appended_to_the_cpu(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        for (id, role) in scoped.roles.iter().enumerate() {
            let args = match role {
                Role::Operation {
                    of: Operation::Append,
                    args,
                    options,
                } if options.is_empty() => args,
                _ => continue,
            };
            let &[to, from] = &args[..] else {
                continue;
            };
            let [to_a, from_a] = [to, from].map(|of| self.types.name(self.typ(of)));
            let is_appended = matches!(to_a, Some(Name::List | Name::Pool));
            if !is_appended || from_a != Some(Name::Pool) {
                continue;
            }
            // A hole may make a GPU body of a function that it gets (FIND-17).
            let mut functions = scoped.functions_around(tree, id);
            let may_be_there = functions.any(|of| {
                matches!(scoped.roles[of], Role::Fn { .. }) && self.places.may_compute_there(of)
            });
            if (may_be_there || self.places.is_there(id)) && !self.places.is_on_top(id) {
                continue;
            }
            let sides = self.sides_of_pools();
            let is_told =
                |pool: usize| sides.is_told(pool) && !sides.at(pool).holds(Kinds::EITHER_POOL);
            let is_a_list = to_a == Some(Name::List);
            if !is_told(from) || !(is_a_list || is_told(to)) {
                continue;
            }
            let goes_to = match is_a_list {
                true => Kinds::POOL,
                false => sides.at(to),
            };
            let comes = sides.at(from);
            if goes_to == Kinds::POOL && comes == Kinds::GPU_POOL {
                self.found_there("E-GPU-19", self.line(id));
            } else if goes_to.holds(Kinds::POOL) && comes.holds(Kinds::GPU_POOL) {
                self.leave_open_at(id, DOMAINS);
            }
        }
    }

    /// The dimensions of the raster here, none for anything else.
    pub(super) fn over(&self, node: usize) -> Option<Dimensions> {
        match self.types.shape(self.typ(node)) {
            Shape::Raster(of) => Some(of),
            _ => None,
        }
    }

    /// The same for a texture or a volume alone.
    pub(super) fn over_sides(&self, node: usize) -> Option<Dimensions> {
        self.over(node).filter(|of| of.has_sides())
    }

    /// GPU-27: how often something is done on the top level, or whether it ends, by a value on the GPU.
    fn counts_on_the_gpu(&mut self) {
        for (id, role) in self.scoped.roles.iter().enumerate() {
            let Role::Operation { of, args, options } = role else {
                continue;
            };
            let count = of.count().and_then(|k| args.get(k)).copied();
            let mut counts = count.into_iter().chain(most(self.tree, options));
            let ends = match (of, &args[..]) {
                (Operation::IterateUntil, &[_, _, ends]) => self.gives_a_raster(ends),
                _ => false,
            };
            if (ends || counts.any(|k| self.over(k).is_some())) && self.places.is_on_top(id) {
                self.found_there("E-GPU-02", self.line(id));
            }
        }
    }

    /// Whether what this function gives is a raster.
    fn gives_a_raster(&self, function: usize) -> bool {
        let of = self.typ(function);
        let gives = self.types.args(of).last().copied();
        let gives = gives.filter(|_| self.types.is_function(of));
        gives.is_some_and(|of| matches!(self.types.shape(of), Shape::Raster(_)))
    }

    /// GPU-30: a texture or a volume as the condition of a form, or a value on the GPU as that of one on the top
    /// level.
    fn conditions_on_the_gpu(&mut self) {
        for id in 0..self.scoped.roles.len() {
            let head = self.scoped.form_at(self.tree, id);
            if !head.is_some_and(|head| CONDITIONS.contains(&head)) {
                continue;
            }
            let condition = self.tree.children(id).get(1);
            let is_wrong = match condition.and_then(|&k| self.over(k)) {
                Some(Dimensions::Zero) => self.places.is_on_top(id),
                over => over.is_some(),
            };
            if is_wrong {
                self.found_there("E-LIFT-01", self.line(id));
            }
        }
    }

    /// GPU-31: an operator with state is not lifted, whether the state arises in it or in one it calls or names.
    fn state_in_the_lifted(&mut self) {
        if self.lifts.is_empty() {
            return;
        }
        let tree = self.tree;
        let has_state = self.scoped.reaching(|_, role| role.is_state(tree));
        for (id, role) in self.scoped.roles.iter().enumerate() {
            if let Role::Call { defop, .. } = *role
                && has_state[defop]
                && self.scoped.defops[defop].method.is_none()
                && self.lifts.contains(&id)
                && self.over(id).is_some()
            {
                self.found_there("E-LIFT-02", self.line(id));
            }
        }
    }

    /// GPU-40: a `sample` with a filter over texels of which nobody mixes two, and a `readback` that makes a
    /// texture of them smaller (RASTER-80).
    fn readings_with_a_filter(&mut self) {
        for (id, role) in self.scoped.roles.iter().enumerate() {
            let raster = match *role {
                Role::Texel {
                    raster,
                    filter: Some(Filter::Linear),
                    ..
                } => raster,
                Role::Prev {
                    target,
                    delay: Some(_),
                    ..
                } if self.scoped.scales.contains_key(&id) => self.scoped.looked_at(target),
                _ => continue,
            };
            let texel = self.types.texel_of(self.typ(raster));
            if self.over(raster).is_some()
                && texel.is_some_and(|texel| self.holds(texel, true, |of, t| of.is_unmixed(t)))
            {
                self.found_there("E-GPU-14", self.line(id));
            }
        }
    }

    /// An `Int`, a `Bool`, a vector of `Int` or an enum (RASTER-08).
    fn is_unmixed(&self, of: Type) -> bool {
        let is_an_enum = matches!(self.types.name(of), Some(Name::Defined(of))
            if matches!(self.scoped.types[of].parts, Parts::Enum(_)));
        let of_int = self.types.vector(of).is_some_and(|of| of.of_int);
        is_an_enum || of_int || matches!(self.types.now(of), INT | BOOL)
    }

    /// GPU-46: a loop on the top level that starts with a texture or a volume, where the text gives no number for
    /// how often it computes.
    fn loops_over_rasters(&mut self) {
        for (id, role) in self.scoped.roles.iter().enumerate() {
            let Role::Operation { of, args, .. } = role else {
                continue;
            };
            let is_a_loop = !of.delegates().is_empty() && *of != Operation::Fold;
            let start = args.first().filter(|_| is_a_loop);
            if start.is_some_and(|&start| self.over_sides(start).is_some())
                && self.scoped.is_an_endless_loop(self.tree, id)
                && self.places.is_on_top(id)
            {
                self.found_there("E-SCHLEIFE-02", self.line(id));
            }
        }
    }

    /// What a `readback` is and costs: it has a start value and stands outside every GPU body (GPU-49), and the
    /// number after its `:delay` stands in the text (GPU-56). A texture and a pool cost a hint (GPU-60, GPU-72),
    /// and a volume does not come back (GPU-73).
    fn readbacks(&mut self) {
        for (id, role) in self.scoped.roles.iter().enumerate() {
            let Role::Prev {
                target,
                start,
                delay: Some(delay),
            } = *role
            else {
                continue;
            };
            let line = self.line(id);
            let mut wrong = self.lines_on_the_gpu(&[id]);
            wrong.extend(start.is_none().then_some(line));
            self.found_in("E-GPU-13", wrong);
            if delay == 0 {
                self.found_there("E-GPU-13", line);
            }
            let read = self.scoped.looked_at(target);
            match self.over(read) {
                Some(Dimensions::Two) => self.found_there("W-HINWEIS-11", line),
                Some(Dimensions::Three) => self.found_there("E-GPU-18", line),
                Some(Dimensions::Zero) => {}
                // One on the CPU is another error, also where a hole brings it (FIND-18).
                None if !matches!(self.kind_of_the_pool(read), None | Some(Kinds::POOL)) => {
                    self.found_there("W-HINWEIS-11", line);
                }
                None => {}
            }
        }
    }

    /// GPU-68: a texture or a volume that the body of a `for-each` makes for each element, at every call that
    /// gives one, by its own type or by what a call of the `defop` around it gives (GPU-80).
    fn rasters_of_elements(&mut self) {
        let mut inside = vec![false; self.scoped.roles.len()];
        for role in &self.scoped.roles {
            if let Role::ForEach { pairs, body, .. } = role {
                let is_there = self
                    .kinds_of_the_pools(pairs)
                    .contains(&Some(Kinds::GPU_POOL));
                for &k in body.iter().filter(|_| !is_there) {
                    if !inside[k] {
                        inside[k..self.scoped.ends[k]].fill(true);
                    }
                }
            }
        }
        let calls = (0..inside.len()).filter(|&id| inside[id] && self.tree.head(id).is_some());
        let calls: Vec<usize> = calls.collect();
        let mut lines = BTreeSet::new();
        for id in calls {
            let of = self.typ(id);
            let there = self.at_calls(of, id);
            let mut there = there.into_iter().map(|(of, _)| of).chain([of]);
            if there.any(|of| self.types.has_sides(of)) {
                lines.insert(self.line(id));
            }
        }
        self.found_in("W-KOSTEN-01", lines);
    }
}
