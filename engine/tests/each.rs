//! Relations between the answers to programs with `for-each` (AGENTS.md rule 30). What such a
//! program gives is not stated here; the comparison with the model judges that. Where a relation is
//! asked, both sides must give values.

use fugator::{Outcome, Program, Recording, Tick, Value, run};

fn answer(text: &str, ticks: usize) -> Outcome {
    run(&Program::new(text), &Recording::ticks(ticks))
}

/// The values of the ticks; a panic where there are none.
fn values(text: &str) -> Vec<Value> {
    let Outcome::Values { ticks, .. } = answer(text, 12) else {
        panic!("{text}: no values: {:?}", answer(text, 12));
    };
    let value = |t: Tick| t.value.expect("main has an expression");
    ticks.into_iter().map(value).collect()
}

fn same(a: &str, b: &str) {
    let [x, y] = [a, b].map(|text| format!("{:?}", values(text)));
    assert_eq!(x, y, "{a}\n{b}");
}

/// What stands around every program here: a count of the ticks, names that every body can read,
/// and operators with and without state.
fn around(main: &str) -> String {
    format!(
        "(defop counts [(a Int)] -> Int (let [n (+ (prev n 0) a)] n))\n\
         (defop twice [(a Int)] -> Int (* a 2))\n\
         (defop enters [] -> Int (if (entered?) 1 0))\n\
         (defop new [(a Int)] -> Bool (entered?))\n\
         (let [t (+ (prev t 0) 1) odd (= (mod t 2) 1) f (fn [a] (+ a t))] {main})"
    )
}

/// Bodies of an `Int` over an element `x`, without state.
const PLAIN: &[&str] = &[
    "x",
    "7",
    "(+ x t)",
    "(if (< x t) (* x 10) (- x))",
    "(let [y (+ x 1)] (if odd (+ y (* y y)) y))",
    "(twice (f x))",
    "(if (= (mod x 2) 0) (twice x) (f (twice x)))",
    "(sum (for-each [y (range x)] (+ x (* y t))))",
    "(fold x (range t) (fn [a y] (if (< y x) (+ a y) a)))",
    "(iterate-until x (fn [a i] (+ a 3)) (fn [a] (< 20 a)) :max 9)",
    "(count (filter (range 9) (fn [y] (< y x))))",
    // The function that is called is another one for each element (FN-05).
    "(let [g (iterate f x (fn [h i] (fn [y] (+ (h y) (* i t)))))] (g x))",
    "(let [g (fold f (range x) (fn [h i] (fn [y] (- y i))))] (g (g t)))",
    "(let [g (iterate-until f (fn [h i] (fn [y] (* y x))) (fn [h] (< 9 (h x))) :max x)] (g t))",
    "(count (filter (range 9) (iterate (fn [y] (< y x)) x (fn [h i] (fn [y] (< y i))))))",
    "(fold x (range t) (iterate (fn [a y] a) x (fn [h i] (fn [a y] (+ a (* y i))))))",
    "(let [g (iterate f x (fn [h i] (fn [y] (* y i))))] (sum (pool Int :domain :cpu :capacity x :init g)))",
];

/// Bodies of an `Int` over an element `x`, with state.
const STATE: &[&str] = &[
    "(let [n (+ (prev n 0) x)] n)",
    "(let [u (* t x)] (prev u 100))",
    "(+ x (prev (let [n (+ (prev n 0) 1)] n) 100))",
    "(if (< (mod t 4) x) (let [n (+ (prev n 0) 1)] n) x)",
    "(if (= (mod (+ t x) 3) 0) (if (entered?) (let [n (+ (prev n 0) 5)] n) (- t)) x)",
    "(every-when (= (mod t (+ x 1)) 0) (+ (* t 10) x))",
    "(every 3 (+ (* t 10) x))",
    "(every-when (= (mod (+ t x) 3) 0) (if (entered?) (* t 10) x))",
    "(reset-when (= (mod t (+ x 2)) 0) (let [n (+ (prev n 0) 1)] n))",
    "(reset-when (= t x) (every-when (= t 5) (* t x)))",
    "(+ (let [n (+ (prev n 0) 1)] n) (if (entered?) 100 0))",
    "(let [c (let [n (+ (prev n 0) x)] n)] (if odd (+ c (twice c)) (+ c 1)))",
    "(sum (for-each [y [1 2]] (let [n (+ (prev n 0) (+ x y))] n)))",
];

