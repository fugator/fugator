//! Rasters whose texels stay on the device that computed them (`Device::keep`): the next kernels read
//! them there, and the CPU has them once it needs one of them. What a program gives is not stated here
//! (AGENTS.md rule 30), only that it is the same with a device and without one.

#[path = "shared/device.rs"]
mod device;
#[path = "shared/not_finite.rs"]
mod not_finite;
#[path = "shared/pools.rs"]
mod pools;
#[path = "shared/rasters.rs"]
mod rasters;
#[path = "shared/specs.rs"]
mod specs;
#[path = "shared/trusts.rs"]
mod trusts;

use std::any::Any;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fugator::glance::Looked;
use fugator::kernel::{
    Beyond, Computed, Device, Given, Goes, Kept, Kernel, Kind, NEVER, Outside, Parts, Raster,
    Refusal, Slice, There,
};
use fugator::mode::Mode;
use fugator::play::{Host, Incoming, Seen, play};
use fugator::{Finding, Outcome, Program, Recording, Texels, Tick, run, run_on};

/// Computes the steps of a kernel on the CPU and keeps the texels for itself.
#[derive(Default)]
struct Keeps {
    counts: Arc<Counts>,
}

#[derive(Default, Debug)]
struct Counts {
    /// How many rasters it has kept.
    kept: AtomicUsize,
    /// How many of them someone has read, and how often someone has asked for some, or for what is computed anew.
    read: AtomicUsize,
    asked: AtomicUsize,
    /// How many texels that were.
    texels: AtomicUsize,
    /// How often someone has asked whether a number is not finite.
    wondered: AtomicUsize,
    /// Whether it puts others in the place of such numbers itself, and for how many rasters it has.
    settles: AtomicBool,
    settled: AtomicUsize,
    /// Whether it computes nothing in a single row.
    refuses_rows: AtomicBool,
    /// From how many rasters on it computes nothing, where it does not.
    refuses_from: Mutex<Option<usize>>,
    /// How often that was.
    refused: AtomicUsize,
    /// How many it can give before it is gone, where it goes.
    goes_after: Mutex<Option<usize>>,
}

/// What the device keeps of a raster.
#[derive(Debug)]
struct Mine {
    texels: Texels,
    counts: Arc<Counts>,
}

impl Mine {
    fn slice(&self) -> Slice<'_> {
        match &self.texels {
            Texels::Int(texels) => Slice::Int(texels),
            Texels::Float(texels) => Slice::Float(texels),
            Texels::Bool(texels) => Slice::Bool(texels),
            Texels::Vector(_) | Texels::Others(_) => {
                unreachable!("a kernel gives numbers and bits alone")
            }
        }
    }
}

impl There for Mine {
    fn kind(&self) -> Kind {
        self.slice().kind()
    }

    fn len(&self) -> usize {
        self.slice().len()
    }

    fn read(&self) -> Result<Texels, String> {
        let read = self.counts.read.load(Ordering::Relaxed);
        if *self.counts.goes_after.lock().unwrap() == Some(read) {
            return Err("it went".to_string());
        }
        self.counts.read.store(read + 1, Ordering::Relaxed);
        self.counts.texels.fetch_add(self.len(), Ordering::Relaxed);
        Ok(self.texels.clone())
    }

    fn read_all(&self, all: &[&Arc<dyn There>]) -> Result<Vec<Texels>, String> {
        self.counts.asked.fetch_add(1, Ordering::Relaxed);
        all.iter().map(|of| of.read()).collect()
    }

    fn beyond(&self) -> Beyond {
        self.counts.wondered.fetch_add(1, Ordering::Relaxed);
        Beyond::of(&self.texels)
    }

