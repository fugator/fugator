//! What is wrong on the GPU, or with a value of it (`66-gpu`), once the types are known: in each GPU body and
//! in those its calls reach, at the pools there, and on the top level outside of them. Which bodies these
//! are says [`super::places`], what is wrong with the rasters themselves [`super::sizes`].

use std::cell::OnceCell;
use std::collections::BTreeSet;

use super::following::{FLOW, Following, makes_a_seq};
use super::types::{DURATION, ID, Name, SHOW_TIME, STRING, Shape, Type, Types};
use super::{BOOL, Checker, INT, MISFIT, Met};
use crate::collection::Operation;
use crate::part::FAULT;
use crate::read::{Bracket, Item};
use crate::reading::Filter;
use crate::scope::{
    Common, Dimensions, Given, Kinds, Parts, Role, Target, makes_a_collection, most,
};
use crate::stateful::Stateful;

/// Whether a cell in a GPU body may hold a time, is an open question.
const TIME_IN_A_CELL: &str = "NR-125";

/// Whether a GPU body may compare values that hold a list in a field or a payload, is an open question.
const LISTS_IN_WHAT_IT_COMPARES: &str = "NR-123";

/// The heads of the forms with a condition, or with a value that says which branch computes (GPU-30).
const CONDITIONS: [&str; 6] = ["if", "when", "every-when", "reset-when", "match", "is"];

impl<'t, 'a> Checker<'t, 'a> {
    /// What is wrong on the GPU, or with a value of it.
    pub(super) fn on_the_gpu(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        self.in_gpu_bodies(following);
        self.pools_on_the_gpu();
        self.state_over_a_raster();
        if super::raster::computes_on_the_gpu(self.scoped) {
            self.counts_on_the_gpu();
            self.conditions_on_the_gpu();
            self.state_in_the_lifted();
            self.readings_with_a_filter();
            self.loops_over_rasters();
            self.readbacks();
            self.rasters_of_elements();
        }
    }

    /// What does not stand in a GPU body: by its form alone ([`Checker::forms_there`]), a field of no fixed size
    /// (GPU-28), a curve or a mesh (GPU-24), a list whose length is not fixed (GPU-41), state per element of a `Seq` (GPU-63), a `String`
    /// (GPU-41), an `Id` (ID-08) and what makes a raster (GPU-83).
    fn in_gpu_bodies(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        let scoped = self.scoped;
        if self.places.bodies.is_empty() {
            return;
        }
        if scoped.has_a_bracket_like_a_form(self.tree) {
            self.unstated.get_or_insert(FAULT);
        }
        self.times_there();
        self.comparisons_there();
        self.forms_there();
        let bodies: Vec<usize> = self.places.bodies.iter().map(|body| body.node).collect();
        let mut inside = scoped.inside(&bodies);
        // The model finds what no GPU body does also where a chain hands it to a form that the checker does not read,
        // though it stands in that form then (DEFOP-31), and it takes a `module` or a `use` there for a call.
        let mut brackets = scoped.handed_on.iter();
        let is_misread =
            |&node: &usize| inside[node] && scoped.holds_one_like_a_form(self.tree, node);
        let is_a_module = |node: usize| {
            inside[node]
                && match bodies.contains(&node) {
                    true => scoped.is_a_module_over_a_form(self.tree, node),
                    false => scoped.is_a_module_in_a_form(self.tree, node),
                }
        };
        // Nobody reads what stands in an `output` that is not written as one (box `signatures`), but the model.
        let is_unread = |node: usize| {
            matches!(scoped.roles[node], Role::Act)
                && inside[node]
                && self.tree.head(node) == Some("output")
                && (self.tree.children(node).iter())
                    .any(|&part| scoped.holds_one_like_a_form(self.tree, part))
        };
        if brackets.any(is_misread)
            || (0..inside.len()).any(|node| is_a_module(node) || is_unread(node))
        {
            self.unstated.get_or_insert(FAULT);
        }
        // Where a name is bound stands no expression.
        for binding in &scoped.bindings {
            inside[binding.name] = false;
        }
        let typed = (0..inside.len()).filter(|&id| inside[id] && self.of[id].is_some());
        let typed: Vec<usize> = typed.collect();
        self.fields_there(&typed);
        self.geometry_there(&typed);
        self.lists_there(&typed, following);
        self.state_there(following);
        let maps = self.maps_there(&typed);
        self.values_there("E-GPU-04", STRING, &typed, maps);
        self.values_there("E-GPU-17", ID, &typed, Vec::new());
        self.rasters_there();
        self.lists_as_texels(following);
    }

