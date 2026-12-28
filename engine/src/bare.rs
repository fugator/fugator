//! What the bare name of an operator of the library stands for: the `fn` that calls it (`73-library`, LIB-63). The tree
//! gets this `fn` in the place of the name (`read/bare.rs`), so all that holds for a `fn` holds for the name, too.
//!
//! With how many arguments an operator may be called, its own rules say. No list repeats that here: the checker is asked
//! whether a call with so many arguments, of which nothing is known, is wrong.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

/// With how many arguments it is asked for at most: no operator of the library has to have more.
const ASKED: usize = 8;

/// What a call has because of where it stands, whatever its arguments are.
const IN_ITS_PLACE: [&str; 3] = ["E-REIN-01", "E-REIN-02", "E-GROESSE-02"];

/// What a call has that has another number of arguments than it may, or lacks a word: the `:else` of a `min-of`, the
/// `:max` of an `iterate-until`.
const MISCALLED: [&str; 3] = ["E-AUFRUF-01", "E-SAMMLUNG-01", "E-SCHLEIFE-01"];

/// What a name of the library is that stands where a value does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bare {
    /// An operator that may have so many arguments.
    Operator(Numbers),
    /// An operator of which each call wants a word; one with state, or without.
    WantsAWord { has_state: bool },
    /// A form, a word that means something only in one, or what takes a name as it stands (LIB-64).
    Form,
}

/// The numbers of arguments that an operator may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Numbers {
    pub(crate) least: usize,
    /// Of fewer it is not known whether it takes them, from so many on: no rule says what a `merge` of nothing is.
    unknown_from: usize,
    /// Whether it takes any more, too.
    pub(crate) are_several: bool,
}

impl Numbers {
    pub(crate) fn hold(self, count: usize) -> bool {
        match self.are_several {
            true => count >= self.unknown_from,
            false => count == self.least,
        }
    }
}

/// What this name of the library is where it stands bare, or why the engine does not know it. What the checker has said
/// of a name once holds from then on.
pub(crate) fn of(name: &str) -> Result<Bare, &'static str> {
    static KNOWN: Mutex<Option<HashMap<String, Result<Bare, &'static str>>>> = Mutex::new(None);
    let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&of) = known().as_ref().and_then(|known| known.get(name)) {
        return of;
    }
    let of = asked(name);
    let mut known = known();
    let known = known.get_or_insert_default();
    known.insert(name.to_string(), of);
    of
}

fn asked(name: &str) -> Result<Bare, &'static str> {
    // For each number of arguments the errors in such a call; none where nobody knows them.
    let found: Vec<Option<HashSet<String>>> = (0..=ASKED)
        .map(|count| {
            let arguments: String = (0..count).map(|k| format!(" x{k}")).collect();
            crate::errors_of(&format!(
                "(let [f (fn [{arguments}] ({name}{arguments}))] 1)"
            ))
        })
        .collect::<Result<_, _>>()?;
    let has = |count: usize, codes: &[&str]| {
        let found = found[count].as_ref();
        found.is_some_and(|found| codes.iter().any(|&code| found.contains(code)))
    };
    let is_right = |&count: &usize| {
        let found = found[count].as_ref();
        found.is_some_and(|found| {
            found
                .iter()
                .all(|code| IN_ITS_PLACE.contains(&code.as_str()))
        })
    };
    let may_be = |&count: &usize| !has(count, &MISCALLED);
    let right: Vec<usize> = (0..=ASKED).filter(is_right).collect();
    let possible: Vec<usize> = (0..=ASKED).filter(may_be).collect();
    let counts = match right.is_empty() {
        false => &right,
        true => &possible,
    };
    Ok(match counts[..] {
        [] => Bare::WantsAWord {
            has_state: (0..=ASKED).all(|count| has(count, &["E-REIN-01"])),
        },
        // Whatever stands in it, it is wrong otherwise than by their number.
        _ if counts.len() > ASKED && right.is_empty() => Bare::Form,
        [least, ..] => Bare::Operator(Numbers {
            least,
            unknown_from: possible.first().map_or(least, |&first| first.min(least)),
            are_several: counts.len() > 1,
        }),
    })
}
