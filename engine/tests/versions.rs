//! Relations between blocks of several versions, with the restarts and swaps between them, and
//! programs with `Stored` (AGENTS.md rule 30). What a program gives is not stated here; the
//! comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 9;

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::ticks(TICKS))
}

fn ticks(text: &str) -> Vec<Tick> {
    match answer(text) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// Programs whose state lies in cells of all kinds: of a name, without one, of an operator, of the
/// elements of a `for-each`, of an `every-when`, of a branch, also of a `match`, of a `retain`, of an
/// island and of an operator of another module. In one of them a source comes in, too.
const WITH_STATE: &[&str] = &[
    "(let [n (+ (prev n 0) 1)] n)",
    "(let [t (+ (prev t 0) 1) n (+ (prev n 0 :reset (= (mod t 4) 0)) t)] n)",
    "(let [t (+ (prev t 0) 1) a (hold-when (= (mod t 3) 1) t :init 0)]\n\
     \x20 (+ a (* 100 (hold-when (= (mod t 5) 2) (hold-when (= (mod t 2) 0) t :init 7) :init 9))))",
    "(let [a (+ (prev a 0) 1) b (+ (prev b 5) a)] (* a b))",
    "(defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))\n\
     (let [a (zaehler 1) b (zaehler 10)] (+ a b))",
    "(let [t (+ (prev t 0) 1) xs (if (= (mod t 3) 0) [1 2] [2 3])]\n\
     \x20 (for-each [x xs :key x] (let [n (+ (prev n 0) x)] n)))",
    "(let [t (+ (prev t 0) 1) h (every-when (= (mod t 3) 0) t)] (+ (* 100 h) t))",
    "(let [t (+ (prev t 0) 1)] (if (= (mod t 2) 0) (let [n (+ (prev n 0) 1)] n) 0))",
    "(let [t (+ (prev t 0) 1) r (reset-when (= (mod t 4) 0) (let [n (+ (prev n 0) 1)] n))] r)",
    "(let [t (+ (prev t 0) 1) r (retain [(mod t 3)] :key (fn [x] x) :for 0.04)]\n\
     \x20 (for-each [e r] (+ e.value (if e.alive 10 20))))",
    "(defisland a :tick 90 :out [(n Int :init 0)] (let [c (+ (prev c 0) 1)] (send c -> n)))\n\
     (let [m (port a n)] m)",
    "(defenum Farbe (Rot) (Gelb) (Blau))\n\
     (let [t (+ (prev t 0) 1) f (if (= (mod t 3) 0) (Rot) (if (= (mod t 3) 1) (Gelb) (Blau)))]\n\
     \x20 (match f ((Rot) (let [n (+ (prev n 0) 1)] n)) ((Gelb) (* t 100)) ((Blau) t)))",
    "(Pen stift)\n(let [n (+ (prev n 0) 1)] (+ n (count (port stift pen))))",
    "(use teile)\n(let [a (zaehler 1) b (zaehler 10)] (+ a b))\n;; ---\n(module teile)\n\
     (defop zaehler [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))",
    "(defrecord Meter (wert Int))\n\
     (defop + [(a Meter) (b Meter)] -> Meter (Meter :wert (+ a.wert b.wert)))\n\
     (let [n (+ (prev n (Meter :wert 0)) (Meter :wert 1))] n.wert)",
    "(let [t (+ (prev t 0) 1) z (every-when (= (mod t 3) 0) (* t 2)) e (every-when (= t 99) z)]\n\
     \x20 (+ (prev z 1) (* 100 e)))",
];

/// The program with a comment and other white space; a line between modules stays as it is.
fn spaced(text: &str) -> String {
    let lines = text.lines().map(|line| match line {
        ";; ---" => line.to_string(),
        _ => line.replace(' ', "  "),
    });
    let lines: Vec<String> = lines.collect();
    format!("; anders geschrieben\n\n{}", lines.join("\n"))
}

/// SWAP-02, SWAP-08, SWAP-18: a swap to a version with the same text, or with other white space and
/// comments alone, takes everything over, so the run goes on as if there had been none.
#[test]
fn a_swap_to_the_same_program_changes_nothing() {
    for text in WITH_STATE {
        let plain = ticks(text);
        for other in [text.to_string(), spaced(text)] {
            for k in [1, 4, 8] {
                let block = format!("{text}\n;; === swap {k}\n{other}");
                assert_eq!(ticks(&block), plain, "{block}");
            }
            let block = format!("{text}\n;; === swap 2\n{other}\n;; === swap 5\n{text}");
            assert_eq!(ticks(&block), plain, "{block}");
        }
    }
}

/// SWAP-11, COLL-01: how many elements a list has that waits beside a hole does not hang on what they are, also where a
/// function computes with their number.
#[test]
fn a_list_that_waits_says_how_long_it_is() {
    let given = |list: &str| -> Vec<Option<Value>> {
        let version = |sent: &str, of: &str| {
            format!(
                "(defisland a :tick 60 :out [(n Int :init 0)] (send {of} -> n))\n(send {sent} -> p)\n(port a n)"
            )
        };
        let before = version(list, "(count (port main p :read :all))");
        let of = "(fold 0 (port main p :read :all) (fn [s x] (+ s (count x))))";
        let ticks = ticks(&format!("{before}\n;; === swap 2\n{}", version("_", of)));
        ticks.into_iter().map(|tick| tick.value).collect()
    };
    let numbers = given("[1 2]");
    assert!(numbers.windows(2).any(|two| two[0] != two[1]));
    for element in [
        "(vec2 0.5 0.25)",
        "(stereo 0.5 0.25)",
        "[1]",
        "0.5",
        "(Some 1)",
    ] {
        assert_eq!(
            given(&format!("[{element} {element}]")),
            numbers,
            "{element}"
        );
    }
}

/// SWAP-01, SWAP-12, SWAP-14: a swap that loses a cell, also with an island, and is not confirmed changes
/// nothing; one that is confirmed goes on with the new version, here one without state.
#[test]
fn a_loss_needs_a_word_that_confirms_it() {
    let island =
        "(defisland a :tick 60 :out [(n Int :init 0)] (let [c (+ (prev c 0) 1)] (send c -> n)))";
    let other = "(let [m 7] (* m 6))";
    for text in ["(let [n (+ (prev n 0) 1)] n)", &format!("{island}\n5")] {
        let (plain, after) = (ticks(text), ticks(other));
        for k in [1, 4, 8] {
            let refused = ticks(&format!("{text}\n;; === swap {k}\n{other}"));
            assert_eq!(refused, plain, "{k}");
            let confirmed = ticks(&format!("{text}\n;; === swap {k} confirm\n{other}"));
            assert_eq!(confirmed[..k], plain[..k], "{k}");
            assert_eq!(confirmed[k..], after[k..], "{k}");
        }
    }
}

/// SWAP-13: a cell that the new version brings begins with its start value, as it does where the
/// program begins, and leaves those that were there alone.
#[test]
fn a_new_cell_begins_as_at_the_start() {
    let old = "(let [n (+ (prev n 0) 1)] n)";
    let new = "(let [n (+ (prev n 0) 1) m (+ (prev m 0) 1)] (+ (* 100 n) m))";
    let count = |tick: &Tick| match tick.value {
        Some(Value::Int(n)) => n,
        ref other => panic!("{other:?}"),
    };
    let plain: Vec<i32> = ticks(old).iter().map(count).collect();
    for k in [1, 4, 8] {
        let given = ticks(&format!("{old}\n;; === swap {k}\n{new}"));
        let given: Vec<i32> = given.iter().map(count).collect();
        assert_eq!(given[..k], plain[..k], "{k}");
        for (at, of) in given.iter().enumerate().skip(k) {
            assert_eq!((of / 100, of % 100), (plain[at], plain[at - k]), "{k}");
        }
    }
}

/// The definitions that [`ALIKE`] uses, and those of the patterns below.
const DEFINED: &str = "(defenum Weg (Halt) (Geh Int))\n(defenum Eingang (Stift Float) (Bote Weg))\n\
                       (defop zaehle [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))\n\
                       (defop fuelle [(k Int)] -> Int\n\
                       \x20 (let [ps (append (prev ps (pool Int :capacity k :domain :cpu)) [1])] (count ps)))\n";

/// Forms with state that the spot does not tell apart where two of them stand side by side: a `let`, an
/// `if`, a `match`, an `xfade`, the bit of a branch, a `prev` and an `every-when` without a name, and the
/// call of an operator. `t` counts the ticks, and a swap changes the number at `#`.
const ALIKE: &[&str] = &[
    "(let [n (+ (prev n 0) #)] n)",
    "(let [n (+ (prev n 0) 1) k (* n #)] (+ n k))",
    "(if (< 0 #) (let [n (+ (prev n 0) #)] n) 5)",
    "(if (< 0 #) (if (entered?) (* 100 #) 7) 1)",
    "(match (Geh #) ((Geh k) (let [n (+ (prev n 0) k)] n)) ((Halt) 0))",
    "(int (xfade (Geh #) ((Geh _) (let [n (+ (prev n 0.0) (float #))] n)) ((Halt) 0.0)))",
    "(prev (* t #) 0)",
    "(every-when (= (mod t #) 0) (* t t))",
    "(zaehle #)",
];

fn numbers(text: &str) -> Vec<i32> {
    let number = |tick: &Tick| match tick.value {
        Some(Value::Int(n)) => n,
        ref other => panic!("{text}: {other:?}"),
    };
    ticks(text).iter().map(number).collect()
}

/// A swap at tick 4 between two programs with these expressions as the arguments of one `+`.
fn swapped([old, new]: [&[String]; 2]) -> Vec<i32> {
    let version = |of: &[String]| {
        let sum = of.join(" ");
        format!("{DEFINED}(let [t (+ (prev t 0) 1)] (+ 0 {sum} 0))")
    };
    numbers(&format!(
        "{}\n;; === swap 4\n{}",
        version(old),
        version(new)
    ))
}

/// SWAP-05, SWAP-19, SWAP-20: forms of one kind, and the state in them, go in their order where a swap
/// changes only numbers in them, and one that the swap adds after them begins. So their sum is that of each
/// alone.
#[test]
fn forms_that_look_alike_go_in_their_order() {
    for form in ALIKE {
        let with = |n: i32| form.replace('#', &n.to_string());
        let old = [with(2), with(3)];
        let new = [with(3), with(5), with(4)];
        let alone = [
            swapped([&old[..1], &new[..1]]),
            swapped([&old[1..], &new[1..2]]),
            swapped([&[], &new[2..]]),
        ];
        for count in [2, 3] {
            let given = swapped([&old, &new[..count]]);
            for (at, of) in given.into_iter().enumerate() {
                let sum: i32 = alone[..count].iter().map(|alone| alone[at]).sum();
                assert_eq!(of, sum, "{form}, {count}, tick {at}");
            }
        }
    }
}

/// SWAP-04 to SWAP-06, SWAP-08, SWAP-19, SWAP-20: two forms that change places keep their state, whether their
/// kind tells them apart or only their code does.
#[test]
fn forms_keep_their_state_when_they_change_places() {
    let with = |form: &str| form.replace('#', "3");
    let changed = ALIKE
        .iter()
        .map(|form| with(form).replacen("(+ ", "(+ 1 ", 1));
    let changed: Vec<String> = changed.collect();
    for (k, form) in ALIKE.iter().enumerate() {
        for other in ALIKE
            .iter()
            .map(|form| with(form))
            .chain(changed[k..=k].to_vec())
        {
            let old = [with(form), other];
            let new = [old[1].clone(), old[0].clone()];
            assert_eq!(swapped([&old, &new]), swapped([&old, &old]), "{old:?}");
        }
    }
}

/// Forms with state in which the number at `#` is structure: a capacity, also by a name, by a parameter or
/// by a calculation, a number of steps, a limit, and what decides about keys.
const BY_STRUCTURE: &[&str] = &[
    "(let [ps (append (prev ps (pool Int :capacity # :domain :cpu)) [1])] (count ps))",
    "(let [k # ps (append (prev ps (pool Int :capacity (+ k 0) :domain :cpu)) [1])] (count ps))",
    "(fuelle #)",
    "(fuelle (* 1 #))",
    "(let [n (+ (prev n 0) (count (range #)))] n)",
    "(let [n (+ (prev n 0) (count (range 1 :max #)))] (* n n))",
    "(sum (for-each [x [1 #] :key x] (let [n (+ (prev n 0) x)] n)))",
    "(sum (for-each [x [1 4] :key (* x #)] (let [n (+ (prev n 0) x)] n)))",
];

/// SWAP-05, SWAP-24 to SWAP-27: a number that is structure tells two forms apart that are the same without
/// it, so they keep their state when they change places, also where a number that is a value changes with
/// the swap.
#[test]
fn structure_tells_forms_apart() {
    for form in BY_STRUCTURE {
        let with = |n: i32, factor: i32| {
            let form = form.replace('#', &n.to_string());
            format!("(let [own (+ (prev own 0) {factor})] (+ own {form}))")
        };
        let old = [with(2, 1), with(5, 10)];
        let exchanged = [with(5, 10), with(2, 1)];
        assert_eq!(swapped([&old, &exchanged]), swapped([&old, &old]), "{form}");
        let [first, second] = [(2, 7), (5, 30)].map(|(n, factor)| with(n, factor));
        assert_eq!(
            swapped([&old, &[second.clone(), first.clone()]]),
            swapped([&old, &[first, second]]),
            "{form}"
        );
    }
}

/// SWAP-02, SWAP-09, SWAP-20 to SWAP-23: what a branch is called does not depend on the names in its pattern
/// nor on the branches beside it, and an expression at `_` lies where it would lie without a binding. So a
/// swap between two of these goes on as if there had been none.
#[test]
fn what_does_not_name_a_spot_may_change() {
    let state = "(let [n (+ (prev n 0) 1)] n)";
    let saved = "(let [n (+ (prev n 0) 1)] (Save s n))";
    let same = [
        vec![
            format!("(match (Bote (Geh 2)) ((Bote (Geh k)) {state}) (_ 0))"),
            format!(
                "(match (Bote (Geh 2)) ((Bote (Halt)) 5) ((Bote (Geh wert)) {state}) (rest 0))"
            ),
            format!(
                "(match (Bote (Geh 2)) ((Stift x) 5) ((Bote (Geh _)) {state}) ((Bote (Halt)) 1))"
            ),
        ],
        vec![
            format!("(match (Bote (Halt)) ((Stift x) 0) (rest {state}))"),
            format!("(match (Bote (Halt)) ((Stift _) 0) (_ {state}))"),
            format!("(match (Bote (Halt)) ((Stift _) 0) ((Bote (Geh k)) k) (anderes {state}))"),
        ],
        vec![
            format!("(xfade (Bote (Geh 2)) ((Bote (Geh k)) (float {state})) (_ 0.0))"),
            format!(
                "(xfade (Bote (Geh 2)) ((Bote (Halt)) 5.0) ((Bote (Geh _)) (float {state})) (_ 0.0))"
            ),
        ],
        vec![
            format!("(let [u 1 _ {saved}] (stored s))"),
            format!("(let [u 1] {saved} (stored s))"),
            format!("(let [u 1 _ 7 _ {saved}] (stored s))"),
        ],
    ];
    for programs in same {
        let whole = |of: &String| format!("(Stored s :type Int :else 0)\n{DEFINED}{of}");
        let plain = ticks(&whole(&programs[0]));
        for old in &programs {
            for new in &programs {
                let block = format!("{}\n;; === swap 4\n{}", whole(old), whole(new));
                assert_eq!(ticks(&block), plain, "{block}");
            }
        }
    }
}

/// A pool of this capacity to which each tick adds its number.
fn filled(capacity: usize) -> String {
    format!(
        "(let [t (+ (prev t 0) 1)\n\
         \x20     ps (append (prev ps (pool Int :capacity {capacity} :domain :cpu)) [t])] ps)"
    )
}

fn places(text: &str) -> Vec<Vec<Option<Value>>> {
    let places = |tick: Tick| match tick.value {
        Some(Value::Pool { places, .. }) => places,
        other => panic!("{text}: {other:?}"),
    };
    ticks(text).into_iter().map(places).collect()
}

/// SWAP-28: a pool with more places after a swap keeps what it holds where it is, and the new places are
/// free, so it fills up as before.
#[test]
fn a_pool_that_grows_keeps_its_places() {
    for (old, new) in [(1, 2), (2, 5), (3, 12), (0, 3)] {
        for k in [1, 4, 8] {
            let given = places(&format!(
                "{}\n;; === swap {k}\n{}",
                filled(old),
                filled(new)
            ));
            let mut held: Vec<Option<Value>> = vec![None; old];
            for (at, places) in given.into_iter().enumerate() {
                held.resize(if at < k { old } else { new }, None);
                if let Some(free) = held.iter_mut().find(|place| place.is_none()) {
                    *free = Some(Value::Int(at as i32 + 1));
                }
                assert_eq!(places, held, "{old} to {new}, {k}, tick {at}");
            }
        }
    }
}

/// SWAP-32: in a pool with an `:init` that a swap makes larger the new places hold what they hold in one that
/// had them from the start.
#[test]
fn new_places_begin_as_in_a_new_pool() {
    let version = |capacity: usize| {
        format!(
            "(let [ps (prev ps (pool Int :capacity {capacity} :domain :cpu :init (fn [i] (* i 10))))] ps)"
        )
    };
    for (old, new) in [(1, 2), (2, 5), (3, 12), (0, 3)] {
        let [before, after] = [old, new].map(|capacity| places(&version(capacity)));
        for k in [1, 4, 8] {
            let block = format!("{}\n;; === swap {k}\n{}", version(old), version(new));
            let given = places(&block);
            assert_eq!(given[..k], before[..k], "{block}");
            assert_eq!(given[k..], after[k..], "{block}");
        }
    }
}

/// SWAP-33: an `:overflow` that a swap brings holds from the first tick on, also for a pool that is full.
#[test]
fn a_new_overflow_holds_at_once() {
    let drops = filled(3);
    let replaces = drops.replace(":domain :cpu", ":domain :cpu :overflow :ring");
    let [dropped, replaced] = [&drops, &replaces].map(|text| places(text));
    for k in 1..TICKS {
        // Until the pool is full, neither of the two has done anything.
        if k <= 3 {
            let block = format!("{drops}\n;; === swap {k}\n{replaces}");
            assert_eq!(places(&block), replaced, "{block}");
            let block = format!("{replaces}\n;; === swap {k}\n{drops}");
            assert_eq!(places(&block), dropped, "{block}");
            continue;
        }
        let block = format!("{replaces}\n;; === swap {k}\n{drops}");
        let given = places(&block);
        assert_eq!(given[..k], replaced[..k], "{block}");
        assert!(given[k..].iter().all(|at| *at == given[k - 1]), "{block}");
    }
}

/// SWAP-34: with a form in which no state and no `(entered?)` stands, a swap loses nothing and needs no word;
/// with one in which an `(entered?)` stands, it does.
#[test]
fn a_form_without_state_may_go() {
    const COUNTER: &str = "(+ (prev n 0) 1)";
    const TYPES: &str = "(defenum F (A) (B)) (defop f [(x Int)] -> Int (if (< x 4) x 1))";
    let new = format!("{TYPES}\n(let [n {COUNTER}] n)");
    let plain = ticks(&new);
    for form in [
        "(if (< n 4) ? 2)",
        "(match (if (< n 4) (A) (B)) ((A) ?) ((B) 2))",
        "(sum (for-each [x [1 2]] ?))",
        "(if (< n 4) (f ?) (if (= n 6) ? 3))",
    ] {
        let version = |inside: &str| {
            let form = form.replace('?', inside);
            format!("{TYPES}\n(let [n {COUNTER} a {form}] (+ n (* a 100)))")
        };
        for k in [1, 5, 8] {
            let swapped = |old: &str| ticks(&format!("{old}\n;; === swap {k}\n{new}"));
            assert_eq!(swapped(&version("n"))[k..], plain[k..], "{form} {k}");
            let old = version("(if (entered?) 7 8)");
            assert_eq!(swapped(&old), ticks(&old), "{form} {k}");
        }
    }
}

/// SWAP-14, SWAP-28, SWAP-29, SWAP-31: fewer places need a word that confirms them, whether something would
/// be lost or not; then the first ones stay as they are.
#[test]
fn a_pool_that_shrinks_needs_a_word() {
    for (old, new) in [(2, 1), (5, 2), (12, 3), (3, 0)] {
        let plain = places(&filled(old));
        for k in [1, 4, 8] {
            let swap = |word: &str| {
                let line = format!(";; === swap {k}{word}");
                places(&format!("{}\n{line}\n{}", filled(old), filled(new)))
            };
            assert_eq!(swap(""), plain, "{old} to {new}, {k}");
            let confirmed = swap(" confirm");
            assert_eq!(confirmed[..k], plain[..k], "{old} to {new}, {k}");
            // A place that was free takes the next number, as in the pool that has not shrunk.
            for (at, places) in confirmed.iter().enumerate().skip(k) {
                assert_eq!(
                    places[..],
                    plain[at][..new],
                    "{old} to {new}, {k}, tick {at}"
                );
            }
        }
    }
}

/// SWAP-30: where the state of an island is exact, only what lies beyond the new capacity in the tick of the
/// swap needs the word.
#[test]
fn an_exact_pool_shrinks_where_nothing_is_lost() {
    let version = |capacity: usize, factor: i32| {
        format!(
            "(defisland a :tick 60 :replicate :exact :out [(n Int :init 0)]\n\
             \x20 (let [ps (append (prev ps (pool Int :capacity {capacity} :domain :cpu)) [1])]\n\
             \x20   (send (* {factor} (count ps)) -> n)))\n\
             (port a n)"
        )
    };
    let plain = numbers(&version(6, 1));
    for new in 1..6 {
        // `main` reads a tick later what the island sends.
        for k in 1..TICKS - 1 {
            let swap = |word: &str| {
                let line = format!(";; === swap {k}{word}");
                numbers(&format!("{}\n{line}\n{}", version(6, 1), version(new, 10)))
            };
            let confirmed = swap(" confirm");
            // After k ticks k places are taken.
            let expected = if k <= new { &confirmed } else { &plain };
            assert_eq!(&swap(""), expected, "{new}, {k}");
            assert_ne!(confirmed[k..], plain[k..], "{new}, {k}");
        }
    }
}

/// EVERY-16, SWAP-02: an `every-when` with a body that a swap changes runs once in the tick of the swap, and
/// so holds what the new version would have held; one that has not changed goes on holding.
#[test]
fn a_changed_body_runs_with_the_swap() {
    let version = |n: i32| format!("(let [h (every-when (entered?) (* 3 {n})) k {n}] h)");
    let plain = [numbers(&version(5)), numbers(&version(7))];
    for k in [1, 4, 8] {
        let given = numbers(&format!("{}\n;; === swap {k}\n{}", version(5), version(7)));
        assert_eq!(given[..k], plain[0][..k], "{k}");
        assert_eq!(given[k..], plain[1][k..], "{k}");
        let other = version(5).replace("k 5", "k 7");
        let given = numbers(&format!("{}\n;; === swap {k}\n{other}", version(5)));
        assert_eq!(given, plain[0], "{k}");
    }
}

/// EVERY-20, EVERY-25: a function that the body of an `every-when` hands to what calls it is code of that body like one
/// that it calls itself, whatever way it takes; one that nobody calls is none. The model loses some of the first and counts
/// some of the others (#837): there the engine stops.
#[test]
fn a_function_that_is_handed_on_is_code_of_the_body() {
    let version = |body: &str, sign: &str| {
        format!(
            "(defop own [(a Int) (x Int)] -> Int ({sign} a x))
             (defop on [(f (Fn [Int Int] Int))] -> Int (f 1 2))
             (defop named [:f (f (Fn [Int Int] Int))] -> Int (on f))
             (defop never [(f (Fn [Int Int] Int))] -> Int 7)
             (defop back [(f (Fn [Int Int] Int))] -> (Fn [Int Int] Int) f)
             (defop which [] -> (Fn [Int Int] Int) own)
             (let [t (+ (prev t 0) 1) here (fn [f] (f 1 2)) kept (Some own) twice (back (back own)) again never
                   closed (fn [h] (fn [a x] (h a x)))]
               (every-when (= t 1) {body}))"
        )
    };
    let over = |body: &str, k: usize| {
        let [old, new] = ["+", "-"].map(|sign| version(body, sign));
        format!("{old}\n;; === swap {k}\n{new}")
    };
    let is_open = |text: &str| matches!(answer(text), Outcome::Stop { .. });
    for k in [2, 5] {
        let called = numbers(&over("(own 1 2)", k));
        assert_ne!(called[k], called[k - 1]);
        for body in [
            "(on own)",
            "(named :f own)",
            "(here own)",
            "(fold 1 [2] own)",
            "(let [f own] (f 1 2))",
            "(let [f (which)] (f 1 2))",
            "(on (back own))",
            "(on (fn [a x] (own a x)))",
        ] {
            assert_eq!(numbers(&over(body, k)), called, "{body}");
        }
        for body in [
            "(on twice)",
            "(twice 1 2)",
            "(on (closed own))",
            "(match kept ((Some f) (f 1 2)) ((None) 0))",
            "(match (if (= t 99) (None) kept) ((Some f) (on f)) ((None) 0))",
        ] {
            let text = over(body, k);
            assert!(is_open(&text) || numbers(&text) == called, "{body}");
        }
        let none = numbers(&over("7", k));
        assert_eq!(numbers(&over("(never own)", k)), none);
        for body in [
            "(again own)",
            "(let [some (Some own)] 7)",
            "(let [f (fn [a] (own a 1))] 7)",
        ] {
            let text = over(body, k);
            assert!(is_open(&text) || numbers(&text) == none, "{body}");
        }
    }
}

/// EVERY-25, SWAP-08: a swap that changes nothing that a function comes from does not make the body run again that calls
/// it, also where a pattern takes it out of a value.
#[test]
fn a_function_that_stays_leaves_the_body_as_it_is() {
    for body in [
        "(match kept ((Some f) (f t)) ((None) 0))",
        "(inner kept)",
        "(match (Some own) ((Some f) (f t)) ((None) 0))",
        "(fold t [1 2] (fn [a x] (+ a (own x))))",
    ] {
        let version = |beside: usize| {
            format!(
                "(let [t (+ (prev t 0) 1) own (fn [x] (* 2 x)) kept (Some own)
                       inner (fn [o] (match o ((Some f) (f t)) ((None) 0)))]
                   (+ {beside} (every-when (= t 1) {body})))"
            )
        };
        let [old, new] = [1, 2].map(version);
        let given = numbers(&format!("{old}\n;; === swap 3\n{new}"));
        assert_eq!(given[3], given[2] + 1, "{body}");
    }
}

