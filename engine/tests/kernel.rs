//! The delegate of a `generate`, and what is lifted over rasters, as a kernel, a flat list of steps for
//! a device (`src/kernel.rs`): computed step by step it gives what the engine gives without a device.
//! What that is, is not stated here (AGENTS.md rule 30).

#[path = "shared/clips.rs"]
mod clips;
#[path = "shared/device.rs"]
mod device;
#[path = "shared/rasters.rs"]
mod rasters;

use device::StepByStep;
use fugator::kernel::{Beyond, Kernel, NEVER};
use fugator::{Outcome, Program, Recording, Texels, run, run_on};

/// The bits of an outcome: two that look alike are the same, also 0.0 and -0.0.
fn shown(outcome: &Outcome) -> String {
    format!("{outcome:?}")
}

/// RASTER-09, GPU-11 to GPU-13, NUM-22: the texels are the same, whether the delegate is computed or its
/// kernel, also where a number is not finite.
#[test]
fn a_kernel_gives_what_the_delegate_gives() {
    for text in rasters::all_programs() {
        let recording = Recording::of_block(&text, 4);
        let program = rasters::program(&text);
        let outcome = run(&program, &recording);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
        let mut device = StepByStep::default();
        let other = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&other), shown(&outcome), "{text}");
        assert!(!device.kernels.is_empty(), "{text}");
    }
}

/// What a device says of texels that it keeps (FINITE-10, FINITE-12): whether a number among them is not finite, and whether
/// one was never finite in a cell.
#[test]
fn texels_say_which_numbers_are_not_finite() {
    let [nan, never] = [f32::NAN, f32::from_bits(NEVER)];
    for (numbers, beyond) in [
        ([1.0, f32::MAX], Beyond::Nothing),
        ([1.0, nan], Beyond::Some),
        ([f32::NEG_INFINITY, 0.0], Beyond::Some),
        ([nan, never], Beyond::Never),
    ] {
        let of = Texels::Float(numbers.to_vec());
        assert_eq!(Beyond::of(&of), beyond, "{numbers:?}");
        let vector = Texels::Vector(vec![Texels::Float(vec![1.0; 2]), of]);
        assert_eq!(Beyond::of(&vector), beyond, "{numbers:?}");
    }
    let bits = i32::from_ne_bytes(NEVER.to_ne_bytes());
    assert_eq!(Beyond::of(&Texels::Int(vec![bits])), Beyond::Nothing);
}

