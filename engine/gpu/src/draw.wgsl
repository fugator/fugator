// Which probes of a texel the shapes of a drawing cover (DRAW-40, DRAW-41, DRAW-53), and how their values mix there
// (DRAW-42 to DRAW-44). `fugator::drawing::Sheet` says how the numbers lie that this reads. A workgroup computes a tile.
//
// Only whole vectors are written, no component that is a number the shader computes: the compiler of Windows then writes out
// each loop around it round by round, and gives up at the lists.

// The probes that mix, and the middle of the texel, which is one more where a field of the target asks for it.
const SIXTEEN = 0xffffu;
const IN_THE_MIDDLE = 0x10000u;
const BEGINS = 0x80000000u;
const WHOLE = 0x40000000u;
const PLACE = 0x3fffffffu;
const STAYS = 0x80000000u;
// How many places a texel has to each side, with its middle, and how many words each takes.
const PLACES = 5u;
const RAYS = 15u;
const OF_A_PIECE = 11u;

fn number(at: u32) -> f32 { return bitcast<f32>(given[at]); }
fn three(at: u32) -> vec3f { return vec3f(number(at), number(at + 1u), number(at + 2u)); }
fn color_at(at: u32) -> vec4f { return vec4f(three(at), number(at + 3u)); }

// The place of a column or a row of probes: of a texel its first four, then its middle.
fn column_at(texel: vec2u, n: u32) -> u32 { return RAYS + 4u * (PLACES * texel.x + n); }
fn row_at(texel: vec2u, n: u32) -> u32 { return RAYS + 4u * (PLACES * (given[2] + texel.y) + n); }
fn ray(texel: vec2u, probe: vec2u) -> vec3f {
  return stays(three(column_at(texel, probe.x) + 1u) + three(row_at(texel, probe.y) + 1u));
}
fn place(texel: vec2u, probe: vec2u) -> vec2f {
  return vec2f(number(column_at(texel, probe.x)), number(row_at(texel, probe.y)));
}
fn in_texel(n: u32) -> vec2u { return select(vec2u(n % 4u, n / 4u), vec2u(4u, 4u), n == 16u); }

// How far a place lies on one side of an edge or on the other. Two triangles at one edge compute the same number, as they take the
// same steps with the same numbers (GPU-94). At an end of the edge it is 0: a compiler that draws the products together
// with the sum would round one of them and not the other, and that keeps `rounded` from it.
fn height_over(edge: u32, at: vec2f) -> f32 {
  let normal = vec2f(number(edge), number(edge + 1u));
  // The ways from two places at the edge, each with what lies between that place and the edge.
  let a = vec3f(at - vec2f(number(edge + 2u), number(edge + 3u)), number(edge + 4u));
  let b = vec3f(at - vec2f(number(edge + 5u), number(edge + 6u)), number(edge + 7u));
  let way = select(a, b, abs(b.x) + abs(b.y) < abs(a.x) + abs(a.y));
  return rounded(rounded(normal.x * way.x) + rounded(normal.y * way.y)) + way.z;
}

// The probes that a triangle covers.
fn by_a_triangle(part: u32, texel: vec2u) -> u32 {
  let middle = place(texel, vec2u(4u));
  // Half a texel.
  let room = (place(texel, vec2u(3u)) - place(texel, vec2u(0u))) * (2.0 / 3.0);
  var probes = ALL;
  let edges = given[part + 1u];
  for (var k = 0u; k < edges && probes != 0u; k++) {
    let edge = part + 28u + 9u * k;
    let is_turned = (given[edge + 8u] & 1u) != 0u;
    let holds = (given[edge + 8u] & 2u) != 0u;
    // The probes lie within 3/8 of a texel from its middle, so they lie on one side with it where it is farther away.
    let height = height_over(edge, middle);
    if abs(height) > abs(number(edge)) * room.x + abs(number(edge + 1u)) * room.y {
      if (height > 0.0) == is_turned { return 0u; }
      continue;
    }
    var here = 0u;
    for (var n = 0u; n < PROBES; n++) {
      let height = height_over(edge, place(texel, in_texel(n)));
      if select((height > 0.0) != is_turned, holds, height == 0.0) { here |= 1u << n; }
    }
    probes &= here;
  }
  return probes;
}

