// The triangles of a drawing whose corners lie on the device: what a texel needs to know of each, and in which tiles it can
// cover something. `fugator` says the same in `draw/triangle.rs`, `draw/edge.rs` and `draw/sheet.rs` for those that lie on the
// CPU, and `fugator::drawing::Sheet` how the numbers lie that come out. Two stages, with those of `order.wgsl` between them.

const RAYS = 15u;
const PLACES = 5u;

// Behind the words that all shaders of a drawing are given: how many triangles there are and how many each instance has, how
// many vertices each has and all together, how many numbers a place has, where the numbers of the vertices begin, where the
// colours do, or 0, and how many tiles there are;
fn of_all(n: u32) -> u32 { return given[given[13] + n]; }
const TRIANGLES = 0u;
const OF_AN_INSTANCE = 1u;
const OF_EACH = 2u;
const VERTICES = 3u;
const NUMBERS = 4u;
const CORNERS = 5u;
const COLORS = 6u;
const TILES = 7u;
// then where in the result lie: in how many tiles each triangle can cover something, these tiles, and the entries of all lists
// with their tiles, for how many of which there is room; where the result goes in the words of the shader that draws;
const COUNTS = 8u;
const BOXES = 9u;
const KEYS = 10u;
const VALUES = 11u;
const ROOM = 12u;
const MADE = 13u;
// and width by height, and the view.
const ASPECT = 14u;
const EYE = 15u;
const FORWARD = 18u;
const RIGHT = 21u;
const UP = 24u;
const K = 27u;
const NEAR = 28u;
const FAR = 29u;

fn number(at: u32) -> f32 { return bitcast<f32>(given[at]); }
fn of_the_view(n: u32) -> f32 { return bitcast<f32>(of_all(n)); }
fn along(n: u32) -> vec3f { return vec3f(of_the_view(n), of_the_view(n + 1u), of_the_view(n + 2u)); }

fn put(at: u32, x: f32) { result[at] = bitcast<u32>(x); }
fn put_three(at: u32, x: vec3f) {
  put(at, x.x);
  put(at + 1u, x.y);
  put(at + 2u, x.z);
}

fn corner(vertex: u32) -> vec3f {
  let at = of_all(CORNERS) + vertex;
  let many = of_all(VERTICES);
  let z = select(at_the_begin(), number(at + 2u * many), of_all(NUMBERS) == 3u);
  return vec3f(number(at), number(at + many), z);
}

fn is_a_place(q: vec3f) -> bool { return !beyond(q.x) && !beyond(q.y) && !beyond(q.z); }

fn depth_at(q: vec3f) -> f32 { return product(stays(q - along(EYE)), along(FORWARD)); }

// What is left of a triangle between `near` and `far`, its corners in their order. No more than five are.
const MOST = 5u;
const ROOM_FOR = 8u;
var<private> left: array<vec3f, ROOM_FOR>;
var<private> count: u32;

fn cut_at(bound: f32, is_far: bool) {
  var out: array<vec3f, ROOM_FOR>;
  var many = 0u;
  for (var n = 0u; n < count && many + 2u <= ROOM_FOR; n++) {
    let p = left[(n + count - 1u) % count];
    let q = left[n];
    let of_p = depth_at(p);
    let of_q = depth_at(q);
    let p_stays = select(of_p >= bound, of_p <= bound, is_far);
    let q_stays = select(of_q >= bound, of_q <= bound, is_far);
    if p_stays {
      out[many] = p;
      many++;
    }
    if p_stays != q_stays {
      // From the corner that stays, so that two triangles at one edge cut it at the same point.
      let a = select(q, p, p_stays);
      let b = select(p, q, p_stays);
      let of_a = select(of_q, of_p, p_stays);
      let of_b = select(of_p, of_q, p_stays);
      out[many] = on_the_way(a, b, ratio(rounded(bound - of_a), rounded(of_b - of_a)));
      many++;
    }
  }
  // Each of them once.
  count = 0u;
  for (var n = 0u; n < many; n++) {
    if any(out[n] != out[(n + many - 1u) % many]) {
      left[count] = out[n];
      count++;
    }
  }
}

