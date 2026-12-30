//! Which literals are of structure (SWAP-24 to SWAP-27): those that change the number, the size or the
//! keys of what holds state, and not only a value.
//!
//! From the places that SWAP-25 names it goes to what gives them their values: through the names of a
//! `let` and of a `for-each`, the elements of a list, the parameters of an operator (SWAP-26) and the
//! operators that compute. Where the way leads further, each literal that the value may depend on may be
//! of structure, and which of them are, no rule says.

use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use std::sync::Arc;

use super::Side;
use crate::read::Tree;
use crate::scope::Role;

/// The options that name a capacity, an upper bound or a variant.
const FIXING: [&str; 3] = [":capacity", ":max", ":depth"];
/// The forms of a size.
const MEASURES: [&str; 3] = ["rel", "pixels", "vox"];
/// The forms with a number of steps, and at which place it stands.
const COUNTS: [(&str, usize); 4] = [
    ("range", 0),
    ("iterate", 1),
    ("iterate-all", 1),
    ("bounded", 1),
];
/// The forms that say how many elements.
const LENGTHS: [&str; 3] = ["take", "take-last", "drop-last"];
/// The operators that compute.
const COMPUTING: [&str; 8] = ["+", "-", "*", "/", "mod", "<", "=", "not"];

/// How many nodes the walks over what a value may depend on visit together at most. Beyond that every
/// literal counts as one that may be of structure, which can only make the swap stop more often.
const MOST_VISITS: usize = 1 << 22;

/// Whether a literal is of structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Sure {
    /// It is one of a value.
    Value,
    /// No rule says it.
    Open,
    Structure,
}

/// Where the names and the operators of a version get their values.
pub(super) struct Origins<'v> {
    pub(super) side: Side<'v>,
    pub(super) names: Arc<Names>,
}

impl Deref for Origins<'_> {
    type Target = Names;

    fn deref(&self) -> &Names {
        &self.names
    }
}

/// What the names of a version mean, and where each is used.
pub(super) struct Names {
    /// The binding that the leaf of a name means.
    bindings: HashMap<usize, usize>,
    /// The leaves that mean each binding.
    uses: Vec<Vec<usize>>,
    /// The operator that the leaf of a name means.
    operators: HashMap<usize, usize>,
    /// The calls of each operator.
    calls: Vec<Vec<usize>>,
    /// Whether each operator also stands somewhere as a function.
    is_a_function: Vec<bool>,
}

/// The arguments of a call, and its options, each word with its value.
type Parts<'v> = (Vec<usize>, Vec<(&'v str, usize)>);

/// What a value may depend on.
pub(super) enum Depends {
    /// These nodes, in the order of a walk.
    On(Vec<usize>),
    /// The whole program.
    OnAll,
}

impl Names {
    pub(super) fn of(side: Side<'_>) -> Names {
        let scoped = side.scoped;
        let mut out = Names {
            bindings: scoped.uses.iter().map(|of| (of.node, of.binding)).collect(),
            uses: vec![Vec::new(); scoped.bindings.len()],
            operators: HashMap::new(),
            calls: vec![Vec::new(); scoped.defops.len()],
            is_a_function: vec![false; scoped.defops.len()],
        };
        for used in &scoped.uses {
            out.uses[used.binding].push(used.node);
        }
        for (node, role) in scoped.roles.iter().enumerate() {
            match role {
                Role::Call { defop, .. } => {
                    out.operators.insert(side.tree.children(node)[0], *defop);
                    out.calls[*defop].push(node);
                }
                Role::Bare { defop, .. } => {
                    out.operators.insert(node, *defop);
                    out.is_a_function[*defop] = true;
                }
                _ => {}
            }
        }
        out
    }
}

