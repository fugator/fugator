//! What a hole is, and what is like one (TYPE-06, TYPE-07, TYPE-33 to TYPE-36): one type that nothing has fixed.
//!
//! The other places fix the type of a hole as they do any, and where that is wrong with every type there is, it is
//! wrong whatever stands there. What is still open at the end of a round, an expression in the hole may fix, and with
//! it the types beside it: those of each call that waits for one of them ([`Checker::beside`]).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::types::{
    ANY, AUDIO, BOOL, DATE, DURATION, FLOAT, ID, INT, KEYWORD, LAYOUT, Left, Name, SHOW_TIME,
    STRING, TIME_OF_DAY, Type, UNIT, WALL_TIME,
};
use super::waiting::{FoundIn, Later};
use super::{Cell, Checker, FieldRead, OwnField};
use crate::leaf::{self, Kind};
use crate::library::Vector;
use crate::part::FAULT;
use crate::scope::{Dimensions, Geometry, name_before};

/// What the definition of a type that the program does not name yet can heal: a field `pos` or `t` that is missing.
const BROUGHT: [&str; 2] = ["E-ZEICHNEN-01", "E-ANIMATION-01"];

/// Who tries this shape for a hole. All the parameters of a function have one type where the model tries one, though each
/// has its own (TYPE-35): a fault of the model ([`FAULT`]), so the engine stops where it makes a difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tries {
    Both,
    Rule,
    Model,
}

impl Checker<'_, '_> {
    /// The type of a hole, or of what is like one: what is wrong with every type is a finding (TYPE-35), and what is
    /// still open at the end of a round, an expression there may fix.
    pub(super) fn hole(&mut self, id: usize) -> Type {
        let of = self.types.var(self.line(id));
        self.holes.push(of);
        of
    }

    /// The type of an expression that a word in a hole leaves only these.
    pub(super) fn one_of(&mut self, node: usize, choices: Vec<Type>) -> Type {
        let out = self.hole(node);
        self.choices.insert(node, choices);
        self.at_end.push(Later::OneWay { node, out });
        out
    }

    /// Once the uses of all names have met: where not each of these types fits, it is the first one that does, and where
    /// none fits, that is wrong with the first.
    pub(super) fn one_way(&mut self, node: usize, out: Type) {
        let choices = self.choices[&node].clone();
        let fits = |&of: &Type| self.types.fits(of, out);
        let fitting: Vec<Type> = choices.iter().copied().filter(fits).collect();
        if fitting.len() < choices.len() {
            let of = *fitting.first().unwrap_or(&choices[0]);
            self.becomes(of, out, node);
        }
    }

    /// A hole, or a call of one, which may take any arguments (HOLE-03); or a name that means a definition which is like
    /// a hole, or a call of it (FIND-12).
    pub(super) fn at_a_hole(&mut self, id: usize, args: &[usize]) -> Type {
        if self.scoped.is_of_a_definition(id) {
            return match self.children(id) {
                [] => self.like_a_hole(id),
                _ => self.call_of_a_hole(id, args),
            };
        }
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        self.holes.extend(given);
        let of = self.hole(id);
        let word = self.tree.leaf(id).or_else(|| self.tree.head(id));
        // A name that nobody knows is no hole of the program: no place says what it is.
        if let Some(listed) = &mut self.listed
            && word.is_none_or(|word| leaf::kind(word) == Kind::Blank)
        {
            listed.holes.insert(id, of);
            self.raised.push(of);
        }
        self.its_place_says_it(id, of);
        of
    }

    /// A name whose definition is like a hole: of one that is not written as it must be, any type may be right
    /// (FIND-12), of two definitions with one name their own finding says all of it (TYPE-33, TYPE-36).
    pub(super) fn like_a_hole(&mut self, id: usize) -> Type {
        match self.scoped.has_two_definitions(id) {
            true => ANY,
            false => self.hole(id),
        }
    }

    pub(super) fn call_of_a_hole(&mut self, id: usize, args: &[usize]) -> Type {
        let given: Vec<Type> = args.iter().map(|&arg| self.typ(arg)).collect();
        let of = self.like_a_hole(id);
        self.called(id, of, &given)
    }

