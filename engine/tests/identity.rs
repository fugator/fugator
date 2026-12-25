//! Relations between ids, hashes and random numbers (AGENTS.md rule 30). Which bits they have is
//! not stated here; the comparison with the model judges that.

use std::collections::HashSet;

use fugator::{Outcome, Program, Recording, Texels, Tick, Value, run};

const TICKS: usize = 9;

fn ticks(text: &str) -> Vec<Tick> {
    match run(&Program::new(text), &Recording::ticks(TICKS)) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{text}: {other:?}"),
    }
}

fn values(text: &str) -> Vec<Value> {
    ticks(text).into_iter().filter_map(|t| t.value).collect()
}

/// Arguments that are no two alike.
const PARTS: &[&str] = &[
    "0", "1", "-1", "0.5", "true", "false", ":a", ":b", "\"a\"", "\"b\"", "\"\"", "0 0", "0 1",
    "1 0",
];

fn all_apart(values: &[Value]) {
    for (k, a) in values.iter().enumerate() {
        for b in &values[k + 1..] {
            assert_ne!(a, b, "{values:?}");
        }
    }
}

/// ID-04, RAND-05: `id-of`, `hash` and `hash-float` give by their arguments alone: the same in each
/// tick, at each place and in each island.
#[test]
fn what_hangs_on_arguments_is_the_same_everywhere() {
    for of in ["id-of", "hash", "hash-float"] {
        for part in PARTS {
            let call = format!("({of} {part})");
            let alone = values(&call);
            assert_eq!(alone.iter().filter(|v| **v == alone[0]).count(), TICKS);
            for other in [
                format!("(let [x {call} y {call}] (if (= x y) x {call}))"),
                format!("(let [f (fn [] {call})] (f))"),
                format!("(let [f (fn [x] x)] (f {call}))"),
                format!("(if (entered?) {call} {call})"),
            ] {
                assert_eq!(values(&other), alone, "{other}");
            }
        }
    }
}

/// ID-04, ID-05: other arguments give another id, and `new-id` gives none that `id-of` gives.
#[test]
fn other_arguments_give_other_ids() {
    let mut ids: Vec<Value> = PARTS
        .iter()
        .map(|part| values(&format!("(id-of {part})")).remove(0))
        .collect();
    ids.extend(values("(new-id)"));
    ids.extend(values("(new-id 1)"));
    all_apart(&ids);
}

/// ID-03: two ids of `new-id` are alike only where place, tick and salt are.
#[test]
fn new_ids_are_new() {
    for same in ["(let [a (new-id)] (= a a))", "(let [a (new-id 1)] (= a a))"] {
        assert_eq!(values(same), values("true"));
    }
    for other in [
        "(= (new-id) (new-id))",
        "(= (new-id 1) (new-id 1))",
        "(let [a (new-id) b (new-id)] (= a b))",
        "(let [a (new-id 1)] (= a (new-id 2)))",
        "(let [a (new-id)] (= a (prev a (id-of 0))))",
        "(defop f [] -> Id (new-id)) (= (f) (f))",
    ] {
        assert_eq!(values(other), values("false"), "{other}");
    }
}

/// ID-03, EACH-29: each element of a `for-each` makes its own ids, with a key and without one, also where two have the
/// same key, where one stands in another and where an operator or a function makes them.
#[test]
fn each_element_makes_its_own_ids() {
    let made = [
        "(for-each [x xs] (new-id))",
        "(for-each [x xs :key x] (new-id))",
        "(for-each [x xs :key x] (let [n (+ (prev n 0) 1)] (new-id)))",
        "(for-each [x xs] (new-id 7))",
        "(for-each [x xs] (one x))",
        "(for-each [x xs] (let [f (fn [] (new-id))] (f)))",
        "(flatten (for-each [y [1 1]] (for-each [x xs :key x] (new-id))))",
        "(flatten (for-each [y [1 1] :key y] (some xs)))",
    ];
    for ids in made {
        let count = values(&format!(
            "(defop one [(x Int)] -> Id (new-id))
             (defop some [(xs (List Int))] -> (List Id) (for-each [x xs] (new-id)))
             (let [xs [3 1 3] ids {ids}]
               (= (count ids) (sum (for-each [a ids] (count (filter ids (fn [b] (= a b))))))))"
        ));
        assert_eq!(count, vec![Value::Bool(true); TICKS], "{ids}");
    }
}

