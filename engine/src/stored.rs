//! `Stored` and `Save` (`65-stored`): what a program declares, and what each `Stored` of a run holds.
//!
//! What a `Save` writes is on its way like a message from its tick (STORE-04); the island that saves
//! reads it from its next tick on (STORE-03). A restart keeps the last of each `Stored` (STORE-28).
//! What is there is held with the type under which it was saved, as the program writes it: the model is
//! not determined where the `Stored` that reads it names another ([`SHAPES`]).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use crate::Finding;
use crate::Value;
use crate::carried;
use crate::earlier::{Mail, Times};
use crate::module::Modules;
use crate::part::FAULT;
use crate::port::{Load, Turn, read_by_all};
use crate::read::Tree;
use crate::scope::{Declared, Spelled};

/// The box of the model where a value was kept under another type than the one that now reads it.
pub(crate) const SHAPES: &str = "shapes";

/// A declaration `(Stored name words…)` on the top level.
#[derive(Debug)]
pub(crate) struct Stored {
    pub(crate) node: usize,
    pub(crate) name: String,
    /// The type after its `:type`, where that stands, and how it is written.
    pub(crate) of: Declared,
    pub(crate) written: usize,
    pub(crate) spelled: Rc<Spelled>,
    /// The expression after `:else`.
    pub(crate) start: Option<usize>,
    /// The path after `:file` (STORE-10).
    pub(crate) file: Option<String>,
    /// The names after `:was` (STORE-18).
    pub(crate) was: Vec<String>,
}

/// The `Stored` that a program declares.
#[derive(Debug, Default)]
pub(crate) struct Declarations {
    /// Those written as one, in reading order.
    pub(crate) all: Vec<Stored>,
    /// The names that stand in any, also where the rest of it is not written as one.
    pub(crate) names: HashSet<String>,
    /// The names of those that the walk has met on the top level, and of those whose words have a fault: what
    /// such a name means is like a hole (FIND-12).
    pub(crate) written: HashSet<String>,
    pub(crate) faulty: HashSet<String>,
}

impl Declarations {
    /// The `Stored` of this name; of two the first (STORE-12).
    pub(crate) fn of(&self, name: &str) -> Option<usize> {
        let found = self.all.iter().position(|stored| stored.name == name);
        found.filter(|_| !self.faulty.contains(name))
    }
}

/// What lies in a `Stored`: the type as it was written where it was saved, and the value.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    pub(crate) of: Rc<Spelled>,
    pub(crate) value: Arc<Value>,
}

/// What a `Save` wrote.
#[derive(Clone, Debug)]
struct Save {
    /// The name of the island that saves.
    sender: String,
    sent: i128,
    leaves: i128,
    held: Held,
    size: usize,
}

/// What the `Save` of a run wrote into one name, in the order of their ticks.
#[derive(Clone, Debug, Default)]
struct Saves {
    all: Vec<Save>,
    /// More than one island has saved: before a swap another one than after it.
    mixed: bool,
    /// Whether something was saved since [`Store::news`] told it last.
    is_new: bool,
}

impl Saves {
    /// The last of those that a tick of this island sees where `is_there` says which of another one: of its own the last
    /// one computed, of another island the last one sent, which is another one only where a swap has shortened a block
    /// that was computed (STORE-03). The model takes the last in the order of ISLAND-06, which goes by the names of the
    /// islands first; where that is another one, it says something else than STORE-03.
    fn last(
        &self,
        reader: &str,
        is_there: impl Fn(&Save) -> bool,
    ) -> Result<Option<&Held>, &'static str> {
        let is_seen = |save: &&Save| save.sender == reader || is_there(save);
        let Some(last) = self.all.iter().rfind(is_seen) else {
            return Ok(None);
        };
        if last.sender == reader {
            return Ok(Some(&last.held));
        }
        let seen = || self.all.iter().filter(is_seen);
        if self.mixed && seen().any(|save| save.sender > last.sender) {
            return Err(FAULT);
        }
        let of_its = seen().filter(|save| save.sender == last.sender);
        let last = of_its.max_by_key(|save| save.sent);
        Ok(last.map(|save| &save.held))
    }
}

/// What every `Stored` of a run holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct Store {
    /// What was there when the run began, by its name.
    kept: HashMap<String, Held>,
    saves: HashMap<String, Saves>,
    /// How many `Save` it holds, and how much is in them.
    held: Load,
}

