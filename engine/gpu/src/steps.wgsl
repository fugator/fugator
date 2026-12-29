// The steps of the drawing over places and directions, each rounded as the CPU rounds it (ADR-0094): so they come out as there.
// `fugator` says them in `draw/vector.rs`.

fn stays(x: vec3f) -> vec3f { return bitcast<vec3f>(bitcast<vec3u>(x) ^ vec3u(nothing)); }
// Products and sums round to the nearest number on their own; `rounded` keeps them apart.
fn times(a: f32, b: f32) -> f32 { return rounded(a * b); }
fn product(a: vec3f, b: vec3f) -> f32 {
  let parts = stays(a * b);
  return rounded(rounded(parts.x + parts.y) + parts.z);
}
fn all_stay(x: vec4f) -> vec4f { return bitcast<vec4f>(bitcast<vec4u>(x) ^ vec4u(nothing)); }
fn crossed(a: vec3f, b: vec3f) -> vec3f { return stays(stays(a.yzx * b.zxy) - stays(a.zxy * b.yzx)); }
fn on_the_way(a: vec3f, b: vec3f, s: f32) -> vec3f { return stays(a + stays(stays(b - a) * s)); }
// a·b − c·d.
fn apart_of(a: f32, b: f32, c: f32, d: f32) -> f32 { return rounded(times(a, b) - times(c, d)); }
// A compiler that saw these numbers would leave out the product with them, and then `a + (b - a)` is b.
fn at_the_begin() -> f32 { return rounded(0.0); }
fn at_the_end() -> f32 { return rounded(1.0); }

// Whether a·b − c·d has not the digits that the CPU finds: for a number that is too small to have all its digits, below 2⁻¹²⁶, a
// GPU may take 0. That counts where such a number is one of the products, beside which the other one is not large, or their
// difference. So it goes in a scene whose sides are some 10⁻⁶ long.
const TOO_SMALL = 2.350988701644575e-38;
const LARGE = 7.888609052210118e-31;

fn has_lost(a: vec4f, b: vec4f, c: vec4f, d: vec4f) -> bool {
  let none = vec4f(0.0);
  let one = all_stay(a * b);
  let other = all_stay(c * d);
  let is_lost = (abs(one) < vec4f(TOO_SMALL)) & (a != none) & (b != none);
  let is_other_lost = (abs(other) < vec4f(TOO_SMALL)) & (c != none) & (d != none);
  let count = max(abs(one), abs(other)) < vec4f(LARGE);
  let is_near = (one != other) & (abs(one - other) < vec4f(TOO_SMALL));
  return any(((is_lost | is_other_lost) & count) | is_near);
}

const SIGN = 0x80000000u;
const DIGITS = 0x7fffffu;
const FIRST_DIGIT = 0x800000u;

// Whether a quotient may be off by some last digits now, and whether one was so near a bound that these count.
var<private> is_quick: bool;
var<private> is_doubtful: bool;

fn is_at(x: f32, bound: f32) -> bool { return abs(x - bound) <= abs(x) * 9.5367431640625e-7; }

// Whether a step here needs a number that is none, or one that binary32 does not hold: then the CPU draws.
var<private> is_lost: bool;

// The quotients that are nearest to a / b, each number 0 or as large as one with all its digits. WGSL lets a division be off by
// a few last digits, so the digits are looked at as whole numbers: how much is left of the first one tells how many digits are
// missing. Four at once, as a compiler writes this out wherever it is called.
fn ratios(a: vec4f, b: vec4f) -> vec4f {
  if is_quick { return all_stay(a / b); }
  let over = bitcast<vec4u>(a);
  let under = bitcast<vec4u>(b);
  let sign = (over ^ under) & vec4u(SIGN);
  let power_over = vec4i((over >> vec4u(23u)) & vec4u(255u));
  let power_under = vec4i((under >> vec4u(23u)) & vec4u(255u));
  is_lost |= any(power_under == vec4i(0)) || any(max(power_over, power_under) == vec4i(255));
  let above = (over & vec4u(DIGITS)) | vec4u(FIRST_DIGIT);
  let below = (under & vec4u(DIGITS)) | vec4u(FIRST_DIGIT);
  let more = select(vec4u(24u), vec4u(23u), above >= below);
  let first = vec4u(vec4f(above) / vec4f(below) * vec4f(vec4u(1u) << more));
  // The numbers wrap around, but what is left is small.
  let left = bitcast<vec4i>((above << more) - first * below);
  let by = vec4i(below);
  var missing = vec4i(floor(vec4f(left) / vec4f(below)));
  let still = left - missing * by;
  missing += select(vec4i(0), vec4i(1), still >= by) - select(vec4i(0), vec4i(1), still < vec4i(0));
  let is_more = 2 * (left - missing * by) > by;
  let found = bitcast<vec4u>(bitcast<vec4i>(first) + missing) + select(vec4u(0u), vec4u(1u), is_more);
  let power = power_over - power_under + 150 - vec4i(more);
  is_lost |= any(power > vec4i(254));
  let whole = (bitcast<vec4u>(power) << vec4u(23u)) + (found - FIRST_DIGIT);
  // What is too small for all its digits counts as 0.
  let is_none = (power_over == vec4i(0)) | (power < vec4i(1));
  return all_stay(bitcast<vec4f>(sign | select(whole, vec4u(0u), is_none)));
}
fn ratio(a: f32, b: f32) -> f32 { return ratios(vec4f(a, 0.0, 0.0, 0.0), vec4f(b, 1.0, 1.0, 1.0)).x; }

// The roots that are nearest to those of numbers from 0 on, found in the same way.
fn square_roots(x: vec4f) -> vec4f {
  let bits = bitcast<vec4u>(x);
  let power = vec4i(bits >> vec4u(23u)) - 150;
  is_lost |= any(power >= vec4i(105));
  let more = select(vec4u(23u), vec4u(24u), (power & vec4i(1)) == vec4i(0));
  let digits = (bits & vec4u(DIGITS)) | vec4u(FIRST_DIGIT);
  let first = vec4i(sqrt(vec4f(digits) * vec4f(vec4u(1u) << more)));
  let square = bitcast<vec4u>(first) * bitcast<vec4u>(first);
  var left = bitcast<vec4i>((digits << more) - square);
  let missing = vec4i(floor(vec4f(left) / vec4f(2 * first)));
  var found = first + missing;
  left -= missing * (2 * first + missing);
  let is_over = left < vec4i(0);
  found -= select(vec4i(0), vec4i(1), is_over);
  left += select(vec4i(0), 2 * found + 1, is_over);
  let is_under = left > 2 * found;
  left -= select(vec4i(0), 2 * found + 1, is_under);
  found += select(vec4i(0), vec4i(1), is_under);
  found += select(vec4i(0), vec4i(1), left > found);
  let half = vec4u((power - vec4i(more)) / 2 + 150) << vec4u(23u);
  let root = half + (bitcast<vec4u>(found) - FIRST_DIGIT);
  return all_stay(bitcast<vec4f>(select(root, vec4u(0u), power == vec4i(-150))));
}
