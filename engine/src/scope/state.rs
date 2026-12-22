//! `prev` (`40-state`): what it looks back at, its start value, and the state inside a start
//! value (PREV-01, PREV-05, PREV-06, PREV-09, PURE-09).
//!
//! The reasons to stop here, which #362 asks:
//!
//! - [`CIRCLE_THROUGH_PREV`]: whether a circle through a start value, or through what a `prev`
//!   computes (not the bare name it looks back at), runs through a `prev` (CYCLE-01).
//! - [`FINDINGS_ON_PREV_AND_IF`]: in which line a finding stands, where an `if` or a `prev` and
//!   what stands in it begin in two lines.

use super::{Context, FN_FINDINGS, Role, Step, Target, Walk, finding};
use crate::check::{FINDINGS_ON_PREV_AND_IF, RENEWED};
use crate::leaf::{self, Kind};
use crate::part;
use crate::time::Moment;

/// The reason to stop where no rule says whether a circle runs through a `prev`.
pub(super) const CIRCLE_THROUGH_PREV: &str = "circle through prev";

/// The reason to stop where an `E-REIN-05` would be given more often than the engine counts.
pub(super) const MANY_FINDINGS: &str = "more findings than the engine counts";

/// How many `E-REIN-05` a program may have before the engine stops with [`MANY_FINDINGS`]: each
/// place has its finding (PURE-09), so their number can grow with the square of the depth. So many
/// take less than a megabyte.
pub(super) const MOST_IN_STARTS: usize = 10_000;

impl<'t, 'a> Walk<'t, 'a> {
    /// `(prev e start)` (PREV-01). With more than these, it is a rewrite (`40-state`).
    pub(super) fn state_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let (target, start) = match children {
            [_] => {
                self.broken(node, "E-FORM-03");
                return Ok(());
            }
            [_, target] => (*target, None),
            [_, target, start] => (*target, Some(*start)),
            _ => return Err(part::REWRITES),
        };
        let inside = Context {
            under_prev: true,
            ..context
        };
        let one_line = children.iter().all(|&k| self.line(k) == self.line(node));
        // A bare name or a field path is what the `prev` looks back at; anything else is an
        // expression without a name (PREV-02, PREV-05).
        let name = match self.leaf(target).map(|text| (text, leaf::kind(text))) {
            Some((text, Kind::Name)) => Some(text),
            Some((text, Kind::FieldPath)) => {
                let before = text.split('.').next().unwrap_or("");
                if before.is_empty() || leaf::kind(before) != Kind::Name {
                    return Err(part::NAMELESS_PATH);
                }
                Some(before)
            }
            Some((_, Kind::Blank)) => return Err(part::HOLES),
            _ => None,
        };
        let looked = match name {
            Some(name) => {
                let used = self.resolve(target, name, context, true);
                if used.is_none() && !self.defined.contains_key(name) && Moment::of(name).is_some()
                {
                    return self.state_of_a_moment(node, target, name, start, inside);
                }
                let Some(used) = used else {
                    // What a `prev` on the name of a `defop` looks back at, no rule says.
                    return Err(if self.defined.contains_key(name) {
                        FN_FINDINGS
                    } else {
                        part::of_head(name)
                    });
                };
                let binding = self.out.uses[used].binding;
                self.out.bindings[binding].looked = true;
                if self.out.uses[used].ambiguous {
                    if !one_line {
                        self.unstated(FINDINGS_ON_PREV_AND_IF);
                    }
                    self.out
                        .findings
                        .push(finding("E-NAME-03", self.line(target)));
                }
                Target::Name(used)
            }
            None => {
                if !one_line {
                    self.unstated(FINDINGS_ON_PREV_AND_IF);
                }
                self.out
                    .repeated
                    .push(finding("W-ZUSTAND-03", self.line(node)));
                Target::Expression(target)
            }
        };
        if start.is_none() {
            if !one_line {
                self.unstated(FINDINGS_ON_PREV_AND_IF);
            }
            self.out
                .findings
                .push(finding("E-ZUSTAND-02", self.line(node)));
        }
        // A cell that arises in a start value: that of a `prev` without a name, or of a name
        // bound in it.
        let places = match looked {
            Target::Expression(_) | Target::Given(_) => self.starts.len(),
            Target::Name(used) => {
                let form = self.out.bindings[self.out.uses[used].binding].form;
                self.starts.partition_point(|&start| start <= form)
            }
        };
        self.state_in_a_start(node, places, one_line);
        let places = match looked {
            Target::Expression(_) | Target::Given(_) => self.fns.len(),
            Target::Name(used) => {
                let form = self.out.bindings[self.out.uses[used].binding].form;
                self.fns.partition_point(|&f| f <= form)
            }
        };
        self.state_in_a_fn(node, places, one_line);
        self.out.roles[node] = Role::Prev {
            target: looked,
            start,
        };
        self.steps.push(Step::Leave(node));
        if let Some(start) = start {
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(start, inside));
            self.steps.push(Step::Start(start));
        }
        if let Target::Expression(target) = looked {
            self.steps.push(Step::Enter(target, inside));
        }
        Ok(())
    }

    /// A start value has no state of its own (PREV-06, EVERY-03, ENTER-09): the state that arises
    /// at `node` has its finding, one for each of the `places` start values it arises in (PURE-09).
    pub(super) fn state_in_a_start(&mut self, node: usize, places: usize, one_line: bool) {
        self.state_finding("E-REIN-05", node, places, one_line);
    }

    pub(super) fn state_finding(&mut self, code: &str, node: usize, places: usize, one_line: bool) {
        if places == 0 {
            return;
        }
        if places > MOST_IN_STARTS - self.in_starts {
            self.unstated(MANY_FINDINGS);
            return;
        }
        self.in_starts += places;
        if !one_line {
            let prev = matches!(self.out.roles[node], Role::Prev { .. } | Role::Other);
            self.unstated(if prev {
                FINDINGS_ON_PREV_AND_IF
            } else {
                RENEWED
            });
        }
        let found = finding(code, self.line(node));
        for _ in 1..places {
            self.out.repeated.push(found.clone());
        }
        self.out.findings.push(found);
    }
}
