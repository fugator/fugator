//! What the names of `79-poses` give but for `cross`: `turn`, `pose`, `place`, `compose`, `invert` and `project`.
//!
//! Like those of [`composed`](super::composed) each is written once, over what computes its steps. Every step is
//! rounded by itself, in the order in which the rule writes it.

use super::composed::{Lanes, Steps};
use super::vertex::places;
use crate::column::{Column, Data};
use crate::draw::{self, FAR, NEAR, Steps as _, V3};
use crate::kernel::Scalar;
use crate::library::{Head, Spatial};
use crate::op::Op;

/// The numbers of a point or a direction, and those of a `Quat`: `w`, `x`, `y` and `z`.
type Three<S> = [<S as Steps>::Value; 3];
type Four<S> = [<S as Steps>::Value; 4];

/// The parts of a `Pose` (POSE-05).
struct Placed<S: Steps> {
    pos: Three<S>,
    rot: Four<S>,
    scale: S::Value,
}

/// What `project` computes with of a camera (CAM-06): the eye, the three directions, k and the bounds.
struct View<S: Steps> {
    eye: Three<S>,
    forward: Three<S>,
    right: Three<S>,
    up: Three<S>,
    k: S::Value,
    near: S::Value,
    far: S::Value,
}

/// What such a name gives over its arguments.
pub(super) fn of_poses<S: Steps>(
    s: &mut S,
    head: Head,
    args: &[S::Value],
) -> Result<S::Value, S::Stop> {
    match (head, args) {
        (Head::Turn, [axis, angle]) => turned(s, axis, angle),
        // POSE-06, POSE-07.
        (Head::Pose { pos, rot, scale }, _) => {
            let mut given = args.iter();
            let [pos, rot, scale] = [pos, rot, scale]
                .map(|is_named| is_named.then(|| given.next().expect("it is named")));
            let pos = match pos {
                Some(pos) => pos.clone(),
                None => {
                    let nothing = numbers(s, [0.0; 3])?;
                    s.vector(&nothing)?
                }
            };
            let rot = match rot {
                Some(rot) => rot.clone(),
                None => nothing_turned(s)?,
            };
            let scale = match scale {
                Some(scale) => scale.clone(),
                None => s.float(1.0)?,
            };
            s.record(Spatial::Pose.names(), vec![pos, rot, scale])
        }
        // POSE-08, POSE-09.
        (Head::Place, [pose, v]) => {
            let pose = parts_of(s, pose);
            let v = match &s.parts(v)[..] {
                [x, y] => [x.clone(), y.clone(), s.float(0.0)?],
                v => three::<S>(v),
            };
            let point = at_pose(s, &pose, &v)?;
            s.vector(&point)
        }
        // POSE-11.
        (Head::Compose, [a, b]) => {
            let (a, b) = (parts_of(s, a), parts_of(s, b));
            let pos = at_pose(s, &a, &b.pos)?;
            let rot = product(s, &a.rot, &b.rot)?;
            let scale = s.times(&a.scale, &b.scale)?;
            built(s, Placed { pos, rot, scale })
        }
        (Head::Invert, [pose]) => {
            let pose = parts_of(s, pose);
            let inverse = inverted(s, &pose)?;
            built(s, inverse)
        }
        (Head::Project { .. }, [p, pose, camera @ ..]) => projected(s, p, pose, camera.first()),
        _ => unreachable!("the checker gives each of these names its arguments"),
    }
}

/// Where each of these points lies with the pose of its lane, as `place` says.
pub(super) fn placed(poses: Data, points: Data, steps: &draw::Watched) -> Vec<V3> {
    let active = vec![true; points.len()];
    let [poses, points] = [poses, points].map(|of| Column::new(of, active.clone()));
    let Ok(placed) = of_poses(&mut Lanes(&active), Head::Place, &[poses, points]);
    if !placed.is_finite() {
        steps.seen(f32::NAN);
    }
    places(&placed.data)
}

