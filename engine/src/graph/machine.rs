//! What the text of a `states` says as a diagram: a box for each state, and an arrow for each line, from the state
//! in whose group it stands to its goal, with the words that stand behind the goal (STATES-02, STATES-07).
//!
//! The boxes are the patterns of the groups, the goals and the start. One lies in another where that stands for all it
//! stands for, as `(Show (Intro))` in `(Show _)`, so a line for all states of a kind is one arrow from the edge around
//! them and not one from each. A line for whatever holds leads away from the diagram itself, and one whose goal only
//! shows while the program runs leads there.

use std::ops::Range;

use super::face::short;
use crate::read::Tree;

/// How many cases may stand in one another; what stands deeper counts as a word.
const DEEPEST: usize = 6;
/// How many characters are shown of a pattern and of what stands behind a goal.
const LONGEST: usize = 40;

/// The diagram of a `states`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Machine {
    /// The boxes: one with others in it stands before them, and else they follow as in the text.
    pub states: Vec<State>,
    /// The lines, as they follow in the text.
    pub lines: Vec<Line>,
    /// The state it begins with, where the text says that.
    pub start: Option<usize>,
}

/// A state, or all those of a kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// The box around it.
    pub around: Option<usize>,
    pub title: String,
    /// The bytes of the text that say it first.
    pub range: Range<usize>,
    shape: Shape,
}

/// A line of a group, which leads from one state to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The state of its group; none where that stands for all.
    pub from: Option<usize>,
    /// Its goal; none where that only shows while the program runs.
    pub to: Option<usize>,
    /// Whether it leads back to where that was left (STATES-19).
    pub is_back: bool,
    /// What stands behind its goal, and the goal where the text does not say which state it is.
    pub words: String,
    pub range: Range<usize>,
}

/// What a pattern or a goal says of a state.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Shape {
    /// Everything: `_`, a name, or what is computed.
    Any,
    /// A value that stands in the text.
    Word(String),
    Case(String, Vec<Shape>),
}

impl Shape {
    /// What stands at this node of the tree.
    fn of(tree: &Tree, node: usize, depth: usize) -> Shape {
        if let Some(leaf) = tree.leaf(node) {
            // A name binds what stands there, in a goal it gives a value that nobody knows yet, and so does a hole.
            let is_a_value = leaf.starts_with(|c: char| c.is_ascii_digit() || "\":-".contains(c));
            return match is_a_value || matches!(leaf, "true" | "false") {
                true => Shape::Word(leaf.to_string()),
                false => Shape::Any,
            };
        }
        let Some(&[head, ref payload @ ..]) = tree.call_of(node) else {
            return Shape::Any;
        };
        let Some(case) = tree
            .leaf(head)
            .filter(|of| of.starts_with(char::is_uppercase))
        else {
            return Shape::Any;
        };
        if depth == DEEPEST {
            return Shape::Word(tree.text(node));
        }
        let payload = payload.iter().map(|&k| Shape::of(tree, k, depth + 1));
        Shape::Case(case.to_string(), payload.collect())
    }

    /// Whether it stands for all that the other one stands for.
    fn holds(&self, other: &Shape) -> bool {
        match (self, other) {
            (Shape::Any, _) => true,
            (Shape::Word(a), Shape::Word(b)) => a == b,
            (Shape::Case(a, these), Shape::Case(b, those)) => {
                let mut pairs = these.iter().zip(those);
                a == b && these.len() == those.len() && pairs.all(|(a, b)| a.holds(b))
            }
            _ => false,
        }
    }

    /// How much it says: the more, the fewer states it stands for.
    fn says(&self) -> usize {
        match self {
            Shape::Any => 0,
            Shape::Word(_) => 1,
            Shape::Case(_, payload) => 1 + payload.iter().map(Shape::says).sum::<usize>(),
        }
    }

    /// Whether it stands for a single state.
    fn is_whole(&self) -> bool {
        match self {
            Shape::Any => false,
            Shape::Word(_) => true,
            Shape::Case(_, payload) => payload.iter().all(Shape::is_whole),
        }
    }

    fn text(&self) -> String {
        match self {
            Shape::Any => "_".to_string(),
            Shape::Word(word) => word.clone(),
            Shape::Case(case, payload) => {
                let payload = payload.iter().map(|of| " ".to_string() + &of.text());
                format!("({case}{})", payload.collect::<String>())
            }
        }
    }

    /// What is written in a box: without the bracket around it, and in another box only what that leaves open, where it
    /// is one thing.
    fn title(&self, around: Option<&Shape>) -> String {
        if let (Shape::Case(_, payload), Some(Shape::Case(_, those))) = (self, around) {
            let mut open = payload.iter().zip(those).filter(|(a, b)| a != b);
            if let (Some((this, that)), None) = (open.next(), open.next()) {
                return this.title(Some(that));
            }
        }
        let is_open = |of: &Shape| matches!(of, Shape::Case(_, payload) if payload.iter().all(|of| *of == Shape::Any));
        match self {
            Shape::Case(case, _) if is_open(self) => case.clone(),
            _ => {
                let text = self.text();
                let inner = text.strip_prefix('(').and_then(|of| of.strip_suffix(')'));
                short(inner.unwrap_or(&text), LONGEST)
            }
        }
    }
}