/// RASTER-50: a kernel gives the channels of a colour in binary16, whatever number they are of.
#[test]
fn a_kernel_rounds_the_channels_of_a_colour() {
    let program = rasters::program(rasters::ROUNDED);
    let recording = Recording::ticks(rasters::TICKS_OF_ROUNDED);
    let outcome = run(&program, &recording);
    assert!(matches!(outcome, Outcome::Values { .. }));
    let with = run_on(&program, &recording, &mut StepByStep::default());
    assert!(shown(&with) == shown(&outcome));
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
/// once each branch of an `if` was taken and each port has a message, a tick has no new one.
#[test]
fn later_ticks_have_no_new_kernel() {
    let kernels = |text: &str, ticks: usize| {
        let mut device = StepByStep::default();
        run_on(
            &rasters::program(text),
            &Recording::of_block(text, ticks),
            &mut device,
        );
        device.kernels
    };
    for text in rasters::all_programs() {
        let first = kernels(&text, 6);
        let later = kernels(&text, 10);
        assert!(later.iter().all(|kernel| first.contains(kernel)), "{text}");
    }
}

/// GPU-13: neither is the case of an enum from outside nor the length of a list, also where one comes up
/// only after some ticks: a device would have to compile a kernel for it in the middle of a run.
#[test]
fn what_first_comes_up_later_has_the_kernel_of_the_first_tick() {
    let ticks = 9;
    for (types, value, body) in [
        (
            "(defenum E (N) (A Float) (B Int Float) (C (List Float)))",
            "(if (< t 3) (N) (if (< t 5) (A 0.3) (if (< t 7) (B t 0.7) (C [0.1 0.2]))))",
            "(match v ((N) 1.0) ((A x) x) ((B n x) (* (float n) x)) ((C xs) (sum (bounded xs 3))))",
        ),
        (
            "(defenum F (N) (A Int)) (defenum E (N1) (O F Bool)) (defrecord R (e E) (x Float))",
            "(R :e (if (< t 4) (N1) (O (if (< t 6) (N) (A t)) true)) :x 0.5)",
            "(match v.e ((N1) v.x) ((O (N) b) 2.0) ((O (A n) b) (if b (float n) v.x)))",
        ),
        (
            "",
            "(if (< t 3) (list Float) (if (< t 6) [0.5] [0.5 0.25 0.125]))",
            "(+ (mean (bounded v 4) :else 0.5) (fold p.uvw.x (bounded v 2) (fn [s x] (* s x))))",
        ),
        (
            "(defenum E (N) (A Float)) (defrecord R (e E) (n Int))",
            "(if (< t 4) (list R) (if (< t 6) [(R :e (N) :n t)] [(R :e (N) :n t) (R :e (A 0.5) :n 2)]))",
            "(fold 0.0 (bounded v 3) (fn [s r] (+ s (match r.e ((N) (float r.n)) ((A x) x)))))",
        ),
        // What no kernel computes with, in a case that is not there yet.
        (
            "(defenum E (N) (T Duration) (S String Float) (P ShowTime))",
            "(if (< t 3) (N) (if (< t 5) (T (seconds 2)) (if (< t 7) (S \"abc\" 0.5) (P now))))",
            "(match v ((N) 1.0) ((T d) (* p.uvw.x (cycle now d))) ((S w x) x) ((P s) (seconds s)))",
        ),
        // The words of a time.
        (
            "",
            "(seconds t)",
            "(+ (hash-float now p.px.x) (hash-float 3 v tick-dt p.px.x :word))",
        ),
        // Two times that are equal in some ticks.
        (
            "",
            "(if (< t 4) now (+ now (seconds 1)))",
            "(let [s (if (< p.px.x 1) now v)]
               (+ (seconds s) (hash-float s) (if (= s now) 1.0 0.0)))",
        ),
    ] {
        let text = format!(
            "{types} (let [t (+ (prev t 0) 1) v {value}]
               (generate (vox 2 1 1) (fn [p] (+ {body} (* 0.5 (float t))))))"
        );
        let program = rasters::program(&text);
        let recording = Recording::ticks(ticks);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&with), shown(&without), "{text}");
        assert_eq!(device.kernels.len(), ticks, "{text}");
        assert!(
            device.kernels.windows(2).all(|two| two[0] == two[1]),
            "{text}"
        );
    }
}

/// GPU-13, RASTER-33: nor is it the length of a list of values that rasters give as a whole. Where it is empty, no round
/// reads an element, whatever stands for one there.
#[test]
fn a_list_of_what_rasters_give_may_be_empty() {
    for (elements, body) in [
        ("(mean n :else 0.5)", "(sum l)"),
        (
            "(sum n)",
            "(fold p.uv.x (bounded l 3) (fn [s x] (+ (* 0.5 s) x)))",
        ),
        (
            "(texel n (ivec2 x 0) :edge :clamp)",
            "(or-else (at l p.px.x) 0.25)",
        ),
        ("(max-of n :else 0.5)", "(float (count l))"),
        (
            "(mean v :else (vec2 0.5 0.5))",
            "(let [m (sum l)] (+ m.x m.y))",
        ),
        (
            "(R :a (mean n :else 0.5) :b x)",
            "(sum (for-each [r l] (* r.a (float r.b))))",
        ),
        (
            "(Some (mean n :else 0.5))",
            "(sum (for-each [o l] (or-else o 0.25)))",
        ),
        (
            "[(mean n :else 0.5) (sum n)]",
            "(sum (for-each [m (bounded l 4)] (sum (bounded m 2))))",
        ),
        ("n", "(sum (for-each [m l] (mean m :else 0.5)))"),
    ] {
        let text = format!(
            "(defrecord R (a (GpuValue Float)) (b Int)) \
             (let [t (+ (prev t 0) 1) h (* 0.125 (float t)) \
                   n (generate (pixels 3 2) (fn [p] (+ h p.uv.x))) v (generate (pixels 3 2) (fn [p] (vec2 h p.uv.y))) \
                   l (for-each [x (range (mod t 4))] {elements})] \
               (generate (pixels 4 2) (fn [p] (+ h {body}))))"
        );
        let program = rasters::program(&text);
        let recording = Recording::ticks(9);
        let without = run(&program, &recording);
        assert!(
            matches!(without, Outcome::Values { .. }),
            "{text}: {without:?}"
        );
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&with), shown(&without), "{text}");
    }
}

