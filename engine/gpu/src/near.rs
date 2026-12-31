//! `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log` and `pow` on the GPU, and the noise.
//!
//! WGSL has functions with these names, but says little of what they give: its `sin` may miss the exact number
//! by 2^-11, and beyond half a turn by anything. So every card gives other numbers, and none could be compared
//! with the CPU. Here each function is written out in steps of binary32 and of whole numbers. A card that rounds
//! each step to the nearest `Float` gives the bits of the function of the same name in Rust beside it, and that is
//! at most a few `Float` away from the exact result (`tests/functions.rs`), within what WGSL allows its own (AN-03).
//!
//! The CPU gives the exact result, rounded once (NUM-20). That takes binary64, which WGSL does not have, or
//! several times as many steps.
//!
//! In the text for the shader every step that rounds goes through `rounded`, for the reasons at `shader` in
//! `wgsl.rs`, and `along(a, b, c)` is `a + b * c`. The coefficients of a polynomial are those with the least
//! largest error in its range, each rounded to a `Float`.

use std::f32::consts::{FRAC_PI_2, LN_2, LOG2_E};

use fugator::Head;

/// What the GPU gives for this function; one that takes one number passes over the second.
pub fn near(head: Head, a: f32, b: f32) -> f32 {
    let found = match head {
        Head::Sin => sine(a),
        Head::Cos => cosine(a),
        Head::Tan => tangent(a),
        Head::Asin => arcsine(a),
        Head::Acos => arccosine(a),
        Head::Atan => arctangent(a, 1.0),
        Head::Atan2 => arctangent(a, b),
        Head::Exp => exponential(a),
        Head::Log => logarithm(a),
        Head::Pow => power(a, b),
        _ => unreachable!("only these are near the exact result"),
    };
    // Where the bits count, each NaN has the same (NUM-24).
    if found.is_nan() { f32::NAN } else { found }
}

/// The function of the shader that computes this one.
pub(crate) fn name(head: Head) -> Option<&'static str> {
    Some(match head {
        Head::Sin => "sine",
        Head::Cos => "cosine",
        Head::Tan => "tangent",
        Head::Asin => "arcsine",
        Head::Acos => "arccosine",
        Head::Atan | Head::Atan2 => "arctangent",
        Head::Exp => "exponential",
        Head::Log => "logarithm",
        Head::Pow => "power",
        _ => return None,
    })
}

/// The text of the functions that these steps of a shader call.
pub(crate) fn called(steps: &str) -> String {
    let texts: [(&[&str], &str); 4] = [
        (&["sine", "cosine", "tangent"], CIRCLE),
        (&["arcsine", "arccosine", "arctangent"], ANGLES),
        (&["exponential", "logarithm", "power"], POWERS),
        (&["noise2", "noise3"], NOISE),
    ];
    let calls = |name: &&str| steps.contains(&format!(" {name}("));
    let called = texts.iter().filter(|(names, _)| names.iter().any(calls));
    let called: String = called.map(|&(_, text)| text).collect();
    match called.is_empty() {
        true => called,
        false => format!("{SHARED}{called}"),
    }
}

const SHARED: &str = "
fn along(a: f32, b: f32, c: f32) -> f32 { return rounded(a + rounded(b * c)); }
fn turned(x: f32, by: f32) -> f32 {
  return bitcast<f32>(bitcast<u32>(x) ^ (bitcast<u32>(by) & 0x80000000u));
}
";

/// The upper 32 bits of a product.
fn high(a: u32, b: u32) -> u32 {
    ((u64::from(a) * u64::from(b)) >> 32) as u32
}

/// The digits of 2/pi behind the point, after 32 zeros.
const TWO_OVER_PI: [u32; 8] = [
    0,
    0xa2f9_836e,
    0x4e44_1529,
    0xfc27_57d1,
    0xf534_ddc0,
    0xdb62_9599,
    0x3c43_9041,
    0xfe51_63ab,
];

