//! `random`, `new-id`, `id-of`, `event-id`, `hash` and `hash-float` (`75-identity`): the call sites
//! (RAND-02), and the hint on a `new-id` without a salt in a function that an operator gets (ID-06).

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use super::matching::name_of_a_pattern;
use super::{CORE_FORMS, Hole, Role, Says, Scoped, Walk};
use crate::effect::Goal;
use crate::hints::value_place;
use crate::identity::Maker;
use crate::module::{self, Modules};
use crate::part::FAULT;
use crate::port::Owner;
use crate::read::{Item, Tree, apart, is_of_a_hold};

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
    if !scoped.roles.iter().any(placed) {
        return;
    }
    let is_made = |role: &Role| matches!(role, Role::Make(Maker::NewId));
    scoped.makes_ids = scoped.roles.iter().any(is_made);
    scoped.sites = sites(tree, modules, scoped);
    without_a_salt(tree, scoped);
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

/// Where the numbers of `random` in a program come from but for the tick and the salts (RAND-04): the call sites of its
/// calls, and those of the operators in which one stands, also by their bare names (RAND-11), in the order of the text, each
/// behind the word that stands there.
pub(crate) fn of_random(tree: &Tree<'_>, scoped: &Scoped) -> Vec<String> {
    let mut sites: Vec<(&usize, &String)> = scoped.sites.iter().collect();
    sites.sort_unstable();
    let mut draws: HashSet<usize> = HashSet::new();
    let is_one = |node: usize, draws: &HashSet<usize>| match scoped.roles[node] {
        Role::Make(maker) => maker.is_random(),
        Role::Call { defop, .. } | Role::Bare { defop, .. } => draws.contains(&defop),
        _ => false,
    };
    loop {
        let tops = tree.tops();
        let inside = sites.iter().filter(|of| is_one(*of.0, &draws));
        let operators = inside.filter_map(|(node, _)| {
            let top = tops[tops.partition_point(|top| top <= *node) - 1];
            match scoped.roles[top] {
                Role::Defop(defop) => Some(defop),
                _ => None,
            }
        });
        let operators: Vec<usize> = operators.collect();
        let before = draws.len();
        draws.extend(operators);
        if draws.len() == before {
            break;
        }
    }
    let random = sites.into_iter().filter(|of| is_one(*of.0, &draws));
    let word = |node: usize| {
        tree.leaf(node)
            .or_else(|| tree.head(node))
            .unwrap_or_default()
    };
    random
        .map(|(&node, site)| format!("{} {site}", word(node)))
        .collect()
}

/// An effect in the text, or a call of an operator with one in it.
#[derive(Clone, Debug)]
pub(crate) struct Deed {
    /// Where the definition or the island begins in which it stands; none in `main`.
    pub(crate) within: Option<usize>,
    /// Where it begins itself.
    pub(crate) at: usize,
    /// Where the definition begins that a call calls.
    pub(crate) calls: Option<usize>,
}

/// All of them, those of each form on the top level in the order in which they happen (EFFECT-14, EFFECT-15).
pub(crate) fn of_effects(tree: &Tree<'_>, scoped: &Scoped) -> Vec<Deed> {
    let is_one =
        |_: usize, role: &Role| matches!(role, Role::Send { .. } | Role::Save { .. } | Role::Act);
    let reaching = scoped.reaching(is_one);
    let start = |node: usize| tree.nodes()[node].range().start;
    let mut deeds = Vec::new();
    for &top in tree.tops() {
        let is_main = !matches!(
            scoped.roles[top],
            Role::Defop(_) | Role::Definition | Role::Island
        );
        let called = |node: usize| match scoped.roles[node] {
            Role::Call { defop, .. } | Role::Bare { defop, .. } if reaching[defop] => {
                Some(start(scoped.defops[defop].node))
            }
            _ => None,
        };
        let inside = (top..scoped.ends[top]).map(|node| (node, called(node)));
        let is_deed =
            |of: &(usize, Option<usize>)| of.1.is_some() || is_one(of.0, &scoped.roles[of.0]);
        let mut inside: Vec<(usize, Option<usize>)> = inside.filter(is_deed).collect();
        // What stands in an argument comes before the call.
        inside.sort_by_key(|&(node, _)| (scoped.ends[node], Reverse(node)));
        deeds.extend(inside.into_iter().map(|(node, calls)| Deed {
            within: (!is_main).then(|| start(top)),
            at: start(node),
            calls,
        }));
    }
    deeds
}

/// The islands and the devices whose events, messages or other effects a tick puts in an order, `main` and `show` among them,
/// each by its number: in the order in which it reads what they send at once (ISLAND-25, SRC-07).
pub(crate) fn of_senders(tree: &Tree<'_>, scoped: &Scoped) -> Vec<usize> {
    let outside = &scoped.outside;
    let is_told = |_: usize, role: &Role| match role {
        Role::Send { goal, .. } => !matches!(goal, Goal::Own(_) | Goal::Main(_)),
        Role::Save { .. } | Role::Act => true,
        _ => false,
    };
    let reaching = scoped.reaching(is_told);
    let mut telling = Vec::new();
    for &top in tree.tops() {
        let owner = match scoped.roles[top] {
            Role::Defop(_) | Role::Definition => continue,
            Role::Island => outside.island_at(top).map(Owner::Island),
            _ => Some(Owner::Main),
        };
        let mut inside = (top..scoped.ends[top]).map(|node| (node, &scoped.roles[node]));
        let tells = inside.any(|(node, role)| match *role {
            Role::Call { defop, .. } | Role::Bare { defop, .. } => reaching[defop],
            ref role => is_told(node, role),
        });
        telling.extend(owner.filter(|_| tells));
    }
    let islands = (0..outside.islands.len()).map(Owner::Island);
    let devices = (0..outside.sources.devices.len()).map(Owner::Device);
    let all = [Owner::Main, Owner::Show].into_iter();
    let all: Vec<Owner> = all.chain(islands).chain(devices).collect();
    let sends = |owner: Owner| {
        let mut outputs = outside.outputs.iter();
        outputs.any(|of| of.events && of.owner == owner) || telling.contains(&owner)
    };
    let mut senders: Vec<usize> = (0..all.len()).filter(|&k| sends(all[k])).collect();
    senders.sort_by_key(|&k| outside.name_of(all[k]));
    senders
}

