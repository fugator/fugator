//! Which functions a call runs, under whichever name (FN-05): a `defop`, the `fn` to which a `let` binds the name at
//! the head of the call, or the methods of the instances for the type there (IFACE-42). A second name, which a `let`
//! binds to the first one, also through a `let` or a `do` that gives it, means the same.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::hints::{gives_its_last, value_place};
use crate::leaf::{self, Kind};
use crate::read::{Bracket, Item, Tree};
use crate::scope::{Role, Scoped};

/// The functions of a program and their calls.
#[derive(Default)]
pub(crate) struct Meant {
    /// For each call the functions that it may run, by their forms.
    runs: HashMap<usize, Vec<usize>>,
    /// For each function its calls, in reading order.
    calls: HashMap<usize, Vec<usize>>,
    /// The forms of which nobody knows whether they call what they get ([`not_chosen`]).
    not_chosen: HashSet<usize>,
    /// The holes that a name or a call may come into, and so none of those where a call wants something written in the text.
    holes: BTreeSet<usize>,
    /// The names of definitions that are like a hole where they are used.
    loose: HashSet<String>,
    /// For each `fn` the forms in which a name means it: the `let` that binds it, and the functions that get it (FIND-17).
    naming: HashMap<usize, Vec<usize>>,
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
            holes: BTreeSet::new(),
            loose: scoped.definitions_used_like_holes(tree).collect(),
            naming: HashMap::new(),
        };
        let holes = scoped.blanks.iter().copied();
        meant.holes = holes.filter(|&hole| !is_written(tree, hole)).collect();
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
        if !meant.holes.is_empty() {
            meant.find_naming(tree, scoped);
        }
        meant
    }

    /// Finds the forms in which a name means each `fn`: the `let` that binds one to it, and a function that gets it, for the
    /// name of its parameter, also where that gives it on.
    fn find_naming(&mut self, tree: &Tree<'_>, scoped: &Scoped) {
        let mut uses: HashMap<usize, Vec<usize>> = HashMap::new();
        for used in &scoped.uses {
            uses.entry(used.binding).or_default().push(used.node);
        }
        let bindings = || scoped.bindings.iter().enumerate();
        let names: HashMap<usize, usize> = bindings().map(|(k, of)| (of.name, k)).collect();
        let bound = bindings().filter(|(_, of)| scoped.roles[of.form()].is_let());
        let bound: HashMap<usize, usize> = bound.map(|(k, of)| (of.expression, k)).collect();
        for function in scoped.all(|role| matches!(role, Role::Fn { .. })) {
            let (mut todo, mut met) = (vec![function], HashSet::from([function]));
            let mut scopes = Vec::new();
            while let Some(place) = todo.pop() {
                let call = tree
                    .parent(place)
                    .filter(|&call| tree.children(call)[0] != place);
                let given = call.map(|call| self.given_to(tree, scoped, call, place));
                let params = given
                    .into_iter()
                    .flatten()
                    .filter_map(|(function, number)| {
                        names.get(scoped.params_of(function).get(number)?).copied()
                    });
                for binding in params.chain(bound.get(&place).copied()) {
                    scopes.push(scoped.bindings[binding].form());
                    let uses = uses.get(&binding).into_iter().flatten().copied();
                    todo.extend(uses.filter(|&place| met.insert(place)));
                }
            }
            self.naming.insert(function, scopes);
        }
    }

    /// The holes whose content may name this function (FIND-17): a `defop` or a method from anywhere, a `fn` where a name
    /// means it.
    pub(crate) fn naming_holes(&self, scoped: &Scoped, function: usize) -> Vec<usize> {
        let scopes = match scoped.roles[function] {
            Role::Fn { .. } => self.naming.get(&function).cloned().unwrap_or_default(),
            _ => return self.holes.iter().copied().collect(),
        };
        let ranges = scopes.into_iter().map(|form| form..scoped.ends[form]);
        let holes: BTreeSet<usize> = ranges
            .flat_map(|range| self.holes.range(range).copied())
            .collect();
        holes.into_iter().collect()
    }

    /// Those of them that may call this function from outside. One in a function through which that call would go on calls
    /// none of them first.
    pub(crate) fn calling_holes(
        &self,
        scoped: &Scoped,
        function: usize,
        through: &[usize],
    ) -> Vec<usize> {
        let is_within = |hole: usize, of: usize| (of..scoped.ends[of]).contains(&hole);
        let mut holes = self.naming_holes(scoped, function);
        holes.retain(|&hole| {
            let mut through = through.iter();
            !is_within(hole, function) && !through.any(|&of| is_within(hole, of))
        });
        holes
    }

    /// Whether a hole may call this operator that no name leads to, not even one with two definitions (FIND-17).
    pub(crate) fn is_called_by_holes(
        &self,
        tree: &Tree<'_>,
        scoped: &Scoped,
        function: usize,
        through: &[usize],
    ) -> bool {
        let name = tree
            .children(function)
            .get(1)
            .and_then(|&name| tree.leaf(name));
        !self.calling_holes(scoped, function, through).is_empty()
            && !name.is_some_and(|name| self.loose.contains(name))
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
    match defop.free {
        true => scoped.number_in_method(tree, function, arg),
        false => defop.takes(tree, args, arg),
    }
}

impl Scoped {
    /// The number of the parameter of a method in an instance that stands at this place of its list; none where what stands
    /// there is no parameter.
    pub(crate) fn number_in_method(
        &self,
        tree: &Tree<'_>,
        method: usize,
        place: usize,
    ) -> Option<usize> {
        let list = *tree.children(method).get(1)?;
        let part = *tree.children(list).get(place)?;
        let mut params = self.params_of(method).iter();
        params.position(|&param| (part..tree.end(part)).contains(&param))
    }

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
/// or with a name that a `let` binds to one of them.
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
        tree.is_blank(node) || scoped.is_of_a_definition(node) || is_a_form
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

/// Whether this hole stands where a call wants something written in the text, a number, a string, a type or a word
/// (HOLE-05): no name comes there, and no call (FIND-17).
pub(crate) fn is_written(tree: &Tree<'_>, hole: usize) -> bool {
    let Some(call) = tree.parent(hole) else {
        return false;
    };
    let parts = tree.children(call);
    let at = parts.iter().position(|&part| part == hole);
    let at = at.expect("it stands in its form");
    let is_behind = |word: &str| at > 0 && tree.leaf(parts[at - 1]) == Some(word);
    match tree.head(call) {
        Some("pool") => at == 1 || is_behind(":domain") || is_behind(":overflow"),
        Some("format" | "every") => at == 1,
        Some("pulse-every") => at == 1 || is_behind(":phase"),
        Some("format-time") => at == 2,
        Some("readback") => is_behind(":delay"),
        Some("history") => is_behind(":depth"),
        Some("port" | "control") => is_behind(":read"),
        Some("at" | "texel") => is_behind(":edge"),
        Some("sample") => is_behind(":edge") || is_behind(":filter"),
        Some("prev") => is_behind(":resize"),
        Some("delay") => {
            let is_most = |&part: &usize| tree.leaf(part) == Some(":max");
            is_behind(":max") || at == 2 && !parts.iter().any(is_most)
        }
        _ => false,
    }
}
