//! WGSL for a kernel. What an operator means is the same as on the CPU (GPU-16); where WGSL alone
//! would give another `Int`, the text says what the CPU gives.

use std::collections::BTreeMap;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use fugator::drawing::{Are, Mixes, OF_A_TRIANGLE, TILE, Takes};
use fugator::kernel::{Chosen, Edge, Field, Read, Scalar};
use fugator::{Head, Op};

use crate::kernel::{Gives, Kernel, What, Word};
use crate::known::Draws;
use crate::lanes::Kind;
use crate::near;
use crate::own::{self, Own};
use crate::pass::{OF_A_STAGE, OF_EACH};
use crate::watch::Watch;

/// How many lanes one workgroup computes; the largest number every device allows by default.
pub(crate) const WORKGROUP: usize = 256;

/// The largest side of a raster in which the shader computes the middle of every texel as the CPU
/// does: it divides `2 * texel + 1` by `2 * side`, and a `Float` holds both exactly.
pub(crate) const LARGEST_SIDE: u32 = 1 << 23;

/// The text of a shader, and how many buffers it has of its own for rasters.
#[derive(Clone, Debug)]
pub(crate) struct Shader {
    pub(crate) text: Arc<str>,
    pub(crate) own: usize,
    /// What they hash to: each pass asks for its shader, and its text is long.
    hash: u64,
}

impl Shader {
    pub(crate) fn new(text: String, own: usize) -> Shader {
        let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one((&text, own));
        let text = text.into();
        Shader { text, own, hash }
    }
}

impl PartialEq for Shader {
    fn eq(&self, other: &Shader) -> bool {
        let is_the_text = || Arc::ptr_eq(&self.text, &other.text) || self.text == other.text;
        (self.hash, self.own) == (other.hash, other.own) && is_the_text()
    }
}

impl Eq for Shader {}

impl Hash for Shader {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash.hash(state);
    }
}

/// One that has none.
impl From<String> for Shader {
    fn from(text: String) -> Shader {
        Shader::new(text, 0)
    }
}

/// The name of the value of a step.
pub(crate) fn name(step: usize) -> String {
    format!("s{step}")
}

/// The name of a state of the loop that begins at a step, by its number.
pub(crate) fn state(begin: usize, state: usize) -> String {
    format!("s{begin}_{state}")
}

/// A value written in the text of the shader, by its bits.
pub(crate) fn literal(value: Scalar) -> (String, Kind) {
    let bits = value.bits();
    match value {
        Scalar::Int(_) => (format!("bitcast<i32>({bits:#x}u)"), Kind::Int),
        Scalar::Float(_) => {
            // Each in a way of its own: see [`shader`].
            let hidden = match bits {
                0 => "nothing".to_string(),
                0x8000_0000 => "0x80000000u | nothing".to_string(),
                _ => format!("{bits:#x}u + nothing"),
            };
            (format!("bitcast<f32>({hidden})"), Kind::Float)
        }
        Scalar::Bool(x) => (x.to_string(), Kind::Bool),
    }
}

/// A field of the place of a texel (RASTER-10, RASTER-11).
pub(crate) fn place(field: Field, direction: usize) -> (What, Kind) {
    let (texel, side) = (format!("texel[{direction}]"), format!("sides[{direction}]"));
    match field {
        Field::Px => (What::Computed(format!("i32({texel})")), Kind::Int),
        Field::Size => (What::Computed(format!("i32({side})")), Kind::Int),
        Field::Uv => {
            let middle = format!("rounded(f32(2 * {texel} + 1) / f32(2 * {side}))");
            (What::Computed(middle), Kind::Float)
        }
    }
}

/// The table of the rasters of a kernel: for each of them where its texels begin among the words that
/// are given or in its buffer ([`Own`]), and its three sides.
pub(crate) const IN_THE_TABLE: usize = 4;

fn in_the_table(raster: usize, chosen: Option<Chosen>, word: usize) -> String {
    let word = IN_THE_TABLE * raster + word;
    match chosen {
        None => format!("given[rasters + {word}u]"),
        Some(of) => format!(
            "given[rasters + {word}u + {IN_THE_TABLE}u * u32({})]",
            name(of.place)
        ),
    }
}

/// How many texels a raster has in a direction, as an `i32`.
pub(crate) fn side(raster: usize, chosen: Option<Chosen>, direction: usize) -> String {
    format!("i32({})", in_the_table(raster, chosen, 1 + direction))
}

/// Where the shader looks for a raster in the table, and the bits of its number in the word that this makes of that. Both
/// channels of a colour that share a word are looked for at the place of the first one, so that a compiler sees that it is the
/// same word.
fn number_in(raster: usize, own: &Own, word: impl Fn(usize) -> String) -> String {
    match own.pairs.with(raster) {
        None => word(raster),
        Some(([first, _], 0)) => format!("low_half({})", word(first)),
        Some(([first, _], _)) => format!("high_half({})", word(first)),
    }
}

/// The bits of the texel in a raster of the size that is computed, at the place of the lane.
pub(crate) fn texel_of_the_lane(raster: usize, own: &Own) -> String {
    number_in(raster, own, |at| {
        let begins = in_the_table(at, None, 0);
        format!("{}[{begins} + lane]", own.buffer(raster))
    })
}