/// Such bodies whose state lies in a call. The engine stops where one of these operators is called
/// at two places and one of them is in a branch (DEFOP-04).
const CALLS: &[&str] = &[
    "(counts x)",
    "(let [c (counts x)] (if odd (+ c (twice c)) (+ c 1)))",
    "(+ (counts x) (f (enters)))",
    "(sum (for-each [y [1 2]] (counts (+ x y))))",
];

/// Bodies of an `Int` over an element `x` that read its bit through the bare name of an operator
/// (FN-16).
const NAMES: &[&str] = &[
    "(let [e enters] (+ x (* 100 (e))))",
    "(let [e enters] (if (< x t) (+ (e) 5) (* 7 (e))))",
    "(if (< x t) (let [e enters] (e)) x)",
    "(+ (enters) (count (filter [1 2 x] new)))",
    "(sum (for-each [y [1 2]] (let [e enters] (+ (e) (* x y)))))",
];

/// EACH-02, EACH-05: over a list with the same elements in every tick, a `for-each` is the list of
/// its body for each of them, each with a state of its own.
#[test]
fn a_for_each_is_its_body_written_out() {
    for body in PLAIN.iter().chain(STATE).chain(CALLS).chain(NAMES) {
        let of = |k: usize| format!("(for-each [x [{k}]] {body})");
        same(
            &around(&format!("(for-each [x [2 5 1]] {body})")),
            &around(&format!("(append {} (append {} {}))", of(2), of(5), of(1))),
        );
        let bound = |k: usize| format!("(let [x {k}] {body})");
        if !["entered?", "enters", "new"]
            .iter()
            .any(|bit| body.contains(bit))
        {
            same(
                &around(&format!("(for-each [x [2 5 1]] {body})")),
                &around(&format!("[{} {} {}]", bound(2), bound(5), bound(1))),
            );
        }
    }
}

/// EACH-16, EACH-21: with `:key` the state follows the key, wherever the element stands.
#[test]
fn state_follows_the_key() {
    for body in STATE {
        let of = |k: usize| format!("e{k} (for-each [x [{k}]] {body})");
        same(
            &around(&format!(
                "(for-each [x (if odd [1 2 3] [3 1 2]) :key x] {body})"
            )),
            &around(&format!(
                "(let [{} {} {}] (if odd (append e1 (append e2 e3)) (append e3 (append e1 e2))))",
                of(1),
                of(2),
                of(3)
            )),
        );
    }
}

/// EACH-21, EACH-24, EACH-28: which keys the elements have does not matter as long as each has its
/// own, a number, a string, an id or an enum of them, also where many elements come in one tick.
/// Where the length stays, the index is the key without one (EACH-26).
#[test]
fn any_key_of_its_own_will_do() {
    for body in STATE.iter().chain(CALLS) {
        for length in [
            "t",
            "(* t 40)",
            "(if odd 3 9)",
            "(- 12 t)",
            "(* 300 (mod t 2))",
        ] {
            let program = |options: &str| {
                around(&format!(
                    "(for-each [x (append [] (range {length})){options}] {body})"
                ))
            };
            same(&program(" :key x"), &program(" :index i :key i"));
            same(
                &program(" :key x"),
                &program(" :index i :key (- 9 (* 2 i))"),
            );
            same(&program(" :key x"), &program(" :key (id-of x)"));
            let of_enums = |key: &str| {
                format!(
                    "(defenum K (A) (B Int)) (defenum M (C K))\n{}",
                    program(key)
                )
            };
            same(
                &program(" :key x"),
                &of_enums(" :key (if (= x 1) (A) (B x))"),
            );
            same(
                &program(" :key x"),
                &of_enums(" :key (if odd (C (B x)) (C (B x)))"),
            );
        }
        let program =
            |options: &str| around(&format!("(for-each [x [t 3 (- t)]{options}] {body})"));
        same(&program(""), &program(" :index i :key i"));
        // The index begins anew in each lane around, where more or fewer elements come before.
        let program = |options: &str| {
            around(&format!(
                "(for-each [y (range 4)] \
                 (sum (for-each [x (append [] (range (mod (* t (+ y 2)) 5))){options}] {body})))"
            ))
        };
        same(&program(""), &program(" :index i :key i"));
        let program = |key: &str| {
            around(&format!(
                "(for-each [x (if odd [1 2] [2]) :key {key}] {body})"
            ))
        };
        same(&program("x"), &program("(if (= x 1) \"one\" \"two\")"));
        same(&program("x"), &program("(- 7 x)"));
    }
}

