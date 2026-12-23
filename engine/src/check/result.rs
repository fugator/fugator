//! From a program to what the engine takes from the checker ([`check`]): the findings, whether the
//! program is determined, and the types that a tick needs.
//!
//! The type of a port of an island stands in its head. That of an output of `main`, and of a Control
//! (NR-137), the checker does not know where a reader reads it (box `signatures` of `20-expressions`):
//! it finds nothing where such a value stands wrong, and its number literals stay as they are beside
//! it. So the engine types a program that reads one twice: once as the model does, and that gives the
//! findings; then with the types that these values have ([`Known`]). Where the second one finds more,
//! the engine stops. It does so, too, where a program computes with rasters ([`super::raster`]).

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

use super::types::{FLOAT, INT, Types, UNIT};
use super::{Checked, Checker, Typed, raster, sources};
use crate::Finding;
use crate::collection::Operation;
use crate::library::Vector;
use crate::part::FAULT;
use crate::port::{Element, Owner, TYPE_AT_A_PORT};
use crate::read::Tree;
use crate::scope::{self, Declared, Role, Scoped};

/// How often the checker looks for the types of the outputs of `main`: one of them can have the type
/// of what `main` reads from another.
const ROUNDS: usize = 4;

/// The question of the model whether a value that a reader reads of a Control has the type of its
/// `:default` for the checker.
const TYPE_OF_A_CONTROL: &str = "NR-137";

/// What the engine knows of a program without an error beyond what the checker of the model does.
#[derive(Default)]
pub(super) struct Known {
    /// For each number literal whether it is a `Float`, as the first view said.
    pub(super) floats: Option<Vec<bool>>,
    /// The type of each output, where there is one.
    pub(super) outputs: Vec<Option<Declared>>,
    /// Rasters have their types ([`super::texels`]).
    pub(super) rasters: bool,
    /// The `sum` of which the first view does not know what it adds, and the `for-each` of which it does not
    /// know what they give.
    pub(super) unsure_sums: HashSet<usize>,
    pub(super) unsure_loops: HashSet<usize>,
}

