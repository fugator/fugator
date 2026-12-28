//! Names, `let` and `do` (`30-names`): which binding a name means, and the circles (LET-01 to LET-04,
//! LET-10, LET-14, LET-17 to LET-19, CYCLE-01 to CYCLE-05).

use std::collections::{HashMap, HashSet};

use super::definitions::Meaning;
use super::{Binding, CORE_FORMS, Context, Frame, Role, Scoped, Step, Use, Walk};
use crate::leaf::{self, Kind};
use crate::module::Prefix;
use crate::part;
use crate::read::Tree;

/// The pairs of name and expression of a `let`, and its body.
struct Parts {
    pairs: Vec<(usize, usize)>,
    body: Vec<usize>,
}

/// What a name means where it stands.
struct Meant {
    binding: usize,
    /// The binding comes later than the reference (LET-03).
    forward: bool,
    /// It can be the later name of a `let` or one further out (LET-04).
    ambiguous: bool,
}

impl Scoped {
    /// The expression of the binding that this name means, where a `let` binds it and the leaf is
    /// the name alone.
    pub(crate) fn expression_of(&self, tree: &Tree<'_>, node: usize) -> Option<usize> {
        let text = tree.leaf(node)?;
        self.let_by(node).filter(|_| leaf::kind(text) == Kind::Name)
    }

    /// The value of the `match` whose pattern binds the name at this leaf.
    pub(crate) fn matched_by(&self, tree: &Tree<'_>, node: usize) -> Option<usize> {
        let Role::Name(used) = self.roles[node] else {
            return None;
        };
        let is_a_name = leaf::kind(tree.leaf(node)?) == Kind::Name;
        match self.roles[self.bindings[self.uses[used].binding].form] {
            Role::Branch {
                value, fade: None, ..
            } if is_a_name => Some(value),
            _ => None,
        }
    }

    /// The expression that a `let` binds to the name at this leaf, or to that before the first point of the
    /// field path there.
    fn let_by(&self, node: usize) -> Option<usize> {
        let Role::Name(used) = self.roles[node] else {
            return None;
        };
        let binding = &self.bindings[self.uses[used].binding];
        self.roles[binding.form]
            .is_let()
            .then_some(binding.expression)
    }

    /// The expression that a use of a name stands for, also through further names: the name itself where no `let`
    /// binds it.
    pub(crate) fn behind_a_use(&self, used: usize) -> usize {
        let used = &self.uses[used];
        let binding = &self.bindings[used.binding];
        match self.roles[binding.form].is_let() {
            true => self.behind_names(binding.expression),
            false => used.node,
        }
    }

    /// The expression that the name here stands for, also through further names; anything else is itself.
    pub(crate) fn behind_names(&self, node: usize) -> usize {
        let mut seen = HashSet::new();
        let next = |&node: &usize| self.let_by(node).filter(|_| seen.insert(node));
        std::iter::successors(Some(node), next)
            .last()
            .expect("itself")
    }
}

impl<'t, 'a> Walk<'t, 'a> {
    /// The use a name makes, or none where nothing in sight binds it.
    pub(super) fn resolve(
        &mut self,
        node: usize,
        name: &str,
        context: Context,
        in_prev: bool,
    ) -> Option<usize> {
        // What a form binds hides no name behind the prefix of a module (MOD-21).
        let bound = (!self.has_a_prefix(node)).then(|| self.binding_of(name, in_prev));
        let Some(meant) = bound.flatten() else {
            self.is_unbound(node);
            if self.definitions.holes.contains_key(name) {
                self.out.holes.insert(node);
            }
            return None;
        };
        let Meant {
            binding,
            forward,
            ambiguous,
        } = meant;
        // A parameter that is no name yet is one of the `defop` whose default this is (DEFOP-39).
        let form = self.out.bindings[binding].form;
        let is_unseen = forward && matches!(self.out.roles[form], Role::Defop(_));
        if is_unseen {
            self.found("E-NAME-01", self.line(node));
        }
        if ambiguous {
            self.found("E-NAME-03", self.line(node));
        }
        if self.is_like_a_type(form) {
            self.unstated(part::FAULT);
        }
        self.out.uses.push(Use {
            node,
            binding,
            forward,
            in_prev,
            is_unseen,
            owner: context.owner,
        });
        Some(self.out.uses.len() - 1)
    }