// What the list of a tile says of a part: where its pieces are named, up to where, and where it lies itself.
struct Entry {
  pieces: u32,
  end: u32,
  part: u32,
}

fn entry_at(at: u32) -> Entry {
  return Entry(at + 2u, at + 2u + given[at + 1u], given[at] & PLACE);
}

// The probes that a triangle or a text covers, of which the list has this word. What a text covers in a tile the CPU says.
fn by_a_plane(word: u32, entry: Entry, texel: vec2u) -> u32 {
  if (word & WHOLE) != 0u { return ALL; }
  if OF_TEXTS { return given[given[entry.pieces] + TILE * (texel.y % TILE) + texel.x % TILE]; }
  return by_a_triangle(entry.part, texel);
}

// With a normal as short as this, of a triangle with sides of some 10⁻⁷, products get lost that count for its colour and its
// depth.
const LEAST_SQUARE = 8.0779357e-28;

// How deep a ray meets the plane of a triangle or a text (DRAW-47).
fn depth_in(part: u32, ray: vec3f) -> f32 {
  is_lost |= number(part + 6u) < LEAST_SQUARE;
  return ratio(number(part + 2u), product(three(part + 3u), ray));
}

// The shares of the corners of a triangle where the ray through the middle of a texel meets its plane (DRAW-35).
fn shares_of(part: u32, texel: vec2u) -> vec3f {
  let middle = ray(texel, vec2u(4u, 4u));
  let normal = three(part + 3u);
  let at = seen_at(middle, depth_in(part, middle));
  let whole = number(part + 6u);
  let a = stays(three(part + 7u) - at);
  let b = stays(three(part + 10u) - at);
  let c = stays(three(part + 13u) - at);
  let parts = vec3f(
    product(normal, crossed(b, c)),
    product(normal, crossed(c, a)),
    product(normal, crossed(a, b)),
  );
  return ratios(vec4f(parts, 0.0), vec4f(vec3f(whole), 1.0)).xyz;
}

// A straight piece of a stroke: its ends as seen from the eye, and its widths there.
struct Piece {
  a: vec3f,
  b: vec3f,
  wide_a: f32,
  wide_b: f32,
}

fn piece_at(at: u32) -> Piece { return Piece(three(at), three(at + 4u), number(at + 3u), number(at + 7u)); }

// How a piece lies to the ray through the middle of a texel: where on it that comes nearest, and the square of how near.
fn passes(piece: Piece, middle: vec3f) -> vec2f {
  let start = cross(piece.a - three(6u), middle);
  let way = cross(piece.b - piece.a, middle);
  let ways = dot(way, way);
  let s = select(0.0, clamp(-dot(start, way) / ways, 0.0, 1.0), ways > 0.0);
  let nearest = start + s * way;
  return vec2f(s, dot(nearest, nearest) / dot(middle, middle));
}

// Those of these probes that a piece covers. What the ray through the middle says of all of them, `bound.rs` says why.
fn by_a_piece(at: u32, texel: vec2u, middle: vec3f, open: u32) -> u32 {
  let piece = piece_at(at);
  let there = passes(piece, middle);
  let distance = there.y;
  if distance > number(at + 8u) { return 0u; }
  let half = (piece.wide_a + (piece.wide_b - piece.wide_a) * there.x) * 0.5;
  let room = half * half - number(at + 10u);
  let along = piece.b - piece.a;
  let deep = dot(along, middle);
  if room > 0.0 && 8.001 * deep * deep <= dot(along, along) * dot(middle, middle) {
    let within = sqrt(room) - number(at + 9u);
    if within > 0.0 && distance < within * within { return open; }
  }
  var probes = 0u;
  for (var n = 0u; n < PROBES; n++) {
    if (open & (1u << n)) == 0u { continue; }
    if is_met(piece, ray(texel, in_texel(n))) { probes |= 1u << n; }
  }
  return probes;
}

