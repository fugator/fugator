//! Relations between two versions of a program of which the later one says with `Moved` what a place of the one before is
//! now (AGENTS.md rule 30). What a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Two ways to write one program, each with the hints that lead to it from the other one. Each shows the number `K`, too.
const TWO_WAYS: &[[[&str; 2]; 2]] = &[
    // Another name, which an `every-when` reads and does not run again for (SWAP-36, SWAP-46).
    [
        [
            "(Moved [main summe] [main n])",
            "(let [t (+ (prev t 0) 1) n (+ (prev n 0) t) h (every-when (= t 2) (* 10 n))] [K n h])",
        ],
        [
            "(Moved [main n] [main summe])",
            "(let [t (+ (prev t 0) 1) summe (+ (prev summe 0) t) h (every-when (= t 2) (* 10 summe))] [K summe h])",
        ],
    ],
    // Two that have the name of the other one (SWAP-36).
    [
        [
            "(Moved [main a] [main b])\n(Moved [main b] [main a])",
            "(let [a (+ (prev a 0) 1) b (+ (prev b 5) 100)] [K a b])",
        ],
        [
            "(Moved [main a] [main b])\n(Moved [main b] [main a])",
            "(let [b (+ (prev b 0) 1) a (+ (prev a 5) 100)] [K b a])",
        ],
    ],
    // What stands in it goes along (SWAP-37).
    [
        [
            "(Moved [main zwei] [main x zaehler])",
            "(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))\n(let [x (* 2 (zaehler 3))] [K x])",
        ],
        [
            "(Moved [main x zaehler] [main zwei])",
            "(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))\n\
             (let [zwei (zaehler 3) x (* 2 zwei)] [K x])",
        ],
    ],
    // An operator around it, with the wire that it reads (SWAP-37, SWAP-56).
    [
        [
            "(Moved [main tempo g tempo] [main tempo])",
            "(let [t (+ (prev t 0) 1) ort (* t t) tempo (- ort (prev ort 0))] [K tempo])",
        ],
        [
            "(Moved [main tempo] [main tempo g tempo])",
            "(defop g [(wert Int)] -> Int (let [tempo (- wert (prev wert 0))] tempo))\n\
             (let [t (+ (prev t 0) 1) ort (* t t) tempo (g ort)] [K tempo])",
        ],
    ],
    // One in each instance of an operator (SWAP-47).
    [
        [
            "(Moved [zaehler stand] [zaehler n])",
            "(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))\n[K (zaehler 1) (zaehler 10)]",
        ],
        [
            "(Moved [zaehler n] [zaehler stand])",
            "(defop zaehler [(s Int)] -> Int (let [stand (+ (prev stand 0) s)] stand))\n[K (zaehler 1) (zaehler 10)]",
        ],
    ],
    // One in each element, also where these come and go, and with an operator around it (SWAP-49).
    [
        [
            "(Moved [main xs for-each a g a] [main xs for-each n])",
            "(let [t (+ (prev t 0) 1)\n\
             \x20     xs (for-each [x (if (< (mod t 3) 2) [1 2] [2 3]) :key x] (let [n (+ (prev n 0) x)] n))]\n\
             \x20 (append [K] xs))",
        ],
        [
            "(Moved [main xs for-each n] [main xs for-each a g a])",
            "(defop g [(x Int)] -> Int (let [a (+ (prev a 0) x)] a))\n\
             (let [t (+ (prev t 0) 1)\n\
             \x20     xs (for-each [x (if (< (mod t 3) 2) [1 2] [2 3]) :key x] (let [a (g x)] a))]\n\
             \x20 (append [K] xs))",
        ],
    ],
    // One element by its key, which gets a name of its own (SWAP-42).
    [
        [
            "(Moved [main erste] [main xs for-each (key 1) n])",
            "(let [xs (for-each [x [1 2] :key x] (let [n (+ (prev n 0) x)] n))] (append [K] xs))",
        ],
        [
            "(Moved [main xs for-each (key 1) n] [main erste])",
            "(let [erste (+ (prev erste 0) 1)\n\
             \x20     xs (for-each [x [2] :key x] (let [n (+ (prev n 0) x)] n))]\n\
             \x20 (append [K erste] xs))",
        ],
    ],
    // Elements in elements, each by its key, and an operator that one of the two calls (SWAP-42).
    [
        [
            "(Moved [main xs for-each (key 1) ys for-each (key \"b\") a g a] [main xs for-each (key 1) ys for-each (key \"b\") n])\n\
             (Moved [main xs for-each (key 1) ys for-each (key \"a\") a g a] [main xs for-each (key 1) ys for-each (key \"a\") n])\n\
             (Moved [main xs for-each (key 2) ys for-each a g a] [main xs for-each (key 2) ys for-each n])",
            "(let [xs (for-each [x [1 2] :key x]\n\
             \x20          (let [ys (for-each [y [\"a\" \"b\"] :key y] (let [n (+ (prev n 0) x)] n))] (fold 0 ys (fn [p q] (+ (* 100 p) q)))))]\n\
             \x20 (append [K] xs))",
        ],
        [
            "(Moved [main xs for-each (key 1) ys for-each n] [main xs for-each (key 1) ys for-each a g a])\n\
             (Moved [main xs for-each (key 2) ys for-each (key \"a\") n] [main xs for-each (key 2) ys for-each (key \"a\") a g a])\n\
             (Moved [main xs for-each (key 2) ys for-each (key \"b\") n] [main xs for-each (key 2) ys for-each (key \"b\") a g a])",
            "(defop g [(x Int)] -> Int (let [a (+ (prev a 0) x)] a))\n\
             (let [xs (for-each [x [1 2] :key x]\n\
             \x20          (let [ys (for-each [y [\"a\" \"b\"] :key y] (let [a (g x)] a))] (fold 0 ys (fn [p q] (+ (* 100 p) q)))))]\n\
             \x20 (append [K] xs))",
        ],
    ],
    // An operator that an `every-when` calls twice, by a hint for each call: it does not run again (SWAP-46).
    [
        [
            "(Moved [main h (z 1) m] [main h (z 1) n])\n(Moved [main h (z 2) m] [main h (z 2) n])",
            "(defop z [(p Int)] -> Int (let [n (* 10 p)] (+ n 1)))\n\
             (let [t (+ (prev t 0) 1) h (every-when (= t 1) (+ (z t) (z (* 2 t))))] [K h])",
        ],
        [
            "(Moved [main h (z 1) n] [main h (z 1) m])\n(Moved [main h (z 2) n] [main h (z 2) m])",
            "(defop z [(p Int)] -> Int (let [m (* 10 p)] (+ m 1)))\n\
             (let [t (+ (prev t 0) 1) h (every-when (= t 1) (+ (z t) (z (* 2 t))))] [K h])",
        ],
    ],
    // What holds, in an operator and without one (SWAP-37, SWAP-53).
    [
        [
            "(Moved [main h g h] [main h])",
            "(let [t (+ (prev t 0) 1) h (hold-when (= (mod t 3) 1) (try (at! [4 5 6] (mod t 5)) :hold 1) :init 7)] [K h])",
        ],
        [
            "(Moved [main h] [main h g h])",
            "(defop g [(t Int)] -> Int (let [h (hold-when (= (mod t 3) 1) (try (at! [4 5 6] (mod t 5)) :hold 1) :init 7)] h))\n\
             (let [t (+ (prev t 0) 1) h (g t)] [K h])",
        ],
    ],
];

