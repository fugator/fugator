//! Names, `let` and `do` (`30-names`): which binding a name means, and the circles (FORM-01,
//! LET-02, LET-03, LET-04, LET-10, CYCLE-01, CYCLE-02).
//!
//! The reasons to stop here, which #357 asks:
//!
//! - [`CIRCLE`]: whether a reference is one that looks forward or lies on a circle, where a
//!   reference goes from one circle to another (CYCLE-02 speaks of a reference on a circle), where
//!   the binding it stands in and the graph of "which binding needs which" differ (a name used
//!   under `_` or in an inner binding, inside the expression of the binding it means), where
//!   two later bindings of one name could be the one a reference means, and how many findings
//!   circles give that overlap, or several circles or forward references in one line.
//! - [`NAMES`]: how many findings a name bound more than twice gives, which binding a use of a
//!   name bound twice means, and whether anything is checked in a form not written as one.
//! - [`LINE_OF_A_FINDING`]: in which line a finding stands, where a binding and its expression
//!   begin in two lines (`E-KAUSAL-01`, `E-NAME-02`, `E-NAME-04`; #357).

use std::collections::{HashMap, HashSet};

use super::{
    Binding, CIRCLE_THROUGH_PREV, CORE_FORMS, Context, Frame, Role, Step, Use, Walk, finding,
};
use crate::check::LINE_OF_A_FINDING;
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item};

/// The reason to stop where no rule says whether a reference is a circle or looks forward.
pub(crate) const CIRCLE: &str = "circle or forward reference";

/// The reason to stop where no rule says what the checker reports on a name bound twice or in a
/// form not written as one.
pub(crate) const NAMES: &str = "findings on names";

/// The pairs of name and expression of a `let`, and its body.
struct Parts {
    pairs: Vec<(usize, usize)>,
    body: Vec<usize>,
}

/// What a circle holds.
struct Circle {
    /// Its binding in the first line.
    first: usize,
    members: usize,
    /// The references among its members.
    references: HashSet<(usize, usize)>,
}

impl<'t, 'a> Walk<'t, 'a> {
    /// The use a name makes, or none where no `let` in sight binds it. What a `prev` looks back
    /// at means the innermost `let` that binds the name, also where its binding comes later
    /// (LET-03, LET-04).
    pub(super) fn resolve(
        &mut self,
        node: usize,
        name: &str,
        context: Context,
        in_prev: bool,
    ) -> Option<usize> {
        let found = self.binding_of(node, name, context, in_prev);
        if found.is_none() {
            self.is_unbound(node);
        }
        found
    }

    fn binding_of(
        &mut self,
        node: usize,
        name: &str,
        context: Context,
        in_prev: bool,
    ) -> Option<usize> {
        let entries = self.sight.get(name)?;
        let (mut ready, mut later, mut both) = (None, None, false);
        let mut ambiguous = false;
        if in_prev {
            let &(innermost, ..) = entries.last()?;
            let first = entries.partition_point(|&(frame, ..)| frame < innermost);
            let &(frame, pair, binding) = &entries[first];
            if pair < self.frames[frame].ready {
                ready = Some((frame, binding));
            } else {
                later = Some((frame, binding));
                ambiguous = first > 0;
            }
        } else {
            for &(frame, pair, binding) in entries.iter().rev() {
                if pair < self.frames[frame].ready {
                    ready = Some((frame, binding));
                    break;
                }
                match later {
                    None => later = Some((frame, binding)),
                    Some((inner, _)) => both |= inner != frame,
                }
            }
        }
        let forward = ready.is_none() && !ambiguous;
        let (frame, binding) = ready.or(later)?;
        if forward && both {
            self.unstated(CIRCLE);
        }
        // Which of two bindings of one name is meant, no rule says (LET-02 names only the error).
        if self.out.bindings[binding].twice.is_some() && !self.frames[frame].in_body {
            self.unstated(NAMES);
        }
        self.out.uses.push(Use {
            node,
            binding,
            forward,
            in_prev,
            under_prev: context.under_prev,
            ambiguous,
            owner: context.owner,
            enclosing: context.enclosing,
        });
        Some(self.out.uses.len() - 1)
    }