/// STORE-21, ADR-0076: after a restart the program runs as at its first start, whether its text is
/// written again or not.
#[test]
fn a_restart_begins_anew() {
    // An island whose ticks do not begin with those of `main` stands in none of these.
    for text in WITH_STATE.iter().filter(|text| !text.contains("defisland")) {
        let plain = ticks(text);
        for k in [1, 4, 8] {
            let anew: Vec<Tick> = plain[..k]
                .iter()
                .chain(&plain[..TICKS - k])
                .cloned()
                .collect();
            for below in ["", text] {
                let block = format!("{text}\n;; === restart {k}\n{below}");
                assert_eq!(ticks(&block), anew, "{block}");
            }
        }
    }
}

/// STORE-03, STORE-20, STORE-28: what an island saved in a tick it reads in its next one, over a
/// restart, too, while its other state begins anew.
#[test]
fn what_is_saved_stays_over_a_restart() {
    let text = "(Stored s :type Int :else 0)\n\
                (let [n (+ (prev n 0) 3) k (* n n)] (Save s k) (+ (* 1000 (stored s)) k))";
    for block in [
        text.to_string(),
        format!("{text}\n;; === restart 4\n"),
        format!("{text}\n;; === restart 2\n\n;; === restart 7\n{text}"),
        format!("{text}\n;; === swap 5\n{text}"),
    ] {
        let mut saved = 0;
        for tick in ticks(&block) {
            let Some(Value::Int(of)) = tick.value else {
                panic!("{block}: {tick:?}")
            };
            assert_eq!(of / 1000, saved, "{block}");
            saved = of % 1000;
        }
    }
}

