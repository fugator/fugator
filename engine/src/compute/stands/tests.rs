use std::cell::RefCell;

use fugator::kernel::Blocks;
use fugator::{Outcome, Program, Recording, run_in_blocks};

use crate::compute::cells::Key;
use crate::read::Tree;

/// An expression that was computed, as it is written, and in how many lanes.
type Computed = (String, usize);

thread_local! {
    /// What was computed on this thread that may stand, since a test began to ask.
    static COMPUTED: RefCell<Option<Vec<Computed>>> = const { RefCell::new(None) };
}

/// An expression that may stand begins to be computed in these lanes.
pub(super) fn is_computed(tree: &Tree<'_>, (_, node): Key, lanes: &[bool]) {
    let Some(mut computed) = COMPUTED.take() else {
        return;
    };
    let lanes = lanes.iter().filter(|&&on| on).count();
    computed.push((tree.nodes()[node].written().to_string(), lanes));
    COMPUTED.set(Some(computed));
}

/// For each of so many ticks what of this program the walk computes that may stand. No tick computes anything ahead of it.
fn computed(text: &str, ticks: usize) -> Vec<Vec<Computed>> {
    let mut before = 0;
    let of_a_tick = (1..=ticks).map(|ticks| {
        COMPUTED.set(Some(Vec::new()));
        let recording = Recording::of_block(text, ticks);
        let blocks = Blocks {
            ahead: false,
            ..Blocks::default()
        };
        let outcome = run_in_blocks(&Program::new(text), &recording, blocks);
        assert!(matches!(outcome, Outcome::Values { .. }), "{outcome:?}");
        // The ticks before the last one compute the same as without it.
        let mut all = COMPUTED.take().expect("it is there");
        let last = all.split_off(before);
        before += last.len();
        last
    });
    of_a_tick.collect()
}

/// In how many lanes this expression is computed in each of the ticks of the program, of which there are as many as
/// `lanes` has.
#[track_caller]
fn is_computed_in(text: &str, expression: &str, lanes: &[usize]) {
    let ticks = computed(text, lanes.len()).into_iter();
    let of_a_tick = |tick: Vec<Computed>| {
        let of = tick.iter().filter(|(of, _)| of == expression);
        of.map(|(_, lanes)| lanes).sum::<usize>()
    };
    let found: Vec<usize> = ticks.map(of_a_tick).collect();
    assert_eq!(found, lanes, "{expression} in {text}");
}

/// A program in which `n` counts the ticks from 1, `late` changes in the third and `same` never does, although it is
/// computed in each.
fn counting(body: &str) -> String {
    format!(
        "(defop sum-to [(k Int)] -> Int (fold 0 (range k) (fn [a i] (+ a i))))
         (defop deep [(k Int)] -> Int (if (< k 1) 0 (+ (count (range k)) (deep (- k 1)))))
         (let [n (+ (prev n 0) 1) late (if (< n 3) 2 4) same (min n 0)] {body})"
    )
}

/// What has changed again and again is computed without a look at what it reads, which the test does not see here,
/// and now and then with one: so it stands again once nothing changes any more.
#[test]
fn what_changes_again_and_again_is_watched_now_and_then() {
    let mut watched = vec![0; 45];
    for tick in [1, 2, 3, 4, 5, 10, 11, 20, 21, 38, 39] {
        watched[tick - 1] = 1;
    }
    is_computed_in(&counting("(count (range n))"), "(range n)", &watched);
    // Now it is the same from the 12th tick on.
    watched[20..].fill(0);
    let text = counting("(let [top (min n 12)] (count (range top)))");
    is_computed_in(&text, "(range top)", &watched);
}

