//! From a program to what the engine takes from the checker ([`check`]): the findings, whether the
//! program is determined, and the types that a tick needs.
//!
//! The type of a port of an island stands in its head. That of an output of `main` the checker does not know where a
//! reader reads it (box `signatures` of `20-expressions`), and neither that of what a trigger fires or a `merge` gives.
//! So a program that reads one is typed twice: once without these types, and that gives the findings; then with them
//! ([`Known`]). Where the second time says anything else, or means an own sign for one of these types, the engine stops,
//! as the model does.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use super::types::{BOOL, FLOAT, INT, Name, Type, Types};
use super::{Checked, Checker, Compared, Fault, SIGNATURES, Told, Typed, Unknown, sources};
use crate::Finding;
use crate::collection::Operation;
use crate::library::Vector;
use crate::module::Modules;
use crate::part::FAULT;
use crate::port::Owner;
use crate::read::Tree;
use crate::scope::{Declared, Defined, Dimensions, Role, Scoped, Stays, resolve_with, stays};

/// How many expressions the checker looks at to see where one compared value is made.
const FOLLOWED: usize = 1000;

/// The type of a value that a GPU body reads from outside of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FromOutside {
    /// One that a signature can name.
    Of(Declared),
    /// A list or a pool of vectors.
    Vectors(Vector),
}

/// The types that a first look at a program does not know.
#[derive(Default)]
pub(super) struct Known {
    /// What `main` sends to each output and what each trigger fires, where somebody reads it without its type.
    pub(super) outputs: Vec<Option<Declared>>,
    /// What a `merge` gives has the type of its first argument.
    pub(super) merged: bool,
}

impl Known {
    /// Whether a raster can come out of one of these outputs, also where the text of the program has none: what waits over
    /// a swap may be one.
    pub(super) fn brings_a_raster(&self, types: &[Defined]) -> bool {
        let mut outputs = self.outputs.iter().flatten();
        outputs.any(|of| of.can_hold_a_raster(types))
    }
}

/// A program without the numbers in its Controls, as the checker sees it first.
struct First {
    checked: Checked,
    counts: Counts,
    outputs: Vec<Option<Declared>>,
    /// The outputs of `main` whose type their readers say too.
    open: Option<Rc<HashSet<usize>>>,
}

fn first(tree: &Tree<'_>, scoped: &Scoped) -> First {
    let mut checker = Checker::typed(tree, scoped, None);
    checker.finish();
    let counts = checker.what_counts();
    let outputs = checker.types_of_outputs();
    let in_a_tick = checker.types_in_a_tick();
    let felt = checker.felt.clone();
    let open = checker.open_outputs.clone();
    let mut checked = checker.checked(&in_a_tick);
    for (fault, loops) in felt {
        let other = Checker::other_look(tree, scoped, fault, loops);
        beside_the_model(other, &counts, &mut checked);
    }
    First {
        checked,
        counts,
        outputs,
        open,
    }
}

/// The same type, with [`Declared::Untyped`] for each number in it that can be mixed: a hole left its type open.
fn without_open_numbers(of: &Declared) -> Declared {
    match of {
        Declared::Int => Declared::Untyped,
        Declared::Pair(parts) => {
            Declared::Pair(Arc::new([0, 1].map(|k| without_open_numbers(&parts[k]))))
        }
        Declared::Raster(dimensions, texel) => {
            Declared::Raster(*dimensions, Arc::new(without_open_numbers(texel)))
        }
        _ => of.clone(),
    }
}

/// Checks the definitions that a Control uses together with it, but not its numbers.
pub(super) fn alone(tree: &Tree<'_>, modules: &Modules, scoped: Scoped) -> (Scoped, Checked) {
    with_the_zone(tree, modules, scoped, |scoped| {
        let First {
            mut checked,
            outputs,
            open,
            ..
        } = first(tree, scoped);
        if has_a_merge(scoped) {
            // What it gives, too, a Control computes with (FIND-12).
            let unseen = BTreeSet::new();
            let mut second = with_what_is_sent(tree, scoped, &unseen, true, outputs, open);
            second.finish();
            let outputs = second.types_in_a_tick();
            checked.unknown = Unknown {
                stops: checked.unknown.stops,
                placeless: checked.unknown.placeless,
                ..second.checked(&outputs).unknown
            };
        }
        checked
    })
}