/// GPU-13: nor is it that two rasters are the same one for a while, such as two pictures that change at other times.
#[test]
fn a_kernel_stays_the_same_where_two_rasters_become_one() {
    let text = "(let [t (+ (prev t 0) 1)
           a (generate (vox 2 1 1) (fn [p] p.uvw.x)) b (generate (vox 2 1 1) (fn [p] 0.25))
           v (if (= (mod t 3) 0) a b) w (if (= (mod t 2) 0) a b)]
         (generate (vox 2 1 1) (fn [p] (- (texel v p.px) (* p.uvw.x (texel w p.px))))))";
    let (program, recording) = (rasters::program(text), Recording::ticks(9));
    let mut device = StepByStep::default();
    let with = run_on(&program, &recording, &mut device);
    assert_eq!(shown(&with), shown(&run(&program, &recording)));
    let mut kernels = device.kernels;
    let mut different = Vec::new();
    while let Some(kernel) = kernels.pop() {
        kernels.retain(|of| *of != kernel);
        different.push(kernel);
    }
    assert_eq!(different.len(), 3, "one for each `generate`");
}

/// PORT-05: a kernel that reads the start value of a port leaves the same behind as the delegate, so a
/// swap that brings another one stops the engine or goes on, as it does without a device.
#[test]
fn a_start_value_is_known_after_a_kernel() {
    let mut changes = 0;
    for (port, reader) in [
        (["1", "1"], ["(port i n :init 1)", "(port i n :init 2)"]),
        (["1", "1"], ["(port i n)", "(port i n :init 1)"]),
        (["1", "2"], ["(port i n)", "(port i n)"]),
        (["1", "2"], ["(heard 1)", "(heard 1)"]),
        (["1", "2"], ["(heard 1)", "(+ 1 (heard 1))"]),
        (["1", "2"], ["(if (< p.px.x 9) 1 (port i n))", "(port i n)"]),
        (["1", "2"], ["1", "(port i n)"]),
    ] {
        let version = |k: usize| {
            format!(
                "(defisland i :tick 60 :out [(n Int :init {})]
                   (let [u (+ (prev u 0) 1) a (if (< 9 u) (do (send u -> n) 1) 0)] a))
                 (defop heard [(k Int)] -> Int (+ k (port i n)))
                 (generate (vox 2 1 1) (fn [p] {}))",
                port[k], reader[k]
            )
        };
        let text = format!("{}\n;; === swap 2\n{}", version(0), version(1));
        let program = Program::new(&text);
        let recording = Recording::ticks(4);
        let without = run(&program, &recording);
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording, &mut device);
        assert!(!device.kernels.is_empty(), "{text}");
        assert_eq!(shown(&with), shown(&without), "{text}");
        changes += usize::from(match &with {
            Outcome::Values { ticks, .. } => ticks[1] != ticks[2],
            _ => true,
        });
    }
    assert!(changes > 0, "some of the start values change");
}

/// An `Int` for which a texel needs the message at a port, `(send (A) -> z)`, whose start value is of another type: there
/// the engine stops.
const READER: &str = "(match (port main z :init 1) ((A) 1) ((B n) 2))";

/// IF-02: a reader that no texel and no element needs has read nothing, wherever it stands in a GPU body, and where one
/// needs it, it has.
#[test]
fn what_no_texel_needs_is_not_read() {
    let defined = "(defenum E (A) (B Int)) (defop g [(k Int)] -> Int k) (Control c)
                     (defop f [(k Int)] -> Int (fold k (range ROUNDS) (fn [a j] READER)))";
    for body in [
        "(generate (vox 2 1 1) (fn [p] (if (< p.px.x BELOW) 1 READER)))",
        "(generate (vox 2 1 1) (fn [p] (match (if (< p.px.x BELOW) (A) (B 1)) ((A) 1) ((B n) READER))))",
        "(generate (vox 2 1 1) (fn [p] (fold 1 (range ROUNDS) (fn [a j] READER))))",
        "(generate (vox 2 1 1) (fn [p] (iterate 1 ROUNDS (fn [a j] READER))))",
        "(generate (vox 2 1 1) (fn [p] (if (< p.px.x BELOW) 1 (g (control c :init READER)))))",
        "(f (generate (vox 2 1 1) (fn [p] p.px.x)))",
        "(for-each [x (pool Int :capacity 2 :init (fn [k] k))] (g (if (< x BELOW) x READER)))",
    ] {
        for needed in [false, true] {
            let (below, rounds) = if needed { ("0", "2") } else { ("9", "0") };
            let text = format!("{defined}\n(let [o (send (A) -> z)] {body})");
            let text = text.replace("BELOW", below).replace("READER", READER);
            let text = text.replace("ROUNDS", rounds);
            let (program, recording) = (Program::new(&text), Recording::of_block(&text, 4));
            let mut device = StepByStep::default();
            let with = run_on(&program, &recording, &mut device);
            assert!(!device.kernels.is_empty(), "{text}");
            let stops = matches!(with, Outcome::Stop { .. });
            assert_eq!(stops, needed, "{text}: {with:?}");
            let without = run(&program, &recording);
            assert_eq!(shown(&with), shown(&without), "{text}");
        }
    }
}

