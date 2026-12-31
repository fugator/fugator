use std::cell::RefCell;

use fugator::kernel::Blocks;
use fugator::{Recording, run_in_blocks};
use std::time::Duration;

use super::{How, MOST_STEPS, Refused, middle, texels};
use crate::Texels;
use crate::column::Data;
use crate::compute::alone;
use crate::compute::small::floor;
use crate::compute::trace::{Guesses, Traced};
use crate::kernel::{Kernel, Outside};

#[path = "../../../tests/shared/elements.rs"]
mod elements;
#[path = "../../../tests/shared/late.rs"]
mod late;
#[path = "../../../tests/shared/long.rs"]
mod long;
#[path = "../../../tests/shared/rasters.rs"]
mod rasters;

/// Computes each kernel step by step, in blocks and, where it has one texel, as a list for that alone.
#[derive(Default)]
struct Compared {
    computed: usize,
    needed: usize,
}

impl Compared {
    /// Whoever asks briefly learns of something that a texel needs, if one needs any, and of nothing else.
    fn compare_briefly(&self, surely: &[bool], briefly: &Traced, kernel: &Kernel) {
        let some = &briefly.given.needed;
        assert_eq!(some.contains(&true), surely.contains(&true), "{kernel:?}");
        let mut marks = some.iter().zip(surely);
        assert!(marks.all(|(some, surely)| *surely || !some), "{kernel:?}");
    }

    /// With one step less than it makes it gives nothing, and leaves none for others.
    fn with_too_few_steps(
        &self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
        (way, made): (Way, u64),
    ) {
        let mut left = made;
        let as_many = way.gives(kernel, sides, outside, &mut left);
        assert!(as_many.is_ok() && left == 0, "{kernel:?}");
        if made > 0 {
            left = made - 1;
            let fewer = way.gives(kernel, sides, outside, &mut left);
            assert!(
                matches!(fewer, Err(Refused::Never)) && left == 0,
                "{kernel:?}"
            );
        }
    }
}

/// How many kernels it computes, and how many need something, over these programs with everything in blocks that can
/// be.
fn compared(programs: impl Iterator<Item = String>) -> [usize; 2] {
    compared_for(3, programs)
}

/// The same for so many ticks.
fn compared_for(ticks: usize, programs: impl Iterator<Item = String>) -> [usize; 2] {
    COMPARED.set(Some(Compared::default()));
    let blocks = Blocks {
        from: 1,
        threads: 1,
        for_a_part: 0,
        rounds: 0,
        stands: true,
        samples: true,
        ahead: true,
        beside: Duration::ZERO,
        apart: Duration::ZERO,
    };
    for text in programs {
        let recording = Recording::of_block(&text, ticks);
        run_in_blocks(&rasters::program(&text), &recording, blocks);
    }
    let of = COMPARED.take().expect("it is there");
    [of.computed, of.needed]
}

#[derive(Clone, Copy)]
enum Way {
    /// On so many threads.
    Blocks(usize),
    Alone,
}

impl Way {
    fn gives(
        self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
        left: &mut u64,
    ) -> Result<Vec<Data>, Refused> {
        match self {
            Way::Blocks(threads) => texels(kernel, sides, outside, how(threads), left),
            Way::Alone => alone::one(kernel, outside, true, left),
        }
    }
}

/// So that every thread has work.
fn how(threads: usize) -> How {
    How {
        threads,
        made: 1 << 40,
        traces_all: true,
        idle: None,
    }
}

/// The bits of the texels: 0.0 is not -0.0.
fn bits(texels: &[Texels]) -> String {
    format!("{texels:?}")
}

thread_local! {
    /// What this thread has compared, if it compares.
    static COMPARED: RefCell<Option<Compared>> = const { RefCell::new(None) };
}

/// Computes this kernel in all ways, too, if the thread compares.
pub(in crate::compute) fn look(kernel: &Kernel, sides: &[u32], outside: Outside<'_>) {
    // What is computed on the way there is not compared again.
    if let Some(mut compared) = COMPARED.take() {
        compared.compare(kernel, sides, outside);
        COMPARED.set(Some(compared));
    }
}

