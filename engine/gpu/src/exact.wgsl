// The steps to a depth and to a place on a centre line, each rounded as the CPU rounds it (ADR-0094 P21, P22). Which of
// two shapes is nearer, and to which piece of a stroke a texel belongs, comes out as it does there. `fugator` says it in
// `draw/tube.rs` and `draw/triangle.rs`, step by step.

fn stays(x: vec3f) -> vec3f { return bitcast<vec3f>(bitcast<vec3u>(x) ^ vec3u(nothing)); }
// Products and sums round to the nearest number on their own; `rounded` keeps them apart.
fn times(a: f32, b: f32) -> f32 { return rounded(a * b); }
fn product(a: vec3f, b: vec3f) -> f32 {
  let parts = stays(a * b);
  return rounded(rounded(parts.x + parts.y) + parts.z);
}
fn on_the_way(a: vec3f, b: vec3f, s: f32) -> vec3f { return stays(a + stays(stays(b - a) * s)); }
// a·b − c·d.
fn apart_of(a: f32, b: f32, c: f32, d: f32) -> f32 { return rounded(times(a, b) - times(c, d)); }

const SIGN = 0x80000000u;
const DIGITS = 0x7fffffu;
const FIRST_DIGIT = 0x800000u;

// The quotient that is nearest to a / b. WGSL lets a division be off by a few last digits, so the digits are looked at as
// whole numbers: how much is left of the first one tells how many digits are missing.
fn ratio(a: f32, b: f32) -> f32 {
  let bits = vec2u(bitcast<u32>(a), bitcast<u32>(b));
  let sign = (bits.x ^ bits.y) & SIGN;
  let powers = vec2i((bits >> vec2u(23u)) & vec2u(255u));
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
  // What is too small for its digits counts as 0, what is too large as the largest number.
  if power < 1 { return bitcast<f32>(sign ^ nothing); }
  if power > 253 || powers.y == 0 { return bitcast<f32>((sign | 0x7f7fffffu) ^ nothing); }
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
      if s >= 0.0 && s <= 1.0 && t >= near && t <= far { return exactly_at(piece, ray, s, t); }
    }
  }
  var least = exactly_at(piece, ray, 0.0, clamp(ratio(-gap.t, gap.tt), near, far));
  let other = ratio(-rounded(gap.st + gap.t), gap.tt);
  let at_the_end = exactly_at(piece, ray, 1.0, clamp(other, near, far));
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
    begins = exactly_at(piece, ray, 0.0, near).gap <= 0.0 || exactly_at(piece, ray, 1.0, near).gap <= 0.0;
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