/// A call computes every argument, also one that its `defop` does not read, and so it does where a vector is computed of
/// what the call gives.
#[test]
fn what_a_vector_comes_of_counts() {
    let defined = "(defenum E (A) (B Int)) (defop f [(x Float)] -> Vec2 (vec2 1.0 2.0))";
    for body in ["(- V)", "(+ V 1.0)", "(* (vec2 p.uvw.x 0.5) V)", "(/ V V)"] {
        for (x, stops) in [
            (format!("(float {READER})"), true),
            ("(/ 1.0 0.0)".into(), false),
        ] {
            let body = body.replace("V", &format!("(f {x})"));
            let body = format!("(generate (vox 2 1 1) (fn [p] (let [v {body}] v.x)))");
            let text = format!("{defined} (let [o (send (A) -> z)] {body})");
            let (program, recording) = (Program::new(&text), Recording::ticks(1));
            let mut device = StepByStep::default();
            let with = run_on(&program, &recording, &mut device);
            assert_eq!(
                matches!(with, Outcome::Stop { .. }),
                stops,
                "{text}: {with:?}"
            );
            let without = run(&program, &recording);
            assert_eq!(shown(&with), shown(&without), "{text}");
        }
    }
}

/// FINITE-13, PREV-06: where a part of what a cell holds was never finite, its start value is computed, whatever is read of
/// it, and for an element whose cell holds a whole value it is not.
#[test]
fn a_start_value_counts_where_a_part_was_never_finite() {
    let defined =
        "(defenum E (A) (B Int)) (defrecord R (a Float) (n Int)) (defenum C (X Float) (Y Int))
         (defop f [(k Int)] -> Vec2 (vec2 1.0 2.0)) (defop g [(k Int)] -> R (R :a 1.0 :n 2))
         (defop h [(k Int)] -> C (X 3.0))";
    for (value, start, read) in [
        ("NUMBER", "(float START)", "w"),
        ("(vec2 NUMBER 1.0)", "(f START)", "w.x"),
        ("(R :a NUMBER :n 1)", "(g START)", "(float w.n)"),
        ("(X NUMBER)", "(h START)", "(match w ((X a) a) ((Y n) 1.0))"),
    ] {
        for (body, is_missing) in [
            (
                "(let [v VALUE] (generate (vox 2 1 1) (fn [p] (let [w (prev v START)] READ))))",
                [("1.0", false), ("(/ 0.0 0.0)", true)],
            ),
            (
                "(for-each [x (pool Int :capacity 2 :init (fn [k] k))] (let [v VALUE w (prev v START)] READ))",
                [
                    ("(if (= x 0) (/ 0.0 0.0) 1.0)", false),
                    ("(if (= x 1) (/ 0.0 0.0) 1.0)", true),
                ],
            ),
        ] {
            let needs = match body.contains("for-each") {
                true => format!("(if (= x 1) {READER} 1)"),
                false => READER.to_string(),
            };
            for (number, stops) in is_missing {
                let body = body.replace("VALUE", value).replace("NUMBER", number);
                let body = body.replace("(prev v START)", &format!("(prev v {start})"));
                let body = body.replace("START", &format!("(if (< t 2) 1 {needs})"));
                let body = body.replace("READ)", &format!("{read})"));
                let text = format!(
                    "{defined} (let [t (+ (prev t 0) 1) o (when (> t 9) (send (A) -> z))] {body})"
                );
                let (program, recording) = (Program::new(&text), Recording::ticks(3));
                let mut device = StepByStep::default();
                let with = run_on(&program, &recording, &mut device);
                assert!(!device.kernels.is_empty(), "{text}");
                let is_stop = matches!(with, Outcome::Stop { .. });
                assert_eq!(is_stop, stops, "{text}: {with:?}");
                let without = run(&program, &recording);
                assert_eq!(shown(&with), shown(&without), "{text}");
            }
        }
    }
}

