//! From a program to what the engine takes from the checker ([`check`]): the findings, whether the
//! program is determined, and the types that a tick needs.
//!
//! The type of a port of an island stands in its head. That of an output of `main`, and of a Control
//! (NR-137), the checker does not know where a reader reads it (box `signatures` of `20-expressions`):
//! it finds nothing where such a value stands wrong, and its number literals stay as they are beside
//! it. So the engine types a program that reads one twice: once as the model does, and that gives the
//! findings; then with the types that these values have ([`Known`]). Where the second one finds more, or an own
//! sign for one of these types, the engine stops.

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::types::{FLOAT, INT, Name, Type, Types};
use super::{Checked, Checker, Compared, Typed, sources};
use crate::Finding;
use crate::collection::Operation;
use crate::library::Vector;
use crate::module::Modules;
use crate::part::FAULT;
use crate::port::{Owner, TYPE_AT_A_PORT};
use crate::read::Tree;
use crate::scope::{Declared, Dimensions, Role, Scoped, resolve, resolve_with};
use crate::source::Control;

/// How many expressions the checker looks at to see where one compared value is made.
const FOLLOWED: usize = 1000;

/// The question of the model whether a value that a reader reads of a Control has the type of its
/// `:default` for the checker.
const TYPE_OF_A_CONTROL: &str = "NR-137";

/// The type of a value that a GPU body reads from outside of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FromOutside {
    /// One that a signature can name.
    Of(Declared),
    /// A list or a pool of vectors.
    Vectors(Vector),
}

/// What the engine knows of a program without an error beyond what the checker of the model does.
#[derive(Default)]
pub(super) struct Known {
    /// For each number literal whether it is a `Float`, as the first view said.
    pub(super) floats: Option<Vec<bool>>,
    /// The type of each output, where there is one.
    pub(super) outputs: Vec<Option<Declared>>,
    /// The outputs that each reader reads with the type of its own start value.
    pub(super) as_the_start: HashSet<usize>,
}

/// A program without the numbers in its Controls, as the checker of the model sees it first.
struct First {
    checked: Checked,
    counts: Counts,
    outputs: Vec<Option<Declared>>,
}

fn first(tree: &Tree<'_>, scoped: &Scoped) -> First {
    let mut checker = Checker::typed(tree, scoped, None);
    checker.finish();
    let counts = checker.what_counts();
    let outputs = checker.types_of_outputs();
    let mut checked = checker.checked(&outputs);
    if in_bodies(scoped) {
        blind_in_bodies(tree, scoped, &counts, &mut checked);
    }
    First {
        checked,
        counts,
        outputs,
    }
}

/// Whether a finding is one that a sequence gets by the types of its steps (STEP-20, STEP-29). The model asks for these
/// types once, without those of the Controls, and does not stop where they make a difference.
fn is_of_a_sequence((_, code): &(u32, &'static str)) -> bool {
    matches!(*code, "E-ABLAUF-01" | "E-ABLAUF-03")
}

/// Checks the definitions that a Control uses together with it, but not its numbers.
pub(super) fn alone(tree: &Tree<'_>, modules: &Modules, scoped: Scoped) -> (Scoped, Checked) {
    with_the_zone(tree, modules, scoped, |scoped| first(tree, scoped).checked)
}

/// Checks a program of which the engine lacks no part.
pub(crate) fn check(tree: &Tree<'_>, modules: &Modules, scoped: Scoped) -> (Scoped, Checked) {
    let (scoped, mut checked) =
        with_the_zone(tree, modules, scoped, |scoped| look(tree, modules, scoped));
    if let Some(misread) = misread(tree, &checked.findings) {
        let mut again = resolve(&misread, modules, scoped.size);
        again.versions = scoped.versions;
        let look = |scoped: &Scoped| look(&misread, modules, scoped);
        let (_, found) = with_the_zone(&misread, modules, again, look);
        if !is_the_same(&checked.findings, &found.findings) {
            checked.unstated.get_or_insert(FAULT);
        }
    }
    (scoped, checked)
}

/// The program as the model takes it, where that is against a rule and something else may be found in it.
fn misread<'a>(tree: &Tree<'a>, findings: &[Finding]) -> Option<Tree<'a>> {
    let without_chains = may_be_in_a_lost_line(tree, findings);
    let mut nodes = 0..tree.size();
    let has_a_defop_in_a_type = !findings.is_empty()
        && nodes.any(|node| tree.head(node) == Some("defop") && tree.is_in_a_type(node));
    (without_chains || has_a_defop_in_a_type).then(|| tree.clone().with_faults(without_chains))
}