/// How many quarter turns are nearest to an angle from 0 on, but for whole turns, and the angle that is left.
///
/// The angle is size * 2^exponent, with a size of 24 digits, and is multiplied with the 96 digits of 2/pi that
/// begin where a digit counts two quarter turns: those before give whole turns only. Of the product the upper 64
/// digits stay, the first two of them for the turns. No `Float` is so near to a whole number of quarter turns that
/// what is left has less than 32 of them.
fn quarters(x: f32) -> (u32, f32) {
    if x < 0.785 {
        return (0, x);
    }
    let bits = x.to_bits();
    let size = bits & 0x7f_ffff | 0x80_0000;
    let first = (bits >> 23) - 120;
    let (at, by) = ((first >> 5) as usize, first & 31);
    let word = |n: usize| TWO_OVER_PI[at + n] << by | TWO_OVER_PI[at + n + 1] >> 1 >> (31 - by);
    let more = high(size, word(2));
    let lower = size.wrapping_mul(word(1)).wrapping_add(more);
    let upper = size
        .wrapping_mul(word(0))
        .wrapping_add(high(size, word(1)))
        .wrapping_add(u32::from(lower < more));
    let turns = upper.wrapping_add(1 << 29) >> 30;
    let left = upper.wrapping_sub(turns << 30);
    let is_below = left >> 31 == 1;
    let (left, lower) = match is_below {
        true => (
            (!left).wrapping_add(u32::from(lower == 0)),
            lower.wrapping_neg(),
        ),
        false => (left, lower),
    };
    let zeros = left.leading_zeros().min(31);
    let digits = left << zeros | lower >> (32 - zeros);
    // Times pi/2, of which these are the digits.
    let angle = (high(digits, 0xc90f_daa2) >> 1) as f32 * f32::from_bits((99 - zeros) << 23);
    (turns, if is_below { -angle } else { angle })
}

/// The sine of this many quarter turns and an angle of at most an eighth of a turn.
fn wave(turns: u32, x: f32) -> f32 {
    let z = x * x;
    let sine = x + x * z * (-0.166_666_55 + z * (0.008_332_178 + z * -0.000_195_172_98));
    let more = 0.041_666_646 + z * (-0.001_388_736_8 + z * 2.443_845_2e-5);
    let cosine = 1.0 - 0.5 * z + z * z * more;
    let size = if turns & 1 == 0 { sine } else { cosine };
    if turns & 2 == 0 { size } else { -size }
}

fn sine(x: f32) -> f32 {
    if !x.is_finite() {
        return f32::NAN;
    }
    let (turns, left) = quarters(x.abs());
    turned(wave(turns, left), x)
}

fn cosine(x: f32) -> f32 {
    if !x.is_finite() {
        return f32::NAN;
    }
    let (turns, left) = quarters(x.abs());
    wave(turns + 1, left)
}

fn tangent(x: f32) -> f32 {
    if !x.is_finite() {
        return f32::NAN;
    }
    let (turns, left) = quarters(x.abs());
    turned(wave(turns, left) / wave(turns + 1, left), x)
}

/// A number whose sign the sign of another one turns.
fn turned(x: f32, by: f32) -> f32 {
    f32::from_bits(x.to_bits() ^ by.to_bits() & 0x8000_0000)
}