/// The bits of a texel that is read at a place (RASTER-42 to RASTER-46). 0 is the neutral value of
/// every type of a texel; it comes from the buffer, as every other zero does ([`shader`]).
pub(crate) fn read(read: &Read, own: &Own, is_whole: impl Fn(usize) -> bool) -> String {
    let (mut at, mut inside) = (Vec::new(), Vec::new());
    let sides_of = own
        .pairs
        .with(read.raster)
        .map_or(read.raster, |([first, _], _)| first);
    for (direction, &(step, next)) in read.at.iter().enumerate() {
        let side = side(sides_of, read.chosen, direction);
        let mut index = name(step);
        if is_whole(step) {
            index = match read.edge {
                Edge::Clamp | Edge::Zero => format!("near({index}, {side})"),
                Edge::Wrap | Edge::Mirror => format!("wrapped(whole({index}), 2 * {side})"),
            };
        }
        if next {
            index = format!("({index} + 1)");
        }
        let edge = match read.edge {
            Edge::Clamp | Edge::Zero => "clamped",
            Edge::Wrap => "wrapped",
            Edge::Mirror => "mirrored",
        };
        at.push(format!("u32({edge}({index}, {side}))"));
        inside.push(format!("is_inside({index}, {side})"));
    }
    let buffer = match read.chosen {
        None => own.buffer(read.raster),
        Some(_) => "given".to_string(),
    };
    let texel = number_in(read.raster, own, |raster| {
        let mut texel = in_the_table(raster, read.chosen, 0);
        let mut step = String::new();
        for (direction, at) in at.iter().enumerate() {
            texel += &format!(" + {step}{at}");
            let side = in_the_table(raster, read.chosen, 1 + direction);
            step += &format!("{side} * ");
        }
        format!("{buffer}[{texel}]")
    });
    match read.edge {
        Edge::Zero => format!("select(nothing, {texel}, {})", inside.join(" && ")),
        _ => texel,
    }
}

/// What a kernel that reads calls: the texel at an index in a direction of `n` texels, and an index for a whole number
/// that a `Float` holds, on the same side of the raster. Where the edge rule asks for more than the side, the index is
/// that of the number itself, beyond the range of an `Int` its nearer end, and 0 for NaN (RASTER-94, `whole`). No side is larger
/// than [`LARGEST_SIDE`], so nothing here leaves an `i32`.
const READING: &str = "
fn clamped(at: i32, n: i32) -> i32 { return clamp(at, 0, n - 1); }
fn is_inside(at: i32, n: i32) -> bool { return at >= 0 && at < n; }
fn wrapped(at: i32, n: i32) -> i32 { let left = at % n; return select(left, left + n, left < 0); }
fn mirrored(at: i32, n: i32) -> i32 {
  let left = wrapped(at, 2 * n);
  return select(left, 2 * n - 1 - left, left >= n);
}
fn near(whole: f32, n: i32) -> i32 {
  return select(i32(clamp(whole, -2.0, f32(n) + 1.0)), 0, is_none(whole));
}
";

/// An operator over arguments of these types with these names, and the type of its value; none
/// where it does not take them.
pub(crate) fn operator(op: Op, kinds: &[Kind], names: &[String]) -> Option<(What, Kind)> {
    let kind = *kinds.first()?;
    if kinds.iter().any(|&other| other != kind) {
        return None;
    }
    // More than two arguments are computed from the left (LIB-04).
    let from_the_left = |step: &dyn Fn(String, &String) -> String| {
        let (first, rest) = names.split_first().expect("there is a first argument");
        rest.iter().fold(first.clone(), step)
    };
    let infix = |sign: &str| from_the_left(&|so_far, next| format!("({so_far} {sign} {next})"));
    let rounded =
        |sign: &str| from_the_left(&|so_far, next| format!("rounded({so_far} {sign} {next})"));
    let of_others = |sign: &str| {
        from_the_left(&|so_far, next| format!("rounded({so_far} {sign} other({next}))"))
    };
    let sign = match op {
        Op::Add => "+",
        Op::Subtract => "-",
        Op::Multiply => "*",
        Op::Divide => "/",
        Op::Modulo => "%",
        Op::Less => "<",
        Op::Equal => "==",
        Op::Not => "!",
        Op::Library(head) => return library(head, kind, names),
    };
    let what = match (op, kind, names.len()) {
        (Op::Add | Op::Subtract | Op::Multiply, Kind::Int, 2..) => infix(sign),
        (Op::Add | Op::Multiply, Kind::Float, 2..) => rounded(sign),
        (Op::Subtract | Op::Divide, Kind::Float, 2..) => of_others(sign),
        (Op::Subtract, Kind::Float, 1) => format!("negative({})", names[0]),
        (Op::Subtract, Kind::Int, 1) | (Op::Not, Kind::Bool, 1) => format!("{sign}{}", names[0]),
        (Op::Divide, Kind::Int, 2..) => {
            from_the_left(&|so_far, next| format!("quotient({so_far}, {next})"))
        }
        (Op::Modulo, Kind::Int, 2) => infix(sign),
        (Op::Less, Kind::Int | Kind::Float, 2) | (Op::Equal, _, 2) => {
            return Some((compared(sign, kind, names), Kind::Bool));
        }
        _ => return None,
    };
    Some((What::Computed(what), kind))
}

/// What a comparison of two values says. One that has to do with NaN holds nowhere, and a compiler may take for granted
/// that there is none: so what it says is hidden, and one of two `Float`, which may be the same one: see [`shader`].
fn compared(sign: &str, kind: Kind, names: &[String]) -> What {
    let (a, b) = (&names[0], &names[1]);
    What::Computed(match kind {
        Kind::Float => format!("holds({a} {sign} other({b}))"),
        Kind::Int | Kind::Bool => format!("({a} {sign} {b})"),
    })
}

