//! The search for neighbours in `../../package/nodes/sim-near.fuga`, on which the simulations rest, against a look at every
//! pair, and the points that `sim-view.fuga` draws with it against a sum over all of them. What they give is not stated
//! here (AGENTS.md rule 30), only that both ways give the same.

#[path = "shared/gpus.rs"]
mod gpus;

use fugator::{Outcome, Program, Recording, Size, Value, run_on};
use fugator_gpu::Compared;
use gpus::gpus;

const NEAR: &str = include_str!("../../package/nodes/sim-near.fuga");
const VIEW: &str = include_str!("../../package/nodes/sim-view.fuga");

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

/// `sparks` sorts the points into tiles of the picture; a texel gets the same light as from a sum over all points. In the
/// plane z = 0 the camera `front` shows a point at half its place, so the sum needs nothing of what is tested. The points are
/// as many and as fast as it takes to come to the last bucket of all, behind which stand those that touch no tile.
#[test]
fn sparks_give_every_texel_the_light_of_all_points() {
    let program = "(module light)
(use sim.near sim.view)
(let [n      100
      size   (pixels 256 (rows n))
      pos    (generate size
               (fn [p]
                 (let [i (number p.px) a (unit-circle (+ (hash-float i 1) (* (* 9.0 (hash-float i 2)) (seconds now))))]
                   (vec3 (* (* 1.6 (hash-float i 3)) a.x) (* 0.9 a.y) 0.0))))
      radius (generate size (fn [p] (if (< (number p.px) n) (mix 0.02 0.04 (hash-float (number p.px) 4)) 0.0)))
      color  (generate size (fn [p] (rgb 0.02 0.03 0.04)))
      tiled  (sparks pos radius color n (front) 0.02)
      whole  (generate (rel 1.0)
               (fn [p]
                 (let [q (vec2 (* (- p.uv.x 0.5) (/ (float p.size.x) (float p.size.y))) (- 0.5 p.uv.y))]
                   (iterate 0.0 100
                     (fn [sum i]
                       (let [at (texel pos (place i))
                             d  (/ (distance q (vec2 (* 0.5 at.x) (* 0.5 at.y))) (* 0.5 (texel radius (place i))))
                             w  (- 1.0 (* d d))]
                         (if (< d 1.0) (+ sum (* 0.03 (* w w))) sum)))))))
      apart  (generate (rel 1.0) (fn [p] (let [c (texel tiled p.px)] (if (< (abs (- c.g (texel whole p.px))) 0.002) 0 1))))
      lit    (generate (rel 1.0) (fn [p] (if (> (texel whole p.px) 0.0) 1 0)))]
  [(readback (sum apart) 0 :delay 1) (readback (sum lit) 0 :delay 1)])";
    let text = format!("{program}\n;; ---\n{NEAR}\n;; ---\n{VIEW}");
    for gpu in gpus() {
        let program = Program {
            text: &text,
            size: Size::Of(160, 90),
        };
        let outcome = run_on(&program, &Recording::ticks(12), &mut Compared::on(gpu));
        let Outcome::Values { ticks, .. } = outcome else {
            panic!("the points give {outcome:?}");
        };
        for tick in &ticks[1..] {
            let Some(Value::List(texels)) = &tick.value else {
                panic!("the points give {:?}", tick.value);
            };
            assert_eq!(texels[0], Value::Int(0), "no texel is lit otherwise");
            assert_ne!(texels[1], Value::Int(0), "some texels are lit");
        }
    }
}
