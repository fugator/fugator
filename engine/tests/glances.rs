//! Relations between what a host sees of the expressions of a program while it runs and what the program itself gives.
//! What a program gives is not stated here (AGENTS.md rule 30).

#[path = "shared/device.rs"]
mod device;
#[path = "shared/trusts.rs"]
mod trusts;

use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::Duration;

use fugator::glance::{Glance, Looked, Many};
use fugator::graph::drawing::Mark;
use fugator::graph::{self, Layout};
use fugator::kernel::Device;
use fugator::mode::Mode;
use fugator::play::{Host, Incoming, Seen, play};
use fugator::{Finding, Outcome, Program, Tick, Value};

const TICKS: usize = 60;

/// Who looks in this mode, and what it has seen before each tick.
#[derive(Default)]
struct Looks {
    /// None where nobody looks.
    mode: Option<Mode>,
    /// From which tick on someone does.
    from: usize,
    seen: Vec<Arc<[Looked]>>,
    ticks: Vec<Tick>,
}

impl Host for Looks {
    fn begins(&mut self, _: &[Finding]) {}

    fn comes_in(&mut self, k: u64) -> Option<Vec<Incoming>> {
        (k < 2 * TICKS as u64).then(Vec::new)
    }

    fn judged(&mut self, _: u64, _: &Incoming, _: &str, _: Result<(), &'static str>) {}

    fn mode(&self) -> Mode {
        self.mode.unwrap_or_default()
    }

    fn looks(&self) -> bool {
        true
    }

    fn watches(&self) -> bool {
        self.mode.is_some() && self.ticks.len() >= self.from
    }

    fn sees(&mut self, seen: Seen) {
        self.seen.push(seen.values);
    }

    fn gives(&mut self, tick: Tick) -> ControlFlow<()> {
        self.ticks.push(tick);
        ControlFlow::Continue(())
    }
}

impl Looks {
    /// Each time that something new is seen, with the number of the tick behind which it is.
    fn anew(&self) -> impl Iterator<Item = (usize, &[Looked])> {
        let is_new = |&k: &usize| {
            !self.seen[k].is_empty() && (k == 0 || !Arc::ptr_eq(&self.seen[k - 1], &self.seen[k]))
        };
        let ticks = (0..self.seen.len()).filter(is_new);
        ticks.map(|k| (k, &self.seen[k][..]))
    }
}

fn plays_from(text: &str, mode: Option<Mode>, from: usize) -> Looks {
    plays_on(text, mode, from, None)
}

fn plays_on(
    text: &str,
    mode: Option<Mode>,
    from: usize,
    device: Option<&mut (dyn Device + 'static)>,
) -> Looks {
    let mut host = Looks {
        mode,
        from,
        ..Looks::default()
    };
    let outcome = play(&Program::new(text), device, &mut host);
    assert!(
        matches!(outcome, Outcome::Values { .. }),
        "{text}: {outcome:?}"
    );
    assert_eq!(host.ticks.len(), TICKS, "{text}");
    host
}

fn plays(text: &str, mode: Option<Mode>) -> Looks {
    plays_from(text, mode, 0)
}

/// A program in which `n` counts the ticks from 1, `late` changes in the 30th and `same` never does, although it is
/// computed in each.
fn counting(body: &str) -> String {
    format!(
        "(defop twice [(x Int)] -> Int (* x 2))
         (defop sum-to [(k Int)] -> Int (fold 0 (range k) (fn [a i] (+ a i))))
         (defop deep [(k Int)] -> Int (if (< k 1) 0 (+ (count (range k)) (deep (- k 1)))))
         (defop over [(k Int)] -> Int (let [f (fn [m] (+ 1 (over m)))] (if (< k 1) 0 (f (- k 1)))))
         (defop counted [(k Int)] -> Int (let [z (+ (prev z 0) k)] z))
         (let [n (+ (prev n 0) 1) late (if (< n 30) 2 4) same (min n 0)] {body})"
    )
}

/// What stands at `E` in the first one is seen there, beside what the second one says that it is.
const PARTS: [(&str, &str); 24] = [
    ("(+ (over 3) E)", "(over late)"),
    ("(sum (for-each [x (range 3)] (+ (over x) E)))", "(over 4)"),
    ("(+ E 1)", "(* n 2)"),
    ("(+ (+ (* n 3) E) 1)", "(- n 2)"),
    ("(sin (+ 1.0 E))", "(* 0.5 (seconds now))"),
    ("(if (< n 55) (+ 1 E) 7)", "(* n 2)"),
    ("(sum E)", "(range late)"),
    ("(sum (for-each [x (range 3)] (+ x E)))", "(* late 5)"),
    ("(sum (append [1 2] E))", "(range (+ late 1))"),
    ("(+ n (sum (range (+ E 1))))", "(* late 2)"),
    ("(+ n (sum (range (count (range E)))))", "(+ late 1)"),
    (
        "(let [xs (range E)] (if (< n 20) 0 (+ n (sum xs))))",
        "(+ late 1)",
    ),
    ("(+ 1 E)", "(twice n)"),
    ("(+ 1 E)", "(counted late)"),
    ("(+ (sum-to late) E)", "(sum-to 5)"),
    ("(+ (deep 3) E)", "(deep late)"),
    ("(+ 1 E)", "(every-when (= (mod n 4) 1) (* n 3))"),
    ("(every-when (< (mod n 7) 6) (+ 1 E))", "(* 2 n)"),
    ("(reset-when (= (mod n 9) 0) (counted E))", "(+ late 3)"),
    ("(count (filter E (fn [x] (< x 3))))", "[late 1 n]"),
    ("(let [v E] (+ v.x v.y))", "(vec2 (seconds now) 2.0)"),
    (
        "(let [k (min n 3)] (sum (for-each [x E] (* x k))))",
        "(range late)",
    ),
    ("(if E 1 2)", "(< (mod n 40) 20)"),
    ("(+ (count E) n)", "(for-each [x (range late)] (* x 2))"),
];

/// Whether what is seen at a glance is this value.
fn is(glance: &Glance, value: &Value) -> bool {
    match (glance, value) {
        (Glance::Many(Many::List, length, first), Value::List(items)) => {
            *length == items.len()
                && first.len() == items.len().min(8)
                && first
                    .iter()
                    .zip(items)
                    .all(|(glance, value)| is(glance, value))
        }
        (Glance::Numbers(parts), Value::Vector(of)) => parts == of,
        (Glance::Value(of), value) => of == value,
        other => panic!("{other:?}"),
    }
}

fn at<'l>(text: &str, expression: &str, seen: &'l [Looked]) -> Option<&'l Looked> {
    seen.iter().find(|of| &text[of.at.clone()] == expression)
}