/// A name of the library over arguments of this type with these names, and the type of its value; none
/// where it does not take them, and for `fract` and `mix`, which are several steps of a kernel.
fn library(head: Head, kind: Kind, names: &[String]) -> Option<(What, Kind)> {
    // The first one where neither is less, and the second one beside NaN (LIB-14, LIB-15).
    let smaller = |a: &str, b: &str| match kind {
        Kind::Float => format!("smaller({a}, {b})"),
        _ => format!("select({a}, {b}, {b} < {a})"),
    };
    let larger = |a: &str, b: &str| match kind {
        Kind::Float => format!("larger({a}, {b})"),
        _ => format!("select({a}, {b}, {a} < {b})"),
    };
    let of_a_float = |rounded: &str| format!("with_sign({rounded}({}), {})", names[0], names[0]);
    let called = |arguments: &str| {
        let name = near::name(head).expect("it has a function");
        format!("{name}({arguments})")
    };
    let sign = match head {
        Head::Greater => ">",
        Head::AtMost => "<=",
        _ => ">=",
    };
    let (text, of) = match (head, kind, names) {
        (Head::And, Kind::Bool, [_, _, ..]) => (names.join(" && "), Kind::Bool),
        (Head::Or, Kind::Bool, [_, _, ..]) => (names.join(" || "), Kind::Bool),
        (Head::Greater | Head::AtMost | Head::AtLeast, Kind::Int | Kind::Float, [_, _]) => {
            return Some((compared(sign, kind, names), Kind::Bool));
        }
        (Head::Min, Kind::Int | Kind::Float, [a, b]) => (smaller(a, b), kind),
        (Head::Max, Kind::Int | Kind::Float, [a, b]) => (larger(a, b), kind),
        // LIB-16.
        (Head::Clamp, Kind::Int | Kind::Float, [a, low, high]) => {
            (smaller(&larger(a, low), high), kind)
        }
        // LIB-09: that of the lowest `Int` is itself, in WGSL too.
        (Head::Abs, Kind::Int, [a]) => (format!("abs({a})"), kind),
        (Head::Abs, Kind::Float, [a]) => (format!("without_sign({a})"), kind),
        (Head::Sqrt, Kind::Float, [a]) => (format!("root({a})"), kind),
        (Head::Floor, Kind::Float, [_]) => (of_a_float("floor"), kind),
        (Head::Ceil, Kind::Float, [_]) => (of_a_float("ceil"), kind),
        (Head::Round, Kind::Float, [_]) => (of_a_float("round"), kind),
        (Head::FloorInt, Kind::Float, [a]) => (format!("whole(floor({a}))"), Kind::Int),
        (Head::CeilInt, Kind::Float, [a]) => (format!("whole(ceil({a}))"), Kind::Int),
        (Head::RoundInt, Kind::Float, [a]) => (format!("whole(round({a}))"), Kind::Int),
        (Head::Int, Kind::Float, [a]) => (format!("whole({a})"), Kind::Int),
        (Head::Float, Kind::Int, [a]) => (format!("of_int({a})"), Kind::Float),
        (
            Head::Sin | Head::Cos | Head::Tan | Head::Asin | Head::Acos | Head::Exp | Head::Log,
            Kind::Float,
            [a],
        ) => (called(a), kind),
        (Head::Atan, Kind::Float, [y]) => (called(&format!("{y}, 1.0")), kind),
        (Head::Atan2 | Head::Pow, Kind::Float, [a, b]) => (called(&format!("{a}, {b}")), kind),
        _ => return None,
    };
    Some((What::Computed(text), of))
}

/// What `hash` gives after one more value of this type (RAND-05, RAND-06). 0.0 and -0.0 are equal and
/// mix alike.
pub(crate) fn hash(before: usize, value: usize, kind: Kind) -> String {
    let (before, value) = (name(before), name(value));
    let word = match kind {
        Kind::Int => format!("bitcast<u32>({value})"),
        Kind::Float => format!("select(bits_of({value}), 0u, {value} == 0.0)"),
        Kind::Bool => format!("u32({value})"),
    };
    format!("bitcast<i32>(pcg(bitcast<u32>({before}) ^ {word}))")
}

/// Whether two values of this type have the same bits, as each NaN has the same (NUM-24).
pub(crate) fn same(a: usize, b: usize, kind: Kind) -> String {
    let (a, b) = (name(a), name(b));
    match kind {
        Kind::Int | Kind::Bool => format!("{a} == {b}"),
        Kind::Float => format!("bits_of({a}) == bits_of({b})"),
    }
}

/// What `hash-float` makes of a hash (RAND-06): 24 bits over 2 to the 24. A `Float` holds both
/// exactly, and what comes out.
pub(crate) fn hash_float(hash: usize) -> String {
    let hash = name(hash);
    format!("rounded(f32(bitcast<u32>({hash}) >> 8u) / 16777216.0)")
}

/// The noise at a place, with a seed (MATH-30).
pub(crate) fn noise(at: &[usize], seed: usize) -> String {
    let arguments: Vec<String> = at.iter().chain([&seed]).map(|&k| name(k)).collect();
    format!("noise{}({})", at.len(), arguments.join(", "))
}

/// A number rounded to binary16 (RASTER-50).
fn half(value: usize) -> String {
    format!("half({})", name(value))
}