/// INCR-06, INCR-10: it is computed again once a value that it reads is another one, and not where that is only
/// computed again.
#[test]
fn what_no_input_changed_stands() {
    let each = "(for-each [i [1 2 3]] (* i late))";
    let text = counting(&format!("(+ n (sum {each}))"));
    is_computed_in(&text, "[1 2 3]", &[1, 0, 0, 0, 0]);
    is_computed_in(&text, each, &[1, 0, 1, 0, 0]);
    is_computed_in(&text, &format!("(sum {each})"), &[1, 0, 1, 0, 0]);
    is_computed_in(&counting("(sum (range n))"), "(range n)", &[1, 1, 1]);
    is_computed_in(&counting("(sum (range same))"), "(range same)", &[1, 0, 0]);
    let text = counting("(let [xs (for-each [x [n 1]] (min x 1))] (sum xs))");
    is_computed_in(&text, "(for-each [x [n 1]] (min x 1))", &[1, 1, 1]);
    is_computed_in(&text, "(sum xs)", &[1, 0, 0]);
}

/// INCR-01, INCR-22: what nobody needs is neither computed nor looked at, also where it lies in a branch that does
/// not run. It is computed again only if an input is another one when it is needed again.
#[test]
fn it_stands_while_nobody_needs_it() {
    let text = counting("(if (= n 2) 0 (sum (range 3)))");
    is_computed_in(&text, "(range 3)", &[1, 0, 0, 0]);
    let text = counting("(let [xs (range late)] (if (= n 3) 0 (sum xs)))");
    is_computed_in(&text, "(range late)", &[1, 0, 0, 1, 0]);
    let text = counting("(let [k (if (= n 3) 7 2) xs (range k)] (if (= n 3) 0 (sum xs)))");
    is_computed_in(&text, "(range k)", &[1, 0, 0, 0, 0]);
    // What only the branch reads that ran before it does not look at.
    let text = counting("(sum (if (< n 3) (range late) (range 3)))");
    is_computed_in(&text, "(range late)", &[1, 0, 0, 0]);
    is_computed_in(&text, "(range 3)", &[0, 0, 1, 0]);
}

/// INCR-09, INCR-12: what a function has captured is an input of what calls it.
#[test]
fn it_reads_what_a_function_has_captured() {
    let of = |f: &str| {
        counting(&format!(
            "(let [f (fn [x] {f})] (for-each [x [1 2]] (f x)))"
        ))
    };
    let each = "(for-each [x [1 2]] (f x))";
    is_computed_in(&of("(* x 2)"), each, &[1, 0, 0, 0]);
    is_computed_in(&of("(* x late)"), each, &[1, 0, 1, 0]);
    is_computed_in(&of("(* x n)"), each, &[1, 1, 1, 1]);
}

/// INCR-13: what the time, chance and `new-id` give is another value in every tick. The length of a tick is one that
/// it reads.
#[test]
fn what_changes_in_every_tick_does_not_stand() {
    for changes in ["(seconds now)", "(random i)"] {
        let each = format!("(for-each [i [1 2]] {changes})");
        is_computed_in(&counting(&each), &each, &[1, 1, 1]);
    }
    let each = "(for-each [i [1 2]] (= (new-id) (new-id)))";
    is_computed_in(&counting(each), each, &[1, 1, 1]);
    let each = "(for-each [i [1.0 2.0]] (* i (seconds tick-dt)))";
    is_computed_in(&counting(each), each, &[1, 0, 0]);
}

/// INCR-09: what a port brings is an input, also in the body of a loop.
#[test]
fn it_reads_what_a_port_brings() {
    let each = "(for-each [i [1 2]] (* i (control c)))";
    let text = format!("(Control c :default 2)\n{each}\n;; @ 3 c 5\n;; @ 4 c 5");
    is_computed_in(&text, each, &[1, 0, 1, 0, 0]);
}