    /// What stands in a form that is not written as it must be, each for itself (FIND-09, FIND-13), and the form is
    /// like a hole (FIND-12).
    pub(super) fn apart(&mut self, id: usize, parts: &[usize]) -> Type {
        self.unplaced.extend(parts);
        let of = self.hole(id);
        self.its_place_says_it(id, of);
        of
    }

    /// What a leaf that is no number and begins with no name should be, its place says in the list, as it does of a hole
    /// (HOLE-02).
    fn its_place_says_it(&mut self, id: usize, of: Type) {
        let is_one = |leaf| match leaf::kind(leaf) {
            Kind::NoNumber => true,
            Kind::FieldPath => name_before(leaf).is_none(),
            _ => false,
        };
        if self.listed.is_some() && self.tree.leaf(id).is_some_and(is_one) {
            self.raised.push(of);
        }
    }

    /// Whether one of these types is any: then the call is not checked further, and what that one turns out to be may
    /// fix the others.
    pub(super) fn unknown(&mut self, args: &[(Type, usize)]) -> bool {
        let has_one = self.has_any_type(args);
        if has_one {
            self.holes.extend(args.iter().map(|&(of, _)| of));
        }
        has_one
    }

    /// Whether one of these types is any (TYPE-07).
    pub(super) fn has_any_type(&self, args: &[(Type, usize)]) -> bool {
        args.iter().any(|&(of, _)| self.types.is_any(of))
    }

    /// The same, or one is that of a hole, of which only another place says what it is.
    pub(super) fn has_a_hole(&mut self, args: &[(Type, usize)]) -> bool {
        if self.has_any_type(args) {
            return true;
        }
        let open: Vec<u32> = (args.iter().filter_map(|&(of, _)| self.types.root(of))).collect();
        if open.is_empty() {
            return false;
        }
        self.types.visited += self.holes.len();
        self.holes.iter().any(|&hole| {
            let texel = self.types.open_texel(hole);
            let both = [Some(hole), texel].into_iter().flatten();
            both.filter_map(|of| self.types.root(of))
                .any(|v| open.contains(&v))
        })
    }

    /// For each call that waited for a type, those types of which one may fix others, and the others, as far as they are
    /// open: its arguments with its own; but where all follows from the first argument, no other fixes anything (TYPE-35).
    fn open_in_calls(&mut self) -> Vec<[Vec<Type>; 2]> {
        let computed = self.computed.iter().map(|(call, out, _)| {
            let args = call.args.iter().map(|&(of, _)| of);
            let types: Vec<Type> = args.chain([*out]).collect();
            [types.clone(), types]
        });
        let followers = self.followers.iter();
        let followers = followers.map(|(first, others)| [vec![*first], others.clone()]);
        let mut calls: Vec<[Vec<Type>; 2]> = computed.chain(followers).collect();
        for of in calls.iter_mut().flatten() {
            of.retain(|&of| self.types.has_open(of));
        }
        calls.retain(|call| !call.iter().any(Vec::is_empty));
        calls
    }

    /// These types, and with them what follows from one of them in a call that still waits: what fixes the one may fix the
    /// others. And those of the fields of one of them, but a field does not say what it is a field of; and that of a cell
    /// which begins with one of them (PREV-07).
    pub(super) fn beside(&mut self, types: Vec<Type>) -> Vec<Type> {
        let mut there = self.open_in(&types);
        if there.is_empty() {
            return types;
        }
        let mut found = types;
        let mut calls: Vec<Vec<(Type, Vec<u32>)>> = Vec::new();
        let mut by: HashMap<u32, Vec<usize>> = HashMap::new();
        for [first, others] in self.open_in_calls() {
            for v in self.open_in(&first) {
                by.entry(v).or_default().push(calls.len());
            }
            let others = others.into_iter().map(|of| (of, self.types.open(of)));
            calls.push(others.collect());
        }
        for FieldRead { of, out, .. } in self.fields.clone() {
            let open = self.types.open(out);
            if !open.is_empty() {
                for v in self.types.open(of) {
                    let names = self.types.copied_from(v);
                    let names = names.into_iter().filter_map(|of| self.types.root(of));
                    for v in names.chain([v]) {
                        by.entry(v).or_default().push(calls.len());
                    }
                }
                calls.push(vec![(out, open)]);
            }
        }
        for k in 0..self.cells.len() {
            let Cell { own, cell, .. } = self.cells[k];
            let open = self.types.open(cell);
            if !open.is_empty() {
                for v in self.types.open(own) {
                    by.entry(v).or_default().push(calls.len());
                }
                calls.push(vec![(cell, open)]);
            }
        }
        let mut todo: Vec<u32> = there.iter().copied().collect();
        while let Some(v) = todo.pop() {
            for k in by.remove(&v).unwrap_or_default() {
                for (of, open) in &calls[k] {
                    let before = there.len();
                    todo.extend(open.iter().filter(|&&v| there.insert(v)));
                    if there.len() > before {
                        found.push(*of);
                    }
                }
            }
        }
        found
    }

