//! The body of an island, of an operator or of a `for-each`, and where in it each form stands: the
//! branches around it (SWAP-09, SWAP-21, SWAP-22) and the binding in whose expression it is (SWAP-08).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::Side;
use crate::module;
use crate::read::is_of_a_hold;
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
    pub(super) outer: Option<&'v str>,
    pub(super) name: &'v str,
}

/// Which names a body binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Names {
    /// All but those of a `for-each`.
    All,
    /// Those with a cell. The names of a `for-each` are cells of its elements, and so names in the body
    /// that these compute (SWAP-07).
    Kept,
}

/// What a node is for the form around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// The form whose body it is, the `defisland` or the `for-each`: it only binds names.
    Head,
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
    /// It stands in a `fn` or behind the `:key` of a `for-each`, where nothing has state (FN-02, COLL-58).
    pub(super) is_stateless: bool,
    /// It is a step in which a sequence can stand, in what lies between these: a body of its own (STEP-41).
    pub(super) is_a_step: bool,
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
    /// Its names: all, and those with a cell.
    names: [Bound<'v>; 2],
    /// The expression that a `let` binds to a name.
    values: HashMap<(usize, &'v str), usize>,
    /// The name of the operator whose body it is.
    operator: Option<&'v str>,
}

/// The names that a body binds.
#[derive(Default)]
struct Bound<'v> {
    /// The places of the forms that bind a name at this spot, one for each time.
    at: HashMap<Spot<'v>, Vec<usize>>,
    /// How often each name is bound, and the first spot of that.
    by_name: HashMap<&'v str, (usize, Spot<'v>)>,
    /// The names of the cells of `hold-when` by the outermost binding in whose expression each stands.
    held: HashMap<Option<&'v str>, BTreeSet<&'v str>>,
}

/// What a body is walked with.
pub(super) struct Walker<'v, 'c> {
    pub(super) side: Side<'v>,
    /// The bindings of each form.
    pub(super) forms: &'c HashMap<usize, Vec<usize>>,
    /// Which bindings have a cell.
    pub(super) cells: &'c HashSet<usize>,
    /// The steps in which a sequence can stand, where the body is what lies between these.
    pub(super) steps: Option<&'c HashSet<usize>>,
    /// Modules are told apart by their names and not by their numbers in the block.
    pub(super) by_module: bool,
    /// An `is` is the `match` that it stands for (LIB-56), and a `became?` the `rising` over one (STATE-09).
    pub(super) is_as_a_match: bool,
    pub(super) branches: &'c mut Branches,
}

