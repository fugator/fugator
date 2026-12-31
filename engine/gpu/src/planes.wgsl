// Finds a texel of a picture that stands as a brightness for each texel and two differences of colour for each two or four of
// them. `fugator` says in `planes.rs` how, and the steps here are the same ones: what lies between two differences is mixed in
// whole numbers, and from there on each number is rounded as the CPU rounds it.

// What stands in the words that it is given for that: how wide the picture is, how many differences stand in a row and in how many
// rows, whether two rows of texels share one, whether a number has 16 bits, and whether the colours go through a matrix. Then
// where each of the three planes begins, and how the numbers become colours. The curve has a buffer of its own.
const ACROSS = OF_THE_PICTURE;
const DIFFERENCES = OF_THE_PICTURE + 1u;
const SHARES_ROWS = OF_THE_PICTURE + 3u;
const IS_WIDE = OF_THE_PICTURE + 4u;
const HAS_MATRIX = OF_THE_PICTURE + 5u;
const PLANES = OF_THE_PICTURE + 6u;
const BRIGHTNESS = PLANES + 3u;
const DIFFERENCE = BRIGHTNESS + 2u;
const PARTS = DIFFERENCE + 2u;
const MATRIX = PARTS + 4u;

fn number_in(plane: u32, at: u32) -> u32 {
  let first = given[PLANES + plane];
  if given[IS_WIDE] != 0u { return (raster0[first + at / 2u] >> (16u * (at % 2u))) & 0xffffu; }
  return (raster0[first + at / 4u] >> (8u * (at % 4u))) & 0xffu;
}

// A row of differences stands between two rows of texels: these two rows, of which the nearer one counts three times. In a row
// each stands at every second texel, and the last one for those behind it.
fn difference(plane: u32, rows: vec2u, x: u32) -> f32 {
  let wide = given[DIFFERENCES];
  let two = min(vec2u(x / 2u, (x + 1u) / 2u), vec2u(wide - 1u));
  var sum = 3u * number_in(plane, rows.x * wide + two.x) + number_in(plane, rows.y * wide + two.x);
  if two.x == two.y {
    sum *= 2u;
  } else {
    sum += 3u * number_in(plane, rows.x * wide + two.y) + number_in(plane, rows.y * wide + two.y);
  }
  let from_none = rounded(f32(sum) * 0.125 - number(DIFFERENCE));
  return rounded(from_none * number(DIFFERENCE + 1u));
}

fn through_the_curve(x: f32) -> f32 {
  let at = clamp(rounded(rounded(x * 65535.0) + 0.5), 0.0, 65535.0);
  return bitcast<f32>(raster1[u32(at)]);
}

// A texel of the picture as linear numbers.
fn texel(x: u32, y: u32) -> vec4f {
  let last = given[DIFFERENCES + 1u] - 1u;
  var rows = vec2u(y);
  if given[SHARES_ROWS] != 0u { rows = vec2u(y / 2u, select(y / 2u + 1u, max(y / 2u, 1u) - 1u, y % 2u == 0u)); }
  rows = min(rows, vec2u(last));
  let of_the_file = f32(number_in(0u, y * given[ACROSS] + x));
  let brightness = rounded(rounded(of_the_file - number(BRIGHTNESS)) * number(BRIGHTNESS + 1u));
  let blue = difference(1u, rows, x);
  let red = difference(2u, rows, x);
  let half_green = rounded(brightness + rounded(number(PARTS + 1u) * blue));
  let light = vec3f(
    through_the_curve(rounded(brightness + rounded(number(PARTS) * red))),
    through_the_curve(rounded(half_green + rounded(number(PARTS + 2u) * red))),
    through_the_curve(rounded(brightness + rounded(number(PARTS + 3u) * blue))),
  );
  if given[HAS_MATRIX] == 0u { return vec4f(light, 1.0); }
  var colour = vec4f(1.0);
  for (var k = 0u; k < 3u; k++) {
    let row = MATRIX + 3u * k;
    let two = rounded(rounded(number(row) * light.r) + rounded(number(row + 1u) * light.g));
    colour[k] = clamp(rounded(two + rounded(number(row + 2u) * light.b)), 0.0, 1.0);
  }
  return colour;
}