/// Who looks changes nothing of what a program gives, also where someone begins to look later, and to nobody who does not
/// look anything is told.
#[test]
fn looking_changes_nothing() {
    for (around, part) in PARTS {
        let text = counting(&around.replace('E', part));
        let unseen = plays(&text, None);
        assert_eq!(unseen.anew().count(), 0, "{text}");
        for (mode, from) in [
            (Mode::Develop, 0),
            (Mode::Rehearsal, 17),
            (Mode::Show, 0),
            (Mode::Installation, 33),
        ] {
            let seen = plays_from(&text, Some(mode), from);
            assert_eq!(seen.ticks, unseen.ticks, "{mode:?} {text}");
            assert!(seen.anew().count() > 3, "{mode:?} {text}");
        }
    }
}

/// What is seen of an expression is what a program gives that has only this one, also where the expression around it stands
/// (INCR-06) and it was computed many ticks ago, and whenever someone began to look.
#[test]
fn what_is_seen_of_a_part_is_what_it_gives_alone() {
    for (around, part) in PARTS {
        let text = counting(&around.replace('E', part));
        let alone = plays(&counting(part), None);
        for from in [0, 11, 35] {
            let mut compared = 0;
            for (tick, seen) in plays_from(&text, Some(Mode::Develop), from).anew() {
                let looked = at(&text, part, seen);
                let Some(looked) = looked.filter(|of| of.rests.is_none()) else {
                    // It has not been computed yet, or not now.
                    continue;
                };
                assert!(looked.places >= 1, "{looked:?} in {text}");
                let value = alone.ticks[tick].value.as_ref().expect("a value");
                // A `Bool` that was true in a tick since the last look says so.
                let is_true = matches!(looked.gives, Some(Glance::Value(Value::Bool(true))));
                let is_it = is_true || is(looked.gives.as_ref().expect("a glance"), value);
                assert!(is_it, "tick {tick}: {looked:?} and not {value:?} in {text}");
                compared += 1;
            }
            assert!(compared > 1, "{part} in {text} from {from}");
        }
    }
}

