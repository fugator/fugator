//! Relations between times (AGENTS.md rule 30). What the time is is not stated here; the comparison
//! with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

fn holds(text: &str) {
    for tick in ticks(text) {
        assert_eq!(tick.value, Some(Value::Bool(true)), "{text}");
    }
}

fn floats(text: &str) -> Vec<f32> {
    let float = |tick: Tick| match tick.value {
        Some(Value::Float(x)) => x,
        other => panic!("{text}: {other:?}"),
    };
    ticks(text).into_iter().map(float).collect()
}

/// Spans, some of them no longer than nothing.
const SPANS: &[&str] = &[
    "(seconds 1)",
    "(seconds 0.25)",
    "(seconds 0.1)",
    "(seconds 0)",
    "(seconds -2.5)",
    "tick-dt",
];

/// TIME-05, TIME-07: `+` and `-` undo each other, also where a time runs round.
#[test]
fn adding_and_taking_away_undo_each_other() {
    for a in SPANS {
        holds(&format!("(= (- (+ now {a}) {a}) now)"));
        holds(&format!("(= (- (+ now {a}) now) {a})"));
        holds(&format!("(= (- (- {a})) {a})"));
        for b in SPANS {
            holds(&format!("(= (+ {a} {b}) (+ {b} {a}))"));
            holds(&format!("(= (- {a} {b}) (+ {a} (- {b})))"));
        }
    }
}

/// TIME-06: of two spans exactly one of smaller, equal and larger holds, and adding the time of
/// the tick to both changes nothing about it.
#[test]
fn times_have_an_order() {
    for a in SPANS {
        for b in SPANS {
            let count = |x: &str, y: &str| {
                format!("(+ (+ (if (< {x} {y}) 1 0) (if (= {x} {y}) 1 0)) (if (< {y} {x}) 1 0))")
            };
            holds(&format!("(= {} 1)", count(a, b)));
            holds(&format!("(= (< {a} {b}) (< (+ now {a}) (+ now {b})))"));
        }
    }
}

/// TIME-03, TIME-04, ISLAND-27: `tick-dt` is what `now` has gone on since the last tick.
#[test]
fn time_goes_on_by_tick_dt() {
    holds("(let [t now] (= t (+ (prev t (- now tick-dt)) tick-dt)))");
}

/// ISLAND-30, TIME-10: `tick-rate` is one over the seconds of `tick-dt`.
#[test]
fn the_rate_is_one_over_the_span() {
    let product = floats("(* tick-rate (seconds tick-dt))");
    for x in product {
        assert!((x - 1.0).abs() <= f32::EPSILON, "{x}");
    }
}

/// IF-02, ISLAND-30: where only some elements ask for the rate, they get the one that all get.
#[test]
fn some_elements_ask_for_the_rate() {
    for ask in ["(if (< x 1) tick-rate 0.0)", "(if (< x 1) 0.0 tick-rate)"] {
        let all = ask.replace("tick-rate", "rate");
        holds(&format!(
            "(let [rate tick-rate] (all (for-each [x (range 3)] (= {ask} {all}))))"
        ));
    }
}

/// TIME-09, TIME-10, TIME-11: a number of seconds that a span can hold comes back from it.
#[test]
fn seconds_come_back() {
    for x in ["0.0", "1.0", "0.5", "0.25", "-3.75", "100.0"] {
        holds(&format!("(= (seconds (seconds {x})) {x})"));
    }
}