fn has_a_merge(scoped: &Scoped) -> bool {
    let mut roles = scoped.roles.iter();
    roles.any(|role| matches!(role, Role::Merge(_)))
}

/// Checks a program of which the engine lacks no part.
pub(crate) fn check(tree: &Tree<'_>, modules: &Modules, scoped: Scoped) -> (Scoped, Checked) {
    with_the_zone(tree, modules, scoped, |scoped| look(tree, modules, scoped))
}

/// Which nodes read the time zone of the computer, only their types say (TIME-23, TIME-43, TIME-44), and what may not
/// hold such a node the walk over the names finds: where there is one, that walks once more, and so does the check.
fn with_the_zone(
    tree: &Tree<'_>,
    modules: &Modules,
    scoped: Scoped,
    check: impl Fn(&Scoped) -> Checked,
) -> (Scoped, Checked) {
    let checked = check(&scoped);
    if checked.zone_reads.is_empty() {
        return (scoped, checked);
    }
    let mut again = resolve_with(tree, modules, scoped.size, &checked.zone_reads);
    again.versions = scoped.versions;
    let checked = check(&again);
    (again, checked)
}

fn look(tree: &Tree<'_>, modules: &Modules, scoped: &Scoped) -> Checked {
    let First {
        checked: mut first,
        counts,
        outputs,
        open,
    } = first(tree, scoped);
    sources::add_findings(tree, modules, scoped, &mut first);
    let merged = has_a_merge(scoped);
    let is_open = |k: &usize| open.as_ref().is_some_and(|open| open.contains(k));
    let is_untyped = |&k: &usize| {
        let of = &scoped.outside.outputs[k];
        of.owner == Owner::Main && !is_open(&k) || of.owner == Owner::Show && of.events
    };
    let reads = scoped.outside.reads.iter().filter_map(|read| read.output);
    let unseen: BTreeSet<usize> = reads.filter(is_untyped).collect();
    if !merged && unseen.is_empty() {
        return first;
    }
    let mut second = with_what_is_sent(tree, scoped, &unseen, merged, outputs, open);
    // An own sign is meant that no node of the tree names.
    let is_another = !second.meant().is_empty();
    second.finish();
    let others = second.what_counts();
    let outputs = second.types_in_a_tick();
    let second = second.checked(&outputs);
    if is_another || others.say_more_than(&counts) {
        first.open.get_or_insert(SIGNATURES);
        first.unknown.placeless.get_or_insert(SIGNATURES);
    }
    let findings = &mut first.findings;
    findings.retain(|of| !counts.has(of) || others.has(of));
    let is_wrong = first.findings.iter().any(Finding::is_error);
    if is_wrong || first.unstated.is_some() || first.open.is_some() {
        return first;
    }
    Checked {
        findings: first.findings,
        seen: Some(first.held),
        typed: Typed {
            sums_of_anything: first.typed.sums_of_anything,
            ..second.typed
        },
        ..second
    }
}

/// The program typed once more, now with the types of these outputs, that is of what `main` sends and a trigger fires, and
/// of what a `merge` gives; and those types. What `main` sends may be what it reads at another port: so the types are asked
/// until none changes. The outputs of `main` that were open before are so again.
fn with_what_is_sent<'t, 'a>(
    tree: &'t Tree<'a>,
    scoped: &'t Scoped,
    unseen: &BTreeSet<usize>,
    merged: bool,
    first: Vec<Option<Declared>>,
    open: Option<Rc<HashSet<usize>>>,
) -> Checker<'t, 'a> {
    let only = |mut outputs: Vec<Option<Declared>>| {
        for (k, of) in outputs.iter_mut().enumerate() {
            of.take_if(|_| !unseen.contains(&k));
        }
        outputs
    };
    let mut given = only(first);
    loop {
        let known = Known {
            outputs: given.clone(),
            merged,
        };
        let known = Some(Rc::new(known));
        let checker = Checker {
            open_outputs: open.clone(),
            ..Checker::new(tree, scoped, known, Types::new(), HashMap::new())
        };
        let checker = checker.rounds();
        let outputs = only(checker.types_of_outputs());
        if outputs == given {
            return checker;
        }
        given = outputs;
    }
}