    fn settled(&self, parts: Parts<'_>) -> Option<Result<Vec<Arc<dyn There>>, String>> {
        if !self.counts.settles.load(Ordering::Relaxed) {
            return None;
        }
        self.counts.settled.fetch_add(1, Ordering::Relaxed);
        let rows = |of: &[Slice<'_>]| -> Vec<Vec<f32>> {
            let rows = of.iter().map(|&of| match here(of) {
                Slice::Float(row) => row.to_vec(),
                _ => unreachable!("they are numbers of `Float`"),
            });
            rows.collect()
        };
        let (mut of, others) = (rows(parts.of), parts.others.map(rows));
        let goes = |x: f32| match parts.goes {
            Goes::NotFinite => !x.is_finite(),
            Goes::Never => x.to_bits() == NEVER,
        };
        for texel in 0..self.len() {
            if of.iter().any(|row| goes(row[texel])) {
                for (k, row) in of.iter_mut().enumerate() {
                    let other = others.as_ref().map(|others| others[k][texel]);
                    row[texel] = other.unwrap_or(parts.instead);
                }
            }
        }
        let of = of.into_iter().map(|row| {
            let counts = Arc::clone(&self.counts);
            Arc::new(Mine {
                texels: Texels::Float(row),
                counts,
            }) as Arc<dyn There>
        });
        Some(Ok(of.collect()))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// These texels, wherever they lie.
fn here(of: Slice<'_>) -> Slice<'_> {
    match of {
        Slice::There(there) => {
            let mine = there.as_any().downcast_ref::<Mine>();
            mine.expect("it is").slice()
        }
        of => of,
    }
}

impl Keeps {
    /// One that puts others in the place of numbers that are not finite itself.
    fn that_settles() -> Keeps {
        let device = Keeps::default();
        device.counts.settles.store(true, Ordering::Relaxed);
        device
    }

    fn computes(
        &self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        if self.counts.refuses_rows.load(Ordering::Relaxed) && matches!(sides, [_, 1]) {
            return Err(Refusal::TooLarge);
        }
        let from = *self.counts.refuses_from.lock().unwrap();
        if from.is_some_and(|from| outside.rasters.len() >= from) {
            self.counts.refused.fetch_add(1, Ordering::Relaxed);
            return Err(Refusal::TooLarge);
        }
        let rasters = outside.rasters.iter();
        let rasters = rasters.map(|&raster| Raster {
            texels: here(raster.texels),
            ..raster
        });
        let outside = Outside {
            rasters: &rasters.collect::<Vec<_>>(),
            ..outside
        };
        let all = sides.iter().map(|&side| side as usize).product();
        Ok(kernel.trace(sides, outside, 0..all).given)
    }
}

impl Device for Keeps {
    fn texels(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Given, Refusal> {
        self.counts.asked.fetch_add(1, Ordering::Relaxed);
        self.computes(kernel, sides, outside)
    }

    fn keep(
        &mut self,
        kernel: &Kernel,
        sides: &[u32],
        outside: Outside<'_>,
    ) -> Result<Kept, Refusal> {
        let Given { texels, needed } = self.computes(kernel, sides, outside)?;
        (self.counts.kept).fetch_add(texels.len(), Ordering::Relaxed);
        let texels = texels.into_iter().map(|texels| {
            let counts = Arc::clone(&self.counts);
            Computed::There(Arc::new(Mine { texels, counts }))
        });
        Ok(Kept {
            texels: texels.collect(),
            needed,
        })
    }
}

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

/// RASTER-09, GPU-11: wherever the texels lie, a program gives the same, also where a number is not finite (NUM-22).
#[test]
fn a_program_gives_the_same_where_its_rasters_stay() {
    let sides = ["", ":domain :gpu"];
    let of_pools = sides.into_iter().flat_map(|side| {
        let read = pools::programs(side).chain(pools::heard(side));
        read.chain(pools::swapped(side))
    });
    let of_pools = of_pools.chain(pools::in_a_raster());
    for text in rasters::all_programs().chain(of_pools) {
        let program = rasters::program(&text);
        let recording = Recording::of_block(&text, 4);
        let without = run(&program, &recording);
        let with = run_on(&program, &recording, &mut Keeps::default());
        assert_eq!(shown(&with), shown(&without), "{text}");
    }
}

/// NUM-22, FINITE-05 to FINITE-17, STATE-43, STATE-44, EVERY-02: a number that is not finite is the same to a kernel as to
/// the walk, and so is what a cell takes of it, what stands for a part that was never finite and what a name shows then,
/// also where the texels stay on the device.
#[test]
fn a_number_that_is_not_finite_is_the_same_on_a_device() {
    let mut others = 0;
    for text in not_finite::programs() {
        let program = not_finite::program(&text);
        let recording = not_finite::recording(&text);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        others += usize::from(["NaN", "inf"].iter().any(|x| shown(&without).contains(x)));
        let with = run_on(&program, &recording, &mut device::StepByStep::default());
        assert_eq!(shown(&with), shown(&without), "{text}");
        let with = run_on(&program, &recording, &mut Keeps::default());
        assert_eq!(shown(&with), shown(&without), "it stays, {text}");
    }
    assert!(others > 50, "{others} programs show such a number");
}

/// Feedbacks over `r` whose names someone reads, `b` over which begin. A colour is also infinite where it is beyond the largest
/// number of its format (RASTER-50).
const FEEDBACKS: [&str; 7] = [
    "(let [s (+ (* 0.5 (prev s b)) r)] s)",
    "(let [s (generate (rel 1.0) (fn [p] (+ (* 0.5 (texel (prev s b) p.px)) (/ (texel r p.px) (float (- t p.px.x 5))))))] (* 2.0 s))",
    "(let [c (generate (rel 1.0) (fn [q] (rgba 0.5 0.25 q.uv.x 1.0)))
           s (+ (* 0.5 (prev s c)) (generate (rel 1.0) (fn [p]
               (rgba (texel r p.px) (if (> t p.px.x) 50000.0 0.5) (/ 1.0 (float (- t p.px.x 5))) 1.0))))]
       (generate (rel 1.0) (fn [p] (let [c (texel s p.px)] (+ (+ c.r c.g) c.b)))))",
    "(let [v (generate (rel 1.0) (fn [q] (vec2 q.uv.x 2.0)))
           s (mix (prev s v) (generate (rel 1.0) (fn [p] (vec2 (texel r p.px) (/ 1.0 (float (- t p.px.y 5)))))) 0.25)]
       (generate (rel 1.0) (fn [p] (length (texel s p.px)))))",
    "(let [m (generate (rel 1.0) (fn [q] (P :a q.uv.x :v (vec2 1.0 2.0) :n 1)))
           s (generate (rel 1.0) (fn [p] (let [o (texel (prev s m) p.px)]
               (P :a (/ o.a (float (- t p.px.x 6))) :v (* (texel r p.px) o.v) :n (+ o.n 1)))))]
       (generate (rel 1.0) (fn [p] (let [o (texel s p.px)] (+ (+ o.a o.v.x) (float o.n))))))",
    "(let [xs (for-each [k (range 3)] (let [s (+ (* 0.5 (prev s b)) (* (float k) r))] (+ s 1.0)))] (at xs 1))",
    "(let [s (select (generate (rel 1.0) (fn [p] (= (mod (+ t p.px.x) 3) 0))) (prev s b) r)] s)",
];

/// The same where another form stands between the name and what computes the raster, and other states over one.
const BEHIND: [&str; 11] = [
    "(let [s (if (> (mod t 5) 0) (+ (* 0.5 (prev s b)) z) (* 2.0 b))] s)",
    "(let [s (let [h (/ (float t) 8.0)] (+ (* h (prev s b)) z))] s)",
    "(let [s (trail (prev s b) z)] s)",
    "(let [s (reset-when (= t 6) (+ (* 0.5 (prev s b)) z))] s)",
    "(let [s (smooth (+ (* 0.5 (prev s b)) z) 0.05)] s)",
    "(let [u (+ (* 0.5 (prev s b)) z) s u] (+ s u))",
    "(let [s (match (if (= (mod t 2) 0) (One) (Two 0.5)) ((One) (+ (* 0.5 (prev s b)) z)) ((Two x) (+ (* x (prev s b)) z)))] s)",
    "(let [xs (for-each [k (range 3)] (let [s (trail (prev s b) (if (= k 1) z r))] (+ s 1.0)))] (at xs 1))",
    "(delay (+ z r) 0.05)",
    "(sum-of (history (+ z r) :depth 3) b)",
    "(let [xs (for-each [k (range 2)] (delay (* z (float k)) 0.05))] (or-else (at xs 1) b))",
];

/// The same where the cell holds a record of rasters, also one in another one and one with a number beside them.
const IN_RECORDS: [&str; 8] = [
    "(let [o (prev s (W :a b :b b)) s (W :a (+ (* 0.5 o.a) z) :b (+ (* 0.5 o.b) o.a))] (+ s.a s.b))",
    "(let [s (moved (prev s (W :a b :b b)) z r)] (- s.a s.b))",
    "(let [o (prev s (D :w (W :a b :b r) :n 1.0)) u o.w
           s (D :w (W :a (+ (* 0.5 u.a) z) :b (+ (* 0.5 u.b) r)) :n (/ 1.0 (float (- t 4)))) w s.w]
       (* s.n (+ w.a w.b)))",
    "(let [xs (for-each [k (range 3)] (let [s (moved (prev s (W :a b :b r)) (if (= k 1) z r) r)] (+ s.a s.b)))] (at xs 1))",
    "(let [s (if (> (mod t 5) 0) (moved (prev s (W :a b :b b)) z r) (W :a r :b b))] (+ s.a s.b))",
    "(let [o (delay (W :a z :b r) 0.05)] (+ o.a o.b))",
    // Only one of the elements comes to it.
    "(let [xs (for-each [k (range 3)] (if (= k 1) (let [s (W :a z :b r) o (prev s (W :a b :b b))] (+ s.a o.b)) b))] (at xs 1))",
    "(let [xs (for-each [k (range (+ 2 (mod t 2)))] (if (= k 1) (let [o (prev s b) s (+ (* 0.5 o) z)] (- s o)) b))] (at xs 1))",
];