/// Whether something is found in the line where a chain over several lines begins, in a program that calls an own sign:
/// the model takes each chain there for the call that it stands for.
fn may_be_in_a_lost_line(tree: &Tree<'_>, findings: &[Finding]) -> bool {
    let calls_a_sign = || tree.nodes().iter().any(|node| node.sign().is_some());
    if findings.is_empty() || !calls_a_sign() {
        return false;
    }
    let lines: HashSet<u32> = findings.iter().map(|of| of.line).collect();
    let mut chains = (0..tree.size()).filter(|&node| tree.is_a_chain(node));
    chains.any(|node| {
        let first = tree.first_line(node);
        first != tree.nodes()[node].line && lines.contains(&first)
    })
}

/// Whether the same is found, each as often, in whatever order.
fn is_the_same(one: &[Finding], other: &[Finding]) -> bool {
    let sorted = |of: &[Finding]| {
        let mut of = of.to_vec();
        of.sort();
        of
    };
    sorted(one) == sorted(other)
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
        counts: first_counts,
        outputs,
    } = first(tree, scoped);
    sources::add_findings(tree, modules, scoped, &mut first);
    let is_determined = |checked: &Checked| {
        let is_wrong = checked.findings.iter().any(Finding::is_error);
        !is_wrong && checked.unstated.is_none() && checked.open.is_none()
    };
    let read = |of: &dyn Fn(Owner) -> bool| {
        let mut read = scoped.outside.reads.iter().filter_map(|read| read.output);
        read.any(|k| of(scoped.outside.outputs[k].owner))
    };
    // A `:default` fixes the type of what a reader of a Control reads, else the start value of the reader.
    let controls = scoped.outside.sources.controls.iter();
    let (fixed, free): (Vec<&Control>, Vec<&Control>) =
        controls.partition(|of| of.default.is_some());
    let as_the_start: HashSet<usize> = free.iter().map(|control| control.output).collect();
    if is_determined(&first) && read(&|owner| owner == Owner::Show) {
        let known = Known {
            as_the_start: as_the_start.clone(),
            ..only(&outputs, fixed.iter().map(|control| control.output))
        };
        if changes_with(tree, scoped, &known, &first_counts) {
            first.open = Some(TYPE_OF_A_CONTROL);
        }
    }
    let is_untyped = |output: usize| {
        let of = &scoped.outside.outputs[output];
        of.owner == Owner::Main || of.owner == Owner::Show && of.events
    };
    let mut reads = scoped.outside.reads.iter().filter_map(|read| read.output);
    if is_determined(&first) && reads.any(is_untyped) {
        let known = only(&outputs, (0..outputs.len()).filter(|&k| is_untyped(k)));
        if changes_with(tree, scoped, &known, &first_counts) {
            first.open = Some(TYPE_AT_A_PORT);
        }
    }
    let reads_more = read(&|owner| !matches!(owner, Owner::Island(_)));
    if !is_determined(&first) || !reads_more {
        return first;
    }
    // An output of `main` has the type that the first view gives it: one of what `main` reads from another has none,
    // and then nobody knows whether what stands beside a reader of it has the type of what it reads.
    let mut reads = scoped.outside.reads.iter().filter_map(|read| read.output);
    if reads.any(|k| scoped.outside.outputs[k].owner == Owner::Main && outputs[k].is_none()) {
        first.open = Some(TYPE_AT_A_PORT);
        return first;
    }
    let known = Known {
        floats: Some(first_counts.floats),
        outputs,
        as_the_start,
    };
    let mut checker = Checker::typed(tree, scoped, Some(&known));
    let of_a_sequence = checker.there.iter().any(is_of_a_sequence);
    if !checker.found.is_empty() || of_a_sequence || !checker.own_calls.is_empty() {
        checker.leave_open(TYPE_AT_A_PORT);
    }
    // A Control whose first reader starts with what it reads of another has its type only now.
    let outputs = checker.types_of_outputs();
    let second = checker.checked(&outputs);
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

