---
type: rule
id: POSE-13
title: "`invert`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-13 `invert`

> `(invert e)` ist die Pose mit `scale` = 1/e.scale, `rot` = (e.rot.w, −e.rot.x, −e.rot.y, −e.rot.z) und `pos` = `(place (pose :rot rot :scale scale) (- e.pos))`.

Satz N12 ([[ADR-0105]], F2). Die Pose, die zurücklegt, was `e` legt: `compose` mit `e`, in jeder Folge, gibt die Pose, die nichts tut. −0 ist die Null mit Vorzeichen, die gleich 0.0 ist, wie in [[CAM-06]]:

```pycon
>>> e = '(pose :pos (vec3 1.0 2.0 3.0) :scale 2.0)'
>>> first_value(f'(invert {e})')
'(Pose :pos (-0.5 -1.0 -1.5) :rot (Quat :w 1.0 :x -0.0 :y -0.0 :z -0.0) :scale 0.5)'
>>> first_value(f'(let [z (compose (invert {e}) {e})] (vec3 z.pos.x z.rot.w z.scale))'), first_value(f'(let [z (compose {e} (invert {e}))] (vec3 z.pos.x z.rot.w z.scale))')
('(0.0 1.0 1.0)', '(0.0 1.0 1.0)')
>>> first_value('(let [e (invert (pose :rot (Quat :w 0.0 :x 0.0 :y 1.0 :z 0.0)))] e.rot)')
'(Quat :w 0.0 :x -0.0 :y -1.0 :z -0.0)'
```

Die Größe 0 gibt die Größe 1/0, unendlich (P7), und als Lage 0 mal Unendlich, also NaN ([[NUM-22]]):

```fuga clean value=[NaN|NaN|NaN|inf]
(let [p (invert (pose :scale 0.0))] [p.pos.x p.pos.y p.pos.z p.scale])
```

## Modell

```python
fixed_call('invert', (POSE,), POSE)


@form('invert')
def eval_invert(node, env, run):
    return inverted(*library_values(node, env, run))


def inverted(e):
    pos, (w, x, y, z), scale = pose_of(e)
    rot, k = (w, -x, -y, -z), f_div(1.0, scale)
    return pose_value(at_pose(pose_value((0.0, 0.0, 0.0), rot, k), tuple(-c for c in pos)), rot, k)
```
