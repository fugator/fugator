//! Relations between the answers to programs with poses (`79-poses`; AGENTS.md rule 30). What such a program gives is
//! not stated here; the comparison with the model judges that.

use fugator::{Outcome, Program, Recording, Size, Tick, run};

const TICKS: usize = 4;

/// Two poses of the program's own making, a point and an angle, which change from tick to tick.
const SCENE: &str = "
(let [t (* 0.25 (float (let [n (+ (prev n 0) 1)] n)))
      v (vec3 0.5 (- t 1.0) 2.0)
      a (pose :pos (vec3 t 1.5 -0.5) :rot (turn (vec3 1.0 t 0.25) (* 3.0 t)) :scale (+ 0.5 t))
      b (pose :pos (vec3 -1.0 0.25 t) :rot (turn (vec3 t -2.0 1.0) 2.0) :scale -1.25)]
";

fn answer(definitions: &str, expression: &str) -> Outcome {
    let text = &format!("{definitions}{SCENE}  {expression})");
    let size = Size::Of(6, 4);
    run(&Program { text, size }, &Recording::ticks(TICKS))
}

fn ticks_with(definitions: &str, expression: &str) -> Vec<Tick> {
    match answer(definitions, expression) {
        Outcome::Values { ticks, .. } => ticks,
        other => panic!("{expression}: {other:?}"),
    }
}

/// Whether two expressions give the same in each tick, to the bit.
fn alike(one: &str, other: &str) {
    assert_eq!(ticks_with("", one), ticks_with("", other), "{one}\n{other}");
}

fn unlike(one: &str, other: &str) {
    assert_ne!(ticks_with("", one), ticks_with("", other), "{one}\n{other}");
}

/// Whether two points lie together, but for what the steps on the way round.
fn near(one: &str, other: &str) {
    alike(
        &format!("(< (distance {one} {other}) 0.00001)"),
        "(let [is true] is)",
    );
}

/// POSE-04, POSE-06, POSE-07: an axis without a direction turns nothing, and what `pose` is not told has its value.
#[test]
fn what_nobody_says_moves_nothing() {
    let still = "(Quat :w 1.0 :x 0.0 :y 0.0 :z 0.0)";
    alike("(turn (vec3 0.0 -0.0 0.0) t)", still);
    let whole =
        |pos: &str, rot: &str, scale: &str| format!("(Pose :pos {pos} :rot {rot} :scale {scale})");
    let origin = "(vec3 0.0 0.0 0.0)";
    alike("(pose)", &whole(origin, still, "1.0"));
    alike("(pose :pos v)", &whole("v", still, "1.0"));
    alike("(pose :rot a.rot)", &whole(origin, "a.rot", "1.0"));
    alike("(pose :scale t)", &whole(origin, still, "t"));
    alike(
        "(pose :scale t :pos v :rot a.rot)",
        "(pose :pos v :rot a.rot :scale t)",
    );
}

/// POSE-03: a turn is undone by the same one backwards, about the same axis of any length.
#[test]
fn a_turn_goes_back() {
    near(
        "(place (pose :rot (turn v (- t))) (place (pose :rot (turn v t)) (vec3 1.0 2.0 3.0)))",
        "(vec3 1.0 2.0 3.0)",
    );
    near(
        "(place (pose :rot (turn v t)) (vec3 1.0 2.0 3.0))",
        "(place (pose :rot (turn (* v 4.0) t)) (vec3 1.0 2.0 3.0))",
    );
}

/// POSE-08, POSE-09: a `Vec2` lies in the plane of its pose, and without a turn a point is only moved and scaled.
#[test]
fn a_point_lies_where_its_pose_says() {
    alike("(place a (vec2 t -3.0))", "(place a (vec3 t -3.0 0.0))");
    alike(
        "(place (pose :pos v :scale t) (vec3 1.0 2.0 3.0))",
        "(+ v (* (vec3 1.0 2.0 3.0) t))",
    );
}

/// POSE-11, POSE-12, POSE-13.
#[test]
fn poses_go_one_after_the_other_and_back() {
    near("(place (compose a b) v)", "(place a (place b v))");
    near(
        "(place (compose a (compose b a)) v)",
        "(place (compose (compose a b) a) v)",
    );
    near("(place (invert a) (place a v))", "v");
    near("(place (compose b (invert b)) v)", "v");
    alike("(let [e (compose a b)] e.scale)", "(* a.scale b.scale)");
    unlike("(compose a b)", "(compose b a)");
}

/// POSE-14 to POSE-20: the place of a hit, laid with the pose, lies on the ray of the point, and the one without a
/// camera sees what lies at z = 0 where it is.
#[test]
fn a_hit_lies_on_the_ray() {
    let at = |of: &str| format!("(match {of} ((Some h) h.pos) (_ (vec2 100.0 100.0)))");
    near(&at("(project (vec2 t -0.5) (pose))"), "(vec2 t -0.5)");
    let hit =
        at("(project (vec2 0.25 -0.5) (pose :pos (vec3 0.0 t 1.0) :rot (turn v 0.5) :scale t))");
    let laid = format!("(place (pose :pos (vec3 0.0 t 1.0) :rot (turn v 0.5) :scale t) {hit})");
    // From the eye at (0, 0, 8) a ray meets z = 0 in the point itself.
    near(
        &format!("(let [q {laid}] (* (vec2 q.x q.y) (/ 8.0 (- 8.0 q.z))))"),
        "(vec2 0.25 -0.5)",
    );
    // The camera of the canvas, said in words, sees almost the same.
    let camera = "(camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.250033)";
    near(
        &at(&format!(
            "(project (vec2 t 0.5) (pose :scale 2.0) :camera {camera})"
        )),
        &at("(project (vec2 t 0.5) (pose :scale 2.0))"),
    );
}

/// POSE-17, POSE-18, POSE-26: no hit where the plane is seen from its edge, lies behind the eye or has no size, or
/// where the camera shows nothing.
#[test]
fn a_miss_is_a_none() {
    let camera = |eye: &str, up: &str, rest: &str| {
        format!("(camera :eye {eye} :target (vec3 0.0 0.0 0.0) :up {up} {rest})")
    };
    let (eye, up) = ("(vec3 0.0 0.0 8.0)", "(vec3 0.0 1.0 0.0)");
    let missing = [
        "(pose :rot (Quat :w 0.5 :x 0.5 :y 0.5 :z 0.5))".to_string(),
        "(pose :pos (vec3 0.0 0.0 9.0))".to_string(),
        "(pose :pos (vec3 0.0 0.0 -1000.0))".to_string(),
        "(pose :scale 0.0)".to_string(),
        format!(
            "(pose) :camera {}",
            camera("(vec3 0.0 0.0 0.0)", up, ":fov 45.0")
        ),
        format!(
            "(pose) :camera {}",
            camera(eye, "(vec3 0.0 0.0 2.0)", ":fov 45.0")
        ),
        format!("(pose) :camera {}", camera(eye, up, ":fov 0.0")),
        format!("(pose) :camera {}", camera(eye, up, ":fov 180.0")),
        format!("(pose) :camera {}", camera(eye, up, ":fov 45.0 :near 0.0")),
        format!(
            "(pose) :camera {}",
            camera(eye, up, ":fov 45.0 :near 2.0 :far 2.0")
        ),
        format!("(pose) :camera {}", camera(eye, up, ":fov 45.0 :near 9.0")),
    ];
    for pose in missing {
        alike(
            &format!("(is-none (project (vec2 0.0 0.0) {pose}))"),
            "(let [is true] is)",
        );
    }
}

/// Each lane has poses of its own: together they give what each gives alone.
#[test]
fn no_lane_sees_the_pose_of_another() {
    let of = [
        "(compose a (pose :pos (* v x) :rot (turn v x) :scale x))",
        "(invert (pose :pos v :rot (turn (vec3 x 0.0 0.0) x) :scale (+ x 0.75)))",
        "(project (vec2 x t) (pose :rot (turn v x) :scale x))",
        "(place (with a :scale x) (vec2 x 1.0))",
        "(project (vec2 0.5 0.0) a :camera (camera :eye (* v x) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) \
         :fov (* 60.0 x)))",
    ];
    for of in of {
        let each = |x: &str| format!("(let [x {x}] {of})");
        alike(
            &format!("(for-each [x [0.0 1.0 -0.5 2.0]] {of})"),
            &format!(
                "[{} {} {} {}]",
                each("0.0"),
                each("1.0"),
                each("-0.5"),
                each("2.0")
            ),
        );
    }
}

/// LIB-59: over a raster each name gives what it gives for each texel.
#[test]
fn over_rasters_they_go_texel_by_texel() {
    let of = |body: &str| format!("(generate (rel 1.0) (fn [p] {body}))");
    let (turned, points) = ("(turn (vec3 1.0 p.uv.x 0.0) p.uv.y)", "(* p.uv t)");
    let poses = "(pose :pos (vec3 p.uv 1.0) :scale p.uv.x)";
    let (turns, places, all) = (of(turned), of(points), of(poses));
    for (over, texel) in [
        (
            format!("(turn {} t)", of("(vec3 p.uv.x 1.0 0.0)")),
            "(turn (vec3 p.uv.x 1.0 0.0) t)".to_string(),
        ),
        (
            format!("(pose :rot {turns})"),
            format!("(pose :rot {turned})"),
        ),
        (format!("(place a {places})"), format!("(place a {points})")),
        (
            format!("(place {all} {places})"),
            format!("(place {poses} {points})"),
        ),
        (format!("(compose {all} b)"), format!("(compose {poses} b)")),
        (format!("(invert {all})"), format!("(invert {poses})")),
    ] {
        alike(&over, &of(&texel));
    }
}

/// What a function reads from outside is not there at first, and may stand in a field of a pose.
#[test]
fn a_field_can_come_from_outside() {
    let of = |body: &str| format!("(generate (rel 1.0) (fn [p] {body}))");
    let posed = "(compose (with (pose :scale p.uv.x) :pos w :rot q) b)";
    let named = format!("(let [w (cross v a.pos) q (turn v t)] {})", of(posed));
    let there = posed
        .replace(" w ", " (cross v a.pos) ")
        .replace(" q)", " (turn v t))");
    alike(&named, &of(&there));
}

/// What the library calls so stays beside what the program calls so.
#[test]
fn an_own_type_can_have_the_name() {
    let mine = "(defrecord Quat (w Int)) (defrecord Pose (scale Float) (n Int)) (defenum Hit (Rand) (Mitte Int))";
    for of in [
        "(let [q (turn v t)] q.w)",
        "(place (compose a b) v)",
        "(match (project (vec2 0.0 t) (pose)) ((Some h) h.pos) (_ (vec2 9.0 9.0)))",
    ] {
        assert_eq!(ticks_with(mine, of), ticks_with("", of), "{of}");
    }
    assert_eq!(
        ticks_with(
            mine,
            "(let [e (Pose :scale 2.0 :n 3) f (pose :scale t)] (* e.scale f.scale))"
        ),
        ticks_with("", "(* 2.0 t)"),
    );
}

const STROKE: &str = "
(defrecord Strich (curve (Curve Vec2)) (width Float) (color Color))
(defrecord Bild (curve (Curve Vec2)) (width Float) (color Color) (pose Pose))
(defop bogen [(dx Float) (k Float)] -> (Curve Vec2)
  (curve [(vec2 (+ dx (* k -2.0)) 0.0) (vec2 (+ dx (* k -2.0)) 0.0) (vec2 dx k) (vec2 (+ dx (* k 2.0)) 0.0)
          (vec2 (+ dx (* k 2.0)) 0.0)]))
";

fn drawn(expression: &str) -> Vec<Tick> {
    ticks_with(STROKE, expression)
}

/// A stroke with this pose as a field, and beside it with what else stands there.
fn posed(pose: &str, rest: &str) -> Vec<Tick> {
    drawn(&format!(
        "(draw-strokes [(Bild :curve (bogen 0.0 1.0) :width 0.75 :color (rgb 1.0 0.5 t) :pose {pose})] {rest})"
    ))
}

fn plain(curve: &str, rest: &str) -> Vec<Tick> {
    drawn(&format!(
        "(draw-strokes [(Strich :curve {curve} :width 0.75 :color (rgb 1.0 0.5 t))] {rest})"
    ))
}

/// POSE-22, POSE-24: the points of a stroke lie where the pose places them, and it stays as wide as it is.
#[test]
fn a_pose_places_a_stroke() {
    let whole = plain("(bogen 0.0 1.0)", "");
    assert_eq!(posed("(pose)", ""), whole);
    assert_eq!(
        posed("(pose :pos (vec3 0.5 0.0 0.0))", ""),
        plain("(bogen 0.5 1.0)", "")
    );
    assert_eq!(posed("(pose :scale 0.5)", ""), plain("(bogen 0.0 0.5)", ""));
    assert_ne!(posed("a", ""), whole);
}

/// POSE-22, POSE-23: a slot stands for the field, and computes for each element.
#[test]
fn a_slot_stands_for_the_field() {
    let field = posed("a", "");
    assert_eq!(posed("b", ":pose (fn [s] a)"), field);
    assert_eq!(plain("(bogen 0.0 1.0)", ":pose (fn [s] a)"), field);
    let slots = ":curve (fn [x] (bogen x 1.0)) :width (fn [x] 0.5) :color (fn [x] (rgb x 1.0 0.5))";
    assert_eq!(
        drawn(&format!(
            "(draw-strokes [0.25 1.0] {slots} :pose (fn [x] (pose :pos (vec3 0.0 (fold x [t x] (fn [a b] (+ a b))) 0.0))))"
        )),
        drawn(&format!(
            "(draw-strokes [0.25 1.0] {slots} :pose (fn [x] (pose :pos (vec3 0.0 (+ x t x) 0.0))))"
        )),
    );
}

/// POSE-24: `:offset` moves a point before it is laid, so that turned upside down it goes the other way.
#[test]
fn an_offset_turns_with_the_stroke() {
    let line = |pose: &str, offset: &str| {
        drawn(&format!(
            "(let [l (vec2 -4.0 0.0) r (vec2 4.0 0.0)]
               (draw-strokes [(Bild :curve (curve [l l r r]) :width 0.5 :color (rgb 1.0 t 0.0) :pose {pose})]
                 :offset (fn [s p u] {offset})))"
        ))
    };
    let upside_down = "(pose :rot (Quat :w 0.0 :x 1.0 :y 0.0 :z 0.0))";
    assert_eq!(line(upside_down, "0.25"), line("(pose)", "-0.25"));
    assert_eq!(line("(pose :scale 2.0)", "0.25"), line("(pose)", "0.5"));
}