/// What the names of the library call. A whole number that a `Float` is rounded to has the sign of
/// that, also where it is 0, which WGSL leaves open (LIB-21, LIB-22). The root of a number below 0 is
/// NaN, which WGSL leaves open too; -0.0 is its own root. A `Float` beyond the range of an `Int`
/// gives the nearer bound (LIB-25), where naga takes the largest `Float` in the range.
///
/// To binary16 a number is rounded in its bits. From 2 to the -14 on, 13 of its 23 digits go; below that it is
/// so many times 2 to the -24, which it is multiplied with, since WGSL lets a division be off by a little.
/// At a tie the last digit that stays becomes even. What is beyond 65504 is no
/// finite number.
///
/// The sign of a `Float` is turned and taken away in its bits, not by `-x` and `abs(x)`: the compiler
/// of Windows makes a mark at an operand of those, sets it also where its own bytecode allows none, and
/// then gives up with an internal error, as at `(round (- 1.0))`.
const LIBRARY: &str = "
fn pcg(word: u32) -> u32 {
  let s = word * 747796405u + 2891336453u;
  let t = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return (t >> 22u) ^ t;
}
fn negative(x: f32) -> f32 { return bitcast<f32>(bitcast<u32>(x) ^ (0x80000000u | nothing)); }
fn without_sign(x: f32) -> f32 { return bitcast<f32>(bitcast<u32>(x) & 0x7fffffffu); }
fn with_sign(x: f32, like: f32) -> f32 {
  let sign = bitcast<u32>(like) & 0x80000000u;
  return bitcast<f32>(((bitcast<u32>(x) & 0x7fffffffu) | sign) ^ nothing);
}
fn root(x: f32) -> f32 {
  let bits = bitcast<u32>(x);
  let found = select(bitcast<u32>(sqrt(x)), 0x7fc00000u, bits > 0x80000000u);
  return bitcast<f32>(select(found, bits, x == 0.0) ^ nothing);
}
fn whole(x: f32) -> i32 {
  let below = select(i32(x), 2147483647, x >= 2147483648.0);
  let found = select(below, -2147483647 - 1, x <= -2147483648.0);
  return select(found, 0, is_none(x));
}
fn smaller(a: f32, b: f32) -> f32 { return select(a, b, holds(b < other(a)) || is_none(a)); }
fn larger(a: f32, b: f32) -> f32 { return select(a, b, holds(a < other(b)) || is_none(a)); }
";

/// A number rounded to binary16: see [`LIBRARY`].
pub(crate) const HALF: &str = "
fn half(x: f32) -> f32 {
  let bits = bitcast<u32>(x) & 0x7fffffffu;
  let shorter = (bits + 0xfffu + ((bits >> 13u) & 1u)) & 0xffffe000u;
  let digits = (bits & 0x7fffffu) | 0x800000u;
  let gone = 126u - clamp(bits >> 23u, 101u, 112u);
  let parts = (digits + (1u << (gone - 1u)) - 1u + ((digits >> gone) & 1u)) >> gone;
  let small = bitcast<u32>(f32(parts) * 5.9604644775390625e-8);
  let found = select(small, shorter, bits >= 0x38800000u);
  let held = select(found, 0x7f800000u, found > 0x477fe000u);
  let given = select(held, 0x7fc00000u, bits > 0x7f800000u);
  return bitcast<f32>((given | (bitcast<u32>(x) & 0x80000000u)) ^ nothing);
}
";

/// The bits of the number that the last 16 bits of a word are in binary16, and those of the number of binary16 that is nearest
/// to one with these bits, at a tie of the one with an even last digit (as `half` rounds). Infinity stays, and each NaN
/// keeps its first digits.
pub(crate) const HALVES: &str = "
fn widened(half: u32) -> u32 {
  let size = half & 0x7fffu;
  let small = bitcast<u32>(f32(size) * 5.9604644775390625e-8);
  let finite = select(small, (size << 13u) + 0x38000000u, size >= 0x400u);
  let found = select(finite, (size << 13u) | 0x7f800000u, size >= 0x7c00u);
  return found | ((half & 0x8000u) << 16u);
}
fn narrowed(number: u32) -> u32 {
  let bits = number & 0x7fffffffu;
  let shorter = (bits + 0xfffu + ((bits >> 13u) & 1u)) >> 13u;
  let digits = (bits & 0x7fffffu) | 0x800000u;
  let gone = 126u - clamp(bits >> 23u, 101u, 112u);
  let small = (digits + (1u << (gone - 1u)) - 1u + ((digits >> gone) & 1u)) >> gone;
  let finite = select(small, shorter - 0x1c000u, bits >= 0x38800000u);
  let held = select(finite, 0x7c00u, shorter > 0x23bffu);
  let found = select(held, 0x7e00u | ((bits >> 13u) & 0x3ffu), bits > 0x7f800000u);
  return found | ((number >> 16u) & 0x8000u);
}
fn is_one_beyond(two: u32) -> bool {
  return (two & 0x7c00u) == 0x7c00u || (two & 0x7c000000u) == 0x7c000000u;
}
";

/// How a shader widens the two numbers of a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Widens {
    /// With the function of WGSL, which many devices compute in one step.
    AtOnce,
    /// With [`HALVES`]: WGSL lets a device take the smallest numbers as zero in its own, and what it makes of NaN and infinity
    /// is open. So whoever gives something else there computes it so ([`crate::trial`]).
    InSteps,
}

impl Widens {
    /// What a kernel calls for the bits of the number in the lower half of a word, and in the upper one.
    pub(crate) fn text(self) -> &'static str {
        match self {
            Widens::AtOnce => {
                "
fn low_half(word: u32) -> u32 { return bitcast<u32>(unpack2x16float(word).x); }
fn high_half(word: u32) -> u32 { return bitcast<u32>(unpack2x16float(word).y); }
"
            }
            Widens::InSteps => {
                "
fn low_half(word: u32) -> u32 { return widened(word & 0xffffu); }
fn high_half(word: u32) -> u32 { return widened(word >> 16u); }
"
            }
        }
    }
}