const CIRCLE: &str = "
struct Quarters { turns: u32, left: f32 }
fn high(a: u32, b: u32) -> u32 {
  let one = (a >> 16u) * (b & 0xffffu) + (((a & 0xffffu) * (b & 0xffffu)) >> 16u);
  let two = (a & 0xffffu) * (b >> 16u) + (one & 0xffffu);
  return (a >> 16u) * (b >> 16u) + (one >> 16u) + (two >> 16u);
}
fn quarters(x: f32) -> Quarters {
  if x < 0.785 { return Quarters(0u, x); }
  var two_over_pi = array<u32, 8>(
    0u, 0xa2f9836eu, 0x4e441529u, 0xfc2757d1u, 0xf534ddc0u, 0xdb629599u, 0x3c439041u, 0xfe5163abu
  );
  let bits = bitcast<u32>(x);
  let size = (bits & 0x7fffffu) | 0x800000u;
  let first = (bits >> 23u) - 120u;
  let at = first >> 5u;
  let by = first & 31u;
  let here = vec3u(two_over_pi[at], two_over_pi[at + 1u], two_over_pi[at + 2u]);
  let after = vec3u(here.yz, two_over_pi[at + 3u]);
  let factor = (here << vec3u(by)) | ((after >> vec3u(1u)) >> vec3u(31u - by));
  let more = high(size, factor.z);
  var lower = size * factor.y + more;
  let upper = size * factor.x + high(size, factor.y) + u32(lower < more);
  let turns = (upper + 0x20000000u) >> 30u;
  var left = upper - (turns << 30u);
  let is_below = (left >> 31u) == 1u;
  if is_below {
    left = ~left + u32(lower == 0u);
    lower = ~lower + 1u;
  }
  let zeros = min(countLeadingZeros(left), 31u);
  let digits = (left << zeros) | (lower >> (32u - zeros));
  let whole = f32(i32(high(digits, 0xc90fdaa2u) >> 1u));
  let angle = rounded(whole * bitcast<f32>((99u - zeros) << 23u));
  return Quarters(turns & 3u, select(angle, negative(angle), is_below));
}
fn wave(turns: u32, x: f32) -> f32 {
  let z = rounded(x * x);
  let in_sine = along(-0.16666655, z, along(0.008332178, z, -0.00019517298));
  let sine = along(x, rounded(x * z), in_sine);
  let in_cosine = along(0.041666646, z, along(-0.0013887368, z, 2.4438452e-5));
  let cosine = along(rounded(1.0 - 0.5 * z), rounded(z * z), in_cosine);
  let size = select(cosine, sine, (turns & 1u) == 0u);
  return select(negative(size), size, (turns & 2u) == 0u);
}
fn sine(x: f32) -> f32 {
  if beyond(x) { return none(); }
  let angle = quarters(without_sign(x));
  return turned(wave(angle.turns, angle.left), x);
}
fn cosine(x: f32) -> f32 {
  if beyond(x) { return none(); }
  let angle = quarters(without_sign(x));
  return wave(angle.turns + 1u, angle.left);
}
fn tangent(x: f32) -> f32 {
  if beyond(x) { return none(); }
  let angle = quarters(without_sign(x));
  return turned(rounded(wave(angle.turns, angle.left) / other(wave(angle.turns + 1u, angle.left))), x);
}
";

/// pi/2 as a `Float`, and by how much that is too large.
const HALF_PI: f32 = FRAC_PI_2;
const TOO_LARGE: f32 = 4.371_139e-8;

/// An eighth of a turn, so short that three times it is exact, and what is missing to it.
const EIGHTH: f32 = f32::from_bits(0x3f49_0fd8);
const MISSING: f32 = 1.569_582_4e-7;

/// How much more than a sine of at most a half its angle is, over the sine, from the square of that.
fn in_arcsine(z: f32) -> f32 {
    let more = 0.045_477_1 + z * (0.024_147_585 + z * 0.042_218_614);
    z * (0.166_667_54 + z * (0.074_952_416 + z * more))
}

/// Of a number up to a half by its polynomial, of a larger one by the half angle.
fn arcsine(x: f32) -> f32 {
    let size = x.abs();
    let angle = match size {
        ..=0.5 => size + size * in_arcsine(size * size),
        ..=1.0 => HALF_PI - (twice_half_angle(size) + TOO_LARGE),
        _ => f32::NAN,
    };
    turned(angle, x)
}

fn arccosine(x: f32) -> f32 {
    match x.abs() {
        ..=0.5 => HALF_PI - (x + (x * in_arcsine(x * x) + TOO_LARGE)),
        size @ ..=1.0 if x > 0.0 => twice_half_angle(size),
        size @ ..=1.0 => 2.0 * HALF_PI - (twice_half_angle(size) + 2.0 * TOO_LARGE),
        _ => f32::NAN,
    }
}

/// The angle whose cosine is a number from a half to 1.
fn twice_half_angle(cosine: f32) -> f32 {
    let z = 0.5 * (1.0 - cosine);
    let sine = z.sqrt();
    2.0 * (sine + sine * in_arcsine(z))
}

