//! Relations between programs with transitions: `lerp`, `xfade` and `retain` (AGENTS.md rule 30).
//! What they give is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

const TICKS: usize = 12;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

/// An expression in a program that counts its ticks in `t` and goes through the cases of an enum
/// in `f`, one of them with a payload.
fn ticking(body: &str) -> String {
    format!(
        "(defenum Form (Kreis (r Float)) (Punkt) (Linie))\n\
         (let [t (+ (prev t 0) 1)\n\
         \x20     k (mod (floor-int (/ (float t) 3.0)) 3)\n\
         \x20     f (if (= k 0) (Kreis (* 0.5 (float t))) (if (= k 1) (Punkt) (Linie)))]\n  {body})"
    )
}

/// Branches over the three cases, with state of their own and without.
const BRANCHES: &[&str] = &[
    "((Kreis r) r) ((Punkt) 2.0) ((Linie) -3.5)",
    "((Kreis r) (* r r)) (_ 1.25)",
    "((Punkt) (let [n (+ (prev n 0.0) 1.0)] n)) ((Kreis r) (let [m (+ (prev m 10.0) r)] m)) (_ 0.0)",
    "((Linie) (if (entered?) 7.0 1.0)) ((Kreis r) r) ((Punkt) (/ 1.0 3.0))",
];

/// FADE-18, LIB-29: `lerp` is what the two products and their sum give, step by step, and `mix` is
/// `lerp`.
#[test]
fn lerp_is_written_out() {
    for a in ["0.1", "(/ (float t) 7.0)", "-30000000.0"] {
        for b in ["0.7", "(* 0.001 (float t))"] {
            for w in ["0.0", "1.0", "0.3", "(/ 1.0 (float t))", "1.5"] {
                let written = format!("(+ (* (- 1.0 {w}) {a}) (* {w} {b}))");
                let written = ticks(&ticking(&written));
                for head in ["lerp", "mix"] {
                    assert_eq!(ticks(&ticking(&format!("({head} {a} {b} {w})"))), written);
                }
            }
        }
    }
}

/// FADE-06, FADE-10, FADE-13, FADE-14, FADE-26: over a plain value of the enum one branch runs
/// alone, with the weight 1, and the others keep their state: that is a `match`. The bit of a
/// branch (FADE-27) a `match` does not give yet.
#[test]
fn a_value_without_a_transition_is_matched() {
    for branches in BRANCHES.iter().filter(|text| !text.contains("entered?")) {
        assert_eq!(
            ticks(&ticking(&format!("(xfade f {branches})"))),
            ticks(&ticking(&format!("(match f {branches})"))),
            "{branches}"
        );
    }
}

/// FADE-34: a transition of no time is none.
#[test]
fn a_transition_without_time_jumps() {
    for branches in BRANCHES {
        let plain = ticks(&ticking(&format!("(xfade f {branches})")));
        for time in ["0.0", "-1.0", "(- 0.0 (float t))"] {
            let text = ticking(&format!("(xfade f :time {time} {branches})"));
            assert_eq!(ticks(&text), plain, "{text}");
        }
    }
}

/// FADE-23, FADE-25: `:inactive :freeze` is what holds without it, and `:inactive :reset` puts a
/// `reset-when` around each branch.
#[test]
fn what_a_branch_does_when_it_comes_back_is_written_out() {
    let branch = |reset: bool| {
        let state = "(let [n (+ (prev n 0.0) 1.0)] n)";
        let branch = match reset {
            true => format!("(reset-when (entered?) {state})"),
            false => state.to_string(),
        };
        format!("((Kreis r) {branch}) ((Punkt) 2.0) ((Linie) (* 2.0 {branch}))")
    };
    for time in ["", " :time 0.05", " :time 0.2"] {
        let with = |words: &str, branches: &str| {
            ticks(&ticking(&format!("(xfade f{time}{words} {branches})")))
        };
        let plain = with("", &branch(false));
        assert_eq!(with(" :inactive :freeze", &branch(false)), plain, "{time}");
        let reset = with(" :inactive :reset", &branch(false));
        assert_eq!(reset, with("", &branch(true)), "{time}");
        if time.is_empty() {
            assert_ne!(reset, plain);
        }
    }
}