// Where a point lies in the space of the target.
fn seen(q: vec3f) -> vec2f {
  let v = stays(q - along(EYE));
  let high = times(depth_at(q), of_the_view(K));
  let over = vec4f(product(v, along(RIGHT)), product(v, along(UP)), 0.0, 0.0);
  let at = ratios(over, vec4f(times(high, of_the_view(ASPECT)), high, 1.0, 1.0));
  return vec2f(rounded(0.5 + at.x), rounded(0.5 - at.y));
}

// The tiles in which there can be a texel with a probe between two places, and one texel more on each side.
fn tiles_between(least: f32, greatest: f32, side: u32) -> vec2u {
  let all = f32(side);
  let first = clamp(floor(least * all) - 1.0, 0.0, all);
  let end = clamp(floor(greatest * all) + 2.0, 0.0, all);
  if first >= end { return vec2u(0u); }
  return vec2u(u32(first) / TILE, (u32(end) + TILE - 1u) / TILE);
}

const MOST_PRODUCTS = 4u * MOST;

// The sum of two numbers, and what rounding took from it.
fn exact_sum(a: f32, b: f32) -> vec2f {
  let sum = rounded(a + b);
  let of_b = rounded(sum - a);
  return vec2f(sum, rounded(rounded(a - rounded(sum - of_b)) + rounded(b - of_b)));
}

// The first half of the digits of a number.
fn first_half(a: f32) -> f32 {
  let more = times(4097.0, a);
  return rounded(more - rounded(more - a));
}

// The same for a product. One that is so small that what is taken from it may have too few digits is lost.
fn exact_product(a: f32, b: f32) -> vec2f {
  let all = times(a, b);
  is_lost |= abs(all) < 1e-30 && a != 0.0 && b != 0.0;
  let first = vec2f(first_half(a), first_half(b));
  let last = vec2f(rounded(a - first.x), rounded(b - first.y));
  let left = rounded(rounded(rounded(all - times(first.x, first.y)) - times(last.x, first.y)) - times(first.x, last.y));
  return vec2f(all, rounded(times(last.x, last.y) - left));
}

// The sign of the area of a polygon with these corners: which way around they go, or 0 where it has none.
fn turn_of(places: array<vec2f, MOST>) -> f32 {
  var corners = places;
  var area = 0.0;
  var size = 0.0;
  for (var n = 2u; n < count; n++) {
    let one = vec2f(rounded(corners[n - 1u].x - corners[0].x), rounded(corners[n - 1u].y - corners[0].y));
    let other = vec2f(rounded(corners[n].x - corners[0].x), rounded(corners[n].y - corners[0].y));
    let a = times(one.x, other.y);
    let b = times(one.y, other.x);
    area = rounded(area + rounded(a - b));
    size += abs(a) + abs(b);
  }
  // Each number in it is rounded a few times. Where that may have turned the sign, the exact sum says it, as numbers that share no
  // digits, the greatest one last (`sign` in `draw/edge.rs`).
  if abs(area) > size * 1.9073486328125e-6 { return area; }
  var sum: array<f32, MOST_PRODUCTS>;
  var many = 0u;
  for (var n = 0u; n < count; n++) {
    let a = corners[(n + count - 1u) % count];
    let b = corners[n];
    let products = vec4f(exact_product(a.x, b.y), exact_product(-b.x, a.y));
    for (var k = 0u; k < 4u; k++) {
      var carried = products[k];
      for (var part = 0u; part < many; part++) {
        let both = exact_sum(carried, sum[part]);
        carried = both.x;
        sum[part] = both.y;
      }
      sum[many] = carried;
      many++;
    }
  }
  var greatest = 0.0;
  for (var part = 0u; part < many; part++) { greatest = select(sum[part], greatest, sum[part] == 0.0); }
  return greatest;
}

// Farther away from the target no corner of a triangle may lie of which one sees something: its edges would have too few digits
// there. Then the CPU cuts them.
const FARTHEST = 512.0;

