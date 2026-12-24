//! Every kind of fault in a function that a test looks at: `untested.rs` holds the same code, and none looks there.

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

#[test]
fn looks_at_each() {
    assert_eq!([turned(false), turned(true)], [true, false]);
    assert_eq!(sum(2, 3), 5);
    assert_eq!([both(true, true), both(true, false)], [true, false]);
    assert_eq!([less(1, 2), less(2, 2), less(3, 2)], [true, false, false]);
    assert_eq!(counted(3), 3);
    assert_eq!([kind(0), kind(9), kind(10)], [5, 7, 6]);
    let pair = Pair { left: 1, right: 2 };
    assert_eq!(from_seven(pair), Pair { left: 7, right: 2 });
}
