//! What wanders from one module to another between two versions (P15 of ADR-0074, SWAP-70, SWAP-71). For the run it stays
//! what it was, and so the new version gives it the names that it had: its values hold those of the types, and a swap
//! compares the code of two versions with those of the operators.
//!
//! Where another operator has the old name of one, where several of the same code wander, and where the other module had it
//! already, names alone do not tell that: the swap gives them one ([`Kin`]). The values of a run cannot change the names of
//! their types so, and the swap stops where it would have to bring one over whose type is called otherwise then
//! ([`Twins`]), and at an interface of which one of these holds.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::{NEW, OLD, Side};
use crate::module::{self, Called, Modules, Twins};
use crate::part::WANDERED;
use crate::read::Tree;
use crate::scope::declared_name;

/// The definitions of types, of which values hold the names.
const TYPES: [&str; 2] = ["defrecord", "defenum"];
const OTHERS: [&str; 2] = ["defop", "definterface"];

/// With more pairs than that nothing is found: so many definitions of one text are none of a show.
const MOST_PAIRS: usize = 1 << 14;

/// A definition whose code another module may hold.
struct Definition<'t> {
    node: usize,
    is_a_type: bool,
    /// The names it gives as they stand in the tree: its own, those of the cases of an enum and of the methods of an
    /// interface.
    names: Vec<&'t str>,
    /// The same as the run has them.
    told: Vec<String>,
    /// Its text without the marks of the modules.
    code: String,
    /// The words in it as the run has them, each without the path of fields behind it.
    words: Vec<String>,
}

/// Those of a program, whose names this tells as the run has them.
fn definitions<'t>(tree: &Tree<'t>, told: impl Fn(&'t str) -> Cow<'t, str>) -> Vec<Definition<'t>> {
    let tops = tree.tops().iter();
    let definitions = tops.filter_map(|&top| {
        let &[head, name, ref parts @ ..] = tree.call_of(top)? else {
            return None;
        };
        let head = tree.leaf(head)?;
        let is_a_type = TYPES.contains(&head);
        if !is_a_type && !OTHERS.contains(&head) {
            return None;
        }
        let mut names = vec![tree.leaf(name)?];
        if matches!(head, "defenum" | "definterface") {
            let each = parts.iter().filter_map(|&part| tree.call_of(part)?.first());
            names.extend(each.filter_map(|&name| tree.leaf(name)));
        }
        let code = |node, word| tree.word_as_code(node, module::without_a_mark(word));
        let words = (top..tree.end(top)).filter_map(|node| tree.leaf(node));
        let words = words.map(|word| told(module::before_its_fields(word).0).into_owned());
        Some(Definition {
            node: top,
            is_a_type,
            told: names.iter().map(|name| told(name).into_owned()).collect(),
            names,
            code: tree.text_as(top, code),
            words: words.collect(),
        })
    });
    definitions.collect()
}

/// The pairs of definitions of two versions that have the same code, in which each name means the same, by itself or by
/// such a pair.
fn same(old: &[Definition<'_>], new: &[Definition<'_>]) -> Vec<[usize; 2]> {
    let mut held: HashMap<&str, Vec<usize>> = HashMap::new();
    for (k, of) in old.iter().enumerate() {
        held.entry(&of.code).or_default().push(k);
    }
    let there = new.iter().enumerate();
    let pairs = there.flat_map(|(new, of)| {
        let old = held.get(&*of.code).into_iter().flatten();
        old.map(move |&old| [old, new])
    });
    let mut pairs: Vec<[usize; 2]> = pairs.take(MOST_PAIRS + 1).collect();
    if pairs.len() > MOST_PAIRS {
        return Vec::new();
    }
    loop {
        let names = pairs.iter().flat_map(|&[a, b]| {
            let names = old[a].told.iter().zip(&new[b].told);
            names.filter(|(a, b)| a != b)
        });
        let names: HashSet<(&String, &String)> = names.collect();
        let before = pairs.len();
        let mut left = pairs.clone();
        left.retain(|&[a, b]| {
            let mut words = old[a].words.iter().zip(&new[b].words);
            words.all(|(a, b)| a == b || names.contains(&(a, b)))
        });
        if left.len() == before {
            return left;
        }
        pairs = left;
    }
}

