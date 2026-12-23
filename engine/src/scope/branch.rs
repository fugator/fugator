//! `if` (`35-if`): the form and its two branches (FORM-01, IF-01).

use super::{Context, Role, Step, Walk};

impl Context {
    /// The context that this branch, or this body of a `for-each`, is in this one.
    pub(super) fn inside(self, place: usize) -> Context {
        Context {
            branch: Some(place),
            reader: None,
            through: Some(place),
            ..self
        }
    }

    /// The context that this branch is in this one: it may rest.
    pub(super) fn in_a_branch(self, branch: usize) -> Context {
        Context {
            rests: true,
            ..self.inside(branch)
        }
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// An `if` has its condition and two branches (IF-01); every one is read (IF-03).
    pub(super) fn condition_form(&mut self, node: usize, children: &[usize], context: Context) {
        let items = &children[1..];
        let &[condition, then, otherwise] = items else {
            return self.broken(node, "E-FORM-02", items, context);
        };
        self.out.roles[node] = Role::If {
            condition,
            then,
            otherwise,
        };
        self.steps.push(Step::Leave(node));
        self.branch(otherwise, context);
        self.branch(then, context);
        self.steps.push(Step::Enter(condition, context));
    }

    /// Enters a branch of an `if` (ENTER-02).
    pub(super) fn branch(&mut self, branch: usize, context: Context) {
        self.steps
            .push(Step::Enter(branch, context.in_a_branch(branch)));
    }
}