    /// The pairs and the body of a `let` that is written as one (LET-01, LET-13).
    fn parts(&self, children: &[usize]) -> Option<Parts> {
        let [_, vector, body @ ..] = children else {
            return None;
        };
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[*vector].item
        else {
            return None;
        };
        let named = entries.iter().step_by(2).all(|&k| {
            self.leaf(k)
                .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank))
        });
        if body.is_empty() || !entries.len().is_multiple_of(2) || !named {
            return None;
        }
        let expressions = entries.iter().skip(1).step_by(2);
        Some(Parts {
            pairs: entries
                .iter()
                .step_by(2)
                .copied()
                .zip(expressions.copied())
                .collect(),
            body: body.to_vec(),
        })
    }

    /// What a form that is not written as one holds: no rule says whether the checker reports
    /// anything in it, so where it holds what could bring a finding if it were read as a `let`,
    /// the engine stops: a name twice among the names of its vector (LET-02), an expression in
    /// its body before the last (LET-12), a name where an expression of the vector stands
    /// (LET-03, CYCLE-01), and anywhere a call, the name of a core form (LET-10) or a leaf that
    /// is no value.
    pub(super) fn hidden(&mut self, children: &[usize]) {
        if children.len() > 3 {
            self.unstated(NAMES);
        }
        // Each node still to see, and whether it stands where an expression of the vector does.
        let mut todo = Vec::new();
        for (k, &child) in children.iter().enumerate().skip(1) {
            match &self.tree.nodes()[child].item {
                Item::Seq {
                    bracket: Bracket::Square,
                    children: entries,
                } if k == 1 => {
                    let mut names = HashSet::new();
                    let twice = entries.iter().step_by(2).any(|&e| {
                        self.leaf(e)
                            .is_some_and(|text| text != "_" && !names.insert(text))
                    });
                    if twice {
                        self.unstated(NAMES);
                    }
                    todo.extend(entries.iter().enumerate().map(|(i, &e)| (e, i % 2 == 1)));
                }
                _ => todo.push((child, false)),
            }
        }
        while let Some((node, expression)) = todo.pop() {
            match &self.tree.nodes()[node].item {
                Item::Leaf(text) => {
                    let plain = match leaf::kind(text) {
                        Kind::Number | Kind::Bool | Kind::String | Kind::Keyword | Kind::Blank => {
                            true
                        }
                        Kind::Name => !expression && !CORE_FORMS.contains(text),
                        _ => false,
                    };
                    if !plain {
                        self.unstated(NAMES);
                    }
                }
                Item::Seq {
                    bracket: Bracket::Square,
                    children,
                } => todo.extend(children.iter().map(|&k| (k, expression))),
                Item::Seq { .. } => self.unstated(NAMES),
            }
        }
    }

    pub(super) fn binding_form(
        &mut self,
        node: usize,
        children: &[usize],
        context: Context,
    ) -> Result<(), &'static str> {
        let Some(Parts { pairs, body }) = self.parts(children) else {
            self.broken(node, "E-FORM-03");
            self.hidden(children);
            return Ok(());
        };
        let frame = self.frames.len();
        let mut names = Vec::new();
        let mut bound: HashMap<&str, (usize, u32)> = HashMap::new();
        let mut contexts = vec![
            Context {
                owner: None,
                under_prev: false,
                ..context
            };
            pairs.len()
        ];
        for (pair, &(name, expression)) in pairs.iter().enumerate() {
            let text = self.leaf(name).expect("a name or _");
            // _ binds nothing (LET-09), and its expression belongs to no binding.
            if leaf::kind(text) == Kind::Blank {
                continue;
            }
            let binding = self.out.bindings.len();
            self.out.bindings.push(Binding {
                name,
                expression,
                reads: expression,
                form: node,
                looked: false,
                outer: context.enclosing,
                twice: None,
            });
            contexts[pair] = Context {
                owner: Some(binding),
                enclosing: Some(binding),
                under_prev: false,
                ..context
            };
            names.push(binding);
            self.sight
                .entry(text)
                .or_default()
                .push((frame, pair, binding));
            let line = self.line(name);
            if CORE_FORMS.contains(&text) {
                // LET-10 says "at the binding"; its name and its expression may stand in two lines.
                if line != self.line(expression) {
                    self.unstated(LINE_OF_A_FINDING);
                }
                self.out.findings.push(finding("E-NAME-04", line));
            }
            match bound.get_mut(text) {
                None => {
                    bound.insert(text, (binding, 1));
                }
                Some((first, count)) => {
                    let first = *first;
                    *count += 1;
                    // Of three bindings of a name, how many findings there are, no rule says.
                    if *count > 2 {
                        self.unstated(NAMES);
                    }
                    self.out.bindings[first].twice = Some(binding);
                    self.out.bindings[binding].twice = Some(first);
                    // LET-02 names no line; the name and its expression may stand in two.
                    if line != self.line(expression) {
                        self.unstated(LINE_OF_A_FINDING);
                    }
                    self.out.findings.push(finding("E-NAME-02", line));
                }
            }
        }
        self.out.roles[node] = Role::Body {
            bound: pairs.iter().map(|p| p.1).collect(),
            body: body.clone(),
        };
        self.frames.push(Frame {
            ready: 0,
            in_body: false,
            names,
        });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, context));
        }
        self.steps.push(Step::Body(frame));
        for (pair, &(_, expression)) in pairs.iter().enumerate().rev() {
            self.steps.push(Step::Ready(frame, pair + 1));
            self.steps.push(Step::Enter(expression, contexts[pair]));
        }
        Ok(())
    }

    /// The findings that need the whole graph: circles and references that look forward.
    pub(super) fn circles(&mut self) {
        let count = self.out.bindings.len();
        // A binding needs what a reference in its own expression means (CYCLE-01).
        let mut own = vec![Vec::new(); count];
        // The graph in which a binding also needs what stands anywhere in its expression.
        let mut all = vec![Vec::new(); count];
        // The graph without what a `prev` computes, apart from the bare name it looks back at.
        let mut direct = vec![Vec::new(); count];
        for used in self.out.uses.iter().filter(|used| !used.in_prev) {
            if let Some(owner) = used.owner {
                own[owner].push(used.binding);
                if !used.under_prev {
                    direct[owner].push(used.binding);
                }
            }
            if let Some(enclosing) = used.enclosing {
                all[enclosing].push(used.binding);
            }
        }
        for (binding, of) in self.out.bindings.iter().enumerate() {
            if let Some(outer) = of.outer {
                all[outer].push(binding);
            }
        }
        let circle = circles(&own);
        if circle != circles(&all) {
            self.unstated(CIRCLE);
        } else if circle != circles(&direct) {
            self.unstated(CIRCLE_THROUGH_PREV);
        }
        self.out.on_circle = circle.iter().map(Option::is_some).collect();

        // Each circle with its first binding by line and what runs through it.
        let mut found: HashMap<usize, Circle> = HashMap::new();
        for (binding, group) in circle.iter().enumerate() {
            let Some(group) = *group else { continue };
            let entry = found.entry(group).or_insert_with(|| Circle {
                first: binding,
                members: 0,
                references: HashSet::new(),
            });
            if self.line(self.out.bindings[binding].name)
                < self.line(self.out.bindings[entry.first].name)
            {
                entry.first = binding;
            }
            entry.members += 1;
            for &needed in &own[binding] {
                if circle[needed] == Some(group) {
                    entry.references.insert((binding, needed));
                }
            }
        }
        let mut found: Vec<Circle> = found.into_values().collect();
        found.sort_unstable_by_key(|circle| circle.first);
        for circle in found {
            // More references than bindings: more than one circle runs through them.
            if circle.references.len() > circle.members {
                self.unstated(CIRCLE);
            }
            let binding = &self.out.bindings[circle.first];
            let line = self.line(binding.name);
            if line != self.line(binding.expression) {
                self.unstated(LINE_OF_A_FINDING);
            }
            self.out.findings.push(finding("E-KAUSAL-01", line));
        }

        // A reference that looks forward is an error (LET-03), unless it lies on a circle, which
        // is reported instead (CYCLE-02).
        let mut forward = Vec::new();
        let mut between = false;
        for used in self
            .out
            .uses
            .iter()
            .filter(|used| used.forward && !used.in_prev)
        {
            let from = used.owner.and_then(|owner| circle[owner]);
            let to = circle[used.binding];
            if from.is_some() && from == to {
                continue;
            }
            between |= from.is_some() && to.is_some();
            forward.push(finding("E-NAME-01", self.tree.nodes()[used.node].line));
        }
        if between {
            self.unstated(CIRCLE);
        }
        self.out.findings.append(&mut forward);
    }

    /// `(do a …)` stands for `(let [] a …)` (LET-14).
    pub(super) fn do_form(&mut self, node: usize, children: &[usize], context: Context) {
        let body = &children[1..];
        if body.is_empty() {
            self.broken(node, "E-AUFRUF-01");
            return;
        }
        self.out.roles[node] = Role::Body {
            bound: Vec::new(),
            body: body.to_vec(),
        };
        self.children(node, body, context);
    }
}