/// The program that shows this number, too.
fn shows(text: &str, number: u32) -> String {
    text.replace('K', &number.to_string())
}

/// SWAP-36, SWAP-37, SWAP-46, SWAP-47, SWAP-49, SWAP-56: a program that is only written in another way goes on, whenever the
/// hints that say so come, and nothing is lost. Without them it does not.
#[test]
fn a_program_that_is_written_in_another_way_goes_on() {
    for both in TWO_WAYS {
        for [[_, from], [hints, to]] in [*both, [both[1], both[0]]] {
            let (before, after) = (shows(from, 0), shows(to, 1));
            let expected = [ticks(&before), ticks(&after)];
            let mut matters = false;
            for k in 1..TICKS {
                let with = |hints: &str, confirm: &str| {
                    ticks(&format!(
                        "{before}\n;; === swap {k}{confirm}\n{hints}\n{after}"
                    ))
                };
                let taken = with(hints, "");
                assert_eq!(taken[..k], expected[0][..k], "{before}\n{k}\n{after}");
                assert_eq!(taken[k..], expected[1][k..], "{before}\n{k}\n{after}");
                matters |= with("", " confirm")[k..] != expected[1][k..];
            }
            assert!(matters, "{before}\n{after}");
        }
    }
}

/// SWAP-42: a hint that names one element by its key brings over what this one had, and nothing of the others.
#[test]
fn a_hint_for_one_element_is_for_that_one_only() {
    let program = |name: &str, number: u32| {
        format!(
            "(append [{number}] (for-each [x [3 1 2] :key x] (let [{name} (+ (prev {name} 0) x)] {name})))"
        )
    };
    let (before, after) = (program("n", 0), program("summe", 1));
    let shown = |ticks: Vec<Tick>| -> Vec<Vec<Value>> {
        let of = ticks.into_iter().map(|tick| match tick.value {
            Some(Value::List(of)) => of.to_vec(),
            other => panic!("{other:?}"),
        });
        of.collect()
    };
    for k in 1..TICKS {
        let taken = |hint: &str| {
            shown(ticks(&format!(
                "{before}\n;; === swap {k} confirm\n{hint}\n{after}"
            )))
        };
        let (all, none) = (
            taken("(Moved [main for-each n] [main for-each summe])"),
            taken(""),
        );
        for (at, key) in [3, 1, 2].iter().enumerate() {
            let place = |name: &str| format!("[main for-each (key {key}) {name}]");
            let one = taken(&format!("(Moved {} {})", place("n"), place("summe")));
            for tick in 0..TICKS {
                for (element, value) in one[tick].iter().enumerate() {
                    let from = if element == at + 1 { &all } else { &none };
                    assert_eq!(value, &from[tick][element], "{k} {key} {tick} {element}");
                }
            }
        }
    }
}