/// EACH-16, EACH-18, EACH-21, EACH-24: many elements that go past one another in each tick keep their
/// state, also where others between them come and go.
#[test]
fn many_elements_keep_their_state_in_any_order() {
    for order in [
        "(mod (+ i (* 5 t)) 12)",
        "(mod (+ i t) 12)",
        "(if odd i (- 11 i))",
        "(if odd i (mod (* 5 i) 12))",
        "(if (= (mod i 4) 0) i (if odd i (- 12 i)))",
    ] {
        let of = format!("(append [] (for-each [i (range 12)] {order}))");
        for key in ["x", "(- x)", "(id-of x)", "(B x)"] {
            for there in ["true", "(< x (+ 6 (mod t 5)))", "(or (< x 6) (= x t))"] {
                let program = |state: &str| {
                    let body = format!("(if (< x 6) {state} 0)");
                    let of = format!("(filter {of} (fn [x] {there}))");
                    let main = format!("(for-each [x {of} :key {key}] {body})");
                    format!("(defenum K (A) (B Int))\n{}", around(&main))
                };
                same(
                    &program("(let [n (+ (prev n 0) x)] n)"),
                    &program("(* x t)"),
                );
            }
        }
    }
}

/// EACH-14, EACH-18: an element that comes again begins anew, and what stands beside it goes on.
#[test]
fn an_element_that_comes_again_begins_anew() {
    for body in STATE {
        let alone = |k: usize| format!("(for-each [x [{k}]] {body})");
        for gone in ["odd", "(< (mod t 5) 2)", "(= t 6)", "(not (< t 9))"] {
            same(
                &around(&format!(
                    "(for-each [x (if {gone} [1] [1 2]) :key x] {body})"
                )),
                &around(&format!(
                    "(let [e {}] (append e (if {gone} [] (reset-when (entered?) {}))))",
                    alone(1),
                    alone(2)
                )),
            );
        }
    }
}

/// EACH-14, EACH-18: the bit of an element is true in the first tick of its state, for a new one
/// and for one that comes again.
#[test]
fn an_element_enters_as_its_state_begins() {
    for of in [
        "(if odd [1 2 3] [3 1])",
        "(append [] (range (mod t 5)))",
        "[t (+ t 1) 7]",
        "(if (< (mod t 5) 2) [] [2 1])",
    ] {
        let program = |body: &str| around(&format!("(for-each [x {of} :key x] {body})"));
        same(
            &program("(+ x (if (entered?) 100 0))"),
            &program("(let [n (+ (prev n 0) 1)] (+ x (if (= n 1) 100 0)))"),
        );
    }
}

