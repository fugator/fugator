//! Which of two neighbours a number is rounded to, computed in whole numbers.
//!
//! The number and the middle between the two are compared with ever more digits until one is larger. Of the
//! functions that go back from a value to an angle or an exponent it is the value that is compared: `asin x`
//! lies above m where `sin m` lies below x. So this needs only the series of e, sine and cosine.

use std::cmp::Ordering;

use super::{Of, logarithm};

/// A quarter turn, as [`quarter_turns`] counts what is left.
pub(super) const QUARTER: i128 = 1 << 126;

/// The digits of 2/pi behind the point.
const TWO_OVER_PI: [u64; 4] = [
    0xa2f9_836e_4e44_1529,
    0xfc27_57d1_f534_ddc0,
    0xdb62_9599_3c43_9041,
    0xfe51_63ab_debb_c561,
];

/// How many quarter turns are nearest to the angle x, a `Float` from an eighth of a turn on, but for whole turns,
/// and what is left, in parts of [`QUARTER`]; that is off by less than 2^24 parts.
#[inline(always)]
pub(super) fn quarter_turns(x: f64) -> (u32, i128) {
    let bits = x.to_bits();
    // x is size * 2^exponent, with a size of 24 digits.
    let size = (bits >> 29 & 0x7f_ffff | 1 << 23) as u128;
    let exponent = (bits >> 52) as i32 - 1023 - 23;
    // The digits of 2/pi * 2^exponent from that of 2 on: those before give whole turns only.
    let first = exponent - 2;
    let word = |n: i32| match n {
        0.. => u128::from(TWO_OVER_PI[n as usize]),
        _ => 0,
    };
    let (at, off) = (first.div_euclid(64), first.rem_euclid(64));
    let above = word(at) << 64 | word(at + 1);
    let digits = match off {
        0 => above,
        _ => above << off | word(at + 2) >> (64 - off),
    };
    let parts = size.wrapping_mul(digits).wrapping_add(QUARTER as u128 / 2);
    let turns = (parts >> 126) as u32;
    let rest = (parts & (QUARTER as u128 - 1)) as i128 - QUARTER / 2;
    (turns, rest)
}

/// What is left of a quarter turn as a number of binary64, off by less than 2^-52 of itself. As long as it has
/// 52 digits in its upper word, those are enough, and quick to take.
#[inline(always)]
pub(super) fn near(rest: i128) -> f64 {
    let upper = (rest >> 64) as i64;
    match upper.unsigned_abs() >> 52 {
        0 => rest as f64,
        _ => upper as f64 * (1u128 << 64) as f64,
    }
}

/// The one of these neighbours that the number is rounded to; it lies between them.
#[cold]
pub(super) fn nearer(of: Of, low: f32, high: f32) -> f32 {
    // Beyond the largest `Float` it is rounded as if another came after that.
    let bound = |x: f32| match x.is_infinite() {
        true => two_to(128).copysign(f64::from(x)),
        false => f64::from(x),
    };
    let middle = (bound(low) + bound(high)) / 2.0;
    let even = || match low.to_bits() % 2 {
        0 => low,
        _ => high,
    };
    if let Of::Pow(x, y) = of
        && let Some(power) = short_power(x, y)
        && power == middle
    {
        return even();
    }
    let found = side::<3>(of, middle)
        .or_else(|| side::<6>(of, middle))
        .or_else(|| side::<12>(of, middle));
    match found {
        Some(Ordering::Less) => low,
        Some(_) => high,
        // Of one argument every `Float` was computed, and 128 digits behind the point are enough. That two
        // arguments need more than 700 is as likely as that a guess of 600 digits is right.
        None => even(),
    }
}

/// x to the y, where the root that y takes of x is a number of few digits: only there the power can be one that
/// lies in the middle between two `Float`.
fn short_power(x: f32, y: f32) -> Option<f64> {
    let split = |x: f64| {
        let bits = x.to_bits();
        let size = bits & ((1 << 52) - 1) | 1 << 52;
        let last = size.trailing_zeros();
        (size >> last, (bits >> 52) as i32 - 1075 + last as i32)
    };
    let (mut size, mut twos) = split(f64::from(x));
    let (times, mut roots) = split(f64::from(y.abs()));
    while roots < 0 {
        let root = size.isqrt();
        if root * root != size || twos % 2 != 0 {
            return None;
        }
        (size, twos, roots) = (root, twos / 2, roots + 1);
    }
    let times = u32::try_from(u128::from(times) << roots.min(64)).ok()?;
    // The power is size^times * 2^(twos times), or one over that. An odd size above 1 gives no short number there.
    let power = size.checked_pow(times).filter(|&power| power < 1 << 53)?;
    let twos = i64::from(twos) * i64::from(times);
    match y > 0.0 {
        true => Some(power as f64 * two_to(twos.clamp(-600, 600) as i32)),
        false if power == 1 => Some(two_to(-twos.clamp(-600, 600) as i32)),
        false => None,
    }
}