/// `(turn axis w)` (POSE-03), which turns nothing where the axis has the length 0 (POSE-04).
fn turned<S: Steps>(s: &mut S, axis: &S::Value, angle: &S::Value) -> Result<S::Value, S::Stop> {
    let length = s.name(Head::Length, &[axis])?;
    let nothing = s.float(0.0)?;
    let is_none = s.call(Op::Equal, &[&length, &nothing])?;
    let half = s.float(0.5)?;
    let half = s.times(angle, &half)?;
    let [cos, sin] = [Head::Cos, Head::Sin].map(|head| s.name(head, &[&half]));
    let (cos, sin) = (cos?, sin?);
    let n = s.name(Head::Normalize, &[axis])?;
    let n = three::<S>(&s.parts(&n));
    let [x, y, z] = scaled(s, &n, &sin)?;
    let turned = s.record(Spatial::Quat.names(), vec![cos, x, y, z])?;
    let still = nothing_turned(s)?;
    s.either(&is_none, &still, &turned)
}

/// The `Quat` (1, 0, 0, 0).
fn nothing_turned<S: Steps>(s: &mut S) -> Result<S::Value, S::Stop> {
    let still = numbers(s, [1.0, 0.0, 0.0, 0.0])?;
    s.record(Spatial::Quat.names(), still.to_vec())
}

/// `(project p e :camera c)`.
fn projected<S: Steps>(
    s: &mut S,
    p: &S::Value,
    pose: &S::Value,
    camera: Option<&S::Value>,
) -> Result<S::Value, S::Stop> {
    let (view, is_shown) = match camera {
        Some(camera) => {
            let (view, is_shown) = view_of(s, camera)?;
            (view, Some(is_shown))
        }
        None => (canvas(s)?, None),
    };
    let pose = parts_of(s, pose);
    let nothing = s.float(0.0)?;
    let two = s.float(2.0)?;
    let slope = |s: &mut S, at: &S::Value| {
        let across = s.times(at, &view.k)?;
        s.over(&across, &two)
    };
    // POSE-16.
    let p = s.parts(p);
    let (x, y) = (slope(s, &p[0])?, slope(s, &p[1])?);
    let (right, up) = (scaled(s, &view.right, &x)?, scaled(s, &view.up, &y)?);
    let ray = sum(s, &view.forward, &right)?;
    let ray = sum(s, &ray, &up)?;
    // POSE-17.
    let ahead = numbers(s, [0.0, 0.0, 1.0])?;
    let normal = rotated(s, &pose.rot, &ahead)?;
    let along = dot(s, &ray, &normal)?;
    let is_along = s.call(Op::Equal, &[&along, &nothing])?;
    let away = difference(s, &pose.pos, &view.eye)?;
    let away = dot(s, &away, &normal)?;
    let share = s.over(&away, &along)?;
    let way = scaled(s, &ray, &share)?;
    let q = sum(s, &view.eye, &way)?;
    // POSE-18.
    let from = difference(s, &q, &view.eye)?;
    let depth = dot(s, &from, &view.forward)?;
    let is_far = s.name(Head::AtMost, &[&view.near, &depth])?;
    let is_near = s.name(Head::AtMost, &[&depth, &view.far])?;
    let is_flat = s.call(Op::Equal, &[&pose.scale, &nothing])?;
    let [yes, no] = [true, false].map(|of| s.literal(Scalar::Bool(of)));
    let (yes, no) = (yes?, no?);
    let is_there = s.either(&is_flat, &no, &yes)?;
    let is_there = s.either(&is_near, &is_there, &no)?;
    let is_there = s.either(&is_far, &is_there, &no)?;
    let mut is_there = s.either(&is_along, &no, &is_there)?;
    if let Some(is_shown) = is_shown {
        is_there = s.either(&is_shown, &is_there, &no)?;
    }
    // POSE-19, POSE-20.
    let inverse = inverted(s, &pose)?;
    let [x, y, _] = at_pose(s, &inverse, &q)?;
    let pos = s.vector(&[x, y])?;
    let scale = slope(s, &depth)?;
    let hit = s.record(Spatial::Hit.names(), vec![pos, scale])?;
    s.option(&is_there, &hit)
}

/// The view without a camera (CAM-08, POSE-21).
fn canvas<S: Steps>(s: &mut S) -> Result<View<S>, S::Stop> {
    Ok(View {
        eye: numbers(s, [0.0, 0.0, 8.0])?,
        forward: numbers(s, [0.0, 0.0, -1.0])?,
        right: numbers(s, [1.0, 0.0, 0.0])?,
        up: numbers(s, [0.0, 1.0, 0.0])?,
        k: s.float(0.25)?,
        near: s.float(NEAR)?,
        far: s.float(FAR)?,
    })
}

