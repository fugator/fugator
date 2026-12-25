//! `fn` (`50-fn`): the form and its parameters (FN-01, FN-07).

use std::collections::HashSet;

use super::{Binding, Context, Frame, Role, Step, Walk};
use crate::leaf::{self, Kind};
use crate::part;

impl<'t, 'a> Walk<'t, 'a> {
    /// `(fn [name …] body…)` (FN-01): the parameters are names of the innermost level.
    pub(super) fn function_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, vector, body @ ..] if !body.is_empty() => self
                .square(*vector)
                .map(|entries| (entries.to_vec(), body.to_vec())),
            _ => None,
        };
        let is_param = |&k: &usize| self.tree.is_name_or_blank(k) || self.tree.takes_apart(k);
        let parts = parts.filter(|(params, _)| params.iter().all(is_param));
        let Some((params, body)) = parts else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        if params.iter().any(|&param| self.leaf(param).is_none()) {
            return self.is_lacking(node, part::TAKEN_APART);
        }
        for &param in &params {
            self.out.roles[param] = Role::Arg;
            self.out.order.push(param);
        }
        if let Some(owner) = context.owner {
            self.out.functions.push((node, owner));
        }
        let frame = self.frames.len();
        // FN-07.
        let names = self.parameters(node, &params, frame);
        self.out.roles[node] = Role::Fn {
            params,
            body: body.clone(),
            branch: context.branch,
            reader: context.reader,
        };
        self.frames.push(Frame {
            ready: usize::MAX,
            names,
        });
        let inside = Context {
            branch: None,
            reader: None,
            ..context
        };
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        self.steps.push(Step::FunctionDone);
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        self.steps.push(Step::Function(node));
    }

    /// Brings a name into sight that has its value from the start: a parameter, or a name in a
    /// pattern, which has what `reads` gives.
    pub(super) fn bind(&mut self, form: usize, leaf: usize, reads: usize, frame: usize) -> usize {
        let text = self.leaf(leaf).expect("a name");
        let binding = self.out.bindings.len();
        self.out.bindings.push(Binding {
            name: leaf,
            expression: leaf,
            reads,
            form,
            looked: false,
        });
        self.sight
            .entry(text)
            .or_default()
            .push((frame, 0, binding));
        if !self.has_an_option_nobody_knows(form) {
            self.is_bound(leaf, text);
        }
        binding
    }

    /// Brings names into sight that one form binds: the parameters of a `fn` or a `defop` (DEFOP-13), the
    /// binders of a `for-each`. Each later one of the same name has its finding (FN-07, DEFOP-10, IFACE-18,
    /// EACH-40).
    pub(super) fn parameters(&mut self, form: usize, params: &[usize], frame: usize) -> Vec<usize> {
        let mut names = Vec::new();
        let mut before = HashSet::new();
        for &param in params {
            let text = self.leaf(param).expect("a name or _");
            // _ binds nothing (LET-09, DEFOP-36).
            if leaf::kind(text) == Kind::Blank {
                continue;
            }
            names.push(self.bind(form, param, param, frame));
            if !before.insert(text) {
                self.found("E-NAME-02", self.line(param));
            }
        }
        names
    }
}
