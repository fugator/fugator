//! What the calls of the library with named arguments say (`78-math`): `noise2`, `noise3`, `fbm` and
//! `paper-grain`; and `pi` and `tau`. The other names are called like an operator.

use super::{Context, Given, Role, Walk};
use crate::library::{Head, Noise, constant};
use crate::op::Op;

impl Walk<'_, '_> {
    /// `(noise2 p :seed s)`, `(noise3 p :seed s)` or `(fbm p :seed s :octaves n)` (MATH-30, MATH-38). One that
    /// does not fit is lifted like one that does (LIB-59).
    pub(super) fn noise_call(
        &mut self,
        node: usize,
        of: Noise,
        children: &[usize],
        context: Context,
    ) {
        let given = &children[1..];
        let parts = self.tree.options_apart(given).and_then(|(args, options)| {
            let &[place] = &args[..] else {
                return None;
            };
            let [mut seed, mut octaves] = [None; 2];
            for (word, value) in options {
                match (self.leaf(word), of) {
                    (Some(":seed"), _) => seed = Some(value),
                    (Some(":octaves"), Noise::Sum) => octaves = Some(value),
                    _ => return None,
                }
            }
            let head = Head::Noise {
                of,
                seed: seed.is_some(),
                octaves: octaves.is_some(),
            };
            let args = [place].into_iter().chain(seed).chain(octaves).collect();
            Some((Op::Library(head), args))
        });
        let (op, args) = match parts {
            Some((op, args)) => (Some(op), args),
            None => {
                let args = given.iter().filter(|&&k| self.keyword(k).is_none());
                (None, args.copied().collect::<Vec<usize>>())
            }
        };
        self.children(node, &args, context);
        self.out.roles[node] = Role::Named { op, args };
    }

    /// `(paper-grain picture k :scale s)` (MATH-49).
    pub(super) fn grain_call(&mut self, node: usize, children: &[usize], context: Context) {
        let given = &children[1..];
        let parts = self.tree.options_apart(given).and_then(|(args, options)| {
            let scale = match options[..] {
                [] => None,
                [(word, value)] if self.leaf(word) == Some(":scale") => Some(value),
                _ => return None,
            };
            match args[..] {
                [picture, strength] => Some((picture, strength, scale)),
                _ => None,
            }
        });
        let Some((picture, strength, scale)) = parts else {
            return self.called_wrong(node, given, Given::Picture, false, context);
        };
        self.out.roles[node] = Role::Grain {
            picture,
            strength,
            scale,
        };
        let args: Vec<usize> = [picture, strength].into_iter().chain(scale).collect();
        self.children(node, &args, context);
    }

    /// Whether this is `pi` or `tau` (MATH-07, MATH-08), also at the head of a field path.
    pub(super) fn is_constant(&mut self, node: usize, name: &str) -> bool {
        let of = constant(name);
        if let Some(x) = of {
            self.out.roles[node] = Role::Constant(x);
            self.out.order.push(node);
        }
        of.is_some()
    }
}
