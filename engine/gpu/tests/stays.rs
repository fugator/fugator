//! Rasters that stay on the GPU until the CPU needs one of their texels (GPU-09). What a program
//! gives is not stated here (AGENTS.md rule 30): the CPU gives the same. Nothing but the GPU computes a
//! raster here, so one that read what an earlier tick left in a buffer would give other bits.

#[path = "shared/gpus.rs"]
mod gpus;

use std::any::Any;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fugator::drawing::Drawing;
use fugator::kernel::{
    Beyond, Computed, Device, Given, Kept, Kernel, Kind, Outside, Parts, Refusal, There,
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
    // Two of one size, read one after the other, and not in the order in which they came.
    "(let [a (+ r h) b (- r h) c (* 2.0 b) d (* 3.0 a) e (- 1.0 b)] (- (* c d) e))",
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

/// Of so many rasters it gives one to the CPU, the one at this place among them, and the others stay there.
struct GivesOne {
    gpu: Gpu,
    of: usize,
    place: usize,
    kept: usize,
}

impl Device for GivesOne {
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
        self.kept += 1;
        match self.kept % self.of == self.place {
            true => self.gpu.texels(kernel, sides, outside).map(Kept::from),
            false => self.gpu.keep(kernel, sides, outside),
        }
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.gpu.end_a_tick()
    }
}