/// STORE-21, SWAP-02: what an island gets from another one is no state of the program: it begins anew
/// with a restart, and a swap to the same text leaves it alone.
#[test]
fn an_input_goes_on_as_the_rest() {
    let text = "(defisland b :tick 60 :out [(m Int :init 1)] (let [k (+ (prev k 0) 1)] (send k -> m)))\n\
                (defisland a :tick 60 :in [(m Int :from b)] :out [(n Int :init 0)]\n\
                \x20 (let [c (+ (prev c 0) m)] (send c -> n)))\n\
                (let [m (port a n)] m)";
    let plain = ticks(text);
    for k in [1, 4, 8] {
        let anew = [&plain[..k], &plain[..TICKS - k]].concat();
        assert_eq!(ticks(&format!("{text}\n;; === restart {k}\n")), anew, "{k}");
        let same = ticks(&format!("{text}\n;; === swap {k}\n{text}"));
        assert_eq!(same, plain, "{k}");
    }
}

/// STORE-03, STORE-20: a record that was saved comes back over a restart and a swap with all its
/// fields.
#[test]
fn a_record_that_is_saved_stays_whole() {
    let text = "(defrecord Stand (x Int) (y Int))\n\
                (Stored s :type Stand :else (Stand :x 0 :y 0))\n\
                (let [n (+ (prev n 0) 3) p (stored s)]\n\
                \x20 (Save s (Stand :x n :y (+ p.y 1)))\n\
                \x20 (+ (* 1000 p.x) (* 10 p.y)))";
    for block in [
        text.to_string(),
        format!("{text}\n;; === restart 4\n"),
        format!("{text}\n;; === restart 2\n\n;; === restart 7\n{text}"),
        format!("{text}\n;; === swap 5\n{text}"),
    ] {
        let given = ticks(&block);
        let mut saved = (0, 0);
        for tick in &given {
            assert_eq!(tick.value, Some(Value::Int(1000 * saved.0 + 10 * saved.1)));
            let [effect] = &tick.effects[..] else {
                panic!("{block}: {tick:?}")
            };
            let Value::Record { fields, .. } = &effect.value else {
                panic!("{block}: {effect:?}")
            };
            let [(_, Value::Int(x)), (_, Value::Int(y))] = &fields[..] else {
                panic!("{block}: {fields:?}")
            };
            saved = (*x, *y);
        }
    }
}

