//! What is found only because two definitions have one name (TYPE-36). Which of them a use means only the repair shows
//! (TYPE-33), so each repair is looked at: the program in which one of them alone has the name, as the others have
//! another one, or are gone. What a repair takes away without bringing anything but hints came from the name, and so did
//! what none of them leaves.

use std::collections::{HashMap, HashSet};

use crate::part::{FAULT, LARGE_REPAIRS};
use crate::read::Tree;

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

/// Those of the findings in this program that came from a name of two definitions. `say` looks at a repaired one.
pub(crate) fn healed(
    tree: &Tree<'_>,
    doubled: &[Vec<Named>],
    told: &Said,
    say: &mut dyn for<'c> FnMut(Tree<'c>) -> Result<Said, &'static str>,
) -> Result<HashSet<(String, u32)>, &'static str> {
    if told.found.iter().all(|(code, _)| is_of_a_name(code)) {
        return Ok(HashSet::new());
    }
    let repairs: usize = doubled.iter().map(|places| 2 * places.len()).sum();
    if repairs.saturating_mul(tree.size()) > MOST_LOOKED_AT {
        return Err(LARGE_REPAIRS);
    }
    let leaves = (0..tree.size()).filter_map(|node| tree.leaf(node));
    let longest = leaves.map(|leaf| leaf.chars().count()).max();
    // Longer than any name: nothing has it, nor does a name with it.
    let fresh = "q".repeat(1 + longest.unwrap_or(0));
    // As the rule says it, and as the model does.
    let mut repaired = [Repaired::default(), Repaired::default()];
    for places in doubled {
        for one in places {
            let others = || places.iter().filter(|of| of.name != one.name);
            let names = others().map(|of| (of.name, tree.leaf(of.name).unwrap_or_default()));
            let names: HashMap<usize, String> = names
                .map(|(node, name)| (node, format!("{name}{fresh}")))
                .collect();
            let still = say(tree.with_other_names(&names))?;
            let counts = still.beside(told)?;
            for repaired in &mut repaired {
                repaired.takes(told, counts, &HashSet::new());
            }
            let forms: Option<HashSet<usize>> = others().map(|of| of.form).collect();
            let Some(forms) = forms else {
                continue;
            };
            let left = say(tree.with_nothing_in(&forms, &fresh))?;
            // Else something needs what is gone.
            let found = left.beside(&still);
            let is_whole = |found: &HashSet<_>| found.is_subset(&still.found);
            let found = match counts {
                Some(_) => found?.filter(|found| is_whole(found)),
                None => None,
            };
            // The model has all that is gone in line 1, so two definitions less have a second finding on their name there.
            let of_a_name = ("E-NAME-02".to_string(), 1);
            let is_seen = forms.len() == 1 || still.found.contains(&of_a_name);
            if let Some(found) = found {
                let lines = forms.iter().flat_map(|&form| {
                    let last = (form..tree.end(form)).map(|node| tree.nodes()[node].line);
                    tree.nodes()[form].line..=last.max().unwrap_or(0)
                });
                let lines = lines.collect();
                for repaired in &mut repaired[..1 + usize::from(is_seen)] {
                    repaired.takes(told, Some(found), &lines);
                }
            }
        }
    }
    let [healed, as_the_model] = repaired.map(Repaired::healed);
    match healed == as_the_model {
        true => Ok(healed),
        false => Err(FAULT),
    }
}
