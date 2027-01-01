//! The numbers in a Control (`72-sources`, SRC-12, SRC-13, SRC-17, SRC-34), and what a lamp falls back to (FALLBACK-15):
//! the checker computes them.
//!
//! It does so where the declaration has no finding of its types beside the definitions and the `Timeline`s alone: whatever
//! else is wrong in the program or keeps the checker from an answer does not matter there, not even in
//! the same line (FIND-02).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use super::result::alone;
use super::types::{FLOAT, INT, Types};
use super::{Checked, Checker, Told, Unknown};
use crate::Finding;
use crate::leaf::{self, Kind};
use crate::module::{self, Modules};
use crate::part;
use crate::read::Tree;
use crate::scope::resolve_beside;
use crate::scope::{Declared, Dimensions, Hole, Reader, Role, Scoped, TimelineRead};
use crate::source::Control;
use crate::timeline::named_as;
use crate::{compute, finite, source};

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
pub(super) fn add_findings(tree: &Tree<'_>, scoped: &Scoped, checked: &mut Checked) {
    if checked.unstated.is_some() {
        return;
    }
    of_the_lamps(tree, scoped, checked);
    let controls = &scoped.outside.sources.controls;
    let has_numbers = |of: &&Control| of.default.is_some() && (of.has_range || of.slew.is_some());
    let is_whole = checked.open.is_none() && !checked.findings.iter().any(Finding::is_error);
    let mut numbers: HashMap<usize, Found> = match is_whole {
        true => {
            let whole = Alone::of(scoped, checked);
            let codes = |of: &Control| (of.node, codes_of_numbers(tree, &whole, of));
            controls.iter().filter(has_numbers).map(codes).collect()
        }
        false => {
            let nodes = controls.iter().filter(has_numbers).map(|of| of.node);
            beside_definitions(tree, scoped, nodes, &numbers_of_controls)
        }
    };
    // Two modules bring a name that stands in one, so nothing says what it means (TYPE-36); the model takes the first.
    let mut twice = controls.iter().filter(has_numbers).filter(|of| {
        let mut nodes = scoped.brought_twice.iter();
        nodes.any(|node| (of.node..scoped.ends[of.node]).contains(node))
    });
    if let Some(control) = twice.next() {
        checked.place.get_or_insert((part::FAULT, control.node));
        checked.unstated = Some(part::FAULT);
        return;
    }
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
    of_the_desk(tree, scoped, checked);
    checked
        .findings
        .sort_by(|a, b| (a.line, &a.code).cmp(&(b.line, &b.code)));
}

/// The codes of the findings on the numbers of a Control, or why nobody knows them.
type Found = Result<Vec<&'static str>, Stop>;

