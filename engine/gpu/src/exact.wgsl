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

const SIGN = 0x80000000u;
const DIGITS = 0x7fffffu;
const FIRST_DIGIT = 0x800000u;

// Whether a quotient may be off by some last digits now, and whether one was so near a bound that these count.
var<private> is_quick: bool;
var<private> is_doubtful: bool;

fn is_at(x: f32, bound: f32) -> bool { return abs(x - bound) <= abs(x) * 9.5367431640625e-7; }

// Whether a step here needs a number that is none, or one that binary32 does not hold: then the CPU draws.
var<private> is_lost: bool;

// The quotient that is nearest to a / b, both 0 or as large as a number with all its digits. WGSL lets a division be off by a few last digits, so the digits are looked at as
// whole numbers: how much is left of the first one tells how many digits are missing.
fn ratio(a: f32, b: f32) -> f32 {
  if is_quick { return rounded(a / b); }
  let bits = vec2u(bitcast<u32>(a), bitcast<u32>(b));
  let sign = (bits.x ^ bits.y) & SIGN;
  let powers = vec2i((bits >> vec2u(23u)) & vec2u(255u));
  is_lost |= powers.y == 0 || max(powers.x, powers.y) == 255;
  if powers.x == 0 { return bitcast<f32>(sign ^ nothing); }
  let digits = (bits & vec2u(DIGITS)) | vec2u(FIRST_DIGIT);
  let more = select(24u, 23u, digits.x >= digits.y);
  let first = u32(f32(digits.x) / f32(digits.y) * f32(1u << more));
  // The numbers wrap around, but what is left is small.
  let left = bitcast<i32>((digits.x << more) - first * digits.y);
  let by = i32(digits.y);
  let missing = left / by - select(0, 1, left % by < 0);
  let rest = left - missing * by;
  let found = bitcast<u32>(bitcast<i32>(first) + missing) + select(0u, 1u, 2 * rest > by);
  let power = powers.x - powers.y + 150 - i32(more);
  is_lost |= power > 254;
  // What is too small for all its digits counts as 0.
  if power < 1 || is_lost { return bitcast<f32>(sign ^ nothing); }
  return bitcast<f32>((sign | ((u32(power) << 23u) + (found - FIRST_DIGIT))) ^ nothing);
}

// The root that is nearest to that of a number from 0 on, found in the same way.
fn square_root(x: f32) -> f32 {
  let bits = bitcast<u32>(x);
  let power = i32(bits >> 23u) - 150;
  if power == -150 { return bitcast<f32>(nothing); }
  let more = select(23u, 24u, (power & 1) == 0);
  let digits = (bits & DIGITS) | FIRST_DIGIT;
  var found = bitcast<i32>(u32(sqrt(f32(digits) * f32(1u << more))));
  var left = bitcast<i32>((digits << more) - bitcast<u32>(found) * bitcast<u32>(found));
  for (var n = 0; n < 16 && left < 0; n++) {
    found -= 1;
    left += 2 * found + 1;
  }
  for (var n = 0; n < 16 && left > 2 * found; n++) {
    left -= 2 * found + 1;
    found += 1;
  }
  if left > found { found += 1; }
  let half = u32((power - i32(more)) / 2 + 150) << 23u;
  return bitcast<f32>((half + (bitcast<u32>(found) - FIRST_DIGIT)) ^ nothing);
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

fn exactly_at(piece: Piece, ray: vec3f, s: f32, t: f32) -> Least {
  let from_eye = stays(on_the_way(piece.a, piece.b, s) - three(6u));
  let apart = stays(from_eye - stays(ray * t));
  let half = rounded(piece.wide_a + times(rounded(piece.wide_b - piece.wide_a), s)) * 0.5;
  return Least(rounded(product(apart, apart) - times(half, half)), s, t);
}

// Where on the line of the piece the gap is the least for this t.
fn on_the_line(gap: Gap, t: f32) -> f32 { return ratio(-rounded(times(gap.st, t) + gap.s), gap.ss); }

fn least_of(piece: Piece, gap: Gap, ray: vec3f) -> Least {
  let near = number(9u);
  let far = number(10u);
  if gap.ss > 0.0 {
    let whole = apart_of(gap.ss, gap.tt, gap.st, gap.st);
    if whole > 0.0 {
      let s = ratio(apart_of(gap.st, gap.t, gap.tt, gap.s), whole);
      let t = ratio(apart_of(gap.st, gap.s, gap.ss, gap.t), whole);
      is_doubtful |= is_quick && (is_at(s, 1.0) || is_at(t, near) || is_at(t, far));
      if s >= 0.0 && s <= 1.0 && t >= near && t <= far { return exactly_at(piece, ray, s, t); }
    }
  }
  var least = exactly_at(piece, ray, at_the_begin(), clamp(ratio(-gap.t, gap.tt), near, far));
  let other = ratio(-rounded(gap.st + gap.t), gap.tt);
  let there = exactly_at(piece, ray, at_the_end(), clamp(other, near, far));
  if there.gap < least.gap { least = there; }
  if gap.ss > 0.0 {
    for (var n = 0u; n < 2u; n++) {
      let t = select(near, far, n == 1u);
      let there = exactly_at(piece, ray, clamp(on_the_line(gap, t), 0.0, 1.0), t);
      if there.gap < least.gap { least = there; }
    }
  }
  return least;
}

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
  // Sixteen times half their last digit.
  let off = size * 9.5367431640625e-7;
  if !is_doubtful && abs(least) > off * (4.0 * apart + off) { return least <= 0.0; }
  return least_of(piece, gap, ray).gap <= 0.0;
}