/// Whether a message of this type may wait at this output of `main` over a swap to this program: it fits what `main` sends
/// there and its readers name, and with it the checker says of the program what it says without.
pub(crate) fn takes_from_main(
    tree: &Tree<'_>,
    scoped: &Scoped,
    output: usize,
    message: &Declared,
) -> bool {
    let look = |known: Option<Rc<Known>>| {
        let mut checker = Checker::typed(tree, scoped, known);
        checker.finish();
        let counts = checker.what_counts();
        (checker, counts)
    };
    let (mut first, before) = look(None);
    let mut outputs = vec![None; scoped.outside.outputs.len()];
    outputs[output] = Some(message.clone());
    let known = Known {
        outputs,
        merged: false,
    };
    let (_, with_it) = look(Some(Rc::new(known)));
    first.takes_what_is_sent(output, message) && !with_it.say_more_than(&before)
}

/// Stops where a fault of the model makes a difference: the one of these two looks has it, and the other is without it.
fn beside_the_model(checker: Checker<'_, '_>, with: &Counts, first: &mut Checked) {
    let mut checker = checker.rounds();
    checker.finish();
    let without = checker.what_counts();
    if checker.fault == Some(Fault::TakesForTheCpu) {
        // Only what is found on both sides is wrong whatever comes there (FIND-17).
        let mut found = with.found.iter().chain(&with.there);
        if found.any(|of| !without.found.contains(of) && !without.there.contains(of)) {
            first.unstated.get_or_insert(FAULT);
        }
    } else if (&without.found, &without.there) != (&with.found, &with.there) {
        first.unstated.get_or_insert(FAULT);
    } else if without != *with {
        first.open.get_or_insert(FAULT);
        first.unknown.placeless.get_or_insert(FAULT);
    }
}