/// So many buffers of a shader for rasters, behind those that each has ([`BUFFERS`]).
pub(crate) fn buffers_for_rasters(own: usize) -> String {
    let buffer = |place| {
        let name = own::name(place);
        let binding = OF_EACH + place;
        format!("@group(0) @binding({binding}) var<storage, read> {name}: array<u32>;\n")
    };
    (0..own).map(buffer).collect()
}

/// The buffers of every shader, and how a step is kept as it stands: see [`shader`].
pub(crate) const BUFFERS: &str = "@group(0) @binding(0) var<storage, read> given: array<u32>;
@group(0) @binding(1) var<storage, read_write> result: array<u32>;
@group(0) @binding(2) var<storage, read_write> said: array<atomic<u32>>;

var<private> nothing: u32;
var<private> zero: u32;

fn rounded(x: f32) -> f32 { return bitcast<f32>(bitcast<u32>(x) ^ nothing); }
fn beyond(x: f32) -> bool { return (bitcast<u32>(x) & 0x7f800000u) == 0x7f800000u; }
fn is_none(x: f32) -> bool { return (bitcast<u32>(x) & 0x7fffffffu) > 0x7f800000u; }
fn none() -> f32 { return bitcast<f32>(0x7fc00000u ^ nothing); }
fn bits_of(x: f32) -> u32 { return select(bitcast<u32>(x), 0x7fc00000u, is_none(x)); }
";

/// What the operators over a `Float` or an `Int` call beside [`LIBRARY`]: see [`shader`].
const OPERATORS: &str = "
fn other(x: f32) -> f32 { return bitcast<f32>(bitcast<u32>(x) ^ zero); }
fn holds(x: bool) -> bool { return (u32(x) ^ nothing) != 0u; }
fn of_int(x: i32) -> f32 { return rounded(f32(bitcast<i32>(bitcast<u32>(x) ^ nothing))); }
fn quotient(a: i32, b: i32) -> i32 { return select(a / b, 0, b == 0); }
";

