//! What is found by the types where the GPU computes (`66-gpu`), in each body there and in those its calls
//! reach, and at the pools and the rasters outside of them. What the text alone shows, the walk over the names
//! has found (`scope/gpu.rs`).

use std::cell::OnceCell;
use std::collections::BTreeSet;

use super::Checker;
use super::following::{FLOW, Following, makes_a_seq};
use super::raster::SIGNATURES;
use super::types::{ID, Name, STRING, Type, UNIT};
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item};
use crate::reading::Filter;
use crate::scope::{Given, Kinds, Parts, Role, Target, makes_a_collection};

/// The box of the model at the texels it does not know.
const TEXELS: &str = "texel-types";

/// What the text shows behind a `:resize`.
#[derive(Clone, Copy, Default)]
struct Resized {
    /// In one branch nobody sees it.
    is_unseen: bool,
    /// In one branch it is something else than `:nearest` and `:reset`.
    is_another: bool,
}

impl<'t, 'a> Checker<'t, 'a> {
    /// What does not stand in a GPU body: a field of no fixed size (GPU-28), a list whose length is not fixed
    /// (GPU-41), state per element of a `Seq` (GPU-63), a `String` (GPU-41) and an `Id` (ID-08).
    pub(super) fn in_gpu_bodies(&mut self, following: &OnceCell<Following<'t, 'a>>) {
        let scoped = self.scoped;
        if scoped.gpu_bodies.is_empty() {
            return;
        }
        let mut inside = vec![false; scoped.roles.len()];
        for body in &scoped.gpu_bodies {
            inside[body.node..scoped.ends[body.node]].fill(true);
        }
        // Where a name is bound stands no expression.
        for binding in &scoped.bindings {
            inside[binding.name] = false;
        }
        let typed = (0..inside.len()).filter(|&id| inside[id] && self.of[id].is_some());
        let typed: Vec<usize> = typed.collect();
        self.fields_there(&typed);
        self.lists_there(&typed, following);
        self.state_there(following);
        let is_a_string = |&&id: &&usize| self.types.now(self.typ(id)) == STRING;
        let strings: Vec<usize> = typed.iter().filter(is_a_string).copied().collect();
        self.found_at("E-GPU-04", &strings);
        self.ids_there(&typed);
    }