/// The angle of the point (x, y): that to the nearest of eight rays, and from there by a polynomial.
///
/// On the negative x axis it is `pi` for either zero (MATH-16), and 0.0 at the origin (MATH-22). Beside infinity a finite
/// number counts as zero, and two infinities are as far away as each other.
fn arctangent(y: f32, x: f32) -> f32 {
    if x.is_nan() || y.is_nan() {
        return f32::NAN;
    }
    let (mut a, mut b) = (x.abs(), y.abs());
    if x.is_infinite() || y.is_infinite() {
        let one = |is_infinite| if is_infinite { 1.0 } else { 0.0 };
        (a, b) = (one(x.is_infinite()), one(y.is_infinite()));
    }
    // So that neither their sum nor what one over the other gives leaves the numbers that a card divides well, and
    // that their difference is not so small that a card takes it for 0.0.
    let by = match a.max(b) {
        most if most < two_to(-64) => two_to(64),
        most if most < two_to(64) => 1.0,
        _ => two_to(-64),
    };
    let (far, near) = (a.max(b) * by, a.min(b) * by);
    if far == 0.0 {
        return 0.0;
    }
    let is_steep = near > 0.414_213_57 * far;
    let slope = match is_steep {
        true => (near - far) / (near + far),
        false => near / far,
    };
    let z = slope * slope;
    let more = 0.199_984_9 + z * (-0.142_438_49 + z * (0.105_959_98 + z * -0.060_834_438));
    let mut left = slope + slope * z * (-0.333_333_16 + z * more);
    let mut eighths = if is_steep { 1.0 } else { 0.0 };
    if b > a {
        (eighths, left) = (2.0 - eighths, -left);
    }
    if x < 0.0 {
        (eighths, left) = (4.0 - eighths, -left);
    }
    let angle = eighths * EIGHTH + (left + eighths * MISSING);
    if y == 0.0 && x < 0.0 {
        return angle;
    }
    turned(angle, y)
}

const ANGLES: &str = "
fn in_arcsine(z: f32) -> f32 {
  let more = along(0.0454771, z, along(0.024147585, z, 0.042218614));
  return rounded(z * along(0.16666754, z, along(0.074952416, z, more)));
}
fn twice_half_angle(cosine: f32) -> f32 {
  let z = rounded(0.5 * rounded(1.0 - cosine));
  let sine = rounded(sqrt(z));
  return rounded(2.0 * along(sine, sine, in_arcsine(z)));
}
fn arcsine(x: f32) -> f32 {
  let size = without_sign(x);
  if bitcast<u32>(size) > 0x3f800000u { return none(); }
  if size > 0.5 {
    return turned(rounded(1.5707964 - rounded(twice_half_angle(size) + 4.371139e-8)), x);
  }
  return turned(along(size, size, in_arcsine(rounded(size * size))), x);
}
fn arccosine(x: f32) -> f32 {
  let size = without_sign(x);
  if bitcast<u32>(size) > 0x3f800000u { return none(); }
  if size > 0.5 {
    let angle = twice_half_angle(size);
    if x > 0.0 { return angle; }
    return rounded(3.1415927 - rounded(angle + 8.742278e-8));
  }
  let less = rounded(rounded(x * in_arcsine(rounded(x * x))) + 4.371139e-8);
  return rounded(1.5707964 - rounded(x + less));
}
fn arctangent(y: f32, x: f32) -> f32 {
  if is_none(x) || is_none(y) { return none(); }
  var a = without_sign(x);
  var b = without_sign(y);
  if beyond(x) || beyond(y) {
    a = select(0.0, 1.0, beyond(x));
    b = select(0.0, 1.0, beyond(y));
  }
  let most = max(a, b);
  let by = select(select(5.421011e-20, 1.0, most < 1.8446744e19), 1.8446744e19, most < 5.421011e-20);
  let far = rounded(most * by);
  let near = rounded(min(a, b) * by);
  if far == 0.0 { return bitcast<f32>(nothing); }
  let is_steep = near > rounded(0.41421357 * far);
  let up = select(near, rounded(near - far), is_steep);
  let along_it = select(far, rounded(near + far), is_steep);
  let slope = rounded(up / other(along_it));
  let z = rounded(slope * slope);
  let more = along(0.1999849, z, along(-0.14243849, z, along(0.10595998, z, -0.060834438)));
  var left = along(slope, rounded(slope * z), along(-0.33333316, z, more));
  var eighths = select(0.0, 1.0, is_steep);
  if b > a {
    eighths = 2.0 - eighths;
    left = negative(left);
  }
  if x < 0.0 {
    eighths = 4.0 - eighths;
    left = negative(left);
  }
  let angle = rounded(eighths * 0.785398 + along(left, eighths, 1.5695824e-7));
  if y == 0.0 && x < 0.0 { return angle; }
  return turned(angle, y);
}
";

