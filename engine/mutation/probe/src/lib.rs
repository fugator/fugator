//! The same code twice: a test notices every fault in the one, and nothing any in the other. And what must not get a
//! switch.

// As the engine does it: the copy with the switches must build all the same.
#[cfg(test)]
extern crate self as probe;

macro_rules! within_most {
    ($n:expr) => {
        $n < IN_A_MACRO
    };
}

pub mod apart;
pub mod tested;
pub mod untested;

#[cfg(test)]
mod tests {
    use std::fmt::Debug;
    use std::panic::catch_unwind;

    use crate::apart::*;
    use crate::tested::*;

    const BOTH: [bool; 2] = [false, true];

    fn say<T: Debug>(all: &mut String, name: &str, value: impl Fn() -> T + std::panic::UnwindSafe) {
        let value = catch_unwind(value).map_or("panics".to_string(), |value| format!("{value:?}"));
        all.push_str(&format!("{name}: {value}\n"));
    }

    /// Where it fails it prints what each function gives. A run compares that too: a fault behind a switch must give
    /// the same as the fault alone.
    #[test]
    fn every_function_gives_what_it_gave() {
        let mut all = String::new();
        for a in BOTH {
            say(&mut all, &format!("turned {a}"), || turned(a));
            for b in BOTH {
                say(&mut all, &format!("joined {a} {b}"), || joined(a, b));
                say(&mut all, &format!("asked {a} {b}"), || asked(a, b));
                for c in BOTH {
                    say(&mut all, &format!("in_a_row {a} {b} {c}"), || {
                        in_a_row(a, b, c)
                    });
                }
            }
        }
        for (a, b) in [(9, 2), (2, 9), (5, 5), (-7, 3), (6, 1)] {
            say(&mut all, &format!("negated {a}"), || negated(a));
            say(&mut all, &format!("computed {a} {b}"), || computed(a, b));
            say(&mut all, &format!("assigned {a} {b}"), || assigned(a, b));
            say(&mut all, &format!("compared {a} {b}"), || compared(a, b));
            for c in [1, 4, a + b, a - b] {
                say(&mut all, &format!("sums {a} {b} {c}"), || sums(a, b, c));
                say(&mut all, &format!("differ {a} {b} {c}"), || differ(a, b, c));
            }
        }
        for n in [0, u32::MAX - 2, u32::MAX - 1, u32::MAX] {
            say(&mut all, &format!("below_the_last {n}"), || {
                below_the_last(n)
            });
        }
        for n in [-1, 0, 1, 2, 3, 9, 10, 11] {
            say(&mut all, &format!("kind {n}"), || kind(n));
            say(&mut all, &format!("counted {n}"), || {
                let all = counted(n);
                let back: Vec<_> = all.clone().rev().collect();
                (all.len(), back, all.collect::<Vec<_>>())
            });
            say(&mut all, &format!("scaled {n}"), || scaled(n));
            say(&mut all, &format!("wide {n}"), || wide(n));
            say(&mut all, &format!("within {n}"), || within(n));
            say(&mut all, &format!("fused {n}"), || {
                fused(n).collect::<Vec<_>>()
            });
        }
        for on in BOTH {
            say(&mut all, &format!("known {on}"), || known(Some(3), on));
        }
        let pair = Pair { left: 1, right: 2 };
        say(&mut all, "from_a_place", || from_a_place(pair));
        say(&mut all, "from_a_call", || from_a_call(pair));
        assert_eq!(all, include_str!("values.txt"));
    }
}
