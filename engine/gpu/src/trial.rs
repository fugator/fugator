//! A program that a GPU computes before any other, with NaN and the infinities in it.
//!
//! They are numbers like others (`98-finite`), but WGSL lets a compiler of shaders take it that none ever comes. The shaders
//! here hide from it where one could (`wgsl.rs`), and whether that is enough a driver shows only by what it gives. One that
//! gives something else than the CPU computes no program.

use fugator::{Outcome, Program, Recording, Texels, Value, run, run_on};

use crate::gpu::Gpu;

/// The numbers that `x` and `y` are.
const NUMBERS: [&str; 8] = [
    "1.0",
    "-2.0",
    "0.0",
    "-0.0",
    "(/ 1.0 0.0)",
    "(/ -1.0 0.0)",
    "(/ 0.0 0.0)",
    // Twice this is infinite.
    "300000000000000000000000000000000000000.0",
];

/// What is asked of every two of them. The first one stands at the end of a chain of `if`.
const ASKED: [&str; 18] = [
    "(+ x y)",
    "(- x y)",
    "(* x y)",
    "(/ x y)",
    "(- x)",
    "(abs x)",
    "(min x y)",
    "(max x y)",
    "(clamp x y 1.0)",
    "(sqrt x)",
    "(floor x)",
    "(round x)",
    "(if (< x y) 1.0 0.0)",
    "(if (<= x y) 1.0 0.0)",
    "(if (= x y) 1.0 0.0)",
    "(if (is-nan x) 1.0 0.0)",
    "(if (finite? x) 1.0 0.0)",
    "(if (< (- x y) 1.0) x y)",
];

/// Why programs cannot be computed there, if so.
pub(crate) fn tried(gpu: &mut Gpu) -> Result<(), String> {
    let side = NUMBERS.len();
    let numbered = ASKED.iter().enumerate().skip(1);
    let asked = numbered.fold(ASKED[0].to_string(), |others, (k, asked)| {
        format!("(if (= p.px.z {k}) {asked} {others})")
    });
    // The cell `s` takes no number that is not finite. Another shader sees which ones are, and the second tick shows it.
    let text = format!(
        "(let [xs (bounded [{numbers}] {side})
               r (generate (vox {side} {side} {}) (fn [p]
                   (let [x (or-else (at (bounded xs {side}) p.px.x) 0.0) y (or-else (at (bounded xs {side}) p.px.y) 0.0)]
                     {asked})))
               s (+ (* 0.5 (prev s r)) (if (= (prev t 0) 0) r (fill (size-of r) 1.0)))
               t (+ (prev t 0) 1)]
           s)",
        ASKED.len(),
        numbers = NUMBERS.join(" "),
    );
    let (program, recording) = (Program::new(&text), Recording::ticks(2));
    let due = given(run(&program, &recording)).expect("the CPU computes it");
    let given = given(run_on(&program, &recording, gpu))?;
    let both = due.iter().zip(&given).enumerate();
    let mut others = both.filter(|(_, (due, given))| !are_alike(**due, **given));
    match others.next() {
        None => Ok(()),
        Some((at, (due, given))) => {
            let [x, y] = [at % side, at / side % side].map(|k| NUMBERS[k]);
            let asked = at / (side * side);
            let of = match asked < ASKED.len() {
                true => "with",
                false => "with what a cell keeps of",
            };
            let asked = ASKED[asked % ASKED.len()];
            Err(format!(
                "it computes otherwise with numbers that are not finite: {of} {asked}, where x is {x} and y is {y}, it \
                 comes to {given} and the CPU to {due}"
            ))
        }
    }
}

/// The texels of all ticks.
fn given(outcome: Outcome) -> Result<Vec<f32>, String> {
    let ticks = match outcome {
        Outcome::Values { ticks, .. } => ticks,
        Outcome::Stop { reason, .. } => return Err(format!("it stops for {reason}")),
        other => unreachable!("{other:?}"),
    };
    let texels = ticks.into_iter().map(|tick| match tick.value {
        Some(Value::Raster {
            texels: Texels::Float(texels),
            ..
        }) => texels,
        other => unreachable!("{other:?}"),
    });
    Ok(texels.flatten().collect())
}

/// Whether they are both finite and near, or the same one of the others: how near finite ones have to be (AN-03) is not
/// asked here.
fn are_alike(a: f32, b: f32) -> bool {
    match a.is_finite() && b.is_finite() {
        true => (a - b).abs() <= 0.001 * (1.0 + a.abs()),
        false => a == b || a.is_nan() && b.is_nan(),
    }
}

/// A driver that takes it that no NaN comes is passed over, and it says where that shows.
#[test]
fn a_gpu_that_knows_no_nan_is_passed_over() {
    let sees = [
        "return (bitcast<u32>(x) & 0x7fffffffu) > 0x7f800000u;",
        // The one that looks after what a cell takes.
        "return (bits & 0x7f800000u) == 0x7f800000u;",
    ];
    for gpu in Gpu::all() {
        let mut gpu = gpu.expect("it has passed the trial");
        for sees in sees {
            gpu.takes_instead(|shader| shader.replace(sees, "return false;"));
            let why = tried(&mut gpu).expect_err("it sees none");
            assert!(why.starts_with("it computes otherwise"), "{why}");
            println!("{}: {why}", gpu.name());
            gpu.takes_instead(str::to_string);
            assert_eq!(tried(&mut gpu), Ok(()));
        }
    }
}