const fn two_to(exponent: i32) -> f32 {
    f32::from_bits(((127 + exponent) as u32) << 23)
}

/// A number from a half to 2 times 2^twos.
fn scaled(x: f32, twos: i32) -> f32 {
    let bits = x.to_bits().cast_signed();
    let times = |twos: i32| f32::from_bits((bits + (twos << 23)).cast_unsigned());
    match (bits >> 23) + twos {
        255.. => f32::INFINITY,
        1.. => times(twos),
        // Rounded once, to a subnormal number.
        _ => times(twos + 64) * two_to(-64),
    }
}

/// e^(x + less) * 2^twos, `x` not further than half of ln 2 from 0, and `less` what its digits do not say.
fn e_to(x: f32, less: f32, twos: f32) -> f32 {
    let more = 0.041_666_206 + x * (0.008_368_9 + x * 0.001_395_052_3);
    let more = 0.5 + x * (0.166_665_18 + x * more);
    scaled(1.0 + (x + (x * x * more + less)), twos as i32)
}

fn exponential(x: f32) -> f32 {
    if x.is_nan() {
        return f32::NAN;
    }
    // Further out it is far beyond the largest `Float` or far below the smallest.
    let x = x.clamp(-120.0, 120.0);
    let twos = (x * LOG2_E).round_ties_even();
    // ln 2 in two parts, the first so short that the product is exact.
    e_to(x - twos * 0.693_145_75 - twos * 1.428_606_8e-6, 0.0, twos)
}

/// A number above 0 as 2^twos * size, with a size from the root of a half to that of 2.
fn split(x: f32) -> (f32, f32) {
    let bits = x.to_bits();
    // A subnormal number is a whole number of parts of 2^-149.
    let (bits, less) = match bits < 1 << 23 {
        true => ((bits as f32).to_bits(), 149),
        false => (bits, 0),
    };
    let above = bits + (1.0f32.to_bits() - 0x3f35_04f3);
    let twos = (above >> 23).cast_signed() - 127 - less;
    (
        twos as f32,
        f32::from_bits((above & 0x7f_ffff) + 0x3f35_04f3),
    )
}

/// ln((1 + s) / (1 - s)) is 2 s + s times this, with the square of `s`.
fn in_logarithm(z: f32) -> f32 {
    z * (0.666_667_76 + z * (0.399_775_42 + z * 0.298_717_35))
}

/// -oo at 0 (MATH-19), NaN below (MATH-15) and oo at oo (MATH-52).
fn logarithm(x: f32) -> f32 {
    if x == 0.0 {
        return f32::NEG_INFINITY;
    }
    if x < 0.0 || !x.is_finite() {
        return if x == f32::INFINITY { x } else { f32::NAN };
    }
    let (twos, size) = split(x);
    let more = size - 1.0;
    let half = 0.5 * more * more;
    let s = more / (2.0 + more);
    let less = s * (half + in_logarithm(s * s)) + twos * 1.428_606_8e-6;
    twos * 0.693_145_75 - (half - less - more)
}

/// The first 12 digits: a product of two such numbers is exact.
fn short(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0xffff_f000)
}

