// Unpacks a picture that lies in blocks of four by four texels and lays it on a raster. `fugator` says what a block means and
// which texels of the picture a texel of the raster shows, in `blocks.rs` and `medium.rs`: the steps here are the same ones, in
// whole numbers up to the colours of a texel, and from there on each rounded as the CPU rounds it.

// What stands in the words that it is given: how wide and how high the raster is, how many blocks lie in a row, where the
// shares of the columns and of the rows begin, the light of the 256 numbers of a colour, and that of the 256 opacities. Then
// for each texture its kind and where its blocks begin.
const WIDTH = 2u;
const HEIGHT = 3u;
const BLOCKS = 4u;
const COLUMNS = 5u;
const ROWS = 6u;
const TEXTURES = 7u;
const LIGHT = 8u;
const OPACITIES = LIGHT + 256u;
const OF_THE_TEXTURES = OPACITIES + 256u;

// The kinds of textures.
const COLOURS = 0u;
const WITH_OPACITY = 1u;
const DIFFERENCES = 2u;
const OPACITY = 3u;

fn all_stay(x: vec4f) -> vec4f { return bitcast<vec4f>(bitcast<vec4u>(x) ^ vec4u(nothing)); }

fn colour_of(end: u32) -> vec3u {
  let red = end >> 11u;
  let green = (end >> 5u) & 0x3fu;
  let blue = end & 0x1fu;
  return vec3u((red << 3u) | (red >> 2u), (green << 2u) | (green >> 4u), (blue << 3u) | (blue >> 2u));
}

// The colour of the texel `k` in the two words of a block.
fn colour_in(at: u32, k: u32, is_alone: bool) -> vec3u {
  let ends = given[at];
  let which = (given[at + 1u] >> (2u * k)) & 3u;
  let first = colour_of(ends & 0xffffu);
  let second = colour_of(ends >> 16u);
  if which == 0u { return first; }
  if which == 1u { return second; }
  if is_alone && (ends & 0xffffu) <= (ends >> 16u) {
    return select(vec3u(0u), (first + second + 1u) / 2u, which == 2u);
  }
  return select(first + 2u * second + 1u, 2u * first + second + 1u, which == 2u) / 3u;
}

fn opacity_in(at: u32, k: u32) -> u32 {
  let low = given[at];
  let high = given[at + 1u];
  let bit = 16u + 3u * k;
  var which = high >> (bit & 31u);
  if bit < 32u { which = low >> bit; }
  if bit == 31u { which |= high << 1u; }
  which &= 7u;
  let first = low & 0xffu;
  let second = (low >> 8u) & 0xffu;
  if which == 0u { return first; }
  if which == 1u { return second; }
  if first > second { return ((8u - which) * first + (which - 1u) * second + 3u) / 7u; }
  if which == 6u { return 0u; }
  if which == 7u { return 255u; }
  return ((6u - which) * first + (which - 1u) * second + 2u) / 5u;
}

fn of_differences(x: vec4u) -> vec3u {
  let between = vec2i(x.xy) - 128;
  let whole = i32(x.z) + 8;
  let difference = vec3i(between.x - between.y, between.y, -between.x - between.y);
  let sum = max(i32(x.w) * whole + 8 * difference, vec3i(0));
  return vec3u(min((2 * sum + whole) / (2 * whole), vec3i(255)));
}

fn number(at: u32) -> f32 { return bitcast<f32>(given[at]); }

// A texel of the picture: linear numbers, the colours multiplied with the opacity.
fn texel(x: u32, y: u32) -> vec4f {
  let block = (y / 4u) * given[BLOCKS] + x / 4u;
  let k = 4u * (y % 4u) + x % 4u;
  var found = vec4u(0u, 0u, 0u, 255u);
  for (var n = 0u; n < given[TEXTURES]; n++) {
    let kind = given[OF_THE_TEXTURES + 2u * n];
    let first = given[OF_THE_TEXTURES + 2u * n + 1u];
    let at = first + block * select(4u, 2u, kind == COLOURS || kind == OPACITY);
    if kind == OPACITY {
      found.w = opacity_in(at, k);
    } else if kind == COLOURS {
      found = vec4u(colour_in(at, k, true), 255u);
    } else {
      found = vec4u(colour_in(at + 2u, k, false), opacity_in(at, k));
      if kind == DIFFERENCES { found = vec4u(of_differences(found), 255u); }
    }
  }
  let opacity = number(OPACITIES + found.w);
  let light = vec3f(number(LIGHT + found.x), number(LIGHT + found.y), number(LIGHT + found.z));
  return vec4f(all_stay(vec4f(light, 0.0) * opacity).xyz, opacity);
}

@compute @workgroup_size(WORKGROUP)
fn compute(@builtin(global_invocation_id) id: vec3u, @builtin(num_workgroups) groups: vec3u) {
  nothing = given[0];
  zero = given[1];
  let texels = given[WIDTH] * given[HEIGHT];
  let at = id.y * groups.x * WORKGROUPu + id.x;
  if at >= texels { return; }
  // Of each column and of each row the place of its first texel in the picture and that of its first share, which end where
  // those of the next one begin.
  let column = given[COLUMNS] + 2u * (at % given[WIDTH]);
  let row = given[ROWS] + 2u * (at / given[WIDTH]);
  let first_share = given[column + 1u];
  let count = given[column + 3u] - first_share;
  var sum = vec4f(0.0);
  for (var down = given[row + 1u]; down < given[row + 3u]; down++) {
    let y = given[row] + down - given[row + 1u];
    var across = vec4f(0.0);
    for (var n = 0u; n < count; n++) {
      across = all_stay(across + all_stay(texel(given[column] + n, y) * number(first_share + n)));
    }
    sum = all_stay(sum + all_stay(across * number(down)));
  }
  let bits = bitcast<vec4u>(sum);
  result[at] = narrowed(bits.r) | (narrowed(bits.g) << 16u);
  result[texels + at] = narrowed(bits.b) | (narrowed(bits.a) << 16u);
}
