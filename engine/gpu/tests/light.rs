//! Passes that compute what a light one before them would give them. What a program gives is not stated here (AGENTS.md rule
//! 30): the CPU gives the same, and so does a device that computes each pass at once.

#[path = "shared/gpus.rs"]
mod gpus;

use std::thread::sleep;
use std::time::Duration;

use fugator::drawing::Drawing;
use fugator::kernel::{Computed, Device, Given, Kept, Kernel, Outside, Refusal};
use fugator::{Outcome, Program, Recording, Size, run, run_on};
use fugator_gpu::Gpu;
use gpus::gpus;

/// A GPU, and whether each pass has to be computed before the next one comes.
struct Asked {
    gpu: Gpu,
    at_once: bool,
}

impl Device for Asked {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.gpu.texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        let kept = self.gpu.keep(kernel, sides, outside)?;
        for of in &kept.texels {
            if let Computed::There(there) = of
                && self.at_once
            {
                there.beyond();
            }
        }
        Ok(kept)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.gpu.draw(drawing)
    }

    fn takes_channels(&self) -> bool {
        true
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.gpu.end_a_tick()
    }
}

/// What the bodies below read: a number of the tick, and rasters that are others in each tick. None of these is a light one.
const BEGINS: &str = "(defrecord Of (n Int) (b Bool) (x Float) (c Color)) (defenum Life (Dead) (Alive))
(defop heavy [(x Float)] -> Float (fold x (range 2) (fn [s i] (- (* 0.75 s) 0.5))))
(defop blur [(r (Texture Color))] -> (Texture Color)
  (generate (size-of r) (fn [p] (* 0.5 (+ (texel r (+ p.px (ivec2 1 0)) :edge :clamp) (texel r (- p.px (ivec2 1 0)) :edge :clamp))))))