    /// Whether what stands in a hole may still fix this type (TYPE-35).
    pub(super) fn hangs_on_a_hole(&mut self, of: Type) -> bool {
        let there = self.beside(self.holes.clone());
        let there = self.open_in(&there);
        self.types.open(of).iter().any(|v| there.contains(v))
    }

    /// What is open in these types.
    pub(super) fn open_in(&mut self, types: &[Type]) -> HashSet<u32> {
        types.iter().flat_map(|&of| self.types.open(of)).collect()
    }

    /// The open types that an expression in a hole may still fix (TYPE-35): that of the hole and those beside it, and
    /// where one of them stands in the expression at this place, also what comes there of a type that is not known yet,
    /// and what is beside that.
    pub(super) fn left_to_holes(&mut self, place: usize) -> HashSet<u32> {
        if self.holes.is_empty() {
            return HashSet::new();
        }
        let free = self.beside(self.holes.clone());
        let is_free = self.open_in(&free);
        if is_free.is_empty() {
            return is_free;
        }
        let within = place..self.scoped.ends[place];
        let there: Vec<Type> = self.of[within].iter().copied().flatten().collect();
        let there = self.open_in(&there);
        if is_free.is_disjoint(&there) {
            return is_free;
        }
        let left = self.types.left_open();
        let comes = there
            .iter()
            .filter(|v| matches!(left.get(v), Some((Left::Waits, _))));
        let all = is_free.iter().chain(comes).map(|&v| Type::Var(v)).collect();
        let all = self.beside(all);
        self.open_in(&all)
    }

    /// What the checker does not know there may fix these types (FIND-04, FIND-13), with them what comes of them, and
    /// then what else is open in a call that waits for one of those.
    pub(super) fn give_up_with_calls(&mut self, types: Vec<Type>) {
        let mut calls = self.open_in_calls();
        for of in calls.iter_mut().flatten() {
            let open = self.open_in(of);
            *of = open.into_iter().map(Type::Var).collect();
        }
        let mut types = types;
        while !types.is_empty() && !self.types.is_large() {
            self.give_up(&types);
            self.run_waiting();
            self.types.visited += calls.len();
            let (found, others): (Vec<_>, Vec<_>) =
                (calls.into_iter()).partition(|[by, _]| by.iter().any(|&of| self.types.is_any(of)));
            calls = others;
            types = found.into_iter().flat_map(|[_, others]| others).collect();
        }
    }

    /// The expressions of which nobody knows the type yet, but for those that these types leave open where nothing fixes
    /// them; each with the open type that it has.
    pub(super) fn open_without(&mut self, types: Vec<Type>) -> Vec<(usize, u32)> {
        if self.holes.is_empty() {
            return Vec::new();
        }
        let typed = self.of.iter().enumerate();
        let open = typed.filter_map(|(node, &of)| Some((node, self.types.root(of?)?)));
        let mut open: Vec<(usize, u32)> = open.collect();
        if !(types.is_empty() || open.is_empty()) {
            let trial = self.try_out();
            self.run_waiting();
            self.give_up_with_calls(types);
            open.retain(|&(_, was)| !self.types.is_any(Type::Var(was)));
            self.go_back(trial);
        }
        open
    }

    /// Where nothing is expected, a number may be an `Int` or a `Float`: what is wrong with both is wrong
    /// whatever it is (FIND-04).
    pub(super) fn either_number(&mut self, types: &[Type]) {
        let mut numbers = Vec::new();
        for &of in types {
            let open = self.types.open(of).into_iter();
            numbers.extend(open.filter(|&v| self.types.is_number(Type::Var(v))));
        }
        if numbers.is_empty() {
            return;
        }
        // What is known by now holds for both, and is asked for once.
        self.run_waiting();
        let [ints, floats] = [INT, FLOAT].map(|number| {
            let trial = self.try_out();
            for &v in &numbers {
                self.types.unify(Type::Var(v), number);
            }
            self.run_waiting();
            self.go_back(trial)
        });
        for (at, form) in ints {
            if floats.contains_key(&at) {
                self.find_in(at, form);
            }
        }
    }

