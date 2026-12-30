//! Relations between the operators with state of the library, such as `rising` and `smooth`, and what a program can write
//! instead (`83-state-operators`; AGENTS.md rule 30). What a program gives is not stated here; the comparison with the
//! model judges that.

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

fn answer(text: &str) -> Outcome {
    run(&Program::new(text), &Recording::of_block(text, TICKS))
}

/// What each tick gives; a panic where there are no values.
fn values(text: &str) -> Vec<Value> {
    let outcome = answer(text);
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("{text}\nno values: {outcome:?}");
    };
    let value = |t: fugator::Tick| t.value.expect("main has an expression");
    ticks.into_iter().map(value).collect()
}

/// By what is shown, so that 0.0 and -0.0 are two.
fn shown(values: &[Value]) -> Vec<String> {
    values.iter().map(|value| format!("{value:?}")).collect()
}

/// A program over the number of its tick, which begins with 1. In it `(own x)` is how far a time with this tempo has come.
fn over_ticks(body: &str) -> String {
    let own = "(defop own [(x Float)] -> Duration (- (time-scaled x) (time-scaled 0.0)))";
    format!("(let [t (+ (prev t 0) 1)]\n  {body})\n{own}")
}

/// Conditions that change over the ticks, and those that do not.
const CONDITIONS: &[&str] = &[
    "true",
    "false",
    "(= t 1)",
    "(< 1 t)",
    "(< t 4)",
    "(= (mod t 2) 0)",
    "(< (mod t 4) 2)",
    "(let [n (+ (prev n 1) 2)] (= (mod n 3) 0))",
];

/// Values that change over the ticks, some only now and then.
const VALUES: &[&str] = &[
    "7",
    "(/ t 3)",
    "(* 0.5 (float t))",
    "(if (= (mod t 3) 0) 0.0 -0.0)",
    "(vec2 (float (/ t 4)) 1.0)",
    "(< t 5)",
    "\"a\"",
    "[1 (/ t 2)]",
    "(if (< t 3) :low :high)",
];

/// Where an expression can stand: alone, and in each kind of context that ends or rests.
const PLACES: &[&str] = &[
    "HERE",
    "[(if (< (mod t 5) 3) [HERE] [])]",
    "(reset-when (= (mod t 4) 2) HERE)",
    "(every-when (< (mod t 3) 2) HERE)",
    "(for-each [k (range (+ 1 (mod t 3)))] HERE)",
    "(for-each [k [t 1 (- t 1)] :key k] HERE)",
    "(let [f (fn [xs] xs)] (f [HERE]))",
];

/// Whether both give the same in each tick, wherever they stand.
fn same_everywhere(one: &str, other: &str) {
    for place in PLACES {
        let [one, other] = [one, other].map(|of| over_ticks(&place.replace("HERE", of)));
        assert_eq!(
            shown(&values(&one)),
            shown(&values(&other)),
            "{one}\n{other}"
        );
    }
}

/// STATE-04, STATE-05: an edge is what `prev` finds between a condition and the one before.
#[test]
fn an_edge_is_a_condition_that_was_not_so_before() {
    for c in CONDITIONS {
        same_everywhere(
            &format!("(rising {c})"),
            &format!("(let [now {c}] (and now (not (prev now now))))"),
        );
        same_everywhere(
            &format!("(falling {c})"),
            &format!("(let [now {c}] (and (not now) (prev now now)))"),
        );
    }
}

/// An enum with payloads, and values of it that change over the ticks.
const MODES: &str = "(defenum Mode (Off) (On Int) (Mix Float Bool))\n";
const OF_MODES: &[&str] = &[
    "(Off)",
    "(On t)",
    "(if (< t 4) (Off) (On t))",
    "(if (= (mod t 3) 0) (Mix 0.5 (< t 5)) (On t))",
    "(let [m (if (= (mod t 2) 0) (Off) (match (prev m (Off)) ((Off) (On t)) (_ (Mix 1.0 true))))] m)",
];

