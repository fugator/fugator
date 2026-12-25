//! What the text alone says of the GPU (`66-gpu`): which bodies are written to compute there (GPU-05), what a
//! call reaches (GPU-25), and which forms are none of a GPU body. Which calls compute there because they lift an
//! operator, and what lies there, the types say (`check/gpu.rs`).

use std::collections::HashSet;

use super::{Given, Kinds, Role, Scoped, Walk, source};
use crate::collection::Operation;
use crate::leaf::{self, Kind};
use crate::module;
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
            Role::Pool { kind, .. } => kind.on_the_gpu,
            Role::Miscalled {
                gives: Given::Pool { on_the_gpu, .. },
                ..
            } => *on_the_gpu,
            _ => false,
        };
        if self.out.roles.iter().any(is_there) {
            // Before the types are known, each `for-each` counts as if its body gave a value.
            let kinds = super::kinds(self.tree, &self.out, |_| true);
            self.out.in_written_bodies = self.out.inside(&self.out.written_bodies(&kinds));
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
            Given::Generic(of) => of.is_made_anew(),
            _ => matches!(gives, Given::Pool { .. } | Given::Picture),
        },
        Role::Text(of) => of.gives_a_list(),
        Role::Generic { of, .. } => of.is_made_anew(),
        Role::List(_) | Role::Empty(_) | Role::Pool { .. } | Role::Grain { .. } => true,
        _ => false,
    }
}

impl Scoped {
    /// The bodies on the GPU as the text writes them (GPU-05): what stands as the delegate of a `generate`, and
    /// what the body of a `for-each` over a pool there computes, and what stands in the slots of a drawing that
    /// compute for each vertex and each pixel (DRAW-31, DRAW-32, DRAW-59). Of each collection these are the kinds.
    pub(crate) fn written_bodies(&self, kinds: &[Kinds]) -> Vec<usize> {
        let mut written = Vec::new();
        for role in &self.roles {
            match role {
                Role::Generate { delegate, .. } => written.push(*delegate),
                Role::Draw(drawing) => written.extend(drawing.bodies()),
                Role::ForEach { pairs, body, .. }
                    if kinds[pairs[0].1].only() == Some(Kinds::GPU_POOL) =>
                {
                    written.extend(body);
                }
                _ => {}
            }
        }
        written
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

    /// Whether the node stands in a body that is written to compute on the GPU.
    pub(crate) fn is_in_a_written_body(&self, node: usize) -> bool {
        self.in_written_bodies.get(node) == Some(&true)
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
    pub(super) fn reached(&self, tree: &Tree<'_>, places: Vec<usize>) -> Vec<usize> {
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

    /// For each node whether an island other than `main` reaches it, or the declaration of a Control.
    pub(crate) fn in_other_islands(&self, tree: &Tree<'_>) -> Vec<bool> {
        let islands = self.all(|role| matches!(role, Role::Island | Role::Source(Some(_))));
        self.inside(&self.reached(tree, islands))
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
                | Role::Defop(_)
        );
        tree.head(node).filter(|_| !is_none)
    }

    /// Whether the library mixes values here, by an instance of `Lerp` for those of the program (IFACE-28, FADE-52).
    pub(crate) fn mixes(&self, tree: &Tree<'_>, node: usize) -> bool {
        let head = self.form_at(tree, node);
        matches!(head, Some("mix" | "lerp" | "smooth" | "xfade"))
    }

    /// Whether a `use` or a `module` stands here, though not on the top level, where it is like a hole (FIND-12). The
    /// model looks into it, too.
    pub(crate) fn is_a_nested_module(&self, tree: &Tree<'_>, node: usize) -> bool {
        matches!(self.roles[node], Role::Apart(_))
            && matches!(tree.head(node), Some("use" | "module"))
    }

    /// Whether one stands here in a form that can take what it gives for a list, or holds a form itself.
    pub(crate) fn is_a_module_in_a_form(&self, tree: &Tree<'_>, node: usize) -> bool {
        let around = tree.parent(node).and_then(|form| tree.head(form));
        self.is_a_nested_module(tree, node) && !matches!(around, Some("do" | "fn" | "prev"))
            || self.is_a_module_over_a_form(tree, node)
    }

    /// Whether one that holds a form stands here.
    pub(crate) fn is_a_module_over_a_form(&self, tree: &Tree<'_>, node: usize) -> bool {
        let mut parts = tree.children(node).iter();
        self.is_a_nested_module(tree, node)
            && parts.any(|&part| self.holds_one_like_a_form(tree, part))
    }

    /// Whether a bracket with a word of Fuga at its head stands in what is written at this node.
    pub(crate) fn holds_one_like_a_form(&self, tree: &Tree<'_>, node: usize) -> bool {
        (node..self.ends[node]).any(|node| is_like_a_form(tree, node))
    }

    /// Whether a word of Fuga stands at the head of a branch, or of a bracket in its pattern, or of a parameter,
    /// or in a type of a `defop`, or in a declaration that does not stand on the top level.
    /// The model takes these brackets for calls, and finds in a GPU body what such a call must not do there
    /// (GPU-29, GPU-36), although nothing calls it.
    pub(crate) fn has_a_bracket_like_a_form(&self, tree: &Tree<'_>) -> bool {
        let is_form = |node: usize| is_like_a_form(tree, node);
        let holds_one = |node: usize| self.holds_one_like_a_form(tree, node);
        let mut roles = self.roles.iter().enumerate();
        roles.any(|(id, role)| match role {
            Role::Branch { pattern, .. } => is_form(id) || holds_one(*pattern),
            // The type stands behind the name.
            Role::Param => tree.parent(id).is_some_and(|written| {
                let of = tree.call_of(written).and_then(|parts| parts.get(1));
                is_form(written) || of.is_some_and(|&of| holds_one(of))
            }),
            Role::Defop(_) => tree.children(id).get(4).is_some_and(|&of| holds_one(of)),
            Role::Hole { .. } => {
                let is_declared = |head| head == "Stored" || source::is_source(head);
                tree.head(id).is_some_and(is_declared) && holds_one(id)
            }
            _ => false,
        })
    }

    /// Whether something is done here as often as a value says, or until one holds, and the text gives
    /// neither that number nor a `:max` as a number. That it is an `Int`, the types say (GPU-69).
    pub(crate) fn is_an_endless_loop(&self, tree: &Tree<'_>, id: usize) -> bool {
        let Role::Operation { of, args, options } = &self.roles[id] else {
            return false;
        };
        if of.count().is_none() && *of != Operation::IterateUntil {
            return false;
        }
        let steps = of.count().and_then(|k| args.get(k)).copied();
        let mut bounds = steps.into_iter().chain(most(tree, options));
        !bounds.any(|k| {
            tree.leaf(k)
                .is_some_and(|text| leaf::kind(text) == Kind::Number)
        })
    }
}

/// The value after `:max` among these options.
pub(crate) fn most(tree: &Tree<'_>, options: &[(usize, usize)]) -> Option<usize> {
    let mut options = options.iter();
    let most = options.find(|&&(word, _)| tree.leaf(word) == Some(":max"));
    most.map(|&(_, value)| value)
}

/// Whether a word of Fuga with a small letter, or one that can raise, stands at the head of a bracket.
fn is_like_a_form(tree: &Tree<'_>, node: usize) -> bool {
    let is_one = |word: &str| {
        let is_given = word.starts_with(char::is_lowercase) && module::is_given(word);
        is_given || word == "raise" || word.ends_with('!')
    };
    tree.head(node).is_some_and(is_one)
}