/// In a show nothing is computed for a look: what is seen there is seen in the same way by whoever works on the program,
/// who sees more.
#[test]
fn a_show_is_only_read() {
    let mut less = 0;
    for (around, part) in PARTS {
        let text = counting(&around.replace('E', part));
        let [all, show] = [Mode::Develop, Mode::Show].map(|mode| plays(&text, Some(mode)));
        for ((tick, all), (there, show)) in all.anew().zip(show.anew()) {
            assert_eq!(tick, there);
            for of in show {
                let same = all.iter().find(|all| all.at == of.at);
                let same = same.unwrap_or_else(|| panic!("{of:?} in {text}"));
                if of.more {
                    assert!(same.places >= of.places, "{same:?} {of:?} in {text}");
                    continue;
                }
                assert_eq!(same.places, of.places, "{same:?} {of:?} in {text}");
                let is_a_pulse = matches!(same.gives, Some(Glance::Value(Value::Bool(_))));
                assert!(
                    is_a_pulse || same.gives == of.gives,
                    "{same:?} {of:?} in {text}"
                );
            }
            less += usize::from(show.len() < all.len());
        }
    }
    assert!(less > 0);
}

/// A branch that does not run says for how long it has not, and what it gave last.
#[test]
fn a_branch_that_does_not_run_rests() {
    for branch in ["(* n 2)", "(sum (range late))", "(sum (range (* same 2)))"] {
        let text = counting(&format!("(if (< n 20) {branch} 0)"));
        let looks = plays(&text, Some(Mode::Develop));
        let mut rested = None;
        for (tick, seen) in looks.anew() {
            let looked = at(&text, branch, seen).unwrap_or_else(|| panic!("tick {tick} in {text}"));
            // `n` is one more than the number of the tick.
            assert_eq!(looked.rests.is_some(), tick >= 19, "{looked:?} in {text}");
            assert_eq!(
                looked.places,
                usize::from(tick < 19),
                "{looked:?} in {text}"
            );
            assert!(looked.gives.is_some());
            if let Some(rests) = looked.rests {
                let ticks = (rests.as_secs_f64() * 60.0).round() as usize;
                // It is known of the ticks that were looked at, ten in a second.
                assert!(
                    (tick - 18..tick - 12).contains(&ticks),
                    "{looked:?} in {text}"
                );
                assert!(rested.is_none_or(|before| before < rests));
                rested = Some(rests);
            }
        }
        assert!(rested.is_some());
    }
}

/// LINE-41: the `fn` of a clip computes wherever something reads its track, and stands once in the text: one sees it there
/// with what it gives in all these places.
#[test]
fn a_clip_is_seen_with_all_that_reads_it() {
    let clip = "(* 2.0 (seconds x))";
    let of = |forms: &str| {
        let text = format!(
            "(Timeline t (Track v (Clip (fn [x] {clip}) 0 :until 1000)))
             (defisland other :tick 60 :out [(o Float :init 0.0)] (send (track t.v (seconds 7.0) :else 0.0) -> o))
             (defop read [(k Duration)] -> Float (track t.v k :else 0.0))
             {forms}"
        );
        let seen = plays(&text, Some(Mode::Develop));
        let last = looks_at(&seen, &text, clip).last().expect("a look").1;
        (last.places, last.range)
    };
    let alone = of("(track t.v (seconds 1.0) :else 0.0)").0;
    for (forms, places) in [
        (
            "(+ (track t.v (seconds 1.0) :else 0.0) (track t.v (seconds 2.0) :else 0.0))",
            1,
        ),
        (
            "(+ (read (seconds 1.0)) (* (read (seconds 5.0)) (track t.v (seconds 2.0) :else 0.0)))",
            2,
        ),
        (
            "(sum (for-each [x (range 4)] (track t.v (seconds (float x)) :else 0.0)))",
            3,
        ),
    ] {
        assert_eq!(of(forms).0, alone + places, "{forms}");
    }
    let (_, range) =
        of("(+ (track t.v (seconds 1.0) :else 0.0) (track t.v (seconds 9.0) :else 0.0))");
    let [least, most] = range.expect("numbers");
    assert!(least < most);
}

/// What a definition computes is seen once for all its calls, with how many there are and the numbers between which all of
/// them lie; so are the elements of a `for-each`.
#[test]
fn what_runs_in_several_places_says_how_many() {
    let text =
        counting("(+ (twice 3) (twice n) (twice 70) (sum (for-each [x (range 5)] (counted x))))");
    let looks = plays(&text, Some(Mode::Develop));
    for (_, seen) in looks.anew() {
        let looked = at(&text, "(* x 2)", seen).expect("it runs");
        assert_eq!(looked.places, 3, "{looked:?}");
        let calls: Vec<f64> = ["(twice 3)", "(twice n)", "(twice 70)"]
            .iter()
            .map(|call| at(&text, call, seen).and_then(|of| of.gives.as_ref()?.number()))
            .map(|of| of.expect("a number"))
            .collect();
        let least = calls.iter().copied().fold(f64::INFINITY, f64::min);
        let most = calls.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert_eq!(looked.range, Some([least, most]), "{looked:?}");
        let each = at(&text, "(+ (prev z 0) k)", seen).expect("it runs");
        assert_eq!(each.places, 5, "{each:?}");
    }
}