/// STORE-14: what was saved under another definition of its type is no value of the new one, and no rule
/// says what it is then.
#[test]
fn a_changed_record_does_not_come_back() {
    let version = |fields: &str, value: &str| {
        format!(
            "(defrecord Stand {fields})\n\
             (Stored s :type Stand :else (Stand {value}))\n\
             (let [p (stored s)] (Save s p) p.x)"
        )
    };
    let old = version("(x Int)", ":x 1");
    let wide = version("(x Int) (y Int)", ":x 1 :y 2");
    ticks(&format!("{old}\n;; === restart 3\n{old}"));
    ticks(&wide);
    for text in [
        format!("{old}\n;; === restart 3\n{wide}"),
        format!("{wide}\n;; === restart 3\n{old}"),
    ] {
        let given = answer(&text);
        assert!(matches!(given, Outcome::Stop { .. }), "{text}: {given:?}");
    }
}

/// STORE-05: of several `Save` in one tick the last one counts.
#[test]
fn the_last_of_several_saves_counts() {
    let with = |saves: &str| {
        let given = ticks(&format!(
            "(Stored s :type Int :else 5)\n\
             (let [n (+ (prev n 0) 1)] {saves} (stored s))"
        ));
        given.into_iter().map(|tick| tick.value).collect::<Vec<_>>()
    };
    assert_eq!(with("(Save s 9) (Save s 1) (Save s n)"), with("(Save s n)"));
    assert_ne!(with("(Save s n) (Save s 9)"), with("(Save s n)"));
}

