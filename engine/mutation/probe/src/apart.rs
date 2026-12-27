//! What looks as if a switch could do it, and would then do less than the fault: the run must build it alone.

use std::iter::FusedIterator;

// It stands after a name, in the width.
const WIDTH: usize = 1 + 4;

pub fn wide(n: i32) -> String {
    let more = WIDTH;
    format!("{n:WIDTH$}{more}")
}

// The macro of another file names it.
const IN_A_MACRO: i32 = 3 * 4;

pub fn within(n: i32) -> (bool, i32) {
    (within_most!(n), IN_A_MACRO)
}

// Not all that it says of what it gives holds for what a switch would give.
pub fn fused(n: i32) -> impl Iterator<Item = i32> + FusedIterator {
    0..n
}
