//! A program that a GPU computes before any other, with NaN and the infinities in it.
//!
//! They are numbers like others (`98-finite`), but WGSL lets a compiler of shaders take it that none ever comes. The shaders
//! here hide from it where one could (`wgsl.rs`), and whether that is enough a driver shows only by what it gives. One that
//! gives something else than the CPU computes no program.

use fugator::kernel::widened;
use fugator::{Outcome, Program, Recording, Texels, Value, run, run_on};

use crate::gpu::Gpu;
use crate::wgsl::{BUFFERS, WORKGROUP, Widens};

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

/// Why programs cannot be computed there, if so. Where the function of WGSL for binary16 gives something else than it should,
/// its shaders go on without it.
pub(crate) fn tried(gpu: &mut Gpu) -> Result<(), String> {
    let side = NUMBERS.len();
    let numbers = NUMBERS.join(" ");
    let lists = format!("xs (bounded [{numbers}] {side})");
    let [x, y] = ["x", "y"].map(|of| format!("(or-else (at (bounded xs {side}) p.px.{of}) 0.0)"));
    let size = format!("(vox {side} {side} {})", ASKED.len());
    let asked = |numbers: &str| {
        let numbered = ASKED.iter().enumerate().skip(1);
        let asked = numbered.fold(ASKED[0].to_string(), |others, (k, asked)| {
            format!("(if (= p.px.z {k}) {asked} {others})")
        });
        format!("(generate {size} (fn [p] (let [{numbers}] {asked})))")
    };
    // The cell `s` takes no number that is not finite. Another shader sees which ones are, and the second tick shows it.
    let text = format!(
        "(let [{lists} r {}
               s (+ (* 0.5 (prev s r)) (if (= (prev t 0) 0) r (fill (size-of r) 1.0)))
               t (+ (prev t 0) 1)]
           s)",
        asked(&format!("x {x} y {y}")),
    );
    computes(gpu, &text, "")?;
    if !knows_the_halves(gpu) {
        gpu.widens = Widens::InSteps;
    }
    // Here they are channels of a colour.
    let text = format!(
        "(let [{lists} c (generate (pixels {side} {side}) (fn [p] (rgba {x} 0.5 0.25 {y})))]
           {})",
        asked("q (texel c (ivec2 p.px.x p.px.y)) x q.r y q.a"),
    );
    computes(gpu, &text, "the channels of a colour in ").or_else(|why| {
        match std::mem::replace(&mut gpu.widens, Widens::InSteps) {
            Widens::AtOnce => computes(gpu, &text, "the channels of a colour in "),
            Widens::InSteps => Err(why),
        }
    })
}

/// Whether the function of WGSL gives the right number for each of binary16, and a NaN for each NaN.
fn knows_the_halves(gpu: &mut Gpu) -> bool {
    let widens = Widens::AtOnce.text();
    // Each is once the first one in a word, and once the second one.
    let text = format!(
        "{BUFFERS}{widens}
@compute @workgroup_size({WORKGROUP})
fn compute(@builtin(global_invocation_id) id: vec3u) {{
  let half = (id.x / 2u) ^ given[0];
  let word = half | ((0xffffu - half) << 16u);
  result[id.x] = select(low_half(word), high_half(word), id.x % 2u == 1u);
}}"
    );
    let given = gpu.words(text.into(), &[0, 0], 1 << 17);
    given.is_ok_and(|given| {
        let (words, _) = given.as_chunks::<2>();
        let mut words = (0..=u16::MAX).zip(words);
        words.all(|(half, two)| {
            let due = [half, !half].map(widened);
            let is_right = |(due, &bits): (&f32, &u32)| {
                due.to_bits() == bits || due.is_nan() && f32::from_bits(bits).is_nan()
            };
            due.iter().zip(two).all(is_right)
        })
    })
}

/// Whether the GPU gives for this program what the CPU gives, or else where it does not.
fn computes(gpu: &mut Gpu, text: &str, of: &str) -> Result<(), String> {
    let side = NUMBERS.len();
    let (program, recording) = (Program::new(text), Recording::ticks(2));
    let due = given(run(&program, &recording)).expect("the CPU computes it");
    let given = given(run_on(&program, &recording, gpu))?;
    let both = due.iter().zip(&given).enumerate();
    let mut others = both.filter(|(_, (due, given))| !are_alike(**due, **given));
    match others.next() {
        None => Ok(()),
        Some((at, (due, given))) => {
            let [x, y] = [at % side, at / side % side].map(|k| NUMBERS[k]);
            let asked = at / (side * side);
            let with = match asked < ASKED.len() || !of.is_empty() {
                true => "with",
                false => "with what a cell keeps of",
            };
            let asked = ASKED[asked % ASKED.len()];
            Err(format!(
                "it computes otherwise with numbers that are not finite: {with} {of}{asked}, where x is {x} and y is {y}, it \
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

/// RASTER-50, GPU-09: a driver whose function for binary16 takes the smallest numbers as zero, or knows no NaN or infinity there,
/// computes without it, and all is right again.
#[test]
fn a_gpu_whose_function_is_wrong_computes_without_it() {
    let calls = "unpack2x16float(word)";
    let wrong = [
        "vec2f(0.0, unpack2x16float(word).y) + vec2f(unpack2x16float(word).x, 0.0) * f32((word & 0x7c00u) != 0u)",
        "min(unpack2x16float(word), vec2f(65504.0))",
        "unpack2x16float(word).yx",
    ];
    for gpu in Gpu::all() {
        let mut gpu = gpu.expect("it has passed the trial");
        println!("{} widens {:?}", gpu.name(), gpu.widens);
        for wrong in wrong {
            gpu.widens = Widens::AtOnce;
            let by = format!("({wrong})");
            gpu.takes_instead(|shader| shader.replace(calls, &by));
            assert_eq!(tried(&mut gpu), Ok(()));
            assert_eq!(gpu.widens, Widens::InSteps, "{wrong}");
            gpu.takes_instead(str::to_string);
        }
    }
}