/// RASTER-09: what goes up for a kernel does so before all that waits begins. So it lies in no buffer that a kernel
/// before it still uses.
#[test]
fn what_goes_up_leaves_alone_what_waits() {
    for gpu in gpus() {
        let (of, place, kept) = (1, 1, 0);
        let mut gives = GivesOne {
            gpu,
            of,
            place,
            kept,
        };
        for text in programs() {
            let program = of_size(&text, [6, 4]);
            let recording = Recording::of_block(&text, 5);
            let all_stay = run_on(&program, &recording, &mut gives.gpu);
            for of in 2..=7 {
                for place in 0..of {
                    (gives.of, gives.place, gives.kept) = (of, place, 0);
                    let with = run_on(&program, &recording, &mut gives);
                    assert_eq!(shown(&with), shown(&all_stay), "{place} of {of}: {text}");
                }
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

/// Computes so many ticks of a program over a raster `r` of this size.
fn runs(gpu: &mut Gpu, body: &str, sides: [u32; 2], ticks: usize) {
    let text = format!(
        "(defrecord W (a (Texture Float)) (b (Texture Float))) (defrecord D (w W) (n Float))
         (let [t (+ (prev t 0) 1) h (float t) r (generate (rel 1.0) (fn [p] (+ h p.uv.x)))] {body})"
    );
    let outcome = run_on(&of_size(&text, sides), &Recording::ticks(ticks), gpu);
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{text}: {outcome:?}"
    );
}

/// The bytes that a program moves in its last tick on a raster of so many texels, once its buffers are
/// there.
fn travelled(gpu: &mut Gpu, body: &str, sides: [u32; 2]) -> Travelled {
    let mut in_ticks = |ticks| {
        let begun = gpu.travelled();
        runs(gpu, body, sides, ticks);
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
    // How many words for each texel come back: one for a number.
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
        // The four channels of a colour, rounded there to binary16: two in a word.
        (
            "(let [c (generate (rel 1.0) (fn [p] (rgb (texel r p.px) h 0.3)))
                   d (generate (rel 1.0) (fn [p] (* 0.7 (sample c p.uv))))]
               (* 0.3 (+ c d)))",
            2,
        ),
    ];
    for gpu in gpus() {
        // From the first tick on it computes as in all others.
        let mut gpu = gpu.that_waits();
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

/// SWAP-64, GPU-09: a swap that gives a raster in a cell another size brings it back once, as the CPU converts it; one that
/// leaves the size as it is brings nothing back.
#[test]
fn only_what_gets_another_size_comes_back_at_a_swap() {
    let version = |size: &str, by: &str| {
        format!(
            "(let [r (generate {size} (fn [p] p.uv.x))
                   s (generate {size} (fn [p] (+ {by} (texel (prev s r) p.px))))]
               (count [s]))"
        )
    };
    let texels = 96 * 64 * 4;
    for (size, back) in [("(pixels 96 64)", 0), ("(pixels 80 90)", texels)] {
        let [before, after] = [version("(pixels 96 64)", "0.5"), version(size, "0.25")];
        let text = format!("{before}\n;; === swap 3\n{after}");
        for mut gpu in gpus() {
            let [.., all, one_more] = [2, 3, 4, 5].map(|ticks| {
                let begun = gpu.travelled().down;
                let recording = Recording::of_block(&text, ticks);
                let outcome = run_on(&Program::new(&text), &recording, &mut gpu);
                let ends = matches!(outcome, Outcome::Values { .. });
                assert!(ends, "{text}: {outcome:?}");
                gpu.travelled().down - begun
            });
            let rest = all.checked_sub(back);
            assert!(
                rest.is_some_and(|rest| rest < 1024),
                "{size}: {all} bytes come back"
            );
            assert!(one_more - all < 1024, "{size}: again {one_more}");
        }
    }
}

/// GPU-09, NUM-22: a number that is not finite in a raster stops nothing, whether the CPU reads that raster or not, and what
/// a cell takes of it (FINITE-08) it takes on the GPU: nothing comes back for it.
#[test]
fn a_number_that_is_not_finite_stops_nothing_and_stays_there() {
    let raster = "(generate (rel 1.0) (fn [p] (/ 1.0 (- h (float p.px.x)))))";
    let color = "(generate (rel 1.0) (fn [p] (rgba p.uv.x 0.25 0.5 (/ 1.0 (- h (float p.px.x))))))";
    // How many words for each texel come back: one for a number, and one for two channels of a colour.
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
        (
            format!("(let [c {color} s (+ (* 0.5 (prev s c)) c)] (size-of s))"),
            0,
        ),
        (format!("(let [c {color} s (+ (* 0.5 (prev s c)) c)] s)"), 2),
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

/// What passes read and write comes round after a few ticks. From then on none of them is bound to its buffers anew, neither
/// where cells hold rasters nor where work goes to the device in the middle of a tick, as the CPU reads something there or as
/// there is so much of it.
#[test]
fn passes_are_bound_once() {
    let bodies = [
        "(let [s (+ (* 0.5 (prev s r)) (turned r 0.5))] s)",
        "(let [s (+ (* 0.5 (prev s r)) (turned r 0.5)) k (+ (* 0.25 (prev k s)) (* 0.5 s)) before (prev k r)
               l (select (> k 0.5) (turned before 0.25) k)]
           (- l s))",
        "(let [m (mean (turned r 0.5) :else 0.0) s (+ (* m (prev s r)) (turned (+ r m) m))] (+ s (sum s)))",
        "(let [all (for-each [k (range 5)] (let [s (+ (* 0.5 (prev s r)) (turned r (float k)))] s))]
           (fold r all (fn [a of] (+ (* 0.5 a) (* 0.5 of)))))",
        "(let [m (mean (fold r (for-each [k (range 2)] (layer r (float k))) (fn [a of] (+ (* 0.5 a) (* 0.5 of)))) :else 0.0)]
           (fold r (for-each [k (range 5)] (layer (+ r m) (float k))) (fn [a of] (+ (* 0.5 a) (* 0.5 of)))))",
        "(fold r (for-each [k (range 90)] (layer r (float k))) (fn [a of] (+ (* 0.5 a) (* 0.5 of))))",
    ];
    for body in bodies {
        let text = format!(
            "(defop turned [(x Float) (by Float)] -> Float (fold x (range 2) (fn [s i] (- (* by s) 0.25))))
             (defop layer [(r (Texture Float)) (k Float)] -> (Texture Float)
               (let [s (+ (* 0.5 (prev s r)) (turned r k))] (turned s 0.5)))
             (let [t (+ (prev t 0) 1) h (float t) r (generate (rel 1.0) (fn [p] (+ h (* 0.5 p.uv.x))))] {body})"
        );
        let program = of_size(&text, [48, 32]);
        for k in 0..gpus().len() {
            let [some, more] = [24, 48].map(|ticks| {
                let mut gpu = gpus().remove(k).that_waits();
                let outcome = run_on(&program, &Recording::ticks(ticks), &mut gpu);
                let ends = matches!(outcome, Outcome::Values { .. });
                assert!(ends, "{text}: {outcome:?}");
                gpu.bound()
            });
            assert!(some > 0, "{text}");
            assert_eq!(some, more, "{text}");
        }
    }
}

