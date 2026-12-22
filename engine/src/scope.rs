//! Names and `let` (`30-names`): which expressions a program has, which binding each name means,
//! and the findings that need no types (FORM-01, LET-02, LET-03, LET-10, CYCLE-01, CYCLE-02).
//!
//! The walk is in reading order and keeps its own stack, so that no program, however deep, makes
//! it recurse (ADR-0053 sentence 5). It stops at the first node whose part the engine lacks.
//!
//! Where no rule says what the checker reports, it names a reason to stop instead (ADR-0054
//! sentence 5, `AGENTS.md` rule 26). Issue #357 asks the first two; the third it shares with #342:
//!
//! - [`CIRCLE`]: whether a reference is one that looks forward or lies on a circle, where a
//!   reference goes from one circle to another (CYCLE-02 speaks of a reference on a circle), where
//!   the binding it stands in and the graph of "which binding needs which" differ (a name used
//!   under `_` or in an inner binding, inside the expression of the binding it means), where
//!   two later bindings of one name could be the one a reference means, and how many circles
//!   overlapping circles are.
//! - [`NAMES`]: how many findings a name bound more than twice gives, which binding a use of a
//!   name bound twice means, and whether anything is checked in a form not written as one.
//! - [`LINE_OF_A_FINDING`]: in which line a finding on a binding stands (`E-KAUSAL-01`,
//!   `E-NAME-02`, `E-NAME-04`), where its name and its expression begin in two lines.

use std::collections::{HashMap, HashSet};

use crate::Finding;
use crate::check::LINE_OF_A_FINDING;
use crate::leaf::{self, Kind};
use crate::op::Op;
use crate::part;
use crate::read::{Bracket, Item, Tree};

/// The reason to stop where no rule says whether a reference is a circle or looks forward.
pub(crate) const CIRCLE: &str = "circle or forward reference";

/// The reason to stop where no rule says what the checker reports on a name bound twice or in a
/// form not written as one.
pub(crate) const NAMES: &str = "findings on names";

/// The names of the seventeen core forms, which no program binds (LET-10).
const CORE_FORMS: [&str; 17] = [
    "module",
    "use",
    "defop",
    "defrecord",
    "defenum",
    "definterface",
    "instance",
    "defisland",
    "fn",
    "let",
    "if",
    "match",
    "for-each",
    "prev",
    "reset-when",
    "every-when",
    "catch",
];

/// What a node is for the checker and the tick.
#[derive(Clone, Debug, Default)]
pub(crate) enum Role {
    /// No expression of its own: a name a `let` binds, the vector of its bindings, the head of
    /// a call of an operator.
    #[default]
    Other,
    /// A leaf that is no name.
    Literal,
    /// A name, or a field path that begins with one (LET-07): this use.
    Name(usize),
    /// A call of an operator over the other children.
    Operator(Op),
    /// A call of the value of a name (20-expressions): the use at its head.
    Apply(usize),
    /// A body: a `let` or a `do` (LET-05, LET-14). The expressions of the bindings, then those of
    /// the body.
    Body { bound: Vec<usize>, body: Vec<usize> },
    /// Not written as its form says (FORM-01), or without an argument it needs (DEFOP-34).
    Broken,
}

/// A name a `let` binds.
#[derive(Debug)]
pub(crate) struct Binding {
    /// The leaf of the name.
    pub(crate) name: usize,
    /// Its expression.
    pub(crate) expression: usize,
    /// The binding in whose expression its `let` stands.
    outer: Option<usize>,
    /// Another binding of the same `let` has this name (LET-02).
    pub(crate) twice: Option<usize>,
}

/// A reference of a name to a binding.
#[derive(Debug)]
pub(crate) struct Use {
    /// The leaf.
    node: usize,
    pub(crate) binding: usize,
    /// The binding comes later than the reference (LET-03).
    pub(crate) forward: bool,
    /// The binding whose expression the reference is in; none in a body of `main` and under `_`
    /// (LET-09).
    owner: Option<usize>,
    /// The innermost binding in whose expression the reference stands, also over `_`.
    enclosing: Option<usize>,
}

