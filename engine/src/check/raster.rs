//! Rasters (`67-rasters`) and what comes back from the GPU (`66-gpu`): no rule gives the forms of
//! rasters a signature. So the checker gives them a type that fits every type and fixes none, and what
//! is open in the type of what stands in them nothing else fixes; where a raster stands among values
//! whose types must fit together, it cannot say whether they do (box `raster-signatures`).

use super::types::{ANY, INT, Name, RASTER, Type};
use super::waiting::Later;
use super::{Checker, Step};
use crate::calls;
use crate::library::Vector;
use crate::scope::{Declared, Dimensions, Role, Scoped, Target, Texel};

/// The box of the model.
pub(super) const SIGNATURES: &str = "raster-signatures";

/// The reason to stop where a program computes with the values of the GPU.
const COMPUTED: &str = "types of rasters";

/// What the text shows of a raster: its dimensions and its texels, as far as it does.
type Seen = (Option<Dimensions>, Option<Texel>);

/// The type of a value that a GPU body reads from outside of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FromOutside {
    /// One that a signature can name.
    Of(Declared),
    /// A list or a pool of vectors.
    Vectors(Vector),
}

/// Whether the program computes with rasters, or on the GPU.
pub(super) fn computes_on_the_gpu(scoped: &Scoped) -> bool {
    let is_there = |role: &Role| {
        matches!(role, Role::Prev { delay: Some(_), .. })
            || role.is_of_rasters() && !matches!(role, Role::Vector { .. })
    };
    !scoped.gpu_bodies.is_empty() || scoped.roles.iter().any(is_there)
}

impl Checker<'_, '_> {
    /// `rel`, `vox`, `size-of`, `generate`, `select`, `texel` and `sample`.
    pub(super) fn of_a_raster(&mut self, id: usize) -> Type {
        let args = self.args(id).iter();
        let types: Vec<Type> = args.map(|&arg| self.typ(arg)).collect();
        self.give_up(&types);
        match self.scoped.roles[id] {
            Role::Generate { .. } | Role::Select(_) => RASTER,
            _ => ANY,
        }
    }

    /// What a `readback` reads comes before its start value.
    pub(super) fn enter_readback(&mut self, id: usize) {
        let Role::Prev { target, start, .. } = self.scoped.roles[id] else {
            unreachable!("a readback")
        };
        self.steps.push(Step::Leave(id));
        self.steps.extend(start.map(Step::Enter));
        let args = self.args(id).iter().rev();
        for &arg in args.filter(|&&arg| Some(arg) != start) {
            self.steps.push(match target {
                Target::Name(used) if self.scoped.uses[used].node == arg => Step::Named(arg, used),
                _ => Step::Enter(arg),
            });
        }
    }

    /// The start value alone gives a `readback` its type, as that of a `prev` does (GPU-58, PREV-07).
    pub(super) fn leave_readback(&mut self, target: Target, start: Option<usize>) -> Type {
        let read = match target {
            Target::Name(used) => self.scoped.uses[used].node,
            Target::Expression(node) | Target::Unsaid(node) => node,
        };
        let read = self.typ(read);
        let Some(start) = start else {
            self.give_up(&[read]);
            return ANY;
        };
        let cell = self.typ(start);
        for v in self.types.open(cell) {
            if self.types.is_number(Type::Var(v)) {
                self.types.unify(Type::Var(v), INT); // PREV-08
            }
        }
        self.soon(Later::ReadBack { read, cell });
        cell
    }

    /// Of a pool a `readback` reads a list (GPU-71).
    pub(super) fn read_back(&mut self, read: Type, cell: Type) {
        if self.types.name(read) == Some(Name::Pool) {
            let element = self.types.args(read)[0];
            let list = self.types.list(element);
            self.types.unify(cell, list);
        }
        self.give_up(&[read, cell]);
    }

    /// Where a raster stands among values whose types must fit together, the checker cannot say whether
    /// they do, unless the text shows that all are rasters of the same dimensions and texels.
    pub(super) fn beside_unknown(&mut self) {
        let beside = std::mem::take(&mut self.beside);
        for nodes in beside.iter().filter(|nodes| nodes.len() > 1) {
            let shown: Vec<Option<Seen>> = nodes.iter().map(|&node| self.shown(node)).collect();
            let alike = shown.iter().all(|of| *of == shown[0]);
            let is_known = matches!(shown[0], Some((Some(_), Some(_))));
            if shown.iter().any(Option::is_some) && !(alike && is_known) {
                self.leave_open(SIGNATURES);
            }
        }
        self.beside = beside;
    }

    /// What the text shows of a raster here, or that it has the type of one. In what computes on the GPU each
    /// value lies there: only on the CPU is one a raster without a dimension (RASTER-03).
    fn shown(&mut self, node: usize) -> Option<Seen> {
        let dimensions = match self.scoped.shown_on_the_gpu(node) {
            Some(Dimensions::Zero) => match calls::runs_on_the_cpu(self.tree, self.scoped, node) {
                Ok(is_there) => is_there.then_some(Dimensions::Zero),
                Err(reason) => {
                    self.unstated.get_or_insert(reason);
                    None
                }
            },
            shown => shown,
        };
        match dimensions {
            Some(_) => Some((dimensions, self.scoped.shown_texel(node))),
            None => self.types.is_raster(self.typ(node)).then_some((None, None)),
        }
    }

    /// The findings on the GPU, and what a tick needs to know to compute there.
    pub(super) fn on_the_gpu(&mut self) {
        if computes_on_the_gpu(self.scoped) {
            self.leave_open(COMPUTED);
        }
    }
}
