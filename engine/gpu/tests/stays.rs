//! Rasters that stay on the GPU until the CPU needs one of their texels (GPU-09). What a program
//! gives is not stated here (AGENTS.md rule 30): the CPU gives the same. Nothing but the GPU computes a
//! raster here, so one that read what an earlier tick left in a buffer would give other bits.

#[path = "shared/gpus.rs"]
mod gpus;

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fugator::kernel::{
    Beyond, Computed, Device, Given, Kept, Kernel, Kind, Outside, Refusal, There,
};
use fugator::{Outcome, Program, Recording, Size, Texels, run, run_on};
use fugator_gpu::{Gpu, Travelled};
use gpus::gpus;

/// What the bodies below read: a number of the tick, and a raster that is another one in each tick.
const BEGINS: &str = "(let [t (+ (prev t 0) 1) h (float t)
       r (generate (vox 4 3 1) (fn [p] (+ (* 8.0 p.uvw.x) (* h p.uvw.y))))]";

/// Rasters that read those of this tick and of ticks before. No number is a subnormal one, which some GPUs
/// take as a zero.
const STAY: &[&str] = &[
    // A chain, and one whose steps are needed again at its end.
    "(+ (* 2.0 (+ r 1.0)) r)",
    "(let [a (+ r 1.0) b (* a 2.0) c (- b a) d (+ c b)] (+ (* a b) (* c d)))",
    // The one before, and the one before that.
    "(let [s (generate (vox 4 3 1) (fn [p] (+ (texel r p.px) (* 0.5 (texel (prev s r) p.px)))))] s)",
    "(let [a (prev r r) b (prev a r) c (prev b r)] (+ r (* 2.0 (+ a (* 2.0 (+ b (* 2.0 c)))))))",
    // Two that change places.
    "(let [a (prev b r) b (prev a (* 2.0 r))] (- a b))",
    // One that waits for ticks in which nobody reads it.
    "(let [s (if (= (mod t 3) 1) r (prev s r))] (+ s (* 3.0 r)))",
    "(let [s (if (= (mod t 3) 1) r (prev s r))] (if (= (mod t 2) 0) s r))",
    "(let [s (every-when (= (mod t 3) 1) (+ r 1.0))] (- r s))",
    "(let [s (reset-when (= (mod t 3) 0) (let [u (+ (prev u r) 1.0)] u))] (- s r))",
    // In records and lists, whose fields are of more than one kind.
    "(let [s (prev n (Two :a r :b (+ r 1.0)))
           n (Two :a (* 0.5 s.b) :b (generate (vox 4 3 1) (fn [p] (+ (texel s.a p.px) (texel r p.px)))))]
       (generate (vox 4 3 1) (fn [p] (- (texel n.a p.px) (texel n.b p.px)))))",
    "(let [v (generate (vox 4 3 1) (fn [p] (vec3 p.uvw.x h (texel r p.px)))) w (prev v v)] (+ v.z w.y))",
    "(let [v (generate (vox 4 3 1) (fn [p] (Of :n (+ p.px.x t) :b (< p.uvw.x 0.5) :x (texel r p.px))))
           w (prev v v)]
       (generate (vox 4 3 1) (fn [p] (let [q (texel w p.px)] (if q.b (float q.n) q.x)))))",
    "(let [e (generate (vox 4 3 1) (fn [p] (if (< (texel r p.px) 4.0) (Dead) (Alive)))) f (prev e e)]
       (generate (vox 4 3 1) (fn [p]
         (match (texel f p.px) ((Dead) 0) ((Alive) (match (texel e p.px) ((Dead) 1) ((Alive) 2)))))))",
    // Colours, of this tick and of the one before, mixed and with a number for each texel beside them.
    "(let [c (generate (vox 4 3 1) (fn [p] (rgba (texel r p.px) h 0.3 p.uvw.x))) d (prev e c)
           e (* 0.3 (+ c (* 0.7 d)))]
       e)",
    "(let [v (generate (vox 4 3 1) (fn [p] (Lit :c (rgb 0.1 (texel r p.px) h) :x (* 0.1 h)))) w (prev v v)]
       (generate (vox 5 2 1) (fn [p]
         (let [q (texel v (ivec3 1 0 0))] (* 0.3 (+ (sample w.c p.uvw) (* q.x (sample v.c p.uvw))))))))",
    // Of other sizes, larger and smaller ones in turn.
    "(let [a (generate (vox 9 7 1) (fn [p] (+ h (sample r p.uvw))))
           b (generate (vox 2 1 1) (fn [p] (+ h (sample a p.uvw))))
           c (generate (vox 5 3 2) (fn [p] (+ (sample b p.uvw) (sample (prev a a) p.uvw))))]
       (* 2.0 c))",
    "(let [a (generate (rel 1.0) (fn [p] (+ h p.uv.x))) b (generate (rel 0.5) (fn [p] (sample a p.uv)))]
       (generate (rel 1.0) (fn [p] (- (sample b p.uv) (texel (prev a a) p.px)))))",
    // The CPU reads one of them between two kernels.
    "(let [s (+ r (texel r (ivec3 1 1 0)))] (+ s (sum (prev s r))))",
    "(let [m (readback (sum r) 1.0)] (+ r m))",
    "(let [m (readback (mean r :else 0.0) 1.0 :delay 3)] (+ r m))",
    // Of many ticks before, always the same or another one in each tick (NATIVE-06, NATIVE-13).
    "(- (* 2.0 r) (delay (+ r 1.0) 0.03))",
    "(let [a (delay r (if (= (mod t 3) 0) 0.02 0.06) :max 0.05)] (+ (* 2.0 a) (prev a r)))",
    // Many that live at the same time.
    "(for-each [i (range 6)] (+ r (float i)))",
    "(for-each [i (range 3)] (let [s (+ (prev s r) (float i))] s))",
    "(for-each [i (range (mod t 4) :max 4)] (let [s (+ (prev s r) (float i))] s))",
    // Elements that leave the finite numbers in a tick of their own.
    "(* r (/ 1.0 (- h 3.0)))",
];

