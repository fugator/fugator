// Puts the entries of the lists of all tiles in the order of these, and those of one tile in that in which they came: a triangle
// that is drawn later comes later there. Four bits of the number of the tile at a time, from the last ones on.

// How many numbers one lane goes through.
const SOME = 256u;

// Each lane of a stage takes some of them. After two 0 it is given: where in the result it finds how many entries there are, and for
// how many there is room; the first of the four bits; where the tiles of the entries lie and what they say, and where both go;
const ALL = 2u;
const ROOM = 3u;
const SHIFT = 4u;
const KEYS = 5u;
const VALUES = 6u;
const TO_KEYS = 7u;
const TO_VALUES = 8u;
// where it counts these bits, and how many times `SOME` entries there are; where it adds up counts, and which and how many;
const DIGITS = 9u;
const BLOCKS = 10u;
const SUMS = 11u;
const COUNTS = 12u;
const MANY = 13u;
// where the lists lie, how many tiles there are, and where the words of the tiles and the lists are for the shader that draws.
const TILES = 14u;
const ALL_TILES = 15u;
const LISTS = 16u;
const LISTS_THERE = 17u;

fn entries() -> u32 { return min(result[given[ALL]], given[ROOM]); }

fn add_up(block: u32) {
  let first = SOME * block;
  let end = min(first + SOME, given[MANY]);
  if first >= end { return; }
  var sum = 0u;
  for (var n = first; n < end; n++) { sum += result[given[COUNTS] + n]; }
  result[given[SUMS] + block] = sum;
}

// In the place of each count what all before it have together.
fn put_sums(block: u32) {
  let first = SOME * block;
  let end = min(first + SOME, given[MANY]);
  if first >= end { return; }
  var sum = 0u;
  var is_too_much = false;
  for (var n = 0u; n < block; n++) {
    let more = sum + result[given[SUMS] + n];
    is_too_much |= more < sum;
    sum = more;
  }
  for (var n = first; n < end; n++) {
    let more = sum + result[given[COUNTS] + n];
    result[given[COUNTS] + n] = sum;
    is_too_much |= more < sum;
    sum = more;
  }
  if is_too_much { atomicStore(&said[0], 1u); }
}

fn digit(entry: u32) -> u32 { return (result[given[KEYS] + entry] >> given[SHIFT]) & 15u; }

fn count_digits(block: u32) {
  if block >= given[BLOCKS] { return; }
  var counts: array<u32, 16>;
  let first = SOME * block;
  let end = min(first + SOME, entries());
  for (var n = first; n < end; n++) { counts[digit(n)] += 1u; }
  for (var n = 0u; n < 16u; n++) { result[given[DIGITS] + n * given[BLOCKS] + block] = counts[n]; }
}

fn move_there(block: u32) {
  if block >= given[BLOCKS] { return; }
  var next: array<u32, 16>;
  for (var n = 0u; n < 16u; n++) { next[n] = result[given[DIGITS] + n * given[BLOCKS] + block]; }
  let first = SOME * block;
  let end = min(first + SOME, entries());
  for (var n = first; n < end; n++) {
    let these = digit(n);
    let to = next[these];
    next[these] = to + 1u;
    result[given[TO_KEYS] + to] = result[given[KEYS] + n];
    result[given[TO_VALUES] + to] = result[given[VALUES] + n];
  }
}

// Where the list of a tile begins, and behind the last one where that ends.
fn begin_lists(tile: u32) {
  if tile > given[ALL_TILES] { return; }
  var low = 0u;
  var high = entries();
  while low < high {
    let middle = (low + high) / 2u;
    if result[given[KEYS] + middle] < tile { low = middle + 1u; } else { high = middle; }
  }
  result[given[TILES] + tile] = given[LISTS_THERE] + 2u * low;
  // How many there are with those in which nothing is covered, and how many without.
  if tile == 0u { atomicStore(&said[1], result[given[ALL]]); }
  if tile == given[ALL_TILES] { atomicStore(&said[2], low); }
}

// The entries as the shader that draws reads them, none with a piece.
fn write_lists(entry: u32) {
  if entry >= entries() { return; }
  result[given[LISTS] + 2u * entry] = result[given[VALUES] + entry];
  result[given[LISTS] + 2u * entry + 1u] = 0u;
}