    /// Whether the name here stood behind the prefix of a module that has it.
    pub(super) fn has_a_prefix(&self, node: usize) -> bool {
        self.tree.nodes()[node].prefix().is_some()
    }

    /// What the program defines under the name here, unless it stood behind the prefix of a module of the library
    /// (MOD-21).
    pub(super) fn defined(&self, node: usize, name: &str) -> Option<Meaning> {
        let is_of_the_library = self.tree.nodes()[node].prefix() == Some(Prefix::OfTheLibrary);
        let meaning = self.definitions.meanings.get(name);
        meaning.filter(|_| !is_of_the_library).copied()
    }

    /// Whether a form around binds the name here.
    pub(super) fn is_hidden_here(&self, node: usize, name: &str) -> bool {
        !self.has_a_prefix(node) && self.sight.get(name).is_some_and(|of| !of.is_empty())
    }

    /// Brings the name of a binding into sight, at this place in its form. One with the prefix of a module is not the name
    /// behind it, and none that a word could mean (MOD-24).
    pub(super) fn comes_into_sight(&mut self, frame: usize, pair: usize, binding: usize) {
        let leaf = self.out.bindings[binding].name;
        if self.has_a_prefix(leaf) {
            return;
        }
        let name = self.leaf(leaf).expect("a name");
        let bound = self.sight.entry(name).or_default();
        bound.push((frame, pair, binding));
    }

    /// The names of a form are no longer in sight.
    pub(super) fn leave_frame(&mut self, frame: usize) {
        for binding in std::mem::take(&mut self.frames[frame].names) {
            let leaf = self.out.bindings[binding].name;
            if !self.has_a_prefix(leaf) {
                let name = self.leaf(leaf).expect("a name");
                self.sight.get_mut(name).expect("it is in sight").pop();
            }
        }
    }

    /// Whether this is a method that is called `defenum` or `defrecord`, in an instance of an interface that has it or
    /// is not written as it must be. The model takes a parameter of it for the name of a case or a record (REC-16,
    /// ENUM-05).
    fn is_like_a_type(&self, form: usize) -> bool {
        let tree = self.tree;
        let head = tree.head(form);
        let head = head.filter(|head| matches!(*head, "defenum" | "defrecord"));
        let Some((method, instance)) = head.zip(tree.parent(form)) else {
            return false;
        };
        let name = tree.children(instance).get(1);
        name.and_then(|&name| tree.leaf(name)).is_some_and(|name| {
            let interface = self.definitions.interfaces.get(name);
            let interface = interface.map(|&of| &self.out.interfaces[of]);
            interface.is_some_and(|of| of.has(tree, method))
                || self.definitions.holes.contains_key(name)
        })
    }

    /// Whether a name means a binding here.
    pub(super) fn has_a_binding(&self, name: &str) -> bool {
        self.binding_of(name, false).is_some()
    }

    /// Which binding a name means: from the inside out the first that has its value, in one form the first
    /// of the name (LET-06, LET-18); else the innermost that comes later (LET-17). What a `prev` or a
    /// `readback` looks back at means the innermost form that binds the name, also where its binding comes
    /// later (LET-03, LET-04).
    fn binding_of(&self, name: &str, in_prev: bool) -> Option<Meant> {
        let entries = self.sight.get(name)?;
        let mut later = None;
        let mut end = entries.len();
        while let Some(&(frame, ..)) = end.checked_sub(1).map(|last| &entries[last]) {
            let first = entries[..end].partition_point(|&(other, ..)| other < frame);
            let (_, pair, binding) = entries[first];
            let is_ready = pair < self.frames[frame].ready;
            if is_ready || in_prev {
                return Some(Meant {
                    binding,
                    forward: !is_ready && first == 0,
                    ambiguous: !is_ready && first > 0,
                });
            }
            later = later.or(Some(binding));
            end = first;
        }
        later.map(|binding| Meant {
            binding,
            forward: true,
            ambiguous: false,
        })
    }