/// 1.0 with the exponent 0 (MATH-17), oo for 0 with one below (MATH-18), and NaN for a negative number with one that
/// is not whole (MATH-15). For what is not finite it is what MATH-52 names: 1.0 has only one power, also with NaN, and
/// with an infinite exponent neither -1.0 has another.
fn power(x: f32, y: f32) -> f32 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if x.is_nan() || y.is_nan() {
        return f32::NAN;
    }
    if x == 0.0 && y < 0.0 {
        return f32::INFINITY;
    }
    let is_whole = y == y.floor();
    let is_odd = is_whole && y != 2.0 * (0.5 * y).floor();
    let sign = if is_odd { x } else { 1.0 };
    if x == 0.0 {
        return turned(0.0, sign);
    }
    if x < 0.0 && !is_whole {
        return f32::NAN;
    }
    if x.is_infinite() || y.is_infinite() {
        return match (x.abs() > 1.0) == (y > 0.0) {
            _ if x == -1.0 => 1.0,
            true => turned(f32::INFINITY, sign),
            false => turned(0.0, sign),
        };
    }
    turned(size_of_power(x.abs(), y), sign)
}

/// x^y for x above 0, as 2^(y * log2 x). The logarithm is a sum of two numbers here, a short one and what is
/// missing to it, and so is its product with y.
fn size_of_power(x: f32, y: f32) -> f32 {
    let (twos, size) = split(x);
    // The logarithm is 2 (s + in_logarithm(s^2) s / 2), with s = more / sum.
    let (more, sum) = (size - 1.0, size + 1.0);
    let one_over = 1.0 / sum;
    let s = more * one_over;
    let (short_s, short_sum) = (short(s), short(sum));
    let rest_of_sum = size - (short_sum - 1.0);
    let rest_of_s = one_over * (more - short_s * short_sum - short_s * rest_of_sum);
    let rest = 2.0 * rest_of_s + s * in_logarithm(s * s);
    let natural = short(2.0 * short_s + rest);
    let rest = rest - (natural - 2.0 * short_s);
    // Over ln 2: 1 / ln 2 in two parts.
    let main = natural * 1.442_382_8;
    let rest = rest * LOG2_E + natural * 0.000_312_228_4;
    let logarithm = short(twos + (main + rest));
    let rest = rest - (logarithm - twos - main);
    // With a larger exponent it is 1, 0 or beyond the largest `Float` just the same.
    let y = y.clamp(-two_to(40), two_to(40));
    let short_y = short(y);
    let main = short_y * logarithm;
    let rest = (y - short_y) * logarithm + y * rest;
    let twos = (main + rest).clamp(-160.0, 160.0).round_ties_even();
    if twos.abs() == 160.0 {
        return if twos > 0.0 { f32::INFINITY } else { 0.0 };
    }
    // What is left, times ln 2 in two parts.
    let main = main - twos;
    let left = short(main + rest);
    let rest = rest - (left - main);
    let main = left * 0.693_115_23;
    let rest = rest * LN_2 + left * 3.194_618_3e-5;
    let x = main + rest;
    e_to(x, rest - (x - main), twos)
}