fn feedback(of: &str) -> String {
    format!(
        "(defrecord P (a Float) (v Vec2) (n Int)) (defenum E (One) (Two (x Float)))
         (defrecord W (a (Texture Float)) (b (Texture Float))) (defrecord D (w W) (n Float))
         (defop moved [(o W) (z (Texture Float)) (r (Texture Float))] -> W (W :a (+ (* 0.5 o.a) z) :b (- (* 0.5 o.b) (* 0.25 o.a))))
         (defop trail [(a (Texture Float)) (r (Texture Float))] -> (Texture Float) (+ (* 0.5 a) r))
         (defop sum-of [(all (List (Texture Float))) (b (Texture Float))] -> (Texture Float) (fold b all (fn [a x] (+ a x))))
         (let [t (+ (prev t 0) 1) r (generate (rel 1.0) (fn [p] (+ (float t) p.uv.x))) b (generate (rel 1.0) (fn [p] p.uv.y))
               z (generate (rel 1.0) (fn [p] (/ (float t) (float (- t p.px.x 5)))))]
           {of})"
    )
}

/// FINITE-08, FINITE-16: whether a cell keeps something of what it holds only the device can say, and the CPU would have to wait
/// for that. Once all that the cell holds is finite the kernel keeps it itself, and nobody asks.
#[test]
fn nobody_asks_whether_a_cell_keeps_something() {
    for of in FEEDBACKS.into_iter().chain(BEHIND).chain(IN_RECORDS) {
        let text = feedback(of);
        let program = not_finite::program(&text);
        let asked_in = |mut device: Keeps, ticks| {
            let recording = Recording::ticks(ticks);
            let with = run_on(&program, &recording, &mut device);
            assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
            assert_eq!(shown(&with), shown(&run(&program, &recording)), "{text}");
            [&device.counts.wondered, &device.counts.asked].map(|of| of.load(Ordering::Relaxed))
        };
        let asked_in_both = |ticks| {
            let [wondered, _] = asked_in(Keeps::default(), ticks);
            (wondered, asked_in(Keeps::that_settles(), ticks))
        };
        let (few, many) = (asked_in_both(2), asked_in_both(9));
        assert_eq!((few.0, few.1[0]), (many.0, many.1[0]), "{text}");
        // What the CPU reads is the picture of each tick at most.
        assert!(many.1[1] - few.1[1] <= 7, "{few:?} {many:?} {text}");
    }
}

/// INCR-06, FINITE-16: what shows a cell stands only as long as that holds it. Whether something stands no program can see: a
/// function gives the same for an argument that it does not read, whether that is one number or another one in each tick, and
/// with the second one nothing stands.
#[test]
fn what_a_cell_shows_stands_only_as_long_as_that_holds_it() {
    let of_each = [
        ["x", "b", "s"],
        ["(W :a x :b b)", "(W :a b :b b)", "s.a"],
        ["(W :a b :b x)", "(W :a b :b b)", "(+ s.a s.b)"],
        [
            "(D :w (W :a x :b b) :n (/ 1.0 (float (- k 1))))",
            "(D :w (W :a b :b b) :n 1.0)",
            "(+ s.n s.w.a)",
        ],
    ];
    for [gives, begins, shows] in of_each {
        // In some of the ticks another texel of it is not finite, and only in some the cell comes to hold it.
        let of = |argument: &str| {
            feedback(&format!(
                "(let [k (/ t 4) f (fn [u] (let [x (generate (rel 1.0) (fn [p] (if (= (+ p.px.x 1) k) (/ 1.0 0.0) (+ p.uv.x (float k)))))] {gives}))]
                   (reset-when (= (mod t 4) 2) (let [s (f {argument}) d (if (= t 1) (prev s {begins}) {begins})] {shows})))"
            ))
        };
        let [stands, never] = [of("1"), of("t")].map(|text| {
            let program = not_finite::program(&text);
            let recording = Recording::ticks(14);
            let without = run(&program, &recording);
            assert!(
                matches!(without, Outcome::Values { .. }),
                "{text}: {without:?}"
            );
            let with = run_on(&program, &recording, &mut Keeps::that_settles());
            assert_eq!(shown(&with), shown(&without), "{text}");
            let Outcome::Values { ticks, .. } = without else {
                unreachable!("it has values");
            };
            format!("{ticks:?}")
        });
        assert_eq!(stands, never, "{gives}");
    }
}

/// So it does where the device does not take what the cell holds beside all that the kernel reads: then the cell takes it as it
/// takes any other raster, and nobody asks either.
#[test]
fn a_cell_keeps_the_same_where_its_raster_is_too_much_for_the_device() {
    for of in FEEDBACKS {
        let text = feedback(of);
        let program = not_finite::program(&text);
        let recording = Recording::ticks(9);
        let without = shown(&run(&program, &recording));
        let values_from = |from: usize| {
            let mut device = Keeps::default();
            *device.counts.refuses_from.lock().unwrap() = Some(from);
            let with = run_on(&program, &recording, &mut device);
            let has_values = matches!(with, Outcome::Values { .. });
            assert!(!has_values || shown(&with) == without, "{from}, {text}");
            let counts = [&device.counts.refused, &device.counts.wondered];
            has_values.then(|| counts.map(|of| of.load(Ordering::Relaxed)))
        };
        let of_all: Vec<_> = (1..40).filter_map(values_from).collect();
        let [_, with_all] = *of_all.last().expect("there is one");
        assert!(
            of_all.iter().any(|&[refused, _]| refused > 0),
            "{text}: {of_all:?}"
        );
        assert!(
            of_all.iter().all(|&[_, asked]| asked == with_all),
            "{text}: {of_all:?}"
        );
    }
}

/// So it does where its raster gets another size, and where in the lane beside it another one comes, stands or moves while it
/// begins anew (FINITE-16, RESET-02).
#[test]
fn a_cell_keeps_the_same_in_another_size_and_beside_other_lanes() {
    let of_a_size =
        "(let [t (+ (prev t 0) 1) n (if (< t 4) 4 3) b (generate (pixels n 2) (fn [p] 5.0))
              s (generate (pixels n 2) (fn [p]
                (if (and (= t 4) (= p.px.y 1)) (/ 1.0 0.0) (+ (float t) (* 10.0 (float p.px.y))))))
              d (prev s b)]
          (generate (size-of s) (fn [p] (+ (texel s p.px) (* 100.0 (texel d p.px))))))";
    let of_lanes = |lanes: &str, begins: usize| {
        format!(
            "(let [t (+ (prev t 0) 1) e (generate (rel 1.0) (fn [p] 1.0))
                  all (for-each [i {lanes}]
                    (let [k (if (and (= i 0) (> t {begins})) 2 9)]
                      (reset-when (and (= i 0) (= t 6))
                        (let [r (generate (rel 1.0) (fn [p] (if (= (+ p.px.x 1) k) (/ 1.0 0.0) p.uv.x)))
                              s (prev r (generate (rel 1.0) (fn [q] 3.0)))]
                          (generate (rel 1.0) (fn [p] (+ (texel r p.px) (texel s p.px))))))))]
               (+ (or-else (at all 0) e) (or-else (at all 1) e)))"
        )
    };
    let of_an_operator = "(let [t (+ (prev t 0) 1)
              a (generate (rel 1.0) (fn [p] (if (= p.px.x (mod t 4)) (/ 1.0 0.0) p.uv.x)))
              all (for-each [i (range 2)]
                (let [r (+ a (float i)) s (prev r (generate (rel 1.0) (fn [q] 3.0)))] (+ r s)))]
          (+ (or-else (at all 0) a) (* 10.0 (or-else (at all 1) a))))";
    let behind_an_if = of_a_size
        .replace("s (generate", "s (if (> t 99) b (generate")
        .replace("(float p.px.y))))))", "(float p.px.y)))))))");
    let programs = [
        of_a_size.to_string(),
        behind_an_if,
        of_an_operator.to_string(),
        of_lanes("(range (if (< t 5) 1 2) :max 2)", 2),
        of_lanes("(range 2)", 3),
    ];
    for text in programs {
        let program = not_finite::program(&text);
        let recording = Recording::ticks(9);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        let with = run_on(&program, &recording, &mut Keeps::default());
        assert_eq!(shown(&with), shown(&without), "{text}");
    }
}