// How many tiles a triangle can cover something in. It says of these which they are, and of the triangle what the texels need to
// know there.
fn look(triangle: u32) {
  if triangle > of_all(TRIANGLES) { return; }
  // Behind the last one stands how many tiles all have.
  result[of_all(COUNTS) + triangle] = 0u;
  if triangle == of_all(TRIANGLES) { return; }
  let instance = triangle / of_all(OF_AN_INSTANCE);
  let first = instance * of_all(OF_EACH) + 3u * (triangle % of_all(OF_AN_INSTANCE));
  let a = corner(first);
  let b = corner(first + 1u);
  let c = corner(first + 2u);
  if !is_a_place(a) || !is_a_place(b) || !is_a_place(c) { return; }
  left[0] = a;
  left[1] = b;
  left[2] = c;
  count = 3u;
  cut_at(of_the_view(NEAR), false);
  cut_at(of_the_view(FAR), true);
  if is_lost || count > MOST {
    atomicStore(&said[0], 1u);
    return;
  }
  if count < 3u { return; }
  var places: array<vec2f, MOST>;
  var least = vec2f(0.0);
  var greatest = vec2f(0.0);
  for (var n = 0u; n < count; n++) {
    let there = seen(left[n]);
    places[n] = there;
    least = select(min(least, there), there, n == 0u);
    greatest = select(max(greatest, there), there, n == 0u);
  }
  let columns = tiles_between(least.x, greatest.x, given[2]);
  let rows = tiles_between(least.y, greatest.y, given[3]);
  if is_lost || any(max(abs(least), abs(greatest)) > vec2f(FARTHEST)) {
    if is_lost || (columns.x < columns.y && rows.x < rows.y) { atomicStore(&said[0], 1u); }
    return;
  }
  if columns.x >= columns.y || rows.x >= rows.y { return; }
  let turn = turn_of(places);
  if is_lost { atomicStore(&said[0], 1u); }
  if turn == 0.0 { return; }
  let part = OF_A_PART * triangle;
  for (var n = 0u; n < count; n++) {
    let before = places[(n + count - 1u) % count];
    let here = places[n];
    // An edge without a length has nothing on its inner side.
    if all(before == here) { return; }
    let at = part + 28u + 9u * n;
    put_an_edge(at, select(here, before, turn > 0.0), select(before, here, turn > 0.0));
  }
  let normal = crossed(stays(b - a), stays(c - a));
  result[part] = 1u;
  result[part + 1u] = count;
  put(part + 2u, product(normal, stays(a - along(EYE))));
  put_three(part + 3u, normal);
  put(part + 6u, product(normal, normal));
  put_three(part + 7u, a);
  put_three(part + 10u, b);
  put_three(part + 13u, c);
  let colors = of_all(COLORS);
  if colors == 0u {
    result[part + 16u] = first;
    result[part + 17u] = instance;
  }
  for (var n = 0u; n < 12u && colors != 0u; n++) {
    let color = given[colors + (n % 4u) * of_all(VERTICES) + first + n / 4u];
    if beyond(bitcast<f32>(color)) { atomicStore(&said[0], 1u); }
    result[part + 16u + n] = color;
  }
  let across = columns.y - columns.x;
  let at = of_all(BOXES) + 2u * triangle;
  result[at] = rows.x * given[4] + columns.x;
  result[at + 1u] = across;
  result[of_all(COUNTS) + triangle] = across * (rows.y - rows.x);
}

