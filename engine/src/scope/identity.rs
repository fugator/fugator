//! `random`, `new-id`, `id-of`, `event-id`, `hash` and `hash-float` (`75-identity`): the call sites
//! (RAND-02), the hint on a function that makes something of its place and is called elsewhere
//! (FN-20), the one on a `new-id` without a salt in a function that an operator gets (ID-06), and a
//! `random` that gives every texel the same (RAND-08).

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};

use super::names::NAMES;
use super::{
    CORE_FORMS, FN_FINDINGS, GPU_BODIES, MANY_FINDINGS, RECORD_FINDINGS, Role, Scoped, Walk,
    finding,
};
use crate::identity::Maker;
use crate::module::{self, Modules};
use crate::part::FAULT;
use crate::read::{Item, Tree};

/// The question of the model what names a branch of a `match` whose pattern is a name or holds
/// another case: a call site under it has no text.
const BRANCH_NAMES: &str = "NR-40";

/// The box of the model where a salt in the delegate of a `generate` reads a name that something else
/// than a `let` binds there: whether that brings the place of the texel, it does not follow (RAND-08).
const SALT_READS: &str = "salt-reads";

/// How many uses of names the engine looks at to find what the salts read.
const MOST_READ: usize = 1 << 22;

/// What stands for the name of such a branch; no name begins with a digit (READ-08).
const NO_NAME: &str = "0";

/// What stands for the name of a branch of an `xfade`: a call site names the branches around it
/// (RAND-02), but no rule says how it names this one, and the model leaves it out.
const FADED: &str = "1";

impl Walk<'_, '_> {
    /// Whether a call with this head at `node` is one of those functions, whose arguments the walk
    /// reads like those of an operator.
    pub(super) fn is_made(&mut self, node: usize, head: &str) -> bool {
        let maker = Maker::of(head);
        if let Some(maker) = maker {
            self.out.roles[node] = Role::Make(maker);
        }
        maker.is_some()
    }
}

/// Whether a call is written with the name of one of the functions whose value is another in every
/// tick (RAND-07), whatever that name means.
pub(super) fn changes(tree: &Tree<'_>) -> bool {
    let nodes = tree.nodes();
    nodes.iter().any(|node| {
        let Item::Seq { children, .. } = &node.item else {
            return false;
        };
        let head = children.first().map(|&k| &nodes[k].item);
        matches!(
            head,
            Some(Item::Leaf("random" | "random2" | "random3" | "new-id"))
        )
    })
}

/// Whether a function holds a call of one of those functions that the walk has not read, as it stands
/// in a part that nobody knows (ADR-0010). The model looks through the text for the two hints and
/// gives them there, too.
fn passed_over_in_a_function(tree: &Tree<'_>, scoped: &Scoped) -> bool {
    let mut end = 0;
    scoped.roles.iter().enumerate().any(|(id, role)| {
        if matches!(role, Role::Fn { .. } | Role::Defop(_)) {
            end = end.max(scoped.ends[id]);
        }
        let made = tree.head(id).and_then(Maker::of);
        id < end && matches!(role, Role::Other) && made.is_some_and(|of| of.reads_its_place())
    })
}

/// What only the whole program shows: the call sites and the two hints. The calls `hinted` have one
/// of FN-17 or FN-19.
pub(super) fn add(
    tree: &Tree<'_>,
    modules: &Modules,
    scoped: &mut Scoped,
    hinted: &HashSet<usize>,
) {
    if passed_over_in_a_function(tree, scoped) {
        scoped.unstated.get_or_insert(FAULT);
    }
    let placed = |role: &Role| matches!(role, Role::Make(maker) if maker.reads_its_place());
    if !scoped.roles.iter().any(placed) {
        return;
    }
    scoped.sites = sites(tree, modules, scoped);
    called_elsewhere(tree, scoped, hinted);
    without_a_salt(tree, scoped);
    without_a_place(tree, scoped);
}