impl<'v> Origins<'v> {
    /// The head of a call of a built-in form.
    pub(super) fn built_in(&self, node: usize) -> Option<&'v str> {
        let tree: &'v Tree<'v> = self.side.tree;
        let head = *tree.call_of(node)?.first()?;
        let means = self.bindings.contains_key(&head) || self.operators.contains_key(&head);
        tree.leaf(head).filter(|_| !means)
    }

    pub(super) fn computes(&self, node: usize) -> bool {
        self.built_in(node)
            .is_some_and(|head| COMPUTING.contains(&head))
    }

    /// The binding that the name at this leaf means.
    pub(super) fn binding(&self, node: usize) -> Option<usize> {
        self.bindings.get(&node).copied()
    }

    /// The first leaf that means this binding.
    pub(super) fn first_use(&self, binding: usize) -> Option<usize> {
        self.uses[binding].first().copied()
    }

    /// The leaves that mean this binding.
    pub(super) fn uses(&self, binding: usize) -> &[usize] {
        &self.uses[binding]
    }

    /// What a `let` binds to a name.
    pub(super) fn bound(&self, binding: usize) -> Option<usize> {
        let scoped = self.side.scoped;
        let of = &scoped.bindings[binding];
        scoped.roles[of.form()].is_let().then_some(of.expression)
    }

    /// What gives a name its value: what a `let` binds to it, or the collection from which a `for-each`
    /// takes it.
    pub(super) fn given(&self, binding: usize) -> Option<usize> {
        let of = &self.side.scoped.bindings[binding];
        match &self.side.scoped.roles[of.form()] {
            Role::ForEach { pairs, .. } => {
                let mut pairs = pairs.iter();
                pairs.find(|(name, _)| *name == of.name).map(|&(_, of)| of)
            }
            _ => self.bound(binding),
        }
    }

    /// The operator on the top level of which this is a parameter, and which of them it is.
    fn parameter(&self, binding: usize) -> Option<(usize, usize)> {
        let scoped = self.side.scoped;
        let of = &scoped.bindings[binding];
        let Role::Defop(operator) = scoped.roles[of.form()] else {
            return None;
        };
        let defop = &scoped.defops[operator];
        let is_followed = !defop.free && !self.is_a_function[operator];
        let index = defop.params.iter().position(|&leaf| leaf == of.name)?;
        is_followed.then_some((operator, index))
    }

    /// What this call hands to a parameter.
    fn handed(&self, call: usize, index: usize) -> Option<usize> {
        match &self.side.scoped.roles[call] {
            Role::Call { args, .. } => args.get(index).copied(),
            _ => None,
        }
    }

    /// What this call hands to a parameter of the operator that it calls.
    pub(super) fn handed_by(&self, call: usize, binding: usize) -> Option<usize> {
        let (operator, index) = self.parameter(binding)?;
        let is_its_call = self.calls[operator].binary_search(&call).is_ok();
        is_its_call.then(|| self.handed(call, index))?
    }

    /// What gives an expression its value; none where the way leads further.
    fn followed(&self, node: usize) -> Option<Vec<usize>> {
        let tree = self.side.tree;
        if tree.name(node).is_some() {
            let binding = self.binding(node)?;
            if let Some(value) = self.given(binding) {
                return Some(vec![value]);
            }
            let (operator, index) = self.parameter(binding)?;
            let calls = self.calls[operator].iter();
            return Some(calls.filter_map(|&call| self.handed(call, index)).collect());
        }
        if let Some(items) = tree.square(node) {
            return Some(items.to_vec());
        }
        if self.computes(node) {
            return Some(tree.children(node)[1..].to_vec());
        }
        self.side.is_a_literal(node).then(Vec::new)
    }

    /// Everything that the value of an expression may come from: what stands in it, and what gives its
    /// names their values.
    pub(super) fn depends(&self, root: usize, visits: &mut usize) -> Depends {
        let Side { tree, scoped, .. } = self.side;
        let (mut out, mut seen, mut todo) = (Vec::new(), HashSet::new(), vec![root]);
        while let Some(node) = todo.pop() {
            if !seen.insert(node) {
                continue;
            }
            *visits += 1;
            if *visits > MOST_VISITS {
                return Depends::OnAll;
            }
            out.push(node);
            // What an enum of the program is built of, the model does not follow.
            if matches!(scoped.roles[node], Role::Case { .. }) {
                return Depends::OnAll;
            }
            if tree.leaf(node).is_none() {
                match scoped.roles[node] {
                    Role::Record { of, .. } => todo.extend(scoped.types[of].node),
                    // The name of a case is bound where its enum stands, like a parameter whose calls do not
                    // show; `Some` and `None` of the library stand nowhere.
                    Role::Case { of, .. }
                        if scoped.types[of].node.is_some_and(|of| !seen.contains(&of)) =>
                    {
                        return Depends::OnAll;
                    }
                    _ => {}
                }
                match self.built_in(node) {
                    Some("port" | "stored" | "ok?" | "ready?" | "age" | "position") => {
                        return Depends::OnAll;
                    }
                    _ => todo.extend(tree.children(node)),
                }
                continue;
            }
            if let Some(&operator) = self.operators.get(&node) {
                match scoped.defops[operator].method {
                    None => todo.push(scoped.defops[operator].node),
                    // Which instance it takes, the way does not show.
                    Some(_) => return Depends::OnAll,
                }
                continue;
            }
            let Some(binding) = self.binding(node) else {
                continue;
            };
            let form = scoped.bindings[binding].form();
            if let Some(value) = self.given(binding) {
                todo.push(value);
            } else if let Role::Branch { value, .. } = scoped.roles[form] {
                todo.push(value);
            } else if !seen.contains(&form) {
                // Of a form that was seen, what it gets is seen, too.
                let Some((operator, index)) = self.parameter(binding) else {
                    return Depends::OnAll;
                };
                let calls = self.calls[operator].iter();
                todo.extend(calls.filter_map(|&call| self.handed(call, index)));
            }
        }
        Depends::On(out)
    }

    /// The arguments and the options of a call of a built-in form, if they are written so.
    fn parts(&self, node: usize) -> Option<Parts<'v>> {
        let tree: &'v Tree<'v> = self.side.tree;
        let (args, options) = tree.options_apart(&tree.children(node)[1..])?;
        let option = |(word, value)| (tree.leaf(word).unwrap_or(""), value);
        Some((args, options.into_iter().map(option).collect()))
    }
}