/// Adds the findings on the values that a preset or a cue gives to a Control outside its `:range` (CUE-11). Such a
/// value is looked at as if it stood as the `:default` of the Control, with the type of that one.
fn of_the_desk(tree: &Tree<'_>, scoped: &Scoped, checked: &mut Checked) {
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
            let nodes = controls.iter().copied();
            let mut found = beside_definitions(&beside, scoped, nodes, &numbers_of_controls);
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

/// Adds the findings on what a lamp falls back to that is not finite (FALLBACK-15).
fn of_the_lamps(tree: &Tree<'_>, scoped: &Scoped, checked: &mut Checked) {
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
            let whole = Alone::of(scoped, checked);
            found.insert(value, code_of_a_lamp(tree, &whole, value));
        }
    } else {
        let nodes = lamps.iter().map(|&(device, _)| device);
        found = beside_definitions(tree, scoped, nodes, &codes_of_lamps);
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
fn codes_of_lamps(tree: &Tree<'_>, alone: &Alone<'_>) -> Vec<(usize, Found)> {
    let devices = alone.scoped.outside.sources.devices.iter();
    let values = devices.flat_map(|device| device.values_of_chains(tree));
    values
        .map(|(_, value)| (value, code_of_a_lamp(tree, alone, value)))
        .collect()
}

/// The code of the finding on this value of a lamp, if it has one. What has an error or a hole the checker does not compute.
fn code_of_a_lamp(tree: &Tree<'_>, alone: &Alone<'_>, value: usize) -> Found {
    let scoped = alone.scoped;
    // What the lamp shows then has nothing to do with what else stands there (FALLBACK-16).
    let mut inside = scoped.blanks.range(value..scoped.ends[value]);
    if inside.next().is_some() {
        return Ok(Vec::new());
    }
    if is_faulty(tree, scoped, alone.checked, value, &[value]).map_err(Stop::Unstated)? {
        return Ok(Vec::new());
    }
    // Where the program stops for a name that nobody knows, this is not computed either.
    if alone.has_an_unknown(value) {
        return Ok(Vec::new());
    }
    let value = alone.value(tree, value).map_err(Stop::Unstated)?;
    // That it fails has another finding (FAIL-43).
    let is_endless = value.is_ok_and(|value| !finite::is_finite(&value));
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

/// What a look sees, or the whole program.
struct Alone<'l> {
    scoped: &'l Scoped,
    checked: &'l Checked,
    /// The same with the names that are like a hole in the program and not here: with them it computes (FALLBACK-15).
    computed: &'l Scoped,
}

impl<'l> Alone<'l> {
    fn of(scoped: &'l Scoped, checked: &'l Checked) -> Alone<'l> {
        Alone {
            scoped,
            checked,
            computed: scoped,
        }
    }

    /// Whether something in it is a name that nobody knows beside the definitions, and none that is like a hole.
    fn has_an_unknown(&self, node: usize) -> bool {
        let of = self.computed;
        (node..of.ends[node]).any(|node| match &of.roles[node] {
            Role::Hole { of: hole, .. } => *hole != Hole::Defop && !of.is_of_a_definition(node),
            role => matches!(role, Role::Apart(_)),
        })
    }

    /// Whether something in it, or in an operator that it calls or names, is like a hole but none that is written, also in a
    /// `fn` that nobody uses: then the checker computes no number of it (SRC-12, FIND-12).
    fn leads_to_an_unknown(&self, tree: &Tree<'_>, node: usize) -> bool {
        let of = self.scoped;
        let is_unknown = |node: usize| {
            // A name alone that no definition has is unknown, but not like a hole.
            let is_alone = tree.leaf(node).is_some();
            let is_one = match &of.roles[node] {
                _ if is_alone && (!of.is_of_a_definition(node) || means_nothing(tree, node)) => {
                    false
                }
                Role::Hole { of: hole, .. } => {
                    *hole != Hole::Defop && !of.is_a_written_hole(tree, node)
                }
                role => matches!(role, Role::Apart(_)),
            };
            is_one || self.checked.unknown.of_unread_signs.contains(&node)
        };
        let mut places = vec![node];
        let mut next = 0;
        while let Some(&place) = places.get(next) {
            next += 1;
            for node in place..of.ends[place] {
                if is_unknown(node) {
                    return true;
                }
                if let Role::Call { defop, .. } | Role::Bare { defop, .. } = &of.roles[node] {
                    let form = of.defops[*defop].node;
                    if of.defops[*defop].method.is_none() && !places.contains(&form) {
                        places.push(form);
                    }
                }
            }
        }
        false
    }

    /// The value of this expression, or what it lacks.
    fn value(&self, tree: &Tree<'_>, node: usize) -> compute::Alone {
        compute::as_the_checker(tree, self.computed, &self.checked.typed, node)
    }
}

/// What a look finds of each number that it is about, by its node.
type Looks<'l> = &'l dyn Fn(&Tree<'_>, &Alone<'_>) -> Vec<(usize, Found)>;

/// What is found of the numbers of each Control, by its node.
fn numbers_of_controls(tree: &Tree<'_>, alone: &Alone<'_>) -> Vec<(usize, Found)> {
    let controls = alone.scoped.outside.sources.controls.iter();
    let codes = |of: &Control| (of.node, codes_of_numbers(tree, alone, of));
    controls.map(codes).collect()
}