/// Two bodies, the second one swapped in for two ticks (kern.md section 8).
const SWAPPED: &[[&str; 2]] = &[
    ["(+ r 1.0)", "(- r 1.0)"],
    [
        "(* 2.0 (+ r 1.0))",
        "(let [a (+ r 1.0)] (+ (* 2.0 a) (sum a)))",
    ],
    ["(+ (* 2.0 r) (* 3.0 (+ r 1.0)))", "r"],
    [
        "(let [a (generate (vox 9 7 1) (fn [p] (+ h (sample r p.uvw))))] (sum a))",
        "(let [a (generate (vox 9 7 1) (fn [p] (- h (sample r p.uvw))))] (* 2.0 a))",
    ],
    [
        "(for-each [i (range 5)] (+ r (float i)))",
        "(for-each [i (range 2)] (- r (float i)))",
    ],
    // A raster in a cell goes along, by its name or by its content (SWAP-60), and into other kernels.
    [
        "(let [s (+ (* 0.5 (prev s r)) r)] s)",
        "(let [s (+ (* 0.5 (prev s r)) r)] (* 3.0 s))",
    ],
    [
        "(let [s (+ (* 0.5 (prev s r)) r)] s)",
        "(let [u (+ (* 0.5 (prev u r)) r)] (+ u (sum u)))",
    ],
    [
        "(for-each [i (range 3)] (let [s (+ (prev s r) (float i))] s))",
        "(for-each [i (range 4)] (let [u (+ (prev u r) (float i))] (- u r)))",
    ],
    [
        "(let [m (readback (mean r :else 0.0) 1.0 :delay 3)] (+ r m))",
        "(let [m (readback (mean r :else 0.0) 1.0 :delay 2)] (* r m))",
    ],
    ["(+ r (delay r 0.06))", "(- r (* 2.0 (delay r 0.02)))"],
];

fn whole(body: &str) -> String {
    format!(
        "(defenum Cell (Dead) (Alive)) (defrecord Two (a (Volume Float)) (b (Volume Float))) \
         (defrecord Of (n Int) (b Bool) (x Float)) (defrecord Lit (c Color) (x Float)) {BEGINS} {body})"
    )
}

/// Every program, by its text.
fn programs() -> impl Iterator<Item = String> {
    let swapped = SWAPPED.iter().map(|bodies| {
        let [before, after] = bodies.map(whole);
        format!("{before}\n;; === swap 3\n{after}\n;; === swap 5\n{before}")
    });
    STAY.iter().map(|body| whole(body)).chain(swapped)
}

fn of_size(text: &str, of: [u32; 2]) -> Program<'_> {
    Program {
        size: Size::Of(of[0], of[1]),
        ..Program::new(text)
    }
}

/// By what is shown, so that 0.0 and -0.0 are two.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

/// Brings each raster to the CPU as soon as a pass has given it, so that none waits in a buffer.
struct Brings(Gpu);

impl Device for Brings {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.0.texels(kernel, sides, outside)
    }
}

