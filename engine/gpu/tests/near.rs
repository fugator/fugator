//! The search for neighbours in `../../package/nodes/sim-near.fuga`, on which the simulations rest, against a look at every
//! pair. What it finds is not stated here (AGENTS.md rule 30), only that both find the same.

#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Value, run_on};
use fugator_gpu::Compared;
use gpus::gpus;

const NEAR: &str = include_str!("../../package/nodes/sim-near.fuga");

/// The first tick has no value of a `readback` yet.
const TICKS: usize = 3;

/// `near` finds whom a look at every pair finds, also while all move and in every direction from the origin.
#[test]
fn near_finds_whom_a_look_at_every_pair_finds() {
    let program = "(module pairs)
(use sim.near)
(let [n    400
      size (pixels 256 (rows n))
      dice (fn [i k] (- (* 2.0 (vec3 (hash-float i k) (hash-float i (+ k 1)) (hash-float i (+ k 2)))) 1.0))
      pos  (generate size (fn [p] (let [i (number p.px)] (+ (dice i 1) (* (* 9.0 (seconds now)) (dice i 4))))))
      g    (near pos n 0.4)
      one  (fn [q j] (if (< (distance q (texel pos (place j))) 0.4) (+ 1 (mod j 13)) 0))
      by-cells
        (generate size
          (fn [p]
            (let [q (texel pos p.px)]
              (if (>= (number p.px) n) 0
                (iterate 0 27
                  (fn [a i]
                    (let [c (cell-near g q i) b (bucket-start g c)]
                      (iterate a 60
                        (fn [a k] (let [j (in-bucket g c (+ b k))] (if (< j 0) a (+ a (one q j)))))))))))))
      by-pairs
        (generate size
          (fn [p]
            (let [q (texel pos p.px)]
              (if (>= (number p.px) n) 0 (iterate 0 400 (fn [a j] (+ a (one q j))))))))]
  [(readback (sum by-cells) 0 :delay 1) (readback (sum by-pairs) 0 :delay 1)
   (readback (sum (abs (- by-cells by-pairs))) 0 :delay 1)])";
    let text = format!("{program}\n;; ---\n{NEAR}");
    for gpu in gpus() {
        let mut compared = Compared::on(gpu);
        let outcome = run_on(
            &Program::new(&text),
            &Recording::ticks(TICKS),
            &mut compared,
        );
        let Outcome::Values { ticks, .. } = outcome else {
            panic!("the search gives {outcome:?}");
        };
        for tick in &ticks[1..] {
            let Some(Value::List(found)) = &tick.value else {
                panic!("the search gives {:?}", tick.value);
            };
            assert_eq!(found[0], found[1], "as many by cells as by pairs");
            assert_eq!(found[2], Value::Int(0), "the same at every place");
            assert_ne!(found[0], Value::Int(0), "some are near each other");
        }
    }
}