/// ADR-0076: each version is checked for itself, and a block with an error in one has the findings
/// of all and no values.
#[test]
fn every_version_is_checked() {
    let parts = [
        "(let [n (+ (prev n 0) 1)] n)",
        "(+ 1 true)",
        "(let [a 1] (if a 1 2))",
        "(prev 1 2)",
        "(",
    ];
    let found = |text: &str, before: u32| {
        let (Outcome::Error { findings } | Outcome::Values { findings, .. }) = answer(text) else {
            panic!("{text}")
        };
        let found = findings.into_iter().map(|f| (f.line + before, f.code));
        found.collect::<Vec<_>>()
    };
    for a in parts {
        for b in parts.iter().filter(|b| **b != a) {
            for line in [";; === swap 2 confirm", ";; === restart 3"] {
                let block = format!("{a}\n{line}\n{b}");
                let mut each = found(a, 0);
                each.extend(found(b, 2));
                assert_eq!(found(&block, 0), each, "{block}");
                let is_wrong = |text| matches!(answer(text), Outcome::Error { .. });
                assert_eq!(is_wrong(&block), is_wrong(a) || is_wrong(b), "{block}");
            }
        }
    }
}

/// SWAP-11: a cell whose type is deeper than what the engine compares stops the swap for that, and one that is not
/// goes on.
#[test]
fn a_type_that_is_too_deep_stops_the_swap() {
    for deep in [1, 4, 16, 17, 40] {
        let list = format!("{}1{}", "[".repeat(deep), "]".repeat(deep));
        let version = |more: &str| format!("(let [a (prev a {list})] (+ {more} (count a)))");
        let (old, new) = (version("0"), version("1"));
        match answer(&format!("{old}\n;; === swap 2\n{new}")) {
            Outcome::Values { .. } => assert!(deep <= 16, "{deep}"),
            Outcome::Stop { reason, .. } => {
                assert!(deep > 16 && reason == "larger types than the engine counts");
            }
            other => panic!("{deep}: {other:?}"),
        }
    }
}

