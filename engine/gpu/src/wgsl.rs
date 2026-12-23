//! WGSL for a kernel. What an operator means is the same as on the CPU (GPU-16); where WGSL alone
//! would give another `Int`, the text says what the CPU gives.

use fugator::Op;
use fugator::kernel::{Field, Need, Scalar};

use crate::kernel::{self, Kernel, What};
use crate::lanes::Kind;

/// How many lanes one workgroup computes; the largest number every device allows by default.
pub(crate) const WORKGROUP: usize = 256;

/// The largest side of a raster in which the shader computes the middle of every texel as the CPU
/// does: it divides `2 * texel + 1` by `2 * side`, and a `Float` holds both exactly.
pub(crate) const LARGEST_SIDE: u32 = 1 << 23;

/// The name of the value of a step.
pub(crate) fn name(step: usize) -> String {
    format!("s{step}")
}

/// A value written in the text of the shader, by its bits.
pub(crate) fn literal(value: Scalar) -> (String, Kind) {
    let bits = kernel::bits(value);
    match value {
        Scalar::Int(_) => (format!("bitcast<i32>({bits:#x}u)"), Kind::Int),
        Scalar::Float(_) => (format!("bitcast<f32>({bits:#x}u ^ nothing)"), Kind::Float),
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
    let infix = |sign: &str| {
        What::Computed(from_the_left(&|so_far, next| {
            format!("({so_far} {sign} {next})")
        }))
    };
    let rounded = |sign: &str| {
        What::Rounded(from_the_left(&|so_far, next| {
            format!("rounded({so_far} {sign} {next})")
        }))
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
        Op::Library(_) => return None,
    };
    let what = match (op, kind, names.len()) {
        (Op::Add | Op::Subtract | Op::Multiply, Kind::Int, 2..) => infix(sign),
        (Op::Add | Op::Subtract | Op::Multiply, Kind::Float, 2..) => rounded(sign),
        (Op::Divide, Kind::Float, 2..) => What::Rounded(from_the_left(&|so_far, next| {
            format!("rounded({so_far} / other({next}))")
        })),
        (Op::Subtract, Kind::Int | Kind::Float, 1) | (Op::Not, Kind::Bool, 1) => {
            What::Computed(format!("{sign}{}", names[0]))
        }
        (Op::Divide, Kind::Int, 2..) => What::Computed(from_the_left(&|so_far, next| {
            format!("quotient({so_far}, {next})")
        })),
        (Op::Modulo, Kind::Int, 2) => infix(sign),
        (Op::Less, Kind::Int | Kind::Float, 2) | (Op::Equal, _, 2) => {
            return Some((infix(sign), Kind::Bool));
        }
        _ => return None,
    };
    Some((what, kind))
}

/// A shader that computes the kernel for every lane. One buffer holds first two 0, then the values
/// that are the same in every lane, those of a raster its three sides before them, and behind them
/// the inputs, all lanes of the first, then all of the second.
///
/// WGSL divides an `Int` by zero too, and gives the divided number; the CPU gives 0 (NUM-15). Its
/// remainder there is 0, as on the CPU.
///
/// WGSL lets a compiler reorder steps over `Float` and draw them together, and compilers do: they
/// make `a` of `(a - b) + b`, which rounds twice on the CPU. So the value of every step that rounds
/// goes through `rounded`. That changes no bit, since `nothing` is 0, but only the buffer says so,
/// which no compiler of a shader sees. A literal goes the same way: Mesa makes `0.0` of `x * 0.0`,
/// where the CPU gives `-0.0` for a negative `x`. A number of the dispatch that is always 0 does
/// not hide it: with that, Windows still did so. And Windows makes 1 of `x / x`, also where `x` is
/// 0; so what is divided by goes through `other`, after which nothing says that the two are the
/// same.
///
/// Of a raster it says too whether a number that a texel needs left the finite ones, where the
/// engine stops. WGSL lets a compiler take for granted that none does; the bits that `beyond` reads
/// come out of `rounded`, so it cannot tell which number they are of.
pub(crate) fn shader(kernel: &Kernel, same: usize) -> String {
    let mut body = String::new();
    if kernel.raster.is_some() {
        body += "  let sides = vec3u(given[2], given[3], given[4]);
  let texel = vec3u(lane % sides.x, lane / sides.x % sides.y, lane / sides.x / sides.y);
";
    }
    let same_before = if kernel.raster.is_some() { 5 } else { 2 };
    let inputs = same_before + same;
    let last = kernel.steps.len() - 1;
    for (k, (what, kind)) in kernel.steps.iter().enumerate() {
        if k != last && kernel.raster.as_ref().is_some_and(|of| of[k].is_empty()) {
            continue;
        }
        let word = match what {
            What::Computed(text) | What::Rounded(text) => {
                body += &format!("  let {} = {text};\n", name(k));
                continue;
            }
            What::Same(n) => format!("given[{}]", same_before + n),
            What::Input(n) => format!("given[{inputs}u + {n}u * lanes + lane]"),
        };
        let value = match kind {
            Kind::Int => format!("bitcast<i32>({word})"),
            Kind::Float => format!("bitcast<f32>({word})"),
            Kind::Bool => format!("{word} != 0u"),
        };
        body += &format!("  let {} = {value};\n", name(k));
    }
    let bits = match kernel.result() {
        Some(Kind::Bool) => format!("u32({})", name(last)),
        _ => format!("bitcast<u32>({})", name(last)),
    };
    if let Some(needs) = &kernel.raster {
        body += &watch(kernel, needs);
    }
    format!(
        "@group(0) @binding(0) var<storage, read> given: array<u32>;
@group(0) @binding(1) var<storage, read_write> result: array<u32>;
@group(0) @binding(2) var<storage, read_write> not_finite: atomic<u32>;

var<private> nothing: u32;
var<private> zero: u32;

fn rounded(x: f32) -> f32 {{ return bitcast<f32>(bitcast<u32>(x) ^ nothing); }}
fn other(x: f32) -> f32 {{ return bitcast<f32>(bitcast<u32>(x) ^ zero); }}
fn quotient(a: i32, b: i32) -> i32 {{ return select(a / b, 0, b == 0); }}
fn beyond(x: f32) -> bool {{ return (bitcast<u32>(x) & 0x7f800000u) == 0x7f800000u; }}

@compute @workgroup_size({WORKGROUP})
fn compute(
  @builtin(global_invocation_id) place: vec3u,
  @builtin(num_workgroups) groups: vec3u,
) {{
  nothing = given[0];
  zero = given[1];
  let lane = place.x + place.y * groups.x * {WORKGROUP}u;
  let lanes = arrayLength(&result);
  if lane >= lanes {{ return; }}
{body}  result[lane] = {bits};
}}
"
    )
}

/// WGSL that says so where a step that a texel needs gives a number that is not finite. Which
/// texels need a step says a `Bool` for each (`n` and its number), from the last step on: a branch
/// of an `if` that a texel does not take does not count for it (IF-02).
fn watch(kernel: &Kernel, needs: &[Vec<Need>]) -> String {
    let rounds = |k: usize| matches!(kernel.steps[k].0, What::Rounded(_));
    let last = kernel.steps.len() - 1;
    if !(0..=last).any(|k| rounds(k) && (k == last || !needs[k].is_empty())) {
        return String::new();
    }
    let mut text = String::from("  var left = false;\n");
    // The steps that every texel needs.
    let mut always = vec![false; needs.len()];
    for (k, of) in needs.iter().enumerate().rev() {
        always[k] = k == last || of.iter().any(|n| n.under.is_none() && always[n.by]);
        if of.is_empty() && k != last {
            continue;
        }
        if !always[k] {
            text += &format!("  var n{k} = false;\n");
            for need in of {
                let by = match always[need.by] {
                    true => String::from("true"),
                    false => format!("n{}", need.by),
                };
                let under = match need.under {
                    None => String::new(),
                    Some((condition, true)) => format!(" && {}", name(condition)),
                    Some((condition, false)) => format!(" && !{}", name(condition)),
                };
                text += &format!("  n{k} |= {by}{under};\n");
            }
        }
        if rounds(k) {
            let needed = match always[k] {
                true => String::new(),
                false => format!("n{k} && "),
            };
            text += &format!("  left |= {needed}beyond({});\n", name(k));
        }
    }
    text + "  if left { atomicStore(&not_finite, 1u); }\n"
}
