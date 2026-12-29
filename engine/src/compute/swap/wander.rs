//! What wanders from one module to another between two versions (P15 of ADR-0074, SWAP-70, SWAP-71). For the run it stays
//! what it was, and so the new version gives it the names that it had: its values hold those of the types, and a swap
//! compares the code of two versions with those of the operators.
//!
//! Where another operator has the old name of one, where several of the same code wander, and where the other module had it
//! already, names alone do not tell that: the swap gives them one ([`Kin`]). A value of a type of which one of the last two
//! holds keeps the name that it has: no rule says which one of the new version it is, and there its cell has another type
//! (SWAP-70).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::{NEW, OLD, Side};
use crate::module::{self, Called, Modules};
use crate::part::FAULT;
use crate::read::Tree;
use crate::scope::declared_name;

/// With more pairs than that the engine does not count: so many definitions of one text are none of a show.
const MOST_PAIRS: usize = 1 << 14;
const MANY: &str = "more definitions of one text than the engine counts";

#[derive(Clone, Copy, PartialEq, Eq)]
enum What {
    /// A record or an enum, of which values hold the names.
    Type,
    Operator,
    Interface,
}

/// A definition whose code another module may hold.
struct Definition<'t> {
    node: usize,
    what: What,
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
        let what = match head {
            "defrecord" | "defenum" => What::Type,
            "defop" => What::Operator,
            "definterface" => What::Interface,
            _ => return None,
        };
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
            what,
            told: names.iter().map(|name| told(name).into_owned()).collect(),
            names,
            code: tree.text_as(top, code),
            words: words.collect(),
        })
    });
    definitions.collect()
}

/// The pairs of definitions of two versions that have the same code, in which each name means the same, by itself or by
/// such a pair; nothing where there are too many.
fn same(old: &[Definition<'_>], new: &[Definition<'_>]) -> Option<Vec<[usize; 2]>> {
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
        return None;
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
            return Some(left);
        }
        pairs = left;
    }
}

fn is_called_so(old: &[Definition<'_>], new: &[Definition<'_>], [a, b]: [usize; 2]) -> bool {
    old[a].told[0] == new[b].told[0]
}

/// Those of these pairs whose names differ, of which neither one is the same as before under its own name.
fn gone(old: &[Definition<'_>], new: &[Definition<'_>], pairs: &[[usize; 2]]) -> Vec<[usize; 2]> {
    let stay = pairs.iter().filter(|&&of| is_called_so(old, new, of));
    let stay: Vec<[usize; 2]> = stay.copied().collect();
    let stays = |side: usize| stay.iter().map(|of| of[side]).collect::<HashSet<_>>();
    let [here, there] = [stays(0), stays(1)];
    let gone = pairs
        .iter()
        .filter(|[a, b]| !here.contains(a) && !there.contains(b));
    gone.copied().collect()
}