    /// Notes what a name means in a form where the checker does not look: its type may be fixed there
    /// (FIND-04, FIND-14), unless the form gives itself one of these names.
    pub(super) fn may_be_fixed(&mut self, leaf: usize, own: &HashSet<&str>) {
        let text = self.leaf(leaf).expect("a leaf");
        let name = match leaf::kind(text) {
            Kind::Name => text,
            Kind::FieldPath => text.split('.').next().unwrap_or(""),
            _ => return,
        };
        let is_seen = !self.has_a_prefix(leaf) && !own.contains(name);
        if let Some(meant) = self.binding_of(name, false).filter(|_| is_seen) {
            self.out.under_unknown.push(meant.binding);
        }
    }

    /// An expression in a hole here may fix the type of every name that it can use, but not of one in whose value the
    /// hole stands (TYPE-35).
    pub(super) fn under_a_hole(&mut self, node: usize) {
        let in_sight = self.sight.keys();
        let meant = in_sight.filter_map(|name| self.binding_of(name, false));
        let mut bindings: Vec<usize> = meant.map(|meant| meant.binding).collect();
        bindings.retain(|&binding| {
            let of = &self.out.bindings[binding];
            let value = of.expression..self.out.ends[of.expression];
            !(self.out.roles[of.form].is_let() && value.contains(&node))
        });
        bindings.sort_unstable();
        let (missed, seen): (Vec<usize>, Vec<usize>) = bindings
            .into_iter()
            .partition(|&binding| self.is_missed_there(binding, node));
        self.out.under_unknown.extend(seen);
        self.out.missed_there.extend(missed);
    }

    /// Whether the model takes this hole for one in the value of a name in a pattern: it looks for that value where
    /// a `let` has it, and in the branch of a `match` a part of the expression stands there.
    fn is_missed_there(&self, binding: usize, hole: usize) -> bool {
        let of = &self.out.bindings[binding];
        let &[pattern, expression, ..] = self.tree.children(of.form) else {
            return false;
        };
        if !(pattern..self.out.ends[pattern]).contains(&of.name) {
            return false;
        }
        let before = self.out.bindings[..binding].iter().rev();
        let index = before.take_while(|other| other.form == of.form).count();
        let part = self.tree.children(expression).get(2 * index + 1);
        part.is_some_and(|&part| (part..self.out.ends[part]).contains(&hole))
    }

    /// The pairs and the body of a `let` that is written as one (LET-01, LET-13).
    fn parts(&self, children: &[usize]) -> Option<Parts> {
        let [_, vector, body @ ..] = children else {
            return None;
        };
        let entries = self.square(*vector)?;
        let (pairs, rest) = entries.as_chunks();
        let is_named = |&[name, _]: &[usize; 2]| self.tree.is_name_or_blank(name);
        if body.is_empty() || !rest.is_empty() || !pairs.iter().all(is_named) {
            return None;
        }
        Some(Parts {
            pairs: pairs
                .iter()
                .map(|&[name, expression]| (name, expression))
                .collect(),
            body: body.to_vec(),
        })
    }