/// EACH-13: a key reads the bit of the context around the `for-each`, as a name does that is bound
/// there.
#[test]
fn a_key_reads_the_bit_around_the_for_each() {
    for (key, bound) in [
        ("(if (entered?) x 1)", "(if e x 1)"),
        (
            "(let [g (fn [] (entered?))] (if (g) x 1))",
            "(let [g (fn [] e)] (if (g) x 1))",
        ),
        (
            "(count (filter [1 2] (fn [y] (if (entered?) (= x y) true))))",
            "(count (filter [1 2] (fn [y] (if e (= x y) true))))",
        ),
        ("(if (new x) x 1)", "(if e x 1)"),
    ] {
        for body in ["(prev x 0)", "(let [n (+ (prev n 0) 1)] n)"] {
            for around_it in [
                "BODY",
                "(if odd BODY [])",
                "(if odd (for-each [z [1 2]] BODY) [])",
                "(for-each [z (if odd [1 2] [2 3]) :key z] (if (< z 3) BODY []))",
                "(every-when (= (mod t 3) 1) BODY)",
                "(every-when odd (if (< (mod t 5) 2) BODY [9]))",
            ] {
                let each = |key: &str| format!("(for-each [x [1 2] :key {key}] {body})");
                let bound = format!("(let [e (entered?)] {})", each(bound));
                same(
                    &around(&around_it.replace("BODY", &each(key))),
                    &around(&around_it.replace("BODY", &bound)),
                );
            }
        }
    }
}

/// EACH-28: elements with one key have the state of their rank among them, so where all have the
/// same it is that of the index, and where another one with a key stands between two of them
/// nothing changes.
#[test]
fn elements_with_one_key_have_the_state_of_their_rank() {
    for body in STATE.iter().chain(CALLS) {
        let program = |of: &str, key: &str| {
            around(&format!("(for-each [x {of} :index i :key {key}] {body})"))
        };
        for of in [
            "(if odd [1 2 3] [4 5])",
            "(append [] (range t))",
            "[3 t (- t)]",
        ] {
            same(&program(of, "\"one\""), &program(of, "i"));
        }
        let pairs = |key: &str| program("(if odd [1 2 1 2] [1 1 2])", key);
        same(
            &pairs("x"),
            &pairs("(if odd (+ x (* 10 (if (< i 2) 0 1))) (if (= i 1) 11 x))"),
        );
    }
}

/// EACH-10: over several collections each binder has the element of its own one with the same
/// index, up to the end of the shortest, and with `:wrap` the further ones begin again.
#[test]
fn several_collections_go_side_by_side() {
    let body = "(let [n (+ (prev n 0) x)] (+ (* 100 n) (- y x)))";
    for (options, of_x, of_y, x, y) in [
        ("", "[1 2 3 4]", "[9 8]", "[1 2]", "[9 8]"),
        ("", "[1 2]", "[t 8 7]", "[1 2]", "[t 8]"),
        (
            " :wrap true",
            "[1 2 3 4 5]",
            "[9 t]",
            "[1 2 3 4 5]",
            "[9 t 9 t 9]",
        ),
        (" :wrap true", "[1 2]", "[9 8 7]", "[1 2]", "[9 8]"),
        (
            " :wrap true",
            "[1 2]",
            "(range 0)",
            "(range 0)",
            "(range 0)",
        ),
    ] {
        let sides = around(&format!("(for-each [x {of_x} y {of_y}{options}] {body})"));
        same(&sides, &around(&format!("(for-each [x {x} y {y}] {body})")));
        // As over one collection that holds where the other elements are.
        let other = format!("(fold 0 (bounded {y} (+ i 1)) (fn [a b] b))");
        same(
            &sides,
            &around(&format!(
                "(for-each [x {x} :index i] (let [y {other}] {body}))"
            )),
        );
    }
}

/// RESET-02: a `reset-when` around a `for-each` renews the state of each element, and one whose
/// condition always holds leaves none.
#[test]
fn a_reset_reaches_every_element() {
    for body in STATE {
        for when in ["false", "true", "(= (mod t 4) 0)"] {
            let program = |of: &str| around(&format!("(reset-when {when} {of})"));
            same(
                &program(&format!("(for-each [x [4 1 2]] {body})")),
                &program(&format!(
                    "(append (for-each [x [4]] {body})\n(for-each [x [1 2]] {body}))"
                )),
            );
        }
    }
}