/// The passes of a tick go to the GPU together, when the CPU reads the value or the tick ends. What the CPU needs before goes
/// there with all that has come together until then: the texels of a raster, and whether a number is not finite of a cell
/// whose name the tick reads, as long as that holds something that is not (FINITE-16).
#[test]
fn the_passes_of_a_tick_go_to_the_gpu_together() {
    // How many times each tick goes there.
    let bodies = [
        ("(* 2.0 (+ (* 2.0 (+ r 1.0)) r))", 1),
        (
            "(let [s (prev (+ (* 2.0 r) 1.0) r) u (* 0.5 (+ s r))] (- u s))",
            1,
        ),
        ("(let [s (prev (+ (* 2.0 r) 1.0) r)] (size-of s))", 1),
        ("(let [a (+ r 1.0)] (+ (* 2.0 a) (sum a)))", 2),
        (
            "(let [s (+ (prev s r) r)] (* 2.0 (- (* 2.0 (+ s r)) s)))",
            1,
        ),
        (
            "(let [s (+ (prev s r) (/ r (- r r)))] (* 2.0 (- (* 2.0 (+ s r)) s)))",
            6,
        ),
        // Two cells take what light passes give that nobody else reads.
        (
            "(let [s (prev (+ (* 2.0 r) 1.0) r) u (prev (* 3.0 r) r)] (- u s))",
            1,
        ),
        (
            "(let [s (prev (+ (* 2.0 r) 1.0) r) u (prev (* 3.0 r) r)] (count [u s]))",
            1,
        ),
        (
            "(let [s (+ (prev s r) r) u (* 0.5 (+ s (prev u r)))] (- u s))",
            1,
        ),
        (
            "(let [s (+ (* 0.5 (prev s r)) r) u (+ (* 0.5 (prev u r)) s) v (+ (* 0.5 (prev v r)) u) w (+ (* 0.5 (prev w r)) v)
                   x (+ (* 0.5 (prev x r)) w) y (+ (* 0.5 (prev y r)) x)] (- y s))",
            1,
        ),
        (
            "(let [c (generate (rel 1.0) (fn [p] (rgba (texel r p.px) p.uv.x 0.5 1.0))) s (+ (* 0.5 (prev s c)) c)
                   u (generate (rel 1.0) (fn [p] (+ (* 0.5 (texel (prev u c) p.px)) (texel s p.px))))] (+ u s))",
            1,
        ),
        // So it is where another form stands between the name and what computes the raster, and for other states over one.
        (
            "(let [s (if (> (mod t 3) 0) (+ (* 0.5 (prev s r)) r) (* 2.0 r)) u (let [k (* 0.5 h)] (+ (* k (prev u r)) s))
                   v (reset-when (= t 3) (+ (* 0.5 (prev v r)) u)) w (match (or-else (at [(Some h)] 0) (None))
                     ((Some x) (+ (* 0.5 (prev w r)) (* x v))) ((None) r))] (- w s))",
            1,
        ),
        (
            "(let [k (+ (* 0.5 (prev s r)) r) s k u (smooth (+ (* 0.5 (prev u r)) s) 0.05) v (delay (+ u r) 0.05)
                   w (or-else (at (history (+ v r) :depth 2) 1) r)] (- w s))",
            1,
        ),
        // And where a cell holds a record of them, such as the state of a fluid, or a record in a record beside a number.
        (
            "(let [o (prev s (W :a r :b r)) s (W :a (+ (* 0.5 o.a) r) :b (+ (* 0.5 o.b) o.a))] (- s.a s.b))",
            1,
        ),
        (
            "(let [o (prev s (D :w (W :a r :b r) :n 1.0)) u o.w s (D :w (W :a (+ (* 0.5 u.a) r) :b (+ (* 0.5 u.b) u.a)) :n h) w s.w]
               (* s.n (- w.a w.b)))",
            1,
        ),
    ];
    for gpu in gpus() {
        // Else it hangs on the tick in which a thread has compiled the shader of several passes.
        let mut gpu = gpu.that_waits();
        for (body, times) in bodies {
            let mut in_ticks = |ticks| {
                let begun = gpu.handed_over();
                runs(&mut gpu, body, [96, 64], ticks);
                gpu.handed_over() - begun
            };
            let [four, five] = [in_ticks(4), in_ticks(5)];
            assert_eq!(five - four, times, "{body}");
        }
    }
}