(let [t (+ (prev t 0) 1) h (float t)
      f (generate (rel 1.0) (fn [p] (heavy (+ h (* 8.0 p.uv.x)))))
      g (generate (rel 1.0) (fn [p] (heavy (+ h (* 5.0 p.uv.y)))))
      c (generate (rel 1.0) (fn [p] (rgba (heavy (+ h p.uv.x)) p.uv.y (heavy h) 0.5)))]";

/// Bodies, each with how many passes of the third and the fourth tick a GPU saves.
const BODIES: &[(&str, u64)] = &[
    // A sum over products, and a chain.
    ("(+ (* 0.9 f) (* 0.1 g))", 4),
    ("(- 1.0 (* 2.0 (+ 0.5 (* 0.25 f))))", 6),
    // One that two others read, and one that another one reads twice.
    ("(let [a (+ f g) b (* 0.5 a) c (- a 1.0)] (* b c))", 6),
    ("(let [a (+ f g)] (* a a))", 2),
    // A cell takes what is computed.
    ("(let [s (+ (* 0.9 (prev s f)) (* 0.1 g))] s)", 4),
    ("(let [s (+ (* 0.9 (prev s f)) (* 0.1 g))] (* 2.0 s))", 4),
    // Colours, which are rounded between two passes, and their channels.
    ("(+ (* 0.9 c) (* 0.3 (blur c)))", 6),
    ("(mix c (* 0.7 (blur c)) 0.3)", 4),
    ("(let [d (* 0.3 c)] (+ d.r d.g))", 6),
    // Of other types, in a record and in cases.
    ("(select (> f g) (* 0.5 f) (+ 1.0 g))", 6),
    ("(let [n (generate (rel 1.0) (fn [p] (+ p.px.x t)))] (+ (* 2 n) (mod n 3)))", 6),
    ("(let [q (generate (rel 1.0) (fn [p] (Of :n (+ p.px.x t) :b (> (texel f p.px) 0.0) :x (texel g p.px) :c (texel c p.px))))]
       (generate (rel 1.0) (fn [p] (let [q (texel q p.px)] (if q.b (* q.x q.c) (* (float q.n) q.c))))))", 2),
    ("(let [q (generate (rel 1.0) (fn [p] (if (> (texel f p.px) 0.0) (Alive) (Dead))))]
       (generate (rel 1.0) (fn [p] (match (texel q p.px) ((Dead) t) ((Alive) p.px.x)))))", 2),
    // One that is read at another place, by a loop, by the CPU or by a picture of another size is a pass of its own.
    ("(blur (* 0.5 c))", 0),
    ("(blur (* 0.5 (* 0.5 c)))", 2),
    ("(let [a (* 0.5 f)] (generate (rel 1.0) (fn [p] (+ (texel a (ivec2 p.px.y p.px.x)) (texel g (ivec2 p.size.x p.px.y))))))", 0),
    ("(let [a (+ 1.0 f)] (generate (rel 1.0) (fn [p] (+ h (texel a (ivec2 p.size.x p.px.y) :edge :clamp)))))", 0),
    ("(let [a (* 0.5 c)] (+ a (blur a)))", 2),
    ("(+ f (sum (* 0.5 g)))", 0),
    ("(+ f (sum (* 0.5 c.g)))", 0),
    ("(+ f (texel (* 0.5 g) (ivec2 1 1)))", 0),
    ("(let [a (* 0.5 f)] (generate (rel 0.5) (fn [p] (texel a p.px))))", 0),
    ("(let [a (* 0.5 f)] (generate (rel 1.0) (fn [p] (fold 0.0 (range 3) (fn [s i] (+ s (* (float i) (texel a p.px))))))))", 2),
    // One in it reads a raster of another size.
    ("(let [k (generate (pixels 3 2) (fn [p] (heavy (+ h p.uv.x)))) a (generate (rel 1.0) (fn [p] (sample k p.uv)))] (+ g a))", 2),
    // Each texel chooses its raster: then these lie side by side in a buffer, and the pass does not wait.
    ("(let [a (* 0.5 f) b (* 0.5 g) all [a b f]] (generate (rel 1.0) (fn [p] (+ (texel a p.px) (texel (or-else (at all (mod p.px.x 3)) g) p.px)))))", 0),
    ("(let [all [f g] a (generate (rel 1.0) (fn [p] (texel (or-else (at all (mod p.px.x 2)) f) (+ p.px (ivec2 1 0)))))] (+ a (* 2.0 g)))", 2),
    // One that is there only now and then, whose last raster stays meanwhile, and one that stands from the second tick on.
    ("(+ (* 0.9 f) (if (= (mod t 2) 0) (* 0.1 g) (heavy g)))", 2),
    ("(+ (* 0.9 f) (* 0.5 (generate (rel 1.0) (fn [p] (heavy p.uv.x)))))", 2),
    // More than one shader takes, by its rasters or by its steps, and more than a light one does.
    ("(fold (* 0.5 f) (range 40) (fn [a i] (+ (* 0.5 a) (* (float i) g))))", 236),
    ("(fold (* 0.5 f) (range 40) (fn [a i] (+ (* 0.5 a) (* (float i) f))))", 236),
    ("(let [of (fn [k] (fold (* k f) (range 16) (fn [a i] (+ (* 0.5 a) (* k f))))) a (of 0.1) b (of 0.2) d (of 0.3) e (of 0.4) q (of 0.5) r (of 0.6)]
       (generate (rel 1.0) (fn [p] (fold 0.0 (range 2) (fn [s i]
         (+ (* 0.5 s) (texel a p.px) (texel b p.px) (texel d p.px) (texel e p.px) (texel q p.px) (texel r p.px)))))))", 576),
    // One that reads a channel of a colour, and one that reads what the CPU has made, which goes up only as it runs.
    ("(+ f (* 2.0 c.g))", 2),
    ("(let [a (* 2.0 (fill (rel 1.0) h))] (+ a f))", 0),
    ("(let [of (fn [k] (fold (* k f) (range 30) (fn [a i] (+ (* 0.5 a) k)))) a (of 0.1) b (of 0.2) d (of 0.3) e (of 0.4) q (of 0.5) r (of 0.6)]
       (generate (rel 1.0) (fn [p] (+ (texel a p.px) (texel b p.px) (texel d p.px) (texel e p.px) (texel q p.px) (texel r p.px)))))", 728),
    // One that many read is worth a pass of its own from some of them on.
    ("(let [a (+ f g) of (fn [k] (generate (rel 1.0) (fn [p] (fold (texel a p.px) (range 2) (fn [s i] (* k (+ s 1.0)))))))]
       (+ (of 0.1) (of 0.2) (of 0.3) (of 0.4) (of 0.5) (of 0.6)))", 0),
];

fn program(body: &str) -> String {
    format!("{BEGINS} {body})")
}

impl Asked {
    /// What the program gives, and in how many passes.
    fn gives(&mut self, program: &Program<'_>, ticks: usize, at_once: bool) -> (Outcome, u64) {
        self.at_once = at_once;
        let begun = self.gpu.passes();
        let given = run_on(program, &Recording::ticks(ticks), self);
        (given, self.gpu.passes() - begun)
    }
}

/// The GPU gives the same as the CPU in fewer passes, and never in more.
#[test]
fn a_light_pass_goes_into_the_one_that_reads_it() {
    for gpu in gpus() {
        let mut gpu = Asked {
            gpu: gpu.that_waits(),
            at_once: false,
        };
        let mut others = Vec::new();
        for (body, saves) in BODIES {
            let text = program(body);
            let program = Program {
                size: Size::Of(9, 7),
                ..Program::new(&text)
            };
            let mut saved = [2, 4].map(|ticks| {
                let due = run(&program, &Recording::ticks(ticks));
                assert!(matches!(due, Outcome::Values { .. }), "{due:?}\n{body}");
                let (given, single) = gpu.gives(&program, ticks, true);
                assert_eq!(given, due, "{body}");
                let (given, fewer) = gpu.gives(&program, ticks, false);
                assert_eq!(given, due, "{body}");
                assert!(fewer <= single, "{fewer} passes for {single}: {body}");
                single - fewer
            });
            saved[1] -= saved[0];
            if saved[1] != *saves {
                others.push((*body, saved[1]));
            }
        }
        assert_eq!(others, [], "they save another number of passes");
    }
}

/// Until the shader for that is compiled, which no tick waits for, each is a pass of its own.
#[test]
fn no_tick_waits_for_such_a_shader() {
    let text = program("(+ (* 0.9 f) (* 0.1 g))");
    let program = Program {
        size: Size::Of(9, 7),
        ..Program::new(&text)
    };
    let due = run(&program, &Recording::ticks(4));
    assert!(matches!(due, Outcome::Values { .. }), "{due:?}");
    for (gpu, waits) in gpus().into_iter().zip(gpus()) {
        let at_once = false;
        let gpu_that_waits = waits.that_waits();
        let mut waits = Asked {
            gpu: gpu_that_waits,
            at_once,
        };
        let (given, fewest) = waits.gives(&program, 4, false);
        assert_eq!(given, due);
        let mut gpu = Asked { gpu, at_once };
        let mut counts = Vec::new();
        while counts.last() != Some(&fewest) {
            let (given, count) = gpu.gives(&program, 4, false);
            assert_eq!(given, due);
            counts.push(count);
            assert!(counts.len() < 200, "{fewest}: {counts:?}");
            sleep(Duration::from_millis(50));
        }
        assert!(counts[0] > fewest, "{counts:?}");
    }
}

/// Each pass of a long chain reads the one before at another place, so that none takes in another. They do not all wait: one that
/// waits for so many others would need much of the stack.
#[test]
fn a_long_chain_does_not_wait() {
    let text = program(
        "(fold f (range 3000) (fn [a i] (generate (rel 1.0) (fn [p] (+ 0.1 (* 0.5 (texel a (+ p.px (ivec2 1 0)) :edge :wrap)))))))",
    );
    let program = Program {
        size: Size::Of(4, 2),
        ..Program::new(&text)
    };
    let due = run(&program, &Recording::ticks(1));
    assert!(matches!(due, Outcome::Values { .. }), "{due:?}");
    for gpu in gpus() {
        let given = run_on(&program, &Recording::ticks(1), &mut gpu.that_waits());
        assert_eq!(given, due);
    }
}
