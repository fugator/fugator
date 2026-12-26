//! The steps of the drawing: each is one of `Float`, rounded to binary32, in the order in which the
//! rules write it (DRAW-52, ADR-0094 P22). What leaves the numbers, by a result beyond the largest
//! `Float` or by a division by 0, stops the engine (`non-finite`, #656), and nothing may hide it: a
//! limit or a comparison further on can turn an infinity into an ordinary number.

use std::cell::Cell;

/// A place or a direction.
pub(crate) type V3 = [f32; 3];

/// Computes steps and sees the result of each.
pub(crate) trait Steps {
    /// The result of a step, as it is.
    fn seen(&self, result: f32) -> f32;

    fn add(&self, a: f32, b: f32) -> f32 {
        self.seen(a + b)
    }

    fn sub(&self, a: f32, b: f32) -> f32 {
        self.seen(a - b)
    }

    fn mul(&self, a: f32, b: f32) -> f32 {
        self.seen(a * b)
    }

    /// A division by 0 gives an infinity or no number, so it is seen like the other results.
    fn div(&self, a: f32, b: f32) -> f32 {
        self.seen(a / b)
    }

    fn root(&self, a: f32) -> f32 {
        self.seen(a.sqrt())
    }

    fn plus<const N: usize>(&self, a: [f32; N], b: [f32; N]) -> [f32; N] {
        std::array::from_fn(|n| self.add(a[n], b[n]))
    }

    fn minus<const N: usize>(&self, a: [f32; N], b: [f32; N]) -> [f32; N] {
        std::array::from_fn(|n| self.sub(a[n], b[n]))
    }

    fn times<const N: usize>(&self, a: [f32; N], k: f32) -> [f32; N] {
        a.map(|x| self.mul(x, k))
    }

    /// From the left: x·x′ + y·y′, then + z·z′ (LIB-36).
    fn dot<const N: usize>(&self, a: [f32; N], b: [f32; N]) -> f32 {
        let mut sum = self.mul(a[0], b[0]);
        for n in 1..N {
            sum = self.add(sum, self.mul(a[n], b[n]));
        }
        sum
    }

    fn cross(&self, a: V3, b: V3) -> V3 {
        [
            self.sub(self.mul(a[1], b[2]), self.mul(a[2], b[1])),
            self.sub(self.mul(a[2], b[0]), self.mul(a[0], b[2])),
            self.sub(self.mul(a[0], b[1]), self.mul(a[1], b[0])),
        ]
    }

    fn length<const N: usize>(&self, a: [f32; N]) -> f32 {
        self.root(self.dot(a, a))
    }

    /// `a` with length 1 (LIB-37, LIB-39).
    fn unit<const N: usize>(&self, a: [f32; N]) -> [f32; N] {
        let length = self.length(a);
        a.map(|x| self.div(x, length))
    }

    /// `a` with length 1, and zeros where its length is 0 (DRAW-82).
    fn unit_or_zero<const N: usize>(&self, a: [f32; N]) -> [f32; N] {
        if self.length(a) == 0.0 {
            [0.0; N]
        } else {
            self.unit(a)
        }
    }

    /// The point a + (b − a)·s.
    fn between<const N: usize>(&self, a: [f32; N], b: [f32; N], s: f32) -> [f32; N] {
        self.plus(a, self.times(self.minus(b, a), s))
    }
}

/// Remembers whether every result was a number.
#[derive(Debug, Default)]
pub(crate) struct Watched {
    left: Cell<bool>,
}

impl Watched {
    /// Whether every result so far was a number.
    pub(crate) fn sound(&self) -> bool {
        !self.left.get()
    }
}

impl Steps for Watched {
    fn seen(&self, result: f32) -> f32 {
        self.left.set(self.left.get() | !result.is_finite());
        result
    }
}

/// For steps whose last result shows whether each before it was a number.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Unwatched;

impl Steps for Unwatched {
    fn seen(&self, result: f32) -> f32 {
        result
    }
}

/// For steps of which it is certain beforehand that each gives a number.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Certain;

impl Steps for Certain {
    fn seen(&self, result: f32) -> f32 {
        debug_assert!(result.is_finite());
        result
    }
}

/// `x` within the limits: under the lower one that, over the upper one the other.
pub(crate) fn clamp(x: f32, low: f32, high: f32) -> f32 {
    if x < low {
        low
    } else if x > high {
        high
    } else {
        x
    }
}