/// The view of a camera (CAM-06), and whether it shows anything (CAM-09).
fn view_of<S: Steps>(s: &mut S, camera: &S::Value) -> Result<(View<S>, S::Value), S::Stop> {
    let [eye, target, up, fov, near, far] = &s.parts(camera)[..] else {
        unreachable!("a camera has six fields")
    };
    let nothing = s.float(0.0)?;
    let none = s.vector(&[nothing.clone(), nothing.clone(), nothing.clone()])?;
    let toward = s.minus(target, eye)?;
    let side = s.name(Head::Cross, &[&toward, up])?;
    let half_a_turn = s.float(180.0)?;
    let nothing_shown = [
        s.call(Op::Equal, &[eye, target])?,
        s.call(Op::Equal, &[&side, &none])?,
        s.name(Head::AtMost, &[fov, &nothing])?,
        s.name(Head::AtLeast, &[fov, &half_a_turn])?,
        s.name(Head::AtMost, &[near, &nothing])?,
        s.name(Head::AtLeast, &[near, far])?,
    ];
    let [yes, no] = [true, false].map(|of| s.literal(Scalar::Bool(of)));
    let (yes, no) = (yes?, no?);
    let mut is_shown = yes;
    for of in &nothing_shown {
        is_shown = s.either(of, &no, &is_shown)?;
    }
    let forward = s.name(Head::Normalize, &[&toward])?;
    let right = s.name(Head::Cross, &[&forward, up])?;
    let right = s.name(Head::Normalize, &[&right])?;
    let up = s.name(Head::Cross, &[&right, &forward])?;
    let up = s.name(Head::Normalize, &[&up])?;
    let [eye, forward, right, up] = [eye, &forward, &right, &up].map(|of| three::<S>(&s.parts(of)));
    let view = View {
        eye,
        forward,
        right,
        up,
        k: s.double_tangent(fov)?,
        near: near.clone(),
        far: far.clone(),
    };
    Ok((view, is_shown))
}

/// The point `v` of a pose in the space in which that lies: `pos + R(rot, scale·v)` (POSE-08).
fn at_pose<S: Steps>(s: &mut S, pose: &Placed<S>, v: &Three<S>) -> Result<Three<S>, S::Stop> {
    let v = scaled(s, v, &pose.scale)?;
    let v = rotated(s, &pose.rot, &v)?;
    sum(s, &pose.pos, &v)
}

/// `m + q.w·t + u × t` with `u` the last three of `q` and `t = 2·(u × m)` (POSE-10).
fn rotated<S: Steps>(s: &mut S, [w, u @ ..]: &Four<S>, m: &Three<S>) -> Result<Three<S>, S::Stop> {
    let two = s.float(2.0)?;
    let t = cross(s, u, m)?;
    let t = scaled(s, &t, &two)?;
    let (along, across) = (scaled(s, &t, w)?, cross(s, u, &t)?);
    let so_far = sum(s, m, &along)?;
    sum(s, &so_far, &across)
}

/// First `b`, then `a` (POSE-12).
fn product<S: Steps>(s: &mut S, a: &Four<S>, b: &Four<S>) -> Result<Four<S>, S::Stop> {
    // For each part the places of the four products in `a` and `b`, and whether the last three are taken away.
    const PARTS: [[(usize, usize, bool); 4]; 4] = [
        [(0, 0, false), (1, 1, true), (2, 2, true), (3, 3, true)],
        [(0, 1, false), (1, 0, false), (2, 3, false), (3, 2, true)],
        [(0, 2, false), (1, 3, true), (2, 0, false), (3, 1, false)],
        [(0, 3, false), (1, 2, false), (2, 1, true), (3, 0, false)],
    ];
    let mut part = |[first, rest @ ..]: [(usize, usize, bool); 4]| {
        let mut so_far = s.times(&a[first.0], &b[first.1])?;
        for (i, k, is_less) in rest {
            let next = s.times(&a[i], &b[k])?;
            so_far = match is_less {
                true => s.minus(&so_far, &next)?,
                false => s.plus(&so_far, &next)?,
            };
        }
        Ok(so_far)
    };
    let [w, x, y, z] = PARTS;
    Ok([part(w)?, part(x)?, part(y)?, part(z)?])
}