/// The types of these outputs alone.
fn only(outputs: &[Option<Declared>], of: impl Iterator<Item = usize>) -> Known {
    let mut known = Known {
        outputs: vec![None; outputs.len()],
        ..Known::default()
    };
    for output in of {
        known.outputs[output].clone_from(&outputs[output]);
    }
    known
}

/// Whether the checker says something else than these once it knows what the readers of some outputs read.
fn changes_with(tree: &Tree<'_>, scoped: &Scoped, known: &Known, first: &Counts) -> bool {
    let mut checker = Checker::typed(tree, scoped, Some(known));
    checker.finish();
    let second = checker.what_counts();
    let of_types = |counts: &Counts| {
        let found = counts.found.iter().copied();
        found.filter(|of| !is_of_a_sequence(of)).collect::<Vec<_>>()
    };
    // An own sign is meant that no node of the tree names.
    !checker.own_calls.is_empty()
        || second.open.is_some()
        || of_types(&second) != of_types(first)
        || second.literals != first.literals
}

/// Whether an operator reads or saves a `Stored`.
fn in_bodies(scoped: &Scoped) -> bool {
    let within = |id: usize| {
        let mut defops = scoped.defops.iter();
        defops.any(|defop| defop.node <= id && id < scoped.ends[defop.node])
    };
    let mut roles = scoped.roles.iter().enumerate();
    roles.any(|(id, role)| matches!(role, Role::Content { .. } | Role::Save { .. }) && within(id))
}

/// The model types the bodies of the operators before it knows the types of the `Stored`: what they read
/// or save there has none for it, and it finds nothing where such a value stands wrong. That is a fault of
/// the model ([`FAULT`]), so the engine stops where these types make a difference.
fn blind_in_bodies(tree: &Tree<'_>, scoped: &Scoped, with: &Counts, first: &mut Checked) {
    let checker = Checker {
        is_blind: true,
        ..Checker::new(tree, scoped, None, Types::new(), HashMap::new())
    };
    let mut checker = checker.rounds();
    checker.finish();
    let without = checker.what_counts();
    if without.found != with.found {
        first.unstated.get_or_insert(FAULT);
    } else if without != *with {
        first.open.get_or_insert(FAULT);
    }
}

/// What a program does that hangs on the types: the findings, whether it stops, the numbers with the types
/// of the literals that have no point, and which instances its calls take.
#[derive(PartialEq)]
struct Counts {
    found: Vec<(u32, &'static str)>,
    open: Option<&'static str>,
    floats: Vec<bool>,
    literals: Vec<Option<Declared>>,
    instances: HashMap<usize, Vec<Declared>>,
}

impl Checker<'_, '_> {
    /// What is found once every type is known. Where the program was looked at twice, both have to find the same, also
    /// in the GPU bodies: a field of a name may have a type only in the second one.
    fn finish(&mut self) {
        self.find_kinds();
        self.each_by_kind();
        let following = OnceCell::new();
        self.over_a_seq(&following);
        self.on_the_gpu(&following);
        self.over_rasters();
        self.without_a_binder();
        self.what_is_drawn();
        self.what_stands();
        self.no_function_is_sent();
        self.sounds();
        let Some(mut before) = self.before.take() else {
            return;
        };
        before.finish();
        if (&before.found, &before.there) != (&self.found, &self.there) {
            self.unstated.get_or_insert(FAULT);
        }
        self.unstated = self.unstated.or(before.unstated);
        self.open = self.open.or(before.open);
    }

