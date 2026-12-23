//! `match` (`58-match`) and `xfade` (`63-transitions`): the forms, their patterns and the names they
//! bind (MATCH-01, MATCH-02, MATCH-04, MATCH-09, MATCH-10, FADE-22, FADE-23).
//!
//! The reasons to stop here:
//!
//! - [`RECORD_FINDINGS`]: what a call is in a pattern whose head is no case of the program and of
//!   the library, whether anything is found in a `match` or an `xfade` that is not written as one,
//!   and what the checker reports on `(entered?)` in a branch beside another error (#456).
//! - [`NAMES`]: how many findings a name has that stands more than twice in a pattern (#357).
//! - [`NAME_OF_ENTRIES`]: what a name binds that is the whole pattern of a branch of an `xfade`.

use std::collections::HashMap;

use super::{Context, Frame, NAMES, RECORD_FINDINGS, Role, Step, Walk, finding};
use crate::check::LINE_OF_A_FINDING;
use crate::leaf::{self, Kind};
use crate::part;
use crate::read::{Bracket, Item};

/// The reason to stop where `(entered?)` reads the bit of a branch of a `match`, which the model
/// does not write (box `match-entry` of `46-entered`).
pub(crate) const MATCH_ENTRY: &str = "match-entry";

/// The reason to stop at a name that is the whole pattern of a branch of an `xfade`: the question
/// NR-91 asks what it binds where several entries meet that branch.
const NAME_OF_ENTRIES: &str = "NR-91";

impl<'t, 'a> Walk<'t, 'a> {
    /// `(match wert (muster ausdruck) …)` (MATCH-09).
    pub(super) fn match_form(&mut self, node: usize, children: &[usize], context: Context) {
        let branches = children.get(2..).unwrap_or(&[]);
        let pairs = |&k: &usize| self.call_of(k).is_some_and(|pair| pair.len() == 2);
        if branches.is_empty() || !branches.iter().all(pairs) {
            self.broken(node, "E-FORM-03");
            self.hidden_in_a_match(children);
            return;
        }
        let value = children[1];
        self.out.roles[node] = Role::Match {
            value,
            branches: branches.to_vec(),
        };
        self.steps.push(Step::Leave(node));
        for &branch in branches.iter().rev() {
            self.steps.push(Step::Branch(branch, value, context, None));
        }
        self.steps.push(Step::Enter(value, context));
    }

    /// `(xfade gewichte :time t :inactive :freeze (muster ausdruck) …)` (FADE-22, FADE-23).
    pub(super) fn fade_form(&mut self, node: usize, children: &[usize], context: Context) {
        let mut branches = children.get(2..).unwrap_or(&[]);
        let (mut time, mut inactive) = (None, None);
        let mut whole = true;
        while let Some((&first, others)) = branches.split_first() {
            let option = match self.leaf(first) {
                Some(":time") => &mut time,
                Some(":inactive") => &mut inactive,
                _ => break,
            };
            let &[given, ref rest @ ..] = others else {
                break;
            };
            whole &= option.replace(given).is_none();
            branches = rest;
        }
        let resets = match inactive.map(|k| self.leaf(k)) {
            None | Some(Some(":freeze")) => false,
            Some(Some(":reset")) => true,
            Some(_) => {
                whole = false;
                false
            }
        };
        let pairs = |&k: &usize| self.call_of(k).is_some_and(|pair| pair.len() == 2);
        if !whole || branches.is_empty() || !branches.iter().all(pairs) {
            self.broken(node, "E-FORM-03");
            self.hidden_in_a_match(children);
            return;
        }
        let value = children[1];
        self.out.roles[node] = Role::Fade {
            value,
            time,
            resets,
            branches: branches.to_vec(),
        };
        // In which line the finding on its state stands, no rule says, where it spans several.
        let one_line = self.all_in_line(node, children);
        for _ in 0..self.out.roles[node].cells() {
            self.state_in_a_start(node, self.starts.len(), one_line);
            self.state_in_a_fn(node, self.fns.len(), one_line);
        }
        self.steps.push(Step::Leave(node));
        for &branch in branches.iter().rev() {
            self.steps
                .push(Step::Branch(branch, value, context, Some(node)));
        }
        for given in time.into_iter().chain([value]) {
            self.steps.push(Step::Enter(given, context));
        }
    }

    /// No rule says whether the checker reports anything in a form that is not written as one:
    /// where it holds more than names, cases without a payload and, behind a pattern, values, the
    /// engine stops.
    fn hidden_in_a_match(&mut self, children: &[usize]) {
        let is_name = |k: usize| self.name(k).is_some() || self.leaf(k) == Some("_");
        let is_case = |k: usize| match self.call_of(k) {
            Some(&[head]) => self
                .leaf(head)
                .and_then(|head| self.builders.get(head))
                .is_some_and(|builder| {
                    builder.is_ok_and(|builder| self.payload(builder) == Some(0))
                }),
            _ => false,
        };
        let plain = |k: usize| {
            is_name(k)
                || is_case(k)
                || self.leaf(k).is_some_and(|text| {
                    use Kind::{Bool, Keyword, Number, String};
                    matches!(leaf::kind(text), Bool | Keyword | Number | String)
                })
        };
        let plain_branch = |k: usize| match self.call_of(k) {
            Some([pattern, parts @ ..]) => {
                (is_name(*pattern) || is_case(*pattern)) && parts.iter().all(|&part| plain(part))
            }
            Some([]) => true,
            None => plain(k),
        };
        let value = children.get(1).is_none_or(|&k| plain(k));
        if !value || !children.iter().skip(2).all(|&k| plain_branch(k)) {
            self.unstated(RECORD_FINDINGS);
        }
    }