/// RAND-05, RAND-06: a script can set a Control to a keyword that stands nowhere in the program. Its hash is
/// the same with a kernel, which compares it with those that do.
#[test]
fn a_keyword_from_a_script_has_its_hash() {
    let text = "(Control w :default :red) (Control v)
         (generate (vox 3 2 1) (fn [p]
           (if (= (control w) (control v :init :green)) p.uvw.x (hash-float p.px.y (control w)))))
         \n;; @ 2 w :blue\n;; @ 4 v :blue\n;; @ 5 w :green\n;; @ 6 v :green";
    let (program, recording) = (Program::new(text), Recording::of_block(text, 8));
    let with = run_on(&program, &recording, &mut StepByStep::default());
    assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
    assert_eq!(shown(&with), shown(&run(&program, &recording)));
}

/// PORT-40: a start value is computed at every read, so each texel has its own, in each tick.
#[test]
fn each_texel_has_its_own_start_value() {
    for start in [
        "k",
        "p.px.x",
        "(+ k (* 5 p.px.y))",
        "(control d :init p.px.x)",
    ] {
        let text = format!(
            "(Control c) (Control d)
             (let [k (+ (prev k 0) 1)]
               (generate (vox 3 2 1) (fn [p] (let [x (control c :init {start})] (* x (+ k p.px.x))))))
             \n;; @ 3 c 7"
        );
        let (program, recording) = (Program::new(&text), Recording::of_block(&text, 6));
        let with = run_on(&program, &recording, &mut StepByStep::default());
        assert!(matches!(with, Outcome::Values { .. }), "{start}: {with:?}");
        assert_eq!(shown(&with), shown(&run(&program, &recording)), "{start}");
        // What stands for the reader before a message brings a value is its start value.
        let named = text.replace(&format!("(control c :init {start})"), start);
        let named = run(&Program::new(&named), &Recording::of_block(&named, 6));
        let first = |outcome: &Outcome| match outcome {
            Outcome::Values { ticks, .. } => format!("{:?}", &ticks[..2]),
            other => panic!("{start}: {other:?}"),
        };
        assert_eq!(first(&with), first(&named), "{start}");
    }
}

/// PORT-17, IF-02: where nothing says of which type a port is, or its messages are of another one than
/// what stands around a reader, a kernel that has a reader in a branch gives the same as the delegate or
/// stops, and does not take a start value of another type for what is read.
#[test]
fn a_start_value_of_another_type_is_no_value() {
    for (defined, reader) in [
        (
            "(defenum E (A) (B Int)) (let [o (send (A) -> z)] BODY)",
            "(match (port main z :init 1) ((A) 1) ((B n) 2))",
        ),
        (
            "(defenum E (A) (B Int)) (let [o (send (A) -> z)] BODY)",
            "(if (port main z :init (A)) 1 2)",
        ),
        (
            "(Control v) BODY",
            "(if (control v :init (control v :init 1)) 1 2)",
        ),
        (
            "(Control v) BODY",
            "(if (control v :init (port main z :init 1.0)) 1 2)",
        ),
        ("(Control v) BODY", "(+ 1 (control v :init true))"),
    ] {
        let body = format!("(generate (vox 2 1 1) (fn [p] (if (< p.px.x 9) 5 {reader})))");
        let text = defined.replace("BODY", &body);
        let (program, recording) = (Program::new(&text), Recording::ticks(3));
        let without = run(&program, &recording);
        let with = run_on(&program, &recording, &mut StepByStep::default());
        assert!(
            matches!(with, Outcome::Stop { .. }) || shown(&with) == shown(&without),
            "{text}: {with:?}"
        );
    }
}