/// What is found of the numbers in each of these declarations, in a program of which only the definitions
/// and the `Timeline`s count that it uses. Those that use the same ones are looked at together, as long as nothing is
/// wrong there; at the first one of which nobody can say it, that is all. What is right without the instances of the
/// program is so whatever is wrong in one, and only what is not is looked at with them.
fn beside_definitions(
    tree: &Tree<'_>,
    program: &Scoped,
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
        #[cfg(test)]
        tests::note_look();
        let kept = look.definitions.iter().chain(&look.declarations);
        let kept = kept.copied().collect();
        let tree = tree.only(&kept).on_own_lines();
        let size = program.size;
        let holes = holes_of(&tree, program).unwrap_or_default();
        // The names in it say already of which module each is. That a `use` names a module that is not there changes only
        // findings on names, and those come from the whole program.
        let modules = Modules::default();
        let scoped = resolve_beside(&tree, &modules, size, &Default::default(), &holes);
        let (scoped, checked) = alone(&tree, &modules, scoped);
        let is_wrong = checked.unstated.or(checked.open).is_some()
            || checked.findings.iter().any(Finding::is_error);
        if is_wrong && look.declarations.len() > 1 {
            // Most of them are right, and each look goes over the whole tree.
            let halves = look.declarations.split_at(look.declarations.len() / 2);
            todo.extend([halves.0, halves.1].map(|declarations| Look {
                declarations: declarations.to_vec(),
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
        let alone = Alone::of(&scoped, &checked);
        for (node, codes) in numbers(&tree, &alone) {
            let is_the_end = matches!(codes, Err(Stop::Unstated(_)));
            found.insert(node, codes);
            if is_the_end {
                return found;
            }
        }
    }
    found
}

/// The names in this part of the program that are like a hole in the whole one, if it has one, each with whether an
/// expression can mean it.
fn holes_of(tree: &Tree<'_>, program: &Scoped) -> Option<HashMap<String, bool>> {
    let holes = &program.like_holes;
    if holes.is_empty() {
        return None;
    }
    let words = (0..tree.size()).filter_map(|node| tree.leaf(node));
    let words = words.map(module::without_fields);
    let words = words.filter_map(|word| holes.get_key_value(word));
    Some(words.map(|(word, &can)| (word.clone(), can)).collect())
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

/// The codes of the findings on the numbers of a Control (SRC-12, SRC-13).
fn codes_of_numbers(tree: &Tree<'_>, alone: &Alone<'_>, control: &Control) -> Found {
    let scoped = alone.scoped;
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
    if alone.has_an_unknown(control.node) || alone.leads_to_an_unknown(tree, control.node) {
        return Ok(Vec::new());
    }
    let computes: Vec<usize> = control.computed().collect();
    if is_faulty(tree, scoped, alone.checked, control.node, &computes).map_err(Stop::Unstated)? {
        return Ok(Vec::new());
    }
    let of = checker.types.now(checker.typ(default));
    if of != FLOAT && (of != INT || control.slew.is_some()) {
        return Err(Stop::Open(part::LIBRARY));
    }
    let mut computed = HashMap::new();
    for node in control.computed() {
        // What it computes stands for the whole Control, so no reason leaves the rest of it as it is.
        match alone.value(tree, node).map_err(Stop::Unstated)? {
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

/// Whether a word with a prefix stands here that means nothing (MOD-23).
fn means_nothing(tree: &Tree<'_>, node: usize) -> bool {
    tree.nodes()[node].unseen().is_some_and(|of| of.prefixed)
}

fn is_a_number(tree: &Tree<'_>, node: usize) -> bool {
    let text = tree.leaf(node);
    text.is_some_and(|text| leaf::kind(text) == Kind::Number)
}

/// Whether the checker finds something wrong in this part or in what it computes, or stops there, or whether that computes
/// something of which nobody knows the type, or takes an instance that is not written as it must be (FIND-12, FIND-15);
/// the reason to stop where nobody can say so. A program with an error holds only what has to do with it, and each node of
/// it has a line of its own.
fn is_faulty(
    tree: &Tree<'_>,
    scoped: &Scoped,
    checked: &Checked,
    part: usize,
    computes: &[usize],
) -> Result<bool, &'static str> {
    if computes.iter().all(|&node| is_a_number(tree, node)) {
        return Ok(false);
    }
    let Some(places) = computed_by(tree, scoped, &checked.unknown, part)? else {
        return Ok(true);
    };
    let is_there = |node: usize| {
        places
            .iter()
            .any(|&at| (at..scoped.ends[at]).contains(&node))
    };
    // Whether a module sees a name there (MOD-12, MOD-23) does not matter to what it computes, nor whether another one gives
    // the same instance once more (MOD-50).
    let is_of_a_module = |of: &Finding| match of.code.as_str() {
        "E-NAME-06" | "E-NAME-07" => true,
        "E-TYP-14" => scoped.given_in_two_modules.contains(&of.line),
        code => code.starts_with("E-MODUL"),
    };
    let mut errors = checked.findings.iter().filter(|of| of.is_error());
    if errors.any(|of| is_there(of.line as usize) && !is_of_a_module(of)) {
        return Ok(true);
    }
    let mut inside = places.iter().flat_map(|&at| at..scoped.ends[at]);
    // A name alone, and none at the head of a call: that one is like a hole.
    let is_nothing = |node: usize| {
        let is_alone = tree.leaf(node).is_some() && tree.headed_by(node).is_none();
        is_alone && means_nothing(tree, node)
    };
    if checked.unknown.stops.iter().any(|of| is_there(of.1)) || inside.any(is_nothing) {
        return Ok(true);
    }
    match checked.unstated.or(checked.unknown.placeless) {
        Some(reason) => Err(reason),
        None => Ok(false),
    }
}

/// What a declaration computes: it, the operators that it names, the instances that it takes, and the tracks that it reads,
/// each with what these compute; none where something of that is open. What stands in a `fn` that nobody uses does not count.
fn computed_by(
    tree: &Tree<'_>,
    scoped: &Scoped,
    unknown: &Unknown,
    declaration: usize,
) -> Result<Option<Vec<usize>>, &'static str> {
    let mut places = vec![declaration];
    let timelines = &scoped.outside.timelines;
    let mut next = 0;
    while let Some(&form) = places.get(next) {
        next += 1;
        if is_open_itself(tree, form) {
            return Ok(None);
        }
        let mut more = Vec::new();
        let mut node = form;
        while node < scoped.ends[form] {
            if unknown.of_nobody.contains(&node) {
                node = scoped.ends[node];
                continue;
            }
            if unknown.untyped.contains(&node) {
                return Ok(None);
            }
            match &scoped.roles[node] {
                Role::Call { defop, .. } | Role::Bare { defop, .. } => {
                    let of = &scoped.defops[*defop];
                    more.extend(of.method.is_none().then_some(of.node));
                }
                Role::Reads(TimelineRead {
                    by: Reader::Track | Reader::Texture | Reader::Audio,
                    of: Some(of),
                    ..
                }) => more.extend(named_as(timelines, *of).map(|track| track.node)),
                // It may read what a hole will hold.
                Role::Reads(TimelineRead { of: None, .. }) => return Ok(None),
                // Nobody knows what it is.
                Role::Apart(_) => return Ok(None),
                _ => {}
            }
            node += 1;
        }
        let first = unknown.asked.partition_point(|of| of.0 < form);
        let asked = unknown.asked[first..].iter();
        for (_, interface, of) in asked.take_while(|of| of.0 < scoped.ends[form]) {
            match givers(scoped, *interface, of)? {
                Some(forms) => more.extend(forms),
                None => return Ok(None),
            }
        }
        for of in more {
            if !places.contains(&of) {
                places.push(of);
            }
        }
    }
    Ok(Some(places))
}

/// The forms that give a type an interface, and one of the library also to what lies in the type; none where nobody knows the
/// type, or where only a form may give it that is not written as it must be (FIND-12, FIND-15).
fn givers(
    scoped: &Scoped,
    interface: usize,
    of: &Told,
) -> Result<Option<Vec<usize>>, &'static str> {
    let interface = &scoped.interfaces[interface];
    let of = match of {
        Told::Type(of) => of,
        Told::Nameless => return Err(part::LIBRARY),
        Told::Open => return Ok(None),
    };
    if interface.is_like_a_hole {
        return Ok(None);
    }
    let (mut forms, mut todo, mut seen) = (Vec::new(), vec![of.clone()], HashSet::new());
    while let Some(of) = todo.pop() {
        if of == Declared::Untyped {
            return Ok(None);
        }
        if !seen.insert(of.clone()) {
            continue;
        }
        if let Some(&form) = interface.form_at(&of) {
            forms.push(form);
            continue;
        }
        let there = Declared::Raster(Dimensions::Zero, Arc::new(of.clone()));
        forms.extend(interface.forms.get(&there));
        let name = &interface.name;
        let may_give = |of: &Declared| scoped.is_maybe_given(name, &scoped.written(of));
        if let Some(derive) = interface.derive_of(&of) {
            forms.push(derive);
        } else if scoped.asks_the_program(interface.common, &of)
            && (may_give(&of) || may_give(&there))
        {
            return Ok(None);
        }
        if interface.common.is_some() {
            if let Declared::Named(of) = &of {
                todo.extend(scoped.types[*of].held().cloned());
            }
            todo.extend(of.args().iter().cloned());
        }
    }
    Ok(Some(forms))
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

#[cfg(test)]
mod tests {
    use std::{cell::Cell, fmt::Write as _};

    use crate::{Outcome, Program, Recording};

    thread_local! {
        /// How often the numbers of some Controls were looked at without the rest of the program.
        static LOOKS: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn note_look() {
        LOOKS.set(LOOKS.get() + 1);
    }

    /// An error anywhere in a program lets the numbers of all its Controls be looked at without the rest, and a wrong one
    /// among them does not let each of the others be looked at alone.
    #[test]
    fn many_controls_take_few_looks() {
        let looks = |wrong: &dyn Fn(usize) -> bool| {
            let mut text = String::new();
            for k in 0..256 {
                let most = ["1.0", "(sin true)"][usize::from(wrong(k))];
                writeln!(text, "(Control c{k} :default 0.0 :range [0.0 {most}])").unwrap();
            }
            text.push_str("(sin true)");
            LOOKS.set(0);
            let recording = Recording::of_block(&text, 1);
            let Outcome::Error { findings } = crate::run(&Program::new(&text), &recording) else {
                panic!("the sine of a Bool");
            };
            (findings.len(), LOOKS.get())
        };
        let (beside, none) = looks(&|_| false);
        assert_eq!(none, 1);
        let (with_one, one) = looks(&|k| k == 100);
        assert!(with_one > beside && one < 20, "{one} looks");
        let (all, _) = looks(&|_| true);
        assert_eq!(all - beside, 256 * (with_one - beside));
    }
}