/// A program of which the engine lacks no part, with its names resolved.
#[derive(Debug)]
pub(crate) struct Scoped {
    pub(crate) roles: Vec<Role>,
    /// The expressions, each after what stands in it, and what stands before before what follows.
    pub(crate) order: Vec<usize>,
    pub(crate) bindings: Vec<Binding>,
    pub(crate) uses: Vec<Use>,
    /// For each binding, whether it lies on a circle.
    pub(crate) on_circle: Vec<bool>,
    /// The findings that need no types.
    pub(crate) findings: Vec<Finding>,
    /// Why the findings cannot be given: no rule says what they are.
    pub(crate) unstated: Option<&'static str>,
}

/// Where a part of the walk stands.
#[derive(Clone, Copy, Default)]
struct Context {
    owner: Option<usize>,
    enclosing: Option<usize>,
}

enum Step {
    Enter(usize, Context),
    Leave(usize),
    /// The expressions of this many pairs of a `let` are behind.
    Ready(usize, usize),
    Body(usize),
    Exit(usize),
}

/// A `let` the walk is in.
struct Frame {
    /// The number of pairs whose names have their value (LET-06).
    ready: usize,
    in_body: bool,
    /// The names it binds, with their bindings.
    names: Vec<usize>,
}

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

struct Walk<'t, 'a> {
    tree: &'t Tree<'a>,
    out: Scoped,
    frames: Vec<Frame>,
    /// For each name the bindings of it in sight, the innermost last: frame, pair, binding.
    sight: HashMap<&'a str, Vec<(usize, usize, usize)>>,
    steps: Vec<Step>,
}