/// STATE-09: a `became?` is the `rising` over the `is`, and that over the `match` of LIB-56.
#[test]
fn a_became_is_the_edge_of_its_case() {
    for value in OF_MODES {
        for (case, pattern) in [("Off", "(Off)"), ("On", "(On _)"), ("Mix", "(Mix _ _)")] {
            for place in PLACES {
                let of = |edge: &str| {
                    let text = over_ticks(&place.replace("HERE", edge));
                    shown(&values(&format!("{MODES}{text}")))
                };
                let became = of(&format!("(became? {value} {case})"));
                let is = of(&format!("(rising (is {value} {case}))"));
                let written = format!("(match {value} ({pattern} true) (_ false))");
                assert_eq!(became, is, "{value} {case} {place}");
                assert_eq!(
                    became,
                    of(&format!("(rising {written})")),
                    "{value} {case} {place}"
                );
            }
        }
    }
}

/// STATE-06: a `Bool` changes at both of its edges, and a value that stays does not change.
#[test]
fn a_condition_changes_at_its_edges() {
    for c in CONDITIONS {
        same_everywhere(
            &format!("(changed? {c})"),
            &format!("(let [c {c}] (or (rising c) (falling c)))"),
        );
    }
    for still in ["1", "-0.0", "(vec2 0.5)", "[:a :b]", "\"a\""] {
        same_everywhere(&format!("(changed? {still})"), "(changed? 0)");
    }
}

/// STATE-06: `changed?` over a list is what `=` says of it and the one before, wherever they differ, also where
/// several lists share their elements, begin elsewhere in each tick, or have more than are compared in one go.
#[test]
fn a_list_changes_with_each_of_its_elements() {
    let all = |count: usize, at: usize| {
        format!("(for-each [j (range {count})] (if (= j {at}) (/ t 2) j))")
    };
    let long = [0, 65_535, 65_536, 139_999].map(|at| all(140_000, at));
    let short = [0, 3, 5, 6].map(|at| format!("(flatten (list {0} {0}))", all(4, at)));
    let lengths = "(list 0 1 3 4 7 8 65536 65537 139999 140000)";
    for of in long.iter().chain(&short) {
        for (part, other) in [
            ("(take c n)", "(take c 0)"),
            ("(take-last c n)", "(take c 0)"),
            (
                "(if (= (mod t 2) 0) (take c n) (take-last c n))",
                "(take c 0)",
            ),
            (
                "(for-each [m (range 3)] (take c (+ n m)))",
                "(list (take c 0))",
            ),
        ] {
            let each = |says: &str| {
                let text =
                    format!("(let [c {of}] (for-each [n {lengths}] (let [x {part}] {says})))");
                shown(&values(&over_ticks(&text)))
            };
            let before = format!("(if (= t 1) false (if (= x (prev x {other})) false true))");
            assert_eq!(each("(changed? x)"), each(&before), "{part} of {of}");
        }
    }
}

/// STATE-06, INCR-10: two zeros are two values bit for bit, although `=` takes them for one.
#[test]
fn a_zero_with_another_sign_is_a_change() {
    let zero = "(if (= (mod t 2) 0) 0.0 -0.0)";
    let of = |zero: &str| shown(&values(&over_ticks(&format!("(changed? {zero})"))));
    let vector = format!("(vec2 {zero} 1.0)");
    let list = format!("[{zero}]");
    assert_eq!(of(zero), of("t"));
    assert_eq!(of(&vector), of("t"));
    assert_eq!(of(&list), of("t"));
}

/// STATE-19 to STATE-22: in a context that begins anew all of them begin anew.
#[test]
fn the_first_activation_is_where_nothing_was_before() {
    same_everywhere("(first?)", "(let [n (+ (prev n 0) 1)] (= n 1))");
    let none = "(- now now)";
    let first = "(let [n (+ (prev n 0) 1)] (= n 1))";
    same_everywhere(
        "(since-enter)",
        &format!("(let [s (if (or (entered?) {first}) {none} (+ (prev s {none}) tick-dt))] s)"),
    );
    for c in CONDITIONS {
        same_everywhere(
            &format!("(time-true {c})"),
            &format!(
                "(let [now? {c} s (if (and now? (prev now? false)) (+ (prev s {none}) tick-dt) {none})] s)"
            ),
        );
    }
}

