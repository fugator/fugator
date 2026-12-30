//! A GPU whose divisions and roots are off by as much as WGSL lets them be. That of a card is, but one made of software gives
//! the nearest number, so that beside it no test sees whether a shader counts on that.

#[path = "../../tests/shared/scenes.rs"]
mod scenes;

use fugator::{Outcome, Program, Recording, Size, run_on};

use crate::wgsl::{BUFFERS, WORKGROUP};
use crate::{Compared, Gpu};
use scenes::Dice;

/// What `draw.wgsl` and `exact.wgsl` divide and take the root of, where a texel hangs on it.
const STEPS: [&str; 7] = [
    "all_stay(a / b)",
    "(vec4f(above) / vec4f(below)",
    "(vec4f(left) / vec4f(below))",
    "(vec4f(left) / vec4f(2 * first))",
    "sqrt(vec4f(digits) * vec4f(vec4u(1u) << more))",
    "(-dot(start, way) / ways",
    "dot(nearest, nearest) / dot(middle, middle)",
];

/// By how much each of them is off then: by three last digits, where WGSL allows two and a half.
const BY: [&str; 2] = ["1.0000003", "0.9999997"];

fn off_by(by: &str, shader: &str) -> String {
    STEPS.iter().fold(shader.to_string(), |shader, step| {
        shader.replace(step, &format!("{step} * {by}"))
    })
}

fn made_of_software() -> Option<Gpu> {
    let gpus = Gpu::all().into_iter().filter_map(Result::ok);
    // Any other one is off by itself.
    gpus.into_iter().find(Gpu::is_software)
}

/// GPU-90, GPU-91, DRAW-47, DRAW-53, DRAW-66: which probes a stroke covers, how deep a shape is and which place of a centre
/// line is the nearest hangs on no last digit of a quotient or a root.
#[test]
fn a_quotient_that_is_off_turns_no_probe() {
    let some = [
        Dice::colors,
        Dice::scene,
        Dice::deep,
        Dice::closed_net,
        Dice::floor,
        Dice::level,
        Dice::groups,
        Dice::tiny,
        Dice::crowd,
        Dice::texts,
    ];
    let scenes = some
        .iter()
        .flat_map(|of| (1..=12).map(|seed| of(&mut Dice::new(seed))));
    let scenes = scenes.chain((1..=12).map(|seed| Dice::new(seed).moving(false)));
    // Of a hundred of these about one has a probe that a last digit would turn.
    let scenes = scenes.chain((1..=400).map(|seed| Dice::new(seed).rims()));
    // A sine may have another last digit without that.
    let scenes: Vec<_> = scenes.filter(|(text, _)| !text.contains("(sin ")).collect();
    let Some(gpu) = made_of_software() else {
        return;
    };
    let shaders = [
        include_str!("draw.wgsl"),
        include_str!("steps.wgsl"),
        include_str!("exact.wgsl"),
    ];
    let shaders = shaders.concat();
    assert!(STEPS.iter().all(|step| shaders.contains(step)));
    let mut compared = Compared::on(gpu);
    // How many of them have a drawing that the GPU leaves to the CPU, as some that are tiny.
    let draw = |compared: &mut Compared| {
        let before = compared.drawn.refused;
        for (text, [width, height]) in &scenes {
            let size = Size::Of(*width, *height);
            let outcome = run_on(&Program { text, size }, &Recording::ticks(1), compared);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{outcome:?}\n{text}"
            );
            let drawn = compared.drawn;
            let others = [drawn.near_an_edge, drawn.rounded, drawn.other];
            assert_eq!(others, [0; 3], "{text}");
        }
        compared.drawn.refused - before
    };
    let refused = draw(&mut compared);
    assert!(refused <= 12, "{refused}");
    assert!(compared.drawn.with_corners > 0);
    for by in BY {
        let gpu = compared.gpu_mut();
        gpu.takes_instead(|shader| off_by(by, shader));
        assert_eq!(draw(&mut compared), refused);
    }
}

