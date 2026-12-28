//! What the text alone says of the GPU (`66-gpu`): which bodies are written to compute there (GPU-05), what a
//! call reaches (GPU-25), and which forms are none of a GPU body. Which calls compute there because they lift an
//! operator, and what lies there, the types say (`check/gpu.rs`).

use std::collections::HashSet;

use super::collections::without_a_type;
use super::{Given, Kinds, Role, Scoped, Walk};
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::meant::not_chosen;
use crate::read::Tree;

/// A body that computes on the GPU, or one that such a body reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GpuBody {
    /// The `fn` or the `defop`, or an expression in the body of a `for-each`.
    pub(crate) node: usize,
    /// The line of the call in the GPU body through which it is reached: there stands what is
    /// wrong in it (GPU-23, GPU-25). None for the GPU body itself.
    pub(crate) line: Option<u32>,
}

impl Walk<'_, '_> {
    /// The bodies that compute on the GPU as the text writes them.
    pub(super) fn gpu_bodies(&mut self) {
        for role in &self.out.roles {
            if let Role::Generate { delegate, .. } = role {
                let node = self.out.behind_names(*delegate);
                self.out.delegates.insert(node);
            }
        }
        let is_there = |role: &Role| match role {
            Role::Generate { .. } => true,
            Role::Draw(drawing) => drawing.bodies().next().is_some(),
            Role::Pool { side, .. }
            | Role::Miscalled {
                gives: Given::Pool { side, .. },
                ..
            } => matches!(*side, Kinds::GPU_POOL | Kinds::EITHER_POOL),
            _ => false,
        };
        // Also without one: what a hole brings may be a pool, and a texture has its values there.
        let is_a_loop = |role: &Role| matches!(role, Role::ForEach { .. });
        if (self.out.roles.iter()).any(|role| is_there(role) || is_a_loop(role)) {
            // Before the types are known, each `for-each` counts as if its body gave a value.
            let kinds = super::kinds(self.tree, &self.out, |_| true);
            let sides = super::sides_of_pools(self.tree, &self.out, None);
            let without_a_type = without_a_type(self.tree, &self.out);
            let is_one = |of: Kinds| of.only() == Some(Kinds::GPU_POOL);
            // The model asks for the side only what has the type of a pool.
            let is_there = |pool: usize| match without_a_type[pool] {
                true => is_one(kinds[pool]),
                false => is_one(sides[pool]),
            };
            for role in &self.out.roles {
                let Role::ForEach { pairs, body, .. } = role else {
                    continue;
                };
                let pool = pairs[0].1;
                // The model takes what is appended to a hole for a list.
                let rests_on_a_hole = sides[pool] == Kinds::NONE;
                let is_elsewhere = sides[pool].only() == Some(Kinds::POOL)
                    || matches!(kinds[pool].only(), Some(Kinds::LIST | Kinds::SEQ))
                        && !rests_on_a_hole;
                if !is_there(pool) && !is_elsewhere {
                    let body = body[0]..self.out.ends[body[body.len() - 1]];
                    self.out.unsure_loops.push((pool, body));
                    if is_one(sides[pool]) {
                        self.out.missed_pools.insert(pool);
                    }
                }
            }
            self.out.may_be_on_the_gpu = self.out.inside(&self.out.written_bodies(is_there));
        }
        // An operator that is not chosen yet may make a GPU body of what it gets (FIND-17).
        let not_chosen = not_chosen(self.tree, &self.out);
        let is_given = |node: usize| {
            self.tree
                .parent(node)
                .is_some_and(|up| not_chosen.contains(&up))
        };
        let functions = self.out.roles.iter().enumerate();
        let functions = functions.filter(|(_, role)| matches!(role, Role::Fn { .. }));
        for node in functions
            .map(|(node, _)| node)
            .filter(|&node| is_given(node))
        {
            self.out
                .may_be_on_the_gpu
                .resize(self.out.roles.len(), false);
            self.out.may_be_on_the_gpu[node..self.out.ends[node]].fill(true);
        }
    }
}

