//! The steps of a `fold` that only put something behind what it has so far (COLL-34): `append` puts elements behind a
//! list, and `str` signs behind a text. What such a step gives is what it was given, and behind it what it gives for
//! an empty list or an empty text. So the walk makes all steps of the `fold` at once and puts their pieces behind each
//! other once, where one step after the other would copy the whole list each time.

use std::collections::{HashMap, HashSet};

use super::{Role, Scoped};
use crate::collection::Operation;
use crate::read::{Item, Tree};
use crate::text::Text;

/// How many expressions one looks at in one another: a chain of calls can be as long as the program.
const DEEPEST: usize = 100;

/// Each `fn` and each bare name of a `defop` that only puts something behind its first parameter.
pub(super) fn gathering(tree: &Tree<'_>, out: &Scoped) -> HashSet<usize> {
    let is_a_fold = |role: &Role| {
        let of = Operation::Fold;
        matches!(role, Role::Operation { of: here, .. } if *here == of)
    };
    if !out.roles.iter().any(is_a_fold) {
        return HashSet::new();
    }
    let bindings = out.bindings.iter().enumerate();
    let mut uses = vec![0; out.bindings.len()];
    out.uses.iter().for_each(|of| uses[of.binding] += 1);
    let mut all = Gathering {
        tree,
        out,
        bindings: bindings.map(|(k, of)| (of.name, k)).collect(),
        uses,
        defops: HashMap::new(),
        so_far: Vec::new(),
    };
    let nodes = (0..out.roles.len()).filter(|&node| {
        let role = &out.roles[node];
        matches!(role, Role::Fn { params, .. } if params.len() == 2)
            || matches!(role, Role::Bare { .. })
    });
    nodes.filter(|&node| all.step(node, DEEPEST)).collect()
}

struct Gathering<'s, 'a> {
    tree: &'s Tree<'a>,
    out: &'s Scoped,
    /// The binding of the name at each leaf.
    bindings: HashMap<usize, usize>,
    /// How often the program reads each binding.
    uses: Vec<usize>,
    /// Whether an operator only puts something behind this one of its parameters. While one looks at it, it does: one
    /// that calls itself does so too if all else in it does, as a call that ends has a last one in it.
    defops: HashMap<(usize, usize), bool>,
    /// Those of them that do, in the order in which one began to look.
    so_far: Vec<(usize, usize)>,
}

/// What one knows in a body of the names that one has come to: none of one that gives anything else than what there is
/// so far, with something behind it or not, and otherwise the uses of such names in its expression. So one looks at
/// each expression once, however many names lead to it.
type Names = HashMap<usize, Option<Vec<usize>>>;

impl Gathering<'_, '_> {
    /// Whether this function only puts something behind its first parameter.
    fn step(&mut self, node: usize, deep: usize) -> bool {
        match &self.out.roles[node] {
            Role::Fn { params, body, .. } => self.body(params[0], body, deep),
            Role::Bare { defop, .. } => self.defop(*defop, 0, deep),
            _ => false,
        }
    }

    /// Whether this operator only puts something behind this one of its parameters.
    fn defop(&mut self, defop: usize, param: usize, deep: usize) -> bool {
        if let Some(&known) = self.defops.get(&(defop, param)) {
            return known;
        }
        let before = self.so_far.len();
        self.so_far.push((defop, param));
        self.defops.insert((defop, param), true);
        let of = &self.out.defops[defop];
        let leaf = of.params.get(param).copied();
        let does = of.method.is_none()
            && !of.fits_anything
            && leaf.is_some_and(|leaf| self.body(leaf, &of.body, deep));
        if !does {
            // What was found meanwhile may rest on it.
            for of in self.so_far.drain(before..) {
                self.defops.remove(&of);
            }
            self.defops.insert((defop, param), false);
        }
        does
    }

    /// Whether this body only puts something behind the parameter at this leaf: it reads that nowhere else.
    fn body(&mut self, param: usize, body: &[usize], deep: usize) -> bool {
        let (Some(&param), &[body]) = (self.bindings.get(&param), body) else {
            return false;
        };
        let mut names = Names::from([(param, Some(Vec::new()))]);
        let Some(mut next) = self.puts_behind(body, &mut names, deep) else {
            return false;
        };
        // Which names and which of their uses lead to what it gives. No other use may read one of these names.
        let mut read: HashMap<usize, usize> = HashMap::new();
        while let Some(used) = next.pop() {
            let binding = self.out.uses[used].binding;
            let times = read.entry(binding).or_default();
            *times += 1;
            if *times == 1 {
                next.extend(names[&binding].iter().flatten());
            }
        }
        read.into_iter()
            .all(|(binding, times)| self.uses[binding] == times)
    }

    /// The uses of names behind which this expression puts something, or which it gives on; none where it gives anything
    /// else than what there is so far, with something behind it or not.
    fn puts_behind(&mut self, node: usize, names: &mut Names, deep: usize) -> Option<Vec<usize>> {
        let deep = deep.checked_sub(1)?;
        let out = self.out;
        match &out.roles[node] {
            &Role::Name(used) => {
                let of = &out.uses[used];
                let is_whole = self.tree.leaf(node).is_some_and(|text| !text.contains('.'));
                if !is_whole || of.is_too_early() || out.on_circle[of.binding] {
                    return None;
                }
                if !names.contains_key(&of.binding) {
                    let binding = &out.bindings[of.binding];
                    let uses = match out.roles[binding.form].is_let() {
                        true => self.puts_behind(binding.expression, names, deep),
                        false => None,
                    };
                    names.insert(of.binding, uses);
                }
                names[&of.binding].is_some().then(|| vec![used])
            }
            Role::Operation {
                of: Operation::Append,
                args,
                ..
            } => self.puts_behind(*args.first()?, names, deep),
            // Its steps begin with what there is so far and put more behind it.
            Role::Operation {
                of: Operation::Fold,
                args,
                ..
            } => match args[..] {
                [first, _, step] => {
                    let uses = self.puts_behind(first, names, deep)?;
                    self.step(step, deep).then_some(uses)
                }
                _ => None,
            },
            Role::Text(Text::Str) => match &self.tree.nodes()[node].item {
                Item::Seq { children, .. } => self.puts_behind(*children.get(1)?, names, deep),
                _ => None,
            },
            Role::If {
                then, otherwise, ..
            } => self.each_puts_behind([*then, *otherwise], names, deep),
            Role::Body { body, .. } => match body[..] {
                [last] => self.puts_behind(last, names, deep),
                _ => None,
            },
            Role::Match { branches, .. } => {
                let given = branches.iter().map(|&branch| match out.roles[branch] {
                    Role::Branch { expression, .. } => Some(expression),
                    _ => None,
                });
                let given: Option<Vec<usize>> = given.collect();
                self.each_puts_behind(given?, names, deep)
            }
            Role::Call {
                defop,
                args,
                fits: true,
                ..
            } => (0..args.len()).find_map(|k| {
                let uses = self.puts_behind(args[k], names, deep)?;
                self.defop(*defop, k, deep).then_some(uses)
            }),
            _ => None,
        }
    }

    /// The same of expressions of which one gives the value.
    fn each_puts_behind(
        &mut self,
        nodes: impl IntoIterator<Item = usize>,
        names: &mut Names,
        deep: usize,
    ) -> Option<Vec<usize>> {
        let mut uses = Vec::new();
        for node in nodes {
            uses.extend(self.puts_behind(node, names, deep)?);
        }
        Some(uses)
    }
}
