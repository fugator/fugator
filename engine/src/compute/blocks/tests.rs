use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};
use fugator::{Recording, Texels, run_on};

use super::registers::floor;
use super::{MOST_STEPS, middle, texels};

#[path = "../../../tests/shared/rasters.rs"]
mod rasters;

/// Computes each kernel in both ways: step by step and in blocks.
#[derive(Default)]
struct Compared {
    computed: usize,
    refused: usize,
}

/// The bits of the texels: 0.0 is not -0.0.
fn bits(texels: &[Texels]) -> String {
    format!("{texels:?}")
}

impl Device for Compared {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        let all = sides.iter().map(|&side| side as usize).product();
        let traced = kernel.trace(sides, outside, 0..all);
        let needed = &traced.given.needed;
        let is_there = !traced.not_finite.contains(&true) && !needed.contains(&true);
        for threads in [1, 4] {
            let mut left = MOST_STEPS;
            match texels(kernel, sides, outside, (threads, 1 << 40), &mut left) {
                Ok(given) => {
                    assert!(is_there, "a texel needs what is not there: {kernel:?}");
                    assert_eq!(bits(&given), bits(&traced.given.texels), "{kernel:?}");
                    self.computed += 1;
                }
                Err(met) => {
                    assert!(!is_there, "nothing keeps the blocks from it: {kernel:?}");
                    let is_needed = met.iter().zip(needed).all(|(met, needed)| needed | !met);
                    assert!(is_needed, "no texel needs a mark: {kernel:?}");
                    self.refused += 1;
                }
            }
        }
        match traced.not_finite.contains(&true) {
            true => Err(Refusal::NotFinite(traced.given.needed)),
            false => Ok(traced.given),
        }
    }
}

/// The blocks compute every kernel whose texels have all they need, with the bits that each step alone
/// gives, and no other one (IF-02).
#[test]
fn blocks_give_what_the_steps_give() {
    let mut compared = Compared::default();
    for text in rasters::all_programs() {
        let recording = Recording::of_block(&text, 3);
        run_on(&rasters::program(&text), &recording, &mut compared);
    }
    assert!(compared.computed > 0 && compared.refused > 0);
}

/// LIB-21: `floor` in steps is the one of the library, bit for bit, at every exponent and around the whole
/// numbers.
#[test]
fn floor_is_floor() {
    let whole = (-70_000..70_000).map(|n| n as f32 / 4.0);
    let around = whole.flat_map(|x| [x.next_down(), x, x.next_up()]);
    let anywhere = (0..=u32::MAX).step_by(65_521).map(f32::from_bits);
    for x in around.chain(anywhere).filter(|x| x.is_finite()) {
        assert_eq!(floor(x).to_bits(), x.floor().to_bits(), "{x:?}");
    }
}

/// RASTER-11: no `Float` lies nearer to the middle of a texel.
#[test]
fn the_middle_is_the_nearest() {
    let sides = (1..200).chain([1080, 1920, 65_537, 16_777_213, 134_217_728]);
    for side in sides {
        let step = (side / 97).max(1) as usize;
        for texel in (0..side).step_by(step).chain([side - 1]) {
            // Both products have less than 53 bits, so the distance is exact.
            let twice = 2.0 * f64::from(side);
            let distance = |x: f32| (f64::from(x) * twice - (2.0 * f64::from(texel) + 1.0)).abs();
            let x = middle(texel, side);
            let nearest = distance(x) <= distance(x.next_down()).min(distance(x.next_up()));
            assert!(nearest, "{texel} of {side}");
        }
    }
}
