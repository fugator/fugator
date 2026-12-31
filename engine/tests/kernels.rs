//! When a kernel stays the same: what a tick brings from outside makes a new one only where the text does not know it.
//! What a kernel gives is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;

use device::StepByStep;
use fugator::kernel::Kernel;
use fugator::{Outcome, Program, Recording, run, run_on};

/// How many kernels a program has in all its ticks, that gives with them what it gives without.
fn kernels(text: &str) -> usize {
    let (program, recording) = (Program::new(text), Recording::of_block(text, 6));
    let mut device = StepByStep::default();
    let with = run_on(&program, &recording, &mut device);
    assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
    let without = run(&program, &recording);
    assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
    let mut kernels: Vec<Kernel> = Vec::new();
    for kernel in device.kernels {
        if !kernels.contains(&kernel) {
            kernels.push(kernel);
        }
    }
    kernels.len()
}

/// GPU-13: a keyword that stands anywhere in the text brings no new kernel when a `Control` gets it, and one that does
/// not stand there brings one, for its hash comes into the kernel (RAND-05).
#[test]
fn a_keyword_of_the_text_brings_no_kernel() {
    const TEXT: &str = "(Control w :default :red)
(let [other (= (control w) :green)]
  (generate (vox 2 1 1) (fn [p] (if other p.uvw.x (hash-float p.px.x (control w))))))";
    let program = |message: &str| format!("{TEXT}\n;; @ 3 w {message}");
    let of_the_text = kernels(&program(":red"));
    assert_eq!(kernels(&program(":green")), of_the_text);
    assert!(kernels(&program(":blue")) > of_the_text);
}