/// The call site of each call of `random`, `new-id` and an operator of the program, and of each bare name of such an
/// operator, as a text (RAND-02, RAND-11): the island or definition it stands in, the names of the `let` and the branches around
/// it from outside in, and the number of the call among those of its kind under the innermost of
/// them. A binding that takes a pair apart has the name of both (DATA-45), and that of a `hold-when`, which no text
/// writes, has none. A method makes nothing of its place, and neither its body nor a call of it has a site. What stands in the
/// `fn` of a clip stands behind the site of the form that reads the track, for which all such forms are of one kind (LINE-55).
fn sites(tree: &Tree<'_>, modules: &Modules, scoped: &Scoped) -> HashMap<usize, String> {
    /// What counts together under one name.
    #[derive(PartialEq, Eq, Hash)]
    enum Kind {
        Maker(Maker),
        Defop(usize),
        Track,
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
    let timelines = scoped.outside.timelines.iter().map(|of| of.node);
    let timelines: HashSet<usize> = timelines.collect();
    for &top in tree.tops() {
        let module = way(None, modules.name(modules.of(tree, top)).into());
        let module = Some(module);
        at[top] = match (&scoped.roles[top], &nodes[top].item) {
            (Role::Defop(_) | Role::Island, Item::Seq { children, .. }) => {
                Some(way(module, leaf(children[1]).into()))
            }
            (Role::Definition, _) => None,
            // What stands in a clip has no place there, but one where its track is read (LINE-55).
            _ if timelines.contains(&top) => None,
            _ => Some(way(module, "main".into())),
        };
    }
    // For the expression of a binding of a `let` its name; `_` is none.
    let mut names = vec![None; nodes.len()];
    for binding in &scoped.bindings {
        let is_written = tree
            .leaf(binding.name)
            .is_some_and(|name| !is_of_a_hold(name));
        if is_written && scoped.roles[binding.form()].is_let() {
            names[binding.expression] = Some(binding.name);
        }
    }
    let mut counts: HashMap<(usize, Kind), usize> = HashMap::new();
    let mut numbered = Vec::new();
    // A node comes before what stands in it.
    for (id, node) in nodes.iter().enumerate() {
        if let (Some(here), Some(name)) = (at[id], names[id]) {
            at[id] = Some(way(Some(here), apart::as_written(leaf(name)).into()));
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
            Role::Reads(ref reading) if reading.by.reads_a_track() => {
                let count = counts.entry((here, Kind::Track)).or_insert(0);
                let number = format!("#{count}");
                *count += 1;
                if !reading.clips.is_empty() {
                    let reader = way(Some(here), number.into());
                    for (clip, function) in &reading.clips {
                        at[*function] = Some(way(Some(reader), format!("clip:{clip}").into()));
                    }
                }
                continue;
            }
            Role::Make(maker) if maker.reads_its_place() => Kind::Maker(maker.numbered_with()),
            // A bare name stands for the `fn` that calls the operator at its place (RAND-11).
            Role::Call { defop, .. } | Role::Bare { defop, .. }
                if scoped.defops[defop].method.is_none() =>
            {
                Kind::Defop(defop)
            }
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
            names.push(name.as_ref());
            next = *last;
        }
        names.reverse();
        // The number of a form that reads a track belongs to the name before it, and no name begins like one.
        let names = names.join("/").replace("/#", "#");
        (id, format!("{names}#{number}"))
    };
    numbered.into_iter().map(text).collect()
}

/// ID-06, ID-09: a `new-id` without a salt in a `fn` that an operator, built in or of the program, or a method gets
/// as an argument, there or by the name a `let` binds to it.
fn without_a_salt(tree: &Tree<'_>, scoped: &mut Scoped) {
    let is_an_operator = |node: usize| match scoped.roles[node] {
        Role::Call { .. } => true,
        // Whichever of two definitions it means, a method does (ID-09).
        Role::Hole {
            of: Hole::Method, ..
        } => true,
        Role::Apply(_)
        | Role::Record { .. }
        | Role::Case { .. }
        | Role::Apart(_)
        | Role::Hole { .. }
        | Role::Branch { .. }
        | Role::Group { .. }
        | Role::Line(_)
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
    let mut lines = Vec::new();
    let mut end = 0;
    for (node, role) in scoped.roles.iter().enumerate() {
        match role {
            Role::Fn { .. }
                if is_given(node) || given.contains(&value_place(tree, scoped, node)) =>
            {
                end = end.max(scoped.ends[node]);
            }
            Role::Make(Maker::NewId) if node < end && tree.children(node).len() == 1 => {
                lines.push(tree.nodes()[node].line);
            }
            _ => {}
        }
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
                .map(|&salt| reads_the_first(tree, scoped, &uses, salt, written))
                .collect();
            if reads.contains(&Reads::Yes) {
                continue;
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
            true => scoped.open_at(node, SALT),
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
    tree: &Tree<'_>,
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
        // What a hole will read, nobody knows yet: it is no error.
        if (at..scoped.ends[at]).any(|k| scoped.is_a_written_hole(tree, k)) {
            return Reads::Yes;
        }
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
