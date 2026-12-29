//! The numbers in a Control (`72-sources`, SRC-12, SRC-13, SRC-17, SRC-34), and what a lamp falls back to (FALLBACK-15):
//! the checker computes them.
//!
//! It does so where the declaration has no finding of its types beside the definitions and the `Timeline`s alone: whatever
//! else is wrong in the program or keeps the checker from an answer does not matter there, not even in
//! the same line (FIND-02).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

use super::result::alone;
use super::timeline::named_as;
use super::types::{FLOAT, INT, Types};
use super::{Checked, Checker};
use crate::leaf::{self, Kind};
use crate::module::{self, Modules, is_a_definition};
use crate::part;
use crate::port::Post;
use crate::read::Tree;
use crate::scope::{Hole, Reader, Role, Scoped, TimelineRead, resolve};
use crate::source::Control;
use crate::{Finding, Size};
use crate::{compute, finite, source};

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
    of_the_lamps(tree, modules, scoped, checked);
    let controls = &scoped.outside.sources.controls;
    let has_numbers = |of: &&Control| of.default.is_some() && (of.has_range || of.slew.is_some());
    let is_whole = checked.open.is_none() && !checked.findings.iter().any(Finding::is_error);
    let mut numbers: HashMap<usize, Found> = match is_whole {
        true => {
            let codes = |of: &Control| (of.node, codes_of_numbers(tree, scoped, checked, of));
            controls.iter().filter(has_numbers).map(codes).collect()
        }
        false => {
            let nodes = controls.iter().filter(has_numbers).map(|of| of.node);
            beside_definitions(tree, modules, scoped.size, nodes, &numbers_of_controls)
        }
    };
    for control in controls {
        let mut codes = Vec::new();
        // SRC-17.
        if control.slew.is_some() && !control.has_range {
            codes.push("E-QUELLE-02");
        }
        let is_computed = || control.computed().any(|value| !is_a_number(tree, value));
        match numbers.remove(&control.node) {
            Some(Ok(found))
                if !found.is_empty()
                    && has_a_second_name(tree, scoped, control)
                    && is_computed() =>
            {
                checked.place.get_or_insert((part::FAULT, control.node));
                checked.unstated.get_or_insert(part::FAULT);
            }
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

/// Whether an island or a `Timeline` has the name of this Control, too, also an island that is not written as one
/// (FIND-11). The finding on that (E-NAME-02) the model has at the Control where it stands beside the definitions alone, and
/// so it computes none of its numbers: no rule says that what stands beside a declaration counts for them (FIND-02).
fn has_a_second_name(tree: &Tree<'_>, scoped: &Scoped, control: &Control) -> bool {
    let is_its_name = |&name: &usize| tree.name(name) == Some(&control.name);
    let names_derive = module::names_derive(tree, tree.tops());
    let definitions = tree.tops().iter().copied();
    let definitions = definitions.filter(|&top| is_a_definition(tree, top, names_derive));
    let none = module::no_definitions_in(tree, 0..tree.size());
    let mut inside = definitions.flat_map(|top| top..tree.end(top));
    let is_an_island = inside.any(|node| {
        let is_one = tree.head(node) == Some("defisland") && !none.contains(&node);
        is_one && tree.children(node).get(1).is_some_and(is_its_name)
    });
    let mut timelines = scoped.outside.timelines.iter();
    is_an_island || timelines.any(|of| of.name == control.name)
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
            let mut found =
                beside_definitions(&beside, &modules, scoped.size, nodes, &numbers_of_controls);
            let found = some
                .iter()
                .zip(&controls)
                .filter_map(|(&k, control)| Some((k, found.remove(control)?)));
            numbers.extend(found);
        }
    }
    for (k, &(control, value)) in pairs.iter().enumerate() {
        let is_named_twice = || {
            let control = sources.controls.iter().find(|of| of.node == control);
            control.is_some_and(|control| has_a_second_name(tree, scoped, control))
        };
        match numbers.get(&k) {
            Some(Ok(codes)) if codes.contains(&"E-QUELLE-01") && is_named_twice() => {
                checked.place.get_or_insert((part::FAULT, value));
                checked.unstated.get_or_insert(part::FAULT);
            }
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

/// Adds the findings on what a lamp falls back to that is not finite (FALLBACK-15).
fn of_the_lamps(tree: &Tree<'_>, modules: &Modules, scoped: &Scoped, checked: &mut Checked) {
    let devices = scoped.outside.sources.devices.iter();
    let is_computed = |&value: &usize| !is_a_number(tree, value);
    let lamps: Vec<(usize, Vec<usize>)> = devices
        .map(|device| {
            let values = device.values_of_chains(tree).map(|(_, value)| value);
            (device.node, values.filter(is_computed).collect())
        })
        .filter(|(_, values): &(usize, Vec<usize>)| !values.is_empty())
        .collect();
    if lamps.is_empty() {
        return;
    }
    let is_whole = checked.open.is_none() && !checked.findings.iter().any(Finding::is_error);
    let mut found: HashMap<usize, Found> = HashMap::new();
    if is_whole {
        for &value in lamps.iter().flat_map(|(_, values)| values) {
            found.insert(value, code_of_a_lamp(tree, scoped, checked, value));
        }
    } else {
        let nodes = lamps.iter().map(|&(device, _)| device);
        found = beside_definitions(tree, modules, scoped.size, nodes, &codes_of_lamps);
    }
    for &value in lamps.iter().flat_map(|(_, values)| values) {
        match found.remove(&value) {
            Some(Ok(codes)) => {
                let line = tree.nodes()[value].line;
                checked
                    .findings
                    .extend(codes.into_iter().map(|code| Finding {
                        code: code.to_string(),
                        line,
                    }));
            }
            Some(Err(Stop::Open(reason) | Stop::Unstated(reason))) => {
                checked.place.get_or_insert((reason, value));
                checked.unstated.get_or_insert(reason);
            }
            None => {}
        }
    }
}

/// The same for each value that a lamp of these devices falls back to.
fn codes_of_lamps(tree: &Tree<'_>, scoped: &Scoped, checked: &Checked) -> Vec<(usize, Found)> {
    let devices = scoped.outside.sources.devices.iter();
    let values = devices.flat_map(|device| device.values_of_chains(tree));
    values
        .map(|(_, value)| (value, code_of_a_lamp(tree, scoped, checked, value)))
        .collect()
}

/// The code of the finding on this value of a lamp, if it has one. What has an error or a hole the checker does not compute.
fn code_of_a_lamp(tree: &Tree<'_>, scoped: &Scoped, checked: &Checked, value: usize) -> Found {
    // What the lamp shows then has nothing to do with what else stands there (FALLBACK-16).
    let mut inside = scoped.blanks.range(value..scoped.ends[value]);
    if inside.next().is_some() {
        return Ok(Vec::new());
    }
    match is_faulty(tree, scoped, checked, value, &[value]) {
        Some(true) => return Ok(Vec::new()),
        Some(false) => {}
        None => return Err(Stop::Unstated(BROKEN_OPERATOR)),
    }
    // Where the program stops for a name that nobody knows, this is not computed either.
    if scoped.roles[value..scoped.ends[value]]
        .iter()
        .any(is_unknown)
    {
        return Ok(Vec::new());
    }
    let mut post = Post::new(tree, scoped, 0).map_err(Stop::Unstated)?;
    let value = compute::alone(tree, scoped, &checked.typed, value, &mut post);
    // That it fails has another finding (FAIL-43).
    let is_endless = value
        .map_err(Stop::Unstated)?
        .is_ok_and(|value| !finite::is_finite(&value));
    Ok(is_endless.then_some("E-GERAET-02").into_iter().collect())
}

/// A look at some declarations beside the definitions that they use.
#[derive(Clone)]
struct Look {
    /// Those that count.
    definitions: Vec<usize>,
    /// All of them, where instances of the program are left out so far.
    with: Option<Vec<usize>>,
    declarations: Vec<usize>,
}

/// What a look finds of each number that it is about, by its node.
type Looks<'l> = &'l dyn Fn(&Tree<'_>, &Scoped, &Checked) -> Vec<(usize, Found)>;

/// What is found of the numbers of each Control, by its node.
fn numbers_of_controls(tree: &Tree<'_>, scoped: &Scoped, checked: &Checked) -> Vec<(usize, Found)> {
    let controls = scoped.outside.sources.controls.iter();
    let codes = |of: &Control| (of.node, codes_of_numbers(tree, scoped, checked, of));
    controls.map(codes).collect()
}

/// What is found of the numbers in each of these declarations, in a program of which only the definitions
/// and the `Timeline`s count that it uses. Those that use the same ones are looked at together, as long as nothing is
/// wrong there; at the first one of which nobody can say it, that is all. What is right without the instances of the
/// program is so whatever is wrong in one, and only what is not is looked at with them.
fn beside_definitions(
    tree: &Tree<'_>,
    modules: &Modules,
    size: Size,
    declarations: impl Iterator<Item = usize>,
    numbers: Looks<'_>,
) -> HashMap<usize, Found> {
    let mut together: BTreeMap<Vec<usize>, Vec<usize>> = BTreeMap::new();
    let about = about(tree);
    for declaration in declarations {
        let used = definitions_of(tree, &about, &[declaration]);
        together.entry(used).or_default().push(declaration);
    }
    let is_an = |heads: &[&str], top: usize| tree.head(top).is_some_and(|of| heads.contains(&of));
    let looks = together.into_iter().map(|(used, declarations)| {
        let mut definitions = used.clone();
        let with = used.iter().any(|&top| is_an(&["instance"], top));
        if with {
            definitions.retain(|&top| !is_an(&["instance", "derive"], top));
        }
        Look {
            definitions,
            with: with.then_some(used),
            declarations,
        }
    });
    let mut todo: Vec<Look> = looks.collect();
    let mut found = HashMap::new();
    while let Some(look) = todo.pop() {
        let kept = look.definitions.iter().chain(&look.declarations);
        let kept = kept.copied().collect();
        let (modules, tree) = (modules.only(tree, &kept), tree.only(&kept).on_own_lines());
        let scoped = resolve(&tree, &modules, size);
        let (scoped, checked) = alone(&tree, &modules, scoped);
        let is_wrong = checked.unstated.or(checked.open).is_some()
            || checked.findings.iter().any(Finding::is_error);
        if is_wrong && look.declarations.len() > 1 {
            todo.extend(look.declarations.iter().map(|&declaration| Look {
                declarations: vec![declaration],
                ..look.clone()
            }));
            continue;
        }
        if let Some(definitions) = look.with.filter(|_| is_wrong) {
            todo.push(Look {
                definitions,
                with: None,
                declarations: look.declarations,
            });
            continue;
        }
        for (node, codes) in numbers(&tree, &scoped, &checked) {
            let is_the_end = matches!(codes, Err(Stop::Unstated(_)));
            found.insert(node, codes);
            if is_the_end {
                return found;
            }
        }
    }
    found
}

/// The definitions that say something about each word, and the `Timeline`s of each name.
fn about<'t>(tree: &'t Tree<'_>) -> HashMap<&'t str, Vec<usize>> {
    let mut about: HashMap<&str, Vec<usize>> = HashMap::new();
    for &top in tree.tops() {
        let parts = tree.children(top).get(1..).unwrap_or_default();
        let named = |&part: &usize| tree.leaf(part);
        let words: Vec<&str> = match tree.head(top) {
            Some("defop" | "defrecord" | "Timeline") => {
                parts.iter().take(1).filter_map(named).collect()
            }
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

/// The definitions and `Timeline`s that these forms can use, in the order of the text: each that says something about a
/// word in them or in one of them, also a sign.
fn definitions_of(tree: &Tree<'_>, about: &HashMap<&str, Vec<usize>>, of: &[usize]) -> Vec<usize> {
    let mut used = BTreeSet::new();
    let mut words = HashSet::new();
    let mut todo = of.to_vec();
    while let Some(top) = todo.pop() {
        for word in (top..tree.end(top)).filter_map(|node| tree.leaf(node)) {
            if words.insert(word) {
                let whole = word.split_once('.').map(|(whole, _)| whole);
                let of = [Some(word), whole].into_iter().flatten();
                let of = of.filter_map(|word| about.get(word)).flatten().copied();
                todo.extend(of.filter(|&of| used.insert(of)));
            }
        }
    }
    used.into_iter().collect()
}

/// Whether it stands for a name that nobody knows beside the definitions, or that its module does not see (MOD-12,
/// MOD-23).
fn is_unknown(role: &Role) -> bool {
    match role {
        Role::Hole { of, .. } => *of != Hole::Defop,
        role => matches!(role, Role::Apart(_)),
    }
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
    if roles.iter().any(is_unknown) {
        return Ok(Vec::new());
    }
    // One with `:gpu`, which no rule explains.
    let calls_unread = |role: &Role| match role {
        Role::Hole { of, .. } => *of == Hole::Defop,
        _ => false,
    };
    let computes: Vec<usize> = control.computed().collect();
    match is_faulty(tree, scoped, checked, control.node, &computes) {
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

fn is_a_number(tree: &Tree<'_>, node: usize) -> bool {
    let text = tree.leaf(node);
    text.is_some_and(|text| leaf::kind(text) == Kind::Number)
}

/// Whether the checker finds something wrong in this part or in what it computes (FIND-12, FIND-15); none where
/// nobody can say whether what is wrong belongs to that. A program with an error holds only what has to do with it, and
/// each node of it has a line of its own.
fn is_faulty(
    tree: &Tree<'_>,
    scoped: &Scoped,
    checked: &Checked,
    part: usize,
    computes: &[usize],
) -> Option<bool> {
    if computes.iter().all(|&node| is_a_number(tree, node)) {
        return Some(false);
    }
    let Computed {
        places,
        calls,
        has_a_hole,
        methods,
        is_unknown,
    } = computed_by(tree, scoped, &checked.open_blanks, part);
    // It does not compute what a hole leaves open, also where the hole does not run.
    if has_a_hole {
        return Some(true);
    }
    let mut is_unsure = is_unknown || calls && checked.unstated.or(checked.open).is_some();
    // Then a hole stands in a `fn`, or perhaps in the instance that a call takes.
    let all = |methods: bool| {
        if methods {
            tree.tops().to_vec()
        } else {
            places.clone()
        }
    };
    let has_a_blank = |&at: &usize| scoped.blanks.range(at..scoped.ends[at]).next().is_some();
    is_unsure |= all(methods).iter().any(has_a_blank);
    // Whether its module sees a name in it (MOD-12, MOD-23) does not matter to what it computes.
    let is_of_a_module = |of: &Finding| {
        ["E-NAME-06", "E-NAME-07"].contains(&of.code.as_str()) || of.code.starts_with("E-MODUL")
    };
    for error in checked.findings.iter().filter(|of| of.is_error()) {
        let node = error.line as usize;
        let mut there = places
            .iter()
            .filter(|&&at| (at..scoped.ends[at]).contains(&node));
        match there.next() {
            Some(&at) if at == part && is_of_a_module(error) => {}
            Some(_) => return Some(true),
            // An operator beside it or another track says nothing of it, but a type, an instance or a method may, and so an
            // operator with the name of a type.
            None => {
                let mut tops = tree.tops().iter();
                let top = tops.find(|&&top| (top..scoped.ends[top]).contains(&node));
                let head = top.and_then(|&top| tree.head(top));
                let name = top.and_then(|&top| tree.leaf(*tree.children(top).get(1)?));
                let is_a_type = scoped
                    .types
                    .iter()
                    .any(|of| of.node.is_some() && name == Some(of.names.name.as_str()));
                is_unsure |= is_a_type || !matches!(head, Some("defop" | "Timeline"));
            }
        }
    }
    (!is_unsure).then_some(false)
}

/// What a declaration computes.
struct Computed {
    /// Where it stands: itself, the operators that it names, those that they name, and the tracks that all of these read.
    places: Vec<usize>,
    /// It calls an operator.
    calls: bool,
    /// A hole stands there whose type nobody knows.
    has_a_hole: bool,
    /// A method is called there.
    methods: bool,
    /// What an operator or a track of it holds nobody knows.
    is_unknown: bool,
}

/// But for what stands in a `fn`, which may not be used.
fn computed_by(
    tree: &Tree<'_>,
    scoped: &Scoped,
    open: &HashSet<usize>,
    declaration: usize,
) -> Computed {
    let mut computed = Computed {
        places: vec![declaration],
        calls: false,
        has_a_hole: false,
        methods: false,
        is_unknown: false,
    };
    let timelines = &scoped.outside.timelines;
    let has_an_own_way = tree.tops().iter().any(|&top| {
        let of = tree.children(top).get(1).and_then(|&of| tree.leaf(of));
        tree.head(top) == Some("instance") && of == Some("Lerp")
    });
    let mut next = 0;
    while let Some(&form) = computed.places.get(next) {
        next += 1;
        computed.has_a_hole |= is_open_itself(tree, form);
        let mut node = form;
        while node < scoped.ends[form] {
            let more: Vec<usize> = match &scoped.roles[node] {
                Role::Fn { .. } => {
                    node = scoped.ends[node];
                    continue;
                }
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    let of = &scoped.defops[*defop];
                    computed.calls = true;
                    computed.methods |= of.method.is_some();
                    of.method.is_none().then_some(of.node).into_iter().collect()
                }
                Role::Reads(TimelineRead {
                    by: Reader::Track | Reader::Texture | Reader::Audio,
                    of: Some(of),
                    ..
                }) => named_as(timelines, *of).map(|track| track.node).collect(),
                // It may read what a hole will hold.
                Role::Reads(TimelineRead { of: None, .. }) => {
                    computed.has_a_hole = true;
                    let tops = tree.tops().iter().copied();
                    tops.filter(|&top| tree.head(top) == Some("Timeline"))
                        .collect()
                }
                role => {
                    // It may run a method of the program (IFACE-28).
                    let mixes = has_an_own_way && scoped.mixes(tree, node);
                    computed.calls |= mixes;
                    computed.methods |= mixes;
                    computed.has_a_hole |= open.contains(&node);
                    computed.is_unknown |= form != declaration && is_unknown(role);
                    Vec::new()
                }
            };
            for of in more {
                if !computed.places.contains(&of) {
                    computed.places.push(of);
                }
            }
            node += 1;
        }
    }
    computed
}

/// Whether this is a track with a hole in place of its name or of one of its entries, or in one of these.
fn is_open_itself(tree: &Tree<'_>, form: usize) -> bool {
    let is_a_track = tree.head(form) == Some("Track");
    let mut parts = tree.children(form).iter().filter(|_| is_a_track);
    parts.any(|&part| {
        let mut inside = tree.children(part).iter();
        tree.is_blank(part) || inside.any(|&of| tree.is_blank(of))
    })
}
