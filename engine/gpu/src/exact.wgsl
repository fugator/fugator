// The steps that say whether a piece of a stroke covers a probe, and what a triangle gives in a texel, each rounded as the
// CPU rounds it (ADR-0094): so they come out as there. `fugator` says them in `draw/tube.rs` and `draw/triangle.rs`.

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

// What of the gap between a piece and a ray is the same everywhere: `Gap` in `draw/tube.rs`.
struct Gap {
  ss: f32,
  st: f32,
  tt: f32,
  s: f32,
  t: f32,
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
  // A compiler that saw these numbers would leave out the product with them, and then `a + (b - a)` is b.
  let begins = rounded(0.0);
  let ends = rounded(1.0);
  var least = exactly_at(piece, ray, begins, clamp(ratio(-gap.t, gap.tt), near, far));
  let other = ratio(-rounded(gap.st + gap.t), gap.tt);
  let at_the_end = exactly_at(piece, ray, ends, clamp(other, near, far));
  if at_the_end.gap < least.gap { least = at_the_end; }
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

// What lies between the corners of a triangle, whose shares these are.
fn between(shares: vec3f, a: vec4f, b: vec4f, c: vec4f) -> vec4f {
  return all_stay(all_stay(all_stay(shares.x * a) + all_stay(shares.y * b)) + all_stay(shares.z * c));
}
