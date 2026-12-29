// The steps that say whether a piece of a stroke covers a probe and how deep, to which place on a centre line a texel
// belongs, and what a triangle gives in a texel, each rounded as the CPU rounds it (ADR-0094): so they come out as there.
// `fugator` says them in `draw/tube.rs`, `draw/stroke.rs` and `draw/triangle.rs`, step by step.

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

// What of the gap between a piece and a ray is the same everywhere: `Gap` in `draw/tube.rs`.
struct Gap {
  ss: f32,
  st: f32,
  tt: f32,
  s: f32,
  t: f32,
  one: f32,
}

fn gap_of(piece: Piece, ray: vec3f) -> Gap {
  let to = stays(piece.a - three(6u));
  let along = stays(piece.b - piece.a);
  let half = piece.wide_a * 0.5;
  let grows = rounded(piece.wide_b - piece.wide_a) * 0.5;
  return Gap(
    rounded(product(along, along) - times(grows, grows)),
    -product(along, ray),
    product(ray, ray),
    rounded(product(to, along) - times(half, grows)),
    -product(to, ray),
    rounded(product(to, to) - times(half, half)),
  );
}

// The gap at a place on the piece and one on the ray, and these.
struct Least {
  gap: f32,
  s: f32,
  t: f32,
}

fn gap_at(piece: Piece, ray: vec3f, s: f32, t: f32) -> f32 {
  let from_eye = stays(on_the_way(piece.a, piece.b, s) - three(6u));
  let apart = stays(from_eye - stays(ray * t));
  let half = rounded(piece.wide_a + times(rounded(piece.wide_b - piece.wide_a), s)) * 0.5;
  return rounded(product(apart, apart) - times(half, half));
}

// What the place on the line of the piece where the gap is the least for this t has over `ss`.
fn on_the_line(gap: Gap, t: f32) -> f32 { return -rounded(times(gap.st, t) + gap.s); }

fn least_of(piece: Piece, gap: Gap, ray: vec3f) -> Least {
  let near = number(9u);
  let far = number(10u);
  let is_long = gap.ss > 0.0;
  let whole = apart_of(gap.ss, gap.tt, gap.st, gap.st);
  if is_long && whole > 0.0 {
    let s = apart_of(gap.st, gap.t, gap.tt, gap.s);
    let t = apart_of(gap.st, gap.s, gap.ss, gap.t);
    let at = ratios(vec4f(s, t, 0.0, 0.0), vec4f(whole, whole, 1.0, 1.0));
    is_doubtful |= is_quick && (is_at(at.x, 1.0) || is_at(at.y, near) || is_at(at.y, far));
    if at.x >= 0.0 && at.x <= 1.0 && at.y >= near && at.y <= far {
      return Least(gap_at(piece, ray, at.x, at.y), at.x, at.y);
    }
  }
  // At both ends of the piece, and as near and as far as the ray goes.
  var over = vec4f(-gap.t, -rounded(gap.st + gap.t), 0.0, 0.0);
  var under = vec4f(gap.tt, gap.tt, 1.0, 1.0);
  if is_long {
    over = vec4f(over.xy, on_the_line(gap, near), on_the_line(gap, far));
    under = vec4f(under.xy, gap.ss, gap.ss);
  }
  let at = ratios(over, under);
  let s = vec4f(at_the_begin(), at_the_end(), clamp(at.zw, vec2f(0.0), vec2f(1.0)));
  let t = vec4f(clamp(at.xy, vec2f(near), vec2f(far)), near, far);
  var least = Least(gap_at(piece, ray, s.x, t.x), s.x, t.x);
  for (var n = 1u; n < select(2u, 4u, is_long); n++) {
    let there = Least(gap_at(piece, ray, s[n], t[n]), s[n], t[n]);
    if there.gap < least.gap { least = there; }
  }
  return least;
}

// So large, 2⁻⁴⁰, must be the numbers that say where a piece and the eye are for the squares of their last digits to count.
const LEAST_SIZE = 9.094947017729282e-13;

// Whether a ray meets the piece (DRAW-53). Few rays pass so near its edge that the last digits of a quotient can turn the
// answer, and only for these every digit is looked for, which takes far longer.
fn is_met(piece: Piece, ray: vec3f) -> bool {
  let gap = gap_of(piece, ray);
  is_quick = true;
  is_doubtful = false;
  let least = least_of(piece, gap, ray).gap;
  is_quick = false;
  // No farther than this lies the piece from the ray, and no larger are the numbers that say where both are.
  let apart = sqrt(max(least, 0.0)) + max(abs(piece.wide_a), abs(piece.wide_b)) * 0.5;
  let size = dot(abs(piece.a) + abs(piece.b) + abs(three(6u)), vec3f(1.0)) + apart;
  is_lost |= size < LEAST_SIZE;
  // Sixteen times half their last digit.
  let off = size * 9.5367431640625e-7;
  if !is_doubtful && abs(least) > off * (4.0 * apart + off) { return least <= 0.0; }
  return least_of(piece, gap, ray).gap <= 0.0;
}