/// STATE-25 to STATE-27: without a time, and where nothing changes, a `smooth` gives its value bit for bit.
#[test]
fn a_smooth_with_nothing_to_smooth_gives_its_value() {
    let zeros = "(if (= (mod t 3) 0) 0.0 -0.0)";
    for x in ["(* 0.3 (float t))", zeros, "(vec2 (float t) -0.0)"] {
        for time in ["0.0", "-1.0", "-0.0"] {
            same_everywhere(&format!("(smooth {x} {time})"), x);
        }
    }
    for still in ["0.1", "-0.0", "(vec2 0.1 -0.0)", "123456.79"] {
        same_everywhere(&format!("(smooth {still} 0.03)"), still);
    }
}

/// STATE-24: it goes from its last value to the new one, further where it has less time.
#[test]
fn a_smooth_stays_between_its_last_value_and_the_new_one() {
    let of = |time: &str| {
        let text = over_ticks(&format!("(smooth (if (< t 3) 1.0 5.0) {time})"));
        let values = values(&text).into_iter().map(|value| match value {
            Value::Float(x) => x,
            other => panic!("{other:?}"),
        });
        values.collect::<Vec<f32>>()
    };
    let (slow, fast) = (of("0.5"), of("0.05"));
    for tick in 1..TICKS {
        assert!(
            slow[tick - 1] <= slow[tick] && slow[tick] <= 5.0,
            "{slow:?}"
        );
        assert!(slow[tick] <= fast[tick], "{slow:?}\n{fast:?}");
    }
    assert!(slow[3] > slow[1] && fast[3] > slow[3]);
}

/// STATE-24, STATE-27: over a raster a `smooth` goes texel by texel.
#[test]
fn a_smooth_over_a_raster_smooths_each_texel() {
    let texel = |x: &str| format!("(if (< {x} 1) (* 0.3 (float t)) (if (= (mod t 3) 0) 0.0 -0.0))");
    for k in ["0", "1"] {
        let raster = format!("(generate (pixels 2 1) (fn [p] {}))", texel("p.px.x"));
        let one = format!("(texel (smooth {raster} 0.04) (ivec2 {k} 0))");
        let other = format!(
            "(texel (fill (pixels 1 1) (smooth {} 0.04)) (ivec2 0 0))",
            texel(k)
        );
        let [one, other] = [one, other].map(|of| shown(&values(&over_ticks(&of))));
        assert_eq!(one, other, "texel {k}");
    }
}

/// STATE-28: with no time to wait a `debounce` gives its value, and with more than there is the first one.
#[test]
fn a_debounce_waits_for_a_value_that_stays() {
    for x in VALUES {
        same_everywhere(&format!("(debounce {x} 0.0)"), x);
        let held = |of: String| shown(&values(&over_ticks(&of)));
        let waits = held(format!("(debounce {x} 100.0)"));
        let first = held((*x).into()).swap_remove(0);
        assert!(waits.iter().all(|value| *value == first), "{x}: {waits:?}");
    }
}

/// STATE-29, STATE-30: a `history` begins with the value of this tick, and what comes behind it stood one place further
/// in front before; on what is left stands the oldest.
#[test]
fn a_history_moves_by_one_place() {
    for x in VALUES {
        same_everywhere(&format!("(history {x} :depth 1)"), &format!("[{x}]"));
        same_everywhere(
            &format!("(history {x} :depth 2)"),
            &format!("(let [now {x}] [now (prev now now)])"),
        );
        let of = |depth: usize| {
            let text = over_ticks(&format!("(history {x} :depth {depth})"));
            let lists = values(&text).into_iter().map(|value| match value {
                Value::List(of) => shown(&of),
                other => panic!("{other:?}"),
            });
            lists.collect::<Vec<_>>()
        };
        let (deep, flat) = (of(5), of(4));
        for tick in 1..TICKS {
            assert_eq!(deep[tick].len(), flat[tick].len() + 1);
            assert_eq!(deep[tick][1..], flat[tick - 1], "{x}");
        }
    }
}

