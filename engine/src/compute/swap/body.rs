//! The body of an island, of an operator or of a `for-each`, and where in it each form stands: the
//! branches around it (SWAP-09, SWAP-21, SWAP-22) and the binding in whose expression it is (SWAP-08).

use std::collections::HashMap;

use super::Side;
use crate::module;
use crate::scope::{Binding, Role};

/// A branch around a place: an argument of an `if` or a `when` by its number, or a case of a `match`
/// or an `xfade`; where its pattern does not name one case alone, the whole pattern (SWAP-21).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Branch {
    Argument(usize),
    Case(String),
}

/// The numbers of the lists of branches around a place, the same in both versions; 0 is the empty one.
#[derive(Default)]
pub(super) struct Branches {
    /// Each list by the number of the one without its last branch, and that branch.
    numbers: HashMap<(usize, Branch), usize>,
}

impl Branches {
    fn with(&mut self, around: usize, branch: Branch) -> usize {
        let next = self.numbers.len() + 1;
        *self.numbers.entry((around, branch)).or_insert(next)
    }
}

/// The place of a name in its body (SWAP-08): the number of the branches around the form that binds
/// it, the outermost binding in whose expression that form stands, and the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Spot<'v> {
    branches: usize,
    outer: Option<&'v str>,
    pub(super) name: &'v str,
}

/// What a node is for the form around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// A branch.
    Branch,
    /// The whole value of a binding.
    Value,
    Other,
}

/// A node in its body.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place<'v> {
    pub(super) node: usize,
    pub(super) branches: usize,
    /// The binding in whose expression it stands; one at `_` is none (SWAP-23).
    pub(super) bound: Option<Spot<'v>>,
    pub(super) part: Part,
    /// The place around it, by its number in the body.
    pub(super) around: Option<usize>,
    /// It stands in a `fn`.
    pub(super) in_fn: bool,
}

impl<'v> Place<'v> {
    /// The spot of a name that the form at this place binds.
    pub(super) fn spot(&self, name: &'v str) -> Spot<'v> {
        Spot {
            branches: self.branches,
            outer: self.bound.map(|of| of.outer.unwrap_or(of.name)),
            name,
        }
    }
}

/// A body with its places in reading order: those of all brackets, and of the leaves that are a branch,
/// the value of a binding, a function or the beat of an `every`.
#[derive(Default)]
pub(super) struct Body<'v> {
    pub(super) places: Vec<Place<'v>>,
    /// The number of the place of each node.
    at: HashMap<usize, usize>,
    /// The places of the forms that bind a name at this spot, one for each time.
    names: HashMap<Spot<'v>, Vec<usize>>,
    /// How often it binds each name, and the first spot of that.
    by_name: HashMap<&'v str, (usize, Spot<'v>)>,
    /// The expression that a `let` binds to a name.
    values: HashMap<(usize, &'v str), usize>,
    /// The name of the operator whose body it is.
    operator: Option<&'v str>,
}

/// What a body is walked with.
pub(super) struct Walker<'v, 'c> {
    pub(super) side: Side<'v>,
    /// The bindings of each form.
    pub(super) forms: &'c HashMap<usize, Vec<usize>>,
    /// Modules are told apart by their names and not by their numbers in the block.
    pub(super) by_module: bool,
    pub(super) branches: &'c mut Branches,
}

