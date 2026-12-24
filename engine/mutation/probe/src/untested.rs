//! The code of `tested.rs`, which no test looks at here.

#[derive(Debug, PartialEq)]
pub struct Pair {
    pub left: i32,
    pub right: i32,
}

pub fn turned(on: bool) -> bool {
    !on
}

pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}

pub fn both(a: bool, b: bool) -> bool {
    a && b
}

pub fn less(a: i32, b: i32) -> bool {
    a < b
}

pub fn counted(n: u32) -> u32 {
    let mut count = 0;
    for _ in 0..n {
        count += 1;
    }
    count
}

pub fn kind(n: i32) -> i32 {
    match n {
        0 => 5,
        n if n > 9 => 6,
        _ => 7,
    }
}

pub fn from_seven(pair: Pair) -> Pair {
    Pair { left: 7, ..pair }
}
