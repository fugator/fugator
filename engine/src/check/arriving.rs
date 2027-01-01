//! What may arrive at an expression in a program with a hole (FIND-17): what will stand in a hole, or a pool that the
//! program makes. It goes back from the expression to each one that its value may come from, through names, calls and
//! what a form gets.

use std::sync::Arc;

use super::Checker;
use super::types::{BOOL, FLOAT, INT, Name, STRING};
use crate::calls::Program;
use crate::meant::Meant;
use crate::scope::{Role, Scoped};

/// What may arrive somewhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Arriving {
    /// What will stand in a hole.
    pub(super) hole: bool,
    /// A pool that the program makes.
    pub(super) pool: bool,
    /// Nobody knows where a value comes from.
    pub(super) unknown: bool,
}

impl Arriving {
    /// Whether what will stand in a hole can arrive, also wherever nobody knows that.
    pub(super) fn is_from_a_hole(self) -> bool {
        self.hole || self.unknown
    }

    /// Whether nothing else can.
    pub(super) fn is_only_a_hole(self) -> bool {
        self.hole && !self.pool && !self.unknown
    }
}

/// Where the functions of the program go, once a way comes to one; before the types are settled as they say it now.
#[derive(Default)]
pub(super) struct Flow<'t, 'a> {
    program: Option<Program<'t, 'a>>,
    /// Whether the types are settled, and so what each call runs.
    pub(super) is_settled: bool,
}

impl<'t, 'a> Checker<'t, 'a> {
    /// What may arrive at this expression.
    pub(super) fn arriving_at(&mut self, node: usize) -> Arriving {
        let (tree, scoped) = (self.tree, self.scoped);
        let mut found = Arriving::default();
        let mut seen = vec![false; scoped.roles.len()];
        let mut todo = vec![node];
        while let Some(node) = todo.pop() {
            if std::mem::replace(&mut seen[node], true) || self.is_plain(node) {
                continue;
            }
            if scoped.is_known_by_nobody(tree, node) {
                found.hole = true;
                continue;
            }
            match scoped.form_at(tree, node) {
                Some("pool") => {
                    found.pool = true;
                    continue;
                }
                // A hole in `main` may become a `send` to it.
                Some("port") => {
                    found.unknown = true;
                    continue;
                }
                _ => {}
            }
            let parts = match (tree.leaf(node), &scoped.roles[node]) {
                (Some(_), _) => self.a_name_comes_from(node),
                (None, _)
                    if tree
                        .children(node)
                        .first()
                        .is_some_and(|&head| tree.is_blank(head)) =>
                {
                    found.hole = true;
                    continue;
                }
                (None, &Role::Apply(used)) => match self.program().given_by(node) {
                    // What it gives, says only the function, which nobody knows here.
                    given if given.is_empty() => {
                        self.program().sources_of(scoped.uses[used].binding)
                    }
                    // Its parameters lead to the arguments.
                    given => Some(given),
                },
                (None, _) => Some(self.handed_on(node)),
            };
            match parts {
                Some(parts) => todo.extend(parts),
                None => found.unknown = true,
            }
        }
        if !self.flow.is_settled {
            self.flow.program = None;
        }
        found
    }

    /// Whether the value here holds nothing that lies on a side.
    fn is_plain(&self, node: usize) -> bool {
        [INT, FLOAT, BOOL, STRING].contains(&self.types.now(self.typ(node)))
    }

    /// The expressions that the value of this leaf may come from; none where nobody knows all of them.
    fn a_name_comes_from(&mut self, node: usize) -> Option<Vec<usize>> {
        let scoped = self.scoped;
        let binding = match scoped.roles[node] {
            Role::Name(used) => scoped.uses[used].binding,
            Role::Bare { .. } => return None,
            _ => return Some(Vec::new()),
        };
        self.program().sources_of(binding)
    }

    /// The expressions in this one that may give its value, or bring what lies in it.
    fn handed_on(&mut self, node: usize) -> Vec<usize> {
        let (tree, scoped) = (self.tree, self.scoped);
        if let Role::Call { .. } = scoped.roles[node] {
            let given = self.program().given_by(node);
            if !given.is_empty() {
                return given;
            }
        }
        let parts = tree.children(node);
        let last = parts.last().copied().into_iter().collect();
        let is_a_pool = self.types.name(self.typ(node)) == Some(Name::Pool);
        match scoped.form_at(tree, node) {
            Some("let" | "fn" | "do" | "reset-when" | "every-when" | "every") => last,
            Some("if") => parts.iter().skip(2).copied().collect(),
            // What it matches comes through the names of a pattern.
            Some("match") => given_by(scoped, parts),
            // Its elements say nothing about where a pool lies.
            Some("for-each") => match &scoped.roles[node] {
                Role::ForEach { pairs, .. } if is_a_pool => vec![pairs[0].1],
                Role::ForEach { pairs, .. } => [pairs[0].1].into_iter().chain(last).collect(),
                _ => parts.to_vec(),
            },
            Some("filter" | "append") if is_a_pool => parts.get(1).copied().into_iter().collect(),
            // A clip of the track that it reads may give it as well (LINE-40).
            _ => tree.inside(node).collect(),
        }
    }

    fn program(&mut self) -> &mut Program<'t, 'a> {
        if self.flow.program.is_none() {
            let meant = match self.flow.is_settled {
                true => self.meant.clone(),
                false => Arc::new(Meant::new(self.tree, self.scoped, &self.method_calls())),
            };
            self.flow.program = Some(Program::new(self.tree, self.scoped, meant));
        }
        self.flow.program.as_mut().expect("it was just made")
    }
}

/// What the branches among these give.
fn given_by(scoped: &Scoped, parts: &[usize]) -> Vec<usize> {
    let given = parts.iter().filter_map(|&k| match scoped.roles[k] {
        Role::Branch { expression, .. } => Some(expression),
        _ => None,
    });
    given.collect()
}
