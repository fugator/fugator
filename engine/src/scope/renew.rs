//! `reset-when`, `every-when`, `every`, `pulse-every` and `(entered?)` (`42-reset-when`,
//! `44-every-when`, `46-entered`): RESET-01, EVERY-01, EVERY-03, EVERY-14, ENTER-09, DEFOP-34.
//!
//! The reason to stop here, which #373 asks: [`RENEWED`], what the checker reports in a
//! `reset-when` or `every-when` not written as one, in the arguments of a call of `(entered?)` or
//! `pulse-every` that takes fewer, in an `every` without a body, and in which line a finding
//! stands where such a form spans two.

use super::{Context, FN_FINDINGS, Role, Step, Walk, finding};
use crate::check::RENEWED;
use crate::leaf::{self, Kind};
use crate::part;

impl<'t, 'a> Walk<'t, 'a> {
    /// `reset-when` and `every-when` have a condition and a body (RESET-01, EVERY-01, FORM-01).
    pub(super) fn renewing_form(
        &mut self,
        node: usize,
        head: &str,
        children: &[usize],
        context: Context,
    ) {
        let [_, condition, body @ ..] = children else {
            return self.malformed(node, "E-FORM-03", &children[1..]);
        };
        let (condition, body) = (*condition, body.to_vec());
        if body.is_empty() {
            return self.malformed(node, "E-FORM-03", &children[1..]);
        }
        let every = head == "every-when";
        self.out.roles[node] = if every {
            let one_line = self.all_in_line(node, children);
            self.state_in_a_start(node, self.starts.len(), one_line);
            self.state_in_a_fn(node, self.fns.len(), one_line);
            Role::EveryWhen {
                condition,
                body: body.clone(),
                branch: context.branch,
            }
        } else {
            Role::ResetWhen {
                condition,
                body: body.clone(),
            }
        };
        let inside = Context {
            reader: if every { Some(node) } else { context.reader },
            ..context
        };
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        self.steps.push(Step::Enter(condition, context));
    }

    /// `(every n k)` is `(every-when (pulse-every n) k)`, the body at its written places and the
    /// beat at the place of `n` (REWRITE-01, REWRITE-02).
    pub(super) fn every_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let [_, count, body @ ..] = children else {
            self.unstated(RENEWED);
            self.malformed(node, "E-FORM-03", &children[1..]);
            return Ok(());
        };
        if body.is_empty() {
            // FORM-01 speaks of the core forms, and `every` is none.
            self.unstated(RENEWED);
            self.malformed(node, "E-FORM-03", &children[1..]);
            return Ok(());
        }
        let count = *count;
        let n = self.counted(count)?;
        let one_line = self.all_in_line(node, children);
        self.out.roles[count] = Role::Pulse(n);
        self.out.roles[node] = Role::EveryWhen {
            condition: count,
            body: body.to_vec(),
            branch: context.branch,
        };
        // Its run is state (EVERY-03), and so is the count of its beat (EVERY-14).
        self.state_in_a_start(node, self.starts.len(), one_line);
        self.state_in_a_start(count, self.starts.len(), one_line);
        // The two places in each `fn` around it (FN-02, PURE-09).
        self.state_in_a_fn(node, self.fns.len(), one_line);
        self.state_in_a_fn(count, self.fns.len(), one_line);
        let inside = Context {
            reader: Some(node),
            ..context
        };
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        self.steps.push(Step::Leave(count));
        Ok(())
    }

    /// The `n` of a `pulse-every`: an `Int` of at least 1 in the text. What else it may be, the
    /// question NR-88 asks.
    fn counted(&self, node: usize) -> Result<u32, &'static str> {
        self.leaf(node)
            .filter(|text| leaf::kind(text) == Kind::Number)
            .and_then(|text| text.parse::<i32>().ok())
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n >= 1)
            .ok_or(part::PULSE_COUNT)
    }

    /// `(pulse-every n)` takes `n`, and `:phase`, which is the library's (EVERY-14).
    pub(super) fn pulse_call(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        match children {
            [_, count] => {
                let n = self.counted(*count)?;
                self.out.roles[node] = Role::Pulse(n);
                self.out.order.push(node);
                let one_line = self.all_in_line(node, children);
                self.state_in_a_start(node, self.starts.len(), one_line);
                self.state_in_a_fn(node, self.fns.len(), one_line);
                Ok(())
            }
            [_, _, phase, _] if self.leaf(*phase) == Some(":phase") => Err(part::LIBRARY),
            _ => {
                // What such a call counts, no rule says, so it is state nowhere.
                if !self.starts.is_empty() || !self.fns.is_empty() {
                    self.unstated(RENEWED);
                }
                self.misused(node, children, context);
                Ok(())
            }
        }
    }

    /// `(entered?)` takes no argument (ENTER-01, DEFOP-34). In a branch of a start value it is
    /// state of its own (ENTER-09).
    pub(super) fn entered_call(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        if children.len() > 1 {
            self.misused(node, children, context);
            return Ok(());
        }
        self.out.roles[node] = Role::Entered {
            branch: context.branch,
            reader: context.reader,
        };
        self.out.order.push(node);
        // The starts and the `fn` that the branch stands in. A `fn` in a branch reads the
        // bit of that branch, which is state of a `fn` around the branch (FN-02).
        let inside = |places: &[usize], branch: Option<usize>| {
            branch.map_or(0, |branch| places.partition_point(|&p| p < branch))
        };
        let places = inside(&self.starts, context.branch);
        if inside(&self.starts, context.through) != places {
            self.unstated(FN_FINDINGS);
        }
        let one_line = self.all_in_line(node, children);
        self.state_in_a_start(node, places, one_line);
        self.state_in_a_fn(node, inside(&self.fns, context.through), one_line);
        Ok(())
    }

    /// A call of a built-in value or function with arguments it does not take: `E-AUFRUF-01`.
    /// What the checker reports in arguments that are more than values, no rule says.
    fn misused(&mut self, node: usize, children: &[usize], context: Context) {
        let plain = children[1..].iter().all(|&item| {
            self.leaf(item).is_some_and(|text| {
                matches!(
                    leaf::kind(text),
                    Kind::Bool | Kind::Number | Kind::String | Kind::Keyword
                )
            })
        });
        if !plain || !self.all_in_line(node, children) || context.under_prev {
            self.unstated(RENEWED);
        }
        self.out.roles[node] = Role::Misused;
        self.out.order.push(node);
        self.out
            .findings
            .push(finding("E-AUFRUF-01", self.line(node)));
    }

    /// A form not written as one. No rule says what the checker reports under it, so only where
    /// it holds nothing, or a `Bool`, is there nothing it could report.
    fn malformed(&mut self, node: usize, code: &str, items: &[usize]) {
        self.broken(node, code);
        let plain = items.len() <= 1
            && items.iter().all(|&item| {
                self.leaf(item)
                    .is_some_and(|text| leaf::kind(text) == Kind::Bool)
            });
        if !plain || !self.all_in_line(node, items) {
            self.unstated(RENEWED);
        }
    }
}