/// ID-03, EACH-29: an id that an element makes whose key is the id of the tick before is a new one, and equal to
/// itself. It does not hold the ids before it: what it costs would grow from tick to tick, here twofold where one
/// `for-each` stands in the other, and to drop a long chain needs more stack than there is.
#[test]
fn an_id_does_not_hold_the_ones_before() {
    for (ids, count) in [
        ("(for-each [a o :key a] (new-id))", 20_000),
        (
            "(flatten (for-each [a o :key a] (for-each [b o :key b] (new-id))))",
            2_000,
        ),
    ] {
        let text = format!(
            "(let [o (prev ids [(id-of 1)]) ids {ids} id (first ids)]
               (and (= id id) (if (= id (first o)) false true) (= (count ids) 1)))"
        );
        let Outcome::Values { ticks, .. } = run(&Program::new(&text), &Recording::ticks(count))
        else {
            panic!("{text}");
        };
        assert_eq!(ticks.len(), count);
        let holds = |tick: &Tick| tick.value == Some(Value::Bool(true));
        assert!(ticks.iter().all(holds), "{ids}");
    }
}

/// RAND-01, RAND-05: a random number and that of a hash lie from 0 to below 1.
#[test]
fn random_numbers_stay_in_their_bounds() {
    let mut seen = HashSet::new();
    for part in PARTS {
        for call in [
            format!("(random {part})"),
            format!("(hash-float {part})"),
            format!("(let [a (random) b (random {part})] (if (< a b) a b))"),
        ] {
            for value in values(&call) {
                let Value::Float(x) = value else {
                    panic!("{call}: {value:?}")
                };
                assert!((0.0..1.0).contains(&x), "{call}: {x}");
                seen.insert(x.to_bits());
            }
        }
    }
    assert!(seen.len() > 100, "{}", seen.len());
}

/// RAND-01, RAND-02, RAND-03: a random number hangs on its place, its tick and its salt, not on
/// what stands beside it, and a run gives it again.
#[test]
fn a_random_number_hangs_on_its_place() {
    let alone = values("(let [a (random)] a)");
    all_apart(&alone);
    for other in [
        "(let [a (random)] a)",
        "(let [b 1 a (random)] a)",
        "(let [b (random) a (random)] a)",
        "(let [a (random) b (random 3)] a)",
        "(send 1 -> p) (let [a (random)] a)",
        "(defisland i :tick 120 :out [(n Float :init 0.0)] (send (random) -> n)) (let [a (random)] a)",
    ] {
        assert_eq!(values(other), alone, "{other}");
    }
    for other in ["(let [b (random)] b)", "(let [a (random 1)] a)"] {
        assert_ne!(values(other), alone, "{other}");
    }
}

/// RAND-09: the branch of an `xfade` is no part of the place, so that two calls in two of them are as two beside each
/// other; that of a `match` is.
#[test]
fn a_random_number_does_not_hang_on_the_branch_of_an_xfade() {
    let of = |form: &str, case: &str| {
        let branches = "((One) (random)) ((Two) (random))";
        values(&format!(
            "(defenum Of (One) (Two)) (let [a ({form} ({case}) {branches})] a)"
        ))
    };
    let first = values("(let [a (+ (random) (* 0.0 (random)))] a)");
    let second = values("(let [a (+ (* 0.0 (random)) (random))] a)");
    assert_eq!(of("xfade", "One"), first);
    assert_eq!(of("xfade", "Two"), second);
    assert_ne!(of("match", "One"), of("xfade", "One"));
}

/// RAND-02, RAND-04: every texel has a call of its own to a `random` in a delegate, and texels with the
/// same salt have the same number: also through an operator, and whichever name the salt has.
#[test]
fn a_random_number_of_a_texel_hangs_on_its_salt() {
    let raster = |body: &str| {
        let defop = "(defop drawn [(k Int)] -> Float (random k 7))";
        values(&format!("{defop} (generate (vox 3 2 1) (fn [p] {body}))"))
    };
    for body in [
        "(random p.px.y)",
        "(random 7 p.px.y :word)",
        "(drawn p.px.y)",
    ] {
        let all = raster(body);
        for value in &all {
            let Value::Raster {
                texels: Texels::Float(texels),
                ..
            } = value
            else {
                panic!("{body}: {value:?}");
            };
            let (first, second) = texels.split_at(3);
            assert!(first.iter().all(|x| *x == first[0]), "{body}: {texels:?}");
            assert!(second.iter().all(|x| *x == second[0]), "{body}: {texels:?}");
            assert_ne!(first[0], second[0], "{body}");
        }
        all_apart(&all);
        let named = format!("(let [row p.px.y] {})", body.replace("p.px.y", "row"));
        assert_eq!(raster(&named), all, "{body}");
    }
}