    /// A number that what stands beside a hole leaves open, and that is too large for an `Int`, is a `Float`: only that makes
    /// the program right (TYPE-39).
    pub(super) fn floats_there(&mut self, types: Vec<Type>) {
        let mut large = self.literals.clone();
        large.retain(|&(id, of)| self.types.is_open(of) && self.is_too_large(id));
        if large.is_empty() {
            return;
        }
        let trial = self.try_out();
        self.give_up_with_calls(types);
        large.retain(|&(_, of)| self.types.is_any(of));
        self.go_back(trial);
        for (_, of) in large {
            self.types.unify(of, FLOAT);
        }
    }

    /// Whether this literal is too large for an `Int`.
    pub(super) fn is_too_large(&self, literal: usize) -> bool {
        let text = self.tree.leaf(literal).expect("a literal is a leaf");
        text.parse::<i32>().is_err()
    }

    /// The numbers that are open now, each with the variable that it stands for.
    pub(super) fn open_literals(&self) -> Vec<(usize, Type, u32)> {
        let open = |&(id, of): &(usize, Type)| Some((id, of, self.types.root(of)?));
        self.literals.iter().filter_map(open).collect()
    }

    /// Whether one of these, which were open before, is a `Float` by now because a check that waited says so, and not because
    /// it was the same as one that is too large for an `Int` (TYPE-39). The model asks no such check after it has looked at
    /// what a `prev` beside a hole writes into its cell, and leaves an `Int` of the number (#1097).
    pub(super) fn a_check_made_a_float(&self, open: &[(usize, Type, u32)]) -> bool {
        let large = open.iter().filter(|&&(id, ..)| self.is_too_large(id));
        let large: HashSet<u32> = large.map(|&(.., root)| root).collect();
        let mut others = open.iter().filter(|&(.., root)| !large.contains(root));
        others.any(|&(_, of, _)| self.types.now(of) == FLOAT)
    }

    /// Of a value out of a GPU body a hole can leave open on which side it lies, though the type of its texel is known. What
    /// is wrong on both sides is wrong whatever stands in the hole (FIND-18), also where each side finds it at another
    /// place: the findings of the one with fewer. And a type that is the same on both, such as that of a number beside the
    /// value or of a field of it, does not hang on it. What only a `fn` that nobody uses takes lies on none.
    pub(super) fn on_both_sides(&mut self, types: &[Type]) {
        let either = types.iter().flat_map(|&of| self.types.open_rasters(of));
        let mut either: Vec<u32> = either.collect();
        either.retain(|&v| self.types.is_near(v));
        if either.is_empty() {
            return;
        }
        let used: HashSet<u32> = self.said_in_use().into_iter().collect();
        let mut idle = self.never_said();
        idle.retain(|v| !used.contains(v));
        let seen: Vec<Type> = self.of.iter().copied().flatten().collect();
        let mut every = Vec::new();
        for v in seen.into_iter().flat_map(|of| self.types.open(of)) {
            if !every.contains(&v) {
                every.push(v);
            }
        }
        let [(one, on_the_cpu), (raster, on_the_gpu)] = [false, true].map(|is_a_raster| {
            let trial = self.try_out();
            for &v in &idle {
                self.types.bind(v, ANY);
            }
            for &v in &either {
                if self.types.root(Type::Var(v)) == Some(v) {
                    let texel = self.types.open_texel(Type::Var(v)).unwrap_or(ANY);
                    let side = match is_a_raster {
                        true => self.types.raster(Dimensions::Zero, texel),
                        false => texel,
                    };
                    self.types.unify(Type::Var(v), side);
                }
            }
            self.run_waiting();
            let known = every.iter().map(|&v| self.types.closed(Type::Var(v)));
            let known: Vec<Type> = known.collect();
            (self.go_back(trial), known)
        });
        let fewer = if raster.len() < one.len() {
            raster
        } else {
            one
        };
        for (at, form) in fewer {
            self.find_in(at, form);
        }
        for ((v, here), there) in every.into_iter().zip(on_the_cpu).zip(on_the_gpu) {
            if !self.types.has_hole(here) && self.types.are_same(here, there) {
                self.types.unify(Type::Var(v), here);
            }
        }
    }

