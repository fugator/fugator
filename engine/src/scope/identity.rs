//! `random`, `new-id`, `id-of`, `event-id`, `hash` and `hash-float` (`75-identity`): the call sites
//! (RAND-02), and the hint on a `new-id` without a salt in a function that an operator gets (ID-06).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use super::matching::name_of_a_pattern;
use super::{CORE_FORMS, Role, Says, Scoped, Walk};
use crate::hints::value_place;
use crate::identity::Maker;
use crate::module::{self, Modules};
use crate::part::FAULT;
use crate::read::{Item, Tree, apart, is_of_a_hold};

/// The text of a call site, or why nobody knows it.
pub(crate) type CallSite = Result<String, &'static str>;

/// The reason to stop at a `random` or a `new-id` in a `hold-when`: its call site names the binding that the
/// `hold-when` stands for, and no rule says what that is called (REWRITE-03, RAND-02).
const IN_A_HOLD: &str = "random in a hold-when";

/// The reason to stop where no one sees whether a salt reads the place of a texel (box `salt-reads`).
const SALT: &str = "salt-reads";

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

/// What only the whole program shows: the call sites and the hint of ID-06.
pub(super) fn add(tree: &Tree<'_>, modules: &Modules, scoped: &mut Scoped) {
    let placed = |role: &Role| matches!(role, Role::Make(maker) if maker.reads_its_place());
    let is_placed = scoped.roles.iter().any(placed);
    let mut nodes = 0..scoped.roles.len();
    if is_placed
        || !scoped.handed_on.is_empty()
        || nodes.any(|node| scoped.is_a_nested_module(tree, node))
    {
        without_a_salt(tree, scoped);
    }
    if !is_placed {
        return;
    }
    let is_made = |role: &Role| matches!(role, Role::Make(Maker::NewId));
    scoped.makes_ids = scoped.roles.iter().any(is_made);
    scoped.sites = sites(tree, modules, scoped);
    let of_rasters = |role: &Role| match role {
        Role::Generate { delegate, .. } => Some(*delegate),
        _ => None,
    };
    without_a_place(tree, scoped, &of_rasters);
    let of_drawings = |role: &Role| match role {
        Role::Draw(drawing) => drawing.option(Says::Fragment),
        _ => None,
    };
    without_a_place(tree, scoped, &of_drawings);
}

/// The call site of each call of `random`, `new-id` and an operator of the program, as a text
/// (RAND-02): the island or definition it stands in, the names of the `let` and the branches around
/// it from outside in, and the number of the call among those of its kind under the innermost of
/// them. A call in a method of an instance has none, and neither has one of a method (box
/// `call-sites`); which one a call in a `hold-when` has, nobody knows ([`IN_A_HOLD`]).
fn sites(tree: &Tree<'_>, modules: &Modules, scoped: &Scoped) -> HashMap<usize, CallSite> {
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
            (Role::Defop(_) | Role::Island, Item::Seq { children, .. }) => {
                Some(way(module, leaf(children[1]).into()))
            }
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
        // A branch of an `xfade` is no part of it (RAND-09).
        if let Role::Branch {
            pattern,
            expression,
            fade: None,
            ..
        } = scoped.roles[id]
        {
            let case = format!("case:{}", name_of_a_pattern(tree, pattern));
            at[expression] = Some(way(Some(here), case.into()));
        }
        let kind = match scoped.roles[id] {
            Role::Make(maker) if maker.reads_its_place() => Kind::Maker(maker.numbered_with()),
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
        let mut unnamed = None;
        while let Some(way) = next {
            let (last, name) = &ways[way];
            if is_of_a_hold(name) {
                unnamed = Some(IN_A_HOLD);
            } else if apart::is_a_pair(name) {
                unnamed = unnamed.or(Some(apart::UNNAMED));
            }
            names.push(name.as_ref());
            next = *last;
        }
        names.reverse();
        let site = match unnamed {
            Some(reason) => Err(reason),
            None => Ok(format!("{}#{number}", names.join("/"))),
        };
        (id, site)
    };
    numbered.into_iter().map(text).collect()
}

/// ID-06: a `new-id` without a salt in a `fn` that an operator, built in or of the program, gets as
/// an argument, there or by the name a `let` binds to it.
fn without_a_salt(tree: &Tree<'_>, scoped: &mut Scoped) {
    let is_an_operator = |node: usize| match scoped.roles[node] {
        Role::Call { defop, .. } => scoped.defops[defop].method.is_none(),
        Role::Apply(_)
        | Role::Record { .. }
        | Role::Case { .. }
        | Role::Apart(_)
        | Role::Hole { .. }
        | Role::Other => false,
        _ => {
            let head = tree.head(node);
            head.is_some_and(|head| head != "do" && !CORE_FORMS.contains(&head))
        }
    };
    let is_given = |node: usize| {
        let place = value_place(tree, scoped, node);
        let call = tree.parent(place);
        call.is_some_and(|call| tree.children(call)[0] != place && is_an_operator(call))
    };
    // The values that a name bound by a `let` brings to such an operator.
    let mut given = HashSet::new();
    for used in scoped.uses.iter().filter(|used| is_given(used.node)) {
        let binding = &scoped.bindings[used.binding];
        if scoped.roles[binding.form()].is_let() {
            given.insert(binding.expression);
        }
    }
    let (mut lines, mut is_misread) = (Vec::new(), false);
    // Where the last such function ends.
    let mut end = 0;
    let is_one = |node: usize| tree.children(node).len() == 1;
    for (node, role) in scoped.roles.iter().enumerate() {
        match role {
            Role::Fn { .. }
                if is_given(node) || given.contains(&value_place(tree, scoped, node)) =>
            {
                end = end.max(scoped.ends[node]);
            }
            Role::Make(Maker::NewId) if node < end && is_one(node) => {
                lines.push(tree.nodes()[node].line);
            }
            // The model finds one also where the checker does not look: a chain hands it to such a form (DEFOP-31), it
            // stands in a form that is like a hole (FIND-12), or a parameter has this name.
            Role::Other if node < end && is_one(node) && tree.head(node) == Some("new-id") => {
                is_misread = true;
            }
            _ => {}
        }
    }
    if is_misread {
        scoped.unstated.get_or_insert(FAULT);
    }
    for line in lines {
        scoped.found("W-HINWEIS-16", line);
    }
}