/// RASTER-58: a live change gives the cell another size, which the CPU brings about. The cases that it holds lie there then, and
/// those of the start value on the device. That is asked for, as a number of the raster was never finite (FINITE-08).
#[test]
fn a_cell_takes_the_cases_of_an_enum_from_both_sides() {
    let of = |size: &str| {
        let body = |x: &str| {
            format!("(generate (rel {size}) (fn [p] (K :e (if (= p.px.x t) (One) (Two)) :x {x})))")
        };
        format!(
            "(defenum E (One) (Two)) (defrecord K (e E) (x Float))
             (let [t (+ (prev t 0) 1) b {} s {} d (prev s b)]
               (generate (size-of d)
                 (fn [p] (let [b (texel d p.px)] (+ b.x (match b.e ((One) 1.0) ((Two) 2.0)))))))",
            body("(float t)"),
            body("(if (= p.px.x 1) (/ 1.0 0.0) (float t))"),
        )
    };
    let text = format!("{}\n;; === swap 4\n{}", of("1.0"), of("0.5"));
    let program = not_finite::program(&text);
    let recording = Recording::ticks(8);
    let with = run_on(&program, &recording, &mut Keeps::default());
    assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
    assert_eq!(shown(&with), shown(&run(&program, &recording)), "{text}");
}

/// What was too much for the device once is not tried again in each tick, where a kernel stays.
#[test]
fn what_was_too_much_once_is_not_tried_again() {
    for of in FEEDBACKS
        .iter()
        .filter(|of| of.starts_with("(let [s (generate"))
    {
        let text = feedback(of);
        let program = not_finite::program(&text);
        let refused = |from: usize| {
            [6, 9].map(|ticks| {
                let mut device = Keeps::default();
                *device.counts.refuses_from.lock().unwrap() = Some(from);
                let with = run_on(&program, &Recording::ticks(ticks), &mut device);
                let has_values = matches!(with, Outcome::Values { .. });
                has_values.then(|| device.counts.refused.load(Ordering::Relaxed))
            })
        };
        let of_all: Vec<_> = (1..40).map(refused).collect();
        let is_once = |of: &[Option<usize>; 2]| of[0] == of[1] && of[0].is_some_and(|all| all > 0);
        assert!(of_all.iter().any(is_once), "{text}: {of_all:?}");
    }
}

/// STATE-24, STATE-27: a `smooth` that has arrived gives its value as it is, so it compares the texels, also where
/// these are there or a record holds them, and where a method of the program mixes them (IFACE-28, RASTER-32).
#[test]
fn what_a_method_of_the_program_smooths_is_the_same_where_it_stays() {
    const NUMBER: &str = "(+ p.px.x (if (< t 3) 1 t))";
    let of_texels = [
        ("Int", NUMBER.to_string()),
        ("IVec2", format!("(ivec2 p.px.x {NUMBER})")),
        ("R", format!("(R :x {NUMBER} :y (if (< t 2) 0.25 p.uvw.x))")),
        ("Bool", "(< p.px.x t)".to_string()),
    ];
    let own = |of: &str| format!("(instance Lerp {of} (lerp [a b w] (if (< w 0.5) b a)))");
    for (of, texel) in of_texels {
        let raster = format!("(generate (vox 3 1 1) (fn [p] {texel}))");
        let volume = format!("(Volume {of})");
        let held = format!("(defrecord Held (of {volume}) (n Int))");
        for (instances, value) in [
            (own(of), raster.clone()),
            (own(&volume), raster.clone()),
            (
                format!("{held} (derive Lerp Held) {}", own(&volume)),
                format!("(Held :of {raster} :n 1)"),
            ),
            (
                format!("{held} {}", own("Held")),
                format!("(Held :of {raster} :n 1)"),
            ),
        ] {
            // The other field of `Held` needs one, too.
            let numbers = match instances.contains("Lerp Int ") {
                true => "",
                false => "(instance Lerp Int (lerp [a b w] b))",
            };
            let text = format!(
                "(defrecord R (x Int) (y Float))\n{numbers} {instances}\n\
                 (let [t (+ (prev t 0) 1)] (smooth {value} 0.1))"
            );
            let program = Program::new(&text);
            let recording = Recording::ticks(5);
            let without = run(&program, &recording);
            assert!(
                matches!(without, Outcome::Values { .. }),
                "{text}: {without:?}"
            );
            let with = run_on(&program, &recording, &mut Keeps::default());
            assert_eq!(shown(&with), shown(&without), "{text}");
        }
    }
}

/// RASTER-50: the channels of a colour that stays there have their format already, and nobody rounds them after.
#[test]
fn a_colour_stays_there_in_its_format() {
    let program = rasters::program(rasters::ROUNDED);
    let recording = Recording::ticks(rasters::TICKS_OF_ROUNDED);
    let with = run_on(&program, &recording, &mut Keeps::default());
    assert!(shown(&with) == shown(&run(&program, &recording)));
}