/// COLL-28: a step of a `fold` is given what the ones before it have put together, and the first what the `fold` begins with:
/// so it is seen, whether the engine makes the steps one after the other or all at once.
#[test]
fn the_first_step_of_a_fold_sees_what_it_begins_with() {
    let folds = [
        (
            "(fold E (range 5) (fn [so-far x] (append so-far [x])))",
            "[n 7]",
        ),
        (
            "(fold E [1 2] (fn [so-far x] (str so-far x)))",
            "(str n \"<\")",
        ),
        (
            "(fold E (range 5) (fn [so-far x] (if (> (count so-far) 9) so-far (append so-far [x]))))",
            "[n 7]",
        ),
        (
            "(for-each [k (range 3)] (fold E (range (+ k 2)) (fn [so-far x] (append so-far [x k]))))",
            "[n k]",
        ),
    ];
    for (around, part) in folds {
        let text = counting(&around.replace('E', part));
        let looks = plays(&text, Some(Mode::Develop));
        assert!(looks.anew().count() > 3, "{text}");
        for (tick, seen) in looks.anew() {
            let [given, first] = ["so-far", part].map(|of| at(&text, of, seen).expect("it runs"));
            assert_eq!(given.gives, first.gives, "tick {tick} of {text}");
        }
    }
}

/// An expression stands before those that lie in it, and none is there twice.
#[test]
fn they_stand_in_the_order_of_the_text() {
    for (around, part) in PARTS {
        let text = counting(&around.replace('E', part));
        for (_, seen) in plays(&text, Some(Mode::Develop)).anew() {
            for two in seen.windows(2) {
                let [a, b] = [&two[0].at, &two[1].at];
                assert!(
                    a.start < b.start || a.start == b.start && a.end > b.end,
                    "{two:?}"
                );
            }
        }
    }
}

/// Every word stands at an output of a node, is short, and lies on no other node beside it, except for one of a few letters
/// where there is no room at all. Without anything that was seen there is none.
#[test]
fn a_word_stands_beside_its_node() {
    let mut words = 0;
    for (around, part) in PARTS {
        let text = counting(&around.replace('E', part));
        let graph = graph::of_text(&text).expect("a graph");
        let layout = Layout::of(&graph);
        assert!(graph::values(&graph, &layout, &[]).is_empty());
        for (_, seen) in plays(&text, Some(Mode::Develop)).anew() {
            let marks = graph::values(&graph, &layout, seen);
            for two in marks.windows(2) {
                let [Mark::Plate(plate, ..), Mark::Word(word)] = two else {
                    continue;
                };
                let letters = word.text.chars().count();
                assert!((1..=22).contains(&letters), "{word:?}");
                let is_near = |distance: f64| (0.0..10.0).contains(&distance);
                let is_at = |node: &usize| {
                    let at = layout.outputs[*node];
                    at.is_some_and(|at| is_near(plate.x - at.x) && is_near(plate.y - at.y))
                };
                let node = (0..graph.nodes.len()).find(is_at);
                let node = node.unwrap_or_else(|| panic!("{word:?} stands nowhere in {text}"));
                let region = graph.nodes[node].parent;
                let beside = region.map_or(&[][..], |region| &graph.nodes[region].inner);
                for &other in beside.iter().filter(|&&of| of != node) {
                    let of = layout.boxes[other];
                    let is_on = plate.x < of.x + of.width
                        && of.x < plate.x + plate.width
                        && plate.y < of.y + of.height
                        && of.y < plate.y + plate.height;
                    assert!(
                        !is_on || letters <= 4,
                        "{word:?} lies on {:?}",
                        graph.nodes[other]
                    );
                }
                words += 1;
            }
        }
    }
    assert!(words > 1000, "{words}");
}

