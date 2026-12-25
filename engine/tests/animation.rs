//! Relations between the answers to programs with animations (`81-animation`; AGENTS.md rule 30). What such a program
//! gives is not stated here; the comparison with the model judges that.

use fugator::{Finding, Outcome, Program, Recording, Size, Tick, run};

const TICKS: usize = 5;

/// Keys of two kinds (ANIM-03), and a time that goes on from tick to tick.
const SCENE: &str = "
(defrecord Wert (t Duration) (v Float))
(defrecord Lage (n Int) (pos Vec3) (t Duration) (color Color) (breit Float))
(defop wert [(t Float) (v Float)] -> Wert (Wert :t (seconds t) :v v))
(defop lage [(t Float) (x Float) (n Int)] -> Lage
  (Lage :n n :pos (vec3 x 0.5 (* x x)) :t (seconds t) :color (rgb x 0.5 0.25) :breit (- 1.0 x)))
(let [k    (+ (prev k 0) 1)
      zeit (* 0.3 (float k))]
";

fn answer(expression: &str) -> Outcome {
    let text = format!("{SCENE}  {expression})");
    let program = Program {
        text: &text,
        size: Size::Of(3, 2),
    };
    run(&program, &Recording::ticks(TICKS))
}

fn ticks(expression: &str) -> Vec<Tick> {
    match answer(expression) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{expression}: {other:?}"),
    }
}

/// Whether two expressions give the same in each tick.
fn alike(one: &str, other: &str) {
    assert_eq!(ticks(one), ticks(other), "{one}\n{other}");
}

fn stop(expression: &str) -> String {
    match answer(expression) {
        Outcome::Stop { reason, .. } => reason,
        _ => panic!("no stop at {expression}"),
    }
}

/// Two pieces of each kind of key, and keys behind the last piece (ANIM-14). The handles have times that say
/// nothing (ANIM-09).
const KEYS: &[[&str; 9]] = &[
    [
        "(wert 0.0 0.25)",
        "(wert 7.0 zeit)",
        "(wert -1.0 0.7)",
        "(wert 0.75 0.9)",
        "(wert 0.0 0.1)",
        "(wert 0.0 (* zeit zeit))",
        "(wert 1.25 0.3)",
        "(wert 2.0 9.0)",
        "(wert 3.0 9.0)",
    ],
    [
        "(lage 0.0 0.3 1)",
        "(lage 0.0 zeit 2)",
        "(lage 9.0 0.6 3)",
        "(lage 0.75 0.1 4)",
        "(lage 0.0 0.9 5)",
        "(lage 0.0 zeit 6)",
        "(lage 1.25 0.2 7)",
        "(lage 2.0 0.9 8)",
        "(lage 3.0 0.9 9)",
    ],
];

fn anim(keys: &[&str]) -> String {
    format!("(anim [{}])", keys.join(" "))
}

/// Times before, in, between and after the pieces, and one that goes on.
const TIMES: &[&str] = &["-1.0", "0.0", "0.3", "0.75", "1.1", "1.25", "2.5", "zeit"];

/// Whichever piece holds, the others say nothing, and neither does a key behind the last piece (ANIM-08, ANIM-12,
/// ANIM-14).
#[test]
fn one_piece_gives_the_key() {
    for keys in KEYS {
        for x in TIMES {
            let at = |keys: &[&str]| format!("(anim-at {} (seconds {x}))", anim(keys));
            let whole = at(&keys[..7]);
            alike(&at(&keys[..8]), &whole);
            alike(&at(keys), &whole);
            let parts = format!(
                "(if (< (seconds {x}) (seconds 0.75)) {} {})",
                at(&keys[..4]),
                at(&keys[3..7])
            );
            alike(&whole, &parts);
        }
    }
}