/// Checks a program of which the engine lacks no part.
pub(crate) fn check(tree: &Tree<'_>, scoped: &Scoped) -> Checked {
    let mut checker = Checker::typed(tree, scoped, None);
    checker.finish();
    let first_counts = checker.what_counts();
    let mut outputs = checker.types_of_outputs();
    let (unsure_sums, unsure_loops) = (checker.unsure_sums(), checker.unsure_loops());
    let mut first = checker.checked(&outputs, Typed::default());
    if in_bodies(scoped) {
        blind_in_bodies(tree, scoped, &first_counts, &mut first);
    }
    sources::add_findings(tree, scoped, &mut first);
    let is_determined = |checked: &Checked| {
        let is_wrong = checked.findings.iter().any(Finding::is_error);
        !is_wrong && checked.unstated.is_none() && checked.open.is_none()
    };
    let read = |of: &dyn Fn(Owner) -> bool| {
        let mut read = scoped.outside.reads.iter().filter_map(|read| read.output);
        read.any(|k| of(scoped.outside.outputs[k].owner))
    };
    if is_determined(&first) && read(&|owner| owner == Owner::Show) {
        // Only a `:default` fixes the type of what a reader of a Control reads.
        let mut known = Known {
            outputs: vec![None; outputs.len()],
            ..Known::default()
        };
        for control in scoped
            .outside
            .sources
            .controls
            .iter()
            .filter(|of| of.default.is_some())
        {
            known.outputs[control.output] = outputs[control.output].clone();
        }
        let mut checker = Checker::typed(tree, scoped, Some(&known));
        checker.finish();
        let second = checker.what_counts();
        if second.open.is_some()
            || second.found != first_counts.found
            || second.literals != first_counts.literals
        {
            first.open = Some(TYPE_OF_A_CONTROL);
        }
    }
    let reads_more = read(&|owner| !matches!(owner, Owner::Island(_)));
    let computes_on_the_gpu = raster::computes_on_the_gpu(scoped);
    let has_more = reads_more || computes_on_the_gpu;
    if !is_determined(&first) || !has_more {
        return first;
    }
    let mut known = Known {
        floats: Some(first_counts.floats),
        outputs: vec![None; outputs.len()],
        rasters: computes_on_the_gpu,
        unsure_sums,
        unsure_loops,
    };
    // Where rasters have their types, more of them can be known.
    let mut is_new = computes_on_the_gpu;
    for _ in 0..ROUNDS {
        if !std::mem::take(&mut is_new) && known.outputs == outputs {
            break;
        }
        known.outputs = outputs;
        outputs = Checker::typed(tree, scoped, Some(&known)).types_of_outputs();
    }
    let mut checker = Checker::typed(tree, scoped, Some(&known));
    if !checker.found.is_empty() {
        checker.leave_open(match reads_more {
            true => TYPE_AT_A_PORT,
            false => raster::SIGNATURES,
        });
    }
    let there = checker.on_the_gpu();
    let second = checker.checked(&outputs, there);
    Checked {
        findings: first.findings,
        seen: Some(first.held),
        ..second
    }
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
    /// What is found once every type is known.
    fn finish(&mut self) {
        self.beside_unknown();
        let of = |node: usize| Some(self.types.now(self.typ(node)) != UNIT);
        self.kinds = scope::kinds(self.tree, self.scoped, of);
        self.each_by_kind();
        let following = OnceCell::new();
        self.over_a_seq(&following);
        self.in_gpu_bodies(&following);
        self.pools_on_the_gpu();
        self.pools_read_back();
        self.resizes();
        self.readings_past_a_lerp();
        self.aggregates_over_a_collection();
        self.what_stands();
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
            is_a_number && self.types.now(self.typ(id)) == FLOAT
        };
        roles.map(is_one).collect()
    }

    /// The type of each sum and each mean of vectors (COLL-71).
    fn vectors(&self) -> HashMap<usize, Vector> {
        let roles = self.scoped.roles.iter().enumerate();
        let vectors = roles.filter_map(|(id, role)| match role {
            Role::Operation { of, .. } if of.is_aggregate() => {
                Some((id, self.types.vector(self.typ(id))?))
            }
            _ => None,
        });
        vectors.collect()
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

    /// The `sum` whose type is not known, or none that has a sum over nothing.
    fn unsure_sums(&self) -> HashSet<usize> {
        let is_a_sum = |role: &Role| {
            matches!(
                role,
                Role::Operation {
                    of: Operation::Sum,
                    ..
                }
            )
        };
        let mut sums = self.scoped.all(is_a_sum);
        sums.retain(|&id| {
            let of = self.types.now(self.typ(id));
            of != INT && of != FLOAT && self.types.vector(of).is_none()
        });
        sums.into_iter().collect()
    }

    fn unsure_loops(&mut self) -> HashSet<usize> {
        let mut loops = self.scoped.all(|role| matches!(role, Role::ForEach { .. }));
        loops.retain(|&id| self.types.has_hole(self.typ(id)));
        loops.into_iter().collect()
    }

    /// What the engine takes from the checker, once the outputs have these types; and what it needs `there`,
    /// on the GPU.
    fn checked(mut self, outputs: &[Option<Declared>], there: Typed) -> Checked {
        let (held, held_on_the_gpu) = match self.scoped.versions {
            true => self.held_types(),
            false => Default::default(),
        };
        let element = |of: &Option<Declared>| of.as_ref().map_or(Element::Other, Element::of);
        Checked {
            findings: self.findings(),
            unstated: self.unstated,
            open: self.open,
            typed: Typed {
                floats: self.floats(),
                vectors: self.vectors(),
                fixed: self.instances(),
                units: self.each_of_units(),
                ..there
            },
            elements: outputs.iter().map(element).collect(),
            held,
            held_on_the_gpu,
            seen: None,
        }
    }
}
