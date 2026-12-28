//! What wanders from one module to another between two versions (P15 of ADR-0074, SWAP-70, SWAP-71).

use std::collections::{HashMap, HashSet};

use super::Side;
use crate::module;

/// The definitions whose code another module may hold.
const HEADS: [&str; 4] = ["defop", "defrecord", "defenum", "definterface"];

/// Whether a module of the old version has a definition no more that another one of the new version has. For the swap it is
/// the same with another name (SWAP-43, SWAP-70, SWAP-71); the engine tells definitions apart by their names alone.
pub(crate) fn has_one_wandered(sides: [Side<'_>; 2]) -> bool {
    if !sides.iter().any(|side| side.modules.are_many()) {
        return false;
    }
    // By the code without the names of the modules: the modules that hold it.
    let [old, new] = sides.map(|side| {
        let mut held: HashMap<String, HashSet<String>> = HashMap::new();
        for &top in side.tree.tops() {
            let Some(&[head, name, ..]) = side.tree.call_of(top) else {
                continue;
            };
            let is_one = side
                .tree
                .leaf(head)
                .is_some_and(|head| HEADS.contains(&head));
            if let Some(name) = side.tree.leaf(name).filter(|_| is_one) {
                let code = (side.tree).text_as(top, |_, word| module::without_a_number(word));
                let name = side.modules.told(name).into_owned();
                held.entry(code).or_default().insert(name);
            }
        }
        held
    });
    old.iter()
        .any(|(code, was)| new.get(code).is_some_and(|is| !was.is_subset(is)))
}