/// SWAP-42, SWAP-36: a hint that leads out of one element takes the state of that one only. The place that it names goes on
/// with it, that element begins anew, and the others go on.
#[test]
fn a_hint_out_of_one_element_leaves_the_others() {
    let program = |number: u32| {
        format!(
            "(let [w (+ (prev w 100) 1)]\n\
             \u{20} (append [{number} w] (for-each [x [3 1 2] :key x] (let [m (+ (prev m 0) x)] m))))"
        )
    };
    let shown = |text: &str| -> Vec<Vec<i32>> {
        let of = ticks(text).into_iter().map(|tick| match tick.value {
            Some(Value::List(of)) => of.to_vec(),
            other => panic!("{other:?}"),
        });
        let number = |of: Value| match of {
            Value::Int(n) => n,
            other => panic!("{other:?}"),
        };
        of.map(|of| of.into_iter().map(number).collect()).collect()
    };
    let none = shown(&program(1));
    for k in 1..TICKS {
        for (at, key) in [3, 1, 2].iter().enumerate() {
            let taken = shown(&format!(
                "{}\n;; === swap {k} confirm\n(Moved [main for-each (key {key}) m] [main w])\n{}",
                program(0),
                program(1)
            ));
            let at = at + 2;
            for tick in k..TICKS {
                let mut expected = none[tick].clone();
                expected[1] += none[k - 1][at] - none[k - 1][1];
                expected[at] = none[tick - k][at];
                assert_eq!(taken[tick], expected, "{k} {key} {tick}");
            }
        }
    }
}

