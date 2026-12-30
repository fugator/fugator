//! The types of the operators with state (`83-state-operators`) and of `delay` (NATIVE-06), and what is wrong with one over a
//! raster.

use super::types::{ANY, BOOL, DURATION, FLOAT, INT, Left, Name, SHOW_TIME, Shape, Type, Types};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::scope::{Common, Kinds};
use crate::stateful::Stateful;

impl Checker<'_, '_> {
    /// A call of an operator with state, whose arguments are these.
    pub(super) fn stateful(&mut self, id: usize, of: Stateful, args: &[usize]) -> Type {
        let given = self.given(args);
        match of {
            Stateful::Rising | Stateful::Falling | Stateful::Became => {
                self.per_texel_of(BOOL, BOOL, &given, id)
            }
            Stateful::PulseRate => self.per_texel_of(FLOAT, BOOL, &given, id),
            // Over a raster it is lifted, which STATE-07 reports.
            Stateful::TimeTrue => match self.types.shape(given[0].0) {
                Shape::Raster(_) => self.per_texel_of(BOOL, DURATION, &given, id),
                _ => {
                    self.are(&[BOOL], &given);
                    DURATION
                }
            },
            Stateful::TimeScaled => {
                self.are(&[FLOAT], &given);
                SHOW_TIME
            }
            Stateful::First => BOOL,
            Stateful::SinceEnter => DURATION,
            Stateful::Changed => {
                self.keeps(id, &[], &given);
                BOOL
            }
            Stateful::Debounce => self.keeps(id, &[FLOAT], &given),
            Stateful::Delay => self.keeps(id, &[FLOAT, FLOAT], &given),
            Stateful::History => {
                let kept = self.keeps(id, &[INT], &given);
                self.types.list(kept)
            }
            Stateful::Smooth => self.smoothed(id, &given),
            Stateful::Gather => {
                let element = self.types.left(self.line(id), Left::Call);
                let events = self.types.made(Name::Events, &[element]);
                let fit = self.are(&[BOOL, events], &given);
                let known = if fit[1] { element } else { ANY };
                self.soon(Later::NoFunction {
                    of: known,
                    node: id,
                });
                self.types.list(known)
            }
            Stateful::Added | Stateful::Removed => self.compared(id, &given),
        }
    }

    /// What it gives where its arguments do not fit in number: what its rule says whatever they are (TYPE-30).
    pub(super) fn of_a_wrong_stateful(&mut self, of: Stateful) -> Type {
        match of {
            Stateful::Rising
            | Stateful::Falling
            | Stateful::Changed
            | Stateful::Became
            | Stateful::First
            | Stateful::PulseRate => BOOL,
            Stateful::TimeTrue | Stateful::SinceEnter => DURATION,
            Stateful::TimeScaled => SHOW_TIME,
            Stateful::Smooth | Stateful::Debounce | Stateful::Delay => ANY,
            Stateful::History | Stateful::Gather | Stateful::Added | Stateful::Removed => {
                self.types.list(ANY)
            }
        }
    }

    /// Each value has the type that is wanted at its place; for each whether it has.
    fn are(&mut self, want: &[Type], given: &[(Type, usize)]) -> Vec<bool> {
        let each = want.iter().zip(given);
        each.map(|(&want, &(got, node))| self.expect(want, got, node, MISFIT))
            .collect()
    }

    /// One that takes a value of a texel type and gives one, for each texel where it gets a raster (RASTER-30).
    pub(super) fn per_texel_of(
        &mut self,
        want: Type,
        out: Type,
        given: &[(Type, usize)],
        id: usize,
    ) -> Type {
        let seen = self.seen_as_texels(given);
        self.are(&[want], &seen);
        self.per_texel(out, given, id)
    }