/// RASTER-09, PREV-01, TICK-02: a kernel reads the texels that its raster has in this tick, whatever lay in
/// the same buffer before, and those of the tick before where it asks for them. So every GPU gives what it
/// gives when no raster stays there; one made of software also gives what the CPU does, where a graphics
/// card may round otherwise (AN-03).
#[test]
fn no_raster_is_one_of_an_earlier_tick() {
    let programs: Vec<String> = programs().collect();
    for gpu in gpus() {
        let mut brings = Brings(gpu);
        // Twice, so that each finds the buffers of all the others.
        for text in programs.iter().chain(&programs) {
            let program = of_size(text, [6, 4]);
            let recording = Recording::of_block(text, 7);
            let without = run(&program, &recording);
            let with = run_on(&program, &recording, &mut brings.0);
            let brought = run_on(&program, &recording, &mut brings);
            assert_eq!(shown(&with), shown(&brought), "{text}");
            if brings.0.is_software() {
                assert_eq!(shown(&with), shown(&without), "{text}");
            }
        }
    }
}

/// They are programs that go on for all their ticks, also on a GPU.
#[test]
fn the_programs_give_values() {
    let gives = |outcome: &Outcome| matches!(outcome, Outcome::Values { .. });
    for text in programs() {
        let (program, recording) = (of_size(&text, [6, 4]), Recording::of_block(&text, 7));
        let without = run(&program, &recording);
        assert!(gives(&without), "{text}: {without:?}");
        for mut gpu in gpus() {
            let with = run_on(&program, &recording, &mut gpu);
            assert!(gives(&with), "{text}: {with:?}");
        }
    }
}

/// The bytes that a program moves in its last tick on a raster of so many texels, once its buffers are
/// there.
fn travelled(gpu: &mut Gpu, body: &str, [width, height]: [u32; 2]) -> Travelled {
    let text = format!(
        "(let [t (+ (prev t 0) 1) h (float t) r (generate (rel 1.0) (fn [p] (+ h p.uv.x)))] {body})"
    );
    let program = of_size(&text, [width, height]);
    let mut in_ticks = |ticks| {
        let begun = gpu.travelled();
        let outcome = run_on(&program, &Recording::ticks(ticks), gpu);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
        let ended = gpu.travelled();
        (ended.up - begun.up, ended.down - begun.down)
    };
    let [four, five] = [in_ticks(4), in_ticks(5)];
    Travelled {
        up: five.0 - four.0,
        down: five.1 - four.1,
    }
}

/// GPU-09: the texels of a raster go up with none of its readers, and come back only where the CPU reads
/// one; all else are the few words that say what a kernel computes and whether it did.
#[test]
fn only_what_the_cpu_needs_travels() {
    let [width, height] = [96, 64];
    let texels = u64::from(width * height * 4);
    // How many rasters of one number for each texel come back.
    let bodies = [
        ("(* 2.0 (+ (* 2.0 (+ r 1.0)) r))", 1),
        (
            "(let [s (generate (rel 1.0) (fn [p] (+ (texel r p.px) (texel (prev s r) p.px))))] s)",
            1,
        ),
        ("(let [s (+ (prev s r) r)] (count [s]))", 0),
        ("(let [s (+ (prev s r) r)] (size-of s))", 0),
        ("(count [(delay r 0.03)])", 0),
        ("(let [s (+ (prev s r) r)] (texel s (ivec2 1 1)))", 1),
        (
            "(let [v (generate (rel 1.0) (fn [p] (vec3 (texel r p.px) h h)))] v.x)",
            1,
        ),
        // The four channels of a colour, rounded there.
        (
            "(let [c (generate (rel 1.0) (fn [p] (rgb (texel r p.px) h 0.3)))
                   d (generate (rel 1.0) (fn [p] (* 0.7 (sample c p.uv))))]
               (* 0.3 (+ c d)))",
            4,
        ),
    ];
    for mut gpu in gpus() {
        for (body, back) in bodies {
            let Travelled { up, down } = travelled(&mut gpu, body, [width, height]);
            let words = 1024;
            assert!(up < words, "{body}: {up} bytes go up");
            let rest = down.checked_sub(back * texels);
            assert!(
                rest.is_some_and(|rest| rest < words),
                "{body}: {down} bytes come back"
            );
        }
    }
}