/// TIME-12, TIME-13: a `cycle` stays from 0 to below 1, comes back after its span, and is 0 where
/// the span is no longer than nothing.
#[test]
fn a_cycle_stays_in_its_bounds() {
    for span in [
        "(seconds 1)",
        "(seconds 0.25)",
        "(seconds 0)",
        "(seconds -2.5)",
    ] {
        let zero = floats(&format!("(if (< (seconds 0) {span}) 1.0 0.0)"));
        for t in ["now", "(+ now (seconds 0.3))", "(- now (seconds 7.1))"] {
            for (x, open) in floats(&format!("(cycle {t} {span})")).iter().zip(&zero) {
                assert!((0.0..1.0).contains(x), "{t} {span}: {x}");
                assert!(*open == 1.0 || *x == 0.0, "{t} {span}: {x}");
            }
            holds(&format!(
                "(= (cycle (+ {t} {span}) {span}) (cycle {t} {span}))"
            ));
        }
    }
}

/// TIME-03: `now` is the time of the island in which it stands.
#[test]
fn each_island_has_its_own_time() {
    for clock in ["50", "60", "120"] {
        let island = |sent: &str| {
            ticks(&format!(
                "(defisland a :tick {clock} :out [(n Int :init 0)] \
                   (let [c (+ (prev c -1) 1) s (+ (prev s -1.0) 1.0)] (send {sent} -> n))) (port a n)"
            ))
        };
        let zero = format!("(if (= (seconds now) (/ s {clock}.0)) c -9)");
        assert_eq!(island(&zero), island("c"), "{clock}");
    }
}

/// LAG-14: what the language counts itself counts the whole time of a tick, however short the longest `tick-dt` is.
#[test]
fn a_short_tick_dt_shortens_no_waiting() {
    let counts = [
        "(count (filter [(time-true true) (time-true (< 2 c))] (fn [t] (< (seconds 0.05) t))))",
        "(sequence (stay 0 :for 0.05) (stay 1 :for 0.04) (stay 2))",
        "(match (states (A) ((A) (to (B) :after 0.05)) ((B) (to (A) :after 0.02))) ((A) 1) ((B) 2))",
        "(debounce (if (< c 2) 1 2) 0.04)",
        "(if (pulse-rate 30.0) 1 0)",
        "(delay c 0.05)",
        "(count (retain (if (< c 2) [1 2] [2 3]) :key (fn [k] k) :for 0.05))",
        "(round-int (* 100.0 (seconds (playhead m))))",
        "(round-int (* 100.0 (seconds (time-scaled 2.0))))",
        "(round-int (* 100.0 (xfade (if (< c 2) (A) (B)) :time 0.1 ((A) 1.0) ((B) 0.0))))",
    ];
    for count in counts {
        let island = |head: &str| {
            ticks(&format!(
                "(defenum Z (A) (B)) (Timeline m (Loop 0:00.02 0:00.1)) \
                 (defisland a :tick 60 {head} :out [(n Int :init 0)] \
                   (let [c (+ (prev c -1) 1)] (send {count} -> n))) (port a n)"
            ))
        };
        assert_eq!(island(":max-dt 0.001"), island(""), "{count}");
    }
}

/// LAG-13 to LAG-18: at a swap from a slow clock to a quick one some time lies between the last tick on the one and the first
/// on the other. What the language counts itself counts it, and stands from then on where it stood on the quick one alone.
#[test]
fn a_swap_to_another_rate_takes_no_time_away() {
    const COUNTS: [&str; 7] = [
        "(round-int (* 100.0 (seconds (time-true true))))",
        "(round-int (* 100.0 (seconds (since-enter))))",
        "(sequence (stay 0 :for 0.05) (stay 1 :for 0.04) (stay 2))",
        "(match (states (A) ((A) (to (B) :after 0.04)) ((B) (to (A) :after 0.03))) ((A) 1) ((B) 2))",
        "(round-int (* 100.0 (seconds (playhead m))))",
        "(round-int (* 100.0 (seconds (time-scaled 2.0))))",
        "(round-int (* 100.0 (seconds (state-time z))))",
    ];
    let island = |count: &str, tick: &str| {
        format!(
            "(defenum Z (A) (B)) (Timeline m (Loop 0:00.02 0:00.1)) \
             (defisland a :tick {tick} :out [(n Int :init 0)] \
               (let [z (states (A) ((A) (to (B) :after 0.03)) ((B) (to (A) :after 0.04)))] \
                 (send {count} -> n))) (port a n)"
        )
    };
    let given = |text: &str| match run(&Program::new(text), &Recording::of_block(text, 14)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    };
    for count in COUNTS {
        let quick = given(&island(count, "60"));
        for slow in ["5", "20", "30", "50"] {
            for at in 1..5 {
                let versions = [slow, "60"].map(|tick| island(count, tick));
                let ticks = given(&versions.join(&format!("\n;; === swap {at}\n")));
                // `main` reads one tick later, and a state goes only one step in a tick, however long it was over (LAG-16).
                let later = at + 2;
                assert_eq!(
                    ticks[later..],
                    quick[later..],
                    "{count} from {slow} at {at}"
                );
            }
        }
    }
}