/// INCR-19, INCR-20: it stands for each call of an operator and for each element, by its key.
#[test]
fn it_stands_for_each_call_and_each_element() {
    let text = counting("(+ (sum-to 3) (sum-to late))");
    is_computed_in(&text, "(range k)", &[2, 0, 1, 0]);
    // With state in the elements, and without.
    for body in ["(let [c (+ (prev c 0) 1)] (+ c (sum-to x)))", "(sum-to x)"] {
        let of = |xs: &str| counting(&format!("(for-each [x {xs}] {body})"));
        is_computed_in(&of("[1 late]"), "(range k)", &[2, 0, 1, 0]);
        let of = |xs: &str| counting(&format!("(for-each [x {xs} :key x] {body})"));
        is_computed_in(&of("[1 late]"), "(range k)", &[2, 0, 1, 0]);
        is_computed_in(
            &of("(if (< n 3) [1 2 3] [3 1])"),
            "(range k)",
            &[3, 0, 0, 0],
        );
        // An element that was gone is a new one.
        is_computed_in(&of("(if (= n 2) [1] [1 2])"), "(range k)", &[2, 0, 1, 0]);
        // One that stays when others go does so also in another lane, and hangs on what it did before.
        let of = |body: &str| {
            let xs = "(if (< n 3) [1 2 3 4 5] (if (< n 5) [5 1 4] [4]))";
            counting(&format!("(for-each [x {xs} :key x] {body})"))
        };
        is_computed_in(&of(body), "(range k)", &[5, 0, 0, 0, 0, 0]);
        let body = body.replace("x)", "(+ x (if (= n 6) 1 0)))");
        is_computed_in(&of(&body), "(range k)", &[5, 0, 0, 0, 0, 1]);
    }
    let each = "(for-each [x [1 late]] (f x))";
    let text = counting(&format!("(let [f (fn [k] (count (range k)))] {each})"));
    is_computed_in(&text, "(f x)", &[2, 0, 1, 0]);
}

/// INCR-07, INCR-21: a call of an operator that calls itself stands as a whole, and in its calls of itself and in the
/// rounds of a loop nothing does.
#[test]
fn nothing_stands_in_a_round() {
    let text = counting("(+ (deep 3) (deep late))");
    is_computed_in(&text, "(deep 3)", &[1, 0, 0]);
    is_computed_in(&text, "(deep late)", &[1, 0, 1]);
    let ticks = computed(&text, 3);
    assert!(ticks[1].is_empty(), "{ticks:?}");
    let text = counting("(fold 0 [1 2] (fn [a x] (+ a (* late (count (range x))))))");
    let ticks = computed(&text, 3);
    let is_a_round = |(of, _): &Computed| of.starts_with("(range");
    assert!(!ticks.iter().flatten().any(is_a_round), "{ticks:?}");
}

/// INCR-23: what a cell holds stands where it is not another value, and a start value that nobody reads is not
/// computed. What stands is no state, so a `reset-when` leaves it.
#[test]
fn state_and_what_stands_are_two_things() {
    let text = "(let [xs (prev xs (for-each [i [1 2]] (* i 2)))] (fold 0 xs (fn [a x] (+ a x))))";
    is_computed_in(text, "(for-each [i [1 2]] (* i 2))", &[1, 0, 0]);
    is_computed_in(text, "(fold 0 xs (fn [a x] (+ a x)))", &[1, 0, 0]);
    let text = counting("(reset-when (= n 3) (let [c (+ (prev c 0) 1)] (+ c (sum-to 3))))");
    is_computed_in(&text, "(range k)", &[1, 0, 0, 0]);
}

/// INCR-11: a raster that no one has changed is the same one.
#[test]
fn a_raster_stands() {
    let raster = "(generate (vox 40 40 1) (fn [p] (* p.uvw.x (float late))))";
    let over = "(generate (vox 4 4 1) (fn [p] (texel r p.px)))";
    let text = counting(&format!("(let [r {raster}] {over})"));
    is_computed_in(&text, raster, &[1, 0, 1, 0]);
    is_computed_in(&text, over, &[1, 0, 1, 0]);
    let changes = "(generate (vox 4 4 1) (fn [p] (float n)))";
    is_computed_in(&counting(changes), changes, &[1, 1, 1]);
}