    /// One that keeps its first value, whatever type that has, but no function (STATE-06, STATE-28, FN-27); behind it stand
    /// values of these types. The type of what it keeps.
    fn keeps(&mut self, id: usize, behind: &[Type], given: &[(Type, usize)]) -> Type {
        let of = self.types.left(self.line(id), Left::Call);
        let mut want = vec![of];
        want.extend(behind);
        let known = if self.are(&want, given)[0] { of } else { ANY };
        self.soon(Later::Kept {
            of: known,
            node: id,
        });
        known
    }

    /// `(smooth x t)`: a value of a type that has `Lerp` (STATE-24).
    fn smoothed(&mut self, id: usize, given: &[(Type, usize)]) -> Type {
        let of = self.types.left(self.line(id), Left::Call);
        let known = if self.are(&[of, FLOAT], given)[0] {
            of
        } else {
            ANY
        };
        self.soon(Later::NoFunction {
            of: known,
            node: id,
        });
        self.soon(Later::Needs {
            interface: self.scoped.common(Common::Lerp),
            of: known,
            node: id,
        });
        known
    }

    /// `(added xs :key f)` and `(removed xs :key f)`: two lists of one type, and what `f` gives is a key (STATE-16).
    fn compared(&mut self, id: usize, given: &[(Type, usize)]) -> Type {
        let line = self.line(id);
        let element = self.types.left(line, Left::Call);
        let key = self.types.left(line, Left::Call);
        let (list, function) = (
            self.types.list(element),
            self.types.function(&[element], key),
        );
        let fit = self.are(&[list, function], given);
        let known = if fit[0] && fit[1] { element } else { ANY };
        let known_key = if fit[1] { key } else { ANY };
        for of in [known, known_key] {
            self.soon(Later::NoFunction { of, node: id });
        }
        self.soon(Later::Key { of: key, node: id });
        self.types.list(known)
    }

    /// A value that is kept for a later tick is no function.
    pub(super) fn kept(&mut self, of: Type, node: usize) {
        if self.types.is_function(of) {
            self.report("E-FUNKTION-02", self.line(node));
            self.give_up(&[of]);
        }
    }

    /// No operator with state is lifted (STATE-07, GPU-31).
    pub(super) fn state_over_a_raster(&mut self) {
        let roles = self.scoped.roles.iter().enumerate();
        let over = roles.filter(|(_, role)| {
            let of = role.stateful();
            of.is_some_and(|of| {
                matches!(
                    of,
                    Stateful::Rising
                        | Stateful::Falling
                        | Stateful::TimeTrue
                        | Stateful::Changed
                        | Stateful::Debounce
                )
            })
        });
        let over: Vec<usize> = over.map(|(id, _)| id).collect();
        for id in over {
            let first = self.tree.children(id).get(1).copied();
            let Some(first) = first.filter(|&first| self.of[first].is_some()) else {
                continue;
            };
            let compares = matches!(
                self.scoped.roles[id].stateful(),
                Some(Stateful::Changed | Stateful::Debounce)
            );
            if self.over(first).is_some() || compares && self.holds_one_on_the_gpu(first) {
                self.found_there("E-LIFT-02", self.line(id));
            }
        }
    }

    /// Whether what stands here is a pool on the GPU, or holds one or a raster (STATE-41). Where a pool in it lies its type
    /// does not say: it is where all pools of the program lie, and where these lie apart, the model stops. Where a hole may
    /// bring it, nobody knows (FIND-17).
    fn holds_one_on_the_gpu(&mut self, node: usize) -> bool {
        let of = self.typ(node);
        if self.types.name(of) == Some(Name::Pool) {
            return self.kind_of_the_pool(node) == Some(Kinds::GPU_POOL);
        }
        let is_a_raster = |types: &Types, of| matches!(types.shape(of), Shape::Raster(_));
        if self.any_within(of, |_| true, is_a_raster) {
            return true;
        }
        let is_a_pool = |types: &Types, of| types.name(of) == Some(Name::Pool);
        self.any_within(of, |_| true, is_a_pool)
            && !(self.makes_a_pool() && self.arriving_at(node).is_from_a_hole())
            && self.are_all_pools_on_the_gpu(node)
    }
}