impl<'v> Walker<'v, '_> {
    /// The body of these expressions, each of which is this; `head` is the `defisland` or the `for-each` whose names
    /// they see.
    pub(super) fn walk(mut self, head: Option<usize>, roots: &[usize], part: Part) -> Body<'v> {
        let mut out = Body::default();
        let top = |node: usize| Place {
            node,
            branches: 0,
            bound: None,
            part: Part::Other,
            around: None,
            is_stateless: false,
            is_a_step: false,
        };
        if let Some(head) = head {
            let part = Part::Head;
            self.enter(&mut out, Place { part, ..top(head) });
        }
        let roots = roots.iter().rev();
        let roots = roots.map(|&root| Place { part, ..top(root) });
        let mut todo: Vec<Place<'v>> = roots.collect();
        while let Some(place) = todo.pop() {
            if self.steps.is_some_and(|steps| steps.contains(&place.node)) {
                // The bit of a branch lies at its place.
                if place.part == Part::Branch {
                    out.at.insert(place.node, out.places.len());
                    out.places.push(Place {
                        is_a_step: true,
                        ..place
                    });
                }
                continue;
            }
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
            || self.is_as_a_match && self.side.is_in_an_edge(place.node)
            || matches!(
                self.side.scoped.roles[place.node],
                Role::Bare { .. } | Role::Pulse { .. }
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
        let is_a_loop = matches!(scoped.roles[place.node], Role::ForEach { .. });
        let within = !is_a_loop || place.part == Part::Head;
        for &k in self.forms.get(&place.node).into_iter().flatten() {
            let name = self.name(&scoped.bindings[k]);
            if name == "_" {
                continue;
            }
            let spot = place.spot(name);
            let holds = [!is_a_loop, within && self.cells.contains(&k)];
            for (names, _) in out.names.iter_mut().zip(holds).filter(|(_, holds)| *holds) {
                names.at.entry(spot).or_default().push(number);
                names.by_name.entry(name).or_insert((0, spot)).0 += 1;
                if is_of_a_hold(name) {
                    names.held.entry(spot.outer).or_default().insert(name);
                }
            }
        }
        number
    }

    /// The places in a form, in their order. What stands in a `for-each` behind its collections is a body
    /// of its own, and so is each step in which a sequence can stand, and all that lies between these.
    fn inside(
        &mut self,
        out: &mut Body<'v>,
        place: Place<'v>,
        number: usize,
        todo: &mut Vec<Place<'v>>,
    ) {
        let Side { tree, scoped, .. } = self.side;
        let (children, role) = (tree.children(place.node), &scoped.roles[place.node]);
        if matches!(role, Role::Sequence(_)) {
            return;
        }
        let inside = Place {
            part: Part::Other,
            around: Some(number),
            is_stateless: place.is_stateless || matches!(role, Role::Fn { .. }),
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
        if let (Some(is), true) = (self.side.is_of_an_edge(place.node), self.is_as_a_match) {
            todo.push(Place { node: is, ..inside });
            return;
        }
        if let (Role::Is { value, .. }, true) = (role, self.is_as_a_match) {
            // `(match value ((F _ …) true) (_ false))`: leaves of the `is` stand for the branches.
            let case = children.get(2).map_or(place.node, |&case| case);
            let case = module::written(tree.leaf(case).expect("the name of a case"));
            todo.push(Place {
                node: *value,
                ..inside
            });
            let branches = self.side.branches_of_an_is(place.node);
            for (node, case) in branches.into_iter().zip([case, "_"]) {
                let branch = Branch::Case(case.to_string());
                todo.push(Place {
                    node,
                    branches: self.branches.with(place.branches, branch),
                    part: Part::Branch,
                    ..inside
                });
            }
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
        // The brackets of a `for-each` hold its key.
        let of_the_brackets = tree.parent(place.node).map(|of| &scoped.roles[of]);
        let key = match of_the_brackets {
            Some(Role::ForEach { key, .. }) => *key,
            _ => None,
        };
        for (k, &node) in read.iter().enumerate() {
            let branch = match head {
                Some("if" | "when") if k > 1 => Some(Branch::Argument(k)),
                Some("match" | "xfade") if k >= first => {
                    Some(Branch::Case(self.case_of(tree.children(node)[0])))
                }
                _ => None,
            };
            let inside = Place {
                node,
                is_stateless: inside.is_stateless || key == Some(node),
                ..inside
            };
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
    /// The places in it, each with its number.
    pub(super) fn inside(&self) -> impl Iterator<Item = (usize, &Place<'v>)> {
        let places = self.places.iter().enumerate();
        places.filter(|(_, place)| place.part != Part::Head)
    }

    /// The place of a node of this body.
    pub(super) fn place_of(&self, node: usize) -> Option<usize> {
        self.at.get(&node).copied()
    }

    fn names(&self, of: Names) -> &Bound<'v> {
        let [all, kept] = &self.names;
        match of {
            Names::All => all,
            Names::Kept => kept,
        }
    }

    /// The places of the forms that bind a name at this spot.
    pub(super) fn binders(&self, spot: Spot<'v>, of: Names) -> &[usize] {
        self.names(of).at.get(&spot).map_or(&[], Vec::as_slice)
    }

    /// The names of the cells of `hold-when` in the binding in which this spot stands and in that of its name:
    /// each says how many others stand around it (REWRITE-03).
    pub(super) fn held(&self, spot: Spot<'v>, of: Names) -> BTreeSet<&'v str> {
        let held = &self.names(of).held;
        let of = [spot.outer, Some(spot.name)];
        let of = of.iter().filter_map(|binding| held.get(binding));
        of.flatten().copied().collect()
    }

    /// The expression that the `let` at this node binds to this name.
    pub(super) fn value(&self, node: usize, name: &'v str) -> Option<usize> {
        self.values.get(&(node, name)).copied()
    }

    /// The spot of this name, where the body binds it once alone.
    pub(super) fn only(&self, name: &str, of: Names) -> Option<Spot<'v>> {
        let of = self.names(of).by_name.get(name);
        of.filter(|(count, _)| *count == 1).map(|&(_, spot)| spot)
    }

    /// Whether it is the body of the operator of this name.
    pub(super) fn is_of(&self, name: &str) -> bool {
        self.operator == Some(name)
    }
}
