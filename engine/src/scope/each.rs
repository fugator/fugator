//! `for-each` (`48-for-each`): the form, its binders and what stands around its body (EACH-04,
//! EACH-08, EACH-11, EACH-14, EACH-40, COLL-56, COLL-58, LET-15, FORM-01).
//!
//! Its body is a context of `(entered?)` as the branch of an `if` is one (EACH-14): the first
//! expression of the body stands for it, wherever a branch is named.

use super::{COLLECTION_FINDINGS, Context, ElementState, Frame, Role, Step, Target, Walk, finding};
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item};

/// The box of the model for a binder that takes its element apart.
const DESTRUCTURING: &str = "destructuring";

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
        let Item::Seq {
            bracket: Bracket::Square,
            children: entries,
        } = &self.tree.nodes()[*vector].item
        else {
            return None;
        };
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
                None | Some((Kind::Name | Kind::Blank, _)) => {
                    parts.pairs.push((name, value));
                    continue;
                }
                Some((Kind::Keyword, ":index")) => &mut parts.index,
                Some((Kind::Keyword, ":key")) => &mut parts.key,
                Some((Kind::Keyword, ":wrap")) => &mut parts.wrap,
                Some(_) => return None,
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
            self.broken(node, "E-FORM-03");
            self.hidden(children);
            return;
        };
        if parts
            .pairs
            .iter()
            .any(|&(name, _)| self.leaf(name).is_none())
        {
            self.out.boxed.get_or_insert(DESTRUCTURING);
            self.out.roles[node] = Role::Broken;
            self.out.order.push(node);
            return;
        }
        // EACH-04 knows no other value of `:wrap`.
        if parts.wrap.is_some_and(|k| self.leaf(k) != Some("true")) {
            self.out
                .findings
                .push(finding("E-FORM-03", self.line(node)));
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
        let of: Vec<(usize, Option<usize>)> = pairs
            .iter()
            .map(|&(name, collection)| (name, Some(collection)))
            .chain(index.map(|name| (name, None)))
            .collect();
        for &(binder, collection) in &of {
            self.out.roles[binder] = Role::Element(collection);
            self.out.order.push(binder);
        }
        let binders: Vec<usize> = of.iter().map(|&(name, _)| name).collect();
        let frame = self.frames.len();
        // EACH-40: each later binder of a name has a finding.
        let names = self.parameters(node, &binders, frame);
        self.frames.push(Frame {
            ready: usize::MAX,
            in_body: false,
            names,
        });
        self.steps.push(Step::Exit(frame));
        let inside = Context {
            branch: Some(body[0]),
            reader: None,
            through: Some(body[0]),
            ..context
        };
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

    /// The hints on a `for-each` that need no types: `:wrap` over one collection (EACH-11), and a
    /// `:key` where the body has no state and nothing stands in it (COLL-56).
    pub(super) fn hints_of_for_each(&mut self) {
        if !self
            .out
            .roles
            .iter()
            .any(|r| matches!(r, Role::ForEach { .. }))
        {
            return;
        }
        self.out.state_of_elements = self.state_of_elements();
        let standing = self.standing();
        // What a `pulse-every` written wrong counts, no rule says, also not whether that is state.
        let miscounts = (0..self.out.roles.len()).any(|id| {
            matches!(self.out.roles[id], Role::Misused)
                && matches!(&self.tree.nodes()[id].item, Item::Seq { children, .. }
                    if self.leaf(children[0]) == Some("pulse-every"))
        });
        for node in 0..self.out.roles.len() {
            let Role::ForEach {
                ref pairs,
                key,
                wrap,
                ..
            } = self.out.roles[node]
            else {
                continue;
            };
            let line = self.line(node);
            if wrap && pairs.len() == 1 {
                self.out.findings.push(finding("W-HINWEIS-06", line));
            }
            if key.is_some() && !standing[node] {
                match self.out.state_of_elements[node] {
                    ElementState::None if miscounts => self.unstated(COLLECTION_FINDINGS),
                    ElementState::None => self.out.findings.push(finding("W-HINWEIS-01", line)),
                    // COLL-56 and EACH-39 do not name a bare name, FN-16 no state.
                    ElementState::Named => self.unstated(COLLECTION_FINDINGS),
                    ElementState::Some => {}
                }
            }
        }
    }

    /// For each `for-each`, what state arises for each of its elements: a cell in its body, or the
    /// bit of a context that something in it reads (EACH-12, EACH-39).
    fn state_of_elements(&self) -> Vec<ElementState> {
        let nodes = self.tree.nodes();
        let mut state = vec![ElementState::None; nodes.len()];
        // For each node what state is in it: 0 for none, else one more than the innermost form
        // whose name a cell belongs to, or the greatest number for state of the node itself.
        let mut most = vec![0usize; nodes.len()];
        // For each node, whether a bare name reads in it.
        let mut named = vec![false; nodes.len()];
        for id in (0..nodes.len()).rev() {
            let defops = &self.out.defops;
            let own = match &self.out.roles[id] {
                Role::Prev {
                    target: Target::Name(used),
                    delay: None,
                    ..
                } => self.out.bindings[self.out.uses[*used].binding].form() + 1,
                Role::Prev { .. }
                | Role::EveryWhen { .. }
                | Role::Pulse(_)
                | Role::Entered { .. } => usize::MAX,
                Role::Call { defop, .. }
                    if defops[*defop].stateful || defops[*defop].reads_itself =>
                {
                    usize::MAX
                }
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    named[id] = defops[*defop].reads;
                    0
                }
                Role::ForEach { body, .. } => {
                    state[id] = if body.iter().any(|&k| most[k] > id) {
                        ElementState::Some
                    } else if body.iter().any(|&k| named[k]) {
                        ElementState::Named
                    } else {
                        ElementState::None
                    };
                    0
                }
                _ => 0,
            };
            most[id] = own;
            if let Item::Seq { children, .. } = &nodes[id].item {
                for &child in children {
                    most[id] = most[id].max(most[child]);
                    named[id] |= named[child];
                }
            }
        }
        state
    }
}