/// A cell that takes now one raster and now another one, which both stand, costs no pass once the GPU has said that all in them
/// is finite: the CPU hears that with the next texels it reads, and waits for nothing else.
#[test]
fn what_is_known_to_be_finite_costs_no_pass() {
    let body = "(let [n (+ (prev n 0) 1) k (generate (rel 1.0) (fn [p] p.uv.y)) s (if (= (mod n 2) 0) k r)]
                  (+ (prev s k) (texel s (ivec2 1 1))))";
    let text = format!("(let [r (generate (rel 1.0) (fn [p] p.uv.x))] {body})");
    let program = of_size(&text, [96, 64]);
    for mut gpu in gpus() {
        let mut in_ticks = |ticks| {
            let begun = gpu.passes();
            let recording = Recording::ticks(ticks);
            let outcome = run_on(&program, &recording, &mut gpu);
            assert_eq!(outcome, run(&program, &recording));
            gpu.passes() - begun
        };
        let [six, nine] = [in_ticks(6), in_ticks(9)];
        // One for the sum that is shown.
        assert_eq!(nine - six, 3);
    }
}

/// A GPU that has to say of each drawing at once whether the CPU has to do it: no tick begins again.
struct Asks(Gpu);

impl Device for Asks {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.0.texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.0.keep(kernel, sides, outside)
    }

    fn draw(&mut self, drawing: &Drawing<'_>) -> Result<Vec<Computed>, Refusal> {
        self.0.draw(drawing)
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        self.0.end_a_tick()
    }
}

/// So they do where the CPU waits for a drawing: then the light passes run, too, that nobody has taken in, and nothing is left for
/// the end of the tick.
#[test]
fn who_waits_for_a_drawing_waits_for_all() {
    let text = "(defrecord V (pos Vec2) (color Color))
        (let [t (+ (prev t 0) 1) h (* 0.01 (float t))
              r (generate (rel 1.0) (fn [p] (fold h (range 2) (fn [s i] (+ s p.uv.x)))))
              m (mesh [(V :pos (vec2 h -0.75) :color (rgba 0.0 h 0.5 0.5)) (V :pos (vec2 0.9 -0.75) :color (rgba 0.0 0.2 0.5 0.5))
                       (V :pos (vec2 0.0 0.9) :color (rgba 0.0 0.2 h 0.5))])
              u (* 2.0 r) z (prev u r) y (prev (* 0.5 r) r) d (draw m)]
          [(size-of z) (size-of y) (size-of d)])";
    let program = of_size(text, [96, 64]);
    for gpu in gpus() {
        let mut gpu = Asks(gpu.that_waits());
        let mut in_ticks = |ticks| {
            let begun = gpu.0.handed_over();
            let recording = Recording::ticks(ticks);
            let outcome = run_on(&program, &recording, &mut gpu);
            assert_eq!(outcome, run(&program, &recording));
            gpu.0.handed_over() - begun
        };
        let [four, five] = [in_ticks(4), in_ticks(5)];
        assert_eq!(five - four, 1);
    }
}

