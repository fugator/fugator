// Which probes of a texel the shapes of a drawing cover (DRAW-40, DRAW-41, DRAW-53), and how their colours mix there
// (DRAW-42, DRAW-43). `fugator::kernel::Sheet` says how the numbers lie that this reads. A workgroup computes a tile.

const ALL = 0xffffu;
const BEGINS = 0x80000000u;
const WHOLE = 0x40000000u;
const PLACE = 0x3fffffffu;
// How many places a texel has to each side, with its middle, and how many words each takes.
const PLACES = 5u;
const RAYS = 16u;

fn number(at: u32) -> f32 { return bitcast<f32>(given[at]); }
fn three(at: u32) -> vec3f { return vec3f(number(at), number(at + 1u), number(at + 2u)); }
fn four(at: u32) -> vec4f { return vec4f(three(at), number(at + 3u)); }

// The place of a column or a row of probes: of a texel its first four, then its middle.
fn across(texel: vec2u, n: u32) -> u32 { return RAYS + 4u * (PLACES * texel.x + n); }
fn down(texel: vec2u, n: u32) -> u32 { return RAYS + 4u * (PLACES * (given[2] + texel.y) + n); }
fn ray(texel: vec2u, probe: vec2u) -> vec3f {
  return three(across(texel, probe.x) + 1u) + three(down(texel, probe.y) + 1u);
}
fn in_texel(n: u32) -> vec2u { return vec2u(n % 4u, n / 4u); }

// How far a place lies on one side of an edge or on the other. Two triangles at one edge compute the same number, as they take the
// same steps with the same numbers (GPU-93). At an end of the edge it is 0: a compiler that draws the products together
// with the sum would round one of them and not the other, and that keeps `rounded` from it.
fn height_over(edge: u32, at: vec2f) -> f32 {
  let normal = vec2f(number(edge), number(edge + 1u));
  let a = at - vec2f(number(edge + 2u), number(edge + 3u));
  let b = at - vec2f(number(edge + 4u), number(edge + 5u));
  let way = select(a, b, abs(b.x) + abs(b.y) < abs(a.x) + abs(a.y));
  return rounded(normal.x * way.x) + rounded(normal.y * way.y);
}

// The probes that a triangle covers.
fn by_a_triangle(part: u32, texel: vec2u) -> u32 {
  var xs: vec4f;
  var ys: vec4f;
  for (var n = 0u; n < 4u; n++) {
    xs[n] = number(across(texel, n));
    ys[n] = number(down(texel, n));
  }
  let middle = vec2f(number(across(texel, 4u)), number(down(texel, 4u)));
  // Half a texel.
  let room = (vec2f(xs[3], ys[3]) - vec2f(xs[0], ys[0])) * (2.0 / 3.0);
  var probes = ALL;
  let edges = given[part + 1u];
  for (var k = 0u; k < edges && probes != 0u; k++) {
    let edge = part + 30u + 7u * k;
    let is_turned = (given[edge + 6u] & 1u) != 0u;
    let holds = (given[edge + 6u] & 2u) != 0u;
    // The probes lie within 3/8 of a texel from its middle, so they lie on one side with it where it is farther away.
    let height = height_over(edge, middle);
    if abs(height) > abs(number(edge)) * room.x + abs(number(edge + 1u)) * room.y {
      if (height > 0.0) == is_turned { return 0u; }
      continue;
    }
    var here = 0u;
    for (var n = 0u; n < 16u; n++) {
      let at = in_texel(n);
      let height = height_over(edge, vec2f(xs[at.x], ys[at.y]));
      if select((height > 0.0) != is_turned, holds, height == 0.0) { here |= 1u << n; }
    }
    probes &= here;
  }
  return probes;
}

// The colour of a triangle where the ray through the middle of a texel meets its plane (DRAW-35).
fn of_a_triangle(part: u32, texel: vec2u) -> vec4f {
  let middle = ray(texel, vec2u(4u, 4u));
  let normal = three(part + 5u);
  let eye = three(6u);
  let depth = dot(normal, three(part + 2u) - eye) / dot(normal, middle);
  let at = eye + middle * depth;
  let whole = number(part + 8u);
  let a = three(part + 9u) - at;
  let b = three(part + 12u) - at;
  let c = three(part + 15u) - at;
  let shares = vec3f(dot(normal, cross(b, c)), dot(normal, cross(c, a)), dot(normal, cross(a, b))) / whole;
  return four(part + 18u) * shares.x + four(part + 22u) * shares.y + four(part + 26u) * shares.z;
}

// A straight piece of a stroke: its ends as seen from the eye, and its widths there.
struct Piece {
  a: vec3f,
  b: vec3f,
  wide_a: f32,
  wide_b: f32,
}

// The gap between the piece and the ray at these places on them (DRAW-52).
fn gap_at(piece: Piece, ray: vec3f, s: f32, t: f32) -> f32 {
  let from_eye = piece.a + (piece.b - piece.a) * s - three(6u);
  let apart = from_eye - ray * t;
  let half = (piece.wide_a + (piece.wide_b - piece.wide_a) * s) * 0.5;
  return dot(apart, apart) - half * half;
}