/// Pairs of numbers from 2²³ to 2²⁴ whose quotient has something left behind its last digit that is hardly more than nothing,
/// than half of that digit or than all of it, or hardly less.
fn quotients() -> Vec<[u32; 2]> {
    let mut pairs = Vec::new();
    for n in 0..4000u64 {
        let under = (1 << 23) + (n * n * 2099 + 7 * n) % (1 << 22) * 2 + 1;
        // Half of 2²⁴ + 1 is the number by which 2 is 1 here, and so on: what gives 1 with 2²⁴.
        let half = under.div_ceil(2);
        let one = (0..24).fold(1, |one, _| one * half % under);
        for left in [0, 1, 2, 3, under / 2 - 1, under / 2, under / 2 + 1] {
            for left in [left, under - left] {
                let over = left % under * one % under;
                if over >= 1 << 23 {
                    pairs.push([over as u32, under as u32]);
                }
            }
        }
    }
    pairs
}

/// Numbers whose root has as little left, or as much, whether their power is even or odd.
fn squares() -> Vec<u32> {
    let near = |of: u64| (0..12).contains(&of);
    let hard = |digits: &u64| {
        [23, 24].into_iter().any(|more| {
            let square = digits << more;
            let root = square.isqrt();
            let left = square - root * root;
            near(left) || near(2 * root - left) || near(left.abs_diff(root))
        })
    };
    let all = (1u64 << 23..1 << 24).filter(hard);
    all.map(|digits| digits as u32).collect()
}

/// ADR-0094: the quotients and the roots themselves, where a last digit that is off turns one most easily.
#[test]
fn a_quotient_and_a_root_are_the_nearest_numbers() {
    let Some(mut gpu) = made_of_software() else {
        return;
    };
    let steps = include_str!("steps.wgsl");
    let lanes = |of: &str| {
        format!(
            "{BUFFERS}{steps}
@compute @workgroup_size({WORKGROUP})
fn compute(@builtin(global_invocation_id) id: vec3u) {{
  nothing = given[0];
  zero = given[1];
  let at = id.x + id.y * {WORKGROUP}u;
  let n = (arrayLength(&given) - 2u) / 2u;
  if at >= n {{ return; }}
  let a = bitcast<f32>(given[2u + at]);
  let b = bitcast<f32>(given[2u + n + at]);
  result[at] = bitcast<u32>({of});
}}
"
        )
    };
    let [one, two] = [1.0f32, 2.0].map(f32::to_bits);
    let digits = (1 << 23) - 1;
    let pairs = quotients().into_iter().map(|[over, under]| {
        let [a, b] = [over, under].map(|of| f32::from_bits(one | of & digits));
        [a, b, a / b]
    });
    let squares = squares().into_iter().flat_map(|of| {
        [one, two].map(|power| {
            let a = f32::from_bits(power | of & digits);
            [a, 1.0, a.sqrt()]
        })
    });
    let cases: [(_, Vec<[f32; 3]>); 2] = [
        ("ratio(a, b)", pairs.collect()),
        ("square_roots(vec4f(a, b, b, b)).x", squares.collect()),
    ];
    for (of, cases) in cases {
        assert!(cases.len() > 100, "{of}: {}", cases.len());
        let mut given = vec![0, 0];
        given.extend(cases.iter().map(|[a, _, _]| a.to_bits()));
        given.extend(cases.iter().map(|[_, b, _]| b.to_bits()));
        let shader = lanes(of);
        let others = BY.map(|by| off_by(by, &shader));
        for shader in others.into_iter().chain([shader]) {
            let numbers = gpu.numbers(shader.into(), &given, cases.len());
            for ([a, b, due], number) in cases.iter().zip(numbers) {
                assert_eq!(number.to_bits(), due.to_bits(), "{of} of {a:e} and {b:e}");
            }
        }
    }
}