// An edge from one place to the other, its inside where the edge function is positive (`Edge::in_binary32`).
fn put_an_edge(at: u32, origin: vec2f, aim: vec2f) {
  let holds = origin.y > aim.y || (origin.y == aim.y && aim.x > origin.x);
  let is_turned = aim.x < origin.x || (aim.x == origin.x && aim.y < origin.y);
  let from_here = select(origin, aim, is_turned);
  let to_there = select(aim, origin, is_turned);
  let way = vec2f(rounded(to_there.x - from_here.x), rounded(to_there.y - from_here.y));
  // A power of two changes no digit.
  let power = clamp(bitcast<u32>(max(abs(way.x), abs(way.y))) >> 23u, 1u, 253u);
  let scale = bitcast<f32>((254u - power) << 23u);
  put(at, rounded(-way.y * scale));
  put(at + 1u, rounded(way.x * scale));
  put(at + 2u, from_here.x);
  put(at + 3u, from_here.y);
  result[at + 4u] = 0u;
  put(at + 5u, to_there.x);
  put(at + 6u, to_there.y);
  result[at + 7u] = 0u;
  result[at + 8u] = select(0u, 1u, is_turned) | select(0u, 2u, holds);
}

const WHOLE = 0x40000000u;
const BEGINS = 0x80000000u;

// An entry of a list: a tile that a triangle can cover something in, and the word for it there. One in which it covers nothing gets
// a tile behind the last one.
fn spread(entry: u32) {
  let counts = of_all(COUNTS);
  let triangles = of_all(TRIANGLES);
  if entry >= min(result[counts + triangles], of_all(ROOM)) { return; }
  // The last triangle whose entries begin here or before.
  var low = 0u;
  var high = triangles;
  while high - low > 1u {
    let middle = (low + high) / 2u;
    if result[counts + middle] <= entry { low = middle; } else { high = middle; }
  }
  let in_box = entry - result[counts + low];
  let box = of_all(BOXES) + 2u * low;
  let across = result[box + 1u];
  let tile = result[box] + in_box / across * given[4] + in_box % across;
  let first = vec2u(tile % given[4], tile / given[4]) * TILE;
  let last = min(first + vec2u(TILE), vec2u(given[2], given[3])) - vec2u(1u);
  let begins = vec2f(place_in(first.x, 0u), place_in(given[2] + first.y, 0u));
  let ends = vec2f(place_in(last.x, 3u), place_in(given[2] + last.y, 3u));
  // How far it lies at least and at most on the inner side of that edge for which this is the least. Two numbers go through the
  // edges and not two Bools: with one that begins as true the compiler of Direct3D took every tile for one that lies wholly inside.
  var sides = vec2f(1.0);
  let part = OF_A_PART * low;
  for (var n = 0u; n < result[part + 1u]; n++) {
    sides = min(sides, beside(part + 28u + 9u * n, begins, ends));
  }
  let is_whole = sides.x > 0.0;
  let is_out = sides.y < 0.0;
  result[of_all(KEYS) + entry] = select(tile, of_all(TILES), is_out);
  result[of_all(VALUES) + entry] = (of_all(MADE) + part) | BEGINS | select(0u, WHOLE, is_whole);
}

fn place_in(texel: u32, n: u32) -> f32 { return number(RAYS + 4u * (PLACES * texel + n)); }

// How far a rectangle lies on the inner side of an edge at least and at most. What rounding may change in any step here, or in
// `height_over` of `draw.wgsl` for a probe, is taken from the first and added to the second, and much more.
fn beside(edge: u32, begins: vec2f, ends: vec2f) -> vec2f {
  let turn = select(1.0, -1.0, (result[edge + 8u] & 1u) != 0u);
  let normal = turn * vec2f(bitcast<f32>(result[edge]), bitcast<f32>(result[edge + 1u]));
  let one = vec2f(bitcast<f32>(result[edge + 2u]), bitcast<f32>(result[edge + 3u]));
  let other = vec2f(bitcast<f32>(result[edge + 5u]), bitcast<f32>(result[edge + 6u]));
  let is_other = dot(abs(other - begins), vec2f(1.0)) < dot(abs(one - begins), vec2f(1.0));
  let from_here = select(one, other, is_other);
  let a = normal * (begins - from_here);
  let b = normal * (ends - from_here);
  let far = vec2f(1.0) + max(abs(begins - from_here), abs(ends - from_here));
  let doubt = dot(abs(normal), far) * 3.814697265625e-6;
  let least = min(a, b);
  let greatest = max(a, b);
  return vec2f(least.x + least.y - doubt, greatest.x + greatest.y + doubt);
}
