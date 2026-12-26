//! What the calls of the library with named arguments say: `noise2`, `noise3`, `fbm` and `paper-grain`
//! (`78-math`), `pose` and `project` (`79-poses`); and `pi` and `tau`. The other names are called like an operator.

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
        let words: &[&str] = match of {
            Noise::Sum => &[":seed", ":octaves"],
            Noise::Two | Noise::Three => &[":seed"],
        };
        let head = |named: &[bool]| Head::Noise {
            of,
            seed: named[0],
            octaves: named.get(1) == Some(&true),
        };
        self.named_call(node, 1, words, head, &children[1..], context);
    }

    /// `(pose :pos p :rot q :scale s)` (POSE-06) or `(project p e :camera c)` (POSE-15).
    pub(super) fn pose_call(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        let given = &children[1..];
        if head == "pose" {
            let head = |named: &[bool]| Head::Pose {
                pos: named[0],
                rot: named[1],
                scale: named[2],
            };
            self.named_call(node, 0, &[":pos", ":rot", ":scale"], head, given, context);
        } else {
            let head = |named: &[bool]| Head::Project { camera: named[0] };
            self.named_call(node, 2, &[":camera"], head, given, context);
        }
    }

    /// A call with so many arguments by place and after them some of those with these names, each at most once.
    /// The head says which of the names stand there.
    fn named_call(
        &mut self,
        node: usize,
        places: usize,
        words: &[&str],
        head: impl Fn(&[bool]) -> Head,
        given: &[usize],
        context: Context,
    ) {
        let mut named = vec![None; words.len()];
        let parts = self.tree.options_apart(given).and_then(|(args, options)| {
            for (word, value) in options {
                let word = self.leaf(word)?;
                named[words.iter().position(|&other| other == word)?] = Some(value);
            }
            (args.len() == places).then_some(args)
        });
        let fits = parts.is_some();
        let args: Vec<usize> = match parts {
            Some(args) => args
                .into_iter()
                .chain(named.iter().copied().flatten())
                .collect(),
            None => {
                named.fill(None);
                let args = given.iter().filter(|&&k| self.keyword(k).is_none());
                args.copied().collect()
            }
        };
        let named: Vec<bool> = named.iter().map(Option::is_some).collect();
        self.children(node, &args, context);
        self.out.roles[node] = Role::Named {
            op: Op::Library(head(&named)),
            fits,
            args,
        };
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
