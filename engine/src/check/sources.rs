//! The numbers in a Control (`72-sources`, SRC-12, SRC-13, SRC-17, SRC-34): the checker computes them.
//!
//! It does so where the declaration has no finding of its types beside the definitions alone: whatever
//! else is wrong in the program or keeps the checker from an answer does not matter there, not even in
//! the same line (FIND-02).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

use super::result::alone;
use super::types::{FLOAT, INT, Types};
use super::{Checked, Checker};
use crate::leaf::{self, Kind};
use crate::module::Modules;
use crate::part;
use crate::port::Post;
use crate::read::Tree;
use crate::scope::{Hole, Role, Scoped, resolve};
use crate::source::Control;
use crate::{Finding, Size};
use crate::{compute, source};

/// The reason to stop where a Control calls an operator that has a finding, or something that no rule
/// explains.
const BROKEN_OPERATOR: &str = "value of a broken operator";

/// What the line of each node has in a declaration that is typed alone: so no other node has its line.
pub(super) const ALONE: u32 = 1 << 31;

impl<'t, 'a> Checker<'t, 'a> {
    /// Types a declaration beside the definitions alone. What the walk over the names left open in it, `known` of
    /// the [`Control`] says; anywhere else it does not matter.
    fn of_a_control(tree: &'t Tree<'a>, scoped: &'t Scoped, node: usize) -> Checker<'t, 'a> {
        let checker = Checker::new(tree, scoped, None, Types::new(), HashMap::new());
        let checker = Checker {
            alone: Some(node..scoped.ends[node]),
            open: None,
            place: None,
            ..checker
        };
        checker.rounds()
    }

    /// What stands in the one declaration.
    pub(super) fn walk_alone(&mut self) {
        let scoped = self.scoped;
        let is_it = |control: &Control| self.alone.as_ref().is_some_and(is_at(control.node));
        let controls = &scoped.outside.sources.controls;
        if let Some(control) = controls.iter().position(is_it) {
            self.controls[control] = Some(self.type_of_a_control(control));
            self.slew_of(&controls[control]);
        }
    }
}

fn is_at(node: usize) -> impl Fn(&Range<usize>) -> bool {
    move |alone| alone.start == node
}

