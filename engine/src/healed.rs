//! What is found only because two definitions have one name (TYPE-36). Which of them a use means only the repair shows
//! (TYPE-33), so each repair is looked at: the program in which one of them alone has the name, as the others have
//! another one, or are gone. What a repair takes away without bringing anything but hints came from the name, and so did
//! what none of them leaves.

use std::collections::{HashMap, HashSet};

use crate::part::LARGE_REPAIRS;
use crate::read::Tree;

/// Looks at a repaired program.
type Say<'s> = dyn for<'c> FnMut(Tree<'c>) -> Result<Said, &'static str> + 's;

/// How many nodes all the repairs may have together before looking at them takes too long.
const MOST_LOOKED_AT: usize = 1 << 20;

/// Where a definition gives a name that another one gives, too.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Named {
    /// The leaf of the name.
    pub(crate) name: usize,
    /// The form on the top level that defines only this, and maybe what belongs to it.
    pub(crate) form: Option<usize>,
}

/// What is found in a program, each as its code and its line, and why it stops: the reason, the line and what stands there.
pub(crate) struct Said {
    pub(crate) found: HashSet<(String, u32)>,
    pub(crate) stops: HashSet<(&'static str, u32, String)>,
    /// Why the engine cannot say what else is found.
    pub(crate) unstated: Option<&'static str>,
}

impl Said {
    /// What is found, where that counts: nothing where the program stops at more than this other one.
    fn beside(&self, other: &Said) -> Result<Option<&HashSet<(String, u32)>>, &'static str> {
        match (self.stops.is_subset(&other.stops), self.unstated) {
            (false, _) => Ok(None),
            (true, Some(reason)) => Err(reason),
            (true, None) => Ok(Some(&self.found)),
        }
    }
}

pub(crate) fn is_of_a_name(code: &str) -> bool {
    code.starts_with("E-NAME")
}

/// What the repairs do to what is found.
#[derive(Default)]
struct Repaired {
    /// What each of them takes away.
    by_each: Option<HashSet<(String, u32)>>,
    /// What those take away that bring nothing but hints.
    without_others: HashSet<(String, u32)>,
}

impl Repaired {
    /// Looks at one more, which leaves this; none where the repaired program stops and this one does not: it says
    /// nothing. What is wrong in the lines that are gone it does not take away.
    fn takes(&mut self, told: &Said, left: Option<&HashSet<(String, u32)>>, gone: &HashSet<u32>) {
        let mut taken = HashSet::new();
        if let Some(left) = left {
            let is_taken = |of: &&(String, u32)| {
                !is_of_a_name(&of.0) && !gone.contains(&of.1) && !left.contains(*of)
            };
            taken.extend(told.found.iter().filter(is_taken).cloned());
            let mut new = left.difference(&told.found);
            if new.all(|(code, _)| code.starts_with("W-")) {
                self.without_others.extend(taken.iter().cloned());
            }
        }
        self.by_each = Some(match self.by_each.take() {
            Some(before) => before.intersection(&taken).cloned().collect(),
            None => taken,
        });
    }

    fn healed(self) -> HashSet<(String, u32)> {
        let mut healed = self.without_others;
        healed.extend(self.by_each.unwrap_or_default());
        healed
    }
}

/// The names of a program that can be repaired.
#[derive(Default)]
pub(crate) struct Names {
    /// For each name of two definitions where they give it.
    pub(crate) doubled: Vec<Vec<Named>>,
    /// For each name that two `use` bring a module (MOD-12), and each of them but the first, what its uses are called where
    /// that one alone brings it.
    pub(crate) brought: Vec<HashMap<usize, String>>,
    /// The holes that stand for the name of a declaration.
    pub(crate) unnamed: Vec<usize>,
    /// The words of the program that such a declaration can be called by. Of those that no form can mean it by there is
    /// one: with each of them the program is the same.
    pub(crate) words: Vec<String>,
}

impl Names {
    /// Whether a finding can come from one of them.
    pub(crate) fn are_none(&self) -> bool {
        self.doubled.is_empty() && self.brought.is_empty() && self.unnamed.is_empty()
    }