/// RAND-08: a `random` in the delegate of a `generate` of which no salt reads the first parameter of
/// the delegate, there or over the names that a `let` binds in it.
fn without_a_place(tree: &Tree<'_>, scoped: &mut Scoped) {
    let mut uses: Vec<(usize, usize)> = Vec::new();
    uses.extend(scoped.uses.iter().map(|used| (used.node, used.binding)));
    uses.sort_unstable();
    let mut salts = Salts {
        scoped,
        uses,
        looked_at: 0,
    };
    let roles = scoped.roles.iter().enumerate();
    let random = roles.filter(|(_, role)| matches!(role, Role::Make(Maker::Random)));
    let random: Vec<usize> = random.map(|(id, _)| id).collect();
    let mut found = BTreeSet::new();
    let (mut open, mut unstated) = (false, None);
    for &delegate in scoped.delegates.keys() {
        for &id in scoped.of_those_in(&random, delegate) {
            let Item::Seq { children, .. } = &tree.nodes()[id].item else {
                unreachable!("it is a call")
            };
            let read = salts.read(delegate, &children[1..]);
            // The model reads the call without the value that a chain gives it (DEFOP-31).
            if tree.nodes()[id].chain().is_some() && salts.read(delegate, &children[2..]) != read {
                unstated.get_or_insert(GPU_BODIES);
            }
            match read {
                Salt::Place => {}
                Salt::Other => {
                    found.insert(id);
                }
                Salt::Unsure => open = true,
                Salt::Twice => {
                    unstated.get_or_insert(NAMES);
                }
            }
            if salts.looked_at > MOST_READ {
                scoped.unstated.get_or_insert(MANY_FINDINGS);
                return;
            }
        }
    }
    if open {
        scoped.open.get_or_insert(SALT_READS);
    }
    if let Some(reason) = unstated {
        scoped.unstated.get_or_insert(reason);
    }
    let line = |id: usize| tree.nodes()[id].line;
    let found = found.into_iter().map(|id| finding("E-ZUFALL-01", line(id)));
    scoped.repeated.extend(found);
}

/// What the salts of a `random` in the delegate of a `generate` read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Salt {
    /// The place of the texel.
    Place,
    /// Nothing that says which texel it is.
    Other,
    /// A name of which nobody says whether it does ([`SALT_READS`]).
    Unsure,
    /// A name that a `let` there binds twice: no rule says which one (LET-02).
    Twice,
}

/// What looks for that.
struct Salts<'s> {
    scoped: &'s Scoped,
    /// The uses of names, each with its binding, in the order of their nodes.
    uses: Vec<(usize, usize)>,
    /// How many of them it has looked at.
    looked_at: usize,
}

impl Salts<'_> {
    fn read(&mut self, delegate: usize, salts: &[usize]) -> Salt {
        let scoped = self.scoped;
        let Role::Fn { params, .. } = &scoped.roles[delegate] else {
            return Salt::Place;
        };
        let inside = delegate..scoped.ends[delegate];
        let (mut place, mut unsure, mut twice) = (false, false, false);
        let mut seen = HashSet::new();
        let mut todo = salts.to_vec();
        while let Some(node) = todo.pop() {
            let first = self.uses.partition_point(|&(used, _)| used < node);
            let read = self.uses[first..].iter();
            for &(_, binding) in read.take_while(|&&(used, _)| used < scoped.ends[node]) {
                self.looked_at += 1;
                let of = &scoped.bindings[binding];
                if of.form() == delegate {
                    place |= params.first() == Some(&of.name);
                } else if inside.contains(&of.form()) && seen.insert(binding) {
                    match scoped.roles[of.form()].is_let() {
                        true if of.twice.is_some() => twice = true,
                        true => todo.push(of.expression),
                        false => unsure = true,
                    }
                }
            }
            if self.looked_at > MOST_READ {
                break;
            }
        }
        match () {
            _ if place => Salt::Place,
            _ if twice => Salt::Twice,
            _ if unsure => Salt::Unsure,
            _ => Salt::Other,
        }
    }
}

