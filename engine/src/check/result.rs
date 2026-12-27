//! From a program to what the engine takes from the checker ([`check`]): the findings, whether the
//! program is determined, and the types that a tick needs.
//!
//! The type of a port of an island stands in its head. That of an output of `main` the checker does not know where a
//! reader reads it (box `signatures` of `20-expressions`): it finds nothing where such a value stands wrong, and its
//! number literals stay as they are beside it. The same holds of what a `merge` gives. So the engine types a program
//! that reads one twice: once as the model does, and that gives the findings; then with the types that these values
//! have ([`Known`]). Where the second one finds more, or an own sign for one of these types, the engine stops.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use super::types::{BOOL, FLOAT, INT, Name, Type, Types};
use super::{Checked, Checker, Compared, Fault, SIGNATURES, Typed, sources};
use crate::Finding;
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::library::Vector;
use crate::module::Modules;
use crate::part::FAULT;
use crate::port::{Owner, TYPE_AT_A_PORT};
use crate::read::Tree;
use crate::scope::{
    Declared, Dimensions, Reader, Role, Scoped, Stays, TimelineRead, resolve_with, stays,
};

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

/// What the engine knows of a program without an error beyond what the checker of the model does.
#[derive(Default)]
pub(super) struct Known {
    /// For each number literal whether it is a `Float`, as the first view said.
    pub(super) floats: Option<Vec<bool>>,
    /// The type of each output, where there is one.
    pub(super) outputs: Vec<Option<Declared>>,
    /// What a `merge` gives has the type of its first argument.
    pub(super) merged: bool,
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
    let mut felt = checker.felt.clone();
    let mut checked = checker.checked(&outputs);
    if in_bodies(scoped) {
        felt.insert(Fault::Blind);
    }
    for fault in felt {
        let with_it = Checker {
            fault: Some(fault),
            ..Checker::new(tree, scoped, None, Types::new(), HashMap::new())
        };
        beside_the_model(with_it, &counts, &mut checked);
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

/// The same type, with [`Declared::Untyped`] for each number in it that can be mixed: a hole left its type open.
fn without_open_numbers(of: &Declared) -> Declared {
    match of {
        Declared::Int => Declared::Untyped,
        Declared::Pair(parts) => {
            Declared::Pair(Rc::new([0, 1].map(|k| without_open_numbers(&parts[k]))))
        }
        Declared::Raster(dimensions, texel) => {
            Declared::Raster(*dimensions, Rc::new(without_open_numbers(texel)))
        }
        _ => of.clone(),
    }
}

/// What a second look at a program with more types shows.
enum Change {
    /// The types say something else. There the model stops.
    OfTypes,
    /// Only a rule that asks for them does, such as GPU-41 on a list in a GPU body or COLL-21 on events beside a list. The
    /// model asks these rules once, without the types, so it gives values to what they find wrong ([`FAULT`]).
    OfRules,
}

/// Whether it is a hint on what runs in every tick. The model gives it as far as it knows the types, and it says nothing
/// of the values.
fn is_on_the_cost((_, code): &(u32, &'static str)) -> bool {
    matches!(*code, "W-KOSTEN-02" | "W-HINWEIS-01")
}

/// Checks the definitions that a Control uses together with it, but not its numbers.
pub(super) fn alone(tree: &Tree<'_>, modules: &Modules, scoped: Scoped) -> (Scoped, Checked) {
    with_the_zone(tree, modules, scoped, |scoped| first(tree, scoped).checked)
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
        counts: first_counts,
        outputs,
    } = first(tree, scoped);
    sources::add_findings(tree, modules, scoped, &mut first);
    let is_determined = |checked: &Checked| {
        let is_wrong = checked.findings.iter().any(Finding::is_error);
        !is_wrong && checked.unstated.is_none() && checked.open.is_none()
    };
    let is_untyped = |output: usize| {
        let of = &scoped.outside.outputs[output];
        of.owner == Owner::Main || of.owner == Owner::Show && of.events
    };
    let mut reads = scoped.outside.reads.iter().filter_map(|read| read.output);
    let mut roles = scoped.roles.iter();
    let merged = roles.any(|role| matches!(role, Role::Merge(_)));
    if is_determined(&first) && (merged || reads.any(is_untyped)) {
        let known = Known {
            merged,
            ..only(&outputs, (0..outputs.len()).filter(|&k| is_untyped(k)))
        };
        let change = changes_with(tree, scoped, &known, &first_counts);
        first.open = change.map(|of| of.reason(SIGNATURES));
    }
    let mut reads = scoped.outside.reads.iter().filter_map(|read| read.output);
    let is_more = |k: usize| !matches!(scoped.outside.outputs[k].owner, Owner::Island(_));
    let reads_more = merged || reads.any(is_more);
    if !is_determined(&first) || !reads_more {
        return first;
    }
    let mut outputs = outputs;
    if !types_by_starts(tree, scoped, &first_counts, merged, &mut outputs) {
        first.open = Some(FAULT);
        return first;
    }
    let known = Known {
        floats: Some(first_counts.floats),
        outputs,
        merged,
    };
    let mut checker = Checker::typed(tree, scoped, Some(&known));
    let of_a_sequence = checker.there.iter().any(is_of_a_sequence);
    if !checker.found.is_empty() || of_a_sequence || !checker.meant().is_empty() {
        checker.leave_open(TYPE_AT_A_PORT);
    }
    // A Control whose first reader starts with what it reads of another has its type only now.
    let mut outputs = checker.types_of_outputs();
    // Behind a hole its type is the one that the readers give it.
    for (of, known) in outputs.iter_mut().zip(&known.outputs) {
        *of = of.take().or_else(|| known.clone());
    }
    let mut second = checker.checked(&outputs);
    if second.typed.units != first.typed.units {
        // Over events that are a `Unit` the body can be one that only the second view sees: then the `for-each` is one
        // by EFFECT-05, and events for the model (#786).
        second.open.get_or_insert(FAULT);
    }
    Checked {
        findings: first.findings,
        seen: Some(first.seen.unwrap_or(first.held)),
        typed: Typed {
            sums_of_anything: first.typed.sums_of_anything,
            ..second.typed
        },
        ..second
    }
}

/// An output of `main` has the type of the first message to it (PORT-34). Where that hangs on what `main` reads of the
/// same output or of another one, the first view knows none: then the start value of a reader says it, as it has the
/// type of the port (PORT-43); so it is where it hangs on a `merge`, whose first argument may say it. The model takes
/// what is read there for any type. Whether that makes no difference: where it does, or where nothing says a type, it
/// gives values to what the rules find wrong ([`FAULT`]).
fn types_by_starts(
    tree: &Tree<'_>,
    scoped: &Scoped,
    first: &Counts,
    merged: bool,
    outputs: &mut [Option<Declared>],
) -> bool {
    let of_main = |k: &usize| {
        let output = &scoped.outside.outputs[*k];
        output.owner == Owner::Main && !output.may_come
    };
    let whole = |outputs: &[Option<Declared>]| Known {
        merged,
        ..only(outputs, 0..outputs.len())
    };
    let reads = scoped.outside.reads.iter();
    let reads: Vec<(usize, Option<usize>)> = reads
        .filter_map(|read| Some((read.output.filter(of_main)?, read.init)))
        .collect();
    let mut is_known_late = false;
    while reads.iter().any(|&(k, _)| outputs[k].is_none()) {
        is_known_late = true;
        let known = whole(outputs);
        let checker = Checker::typed(tree, scoped, Some(&known));
        let sent = checker.types_of_outputs();
        let open = reads.iter().filter(|&&(k, _)| outputs[k].is_none());
        let mut found: Vec<(usize, Declared)> = open
            .clone()
            .filter_map(|&(k, _)| Some((k, sent[k].clone()?)))
            .collect();
        if found.is_empty() {
            let by_a_start =
                |&(k, init): &(_, Option<_>)| Some((k, checker.type_of_a_start(init?)?));
            found = open.filter_map(by_a_start).collect();
        }
        if found.is_empty() {
            return false;
        }
        for (k, of) in found {
            outputs[k] = Some(of);
        }
    }
    if !is_known_late {
        return true;
    }
    let known = whole(outputs);
    let checker = Checker::typed(tree, scoped, Some(&known));
    let sent = checker.types_of_outputs();
    let fits = |&(k, init): &(usize, Option<usize>)| {
        let start = init.map(|init| checker.type_of_a_start(init));
        outputs[k].as_ref().is_some_and(Declared::is_plain)
            && (sent[k] == outputs[k] || checker.sends_a_hole(k))
            && start.is_none_or(|start| start == outputs[k])
    };
    reads.iter().all(fits) && changes_with(tree, scoped, &known, first).is_none()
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

/// Whether the checker says something else than these once it knows what the readers of some outputs read. A number that
/// nothing fixes is an `Int` (NUM-08).
fn changes_with(tree: &Tree<'_>, scoped: &Scoped, known: &Known, first: &Counts) -> Option<Change> {
    let mut checker = Checker::typed(tree, scoped, Some(known));
    let is_open = checker.open.is_some();
    checker.finish_with(false);
    let second = checker.what_counts();
    let of_types = |counts: &Counts| {
        let found = counts.found.iter().copied();
        found.collect::<Vec<_>>()
    };
    let of_rules = |counts: &Counts| {
        let there = counts.there.iter().copied();
        there.filter(|of| !is_on_the_cost(of)).collect::<Vec<_>>()
    };
    // An own sign is meant that no node of the tree names.
    let is_of_types = !checker.meant().is_empty()
        || is_open
        || of_types(&second) != of_types(first)
        || second.lacking != first.lacking
        || second.literals != first.literals;
    let is_of_rules = second.open.is_some() || of_rules(&second) != of_rules(first);
    match (is_of_types, is_of_rules) {
        (true, _) => Some(Change::OfTypes),
        (false, true) => Some(Change::OfRules),
        (false, false) => None,
    }
}

impl Change {
    /// The reason to stop, where the model has this one.
    fn reason(self, of_the_model: &'static str) -> &'static str {
        match self {
            Change::OfTypes => of_the_model,
            Change::OfRules => FAULT,
        }
    }
}

/// Whether an operator reads or saves a `Stored`, or reads a track with a Key that does.
pub(super) fn in_bodies(scoped: &Scoped) -> bool {
    let is_stored =
        |id: usize| matches!(scoped.roles[id], Role::Content { .. } | Role::Save { .. });
    let within = |id: usize| {
        let mut defops = scoped.defops.iter();
        defops.any(|defop| defop.node <= id && id < scoped.ends[defop.node])
    };
    let mut nodes = 0..scoped.roles.len();
    nodes.any(|id| match &scoped.roles[id] {
        Role::Reads(TimelineRead {
            by: Reader::Track,
            of: Some((timeline, track)),
            ..
        }) => {
            let track = &scoped.outside.timelines[*timeline].tracks[*track];
            let mut keys = track.keys.iter().map(|key| key.value);
            keys.any(|value| (value..scoped.ends[value]).any(is_stored)) && within(id)
        }
        _ => is_stored(id) && within(id),
    })
}

/// Stops where a fault of the model makes a difference: this one has it, and the other counts are without it.
fn beside_the_model(checker: Checker<'_, '_>, with: &Counts, first: &mut Checked) {
    let mut checker = checker.rounds();
    checker.finish();
    let without = checker.what_counts();
    if (&without.found, &without.there) != (&with.found, &with.there) {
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
    there: Vec<(u32, &'static str)>,
    open: Option<&'static str>,
    floats: Vec<bool>,
    literals: Vec<Declared>,
    instances: HashMap<usize, Vec<Declared>>,
    /// The forms that lack a branch for a case.
    lacking: BTreeMap<usize, Vec<usize>>,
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
        let Some(mut before) = self.before.take() else {
            return;
        };
        before.finish_with(cost);
        // In whatever order they were found.
        self.there.sort_unstable();
        before.there.sort_unstable();
        if (&before.found, &before.there) != (&self.found, &self.there) {
            self.unstated.get_or_insert(FAULT);
        }
        self.unstated = self.unstated.or(before.unstated);
        self.open = self.open.or(before.open);
        self.before = Some(before);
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

    /// The number literals whose type a hole leaves open, in the first look too, if there are two.
    fn open_numbers(&self) -> HashSet<usize> {
        let roles = &self.scoped.roles;
        let looks = [Some(self), self.before.as_deref()].into_iter().flatten();
        let is_open = |&id: &usize| {
            let is_a_number = self.tree.leaf(id).map(leaf::kind) == Some(Kind::Number);
            is_a_number
                && matches!(roles[id], Role::Literal)
                && looks.clone().any(|look| look.types.is_any(look.typ(id)))
        };
        (0..roles.len()).filter(is_open).collect()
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

    /// The sums whose elements have no type that has a zero. The model looks at a program once, also where the engine needs
    /// a second look ([`Checker::keeps_what_is_shared`]).
    fn sums_of_anything(&self) -> HashSet<usize> {
        if let Some(before) = &self.before {
            return before.sums_of_anything();
        }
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

    /// What may stand from tick to tick.
    fn what_stays(&self) -> Stays {
        let over_texels = self.lifts.iter().copied();
        let over_texels = over_texels.filter(|&id| self.types.has_sides(self.typ(id)));
        let in_a_zone = self.zone_reads.iter().map(|&(node, _)| node);
        stays(self.scoped, &over_texels.collect(), &in_a_zone.collect())
    }

    /// What the engine takes from the checker, once the outputs have these types.
    fn checked(mut self, outputs: &[Option<Declared>]) -> Checked {
        let (held, mut lies_there) = match self.scoped.versions {
            true => (self.held_types(), self.what_lies_there()),
            false => Default::default(),
        };
        // The model looks once, and so a swap has to know what the first look says of the types.
        let mut seen = None;
        if let (Some(before), true) = (&mut self.before, self.scoped.versions) {
            seen = Some(before.held_types());
            lies_there = lies_there.agreeing_with(before.what_lies_there());
        }
        let variables = match self.scoped.versions {
            true => self.variables_written(),
            false => HashMap::new(),
        };
        let open_numbers = match self.scoped.versions {
            true => self.open_numbers(),
            false => HashSet::new(),
        };
        let findings = self.findings();
        let types = &self.scoped.types;
        let element = |of: &Option<Declared>| of.clone().filter(|of| of.can_be_sent(types));
        let stays = self.what_stays();
        let blanks = self.scoped.blanks.iter().copied();
        let open_blanks = blanks.filter(|&k| self.types.is_any(self.typ(k)));
        let open_blanks = open_blanks.collect();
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
                fixed: self.instances(),
                valued: std::mem::take(&mut self.sequences.valued),
                endless: std::mem::take(&mut self.sequences.endless),
                options: std::mem::take(&mut self.sequences.options),
                mixed: self.mixed_types(),
                unread: self.mixed_for_nobody(),
                units: self.each_of_units(),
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
            open_blanks,
            with_values: std::mem::take(&mut self.sequences.with_values),
            meant: self.meant.clone(),
            open_numbers,
            seen,
            hanging,
        }
    }
}