    fn what_counts(&self) -> Counts {
        let instances = self.instances().into_iter().filter(|&(id, _)| {
            let (Role::Call { defop, .. } | Role::Bare { defop, .. }) = self.scoped.roles[id]
            else {
                return true;
            };
            let variables = self.scoped.defops[defop].variables.clone();
            let mut variables = self.scoped.variables[variables].iter();
            variables.any(|variable| !variable.needs.is_empty())
        });
        let found = self.found.iter().chain(&self.there);
        Counts {
            found: found.copied().collect(),
            open: self.open,
            floats: self.floats(),
            literals: self
                .literals
                .iter()
                .map(|&(_, of)| self.types.written(of))
                .collect(),
            instances: instances.collect(),
        }
    }

    /// For each node whether it is a number literal that is a `Float` (NUM-08, NUM-09), or an aggregate over
    /// elements of that type.
    fn floats(&self) -> Vec<bool> {
        let roles = self.scoped.roles.iter().enumerate();
        let is_one = |(id, role): (usize, &Role)| {
            let is_a_number = match role {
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
        let is_one =
            |role: &Role| matches!(role, Role::Operation { of, .. } if *of == Operation::Sum);
        let is_unknown = |&id: &usize| {
            let of = self.types.off_the_gpu(self.typ(id));
            of != INT && of != FLOAT && self.types.vector(of).is_none()
        };
        let sums = self.scoped.all(is_one).into_iter();
        sums.filter(is_unknown).collect()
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
        if !self.scoped.has_an_own_lerp() {
            return HashMap::new();
        }
        let mixes = |node: usize| {
            matches!(
                self.scoped.roles[node],
                Role::Operator(_) | Role::Fade { .. } | Role::Stateful { .. }
            )
        };
        let mixed = self.mixed.iter().filter(|&(&node, _)| mixes(node));
        let mixed =
            mixed.filter_map(|(&node, &of)| self.types.written(of).map(|written| (node, written)));
        mixed.collect()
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
                let written = self.types.written(of);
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
            let of = self.types.written(of).filter(|_| can_be_one)?;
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
                let of = self.types.written(of).unwrap_or(Declared::Untyped);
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
                Role::If {
                    then, otherwise, ..
                } => todo.extend([then, otherwise]),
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
        if self.places.bodies.is_empty() && loops.is_empty() {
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
                    true => FromOutside::Of(Declared::List(Rc::new(held))),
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

    /// What the engine takes from the checker, once the outputs have these types.
    fn checked(mut self, outputs: &[Option<Declared>]) -> Checked {
        let (held, held_on_the_gpu) = match self.scoped.versions {
            true => self.held_types(),
            false => Default::default(),
        };
        let variables = match self.scoped.versions {
            true => self.variables_written(),
            false => HashMap::new(),
        };
        let findings = self.findings();
        let is_a_fault = self.is_counted_twice()
            || self.takes_two_types_for_one()
            || (self.hands_on_open || self.is_side_open) && findings.iter().any(Finding::is_error);
        let types = &self.scoped.types;
        let element = |of: &Option<Declared>| of.clone().filter(|of| of.can_be_sent(types));
        Checked {
            findings,
            unstated: self.unstated.or(is_a_fault.then_some(FAULT)),
            open: self.open,
            place: self.place,
            typed: Typed {
                floats: self.floats(),
                vectors: self.vectors(),
                sums_of_anything: self.sums_of_anything(),
                fixed: self.instances(),
                valued: std::mem::take(&mut self.sequences.valued),
                mixed: self.mixed_types(),
                units: self.each_of_units(),
                lifted: self.lifts.clone(),
                on_the_gpu: self.values_on_the_gpu(),
                functions: self.functions_of_controls(),
                gpu_values: self.gpu_values(),
                compared: self.all_compared(),
                filled: self.filled(),
                outside: self.types_outside(),
                drawn: self.kinds_drawn(),
            },
            elements: outputs.iter().map(element).collect(),
            held,
            held_on_the_gpu,
            variables,
            zone_reads: std::mem::take(&mut self.zone_reads),
            never_ending: std::mem::take(&mut self.sequences.never_ending),
            seen: None,
        }
    }
}