/// A number of any size is said in as many characters as there are, and with four of its digits where there is room.
#[test]
fn a_number_is_short_and_near() {
    let mut bits = 7_u32;
    for _ in 0..20_000 {
        bits = bits.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let x = f32::from_bits(bits);
        let looked = Looked {
            at: 0..1,
            places: 1,
            more: false,
            gives: Some(Glance::Value(Value::Float(x))),
            range: None,
            lacks: None,
            rests: None,
            came: None,
        };
        for longest in [4, 7, 10, 22] {
            let said = graph::in_a_word(&looked, longest).text;
            assert!(said.chars().count() <= longest, "{x:e} is {said}");
            if longest >= 10 && x.is_finite() {
                let near: f64 = said.parse().unwrap_or_else(|_| panic!("{x:e} is {said}"));
                let x = f64::from(x);
                assert!((near - x).abs() <= x.abs() * 1e-3, "{x:e} is {said}");
            }
        }
        // Whoever wants to know more reads all digits.
        let lines = graph::in_lines(&looked);
        assert!(
            x.is_nan() || lines.iter().any(|line| line.text.parse() == Ok(x)),
            "{lines:?}"
        );
    }
}

/// A stage of a `|>` gives what the call does for which it stands (DEFOP-31); the text has only its beginning.
#[test]
fn a_stage_gives_what_its_call_does() {
    let chain = "(|> n (* 2) (+ late) (twice))";
    let text = counting(chain);
    let out = counting("(twice (+ (* n 2) late))");
    let [stages, calls] = [&text, &out].map(|text| plays(text, Some(Mode::Develop)));
    for ((_, stages), (_, calls)) in stages.anew().zip(calls.anew()) {
        for (stage, call) in [
            ("(* 2)", "(* n 2)"),
            ("(+ late)", "(+ (* n 2) late)"),
            ("(twice)", "(twice (+ (* n 2) late))"),
        ] {
            let begins = text.find(stage).expect("it is there");
            let stage = stages.iter().find(|of| of.at == (begins..begins));
            let [stage, call] = [stage, at(&out, call, calls)].map(|of| of.expect("it runs"));
            assert_eq!(stage.gives, call.gives);
        }
        // Its node in the graph says it as well.
        let graph = graph::of_text(&text).expect("a graph");
        let of = |stage: &str| {
            let begins = text.find(stage).expect("it is there");
            let node = graph.nodes.iter().position(|of| of.range.start == begins);
            graph::looked_at(&graph, node.expect("a node"), stages)
        };
        assert!(of("(* 2)").is_some() && of("(+ late)").is_some() && of("(twice)").is_some());
    }
}

/// Each look at this expression, with its tick.
fn looks_at<'l>(looks: &'l Looks, text: &str, expression: &str) -> Vec<(usize, &'l Looked)> {
    let found = looks.anew();
    found
        .filter_map(|(tick, seen)| Some((tick, at(text, expression, seen)?)))
        .collect()
}

/// Beginning to look ends no program that goes on without: what is computed once more for it counts towards no limit.
#[test]
fn a_look_ends_no_program() {
    let deep = |k: usize| format!("(if (< n {}) 0 (deep {}))", 5 * k + 5, 900 + k);
    let calls: Vec<String> = (0..5).map(deep).collect();
    let text = format!(
        "(defop deep [(k Int)] -> Int (if (< k 1) 0 (+ 1 (deep (- k 1)))))
         (let [n (+ (prev n 0) 1)] (+ {}))",
        calls.join(" ")
    );
    let unseen = plays(&text, None);
    for from in [0, 14, 40] {
        let seen = plays_from(&text, Some(Mode::Develop), from);
        assert_eq!(seen.ticks, unseen.ticks);
        let (_, last) = seen.anew().last().expect("a look");
        assert!(at(&text, "(deep 904)", last).is_some());
    }
}

/// What an operator computes for calls that stand, for some that are computed and for others that nobody needs any more is
/// told apart: only the places are counted that the value of the program hangs on.
#[test]
fn only_what_is_needed_counts() {
    let sums = |second: &str, last: &str| {
        format!(
            "(defop sq [(x Int)] -> Int (* x x))
             (let [n (+ (prev n 0) 1) k (if (< n 10) 0 1)
                   a (fold 0 (range (+ 3 k)) (fn [s x] (+ s (sq x))))
                   b {second}]
               {last})"
        )
    };
    let gone = "(if (< n 11) (fold 0 (range 3) (fn [s x] (+ s (sq (+ x 100 n))))) 0)";
    let runs = "(fold 0 (range 2) (fn [s x] (+ s (sq (+ x n)))))";
    for last in ["(+ a b)", "(+ b a)"] {
        for from in [0, 25] {
            let text = sums(gone, last);
            let seen = plays_from(&text, Some(Mode::Develop), from);
            let looks = looks_at(&seen, &text, "(* x x)");
            assert!(looks.iter().any(|(tick, _)| *tick > 40));
            for (tick, of) in looks.iter().filter(|(tick, _)| *tick > 12) {
                assert_eq!((of.places, of.more), (4, false), "{tick}: {of:?}");
                assert_eq!(of.range, Some([0.0, 9.0]), "{tick}: {of:?}");
            }
            let text = sums(runs, last);
            let seen = plays_from(&text, Some(Mode::Develop), from);
            for (tick, of) in looks_at(&seen, &text, "(* x x)") {
                let of_a = if tick < 9 { 3 } else { 4 };
                assert_eq!((of.places, of.more), (of_a + 2, false), "{tick}: {of:?}");
                let n = tick as f64 + 1.0;
                assert_eq!(
                    of.range,
                    Some([0.0, (n + 1.0) * (n + 1.0)]),
                    "{tick}: {of:?}"
                );
            }
        }
    }
}