// The point of a stroke (DRAW-65).
struct Point {
  color: vec4f,
  share: f32,
  normal: vec3f,
}

// The point to which a texel belongs, on the centre line of a stroke whose value is not the same everywhere: the nearest
// one to where the ray through the middle meets the stroke, and else to that ray (DRAW-66 to DRAW-68).
fn point_of(entry: Entry, middle: vec3f) -> Point {
  let count = entry.end - entry.pieces;
  var depth = NOWHERE;
  var is_met = false;
  var nearest = entry.pieces;
  var least = vec2f(0.0);
  // Each piece as wide as it is, and once more as its line where the ray meets none.
  for (var n = 0u; n < 2u * count; n++) {
    let is_line = n >= count;
    if is_line && is_met { break; }
    let at = entry.pieces + select(n, n - count, is_line);
    var piece = piece_at(given[at]);
    if is_line {
      piece.wide_a = 0.0;
      piece.wide_b = 0.0;
    } else if passes(piece, middle).y > number(given[at] + 8u) {
      continue;
    }
    let gap = gap_of(piece, middle);
    let there = least_of(piece, gap, middle);
    if is_line {
      if n == count || there.gap < least.x {
        nearest = at;
        least = vec2f(there.gap, there.s);
        depth = there.t;
      }
    } else {
      depth = min(depth, depth_of(piece, gap, there, middle));
      is_met = depth < NOWHERE;
    }
  }
  let place = seen_at(middle, depth);
  for (var at = entry.pieces; at < entry.end && is_met; at++) {
    let there = nearest_to(piece_at(given[at]), place);
    if at == entry.pieces || there.x < least.x {
      nearest = at;
      least = there;
    }
  }
  let piece = piece_at(given[nearest]);
  let s = least.y;
  let away = stays(place - on_the_way(piece.a, piece.b, s));
  let square = product(away, away);
  let is_too_small = (away != vec3f(0.0)) & (stays(away * away) < vec3f(TOO_SMALL));
  is_lost |= square < LARGE && any(is_too_small);
  let far = square_roots(vec4f(square, 0.0, 0.0, 0.0)).x;
  let at = entry.part + 4u + 5u * ((given[nearest] - given[entry.part + 1u]) / OF_A_PIECE);
  let way = rounded(number(at + 4u) + times(rounded(number(at + 9u) - number(at + 4u)), s));
  let whole = number(entry.part + 3u);
  let has = vec4<bool>(vec3<bool>(far != 0.0), whole != 0.0);
  // The normal, and the share of the way.
  let parts = ratios(
    select(vec4f(0.0), vec4f(away, way), has),
    select(vec4f(1.0), vec4f(vec3f(far), whole), has),
  );
  let color = all_stay(color_at(at) + all_stay(all_stay(color_at(at + 5u) - color_at(at)) * s));
  return Point(color, parts.w, parts.xyz);
}

fn any_point_of(entry: Entry, middle: vec3f) -> Point {
  if NEEDS_PLACES && given[entry.part] == 2u { return point_of(entry, middle); }
  var point: Point;
  point.color = color_at(entry.part + select(1u, 7u, OF_TEXTS));
  return point;
}

// The number of the instance of a triangle, or of the element of a stroke.
fn element_of(part: u32) -> u32 {
  switch given[part] {
    case 0u: { return given[part + 5u]; }
    case 1u: { return given[part + 17u]; }
    default: { return given[part + 2u]; }
  }
}

// The value of a shape in the texel: its colours, then its other numbers, and the bits of what does not mix.
var<private> value: array<vec4f, SOME_NUMBERS>;
var<private> last_value: array<vec4u, SOME_LASTS>;

// What the probes of the texel hold: all of them the same, until a shape covers only some of them; and what its middle holds.
var<private> all: array<vec4f, SOME_NUMBERS>;
var<private> each: array<array<vec4f, 16>, SOME_NUMBERS>;
var<private> is_one: bool;
var<private> last: array<vec4u, SOME_LASTS>;