/// RAND-08: whether a salt reads the place of the texel does not hang on the names between them, however
/// often these are read.
#[test]
fn a_name_for_the_place_is_the_place() {
    let answer = |body: &str| {
        let text = format!("(generate (vox 2 1 1) (fn [p] {body}))");
        run(&Program::new(&text), &Recording::ticks(2))
    };
    let doubled = |first: &str| {
        let names = (1..60).map(|k| format!(" a{k} (+ a{0} a{0})", k - 1));
        format!(
            "(let [a0 {first}{}] (random a59))",
            names.collect::<String>()
        )
    };
    let findings = |body: &str| match answer(body) {
        Outcome::Error { findings } => findings.iter().map(|of| of.code.to_string()).collect(),
        Outcome::Values { .. } => Vec::new(),
        other => panic!("{body}: {other:?}"),
    };
    let without = findings("(random 1)");
    assert!(!without.is_empty());
    for body in [
        "(random)",
        "(let [k 1] (random k))",
        "(let [q p.px.x] (random 1))",
        "(+ p.uvw.x (random 1 2.0))",
        &doubled("1"),
    ] {
        assert_eq!(findings(body), without, "{body}");
    }
    let with = findings("(random p.px.x)");
    assert_ne!(with, without);
    for body in [
        "(let [k p.px.x] (random k))",
        "(let [q p.px] (random q.x))",
        "(let [a 1 b (+ a p.px.x) c b] (random 1 c))",
        "(random (if (< p.uvw.x 0.5) 1 2))",
        &doubled("p.px.x"),
    ] {
        assert_eq!(findings(body), with, "{body}");
    }
}

/// LIB-58: a `StrokeId` stands where an `Id` stands, and a type of the program can have its name (MOD-30).
#[test]
fn a_stroke_id_is_a_type_like_an_id() {
    let of = |program: &str, name: &str| values(&program.replace("NAME", name));
    for program in [
        "(defrecord S (id NAME) (n Int)) (derive Eq S) (= (first (list S)) (None))",
        "(let [xs (prev xs (list NAME))] (count (distinct xs)))",
        "(defenum K (A (id NAME)) (B)) (for-each [k [(B)] :key k] 1)",
        "(count (pool NAME :capacity 2 :domain :cpu))",
    ] {
        assert_eq!(of(program, "StrokeId"), of(program, "Id"), "{program}");
    }
    let own = "(defrecord NAME (n Int)) (defop n [(of NAME)] -> Int of.n) (n (NAME :n 3))";
    assert_eq!(of(own, "StrokeId"), of(own, "Own"));
}

/// RAND-02, ID-03: each call of an operator that calls itself has places of its own, so that two of them make neither
/// one number nor one id. Where the engine stops instead, it gives nothing wrong.
#[test]
fn each_depth_of_a_recursion_is_a_place() {
    for (of, call) in [("Float", "(random)"), ("Id", "(new-id)")] {
        for calls in ["(f (- n 1))", "(g (- n 1))"] {
            let text = format!(
                "(defop f [(n Int)] -> (List {of}) (if (< n 1) (list {of}) (append [{call}] {calls})))
                 (defop g [(n Int)] -> (List {of}) (f n))
                 (let [all (f 2)] (= (first all) (last all)))"
            );
            match run(&Program::new(&text), &Recording::ticks(TICKS)) {
                Outcome::Values { ticks, .. } => {
                    let values = ticks.iter().map(|tick| &tick.value);
                    values.for_each(|v| assert_eq!(v, &Some(Value::Bool(false)), "{text}"));
                }
                other => assert!(matches!(other, Outcome::Stop { .. }), "{text}: {other:?}"),
            }
        }
    }
}