/// What the CPU reads itself: the program, how many rasters of numbers its three ticks compute, and how many
/// of them come to the CPU.
const READ: &[(&str, usize, usize)] = &[
    // Only the last raster is the value of the program.
    ("(+ (* 2.0 (+ r 1.0)) r)", 12, 3),
    // Only a component, or a field.
    (
        "(let [v (generate (vox 3 1 1) (fn [p] (vec2 p.uvw.x h)))] v.y)",
        6,
        3,
    ),
    // Of colours too: a kernel gives them in their format.
    (
        "(let [c (generate (vox 3 1 1) (fn [p] (rgb h 0.1 p.uvw.x))) d (* 0.3 (* 0.7 c))] d.g)",
        36,
        3,
    ),
    (
        "(let [c (generate (vox 3 1 1) (fn [p] (rgb h 0.1 p.uvw.x)))]
           (generate (vox 2 1 1) (fn [p] (* 0.3 (sample c p.uvw)))))",
        24,
        12,
    ),
    // An aggregate, a texel outside every kernel, both of one raster, and a filter of a texel.
    ("(sum r)", 3, 3),
    ("(texel r (ivec3 1 0 0))", 3, 3),
    (
        "(+ (sum r) (max (texel r (ivec3 1 0 0)) (mean r :else 0.0)))",
        3,
        3,
    ),
    ("(sample r (vec3 0.4 0.5 0.5))", 3, 3),
    // Only its size, or nothing of it.
    ("(size-of r)", 3, 0),
    ("(size-of (+ r 1.0))", 6, 0),
    ("(if (< h 0.0) r (+ r 1.0))", 6, 3),
    // The one of the tick before, which nobody reads but the next kernel, and the start value: a delegate needs what it
    // names from outside in each tick (FAIL-02).
    (
        "(let [s (generate (vox 3 1 1) (fn [p] (+ p.uvw.x (texel (prev s r) p.px))))] (count [s]))",
        6,
        0,
    ),
    // One of the first tick, which the CPU reads in each.
    ("(let [s (if (= t 1) r (prev s r))] (sum s))", 1, 1),
    // The one of the tick before comes when it is read, a tick after the kernel.
    ("(let [s (+ r 1.0)] (texel (prev s r) (ivec3 1 0 0)))", 6, 3),
    // Those that a list has, not those that it has been cut from.
    (
        "(bounded (for-each [i (range 8)] (+ r (float i))) 2)",
        27,
        6,
    ),
    ("(filter [r (+ r 1.0)] (fn [x] (< t 0)))", 6, 0),
    // The same raster in two places.
    ("[r r]", 3, 3),
    // Each case has a number, and a kernel reads it there.
    (
        "(let [e (generate (vox 3 1 1) (fn [p] (if (< p.uvw.x h) (Dead) (Alive))))] \
         (generate (vox 3 1 1) (fn [p] (match (texel e p.px) ((Dead) 0.0) ((Alive) 1.0)))))",
        6,
        3,
    ),
    (
        "(let [e (generate (vox 3 1 1) (fn [p] (if (< p.uvw.x h) (Dead) (Alive))))] e)",
        3,
        3,
    ),
    // A pool takes it there, and the CPU has the elements.
    (
        "(for-each [x (pool Float :capacity 2 :init (fn [i] 0.5))] (+ x (texel r (ivec3 1 0 0))))",
        3,
        0,
    ),
];

fn whole(of: &str) -> String {
    format!(
        "(defenum Cell (Dead) (Alive)) \
         (defisland i :tick 60 :out [(e (Events Int))] (send 1 -> e)) (let [t (+ (prev t 0) 1) h (* 0.3 (float t)) \
         r (generate (vox 3 1 1) (fn [p] (* h p.uvw.x)))] {of})"
    )
}

/// GPU-09: nothing comes to the CPU but what it reads, and that once.
#[test]
fn only_what_the_cpu_reads_comes_there() {
    for &(of, kept, read) in READ {
        let text = whole(of);
        let program = Program::new(&text);
        let recording = Recording::ticks(3);
        let mut device = Keeps::default();
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        assert_eq!(
            shown(&run_on(&program, &recording, &mut device)),
            shown(&without),
            "{text}"
        );
        let counts =
            [&device.counts.kept, &device.counts.read].map(|of| of.load(Ordering::Relaxed));
        assert_eq!(counts, [kept, read], "{text}");
    }
}

/// RASTER-33, RASTER-54, RASTER-55, COLL-52, COLL-53, COLL-77, RASTER-42: of many texels the device takes together what an
/// aggregate needs, and gives alone those that the CPU reads. That is the same as over all of them, which come where the
/// device does not do it, or where a program reads too many.
#[test]
fn what_the_cpu_needs_of_many_texels_is_computed_there() {
    let many = 300 * 220;
    let nine: String = (0..9)
        .map(|k| format!(" (texel r (ivec2 {k} 3))"))
        .collect();
    // How many texels come back in a tick, at most.
    let bodies = [
        ("(sum r)", 256),
        ("(mean r :else 0.0)", 256),
        (
            "(+ (min-of r :else 0.0) (max-of w :else 0.0) (sum w))",
            3 * 256,
        ),
        ("(float (count r))", 0),
        (
            "[(any (> r 0.9)) (all (> r -1000000.0)) (any (> r 1000000.0))]",
            3 * 256,
        ),
        ("(sum i)", 256),
        ("(mean i :else 0)", 256),
        ("(+ (sum c) (mean c :else (rgba 0.0 0.0 0.0 0.0)))", 8 * 256),
        ("(+ (sum c.g) (sum v.y))", 2 * 256),
        ("(texel r (ivec2 70 (* 9 t)))", 1),
        ("(sample c (vec2 (* 0.2 h) 0.3))", 4),
        ("(texel r (ivec2 (* 40 t) 0) :edge :zero)", 1),
        (
            "(for-each [k (range 100)] (texel r (ivec2 k k) :edge :wrap))",
            100,
        ),
        (
            "(for-each [k (range 300)] (texel r (ivec2 k k) :edge :wrap))",
            many,
        ),
        (&format!("(+{nine})"), 8 + many),
        ("(for-each [x [r w r]] (texel x (ivec2 7 t)))", 2 * many),
        (
            "(for-each [k (range 9)] (select (< k 4) (texel r (ivec2 k t)) 0.5))",
            9,
        ),
        (
            "(for-each [k (range 3)] (if (< k 2) (sum r) (max-of w :else 0.0)))",
            2 * 256,
        ),
    ];
    for (of, most) in bodies {
        let text = format!(
            "(let [t (+ (prev t 0) 1) h (* 0.3 (float t))
                   i (generate (pixels 300 220) (fn [p] (- (mod (* 7919 (+ t p.px.x (* 300 p.px.y))) 10007) 5000)))
                   r (generate (pixels 300 220) (fn [p] (* h p.uv.x (float (texel i p.px)))))
                   w (generate (pixels 300 220) (fn [p] (/ (float (texel i p.px)) (float (- p.px.x p.px.y)))))
                   v (generate (pixels 300 220) (fn [p] (vec2 (texel r p.px) (texel w p.px))))
                   c (generate (pixels 300 220) (fn [p] (rgba (* 0.01 (texel r p.px)) 0.3 (texel r p.px) 1.0)))] {of})"
        );
        let program = Program::new(&text);
        let ticks = 2;
        let recording = Recording::ticks(ticks);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        let mut device = Keeps::default();
        assert_eq!(
            shown(&run_on(&program, &recording, &mut device)),
            shown(&without),
            "{text}"
        );
        let texels = device.counts.texels.load(Ordering::Relaxed);
        assert!(texels <= most * ticks, "{of}: {texels} texels come back");
        if let Some(after) = device.counts.read.load(Ordering::Relaxed).checked_sub(1) {
            let mut device = Keeps::default();
            *device.counts.goes_after.lock().unwrap() = Some(after);
            match run_on(&program, &recording, &mut device) {
                Outcome::Stop { reason, .. } => assert_eq!(reason, "lost GPU", "{text}"),
                other => panic!("{text}: {other:?}"),
            }
        }
        let mut device = Keeps::default();
        device.counts.refuses_rows.store(true, Ordering::Relaxed);
        assert_eq!(
            shown(&run_on(&program, &recording, &mut device)),
            shown(&without),
            "{text}"
        );
    }
}

