use std::cell::RefCell;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};

use crate::compute::cells::Key;
use crate::read::Tree;

/// An expression that was computed, as it is written, and in how many lanes.
type Computed = (String, usize);

thread_local! {
    /// What was computed on this thread that may stand, since a test began to ask.
    static COMPUTED: RefCell<Option<Vec<Computed>>> = const { RefCell::new(None) };
}

/// The walk comes to compute an expression that may stand, for the first time in the tick in these lanes.
pub(super) fn is_computed(tree: &Tree<'_>, at: Key, lanes: &[bool], begins: bool) {
    let Some(mut computed) = COMPUTED.take() else {
        return;
    };
    if begins {
        let lanes = lanes.iter().filter(|&&on| on).count();
        computed.push((tree.nodes()[at.1].written().to_string(), lanes));
    }
    COMPUTED.set(Some(computed));
}

/// For each tick what of this program is computed that may stand.
fn computed(text: &str, ticks: usize) -> Vec<Vec<Computed>> {
    let of = |ticks: usize| {
        COMPUTED.set(Some(Vec::new()));
        let outcome = run_in_blocks(&Program::new(text), &Recording::ticks(ticks), Blocks::default());
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        COMPUTED.take().expect("it is there")
    };
    // The ticks before the last one compute the same without it.
    let mut before = 0;
    let of_a_tick = (1..=ticks).map(|ticks| {
        let mut all = of(ticks);
        let last = all.split_off(before);
        before = all.len() + last.len();
        last
    });
    of_a_tick.collect()
}

/// The ticks, counted from 1, in which this expression is computed, each with the number of lanes.
fn ticks_of(expression: &str, text: &str, ticks: usize) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (k, tick) in computed(text, ticks).iter().enumerate() {
        let lanes = tick.iter().filter(|(of, _)| of == expression).map(|(_, lanes)| lanes);
        let lanes: usize = lanes.sum();
        if lanes > 0 {
            found.push((k + 1, lanes));
        }
    }
    found
}
#[test]
fn dump() {
    let Ok(file) = std::env::var("DUMP") else { return };
    for line in std::fs::read_to_string(file).unwrap().split("\n====\n").filter(|t| !t.trim().is_empty()) {
        println!("#### {line}");
        let Ok(found) = std::panic::catch_unwind(|| computed(line, 4)) else { continue };
        for (k, tick) in found.iter().enumerate() { for (t, l) in tick { println!("@@ {} {l} {}", k + 1, t.split_whitespace().collect::<Vec<_>>().join(" ")); } }
    }
}