// How the value of this field mixes into what a probe holds (DRAW-43).
fn mixed(field: u32, onto: vec4f) -> vec4f {
  let mixes = value[field];
  switch given[5] {
    case 0u: {
      return select(mixes, all_stay(mixes + all_stay(onto * rounded(1.0 - mixes.a))), field < COLORS);
    }
    case 1u: { return all_stay(onto + mixes); }
    case 2u: { return select(mixes, onto, mixes < onto); }
    default: { return mixes; }
  }
}

// Mixes the value into these probes.
fn mix_into(probes: u32) {
  if (probes & IN_THE_MIDDLE) != 0u { last = last_value; }
  if (probes & SIXTEEN) == SIXTEEN && is_one {
    for (var field = 0u; field < NUMBERS; field++) { all[field] = mixed(field, all[field]); }
    return;
  }
  for (var field = 0u; field < NUMBERS; field++) {
    for (var n = 0u; n < 16u; n++) {
      if is_one { each[field][n] = all[field]; }
      if (probes & (1u << n)) != 0u { each[field][n] = mixed(field, each[field][n]); }
    }
  }
  is_one = false;
}

// The mean of the probes of the texel (DRAW-42).
fn mean(field: u32) -> vec4f {
  // The sum of sixteen times the same number can lack some last digits, but in binary16 its mean is always that number (asked
  // for each). Of a number that stays in binary32 the digits count.
  if is_one && field < COLORS { return all[field]; }
  var sum = select(each[field][0], all[field], is_one);
  for (var n = 1u; n < 16u; n++) { sum = all_stay(sum + select(each[field][n], all[field], is_one)); }
  return sum * 0.0625;
}

// Behind the parts of what the target holds before lie those of the last picture: so many further looks a tile that keeps it.
var<private> further: u32;

// The bits that the target has in this texel, of this of all its parts.
fn before(part: u32, lane: u32) -> u32 {
  let at = given[12] + 2u * (part + further);
  let word = given[at] + lane * given[at + 1u];
  if given[at + 1u] == 0u { return given[word]; }
  if further == 0u { return raster0[word]; }
  return raster1[word];
}

// A number that is not finite no step here computes with: the CPU draws then.
fn finite(bits: u32) -> f32 {
  if (bits & 0x7f800000u) == 0x7f800000u { atomicStore(&said[0], 1u); }
  return bitcast<f32>(bits);
}

fn number_before(part: u32, lane: u32) -> f32 { return finite(before(part, lane)); }

// The same for a channel of a colour. One that all texels have alike stands by itself, of others two share a word, where this
// one begins at that bit.
fn half_before(part: u32, lane: u32, bit: u32) -> f32 {
  let bits = before(part, lane);
  let is_alike = given[given[12] + 2u * (part + further) + 1u] == 0u;
  return finite(select(select(low_half(bits), high_half(bits), bit != 0u), bits, is_alike));
}

// The bits of a number of the target, as its raster holds them.
fn number_after(x: f32) -> u32 {
  let bits = bitcast<u32>(rounded(x));
  _ = finite(bits);
  return bits;
}

fn two_of_a_color(x: vec2f) -> u32 {
  let two = narrowed(bitcast<u32>(rounded(x.x))) | (narrowed(bitcast<u32>(rounded(x.y))) << 16u);
  if is_one_beyond(two) { atomicStore(&said[0], 1u); }
  return two;
}

// How deep the probes of the texel are.
var<private> depths: array<f32, PROBES>;