/// Whether this makes a collection, and does not only go over one, or is a `paper-grain`, which makes a raster
/// (MATH-04).
pub(crate) fn makes_a_collection(role: &Role) -> bool {
    match role {
        Role::Operation { of, .. }
        | Role::Miscalled {
            gives: Given::Of(of),
            ..
        } => matches!(of, Operation::Append | Operation::IterateAll),
        _ if let Some(of) = role.stateful() => of.is_over_a_collection(),
        Role::Miscalled { gives, .. } => match gives {
            Given::Generic(of) => of.makes_a_collection(),
            _ => matches!(gives, Given::Pool { .. } | Given::Picture),
        },
        Role::Text(of) => of.gives_a_list(),
        Role::Generic { of, .. } => of.makes_a_collection(),
        Role::List(_) | Role::Empty(_) | Role::Pool { .. } | Role::Grain { .. } => true,
        _ => false,
    }
}

impl Scoped {
    /// The bodies on the GPU as the text writes them (GPU-05): what stands as the delegate of a `generate`, and
    /// what the body of a `for-each` over a pool there computes, and what stands in the slots of a drawing that
    /// compute for each vertex and each pixel (DRAW-31, DRAW-32, DRAW-59). Which collections are pools there says `is_there`.
    pub(crate) fn written_bodies(&self, is_there: impl Fn(usize) -> bool) -> Vec<usize> {
        let written = self.written_kernels(is_there).into_iter();
        written.map(|(_, body)| body).collect()
    }

    /// The same, each behind the call that it belongs to.
    pub(crate) fn written_kernels(&self, is_there: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
        let mut written = Vec::new();
        for (call, role) in self.roles.iter().enumerate() {
            let mut has = |body: usize| written.push((call, body));
            match role {
                Role::Generate { delegate, .. } => has(*delegate),
                Role::Draw(drawing) => drawing.bodies().for_each(has),
                Role::ForEach { pairs, body, .. } if is_there(pairs[0].1) => {
                    body.iter().copied().for_each(has);
                }
                _ => {}
            }
        }
        written
    }

    /// Whether a hole stands where the loop at this node takes the number of its steps, or the most of them.
    pub(crate) fn lacks_a_bound(&self, tree: &Tree<'_>, id: usize) -> bool {
        let is_a_hole = |k| matches!(tree.leaf(k).map(leaf::kind), Some(Kind::Blank));
        self.bounds_of(tree, id)
            .into_iter()
            .flatten()
            .any(is_a_hole)
    }

    /// The number of steps of the loop at this node, and what stands behind its `:max`; nothing at what is no loop.
    fn bounds_of(&self, tree: &Tree<'_>, id: usize) -> Option<Vec<usize>> {
        let Role::Operation { of, args, options } = &self.roles[id] else {
            return None;
        };
        if of.count().is_none() && *of != Operation::IterateUntil {
            return None;
        }
        let steps = of.count().and_then(|k| args.get(k)).copied();
        Some(steps.into_iter().chain(most(tree, options)).collect())
    }

    /// For each node whether it lies in one of these.
    pub(crate) fn inside(&self, places: &[usize]) -> Vec<bool> {
        let mut inside = vec![false; self.roles.len()];
        for &place in places {
            if !inside[place] {
                inside[place..self.ends[place]].fill(true);
            }
        }
        inside
    }

    /// Whether the node stands in a body that is written to compute on the GPU, or in a `fn` of which an operator that is
    /// not chosen yet may make one (FIND-17).
    pub(crate) fn may_be_in_a_gpu_body(&self, node: usize) -> bool {
        self.may_be_on_the_gpu.get(node) == Some(&true)
    }