impl Compared {
    fn compare(&mut self, kernel: &Kernel, sides: &[u32], outside: Outside<'_>) {
        let all = sides.iter().map(|&side| side as usize).product();
        let traced = kernel.trace(sides, outside, 0..all);
        let needed = &traced.given.needed;
        let is_there = !needed.contains(&true);
        // What stands for a value that is not there yet is a guess.
        let [surely, briefly] = [false, true].map(|briefly| {
            let marks = kernel.asks();
            let guesses = Guesses { marks, briefly };
            let traced = kernel.trace_with(guesses, sides, outside, 0..all, |_| true);
            traced.expect("nothing ends it before")
        });
        let surely = &surely.given.needed;
        self.compare_briefly(surely, &briefly, kernel);
        assert_eq!(is_there, !surely.contains(&true), "{kernel:?}");
        assert!(
            surely
                .iter()
                .zip(needed)
                .all(|(surely, needed)| needed | !surely)
        );
        // With loops a block that needs something keeps some others from being computed.
        let has_loops = !kernel.loops().is_empty();
        let mut says = Vec::new();
        let mut ways = vec![Way::Blocks(1), Way::Blocks(4)];
        if all == 1 && kernel.gives().1.is_empty() {
            ways.push(Way::Alone);
        }
        for way in ways {
            let mut left = MOST_STEPS;
            match way.gives(kernel, sides, outside, &mut left) {
                Ok(given) => {
                    self.with_too_few_steps(kernel, sides, outside, (way, MOST_STEPS - left));
                    assert!(is_there, "a texel needs what is not there: {kernel:?}");
                    let given: Vec<Texels> = given.iter().map(Data::as_texels).collect();
                    assert_eq!(bits(&given), bits(&traced.given.texels), "{kernel:?}");
                    self.computed += 1;
                }
                Err(Refused::Needs(marks)) => {
                    let marks: Vec<bool> = marks.iter().map(Option::is_some).collect();
                    assert!(
                        marks.contains(&true),
                        "nothing keeps the blocks from it: {kernel:?}"
                    );
                    let is_needed = marks.iter().zip(surely).all(|(met, needed)| needed | !met);
                    assert!(is_needed, "no texel needs a mark: {kernel:?}");
                    assert!(has_loops || marks == *surely, "{kernel:?}");
                    self.needed += 1;
                }
                Err(Refused::Never) => panic!("nothing refuses it: {kernel:?}"),
            }
            says.push(left);
        }
        assert_eq!(says[0], says[1], "a thread changes the steps: {kernel:?}");
    }
}

/// The blocks compute every kernel whose texels have all they need, with the bits that each step alone
/// gives, and no other one (IF-02).
#[test]
fn blocks_give_what_the_steps_give() {
    let of = compared(rasters::all_programs().chain(late::programs()));
    assert!(!of.contains(&0), "{of:?}");
}

/// They round a colour as the steps do, at every number of `binary16` and between two of them (RASTER-50).
#[test]
fn blocks_round_a_colour_as_the_steps_do() {
    let program = String::from(rasters::ROUNDED);
    let of = compared_for(rasters::TICKS_OF_ROUNDED, std::iter::once(program));
    assert!(of[0] >= rasters::TICKS_OF_ROUNDED, "{of:?}");
}

/// The same for the loops outside a GPU body: a kernel gives the value of each of them that it can compute.
#[test]
fn a_loop_is_a_kernel_for_each_lane() {
    for text in long::programs() {
        let [computed, needed] = compared([text.clone()].into_iter());
        assert!(computed + needed > 0, "{text}");
    }
    let of = compared(long::programs().chain(long::others()));
    assert!(!of.contains(&0), "{of:?}");
}

/// The same for the elements of a `for-each`, of which some write down their state and others do not, and for its
/// notes.
#[test]
fn the_body_of_a_for_each_is_a_kernel() {
    let of = compared(elements::programs());
    assert!(!of.contains(&0), "{of:?}");
}

/// LIB-21, LIB-60: `floor` in steps is the one of the library, bit for bit, at every exponent, around the whole
/// numbers and at what is not finite.
#[test]
fn floor_is_floor() {
    let whole = (-70_000..70_000).map(|n| n as f32 / 4.0);
    let around = whole.flat_map(|x| [x.next_down(), x, x.next_up()]);
    let anywhere = (0..=u32::MAX).step_by(65_521).map(f32::from_bits);
    for x in around.chain(anywhere) {
        let is_it = floor(x).to_bits() == x.floor().to_bits();
        assert!(is_it || x.is_nan() && floor(x).is_nan(), "{x:?}");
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