    /// What is wrong with a hole of every shape is wrong whatever stands there (TYPE-35): of the shapes that fit where
    /// the hole and what depends on it stand, the findings of the one with the fewest. What is found once nothing fixes
    /// these types any more comes by itself.
    pub(super) fn whatever_there(&mut self, given_up: &[Type]) {
        let is_open = |&&id: &&usize| {
            self.scoped.is_a_written_hole(self.tree, id) || self.choices.contains_key(&id)
        };
        let holes: Vec<usize> = self.seen.iter().filter(is_open).copied().collect();
        let mut open = Vec::new();
        for hole in holes {
            let of = self.types.open(self.typ(hole));
            open.extend(of.into_iter().map(|v| (v, hole)));
        }
        if !self.own_of_fields.is_empty() {
            let given_up = self.open_in(given_up);
            // What the fields of a parameter are no call says of a `fn` that nobody uses, with a hole or without one (FN-08).
            let is_alone = self.only_unused();
            let mut fields = self.own_of_fields.clone();
            fields.retain(|of| !is_alone[of.binding]);
            for OwnField { own, node, .. } in fields {
                let of = self.types.open(own);
                if of.iter().any(|v| given_up.contains(v)) {
                    open.extend(of.into_iter().map(|v| (v, node)));
                }
            }
        }
        if open.is_empty() {
            return;
        }
        self.run_waiting();
        let trial = self.try_out();
        self.give_up(given_up);
        self.run_waiting();
        let later = self.go_back(trial);
        let counts = self.counts_of_parameters();
        // Those that the model leaves out, though the rule says them: beside a call with a hole at its head.
        let mut left_out = Vec::new();
        for (v, hole) in open {
            let mut found: Vec<(FoundIn, Tries)> = Vec::new();
            let shapes = match self.choices.get(&hole) {
                Some(choices) => choices.iter().map(|&of| (of, Tries::Both)).collect(),
                None => self.shapes(v, hole, &counts),
            };
            for (shape, tries) in shapes {
                if self.types.is_large() {
                    return;
                }
                let is_new = self.types.name(shape) == Some(Name::New);
                let trial = self.try_out();
                let fits = self.types.unify(Type::Var(v), shape);
                if fits {
                    self.run_waiting();
                }
                let mut now = self.go_back(trial);
                if !fits {
                    continue;
                }
                now.retain(|at, _| !(later.contains_key(at) || is_new && BROUGHT.contains(&at.1)));
                let is_right = now.is_empty() && tries == Tries::Both;
                found.push((now, tries));
                if is_right {
                    break;
                }
            }
            if found
                .iter()
                .any(|(of, tries)| of.is_empty() && *tries == Tries::Both)
            {
                continue;
            }
            let around = self.forms_around(v);
            let is_there = |of: &FoundIn| {
                let mut found = of.iter();
                found.any(|(&(_, code), form)| {
                    code.starts_with("E-TYP") && form.is_some_and(|form| around.contains(&form))
                })
            };
            let fewest = |without: Tries| {
                let tried = found.iter().filter(|(_, tries)| *tries != without);
                let found: Vec<&FoundIn> = tried.map(|(of, _)| of).collect();
                let others = found.iter().filter(|of| !is_there(of));
                let fewest = others.min_by_key(|of| of.len());
                fewest
                    .or_else(|| found.iter().min_by_key(|of| of.len()))
                    .copied()
            };
            let of_the_rule = fewest(Tries::Model);
            if of_the_rule != fewest(Tries::Rule) {
                self.unstated.get_or_insert(FAULT);
            }
            let found = of_the_rule.cloned().unwrap_or_default();
            if self.tree.leaf(hole).is_none() && !self.choices.contains_key(&hole) {
                left_out.extend(found.into_keys());
                continue;
            }
            for (at, form) in found {
                self.find_in(at, form);
            }
        }
        if !left_out.iter().all(|at| self.found.contains(at)) {
            self.unstated.get_or_insert(FAULT);
        }
    }