    /// The finding in each line in which one of these nodes is reported: where a chain ends, its value stands in the
    /// line in which it begins, too.
    fn found_at(&mut self, code: &'static str, nodes: &[usize]) {
        let mut lines = self.scoped.lines_on_the_gpu(self.tree, nodes);
        let ends = nodes.iter().filter(|&&id| self.tree.is_a_chain(id));
        for &id in ends.filter(|&&id| !self.scoped.is_on_top(id)) {
            lines.extend(self.tree.nodes()[id].chain());
        }
        self.found_in(code, lines);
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
            if !self.is_a_path(id) {
                continue;
            }
            let of = self.typ(id);
            let is_a_list = self.types.name(of) == Some(Name::List);
            let is_one = |checker: &Checker<'_, '_>, of: Type| {
                let name = checker.types.name(of);
                matches!(name, Some(Name::List | Name::Pool | Name::Events))
            };
            if self.holds(of, true, is_one) && !(is_a_list && bounded.contains(&id)) {
                found.push(id);
            }
        }
        self.found_at("E-GPU-03", &found);
    }

    /// E-GPU-04 where a list whose length is not fixed comes into a GPU body or arises there, once: not at what gives
    /// it on, nor at what is made there, and neither under a `bounded` nor at a field, which have their own findings
    /// (GPU-41, COLL-66 to COLL-70).
    fn lists_there(&mut self, typed: &[usize], following: &OnceCell<Following<'t, 'a>>) {
        let (tree, scoped) = (self.tree, self.scoped);
        let (bounded, lengths) = (self.bounded(), self.lengths());
        // What is a list whose length nothing fixes, wherever it stands.
        let is_loose = |id: usize| {
            let is_a_list = self.types.name(self.typ(id)) == Some(Name::List);
            is_a_list && lengths[id].is_none() && !bounded.contains(&id)
        };
        let loose: Vec<bool> = (0..scoped.roles.len()).map(is_loose).collect();
        let is_made = |id: usize| {
            let is_square = matches!(
                tree.nodes()[id].item,
                Item::Seq {
                    bracket: Bracket::Square,
                    ..
                }
            );
            is_square || makes_a_collection(&scoped.roles[id])
        };
        let is_first = |&id: &usize| loose[id] && !self.is_a_path(id) && !is_made(id);
        let first: Vec<usize> = typed.iter().copied().filter(is_first).collect();
        let gives_on: Vec<Vec<usize>> = first.iter().map(|&id| self.gives_on(id)).collect();
        let is_unclear = |id: usize| {
            loose[id] && !matches!(self.kinds[id].only(), Some(Kinds::LIST | Kinds::SEQ))
        };
        let mut asked = first.iter().chain(gives_on.iter().flatten());
        let is_asked = asked.any(|&id| is_unclear(id));
        let of = is_asked.then(|| self.followed(following)).flatten();
        if is_asked && of.is_none() {
            return;
        }
        // The lines in which such a list is reported at a node; none where nobody can say whether it is one.
        let lines = |id: usize| -> Option<BTreeSet<u32>> {
            match self.kinds[id].only() {
                _ if !loose[id] => Some(BTreeSet::new()),
                Some(Kinds::LIST) => Some(scoped.lines_on_the_gpu(tree, &[id])),
                Some(Kinds::SEQ) => Some(BTreeSet::new()),
                _ => {
                    let of = of.expect("it is followed");
                    let at = of.unbounded(id, |k| !scoped.is_on_top(k))?;
                    Some(at.into_iter().map(|k| self.line(k)).collect())
                }
            }
        };
        let (mut found, mut is_open) = (BTreeSet::new(), false);
        for (&id, before) in first.iter().zip(&gives_on) {
            let Some(here) = lines(id) else {
                is_open = true;
                continue;
            };
            if here.is_empty() {
                continue;
            }
            // Whether one of those comes from before it, as far as somebody can say so.
            let comes = |&&k: &&usize| is_made(k) || lines(k).is_none_or(|of| !of.is_empty());
            match before.iter().find(comes) {
                Some(&k) => is_open |= !is_made(k) && lines(k).is_none(),
                None => found.extend(here),
            }
        }
        if is_open {
            self.leave_open(FLOW);
        }
        self.found_in("E-GPU-04", found);
    }

    /// The expressions whose value or whose elements this one gives on, as far as it stands in the same GPU body.
    fn gives_on(&self, id: usize) -> Vec<usize> {
        let scoped = self.scoped;
        if let Some(of) = scoped.expression_of(self.tree, id) {
            let holds = |node: usize, k: usize| (node..scoped.ends[node]).contains(&k);
            let mut bodies = scoped.gpu_bodies.iter();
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
        if !makes_a_seq(scoped) {
            return;
        }
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::ForEach { pairs, .. } = role else {
                continue;
            };
            let mut bodies = scoped.gpu_bodies.iter();
            let is_reached = bodies.any(|of| (of.node..scoped.ends[of.node]).contains(&id));
            if !is_reached || !scoped.state_of_elements[id] {
                continue;
            }
            let is_there = |k: usize| !scoped.is_on_top(k);
            let mut lines = BTreeSet::new();
            for &(_, collection) in pairs {
                if !matches!(self.kinds[collection].only(), None | Some(Kinds::SEQ)) {
                    continue;
                }
                let Some(of) = self.followed(following) else {
                    return;
                };
                let (Some(passed), Some(entries)) =
                    (of.passed(collection), of.entries(collection, is_there))
                else {
                    self.leave_open(FLOW);
                    continue;
                };
                if is_there(id) {
                    let at = passed.into_iter().map(|call| self.line(call.unwrap_or(id)));
                    lines.extend(at);
                }
                lines.extend(entries.into_iter().map(|call| self.line(call)));
            }
            self.found_in("E-GPU-15", lines);
        }
    }

    /// E-GPU-17 at an `Id`, and at a value with one in it that `=` compares (ID-08).
    fn ids_there(&mut self, typed: &[usize]) {
        let roles = self.scoped.roles.iter().enumerate();
        let compares = |&(id, role): &(usize, &Role)| {
            let is_a_call = matches!(role, Role::Operator(_) | Role::Miscalled { .. });
            is_a_call && self.tree.head(id) == Some("=")
        };
        let compared = roles.filter(compares).flat_map(|(id, _)| self.args(id));
        let compared: BTreeSet<usize> = compared.copied().collect();
        let mut found = Vec::new();
        for &id in typed {
            let of = self.typ(id);
            if self.types.now(of) == ID || compared.contains(&id) && self.holds_an_id(of) {
                found.push(id);
            }
        }
        self.found_at("E-GPU-17", &found);
    }

    fn holds_an_id(&mut self, of: Type) -> bool {
        let mut of = of;
        while let Some(Name::List | Name::Pool | Name::Events) = self.types.name(of) {
            of = self.types.args(of)[0];
        }
        self.holds(of, true, |checker, of| checker.types.now(of) == ID)
    }

    /// The elements of a pool on the GPU are texels: E-GPU-08 at one with an `Id` in a field (GPU-33). No
    /// `fold` goes over such a pool, E-GPU-09 (GPU-34).
    pub(super) fn pools_on_the_gpu(&mut self) {
        let scoped = self.scoped;
        for (id, role) in scoped.roles.iter().enumerate() {
            match role {
                Role::Pool { .. }
                | Role::Miscalled {
                    gives: Given::Pool { .. },
                    ..
                } if self.kinds[id].only() == Some(Kinds::GPU_POOL) => {
                    let of = self.typ(id);
                    if self.types.name(of) != Some(Name::Pool) {
                        continue;
                    }
                    let element = self.types.args(of)[0];
                    let is_an_id = self.types.now(element) == ID;
                    if is_an_id
                        || self.holds(element, false, |checker, of| checker.types.now(of) == UNIT)
                    {
                        self.leave_open(TEXELS);
                    }
                    if !is_an_id
                        && self.holds(element, false, |checker, of| checker.types.now(of) == ID)
                    {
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

    /// The start value of a `readback` of a pool is a list of its elements; where the checker does not see that, or not
    /// that the pool lies on the GPU, the model stops (GPU-71).
    pub(super) fn pools_read_back(&mut self) {
        let scoped = self.scoped;
        for role in &scoped.roles {
            let Role::Prev {
                target,
                start: Some(start),
                delay: Some(_),
            } = *role
            else {
                continue;
            };
            let read = match target {
                Target::Name(used) => scoped.uses[used].node,
                Target::Expression(node) | Target::Unsaid(node) => node,
            };
            let of = self.typ(read);
            if self.types.name(of) != Some(Name::Pool) {
                continue;
            }
            let element = self.types.args(of)[0];
            let list = self.types.list(element);
            if !scoped.shows_a_gpu_pool(read) || !self.types.fits(self.typ(start), list) {
                self.leave_open(SIGNATURES);
            }
        }
    }

    /// E-GROESSE-03 where the text does not show that `:nearest` or `:reset` stands behind a `:resize` (RASTER-73,
    /// RASTER-78), or where no raster lies in the cell (RASTER-73).
    pub(super) fn resizes(&mut self) {
        let mut resizes: Vec<(usize, usize)> = self
            .scoped
            .resizes
            .iter()
            .map(|(&prev, &how)| (prev, how))
            .collect();
        resizes.sort_unstable();
        for (prev, how) in resizes {
            let shown = self.shown_behind(how);
            if shown.is_another || shown.is_unseen {
                self.found_there("E-GROESSE-03", self.line(how));
            }
            let Role::Prev {
                start: Some(start), ..
            } = self.scoped.roles[prev]
            else {
                continue;
            };
            let cell = self.typ(start);
            let is_no_raster = match self.types.name(cell) {
                Some(Name::Int | Name::Float | Name::Bool | Name::String) => true,
                Some(Name::Keyword | Name::Vector(_)) => true,
                _ => self.is_an_enum(cell),
            };
            if is_no_raster && !shown.is_another {
                self.found_there("E-GROESSE-03", self.line(prev));
            }
        }
    }

    /// What the text shows as the value here: the literal, through a name that a `let` binds, in each branch and as
    /// the value of a `let`.
    fn shown_behind(&self, how: usize) -> Resized {
        let (mut todo, mut seen) = (vec![how], BTreeSet::new());
        let mut shown = Resized::default();
        while let Some(id) = todo.pop() {
            if !seen.insert(id) {
                continue;
            }
            if let Some(text) = self.tree.leaf(id) {
                match leaf::kind(text) {
                    Kind::Name => match self.scoped.expression_of(self.tree, id) {
                        Some(of) => todo.push(of),
                        None => shown.is_unseen = true,
                    },
                    Kind::FieldPath => shown.is_unseen = true,
                    _ => shown.is_another |= !matches!(text, ":nearest" | ":reset"),
                }
                continue;
            }
            match &self.scoped.roles[id] {
                Role::If {
                    then, otherwise, ..
                } => todo.extend([*then, *otherwise]),
                Role::Match { branches, .. } => {
                    todo.extend(branches.iter().filter_map(|&branch| {
                        match self.scoped.roles[branch] {
                            Role::Branch { expression, .. } => Some(expression),
                            _ => None,
                        }
                    }));
                }
                Role::Body { body, .. } if self.tree.head(id) == Some("let") => {
                    todo.extend(body.last())
                }
                Role::List(_) | Role::Empty(_) if self.tree.head(id).is_none() => {
                    shown.is_another = true
                }
                _ => shown.is_unseen = true,
            }
        }
        shown
    }

    /// W-HINWEIS-17 at a `sample` that filters a raster of records field by field although the program has an instance
    /// of `Lerp` for them (RASTER-75).
    pub(super) fn readings_past_a_lerp(&mut self) {
        let (tree, scoped) = (self.tree, self.scoped);
        let mut own = BTreeSet::new();
        for &top in tree.tops() {
            if let [head, interface, of, ..] = *tree.children(top)
                && tree.leaf(head) == Some("instance")
                && tree.leaf(interface) == Some("Lerp")
            {
                own.extend(tree.leaf(of));
            }
        }
        if own.is_empty() {
            return;
        }
        for (id, role) in scoped.roles.iter().enumerate() {
            let Role::Texel { raster, how, .. } = role else {
                continue;
            };
            let Role::Generate { delegate, .. } = scoped.roles[scoped.behind_names(*raster)] else {
                continue;
            };
            let Role::Fn { body, .. } = &scoped.roles[scoped.behind_names(delegate)] else {
                continue;
            };
            let texel = self.typ(*body.last().expect("a body has an expression"));
            if let Some(Name::Defined(of)) = self.types.name(texel)
                && how.filter == Filter::Linear
                && matches!(scoped.types[of].parts, Parts::Record(_))
                && own.contains(scoped.types[of].names.name.as_str())
            {
                self.found_there("W-HINWEIS-17", self.line(id));
            }
        }
    }
}