/// Where some elements stand and others are computed one sees all of them, or that there may be more.
#[test]
fn elements_that_stand_are_not_forgotten() {
    for m in ["(if (= x 0) n (* x 3000))", "(if (= x 3) late x)", "x"] {
        for body in ["s", "(if (< x 2) (+ s 1) (- s 1))"] {
            let each = format!("(let [m {m} s (sum (range (+ m 1)))] {body})");
            let text = counting(&format!("(sum (for-each [x (range 5)] {each}))"));
            for mode in [Mode::Develop, Mode::Show] {
                for (tick, of) in looks_at(&plays(&text, Some(mode)), &text, "(+ m 1)") {
                    let is_all = of.places == 5 && !of.more;
                    assert!(is_all || of.more, "{mode:?} {tick}: {of:?} in {text}");
                    assert_eq!(of.rests, None, "{mode:?} {tick}: {of:?} in {text}");
                    assert!(is_all || mode == Mode::Show, "{tick}: {of:?} in {text}");
                }
            }
        }
    }
}

/// Events are seen that came between two looks, also in a show, and the last of them is the one that came last.
#[test]
fn events_are_seen_that_came_between_two_looks() {
    let text = "\
(defisland a :tick 60
  :out [(e (Events Int))]
  (let [n (+ (prev n 0) 1)]
    (when (= (mod n 7) 0) (for-each [i (range 12)] (send i -> e)))))
(count (port a e))";
    for mode in [Mode::Develop, Mode::Show] {
        let mut ago = Vec::new();
        for (tick, of) in looks_at(&plays(text, Some(mode)), text, "(port a e)") {
            let Some((Glance::Many(Many::Events, 12, last), since)) = &of.came else {
                assert!(tick < 14 && of.came.is_none(), "{mode:?} {tick}: {of:?}");
                continue;
            };
            assert_eq!(last.last(), Some(&Glance::Value(Value::Int(11))), "{of:?}");
            assert!(since.as_secs_f64() < 0.15, "{mode:?} {tick}: {of:?}");
            ago.push(*since);
        }
        ago.sort_unstable();
        ago.dedup();
        assert!(ago.len() > 2, "{mode:?} {ago:?}");
    }
}

/// What a tick gives that begins again is seen as it is in the end: what its first go gave does not count
/// (`Device::was_wrong`).
#[test]
fn what_a_first_go_gave_is_not_seen() {
    let (mut again, mut is_seen) = (0, 0);
    // A look meets most of these only in the ticks between two of them.
    for k in 0..6 {
        let text = format!(
            "(defrecord V (pos Vec2) (color Color))
             (let [n (+ (prev n 0) 1) h (* 0.015625 (float n)) g (generate (pixels 8 4) (fn [p] (rgb h 0.25 0.5)))
                   m (mesh [(V :pos (vec2 h -0.75) :color (rgb 0.0 h 0.5)) (V :pos (vec2 0.9 -0.75) :color (rgb 0.0 0.2 0.5))
                            (V :pos (vec2 0.0 0.9) :color (rgb 0.0 0.2 h))])
                   s (every-when (= (mod n 6) {k}) (mean (draw m :into g) :else (rgb 0.0 0.0 0.0)))]
               (* g s))"
        );
        for mode in [Mode::Develop, Mode::Show] {
            // Each drawing is wrong at first.
            let mut wrong = trusts::Trusts::new(false, Some(1));
            let mut right = device::StepByStep::default();
            let twice = plays_on(&text, Some(mode), 0, Some(&mut wrong));
            let once = plays_on(&text, Some(mode), 0, Some(&mut right));
            again += wrong.again;
            let shown = |of: &Looks| format!("{:?}", of.ticks);
            assert_eq!(shown(&twice), shown(&once), "{text}");
            for ((tick, twice), (_, once)) in twice.anew().zip(once.anew()) {
                for of in twice {
                    let same = once.iter().find(|same| same.at == of.at);
                    let same = same.expect("one sees the same expressions");
                    let is_of = &text[of.at.clone()];
                    let gives = [of, same].map(|of| format!("{:?}", of.gives));
                    assert_eq!(gives[0], gives[1], "{mode:?} {tick}: {is_of} in {text}");
                    is_seen += usize::from(is_of.starts_with("(mean") && of.rests.is_some());
                }
            }
        }
    }
    assert!(again > 60 && is_seen > 10, "{again} ticks, {is_seen} seen");
}