    /// The forms in which an expression directly stands whose type holds this one.
    fn forms_around(&mut self, v: u32) -> HashSet<usize> {
        let mut around = HashSet::new();
        for &id in &self.seen {
            if let (Some(of), Some(form)) = (self.of[id], self.tree.parent(id))
                && self.types.open(of).contains(&v)
            {
                around.insert(form);
            }
        }
        around
    }

    /// How many parameters the functions of the program take, each number once.
    fn counts_of_parameters(&self) -> Vec<usize> {
        let known = self.of.iter().flatten();
        let functions = known.filter(|&&of| self.types.is_function(of));
        let counts: BTreeSet<usize> = functions.map(|&of| self.types.args(of).len() - 1).collect();
        counts.into_iter().collect()
    }

    /// One type of each kind, what stands in it open, of a function one for each of these numbers of parameters; in a
    /// definition also those that its type variables stand for.
    pub(super) fn shapes(&mut self, v: u32, hole: usize, counts: &[usize]) -> Vec<(Type, Tries)> {
        let line = self.types.line(v);
        let mut heads = Vec::new();
        let rasters = [Dimensions::Zero, Dimensions::Two, Dimensions::Three].map(Name::Raster);
        let geometries = [Geometry::Curve, Geometry::Mesh].map(Name::Geometry);
        let of_one = [Name::List, Name::Events].into_iter().chain(rasters);
        let of_one = of_one.chain([Name::Option]).chain(geometries);
        for name in of_one.chain([Name::Unbuilt("Anim"), Name::Pool]) {
            let part = self.types.var(line);
            heads.push(self.types.made(name, &[part]));
        }
        for name in [Name::Pair, Name::Map, Name::Result] {
            let parts = [(); 2].map(|()| self.types.var(line));
            heads.push(self.types.made(name, &parts));
        }
        let mut functions = Vec::new();
        for &count in counts {
            let params: Vec<Type> = (0..count).map(|_| self.types.var(line)).collect();
            let result = self.types.var(line);
            let of = self.types.function(&params, result);
            if count < 2 {
                functions.push((of, Tries::Both));
                continue;
            }
            let of_one = vec![self.types.var(line); count];
            let of_one = self.types.function(&of_one, result);
            functions.extend([(of, Tries::Rule), (of_one, Tries::Model)]);
        }
        let mut atoms = vec![INT, FLOAT, BOOL, STRING, KEYWORD, UNIT, ID];
        let (enums, records): (Vec<usize>, Vec<usize>) =
            (0..self.scoped.types.len()).partition(|&of| self.scoped.types[of].is_an_enum());
        for of in records.into_iter().chain(enums) {
            atoms.push(self.types.atom(Name::Defined(of)));
        }
        if let Some(around) = self.scoped.defop_around(hole) {
            for variable in self.scoped.defops[around].variables.clone() {
                atoms.push(self.types.atom(Name::Rigid(variable)));
            }
        }
        for of in Vector::ALL {
            // It comes behind others of the library.
            if of != Vector::STEREO {
                atoms.push(self.types.atom(Name::Vector(of)));
            }
        }
        atoms.push(self.types.atom(Name::StrokeId));
        atoms.extend([SHOW_TIME, DURATION, WALL_TIME, DATE, TIME_OF_DAY]);
        atoms.push(self.types.atom(Name::Camera));
        for name in ["Quat", "Pose", "Hit"] {
            atoms.push(self.types.atom(Name::Unbuilt(name)));
        }
        atoms.push(self.types.atom(Name::Vector(Vector::STEREO)));
        atoms.extend([AUDIO, LAYOUT]);
        let to_write = [false, true].map(|is_a_picture| Name::ToWrite { is_a_picture });
        let places = [Name::Size, Name::Place].into_iter();
        let places = places.flat_map(|of| [Dimensions::Two, Dimensions::Three].map(of));
        let of_the_library = [Name::OscMessage].into_iter().chain(to_write);
        let of_the_library = of_the_library
            .chain([Name::Unbuilt("Layout")])
            .chain(places);
        for name in of_the_library.chain([Name::New]) {
            atoms.push(self.types.atom(name));
        }
        let both = |of: Type| (of, Tries::Both);
        let shapes = heads.into_iter().map(both).chain(functions);
        shapes.chain(atoms.into_iter().map(both)).collect()
    }
}