    pub(super) fn binding_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some(Parts { pairs, body }) = self.parts(children) else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        let frame = self.frames.len();
        let mut names = Vec::new();
        let mut before = HashSet::new();
        let mut contexts = vec![
            Context {
                owner: None,
                ..context
            };
            pairs.len()
        ];
        for (pair, &(name, expression)) in pairs.iter().enumerate() {
            let text = self.leaf(name).expect("a name or _");
            // _ binds nothing (LET-09), and its expression belongs to no binding.
            if leaf::kind(text) == Kind::Blank {
                contexts[pair].is_for_nobody = true;
                continue;
            }
            let binding = self.out.bindings.len();
            self.out.bindings.push(Binding {
                name,
                expression,
                reads: expression,
                form: node,
                looked: false,
                shows_its_cell: false,
            });
            contexts[pair].owner = Some(binding);
            names.push(binding);
            self.comes_into_sight(frame, pair, binding);
            self.is_bound(name, text);
            if !before.insert((self.has_a_prefix(name), text)) {
                self.found("E-NAME-02", self.line(name));
            }
        }
        self.out.roles[node] = Role::Body {
            bound: pairs.iter().map(|p| p.1).collect(),
            body: body.clone(),
        };
        self.frames.push(Frame { ready: 0, names });
        self.steps.push(Step::Exit(frame));
        self.steps.push(Step::Leave(node));
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, context));
        }
        for (pair, &(_, expression)) in pairs.iter().enumerate().rev() {
            self.steps.push(Step::Ready(frame, pair + 1));
            self.steps.push(Step::Enter(expression, contexts[pair]));
        }
    }

    /// The findings on a name that something in the program binds: no program binds the name of a core
    /// form (LET-10).
    pub(super) fn is_bound(&mut self, leaf: usize, text: &str) {
        if CORE_FORMS.contains(&text) && !self.has_a_prefix(leaf) {
            self.found("E-NAME-04", self.line(leaf));
        }
    }

    /// The findings that need the whole graph: circles and references that look forward.
    pub(super) fn circles(&mut self) {
        let count = self.out.bindings.len();
        // A binding needs what a reference in its own expression means (CYCLE-01).
        let mut needs = vec![Vec::new(); count];
        for used in self.out.uses.iter().filter(|used| !used.in_prev) {
            if let Some(owner) = used.owner {
                needs[owner].push(used.binding);
            }
        }
        let circle = circles(&needs);
        self.out.on_circle = circle.iter().map(Option::is_some).collect();

        // One finding for each circle, in the first line of its names (CYCLE-03, CYCLE-04).
        let mut lines: HashMap<usize, u32> = HashMap::new();
        for (binding, group) in circle.iter().enumerate() {
            let line = self.line(self.out.bindings[binding].name);
            if let &Some(group) = group {
                let first = lines.entry(group).or_insert(line);
                *first = line.min(*first);
            }
        }
        for line in lines.into_values() {
            self.found("E-KAUSAL-01", line);
        }

        // A reference that looks forward is an error (LET-03), unless both ends lie on one circle, which is
        // reported instead (CYCLE-02, CYCLE-05).
        let uses = self.out.uses.iter();
        let early = uses.filter(|used| used.forward && !used.in_prev && !used.is_unseen);
        let early = early.filter(|used| {
            let from = used.owner.and_then(|owner| circle[owner]);
            from.is_none() || from != circle[used.binding]
        });
        let lines: Vec<u32> = early.map(|used| self.line(used.node)).collect();
        for line in lines {
            self.found("E-NAME-01", line);
        }
        // A name that is read too early has its finding already (TYPE-36).
        let uses = self.out.uses.iter().filter(|used| used.forward);
        let early: HashSet<usize> = uses.map(|used| used.node).collect();
        for node in std::mem::take(&mut self.no_words) {
            if !early.contains(&node) {
                self.found("E-TYP-09", self.line(node));
            }
        }
    }

    /// `(do a …)` stands for `(let [] a …)` (LET-14).
    pub(super) fn do_form(&mut self, node: usize, children: &[usize], context: Context) {
        let body = &children[1..];
        if body.is_empty() {
            self.out.order.push(node);
            self.out.roles[node] = Role::miscalled(&[]);
            return;
        }
        self.out.roles[node] = Role::Body {
            bound: Vec::new(),
            body: body.to_vec(),
        };
        self.children(node, body, context);
    }
}

impl Scoped {
    /// For each name whether its form binds it twice (E-NAME-02).
    pub(crate) fn bound_twice(&self, tree: &Tree<'_>) -> Vec<bool> {
        let place = |of: &Binding| (of.form(), tree.leaf(of.name).unwrap_or(""));
        let mut counts: HashMap<(usize, &str), u32> = HashMap::new();
        for of in &self.bindings {
            *counts.entry(place(of)).or_insert(0) += 1;
        }
        let bindings = self.bindings.iter();
        bindings.map(|of| counts[&place(of)] > 1).collect()
    }
}

/// For each node of a graph the circle it lies on, named by one of its members; none for a node
/// on no circle. Tarjan's way through the strongly connected parts, with a stack of its own.
pub(crate) fn circles(edges: &[Vec<usize>]) -> Vec<Option<usize>> {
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