/// ADR-0076 sentence 2: at a line that divides no versions in the way it says the engine stops and
/// finds nothing.
#[test]
fn a_line_between_versions_is_written_as_it_should_be() {
    for line in [
        ";; ===",
        ";; === swap",
        ";; === swap x",
        ";; === swap 0",
        ";; === swap -1",
        ";; === swap 2 confirm now",
        ";; === tausch 2",
        ";; === restart 3\n1\n;; === swap 3",
        ";; === restart 3\n1\n;; === swap 2",
    ] {
        match answer(&format!("1\n{line}\n2")) {
            Outcome::Stop { findings, .. } => assert!(findings.is_empty(), "{line}"),
            other => panic!("{line}: {other:?}"),
        }
    }
}

/// SWAP-13, ZS-25: an island goes on when a swap gives it another rate, with the cells that it has, and what it has read
/// last stays the last (ISLAND-03, PORT-04): of an output that always sends the same it reads the same at any rate.
#[test]
fn an_island_goes_on_at_another_rate() {
    let version = |rate: u32, reads: &str| {
        format!(
            "(defisland b :tick 60 :out [(n Int :init 0)] (send 1 -> n))\n\
             (defisland a :tick {rate} :out [(n Int :init 0)]\n\
             \x20 (let [c (prev c 5)] (send (+ c {reads}) -> n)))\n(port a n)"
        )
    };
    let swapped = |then: u32, reads: &str| {
        let versions = [version(60, reads), version(then, reads)];
        ticks(&versions.join("\n;; === swap 4\n"))
    };
    for reads in ["0", "(port b n)"] {
        let same = swapped(60, reads);
        for rate in [30, 90, 120] {
            assert_eq!(swapped(rate, reads), same, "{rate} {reads}");
        }
    }
}