// This t, if the ray has it and it is less than the depth so far.
fn nearer_of(depth: f32, t: f32) -> f32 {
  return select(depth, t, t >= number(9u) && t <= number(10u) && t < depth);
}

// Deeper than anything: there is no such place.
const NOWHERE = 3.0e38;

// The t with p·t² + 2q·t + r = 0 (ADR-0094 P22 no. 6).
fn roots(p: f32, q: f32, r: f32) -> vec2f {
  if p == 0.0 {
    if q == 0.0 { return vec2f(NOWHERE); }
    return vec2f(ratio(-r, 2.0 * q), NOWHERE);
  }
  let under = apart_of(q, q, p, r);
  if under < 0.0 { return vec2f(NOWHERE); }
  let root = square_root(under);
  return vec2f(ratio(rounded(-q - root), p), ratio(rounded(-q + root), p));
}

// The least depth of a point of the tube on a ray (DRAW-72, ADR-0094 P21).
fn depth_of(piece: Piece, ray: vec3f) -> f32 {
  let near = number(9u);
  let gap = gap_of(piece, ray);
  let least = least_of(piece, gap, ray);
  if !(least.gap <= 0.0) { return NOWHERE; }
  var begins: bool;
  if gap.ss > 0.0 {
    begins = exactly_at(piece, ray, clamp(on_the_line(gap, near), 0.0, 1.0), near).gap <= 0.0;
  } else {
    let ends = vec2f(at_the_begin(), at_the_end());
    begins = exactly_at(piece, ray, ends.x, near).gap <= 0.0 || exactly_at(piece, ray, ends.y, near).gap <= 0.0;
  }
  if begins { return near; }
  var depth = least.t;
  for (var n = 0u; n < 2u; n++) {
    let to = stays(select(piece.a, piece.b, n == 1u) - three(6u));
    let half = select(piece.wide_a, piece.wide_b, n == 1u) * 0.5;
    let one = rounded(product(to, to) - times(half, half));
    let found = roots(gap.tt, -product(to, ray), one);
    depth = nearer_of(nearer_of(depth, found.x), found.y);
  }
  if gap.ss > 0.0 {
    let p = apart_of(gap.ss, gap.tt, gap.st, gap.st);
    let q = apart_of(gap.ss, gap.t, gap.st, gap.s);
    let r = apart_of(gap.ss, gap.one, gap.s, gap.s);
    let found = roots(p, q, r);
    for (var n = 0u; n < 2u; n++) {
      if found[n] >= NOWHERE { continue; }
      let s = on_the_line(gap, found[n]);
      if s >= 0.0 && s <= 1.0 { depth = nearer_of(depth, found[n]); }
    }
  }
  return depth;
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
fn between(shares: vec3f, a: vec4f, b: vec4f, c: vec4f) -> vec4f {
  return all_stay(all_stay(all_stay(shares.x * a) + all_stay(shares.y * b)) + all_stay(shares.z * c));
}