const POWERS: &str = "
fn scaled(x: f32, twos: i32) -> f32 {
  let bits = bitcast<i32>(x);
  let exponent = (bits >> 23u) + twos;
  if exponent >= 255 { return bitcast<f32>(0x7f800000u ^ nothing); }
  if exponent > 0 { return bitcast<f32>(bits + (twos << 23u)); }
  return rounded(bitcast<f32>(bits + ((twos + 64) << 23u)) * 5.421011e-20);
}
fn e_to(x: f32, less: f32, twos: f32) -> f32 {
  let more = along(0.041666206, x, along(0.0083689, x, 0.0013950523));
  let square = rounded(rounded(x * x) * along(0.5, x, along(0.16666518, x, more)));
  return scaled(rounded(1.0 + rounded(x + rounded(square + less))), i32(twos));
}
fn exponential(x: f32) -> f32 {
  if is_none(x) { return none(); }
  let near = clamp(x, -120.0, 120.0);
  let twos = round(rounded(near * 1.442695));
  let left = rounded(near - rounded(twos * 0.69314575));
  return e_to(rounded(left - rounded(twos * 1.4286068e-6)), bitcast<f32>(nothing), twos);
}
struct Split { twos: f32, size: f32 }
fn split(x: f32) -> Split {
  let bits = bitcast<u32>(x);
  let is_small = bits < 0x800000u;
  let normal = select(bits, bitcast<u32>(f32(i32(bits & 0x7fffffu))), is_small);
  let above = normal + (0x3f800000u - 0x3f3504f3u);
  let twos = i32(above >> 23u) - select(127, 276, is_small);
  return Split(f32(twos), bitcast<f32>((above & 0x7fffffu) + 0x3f3504f3u));
}
fn in_logarithm(z: f32) -> f32 {
  return rounded(z * along(0.66666776, z, along(0.39977542, z, 0.29871735)));
}
fn logarithm(x: f32) -> f32 {
  if x == 0.0 { return bitcast<f32>(0xff800000u ^ nothing); }
  // Below 0, NaN or infinity.
  if bitcast<u32>(x) >= 0x7f800000u { return select(none(), x, bitcast<u32>(x) == 0x7f800000u); }
  let parts = split(x);
  let more = rounded(parts.size - 1.0);
  let half = rounded(rounded(0.5 * more) * more);
  let s = rounded(more / other(rounded(2.0 + more)));
  let left = rounded(s * rounded(half + in_logarithm(rounded(s * s))));
  let less = along(left, parts.twos, 1.4286068e-6);
  return rounded(rounded(parts.twos * 0.69314575) - rounded(rounded(half - less) - more));
}
fn short(x: f32) -> f32 { return bitcast<f32>(bitcast<u32>(x) & 0xfffff000u); }
fn size_of_power(x: f32, exponent: f32) -> f32 {
  let parts = split(x);
  let more = rounded(parts.size - 1.0);
  let sum = rounded(parts.size + 1.0);
  let one_over = rounded(1.0 / other(sum));
  let s = rounded(more * one_over);
  let rest_of_sum = rounded(parts.size - rounded(short(sum) - 1.0));
  let missing = rounded(more - rounded(short(s) * short(sum)));
  let rest_of_s = rounded(one_over * rounded(missing - rounded(short(s) * rest_of_sum)));
  let twice = 2.0 * short(s);
  let rest_1 = along(rounded(2.0 * rest_of_s), s, in_logarithm(rounded(s * s)));
  let natural = short(rounded(twice + rest_1));
  let rest_2 = rounded(rest_1 - rounded(natural - twice));
  let main_1 = rounded(natural * 1.4423828);
  let rest_3 = rounded(rounded(rest_2 * 1.442695) + rounded(natural * 0.0003122284));
  let binary = short(rounded(parts.twos + rounded(main_1 + rest_3)));
  let rest_4 = rounded(rest_3 - rounded(rounded(binary - parts.twos) - main_1));
  let y = clamp(exponent, -1.0995116e12, 1.0995116e12);
  let main_2 = rounded(short(y) * binary);
  let rest_5 = rounded(rounded(rounded(y - short(y)) * binary) + rounded(y * rest_4));
  let twos = round(clamp(rounded(main_2 + rest_5), -160.0, 160.0));
  if twos == 160.0 { return bitcast<f32>(0x7f800000u ^ nothing); }
  if twos == -160.0 { return bitcast<f32>(nothing); }
  let main_3 = rounded(main_2 - twos);
  let left = short(rounded(main_3 + rest_5));
  let rest_6 = rounded(rest_5 - rounded(left - main_3));
  let main_4 = rounded(left * 0.69311523);
  let rest_7 = rounded(rounded(rest_6 * 0.6931472) + rounded(left * 3.1946183e-5));
  let last = rounded(main_4 + rest_7);
  return e_to(last, rounded(rest_7 - rounded(last - main_4)), twos);
}
fn power(x: f32, y: f32) -> f32 {
  if y == 0.0 || x == 1.0 { return bitcast<f32>(0x3f800000u ^ nothing); }
  if is_none(x) || is_none(y) { return none(); }
  if x == 0.0 && y < 0.0 { return bitcast<f32>(0x7f800000u ^ nothing); }
  let is_whole = beyond(y) || y == floor(y);
  let is_odd = !beyond(y) && is_whole && y != 2.0 * floor(0.5 * y);
  let sign = select(0u, bitcast<u32>(x) & 0x80000000u, is_odd);
  if x == 0.0 { return bitcast<f32>(sign ^ nothing); }
  if x < 0.0 && !is_whole { return none(); }
  if beyond(x) || beyond(y) {
    let far = select(0u, 0x7f800000u, (without_sign(x) > 1.0) == (y > 0.0));
    return bitcast<f32>(select(far | sign, 0x3f800000u, x == -1.0) ^ nothing);
  }
  return bitcast<f32>(bitcast<u32>(size_of_power(without_sign(x), y)) ^ sign);
}
";

