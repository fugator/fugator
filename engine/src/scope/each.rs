//! `for-each` (`48-for-each`): the form, its binders and what stands around its body (EACH-04,
//! EACH-08, EACH-11, EACH-14, EACH-40, COLL-56, COLL-58, LET-15, FORM-01).
//!
//! Its body is a context of `(entered?)` as the branch of an `if` is one (EACH-14): the first
//! expression of the body stands for it, wherever a branch is named.

use super::{Context, Frame, Role, Scoped, Step, Target, Walk};
use crate::leaf::{self, Kind};
use crate::read::Item;

/// A `for-each` as it is written.
struct Parts {
    /// The binder of each collection and the collection.
    pairs: Vec<(usize, usize)>,
    index: Option<usize>,
    key: Option<usize>,
    wrap: Option<usize>,
    body: Vec<usize>,
}

impl<'t, 'a> Walk<'t, 'a> {
    /// `(for-each [name collection … :index name :key expression :wrap true] body…)`; none where
    /// it is not written as one.
    fn each_parts(&self, children: &[usize]) -> Option<Parts> {
        let [_, vector, body @ ..] = children else {
            return None;
        };
        let entries = self.square(*vector)?;
        if body.is_empty() || !entries.len().is_multiple_of(2) {
            return None;
        }
        let mut parts = Parts {
            pairs: Vec::new(),
            index: None,
            key: None,
            wrap: None,
            body: body.to_vec(),
        };
        for &[name, value] in entries.as_chunks().0 {
            let kind = self.leaf(name).map(|text| (leaf::kind(text), text));
            let option = match kind {
                Some((Kind::Name | Kind::Blank, _)) => {
                    parts.pairs.push((name, value));
                    continue;
                }
                Some((Kind::Keyword, ":index")) => &mut parts.index,
                Some((Kind::Keyword, ":key")) => &mut parts.key,
                Some((Kind::Keyword, ":wrap")) => &mut parts.wrap,
                _ => return None,
            };
            if option.replace(value).is_some() {
                return None;
            }
        }
        let named = |&k: &usize| {
            self.leaf(k)
                .is_some_and(|text| matches!(leaf::kind(text), Kind::Name | Kind::Blank))
        };
        (!parts.pairs.is_empty() && parts.index.as_ref().is_none_or(named)).then_some(parts)
    }

    /// The collections are read outside; the key and the body see the binders (EACH-13).
    pub(super) fn each_form(&mut self, node: usize, children: &[usize], context: Context) {
        let Some(parts) = self.each_parts(children) else {
            return self.broken(node, "E-FORM-03", &[], context);
        };
        // EACH-04 knows no other value of `:wrap`.
        if parts.wrap.is_some_and(|k| self.leaf(k) != Some("true")) {
            return self.broken(node, "E-FORM-03", &[], context);
        }
        let collections: Vec<usize> = parts.pairs.iter().map(|&(_, k)| k).collect();
        self.out.roles[node] = Role::ForEach {
            pairs: parts.pairs,
            index: parts.index,
            key: parts.key,
            wrap: parts.wrap.is_some(),
            body: parts.body,
        };
        self.steps.push(Step::Leave(node));
        self.steps.push(Step::Elements(node, context));
        for &collection in collections.iter().rev() {
            self.steps.push(Step::Enter(collection, context));
        }
    }

    /// The collections are behind: what stands in a `for-each` for each of its elements.
    pub(super) fn elements(&mut self, node: usize, context: Context) {
        let Role::ForEach {
            pairs,
            index,
            key,
            body,
            ..
        } = &self.out.roles[node]
        else {
            unreachable!("the walk is in a for-each")
        };
        let (key, body) = (*key, body.clone());
        let names = pairs.iter().map(|&(name, _)| name);
        let binders: Vec<usize> = names.chain(*index).collect();
        for &binder in &binders {
            self.out.roles[binder] = Role::Element;
            self.out.order.push(binder);
        }
        let frame = self.frames.len();
        // EACH-40: each later binder of a name has a finding.
        let names = self.parameters(node, &binders, body[0], frame);
        self.frames.push(Frame {
            ready: usize::MAX,
            names,
        });
        self.steps.push(Step::Exit(frame));
        let inside = context.inside(body[0]);
        for &expression in body.iter().rev() {
            self.steps.push(Step::Enter(expression, inside));
        }
        // No state arises behind `:key`, that of a binder neither (COLL-58).
        if let Some(key) = key {
            self.steps.push(Step::FunctionDone);
            self.steps.push(Step::Enter(key, context));
            self.steps.push(Step::Function(node));
        }
    }