/// GPU-53: each time the CPU asks a device it waits for it. So what only a `readback` holds comes when the CPU asks anyway,
/// for the value of `main` or as the tick ends, and what several expressions need comes in one go.
#[test]
fn a_readback_lets_nobody_wait() {
    let nine: String = (0..9)
        .map(|k| format!(" (readback (texel r (ivec2 {k} 3)) 0.5)"))
        .collect();
    let nine = format!("(* r (+{nine}))");
    // How often the CPU asks in a tick.
    let bodies = [
        ("(readback (mean r :else 0.0) 0.5)", 1),
        ("(* r (readback (mean r :else 0.0) 0.5))", 1),
        ("(* r (readback (max-of w :else 0.0) 0.5 :delay 3))", 1),
        (
            "(let [q (mean c :else (rgba 0.0 0.0 0.0 0.0))] (* r (readback q.g 0.5)))",
            1,
        ),
        (
            "(let [q (sum c) u q] (let [z (readback u (rgba 0.1 0.2 0.3 0.4))] (* r z.g)))",
            1,
        ),
        (
            "(* r (+ (readback (sum r) 0.5) (readback (sum r) 0.5 :delay 2) (float (readback (sum i) 1))))",
            1,
        ),
        ("(* r (readback (texel r (ivec2 t 3)) 0.5))", 1),
        (
            "(let [z (readback (sample c (vec2 0.2 0.3)) (rgba 0.1 0.2 0.3 0.4))] (* r z.b))",
            1,
        ),
        ("(* r (if (readback (any (> w 3.0)) false) 0.5 2.0))", 1),
        ("(* r (bright c))", 1),
        ("(* r (readback (let [q (mean r :else 0.0)] q) 0.5))", 1),
        ("(* r (held (mean r :else 0.0)))", 1),
        // So does what is computed of such a value in one lane.
        ("(* r (readback (* 2.0 (mean r :else 0.0)) 0.5))", 1),
        (
            "(* r (readback (if (> t 1) (max 0.1 (mean r :else 0.0)) (sum r)) 0.5))",
            1,
        ),
        (
            "(let [q (sum c) z (readback (vec2 (mean r :else 0.0) (+ q.g 1.0)) (vec2 0.5 0.25))] (* r z.y))",
            1,
        ),
        (
            "(* r (readback (let [y (sum r) x (* y y)] (- x y)) 0.5))",
            1,
        ),
        (
            "(let [f (fn [a b] (- a b))] (* r (readback (f (sum r) (mean r :else 0.0)) 0.5)))",
            1,
        ),
        (
            "(* r (readback (mix (sum r) (mean r :else 0.0) 0.5) 0.5))",
            1,
        ),
        // Of a small raster all texels come, also late, and so of one from which a program reads many of them.
        ("(* s (readback (mean s :else 0.0) 0.5))", 1),
        (
            "(* s (readback (+ (texel s (ivec2 t 3)) (sample s (vec2 0.3 0.4))) 0.5))",
            1,
        ),
        (
            "(* r (sum (for-each [x [1.0]] (* x (readback (mean r :else 0.0) 0.5)))))",
            1,
        ),
        (&nine, 1),
        // A cell with a guard asks for what it takes when the tick ends (FINITE-08).
        ("(* r (readback (mean w :else 0.0) 0.5))", 1),
        // They come together, as soon as one of them is needed.
        (
            "(let [z (sum c)] (+ (sum r) (max-of r :else 0.0) (texel r (ivec2 3 t)) z.g))",
            1,
        ),
        ("(* r (+ (sum r) (readback (mean r :else 0.0) 0.5)))", 2),
        // The name shows what its cell takes (FINITE-16).
        (
            "(let [q (mean r :else 0.0)] (* r (prev q (mean n :else 0.0)) (readback q 0.5)))",
            2,
        ),
        // What stands was computed once.
        ("(readback (mean n :else 0.0) 0.5)", 0),
    ];
    for (of, most) in bodies {
        let text = format!(
            "(defop bright [(of (Texture Color))] -> Float (let [z (readback (mean of :else (rgba 0.0 0.0 0.0 0.0)) (rgba 0.1 0.2 0.3 0.4))] z.r))
             (defop held [(of (GpuValue Float))] -> Float (readback of 0.5))
             (let [t (+ (prev t 0) 1) h (* 0.3 (float t))
                   i (generate (pixels 300 220) (fn [p] (- (mod (* 7919 (+ t p.px.x (* 300 p.px.y))) 10007) 5000)))
                   n (generate (pixels 300 220) (fn [p] (* p.uv.x p.uv.y)))
                   r (generate (pixels 300 220) (fn [p] (* h p.uv.x (float (texel i p.px)))))
                   w (generate (pixels 300 220) (fn [p] (/ (float (texel i p.px)) (if (< t 2) (float (- p.px.x p.px.y)) 7.0))))
                   s (generate (pixels 100 90) (fn [p] (* h p.uv.x p.uv.y)))
                   c (generate (pixels 300 220) (fn [p] (rgba (* 0.01 (texel r p.px)) 0.3 (texel r p.px) 1.0)))] {of})"
        );
        let program = Program::new(&text);
        let asked = |ticks| {
            let recording = Recording::ticks(ticks);
            let without = run(&program, &recording);
            let is_well = matches!(without, Outcome::Values { .. });
            assert!(is_well, "{text}: {without:?}");
            let mut device = Keeps::default();
            let with = run_on(&program, &recording, &mut device);
            assert_eq!(shown(&with), shown(&without), "{text}");
            device.counts.asked.load(Ordering::Relaxed)
        };
        assert_eq!(asked(4) - asked(3), most, "{of}");
        for after in [0, 2] {
            let mut device = Keeps::default();
            *device.counts.goes_after.lock().unwrap() = Some(after);
            match run_on(&program, &Recording::ticks(3), &mut device) {
                Outcome::Stop { reason, .. } => assert_eq!(reason, "lost GPU", "{text}"),
                _ => assert!(most == 0, "{of}: it went after {after}"),
            }
        }
    }
}

