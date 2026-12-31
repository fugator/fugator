//! The nodes for figures that come with Fugator (`package/nodes/figure-move.fuga`), over the wooden puppet that one of them
//! gives. What they give is not stated here (AGENTS.md rule 30), only what their comments promise: that a figure stays in one
//! piece however it is moved, and comes to where it is pulled.

use std::path::Path;

use fugator::files::{Root, gathered};
use fugator::picture::Picture;
use fugator::project::File;
use fugator::{Outcome, Program, Recording, Size, Value, run};

/// What the programs here have in common: the puppet, how it rests, and what is asked of a posture that has been put into
/// space, joint by joint: how long the bone above it is, and how far it lies from where it lies in another posture.
const SAID: &str = "(use figure.move)
(defop bones [(m Model) (w (List Pose))] -> (List Float)
  (for-each [i (range (count w))]
    (match (at m.joints i)
      ((None) 0.0)
      ((Some j) (let [a (or-else (at w i) (pose)) b (or-else (at w j.parent) a)] (length (- a.pos b.pos)))))))
(defop apart [(w (List Pose)) (v (List Pose))] -> (List Float)
  (for-each [i (range (count w))]
    (let [a (or-else (at w i) (pose)) b (or-else (at v i) (pose))] (length (- a.pos b.pos)))))
(let [m (puppet (rgb 0.8 0.4 0.2)) still (rest m) raised (bend still m \"arm-l\" :z 0.2)]\n  ";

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

/// A joint comes to where it is pulled if its limb is long enough, and only its limb moves.
#[test]
fn a_joint_comes_to_where_it_is_pulled() {
    for (joint, limb, place) in [
        ("mixamorig:LeftHand", 5..=7, "(vec3 0.4 1.6 0.1)"),
        ("mixamorig:RightFoot", 15..=18, "(vec3 -0.2 0.4 0.3)"),
    ] {
        let pulled = format!("(stand (pull still m \"{joint}\" {place}) m)");
        let left = numbers(&format!(
            "(let [p (hang {pulled} m \"{joint}\")] [(length (- p.pos {place}))])"
        ));
        assert!(left[0] < 1e-3, "{joint}: {left:?}");
        let far = numbers(&format!("(apart {pulled} (stand still m))"));
        for (at, far) in far.iter().enumerate() {
            assert!(limb.contains(&at) || *far < 1e-4, "{joint}: {at} moves");
        }
    }
}

/// A grip at rest changes nothing: a blend at its ends is one of the two postures, and what bends by nothing or has a name
/// that no joint has stays as it is. A figure without a motion rests where it should dance.
#[test]
fn what_does_nothing_changes_nothing() {
    for (one, other) in [
        ("(blend-poses still raised 0.0)", "still"),
        ("(blend-poses still raised 1.0)", "raised"),
        ("(blend-poses still raised 7.0)", "raised"),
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

/// However large a file makes a figure, it looks the same in the picture; and all its parts are drawn, however many it has.
#[test]
fn a_figure_is_drawn_whole_in_any_size() {
    let of_wood = light("(show-figure (stand raised m) m)");
    assert!(of_wood.iter().sum::<f32>() > 0.0, "there is nothing");
    let same = |what: &str, other: &[f32]| {
        assert_eq!(of_wood.len(), other.len(), "{what}");
        let apart: f32 = (of_wood.iter().zip(other))
            .map(|(a, b)| (a - b).abs())
            .sum();
        let whole: f32 = of_wood.iter().sum();
        assert!(apart <= 0.01 * whole, "{what}: {apart} of {whole}");
    };
    let large = "(let [l (with m :joints (for-each [j m.joints]
                               (let [r j.rest] (with j :rest (with r :pos (* 100.0 r.pos))))))
                       g (with l :parts (for-each [p m.parts]
                               (with p :bind (for-each [w (stand (list Pose) l)] (compose (invert w) (pose :scale 100.0))))))]
                   (show-figure (stand (bend (rest g) g \"arm-l\" :z 0.2) g) g))";
    same("a hundred times as large", &light(large));
    let parts = "(let [none (for-each [p m.parts] (with p :mesh (mesh (list Corner))))
                       g (with m :parts (append (append (append none none) (append none none))
                                                (append (append none none) (append none m.parts))))]
                   (show-figure (stand raised g) g))";
    same("in eight parts", &light(parts));
}
