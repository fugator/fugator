//! Whole programs with pools on the GPU, the bodies of their `for-each` computed there and on the CPU
//! (ADR-0119 sentence 2), with the state of each element from tick to tick. What they give is not
//! stated here (AGENTS.md rule 30), only that both give the same bits, as in `rasters.rs`.

#[path = "shared/gpus.rs"]
mod gpus;
#[path = "../../tests/shared/pools.rs"]
mod pools;

use fugator::{Program, Recording, run, run_on};
use fugator_gpu::Compared;
use gpus::gpus;

/// GPU-05, EACH-12 to EACH-14, PREV-06, RESET-01, EVERY-02, ENTER-01: every element has the same value
/// and the same state, also what a program holds that takes over after a swap (SWAP-02).
#[test]
fn every_element_is_the_same_on_the_gpu() {
    let side = ":domain :gpu";
    let all: Vec<String> = pools::programs(side).chain(pools::in_a_raster()).collect();
    let swapped = all.windows(2).step_by(5).map(|two| {
        let [text, other] = two else {
            unreachable!("there are two")
        };
        format!("{text}\n;; === swap 4\n{other}")
    });
    let others = swapped
        .chain(pools::swapped(side))
        .chain(pools::heard(side));
    let all: Vec<String> = all.iter().cloned().chain(others).collect();
    for gpu in gpus() {
        let is_exact = gpu.is_software();
        let mut compared = Compared::on(gpu);
        for text in &all {
            let recording = Recording::of_block(text, 7);
            let program = Program::new(text);
            let before = compared.rasters;
            let on_the_gpu = run_on(&program, &recording, &mut compared);
            // By what is shown, so that 0.0 and -0.0 are two.
            let shown =
                [on_the_gpu, run(&program, &recording)].map(|outcome| format!("{outcome:?}"));
            assert_eq!(shown[0], shown[1], "{text}");
            assert!(compared.rasters > before, "{text} has a GPU body");
            assert!(
                !compared.differs() || !is_exact,
                "{text}: {}",
                compared.counted()
            );
        }
        println!("{}", compared.counted());
    }
}