/// GPU-53, STEP-18: a step can be over before the tick is, and what it asked the device for comes only then: what stands of it
/// and what its cells hold is as without a device, also where a `repeat` begins it anew in the same tick.
#[test]
fn what_a_step_asks_for_comes_when_the_tick_ends() {
    let steps = [
        "(stay (send (readback (sum r) 0.5) -> q) :for 0.05)",
        "(repeat (stay (send (readback (mean n :else 0.0) 0.5) -> q) :for 0.03))",
        "(repeat (stay (send (let [y (+ 1.0 (mean n :else 0.0))] (readback y 0.5)) -> q) :for 0.03))",
        "(repeat (send (readback (sum r) 0.5) -> q) (wait 0.01))",
        "(repeat (let [y (readback (mean n :else 0.0) 0.5)] (wait 0.02) (send y -> q)))",
        "(repeat :times 5 (stay (send (readback (sum r) 0.5 :delay 2) -> q) :for (if (= (mod t 3) 0) 0.0 0.02)))",
        "(together (stay (send (readback (sum r) 0.5) -> q) :for 0.05) (repeat :times 3 (send (readback (sum n) 0.5) -> q) (wait 0.02)))",
    ];
    for step in steps {
        let text = format!(
            "(let [t (+ (prev t 0) 1) h (* 0.3 (float t))
                   n (generate (pixels 300 220) (fn [p] (* p.uv.x p.uv.y)))
                   r (generate (pixels 300 220) (fn [p] (* h p.uv.x)))
                   _ (sequence {step})] h)"
        );
        for text in [text.clone(), format!("{text}\n;; === swap 4\n{text}")] {
            let program = Program::new(&text);
            let recording = Recording::ticks(9);
            let without = run(&program, &recording);
            let is_well = matches!(without, Outcome::Values { .. });
            assert!(is_well, "{text}: {without:?}");
            let with = run_on(&program, &recording, &mut Keeps::default());
            assert_eq!(shown(&with), shown(&without), "{text}");
        }
    }
}

/// Where another version follows, which may ask what ran, nothing stands over a step that a `repeat` begins anew. That
/// holds, too, for a step that is over before its numbers come.
#[test]
fn what_stood_in_a_step_ends_with_it() {
    let asked = |raster: &str| {
        let text = format!(
            "(let [t (+ (prev t 0) 1) h (* 0.3 (float t))
                   r (generate (pixels 300 220) (fn [p] {raster}))
                   _ (sequence (repeat (send (readback (sum r) 0.5) -> q) (wait 0.02)))] h)"
        );
        let text = format!("{text}\n;; === swap 19\n{text}");
        let program = Program::new(&text);
        let recording = Recording::ticks(20);
        let mut device = Keeps::default();
        let with = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&with), shown(&run(&program, &recording)), "{text}");
        device.counts.asked.load(Ordering::Relaxed)
    };
    let begun = asked("(* h p.uv.x)");
    assert!(begun > 5, "{begun}");
    assert_eq!(asked("(* p.uv.x p.uv.y)"), begun);
}

/// GPU-53: what comes late is held by what is computed of it, but never by so many in a row that the stack ends with them.
#[test]
fn a_long_chain_of_what_comes_late_ends() {
    let many = 5000;
    let chain: String = (1..many)
        .map(|k| format!("\n n{k} (+ (* 0.5 n{}) 0.25)", k - 1))
        .collect();
    let text = format!(
        "(let [t (+ (prev t 0) 1) r (generate (pixels 30 22) (fn [p] (* (float t) p.uv.x)))
               n0 (sum r){chain}]
           (* r (readback n{} 0.5)))",
        many - 1
    );
    let program = Program::new(&text);
    let recording = Recording::ticks(2);
    let without = run(&program, &recording);
    assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
    let with = run_on(&program, &recording, &mut Keeps::default());
    assert_eq!(shown(&with), shown(&without));
}

/// Whoever looks into a program while it runs.
#[derive(Default)]
struct Looks {
    seen: Vec<Arc<[Looked]>>,
    ticks: usize,
}

impl Host for Looks {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, _: u64) -> Option<Vec<Incoming>> {
        (self.ticks < 30).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn mode(&self) -> Mode {
        Mode::Develop
    }

    fn looks(&self) -> bool {
        true
    }

    fn watches(&self) -> bool {
        true
    }

    fn sees(&mut self, seen: Seen) {
        self.seen.push(seen.values);
    }

    fn gives(&mut self, _: Tick) -> ControlFlow<()> {
        self.ticks += 1;
        ControlFlow::Continue(())
    }
}

/// Whoever looks sees of a value for which the CPU has not waited yet the same as where it computes that itself, also of a
/// `Bool` that is true in a single tick and of what stands.
#[test]
fn who_looks_sees_what_comes_late() {
    let text = "(let [t (+ (prev t 0) 1) h (* 0.3 (float t))
                      r (generate (pixels 30 22) (fn [p] (* h p.uv.x)))
                      n (generate (pixels 30 22) (fn [p] (* p.uv.x p.uv.y)))
                      m (mean r :else 0.0) a (texel r (ivec2 7 t)) s (+ 1.0 (sum n))
                      once (= (floor (max-of r :else 0.0)) 3.0)]
                  (+ m a s (select once 1.0 0.0)))";
    let program = Program::new(text);
    let plays = |device: Option<&mut (dyn Device + 'static)>| {
        let mut host = Looks::default();
        let outcome = play(&program, device, &mut host);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        host.seen
    };
    let (seen, due) = (plays(Some(&mut Keeps::default())), plays(None));
    assert!(due.iter().any(|seen| !seen.is_empty()));
    assert_eq!(seen, due);
}

/// GPU-09: what the CPU has already it reads itself.
#[test]
fn what_the_cpu_has_does_not_go_there_to_be_added() {
    for of in [
        "(sum (fill (pixels 300 220) h))",
        "(texel (fill (pixels 300 220) h) (ivec2 3 t))",
    ] {
        let text = format!("(let [t (+ (prev t 0) 1) h (float t)] {of})");
        let program = Program::new(&text);
        let recording = Recording::ticks(3);
        let mut device = Keeps::default();
        let with = run_on(&program, &recording, &mut device);
        assert!(matches!(with, Outcome::Values { .. }), "{text}: {with:?}");
        assert_eq!(shown(&with), shown(&run(&program, &recording)), "{text}");
        assert_eq!(device.counts.kept.load(Ordering::Relaxed), 0, "{text}");
    }
}