/// The lines with this finding, whether the program computes or not.
fn found(code: &str, text: &str) -> Vec<u32> {
    let findings = match run(&Program::new(text), &Recording::ticks(1)) {
        Outcome::Values { findings, .. } | Outcome::Error { findings } => findings,
        _ => panic!("{text}"),
    };
    let lines = findings.iter().filter(|of| of.code == code);
    lines.map(|of| of.line).collect()
}

/// The lines with this hint, with an operator `half` and what else the program needs in one line in front.
fn hinted(code: &str, body: &str) -> Vec<u32> {
    let text = format!(
        "(Control tempo :default 1.0 :range [0 4]) (defop half [(x Float)] -> Float (/ x 2.0))\n{body}"
    );
    found(code, &text)
}

/// STATE-52, STATE-53: each wave over the seconds of the show has its hint, on whatever way they come to it, and over a time
/// that begins anew none has one.
#[test]
fn a_wave_of_the_whole_show_has_a_hint() {
    let of = |body: &str| hinted("W-HINWEIS-37", body);
    for wave in ["sin", "cos", "tan", "fract"] {
        let straight = of(&format!("(+ 0.0\n ({wave} (seconds now)))"));
        assert_eq!(straight.len(), 1, "{wave}");
        for way in [
            "(let [s (seconds now)] (+ 0.0\n (WAVE s)))",
            "(let [t now s (half (seconds t))] (+ 0.0\n (WAVE (* 3.0 s))))",
            "(let [f (fn [x] (+ x 1.0))] (+ 0.0\n (WAVE (f (seconds now)))))",
            "(let [f (fn [x] (+ 0.0\n (WAVE x)))] (f (seconds now)))",
            "(+ 0.0\n (WAVE (- (/ (seconds (time-scaled 2.0)) 4.0))))",
        ] {
            let text = way.replace("WAVE", wave);
            assert_eq!(of(&text), straight, "{text}");
        }
        for time in [
            "(seconds (since-enter))",
            "(cycle now (seconds 4.0))",
            "(/ 1.0 (seconds now))",
            // What another call gets does not come out of this one.
            "(let [x (half (seconds now))] (half 1.0))",
        ] {
            let text = format!("({wave} {time})");
            assert_eq!(of(&text), [], "{text}");
        }
    }
}

/// STATE-52, STATE-54: the seconds of the show times what changes while it runs have a hint, whichever of the two stands
/// first and wherever they are multiplied; times what stands in the text they have none.
#[test]
fn a_tempo_that_is_multiplied_has_a_hint() {
    let of = |body: &str| hinted("W-HINWEIS-38", body);
    let straight = of("(+ 0.0\n (* (control tempo) (seconds now)))");
    assert_eq!(straight.len(), 1);
    for way in [
        "(+ 0.0\n (* (seconds now) (control tempo)))",
        "(let [k (half (control tempo)) s (seconds now)] (+ 0.0\n (* 2.0 s k)))",
        "(let [f (fn [x y] (+ 0.0\n (* x y)))] (f (seconds now) (control tempo)))",
        "(let [f (fn [x] (control tempo))] (+ 0.0\n (* (f 1.0) (seconds now))))",
    ] {
        assert_eq!(of(way), straight, "{way}");
    }
    for way in [
        "(* 2.0 (seconds now))",
        "(+ (control tempo) (seconds now))",
        "(* (control tempo) (seconds (since-enter)))",
        "(seconds (time-scaled (control tempo)))",
    ] {
        assert_eq!(of(way), [], "{way}");
    }
}