/// After how many ticks the swap of [`read_over_a_swap`] comes.
const SWAP: usize = 4;

/// What a reading island says of each tick where `main` sends it this value, and from a swap on what stands beside it.
fn read_over_a_swap(declared: &str, [value, then]: [&str; 2]) -> Vec<Option<Value>> {
    let version = |sent: &str| {
        format!(
            "{declared}(defisland a :tick 60 :out [(n Int :init 0)]\n\
             \x20 (let [c (+ (prev c 0) (count (port main p :read :all)))] (send c -> n)))\n\
             (send {sent} -> p)\n(port a n)"
        )
    };
    let versions = [value, then].map(version);
    let ticks = ticks(&versions.join(&format!("\n;; === swap {SWAP}\n")));
    ticks.into_iter().map(|tick| tick.value).collect()
}

/// SWAP-11, HOLE-01: what `main` has sent before a hole takes the place of its value still arrives, a value of any type as a
/// number does.
#[test]
fn what_is_on_its_way_to_a_hole_arrives() {
    let number = read_over_a_swap("", ["1.0", "_"]);
    // Some of it comes only after the swap.
    assert_ne!(Some(&number[SWAP - 1]), number.last());
    let sound = "(Sound s :file \"a.wav\")\n";
    let record = "(defrecord Titel (text Layout) (zeile Int))\n";
    for (declared, value) in [
        (sound, "(audio s)"),
        (sound, "[(audio s)]"),
        ("", "(layout \"a\" :size 0.1)"),
        ("", "{1 (Some (layout \"a\" :size 0.1))}"),
        ("", "(fill (pixels 2 2) (rgb 1.0 0.0 0.0))"),
        ("", "(osc \"/a\" 1)"),
        ("", "(WriteText \"a.txt\" \"b\")"),
        (
            "",
            "(WriteImage \"a.png\" (fill (pixels 2 2) (rgb 1.0 0.0 0.0)))",
        ),
        (record, "(Titel :text (layout \"a\" :size 0.1) :zeile 1)"),
    ] {
        assert_eq!(read_over_a_swap(declared, [value, "_"]), number, "{value}");
    }
}