/// GPU-09, NUM-22: a number that is not finite in a raster stops nothing, whether the CPU reads that raster or not, and what
/// a cell takes of it (FINITE-08) it takes on the GPU: nothing comes back for it.
#[test]
fn a_number_that_is_not_finite_stops_nothing_and_stays_there() {
    let raster = "(generate (rel 1.0) (fn [p] (/ 1.0 (- h (float p.px.x)))))";
    // How many rasters of one number for each texel come back.
    let bodies = [
        (format!("(size-of {raster})"), 0),
        (format!("(let [s {raster}] (count [s s]))"), 0),
        (
            format!(
                "(let [s {raster}] (generate (rel 1.0) (fn [p] (* 0.0 (texel s (ivec2 5 0))))))"
            ),
            1,
        ),
        (
            format!("(let [r {raster} s (+ (* 0.5 (prev s r)) r)] (size-of s))"),
            0,
        ),
        (
            format!("(let [r {raster} s (+ (* 0.5 (prev s r)) r)] s)"),
            1,
        ),
    ];
    let ticks = 7;
    for (body, back) in bodies {
        // From its third tick on, a texel is divided by zero.
        let text = format!("(let [t (+ (prev t -3) 1) h (float t)] {body})");
        let program = of_size(&text, [96, 64]);
        let recording = Recording::ticks(ticks);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        for mut gpu in gpus() {
            let before = gpu.travelled();
            let with = run_on(&program, &recording, &mut gpu);
            assert_eq!(format!("{with:?}"), format!("{without:?}"), "{text}");
            let down = gpu.travelled().down - before.down;
            let texels = back * ticks as u64 * 96 * 64 * 4;
            let words = 1024 * ticks as u64;
            assert!(
                (texels..texels + words).contains(&down),
                "{text}: {down} bytes come back"
            );
        }
    }
}

/// Lets go of the GPU before it is asked once more than this, for a raster or for the texels of one.
struct Goes {
    gpu: Rc<RefCell<Gpu>>,
    after: usize,
    asked: Rc<Cell<usize>>,
}

/// A raster of [`Goes`].
#[derive(Debug)]
struct Read {
    there: Rc<dyn There>,
    goes: Goes,
}

impl std::fmt::Debug for Goes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Goes").field("asked", &self.asked).finish()
    }
}

impl Goes {
    fn is_asked(&self) {
        if self.asked.get() == self.after {
            self.gpu.borrow().destroy();
        }
        self.asked.update(|asked| asked + 1);
    }

    fn too(&self) -> Goes {
        Goes {
            gpu: Rc::clone(&self.gpu),
            after: self.after,
            asked: Rc::clone(&self.asked),
        }
    }
}

impl There for Read {
    fn kind(&self) -> Kind {
        self.there.kind()
    }

    fn len(&self) -> usize {
        self.there.len()
    }

    fn read(&self) -> Result<Texels, String> {
        self.goes.is_asked();
        self.there.read()
    }

    fn beyond(&self) -> Beyond {
        self.there.beyond()
    }

    fn as_any(&self) -> &dyn Any {
        self.there.as_any()
    }
}

impl Device for Goes {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.is_asked();
        self.gpu.borrow_mut().texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.is_asked();
        let mut kept = self.gpu.borrow_mut().keep(kernel, sides, outside)?;
        for of in &mut kept.texels {
            if let Computed::There(there) = of {
                let (there, goes) = (Rc::clone(there), self.too());
                *of = Computed::There(Rc::new(Read { there, goes }));
            }
        }
        Ok(kept)
    }
}

/// GPU-09: a GPU that goes between a kernel and the CPU that reads its raster stops the program with its
/// reason, and no texel is made up. A new one computes the program whole.
#[test]
fn a_gpu_that_goes_with_its_rasters_stops_the_program() {
    let text = "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (+ p.px.x t)))
                      s (+ (prev s r) r)] (+ (sum s) (texel r (ivec2 1 1))))";
    let program = of_size(text, [5, 3]);
    let recording = Recording::ticks(3);
    let whole = run(&program, &recording);
    assert!(matches!(&whole, Outcome::Values { ticks, .. } if ticks.len() == 3));
    let asked_until = |after| {
        let gpu = Gpu::best(|_| {}).expect("this computer has a GPU, if only one made of software");
        let mut goes = Goes {
            gpu: Rc::new(RefCell::new(gpu)),
            after,
            asked: Rc::default(),
        };
        let outcome = run_on(&program, &recording, &mut goes);
        (outcome, goes.asked.get())
    };
    let (all, asked) = asked_until(usize::MAX);
    assert_eq!(all, whole);
    // In each tick two rasters and the texels of both.
    assert_eq!(asked, 12);
    for after in 0..asked {
        match asked_until(after) {
            (Outcome::Stop { reason, .. }, asked) => {
                assert_eq!((reason.as_str(), asked), ("lost GPU", after + 1));
            }
            other => panic!("{after}: {other:?}"),
        }
    }
}