    /// A branch: its names have the parts of the value from the start, and hold in its expression.
    /// That of an `xfade` is a context for `(entered?)` (FADE-27).
    pub(super) fn branch_of_a_match(
        &mut self,
        node: usize,
        value: usize,
        context: Context,
        fade: Option<usize>,
    ) -> Result<(), &'static str> {
        let &[pattern, expression] = self.call_of(node).expect("a pair") else {
            unreachable!("a pair")
        };
        let frame = self.frames.len();
        let names = self.pattern(node, pattern, value, frame)?;
        self.out.roles[node] = Role::Branch {
            value,
            pattern,
            expression,
            fade,
        };
        if fade.is_some() && self.name(pattern).is_some() {
            self.open(NAME_OF_ENTRIES);
        }
        self.out.order.push(node);
        self.frames.push(Frame {
            ready: usize::MAX,
            in_body: true,
            names,
        });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Enter(
            expression,
            match fade {
                Some(_) => context.in_a_branch(node),
                None => context,
            },
        ));
        Ok(())
    }

    /// Reads the pattern of a branch and binds its names (MATCH-02).
    fn pattern(
        &mut self,
        branch: usize,
        pattern: usize,
        value: usize,
        frame: usize,
    ) -> Result<Vec<usize>, &'static str> {
        let mut names = Vec::new();
        // The line of each literal, and how often each name stands in the pattern.
        let mut literals = Vec::new();
        let mut bound: HashMap<&str, (usize, u32)> = HashMap::new();
        let mut todo = vec![pattern];
        while let Some(node) = todo.pop() {
            let kind = match &self.tree.nodes()[node].item {
                Item::Leaf(text) => Some(leaf::kind(text)),
                Item::Seq { .. } => None,
            };
            match kind {
                Some(Kind::Blank) => continue,
                Some(Kind::Name) => {
                    let binding = self.bind(branch, node, value, frame);
                    self.out.roles[node] = Role::Caught;
                    names.push(binding);
                    let text = self.leaf(node).expect("a name");
                    let (first, count) = bound.entry(text).or_insert((binding, 0));
                    *count += 1;
                    if *count > 1 {
                        let first = *first;
                        self.out.bindings[first].twice = Some(binding);
                        self.out.bindings[binding].twice = Some(first);
                    }
                }
                // Whether such a leaf is a finding of its own as well, no rule says.
                Some(Kind::NoNumber | Kind::Unsure) => return Err(RECORD_FINDINGS),
                None if let Some(&[head, ref parts @ ..]) = self.call_of(node)
                    && let Some(head) = self.leaf(head) =>
                {
                    let Some(&builder) = self.builders.get(head) else {
                        // A case that the program does not define, such as `Some`.
                        return Err(match leaf::kind(head) {
                            Kind::Name => part::of_head(head),
                            _ => RECORD_FINDINGS,
                        });
                    };
                    let builder = builder?;
                    // The name of a record is no case (MATCH-01); the model does not know which
                    // cases the library has.
                    let case = builder.case.ok_or(RECORD_FINDINGS)?;
                    self.out.roles[node] = Role::Pattern {
                        of: builder.of,
                        case,
                        parts: parts.to_vec(),
                    };
                    todo.extend(parts.iter().rev());
                }
                None if matches!(
                    self.tree.nodes()[node].item,
                    Item::Seq {
                        bracket: Bracket::Curly,
                        ..
                    }
                ) =>
                {
                    return Err(part::MAPS);
                }
                // MATCH-01: a pattern is a case, a name or `_`.
                _ => literals.push(self.line(node)),
            }
        }
        for line in literals {
            let found = finding("E-MUSTER-01", line);
            // Each has its finding, also two in one line.
            if self.out.findings.contains(&found) {
                self.out.repeated.push(found);
            } else {
                self.out.findings.push(found);
            }
        }
        // MATCH-10: one finding for the pattern.
        if let Some(most) = bound.values().map(|&(_, count)| count).max()
            && most > 1
        {
            let line = self.line(pattern);
            let mut leaves = names.iter().map(|&k| self.out.bindings[k].name);
            if leaves.any(|leaf| self.line(leaf) != line) {
                self.unstated(LINE_OF_A_FINDING);
            }
            if most > 2 || bound.values().filter(|&&(_, count)| count > 1).count() > 1 {
                self.unstated(NAMES);
            }
            self.out.findings.push(finding("E-NAME-02", line));
        }
        Ok(names)
    }

    /// Where `(entered?)` stands in a branch of a `match`, or an operator that reads it at its
    /// call, the model stops.
    pub(super) fn bits_of_matches(&mut self) {
        let defops = &self.out.defops;
        let reads = |role: &Role| match *role {
            Role::Entered { .. } => true,
            Role::Call { defop, .. } | Role::Bare { defop, .. } => defops[defop].reads,
            _ => false,
        };
        if self.out.in_a_match(reads) {
            self.out.boxed = Some(MATCH_ENTRY);
        }
    }
}