/// Where the CPU makes the rasters of many passes, some of the work goes there before the others: their buffers do not all
/// wait for the end of the tick.
#[test]
fn much_that_goes_up_does_not_wait() {
    let sum = (0..10).fold("r".to_string(), |sum, k| format!("(+ f{k} (* 0.5 {sum}))"));
    let fills = (0..10).map(|k| format!("f{k} (fill (rel 1.0) (+ h {k}.0))"));
    let fills: Vec<String> = fills.collect();
    let text = format!(
        "(let [t (+ (prev t 0) 1) h (float t) r (generate (rel 1.0) (fn [p] (+ h p.uv.x))) {}] {sum})",
        fills.join(" ")
    );
    // 8 MiB each.
    let program = of_size(&text, [2048, 1024]);
    let without = run(&program, &Recording::ticks(2));
    for mut gpu in gpus() {
        let begun = gpu.handed_over();
        let with = run_on(&program, &Recording::ticks(2), &mut gpu);
        // Whole rasters are not printed.
        assert!(with == without && matches!(with, Outcome::Values { .. }));
        assert!(gpu.handed_over() - begun > 2);
    }
}

/// Lets go of the GPU before it is asked once more than this, for a raster or for the texels of one.
struct Goes {
    gpu: Arc<Mutex<Gpu>>,
    /// Whether it counts, too, when it is asked for what a pass says, and at the end of a tick.
    counts_all: bool,
    after: usize,
    asked: Arc<AtomicUsize>,
}

/// A raster of [`Goes`].
#[derive(Debug)]
struct Read {
    there: Arc<dyn There>,
    goes: Goes,
}

impl std::fmt::Debug for Goes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Goes").field("asked", &self.asked).finish()
    }
}

impl Goes {
    fn is_asked(&self) {
        if self.asked.fetch_add(1, Ordering::Relaxed) == self.after {
            self.gpu.lock().unwrap().destroy();
        }
    }

    fn reads(&self, there: Arc<dyn There>) -> Arc<dyn There> {
        let goes = self.too();
        Arc::new(Read { there, goes })
    }

    fn too(&self) -> Goes {
        Goes {
            gpu: Arc::clone(&self.gpu),
            asked: Arc::clone(&self.asked),
            ..*self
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
        if self.goes.counts_all {
            self.goes.is_asked();
        }
        self.there.beyond()
    }

    fn settled(&self, parts: Parts<'_>) -> Option<Result<Vec<Arc<dyn There>>, String>> {
        let settled = self.there.settled(parts)?;
        Some(settled.map(|all| {
            let all = all.into_iter().map(|there| self.goes.reads(there));
            all.collect()
        }))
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
        self.gpu.lock().unwrap().texels(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        self.is_asked();
        let mut kept = self.gpu.lock().unwrap().keep(kernel, sides, outside)?;
        for of in &mut kept.texels {
            if let Computed::There(there) = of {
                *of = Computed::There(self.reads(Arc::clone(there)));
            }
        }
        Ok(kept)
    }

    fn end_a_tick(&mut self) -> Result<(), String> {
        if self.counts_all {
            self.is_asked();
        }
        self.gpu.lock().unwrap().end_a_tick()
    }
}

/// What the program gives with a GPU that goes then, and how many times that was asked.
fn asked_until(after: usize, counts_all: bool, program: &Program<'_>) -> (Outcome, usize) {
    let gpu = Gpu::best(|_| {}).expect("this computer has a GPU, if only one made of software");
    let mut goes = Goes {
        gpu: Arc::new(Mutex::new(gpu)),
        counts_all,
        after,
        asked: Arc::default(),
    };
    let outcome = run_on(program, &Recording::ticks(3), &mut goes);
    (outcome, goes.asked.load(Ordering::Relaxed))
}

/// GPU-09: a GPU that goes between a kernel and the CPU that reads its raster stops the program with its
/// reason, and no texel is made up. A new one computes the program whole.
#[test]
fn a_gpu_that_goes_with_its_rasters_stops_the_program() {
    let of_a_tick = 4;
    let program = |r: &str, s: &str| {
        format!(
            "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] {r})) s {s}] (+ (sum s) (texel r (ivec2 1 1))))"
        )
    };
    let heavy = |x: &str, y: &str| format!("(fold {x} (range 2) (fn [a i] (+ a {y})))");
    let s = heavy("(texel r p.px)", "(texel (prev s r) p.px)");
    let programs = [
        // At once.
        (
            program(
                &heavy("p.px.x", "t"),
                &format!("(generate (rel 1.0) (fn [p] {s}))"),
            ),
            1,
        ),
        // Where a light pass waits, once the CPU reads what it gives in that tick.
        (program("(+ p.px.x t)", "(+ (prev s r) r)"), of_a_tick),
    ];
    for (text, within) in &programs {
        let program = of_size(text, [5, 3]);
        let whole = run(&program, &Recording::ticks(3));
        assert!(
            matches!(&whole, Outcome::Values { ticks, .. } if ticks.len() == 3),
            "{whole:?}\n{text}"
        );
        let (all, asked) = asked_until(usize::MAX, false, &program);
        assert_eq!(all, whole);
        // In each tick two rasters and the texels of both.
        assert_eq!(asked, 3 * of_a_tick);
        for after in 0..asked {
            match asked_until(after, false, &program) {
                (Outcome::Stop { reason, .. }, asked) => {
                    let ends = (after / within + 1) * within;
                    assert_eq!(reason, "lost GPU");
                    assert!((after + 1..=ends).contains(&asked), "{after}: {asked}");
                }
                other => panic!("{after}: {other:?}\n{text}"),
            }
        }
    }
}

/// GPU-09: so does one that goes while passes wait for the end of the tick, before the CPU has heard what they say. Only where
/// nothing is left to do for it, the tick gives what it gives with one that stays.
#[test]
fn a_gpu_that_goes_with_work_that_waits_stops_the_program() {
    let text =
        "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (/ 1.0 (float (- p.px.x t)))))
                      s (+ (prev s r) r) u (+ (prev u s) s)] (count [u]))";
    let program = of_size(text, [5, 3]);
    let whole = run(&program, &Recording::ticks(3));
    assert!(matches!(whole, Outcome::Values { .. }), "{whole:?}");
    let (all, asked) = asked_until(usize::MAX, true, &program);
    assert_eq!(format!("{all:?}"), format!("{whole:?}"));
    let mut stops = 0;
    for after in 0..asked {
        match asked_until(after, true, &program) {
            (Outcome::Stop { reason, .. }, _) => {
                assert_eq!(reason, "lost GPU");
                stops += 1;
            }
            (values, _) => assert_eq!(format!("{values:?}"), format!("{whole:?}"), "{after}"),
        }
    }
    assert!(stops + 3 >= asked, "{stops} of {asked}");
}