/// SRC-20, RAND-05: a keyword that comes in and does not stand in the text has the same `hash` with a
/// device as without, wherever the kernel meets it first; and each message makes at most one kernel more.
#[test]
fn a_keyword_that_the_text_does_not_have_has_its_hash() {
    for body in [
        "(if (= (control w) (control v)) p.uvw.x (hash-float (control w)))",
        "(hash-float (if (< p.px.x 1) (control w) :green) p.px.y)",
        "(+ (hash-float (if (< p.px.x 1) :red (control w))) (hash-float (control v)))",
        "(+ (hash-float (if (< p.px.x 1) (control w) old)) (hash-float p.px.x old))",
        "(+ (of (control v)) (* p.uvw.x (of (control w))))",
        // The kernel looks up the value so far of the loop before it meets the Control.
        "(hash-float (fold (if (< p.px.x 1) :red :green) (range 9)
           (fn [k i] (if (< (hash-float k p.px.x i) 0.7) (control w) (control v)))))",
    ] {
        let text = format!(
            "(Control w :default :red) (Control v :default :green)
             (defop of [(k Keyword)] -> Float (hash-float k 1))
             (let [at (control w) old (prev at :red)]
               (generate (vox 3 2 1) (fn [p] {body})))
;; @ 4 w :blue
;; @ 8 v :pink
;; @ 12 w :red"
        );
        let recording = Recording::of_block(&text, 12);
        let program = rasters::program(&text);
        let outcome = run(&program, &recording);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        let mut device = StepByStep::default();
        let other = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&other), shown(&outcome), "{text}");
        let mut kernels: Vec<Kernel> = Vec::new();
        for kernel in device.kernels {
            if !kernels.contains(&kernel) {
                kernels.push(kernel);
            }
        }
        // With `old` the message is there in two ticks, one after the other.
        let more = if body.contains("old") { 6 } else { 3 };
        assert!(kernels.len() <= 1 + more, "{}: {text}", kernels.len());
    }
}

/// GPU-16: whether any texel needs a reader for which the engine has no value the kernel says once for
/// all of them. So a device brings back no more of a raster for the ports that it reads.
#[test]
fn a_reader_in_a_branch_takes_no_texels() {
    let text = "(defenum E (A) (B Int))
                (let [o (send (A) -> z)]
                  (generate (vox 3 1 1) (fn [p]
                    (if (< p.px.x 9) p.px.x
                      (if (< p.px.x 10)
                        (match (port main z :init 1) ((A) 1) ((B n) 2))
                        (match (port main z :init 2) ((A) 1) ((B n) 2)))))))";
    let mut device = StepByStep::default();
    let with = run_on(&Program::new(text), &Recording::ticks(2), &mut device);
    assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
    // The first tick has no message, the second one has.
    let asks = device.kernels.iter().map(|kernel| kernel.asks().len());
    assert_eq!(asks.collect::<Vec<_>>(), [2, 0]);
    assert!(device.kernels.iter().all(|kernel| kernel.count() == 1));
}

/// A step takes only values of steps before it, and the last one says what the kernel gives.
#[test]
fn a_step_takes_what_is_there() {
    let recording = Recording::ticks(2);
    for text in rasters::all_programs() {
        let mut device = StepByStep::default();
        run_on(&rasters::program(&text), &recording, &mut device);
        for kernel in &device.kernels {
            for (k, step) in kernel.steps().iter().enumerate() {
                assert!(step.takes().iter().all(|&(of, _)| of < k), "{text}");
            }
            let needs = kernel.needs();
            assert!(needs[needs.len() - 1].is_empty(), "{text}");
        }
    }
}

/// GPU-09: a kernel that would grow without end is given up in time, and one that fits gives what the
/// delegate gives. So each program computes the same with a device or stops at a limit of the engine.
#[test]
fn a_kernel_does_not_grow_without_end() {
    let recording = Recording::ticks(2);
    let rasters = "r (generate (rel 1.0) (fn [p] p.uv.x)) s (generate (rel 1.0) (fn [p] p.uv.y))";
    // Each name is an `if` over the one before in both branches, and at the end two rasters.
    let raster = |n: usize| {
        let names = (1..=n).map(|k| format!(" a{k} (if (< p.px.y 1) a{0} a{0})", k - 1));
        let names: String = names.collect();
        format!(
            "(let [{rasters}] (generate (rel 1.0) (fn [p]
               (let [a0 (if (< p.px.x 1) r s){names}] (texel a{n} p.px)))))"
        )
    };
    // Each record holds the one before twice, and each function calls the one before twice.
    let record = |deep: usize, calls: usize| {
        let types = (1..=deep).map(|k| format!("(defrecord R{k} (a R{0}) (b R{0}))\n", k - 1));
        let values = (1..=deep).map(|k| format!(" r{k} (R{k} :a r{0} :b r{0})", k - 1));
        let functions = (1..=calls).map(|k| format!(" f{k} (fn [c] (+ (f{0} c) (f{0} c)))", k - 1));
        let (types, values): (String, String) = (types.collect(), values.collect());
        let functions: String = functions.collect();
        format!(
            "(defrecord R0 (a String) (b String))\n{types}(let [r0 (R0 :a \"a\" :b \"b\"){values}]
               (generate (rel 1.0) (fn [p]
                 (let [f0 (fn [c] (let [r (if c r{deep} r{deep})] 1)){functions}]
                   (f{calls} (< p.px.x 1))))))"
        )
    };
    let row = |head: &str, n: usize| {
        let of = " a".repeat(n);
        format!("(generate (rel 1.0) (fn [p] (let [a p.px.x] ({head}{of}))))")
    };
    let mut computed = 0;
    let programs = [1, 4, 12, 40, 200]
        .map(raster)
        .into_iter()
        .chain([record(2, 2), record(9, 2), record(9, 9)])
        .chain([1, 5, 300, 4000].map(|n| row("hash", n)))
        .chain([1, 5, 300].map(|n| row("hash-float", n)));
    for text in programs {
        let program = rasters::program(&text);
        let without = run(&program, &recording);
        assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
        let with = run_on(&program, &recording, &mut StepByStep::default());
        match &with {
            Outcome::Stop { reason, .. } => {
                assert_eq!(reason, "larger kernels than the engine counts");
            }
            _ => {
                assert_eq!(shown(&with), shown(&without));
                computed += 1;
            }
        }
    }
    assert!(computed > 6, "the small ones have a kernel: {computed}");
}