/// The noise of `noise.rs` of the engine, whose comments hold here too (MATH-30 to MATH-37); no step of it
/// needs to be near. At a place that is not finite it is the lower bound, as there. Four corners are computed side by side, in the order (low, low), (high, low), (low, high),
/// (high, high) of `x` and `y`.
const NOISE: &str = "
struct Ends { low: f32, high: f32, from_low: f32, from_high: f32, weight: f32 }
fn ends(x: f32) -> Ends {
  let low = with_sign(floor(x), x);
  let high = rounded(low + 1.0);
  let t = rounded(x - low);
  let cube = rounded(rounded(t * t) * t);
  let weight = rounded(cube * along(10.0, t, along(-15.0, t, 6.0)));
  return Ends(low, high, t, rounded(t - rounded(high - low)), weight);
}
fn words(before: vec4u, end: vec4f) -> vec4u {
  let word = (before ^ select(bitcast<vec4u>(end), vec4u(0u), end == vec4f(0.0)));
  let s = word * 747796405u + 2891336453u;
  let t = ((s >> ((s >> vec4u(28u)) + 4u)) ^ s) * 277803737u;
  return (t >> vec4u(22u)) ^ t;
}
fn four(x: vec4f) -> vec4f { return bitcast<vec4f>(bitcast<vec4u>(x) ^ vec4u(nothing)); }
fn share(hashes: vec4u, axis: u32, away: vec4f) -> vec4f {
  return bitcast<vec4f>(bitcast<vec4u>(away) ^ ((hashes << vec4u(axis)) & vec4u(0x80000000u)));
}
fn hashes_of(x: Ends, y: Ends, seed: i32) -> vec4u {
  let start = vec4u(pcg(bitcast<u32>(seed)));
  let first = words(start, vec4f(x.low, x.high, x.low, x.high));
  return words(first, vec4f(y.low, y.low, y.high, y.high));
}
fn flat_sum(hashes: vec4u, x: Ends, y: Ends) -> vec4f {
  let along_x = share(hashes, 0u, vec4f(x.from_low, x.from_high, x.from_low, x.from_high));
  let along_y = share(hashes, 1u, vec4f(y.from_low, y.from_low, y.from_high, y.from_high));
  return four(along_x + along_y);
}
fn between(weight: f32, a: f32, b: f32) -> f32 {
  return rounded(rounded(rounded(1.0 - weight) * a) + rounded(weight * b));
}
fn across(x: Ends, y: Ends, values: vec4f) -> f32 {
  let low = between(x.weight, values.x, values.y);
  let high = between(x.weight, values.z, values.w);
  return between(y.weight, low, high);
}
fn at_no_place() -> f32 { return bitcast<f32>(0xbf800000u ^ nothing); }
fn noise2(x: f32, y: f32, seed: i32) -> f32 {
  if beyond(x) || beyond(y) { return at_no_place(); }
  let in_x = ends(x);
  let in_y = ends(y);
  return clamp(across(in_x, in_y, flat_sum(hashes_of(in_x, in_y, seed), in_x, in_y)), -1.0, 1.0);
}
fn noise3(x: f32, y: f32, z: f32, seed: i32) -> f32 {
  if beyond(x) || beyond(y) || beyond(z) { return at_no_place(); }
  let in_x = ends(x);
  let in_y = ends(y);
  let in_z = ends(z);
  let hashes = hashes_of(in_x, in_y, seed);
  let low = words(hashes, vec4f(in_z.low));
  let high = words(hashes, vec4f(in_z.high));
  let at_low = four(flat_sum(low, in_x, in_y) + share(low, 2u, vec4f(in_z.from_low)));
  let at_high = four(flat_sum(high, in_x, in_y) + share(high, 2u, vec4f(in_z.from_high)));
  let value = between(in_z.weight, across(in_x, in_y, at_low), across(in_x, in_y, at_high));
  return clamp(rounded(value / other(1.5)), -1.0, 1.0);
}
";