/// INCR-06: a raster that reads nothing new stands there, too, and no kernel runs for it.
#[test]
fn a_raster_that_reads_nothing_new_is_computed_once() {
    let ticks = 6;
    for (of, kept) in [
        ("(generate (vox 3 2 1) (fn [p] p.uvw.x))", 1),
        ("(generate (vox 3 2 1) (fn [p] (* late p.uvw.x)))", 2),
        ("(generate (vox 3 2 1) (fn [p] (+ (texel r p.px) late)))", 3),
        (
            "(generate (vox 3 2 1) (fn [p] (* (float n) p.uvw.x)))",
            ticks,
        ),
        (
            "(for-each [x [1.0 2.0]] (generate (vox 3 2 1) (fn [p] (* x late))))",
            4,
        ),
        // The clock moves, but no length and no number that a text says.
        (
            "(generate (vox 3 2 1) (fn [p] (* p.uvw.x (seconds now))))",
            ticks,
        ),
        (
            "(generate (vox 3 2 1) (fn [p] (+ p.uvw.x (cycle now (seconds 0.05)))))",
            ticks,
        ),
        (
            "(generate (vox 3 2 1) (fn [p] (+ (seconds tick-dt) (seconds (seconds 0.5)))))",
            1,
        ),
        // A `prev` reads its name, so what it gives hangs also on what the cell held. An `if` that moves gives the same raster in
        // each tick, and no number of that is read anew.
        (
            "(let [s (if (< n 100) (generate (vox 3 2 1) (fn [p] (* late p.uvw.x))) r) \
             u (generate (vox 3 2 1) (fn [p] (+ 1.0 (texel s p.px))))] [u (prev s r)])",
            5,
        ),
        (
            "(let [s (generate (vox 3 2 1) (fn [p] (* late p.uvw.x)))] [s (prev s r)])",
            3,
        ),
        ("(generate (vox 3 2 1) (fn [p] (random p.px)))", ticks),
        ("(generate (vox 3 2 1) (fn [p] (hash-float p.px)))", 1),
        // Two calls of one operator, of which one moves: its kernel is none for the other one.
        ("[(shaken true) (shaken false)]", ticks + 1),
        ("[(shaken false) (shaken true)]", ticks + 1),
        (
            "[(shaken (< n 3)) (shaken false) (shaken (= n 5))]",
            3 + 1 + 3,
        ),
    ] {
        let text = format!(
            "(defisland i :tick 60 :out [(o (Option Float) :init (None))] 0)
             (defop shaken [(is Bool)] -> (Volume Float)
               (generate (vox 3 2 1) (fn [p]
                 (match (port i o :init (if is (Some 0.5) (None)))
                   ((Some x) (* x (seconds now)))
                   ((None) p.uvw.y)))))
             (let [n (+ (prev n 0) 1) late (if (< n 4) 1.0 2.0) \
             r (generate (vox 3 2 1) (fn [p] (float p.px.y)))] {of})"
        );
        let program = Program::new(&text);
        let recording = Recording::ticks(ticks);
        let mut device = Keeps::default();
        assert_eq!(
            shown(&run_on(&program, &recording, &mut device)),
            shown(&run(&program, &recording)),
            "{text}"
        );
        assert_eq!(device.counts.kept.load(Ordering::Relaxed), kept, "{text}");
    }
}

/// So is what reads a cell in each of many lanes that all take one raster which stands, and comes again in each tick.
#[test]
fn what_many_cells_hold_of_one_raster_is_computed_once() {
    let text = "(let [n (+ (prev n 0) 1) k (generate (rel 1.0) (fn [p] (/ 1.0 (- p.uv.x 0.5))))
              xs (for-each [i (range 20)]
                   (let [c (generate (rel 1.0) (fn [p] (+ p.uv.x (float i)))) s (if (< n 3) c k)]
                     (generate (rel 1.0) (fn [p] (* 2.0 (texel (prev s c) p.px))))))]
          (map xs (fn [x] (texel x (ivec2 1 1)))))";
    let program = not_finite::program(text);
    let computed_in = |ticks| {
        let recording = Recording::ticks(ticks);
        let mut device = Keeps::that_settles();
        let with = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&with), shown(&run(&program, &recording)));
        device.counts.kept.load(Ordering::Relaxed)
    };
    assert_eq!(computed_in(6), computed_in(9));
}

/// GPU-09: where the device goes before the CPU has read what it needs, the program stops, and no texel is
/// made up.
#[test]
fn what_no_one_can_read_any_more_stops_the_program() {
    let more = [
        // What is sent is written out at once, and so is an event.
        "(send r -> o)",
        "(for-each [x (port i e)] r)",
    ];
    let read = READ.iter().map(|&(of, _, read)| (of, read));
    for (of, read) in read.chain(more.map(|of| (of, 2))) {
        let text = whole(of);
        let program = Program::new(&text);
        for after in 0..read {
            let mut device = Keeps::default();
            *device.counts.goes_after.lock().unwrap() = Some(after);
            match run_on(&program, &Recording::ticks(3), &mut device) {
                Outcome::Stop { reason, .. } => assert_eq!(reason, "lost GPU", "{text}"),
                other => panic!("{text}: {other:?}"),
            }
        }
    }
}

/// Lists share their elements, so a raster can stand in more places than anyone can go through; each place
/// is looked at once.
#[test]
fn a_raster_in_many_lists_is_brought_once() {
    let text = whole(
        "(let [xs (for-each [i (range 5000)] r) ys (for-each [i (range 5000)] xs)] \
         (for-each [i (range 5000)] ys))",
    );
    let program = Program::new(&text);
    let recording = Recording::ticks(1);
    let mut device = Keeps::default();
    let with = run_on(&program, &recording, &mut device);
    assert_eq!(shown(&with), shown(&run(&program, &recording)));
    let counts = [&device.counts.kept, &device.counts.read].map(|of| of.load(Ordering::Relaxed));
    assert_eq!(counts, [1, 1]);
}

/// Every form that holds something, with the messages that go out and with swaps: a tick that is computed twice gives what one
/// gives that is computed once, and so do those after it.
fn begins_again(programs: impl Iterator<Item = String>) {
    let (mut again, mut with_values) = (0, 0);
    for text in programs {
        let program = rasters::program(&text);
        let recording = Recording::of_block(&text, 4);
        let once = run_on(&program, &recording, &mut device::StepByStep::default());
        let mut device = trusts::Trusts::new(true, None);
        let twice = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&twice), shown(&once), "{text}");
        assert!(2 * device.again <= device.begun, "{text}");
        again += device.again;
        with_values += usize::from(matches!(twice, Outcome::Values { .. }));
    }
    assert!(
        again > 400 && with_values > 100,
        "{again} ticks of {with_values} programs"
    );
}

/// GPU-09: where the device gives nothing back in a tick with a wrong drawing the program ends, too, and does not go on with what
/// stands for that.
#[test]
fn what_is_lost_does_not_begin_again() {
    let text = whole("(let [s (+ (* 0.5 (prev s r)) r)] s)");
    let program = Program::new(&text);
    for goes_in in 1..6 {
        let mut device = trusts::Trusts::new(true, None);
        device.goes_in = Some(goes_in);
        match run_on(&program, &Recording::ticks(3), &mut device) {
            Outcome::Stop { reason, .. } => assert_eq!(reason, "lost GPU"),
            other => panic!("{goes_in}: {other:?}"),
        }
        assert_eq!(device.begun, goes_in);
    }
}

#[test]
fn a_tick_that_begins_again_leaves_nothing_behind() {
    let specs = specs::programs().into_iter();
    begins_again(specs.filter_map(|(number, text)| (number % 2 == 0).then_some(text)));
}

#[test]
fn nor_does_one_of_the_other_half() {
    let specs = specs::programs().into_iter();
    begins_again(specs.filter_map(|(number, text)| (number % 2 == 1).then_some(text)));
}

#[test]
fn nor_does_one_with_rasters_and_pools() {
    let of_pools = ["", ":domain :gpu"].into_iter().flat_map(|side| {
        let read = pools::programs(side).chain(pools::heard(side));
        read.chain(pools::swapped(side))
    });
    let others = rasters::all_programs().chain(not_finite::programs());
    begins_again(of_pools.chain(others));
}