/// IF-02, EVERY-02: elements in a branch that rests, or under an `every-when` that holds, keep
/// what they have.
#[test]
fn elements_rest_with_what_is_around_them() {
    for body in STATE {
        for around_it in ["(if odd # [0])", "(every-when odd #)"] {
            let program = |of: &str| around(&around_it.replace('#', of));
            same(
                &program(&format!("(for-each [x [4 1 2] :key x] {body})")),
                &program(&format!(
                    "(append (for-each [x [4 1] :key x] {body})\n(for-each [x [2]] {body}))"
                )),
            );
        }
    }
}

/// IF-02, PREV-03: a name in a branch has state only where the branch runs, whatever it stands for: a name
/// from outside as well as a value of its own.
#[test]
fn a_name_in_a_branch_has_the_state_of_its_branch() {
    for when in [
        "(= (mod v 3) 0)",
        "(= (mod x 2) (mod t 2))",
        "(< x (mod t 4))",
    ] {
        let program = |value: &str| {
            around(&format!(
                "(for-each [x (range 5)] (let [v (+ x t)] \
                 (+ (* 100 v) (if {when} (let [n {value}] (prev n -1)) 0))))"
            ))
        };
        same(&program("v"), &program("(+ v 0)"));
    }
}

/// EACH-02: one `for-each` in another computes each inner body with its outer element.
#[test]
fn one_in_another_has_the_state_of_both() {
    for body in STATE.iter().chain(CALLS) {
        let body = body.replace('x', "(+ x y)").replace("ma(+ x y)", "max");
        let inner =
            |x: &str| format!("(for-each [y (if odd [1 2] [2]) :key y] (let [x {x}] {body}))");
        same(
            &around(&format!("(for-each [x [3 1] :key x] {})", inner("x"))),
            &around(&format!("[{} {}]", inner("3"), inner("1"))),
        );
    }
}

/// EACH-03, COLL-17: over a pool a `for-each` computes what it does over the list of the filled
/// places, and what gives its elements back is that pool.
#[test]
fn over_a_pool_as_over_its_elements() {
    let pool = "(pool Int :capacity 5 :domain :cpu)";
    let changing = [
        "(append POOL [1 2])",
        "(filter (append POOL [1 2 3 4]) (fn [q] (not (= q 2))))",
        "(append (filter (append POOL [1 2 3 4]) (fn [q] (< 2 q))) [t])",
        "(if odd (append POOL [t 3]) POOL)",
    ];
    for of in changing.map(|p| p.replace("POOL", pool)) {
        same(&around(&of), &around(&format!("(for-each [x {of}] x)")));
        for body in PLAIN {
            same(
                &around(&format!("(append [] (for-each [x {of}] {body}))")),
                &around(&format!("(for-each [x (append [] {of})] {body})")),
            );
        }
    }
}

/// EACH-14, COLL-24: over a pool the state stands with the place for as long as its element does:
/// it is that of a key that no other element ever has.
#[test]
fn state_stands_with_the_place_of_an_element() {
    // Each tick brings an element that never was there, and some go.
    for held in [
        "(append (prev p POOL) [t])",
        "(append (filter (prev p POOL) (fn [q] (< (- t q) 3))) [t])",
        "(append (filter (prev p POOL) (fn [q] (not (= (mod (+ t q) 4) 0)))) [t (- t)])",
    ] {
        for ring in ["", " :overflow :ring"] {
            let pool = format!("(pool Int :capacity 6 :domain :cpu{ring})");
            let held = held.replace("POOL", &pool);
            // The hints of a cue do not follow a `fn` through a collection.
            let bodies = STATE.iter().chain(CALLS);
            for body in bodies.filter(|body| !body.contains("(every-when")) {
                same(
                    &around(&format!(
                        "(let [p {held}] (append [] (for-each [x p] {body})))"
                    )),
                    &around(&format!(
                        "(let [p {held}] (for-each [x (append [] p) :key x] {body}))"
                    )),
                );
            }
        }
    }
}