/// What a program does that hangs on the types: the findings, whether it stops, the numbers with the types
/// of the literals that have no point, and which instances its calls take.
#[derive(PartialEq)]
struct Counts {
    found: Vec<(u32, &'static str)>,
    there: Vec<(u32, &'static str)>,
    open: Option<&'static str>,
    floats: Vec<bool>,
    literals: Vec<Declared>,
    instances: HashMap<usize, Vec<Declared>>,
    /// The forms that lack a branch for a case.
    lacking: BTreeMap<usize, Vec<usize>>,
    /// Each `for-each` that gives a `Unit` (EFFECT-05).
    units: HashSet<usize>,
}

impl Counts {
    /// Whether the checker says something else than before, now that it knows more types. A number that nothing fixes is an
    /// `Int` (NUM-08).
    fn say_more_than(&self, before: &Counts) -> bool {
        let is_new = self.open.is_some() && before.open.is_none();
        is_new
            || self.found != before.found
            || self.there != before.there
            || self.lacking != before.lacking
            || self.units != before.units
            || self.literals != before.literals
    }

    fn has(&self, of: &Finding) -> bool {
        let mut all = self.found.iter().chain(&self.there);
        all.any(|&(line, code)| line == of.line && code == of.code)
    }
}

impl Checker<'_, '_> {
    /// What is found once every type is known. Where the program was looked at twice, both have to find the same, also
    /// in the GPU bodies.
    fn finish(&mut self) {
        self.finish_with(true);
    }

    /// The same, with or without the hints on what runs in every tick.
    fn finish_with(&mut self, cost: bool) {
        self.what_operations_lack();
        self.find_kinds();
        self.each_by_kind();
        self.events_elsewhere();
        let following = OnceCell::new();
        self.over_a_seq(&following);
        self.on_the_gpu(&following);
        self.native_operators();
        self.over_rasters();
        self.what_may_fail();
        self.without_a_binder();
        self.what_is_drawn();
        if cost {
            self.what_stands();
        }
        self.functions_elsewhere();
        self.no_function_is_sent();
        self.sounds();
        self.of_the_desk();
    }

    fn what_counts(&self) -> Counts {
        let mut there = self.there.clone();
        there.sort_unstable();
        let instances = self.instances().into_iter().filter(|&(id, _)| {
            let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = self.scoped.roles[id]
            else {
                return true;
            };
            let variables = self.scoped.defops[defop].variables.clone();
            let mut variables = self.scoped.variables[variables].iter();
            variables.any(|variable| !variable.needs.is_empty())
        });
        Counts {
            found: self.found.iter().copied().collect(),
            there,
            open: self.open,
            units: self.each_of_units(),
            floats: self.floats(),
            literals: self
                .literals
                .iter()
                .map(|&(_, of)| self.types.written(of).unwrap_or(Declared::Int))
                .collect(),
            instances: instances.collect(),
            lacking: self.lacking.clone(),
        }
    }

    /// For each node whether it is a number literal that is a `Float` (NUM-08, NUM-09), or an aggregate over
    /// elements of that type.
    fn floats(&self) -> Vec<bool> {
        let roles = self.scoped.roles.iter().enumerate();
        let is_one = |(id, role): (usize, &Role)| {
            let is_a_number = match role {
                // One beside a hole that is too large for an `Int` is a `Float` (TYPE-39).
                Role::Literal if self.types.is_any(self.typ(id)) => {
                    let text = self.tree.leaf(id).expect("a literal is a leaf");
                    return text.parse::<i32>().is_err();
                }
                Role::Literal => true,
                Role::Operation { of, .. } => of.is_aggregate(),
                _ => false,
            };
            is_a_number && self.types.off_the_gpu(self.typ(id)) == FLOAT
        };
        roles.map(is_one).collect()
    }

    /// The type of each sum and each mean of vectors (COLL-71).
    fn vectors(&self) -> HashMap<usize, Vector> {
        let roles = self.scoped.roles.iter().enumerate();
        let vectors = roles.filter_map(|(id, role)| match role {
            Role::Operation { of, .. } if of.is_aggregate() => {
                Some((id, self.types.vector(self.types.off_the_gpu(self.typ(id)))?))
            }
            _ => None,
        });
        vectors.collect()
    }

    /// The sums whose elements have no type that has a zero.
    fn sums_of_anything(&self) -> HashSet<usize> {
        self.aggregates_of_anything(|of| of == Operation::Sum)
    }

    /// Those of these aggregates that give neither a number nor a vector nor a `Bool`, as far as the types say.
    fn aggregates_of_anything(&self, is_one: impl Fn(Operation) -> bool) -> HashSet<usize> {
        let is_one = |role: &Role| matches!(role, Role::Operation { of, .. } if of.is_aggregate() && is_one(*of));
        let is_unknown = |&id: &usize| {
            let of = self.types.off_the_gpu(self.typ(id));
            ![INT, FLOAT, BOOL].contains(&of) && self.types.vector(of).is_none()
        };
        let aggregates = self.scoped.all(is_one).into_iter();
        aggregates.filter(is_unknown).collect()
    }

    /// For each call and each bare name of an operator with type variables what they stand for.
    fn instances(&self) -> HashMap<usize, Vec<Declared>> {
        let instances = self.instantiated.iter().map(|(&id, fresh)| {
            let mut variables: Vec<usize> = fresh.keys().copied().collect();
            variables.sort_unstable();
            let written = |of| self.types.written(fresh[&of]).unwrap_or(Declared::Untyped);
            (id, variables.into_iter().map(written).collect())
        });
        instances.collect()
    }

    /// The types of what is mixed ([`Typed::mixed`]).
    fn mixed_types(&self) -> HashMap<usize, Declared> {
        let has_an_own = self.scoped.has_an_own_lerp();
        // Without one the library mixes all, but in a record or a pair a raster can lie (IFACE-37).
        let has_fields = |of: &Declared| {
            matches!(
                of,
                Declared::Named(_) | Declared::Pair(_) | Declared::Variable(_)
            )
        };
        let mixes = |node: usize| {
            matches!(
                self.scoped.roles[node],
                Role::Operator(_) | Role::Fade { .. } | Role::Stateful { .. }
            )
        };
        let mixed = self.mixed.iter().filter(|&(&node, _)| mixes(node));
        let mixed =
            mixed.filter_map(|(&node, &of)| self.types.written(of).map(|written| (node, written)));
        let mixed = mixed.filter(|(_, of)| has_an_own || has_fields(of));
        let open = self.mixed_beside_a_hole.iter();
        let open = open.filter(|&(&node, _)| mixes(node) && !self.is_for_nobody(node));
        let open = open.filter_map(|(&node, &of)| {
            let written = self.types.written_so_far(of)?;
            Some((node, without_open_numbers(&written)))
        });
        // The later one of two for a place holds.
        mixed.chain(open).collect()
    }

    /// Whether nobody asks what this operator gives: one around it has a hole among its arguments, and so no value
    /// (TYPE-35), and between the two stand only operators.
    fn is_for_nobody(&self, node: usize) -> bool {
        let (tree, scoped) = (self.tree, self.scoped);
        let is_an_operator = |&node: &usize| matches!(scoped.roles[node], Role::Operator(_));
        let from = Some(node).filter(is_an_operator);
        let mut up = std::iter::successors(from, |&at| tree.parent(at).filter(is_an_operator));
        up.any(|at| {
            let mut args = tree.children(at)[1..].iter();
            at != node && args.any(|&arg| scoped.is_a_written_hole(tree, arg))
        })
    }

    /// The operators that mix a number whose type a hole leaves open, for nobody ([`Typed::unread`]).
    fn mixed_for_nobody(&self) -> HashSet<usize> {
        let open = self.mixed_beside_a_hole.keys().copied();
        open.filter(|&node| self.is_for_nobody(node)).collect()
    }

    /// For the last expression of `main`, and for each that is sent, its type if a value on the GPU lies in it.
    fn values_on_the_gpu(&mut self) -> HashMap<usize, Option<Declared>> {
        let last = self.scoped.main(self.tree).last().copied();
        let sent = self.scoped.roles.iter().filter_map(|role| match role {
            Role::Send { value, .. } => Some(*value),
            _ => None,
        });
        let values: Vec<usize> = last.into_iter().chain(sent).collect();
        let mut there = HashMap::new();
        for value in values {
            let of = self.typ(value);
            if self.holds_a_raster(of) {
                let written = self.types.written_so_far(of);
                // What else no signature names, such as what a `draw` gives, says itself where it lies.
                if written.is_some() || self.types.is_too_deep(of) {
                    there.insert(value, written);
                }
            }
        }
        there
    }

    /// The type of each expression that is a value on the GPU or can be one ([`Typed::gpu_values`]).
    fn gpu_values(&self) -> HashMap<usize, Declared> {
        let nodes = 0..self.scoped.roles.len();
        let values = nodes.filter_map(|id| {
            let of = self.typ(id);
            let can_be_one = matches!(
                self.types.name(of),
                Some(Name::Raster(Dimensions::Zero) | Name::Rigid(_))
            );
            let of = self.types.written_so_far(of).filter(|_| can_be_one)?;
            Some((id, of))
        });
        values.collect()
    }

    /// What may hold a value on the GPU and is compared ([`Typed::compared`]).
    fn all_compared(&mut self) -> HashMap<usize, Compared> {
        let args = self.scoped.roles.iter().filter_map(|role| match role {
            Role::Stateful { of, args, .. } if of.compares_any_value() => Some(args[0]),
            _ => None,
        });
        let args: Vec<usize> = args.collect();
        let filled = self.filled();
        let mut compared = HashMap::new();
        for id in args {
            let of = self.typ(id);
            if self.can_hold_one(of) {
                let of = self.types.written_so_far(of).unwrap_or(Declared::Untyped);
                let made_there = self.is_made_there(id, &filled);
                compared.insert(id, Compared { of, made_there });
            }
        }
        compared
    }

    /// Whether a value on the GPU can lie in one of this type.
    fn can_hold_one(&mut self, of: Type) -> bool {
        let is_one =
            |types: &Types, of| matches!(types.name(of), Some(Name::Raster(_) | Name::Rigid(_)));
        self.carries(of, is_one)
    }

    /// Whether the text shows that this and all that lies in it is made in the same body on the GPU, if it
    /// computes there ([`Compared::made_there`]).
    fn is_made_there(&mut self, compared: usize, filled: &HashSet<usize>) -> bool {
        let is_there =
            |checker: &Self, node| checker.places.is_there(node) || filled.contains(&node);
        let is_in_a_body = is_there(self, compared);
        let (mut todo, mut met) = (vec![compared], BTreeSet::new());
        while let Some(node) = todo.pop() {
            if !met.insert(node) {
                continue;
            }
            if met.len() > FOLLOWED {
                return false;
            }
            let of = self.typ(node);
            // What such an expression gives is read as its number (GPU-79).
            let is_a_number = matches!(self.types.name(of), Some(Name::Raster(Dimensions::Zero)));
            if is_a_number || !self.can_hold_one(of) {
                continue;
            }
            match &self.scoped.roles[node] {
                Role::Name(used) if !self.is_a_path(node) => {
                    let expression =
                        self.scoped.bindings[self.scoped.uses[*used].binding].expression;
                    // What a call, a loop or a pattern gives a name comes from somewhere else.
                    let is_given = matches!(
                        self.scoped.roles[expression],
                        Role::Param | Role::Arg | Role::Element | Role::Caught
                    );
                    if is_given || is_in_a_body && !is_there(self, expression) {
                        return false;
                    }
                    todo.push(expression);
                }
                Role::Body { body, .. } => todo.extend(body.last()),
                Role::If { .. } => todo.extend(self.scoped.cases(self.tree, node).values),
                Role::Match { branches, .. } => {
                    todo.extend(branches.iter().filter_map(|&branch| {
                        match self.scoped.roles[branch] {
                            Role::Branch { expression, .. } => Some(expression),
                            _ => None,
                        }
                    }));
                }
                Role::List(parts)
                | Role::Case { parts, .. }
                | Role::Generic { args: parts, .. } => {
                    todo.extend(parts);
                }
                Role::Catch(caught) => todo.push(*caught),
                Role::Record { values, .. } => todo.extend(values.iter().map(|(_, value)| value)),
                Role::With { record, values, .. } => {
                    todo.push(*record);
                    todo.extend(values.iter().map(|(_, value)| value));
                }
                _ => return false,
            }
        }
        true
    }

    /// What stands in a `fill` ([`Typed::filled`]).
    fn filled(&self) -> HashSet<usize> {
        let parts = self.scoped.roles.iter().filter_map(|role| match *role {
            Role::Fill { size, value } => Some([size, value]),
            _ => None,
        });
        let parts = parts.flatten();
        parts
            .flat_map(|part| part..self.scoped.ends[part])
            .collect()
    }

    /// The types of what kernels can get from outside ([`Typed::outside`]).
    fn types_outside(&self) -> HashMap<usize, FromOutside> {
        let mut types = HashMap::new();
        // A long loop outside a GPU body can be a kernel, too.
        let loops = self.scoped.roles.iter().filter_map(|role| match role {
            Role::Operation { of, args, .. } if !of.delegates().is_empty() => Some(args),
            _ => None,
        });
        let loops: Vec<usize> = loops.flatten().copied().collect();
        // So can the body of a `for-each`.
        let each = self.scoped.all(|role| matches!(role, Role::ForEach { .. }));
        if self.places.bodies.is_empty() && loops.is_empty() && each.is_empty() {
            return types;
        }
        let bindings = self.scoped.bindings.iter();
        let named = bindings.map(|binding| binding.expression);
        let cells = |role: &Role| matches!(role, Role::Prev { .. } | Role::Read(_));
        let cells = self.scoped.all(cells);
        for node in named.chain(cells).chain(loops) {
            let of = self.types.off_the_gpu(self.typ(node));
            let held = match self.types.name(of) {
                Some(Name::List | Name::Pool) => self.types.args(of)[0],
                // What stands for a value that is not there needs its type.
                Some(_) => of,
                None => continue,
            };
            let is_a_list = self.types.is_collection(of);
            let of = match self.types.vector(held).filter(|_| is_a_list) {
                Some(of) => Some(FromOutside::Vectors(of)),
                None => self.types.written(held).map(|held| match is_a_list {
                    true => FromOutside::Of(Declared::List(Arc::new(held))),
                    false => FromOutside::Of(held),
                }),
            };
            types.extend(of.map(|of| (node, of)));
        }
        // That of a parameter of a definition stands in its signature.
        for of in &self.scoped.defops {
            for (&param, declared) in of.params.iter().zip(&of.types) {
                let of = match declared {
                    Declared::Raster(Dimensions::Zero, of) => of,
                    of => of,
                };
                types.insert(param, FromOutside::Of(of.clone()));
            }
        }
        types
    }

    /// What may stand from tick to tick.
    fn what_stays(&self) -> Stays {
        let over_texels = self.lifts.iter().copied();
        let over_texels = over_texels.filter(|&id| self.types.has_sides(self.typ(id)));
        let in_a_zone = self.zone_reads.iter().map(|&(node, _)| node);
        stays(self.scoped, &over_texels.collect(), &in_a_zone.collect())
    }

    /// What nobody can compute here ([`Unknown`]).
    fn nobody_knows(&mut self) -> Unknown {
        let met = self.interfaces_met.iter();
        let met = met.map(|met| (met.node, self.scoped.common(met.interface), met.of));
        let mut asked: Vec<(usize, usize, Type)> = self.asked.iter().copied().chain(met).collect();
        let of_nobody: Vec<usize> = self.of_nobody().into_iter().collect();
        let mut unused = vec![false; self.of.len()];
        for &form in &of_nobody {
            unused[form..self.scoped.ends[form]].fill(true);
        }
        asked.retain(|of| !unused[of.0]);
        asked.sort_by_key(|of| of.0);
        let mut told = |of: Type| match self.types.open_but_numbers(of).is_empty() {
            true => (self.types.written_so_far(of)).map_or(Told::Nameless, Told::Type),
            false => Told::Open,
        };
        let asked = asked.into_iter();
        let asked = asked
            .map(|(node, interface, of)| (node, interface, told(of)))
            .collect();
        let is_untyped =
            |&node: &usize| self.of[node].is_some() && self.types.is_any(self.typ(node));
        Unknown {
            untyped: (0..self.of.len()).filter(is_untyped).collect(),
            of_unread_signs: self.of_unread_signs.clone(),
            of_nobody,
            asked,
            stops: self
                .scoped
                .stops()
                .chain(self.stops.iter().copied())
                .collect(),
            placeless: self.placeless,
        }
    }

    /// What the engine takes from the checker, once the outputs have these types.
    fn checked(mut self, outputs: &[Option<Declared>]) -> Checked {
        let (held, lies_there) = match self.scoped.versions {
            true => (self.held_types(), self.what_lies_there()),
            false => Default::default(),
        };
        let variables = match self.scoped.versions {
            true => self.variables_written(),
            false => HashMap::new(),
        };
        let findings = self.findings();
        let types = &self.scoped.types;
        let element = |of: &Option<Declared>| of.clone().filter(|of| of.can_be_sent(types));
        let stays = self.what_stays();
        let is_wrong =
            self.unstated.or(self.open).is_some() || findings.iter().any(Finding::is_error);
        let unknown = match is_wrong || !self.scoped.blanks.is_empty() {
            true => self.nobody_knows(),
            false => Unknown::default(),
        };
        let hanging = self.hanging();
        Checked {
            findings,
            unstated: self.unstated,
            misread: self.scoped.misread,
            open: self.open,
            place: self.place,
            typed: Typed {
                floats: self.floats(),
                vectors: self.vectors(),
                sums_of_anything: self.sums_of_anything(),
                open_aggregates: self.aggregates_of_anything(|_| true),
                uncovered: self.lacking.keys().copied().collect(),
                fixed: self.instances(),
                valued: std::mem::take(&mut self.sequences.valued),
                endless: std::mem::take(&mut self.sequences.endless),
                options: std::mem::take(&mut self.sequences.options),
                mixed: self.mixed_types(),
                unread: self.mixed_for_nobody(),
                units: self.each_of_units(),
                functions_of_cues: self.functions_of_cues(),
                lifted: self.lifts.clone(),
                sizing: self
                    .lifts
                    .iter()
                    .flat_map(|&call| self.lifted_there(call))
                    .collect(),
                on_the_gpu: self.values_on_the_gpu(),
                gpu_values: self.gpu_values(),
                compared: self.all_compared(),
                filled: self.filled(),
                outside: self.types_outside(),
                drawn: self.kinds_drawn(),
                stays,
                counted: self.counted(),
                unfinished: self.unfinished,
            },
            elements: outputs.iter().map(element).collect(),
            held,
            lies_there,
            variables,
            zone_reads: std::mem::take(&mut self.zone_reads),
            never_ending: std::mem::take(&mut self.sequences.never_ending),
            staying: std::mem::take(&mut self.sequences.staying),
            unknown,
            with_values: std::mem::take(&mut self.sequences.with_values),
            seen: None,
            hanging,
            display: self.display,
        }
    }
}