/// STATE-55, STATE-57: what a `prev` gives and a number of the text makes smaller fades with each picture, and has its hint
/// at the `*` on whatever way it comes back.
#[test]
fn what_fades_with_each_picture_has_a_hint() {
    let of = |body: &str| hinted("W-HINWEIS-39", body);
    let straight = of("(let [x (max 0.1\n (* 0.9 (prev x 1.0)))] x)");
    assert_eq!(straight.len(), 1);
    for way in [
        "(let [x (max 0.1\n (* (prev x 1.0) 0.9))] x)",
        "(let [x (max 0.1\n (* 2.0 (prev x 1.0) 0.9))] x)",
        "(let [x (+ 0.1\n (* 0.9 (clamp (- (prev x 1.0) 0.1) 0.0 1.0)))] x)",
        "(let [x (let [y (max 0.1\n (* 0.9 (prev x 1.0)))] (/ y 1.5))] x)",
        "(let [x (if (entered?) 1.0\n (* 0.9 (prev x 1.0)))] x)",
        "(let [f (fn [v] (max 0.1\n (* 0.9 v))) x (f (prev x 1.0))] x)",
        // The number comes with a call, and the hint stands there.
        "(let [f (fn [v k] (* k v)) x (max 0.1\n (f (prev x 1.0) 0.9))] x)",
        "(defisland a :tick :display (let [x (max 0.1\n (* 0.9 (prev x 1.0)))] x))",
    ] {
        assert_eq!(of(way), straight, "{way}");
    }
    for other in [
        "(let [x (max 0.1 (* 1.0 (prev x 1.0)))] x)",
        "(let [x (max 0.1 (* -0.5 (prev x 1.0)))] x)",
        "(let [k 0.9 x (- 1.0 (* 0.9 (prev x 1.0)))] x)",
        "(let [x (if (> (* 0.9 (prev x 1.0)) 0.5) 1.0 0.0)] x)",
        // It goes into another binding than the one that the `prev` reads.
        "(let [y 1.0 x (* 0.9 (prev y 1.0))] x)",
        "(defisland a :tick 60 (let [x (max 0.1 (* 0.9 (prev x 1.0)))] x))",
    ] {
        assert_eq!(of(other), [], "{other}");
    }
}

/// STATE-56, STATE-58, LAG-22: no hint in the body of an `every-when`, where something computes with the time that a tick
/// takes, and where the text says how many pictures come in a second at the first output that `main` writes to.
#[test]
fn what_fades_with_the_time_has_no_hint() {
    let of = |body: &str| hinted("W-HINWEIS-39", body);
    for body in [
        "(every-when (pulse-rate 30) (let [x (max 0.1 (* 0.9 (prev x 1.0)))] x))",
        "(let [x (max 0.1 (* 0.9 (seconds tick-dt) (prev x 1.0)))] x)",
        "(let [x (max 0.1 (/ (* 0.9 (prev x 1.0)) tick-rate))] x)",
        "(let [dt (half (seconds tick-dt)) x (+ 0.1 (* dt (* 0.9 (prev x 1.0))))] x)",
        "(let [x (max 0.1 (* 0.9 _ (prev x 1.0)))] x)",
    ] {
        assert_eq!(of(body), [], "{body}");
    }
    let shown = |first: &str, second: &str| {
        let text = format!(
            "(Venue V (Output wand :display 1{first}) (Output tor :display 2{second}))\n\
             (output wand (generate (pixels 2 1) (fn [p] (rgb 0.1 0.2 0.3))))\n\
             (output tor (generate (pixels 2 1) (fn [p] (rgb 0.1 0.2 0.3))))\n\
             (let [x (max 0.1 (* 0.9 (prev x 1.0)))] x)"
        );
        (found("W-HINWEIS-39", &text), found("E-GERAET-02", &text))
    };
    let (straight, none) = shown("", "");
    assert_eq!((straight.len(), none.len()), (1, 0));
    assert_eq!(shown(" :rate 60", ""), (vec![], vec![]));
    // Only the first one says how many pictures there are.
    let (hints, wrong) = shown("", " :rate 60");
    assert_eq!((hints, wrong.len()), (straight, 1));
}