/// Where several islands compute one operator it rests only once all of them have left it, since the last one did.
#[test]
fn an_operator_of_several_islands_rests_with_the_last_one() {
    let island = |name: &str, until: usize| {
        format!(
            "(defisland {name} :tick 60 :out [(o Int :init 0)]
               (let [n (+ (prev n 0) 1)] (send (if (< n {until}) (f n) 0) -> o)))"
        )
    };
    let text = format!(
        "(defop f [(x Int)] -> Int (+ x (* x 2)))\n{}\n{}\n(+ (port a o) (port b o))",
        island("a", 5),
        island("b", 40)
    );
    let seen = plays(&text, Some(Mode::Develop));
    let looks = looks_at(&seen, &text, "(* x 2)");
    assert!(looks.iter().any(|(_, of)| of.rests.is_some()));
    for (tick, of) in looks {
        match of.rests {
            None => assert!(tick < 42, "{tick}: {of:?}"),
            Some(rests) => {
                assert!(tick > 36, "{tick}: {of:?}");
                let since = (tick as f64 - 38.0) / 60.0;
                assert!(rests.as_secs_f64() < since + 0.15, "{tick}: {of:?}");
            }
        }
    }
}

/// A word never claims to be all where there may be more, as long as there is room to say so.
#[test]
fn a_word_says_that_there_may_be_more() {
    let of = |places: usize, more: bool, gives: Option<Glance>| Looked {
        at: 0..1,
        places,
        more,
        range: gives.as_ref().filter(|_| places > 1).map(|_| [0.25, 7.5]),
        gives,
        lacks: None,
        rests: None,
        came: None,
    };
    let number = || Some(Glance::Value(Value::Float(0.25)));
    for places in [1, 2, 700] {
        let word = |more: bool| graph::in_a_word(&of(places, more, number()), 22).text;
        let sign = format!("×{places}+");
        assert!(word(true).starts_with(&sign), "{}", word(true));
        assert!(!word(false).contains('+'), "{}", word(false));
        for longest in 4..22 {
            let said = graph::in_a_word(&of(places, true, number()), longest).text;
            assert!(said.chars().count() <= longest, "{said}");
        }
    }
    // Events are known by themselves, also where nothing else is.
    let event = Glance::Many(Many::Events, 1, vec![Glance::Value(Value::Int(4711))]);
    let came = Looked {
        came: Some((event, Duration::from_millis(100))),
        ..of(0, true, None)
    };
    assert_eq!(graph::in_a_word(&came, 10).text, "4711");
    let lines = graph::in_lines(&came);
    assert!(
        lines.iter().any(|line| line.text.contains("4711")),
        "{lines:?}"
    );
    assert!(
        lines.iter().all(|line| !line.text.contains("0 places")),
        "{lines:?}"
    );
}

/// What is not computed in each tick is met by some looks and by others not, or by none of them: it says what it gave last
/// all the same, and does not rest longer than it does (EVERY-01).
#[test]
fn what_runs_between_the_looks_is_not_off() {
    for every in [5, 6, 12] {
        for phase in 0..every {
            let is_due = format!("(= (mod n {every}) {phase})");
            let slow = format!("(every-when {is_due} (+ (* n 5) 1))");
            let branch = format!("(if {is_due} (+ (* n 5) 1) 0)");
            for part in [slow, branch] {
                let text = format!("(let [n (+ (prev n 0) 1) part {part}] (+ n part))");
                for (tick, of) in looks_at(&plays(&text, Some(Mode::Develop)), &text, "(* n 5)") {
                    if tick < 30 {
                        // Until then a look has found out that it is not met.
                        continue;
                    }
                    let n = tick + 1;
                    let ago = (n + every - phase) % every;
                    let last = i32::try_from(5 * (n - ago)).expect("it is small");
                    let gives = Some(Glance::Value(Value::Int(last)));
                    assert_eq!(of.gives, gives, "{tick}: {of:?} in {text}");
                    let rests = of.rests.map_or(0.0, |rests| rests.as_secs_f64());
                    let since = ago as f64 / 60.0;
                    assert!((rests - since).abs() < 0.01, "{tick}: {of:?} in {text}");
                }
            }
        }
    }
}