/// GPU-16: whether a texel needs a reader of a port for which the engine has no value is asked at once, also where the texels
/// stay there: so the program stops where the CPU does.
#[test]
fn a_reader_without_a_value_stops_only_where_a_texel_needs_it() {
    for (width, is_needed) in [(9, false), (10, true)] {
        let text = format!(
            "(defenum E (A) (B Int))
             (let [o (send (A) -> z)
                   r (generate (vox {width} 1 1) (fn [p]
                       (if (< p.px.x 9) p.px.x (match (port main z :init 1) ((A) 1) ((B n) 2)))))]
               (size-of (prev r r)))"
        );
        let two = Recording::ticks(2);
        let expected = run(&Program::new(&text), &two);
        assert_eq!(matches!(expected, Outcome::Stop { .. }), is_needed);
        for mut gpu in gpus() {
            let given = run_on(&Program::new(&text), &two, &mut gpu);
            assert_eq!(given, expected, "{width}");
        }
    }
}

/// GPU-09: so does one that goes at the end of a tick, where until then nobody asked for anything that the tick computes.
#[test]
fn a_gpu_that_goes_at_the_end_of_a_tick_stops_the_program() {
    let text = "(let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (+ p.px.x t))) s (prev r r)] (size-of s))";
    let program = of_size(text, [5, 3]);
    let (all, asked) = asked_until(usize::MAX, true, &program);
    assert!(matches!(all, Outcome::Values { .. }), "{all:?}");
    assert_eq!(asked, 6);
    for after in 0..asked {
        let (given, _) = asked_until(after, true, &program);
        let stops = matches!(&given, Outcome::Stop { reason, .. } if reason == "lost GPU");
        assert!(stops, "{after}: {given:?}");
    }
}
