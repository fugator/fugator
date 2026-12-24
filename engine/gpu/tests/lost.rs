//! A GPU that goes while a program runs, as after a crash of its driver. What a program gives is not
//! stated here (AGENTS.md rule 30): the CPU gives the same.

use fugator::kernel::{Device, Given, Kernel, Outside, Refusal};
use fugator::{Op, Outcome, Program, Recording, Size, run, run_on};
use fugator_gpu::{Error, Gpu, Kind, Lanes};

/// Two rasters in each tick, of which one reads the one before.
const PROGRAM: &str = "(let [n (+ (prev n 0) 1) none (generate (rel 1.0) (fn [p] 0))
       r (generate (rel 1.0) (fn [p] (+ (* n p.px.x) (texel (prev r none) p.px))))]
   (* r 2))";

/// Lets go of the GPU before it is asked once more than this.
struct Goes {
    gpu: Gpu,
    after: usize,
    asked: usize,
}

impl Device for Goes {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        if self.asked == self.after {
            self.gpu.destroy();
        }
        self.asked += 1;
        self.gpu.texels(kernel, sides, outside)
    }
}

fn gpu() -> Gpu {
    Gpu::best(|_| {}).expect("this computer has a GPU, if only one made of software")
}

/// GPU-09: a run whose GPU goes gets a reason and no other value, and a new GPU computes it whole.
#[test]
fn a_run_whose_gpu_goes_stops() {
    let program = Program {
        size: Size::Of(5, 3),
        ..Program::new(PROGRAM)
    };
    let recording = Recording::ticks(3);
    let whole = run(&program, &recording);
    assert!(matches!(&whole, Outcome::Values { ticks, .. } if ticks.len() == 3));
    for after in 0..=6 {
        let mut goes = Goes {
            gpu: gpu(),
            after,
            asked: 0,
        };
        match run_on(&program, &recording, &mut goes) {
            Outcome::Stop { reason, .. } => {
                assert_eq!((reason.as_str(), goes.asked), ("lost GPU", after + 1));
            }
            values => {
                assert_eq!(values, whole);
                assert_eq!(goes.asked, after, "it went before the last raster");
            }
        }
    }
}

/// One that is gone says so each time, with the reason of wgpu, and does not end the program.
#[test]
fn a_gpu_that_is_gone_computes_nothing_more() {
    let mut gpu = gpu();
    let mut kernel = fugator_gpu::Kernel::new();
    let [a, b] = [(); 2].map(|()| kernel.input(Kind::Int));
    kernel.call(Op::Add, &[a, b]).expect("they are of one kind");
    let inputs = [Lanes::Int(vec![1, 2]), Lanes::Int(vec![3, 4])];
    assert!(gpu.compute(&kernel, &inputs).is_ok());
    gpu.destroy();
    for _ in 0..2 {
        match gpu.compute(&kernel, &inputs) {
            Err(Error::Lost(why)) => assert!(!why.is_empty()),
            other => panic!("{other:?}"),
        }
    }
}
