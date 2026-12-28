//! A GPU whose divisions and roots are off by as much as WGSL lets them be. That of a card is, but one made of software gives
//! the nearest number, so that beside it no test sees whether a shader counts on that.

#[path = "../../tests/shared/scenes.rs"]
mod scenes;

use fugator::{Outcome, Program, Recording, Size, run_on};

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
    ];
    let scenes = some
        .iter()
        .flat_map(|of| (1..=12).map(|seed| of(&mut Dice::new(seed))));
    // Of a hundred of these about one has a probe that a last digit would turn.
    let scenes = scenes.chain((1..=400).map(|seed| Dice::new(seed).rims()));
    // A sine may have another last digit without that.
    let scenes: Vec<_> = scenes.filter(|(text, _)| !text.contains("(sin ")).collect();
    let Some(Ok(gpu)) = Gpu::all()
        .into_iter()
        .find(|gpu| gpu.as_ref().is_ok_and(Gpu::is_software))
    else {
        // Any other one is off by itself.
        return;
    };
    let shaders = [include_str!("draw.wgsl"), include_str!("exact.wgsl")].concat();
    assert!(STEPS.iter().all(|step| shaders.contains(step)));
    let mut compared = Compared::on(gpu);
    let draw = |compared: &mut Compared| {
        for (text, [width, height]) in &scenes {
            let size = Size::Of(*width, *height);
            let outcome = run_on(&Program { text, size }, &Recording::ticks(1), compared);
            assert!(
                matches!(outcome, Outcome::Values { .. }),
                "{outcome:?}\n{text}"
            );
            let drawn = compared.drawn;
            let others = [
                drawn.refused,
                drawn.near_an_edge,
                drawn.rounded,
                drawn.other,
            ];
            assert_eq!(others, [0; 4], "{text}");
        }
    };
    draw(&mut compared);
    // By three last digits, where WGSL allows two and a half.
    for by in ["1.0000003", "0.9999997"] {
        compared.gpu_mut().takes_instead(|shader| {
            STEPS.iter().fold(shader.to_string(), |shader, step| {
                shader.replace(step, &format!("{step} * {by}"))
            })
        });
        draw(&mut compared);
    }
}