// Whether the least gap is at most 0 (DRAW-53, ADR-0094 P22 no. 5).
fn meets(piece: Piece, ray: vec3f) -> bool {
  let near = number(9u);
  let far = number(10u);
  let to = piece.a - three(6u);
  let along = piece.b - piece.a;
  let half = piece.wide_a * 0.5;
  let grows = (piece.wide_b - piece.wide_a) * 0.5;
  let ss = dot(along, along) - grows * grows;
  let gs = dot(to, along) - half * grows;
  let st = -dot(along, ray);
  let tt = dot(ray, ray);
  let gt = -dot(to, ray);
  if ss > 0.0 {
    let whole = ss * tt - st * st;
    if whole > 0.0 {
      let s = (st * gt - tt * gs) / whole;
      let t = (st * gs - ss * gt) / whole;
      if s >= 0.0 && s <= 1.0 && t >= near && t <= far { return gap_at(piece, ray, s, t) <= 0.0; }
    }
  }
  if gap_at(piece, ray, 0.0, clamp(-gt / tt, near, far)) <= 0.0 { return true; }
  if gap_at(piece, ray, 1.0, clamp(-(st + gt) / tt, near, far)) <= 0.0 { return true; }
  if ss > 0.0 {
    if gap_at(piece, ray, clamp(-(st * near + gs) / ss, 0.0, 1.0), near) <= 0.0 { return true; }
    if gap_at(piece, ray, clamp(-(st * far + gs) / ss, 0.0, 1.0), far) <= 0.0 { return true; }
  }
  return false;
}

// Those of these probes that a piece covers. What the ray through the middle says of all of them, `bound.rs` says why.
fn by_a_piece(at: u32, texel: vec2u, middle: vec3f, open: u32) -> u32 {
  let piece = Piece(three(at), three(at + 4u), number(at + 3u), number(at + 7u));
  let to = piece.a - three(6u);
  let along = piece.b - piece.a;
  let square = dot(middle, middle);
  let start = cross(to, middle);
  let way = cross(along, middle);
  let ways = dot(way, way);
  let s = select(0.0, clamp(-dot(start, way) / ways, 0.0, 1.0), ways > 0.0);
  let nearest = start + s * way;
  let distance = dot(nearest, nearest) / square;
  if distance > number(at + 8u) { return 0u; }
  let half = (piece.wide_a + (piece.wide_b - piece.wide_a) * s) * 0.5;
  let room = half * half - number(at + 10u);
  let deep = dot(along, middle);
  if room > 0.0 && 8.001 * deep * deep <= dot(along, along) * square {
    let within = sqrt(room) - number(at + 9u);
    if within > 0.0 && distance < within * within { return open; }
  }
  var probes = 0u;
  for (var n = 0u; n < 16u; n++) {
    if (open & (1u << n)) != 0u && meets(piece, ray(texel, in_texel(n))) { probes |= 1u << n; }
  }
  return probes;
}

// How a colour mixes into what a probe holds (DRAW-43).
fn mixed(onto: vec4f, value: vec4f) -> vec4f {
  switch given[5] {
    case 0u: { return value + onto * (1.0 - value.a); }
    case 1u: { return onto + value; }
    case 2u: { return select(value, onto, value < onto); }
    default: { return value; }
  }
}

@compute @workgroup_size(TILE, TILE)
fn compute(
  @builtin(local_invocation_id) here: vec3u,
  @builtin(workgroup_id) group: vec3u,
  @builtin(num_workgroups) groups: vec3u,
) {
  nothing = given[0];
  let sides = vec2u(given[2], given[3]);
  let tile = group.x + group.y * groups.x;
  let texel = vec2u(tile % given[4], tile / given[4]) * TILE + here.xy;
  if texel.x >= sides.x || texel.y >= sides.y { return; }
  let lanes = sides.x * sides.y;
  let lane = texel.y * sides.x + texel.x;
  let middle = ray(texel, vec2u(4u, 4u));
  let before = given[12];
  // What all probes hold, until a shape covers only some of them.
  var all: vec4f;
  for (var n = 0u; n < 4u; n++) { all[n] = number(before + select(n * lanes + lane, n, given[13] != 0u)); }
  var each: array<vec4f, 16>;
  var is_one = true;
  // The probes that no part of this shape covers yet: the last one of its parts counts (DRAW-58).
  var open = 0u;
  var next = given[given[11] + tile];
  let end = given[given[11] + tile + 1u];
  while next < end {
    let head = given[next];
    let pieces = next + 2u;
    next = pieces + given[next + 1u];
    if (head & BEGINS) != 0u { open = ALL; }
    if open == 0u { continue; }
    let part = head & PLACE;
    let is_a_triangle = given[part] != 0u;
    var probes = 0u;
    if (head & WHOLE) != 0u {
      probes = open;
    } else if is_a_triangle {
      probes = by_a_triangle(part, texel);
    } else {
      for (var piece = pieces; piece < next && probes != open; piece++) {
        probes |= by_a_piece(given[piece], texel, middle, open & ~probes);
      }
    }
    if probes == 0u { continue; }
    open &= ~probes;
    var color: vec4f;
    if is_a_triangle { color = of_a_triangle(part, texel); } else { color = four(part + 1u); }
    if probes == ALL && is_one {
      all = mixed(all, color);
      continue;
    }
    if is_one {
      is_one = false;
      for (var n = 0u; n < 16u; n++) { each[n] = all; }
    }
    for (var n = 0u; n < 16u; n++) {
      if (probes & (1u << n)) != 0u { each[n] = mixed(each[n], color); }
    }
  }
  if !is_one {
    all = each[0];
    for (var n = 1u; n < 16u; n++) { all += each[n]; }
    all *= 0.0625;
  }
  for (var n = 0u; n < 4u; n++) {
    let held = half(rounded(all[n]));
    if beyond(held) { atomicStore(&said[0], 1u); }
    result[n * lanes + lane] = bitcast<u32>(held);
  }
}
