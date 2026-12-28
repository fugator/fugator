//! The body of an island, of an operator or of a `for-each`, and where in it each form stands: the
//! branches around it (SWAP-09, SWAP-21, SWAP-22) and the binding in whose expression it is (SWAP-08).

use std::collections::{HashMap, HashSet};

use super::{Side, SideOf};
use crate::module;
use crate::moved::Branch;
use crate::read::is_of_a_hold;
use crate::scope::{Binding, Role};

/// The numbers of the lists of branches around a place, the same in both versions; 0 is the empty one.
#[derive(Default)]
pub(super) struct Branches {
    /// Each list by the number of the one without its last branch, and that branch.
    numbers: HashMap<(usize, Branch), usize>,
    /// The same by the numbers from 1 on.
    lists: Vec<(usize, Branch)>,
}

impl Branches {
    fn with(&mut self, around: usize, branch: Branch) -> usize {
        let list = (around, branch);
        if let Some(&number) = self.numbers.get(&list) {
            return number;
        }
        self.lists.push(list.clone());
        self.numbers.insert(list, self.lists.len());
        self.lists.len()
    }

    /// Whether the list with this number has these branches, from outside in.
    pub(super) fn are(&self, number: usize, branches: &[&Branch]) -> bool {
        let mut left = number;
        for &branch in branches.iter().rev() {
            match left.checked_sub(1).map(|k| &self.lists[k]) {
                Some((around, last)) if last == branch => left = *around,
                _ => return false,
            }
        }
        left == 0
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

/// Where something stands if no `hold-when` and no `try` with `:hold` around it counts (SWAP-53): the number of the branches
/// that the text shows, and the outermost binding that it names, with the branches around that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Seen<'v> {
    branches: usize,
    bound: Option<(usize, &'v str)>,
}

/// A node in its body.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place<'v> {
    pub(super) node: usize,
    pub(super) branches: usize,
    /// The binding in whose expression it stands; one at `_` is none (SWAP-23).
    pub(super) bound: Option<Spot<'v>>,
    pub(super) part: Part,
    pub(super) seen: Seen<'v>,
    /// The place around it, by its number in the body.
    pub(super) around: Option<usize>,
    /// It stands in a `fn`, in a line of a `states` with `:on` or behind the `:key` of a `for-each`, where nothing has
    /// state (FN-02, STATES-25, COLL-58).
    pub(super) is_stateless: bool,
    /// It is a step in which a sequence can stand, in what lies between these: a body of its own (STEP-41).
    pub(super) is_a_step: bool,
    /// A hint names it, and so it takes no part here (SWAP-36).
    pub(super) is_led: bool,
}

impl<'v> Place<'v> {
    fn top(node: usize) -> Self {
        Place {
            node,
            branches: 0,
            bound: None,
            part: Part::Other,
            seen: Seen::default(),
            around: None,
            is_stateless: false,
            is_a_step: false,
            is_led: false,
        }
    }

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
    /// The places of the `hold-when` and the `try` with `:hold`, each with the name of its cell.
    pub(super) holds: Vec<(usize, &'v str)>,
    /// The expression that a `let` binds to a name.
    values: HashMap<(usize, &'v str), usize>,
    /// The name of the operator whose body it is.
    operator: Option<&'v str>,
    /// What a hint names in it.
    led: Led,
}

/// What hints name in a body: none of it takes part in the other steps (SWAP-36).
#[derive(Clone, Default)]
pub(super) struct Led {
    /// The expressions, and whether a hint names one as a branch: the bit of a branch that is named as a call or a form
    /// belongs to the form around it.
    pub(super) nodes: HashMap<usize, bool>,
    /// The bindings of the cells that it names or that hold the value of what it names (SWAP-51).
    pub(super) names: HashSet<usize>,
    /// The same of each `prev` that looks back at no name.
    pub(super) prevs: HashSet<usize>,
}

/// The names that a body binds.
#[derive(Default)]
struct Bound<'v> {
    /// The places of the forms that bind a name at this spot, one for each time.
    at: HashMap<Spot<'v>, Vec<usize>>,
    /// How often each name is bound, and the first spot of that.
    by_name: HashMap<&'v str, (usize, Spot<'v>)>,
}

/// What a body is walked with.
pub(super) struct Walker<'v, 't, 'c> {
    pub(super) side: SideOf<'v, 't>,
    /// The bindings of each form.
    pub(super) forms: &'c HashMap<usize, Vec<usize>>,
    /// Which bindings have a cell.
    pub(super) cells: &'c HashSet<usize>,
    /// The steps in which a sequence can stand, where the body is what lies between these.
    pub(super) steps: Option<&'c HashSet<usize>>,
    /// Modules are told apart by their names and not by their numbers in the block.
    pub(super) by_module: bool,
    pub(super) branches: &'c mut Branches,
    pub(super) led: Led,
}

impl<'t> Walker<'_, 't, '_> {
    /// The body of the expression at this node, the value of a binding that a hint names and that has this name in the new
    /// version (SWAP-37).
    pub(super) fn walk_a_value(self, node: usize, name: &'t str) -> Body<'t> {
        let mut out = Body::default();
        let spot = Spot {
            branches: 0,
            outer: None,
            name,
        };
        // Its `let` stands around the body.
        let [all, _] = &mut out.names;
        all.at.entry(spot).or_default().push(usize::MAX);
        all.by_name.insert(name, (1, spot));
        let root = Place {
            bound: Some(spot),
            part: Part::Value,
            seen: Seen {
                branches: 0,
                bound: Some((0, name)),
            },
            ..Place::top(node)
        };
        self.walk_on(out, vec![root])
    }

    /// The body of these expressions, each of which is this; `head` is the `defisland` or the `for-each` whose names
    /// they see.
    pub(super) fn walk(self, head: Option<usize>, roots: &[usize], part: Part) -> Body<'t> {
        let mut out = Body::default();
        if let Some(head) = head {
            let part = Part::Head;
            let head = Place {
                part,
                ..Place::top(head)
            };
            self.enter(&mut out, head);
        }
        let roots = roots.iter().rev();
        let roots = roots.map(|&root| Place {
            part,
            ..Place::top(root)
        });
        self.walk_on(out, roots.collect())
    }