/// ADR-0053 sentence 5: a tick has a limit of lanes, also where few instances hold them.
#[test]
fn a_tick_has_a_limit_of_lanes() {
    let text = "(count (for-each [x (range 5000000)] (let [y (+ x 1)] (* y y))))";
    let Outcome::Stop { reason, .. } = answer(text, 1) else {
        panic!("it does not stop");
    };
    assert_eq!(reason, "more instances than the engine counts");
}

/// COLL-61, LET-15: what is no collection is none either where no element has a name, and ADR-0053 sentence 5:
/// the engine does not abort there.
#[test]
fn what_is_no_collection_has_no_elements() {
    for of in ["1", "true", "1.5", "(abs 1)", "(fn [x] x)"] {
        for text in [
            format!("(for-each [_ {of}] 1)"),
            format!("(let [a {of}] (for-each [_ a] 1))"),
            format!("(for-each [x [1 2] _ {of}] x)"),
        ] {
            let outcome = answer(&text, 1);
            assert!(
                !matches!(outcome, Outcome::Values { .. }),
                "{text}: {outcome:?}"
            );
        }
    }
}

/// COLL-56, INCR-18, INCR-20: a `fn` computes where it is called. What stands in one that nobody calls is no matter
/// for the hint at a `:key`, also in a `match` or an `xfade` that is not written as one, and in an operator with an
/// option.
#[test]
fn what_nobody_calls_changes_no_hint_at_a_key() {
    let hints = |text: &str| -> Vec<u32> {
        let findings = match answer(text, 2) {
            Outcome::Error { findings }
            | Outcome::Values { findings, .. }
            | Outcome::Stop { findings, .. } => findings,
        };
        let hints = findings.iter().filter(|of| of.code == "W-HINWEIS-01");
        hints.map(|of| of.line).collect()
    };
    let mut hinted = 0;
    for body in [
        "(let [f (fn [q] HOLE)] 1)",
        "(match x (fn [q] HOLE))",
        "(match x ((fn [q] HOLE) 1 2))",
        "(match x (_ (match x (fn [q] HOLE))))",
        "(xfade x (fn [q] HOLE))",
        "(xfade x :over (fn [q] HOLE) (_ 1))",
    ] {
        for option in ["", " :gpu"] {
            let program = |inside: &str| {
                format!(
                    "(defop other [(x Int)] -> Int (+ x 1))\n\
                     (defop of [(x Int)] -> Int{option} {})\n\
                     (for-each [x [1 2] :key x] (of x))",
                    body.replace("HOLE", inside)
                )
            };
            let plain = hints(&program("1"));
            hinted += plain.len();
            for inside in ["x", "(other x)", "(let [n (other 1)] (* n q))"] {
                assert_eq!(plain, hints(&program(inside)), "{}", program(inside));
            }
        }
    }
    assert!(hinted > 0);
}

/// GPU-59, EACH-14: what a `readback` starts with stays with its element as long as that stays, also where a hole leaves
/// open what it looks back at.
#[test]
fn a_start_value_over_a_hole_stays_with_its_element() {
    let lists = [
        "(if (< k 3) [1 7] [2 3 4])",
        "(if (= (mod k 3) 0) [] [2])",
        "(if (< (mod k 4) 2) [5] [5 6])",
        "(if (< k 4) [1 7] [7 2 1])",
    ];
    let bodies = [
        "?",
        "(for-each [d (range (mod k 3))] ?)",
        "(if (< e 3) ? k)",
    ];
    for (list, body) in lists.iter().flat_map(|of| bodies.map(|body| (of, body))) {
        for key in ["", " :key e"] {
            let with = |held: &str| {
                let body = body.replace('?', held);
                format!("(let [k (+ (prev k 0) 1)] (for-each [e {list}{key}] {body}))")
            };
            same(
                &with("(readback _ (- k))"),
                &with("(let [s (prev s (- k))] s)"),
            );
        }
    }
}