// Deeper than anything: there is no such place.
const NOWHERE = 3.0e38;

// The least of these t that a ray has, from those that are there. One beyond the end of the ray counts for nobody: before that
// lies the place where the gap is the least.
fn first_of(t: vec4f, is_there: vec4<bool>) -> f32 {
  let has = is_there & (t >= vec4f(number(9u)));
  let those = select(vec4f(NOWHERE), t, has);
  return min(min(those.x, those.y), min(those.z, those.w));
}

// The least depth of a point of the tube on a ray, if the gap is nowhere less than this (DRAW-72, ADR-0094 P21).
fn depth_of(piece: Piece, gap: Gap, least: Least, ray: vec3f) -> f32 {
  if !(least.gap <= 0.0) { return NOWHERE; }
  let near = number(9u);
  let is_long = gap.ss > 0.0;
  // p·t² + 2q·t + r = 0 (ADR-0094 P22 no. 6) for the balls at both ends, and for what lies between them.
  let to_b = stays(piece.b - three(6u));
  let half = piece.wide_b * 0.5;
  let between = apart_of(gap.ss, gap.tt, gap.st, gap.st);
  let p = vec3f(gap.tt, gap.tt, between);
  let q = vec3f(gap.t, -product(to_b, ray), apart_of(gap.ss, gap.t, gap.st, gap.s));
  let r = vec3f(
    gap.one,
    rounded(product(to_b, to_b) - times(half, half)),
    apart_of(gap.ss, gap.one, gap.s, gap.s),
  );
  // Where a digit gets lost already in q or r, it lies far behind those that count here.
  is_lost |= has_lost(vec4f(q, gap.ss), vec4f(q, gap.tt), vec4f(p, gap.st), vec4f(r, gap.st));
  let under = stays(stays(q * q) - stays(p * r));
  var is_there = under >= vec3f(0.0);
  let root = square_roots(vec4f(max(under, vec3f(0.0)), 0.0));
  let low = select(vec3f(0.0), stays(-q - root.xyz), is_there);
  let high = select(vec3f(0.0), stays(-q + root.xyz), is_there);
  let balls = ratios(vec4f(low.xy, high.xy), vec4f(gap.tt));
  // Where the ray begins, and the two roots of what lies between.
  var over = vec4f(0.0);
  var by = vec4f(1.0);
  var has = vec2<bool>(false, false);
  if is_long {
    if between != 0.0 {
      over = vec4f(on_the_line(gap, near), low.z, high.z, 0.0);
      by = vec4f(gap.ss, between, between, 1.0);
      has = is_there.zz;
    } else {
      over = vec4f(on_the_line(gap, near), select(0.0, -r.z, q.z != 0.0), 0.0, 0.0);
      by = vec4f(gap.ss, select(1.0, 2.0 * q.z, q.z != 0.0), 1.0, 1.0);
      has = vec2<bool>(q.z != 0.0, false);
    }
  }
  let sides = ratios(over, by);
  let begin = select(at_the_begin(), clamp(sides.x, 0.0, 1.0), is_long);
  if gap_at(piece, ray, begin, near) <= 0.0 { return near; }
  if !is_long && gap_at(piece, ray, at_the_end(), near) <= 0.0 { return near; }
  var depth = min(least.t, first_of(balls, is_there.xyxy));
  // Of the two others only what lies beside the piece, not beyond its ends.
  has &= (sides.yz >= vec2f(near)) & (sides.yz < vec2f(depth));
  let lines = vec2f(on_the_line(gap, sides.y), on_the_line(gap, sides.z));
  let at = ratios(
    vec4f(select(vec2f(0.0), lines, has), 0.0, 0.0),
    vec4f(select(vec2f(1.0), vec2f(gap.ss), has), 1.0, 1.0),
  );
  has &= (at.xy >= vec2f(0.0)) & (at.xy <= vec2f(1.0));
  return min(depth, first_of(vec4f(sides.yz, 0.0, 0.0), vec4<bool>(has, false, false)));
}

// The place that a ray sees so deep.
fn seen_at(ray: vec3f, depth: f32) -> vec3f { return stays(three(6u) + stays(ray * depth)); }

// Where on the piece its centre line comes nearest to a point, and the squared distance (DRAW-66, ADR-0094 P22 no. 10).
fn nearest_to(piece: Piece, point: vec3f) -> vec2f {
  let along = stays(piece.b - piece.a);
  let square = product(along, along);
  var s = 0.0;
  if square != 0.0 {
    s = clamp(ratio(product(stays(point - piece.a), along), square), 0.0, 1.0);
  }
  let apart = stays(on_the_way(piece.a, piece.b, s) - point);
  return vec2f(product(apart, apart), s);
}

// What lies between the corners of a triangle, whose shares these are.
fn from_corners(shares: vec3f, a: vec4f, b: vec4f, c: vec4f) -> vec4f {
  return all_stay(all_stay(all_stay(shares.x * a) + all_stay(shares.y * b)) + all_stay(shares.z * c));
}
