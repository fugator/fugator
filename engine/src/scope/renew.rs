//! `reset-when`, `every-when`, `every`, `pulse-every` and `(entered?)` (`42-reset-when`,
//! `44-every-when`, `46-entered`): RESET-01, EVERY-01, EVERY-14, EVERY-21, ENTER-01, DEFOP-34.

use crate::part::FAULT;

use super::{Context, Given, Role, Step, Walk};

impl<'t, 'a> Walk<'t, 'a> {
    /// `reset-when` and `every-when` have a condition and a body (RESET-01, EVERY-01, FORM-01).
    pub(super) fn renewing_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        let [_, condition, first, rest @ ..] = children else {
            return self.broken(node, "E-FORM-03", &children[1..], context);
        };
        let condition = *condition;
        let body: Vec<usize> = [first].into_iter().chain(rest).copied().collect();
        if head == "every-when" {
            return self.runs_slower(node, condition, body, context);
        }
        self.out.roles[node] = Role::ResetWhen {
            condition,
            body: body.clone(),
        };
        self.steps.push(Step::Leave(node));
        for &expression in [condition].iter().chain(&body).rev() {
            self.steps.push(Step::Enter(expression, context));
        }
    }

    fn runs_slower(&mut self, node: usize, condition: usize, body: Vec<usize>, context: Context) {
        let inside = Context {
            reader: Some(node),
            ..context
        };
        self.site(node, context);
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        self.steps.push(match self.out.roles[condition] {
            Role::Pulse { .. } => Step::Leave(condition),
            _ => Step::Enter(condition, context),
        });
        self.out.roles[node] = Role::EveryWhen {
            condition,
            body,
            branch: context.branch,
        };
    }

    /// `(every n k)` is `(every-when (pulse-every n) k)`, the body at its written places and the
    /// beat at the place of `n` (REWRITE-01, REWRITE-02).
    pub(super) fn every_form(&mut self, node: usize, children: &[usize], context: Context) {
        let items = &children[1..];
        let &[count, ref body @ ..] = items else {
            return self.broken(node, "E-FORM-03", items, context);
        };
        if body.is_empty() {
            return self.broken(node, "E-FORM-03", items, context);
        }
        let Some(n) = self.counted_or_to_come(count) else {
            return self.broken(node, "E-FORM-03", items, context);
        };
        if self.is_a_hole(count) {
            self.under_a_hole(count);
        }
        // Its run is state (EVERY-03), and so is the count of its beat (EVERY-14).
        self.out.roles[count] = Role::Pulse { every: n, first: 0 };
        self.site(count, context);
        self.runs_slower(node, count, body.to_vec(), context);
    }

    /// `(pulse-every n)`, or `(pulse-every n :phase k)` (EVERY-14, EVERY-23).
    pub(super) fn pulse_call(&mut self, node: usize, children: &[usize], context: Context) {
        let args = &children[1..];
        let counts = match *args {
            [count] => Some((self.counted_or_to_come(count), Some(0))),
            [count, word, phase] if self.leaf(word) == Some(":phase") => {
                let first = match self.is_to_come(phase) {
                    true => Some(0),
                    false => self.whole(phase),
                };
                Some((self.counted_or_to_come(count), first))
            }
            _ => None,
        };
        self.out.roles[node] = match counts {
            // Only what is left of the phase after whole rounds counts (EVERY-23).
            Some((Some(every), Some(phase))) => Role::Pulse {
                every,
                first: phase % every,
            },
            // EVERY-21 and EVERY-24: each of the two numbers is a finding of its own.
            Some((every, phase)) => {
                if every.is_none() && phase.is_none() {
                    self.found("E-FORM-03", self.line(node));
                }
                // To the model it counts all the same (#1097), and like a hole it has no state (FIND-12).
                if !self.fns.is_empty() || !self.starts.is_empty() || self.lies_in(node).is_some() {
                    self.unstated_at(node, FAULT);
                }
                return self.broken(node, "E-FORM-03", args, context);
            }
            None => Role::Miscalled {
                args: args.to_vec(),
                gives: Given::Bool,
                counts: true,
            },
        };
        self.site(node, context);
        self.children(node, args, context);
    }

    /// `(entered?)` takes no argument (ENTER-01, DEFOP-34).
    pub(super) fn entered_call(&mut self, node: usize, children: &[usize], context: Context) {
        let args = &children[1..];
        if !args.is_empty() {
            self.out.roles[node] = Role::Miscalled {
                args: args.to_vec(),
                gives: Given::Bool,
                counts: false,
            };
            return self.children(node, args, context);
        }
        self.out.roles[node] = Role::Entered {
            branch: context.branch,
            reader: context.reader,
        };
        self.out.order.push(node);
        self.site(node, context);
    }
}