    /// What the [`Scoped::unsure_loops`] around this node go over.
    pub(crate) fn unsure_loops_around(&self, node: usize) -> impl Iterator<Item = usize> {
        let loops = self.unsure_loops.iter();
        loops
            .filter(move |(_, body)| body.contains(&node))
            .map(|&(pool, _)| pool)
    }

    /// The bodies that what stands here calls, each with the line of the call: a `defop`, and a function that a
    /// name here stands for, which is a `fn` or the bare name of a `defop` (FN-05).
    pub(crate) fn called_from(&self, tree: &Tree<'_>, node: usize) -> Vec<GpuBody> {
        let mut found = Vec::new();
        let mut reaches = |defop: usize, line| {
            let of = &self.defops[defop];
            // Which method it is, only the types say (`check/ways.rs`).
            if of.method.is_none() {
                found.push(GpuBody {
                    node: of.node,
                    line,
                });
            }
        };
        let mut functions = Vec::new();
        for id in node..self.ends[node] {
            let line = Some(tree.nodes()[id].line);
            match self.roles[id] {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => reaches(defop, line),
                Role::Name(used) | Role::Apply(used) => {
                    let line = Some(tree.nodes()[self.uses[used].node].line);
                    let of = self.behind_a_use(used);
                    match self.roles[of] {
                        Role::Fn { .. } => functions.push(GpuBody { node: of, line }),
                        Role::Bare { defop, .. } => reaches(defop, line),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        found.extend(functions);
        found
    }

    /// These places, and the bodies that something in them calls, also through others.
    pub(crate) fn reached(&self, tree: &Tree<'_>, places: Vec<usize>) -> Vec<usize> {
        let mut found = places;
        let mut seen: HashSet<usize> = found.iter().copied().collect();
        let mut next = 0;
        while let Some(&place) = found.get(next) {
            next += 1;
            let callees = self.called_from(tree, place).into_iter();
            let callees = callees.map(|body| body.node);
            found.extend(callees.filter(|&callee| seen.insert(callee)));
        }
        found
    }

    /// The head of a call that the checker reads as a form of the language, where it is written as one.
    pub(crate) fn form_at<'a>(&self, tree: &Tree<'a>, node: usize) -> Option<&'a str> {
        let is_none = matches!(
            self.roles[node],
            Role::Other
                | Role::Apart(_)
                | Role::Hole { .. }
                | Role::Apply(_)
                | Role::Call { .. }
                | Role::Record { .. }
                | Role::Case { .. }
                | Role::Definition
                | Role::Defop(_)
                | Role::Branch { .. }
                | Role::Group { .. }
                | Role::Line(_)
                | Role::Pattern { .. }
        );
        tree.head(node).filter(|_| !is_none)
    }

    /// Whether the library mixes values here, by an instance of `Lerp` for those of the program (IFACE-28, FADE-52).
    pub(crate) fn mixes(&self, tree: &Tree<'_>, node: usize) -> bool {
        let head = self.form_at(tree, node);
        matches!(head, Some("mix" | "lerp" | "smooth" | "xfade"))
    }

    /// Whether something is done here as often as a value says, or until one holds, and the text gives
    /// neither that number nor a `:max` as a number, nor a hole where one of them will stand. That it is an `Int`, the types say (GPU-69).
    pub(crate) fn is_an_endless_loop(&self, tree: &Tree<'_>, id: usize) -> bool {
        let is_given = |k| {
            let kind = tree.leaf(k).map(leaf::kind);
            matches!(kind, Some(Kind::Number | Kind::Blank))
        };
        let bounds = self.bounds_of(tree, id);
        bounds.is_some_and(|bounds| !bounds.into_iter().any(is_given))
    }
}

/// The value after `:max` among these options.
pub(crate) fn most(tree: &Tree<'_>, options: &[(usize, usize)]) -> Option<usize> {
    let mut options = options.iter();
    let most = options.find(|&&(word, _)| tree.leaf(word) == Some(":max"));
    most.map(|&(_, value)| value)
}