/// FADE-42 to FADE-45: a list of which nothing goes missing is what `retain` gives, each element
/// alive and with the weight 1.
#[test]
fn a_list_that_keeps_its_elements_is_retained_as_it_is() {
    for list in ["[1 2 3]", "[t]", "(range (mod t 4))", "(list Int)"] {
        let retained = format!("(retain {list} :key (fn [x] (mod x 1)) :for 0.06666667)");
        let alive = format!("(filter {retained} (fn [r] r.alive))");
        for (field, plain) in [("value", "x"), ("weight", "1.0")] {
            assert_eq!(
                ticks(&ticking(&format!("(for-each [r {alive}] r.{field})"))),
                ticks(&ticking(&format!("(for-each [x {list}] {plain})"))),
                "{list} {field}"
            );
        }
    }
}

/// FADE-43, FADE-45: what is missing stands behind what is there, for a time that `:for` sets; a
/// longer one never leaves fewer.
#[test]
fn what_is_missing_stays_behind_what_is_there() {
    let list = "(if (= (mod t 5) 0) [4 9] (if (= (mod t 3) 0) [9 1 4] [1]))";
    let flags = |time: &str| {
        // One number: the elements that are there as ones, those that are missing as twos.
        let digits = "(fold 0 rs (fn [n r] (+ (* n 10) (if r.alive 1 2))))";
        let there = "(= (count (filter rs (fn [r] r.alive))) (count xs))";
        let text = format!(
            "(let [xs {list} rs (retain xs :key (fn [x] x) :for {time})] (if {there} {digits} -1))"
        );
        let given = ticks(&ticking(&text));
        given.into_iter().map(move |tick| match tick.value {
            Some(Value::Int(n)) => n.to_string(),
            other => panic!("{text}: {other:?}"),
        })
    };
    let mut before: Vec<usize> = vec![0; TICKS];
    for time in ["0.01", "0.04", "0.06", "0.5"] {
        for (length, shown) in before.iter_mut().zip(flags(time)) {
            let twos = shown.trim_start_matches('1');
            assert!(twos.chars().all(|c| c == '2'), "{time}: {shown}");
            assert!(shown.len() >= *length, "{time}: {shown}");
            *length = shown.len();
        }
    }
}

/// The weight that the element 2 has in each tick while it is missing, from the third one on; none where it
/// is gone.
fn weights(time: &str) -> Vec<Option<f32>> {
    let text = format!(
        "(let [t (+ (prev t 0) 1) xs (if (< t 3) [1 2] [1])
               rs (retain xs :key (fn [x] x) :for {time})]
           (for-each [r (filter rs (fn [r] (= r.value 2)))] r.weight))"
    );
    let weight = |tick: Tick| match tick.value {
        Some(Value::List(of)) => match &of[..] {
            [] => None,
            [Value::Float(weight)] => Some(*weight),
            _ => panic!("{text}: {of:?}"),
        },
        other => panic!("{text}: {other:?}"),
    };
    ticks(&text).into_iter().skip(2).map(weight).collect()
}

/// FADE-43, FADE-50: only the time says how long an element that is missing stays, and only that of the
/// tick itself: until its last tick a time that changes leaves what the one of now would leave alone.
#[test]
fn the_time_alone_says_when_an_element_goes() {
    const TIMES: [&str; 6] = ["-1.0", "0.0", "0.02", "0.05", "0.06666667", "0.1"];
    let is_there = |time: &str| {
        let weights = weights(time).into_iter();
        weights.map(|weight| weight.is_some()).collect::<Vec<_>>()
    };
    for first in TIMES {
        for then in TIMES {
            for at in 3..=8 {
                let given = is_there(&format!("(if (< t {at}) {first} {then})"));
                let (before, after) = (is_there(first), is_there(then));
                let mut stays = true;
                for (k, there) in given.into_iter().enumerate() {
                    stays &= if k + 3 < at { before[k] } else { after[k] };
                    assert_eq!(there, stays, "{first} to {then} in tick {at}, {k}");
                }
            }
        }
    }
}

/// FADE-44, FADE-51: the weight of an element that is missing falls from tick to tick, and never below 0.
#[test]
fn the_weight_of_what_is_missing_falls_to_nothing() {
    for time in ["0.02", "0.05", "0.06666667", "0.1", "(/ 0.4 (float t))"] {
        let mut last = 1.0;
        for weight in weights(time).into_iter().flatten() {
            assert!((0.0..=last).contains(&weight), "{time}: {weight} {last}");
            assert!(weight < last || weight == 0.0, "{time}: {weight}");
            last = weight;
        }
    }
}