/// STATE-11, STATE-12, STATE-14: what is added on the way from one list to another is removed on the way back.
#[test]
fn what_comes_on_one_way_goes_on_the_other() {
    let lists = ["[1 2 3]", "[3 4 1]", "[2 2 5]", "(list Int)", "[5 2 2 2]"];
    let keys = ["x", "(mod x 2)", "\"one\""];
    let last = |head: &str, from: &str, to: &str, key: &str| {
        let text = format!("({head} (if (= t 1) {from} {to}) :key (fn [x] {key}))");
        shown(&values(&over_ticks(&text)))
    };
    for from in lists {
        for to in lists {
            for key in keys {
                let added = last("added", from, to, key);
                let removed = last("removed", to, from, key);
                assert_eq!(added, removed, "{from} {to} {key}");
            }
        }
    }
}

/// STATE-33: what `gather` holds is gone once its condition held; where it never does, all is there.
#[test]
fn a_gather_holds_the_events_since_its_condition() {
    let island = "(defisland o :tick 60 :out [(n (Events Int))]
  (let [k (+ (prev k 0) 1)] (when (not (= (mod k 4) 0)) (send k -> n))))\n";
    let of = |body: &str| shown(&values(&format!("{island}{}", over_ticks(body))));
    assert_eq!(
        of("(gather true (port o n))"),
        of("(append (list Int) (for-each [e (port o n)] e))")
    );
    assert_eq!(
        of("(gather false (port o n))"),
        of("(let [all (append (prev all (list Int)) (for-each [e (port o n)] e))] all)")
    );
    for c in CONDITIONS {
        let by_hand = format!(
            "(let [c {c} all (append (if (prev c true) (list Int) (prev all (list Int))) (for-each [e (port o n)] e))] all)"
        );
        assert_eq!(of(&format!("(gather {c} (port o n))")), of(&by_hand), "{c}");
    }
}

/// STATE-48, STATE-50: a `time-scaled` goes on by `tick-dt` times the tempo of each tick; where that is no finite number it
/// stands. The tempos here are whole, so that no step is rounded.
#[test]
fn a_tempo_leads_a_time_of_its_own() {
    let start = "(- (- now now) (seconds 0))";
    let by_hand =
        |step: &str| format!("(let [s (if (first?) {start} (+ (prev s {start}) {step}))] s)");
    let of = |tempo: &str| format!("(own {tempo})");
    same_everywhere(&of("1.0"), &by_hand("tick-dt"));
    same_everywhere(&of("2.0"), &by_hand("(+ tick-dt tick-dt)"));
    same_everywhere(&of("-1.0"), &by_hand("(- tick-dt)"));
    for none in ["(/ 0.0 0.0)", "(/ 1.0 0.0)", "(/ -1.0 0.0)", "-0.0"] {
        same_everywhere(&of(none), &of("0.0"));
        same_everywhere(
            &of(&format!("(if (= (mod t 3) 1) {none} -2.0)")),
            &by_hand("(if (= (mod t 3) 1) (seconds 0) (- (- tick-dt) tick-dt))"),
        );
    }
}

/// STATE-34: a `pulse-rate` begins with a beat, and none is lost at a rate up to that of the ticks.
#[test]
fn a_pulse_rate_beats_as_often_as_it_says() {
    same_everywhere("(pulse-rate 1000.0)", "(pulse-every 1)");
    same_everywhere("(pulse-rate 0.001)", "(first?)");
    // Alone, every tick is as long as the others.
    for (rate, every) in [("30.0", 2), ("20.0", 3), ("15.0", 4)] {
        let of = |body: String| shown(&values(&over_ticks(&body)));
        let beats = of(format!("(pulse-rate {rate})"));
        assert_eq!(beats, of(format!("(pulse-every {every})")), "{rate}");
    }
}

/// STATE-36 to STATE-39: the curves are what their rules write over `(clamp x 0.0 1.0)`.
#[test]
fn a_curve_is_what_its_rule_writes() {
    let curves = [
        ("ease-in", "(* x x)"),
        ("ease-out", "(* x (- 2.0 x))"),
        (
            "ease-in-out",
            "(if (< x 0.5) (* 2.0 (* x x)) (- 1.0 (* 2.0 (* (- 1.0 x) (- 1.0 x)))))",
        ),
    ];
    for (name, rule) in curves {
        for x in [
            "(- (* 0.17 (float t)) 0.1)",
            "-0.0",
            "0.5",
            "1.0",
            "-3.0",
            "0.49999997",
        ] {
            same_everywhere(
                &format!("({name} {x})"),
                &format!("(let [x (clamp {x} 0.0 1.0)] {rule})"),
            );
        }
    }
}