/// SWAP-11, HOLE-01: the same where the hole stands beside the value, and the output keeps its type: also with a type of
/// which the model says at a port of no value that it has it.
#[test]
fn what_is_on_its_way_passes_a_hole_beside_it() {
    let number = read_over_a_swap("", ["1.0", "(if _ 1.0 1.0)"]);
    let key = "(defrecord Weg (t Duration) (x Float))\n";
    for (declared, value) in [
        ("", "(fill (pixels 2 2) 0.5)"),
        ("", "[(fill (pixels 2 2) (vec2 0.5 1.0))]"),
        ("", "(curve [(vec2 0.0 0.0) (vec2 1.0 0.0)])"),
        ("", "(mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 1.0)])"),
        (
            key,
            "(anim [(Weg :t (seconds 0) :x 0.0) (Weg :t (seconds 1) :x 1.0)])",
        ),
        ("", "(id-of 1)"),
    ] {
        let beside = format!("(if _ {value} {value})");
        assert_eq!(
            read_over_a_swap(declared, [value, &beside]),
            number,
            "{value}"
        );
    }
}

/// SWAP-11: the same where the text stays as it is, so that the output has the type that it had: also with a type that no
/// output of an island has.
#[test]
fn what_is_on_its_way_arrives_at_an_output_that_stays() {
    let number = read_over_a_swap("", ["1.0", "1.0"]);
    let island = "(defisland b :tick 60 :out [(e (Events Int))] (send 1 -> e))\n";
    let camera = "(camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)";
    let record = "(defrecord Blick (auf Camera) (nr Int))\n";
    let held = format!("(Blick :auf {camera} :nr 1)");
    let in_a_list = format!("[{camera}]");
    for (declared, value) in [
        (island, "(port b e)"),
        (island, "(Some (port b e))"),
        ("", camera),
        ("", &in_a_list),
        (record, &held),
        ("", "(pixels 2 2)"),
        ("", "(pair (vox 2 2 2) 1)"),
    ] {
        assert_eq!(
            read_over_a_swap(declared, [value, value]),
            number,
            "{value}"
        );
    }
}

/// SWAP-02, SWAP-11: a size in a cell stays there over a swap, and one of three directions is another type than one of two.
#[test]
fn a_size_stays_in_its_cell() {
    let started = |size: &str| format!("(let [s (prev s {size})] s)");
    let versions = |then: &str| {
        let versions = [started("(pixels 2 2)"), started(then)];
        versions.join(&format!("\n;; === swap {SWAP}\n"))
    };
    let alone = ticks(&started("(pixels 2 2)"));
    assert_eq!(ticks(&versions("(pixels 3 3)")), alone);
    let given = answer(&versions("(vox 2 2 2)"));
    assert!(matches!(given, Outcome::Stop { .. }), "{given:?}");
}
