//! `fn` (`50-fn`): the form and its parameters (FN-01, FN-07).

use std::collections::{HashMap, HashSet};

use super::{Binding, Context, Frame, Role, Scoped, Step, Walk};
use crate::leaf::{self, Kind};
use crate::read::apart;
use crate::{module, part};

/// For each `fn` the expressions of the names from outside that it reads: where one of them has no value, it has none.
/// So also one that only a `prev` in it looks back at, unless it is bound later and not visible there (FN-03).
pub(super) fn captures(scoped: &Scoped) -> HashMap<usize, Vec<usize>> {
    let read = scoped.uses.iter().filter(|used| !used.forward);
    let read = read.map(|used| (used.node, scoped.bindings[used.binding].expression));
    let mut read: Vec<(usize, usize)> = read.collect();
    read.sort_unstable();
    let functions = scoped
        .all(|role| matches!(role, Role::Fn { .. }))
        .into_iter();
    let captured = |function: usize| {
        let inside = function..scoped.ends[function];
        let first = read.partition_point(|&(node, _)| node < inside.start);
        let here = read[first..]
            .iter()
            .take_while(|&&(node, _)| inside.contains(&node));
        let mut met = HashSet::new();
        let outside = here.map(|&(_, expression)| expression);
        let outside =
            outside.filter(|expression| !inside.contains(expression) && met.insert(*expression));
        (function, outside.collect())
    };
    functions.map(captured).collect()
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(fn [name …] body…)` (FN-01): the parameters are names of the innermost level.
    pub(super) fn function_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, vector, body @ ..] if !body.is_empty() => self
                .square(*vector)
                .map(|entries| (entries.to_vec(), body.to_vec())),
            _ => None,
        };
        let is_param = |&k: &usize| self.tree.is_name_or_blank(k);
        let parts = parts.filter(|(params, _)| params.iter().all(is_param));
        let Some((params, body)) = parts else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        for &param in &params {
            self.out.roles[param] = Role::Arg;
            self.out.order.push(param);
        }
        match context.owner {
            Some(owner) => self.out.functions.push((node, owner)),
            None if context.is_for_nobody => self.out.functions_of_nobody.push(node),
            None => {}
        }
        let frame = self.frames.len();
        // FN-07.
        let names = self.parameters(node, &params, body[0], frame);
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
            shows_its_cell: false,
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
    /// EACH-40), also where a vector that takes a pair apart has it: those bind in the body that begins here. The model
    /// misses one of two where only one of them stands in such a vector and the program defines the name too.
    pub(super) fn parameters(
        &mut self,
        form: usize,
        params: &[usize],
        body: usize,
        frame: usize,
    ) -> Vec<usize> {
        let mut names = Vec::new();
        let mut before = [HashSet::new(), HashSet::new()];
        let tree = self.tree;
        for (&param, given) in params.iter().zip(tree.names_given(params, body)) {
            // _ binds nothing (LET-09, DEFOP-36).
            if self.leaf(param).map(leaf::kind) != Some(Kind::Blank) {
                names.push(self.bind(form, param, param, frame));
            }
            let is_a_pair = self.leaf(param).is_some_and(apart::is_a_pair);
            for name in &given {
                let is_there = |side: bool| before[usize::from(side)].contains(name);
                if is_there(is_a_pair) || is_there(!is_a_pair) {
                    self.found("E-NAME-02", self.line(param));
                }
                if !is_there(is_a_pair) && is_there(!is_a_pair) && module::written(name) != *name {
                    self.unstated_at(param, part::FAULT);
                }
            }
            before[usize::from(is_a_pair)].extend(given);
        }
        names
    }
}
