//! WGSL for a kernel. What an operator means is the same as on the CPU (GPU-16); where WGSL alone
//! would give another `Int`, the text says what the CPU gives.

use crate::kernel::{Kernel, What};
use crate::lanes::Kind;

/// How many lanes one workgroup computes; the largest number every device allows by default.
pub(crate) const WORKGROUP: usize = 256;

/// The name of the value of a step.
pub(crate) fn name(step: usize) -> String {
    format!("s{step}")
}

/// An operator over arguments of these types with these names, and the type of its value; none
/// where it does not take them.
pub(crate) fn operator(head: &str, kinds: &[Kind], names: &[String]) -> Option<(String, Kind)> {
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
    let text = match (head, kind, names.len()) {
        ("+" | "-" | "*", Kind::Int, 2..) => infix(head),
        ("+" | "-" | "*" | "/", Kind::Float, 2..) => rounded(head),
        ("-", Kind::Int | Kind::Float, 1) => format!("-{}", names[0]),
        ("/", Kind::Int, 2..) => {
            from_the_left(&|so_far, next| format!("quotient({so_far}, {next})"))
        }
        ("mod", Kind::Int, 2) => infix("%"),
        ("<", Kind::Int | Kind::Float, 2) => return Some((infix("<"), Kind::Bool)),
        ("=", _, 2) => return Some((infix("=="), Kind::Bool)),
        ("not", Kind::Bool, 1) => format!("!{}", names[0]),
        _ => return None,
    };
    Some((text, kind))
}

/// A shader that computes the kernel for every lane. The inputs lie in one buffer behind each other,
/// all lanes of the first, then all of the second.
///
/// WGSL divides an `Int` by zero too, and gives the divided number; the CPU gives 0 (NUM-15). Its
/// remainder there is 0, as on the CPU.
///
/// WGSL lets a compiler reorder steps over `Float` and draw them together, and compilers do: they
/// make `a` of `(a - b) + b`, which rounds twice on the CPU. So the value of every step that rounds
/// goes through `rounded`. That changes no bit, since `nothing` is 0, but only the call that starts
/// the kernel says so (gpu.rs), where no compiler of a shader sees it.
pub(crate) fn shader(kernel: &Kernel) -> String {
    let mut body = String::new();
    for (k, (what, kind)) in kernel.steps.iter().enumerate() {
        let value = match (what, kind) {
            (What::Computed(text), _) => text.clone(),
            (What::Input(n), Kind::Int) => format!("bitcast<i32>(inputs[{n}u * lanes + lane])"),
            (What::Input(n), Kind::Float) => format!("bitcast<f32>(inputs[{n}u * lanes + lane])"),
            (What::Input(n), Kind::Bool) => format!("inputs[{n}u * lanes + lane] != 0u"),
        };
        body += &format!("  let {} = {value};\n", name(k));
    }
    let last = name(kernel.steps.len() - 1);
    let bits = match kernel.result() {
        Some(Kind::Bool) => format!("u32({last})"),
        _ => format!("bitcast<u32>({last})"),
    };
    format!(
        "@group(0) @binding(0) var<storage, read> inputs: array<u32>;
@group(0) @binding(1) var<storage, read_write> result: array<u32>;

var<private> nothing: u32;

fn rounded(x: f32) -> f32 {{ return bitcast<f32>(bitcast<u32>(x) ^ nothing); }}
fn quotient(a: i32, b: i32) -> i32 {{ return select(a / b, 0, b == 0); }}

@compute @workgroup_size({WORKGROUP})
fn compute(@builtin(global_invocation_id) place: vec3u) {{
  nothing = place.y;
  let lane = place.x;
  let lanes = arrayLength(&result);
  if lane >= lanes {{ return; }}
{body}  result[lane] = {bits};
}}
"
    )
}