/// STATE-54, STATE-55: a program has the same hints however much of it reads what they are about, and none stops for that.
#[test]
fn a_large_program_has_the_same_hints() {
    let names = |many: usize| -> String {
        let products = |k: usize| -> String {
            (0..10)
                .map(|j| format!(" (* n {k}.5) (* s 0.{j}) (* x 0.{j}5)"))
                .collect()
        };
        (0..many)
            .map(|k| format!(" a{k} (+ 0.0{})", products(k)))
            .collect()
    };
    let text = |many: usize| {
        format!(
            "(let [n (+ (prev n 0.0) 1.0) s (seconds now)\n x (max 0.1 (* 0.9 (prev x 1.0)))
               t (* s (control tempo)) y (+ (* 0.5 (prev y 0.0)) t){}] (+ x y))",
            names(many)
        )
    };
    for code in ["W-HINWEIS-38", "W-HINWEIS-39"] {
        let hints = hinted(code, &text(1));
        assert!(!hints.is_empty(), "{code}");
        assert_eq!(hinted(code, &text(1000)), hints, "{code}");
    }
}

/// A state on 4,096 ways through 300 operators, one in the other: the check ends before it has kept each of them, for that
/// would take more memory than a computer has.
#[test]
fn a_state_on_too_many_ways_ends_the_check() {
    let operators: String = (0..300)
        .map(|k| {
            let next = k + 1;
            let body = match k < 12 {
                true => format!("(+ (f{next} x) (f{next} (max x 0.1)))"),
                false => format!("(f{next} x)"),
            };
            format!("(defop f{k} [(x Float)] -> Float {body})\n")
        })
        .collect();
    let text = format!(
        "{operators}(defop f300 [(x Float)] -> Float (* 0.9 x))\n(let [s (max 0.1 (f0 (prev s 1.0)))] s)"
    );
    let outcome = run(&Program::new(&text), &Recording::ticks(1));
    assert!(matches!(outcome, Outcome::Stop { .. }), "{outcome:?}");
}

