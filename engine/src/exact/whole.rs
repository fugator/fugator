//! Which of two neighbours a power of e is rounded to, computed in whole numbers.
//!
//! The number and the middle between the two are compared with ever more digits until one is larger.

use std::cmp::Ordering;

/// The one of these neighbours that e to the x is rounded to; it lies between them.
#[cold]
pub(super) fn nearer(x: f32, low: f32, high: f32) -> f32 {
    // Beyond the largest `Float` it is rounded as if another came after that.
    let bound = |x: f32| match x.is_infinite() {
        true => two_to(128).copysign(f64::from(x)),
        false => f64::from(x),
    };
    let middle = (bound(low) + bound(high)) / 2.0;
    let found = side::<3>(x, middle)
        .or_else(|| side::<6>(x, middle))
        .or_else(|| side::<12>(x, middle));
    match found {
        Some(Ordering::Less) => low,
        Some(_) => high,
        // Of every `Float` it was computed, and 128 digits behind the point are enough.
        None if low.to_bits().is_multiple_of(2) => low,
        None => high,
    }
}

/// On which side of `middle` e to the x lies; None where so many digits do not say it.
fn side<const N: usize>(x: f32, middle: f64) -> Option<Ordering> {
    let (twos, power) = power_of_e(Fixed::<N>::of(f64::from(x)));
    let twos_of_it = exponent(middle);
    // Next to a power of two each may lie on another side of it.
    match (twos - twos_of_it).abs() <= 1 {
        true => power.against(Fixed::of(middle * two_to(-twos))),
        false => Some(twos.cmp(&twos_of_it)),
    }
}

/// The largest n with 2^n not above x.
fn exponent(x: f64) -> i32 {
    (x.to_bits() >> 52) as i32 - 1023
}

fn two_to(n: i32) -> f64 {
    f64::from_bits(((1023 + n) as u64) << 52)
}

/// (n, m) for e to the x, that is 2^n * m with m from 1 to 2, but for what is off.
fn power_of_e<const N: usize>(x: Fixed<N>) -> (i32, Fixed<N>) {
    let twos = (x.near() / std::f64::consts::LN_2).floor();
    let whole = Fixed::LN_2.times(Fixed::of(twos));
    let mut sum = Fixed::ZERO;
    powers(x.minus(whole), |_, term| sum = sum.plus(term));
    (twos as i32, sum)
}

/// The terms x^n / n! down to the first that is nothing here.
fn powers<const N: usize>(x: Fixed<N>, mut each: impl FnMut(usize, Fixed<N>)) {
    let mut term = Fixed::of(1.0);
    let mut n = 0;
    while term != Fixed::ZERO {
        each(n, term);
        n += 1;
        term = term.times(x).over(n as u64);
    }
}

/// A number in fixed point: N words, the lowest first, the last of them before the point; one below 0 as whole
/// numbers have it, in the complement of two. A product or quotient is off by less than one in the last place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fixed<const N: usize>([u64; N]);

impl<const N: usize> Fixed<N> {
    const ZERO: Self = Fixed([0; N]);

    /// 1/2 + 1/(2 * 4) + 1/(3 * 8) + ...
    const LN_2: Self = {
        let mut sum = Self::ZERO;
        let mut n = 1;
        while n < 64 * (N as u64 - 1) {
            let mut power = [0; N];
            power[N - 2 - (n as usize - 1) / 64] = 1 << (63 - (n - 1) % 64);
            sum = sum.plus(Fixed(power).over(n));
            n += 1;
        }
        sum
    };

    /// This number, which is less than 2^63; what lies below the last place is lost.
    fn of(x: f64) -> Self {
        let bits = x.abs().to_bits();
        let size = u128::from(bits & ((1 << 52) - 1) | 1 << 52);
        let place = 64 * (N as i32 - 1) + (bits >> 52) as i32 - 1075;
        let mut limbs = [0; N];
        if place > -53 && x != 0.0 {
            let (size, place) = match place {
                0.. => (size << (place % 64), place as usize / 64),
                _ => (size >> -place, 0),
            };
            limbs[place] = size as u64;
            if place + 1 < N {
                limbs[place + 1] = (size >> 64) as u64;
            }
        }
        match x < 0.0 {
            true => Fixed(limbs).negative(),
            false => Fixed(limbs),
        }
    }

    /// The number of binary64 next to it, or almost.
    fn near(self) -> f64 {
        let size = self.size();
        let limbs = size.0.iter().rev().take(3);
        let sum = limbs.fold(0.0, |sum, &limb| sum * two_to(64) + limb as f64) / two_to(128);
        if self.is_below_zero() { -sum } else { sum }
    }

    fn is_below_zero(self) -> bool {
        self.0[N - 1] >> 63 == 1
    }

    fn size(self) -> Self {
        match self.is_below_zero() {
            true => self.negative(),
            false => self,
        }
    }

    fn negative(self) -> Self {
        Self::ZERO.minus(self)
    }

    const fn plus(self, other: Self) -> Self {
        self.with(other.0, 0)
    }

    const fn minus(self, other: Self) -> Self {
        let mut other = other.0;
        let mut n = 0;
        while n < N {
            other[n] = !other[n];
            n += 1;
        }
        self.with(other, 1)
    }

    const fn with(self, other: [u64; N], mut carry: u128) -> Self {
        let mut sum = self.0;
        let mut n = 0;
        while n < N {
            carry += sum[n] as u128 + other[n] as u128;
            sum[n] = carry as u64;
            carry >>= 64;
            n += 1;
        }
        Fixed(sum)
    }

    fn times(self, other: Self) -> Self {
        let (a, b) = (self.size().0, other.size().0);
        // Of the places that the product has twice as many of, those from this number's last one on, and the
        // one before them.
        let mut product = [0; N];
        let mut below = 0;
        for (i, &a) in a.iter().enumerate() {
            let mut carry = 0;
            for (j, &b) in b.iter().enumerate() {
                if i + j + 2 < N {
                    continue;
                }
                let place = match i + j + 2 - N {
                    0 => &mut below,
                    place if place <= N => &mut product[place - 1],
                    _ => continue,
                };
                let sum = u128::from(a) * u128::from(b) + u128::from(*place) + carry;
                *place = sum as u64;
                carry = sum >> 64;
            }
            if i + 1 < N {
                product[i + 1] = carry as u64;
            }
        }
        let product = Fixed(product);
        match self.is_below_zero() != other.is_below_zero() {
            true => product.negative(),
            false => product,
        }
    }

    const fn over(self, n: u64) -> Self {
        let below_zero = self.0[N - 1] >> 63 == 1;
        let size = if below_zero {
            Self::ZERO.minus(self)
        } else {
            self
        };
        let mut quotient = [0; N];
        let mut rest = 0;
        let mut k = N;
        while k > 0 {
            k -= 1;
            let part = (rest as u128) << 64 | size.0[k] as u128;
            quotient[k] = (part / n as u128) as u64;
            rest = (part % n as u128) as u64;
        }
        let quotient = Fixed(quotient);
        if below_zero {
            Self::ZERO.minus(quotient)
        } else {
            quotient
        }
    }

    /// How it compares with another; None where the two are so near that what is off counts.
    fn against(self, other: Self) -> Option<Ordering> {
        let between = self.minus(other);
        let size = between.size().0;
        if size[1..].iter().all(|&limb| limb == 0) && size[0] < 1 << 40 {
            return None;
        }
        Some(match between.is_below_zero() {
            true => Ordering::Less,
            false => Ordering::Greater,
        })
    }
}