/// The first of the pieces that hold a time (ANIM-08): one put before the others hides them where it lies.
#[test]
fn the_first_piece_wins() {
    for keys in KEYS {
        let [a, b, c, d, e, f, g, ..] = keys;
        for x in TIMES {
            let at = |keys: &[&str]| format!("(anim-at {} (seconds {x}))", anim(keys));
            // From d back to a, which holds no time, and then the first piece again, with other handles.
            let twice = at(&[a, b, c, d, b, c, a, e, f, d]);
            alike(&twice, &at(&[a, b, c, d]));
            let shifted = at(&[a, a, a, a, b, c, d, e, f, g]);
            alike(&shifted, &at(&[a, b, c, d, e, f, g]));
        }
    }
}

/// Each field goes along the piece as a program computes it from the four keys (ANIM-10), and the others are those of
/// its first one (ANIM-11); the time of the key is that which was asked for.
#[test]
fn a_key_goes_along_the_curve() {
    let [a, b, c, d, ..] = KEYS[1];
    for x in ["0.0", "0.1", "0.3", "0.7"] {
        // 0.75 s is a power of two times three: the share is exact in the program too.
        let u = format!("(/ (seconds (seconds {x})) 0.75)");
        let mixed = |field: &str| {
            format!(
                "(let [a {a} b {b} c {c} d {d} u {u} m (- 1.0 u) mm (* m m) uu (* u u)]
                   (+ (+ (+ (* a.{field} (* mm m)) (* b.{field} (* (* 3.0 mm) u)))
                         (* c.{field} (* (* 3.0 m) uu)))
                      (* d.{field} (* uu u))))"
            )
        };
        let of = |field: &str| {
            format!(
                "(match (anim-at {} (seconds {x})) ((Some s) (Some s.{field})) (_ (None)))",
                anim(&[a, b, c, d])
            )
        };
        for field in ["pos", "breit"] {
            alike(&of(field), &format!("(Some {})", mixed(field)));
        }
        alike(&of("n"), "(Some 1)");
        alike(&of("t"), &format!("(Some (seconds {x}))"));
    }
}

/// One key alone, or with one or two behind it, holds at each time, and no key gives none (ANIM-07, ANIM-13, ANIM-14).
#[test]
fn less_than_a_piece_holds() {
    for keys in KEYS {
        for x in TIMES {
            let at = |list: &str| format!("(anim-at (anim {list}) (seconds {x}))");
            let alone = at(&format!("[{}]", keys[0]));
            for count in [2, 3] {
                alike(&at(&format!("[{}]", keys[..count].join(" "))), &alone);
            }
            let none = at(&format!("(take [{}] 0)", keys[0]));
            alike(&format!("(match {none} ((Some s) 1) (_ 2))"), "2");
        }
    }
}

/// Animations of several lanes, some without a key, some in a piece and some beside it, do not see each other.
#[test]
fn each_lane_has_its_own_animation() {
    for keys in KEYS {
        let anims: Vec<String> = [0, 1, 4, 7, 9]
            .iter()
            .map(|&count| format!("(anim (take [{}] {count}))", keys.join(" ")))
            .collect();
        let times = ["2.0", "0.1", "zeit", "0.8", "-1.0"].map(|x| format!("(seconds {x})"));
        let alone = anims.iter();
        let alone = alone.map(|anim| format!("(anim-at {anim} (seconds zeit))"));
        let alone: Vec<String> = alone.collect();
        alike(
            &format!(
                "(for-each [a [{}]] (anim-at a (seconds zeit)))",
                anims.join(" ")
            ),
            &format!("[{}]", alone.join(" ")),
        );
        // Not all lanes read their animation at the same place, and each at a time of its own.
        for other in &anims {
            let lanes = format!(
                "(for-each [a [{}] x [{}]] (if (= x (seconds 0.1)) (anim-at {other} x) (anim-at a x)))",
                anims.join(" "),
                times.join(" ")
            );
            let alone = anims
                .iter()
                .zip(&times)
                .enumerate()
                .map(|(lane, (anim, x))| {
                    let anim = if lane == 1 { other } else { anim };
                    format!("(anim-at {anim} {x})")
                });
            let alone: Vec<String> = alone.collect();
            alike(&lanes, &format!("[{}]", alone.join(" ")));
        }
    }
}

