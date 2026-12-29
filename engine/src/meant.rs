//! Which functions a call runs, under whichever name (FN-05): a `defop`, the `fn` to which a `let` binds the name at
//! the head of the call, or the methods of the instances for the type there (IFACE-42). A second name, which a `let`
//! binds to the first one, also through a `let` or a `do` that gives it, means the same.

use std::collections::{HashMap, HashSet};

use crate::hints::{gives_its_last, value_place};
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item, Tree};
use crate::scope::{Hole, Role, Scoped};

/// The functions of a program and their calls.
#[derive(Default)]
pub(crate) struct Meant {
    /// For each call the functions that it may run, by their forms.
    runs: HashMap<usize, Vec<usize>>,
    /// For each function its calls, in reading order.
    calls: HashMap<usize, Vec<usize>>,
    /// The forms of which nobody knows whether they call what they get ([`not_chosen`]).
    not_chosen: HashSet<usize>,
}

impl Meant {
    /// Of the methods, which only the types tell apart, these are those that a call or a bare name may mean.
    pub(crate) fn new(
        tree: &Tree<'_>,
        scoped: &Scoped,
        methods: &HashMap<usize, Vec<usize>>,
    ) -> Meant {
        let mut meant = Meant {
            runs: HashMap::new(),
            calls: HashMap::new(),
            not_chosen: not_chosen(tree, scoped),
        };
        let of_the_name = |defop: usize, at: usize| match scoped.defops[defop].method {
            Some(_) => methods.get(&at).cloned().unwrap_or_default(),
            None => vec![scoped.defops[defop].node],
        };
        for (call, role) in scoped.roles.iter().enumerate() {
            let runs = match *role {
                Role::Call { defop, .. } => of_the_name(defop, call),
                Role::Apply(used) => match scoped.function_behind(tree, used) {
                    Some(function) => match scoped.roles[function] {
                        Role::Bare { defop, .. } => of_the_name(defop, function),
                        _ => vec![function],
                    },
                    None => Vec::new(),
                },
                _ => continue,
            };
            for &function in &runs {
                meant.calls.entry(function).or_default().push(call);
            }
            if !runs.is_empty() {
                meant.runs.insert(call, runs);
            }
        }
        meant
    }

    /// The functions that this call may run; none where the text does not say.
    pub(crate) fn by(&self, call: usize) -> &[usize] {
        self.runs.get(&call).map_or(&[], Vec::as_slice)
    }

    /// The calls that run this function.
    pub(crate) fn calls_of(&self, function: usize) -> &[usize] {
        self.calls.get(&function).map_or(&[], Vec::as_slice)
    }

    /// Whether nobody knows yet whether this form calls what it gets, or leaves it be (FIND-17).
    pub(crate) fn is_not_chosen(&self, form: usize) -> bool {
        self.not_chosen.contains(&form)
    }

    /// The parameters to which this argument of a call goes, each as its function and its number.
    pub(crate) fn given_to(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        call: usize,
        arg: usize,
    ) -> Vec<(usize, usize)> {
        let args = &tree.children(call)[1..];
        // The parts of a form stand in the order of their nodes.
        let Ok(arg) = args.binary_search(&arg) else {
            return Vec::new();
        };
        let functions = self.by(call).iter();
        let of = functions.filter_map(|&of| Some((of, number_of(tree, scoped, args, arg, of)?)));
        of.collect()
    }
}

/// The number of the parameter that this argument of a call goes to, also where the arguments do not fit the
/// parameters: then there may be none.
pub(crate) fn number_of(
    tree: &Tree<'_>,
    scoped: &Scoped,
    args: &[usize],
    arg: usize,
    function: usize,
) -> Option<usize> {
    let Role::Defop(defop) = scoped.roles[function] else {
        return Some(arg);
    };
    let defop = &scoped.defops[defop];
    if defop.free {
        return Some(arg);
    }
    defop.takes(tree, args, arg)
}

impl Scoped {
    /// The leaves of the parameters of a `fn`, of a `defop` or of a method.
    pub(crate) fn params_of(&self, function: usize) -> &[usize] {
        match &self.roles[function] {
            Role::Fn { params, .. } => params,
            Role::Defop(defop) => &self.defops[*defop].params,
            _ => &[],
        }
    }

    /// The `fn` or the bare name of an operator for which the name of this use stands (FN-05), also through further
    /// names and through what stands last in a `let` or a `do`.
    pub(crate) fn function_behind(&self, tree: &Tree<'_>, used: usize) -> Option<usize> {
        let place = self.place_behind(tree, used)?;
        matches!(self.roles[place], Role::Fn { .. } | Role::Bare { .. }).then_some(place)
    }

    /// The place behind a name that a `let` binds, also where it binds one name to another: the last that is no name.
    pub(crate) fn place_behind(&self, tree: &Tree<'_>, used: usize) -> Option<usize> {
        let mut seen = HashSet::new();
        let mut binding = self.uses[used].binding;
        while seen.insert(binding) {
            let of = &self.bindings[binding];
            if !self.roles[of.form()].is_let() {
                return None;
            }
            let mut place = of.expression;
            while gives_its_last(tree, self, place) {
                place = *tree.children(place).last().expect("the head");
            }
            match self.roles[place] {
                Role::Name(used) if leaf::kind(tree.leaf(place)?) == Kind::Name => {
                    binding = self.uses[used].binding;
                }
                _ => return Some(place),
            }
        }
        None
    }
}

/// The forms that may call what they get, or leave it be (FIND-17): one that is written wrong itself (FIND-12), and a
/// call whose operator is not chosen yet, with a hole at its head, with what is like one, with what such a call gives,
/// or with a name that a `let` binds to one of them. A case is none, also one of a name that two enums have: whichever is
/// meant, it holds what it gets.
pub(crate) fn not_chosen(tree: &Tree<'_>, scoped: &Scoped) -> HashSet<usize> {
    let mut uses: HashMap<usize, Vec<usize>> = HashMap::new();
    for used in &scoped.uses {
        uses.entry(used.binding).or_default().push(used.node);
    }
    let bindings = scoped.bindings.iter().enumerate();
    let bound = bindings.filter(|(_, of)| scoped.roles[of.form()].is_let());
    let bound: HashMap<usize, usize> = bound.map(|(k, of)| (of.expression, k)).collect();
    let is_open = |&node: &usize| {
        let is_a_form = tree.leaf(node).is_none() && scoped.is_known_by_nobody(tree, node);
        let is_a_case = matches!(scoped.roles[node], Role::Hole { of: Hole::Case, .. });
        let is_like_a_hole = scoped.is_of_a_definition(node) && !is_a_case;
        tree.is_blank(node) || is_like_a_hole || is_a_form
    };
    let mut todo: Vec<usize> = (0..scoped.roles.len()).filter(is_open).collect();
    let mut found: HashSet<usize> = todo.iter().copied().collect();
    while let Some(node) = todo.pop() {
        let named = bound.get(&value_place(tree, scoped, node));
        let names = named
            .and_then(|binding| uses.get(binding))
            .into_iter()
            .flatten();
        let call = tree.parent(node).filter(|&call| {
            let is_at_the_head = matches!(
                &tree.nodes()[call].item,
                Item::Seq { bracket: Bracket::Round, children } if children[0] == node
            );
            // There it is the pattern.
            is_at_the_head
                && !matches!(scoped.roles[call], Role::Branch { .. } | Role::Group { .. })
        });
        let further = names.copied().chain(call);
        todo.extend(further.filter(|&node| found.insert(node)));
    }
    found
}
