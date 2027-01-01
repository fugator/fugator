//! The nodes for figures that come with Fugator (`package/nodes/figure-move.fuga`), over the wooden puppet that one of them
//! gives. What they give is not stated here (AGENTS.md rule 30), only what their comments promise: that a figure stays in one
//! piece however it is moved, and comes to where it is pulled.

use std::path::Path;

use fugator::files::{Root, gathered};
use fugator::picture::Picture;
use fugator::project::File;
use fugator::{Outcome, Program, Recording, Size, Value, run};

/// What the programs here have in common: the puppet, how it rests, and what is asked of a posture that has been put into
/// space, joint by joint: how long the bone above it is, and how far it lies from where it lies in another posture. Then the
/// same figure in another size, and a triangle that hangs on one joint, by one of its weights or by all four.
const SAID: &str = "(use figure.move)
(defop bones [(m Model) (w (List Pose))] -> (List Float)
  (for-each [i (range (count w))]
    (match (at m.joints i)
      ((None) 0.0)
      ((Some j) (let [a (or-else (at w i) (pose)) b (or-else (at w j.parent) a)] (length (- a.pos b.pos)))))))
(defop apart [(w (List Pose)) (v (List Pose))] -> (List Float)
  (for-each [i (range (count w))]
    (let [a (or-else (at w i) (pose)) b (or-else (at v i) (pose))] (length (- a.pos b.pos)))))
(defop grown [(m Model) (k Float)] -> Model
  (let [l (with m :joints (for-each [j m.joints] (let [r j.rest] (with j :rest (with r :pos (* k r.pos))))))]
    (with l :parts (for-each [p m.parts]
      (with p :bind (for-each [w (stand (list Pose) l)] (compose (invert w) (pose :scale k))))))))
(defop triangle [(joint Int) (by-all Bool)] -> (Mesh Corner)
  (mesh (for-each [at [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)]]
    (Corner :pos (vec3 at.x at.y 0.0) :normal (vec3 0.6 0.0 0.8) :uv at :j0 joint :j1 joint :j2 joint :j3 joint
            :w0 (if by-all 0.4 1.0) :w1 (if by-all 0.3 0.0) :w2 (if by-all 0.2 0.0) :w3 (if by-all 0.1 0.0)))))
