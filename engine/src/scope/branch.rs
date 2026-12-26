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
            ..self.in_a_step(branch)
        }
    }

    /// The context that this step of a `sequence`, or this branch in one, is in this one: there state begins anew
    /// with each entry (STEP-18).
    pub(super) fn in_a_step(self, place: usize) -> Context {
        Context {
            is_in_a_branch: true,
            is_in_an_own_branch: true,
            ..self.inside(place)
        }
    }

    /// The context in which a later case of a `cond` stands. It is no branch of the `if` before it, so an `(entered?)`
    /// in its condition reads the bit around the `cond` (COND-03); but it is computed only where the conditions before
    /// it are false, so it may rest like one (COND-04).
    fn in_a_later_case(self, freezes: bool) -> Context {
        Context {
            rests: self.rests || freezes,
            is_in_a_branch: true,
            ..self
        }
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// An `if` has its condition and two branches (IF-01); every one is read (IF-03).
    pub(super) fn condition_form(&mut self, node: usize, children: &[usize], context: Context) {
        let items = &children[1..];
        let &[condition, then, otherwise] = items else {
            self.found("E-FORM-02", self.line(node));
            // What stands behind its condition is a branch all the same.
            let contexts = items.iter().enumerate().map(|(k, &item)| match k {
                0 => (item, context),
                _ => (item, self.branch_of(node, item, context)),
            });
            return self.apart_in(node, &contexts.collect::<Vec<_>>());
        };
        self.out.roles[node] = Role::If {
            condition,
            then,
            otherwise,
        };
        self.steps.push(Step::Leave(node));
        if self.tree.goes_on(otherwise) {
            let context = context.in_a_later_case(self.out.sequences.freezes(node));
            self.steps.push(Step::Enter(otherwise, context));
        } else {
            self.branch(node, otherwise, context);
        }
        self.branch(node, then, context);
        self.steps.push(Step::Enter(condition, context));
    }

    /// Enters a branch of an `if` (ENTER-02).
    pub(super) fn branch(&mut self, form: usize, branch: usize, context: Context) {
        let context = self.branch_of(form, branch, context);
        self.steps.push(Step::Enter(branch, context));
    }

    /// The context that a branch of this form is, where the form stands in this one.
    pub(super) fn branch_of(&self, form: usize, branch: usize, context: Context) -> Context {
        match self.out.sequences.freezes(form) {
            true => context.in_a_branch(branch),
            false => context.in_a_step(branch),
        }
    }
}
