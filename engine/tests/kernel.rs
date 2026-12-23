//! The delegate of a `generate`, and what is lifted over rasters, as a kernel, a flat list of steps for
//! a device (`src/kernel.rs`): computed step by step it gives what the engine gives without a device.
//! What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/rasters.rs"]
mod rasters;

use fugator::kernel::{Device, Kernel, Outside, Refusal, Step};
use fugator::{Outcome, Program, Recording, Texels, run, run_on};

/// Computes the steps of a kernel on the CPU, texel by texel.
#[derive(Default)]
struct StepByStep {
    kernels: Vec<Kernel>,
}

impl Device for StepByStep {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Texels, Refusal> {
        self.kernels.push(kernel.clone());
        let all = sides.iter().map(|&side| side as usize).product();
        let traced = kernel.trace(sides, outside, 0..all);
        for (values, needed) in traced.values.iter().zip(&traced.needed) {
            if let Texels::Float(values) = values {
                let mut needed = values.iter().zip(needed).filter(|&(_, &needed)| needed);
                if needed.any(|(x, _)| !x.is_finite()) {
                    return Err(Refusal::NotFinite);
                }
            }
        }
        Ok(traced.values.last().expect("a kernel has a step").clone())
    }
}

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

/// RASTER-09, GPU-11 to GPU-13: the texels are the same, whether the delegate is computed or its
/// kernel, and the engine stops at the same programs for the same reason, such as a number that is
/// not finite where a texel needs it (IF-02).
#[test]
fn a_kernel_gives_what_the_delegate_gives() {
    let recording = Recording::ticks(4);
    let mut stops = 0;
    for text in rasters::all_programs() {
        let program = rasters::program(&text);
        let outcome = run(&program, &recording);
        match &outcome {
            Outcome::Values { .. } => {}
            Outcome::Stop { reason, .. } if reason == "non-finite" => stops += 1,
            other => panic!("{text} has a value or leaves the finite numbers: {other:?}"),
        }
        let mut device = StepByStep::default();
        let other = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&other), shown(&outcome), "{text}");
        assert!(!device.kernels.is_empty(), "{text}");
    }
    assert!(stops > 0, "some of the programs leave the finite numbers");
}

/// GPU-13: a value from outside is no part of the kernel, so every tick has the same one; only in
/// the first a `prev` in the delegate gives its start value (PREV-06).
#[test]
fn a_kernel_stays_the_same_in_every_tick() {
    let recording = Recording::ticks(4);
    for text in rasters::programs() {
        let mut device = StepByStep::default();
        run_on(&rasters::program(&text), &recording, &mut device);
        let later: Vec<&Kernel> = device.kernels.iter().skip(1).collect();
        assert!(later.windows(2).all(|two| two[0] == two[1]), "{text}");
    }
}

/// The same where a program has several kernels: a raster that one takes is no part of it either, and
/// once each branch of an `if` was taken, a tick has no new one.
#[test]
fn later_ticks_have_no_new_kernel() {
    let kernels = |text: &str, ticks: usize| {
        let mut device = StepByStep::default();
        run_on(
            &rasters::program(text),
            &Recording::ticks(ticks),
            &mut device,
        );
        device.kernels
    };
    for text in rasters::all_programs() {
        let first = kernels(&text, 3);
        let later = kernels(&text, 7);
        assert!(later.iter().all(|kernel| first.contains(kernel)), "{text}");
    }
}

/// A step takes only values of steps before it, and the last one is the texel.
#[test]
fn a_step_takes_what_is_there() {
    let recording = Recording::ticks(2);
    for text in rasters::all_programs() {
        let mut device = StepByStep::default();
        run_on(&rasters::program(&text), &recording, &mut device);
        for kernel in &device.kernels {
            for (k, step) in kernel.steps().iter().enumerate() {
                let taken = match step {
                    Step::Literal(_)
                    | Step::Outside(_)
                    | Step::Texel(_)
                    | Step::Side(..)
                    | Step::Place(..) => Vec::new(),
                    Step::Read(read) => read.at.iter().map(|&(of, _)| of).collect(),
                    Step::Call(_, arguments) | Step::Hash(arguments, _) => arguments.clone(),
                    Step::If(condition, then, otherwise) => vec![*condition, *then, *otherwise],
                    Step::With(value, also) => [&[*value], &also[..]].concat(),
                };
                assert!(taken.iter().all(|&of| of < k), "{text}");
            }
            let needs = kernel.needs();
            assert!(needs[needs.len() - 1].is_empty(), "{text}");
        }
    }
}