impl Store {
    /// A `Save` into this `Stored` leaves the tick of an island.
    pub(crate) fn save(
        &mut self,
        into: &Stored,
        sender: &str,
        (sent, leaves): (i128, i128),
        value: &Value,
    ) -> Result<(), &'static str> {
        let size = carried::load(value);
        self.held.take(size)?;
        let saves = self.saves.entry(into.name.clone()).or_default();
        saves.mixed |= saves.all.last().is_some_and(|last| last.sender != sender);
        saves.all.push(Save {
            sender: sender.to_string(),
            sent,
            leaves,
            held: Held {
                of: Rc::clone(&into.spelled),
                value: Arc::new(value.clone()),
            },
            size,
        });
        saves.is_new = true;
        Ok(())
    }

    /// What `(stored x)` gives in this tick (STORE-03, STORE-04): under its name, else under the
    /// first one of its `:was` under which something is there (STORE-18); none where nothing is.
    pub(crate) fn content(
        &self,
        turn: &Turn<'_>,
        stored: &Stored,
    ) -> Result<Option<&Value>, &'static str> {
        let reader = turn.reader();
        let is_there = |save: &Save| {
            // No `:offset` holds for what is stored, so it does not stop.
            let tick = reader.arrival(&Mail::VALUES, (save.sent, save.leaves));
            tick.is_ok_and(|tick| tick <= turn.k.into())
        };
        for name in [&stored.name].into_iter().chain(&stored.was) {
            let saved = match self.saves.get(name) {
                Some(saves) => saves.last(turn.name, is_there)?,
                None => None,
            };
            if let Some(held) = saved.or_else(|| self.kept.get(name)) {
                // What a value is then whose type, or the definition of it, says something else, no rule
                // says.
                return match held.of.is(&stored.spelled)? {
                    true => Ok(Some(&held.value)),
                    false => Err(SHAPES),
                };
            }
        }
        Ok(None)
    }

    /// What is there after the run: what was saved last (STORE-28).
    pub(crate) fn left(self) -> Store {
        let Store {
            mut kept, saves, ..
        } = self;
        for (name, saves) in saves {
            if let Some(last) = saves.all.into_iter().last() {
                kept.insert(name, last.held);
            }
        }
        Store {
            kept,
            ..Store::default()
        }
    }

    /// Drops what no tick reads again: a `Save` before one that is `behind` every island.
    pub(crate) fn forget(&mut self, mut behind: impl FnMut(Times) -> bool) {
        for saves in self.saves.values_mut() {
            let all = &saves.all;
            let times = |k: usize| (all[k].sent, all[k].leaves);
            let read = read_by_all(all.len(), times, &mut behind);
            saves.all.drain(..read);
        }
        let saves = self.saves.values().flat_map(|saves| &saves.all);
        self.held = Load::of(saves.map(|save| save.size));
    }

    /// What lies under this name, as it was saved last.
    pub(crate) fn held(&self, name: &str) -> Option<&Held> {
        let last = self.saves.get(name).and_then(|saves| saves.all.last());
        last.map(|save| &save.held).or_else(|| self.kept.get(name))
    }

    /// This lies under this name from the begin of the run on.
    pub(crate) fn begins_with(&mut self, name: &str, held: Held) {
        self.kept.insert(name.to_string(), held);
    }

    /// What was saved last under each name under which something was saved since the last time (STORE-28).
    pub(crate) fn news(&mut self) -> impl Iterator<Item = (&str, &Held)> {
        let new = |saves: &mut Saves| std::mem::take(&mut saves.is_new);
        self.saves.iter_mut().filter_map(move |(name, saves)| {
            let is_new = new(saves);
            let last = saves.all.last().filter(|_| is_new)?;
            Some((name.as_str(), &last.held))
        })
    }

    pub(crate) fn load(&self) -> Load {
        self.held
    }
}

/// STORE-19: between two versions a `Stored` goes, and one with another name and the same type comes
/// without `:was`. What the two declare is read as they are written.
///
/// The model tells the modules of the types apart by their numbers in the block, so the findings are
/// known where their names say the same.
pub(crate) fn renamed(versions: [(&Tree<'_>, &Modules); 2]) -> Result<Vec<Finding>, &'static str> {
    let [old, new] = versions.map(|(tree, _)| written(tree));
    let is_in = |name: &str, all: &[Written<'_>]| all.iter().any(|of| of.name == name);
    let lines = |by_module: bool| -> Vec<u32> {
        let text = |version: usize, of: &Written<'_>| {
            let (tree, modules) = versions[version];
            of.of.map(|node| {
                tree.text_as(node, |_, word| match by_module {
                    true => modules.told(word),
                    false => word.into(),
                })
            })
        };
        let gone = old.iter().filter(|of| !is_in(of.name, &new));
        let gone: HashSet<Option<String>> = gone.map(|of| text(0, of)).collect();
        let comes = new.iter().filter(|of| !is_in(of.name, &old) && !of.was);
        let comes = comes.filter(|of| gone.contains(&text(1, of)));
        comes.map(|of| of.line).collect()
    };
    let found = lines(false);
    if found != lines(true) {
        return Err(FAULT);
    }
    let finding = |line| Finding {
        code: "W-SPEICHER-01".to_string(),
        line,
    };
    Ok(found.into_iter().map(finding).collect())
}

/// A declaration as a version writes it: its name, what stands after its first `:type`, whether it has
/// a `:was`, and its line.
struct Written<'a> {
    name: &'a str,
    of: Option<usize>,
    was: bool,
    line: u32,
}

/// The `Stored` of a version, of two with one name the first.
fn written<'a>(tree: &Tree<'a>) -> Vec<Written<'a>> {
    let mut out: Vec<Written<'a>> = Vec::new();
    for &top in tree.tops() {
        let Some(&[head, name, ref rest @ ..]) = tree.call_of(top) else {
            continue;
        };
        let Some(name) = tree
            .name(name)
            .filter(|_| tree.leaf(head) == Some("Stored"))
        else {
            continue;
        };
        let Some(pairs) = tree.pairs(rest) else {
            continue;
        };
        let first = |word: &str| pairs.iter().find(|pair| pair.0 == word).map(|pair| pair.1);
        if !out.iter().any(|of| of.name == name) {
            out.push(Written {
                name,
                of: first(":type"),
                was: first(":was").is_some(),
                line: tree.nodes()[top].line,
            });
        }
    }
    out
}
