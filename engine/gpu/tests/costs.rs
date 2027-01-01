//! Relations between what the expressions of a program are said to cost and what stands in it, where a GPU computes some of
//! them. How long something takes hangs on the GPU, so only which part takes far longer than another is looked at.

use std::time::Duration;

use fugator::cost::{Cost, Costs};
use fugator::play::play;
use fugator::{Outcome, Program};
use fugator_gpu::Gpu;

#[path = "../../tests/shared/asks.rs"]
mod asks;
#[path = "shared/gpus.rs"]
mod gpus;

use asks::{Asks, TICKS};
use gpus::gpus;

const TEXT: &str = "(defop wave [(x Float)] -> Float (sin (* 9.0 (cos (* 3.0 (sin x))))))
(let [t (fract (+ (prev t 0.0) 0.01))
      dots (generate (pixels 256 256) (fn [p] (rgb (fract (+ t p.uv.x)) 0.3 (fold p.uv.y (range 2) (fn [y i] y)))))
      heavy (generate (pixels 256 256) (fn [p] (rgb (wave p.uv.x) (wave (wave (wave (+ t p.uv.y)))) 0.0)))]
  (* 0.5 (mix dots heavy 0.5)))";

fn plays(gpu: &mut Gpu, asks: Asks) -> Asks {
    let mut host = asks;
    let outcome = play(&Program::new(TEXT), Some(gpu), &mut host);
    assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
    host
}

fn of<'c>(costs: &'c Costs, expression: &str) -> &'c Cost {
    let at = TEXT.find(expression).expect("it stands there");
    costs.at(&(at..at + expression.len())).expect("it is known")
}

/// Who asks changes nothing of what a program gives, a GPU that tells its time says how long it computes for what, and
/// what goes to and fro is counted.
#[test]
fn a_gpu_says_what_it_computes_for_what() {
    for mut gpu in gpus() {
        let unasked = plays(&mut gpu, Asks::from_to(0, 0));
        assert!(unasked.told.iter().all(Option::is_none));
        let asked = plays(&mut gpu, Asks::from_to(0, TICKS));
        assert_eq!(format!("{:?}", asked.ticks), format!("{:?}", unasked.ticks));
        let told = asked.told.last().expect("a tick").as_ref();
        let costs = Costs::of(told.expect("it is known"));
        let rasters = [
            "(generate (pixels 256 256) (fn [p] (rgb (fract",
            "(generate (pixels 256 256) (fn [p] (rgb (wave",
        ];
        let rasters = rasters.map(|of| {
            let begins = TEXT.find(of).expect("it stands there");
            let found = costs.of.iter().find(|of| of.at.start == begins);
            found.expect("it is known")
        });
        for raster in rasters {
            assert_eq!(raster.gives, 256 * 256 * 16);
            assert!(raster.own.up > 0, "{raster:?}");
        }
        let Some(all) = costs.gpu else {
            println!("{} does not tell the time", gpu.name());
            continue;
        };
        let [light, heavy] = rasters.map(|of| of.own.gpu);
        assert!(
            heavy > light && light + heavy <= all + all / 50,
            "{light:?} {heavy:?} {all:?}"
        );
        // The picture comes of one pass, which two expressions share, each by its steps.
        let [whole, inside] =
            ["(* 0.5 (mix dots heavy 0.5))", "(mix dots heavy 0.5)"].map(|at| of(&costs, at).own);
        assert!(
            whole.gpu > Duration::ZERO && inside.gpu > whole.gpu,
            "{whole:?} {inside:?}"
        );
        assert!(
            whole.is_an_estimate && inside.is_an_estimate,
            "{whole:?} {inside:?}"
        );
        assert!(!rasters[1].whole.is_an_estimate, "{:?}", rasters[1]);
        // The definition has the time of all its calls, and each call its own.
        let calls = ["(wave p.uv.x)", "(wave (wave (wave (+ t p.uv.y))))"]
            .map(|call| of(&costs, call).whole.gpu);
        let inside = of(&costs, "(sin (* 9.0 (cos (* 3.0 (sin x)))))").whole.gpu;
        assert!(calls[1] > 2 * calls[0], "{calls:?}");
        assert!(
            inside <= heavy && 2 * inside > heavy,
            "{inside:?} of {heavy:?}"
        );
    }
}