// Goes over the parts of a shape, the last one first, and mixes them where the shape is nearer than what is there: its
// depth is the least of its parts, its colour that of the last one (DRAW-47, DRAW-58, DRAW-72). Gives where the next begins.
fn nearer_shape(first: u32, end: u32, texel: vec2u, middle: vec3f) -> u32 {
  var least: array<f32, PROBES>;
  var part_of: array<u32, PROBES>;
  var met = 0u;
  var at = first;
  loop {
    let entry = entry_at(at);
    var probes = 0u;
    if IN_PLANES {
      probes = by_a_plane(given[at], entry, texel);
      for (var n = 0u; n < PROBES; n++) {
        if (probes & (1u << n)) != 0u {
          least[n] = depth_in(entry.part, ray(texel, in_texel(n)));
        }
      }
    } else {
      for (var n = entry.pieces; n < entry.end; n++) {
        let piece = piece_at(given[n]);
        if passes(piece, middle).y > number(given[n] + 8u) { continue; }
        for (var k = 0u; k < PROBES; k++) {
          let there = ray(texel, in_texel(k));
          let gap = gap_of(piece, there);
          let depth = depth_of(piece, gap, least_of(piece, gap, there), there);
          if depth >= NOWHERE { continue; }
          let is_first = ((met | probes) & (1u << k)) == 0u;
          if is_first || depth < least[k] { least[k] = depth; }
          probes |= 1u << k;
        }
      }
    }
    for (var n = 0u; n < PROBES; n++) {
      if (probes & ~met & (1u << n)) != 0u { part_of[n] = at; }
    }
    met |= probes;
    at = entry.end;
    if at >= end || (given[at] & BEGINS) != 0u { break; }
  }
  var nearer = 0u;
  for (var n = 0u; n < PROBES; n++) {
    if (met & (1u << n)) != 0u && least[n] < depths[n] {
      depths[n] = least[n];
      nearer |= 1u << n;
    }
  }
  while nearer != 0u {
    let part = part_of[firstTrailingBit(nearer)];
    var probes = 0u;
    for (var n = 0u; n < PROBES; n++) {
      if (nearer & (1u << n)) != 0u && part_of[n] == part { probes |= 1u << n; }
    }
    nearer &= ~probes;
    find_value(entry_at(part), texel, middle);
    mix_into(probes);
  }
  return at;
}

@compute @workgroup_size(TILE, TILE)
fn compute(
  @builtin(local_invocation_id) here: vec3u,
  @builtin(workgroup_id) group: vec3u,
  @builtin(num_workgroups) groups: vec3u,
) {
  nothing = given[0];
  zero = given[1];
  values = given[13];
  rasters = given[14];
  let sides = vec2u(given[2], given[3]);
  let tile = group.x + group.y * groups.x;
  let texel = vec2u(tile % given[4], tile / given[4]) * TILE + here.xy;
  if texel.x >= sides.x || texel.y >= sides.y { return; }
  let lanes = sides.x * sides.y;
  let lane = texel.y * sides.x + texel.x;
  let middle = ray(texel, vec2u(4u, 4u));
  let begin = given[given[11] + tile];
  further = select(0u, PARTS, (begin & STAYS) != 0u);
  look_at_the_target(lane);
  is_one = true;
  var next = begin & ~STAYS;
  let end = given[given[11] + tile + 1u] & ~STAYS;
  if HAS_DEPTHS {
    let before = number_before(PARTS, lane);
    for (var n = 0u; n < PROBES; n++) { depths[n] = before; }
    while next < end { next = nearer_shape(next, end, texel, middle); }
    var least = depths[0];
    for (var n = 1u; n < 16u; n++) { least = min(least, depths[n]); }
    result[PLANES * lanes + lane] = bitcast<u32>(least);
    give(lane, lanes);
    if is_lost { atomicStore(&said[0], 1u); }
    return;
  }
  // The probes that no part of this shape covers yet: the last one of its parts counts (DRAW-58).
  var open = 0u;
  while next < end {
    let head = given[next];
    let entry = entry_at(next);
    next = entry.end;
    if (head & BEGINS) != 0u { open = ALL; }
    if open == 0u { continue; }
    var probes = 0u;
    if (head & WHOLE) != 0u {
      probes = open;
    } else if IN_PLANES {
      probes = by_a_plane(head, entry, texel);
    } else {
      for (var piece = entry.pieces; piece < entry.end && probes != open; piece++) {
        probes |= by_a_piece(given[piece], texel, middle, open & ~probes);
      }
    }
    if probes == 0u { continue; }
    open &= ~probes;
    find_value(entry, texel, middle);
    mix_into(probes);
  }
  give(lane, lanes);
  if is_lost { atomicStore(&said[0], 1u); }
}
