// Lays a picture on a raster, of which another part of the shader finds each texel (`texel`). `fugator` says in `medium.rs` which
// texels of the picture a texel of the raster shows: the steps here are the same ones, each rounded as the CPU rounds it.

// What stands in the words that it is given: how wide and how high the raster is, and where the shares of the columns and of the
// rows begin. Behind them comes what `texel` needs.
const WIDTH = 2u;
const HEIGHT = 3u;
const COLUMNS = 4u;
const ROWS = 5u;
const OF_THE_PICTURE = 6u;

fn all_stay(x: vec4f) -> vec4f { return bitcast<vec4f>(bitcast<vec4u>(x) ^ vec4u(nothing)); }
fn number(at: u32) -> f32 { return bitcast<f32>(given[at]); }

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
