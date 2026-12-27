//! The steps of the drawing over places and directions: each is one of `Float`, rounded to binary32, in the
//! order in which the rules write it (DRAW-52, ADR-0094 P22).

/// A place or a direction.
pub(crate) type V3 = [f32; 3];

pub(crate) fn plus<const N: usize>(a: [f32; N], b: [f32; N]) -> [f32; N] {
    std::array::from_fn(|n| a[n] + b[n])
}

pub(super) fn minus<const N: usize>(a: [f32; N], b: [f32; N]) -> [f32; N] {
    std::array::from_fn(|n| a[n] - b[n])
}

pub(crate) fn times<const N: usize>(a: [f32; N], k: f32) -> [f32; N] {
    a.map(|x| x * k)
}

/// From the left: x·x′ + y·y′, then + z·z′ (LIB-36).
pub(super) fn dot<const N: usize>(a: [f32; N], b: [f32; N]) -> f32 {
    let mut sum = a[0] * b[0];
    for n in 1..N {
        sum += a[n] * b[n];
    }
    sum
}

pub(super) fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn length<const N: usize>(a: [f32; N]) -> f32 {
    dot(a, a).sqrt()
}

/// `a` with length 1 (LIB-37, LIB-39).
pub(super) fn unit<const N: usize>(a: [f32; N]) -> [f32; N] {
    let length = length(a);
    a.map(|x| x / length)
}

/// `a` with length 1, and zeros where its length is 0 (DRAW-82).
pub(super) fn unit_or_zero<const N: usize>(a: [f32; N]) -> [f32; N] {
    if length(a) == 0.0 { [0.0; N] } else { unit(a) }
}

/// The point a + (b − a)·s.
pub(super) fn between<const N: usize>(a: [f32; N], b: [f32; N], s: f32) -> [f32; N] {
    plus(a, times(minus(b, a), s))
}

/// Whether each of its numbers is finite.
pub(super) fn is_finite<const N: usize>(a: [f32; N]) -> bool {
    a.iter().all(|x| x.is_finite())
}

/// `x` within the limits: under the lower one that, over the upper one the other.
pub(super) fn clamp(x: f32, low: f32, high: f32) -> f32 {
    if x < low {
        low
    } else if x > high {
        high
    } else {
        x
    }
}