/// What the run calls the definitions of a version that comes after another one: each in its tree, the new one as it
/// stands in the text.
pub(crate) fn called([(was, before), (is, now)]: [(&Tree<'_>, &Modules); 2]) -> Called {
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
            let known = match of.what == What::Type {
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
    let all = same(&old, &new).unwrap_or_default();
    let pairs = gone(&old, &new, &all);
    let mut kept: HashMap<&str, &str> = HashMap::new();
    for &[a, b] in &pairs {
        let is_the_only_one = pairs.iter().filter(|of| of[0] == a || of[1] == b).count() == 1;
        let (a, b) = (&old[a], &new[b]);
        if !is_the_only_one || a.what != What::Type && !can_be_told(is, &new, (a, b)) {
            continue;
        }
        let its = a
            .names
            .iter()
            .copied()
            .zip(a.told.iter().map(String::as_str));
        let its = its.map(|(name, told)| if a.what == What::Type { name } else { told });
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
            let (called, is_as_ever) = match of.what == What::Type {
                true => (&mut out.types, now == name),
                false => (&mut out.others, module::told(&now) == module::told(name)),
            };
            if !is_as_ever {
                called.insert(name.to_string(), now);
            }
        }
    }
    out
}

/// Those of these pairs of which the first one is gone, or one of its names, and only one other module has it, where it was
/// already, and that one with itself (SWAP-71).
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
    let is_called_so = |of| is_called_so(old, new, of);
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

/// Gives each interface that alone has wandered to another module its old name, as the model does it, and another one that
/// has this name now a new one: so what names the first one means the same as before, and what names the other one does
/// not. These names, each as the old version has it and as the new one is written; nothing where there are too many.
fn called_as_before(
    old: &[Definition<'_>],
    new: &mut [Definition<'_>],
) -> Option<Vec<(String, String)>> {
    let pairs = gone(old, new, &same(old, new)?);
    let alone = pairs.iter().filter(|&&[a, b]| {
        let of_these = pairs.iter().filter(|of| of[OLD] == a || of[NEW] == b);
        old[a].what == What::Interface && of_these.count() == 1
    });
    let names = alone.flat_map(|&[a, b]| old[a].told.iter().zip(&new[b].told));
    let names: Vec<_> = names.map(|(was, is)| (was.clone(), is.clone())).collect();
    let known: HashMap<&str, &str> = names.iter().map(|(was, is)| (&**is, &**was)).collect();
    let taken: HashSet<&str> = names.iter().map(|(was, _)| &**was).collect();
    for of in new {
        for word in of.told.iter_mut().chain(&mut of.words) {
            if let Some(was) = known.get(&**word) {
                *word = was.to_string();
            } else if taken.contains(&**word) {
                // No text of a program has a space in a name.
                word.push(' ');
            }
        }
    }
    Some(names)
}

/// Whether an operator is written as a method is called in the run: to the model, which gives only a type and an interface
/// that wandered its old name, the two are one then.
fn has_a_method_like_an_operator(new: &[Definition<'_>], written: &[Vec<String>]) -> bool {
    let of = |what: What| (0..new.len()).filter(move |&k| new[k].what == what);
    let methods: HashSet<&String> = of(What::Interface).flat_map(|k| &new[k].told).collect();
    of(What::Operator).any(|k| methods.contains(&written[k][0]))
}

/// Whether of definitions that have wandered each one of the old version that has the same code as one of the new version
/// has the same code as all that this one goes with. That is not so where one of two twins now calls something else; then
/// the model gives them the first of their names in the order of the alphabet, and one of them can lose its state.
fn are_all_with_all(went: &[[usize; 2]]) -> bool {
    let mut with: HashMap<usize, BTreeSet<usize>> = HashMap::new();
    for &[a, b] in went {
        with.entry(a).or_default().insert(b);
    }
    let mut from: HashMap<usize, usize> = HashMap::new();
    went.iter()
        .all(|&[a, b]| with[&a] == with[from.entry(b).or_insert(a)])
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

/// Operators, by their numbers, and names of types and interfaces.
#[derive(Clone, Debug, Default)]
pub(super) struct Left {
    pub(super) operators: BTreeSet<usize>,
    pub(super) words: BTreeSet<String>,
}

impl Left {
    pub(super) fn is_empty(&self) -> bool {
        self.operators.is_empty() && self.words.is_empty()
    }
}

/// By which name something goes in the code of a version.
#[derive(Clone, Debug)]
struct GoesBy {
    one: String,
    /// Whether it is another word behind a prefix, as every name of a program is (MOD-21). The model gives an interface its
    /// old name where no other one of the same code has wandered, and all else here a name without a prefix.
    with_a_prefix: bool,
}

/// The definitions that go on under one name though the two versions call them otherwise (SWAP-70, SWAP-71): what the names
/// alone do not tell, since another one has the old name, or several have the same code; and an operator of which that is
/// so only since it stands behind a prefix in one of the versions and without one in the other.
#[derive(Clone, Debug, Default)]
pub(crate) struct Kin {
    /// For each of them in a version the one of the new version by whose name it goes, by their numbers.
    pub(super) alike: [BTreeMap<usize, usize>; 2],
    /// The names of the types and interfaces in a version, and of their cases and methods, each with the one of the new
    /// version by which it goes.
    words: [BTreeMap<String, GoesBy>; 2],
    /// Those of the old version whose name another one has now: the calls that are left go by that.
    pub(super) left: Left,
}

impl Kin {
    /// Those of these versions; the reason to stop where the model lets the names of modules decide, or confuses two
    /// definitions.
    pub(super) fn of(sides: [Side<'_>; 2]) -> Result<Kin, &'static str> {
        let mut out = Kin::default();
        let is_alone = |side: &Side<'_>| !side.modules.are_many() && side.modules.called.is_empty();
        if sides.iter().all(is_alone) {
            return Ok(out);
        }
        let numbers = sides.map(|side| {
            let defops = side.scoped.defops.iter().enumerate();
            let defops = defops.map(|(k, defop)| (defop.node, k));
            defops.collect::<HashMap<usize, usize>>()
        });
        // An operator has the name of the text here, whatever the run calls it.
        let all = sides.map(|side| {
            let tops = side.tree.tops().iter();
            let names = tops.filter(|&&top| side.tree.head(top) == Some("defop"));
            let names = names.filter_map(|&top| side.tree.leaf(*side.tree.call_of(top)?.get(1)?));
            let names: HashSet<&str> = names.collect();
            definitions(side.tree, |word| match names.contains(word) {
                true => module::told(word),
                false => side.modules.told(word),
            })
        });
        let [old, mut new] = all;
        let written: Vec<Vec<String>> = new.iter().map(|of| of.told.clone()).collect();
        for (was, is) in called_as_before(&old, &mut new).ok_or(MANY)? {
            let goes_by = GoesBy {
                one: is.clone(),
                with_a_prefix: true,
            };
            out.words[OLD].insert(was, goes_by.clone());
            out.words[NEW].insert(is, goes_by);
        }
        let (old, new) = (&old[..], &new[..]);
        if has_a_method_like_an_operator(new, &written) {
            return Err(FAULT);
        }
        let pairs = same(old, new).ok_or(MANY)?;
        let went = gone(old, new, &pairs);
        if !are_all_with_all(&went) {
            return Err(FAULT);
        }
        let there: HashSet<&String> = new.iter().flat_map(|of| &of.told).collect();
        let is_there = |of: &Definition<'_>, k: usize| there.contains(&of.told[k]);
        let into = into(old, new, &pairs, |of| match of.what {
            What::Operator => !is_there(of, 0),
            What::Type | What::Interface => (0..of.told.len()).any(|k| !is_there(of, k)),
        });
        // Whether this name of such a pair is gone, or one that goes by it.
        let goes_into = |[a, b]: [usize; 2], k: usize| {
            let mut gone = into.iter().filter(|&&of| {
                let is_from_there = !is_called_so(old, new, of);
                of[NEW] == b && is_from_there && (of[OLD] == a || old[a].told[k] == new[b].told[k])
            });
            gone.any(|of| !is_there(&old[of[OLD]], k))
        };
        let alike = [&went[..], &into].concat();
        for &[a, b] in &alike {
            let of_the_same = alike.iter().filter(|of| of[OLD] == a).map(|of| of[NEW]);
            let name = of_the_same.min().unwrap_or(b);
            let is_gone = went.contains(&[a, b]);
            if old[a].what != What::Operator {
                let names = old[a].told.iter().zip(&written[b]).zip(&written[name]);
                for (k, ((was, is), one)) in names.enumerate() {
                    if !is_gone && !goes_into([a, b], k) {
                        continue;
                    }
                    let goes_by = GoesBy {
                        one: one.clone(),
                        with_a_prefix: false,
                    };
                    out.words[OLD].insert(was.clone(), goes_by.clone());
                    out.words[NEW].insert(is.clone(), goes_by);
                    if is_gone && there.contains(was) {
                        out.left.words.insert(was.clone());
                    }
                }
                continue;
            }
            let both = [(OLD, &old[a]), (NEW, &new[b])];
            let is_told = {
                let [was, is] = both.map(|(side, of)| sides[side].modules.told(of.names[0]));
                was == is
            };
            if is_gone
                && is_told
                && !is_written_otherwise(both.map(|(side, of)| (sides[side].tree, of)))
            {
                continue;
            }
            let number = |side: usize, of: &Definition<'_>| numbers[side].get(&of.node).copied();
            let [a_now, b_now] = both.map(|(side, of)| number(side, of));
            let name = number(NEW, &new[name]);
            let (Some(a_now), Some(b_now), Some(name)) = (a_now, b_now, name) else {
                continue;
            };
            out.alike[OLD].insert(a_now, name);
            out.alike[NEW].insert(b_now, name);
            if is_gone && there.contains(&old[a].told[0]) {
                out.left.operators.insert(a_now);
            }
        }
        Ok(out)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.alike[OLD].is_empty() && self.words[OLD].is_empty()
    }

    pub(super) fn has_words(&self) -> bool {
        !self.words[OLD].is_empty()
    }

    /// What stands in the code of a version for this word, where that is the name of a type or of an interface that goes by
    /// another one, but for these.
    pub(super) fn word(
        &self,
        side: Side<'_>,
        at: usize,
        node: usize,
        but_for: &Left,
    ) -> Option<String> {
        let (name, fields) = module::before_its_fields(side.tree.leaf(node)?);
        let name = side.modules.told(name);
        let GoesBy { one, with_a_prefix } = self.words[at].get(&*name)?;
        if but_for.words.contains(&*name) {
            return None;
        }
        // No text of a program has a space before it.
        let word = format!(" {one}{fields}");
        Some(match with_a_prefix {
            true => side.tree.word_as_code(node, word.into()).into_owned(),
            false => word,
        })
    }
}

/// Whether one of these versions names this operator behind a prefix, and the other one without.
fn is_written_otherwise(both: [(&Tree<'_>, &Definition<'_>); 2]) -> bool {
    let [old, new] = both.map(|(tree, of)| {
        let name = tree.children(of.node)[1];
        let mut has = [false; 2];
        for (_, is_behind_one) in tree.named(of.names[0]).filter(|&(node, _)| node != name) {
            has[usize::from(is_behind_one)] = true;
        }
        has
    });
    old[0] && new[1] || old[1] && new[0]
}
