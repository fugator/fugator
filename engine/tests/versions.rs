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

/// SWAP-01, SWAP-12, SWAP-14: a swap that loses a cell and is not confirmed changes nothing; one
/// that is confirmed goes on with the new version, here one without state.
#[test]
fn a_loss_needs_a_word_that_confirms_it() {
    let text = "(let [n (+ (prev n 0) 1)] n)";
    let other = "(let [m 7] (* m 6))";
    let (plain, after) = (ticks(text), ticks(other));
    for k in [1, 4, 8] {
        let refused = ticks(&format!("{text}\n;; === swap {k}\n{other}"));
        assert_eq!(refused, plain, "{k}");
        let confirmed = ticks(&format!("{text}\n;; === swap {k} confirm\n{other}"));
        assert_eq!(confirmed[..k], plain[..k], "{k}");
        assert_eq!(confirmed[k..], after[k..], "{k}");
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
                       (defop zaehle [(s Int)] -> Int (let [n (+ (prev n 0) s)] n))\n";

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
/// with a restart, and a swap to the same text leaves it alone. Where the model takes the input for a
/// cell, the engine stops.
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
        match answer(&format!("{text}\n;; === swap {k}\n{text}")) {
            Outcome::Values { ticks, .. } => assert_eq!(ticks, plain, "{k}"),
            Outcome::Stop { findings, .. } => assert!(findings.is_empty(), "{k}"),
            other => panic!("{k}: {other:?}"),
        }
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
    // What a swap does with a cell without a name, no rule says (NR-60), so some of these stop, with
    // the findings beside.
    let found = |text: &str, before: u32| {
        let (Outcome::Error { findings }
        | Outcome::Values { findings, .. }
        | Outcome::Stop { findings, .. }) = answer(text);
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