/// On which side of `middle` the number lies; None where so many digits do not say it.
fn side<const N: usize>(of: Of, middle: f64) -> Option<Ordering> {
    let number = Fixed::<N>::of;
    let above = |a: Fixed<N>, b: Fixed<N>| a.against(b);
    match of {
        Of::Sin(x) => above(circle_at(x).0, number(middle)),
        Of::Cos(x) => above(circle_at(x).1, number(middle)),
        Of::Tan(x) => {
            let (sine, cosine) = circle_at(x);
            let there = number(middle).times(cosine);
            match cosine.is_below_zero() {
                false => above(sine, there),
                true => above(there, sine),
            }
        }
        Of::Asin(x) => above(number(f64::from(x)), circle(number(middle)).0),
        Of::Acos(x) => above(circle(number(middle)).1, number(f64::from(x))),
        Of::Angle { y, x } => {
            let (y, x) = (f64::from(y), f64::from(x));
            // So small an angle is less than y / x by less than any such quotient can be from a middle that it
            // is not equal to; and the product is exact.
            if x > 0.0 && y / x < 1.0 / (1 << 26) as f64 {
                return Some(match y > middle * x {
                    true => Ordering::Greater,
                    false => Ordering::Less,
                });
            }
            // The point is on the side of the ray at that angle where the sine of the angle between is.
            let long = two_to(-exponent(y.max(x.abs())));
            let (sine, cosine) = circle(number(middle));
            above(cosine.times(number(y * long)), sine.times(number(x * long)))
        }
        Of::Exp(x) => power_against(number(f64::from(x)), middle),
        Of::Log(x) => {
            let x = f64::from(x);
            power_against(number(middle), x).map(Ordering::reverse)
        }
        Of::Pow(x, y) => {
            let exponent = logarithm_of(x).times(number(f64::from(y)));
            power_against(exponent, middle)
        }
    }
}

/// How e to the x compares with a number above 0.
fn power_against<const N: usize>(x: Fixed<N>, number: f64) -> Option<Ordering> {
    let (twos, power) = power_of_e(x);
    let twos_of_it = exponent(number);
    // Next to a power of two each may lie on another side of it.
    match (twos - twos_of_it).abs() <= 1 {
        true => power.against(Fixed::of(number * two_to(-twos))),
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

/// The sine and the cosine of a `Float` from 0 on.
fn circle_at<const N: usize>(x: f32) -> (Fixed<N>, Fixed<N>) {
    let x = f64::from(x);
    if x < 0.75 {
        return circle(Fixed::of(x));
    }
    let (turns, rest) = quarter_turns(x);
    let mut limbs = [0; N];
    let size = rest.unsigned_abs() << 2;
    (limbs[N - 2], limbs[N - 3]) = ((size >> 64) as u64, size as u64);
    let (sine, cosine) = circle(Fixed(limbs).times(Fixed::quarter()));
    let sine = if rest < 0 { sine.negative() } else { sine };
    match turns % 4 {
        0 => (sine, cosine),
        1 => (cosine, sine.negative()),
        2 => (sine.negative(), cosine.negative()),
        _ => (cosine.negative(), sine),
    }
}

/// The sine and the cosine of a number of few digits before the point, by their power series.
fn circle<const N: usize>(x: Fixed<N>) -> (Fixed<N>, Fixed<N>) {
    let mut sums = [Fixed::ZERO; 4];
    powers(x, |n, term| sums[n % 4] = sums[n % 4].plus(term));
    (sums[1].minus(sums[3]), sums[0].minus(sums[2]))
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

/// The logarithm of x: that which binary64 finds, and that of x over e to it, which is close to 1.
fn logarithm_of<const N: usize>(x: f32) -> Fixed<N> {
    let x = f64::from(x);
    let near = logarithm(x);
    let (twos, power) = power_of_e(Fixed::<N>::of(-near));
    let rest = power.times(Fixed::of(x * two_to(twos)));
    let rest = rest.minus(Fixed::of(1.0));
    let mut sum = Fixed::of(near);
    let (mut power, mut n) = (rest, 1);
    while power.size() != Fixed::ZERO {
        let term = power.over(n);
        sum = if n % 2 == 0 {
            sum.minus(term)
        } else {
            sum.plus(term)
        };
        power = power.times(rest);
        n += 1;
    }
    sum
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

    /// pi/2, to 128 places.
    fn quarter() -> Self {
        let mut limbs = [0; N];
        limbs[N - 1] = 1;
        limbs[N - 2] = 0x921f_b544_42d1_8469;
        limbs[N - 3] = 0x898c_c517_01b8_39a2;
        Fixed(limbs)
    }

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