/// Bodies with each of them that a swap can take over.
const HELD: &[&str] = &[
    "(rising (= (mod t 3) 0))",
    "(falling (= (mod t 3) 0))",
    "(changed? [(/ t 2)])",
    "(became? (if (= (mod t 3) 0) (Some t) (None)) Some)",
    "(first?)",
    "(time-true (< (mod t 7) 5))",
    "(since-enter)",
    "(smooth (float t) 0.1)",
    "(debounce (/ t 3) 0.04)",
    "(debounce (append (pool Int :capacity 2 :domain :cpu) [(/ t 3)]) 0.04)",
    "(history t :depth 3)",
    "(added [t (/ t 2)] :key (fn [x] x))",
    "(removed [t (/ t 2)] :key (fn [x] x))",
    "(pulse-rate 25.0)",
    "(own (- 2.5 (float (mod t 5))))",
    "(delay t 0.05)",
    "(delay [t (/ t 2)] (if (< (mod t 4) 2) 0.02 0.09) :max 0.06)",
];

/// SWAP-10, SWAP-11, STATE-02: a swap to the same program changes nothing, wherever its cell stands.
#[test]
fn a_swap_to_the_same_program_changes_nothing() {
    for body in HELD {
        for place in PLACES {
            let text = over_ticks(&place.replace("HERE", body));
            let swapped = format!("{text}\n;; === swap 4\n{text}\n;; === swap 5\n{text}");
            assert_eq!(shown(&values(&text)), shown(&values(&swapped)), "{swapped}");
        }
    }
}

/// `became?` as another operator over an edge, which gives the same in every program: to a swap it is neither of the two
/// that the `became?` could be taken for (SWAP-66).
fn as_an_edge(value: &str, case: &str) -> String {
    format!("(falling (not (is {value} {case})))")
}

/// SWAP-66, SWAP-10, SWAP-18: to a swap a `became?` is an operator of its own. It goes on with what another `became?`
/// remembers, whatever case that asked for, as a `falling` does with what another one remembers.
#[test]
fn a_became_over_a_swap_goes_on_like_another_edge() {
    let program = |edge: &str| format!("{MODES}{}", over_ticks(&format!("[{edge}]")));
    for old in OF_MODES {
        for new in OF_MODES {
            for (from, to) in [("Off", "Off"), ("Off", "On"), ("On", "Off")] {
                for line in [";; === swap 4", ";; === swap 4 confirm"] {
                    let over = |edge: &dyn Fn(&str, &str) -> String| {
                        let [old, new] = [edge(old, from), edge(new, to)];
                        answer(&format!("{}\n{line}\n{}", program(&old), program(&new)))
                    };
                    let became = over(&|value, case| format!("(became? {value} {case})"));
                    assert!(matches!(became, Outcome::Values { .. }), "{became:?}");
                    assert_eq!(became, over(&as_an_edge), "{old} {from} {new} {to} {line}");
                }
            }
        }
    }
}