impl Machine {
    /// The diagram of the `states` at this node of the tree.
    pub(super) fn of(tree: &Tree, node: usize) -> Machine {
        let children = tree.children(node);
        let (start, groups) = parts(tree, children);
        let mut met: Vec<(Shape, Range<usize>)> = Vec::new();
        // The number of a box in the order in which they are met.
        let mut meets = |of: usize| {
            let shape = Shape::of(tree, of, 0);
            if shape == Shape::Any {
                return None;
            }
            let known = met.iter().position(|(known, _)| *known == shape);
            Some(known.unwrap_or_else(|| {
                met.push((shape, tree.nodes()[of].range()));
                met.len() - 1
            }))
        };
        // The groups come first, so that the boxes stand as they do.
        let from: Vec<Option<usize>> = groups
            .iter()
            .map(|&group| meets(*tree.call_of(group)?.first()?))
            .collect();
        let mut lines = Vec::new();
        for (&group, &from) in groups.iter().zip(&from) {
            let of = tree.call_of(group).and_then(|of| of.get(1..));
            for &line in of.unwrap_or(&[]) {
                let goal = tree.call_of(line).and_then(|of| of.get(1)).copied();
                let to = goal.and_then(&mut meets);
                lines.push(Line {
                    from,
                    to,
                    is_back: tree.head(line) == Some("back-to"),
                    words: words(tree, line, to.is_some()),
                    range: tree.nodes()[line].range(),
                });
            }
        }
        let start = start.and_then(&mut meets);
        let mut out = Machine {
            states: Vec::new(),
            lines,
            start,
        };
        out.puts_into_one_another(met);
        out
    }

    /// Whether the text says with which state it begins, so that the diagram says that whole.
    pub(super) fn says_its_start(&self) -> bool {
        self.start
            .is_some_and(|start| self.states[start].shape.is_whole())
    }

    /// Finds for each box the smallest one around it, and puts each before those in it.
    fn puts_into_one_another(&mut self, met: Vec<(Shape, Range<usize>)>) {
        let around: Vec<Option<usize>> = met
            .iter()
            .enumerate()
            .map(|(k, (shape, _))| {
                let others = met.iter().enumerate();
                let others = others.filter(|&(other, (of, _))| other != k && of.holds(shape));
                // Of several the first in the text that says the most.
                let nearest = others.rev().max_by_key(|(_, (of, _))| of.says());
                nearest.map(|(other, _)| other)
            })
            .collect();
        let mut inner = vec![Vec::new(); met.len()];
        let mut todo = Vec::new();
        for (k, around) in around.iter().enumerate() {
            match around {
                Some(around) => inner[*around].push(k),
                None => todo.push(k),
            }
        }
        todo.reverse();
        let mut now = vec![0; met.len()];
        while let Some(k) = todo.pop() {
            now[k] = self.states.len();
            let outer = around[k].map(|around| &met[around].0);
            let (shape, range) = met[k].clone();
            self.states.push(State {
                around: around[k].map(|around| now[around]),
                title: shape.title(outer),
                range,
                shape,
            });
            todo.extend(inner[k].iter().rev());
        }
        for line in &mut self.lines {
            line.from = line.from.map(|k| now[k]);
            line.to = line.to.map(|k| now[k]);
        }
        self.start = self.start.map(|k| now[k]);
    }
}

/// The start of a `states` and its groups, without `:events` and what follows it (STATES-01).
fn parts(tree: &Tree, children: &[usize]) -> (Option<usize>, Vec<usize>) {
    let rest = children.get(1..).unwrap_or(&[]);
    let (start, rest) = match rest.split_first() {
        Some((&start, rest)) if tree.keyword(start).is_none() => (Some(start), rest),
        _ => (None, rest),
    };
    let mut groups = Vec::new();
    let mut rest = rest.iter();
    while let Some(&k) = rest.next() {
        match tree.keyword(k) {
            Some(_) => drop(rest.next()),
            None => groups.push(k),
        }
    }
    (start, groups)
}

/// What stands behind the goal of a line: a message as it is, and the others behind their keyword. A line whose goal is
/// no box, or that is none at all, says that, too.
fn words(tree: &Tree, line: usize, has_a_goal: bool) -> String {
    let Some(&[_, goal, ref rest @ ..]) = tree.call_of(line) else {
        return short(&tree.text(line), LONGEST);
    };
    let bare = |node: usize| {
        let text = tree.text(node);
        let is_bare = tree.call_of(node).is_some_and(|of| of.len() == 1);
        match text.strip_prefix('(').and_then(|of| of.strip_suffix(')')) {
            Some(inner) if is_bare => inner.to_string(),
            _ => text,
        }
    };
    let mut out: Vec<String> = Vec::new();
    let mut is_a_message = false;
    for &k in rest {
        match tree.keyword(k) {
            Some(":on") => is_a_message = true,
            Some(word) => out.push(word.trim_start_matches(':').to_string()),
            None if std::mem::take(&mut is_a_message) => out.push(bare(k)),
            None => out.push(tree.text(k)),
        }
    }
    if !has_a_goal {
        out.push(format!("→ {}", bare(goal)));
    }
    short(&out.join(" "), LONGEST)
}