impl<'v> Walker<'v, '_> {
    /// The body of these expressions; `head` is the `defisland` whose inputs they see.
    pub(super) fn walk(mut self, head: Option<usize>, roots: &[usize]) -> Body<'v> {
        let mut out = Body::default();
        let top = |node: usize| Place {
            node,
            branches: 0,
            bound: None,
            part: Part::Other,
            around: None,
            in_fn: false,
        };
        if let Some(head) = head {
            self.enter(&mut out, top(head));
        }
        let mut todo: Vec<Place<'v>> = roots.iter().rev().map(|&root| top(root)).collect();
        while let Some(place) = todo.pop() {
            if !self.is_told(&place) {
                continue;
            }
            let number = self.enter(&mut out, place);
            let first = todo.len();
            self.inside(&mut out, place, number, &mut todo);
            todo[first..].reverse();
        }
        out
    }

    /// Whether anything asks for this place.
    fn is_told(&self, place: &Place<'v>) -> bool {
        self.side.tree.leaf(place.node).is_none()
            || place.part != Part::Other
            || matches!(
                self.side.scoped.roles[place.node],
                Role::Bare { .. } | Role::Pulse(_)
            )
    }

    /// The name of a binding.
    fn name(&self, binding: &Binding) -> &'v str {
        self.side.local(binding.name, self.by_module)
    }

    /// Notes a place and the names that the form there binds.
    fn enter(&self, out: &mut Body<'v>, place: Place<'v>) -> usize {
        let Side { tree, scoped, .. } = self.side;
        let number = out.places.len();
        out.places.push(place);
        out.at.insert(place.node, number);
        if let Role::Defop(_) = scoped.roles[place.node] {
            let name = tree.children(place.node)[1];
            out.operator = Some(self.side.local(name, self.by_module));
        }
        for &k in self.forms.get(&place.node).into_iter().flatten() {
            let name = self.name(&scoped.bindings[k]);
            if name == "_" {
                continue;
            }
            let spot = place.spot(name);
            out.names.entry(spot).or_default().push(number);
            out.by_name.entry(name).or_insert((0, spot)).0 += 1;
        }
        number
    }

    /// The places in a form, in their order. What stands in a `for-each` behind its collections is a body
    /// of its own.
    fn inside(
        &mut self,
        out: &mut Body<'v>,
        place: Place<'v>,
        number: usize,
        todo: &mut Vec<Place<'v>>,
    ) {
        let Side { tree, scoped, .. } = self.side;
        let (children, role) = (tree.children(place.node), &scoped.roles[place.node]);
        let inside = Place {
            part: Part::Other,
            around: Some(number),
            in_fn: place.in_fn || matches!(role, Role::Fn { .. }),
            ..place
        };
        let head = tree.head(place.node);
        if head == Some("let") && role.is_let() {
            for pair in tree.children(children[1]).chunks(2) {
                let name = self.side.local(pair[0], self.by_module);
                let value = match name {
                    "_" => inside,
                    _ => {
                        out.values.entry((place.node, name)).or_insert(pair[1]);
                        Place {
                            bound: Some(place.spot(name)),
                            part: Part::Value,
                            ..inside
                        }
                    }
                };
                todo.push(Place {
                    node: pair[1],
                    ..value
                });
            }
            todo.extend(children[2..].iter().map(|&node| Place { node, ..inside }));
            return;
        }
        let read = match head {
            Some("for-each") => &children[..2],
            _ => children,
        };
        let first = match role {
            Role::Fade { branches, .. } => children.len() - branches.len(),
            _ => 2,
        };
        for (k, &node) in read.iter().enumerate() {
            let branch = match head {
                Some("if" | "when") if k > 1 => Some(Branch::Argument(k)),
                Some("match" | "xfade") if k >= first => {
                    Some(Branch::Case(self.case_of(tree.children(node)[0])))
                }
                _ => None,
            };
            let inside = Place { node, ..inside };
            todo.push(match branch {
                None => inside,
                Some(branch) => Place {
                    branches: self.branches.with(place.branches, branch),
                    part: Part::Branch,
                    ..inside
                },
            });
        }
    }

    /// What names a branch with this pattern: its case; where that does not name it alone, the whole
    /// pattern, and each name in it counts as `_` (SWAP-21).
    fn case_of(&self, pattern: usize) -> String {
        let tree = self.side.tree;
        let case = |node: usize| tree.leaf(node).map_or("_", module::written);
        let Some((&head, parts)) = tree.children(pattern).split_first() else {
            return "_".to_string();
        };
        if parts.iter().all(|&part| tree.leaf(part).is_some()) {
            return case(head).to_string();
        }
        tree.text_as(pattern, |node, word| {
            let is_a_case =
                tree.parent(node).and_then(|of| tree.children(of).first()) == Some(&node);
            match is_a_case {
                true => module::written(word).into(),
                false => "_".into(),
            }
        })
    }
}

impl<'v> Body<'v> {
    /// The place of a node of this body.
    pub(super) fn place_of(&self, node: usize) -> Option<usize> {
        self.at.get(&node).copied()
    }

    /// The places of the forms that bind a name at this spot.
    pub(super) fn binders(&self, spot: Spot<'v>) -> &[usize] {
        self.names.get(&spot).map_or(&[], Vec::as_slice)
    }

    /// The expression that the `let` at this node binds to this name.
    pub(super) fn value(&self, node: usize, name: &'v str) -> Option<usize> {
        self.values.get(&(node, name)).copied()
    }

    /// The spot of this name, where the body binds it once alone.
    pub(super) fn only(&self, name: &str) -> Option<Spot<'v>> {
        let of = self.by_name.get(name);
        of.filter(|(count, _)| *count == 1).map(|&(_, spot)| spot)
    }

    /// Whether it is the body of the operator of this name.
    pub(super) fn is_of(&self, name: &str) -> bool {
        self.operator == Some(name)
    }
}
