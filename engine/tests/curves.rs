//! Relations between the answers to programs that read a curve: `points` and `length-of` (DATA-39, DATA-40;
//! AGENTS.md rule 30). What such a program gives is not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Tick, run};

const TICKS: usize = 5;

/// Vertices of each kind (DRAW-06), and a time that goes on from tick to tick.
const SCENE: &str = "
(defrecord Ecke (pos Vec2) (color Color))
(defrecord Punkt (width Float) (pos Vec3) (name String) (n Int))
(defop ecke [(x Float) (y Float)] -> Ecke (Ecke :pos (vec2 x y) :color (rgb x 0.5 0.25)))
(defop punkt [(b Float) (x Float) (y Float) (z Float) (n Int)] -> Punkt
  (Punkt :width b :pos (vec3 x y z) :name \"a\" :n n))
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

/// Whether two expressions give the same in each tick. Their findings may differ: one goes over more collections
/// than the other (INCR-17).
fn alike(one: &str, other: &str) {
    assert_eq!(ticks(one), ticks(other), "{one}\n{other}");
}

/// The four vertices of a piece, some of which move.
const PIECES: &[[&str; 4]] = &[
    [
        "(vec2 0.0 0.0)",
        "(vec2 0.1 zeit)",
        "(vec2 zeit 0.7)",
        "(vec2 1.3 0.0)",
    ],
    [
        "(vec3 -0.4 zeit 0.0)",
        "(vec3 0.0 1.1 3.0)",
        "(vec3 zeit 0.3 0.2)",
        "(vec3 0.9 0.1 (* zeit zeit))",
    ],
    [
        "(ecke 0.0 0.3)",
        "(ecke zeit 0.7)",
        "(ecke 0.6 zeit)",
        "(ecke 1.7 0.1)",
    ],
    [
        "(punkt 0.1 0.0 0.3 zeit 1)",
        "(punkt zeit 0.0 0.3 0.6 2)",
        "(punkt 0.3 zeit 0.3 0.6 3)",
        "(punkt 0.7 1.1 1.3 0.6 4)",
    ],
];

/// Lists of vertices: a piece, two that are one curve, one with vertices behind the last piece (DRAW-11), without a
/// full one, of another length from tick to tick, and none.
fn lists() -> Vec<String> {
    let mut lists = Vec::new();
    for [a, b, c, d] in PIECES {
        lists.extend([
            format!("[{a} {b} {c} {d}]"),
            format!("[{a} {b} {c} {d} {c} {a} {b}]"),
            format!("[{a} {b} {c} {d} {b} {c}]"),
            format!("[{b} {c} {d}]"),
            format!("(take [{a} {b} {c} {d} {a} {c} {b} {d}] (* 2 k))"),
            format!("(take [{a}] 0)"),
        ]);
    }
    lists
}

/// A curve has the vertices that it was made of, in their order (DATA-39), and is made of those again.
#[test]
fn a_curve_has_the_vertices_it_was_made_of() {
    for list in lists() {
        alike(&format!("(points (curve {list}))"), &list);
        for curve in [
            format!("(curve {list})"),
            format!("(fit-curve {list} :tolerance 0.05)"),
        ] {
            alike(&format!("(curve (points {curve}))"), &curve);
        }
    }
}

/// The length is the sum of the lengths of the straight pieces between the points at t = 0, 1/16, …, 1 (DATA-40,
/// DRAW-09, DRAW-15), here as a program adds them.
#[test]
fn the_length_is_that_of_the_straight_pieces() {
    for (n, [a, b, c, d]) in PIECES.iter().enumerate() {
        let place = |vertex: &str| match n {
            0 | 1 => vertex.to_string(),
            _ => format!("(let [v {vertex}] v.pos)"),
        };
        let [pa, pb, pc, pd] = [a, b, c, d].map(|vertex| place(vertex));
        let added = format!(
            "(let [ort (fn [j] (let [t  (/ (float j) 16.0)
                                     m  (- 1.0 t)
                                     mm (* m m)
                                     tt (* t t)]
                         (+ (+ (+ (* {pa} (* mm m)) (* {pb} (* (* 3.0 mm) t)))
                               (* {pc} (* (* 3.0 m) tt)))
                            (* {pd} (* tt t)))))]
               (fold 0.0 (range 16) (fn [l j] (+ l (length (- (ort (+ j 1)) (ort j)))))))"
        );
        alike(&format!("(length-of (curve [{a} {b} {c} {d}]))"), &added);
    }
}