/// GPU-09: a kernel is not begun that would keep a GPU busy without end, that lies deeper than its
/// compiler goes, or that takes more memory for what is not there than there is.
#[test]
fn a_kernel_has_limits() {
    let loops = |deep: usize, rounds: usize| {
        let begin = format!("(fold 0 (range {rounds}) (fn [s i] (+ s ").repeat(deep);
        format!(
            "(generate (vox 2 1 1) (fn [p] {begin}1{}))",
            ")))".repeat(deep)
        )
    };
    let fields = |of: &str| -> String { (0..15).map(|k| format!(" (f{k} {of})")).collect() };
    let records = (1..7).map(|k| {
        let fields = fields(&format!("R{}", k - 1));
        format!("(defrecord R{k}{fields})\n")
    });
    let records: String = records.collect();
    let absent = format!(
        "(defrecord R0{})\n{records}(defenum E (N) (A R6))
         (let [v (N)] (generate (vox 2 1 1) (fn [p] (match v ((N) 1) ((A r) r.f0.f0.f0.f0.f0.f0.f0)))))",
        fields("Int")
    );
    let many = |sides: &str, rounds: usize| {
        format!("(generate (vox {sides}) (fn [p] (fold 0 (range {rounds}) (fn [s i] (+ s i)))))")
    };
    let kernels = "larger kernels than the engine counts";
    let steps = "more steps than the engine counts";
    for (text, stops) in [
        (loops(20, 0), None),
        (loops(126, 0), Some(kernels)),
        (loops(5, 3), None),
        (loops(40, 1), Some(kernels)),
        (absent, Some(kernels)),
        (many("2 2 1", 3000), None),
        (many("4096 4096 1", 300_000), Some(steps)),
        (many("2 1 1", 3_000_000), Some(kernels)),
    ] {
        let program = Program::new(&text);
        let mut device = StepByStep::default();
        match (run_on(&program, &Recording::ticks(1), &mut device), stops) {
            (Outcome::Stop { reason, .. }, Some(stops)) => assert_eq!(reason, stops, "{text}"),
            (Outcome::Values { .. }, None) => {}
            (other, _) => panic!("{text}: {other:?}"),
        }
        assert_eq!(device.kernels.is_empty(), stops.is_some(), "{text}");
    }
}

/// FILE-34, GPU-09: a kernel for texels that choose among the pictures of a folder has as many steps for many of them as for
/// few, and it stops where there are too many.
#[test]
fn a_kernel_does_not_grow_with_the_pictures() {
    let recording = |text: &str| Recording::of_block(text, 2);
    let others = (1..12).map(|k| format!(" (sample (texture bilder (+ {k} (* {k} p.px.x))) p.uv)"));
    let others: String = others.collect();
    let text = |many: usize| {
        let names = (0..many).map(|k| format!(" \"{k:03}.png\""));
        let names: String = names.collect();
        format!(
            "(Images bilder :folder \"bilder/\" :size :original)
             (let [n (+ (prev n 0) 1)]
               (generate (pixels 40 9) (fn [p] (+ (sample (texture bilder (+ n (* p.px.x p.px.y))) p.uv){others}))))
             ;; @ 0 bilder (Images :size 3 2 :names{names})"
        )
    };
    let steps = [2, 9, 256].map(|many| {
        let text = text(many);
        let program = rasters::program(&text);
        let mut device = StepByStep::default();
        let with = run_on(&program, &recording(&text), &mut device);
        assert!(matches!(with, Outcome::Values { .. }), "{with:?}");
        assert_eq!(shown(&with), shown(&run(&program, &recording(&text))));
        let steps = device.kernels.iter().map(|kernel| kernel.steps().len());
        steps.collect::<Vec<_>>()
    });
    assert!(!steps[0].is_empty());
    assert!(steps.iter().all(|of| *of == steps[0]), "{steps:?}");
    let text = text(257);
    let program = rasters::program(&text);
    let without = run(&program, &recording(&text));
    assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
    let with = run_on(&program, &recording(&text), &mut StepByStep::default());
    assert!(matches!(with, Outcome::Stop { .. }), "{with:?}");
}