    /// The findings in this program that came from them. `say` looks at a repaired one.
    pub(crate) fn healed(
        &self,
        tree: &Tree<'_>,
        told: &Said,
        say: &mut Say<'_>,
    ) -> Result<HashSet<(String, u32)>, &'static str> {
        let is_more = told.found.iter().any(|(code, _)| !is_of_a_name(code));
        let doubled: usize = self.doubled.iter().map(|places| 2 * places.len()).sum();
        let by_a_name = usize::from(is_more) * (doubled + self.brought.len());
        let by_a_word = usize::from(!told.found.is_empty()) * self.unnamed.len() * self.words.len();
        if (by_a_name + by_a_word).saturating_mul(tree.size()) > MOST_LOOKED_AT {
            return Err(LARGE_REPAIRS);
        }
        let mut healed = HashSet::new();
        if by_a_name > 0 {
            healed.extend(self.by_a_name(tree, told, say)?);
        }
        if by_a_word > 0 {
            healed.extend(self.by_a_word(tree, told, say)?);
        }
        Ok(healed)
    }

    /// What goes once a declaration with a hole for its name has one that stands in the program (FIND-17). What the program
    /// finds with that name, it says once it stands there; a name that brings a finding of its own is none.
    fn by_a_word(
        &self,
        tree: &Tree<'_>,
        told: &Said,
        say: &mut Say<'_>,
    ) -> Result<HashSet<(String, u32)>, &'static str> {
        let mut healed = HashSet::new();
        for &hole in &self.unnamed {
            for word in &self.words {
                let there = say(tree.with_other_names(&HashMap::from([(hole, word.clone())])))?;
                if let Some(reason) = there.unstated {
                    return Err(reason);
                }
                let mut new = there.found.difference(&told.found);
                if !new.any(|(code, _)| is_of_a_name(code)) {
                    healed.extend(told.found.difference(&there.found).cloned());
                }
            }
        }
        Ok(healed)
    }

    /// Those that came from a name of two definitions, or from one that two `use` bring.
    fn by_a_name(
        &self,
        tree: &Tree<'_>,
        told: &Said,
        say: &mut Say<'_>,
    ) -> Result<HashSet<(String, u32)>, &'static str> {
        let leaves = (0..tree.size()).filter_map(|node| tree.leaf(node));
        let longest = leaves.map(|leaf| leaf.chars().count()).max();
        // Longer than any name: nothing has it, nor does a name with it.
        let fresh = "q".repeat(1 + longest.unwrap_or(0));
        let mut repaired = Repaired::default();
        for places in &self.doubled {
            for one in places {
                // Each of the others with a name of its own.
                let others = places.iter().filter(|of| of.name != one.name);
                let others = others.enumerate();
                let others: Vec<(String, &Named)> = others
                    .map(|(k, of)| (format!("{fresh}{}", "q".repeat(k)), of))
                    .collect();
                let names = others.iter().map(|(new, of)| {
                    let name = tree.leaf(of.name).unwrap_or_default();
                    (of.name, format!("{name}{new}"))
                });
                let still = say(tree.with_other_names(&names.collect()))?;
                let counts = still.beside(told)?;
                repaired.takes(told, counts, &HashSet::new());
                let forms = others.iter().map(|(new, of)| Some((of.form?, &**new)));
                let forms: Option<HashMap<usize, &str>> = forms.collect();
                let Some(forms) = forms else {
                    continue;
                };
                let left = say(tree.with_nothing_in(&forms))?;
                // Else something needs what is gone.
                let found = left.beside(&still);
                let is_whole = |found: &HashSet<_>| found.is_subset(&still.found);
                let found = match counts {
                    Some(_) => found?.filter(|found| is_whole(found)),
                    None => None,
                };
                if let Some(found) = found {
                    let lines = forms.keys().flat_map(|&form| {
                        let last = (form..tree.end(form)).map(|node| tree.nodes()[node].line);
                        tree.nodes()[form].line..=last.max().unwrap_or(0)
                    });
                    repaired.takes(told, Some(found), &lines.collect());
                }
            }
        }
        for names in &self.brought {
            let left = say(tree.with_other_names(names))?;
            repaired.takes(told, left.beside(told)?, &HashSet::new());
        }
        Ok(repaired.healed())
    }
}