/// The pose that puts back what this one places (POSE-13).
fn inverted<S: Steps>(s: &mut S, pose: &Placed<S>) -> Result<Placed<S>, S::Stop> {
    let one = s.float(1.0)?;
    let [w, x, y, z] = &pose.rot;
    let [x, y, z] = negated(s, [x, y, z])?;
    let back = Placed {
        pos: numbers(s, [0.0; 3])?,
        rot: [w.clone(), x, y, z],
        scale: s.over(&one, &pose.scale)?,
    };
    let pos = negated(s, pose.pos.each_ref())?;
    let pos = at_pose(s, &back, &pos)?;
    Ok(Placed { pos, ..back })
}

fn parts_of<S: Steps>(s: &S, pose: &S::Value) -> Placed<S> {
    let [pos, rot, scale] = &s.parts(pose)[..] else {
        unreachable!("a pose has three fields")
    };
    let [w, x, y, z] = &s.parts(rot)[..] else {
        unreachable!("a turn has four numbers")
    };
    Placed {
        pos: three::<S>(&s.parts(pos)),
        rot: [w, x, y, z].map(Clone::clone),
        scale: scale.clone(),
    }
}

fn built<S: Steps>(s: &mut S, of: Placed<S>) -> Result<S::Value, S::Stop> {
    let pos = s.vector(&of.pos)?;
    let rot = s.record(Spatial::Quat.names(), of.rot.to_vec())?;
    s.record(Spatial::Pose.names(), vec![pos, rot, of.scale])
}

fn three<S: Steps>(of: &[S::Value]) -> Three<S> {
    let [x, y, z] = of else {
        unreachable!("a point has three numbers")
    };
    [x, y, z].map(Clone::clone)
}

fn numbers<S: Steps, const N: usize>(s: &mut S, of: [f32; N]) -> Result<[S::Value; N], S::Stop> {
    each(of, |x| s.float(x))
}

/// What this gives for each of them, up to the first at which it stops.
fn each<A, B, E, const N: usize>(
    of: [A; N],
    mut give: impl FnMut(A) -> Result<B, E>,
) -> Result<[B; N], E> {
    let given = of
        .into_iter()
        .map(&mut give)
        .collect::<Result<Vec<B>, E>>()?;
    Ok(given.try_into().ok().expect("one for each"))
}

fn negated<S: Steps>(s: &mut S, of: [&S::Value; 3]) -> Result<Three<S>, S::Stop> {
    each(of, |x| s.call(Op::Subtract, &[x]))
}

fn scaled<S: Steps>(s: &mut S, of: &Three<S>, by: &S::Value) -> Result<Three<S>, S::Stop> {
    each(of.each_ref(), |x| s.times(x, by))
}

fn sum<S: Steps>(s: &mut S, a: &Three<S>, b: &Three<S>) -> Result<Three<S>, S::Stop> {
    each([0, 1, 2], |k| s.plus(&a[k], &b[k]))
}

fn difference<S: Steps>(s: &mut S, a: &Three<S>, b: &Three<S>) -> Result<Three<S>, S::Stop> {
    each([0, 1, 2], |k| s.minus(&a[k], &b[k]))
}

/// The products from the left (LIB-36).
fn dot<S: Steps>(s: &mut S, a: &Three<S>, b: &Three<S>) -> Result<S::Value, S::Stop> {
    let [x, y, z] = each([0, 1, 2], |k| s.times(&a[k], &b[k]))?;
    let so_far = s.plus(&x, &y)?;
    s.plus(&so_far, &z)
}

/// POSE-01.
fn cross<S: Steps>(s: &mut S, a: &Three<S>, b: &Three<S>) -> Result<Three<S>, S::Stop> {
    each([(1, 2), (2, 0), (0, 1)], |(i, k)| {
        let (one, other) = (s.times(&a[i], &b[k])?, s.times(&a[k], &b[i])?);
        s.minus(&one, &other)
    })
}