/// The pictures that a kernel has there to choose from take nothing from what the rasters of a tick may hold: here those
/// before them leave room for one of the three.
#[test]
fn pictures_to_choose_from_do_not_count_for_the_tick() {
    let text = "(Images bilder :folder \"bilder/\" :size :original)
        (let [a (generate (pixels 8192 4096) (fn [p] true)) b (generate (pixels 8192 4096) (fn [p] false))
              c (generate (pixels 4096 8192) (fn [p] true)) d (generate (pixels 8192 4095) (fn [p] false))
              e (generate (pixels 20 20) (fn [p]
                  (let [f (sample (texture bilder (/ p.px.x 20)) p.uv)]
                    (if (or (texel b p.px) (texel d p.px)) 0.0 (if (and (texel a p.px) (texel c p.px)) f.r 1.0)))))]
          (texel e (ivec2 1 1)))
        ;; @ 0 bilder (Images :size 64 64 :names \"a.png\" \"b.png\" \"c.png\")";
    let program = rasters::program(text);
    let without = run(&program, &Recording::of_block(text, 1));
    assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
}

/// LINE-41, LINE-44, LINE-45, LINE-48, GPU-09: what a clip computes has a kernel where a GPU body reads its track, for one
/// value of all texels as for one of each, also in a blend and through an operator, and gives what it gives without a device.
#[test]
fn a_clip_that_computes_has_a_kernel() {
    for text in clips::programs() {
        let program = rasters::program(&text);
        let recording = Recording::of_block(&text, clips::TICKS);
        let outcome = run(&program, &recording);
        assert!(
            matches!(outcome, Outcome::Values { .. }),
            "{text}: {outcome:?}"
        );
        let mut device = StepByStep::default();
        let other = run_on(&program, &recording, &mut device);
        assert_eq!(shown(&other), shown(&outcome), "{text}");
        assert!(!device.kernels.is_empty(), "{text}");
    }
}

/// GPU-13: where neither the place nor what is below a clip is that of a texel, the value of the track is one from outside,
/// and a device has the same kernel whether a clip holds or none, in a blend or not.
#[test]
fn a_clip_that_comes_or_goes_has_no_new_kernel() {
    for body in clips::OUTSIDE {
        let text = clips::program(body);
        let mut device = StepByStep::default();
        let recording = Recording::of_block(&text, clips::TICKS);
        run_on(&rasters::program(&text), &recording, &mut device);
        let kernels = &device.kernels;
        assert!(kernels.windows(2).all(|two| two[0] == two[1]), "{text}");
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
        // A list as the value so far.
        of_a_body("(count (iterate (range 2) 2 (fn [x i] (range 3))))"),
        // One of 41 times.
        of_a_body("(seconds (iterate (seconds 0.1) 40 (fn [a i] (+ a (seconds 0.1)))))"),
        of_a_body(&long),
        of_a_body(&format!(
            "(let [f0 (fn [x] x){calls} g (fn [x] 1)] (if (< p.px.x 2) 1 (g (f39 p))))"
        )),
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
    // The raster that a `defop` gets has a kernel, and the `defop` none: a list as the value so far.
    let text = "(defop f [(x Int)] -> Int (+ x (count (iterate (range 2) 2 (fn [y i] (range 3))))))
                (f (generate (vox 2 1 1) (fn [p] 0)))";
    let program = Program::new(text);
    let without = run(&program, &recording);
    assert!(matches!(without, Outcome::Values { .. }), "{without:?}");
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
        // Two strings in what gets a raster that the text does not show.
        "(defop g [(x Float)] -> Float (if (= \"a\" \"b\") x 1.0))
         (defop f [(x Float)] -> Float (let [h g] (h x)))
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