/// The recording of a movement: with room for each key one piece, without any a piece between each two (ANIM-16,
/// ANIM-21), and at the time of each anchor its key again. Keys that do not go on in time say nothing (ANIM-17).
#[test]
fn a_fit_goes_through_its_anchors() {
    let recorded = "(for-each [j (range 9)] (wert (* 0.25 (float j)) (sin (* zeit (float j)))))";
    let doubled = "(flatten (for-each [j (range 9)]
                      [(wert (* 0.25 (float j)) (sin (* zeit (float j)))) (wert (* 0.125 (float j)) 7.0)]))";
    for tolerance in ["-1.0", "0.0", "0.05", "zeit", "1000.0"] {
        let fit = |list: &str| format!("(fit-anim {list} :tolerance {tolerance})");
        alike(&fit(doubled), &fit(recorded));
    }
    let at = |tolerance: &str, x: &str| {
        format!(
            "(match (anim-at (fit-anim {recorded} :tolerance {tolerance}) (seconds {x})) ((Some s) s.v) (_ -1.0))"
        )
    };
    for j in 0..9 {
        let x = format!("(* 0.25 (float {j}))");
        alike(&at("-1.0", &x), &format!("(sin (* zeit (float {j})))"));
    }
    for tolerance in ["-1.0", "0.05", "1000.0"] {
        alike(&at(tolerance, "-3.0"), "(sin (* zeit 0.0))");
        alike(&at(tolerance, "9.0"), "(sin (* zeit 8.0))");
    }
}

/// The findings of an expression, which stands on line 9 and after.
fn findings(expression: &str) -> Vec<Finding> {
    match answer(expression) {
        Outcome::Error { findings } => findings,
        other => panic!("{expression}: {other:?}"),
    }
}

/// FIND-03: an unknown name as an argument is like a hole. What a wrong call gives has the type of its keys, and so the
/// place around it says nothing.
#[test]
fn a_wrong_call_beside_an_unknown_name_is_like_a_hole() {
    for around in [
        "(count CALL)",
        "(+ 1 CALL)",
        "(not CALL)",
        "(or-else CALL 1)",
    ] {
        let with = |call: &str| findings(&around.replace("CALL", call));
        for call in ["(anim nobody 1)", "(anim-at nobody)", "(fit-anim nobody 1)"] {
            assert_eq!(with(call), findings(call), "{call}: {around}");
        }
    }
}

/// A number along a piece can leave the Floats, and one that is not asked for does not (LET-10).
#[test]
fn a_key_can_leave_the_floats() {
    let large = format!("3{}.0", "0".repeat(38));
    let keys = format!(
        "[(wert 0.0 {large}) (wert 0.0 {large}) (wert 0.0 {large}) (wert 1.0 (- 0.0 {large}))]"
    );
    let fit = format!("(fit-anim {keys} :tolerance 0.1)");
    assert_eq!(
        stop(&format!("(anim-at {fit} (seconds 0.0))")),
        "non-finite"
    );
    alike(
        &format!("(let [a {fit}] (if (< k 9) 1 (match (anim-at a (seconds 0.0)) (_ 2))))"),
        "1",
    );
}

/// ADR-0053 sentence 5: a program stops at a limit of the engine before it takes more time than somebody waits.
#[test]
fn long_animations_have_a_limit() {
    let keys = |count: usize| {
        format!("(for-each [j (range {count})] (wert (float j) (float (mod (* j 7) 5))))")
    };
    for expression in [
        format!(
            "(let [a (anim {})] (for-each [j (range 70000)] (anim-at a (seconds 0.0))))",
            keys(200_000)
        ),
        format!("(fit-anim {} :tolerance 0.001)", keys(70000)),
        // Fewer keys, but with eight numbers each.
        "(fit-anim (for-each [j (range 25000)] (lage (float j) 0.5 j)) :tolerance 0.001)"
            .to_string(),
    ] {
        assert_eq!(stop(&expression), "more steps than the engine counts");
    }
}
