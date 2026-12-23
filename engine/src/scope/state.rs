//! `prev` (`40-state`) and `readback` (`66-gpu`): what they look back at, their start value, and the
//! state inside a start value (PREV-01, PREV-05, PREV-06, PREV-09, PURE-09, GPU-49 to GPU-60).
//!
//! The reasons to stop here, which #362 asks:
//!
//! - [`CIRCLE_THROUGH_PREV`]: whether a circle through a start value, or through what a `prev`
//!   computes (not the bare name it looks back at), runs through a `prev` (CYCLE-01).
//! - [`FINDINGS_ON_PREV_AND_IF`]: in which line a finding stands, where an `if` or a `prev` and
//!   what stands in it begin in two lines.

use super::{Context, FN_FINDINGS, RASTER_TYPES, Role, Step, Target, Walk, finding};
use crate::check::{FINDINGS_ON_PREV_AND_IF, PREV_OF_A_FIELD, RENEWED};
use crate::leaf::{self, Kind};
use crate::part;
use crate::time::Moment;

/// The reason to stop where no rule says whether a circle runs through a `prev`.
pub(super) const CIRCLE_THROUGH_PREV: &str = "circle through prev";

/// What `:scale` at a `readback` computes: the question NR-81 asks it.
const SCALE: &str = "NR-81";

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
        let looked = match self.name_looked_at(target)? {
            Some(name) => match self.looks_back_at(target, name, context, one_line) {
                Some(used) => Target::Name(used),
                None if !self.defined.contains_key(name) && Moment::of(name).is_some() => {
                    return self.state_of_a_moment(node, target, name, start, inside);
                }
                None => return Err(self.nothing_binds(name)),
            },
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
            delay: None,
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

    /// `(readback g start)` and what it says of its delay after that (GPU-49, GPU-50). To what it
    /// reads it looks back like a `prev`; for the rules on state it is one over an expression without a
    /// name (GPU-54, GPU-58).
    pub(super) fn readback_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let Some((&target, rest)) = children[1..].split_first() else {
            self.broken(node, "E-FORM-03");
            return Ok(());
        };
        let is_a_word = |&k: &usize| self.leaf(k).map(leaf::kind) == Some(Kind::Keyword);
        let (start, options) = match rest {
            [start, options @ ..] if !is_a_word(start) => (Some(*start), options),
            _ => (None, rest),
        };
        let values = options.iter().copied().filter(|k| !is_a_word(k));
        let values: Vec<usize> = values.collect();
        let delay = self.delay_of(options);
        let inside = Context {
            under_prev: true,
            ..context
        };
        let one_line = self.all_in_line(node, children);
        let mut unread = Some(target);
        let looked = match self.name_looked_at(target)? {
            Some(name) => {
                unread = None;
                let Some(used) = self.looks_back_at(target, name, context, one_line) else {
                    return Err(self.nothing_binds(name));
                };
                self.out.roles[target] = Role::Name(used);
                if self.leaf(target) == Some(name) {
                    Target::Name(used)
                } else if self.out.uses[used].forward {
                    return Err(PREV_OF_A_FIELD);
                } else {
                    // What a field holds has no cell but that of the `readback`.
                    self.out.order.push(target);
                    Target::Expression(target)
                }
            }
            None => Target::Expression(target),
        };
        self.state_in_a_start(node, self.starts.len(), one_line);
        self.state_in_a_fn(node, self.fns.len(), one_line);
        self.out.roles[node] = Role::Prev {
            target: looked,
            start,
            delay: Some(delay),
        };
        self.steps.push(Step::Leave(node));
        for &value in values.iter().rev() {
            self.steps.push(Step::Enter(value, inside));
        }
        if let Some(start) = start {
            self.steps.push(Step::Started);
            self.steps.push(Step::Enter(start, inside));
            self.steps.push(Step::Start(start));
        }
        if let Some(target) = unread {
            self.steps.push(Step::Enter(target, inside));
        }
        Ok(())
    }

    /// How many ticks a `readback` looks back: `k` with `:delay k`, else 1 (GPU-55, GPU-57); 0 where
    /// `k` is no `Int` of at least 1 in the text (GPU-56). With other options, or with both, the engine
    /// stops as the model does, where the program has no error, and with `:scale` too (NR-81).
    fn delay_of(&mut self, options: &[usize]) -> usize {
        let mut delay = None;
        let (mut latest, mut scale) = (false, false);
        let mut rest = options.iter();
        while let Some(&word) = rest.next() {
            let fits = match self.leaf(word) {
                Some(":latest") => !std::mem::replace(&mut latest, true),
                Some(":delay") => {
                    let value = rest.next().map(|&k| self.leaf(k));
                    value.is_some_and(|value| delay.replace(value).is_none())
                }
                Some(":scale") => rest.next().is_some() && !std::mem::replace(&mut scale, true),
                _ => false,
            };
            if !fits {
                self.open(RASTER_TYPES);
                return 1;
            }
        }
        if latest && delay.is_some() {
            self.open(RASTER_TYPES);
            return 1;
        }
        if scale {
            self.open(SCALE);
        }
        match delay {
            None => 1,
            Some(Some(text)) if leaf::kind(text) == Kind::Number && !text.contains('.') => {
                match text.strip_prefix('-') {
                    // More than a program can have ticks.
                    None => text.parse().unwrap_or(usize::MAX),
                    Some(_) => 0,
                }
            }
            Some(_) => 0,
        }
    }

    /// The name that a `prev` or a `readback` looks back at: a bare one, or that of a field path. Of
    /// anything else it is an expression without a name (PREV-02, PREV-05).
    fn name_looked_at(&self, target: usize) -> Result<Option<&'a str>, &'static str> {
        match self.leaf(target).map(|text| (text, leaf::kind(text))) {
            Some((text, Kind::Name)) => Ok(Some(text)),
            Some((text, Kind::FieldPath)) => {
                let before = text.split('.').next().unwrap_or("");
                if before.is_empty() || leaf::kind(before) != Kind::Name {
                    return Err(part::NAMELESS_PATH);
                }
                Ok(Some(before))
            }
            Some((_, Kind::Blank)) => Err(part::HOLES),
            _ => Ok(None),
        }
    }

    /// The use of a name that a `prev` or a `readback` looks back at, also of a later one (LET-03);
    /// none where nothing in sight binds it.
    fn looks_back_at(
        &mut self,
        target: usize,
        name: &str,
        context: Context,
        one_line: bool,
    ) -> Option<usize> {
        let used = self.resolve(target, name, context, true)?;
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
        Some(used)
    }

    /// Why the engine stops at a look back at a name that no binding in sight has.
    fn nothing_binds(&self, name: &str) -> &'static str {
        if self.defined.contains_key(name) {
            // What a `prev` on the name of a `defop` looks back at, no rule says.
            FN_FINDINGS
        } else {
            part::of_head(name)
        }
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