/// Those of these pairs whose names differ, of which neither one is the same as before under its own name.
fn gone(old: &[Definition<'_>], new: &[Definition<'_>], pairs: &[[usize; 2]]) -> Vec<[usize; 2]> {
    let is_called_so = |&&[a, b]: &&[usize; 2]| old[a].told[0] == new[b].told[0];
    let stay: Vec<[usize; 2]> = pairs.iter().filter(is_called_so).copied().collect();
    let stays = |side: usize| stay.iter().map(|of| of[side]).collect::<HashSet<_>>();
    let [here, there] = [stays(0), stays(1)];
    let gone = pairs
        .iter()
        .filter(|[a, b]| !here.contains(a) && !there.contains(b));
    gone.copied().collect()
}

/// What the run calls the definitions of a version that comes after another one: each in its tree, the new one as it
/// stands in the text.
pub(crate) fn called([(was, before), (is, now)]: [(&Tree<'_>, &Modules); 2]) -> (Called, Twins) {
    let known = &before.called;
    if !before.are_many() && !now.are_many() && known.is_empty() {
        return Default::default();
    }
    // The names that the run has given to something else than what stood under them in the text.
    let given: HashSet<Cow<'_, str>> = known
        .types
        .values()
        .chain(known.others.values())
        .map(|name| module::told(name))
        .collect();
    let mut names: HashMap<&str, String> = HashMap::new();
    for of in definitions(is, |word| word.into()) {
        for name in of.names {
            let known = match of.is_a_type {
                true => &known.types,
                false => &known.others,
            };
            let is_taken = |name: &str| given.contains(&module::told(name));
            let name_now = known.get(name).cloned();
            let name_now = name_now.unwrap_or_else(|| module::free(name, is_taken));
            names.insert(name, name_now);
        }
    }
    let old = definitions(was, |word| before.told(word));
    let new = definitions(is, |word| match names.get(word) {
        Some(name) => module::told(name).into_owned().into(),
        None => module::told(word),
    });
    let all = same(&old, &new);
    let pairs = gone(&old, &new, &all);
    let mut kept: HashMap<&str, &str> = HashMap::new();
    for &[a, b] in &pairs {
        let is_the_only_one = pairs.iter().filter(|of| of[0] == a || of[1] == b).count() == 1;
        let (a, b) = (&old[a], &new[b]);
        if !is_the_only_one || !a.is_a_type && !can_be_told(is, &new, (a, b)) {
            continue;
        }
        let its = a
            .names
            .iter()
            .copied()
            .zip(a.told.iter().map(String::as_str));
        let its = its.map(|(name, told)| if a.is_a_type { name } else { told });
        kept.extend(b.names.iter().copied().zip(its));
    }
    let taken: HashSet<Cow<'_, str>> = kept.values().map(|name| module::told(name)).collect();
    let mut out = Called::default();
    for of in &new {
        for &name in &of.names {
            let now = &names[name];
            let is_taken = |name: &str| {
                let name = module::told(name);
                taken.contains(&name) || given.contains(&name)
            };
            let now = match kept.get(name) {
                Some(kept) => kept.to_string(),
                None if taken.contains(&module::told(now)) => module::free(name, is_taken),
                None => now.clone(),
            };
            let (called, is_as_ever) = match of.is_a_type {
                true => (&mut out.types, now == name),
                false => (&mut out.others, module::told(&now) == module::told(name)),
            };
            if !is_as_ever {
                called.insert(name.to_string(), now);
            }
        }
    }
    let there: HashSet<&String> = new.iter().flat_map(|of| &of.told).collect();
    let into = into(&old, &new, &all, |of| !there.contains(&of.told[0]));
    let mut twins = Twins::default();
    for [a, b] in [&pairs[..], &into].concat() {
        let (a, b) = (&old[a], &new[b]);
        let names = a.names.iter().zip(&b.names).filter(|_| a.is_a_type);
        for (&was, &is) in names {
            let is = out.types.get(is).map_or(is, String::as_str);
            let one = twins[NEW].get(is).or(twins[OLD].get(was));
            let one = one.map_or(was, String::as_str).to_string();
            if was != is || twins[NEW].contains_key(is) {
                twins[OLD].insert(was.to_string(), one.clone());
                twins[NEW].insert(is.to_string(), one);
            }
        }
    }
    (out, twins)
}

/// Those of these pairs of which the first one is gone and only one other module has it, where it was already, and that one
/// with itself (SWAP-71).
fn into(
    old: &[Definition<'_>],
    new: &[Definition<'_>],
    pairs: &[[usize; 2]],
    is_gone: impl Fn(&Definition<'_>) -> bool,
) -> Vec<[usize; 2]> {
    let mut often: HashMap<usize, usize> = HashMap::new();
    for of in pairs {
        *often.entry(of[OLD]).or_default() += 1;
    }
    let is_called_so = |[a, b]: [usize; 2]| old[a].told[0] == new[b].told[0];
    let stay: HashMap<usize, usize> = pairs
        .iter()
        .filter(|&&of| is_called_so(of))
        .map(|&[a, b]| (b, a))
        .collect();
    let gone = pairs
        .iter()
        .filter(|&&of| often[&of[OLD]] == 1 && is_gone(&old[of[OLD]]) && !is_called_so(of));
    let gone = gone.filter_map(|&[a, b]| Some([[a, b], [*stay.get(&b)?, b]]));
    gone.flatten().collect()
}

/// Whether the words of the new version tell the operator or the interface that wandered from everything else: no other
/// one has its old name now, and a program of one module, where its names carry no mark, declares nothing that has one.
fn can_be_told(
    is: &Tree<'_>,
    new: &[Definition<'_>],
    (a, b): (&Definition<'_>, &Definition<'_>),
) -> bool {
    let mut there = new.iter().flat_map(|of| &of.told);
    if there.any(|name| a.told.contains(name)) {
        return false;
    }
    let declares =
        |&&top: &&usize| module::is_a_declaration(is, top) || is.head(top) == Some("defisland");
    let declared = is.tops().iter().filter(declares);
    let declared = declared.filter_map(|&top| declared_name(is, top));
    let declared: HashSet<&str> = declared.map(|(_, name)| name).collect();
    let mut unmarked = b.names.iter().filter(|name| !name.contains('{'));
    !unmarked.any(|name| declared.contains(name))
}

/// The operators that go on under one name though the two versions call them otherwise (SWAP-71): what the names alone do
/// not tell, since another one has the old name, or several have the same code.
#[derive(Clone, Debug, Default)]
pub(crate) struct Kin {
    /// For each of them in a version the one of the new version by whose name it goes, by their numbers.
    pub(super) alike: [BTreeMap<usize, usize>; 2],
    /// Those of the old version whose name another one has now: the calls that are left go by that.
    pub(super) left: BTreeSet<usize>,
    /// The types that are the same though the run calls them otherwise.
    pub(super) types: Twins,
}

impl Kin {
    /// Those of these versions; or the reason to stop: an interface has wandered that the new version does not call as before.
    pub(super) fn of(sides: [Side<'_>; 2]) -> Result<Kin, &'static str> {
        let mut out = Kin::default();
        let is_alone = |side: &Side<'_>| !side.modules.are_many() && side.modules.called.is_empty();
        if sides.iter().all(is_alone) {
            return Ok(out);
        }
        let all = sides.map(|side| definitions(side.tree, |word| side.modules.told(word)));
        let [old, new] = &all;
        let pairs = same(old, new);
        let went = gone(old, new, &pairs);
        // What has its name in the text now may be called otherwise by the run. An operator has that name in the tree, too.
        let there = new.iter().filter(|of| !of.is_a_type);
        let there = there.map(|of| &of.names[0]);
        let there: HashSet<Cow<'_, str>> = there.map(|name| module::told(name)).collect();
        let is_there = |of: &Definition<'_>| there.contains(&module::told(of.names[0]));
        let into = into(old, new, &pairs, |of| !is_there(of));
        let mut alike = [&went[..], &into].concat();
        alike.retain(|of| !old[of[OLD]].is_a_type);
        let operator = |side: usize, of: usize| {
            let mut defops = sides[side].scoped.defops.iter();
            let found = defops.position(|defop| defop.node == all[side][of].node);
            found.ok_or(WANDERED)
        };
        for &[a, b] in &alike {
            let of_the_same = alike.iter().filter(|of| of[OLD] == a).map(|of| of[NEW]);
            let name = operator(NEW, of_the_same.min().unwrap_or(b))?;
            let [a_now, b_now] = [operator(OLD, a)?, operator(NEW, b)?];
            out.alike[OLD].insert(a_now, name);
            out.alike[NEW].insert(b_now, name);
            if went.contains(&[a, b]) && is_there(&old[a]) {
                out.left.insert(a_now);
            }
        }
        out.types = sides[NEW].modules.twins.clone();
        Ok(out)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.alike[OLD].is_empty() && self.types[OLD].is_empty()
    }

    /// What stands in the code of a version for this word, where that is the name of a type with a twin.
    pub(super) fn of_a_type(&self, side: usize, word: &str) -> Option<String> {
        let (name, fields) = module::before_its_fields(word);
        let one = self.types[side].get(name)?;
        // No text of a program has a space before it.
        Some(format!(" {one}{fields}"))
    }
}