/// Why the numbers of a Control are not known.
enum Stop {
    /// The program cannot be computed.
    Open(&'static str),
    /// They may have a finding.
    Unstated(&'static str),
}

/// How many values of presets and cues are looked at in one program: to look at one takes the longer the more stand
/// beside it.
const AT_ONCE: usize = 16;

/// Adds the findings on the numbers of the Controls.
pub(super) fn add_findings(
    tree: &Tree<'_>,
    modules: &Modules,
    scoped: &Scoped,
    checked: &mut Checked,
) {
    if checked.unstated.is_some() {
        return;
    }
    let controls = &scoped.outside.sources.controls;
    let has_numbers = |of: &&Control| of.default.is_some() && (of.has_range || of.slew.is_some());
    let is_whole = checked.open.is_none() && !checked.findings.iter().any(Finding::is_error);
    let mut numbers: HashMap<usize, Found> = match is_whole {
        true => {
            let codes = |of: &Control| {
                let found = match codes_of_numbers(tree, scoped, checked, of) {
                    Ok(codes) if codes.is_empty() => Ok(codes),
                    // A fault of the model (#865), which computes them where only the definitions are, and no `Timeline`.
                    _ if reads_a_timeline(tree, scoped, of.node) => {
                        Err(Stop::Unstated(part::FAULT))
                    }
                    found => found,
                };
                (of.node, found)
            };
            controls.iter().filter(has_numbers).map(codes).collect()
        }
        false => {
            let nodes = controls.iter().filter(has_numbers).map(|of| of.node);
            beside_definitions(tree, modules, scoped.size, nodes)
        }
    };
    for control in controls {
        let mut codes = Vec::new();
        // SRC-17.
        if control.slew.is_some() && !control.has_range {
            codes.push("E-QUELLE-02");
        }
        match numbers.remove(&control.node) {
            Some(Ok(found)) => codes.extend(found),
            Some(Err(Stop::Open(reason))) => {
                checked.place.get_or_insert((reason, control.node));
                checked.open.get_or_insert(reason);
            }
            Some(Err(Stop::Unstated(reason))) => {
                checked.place.get_or_insert((reason, control.node));
                checked.unstated.get_or_insert(reason);
            }
            None => {}
        }
        let line = tree.nodes()[control.node].line;
        checked
            .findings
            .extend(codes.into_iter().map(|code| Finding {
                code: code.to_string(),
                line,
            }));
    }
    of_the_desk(tree, modules, scoped, checked);
    checked
        .findings
        .sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
}

/// The codes of the findings on the numbers of a Control, or why nobody knows them.
type Found = Result<Vec<&'static str>, Stop>;

/// Adds the findings on the values that a preset or a cue gives to a Control outside its `:range` (CUE-11). Such a
/// value is looked at as if it stood as the `:default` of the Control, with the type of that one.
fn of_the_desk(tree: &Tree<'_>, modules: &Modules, scoped: &Scoped, checked: &mut Checked) {
    let sources = &scoped.outside.sources;
    let control_of = |name: usize| {
        let control = &sources.controls[scoped.control_called(tree.leaf(name)?)?];
        (control.default.is_some() && control.has_range).then_some(control.node)
    };
    let pairs = sources.board.pairs();
    let pairs = pairs.filter_map(|(name, value)| Some((control_of(name)?, value)));
    let pairs: Vec<(usize, usize)> = pairs.collect();
    if pairs.is_empty() {
        return;
    }
    // Each has a name that nothing else in the program has.
    let is_taken = |name: &str| {
        let mut leaves = (0..tree.size()).filter_map(|node| tree.leaf(node));
        leaves.any(|leaf| leaf.starts_with(name))
    };
    let mut name = "cue".to_string();
    while is_taken(&name) {
        name.push('s');
    }
    let names: Vec<String> = (0..pairs.len()).map(|k| format!("{name}-{k}")).collect();
    let about = about(tree);
    let mut together: BTreeMap<Vec<usize>, Vec<usize>> = BTreeMap::new();
    for (k, &(control, value)) in pairs.iter().enumerate() {
        let used = definitions_of(tree, &about, &[control, value]);
        together.entry(used).or_default().push(k);
    }
    let mut numbers = HashMap::new();
    for (definitions, of) in &together {
        for some in of.chunks(AT_ONCE) {
            let controls = some.iter().map(|&k| (pairs[k].0, &*names[k], pairs[k].1));
            let (beside, controls) = tree.with_starts(definitions, controls);
            let values = some.iter().map(|&k| pairs[k].1);
            let modules = modules.around(tree, definitions.iter().copied().chain(values));
            let nodes = controls.iter().copied();
            let mut found = beside_definitions(&beside, &modules, scoped.size, nodes);
            let found = some
                .iter()
                .zip(&controls)
                .filter_map(|(&k, control)| Some((k, found.remove(control)?)));
            numbers.extend(found);
        }
    }
    for (k, &(_, value)) in pairs.iter().enumerate() {
        match numbers.get(&k) {
            Some(Ok(codes)) if codes.contains(&"E-QUELLE-01") => {
                checked.findings.push(Finding {
                    code: "E-QUELLE-01".to_string(),
                    line: tree.nodes()[value].line,
                });
            }
            Some(Err(Stop::Open(reason))) => {
                checked.place.get_or_insert((reason, value));
                checked.open.get_or_insert(reason);
            }
            Some(Err(Stop::Unstated(reason))) => {
                checked.place.get_or_insert((reason, value));
                checked.unstated.get_or_insert(reason);
            }
            Some(Ok(_)) | None => {}
        }
    }
}

/// A look at some Controls beside the definitions that they use.
#[derive(Clone)]
struct Look {
    /// Those that count.
    definitions: Vec<usize>,
    /// All of them, where instances of the program are left out so far.
    with: Option<Vec<usize>>,
    controls: Vec<usize>,
}

/// What is found of the numbers of each of these Controls, by its node, in a program of which only the definitions
/// count that it uses. Those that use the same ones are looked at together, as long as nothing is wrong there; at
/// the first one of which nobody can say it, that is all. What is right without the instances of the program is so
/// whatever is wrong in one, and only what is not is looked at with them.
fn beside_definitions(
    tree: &Tree<'_>,
    modules: &Modules,
    size: Size,
    controls: impl Iterator<Item = usize>,
) -> HashMap<usize, Found> {
    let mut together: BTreeMap<Vec<usize>, Vec<usize>> = BTreeMap::new();
    let about = about(tree);
    for control in controls {
        let used = definitions_of(tree, &about, &[control]);
        together.entry(used).or_default().push(control);
    }
    let is_an = |heads: &[&str], top: usize| tree.head(top).is_some_and(|of| heads.contains(&of));
    let looks = together.into_iter().map(|(used, controls)| {
        let mut definitions = used.clone();
        let with = used.iter().any(|&top| is_an(&["instance"], top));
        if with {
            definitions.retain(|&top| !is_an(&["instance", "derive"], top));
        }
        Look {
            definitions,
            with: with.then_some(used),
            controls,
        }
    });
    let mut todo: Vec<Look> = looks.collect();
    let mut found = HashMap::new();
    while let Some(look) = todo.pop() {
        let kept = look.definitions.iter().chain(&look.controls);
        let kept = kept.copied().collect();
        let (modules, tree) = (modules.only(tree, &kept), tree.only(&kept));
        let scoped = resolve(&tree, &modules, size);
        let (scoped, checked) = alone(&tree, &modules, scoped);
        let is_wrong = checked.unstated.or(checked.open).is_some()
            || checked.findings.iter().any(Finding::is_error);
        if is_wrong && look.controls.len() > 1 {
            todo.extend(look.controls.iter().map(|&control| Look {
                controls: vec![control],
                ..look.clone()
            }));
            continue;
        }
        if let Some(definitions) = look.with.filter(|_| is_wrong) {
            todo.push(Look {
                definitions,
                with: None,
                controls: look.controls,
            });
            continue;
        }
        for control in &scoped.outside.sources.controls {
            let codes = codes_of_numbers(&tree, &scoped, &checked, control);
            let is_the_end = matches!(codes, Err(Stop::Unstated(_)));
            found.insert(control.node, codes);
            if is_the_end {
                return found;
            }
        }
    }
    found
}

/// The definitions that say something about each word.
fn about<'t>(tree: &'t Tree<'_>) -> HashMap<&'t str, Vec<usize>> {
    let mut about: HashMap<&str, Vec<usize>> = HashMap::new();
    for &top in tree.tops() {
        let parts = tree.children(top).get(1..).unwrap_or_default();
        let named = |&part: &usize| tree.leaf(part);
        let words: Vec<&str> = match tree.head(top) {
            Some("defop" | "defrecord") => parts.iter().take(1).filter_map(named).collect(),
            // The interface, the type that it is for, and the methods: a value can use it and name only one of them.
            Some("instance") => {
                let of = parts.iter().take(2);
                let words =
                    of.flat_map(|&part| (part..tree.end(part)).filter_map(|k| tree.leaf(k)));
                let methods = parts.iter().skip(2).filter_map(|&part| tree.head(part));
                words.chain(methods).collect()
            }
            // The cases, the methods, or the types that it is for.
            Some("defenum" | "definterface" | "derive") => {
                let inner = |&part: &usize| tree.leaf(part).or(tree.head(part));
                parts.iter().filter_map(inner).collect()
            }
            _ => continue,
        };
        for word in words {
            about.entry(word).or_default().push(top);
        }
    }
    about
}

/// The definitions that these forms can use, in the order of the text: each that says something about a word in them or
/// in one of them, also a sign.
fn definitions_of(tree: &Tree<'_>, about: &HashMap<&str, Vec<usize>>, of: &[usize]) -> Vec<usize> {
    let mut used = BTreeSet::new();
    let mut words = HashSet::new();
    let mut todo = of.to_vec();
    while let Some(top) = todo.pop() {
        for word in (top..tree.end(top)).filter_map(|node| tree.leaf(node)) {
            if words.insert(word) {
                let of = about.get(word).into_iter().flatten().copied();
                todo.extend(of.filter(|&of| used.insert(of)));
            }
        }
    }
    used.into_iter().collect()
}

/// Whether this form on the top level reads a `Timeline`, or a definition does that it can use.
fn reads_a_timeline(tree: &Tree<'_>, scoped: &Scoped, top: usize) -> bool {
    let reads = |top: usize| {
        let roles = &scoped.roles[top..scoped.ends[top]];
        roles.iter().any(|role| matches!(role, Role::Reads(_)))
    };
    reads(top)
        || definitions_of(tree, &about(tree), &[top])
            .into_iter()
            .any(reads)
}

/// The codes of the findings on the numbers of a Control (SRC-12, SRC-13).
fn codes_of_numbers(
    tree: &Tree<'_>,
    scoped: &Scoped,
    checked: &Checked,
    control: &Control,
) -> Found {
    let Some(default) = control.default.filter(|_| control.known) else {
        return Ok(Vec::new());
    };
    let checker = Checker::of_a_control(tree, scoped, control.node);
    if checker.found.iter().any(|&(line, _)| line >= ALONE) {
        return Ok(Vec::new());
    }
    if let Some(reason) = checker.unstated.or(checker.open) {
        return Err(Stop::Unstated(reason));
    }
    let roles = &scoped.roles[control.node..scoped.ends[control.node]];
    // A name that nobody knows beside the definitions, or that its module does not see (MOD-12, MOD-23).
    let is_unknown = |role: &Role| match role {
        Role::Hole { of, .. } => *of != Hole::Defop,
        role => matches!(role, Role::Apart(_)),
    };
    if roles.iter().any(is_unknown) {
        return Ok(Vec::new());
    }
    // One with `:gpu`, which no rule explains.
    let calls_unread = |role: &Role| match role {
        Role::Hole { of, .. } => *of == Hole::Defop,
        _ => false,
    };
    match is_faulty(tree, scoped, checked, control) {
        Some(true) => return Ok(Vec::new()),
        Some(false) if !roles.iter().any(calls_unread) => {}
        _ => return Err(Stop::Unstated(BROKEN_OPERATOR)),
    }
    let of = checker.types.now(checker.typ(default));
    if of != FLOAT && (of != INT || control.slew.is_some()) {
        return Err(Stop::Open(part::LIBRARY));
    }
    let value = |node: usize| {
        let mut post = Post::new(tree, scoped, 0)?;
        compute::alone(tree, scoped, &checked.typed, node, &mut post)
    };
    let mut computed = HashMap::new();
    for node in control.computed() {
        // What it computes stands for the whole Control, so no reason leaves the rest of it as it is.
        match value(node).map_err(Stop::Unstated)? {
            Ok(value) => computed.insert(node, value),
            Err(_) => return Ok(Vec::new()),
        };
    }
    let of = |node: usize| &computed[&node];
    let bounds = control
        .bounds
        .map(|bounds| bounds.map(|node| of(node).clone()));
    Ok(source::findings_on(
        of(default),
        bounds.as_ref(),
        control.slew.map(of),
    ))
}

/// Whether the checker finds something wrong in a declaration or in what it computes (FIND-12, FIND-15); none where
/// nobody can say whether what is wrong belongs to that. The program holds only the definitions that have to do with it.
fn is_faulty(
    tree: &Tree<'_>,
    scoped: &Scoped,
    checked: &Checked,
    control: &Control,
) -> Option<bool> {
    let is_a_number = |&node: &usize| {
        let text = tree.leaf(node);
        text.is_some_and(|text| leaf::kind(text) == Kind::Number)
    };
    if control.computed().all(|node| is_a_number(&node)) {
        return Some(false);
    }
    let calls = scoped.roles[control.node..scoped.ends[control.node]]
        .iter()
        .any(|role| matches!(role, Role::Call { .. } | Role::Bare { .. }));
    let mut is_unsure = calls && checked.unstated.or(checked.open).is_some();
    let Called {
        operators: called,
        has_a_hole,
        methods,
    } = called_by(scoped, &checked.open_blanks, control.node);
    // It does not compute what a hole leaves open, also where the hole does not run.
    if has_a_hole {
        return Some(true);
    }
    // Then a hole stands in a `fn`, or perhaps in the instance that a call takes.
    let is_there = |top: &usize| methods || called.contains(top) || *top == control.node;
    let mut tops = tree.tops().iter().filter(|top| is_there(top));
    is_unsure |= tops.any(|&top| (scoped.blanks.range(top..scoped.ends[top]).next()).is_some());
    let mut on_the_line: HashMap<u32, BTreeSet<usize>> = HashMap::new();
    for &top in tree.tops() {
        for node in &tree.nodes()[top..scoped.ends[top]] {
            on_the_line.entry(node.line).or_default().insert(top);
        }
    }
    // Whether its module sees a name in it (MOD-12, MOD-23) does not matter to what it computes.
    let is_of_a_module = |of: &Finding| {
        ["E-NAME-06", "E-NAME-07"].contains(&of.code.as_str()) || of.code.starts_with("E-MODUL")
    };
    for error in checked.findings.iter().filter(|of| of.is_error()) {
        let tops = on_the_line.get(&error.line).into_iter().flatten();
        let tops: Vec<usize> = tops.copied().collect();
        if tops == [control.node] && is_of_a_module(error) {
            continue;
        }
        if tops
            .iter()
            .all(|top| *top == control.node || called.contains(top))
        {
            return Some(true);
        }
        // An operator beside it that has only a word with it in common says nothing of it.
        let is_beside = |&top: &usize| tree.head(top) == Some("defop") && !calls;
        is_unsure |= !tops.iter().all(is_beside);
    }
    (!is_unsure).then_some(false)
}

/// What a declaration computes.
#[derive(Default)]
struct Called {
    /// The operators that it names, and those that they name, but for what stands in a `fn`, which may not be used.
    operators: HashSet<usize>,
    /// A hole stands there whose type nobody knows.
    has_a_hole: bool,
    /// A method is called there.
    methods: bool,
}

fn called_by(scoped: &Scoped, open: &HashSet<usize>, declaration: usize) -> Called {
    let mut called = Called::default();
    let mut todo = vec![declaration];
    while let Some(form) = todo.pop() {
        let mut node = form;
        while node < scoped.ends[form] {
            match scoped.roles[node] {
                Role::Fn { .. } => {
                    node = scoped.ends[node];
                    continue;
                }
                Role::Call { defop, .. } | Role::Bare { defop, .. }
                    if scoped.defops[defop].method.is_none() =>
                {
                    let of = scoped.defops[defop].node;
                    if called.operators.insert(of) {
                        todo.push(of);
                    }
                }
                Role::Call { .. } | Role::Bare { .. } => called.methods = true,
                _ => called.has_a_hole |= open.contains(&node),
            }
            node += 1;
        }
    }
    called
}
