//! `fn` (`50-fn`): the form, its parameters, and the state inside it (FN-01, FN-02, FN-07).
//!
//! The reasons to stop here: [`FN_FINDINGS`], what the checker reports on a `fn`, a `defop` or a
//! function value, or what it means, where no rule says so (#434); [`RECORD_FINDINGS`], a method
//! of an instance with two parameters of one name (#456).

use std::collections::HashMap;

use super::{
    Binding, CORE_FORMS, Context, Frame, NAMES, RECORD_FINDINGS, Role, Step, Walk, finding,
};
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item};

/// The reason to stop where no rule says what the checker reports on a `fn`, a `defop` or a
/// function value, or what it means.
pub(crate) const FN_FINDINGS: &str = "findings on fn and defop";

impl<'t, 'a> Walk<'t, 'a> {
    /// A call whose head a binding means: that of its value (FN-05, LET-08).
    pub(super) fn call_of_a_value(
        &mut self,
        node: usize,
        used: usize,
        children: &[usize],
        context: Context,
    ) {
        self.out.roles[node] = Role::Apply(used);
        self.children(node, &children[1..], context);
    }

    /// `(fn [name …] body…)` (FN-01): the parameters are names of the innermost level.
    pub(super) fn function_form(&mut self, node: usize, children: &[usize], context: Context) {
        let parts = match children {
            [_, vector, body @ ..] if !body.is_empty() => match &self.tree.nodes()[*vector].item {
                Item::Seq {
                    bracket: Bracket::Square,
                    children: entries,
                } if entries.iter().all(|&k| {
                    self.leaf(k)
                        .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank))
                }) =>
                {
                    Some((entries.clone(), body.to_vec()))
                }
                _ => None,
            },
            _ => None,
        };
        let Some((params, body)) = parts else {
            self.broken(node, "E-FORM-03");
            self.hidden(children);
            return;
        };
        for &param in &params {
            self.out.roles[param] = Role::Arg;
            self.out.order.push(param);
        }
        let frame = self.frames.len();
        // FN-07: each later parameter of a name has a finding.
        let names = self.parameters(node, &params, frame);
        self.out.roles[node] = Role::Fn {
            params,
            body: body.clone(),
            branch: context.branch,
            reader: context.reader,
        };
        self.frames.push(Frame {
            ready: usize::MAX,
            in_body: false,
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
    /// pattern, which has what `reads` gives. A core form is none (LET-10).
    pub(super) fn bind(&mut self, form: usize, leaf: usize, reads: usize, frame: usize) -> usize {
        let text = self.leaf(leaf).expect("a name");
        let binding = self.out.bindings.len();
        self.out.bindings.push(Binding {
            name: leaf,
            expression: leaf,
            reads,
            form,
            looked: false,
            outer: None,
            twice: None,
        });
        self.sight
            .entry(text)
            .or_default()
            .push((frame, 0, binding));
        if CORE_FORMS.contains(&text) {
            self.out
                .findings
                .push(finding("E-NAME-04", self.line(leaf)));
        }
        binding
    }

    /// Brings the parameters of a `fn` or a `defop` into sight (DEFOP-13).
    pub(super) fn parameters(&mut self, form: usize, params: &[usize], frame: usize) -> Vec<usize> {
        let mut names = Vec::new();
        let mut bound: HashMap<&str, (usize, u32)> = HashMap::new();
        let method = matches!(self.out.roles[form], Role::Defop(of) if self.out.defops[of].free);
        for &param in params {
            let text = self.leaf(param).expect("a name or _");
            // _ binds nothing (LET-09, DEFOP-36).
            if leaf::kind(text) == Kind::Blank {
                continue;
            }
            let binding = self.bind(form, param, param, frame);
            names.push(binding);
            match bound.get_mut(text) {
                None => {
                    bound.insert(text, (binding, 1));
                }
                // FN-07 and DEFOP-10 speak of a `fn` and a `defop`. That a method has the finding
                // too says IFACE-18, which the model of `spec-commit` does not have yet.
                Some((first, _)) if method => {
                    self.out.bindings[*first].twice = Some(binding);
                    self.out.bindings[binding].twice = Some(*first);
                    self.unstated(RECORD_FINDINGS);
                }
                // At the line of the later parameter.
                Some((first, count)) => {
                    let first = *first;
                    *count += 1;
                    if *count > 2 && self.tree.nodes()[form].written().starts_with("(defop") {
                        self.unstated(NAMES);
                    }
                    let found = finding("E-NAME-02", self.line(param));
                    if *count > 2 {
                        // FN-07 gives each later one its finding.
                        self.out.repeated.push(found);
                    } else {
                        self.out.findings.push(found);
                    }
                    // Which of the two a use means, no rule says.
                    self.out.bindings[first].twice = Some(binding);
                    self.out.bindings[binding].twice = Some(first);
                }
            }
        }
        names
    }

    /// A `fn` has no state of its own (FN-02): what arises at `node` has its finding, one for
    /// each of the `places` `fn` it arises in (PURE-09), and another for each of them that is the
    /// delegate of a `generate` (RASTER-14).
    pub(super) fn state_in_a_fn(&mut self, node: usize, places: usize, one_line: bool) {
        self.state_finding("E-REIN-01", node, places, one_line);
        if self.out.unstated.is_none() {
            self.state_finding("E-LIFT-02", node, self.delegates_around(places), one_line);
        }
    }
}