/// The call site of each call of `random`, `new-id` and an operator of the program, as a text
/// (RAND-02): the island or definition it stands in, the names of the `let` and the branches around
/// it from outside in, and the number of the call among those of its kind under the innermost of
/// them. A call in a method of an instance has none, and neither has one of a method (box
/// `call-sites`).
fn sites(
    tree: &Tree<'_>,
    modules: &Modules,
    scoped: &Scoped,
) -> Result<HashMap<usize, String>, &'static str> {
    /// What counts together under one name.
    #[derive(PartialEq, Eq, Hash)]
    enum Kind {
        Maker(Maker),
        Defop(usize),
    }
    let nodes = tree.nodes();
    let leaf = |node: usize| module::written(tree.leaf(node).expect("a name is a leaf"));
    // Each way of names is a number: that of the way without its last name, and that name.
    let mut ways: Vec<(Option<usize>, Cow<'_, str>)> = Vec::new();
    let mut numbers: HashMap<(Option<usize>, Cow<'_, str>), usize> = HashMap::new();
    let mut way = |last: Option<usize>, name| {
        let last = (last, name);
        *numbers.entry(last).or_insert_with_key(|last| {
            ways.push(last.clone());
            ways.len() - 1
        })
    };
    let mut at: Vec<Option<usize>> = vec![None; nodes.len()];
    for &top in tree.tops() {
        let module = way(None, modules.name(modules.of(tree, top)).into());
        let module = Some(module);
        at[top] = match (&scoped.roles[top], &nodes[top].item) {
            (Role::Defop(_) | Role::Island(_), Item::Seq { children, .. }) => {
                Some(way(module, leaf(children[1]).into()))
            }
            // A declaration holds no call that computes.
            _ if scoped.unread.contains(&top) => None,
            (Role::Definition, _) => None,
            _ => Some(way(module, "main".into())),
        };
    }
    // For the expression of a binding of a `let` its name; `_` is none.
    let mut names = vec![None; nodes.len()];
    for binding in &scoped.bindings {
        if scoped.roles[binding.form()].is_let() {
            names[binding.expression] = Some(binding.name);
        }
    }
    let mut counts: HashMap<(usize, Kind), usize> = HashMap::new();
    let mut numbered = Vec::new();
    // A node comes before what stands in it.
    for (id, node) in nodes.iter().enumerate() {
        if let (Some(here), Some(name)) = (at[id], names[id]) {
            at[id] = Some(way(Some(here), leaf(name).into()));
        }
        let Some(here) = at[id] else {
            continue;
        };
        if let Item::Seq { children, .. } = &node.item {
            for &child in children {
                at[child] = Some(here);
            }
        }
        if let Role::If {
            then, otherwise, ..
        } = scoped.roles[id]
        {
            at[then] = Some(way(Some(here), "then".into()));
            at[otherwise] = Some(way(Some(here), "else".into()));
        }
        if let Role::Branch {
            expression,
            fade: Some(_),
            ..
        } = scoped.roles[id]
        {
            at[expression] = Some(way(Some(here), FADED.into()));
        }
        if let Role::Branch {
            pattern,
            expression,
            fade: None,
            ..
        } = scoped.roles[id]
        {
            // Without a name where the pattern does not name one case alone.
            let case = match &nodes[pattern].item {
                Item::Seq { children, .. } => {
                    let mut parts = children.iter().map(|&k| &nodes[k].item);
                    match parts.next() {
                        Some(Item::Leaf(case))
                            if parts.all(|part| matches!(part, Item::Leaf(_))) =>
                        {
                            Some(format!("case:{}", module::written(case)))
                        }
                        _ => None,
                    }
                }
                Item::Leaf(_) => None,
            };
            at[expression] = Some(way(Some(here), case.unwrap_or(NO_NAME.into()).into()));
        }
        let kind = match scoped.roles[id] {
            Role::Make(maker) if maker.reads_its_place() => Kind::Maker(maker),
            Role::Call { defop, .. } if scoped.defops[defop].method.is_none() => Kind::Defop(defop),
            _ => continue,
        };
        let count = counts.entry((here, kind)).or_insert(0);
        numbered.push((id, here, *count));
        *count += 1;
    }
    let text = |(id, way, number): (usize, usize, usize)| {
        let mut names = Vec::new();
        let mut next = Some(way);
        while let Some(way) = next {
            let (last, name) = &ways[way];
            if name == NO_NAME {
                return Err(BRANCH_NAMES);
            }
            if name == FADED {
                return Err(FAULT);
            }
            names.push(name.as_ref());
            next = *last;
        }
        names.reverse();
        Ok((id, format!("{}#{number}", names.join("/"))))
    };
    numbered.into_iter().map(text).collect()
}

/// Whether another function of this kind stands in the `fn`, not bound to a name there. The model has
/// a hint for that one, too, at a call of the outer one, which does not call it.
pub(super) fn gives_another(scoped: &Scoped, f: usize, kind: impl Fn(usize) -> bool) -> bool {
    let mut bound = HashSet::new();
    let mut id = f + 1;
    while id < scoped.ends[f] {
        if bound.contains(&id) {
            id = scoped.ends[id];
            continue;
        }
        match &scoped.roles[id] {
            Role::Body { bound: of, .. } => bound.extend(of.iter().copied()),
            Role::Fn { .. } if kind(id) => return true,
            _ => {}
        }
        id += 1;
    }
    false
}

/// FN-20: a function that calls `random` or `new-id`, itself or through an operator without state,
/// makes the same at each of its calls; each has the hint, except where FN-17 or FN-19 gives one.
fn called_elsewhere(tree: &Tree<'_>, scoped: &mut Scoped, hinted: &HashSet<usize>) {
    let nodes = tree.nodes();
    let count = scoped.defops.len();
    // The operators that make something of their place, also through one another.
    let mut makes = vec![false; count];
    let mut callers = vec![Vec::new(); count];
    let mut grown = Vec::new();
    for (defop, of) in scoped.defops.iter().enumerate() {
        for role in &scoped.roles[of.node..scoped.ends[of.node]] {
            match role {
                Role::Make(maker) => makes[defop] |= maker.reads_its_place(),
                Role::Call { defop: called, .. } if !scoped.defops[*called].stateful => {
                    callers[*called].push(defop);
                }
                _ => {}
            }
        }
        if makes[defop] {
            grown.push(defop);
        }
    }
    while let Some(defop) = grown.pop() {
        for &caller in &callers[defop] {
            if !std::mem::replace(&mut makes[caller], true) {
                grown.push(caller);
            }
        }
    }
    // For each node, and for the end, how many such calls come before it.
    let mut before = vec![0usize];
    for role in &scoped.roles {
        let here = match role {
            Role::Make(maker) => maker.reads_its_place(),
            Role::Call { defop, .. } => makes[*defop] && !scoped.defops[*defop].stateful,
            _ => false,
        };
        before.push(before[before.len() - 1] + usize::from(here));
    }
    let mut calls = Vec::new();
    let mut called = HashSet::new();
    for (call, role) in scoped.roles.iter().enumerate() {
        let Role::Apply(used) = *role else {
            continue;
        };
        let binding = &scoped.bindings[scoped.uses[used].binding];
        let f = binding.expression;
        if !scoped.roles[binding.form()].is_let() || before[scoped.ends[f]] == before[f] {
            continue;
        }
        if matches!(scoped.roles[f], Role::Fn { .. }) {
            if !hinted.contains(&call) {
                calls.push(nodes[call].line);
            }
            called.insert(f);
        } else {
            // A form that gives the function, which FN-26 does not speak of.
            scoped.unstated.get_or_insert(FN_FINDINGS);
        }
    }
    // Whether another call in the line of such a hint has its own, no rule says.
    let lines: HashSet<u32> = hinted.iter().map(|&call| nodes[call].line).collect();
    if calls.iter().any(|line| lines.contains(line)) {
        scoped.unstated.get_or_insert(FN_FINDINGS);
    }
    let makes = |f: usize| before[scoped.ends[f]] > before[f];
    if called.iter().any(|&f| gives_another(scoped, f, makes)) {
        scoped.unstated.get_or_insert(FAULT);
    }
    let found = calls.iter().map(|&line| finding("W-HINWEIS-03", line));
    scoped.repeated.extend(found);
}

/// ID-06: a `new-id` without a salt in a `fn` that an operator, built in or of the program, gets as
/// an argument, there or by the name a `let` binds to it. Whether a method, a record or a case that
/// gets one is such an operator, no rule says.
fn without_a_salt(tree: &Tree<'_>, scoped: &mut Scoped) {
    let nodes = tree.nodes();
    // The arguments of such calls, and those of a method, a record or a case.
    let mut given = vec![false; nodes.len()];
    let mut unsure = vec![false; nodes.len()];
    for (id, node) in nodes.iter().enumerate() {
        let Item::Seq { children, .. } = &node.item else {
            continue;
        };
        let Some(&Item::Leaf(head)) = children.first().map(|&k| &nodes[k].item) else {
            continue;
        };
        let operator = match scoped.roles[id] {
            Role::Record { .. } | Role::Case { .. } => {
                children[1..].iter().for_each(|&child| unsure[child] = true);
                false
            }
            Role::Call { defop, .. } if scoped.defops[defop].method.is_some() => {
                children[1..].iter().for_each(|&child| unsure[child] = true);
                false
            }
            Role::Call { .. } => true,
            Role::Apply(_) | Role::Other => false,
            _ => !CORE_FORMS.contains(&head),
        };
        if operator {
            for &child in &children[1..] {
                given[child] = true;
            }
        }
    }
    for used in &scoped.uses {
        let binding = &scoped.bindings[used.binding];
        if scoped.roles[binding.form()].is_let() {
            given[binding.expression] |= given[used.node];
            unsure[binding.expression] |= unsure[used.node];
        }
    }
    let mut found = Vec::new();
    let mut end = 0;
    let mut unsure_end = 0;
    for (id, role) in scoped.roles.iter().enumerate() {
        match role {
            Role::Fn { .. } if given[id] => end = end.max(scoped.ends[id]),
            Role::Fn { .. } if unsure[id] => unsure_end = unsure_end.max(scoped.ends[id]),
            Role::Make(Maker::NewId) if id < end.max(unsure_end) => {
                let alone =
                    matches!(&nodes[id].item, Item::Seq { children, .. } if children.len() == 1);
                if alone && id < end {
                    found.push(finding("W-HINWEIS-16", nodes[id].line));
                } else if alone {
                    scoped.unstated.get_or_insert(RECORD_FINDINGS);
                }
            }
            _ => {}
        }
    }
    scoped.repeated.append(&mut found);
}
