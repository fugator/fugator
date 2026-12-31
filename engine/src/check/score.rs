//! The types of the functions of the library over clips and scores (`95-timeline`, SCORE-04 to SCORE-36).

use super::types::{ANY, DURATION, Left, Name, Type};
use super::waiting::Later;
use super::{Checker, MISFIT};
use crate::library::OverScores;
use crate::scope::{Common, Role, ScoreCall};

impl Checker<'_, '_> {
    /// A call that takes what it is called with: a variable in the type of an argument that does not fit says nothing.
    pub(super) fn over_scores(&mut self, id: usize, call: &ScoreCall) -> Type {
        let line = self.line(id);
        // What the clips carry, and what `play` gives.
        let fresh = [(); 2].map(|()| self.types.left(line, Left::Call));
        let mut known = fresh;
        let mut wants = self.wanted_by_scores(call.of, fresh);
        for &(word, _) in &call.options {
            wants.push(match call.of {
                OverScores::Play => fresh[1],
                OverScores::Clip if word == 0 => self.option(DURATION),
                _ => DURATION,
            });
        }
        let parts: Vec<usize> = call.parts().collect();
        // Before anything gives them a type.
        let in_each: Vec<_> = wants.iter().map(|&want| self.types.open(want)).collect();
        for ((want, open), part) in wants.into_iter().zip(in_each).zip(parts) {
            let want = match self.types.name(want) {
                Some(Name::List) => self.listed(self.types.args(want)[0], id),
                _ => want,
            };
            if !self.expect(want, self.typ(part), part, MISFIT) {
                for (known, variable) in known.iter_mut().zip(fresh) {
                    if open.iter().any(|&v| Type::Var(v) == variable) {
                        *known = ANY;
                    }
                }
            }
        }
        let [carried, given] = known;
        self.soon(Later::NoFunction {
            of: carried,
            node: id,
        });
        match call.of {
            OverScores::Play => {
                self.soon(Later::NoFunction {
                    of: given,
                    node: id,
                });
                self.also_needs(Common::Lerp, given, id);
                // SCORE-14.
                if self.layer_of_a_play(id).is_some() {
                    self.soon(Later::Lifted {
                        of: given,
                        node: id,
                    });
                }
            }
            // SCORE-21.
            OverScores::Record => self.also_needs(Common::Eq, carried, id),
            _ => {}
        }
        self.given_by_scores(call.of, known)
    }

    fn also_needs(&mut self, interface: Common, of: Type, node: usize) {
        self.soon(Later::Needs {
            interface: self.scoped.common(interface),
            of,
            node,
        });
    }

    /// The last expression of the `fn` that this `play` calls, where the text shows one, also behind a name.
    pub(super) fn layer_of_a_play(&self, id: usize) -> Option<usize> {
        let Role::OverScores(call) = &self.scoped.roles[id] else {
            return None;
        };
        let function = *call.args.get(2)?;
        let bound = self.scoped.expression_of(self.tree, function);
        match &self.scoped.roles[bound.unwrap_or(function)] {
            Role::Fn { body, .. } => body.last().copied(),
            _ => None,
        }
    }

    /// The types of what stands by its place, where the clips carry `a` and `play` gives `t`.
    fn wanted_by_scores(&mut self, of: OverScores, [a, t]: [Type; 2]) -> Vec<Type> {
        let types = &mut self.types;
        let score = types.made(Name::Score, &[a]);
        match of {
            OverScores::Clip => vec![a, DURATION],
            OverScores::Score => {
                let clip = types.made(Name::Clip, &[a]);
                vec![types.list(clip)]
            }
            OverScores::Clips => vec![score],
            OverScores::At => vec![score, DURATION],
            OverScores::Play => vec![score, DURATION, types.function(&[a, DURATION], t)],
            OverScores::Record => vec![score, DURATION, a],
            OverScores::Edit => {
                let edit = types.made(Name::Edit, &[a]);
                vec![score, types.list(edit)]
            }
        }
    }

    /// The type of what it gives.
    pub(super) fn given_by_scores(&mut self, of: OverScores, [a, t]: [Type; 2]) -> Type {
        match of {
            OverScores::Clip => self.types.made(Name::Clip, &[a]),
            OverScores::Clips => {
                let clip = self.types.made(Name::Clip, &[a]);
                self.types.list(clip)
            }
            OverScores::At => {
                let clip = self.types.made(Name::Clip, &[a]);
                self.option(clip)
            }
            OverScores::Play => t,
            OverScores::Score | OverScores::Record | OverScores::Edit => {
                self.types.made(Name::Score, &[a])
            }
        }
    }
}