/// Of each node of a version, whether a literal there is of structure.
pub(super) fn of(from: &Origins<'_>) -> Vec<Sure> {
    let scoped = from.side.scoped;
    // The expressions at the places of structure, and those at places that may be some.
    let (mut fixing, mut loose) = (Vec::new(), Vec::new());
    for node in 0..scoped.roles.len() {
        let key = match &scoped.roles[node] {
            Role::ForEach { key, .. } => *key,
            _ => {
                let Some(head) = from.built_in(node) else {
                    continue;
                };
                let Some((args, options)) = from.parts(node) else {
                    continue;
                };
                let option = |word: &str| {
                    let mut options = options.iter();
                    options.find(|(other, _)| *other == word).map(|&(_, of)| of)
                };
                fixing.extend(FIXING.iter().filter_map(|word| option(word)));
                if MEASURES.contains(&head) {
                    fixing.extend(&args);
                } else if let Some((_, at)) = COUNTS.iter().find(|(of, _)| *of == head) {
                    fixing.extend(args.get(*at));
                } else if LENGTHS.contains(&head) {
                    loose.extend(args.iter().skip(1));
                } else if head == "fbm" {
                    loose.extend(option(":octaves"));
                }
                option(":key")
            }
        };
        fixing.extend(key.into_iter().flat_map(|key| key..scoped.ends[key]));
    }
    let mut out = vec![Sure::Value; scoped.roles.len()];
    let mut followed = HashSet::new();
    while let Some(node) = fixing.pop() {
        if out[node] == Sure::Structure {
            continue;
        }
        out[node] = Sure::Structure;
        // Each use of a name leads to the same.
        if from.binding(node).is_some_and(|of| !followed.insert(of)) {
            continue;
        }
        match from.followed(node) {
            Some(given) => fixing.extend(given),
            None => loose.push(node),
        }
    }
    let mut visits = 0;
    for node in loose {
        match from.depends(node, &mut visits) {
            Depends::On(nodes) => {
                for node in nodes {
                    out[node] = out[node].max(Sure::Open);
                }
            }
            Depends::OnAll => {
                out.iter_mut().for_each(|of| *of = (*of).max(Sure::Open));
                break;
            }
        }
    }
    out
}