    /// The body with what lies in these places, the first of which is the last one here.
    fn walk_on(mut self, mut out: Body<'t>, mut todo: Vec<Place<'t>>) -> Body<'t> {
        while let Some(place) = todo.pop() {
            if let Some(&is_a_branch) = self.led.nodes.get(&place.node) {
                if place.part == Part::Branch && !is_a_branch {
                    out.at.insert(place.node, out.places.len());
                    out.places.push(Place {
                        is_led: true,
                        ..place
                    });
                }
                continue;
            }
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
        out.led = self.led;
        out
    }

    /// Whether anything asks for this place.
    fn is_told(&self, place: &Place<'t>) -> bool {
        self.side.tree.leaf(place.node).is_none()
            || place.part != Part::Other
            || matches!(
                self.side.scoped.roles[place.node],
                Role::Bare { .. } | Role::Pulse { .. }
            )
    }

    /// The name of a binding.
    fn name(&self, binding: &Binding) -> &'t str {
        self.side.local(binding.name, self.by_module)
    }

    /// Notes a place and the names that the form there binds.
    fn enter(&self, out: &mut Body<'t>, place: Place<'t>) -> usize {
        let SideOf { tree, scoped, .. } = self.side;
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
            if name == "_" || self.led.names.contains(&k) {
                continue;
            }
            let spot = place.spot(name);
            let holds = [!is_a_loop, within && self.cells.contains(&k)];
            for (names, _) in out.names.iter_mut().zip(holds).filter(|(_, holds)| *holds) {
                names.at.entry(spot).or_default().push(number);
                names.by_name.entry(name).or_insert((0, spot)).0 += 1;
            }
            if is_of_a_hold(name) {
                out.holds.push((number, name));
            }
        }
        number
    }

    /// The places in a form, in their order. What stands in a `for-each` behind its collections is a body
    /// of its own, and so is each step in which a sequence can stand, and all that lies between these.
    fn inside(
        &mut self,
        out: &mut Body<'t>,
        place: Place<'t>,
        number: usize,
        todo: &mut Vec<Place<'t>>,
    ) {
        let SideOf { tree, scoped, .. } = self.side;
        let (children, role) = (tree.children(place.node), &scoped.roles[place.node]);
        if matches!(role, Role::Sequence(_)) {
            return;
        }
        let inside = Place {
            part: Part::Other,
            around: Some(number),
            is_stateless: place.is_stateless
                || match role {
                    Role::Fn { .. } => true,
                    Role::Line(line) => line.on.is_some(),
                    _ => false,
                },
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
                        let named = || (!is_of_a_hold(name)).then_some((place.seen.branches, name));
                        Place {
                            bound: Some(place.spot(name)),
                            part: Part::Value,
                            seen: Seen {
                                bound: place.seen.bound.or_else(named),
                                ..place.seen
                            },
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
        let first = self.side.first_case(place.node);
        // The brackets of a `for-each` hold its key.
        let of_the_brackets = tree.parent(place.node).map(|of| &scoped.roles[of]);
        let key = match of_the_brackets {
            Some(Role::ForEach { key, .. }) => *key,
            _ => None,
        };
        // No text shows the `if` that a `hold-when` stands for, nor what a `try` with `:hold` does.
        let is_a_hold = |around: usize| out.holds.binary_search_by_key(&around, |of| of.0).is_ok();
        let is_shown = place.part != Part::Value || !place.around.is_some_and(is_a_hold);
        for (k, &node) in read.iter().enumerate() {
            let branch = match head {
                Some("if" | "when") if k > 1 => Some(Branch::Argument(k)),
                Some("match" | "xfade" | "states") if k >= first => {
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
                Some(branch) => {
                    let shown = match is_shown {
                        true => self.branches.with(place.seen.branches, branch.clone()),
                        false => place.seen.branches,
                    };
                    Place {
                        branches: self.branches.with(place.branches, branch),
                        part: Part::Branch,
                        seen: Seen {
                            branches: shown,
                            ..place.seen
                        },
                        ..inside
                    }
                }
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

impl Side<'_> {
    /// Which part of a form with cases is the first of them.
    fn first_case(&self, node: usize) -> usize {
        let children = self.tree.children(node);
        match &self.scoped.roles[node] {
            Role::Fade { branches, .. } => children.len() - branches.len(),
            Role::States { groups, .. } => children.len() - groups.len(),
            _ => 2,
        }
    }

    /// Whether a branch stands at this node.
    pub(super) fn is_a_branch(&self, node: usize) -> bool {
        let Some(form) = self.tree.parent(node) else {
            return false;
        };
        let mut children = self.tree.children(form).iter();
        let at = children.position(|&child| child == node);
        let at = at.expect("it stands in the form around it");
        match self.tree.head(form) {
            Some("if" | "when") => at > 1,
            Some("match" | "xfade" | "states") => at >= self.first_case(form),
            _ => false,
        }
    }
}

impl<'v> Body<'v> {
    /// The places in it, each with its number.
    pub(super) fn inside(&self) -> impl Iterator<Item = (usize, &Place<'v>)> {
        let places = self.places.iter().enumerate();
        places.filter(|(_, place)| place.part != Part::Head)
    }

    /// What hints name in it.
    pub(super) fn led(&self) -> &Led {
        &self.led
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