/// Whether something reads the first parameter of a `fn`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reads {
    No,
    Yes,
    /// It reads a name that something else than a `let` in the `fn` binds (box `salt-reads`).
    Unknown,
}

/// RAND-08, DRAW-71: a `random` in the delegate of a `generate`, or in a `:fragment`, no salt of which reads the
/// first parameter, gives each texel the same number.
fn without_a_place(
    tree: &Tree<'_>,
    scoped: &mut Scoped,
    delegate_of: &dyn Fn(&Role) -> Option<usize>,
) {
    if !scoped.roles.iter().any(is_random) {
        return;
    }
    let uses = scoped.uses.iter();
    let mut uses: Vec<(usize, usize)> = uses.map(|used| (used.node, used.binding)).collect();
    uses.sort_unstable();
    let (mut found, mut is_beyond) = (Vec::new(), false);
    for role in &scoped.roles {
        let Some(delegate) = delegate_of(role) else {
            continue;
        };
        let written = match scoped.roles[delegate] {
            Role::Name(used) => scoped.bindings[scoped.uses[used].binding].expression,
            _ => delegate,
        };
        let Role::Fn { .. } = scoped.roles[written] else {
            // The model follows no more than one name to the `fn`, the rule each.
            let behind = scoped.behind_names(written);
            let mut inside = behind..scoped.ends[behind];
            is_beyond |= matches!(scoped.roles[written], Role::Name(_))
                && inside.any(|node| is_random(&scoped.roles[node]));
            continue;
        };
        for node in (written..scoped.ends[written]).filter(|&node| is_random(&scoped.roles[node])) {
            let salts = tree.children(node)[1..].iter();
            let reads: Vec<Reads> = salts
                .map(|&salt| reads_the_first(scoped, &uses, salt, written))
                .collect();
            if reads.iter().any(|&reads| reads != Reads::No) {
                // Of a chain the model asks only the stage before this one, without what a chain writes into that,
                // against DEFOP-31.
                let reads_it = reads.contains(&Reads::Yes);
                let before = tree.value_of_a_stage(node);
                let handed = before.and_then(|before| tree.value_of_a_stage(before));
                is_beyond |= handed.is_some_and(|handed| {
                    let before = before.expect("the stage that it is handed to");
                    let salts = tree.children(node)[1..]
                        .iter()
                        .filter(|&&salt| salt != before);
                    let parts = tree.children(before).iter().filter(|&&part| part != handed);
                    let mut asked = salts.chain(parts);
                    asked.all(|&part| {
                        let reads = reads_the_first(scoped, &uses, part, written);
                        reads == Reads::No || (reads_it && reads == Reads::Unknown)
                    })
                });
                if reads_it {
                    continue;
                }
            }
            found.push((node, reads.contains(&Reads::Unknown)));
        }
    }
    if is_beyond {
        scoped.unstated.get_or_insert(FAULT);
    }
    found.sort_unstable();
    found.dedup();
    for (node, is_unknown) in found {
        match is_unknown {
            true => scoped.open(SALT),
            false => scoped.found("E-ZUFALL-01", tree.nodes()[node].line),
        }
    }
}

fn is_random(role: &Role) -> bool {
    matches!(role, Role::Make(maker) if maker.is_random())
}

/// Whether what stands here reads the first parameter of a `fn`, also through a name that a `let` in it
/// binds. The uses of names stand in their order, each with its binding.
fn reads_the_first(
    scoped: &Scoped,
    uses: &[(usize, usize)],
    node: usize,
    function: usize,
) -> Reads {
    let Role::Fn { params, .. } = &scoped.roles[function] else {
        unreachable!("a function")
    };
    let (mut todo, mut seen, mut unknown) = (vec![node], HashSet::new(), false);
    let inside = function + 1..scoped.ends[function];
    while let Some(at) = todo.pop() {
        let from = uses.partition_point(|&(used, _)| used < at);
        let here = uses[from..]
            .iter()
            .take_while(|&&(used, _)| used < scoped.ends[at]);
        for &(_, used) in here {
            let binding = &scoped.bindings[used];
            if binding.form() == function && params.first() == Some(&binding.name) {
                return Reads::Yes;
            }
            if !inside.contains(&binding.form()) || !seen.insert(used) {
                continue;
            }
            match scoped.roles[binding.form()].is_let() {
                true => todo.push(binding.expression),
                false => unknown = true,
            }
        }
    }
    match unknown {
        true => Reads::Unknown,
        false => Reads::No,
    }
}
