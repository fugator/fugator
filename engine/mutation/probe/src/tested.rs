//! Every kind of fault, in functions whose values the test in `lib.rs` looks at. `untested.rs` holds the same code, and
//! none looks there.

#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub left: i32,
    pub right: i32,
}

pub fn turned(on: bool) -> bool {
    !on
}

pub fn negated(n: i32) -> i32 {
    -n
}

pub fn computed(a: i32, b: i32) -> [i32; 10] {
    [
        a + b,
        a - b,
        a * b,
        a / b,
        a % b,
        a & b,
        a | b,
        a ^ b,
        a << b,
        a >> b,
    ]
}

pub fn assigned(n: i32, by: i32) -> [i32; 10] {
    let mut all = [n; 10];
    all[0] += by;
    all[1] -= by;
    all[2] *= by;
    all[3] /= by;
    all[4] %= by;
    all[5] &= by;
    all[6] |= by;
    all[7] ^= by;
    all[8] <<= by;
    all[9] >>= by;
    all
}

pub fn compared(a: i32, b: i32) -> [bool; 6] {
    [a == b, a != b, a < b, a <= b, a > b, a >= b]
}

/// With `+` for `-` the compiler refuses it, but only once it builds the code.
pub fn below_the_last(n: u32) -> bool {
    n < u32::MAX - 1
}

pub fn joined(a: bool, b: bool) -> [bool; 2] {
    [a && b, a || b]
}

/// Rows of operators, which bind anew where a fault puts in another one.
pub fn in_a_row(a: bool, b: bool, c: bool) -> [bool; 4] {
    [a && b && c, a || b || c, a && b || c, a || b && c]
}

pub fn sums(a: i32, b: i32, c: i32) -> [i32; 6] {
    [
        a + b + c,
        a - b - c,
        a * b + c,
        a + b * c,
        a & b | c,
        (a + b) * c,
    ]
}

pub fn differ(a: i32, b: i32, c: i32) -> [bool; 2] {
    [a + b == c && a < b, a == b || b + c != a]
}

/// Whether `&&` and `||` ask for their right side.
pub fn asked(a: bool, b: bool) -> [i32; 2] {
    let mut times = [0; 2];
    let mut right = |k: usize| {
        times[k] = 1;
        b
    };
    let _ = a && right(0);
    let _ = a || right(1);
    times
}

pub fn kind(n: i32) -> i32 {
    match n {
        0 => 5,
        1 | 2 => 6,
        n if n > 9 => 7,
        n if n < 3 => 8,
        _ => 9,
    }
}

pub fn known(n: Option<i32>, on: bool) -> i32 {
    if on && let Some(n) = n { n } else { 0 }
}

pub fn from_a_place(pair: Pair) -> Pair {
    Pair { left: 7, ..pair }
}

pub fn from_a_call(pair: Pair) -> Pair {
    Pair {
        right: 7,
        ..from_a_place(pair)
    }
}

pub fn counted(
    n: i32,
) -> impl Iterator<Item = i32> + DoubleEndedIterator + ExactSizeIterator + Clone {
    if n < 0 {
        return (n..1).step_by(2);
    }
    (0..n).step_by(1)
}

const SCALE: i32 = 3 * 4;
const BELOW: i32 = -3;
const STEPS: [i32; 3] = {
    let mut all = [1; 3];
    let mut k = 1;
    while k < 3 {
        all[k] = all[k - 1] * 2 + k as i32;
        k += 1;
    }
    all
};

pub fn scaled(n: i32) -> [i32; 3] {
    [n + SCALE, BELOW - n, STEPS.iter().sum()]
}