/// STATE-54, STATE-55, STATE-57: each has its hint in however large a program it stands: where each state is computed of the
/// one before, where each reads all that is there, and where many ways lead to one.
#[test]
fn each_has_its_hint_in_a_large_program() {
    let circle = |many: usize| -> String {
        let states = (1..many).map(|k| {
            let before = k - 1;
            format!("\n x{k} (+ (* 0.9 (prev x{k} 0.0)) (* 0.1 x{before}))")
        });
        let last = many - 1;
        let first = format!("x0 (+ (* 0.9 (prev x0 0.0)) (* 0.1 (prev x{last} 1.0)))");
        format!("(let [{first}{}] x{last})", states.collect::<String>())
    };
    let wide = |many: usize| -> String {
        let names = |of: &str| -> String {
            (0..2 * many)
                .map(|k| of.replace('K', &k.to_string()))
                .collect()
        };
        let states = (0..many).map(|k| format!("\n x{k} (+ z (* 0.9 (prev x{k} 0.0)))"));
        let (all, sum) = (names(" aK (float K)"), names(" aK"));
        format!(
            "(let [{all} z (+ 0.0{sum}){}] x0)",
            states.collect::<String>()
        )
    };
    let called = |many: usize| -> String {
        let reads = " k".repeat(500);
        let calls: String = (0..500).map(|k| format!(" (all {k}.0)")).collect();
        let states = (0..many).map(|k| format!("\n x{k} (+ (all 1.0) (* 0.9 (prev x{k} 0.0)))"));
        let states: String = states.collect();
        format!("(defop all [(k Float)] -> Float (+{reads})) (let [z (+{calls}){states}] (+ z x0))")
    };
    // Each product with the seconds hangs on something that changes far behind it (STATE-54).
    let behind = |many: usize| -> String {
        let names = (1..300).map(|k| format!(" t{k} (+ 0.5 t{})", k - 1));
        let names: String = names.collect();
        let products = (0..many).map(|_| "\n (* s t299)");
        let products: String = products.collect();
        format!("(let [s (seconds now) t0 (control tempo){names}] (+ 0.0{products}))")
    };
    let texts: [(&str, &dyn Fn(usize) -> String); 4] = [
        ("W-HINWEIS-39", &circle),
        ("W-HINWEIS-39", &wide),
        ("W-HINWEIS-39", &called),
        ("W-HINWEIS-38", &behind),
    ];
    for (code, text) in texts {
        let few = hinted(code, &text(3)).len();
        assert!(few >= 3, "{}", text(3));
        assert_eq!(hinted(code, &text(300)).len(), 100 * few, "{}", text(3));
    }
}

/// STATE-57: what goes into a method, or into a parameter that is given twice, goes on there as in any call.
#[test]
fn a_hint_goes_with_each_argument() {
    let of = |definitions: &str, call: &str| {
        let text = format!(
            "(defop halo [(x Float) :k (k Float :default 0.0)] -> Float (let [g (max k (* 1.5 (prev g x)))] g))
             {definitions}\n(let [w (halo 1.0)]\n {call})"
        );
        hinted("W-HINWEIS-39", &text)
    };
    let straight = of("", "(halo 1.0 :k (* 0.9 w))");
    assert_eq!(straight.len(), 1);
    let method = "(definterface Z [t] (z [(x t) (k Float)] -> Float)) (instance Z Int (z [x k] (halo 1.0 :k k)))";
    assert_eq!(of(method, "(z 3 (* 0.9 w))"), straight);
    assert_eq!(of("", "(halo 1.0 :k 0.2 :k (* 0.9 w))"), straight);
}

/// LAG-04, LAG-21: what stands behind the two words at the head of an island, and that an island on the clock of the
/// display has neither. While no line says that the computer stands still, they change nothing.
#[test]
fn an_island_says_how_it_catches_up() {
    let island = |head: &str| {
        format!(
            "(defisland a {head} :out [(n Int :init 0)] (let [c (+ (prev c -1) 1)] (send c -> n)))\n(port a n)"
        )
    };
    let plain = ticks(&island(":tick 60"));
    for words in [
        ":on-overrun :catch-up",
        ":on-overrun :skip",
        ":max-catchup 0",
        ":max-catchup 0.5",
        ":on-overrun :catch-up :max-catchup 2.0",
    ] {
        assert_eq!(
            ticks(&island(&format!(":tick 60 {words}"))),
            plain,
            "{words}"
        );
        let shown = island(&format!(":tick :display {words}"));
        assert_eq!(found("E-FORM-03", &shown), [1], "{words}");
    }
    for words in [
        ":on-overrun :wait",
        ":max-catchup -1.0",
        ":max-catchup (+ 0.5 0.5)",
        ":on-overrun :skip :max-catchup 1.0",
    ] {
        let text = island(&format!(":tick 60 {words}"));
        assert_eq!(found("E-FORM-03", &text), [1], "{words}");
    }
}