/// The shader that draws a [`fugator::drawing::Sheet`] onto the fields of such a drawing. Its results are the parts of all
/// fields, of the first part those of all texels, and so on, and then a depth where the target has some. The kernel of
/// `:fragment` gives the value of a shape in a texel, where there is one ([`Kernel::of_a_fragment`]). It has so many buffers of
/// its own for rasters: the first two for what the target holds before and for the last picture.
pub(crate) fn drawing(
    drawing: &Draws,
    fragment: Option<(&Kernel, &[Option<Takes>])>,
    own: usize,
    widens: Widens,
) -> Shader {
    let exact = [include_str!("steps.wgsl"), include_str!("exact.wgsl")].concat();
    let shader = include_str!("draw.wgsl");
    let fields = &drawing.fields[..];
    // What it does not need its compiler does not have to read, which takes some of them seconds.
    let has_depths = drawing.has_depths;
    let [of_triangles, of_texts] = [Are::Triangles, Are::Texts].map(|of| drawing.are == of);
    let in_planes = of_triangles || of_texts;
    let needs_places = drawing.needs_the_place;
    let places = places(fields);
    let value = match fragment {
        Some((kernel, takes)) => of_a_fragment(&places, kernel, takes),
        None => WITHOUT_A_FRAGMENT.to_string(),
    };
    let count = |is_it: fn(&Mixes) -> bool| fields.iter().filter(|field| is_it(field)).count();
    let colors = count(|field| *field == Mixes::AsAColor);
    let lasts = count(|field| matches!(field, Mixes::Never(..)));
    let numbers = fields.len() - lasts;
    let parts: usize = fields.iter().map(|field| field.parts()).sum();
    let planes = parts - 2 * colors;
    // The middle of a texel asks for a probe of its own (DRAW-44).
    let probes = if lasts > 0 { 17 } else { 16 };
    let all = (1 << probes) - 1;
    let [some_numbers, some_lasts] = [numbers, lasts].map(|many| many.max(1));
    let of_the_target = of_the_target(&places);
    let buffers = buffers_for_rasters(own);
    let widens = widens.text();
    let text = format!(
        "{BUFFERS}{buffers}
var<private> values: u32;
var<private> rasters: u32;
const TILE = {TILE}u;
const HAS_DEPTHS = {has_depths};
const OF_TRIANGLES = {of_triangles};
const OF_TEXTS = {of_texts};
const IN_PLANES = {in_planes};
const NEEDS_PLACES = {needs_places};
const PROBES = {probes}u;
const ALL = {all:#x}u;
const PARTS = {parts}u;
const PLANES = {planes}u;
const COLORS = {colors}u;
const NUMBERS = {numbers}u;
const SOME_NUMBERS = {some_numbers}u;
const SOME_LASTS = {some_lasts}u;
{HALF}{HALVES}{widens}{exact}{shader}{of_the_target}{value}"
    );
    Shader::new(text, own)
}

/// One of the shaders that make the parts of triangles and the lists of the tiles from the corners of these ([`crate::corners`]):
/// that function of `corners.wgsl` or `order.wgsl`, which gets the number of its lane.
pub(crate) fn stage(name: &str) -> Shader {
    let text = match name {
        "look" | "spread" => [include_str!("steps.wgsl"), include_str!("corners.wgsl")].concat(),
        _ => include_str!("order.wgsl").to_string(),
    };
    format!(
        "{BUFFERS}
const TILE = {TILE}u;
const OF_A_PART = {OF_A_TRIANGLE}u;
{text}
@compute @workgroup_size({OF_A_STAGE})
fn compute(
  @builtin(workgroup_id) group: vec3u,
  @builtin(num_workgroups) groups: vec3u,
  @builtin(local_invocation_index) local: u32,
) {{
  nothing = given[0];
  zero = given[1];
  {name}((group.x + group.y * groups.x) * {OF_A_STAGE}u + local);
}}
"
    )
    .into()
}

/// Where the shader keeps a field of a target: first the colours, then the others that mix, and apart from these those that
/// do not.
struct Place {
    mixes: Mixes,
    /// Its number among those of its sort, and that of its first part among the parts of all fields.
    number: usize,
    first: usize,
}

impl Place {
    /// What the shader calls it, where these names begin a value that mixes and one that does not.
    fn named(&self, [mixing, last]: [&str; 2]) -> String {
        let name = match self.mixes {
            Mixes::Never(..) => last,
            _ => mixing,
        };
        format!("{name}[{}]", self.number)
    }

    /// Four parts for the shader from what this gives for each of the field.
    fn four(&self, part: impl Fn(usize) -> String) -> String {
        let (name, nothing) = match self.mixes {
            Mixes::Never(..) => ("vec4u", "0u"),
            _ => ("vec4f", "0.0"),
        };
        let parts = (0..4).map(|n| match n < self.mixes.parts() {
            true => part(self.first + n),
            false => nothing.to_string(),
        });
        format!("{name}({})", parts.collect::<Vec<_>>().join(", "))
    }
}

fn places(fields: &[Mixes]) -> Vec<Place> {
    let colors = fields.iter().filter(|&&field| field == Mixes::AsAColor);
    let mut next = [0, colors.count(), 0];
    let mut first = 0;
    let places = fields.iter().map(|&mixes| {
        let next = &mut next[match mixes {
            Mixes::AsAColor => 0,
            Mixes::AsNumbers(_) => 1,
            Mixes::Never(..) => 2,
        }];
        let place = Place {
            mixes,
            number: *next,
            first,
        };
        *next += 1;
        first += mixes.parts();
        place
    });
    places.collect()
}

/// What reads the texels of a target before and writes them afterwards.
fn of_the_target(places: &[Place]) -> String {
    let (mut before, mut after) = (String::new(), String::new());
    let mut plane = 0;
    for place in places {
        let held = place.named(["all", "last"]);
        let parts = place.four(|part| match place.mixes {
            Mixes::AsAColor => {
                let half = (part - place.first) % 2;
                format!("half_before({part}u, lane, {}u)", 16 * half)
            }
            Mixes::AsNumbers(_) => format!("number_before({part}u, lane)"),
            Mixes::Never(..) => format!("before({part}u, lane)"),
        });
        before += &format!("  {held} = {parts};\n");
        let value = match place.mixes {
            Mixes::AsAColor | Mixes::AsNumbers(_) => format!("mean({}u)", place.number),
            Mixes::Never(..) => held,
        };
        let name = format!("of_{}", place.first);
        after += &format!("  let {name} = {value};\n");
        let words: Vec<String> = match place.mixes {
            Mixes::AsAColor => ["xy", "zw"]
                .map(|two| format!("two_of_a_color({name}.{two})"))
                .to_vec(),
            Mixes::AsNumbers(parts) => (0..parts)
                .map(|n| format!("number_after({name}[{n}])"))
                .collect(),
            Mixes::Never(parts, _) => (0..parts).map(|n| format!("{name}[{n}]")).collect(),
        };
        for word in words {
            after += &format!("  result[{plane}u * lanes + lane] = {word};\n");
            plane += 1;
        }
    }
    format!(
        "
fn look_at_the_target(lane: u32) {{
{before}}}

fn give(lane: u32, lanes: u32) {{
{after}}}
"
    )
}

/// The colour of a part of a shape in a texel (DRAW-39, DRAW-69).
const WITHOUT_A_FRAGMENT: &str = "
fn find_value(entry: Entry, texel: vec2u, middle: vec3f) {
  if !OF_TRIANGLES {
    value[0] = any_point_of(entry, middle).color;
    return;
  }
  let shares = shares_of(entry.part, texel);
  let at = entry.part + 16u;
  value[0] = from_corners(shares, color_at(at), color_at(at + 4u), color_at(at + 8u));
}
";

/// What stands for the texel of a raster in a texel that a shape covers.
pub(crate) fn taken(raster: usize, takes: Takes) -> What {
    let begins = in_the_table(raster, None, 0);
    match takes {
        Takes::Between => What::Computed(format!("product(shares, three({begins} + first))")),
        Takes::First => What::Word(format!("given[{begins} + first]")),
        Takes::Element => What::Word(format!("given[{begins} + element]")),
        Takes::Point(part @ ..4) => What::Computed(format!("there.color[{part}]")),
        Takes::Point(4) => What::Computed("there.share".to_string()),
        Takes::Point(part) => What::Computed(format!("there.normal[{}]", part - 5)),
    }
}

/// The value of `:fragment` for a part of a shape in a texel.
fn of_a_fragment(places: &[Place], kernel: &Kernel, takes: &[Option<Takes>]) -> String {
    let has = |of: fn(&Takes) -> bool| takes.iter().flatten().any(of);
    let mut before = String::new();
    if has(|of| matches!(of, Takes::Between | Takes::First)) {
        before += "  let first = given[entry.part + 16u];\n";
    }
    if has(|of| *of == Takes::Between) {
        before += "  let shares = shares_of(entry.part, texel);\n";
    }
    if has(|of| matches!(of, Takes::Point(_))) {
        before += "  let there = any_point_of(entry, middle);\n";
    }
    if has(|of| *of == Takes::Element) {
        before += "  let element = element_of(entry.part);\n";
    }
    let same = |n| format!("given[values + {n}u]");
    let Written {
        functions, body, ..
    } = written(kernel, &same, &|_| unreachable!("it has no inputs"));
    let results = kernel.results().into_iter().map(|(result, kind)| {
        let Gives::Of(k) = result else {
            unreachable!("it has no notes")
        };
        match kind {
            Kind::Float => format!("finite(bitcast<u32>({}))", name(k)),
            Kind::Int => format!("bitcast<u32>({})", name(k)),
            Kind::Bool => format!("u32({})", name(k)),
        }
    });
    let results: Vec<String> = results.collect();
    let mut end = String::new();
    for place in places {
        let value = place.named(["value", "last_value"]);
        end += &format!(
            "  {value} = {};\n",
            place.four(|part| results[part].clone())
        );
    }
    format!(
        "{OPERATORS}{functions}
fn find_value(entry: Entry, texel: vec2u, middle: vec3f) {{
{before}{body}{end}}}
"
    )
}

/// A shader that computes the kernel for every lane. One buffer holds first two 0, then the values
/// that are the same in every lane, those of a raster its three sides before them, and behind them
/// the inputs, all lanes of the first, then all of the second. So lie the results in the other one. The inputs of a raster are rasters of
/// their own sizes; the table of them comes before their texels.
///
/// WGSL divides an `Int` by zero too, and gives the divided number; the CPU gives 0 (NUM-15). Its
/// remainder there is 0, as on the CPU.
///
/// WGSL lets a compiler reorder steps over `Float` and draw them together, and compilers do: they
/// make `a` of `(a - b) + b`, which rounds twice on the CPU. So the value of every step that rounds
/// goes through `rounded`. That changes no bit, since `nothing` is 0, but only the buffer says so,
/// which no compiler of a shader sees. A literal is hidden too: Mesa makes `0.0` of `x * 0.0`,
/// where the CPU gives `-0.0` for a negative `x`. So does the zero that is read outside a raster. A
/// number of the dispatch that is always 0 does not hide it: with that, Windows still did so. And
/// Windows makes 1 of `x / x`, also where `x` is 0; so what is divided by goes through `other`,
/// after which nothing says that the two are the same.
///
/// Two numbers hidden in the same way are not hidden from each other: Mesa takes the `^ nothing`
/// out of both branches of a `select`, and where 0.0 and 1.0 or -1.0 are left, it takes a zero of
/// either sign for the other. So a literal is hidden by `+` and not by `^`, a literal zero in a way of
/// its own, and an `Int` before it becomes a `Float`, as in `(float 1)`. And no number may meet the
/// same `^` twice, which would undo it: a literal hidden by `^ zero` came out of `other` in the open,
/// and Windows made one division of the two in `(/ x 3.0 7.0)`.
///
/// NaN and infinity are numbers like others (NUM-22), but WGSL lets a compiler take for granted that there is none. A step
/// over one that nobody can tell from its text goes the way of the hardware, which is that of the norm, and `Gpu` asks each
/// device for that before it uses it. So what would show such a compiler something is hidden: a number that is taken from
/// itself or compared with itself goes through `other`, and what a comparison says through `holds`, else a compiler makes
/// `a >= b` of `!(a < b)` and the smaller one of the two of a `select` over it. Which number is NaN, its bits say.
///
/// Of a raster a third buffer says first whether a number that a texel gives is not finite, and then of each mark that the
/// kernel asks for whether a texel needs it. Each NaN goes out with the same bits (NUM-24).
///
/// So many further buffers are its own for rasters: one that it reads there does not lie behind the table.
pub(crate) fn shader(kernel: &Kernel, same: usize, own: usize, widens: Widens) -> Shader {
    let mut before = String::new();
    if kernel.raster.is_some() {
        before += "  let sides = vec3u(given[2], given[3], given[4]);
  let texel = vec3u(lane % sides.x, lane / sides.x % sides.y, lane / sides.x / sides.y);
";
    }
    let same_before = if kernel.raster.is_some() { 5 } else { 2 };
    let inputs = same_before + same;
    let mut rasters = String::new();
    if !kernel.inputs.is_empty() && kernel.raster.is_some() {
        rasters = format!("\nconst rasters = {inputs}u;\n");
    }
    let same = |n| format!("given[{}]", same_before + n);
    let input = |n| format!("given[{inputs}u + {n}u * lanes + lane]");
    let Written {
        functions,
        mut body,
        needed,
    } = written(kernel, &same, &input);
    let results = kernel.words();
    let mut beyond = Vec::new();
    for (n, word) in results.iter().enumerate() {
        let (result, kind) = match word {
            Word::One(result, kind) => (result, kind),
            Word::Two(two) => {
                let [low, high] = two.map(|k| format!("narrowed(bits_of({}))", name(k)));
                body += &format!("  let two{n} = {low} | ({high} << 16u);\n");
                body += &format!("  result[{n}u * lanes + lane] = two{n};\n");
                beyond.push(format!("is_one_beyond(two{n})"));
                continue;
            }
        };
        let of_step = |k: usize| match kind {
            Kind::Bool => format!("u32({})", name(k)),
            Kind::Int => format!("bitcast<u32>({})", name(k)),
            Kind::Float => format!("bits_of({})", name(k)),
        };
        if let (Gives::Of(k), Kind::Float) = (result, kind) {
            beyond.push(format!("beyond({})", name(*k)));
        }
        let bits = match *result {
            Gives::Of(k) => of_step(k),
            Gives::Needs(mark) => format!("u32({})", needed[&mark]),
            Gives::Where(mark, k) => format!("select(0u, {}, {})", of_step(k), needed[&mark]),
        };
        body += &format!("  result[{n}u * lanes + lane] = {bits};\n");
    }
    if !beyond.is_empty() {
        let beyond = beyond.join(" || ");
        body += &format!("  if {beyond} {{ atomicStore(&said[0], 1u); }}\n");
    }
    for (n, mark) in kernel.asks().iter().enumerate() {
        let needed = &needed[mark];
        body += &format!("  if {needed} {{ atomicStore(&said[{}u], 1u); }}\n", n + 1);
    }
    let results = results.len();
    let buffers = buffers_for_rasters(own);
    let widens = widens.text();
    let text = format!(
        "{BUFFERS}{buffers}{OPERATORS}{functions}{rasters}{HALF}{HALVES}{widens}
@compute @workgroup_size({WORKGROUP})
fn compute(
  @builtin(global_invocation_id) place: vec3u,
  @builtin(num_workgroups) groups: vec3u,
) {{
  nothing = given[0];
  zero = given[1];
  let lane = place.x + place.y * groups.x * {WORKGROUP}u;
  let lanes = arrayLength(&result) / {results}u;
  if lane >= lanes {{ return; }}
{before}{body}}}
"
    );
    Shader::new(text, own)
}

/// The steps of a kernel in WGSL.
struct Written {
    /// What they call.
    functions: String,
    body: String,
    /// For each mark whether a lane needs it.
    needed: BTreeMap<usize, String>,
}

/// Writes them down with the words where a value that is the same in every lane lies, and where an input does.
fn written(
    kernel: &Kernel,
    same: &dyn Fn(usize) -> String,
    input: &dyn Fn(usize) -> String,
) -> Written {
    let mut body = String::new();
    let mut functions = String::from(LIBRARY);
    if kernel.reads {
        functions += READING;
    }
    let raster = kernel.raster.as_ref();
    let watch = raster.map(|of| Watch::of(kernel, of));
    let watch = watch.as_ref();
    for (k, (what, kind)) in kernel.steps.iter().enumerate() {
        if raster.is_some_and(|of| !of.used[k]) {
            continue;
        }
        let word = match what {
            What::Computed(text) => {
                body += &format!("  let {} = {text};\n", name(k));
                continue;
            }
            What::Half(of) => {
                body += &format!("  let {} = {};\n", name(k), half(*of));
                continue;
            }
            What::With(of) => {
                body += &format!("  let {} = {};\n", name(k), name(*of));
                continue;
            }
            What::Same(n) => same(*n),
            What::Input(n) => input(*n),
            What::Word(word) => word.clone(),
            What::Loop(first) => {
                body += &watch.map_or(String::new(), |watch| watch.before(k));
                for (n, &first) in first.iter().enumerate() {
                    body += &format!("  var {} = {};\n", state(k, n), name(first));
                }
                body += "  loop {\n";
                continue;
            }
            What::While(begin, condition) => {
                body += &watch.map_or(String::new(), |watch| watch.in_a_round(*begin, k));
                body += &format!("  if !{} {{ break; }}\n", name(*condition));
                continue;
            }
            What::Next(begin, values) => {
                body += &watch.map_or(String::new(), |watch| watch.in_a_round(*begin, k));
                for (n, &value) in values.iter().enumerate() {
                    body += &format!("  {} = {};\n", state(*begin, n), name(value));
                }
                body += "  }\n";
                continue;
            }
            What::Mark => {
                body += &format!("  let {} = true;\n", name(k));
                continue;
            }
            What::Give(..) => continue,
        };
        let value = match kind {
            Kind::Int => format!("bitcast<i32>({word})"),
            Kind::Float => format!("bitcast<f32>({word})"),
            Kind::Bool => format!("{word} != 0u"),
        };
        body += &format!("  let {} = {value};\n", name(k));
    }
    functions += &near::called(&body);
    let (end, needed) = watch.map_or_else(Default::default, Watch::at_the_end);
    body += &end;
    Written {
        functions,
        body,
        needed,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// `:fragment` may call whatever a kernel calls, beside all that a drawing needs: no name may stand for two things there.
    #[test]
    fn no_name_stands_for_two_things() {
        let all = near::called(" sine( arcsine( exponential( noise3(");
        let texts = [
            BUFFERS,
            HALF,
            HALVES,
            Widens::AtOnce.text(),
            include_str!("steps.wgsl"),
            include_str!("exact.wgsl"),
            include_str!("draw.wgsl"),
            OPERATORS,
            READING,
            LIBRARY,
            &all,
        ];
        let mut names = HashSet::new();
        for line in texts.iter().flat_map(|text| text.lines()) {
            let begins = ["fn ", "const ", "struct ", "var<private> "];
            let named = begins.iter().find_map(|begin| line.strip_prefix(begin));
            let is_in_it = |c: char| c.is_ascii_alphanumeric() || c == '_';
            let Some(name) = named.and_then(|rest| rest.split(|c| !is_in_it(c)).next()) else {
                continue;
            };
            assert!(names.insert(name), "{name}");
        }
        let there = [
            "sine",
            "arcsine",
            "exponential",
            "noise3",
            "point_of",
            "ratios",
            "pcg",
        ];
        assert!(there.iter().all(|name| names.contains(name)), "{names:?}");
    }
}