    /// Where a cell in a GPU body holds a time, of a `prev` or of an operator that counts one (STATE-03).
    fn times_there(&mut self) {
        let cells = self.scoped.roles.iter().enumerate();
        let cells: Vec<usize> = cells
            .filter(|(_, role)| {
                matches!(role, Role::Prev { start: Some(start), .. }
                    if matches!(self.types.now(self.typ(*start)), SHOW_TIME | DURATION))
                    || role.stateful().is_some_and(Stateful::is_timed)
            })
            .map(|(id, _)| id)
            .collect();
        if !self.lines_on_the_gpu(&cells).is_empty() {
            self.leave_open(TIME_IN_A_CELL);
        }
    }

    /// Where a GPU body compares values that hold a list or a map, and are none.
    fn comparisons_there(&mut self) {
        let mut found = Vec::new();
        for met in self.interfaces_met.clone() {
            let Met {
                interface,
                node,
                of,
                ..
            } = met;
            let is_one = |types: &Types, of| matches!(types.name(of), Some(Name::List | Name::Map));
            let mut element = of;
            // Of a map the values: its keys hold neither (DATA-38).
            while is_one(&self.types, element) {
                element = *self.types.args(element).last().expect("it has elements");
            }
            if interface == Common::Eq && self.carries(element, is_one) {
                found.push(node);
            }
        }
        found.sort_unstable();
        if !self.lines_on_the_gpu(&found).is_empty() {
            self.leave_open(LISTS_IN_WHAT_IT_COMPARES);
        }
    }

