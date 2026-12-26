//! Relations of `merge` (EACH-33): it leads events together in the order in which a tick reads the messages of all
//! islands (ISLAND-08). What a program gives is not stated here; the comparison with the model judges that
//! (AGENTS.md rule 30).

use fugator::{Outcome, Program, Recording, Value, run};

const TICKS: usize = 9;

fn values(text: &str) -> Vec<Value> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks.into_iter().filter_map(|tick| tick.value).collect(),
        other => panic!("{text}: {other:?}"),
    }
}

/// The events of each tick; at least one of them has some.
fn events(text: &str) -> Vec<Vec<Value>> {
    let of_a_tick = |value| match value {
        Value::Events(events) => events.values,
        other => panic!("{text}: {other:?}"),
    };
    let events: Vec<Vec<Value>> = values(text).into_iter().map(of_a_tick).collect();
    assert_eq!(events.len(), TICKS, "{text}");
    assert!(events.iter().any(|of| !of.is_empty()), "{text}");
    events
}

/// Three islands: `a` sends to its two outputs in turn, and to `all` what it sends to either; `B` and `ä` send a number
/// that grows.
fn islands([a, b, c]: [&str; 3]) -> String {
    format!(
        "(defisland ä :tick {c} :out [(e (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> e))) \
         (defisland a :tick {a} :out [(e (Events Int)) (f (Events Int)) (all (Events Int))] \
           (let [n (+ (prev n 0) 10)] \
             (send n -> e) (send n -> all) \
             (send (+ n 1) -> f) (send (+ n 1) -> all) \
             (send (+ n 2) -> e) (send (+ n 2) -> all))) \
         (defisland B :tick {b} :out [(e (Events Int))] \
           (let [n (+ (prev n 0) 100)] (send n -> e) (send (+ n 1) -> e))) "
    )
}

const CLOCKS: [[&str; 3]; 4] = [
    ["60", "60", "60"],
    ["30", "90", "240"],
    ["240", "45", "7"],
    ["120", "120", "60"],
];

/// All of these give the same events in each tick, whatever the clocks of the islands are.
fn alike(expressions: &[&str]) {
    for clocks in CLOCKS {
        let of = |expression: &str| events(&(islands(clocks) + expression));
        let first = of(expressions[0]);
        for expression in &expressions[1..] {
            assert_eq!(of(expression), first, "{clocks:?}: {expression}");
        }
    }
}

#[test]
fn one_argument_is_itself() {
    alike(&[
        "(port a e)",
        "(merge (port a e))",
        "(merge (merge (port a e)))",
        "(let [es (port a e)] (merge es))",
        "(for-each [e (merge (port a e))] e)",
    ]);
}

/// ISLAND-25: by the names of the islands, in whatever order the arguments stand.
#[test]
fn the_names_of_the_islands_say_the_order() {
    alike(&[
        "(merge (port a e) (port B e) (port ä e))",
        "(merge (port ä e) (port B e) (port a e))",
        "(merge (port B e) (merge (port ä e) (port a e)))",
        "(merge (merge (port ä e) (port B e)) (port a e))",
        "(let [es (merge (port ä e) (port a e))] (merge es (port B e)))",
    ]);
}

/// ISLAND-08: what one island sends to two outputs stands in the order in which it sent it, as if it had sent all of it to
/// one.
#[test]
fn two_outputs_of_an_island_are_one_after_the_other() {
    alike(&[
        "(port a all)",
        "(merge (port a e) (port a f))",
        "(merge (port a f) (port a e))",
    ]);
}

/// EACH-03: what a `for-each` gives stands where the element stood, also over what a `merge` gives.
#[test]
fn an_element_keeps_the_place_of_its_event() {
    alike(&[
        "(merge (port a e) (port a f) (port ä e))",
        "(merge (for-each [e (port a e)] e) (port ä e) (port a f))",
        "(merge (for-each [e (merge (port a f) (port a e))] e) (merge (port ä e)))",
        "(merge (for-each [e (for-each [e (port ä e)] (+ e 1))] (- e 1)) (port a f) (port a e))",
    ]);
}

/// EACH-33: at one position the event of the earlier argument comes first.
#[test]
fn at_one_position_the_earlier_argument_comes_first() {
    for clocks in CLOCKS {
        let of = |expression: &str| events(&(islands(clocks) + expression));
        let pairs = of("(let [es (merge (port ä e) (port a e))] \
               (merge (for-each [e es] (- 0 e)) es (for-each [e es] (* 2 e))))");
        let alone = of("(merge (port ä e) (port a e))");
        for (all, alone) in pairs.iter().zip(alone) {
            assert_eq!(all.len(), 3 * alone.len(), "{clocks:?}");
            for (three, event) in all.chunks(3).zip(alone) {
                let Value::Int(n) = event else {
                    panic!("{event:?}")
                };
                assert_eq!(three, [-n, n, 2 * n].map(Value::Int), "{clocks:?}");
            }
        }
    }
}

/// COLL-18: there are as many as in all arguments, and as many for each texel of a GPU body.
#[test]
fn a_merge_has_the_events_of_all_arguments() {
    let of = |expression: &str| values(&(islands(CLOCKS[1]) + expression));
    let sum = of("(+ (count (port a e)) (+ (count (port B e)) (count (port a e))))");
    assert_eq!(of("(count (merge (port a e) (port B e) (port a e)))"), sum);
    let raster = |count: &str| of(&format!("(generate (pixels 2 2) (fn [p] {count}))"));
    let outside = raster("(+ (count (port a e)) (+ (count (port B e)) (count (port a e))))");
    for inside in [
        "(count (merge (port a e) (port B e) (port a e)))",
        "(count (if (< p.uv.x 0.5) (merge (port a e) (port a e) (port B e)) \
           (merge (merge (port a e) (port B e)) (port a e))))",
    ] {
        assert_eq!(raster(inside), outside, "{inside}");
    }
}

/// Each `merge` of two that are the same is twice as long: the engine stops before such events fill the memory.
#[test]
fn events_that_double_stop_the_engine() {
    let doubled: String = (1..60)
        .map(|k| format!(" m{k} (merge m{0} m{0})", k - 1))
        .collect();
    let text = islands(CLOCKS[0]) + &format!("(let [m0 (port a e){doubled}] (count m59))");
    let in_a_body = islands(CLOCKS[0])
        + &format!(
            "(generate (pixels 128 128) (fn [p] (let [m0 (port a e){doubled}] (count m59))))"
        );
    for text in [text, in_a_body] {
        let outcome = run(&Program::new(&text), &Recording::ticks(3));
        assert!(matches!(outcome, Outcome::Stop { .. }), "{outcome:?}");
    }
}