fn finding(code: &str, line: u32) -> Finding {
    Finding {
        code: code.to_string(),
        line,
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    fn leaf(&self, node: usize) -> Option<&'a str> {
        match self.tree.nodes()[node].item {
            Item::Leaf(text) => Some(text),
            Item::Seq { .. } => None,
        }
    }

    fn line(&self, node: usize) -> u32 {
        self.tree.nodes()[node].line
    }

    fn unstated(&mut self, reason: &'static str) {
        self.out.unstated.get_or_insert(reason);
    }

    /// The use a name makes, or none where no `let` in sight binds it.
    fn resolve(&mut self, node: usize, name: &str, context: Context) -> Option<usize> {
        let (mut ready, mut later, mut both) = (None, None, false);
        for &(frame, pair, binding) in self.sight.get(name)?.iter().rev() {
            if pair < self.frames[frame].ready {
                ready = Some((frame, binding));
                break;
            }
            match later {
                None => later = Some((frame, binding)),
                Some((inner, _)) => both |= inner != frame,
            }
        }
        let forward = ready.is_none();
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
            owner: context.owner,
            enclosing: context.enclosing,
        });
        Some(self.out.uses.len() - 1)
    }

    fn walk(&mut self) -> Result<(), &'static str> {
        while let Some(step) = self.steps.pop() {
            match step {
                Step::Enter(node, context) => self.enter(node, context)?,
                Step::Leave(node) => self.out.order.push(node),
                Step::Ready(frame, pairs) => self.frames[frame].ready = pairs,
                Step::Body(frame) => self.frames[frame].in_body = true,
                Step::Exit(frame) => {
                    for binding in std::mem::take(&mut self.frames[frame].names) {
                        let name = self.leaf(self.out.bindings[binding].name).expect("a name");
                        self.sight.get_mut(name).expect("it is in sight").pop();
                    }
                }
            }
        }
        Ok(())
    }

    fn enter(&mut self, node: usize, context: Context) -> Result<(), &'static str> {
        let tree = self.tree;
        let (bracket, children) = match &tree.nodes()[node].item {
            Item::Leaf(text) => return self.name_or_value(node, text, context),
            Item::Seq { bracket, children } => (*bracket, children),
        };
        match bracket {
            Bracket::Square => return Err(part::COLLECTIONS),
            Bracket::Curly => return Err(part::MAPS),
            Bracket::Round => {}
        }
        let Some(head) = children.first().and_then(|&k| self.leaf(k)) else {
            return Err(part::HEADLESS);
        };
        match leaf::kind(head) {
            Kind::Name => {}
            // A field path at the head is no name that a `let` binds (20-expressions).
            Kind::FieldPath => return Err(part::UNKNOWN),
            _ => return Err(part::HEADLESS),
        }
        // A core form is meant at the head whatever is bound (LET-10); every other name is a name
        // like any other, and a binding hides it (LET-08, LET-11).
        if !CORE_FORMS.contains(&head)
            && let Some(used) = self.resolve(children[0], head, context)
        {
            self.out.roles[node] = Role::Apply(used);
            self.children(node, &children[1..], context);
            return Ok(());
        }
        match head {
            "let" => self.binding_form(node, children, context),
            // (do a …) stands for (let [] a …) (LET-14).
            "do" if children.len() > 1 => {
                self.out.roles[node] = Role::Body {
                    bound: Vec::new(),
                    body: children[1..].to_vec(),
                };
                self.children(node, &children[1..], context);
                Ok(())
            }
            "do" => {
                self.broken(node, "E-AUFRUF-01");
                Ok(())
            }
            _ => match Op::of(head) {
                Some(op) => {
                    self.out.roles[node] = Role::Operator(op);
                    self.children(node, &children[1..], context);
                    Ok(())
                }
                None => Err(part::of_head(head)),
            },
        }
    }

    fn children(&mut self, node: usize, children: &[usize], context: Context) {
        self.steps.push(Step::Leave(node));
        for &child in children.iter().rev() {
            self.steps.push(Step::Enter(child, context));
        }
    }

    fn name_or_value(
        &mut self,
        node: usize,
        text: &'a str,
        context: Context,
    ) -> Result<(), &'static str> {
        let name = match leaf::kind(text) {
            Kind::Name => text,
            // A field path refers to the name before its first point (LET-07).
            Kind::FieldPath => {
                let before = text.split('.').next().unwrap_or("");
                if before.is_empty() || leaf::kind(before) != Kind::Name {
                    return Err(part::NAMELESS_PATH);
                }
                before
            }
            Kind::Blank => return Err(part::HOLES),
            _ => {
                self.out.roles[node] = Role::Literal;
                self.out.order.push(node);
                return Ok(());
            }
        };
        match self.resolve(node, name, context) {
            Some(used) => {
                self.out.roles[node] = Role::Name(used);
                self.out.order.push(node);
                Ok(())
            }
            // What a name means that nothing binds, the part of its name says.
            None => Err(part::of_head(name)),
        }
    }

    /// A form that is not written as its chapter says, or lacks an argument: a finding, and
    /// nothing under it is read.
    fn broken(&mut self, node: usize, code: &str) {
        self.out.roles[node] = Role::Broken;
        self.out.order.push(node);
        self.out.findings.push(finding(code, self.line(node)));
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
    fn hidden(&mut self, children: &[usize]) {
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

    fn binding_form(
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
                enclosing: context.enclosing,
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
                outer: context.enclosing,
                twice: None,
            });
            contexts[pair] = Context {
                owner: Some(binding),
                enclosing: Some(binding),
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
    fn circles(&mut self) {
        let count = self.out.bindings.len();
        // A binding needs what a reference in its own expression means (CYCLE-01).
        let mut own = vec![Vec::new(); count];
        // The graph in which a binding also needs what stands anywhere in its expression.
        let mut all = vec![Vec::new(); count];
        for used in &self.out.uses {
            if let Some(owner) = used.owner {
                own[owner].push(used.binding);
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
        for used in self.out.uses.iter().filter(|used| used.forward) {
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
}

/// For each node of a graph the circle it lies on, named by one of its members; none for a node
/// on no circle. Tarjan's way through the strongly connected parts, with a stack of its own.
fn circles(edges: &[Vec<usize>]) -> Vec<Option<usize>> {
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

/// Resolves the names of a program the engine has read, or names the part of the first node, in
/// reading order, that it lacks. A program with no node has an empty `main` (TICK-04), which only
/// the tick brings.
pub(crate) fn resolve(tree: &Tree<'_>) -> Result<Scoped, &'static str> {
    let count = tree.nodes().len();
    if count == 0 {
        return Err(part::TICK);
    }
    let mut walk = Walk {
        tree,
        out: Scoped {
            roles: vec![Role::Other; count],
            order: Vec::new(),
            bindings: Vec::new(),
            uses: Vec::new(),
            on_circle: Vec::new(),
            findings: Vec::new(),
            unstated: None,
        },
        frames: Vec::new(),
        sight: HashMap::new(),
        steps: tree
            .tops()
            .iter()
            .rev()
            .map(|&top| Step::Enter(top, Context::default()))
            .collect(),
    };
    walk.walk()?;
    walk.circles();
    Ok(walk.out)
}