/// For each node of a graph the circle it lies on, named by one of its members; none for a node
/// on no circle. Tarjan's way through the strongly connected parts, with a stack of its own.
pub(super) fn circles(edges: &[Vec<usize>]) -> Vec<Option<usize>> {
    let count = edges.len();
    let (mut number, mut low) = (vec![usize::MAX; count], vec![0; count]);
    let (mut open, mut is_open) = (Vec::new(), vec![false; count]);
    let mut out = vec![None; count];
    let mut next = 0;
    for start in 0..count {
        if number[start] != usize::MAX {
            continue;
        }
        let mut path = vec![(start, 0)];
        while let Some(&(node, edge)) = path.last() {
            if edge == 0 {
                (number[node], low[node]) = (next, next);
                next += 1;
                open.push(node);
                is_open[node] = true;
            }
            if let Some(&to) = edges[node].get(edge) {
                path.last_mut().expect("the node").1 += 1;
                if number[to] == usize::MAX {
                    path.push((to, 0));
                } else if is_open[to] {
                    low[node] = low[node].min(number[to]);
                }
                continue;
            }
            path.pop();
            if let Some(&(from, _)) = path.last() {
                low[from] = low[from].min(low[node]);
            }
            if low[node] == number[node] {
                let at = open.iter().rposition(|&o| o == node).expect("it is open");
                let part = open.split_off(at);
                let circle = part.len() > 1 || edges[node].contains(&node);
                let name = part.iter().copied().min();
                for member in part {
                    is_open[member] = false;
                    if circle {
                        out[member] = name;
                    }
                }
            }
        }
    }
    out
}