/// A `Bool` that is true only between two looks is false now, and says beside that when it was true.
#[test]
fn what_was_true_for_a_moment_is_false_now() {
    let text = "(let [n (+ (prev n 0) 1) d (= (mod n 6) 3)] (if d 1 2))";
    let seen = plays(text, Some(Mode::Develop));
    let mut found = 0;
    for (tick, of) in looks_at(&seen, text, "(= (mod n 6) 3)") {
        let ago = (tick + 1 + 6 - 3) % 6;
        assert_eq!(of.gives, Some(Glance::Value(Value::Bool(ago == 0))));
        if let (Some((came, since)), true) = (&of.came, ago > 0) {
            assert_eq!(*came, Glance::Value(Value::Bool(true)));
            assert!((since.as_secs_f64() - ago as f64 / 60.0).abs() < 0.01);
            assert!(graph::in_a_word(of, 10).text == "true");
            found += 1;
        }
    }
    assert!(found > 4, "{found}");
}

/// A function is called also where the text has only a name for it: in what is not computed for a look it may run, too.
#[test]
fn a_function_may_run_where_nobody_knows() {
    // What has texels is not computed for a look.
    let texels = "(count [(generate (vox 2 2 1) (fn [p] (< p.px.x i)))])";
    let ways = [
        ("", "(f i)"),
        ("g f", "(g i)"),
        ("h (fn [k] (+ 1 (f k)))", "(h i)"),
        ("h (fn [g k] (+ 1 (g k)))", "(h f i)"),
        ("h (fn [g k] (g k)) j h", "(j f i)"),
    ];
    for (names, call) in ways {
        let text = format!(
            "(let [n (+ (prev n 0) 1) f (fn [x] (mod (* x 7) 1000)) {names}
                   a (fold 0 (range 3) (fn [s i] (+ s {call} {texels})))
                   b (f n)]
               (+ a b))"
        );
        for (mode, from) in [(Mode::Develop, 17), (Mode::Rehearsal, 9), (Mode::Show, 24)] {
            let seen = plays_from(&text, Some(mode), from);
            for (tick, of) in looks_at(&seen, &text, "(* x 7)") {
                assert!(of.more, "{mode:?} {tick}: {of:?} in {text}");
            }
        }
        // From the first tick on all of them are known.
        let seen = plays(&text, Some(Mode::Develop));
        for (tick, of) in looks_at(&seen, &text, "(* x 7)") {
            assert!(!of.more, "{tick}: {of:?} in {text}");
        }
    }
}

/// What has too many lines says how many more there are.
#[test]
fn no_line_goes_without_a_word() {
    let field = |k: i32| (format!("f{k}"), Glance::Value(Value::Int(k)));
    let looked = Looked {
        at: 0..1,
        places: 1,
        more: false,
        gives: Some(Glance::Record(
            "Many".into(),
            (0..16).map(field).collect(),
            4,
        )),
        range: None,
        lacks: None,
        rests: None,
        came: None,
    };
    let lines = graph::in_lines(&looked);
    let last = &lines.last().expect("some").text;
    let seen = lines.iter().filter(|line| line.text.starts_with('f'));
    assert_eq!(*last, format!("and {} more", 20 - seen.count()));
}

/// To find out whether something stands takes a value in some places only: the others are still there.
#[test]
fn what_is_looked_up_in_one_place_stands_in_the_others() {
    let text = "(let [n (+ (prev n 0) 1) late (if (< n 44) 2 4) same (min n 3)]
                  (sum (for-each [x (range same)] (count (filter (range (mod late 5)) (fn [y] (< y n)))))))";
    let seen = plays(text, Some(Mode::Develop));
    for (tick, of) in looks_at(&seen, text, "(mod late 5)") {
        assert_eq!(
            (of.places, of.more),
            (3.min(tick + 1), false),
            "{tick}: {of:?}"
        );
        let begins = text.find("late 5").expect("it is there");
        let (_, all) = seen.anew().find(|(k, _)| *k == tick).expect("a look");
        let late = all.iter().find(|of| of.at == (begins..begins + 4));
        assert_eq!(
            late.map(|of| of.places),
            Some(of.places),
            "{tick}: {late:?}"
        );
    }
}