    /// What the text shows of each `for-each`: whether its elements have state, and the hint at a `:wrap` over one
    /// collection (EACH-11).
    pub(super) fn hints_of_for_each(&mut self) {
        let mut roles = self.out.roles.iter();
        if !roles.any(|role| matches!(role, Role::ForEach { .. } | Role::Sequence(_))) {
            return;
        }
        (self.out.state_of_elements, self.out.state_inside) = self.state_of_elements();
        let over_a_hole = |role: &Role| match role {
            Role::Prev {
                target: Target::Unsaid(leaf),
                delay: Some(_),
                ..
            } => self.is_a_hole(*leaf),
            _ => false,
        };
        let roles = self.out.roles.iter().enumerate();
        let over_holes = roles.filter(|(_, role)| over_a_hole(role));
        self.out.starts_over_holes = over_holes.map(|(node, _)| node).collect();
        for node in 0..self.out.roles.len() {
            if let Role::ForEach {
                pairs, wrap: true, ..
            } = &self.out.roles[node]
                && pairs.len() == 1
            {
                self.found("W-HINWEIS-06", self.line(node));
            }
        }
    }

    /// For each `for-each`, whether state arises for each of its elements: a cell in its body, or the bit of a
    /// context that something in it reads (EACH-12, EACH-39). And for each node whether state arises in it.
    fn state_of_elements(&self) -> (Vec<bool>, Vec<bool>) {
        let nodes = self.tree.nodes();
        let mut state = vec![false; nodes.len()];
        // For each node what state is in it: 0 for none, else one more than the innermost form
        // whose name a cell belongs to, or the greatest number for state of the node itself.
        let mut most = vec![0usize; nodes.len()];
        for id in (0..nodes.len()).rev() {
            most[id] = match &self.out.roles[id] {
                Role::Prev {
                    target: Target::Name(used),
                    delay: None,
                    ..
                } => self.out.bindings[self.out.uses[*used].binding].form() + 1,
                Role::Prev { .. } if self.out.unbound.contains(&id) => 0,
                role if role.is_state(self.tree) => usize::MAX,
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    let defop = &self.out.defops[*defop];
                    if defop.stateful || defop.reads {
                        usize::MAX
                    } else {
                        0
                    }
                }
                Role::ForEach { body, .. } => {
                    state[id] = body.iter().any(|&k| most[k] > id);
                    0
                }
                _ => 0,
            };
            if let Item::Seq { children, .. } = &nodes[id].item {
                for &child in children {
                    most[id] = most[id].max(most[child]);
                }
            }
        }
        let inside = most.iter().enumerate();
        (state, inside.map(|(id, &most)| most > id).collect())
    }
}

/// The state that arises at a place of the text.
#[derive(Default)]
pub(crate) struct StateAt {
    /// The form to which a cell belongs that a `prev` has, or a call of an operator with one: that which
    /// binds its name, else the place itself.
    pub(crate) cell: Option<usize>,
    /// Another one, such as that of an `every-when` or the bit that `(entered?)` reads.
    pub(crate) other: bool,
}

impl Scoped {
    /// Whether the elements of this `for-each` hold something from one tick to the next.
    pub(crate) fn elements_hold(&self, id: usize) -> bool {
        let starts = &self.starts_over_holes;
        let next = starts.partition_point(|&start| start < id);
        let holds_a_start = || starts.get(next).is_some_and(|&start| start < self.ends[id]);
        self.state_of_elements[id] || holds_a_start()
    }

    pub(crate) fn state_at(&self, node: usize) -> StateAt {
        match &self.roles[node] {
            Role::Prev {
                target: Target::Name(used),
                delay: None,
                ..
            } => StateAt {
                cell: Some(self.bindings[self.uses[*used].binding].form()),
                other: false,
            },
            Role::Prev { .. } if self.unbound.contains(&node) => StateAt::default(),
            Role::Prev { .. } => StateAt {
                cell: Some(node),
                other: false,
            },
            Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                let defop = &self.defops[*defop];
                StateAt {
                    cell: defop.stateful.then_some(node),
                    other: defop.reads,
                }
            }
            Role::EveryWhen { .. } | Role::Entered { .. } => StateAt {
                cell: None,
                other: true,
            },
            role => StateAt {
                cell: None,
                other: role.cells() > 0,
            },
        }
    }
}