/// The same where several forms with state stand beside one another, and a swap may take one of them for another one.
#[test]
fn a_became_beside_others_over_a_swap_goes_on_like_another_edge() {
    const BODIES: &[&str] = &[
        "(let [a EDGE] [a])",
        "(let [a (rising LOW) b EDGE] [a b])",
        "(let [a EDGE b (rising LOW)] [a b])",
        "(let [a HOLDS b OTHER] [a b])",
        "(let [a OTHER b HOLDS] [a b])",
        "[EDGE (rising LOW)]",
        "[EDGE (rising (not LOW))]",
        "[OTHER HOLDS]",
        "[AGAIN OTHER HOLDS]",
        "[EDGE (every-when LOW OTHER) (= 5 (match VALUE ((On n) (+ (prev n 0) n)) (_ 0)))]",
        "[EDGE (every-when LOW EDGE) (= 5 (match VALUE ((On n) (+ (prev n 0) n)) (_ 1)))]",
    ];
    let held = |low: &str| format!("(let [m (if {low} (prev m (Off)) (On t))] m)");
    let (low, value) = ("(< (mod t 4) 2)", "(if (< (mod t 4) 2) (Off) (On t))");
    let edges = [
        ("EDGE", value.to_string(), "On"),
        ("OTHER", value.to_string(), "Off"),
        ("HOLDS", held(low), "On"),
        ("AGAIN", held("(< (mod t 3) 1)"), "Off"),
    ];
    let program = |body: &str, is_short: bool| {
        let mut text = body.to_string();
        for (word, value, case) in &edges {
            let edge = match is_short {
                true => format!("(became? {value} {case})"),
                false => as_an_edge(value, case),
            };
            text = text.replace(word, &edge);
        }
        let text = text.replace("VALUE", value).replace("LOW", low);
        format!("{MODES}{}", over_ticks(&text))
    };
    for old in BODIES {
        for new in BODIES {
            for swap in ["2", "3 confirm", "4", "5 confirm"] {
                let over = |is_short: bool| {
                    let [old, new] = [old, new].map(|body| program(body, is_short));
                    answer(&format!("{old}\n;; === swap {swap}\n{new}"))
                };
                let became = over(true);
                assert!(matches!(became, Outcome::Values { .. }), "{became:?}");
                assert_eq!(became, over(false), "{old} {new} {swap}");
            }
        }
    }
}

/// STATE-30: after a swap to another depth a `history` gives as much of what it held as there is place for.
#[test]
fn a_history_keeps_its_values_with_another_depth() {
    let of = |depth: usize| over_ticks(&format!("(history (* t t) :depth {depth})"));
    for before in 1..5 {
        for after in 1..=before {
            let swapped = format!("{}\n;; === swap 6\n{}", of(before), of(after));
            let [swapped, always] = [swapped, of(after)].map(|text| shown(&values(&text)));
            assert_eq!(swapped[6..], always[6..], "{before} {after}");
        }
    }
}

/// Pools with one or two places over the ticks. Mostly they show the same in some of them, but came there otherwise.
const POOLS: &[&str] = &[
    "(append leer [1 2])",
    "(prev p (append leer [1 2]))",
    "(append (prev p ring) [1])",
    "(append (prev p ring) (if (< (mod t 4) 2) [1 1] []))",
    "(append (filter (prev p leer) (fn [x] (< 1 x))) [1 2])",
    "(append (filter (append leer [1 2]) (fn [x] (< t 4))) [1 2])",
    "(filter (append leer [1 2]) (fn [x] (= x (mod t 3))))",
    "(if (< (mod t 4) 2) (append leer [1 2]) (append ring [1 2]))",
    "(append (filter (append leer (if (< t 5) [1 2] [2 1])) (fn [x] false)) [1 2])",
];

/// INCR-41, EACH-14: where a pool is the value from the tick before, each of its elements goes on.
#[test]
fn a_pool_that_does_not_change_keeps_its_elements() {
    let (mut kept, mut others) = (0, 0);
    for pool in POOLS {
        let over = |body: &str| {
            let empty = "leer (pool Int :capacity 2 :domain :cpu)";
            let ring = "ring (pool Int :capacity 2 :domain :cpu :overflow :ring)";
            over_ticks(&format!("(let [{empty} {ring} p {pool}] {body})"))
        };
        let changed = values(&over("(changed? p)"));
        let places = shown(&values(&over("p")));
        // How long each element is there, and how long it will have been in the next tick if it goes on.
        let ages = shown(&values(&over(
            "(for-each [x p] (let [n (+ (prev n 0) 1)] n))",
        )));
        let next = shown(&values(&over(
            "(for-each [x p] (let [n (+ (prev n 0) 1)] (+ n 1)))",
        )));
        for k in 1..TICKS {
            match changed[k] {
                Value::Bool(false) => {
                    assert_eq!(places[k], places[k - 1], "{pool}: tick {k}");
                    assert_eq!(ages[k], next[k - 1], "{pool}: tick {k}");
                    kept += 1;
                }
                _ => others += usize::from(places[k] == places[k - 1]),
            }
        }
    }
    assert!(kept > 0 && others > 0, "{kept} and {others}");
}