/// SWAP-53: a `hold-when` keeps its value when another one that lets everything through comes to stand around it, or goes.
#[test]
fn a_hold_when_is_found_whatever_stands_around_it() {
    let inside = "(hold-when (= (mod t 4) 1) t :init 0)";
    let holds = |what: &str| format!("(let [t (+ (prev t 0) 1)] [K {what}])");
    let ways = [
        inside.to_string(),
        format!("(hold-when (< 0 t) {inside} :init 9)"),
        format!("(try (+ (at! [0] 0) (hold-when (< 0 t) {inside} :init 9)) :hold 8)"),
    ];
    let ways = ways.map(|of| holds(&of));
    for from in &ways {
        for to in &ways {
            let (before, after) = (shows(from, 0), shows(to, 1));
            let expected = [ticks(&before), ticks(&after)];
            for k in 1..TICKS {
                let taken = ticks(&format!("{before}\n;; === swap {k} confirm\n{after}"));
                assert_eq!(taken[..k], expected[0][..k], "{before}\n{k}\n{after}");
                assert_eq!(taken[k..], expected[1][k..], "{before}\n{k}\n{after}");
            }
        }
    }
}

/// SWAP-67: where an operator that each element calls is written out, and only one of the elements still computes, the wire
/// that takes the place of its input goes on with what that one had, whichever it is and however many versions came between.
#[test]
fn the_value_that_was_computed_last_goes_over() {
    let program = |alone: usize, body: &str, number: u32| {
        format!(
            "(let [t (+ (prev t 0) 1) a (* t t)]\n\
             \x20 [{number} (fold 0 (for-each [x [1 2 3]] (if (or (= x {alone}) (< t 2)) {body} 0)) (fn [y z] (+ y z)))])"
        )
    };
    let operator = "(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))";
    let hint = "(Moved [main for-each (then) g d] [main for-each (then) d])";
    for alone in 1..=3 {
        let before = |number| format!("{operator}\n{}", program(alone, "(g a)", number));
        let after = format!(
            "{hint}\n{}",
            program(alone, "(let [d (- a (prev a 0))] d)", 2)
        );
        let expected = [0, 1, 2].map(|number| ticks(&before(number)));
        for k in 3..TICKS {
            let text = format!("{}\n;; === swap {k}\n{after}", before(0));
            let taken = ticks(&text);
            assert_eq!(taken[..k], expected[0][..k], "{text}");
            assert_eq!(taken[k..], expected[2][k..], "{text}");
            let other = before(1);
            let text = format!(
                "{}\n;; === swap 2\n{other}\n;; === swap {k}\n{after}",
                before(0)
            );
            let taken = ticks(&text);
            assert_eq!(taken[2..k], expected[1][2..k], "{text}");
            assert_eq!(taken[k..], expected[2][k..], "{text}");
        }
    }
}

/// Where a swap stops at a hint, the line is that of the hint in the version that comes with this swap, whatever hints the
/// versions before had, and also where it is found while the engine asks which version runs when a later one comes.
#[test]
fn a_stop_names_the_hint_at_which_it_stops() {
    let program = |island: &str, name: &str| {
        format!(
            "(defisland {island} :tick 60 :out [(p Int :init 0)]\n\
             \x20 (let [{name} (+ (prev {name} 0) 1)] (send {name} -> p)))\n(port {island} p)\n"
        )
    };
    let [first, second] = ["a", "b"].map(|name| program("uhr", name));
    let [third, fourth] = ["b", "c"].map(|name| program("takt", name));
    let followed = "(Moved [uhr a] [uhr b])\n";
    // What a hint for a whole island says, no rule tells.
    let an_island = "(Moved [uhr] [takt])\n";
    let behind = "(Moved [takt b] [takt c])\n";
    let until = format!("{first};; === swap 1\n{followed}{second};; === swap 2\n");
    let line = 1 + until.lines().count() as u32;
    let until = format!("{until}{an_island}{third}");
    for text in [
        until.clone(),
        format!("{until};; === swap 4\n{behind}{fourth}"),
    ] {
        match run(&Program::new(&text), &Recording::ticks(TICKS)) {
            Outcome::Stop { at: Some(at), .. } => assert_eq!(at.line, line, "{text}"),
            other => panic!("{text}: {other:?}"),
        }
    }
}