    /// What no GPU body does, by its form alone: nothing fails in it (GPU-18), it makes no collection (GPU-29),
    /// sends nothing for each element (GPU-36), calls nothing that calls itself (GPU-37), and the text gives
    /// each of its loops a number of steps or a `:max` (GPU-43); and no `sequence` runs in it (STEP-36).
    fn forms_there(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        // Of these forms the engine has none, so they are like holes.
        let fails = |id: usize, role: &Role| {
            let head = tree.head(id).filter(|_| matches!(role, Role::Apart(_)));
            head.is_some_and(|head| {
                matches!(head, "raise" | "catch" | "try") || head.ends_with('!')
            })
        };
        let recursive = |_: usize, role: &Role| match role {
            Role::Defop(defop) => {
                let of = &scoped.defops[*defop];
                of.circle.is_some() && of.method.is_none() && !of.free
            }
            _ => false,
        };
        let sends = |id: usize, _: &Role| matches!(scoped.form_at(tree, id), Some("send" | "emit"));
        let makes = |_: usize, role: &Role| makes_a_collection(role);
        let endless = |id: usize, _: &Role| scoped.is_an_endless_loop(tree, id);
        self.where_a_body_has("E-GPU-05", &fails);
        self.where_a_body_has("E-GPU-04", &makes);
        self.where_a_body_has("E-GPU-12", &sends);
        self.where_a_body_has("E-GPU-06", &recursive);
        self.where_a_body_has("E-SCHLEIFE-02", &endless);
        // Each `sequence` has a finding of its own (STEP-36).
        for sequence in &scoped.sequences.all {
            for line in self.lines_on_the_gpu(&[sequence.node]) {
                self.found_there("E-ABLAUF-01", line);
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
    /// line, and only where nothing else is wrong with it.
    fn lists_as_texels(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        let scoped = self.scoped;
        for (id, role) in scoped.roles.iter().enumerate() {
            let &Role::Generate { delegate, .. } = role else {
                continue;
            };
            let of = self.typ(delegate);
            // One in a line is enough (TYPE-21).
            if !self.types.is_function(of) || self.found.contains(&(self.line(id), MISFIT)) {
                continue;
            }
            let gives = *self
                .types
                .args(of)
                .last()
                .expect("a function gives something");
            let is_a_string = self.types.now(gives) == STRING;
            if is_a_string || self.types.name(gives) == Some(Name::List) {
                let (given, by_a_chain) = self.texel_given(delegate);
                if !given.is_some_and(|given| self.has_a_code(given, following)) {
                    self.report(MISFIT, self.line(id));
                } else if by_a_chain {
                    // The model does not find the function in the value of a chain, against DEFOP-31.
                    self.unstated.get_or_insert(FAULT);
                }
            }
        }
    }

    /// The expression whose value a delegate gives, where the text shows its function: a `fn`, also behind names
    /// or as the value of a `let`, or the `defop` that its bare name names (FN-05). And whether a chain gives that.
    fn texel_given(&self, delegate: usize) -> (Option<usize>, bool) {
        let scoped = self.scoped;
        let mut node = scoped.behind_names(delegate);
        let mut seen = BTreeSet::new();
        let mut by_a_chain = false;
        while let Role::Body { body, .. } = &scoped.roles[node]
            && let Some(&last) = body.last()
            && seen.insert(node)
        {
            by_a_chain |= self.tree.is_a_chain(node);
            node = scoped.behind_names(last);
        }
        let given = match &scoped.roles[node] {
            Role::Fn { body, .. } => body.last().copied(),
            Role::Bare { defop, .. } => scoped.defops[*defop].body.last().copied(),
            _ => None,
        };
        (given, by_a_chain)
    }

    /// Whether something else is wrong with the `String` or the list that this expression in a GPU body gives: a
    /// `String` there or a list of no fixed length (GPU-41), a field (GPU-28), or that the list is made there
    /// (GPU-29).
    fn has_a_code(&mut self, node: usize, following: &OnceCell<Following<'t, 'a>>) -> bool {
        if self.types.now(self.typ(node)) == STRING || self.is_a_path(node) {
            return true;
        }
        let made = self.scoped.behind_names(node);
        let is_made_there = self.makes_one(made) && !self.lines_on_the_gpu(&[made]).is_empty();
        if is_made_there && !self.tree.is_a_chain(made) {
            return true;
        }
        let loose = self.loose();
        let of = match loose[node] && self.is_unclear(node) {
            true => self.followed(following),
            false => None,
        };
        match self.loose_lines(&loose, of, node) {
            // The model does not see that a chain is the call that makes the list (DEFOP-31).
            Some(lines) if lines.is_empty() && is_made_there => {
                self.unstated.get_or_insert(FAULT);
                true
            }
            Some(lines) => !lines.is_empty(),
            None => {
                // There the model stops as a whole and does not say what else it found (FIND-02).
                self.unstated.get_or_insert(FLOW);
                true
            }
        }
    }

    /// The finding in each line in which one of these values is reported.
    fn found_at(&mut self, code: &'static str, nodes: &[usize]) {
        self.found_in(code, self.lines_of_values(nodes));
    }

    /// The lines in which the GPU bodies have these values: that of a chain also stands where the chain begins.
    fn lines_of_values(&self, nodes: &[usize]) -> BTreeSet<u32> {
        let mut lines = self.lines_on_the_gpu(nodes);
        let ends = nodes.iter().filter(|&&id| self.tree.is_a_chain(id));
        for &id in ends.filter(|&&id| self.places.is_there(id)) {
            lines.extend(self.tree.nodes()[id].chain());
        }
        lines
    }

    fn found_in(&mut self, code: &'static str, lines: BTreeSet<u32>) {
        for line in lines {
            self.found_there(code, line);
        }
    }

    /// The collections of which a `bounded` takes a fixed number of elements.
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
        bounded.collect()
    }

    /// E-GPU-03 at a field that holds a collection, also in a record in it, but for a list that a `bounded` cuts
    /// (GPU-28, GPU-70).
    fn fields_there(&mut self, typed: &[usize]) {
        let bounded = self.bounded();
        let mut found = Vec::new();
        for &id in typed {
            let is_a_list = self.types.name(self.typ(id)) == Some(Name::List);
            if self.is_an_unfixed_field(id) && !(is_a_list && bounded.contains(&id)) {
                found.push(id);
            }
        }
        self.found_at("E-GPU-03", &found);
    }

    /// Whether this is a field path whose field holds a collection, also in a record in it (COLL-15). A texture has one
    /// size, whatever its texels are, and a texel is none.
    fn is_an_unfixed_field(&mut self, id: usize) -> bool {
        let is_one = |types: &Types, of: Type| {
            matches!(
                types.name(of),
                Some(Name::List | Name::Map | Name::Pool | Name::Events | Name::Geometry(_))
            )
        };
        self.is_a_path(id) && self.carries_beside_rasters(self.typ(id), is_one)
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

    /// E-GPU-03 where a body reads a curve or a mesh by a name that is bound outside of it (GPU-24).
    fn geometry_there(&mut self, typed: &[usize]) {
        let is_one = |&&id: &&usize| {
            matches!(self.types.name(self.typ(id)), Some(Name::Geometry(_))) && !self.is_a_path(id)
        };
        let names: Vec<usize> = typed.iter().filter(is_one).copied().collect();
        self.found_in("E-GPU-03", self.lines_of_what_is_captured(&names));
    }

    /// E-GPU-04 where a list whose length is not fixed comes into a GPU body or arises there, once: not at what gives
    /// it on, nor at what is made there, and neither under a `bounded` nor at a field, which have their own findings
    /// (GPU-41, COLL-66 to COLL-70).
    fn lists_there(&mut self, typed: &[usize], following: &OnceCell<Following<'t, 'a>>) {
        let loose = self.loose();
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
        let lines = |id: usize| self.loose_lines(&loose, of, id);
        let (mut found, mut is_open, mut is_misread) = (BTreeSet::new(), false, false);
        for (&id, before) in first.iter().zip(&gives_on) {
            let Some(here) = lines(id) else {
                is_open = true;
                continue;
            };
            if here.is_empty() || of_a_field.contains(&id) {
                continue;
            }
            // Whether one of those comes from before it, as far as somebody can say so.
            let comes = |&&k: &&usize| {
                self.makes_one(k) && !self.tree.is_a_chain(k)
                    || lines(k).is_none_or(|of| !of.is_empty())
            };
            match before.iter().find(comes) {
                Some(&k) => is_open |= !self.makes_one(k) && lines(k).is_none(),
                // The model does not see that a chain is the call that makes the list (DEFOP-31).
                None if before.iter().any(|&k| self.makes_one(k)) => is_misread = true,
                None => found.extend(here),
            }
        }
        if is_misread {
            self.unstated.get_or_insert(FAULT);
        }
        if is_open {
            self.leave_open(FLOW);
        }
        self.found_in("E-GPU-04", found);
    }

    /// For each node whether it is a list whose length nothing fixes, wherever it stands, but for one of which a
    /// `bounded` takes some elements. A `prev` without a start value is like a hole (FIND-12).
    fn loose(&self) -> Vec<bool> {
        let (bounded, mut lengths) = (self.bounded(), self.lengths());
        for (id, role) in self.scoped.roles.iter().enumerate() {
            if let (Role::Prev { .. }, Some(&target)) = (role, self.args(id).first())
                && let Some(of) = self.scoped.expression_of(self.tree, target)
            {
                lengths[target] = lengths[of];
            }
        }
        let is_a_hole = |id: usize| {
            let role = &self.scoped.roles[id];
            matches!(role, Role::Prev { start: None, .. })
        };
        let is_loose = |id: usize| {
            let is_a_list = self.types.name(self.typ(id)) == Some(Name::List);
            is_a_list && lengths[id].is_none() && !bounded.contains(&id) && !is_a_hole(id)
        };
        (0..self.scoped.roles.len()).map(is_loose).collect()
    }

    /// Whether only the way of its values shows whether the list here is a `Seq`.
    fn is_unclear(&self, id: usize) -> bool {
        !matches!(self.kinds[id].only(), Some(Kinds::LIST | Kinds::SEQ))
    }

    /// The lines in which such a loose list is reported at a node; none where nobody can say whether it is one.
    fn loose_lines(
        &self,
        loose: &[bool],
        following: Option<&Following<'t, 'a>>,
        id: usize,
    ) -> Option<BTreeSet<u32>> {
        match self.kinds[id].only() {
            _ if !loose[id] => Some(BTreeSet::new()),
            Some(Kinds::LIST) => Some(self.lines_on_the_gpu(&[id])),
            Some(Kinds::SEQ) => Some(BTreeSet::new()),
            _ => {
                let at = following?.unbounded(id, |k| self.places.is_there(k))?;
                Some(at.into_iter().map(|k| self.line(k)).collect())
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
                    self.leave_open(FLOW);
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

    /// The maps in a GPU body (GPU-41), but for one out of a field, which has its own finding (GPU-28).
    fn maps_there(&mut self, typed: &[usize]) -> Vec<usize> {
        let mut found = typed.to_vec();
        found.retain(|&id| self.types.name(self.typ(id)) == Some(Name::Map));
        found.retain(|&id| !self.is_out_of_a_field(id));
        found
    }

    /// A finding where a GPU body has a value of this type: as the value of an expression, or inside what it
    /// compares, orders or mixes, which reads every field; there it stands where that begins (FIND-07). So have
    /// these `others`.
    fn values_there(
        &mut self,
        code: &'static str,
        wanted: Type,
        typed: &[usize],
        others: Vec<usize>,
    ) {
        let is_one = |checker: &Self, id: usize| checker.types.now(checker.typ(id)) == wanted;
        let mut found: Vec<usize> = typed.to_vec();
        found.retain(|&id| is_one(self, id));
        found.extend(others);
        let (mut compared, mut unsure) = (Vec::new(), Vec::new());
        for met in self.interfaces_met.clone() {
            let Met { node, of, .. } = met;
            let stands_beside = || {
                let mut items = self.tree.children(node).iter();
                items.any(|&item| self.of[item].is_some() && is_one(self, item))
            };
            let is_wanted = self.types.now(of) == wanted;
            if is_wanted && !stands_beside()
                || !is_wanted && self.carries(of, |types, of| types.now(of) == wanted)
            {
                match met.is_unsure {
                    true => unsure.push(node),
                    false => compared.push(node),
                }
            }
        }
        // The lines are looked for in the order of the text.
        for nodes in [&mut found, &mut compared, &mut unsure] {
            nodes.sort_unstable();
        }
        if !self.lines_on_the_gpu(&unsure).is_empty() {
            self.unstated.get_or_insert(FAULT);
        }
        let mut lines = self.lines_of_values(&found);
        lines.extend(self.lines_on_the_gpu(&compared));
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
                    if !is_an_id(self, element) && self.holds(element, false, is_an_id) {
                        self.found_there("E-GPU-08", self.line(id));
                    }
                }
                Role::Operation {
                    of: Operation::Fold,
                    args,
                    options,
                } if options.is_empty()
                    && args.len() == 3
                    && self.kinds[args[1]].only() == Some(Kinds::GPU_POOL) =>
                {
                    self.found_there("E-GPU-09", self.line(id));
                }
                _ => {}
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
        let has_state = self.scoped.reaching(|_, role| {
            let is_one = matches!(
                role,
                Role::Prev { .. } | Role::EveryWhen { .. } | Role::Entered { .. }
            );
            is_one || role.cells() > 0
        });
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
                } if self.scoped.scales.contains_key(&id) => self.looked_at(target),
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

    /// What a `prev` or a `readback` looks back at.
    pub(super) fn looked_at(&self, target: Target) -> usize {
        match target {
            Target::Name(used) => self.scoped.uses[used].node,
            Target::Expression(node) | Target::Unsaid(node) => node,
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
            let read = self.looked_at(target);
            match self.over(read) {
                Some(Dimensions::Two) => self.found_there("W-HINWEIS-11", line),
                Some(Dimensions::Three) => self.found_there("E-GPU-18", line),
                Some(Dimensions::Zero) => {}
                None if self.is_a_pool_there(read) => self.found_there("W-HINWEIS-11", line),
                None => {}
            }
        }
    }

    /// Whether this is a pool on the GPU.
    pub(super) fn is_a_pool_there(&mut self, node: usize) -> bool {
        self.types.name(self.typ(node)) == Some(Name::Pool) && self.is_on_the_gpu(node)
    }

    /// GPU-68: a texture or a volume that the body of a `for-each` makes for each element, at every call that
    /// gives one.
    fn rasters_of_elements(&mut self) {
        let mut inside = vec![false; self.scoped.roles.len()];
        for role in &self.scoped.roles {
            if let Role::ForEach { pairs, body, .. } = role {
                let is_there =
                    |&(_, k): &(usize, usize)| self.kinds[k].only() == Some(Kinds::GPU_POOL);
                for &k in body.iter().filter(|_| !pairs.iter().any(is_there)) {
                    if !inside[k] {
                        inside[k..self.scoped.ends[k]].fill(true);
                    }
                }
            }
        }
        let is_one = |&id: &usize| {
            inside[id] && self.tree.head(id).is_some() && self.over_sides(id).is_some()
        };
        let calls = (0..inside.len()).filter(is_one);
        let lines: BTreeSet<u32> = calls.map(|id| self.line(id)).collect();
        self.found_in("W-KOSTEN-01", lines);
    }
}