(defop flag [(before Int) (by-all Bool) (color Color) (images (List (Texture Color)))] -> Model
  (Model :joints (for-each [i (range (+ before 1))] (Joint :name \"pole\" :parent -1 :rest (pose :pos (vec3 0.0 1.0 0.0))))
         :motions (list Motion) :images images
         :parts [(Part :mesh (triangle before by-all) :color color :image (- (count images) 1)
                       :bind (for-each [i (range (+ before 1))] (if (= i before) (pose :pos (vec3 0.1 0.0 0.0)) (pose))))]))
(let [m (puppet (rgb 0.8 0.4 0.2)) still (rest m) raised (bend still m \"arm-l\" :z 0.2)
      at-rest (fn [f] (show-figure (stand (rest f) f) f))]\n  ";

/// What this gives over the names of [`SAID`].
fn value(call: &str) -> Value {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("package/nodes/figure-move.fuga");
    let file = File {
        name: "show".to_string(),
        text: format!("{SAID}{call})"),
    };
    let project = gathered(Root::Text(file), &[folder], None, None).unwrap();
    let program = Program {
        text: project.text(),
        size: Size::Of(48, 27),
    };
    let outcome = run(&program, &Recording::ticks(1));
    let Outcome::Values { ticks, findings } = &outcome else {
        panic!("{call}: {outcome:?}");
    };
    assert!(findings.is_empty(), "{call}: {findings:?}");
    ticks[0].value.clone().unwrap()
}

/// A list of numbers.
fn numbers(call: &str) -> Vec<f64> {
    let Value::List(items) = value(call) else {
        panic!("{call} is no list");
    };
    let number = |of: &Value| match of {
        Value::Float(number) => f64::from(*number),
        _ => panic!("{call} holds {of:?}"),
    };
    let numbers: Vec<f64> = items.iter().map(number).collect();
    assert!(!numbers.is_empty(), "{call}");
    numbers
}

/// The light of a picture, all channels one after another.
fn light(call: &str) -> Vec<f32> {
    Picture::of(&value(call)).unwrap().light().concat()
}

fn assert_near(what: &str, one: &[f64], other: &[f64], within: f64) {
    assert_eq!(one.len(), other.len(), "{what}");
    for (joint, (a, b)) in one.iter().zip(other).enumerate() {
        assert!(
            (a - b).abs() <= within,
            "{what}: joint {joint}, {a} beside {b}"
        );
    }
}

/// Whatever the three grips do, no bone gets longer or shorter. The same holds for a joint pulled to where it cannot reach.
#[test]
fn a_figure_stays_in_one_piece() {
    let before = numbers("(bones m (stand still m))");
    let mut moved = vec![
        "(stand (pull still m \"mixamorig:LeftHand\" (vec3 9.0 9.0 9.0) :knee -1.0) m)".to_string(),
        "(stand (pull still m \"mixamorig:RightFoot\" (vec3 -0.1 0.9 0.0)) m)".to_string(),
        "(stand (blend-poses still raised 0.4) m :x 2.0 :lean 0.1 :turns 0.3)".to_string(),
    ];
    for tilt in ["-1.0", "0.3", "1.0"] {
        for walk in ["0.0", "0.25", "7.7"] {
            for lift in ["0.0", "1.0"] {
                moved.push(format!("(marionette m {tilt} {walk} {lift})"));
            }
        }
    }
    for posture in moved {
        let after = numbers(&format!("(bones m {posture})"));
        assert_near(&posture, &before, &after, 1e-4);
    }
}

/// A joint comes to where it is pulled if its limb is long enough, whatever the direction and however large the figure, and
/// only its limb moves. Where the limb cannot get as near as asked, it folds up.
#[test]
fn a_joint_comes_to_where_it_is_pulled() {
    let limbs = [
        ("mixamorig:LeftHand", "arm-l", 5..=7, 0.53),
        ("mixamorig:RightFoot", "leg-r", 15..=18, 0.8),
    ];
    let (mut asked, mut calls) = (Vec::new(), Vec::new());
    for (joint, above, _, long) in &limbs {
        for direction in [
            "0.0 -1.0 0.0",
            "0.0 1.0 0.0",
            "0.0 0.0 1.0",
            "0.0 -0.5 1.0",
            "0.0 0.0 -1.0",
            "0.0 -0.25 -1.0",
            "0.2 0.0 -1.0",
            "1.0 0.0 0.0",
            "-1.0 0.0 0.0",
            "0.0 0.8944272 -0.4472136",
            "0.0 0.0 0.0",
        ] {
            for (near, knee) in [(0.004, 1.0), (0.5, 1.0), (0.5, -1.0), (0.97, 1.0)] {
                for large in ["0.001", "100.0"] {
                    let far = near * long;
                    calls.push(format!(
                        "(let [l (grown m {large}) shoulder (hang (stand (rest l) l) l \"{above}\")
                               v (vec3 {direction}) n (/ (* {large} {far:?}) (max 0.5 (length v)))
                               to (+ shoulder.pos (* n v))
                               p (hang (stand (pull (rest l) l \"{joint}\" to :knee {knee:?}) l) l \"{joint}\")]
                           (/ (length (- p.pos to)) {large}))"
                    ));
                    asked.push(format!("{joint} {direction} {far} {knee} {large}"));
                }
            }
        }
    }
    let left = (calls.chunks(12)).flat_map(|of| numbers(&format!("[{}]", of.join("\n"))));
    for (call, left) in asked.iter().zip(left) {
        // The two bones of an arm differ by a hundredth, so the hand does not come nearer to the shoulder than that.
        let is_too_near = call.contains(" 0.0 0.0 0.0 ") || call.contains(" 0.0021");
        let within = if is_too_near { 0.012 } else { 1e-3 };
        assert!(left < within, "{call}: {left}");
    }
    // From where a bone points the opposite way as well.
    for bone in ["leg-r", "mixamorig:RightLeg"] {
        let to = "(vec3 -0.2 0.4 0.3)";
        let left = numbers(&format!(
            "(let [there (pull still m \"mixamorig:RightFoot\" {to}) away (bend there m \"{bone}\" :x 0.5)
                   at (fn [p] (let [h (hang (stand p m) m \"mixamorig:RightFoot\")] (length (- h.pos {to}))))]
               [(at away) (at (pull away m \"mixamorig:RightFoot\" {to}))])"
        ));
        assert!(left[0] > 0.1 && left[1] < 1e-3, "{bone}: {left:?}");
    }
    for (joint, _, limb, _) in limbs {
        let far = numbers(&format!(
            "(apart (stand (pull still m \"{joint}\" (vec3 0.2 0.9 0.3)) m) (stand still m))"
        ));
        for (at, far) in far.iter().enumerate() {
            assert!(limb.contains(&at) || *far < 1e-4, "{joint}: {at} moves");
        }
    }
}

/// `:knee` says to which side the middle of a limb gives way: forwards like a knee or backwards like an elbow. A foot led
/// over a place straight ahead does not let the knee jump.
#[test]
fn a_knee_bends_forwards_and_does_not_jump() {
    let knee = |to: &str, side: &str| {
        format!(
            "(let [w (stand (pull still m \"mixamorig:RightFoot\" {to} :knee {side}) m)
                   p (hang w m \"mixamorig:RightLeg\")] p.pos)"
        )
    };
    let [to, up] = ["(vec3 -0.1 0.4 0.0)", "(vec3 -0.1 0.75 0.5)"];
    let bent = numbers(&format!(
        "(let [a {} b {} c {} d {}] [a.z b.z (length (- c d))])",
        knee(to, "1.0"),
        knee(to, "-1.0"),
        knee(up, "1.0"),
        knee("(vec3 -0.1 0.751 0.5)", "1.0"),
    ));
    assert!(bent[0] > 0.1 && bent[1] < -0.1, "{bent:?}");
    assert!(bent[2] < 0.01, "{bent:?}");
}

/// Each of the three grips moves what its comment says.
#[test]
fn each_grip_moves_its_part() {
    let at = |grips: &str, joint: &str| {
        format!("(let [h (hang (marionette m {grips}) m \"mixamorig:{joint}\")] h.pos)")
    };
    let moved = |grips: &str, joint: &str| {
        let [after, before] = [at(grips, joint), at("0.0 0.0 0.0", joint)];
        numbers(&format!("(let [v (- {after} {before})] [v.x v.y v.z])"))
    };
    // The cross goes down on one side and pulls the hand of the other one up, and the head follows the lifting.
    let hands = ["LeftHand", "RightHand"];
    let [left, right] = hands.map(|of| moved("1.0 0.0 0.0", of)[1]);
    let [other_left, other_right] = hands.map(|of| moved("-1.0 0.0 0.0", of)[1]);
    assert!(left > right + 0.1, "{left} {right}");
    assert!(other_right > other_left + 0.1, "{other_left} {other_right}");
    let [left, right] = ["LeftFoot", "RightFoot"].map(|of| moved("0.0 0.25 0.0", of)[2]);
    assert!(
        left * right < 0.0 && (left - right).abs() > 0.1,
        "{left} {right}"
    );
    for joint in ["Head", "LeftFoot", "RightFoot"] {
        assert!(moved("0.0 0.0 1.0", joint)[1] > 0.1, "{joint}");
    }
}

/// `bend` turns about the axis it is called by, and `stand` about those it says: along that axis nothing moves.
#[test]
fn a_turn_goes_about_its_own_axis() {
    for (call, axis) in [
        ("(stand (bend still m \"leg-l\" :x 0.1) m)", "x"),
        ("(stand (bend still m \"leg-l\" :y 0.1) m)", "y"),
        ("(stand (bend still m \"leg-l\" :z 0.1) m)", "z"),
        ("(stand still m :turns 0.1)", "y"),
        ("(stand still m :lean 0.1)", "z"),
    ] {
        let toe = "(hang (stand still m) m \"toe-l\")";
        let moved = numbers(&format!(
            "(let [a (hang {call} m \"toe-l\") b {toe} v (- a.pos b.pos)] [v.{axis} (length v)])"
        ));
        assert!(
            moved[0].abs() < 1e-4 && moved[1] > 0.01,
            "{call}: {moved:?}"
        );
    }
}

/// A grip at rest changes nothing: a blend at its ends is one of the two postures, and what bends by nothing or has a name
/// that no joint has stays as it is. Halfway between two postures is half the turn, by the shorter way. A figure without a motion rests where it should dance.
#[test]
fn what_does_nothing_changes_nothing() {
    for (one, other) in [
        ("(blend-poses still raised 0.0)", "still"),
        ("(blend-poses still raised 1.0)", "raised"),
        ("(blend-poses still raised 7.0)", "raised"),
        ("(blend-poses (list Pose) raised 1.0)", "raised"),
        (
            "(blend-poses still raised 0.5)",
            "(bend still m \"arm-l\" :z 0.1)",
        ),
        (
            "(blend-poses still (for-each [p raised] (let [q p.rot] (with p :rot (Quat :w (- q.w) :x (- q.x) :y (- q.y) :z (- q.z))))) 0.5)",
            "(bend still m \"arm-l\" :z 0.1)",
        ),
        ("(bend (list Pose) m \"arm-l\" :z 0.2)", "raised"),
        ("(bend raised m \"arm-l\")", "raised"),
        ("(bend raised m \"nobody\" :x 0.2)", "raised"),
        ("(pull raised m \"nobody\" (vec3 1.0 1.0 1.0))", "raised"),
        ("(dance m 3.0)", "still"),
        ("(dance m 3.0 :which 4)", "still"),
    ] {
        let apart = numbers(&format!("(apart (stand {one} m) (stand {other} m))"));
        assert_near(one, &apart, &vec![0.0; apart.len()], 1e-4);
    }
}

/// A motion goes on by its own step, begins again behind its end, and `:which` chooses it. The posture that lies nearest
/// counts, so that a `Float` a little before the time of a step does not show the one before it a second time.
#[test]
fn a_motion_goes_by_its_step_and_begins_again() {
    let dancer = "(with m :motions [
        (Motion :name \"a\" :step (seconds 0.5) :poses [raised still still])
        (Motion :name \"b\" :step (seconds 0.016666667) :poses (for-each [i (range 100)] (if (= (mod i 7) 3) raised still)))])";
    let mut calls = vec![
        ("(dance d 0.0)".to_string(), true),
        ("(dance d 0.2)".to_string(), true),
        ("(dance d 0.5)".to_string(), false),
        ("(dance d 1.5)".to_string(), true),
        ("(dance d 2.1)".to_string(), false),
    ];
    for tick in 0..100 {
        let time = tick as f32 / 60.0;
        calls.push((format!("(dance d {time:?} :which 1)"), tick % 7 == 3));
    }
    let calls: Vec<String> = (calls.iter())
        .map(|(call, is_raised)| {
            let other = if *is_raised { "raised" } else { "still" };
            format!("(sum (apart (stand {call} m) (stand {other} m)))")
        })
        .collect();
    let all = format!("(let [d {dancer}] [{}])", calls.join(" "));
    for (call, apart) in calls.iter().zip(numbers(&all)) {
        assert!(apart < 1e-3, "{call}: {apart}");
    }
}

/// Two pictures look the same, but for the edges, and show something.
fn assert_looks_like(call: &str, other: &str) {
    let [one, two] = [light(call), light(other)];
    assert_eq!(one.len(), two.len(), "{call}");
    let apart: f32 = one.iter().zip(&two).map(|(a, b)| (a - b).abs()).sum();
    let whole: f32 = two.iter().sum();
    assert!(whole > 1.0, "{other}: there is nothing");
    assert!(apart <= 0.01 * whole, "{call}: {apart} of {whole}");
}

/// However large a file makes a figure, it looks the same in the picture; all its parts are drawn, however many it has; and
/// a lamp that stands in the file far away from it changes nothing.
#[test]
fn a_figure_is_drawn_whole_in_any_size() {
    let of_wood = "(show-figure (stand raised m) m)";
    for large in ["0.0001", "0.01", "1000.0", "100000.0"] {
        let large = format!(
            "(let [g (grown m {large})] (show-figure (stand (bend (rest g) g \"arm-l\" :z 0.2) g) g))"
        );
        assert_looks_like(&large, of_wood);
    }
    let parts = "(let [none (for-each [p m.parts] (with p :mesh (mesh (list Corner))))
                       g (with m :parts (append (append (append none none) (append none none))
                                                (append (append none none) (append none m.parts))))]
                   (show-figure (stand raised g) g))";
    assert_looks_like(parts, of_wood);
    let lamp = "(let [lamp (Joint :name \"lamp\" :parent -1 :rest (pose :pos (vec3 40.0 60.0 -50.0)))
                      g (with m :joints (append m.joints [lamp])
                                :parts (for-each [p m.parts] (with p :bind (append p.bind [(pose)]))))]
                  (show-figure (stand (bend (rest g) g \"arm-l\" :z 0.2) g) g))";
    assert_looks_like(lamp, of_wood);
}

/// A figure that turns together with the camera and the light looks as before, so its light turns with it. The puppet does
/// not stand in the middle of what the camera goes round, as its toes point forwards by 0.16.
#[test]
fn a_figure_turns_in_its_light() {
    let (sin, cos) = (0.2 * std::f32::consts::TAU).sin_cos();
    let turned = format!(
        "(show-figure (stand raised m :turns 0.2 :x {:?} :z {:?}) m :turns 0.25 :light 0.3)",
        -0.08 * sin,
        0.08 * (1.0 - cos)
    );
    assert_looks_like(
        &turned,
        "(show-figure (stand raised m) m :turns 0.05 :light 0.1)",
    );
}

/// The skin follows every joint it hangs on by its weight, also far behind in the file, and has the colours of its picture.
/// Without shade the light does not matter, with it does.
#[test]
fn the_skin_follows_and_has_its_colours() {
    let one = "(at-rest (flag 0 false (rgb 0.9 0.3 0.1) (list (Texture Color))))";
    for other in [
        "(at-rest (flag 0 true (rgb 0.9 0.3 0.1) (list (Texture Color))))",
        "(at-rest (flag 400 false (rgb 0.9 0.3 0.1) (list (Texture Color))))",
        "(at-rest (flag 0 false (rgb 1.0 1.0 1.0) [(fill (pixels 2 2) (rgb 0.9 0.3 0.1))]))",
    ] {
        assert_looks_like(other, one);
    }
    let lit = |shade: &str, light: &str| {
        format!("(show-figure (stand still m) m :shade {shade} :light {light})")
    };
    assert_looks_like(&lit("0.0", "0.5"), &lit("0.0", "0.0"));
    let [front, back] = [lit("1.0", "0.0"), lit("1.0", "0.5")].map(|of| light(&of));
    assert!(front.iter().sum::<f32>() > 1.1 * back.iter().sum::<f32>());
}