/// GPU-09: what has no kernel stops with a reason, and the CPU does not compute it instead. The
/// checker says the same with and without a device.
#[test]
fn what_has_no_kernel_stops() {
    let recording = Recording::ticks(2);
    let of_a_body = |body: &str| format!("(generate (vox 2 1 1) (fn [p] {body}))");
    let long = format!("(+{})", " p.px.x".repeat(5000));
    // Each `f` calls the one before twice, and none has a step.
    let calls = (1..40).map(|k| format!(" f{k} (fn [x] (f{0} (f{0} x)))", k - 1));
    let calls: String = calls.collect();
    for text in [
        // A raster that arises in a texel, and a time.
        of_a_body("(let [f (fn [s] 1)] (f (size-of (generate (vox 1 1 1) (fn [q] 1)))))"),
        of_a_body("(texel (generate (vox 2 1 1) (fn [q] p.uvw.x)) p.px)"),
        of_a_body("(if (= now now) 1 2)"),
        of_a_body(&long),
        of_a_body(&format!(
            "(let [f0 (fn [x] x){calls} g (fn [x] 1)] (if (< p.px.x 2) 1 (g (f39 p))))"
        )),
        format!(
            "(defop r [] -> Int (r)) (let [f r] {})",
            of_a_body("(if (< p.px.x 2) 1 (f))")
        ),
    ] {
        let program = rasters::program(&text);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording, &mut device);
        assert!(matches!(with, Outcome::Stop { .. }), "{text}: {with:?}");
        assert!(device.kernels.is_empty(), "{text}");
    }
    // The raster a `defop` gets has a kernel, and the `defop` none.
    let lifted =
        "(defop f [(x Int)] -> Int (if (= now now) x 1)) (f (generate (vox 2 1 1) (fn [p] 0)))";
    let program = Program::new(lifted);
    assert!(matches!(run(&program, &recording), Outcome::Values { .. }));
    let mut device = StepByStep::default();
    let with = run_on(&program, &recording, &mut device);
    assert!(matches!(with, Outcome::Stop { .. }), "{with:?}");
    assert_eq!(device.kernels.len(), 1);
    for text in [
        "(generate (vox 2 1 1) (fn [p] (prev 1 2)))",
        "(generate (vox 2 1 1) (fn [p] (= \"a\" \"b\")))",
        "(rel 1)",
        "(+ 1 2)",
        // Rasters of two sizes: in the text, and only in the second tick.
        "(+ (generate (vox 2 1 1) (fn [p] 1)) (generate (vox 1 2 1) (fn [p] 1)))",
        // State, a string and recursion in what gets a raster that the text does not show.
        "(defop f [(x Float)] -> Float (if (entered?) x 1.0))
         (f (generate (size-of (let [k 1] (generate (vox 2 1 1) (fn [p] 1)))) (fn [p] 1.0)))",
        "(defop f [(x Float)] -> Float (if (= \"a\" \"b\") x 1.0))
         (f (generate (size-of (let [k 1] (generate (vox 2 1 1) (fn [p] 1)))) (fn [p] 1.0)))",
        "(defop g [(x Float)] -> Float (if (= \"a\" \"b\") x 1.0))
         (defop f [(x Float)] -> Float (let [h g] (h x)))
         (f (generate (size-of (let [k 1] (generate (vox 2 1 1) (fn [p] 1)))) (fn [p] 1.0)))",
        "(defop f [(x Float)] -> Float (if (< x 0.0) x (f (- x 1.0))))
         (f (generate (size-of (let [k 1] (generate (vox 2 1 1) (fn [p] 1)))) (fn [p] 1.0)))",
        "(let [n (+ (prev n 0) 1)]
           (+ (generate (vox 1 1 1) (fn [p] 1)) (generate (vox n 1 1) (fn [p] 1))))",
    ] {
        let program = rasters::program(text);
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&with), shown(&run(&program, &recording)), "{text}");
    }
}