/// What does not belong to a full piece has no length (DRAW-11).
#[test]
fn only_full_pieces_are_measured() {
    for [a, b, c, d] in PIECES {
        let length = |vertices: &str| format!("(length-of (curve [{vertices}]))");
        let whole = length(&format!("{a} {b} {c} {d}"));
        alike(&whole, &length(&format!("{a} {b} {c} {d} {c}")));
        alike(&whole, &length(&format!("{a} {b} {c} {d} {c} {a}")));
        let nothing = format!("(length-of (curve (take [{a}] 0)))");
        alike(&nothing, &length(a));
        alike(&nothing, &length(&format!("{a} {b} {c}")));
    }
}

/// Each of several curves has its own vertices and its own length.
#[test]
fn each_curve_has_its_own() {
    for of in lists().chunks(6) {
        for head in ["points", "length-of"] {
            let curves: Vec<String> = of.iter().map(|list| format!("(curve {list})")).collect();
            let alone: Vec<String> = curves.iter().map(|c| format!("({head} {c})")).collect();
            alike(
                &format!("(for-each [c [{}]] ({head} c))", curves.join(" ")),
                &format!("[{}]", alone.join(" ")),
            );
            // Not all lanes read their curve at the same place.
            let every_other: Vec<&str> = (0..6)
                .map(|n| if n % 2 == 0 { &alone[n] } else { &alone[0] }.as_str())
                .collect();
            alike(
                &format!(
                    "(for-each [c [{}] n (range 6)] (if (= (mod n 2) 0) ({head} c) ({head} {})))",
                    curves.join(" "),
                    curves[0]
                ),
                &format!("[{}]", every_other.join(" ")),
            );
        }
    }
}

fn stop(expression: &str) -> String {
    match answer(expression) {
        Outcome::Stop { reason, .. } => reason,
        other => panic!("no stop at {expression}: {other:?}"),
    }
}

/// FIND-03: an unknown name as an argument is like a hole, and what the function gives has its type all the same
/// (CURVE-01), so the place around the call says what it says beside a curve.
#[test]
fn a_call_beside_an_unknown_name_has_its_type() {
    let findings = |expression: &str| match answer(expression) {
        Outcome::Error { findings } => findings,
        other => panic!("{expression}: {other:?}"),
    };
    for head in ["points", "length-of"] {
        for around in ["(count CALL)", "(+ 1 CALL)", "(+ 1.0 CALL)", "(not CALL)"] {
            let with = |call: &str| findings(&around.replace("CALL", call));
            let of_a_curve = with(&format!("({head} (curve [(vec2 0.0 1.0)]) 1)"));
            assert_eq!(
                with(&format!("({head} nobody 1)")),
                of_a_curve,
                "{head}: {around}"
            );
        }
    }
}

/// A way between Floats can be infinitely long. Of what a vertex has beside its place no number is too large (DRAW-12).
#[test]
fn a_way_can_leave_the_floats() {
    let large = format!("3{}.0", "0".repeat(38));
    let length = |width: &str, x: &str| {
        let [one, other] = ["0.0", x].map(|x| format!("(punkt {width} {x} 0.0 0.0 1)"));
        format!("(length-of (curve [{one} {one} {other} {other}]))")
    };
    alike(&length("1.0", &large), "(/ 1.0 0.0)");
    alike(&length(&large, "1.0"), &length("zeit", "1.0"));
}

/// ADR-0053 sentence 5: a program stops at a limit of the engine before it takes more time than somebody waits.
#[test]
fn long_curves_have_a_limit() {
    let curve = "(curve (for-each [j (range 30000)] (vec3 (float j) 0.0 zeit)))";
    assert_eq!(
        stop(&format!(
            "(let [c {curve}] (for-each [j (range 30000)] (length-of c)))"
        )),
        "more steps than the engine counts"
    );
}
